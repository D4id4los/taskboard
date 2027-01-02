"""The queue store's ledger-bound functions (stage-1 chunk-1 plan §6):
readers first, then the enqueue, batch formation and the claim-style
transitions. Every state change is one conditional ``UPDATE`` whose
changed-row count is returned (design P4) — no read-then-write.

Every function takes its connection first; a clock rides only where a
stamp is written. No decision lives here — the pure ones are in
:mod:`harness.queue.decisions`.
"""

import json
import sqlite3
from collections.abc import Sequence
from dataclasses import dataclass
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


# --- the claim-style transition primitives (plan §6, D7) ---


@dataclass(frozen=True)
class BatchPatch:
    """The fields a batch transition may set; ``None`` leaves a field
    unchanged, ``clear_claim`` nulls ``claimed_by`` (plan §6)."""

    pr: int | None = None
    head_sha: str | None = None
    tips: tuple[str, ...] | None = None
    evidence_run_id: int | None = None
    note: str | None = None
    next_since: datetime | None = None
    claimed_by: str | None = None
    clear_claim: bool = False


@dataclass(frozen=True)
class EntryPatch:
    """The fields an entry transition may set; ``leave_batch`` clears
    the batch assignment pair (plan §6)."""

    head_sha: str | None = None
    evidence_run_id: int | None = None
    evidence_started_at: datetime | None = None
    run_id: str | None = None
    attempts: int | None = None
    singleton: bool | None = None
    eject_reason: str | None = None
    eject_detail: str | None = None
    leave_batch: bool = False


#: The frozen no-op patches as argument defaults (frozen dataclasses
#: are immutable, so one shared instance serves every call).
_NO_BATCH_PATCH: BatchPatch = BatchPatch()
_NO_ENTRY_PATCH: EntryPatch = EntryPatch()


def _assignments(fields: Sequence[tuple[str, object]]) -> tuple[str, list[object]]:
    """The SET clause and its parameters; ``updated_at`` is appended by
    the caller. Order follows the fields' sequence."""
    assignments = [f"{name} = ?" for name, _ in fields]
    parameters = [value for _, value in fields]
    return ", ".join(assignments), parameters


def transition_batch(
    conn: sqlite3.Connection,
    batch_id: int,
    *,
    sources: frozenset[BatchState],
    target: BatchState,
    clock: Clock,
    patch: BatchPatch = _NO_BATCH_PATCH,
) -> bool:
    """One conditional ``UPDATE``: the row moves only from one of the
    source states (the condition lives in the WHERE clause — no
    read-then-write, D7). False means "not mine"; the caller re-reads."""
    if not sources:
        raise Usage("a batch transition with no source states")
    fields: list[tuple[str, object]] = [("state", target.value)]
    if patch.pr is not None:
        fields.append(("pr", patch.pr))
    if patch.head_sha is not None:
        fields.append(("head_sha", patch.head_sha))
    if patch.tips is not None:
        fields.append(("tips_json", json.dumps(list(patch.tips))))
    if patch.evidence_run_id is not None:
        fields.append(("evidence_run_id", patch.evidence_run_id))
    if patch.note is not None:
        fields.append(("note", patch.note))
    if patch.next_since is not None:
        fields.append(("next_since", patch.next_since.isoformat()))
    if patch.clear_claim:
        fields.append(("claimed_by", None))
    elif patch.claimed_by is not None:
        fields.append(("claimed_by", patch.claimed_by))
    fields.append(("updated_at", clock.now().isoformat()))
    set_clause, parameters = _assignments(fields)
    placeholders = ", ".join("?" * len(sources))
    changed = conn.execute(
        f"UPDATE queue_batch SET {set_clause} WHERE batch_id = ? AND state IN ({placeholders})",
        (*parameters, batch_id, *(state.value for state in sources)),
    ).rowcount
    return changed > 0


def transition_entry(
    conn: sqlite3.Connection,
    pr: int,
    *,
    sources: frozenset[EntryState],
    target: EntryState,
    clock: Clock,
    patch: EntryPatch = _NO_ENTRY_PATCH,
) -> bool:
    """The entry-side primitive; same conditional-UPDATE law."""
    if not sources:
        raise Usage("an entry transition with no source states")
    fields: list[tuple[str, object]] = [("state", target.value)]
    if patch.head_sha is not None:
        fields.append(("head_sha", patch.head_sha))
    if patch.evidence_run_id is not None:
        fields.append(("evidence_run_id", patch.evidence_run_id))
    if patch.evidence_started_at is not None:
        fields.append(("evidence_started_at", patch.evidence_started_at.isoformat()))
    if patch.run_id is not None:
        fields.append(("run_id", patch.run_id))
    if patch.attempts is not None:
        fields.append(("attempts", patch.attempts))
    if patch.singleton is not None:
        fields.append(("singleton", 1 if patch.singleton else 0))
    if patch.eject_reason is not None:
        fields.append(("eject_reason", patch.eject_reason))
    if patch.eject_detail is not None:
        fields.append(("eject_detail", patch.eject_detail))
    if patch.leave_batch:
        fields.append(("batch_id", None))
        fields.append(("position", None))
    fields.append(("updated_at", clock.now().isoformat()))
    set_clause, parameters = _assignments(fields)
    placeholders = ", ".join("?" * len(sources))
    changed = conn.execute(
        f"UPDATE queue_entry SET {set_clause} WHERE pr = ? AND state IN ({placeholders})",
        (*parameters, pr, *(state.value for state in sources)),
    ).rowcount
    return changed > 0


def claim_build(conn: sqlite3.Connection, batch_id: int, *, actor: str, clock: Clock) -> bool:
    """The build claim (design §5's due-step table): a claim that
    matches no row means another actor builds."""
    changed = conn.execute(
        "UPDATE queue_batch SET claimed_by = ?, updated_at = ? "
        "WHERE batch_id = ? AND state = ? AND claimed_by IS NULL",
        (actor, clock.now().isoformat(), batch_id, BatchState.BUILDING.value),
    ).rowcount
    return changed > 0


def release_claim(conn: sqlite3.Connection, batch_id: int, *, actor: str, clock: Clock) -> bool:
    """Release the actor's own claim; another actor's claim is untouchable."""
    changed = conn.execute(
        "UPDATE queue_batch SET claimed_by = NULL, updated_at = ? "
        "WHERE batch_id = ? AND claimed_by = ?",
        (clock.now().isoformat(), batch_id, actor),
    ).rowcount
    return changed > 0
