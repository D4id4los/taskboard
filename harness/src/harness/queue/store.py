"""The queue store's ledger-bound functions (stage-1 chunk-1 plan §6):
readers first, then the enqueue, batch formation and the claim-style
transitions. Every state change is one conditional ``UPDATE`` whose
changed-row count is returned (design P4) — no read-then-write.

Every function takes its connection first; a clock rides only where a
stamp is written. No decision lives here — the pure ones are in
:mod:`harness.queue.decisions`.
"""

import sqlite3
from collections.abc import Sequence
from datetime import datetime

from harness.clock import Clock
from harness.errors import Usage
from harness.queue.decisions import EnqueueVerdict, enqueue_rule
from harness.queue.errors import BatchInFlight, MemberNotWaiting, TwoBatchesInFlight
from harness.queue.rows import (
    _BATCH_COLUMNS,
    _ENTRY_COLUMNS,
    BATCH_TERMINAL,
    BatchState,
    EntryState,
    QueueBatch,
    QueueEntry,
    _batch_of,
    _entry_of,
    _int_cell,
)


def get_entry(conn: sqlite3.Connection, pr: int) -> QueueEntry | None:
    row = conn.execute(f"SELECT {_ENTRY_COLUMNS} FROM queue_entry WHERE pr = ?", (pr,)).fetchone()
    return _entry_of(row) if row is not None else None


def get_batch(conn: sqlite3.Connection, batch_id: int) -> QueueBatch | None:
    row = conn.execute(
        f"SELECT {_BATCH_COLUMNS} FROM queue_batch WHERE batch_id = ?", (batch_id,)
    ).fetchone()
    return _batch_of(row) if row is not None else None


def enqueue(
    conn: sqlite3.Connection,
    *,
    pr: int,
    branch: str,
    head_sha: str,
    evidence_run_id: int,
    evidence_started_at: datetime,
    run_id: str | None,
    singleton: bool,
    clock: Clock,
) -> tuple[QueueEntry, EnqueueVerdict]:
    """The idempotent enqueue (plan §6): a new PR inserts; an entry
    waiting or batched on the same head is a no-op; a terminal entry
    (or a waiting entry whose head moved) re-activates on one
    conditional ``UPDATE`` that keeps ``enqueued_at`` — the PR's first
    place in the queue (D6). Both writes are claims: a lost race — the
    rival's insert or re-activation landed first — reads back as a
    no-op, never as a constraint error."""
    existing = get_entry(conn, pr)
    verdict = enqueue_rule(existing, head_sha)
    if verdict is EnqueueVerdict.NO_OP and existing is not None:
        return existing, verdict
    if verdict not in (EnqueueVerdict.ACCEPTED, EnqueueVerdict.REACTIVATED):
        assert existing is not None
        return existing, verdict
    stamp = clock.now().isoformat()
    if verdict is EnqueueVerdict.ACCEPTED:
        changed = conn.execute(
            "INSERT INTO queue_entry (pr, branch, head_sha, evidence_run_id, "
            "evidence_started_at, state, batch_id, position, run_id, attempts, singleton, "
            "eject_reason, eject_detail, enqueued_at, updated_at) "
            "VALUES (?, ?, ?, ?, ?, ?, NULL, NULL, ?, 0, ?, NULL, NULL, ?, ?) "
            "ON CONFLICT(pr) DO NOTHING",
            (
                pr,
                branch,
                head_sha,
                evidence_run_id,
                evidence_started_at.isoformat(),
                EntryState.WAITING.value,
                run_id,
                1 if singleton else 0,
                stamp,
                stamp,
            ),
        ).rowcount
        if changed == 0:
            stored = get_entry(conn, pr)
            assert stored is not None
            return stored, EnqueueVerdict.NO_OP
    else:
        assert existing is not None
        if existing.state in (EntryState.EJECTED, EntryState.DROPPED):
            guard = "pr = ? AND state IN (?, ?)"
            guard_params: tuple[object, ...] = (
                pr,
                EntryState.EJECTED.value,
                EntryState.DROPPED.value,
            )
        else:
            # Still waiting, and still not on the incoming head — the
            # claim encodes enqueue_rule's re-activation row at write
            # time, not at read time.
            guard = "pr = ? AND state = ? AND head_sha <> ?"
            guard_params = (pr, EntryState.WAITING.value, head_sha)
        changed = conn.execute(
            "UPDATE queue_entry SET head_sha = ?, evidence_run_id = ?, evidence_started_at = ?, "
            "singleton = ?, run_id = ?, attempts = 0, eject_reason = NULL, eject_detail = NULL, "
            f"state = ?, updated_at = ? WHERE {guard}",
            (
                head_sha,
                evidence_run_id,
                evidence_started_at.isoformat(),
                1 if singleton else 0,
                run_id,
                EntryState.WAITING.value,
                stamp,
                *guard_params,
            ),
        ).rowcount
        if changed == 0:
            # Another actor moved the row between the read and the
            # write; the stored row wins and the verdict folds into a
            # no-op (plan §6).
            stored = get_entry(conn, pr)
            assert stored is not None
            return stored, EnqueueVerdict.NO_OP
    stored = get_entry(conn, pr)
    assert stored is not None
    return stored, verdict


