"""The queue store's ledger-bound functions (stage-1 chunk-1 plan §6):
readers first, then the enqueue, batch formation and the claim-style
transitions. Every state change is one conditional ``UPDATE`` whose
changed-row count is returned (design P4) — no read-then-write.

Every function takes its connection first; a clock rides only where a
stamp is written. No decision lives here — the pure ones are in
:mod:`harness.queue.decisions`.
"""

import sqlite3

from harness.queue.rows import (
    _BATCH_COLUMNS,
    _ENTRY_COLUMNS,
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
