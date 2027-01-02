"""The queue store's ledger-bound functions (stage-1 chunk-1 plan §6):
readers first, then the enqueue, batch formation and the claim-style
transitions. Every state change is one conditional ``UPDATE`` whose
changed-row count is returned (design P4) — no read-then-write.

Every function takes its connection first; a clock rides only where a
stamp is written. No decision lives here — the pure ones are in
:mod:`harness.queue.decisions`.
"""

import sqlite3
from datetime import datetime

from harness.clock import Clock
from harness.queue.decisions import EnqueueVerdict, enqueue_rule
from harness.queue.rows import (
    _BATCH_COLUMNS,
    _ENTRY_COLUMNS,
    EntryState,
    QueueBatch,
    QueueEntry,
    _batch_of,
    _entry_of,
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