def members_of(conn: sqlite3.Connection, batch_id: int) -> list[QueueEntry]:
    """The batch's members in position order (plan §6)."""
    rows = conn.execute(
        f"SELECT {_ENTRY_COLUMNS} FROM queue_entry WHERE batch_id = ? ORDER BY position",
        (batch_id,),
    ).fetchall()
    return [_entry_of(row) for row in rows]


def batch_in_flight(conn: sqlite3.Connection) -> QueueBatch | None:
    """The one batch outside the terminal states, or ``None``; two is a
    broken invariant — loud, never guessed (plan §6)."""
    placeholders = ", ".join("?" * len(BATCH_TERMINAL))
    rows = conn.execute(
        f"SELECT {_BATCH_COLUMNS} FROM queue_batch WHERE state NOT IN ({placeholders})",
        tuple(state.value for state in BATCH_TERMINAL),
    ).fetchall()
    if not rows:
        return None
    if len(rows) > 1:
        raise TwoBatchesInFlight()
    return _batch_of(rows[0])


def form_batch(
    conn: sqlite3.Connection,
    *,
    members: Sequence[QueueEntry],
    base_sha: str,
    clock: Clock,
) -> QueueBatch:
    """One ``BEGIN IMMEDIATE`` transaction (design D10, plan D8): the
    batch row and every member's assignment commit together or not at
    all. The id allocates inside the lock; the branch is the id (D8).

    Two claims are this transaction's own. A memberless formation is
    the caller's misuse — an empty batch would hold the runway forever.
    And the one-in-flight law (design D8): under the IMMEDIATE lock no
    other actor forms a batch between the read and the insert, so an
    actor that finds a batch in flight is refused whole."""
    if not members:
        raise Usage("a batch needs at least one member")
    stamp = clock.now().isoformat()
    conn.execute("BEGIN IMMEDIATE")
    try:
        in_flight = batch_in_flight(conn)
        if in_flight is not None:
            raise BatchInFlight(in_flight.batch_id)
        row = conn.execute("SELECT COALESCE(MAX(batch_id), 0) + 1 FROM queue_batch").fetchone()
        assert row is not None
        batch_id = _int_cell(row[0])
        branch = f"queue/{batch_id}"
        conn.execute(
            "INSERT INTO queue_batch (batch_id, state, base_sha, branch, pr, head_sha, "
            "tips_json, next_position, next_since, evidence_run_id, note, claimed_by, "
            "created_at, updated_at) "
            "VALUES (?, ?, ?, ?, NULL, NULL, '[]', 1, NULL, NULL, NULL, NULL, ?, ?)",
            (batch_id, BatchState.BUILDING.value, base_sha, branch, stamp, stamp),
        )
        for position, member in enumerate(members, start=1):
            changed = conn.execute(
                "UPDATE queue_entry SET state = ?, batch_id = ?, position = ?, updated_at = ? "
                "WHERE pr = ? AND state = ?",
                (
                    EntryState.BATCHED.value,
                    batch_id,
                    position,
                    stamp,
                    member.pr,
                    EntryState.WAITING.value,
                ),
            ).rowcount
            if changed == 0:
                raise MemberNotWaiting(member.pr)
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    conn.execute("COMMIT")
    built = get_batch(conn, batch_id)
    assert built is not None
    return built
