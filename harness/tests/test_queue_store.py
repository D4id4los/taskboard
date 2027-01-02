"""The merge queue's ledger store (stage-1 chunk-1 plan §6, §9): the
schema v3 migration, the enqueue, batch formation and every claim-style
transition.

Every test runs over a throwaway SQLite file under ``tmp_path`` and the
frozen clock — the ledger's timestamps are pinned, never wall-clock
(AGENTS §5's determinism law, Python edition).
"""

import sqlite3
from datetime import UTC, datetime
from pathlib import Path

from harness.clock import FrozenClock
from harness.dispatch.ledger import (
    _MIGRATIONS,
    connect,
    get_run,
    migrate,
)

_NOW = datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC)
_CLOCK = FrozenClock(_NOW)

_V2_RUN_ROW = (
    "run-v2-1",
    ".artifacts/plans/old-plan.md",
    "sha256-v2",
    3,
    "some/branch",
    "/some/worktree",
    "/some/target",
    42,
    "done",
    "deadbeef",
    0,
    None,
    1,
    None,
    "2026-12-01T10:00:00+00:00",
    "2026-12-01T11:00:00+00:00",
    1,
)

_V2_EVENT_ROW = (
    "2026-12-01T10:00:05+00:00",
    "event-v2-1",
    "note",
    "dispatcher",
    '{"verb": "enqueue"}',
    "run-v2-1",
    "3",
    1,
)


def _make_v2_ledger(path: Path) -> sqlite3.Connection:
    """A populated version-2 ledger file: migration 1's and 2's
    statements, the version row pinned at 2, one run row and one event
    row written while the file is still v2."""
    conn = connect(path)
    conn.execute("BEGIN IMMEDIATE")
    for _, statements in _MIGRATIONS[:2]:
        for statement in statements:
            conn.execute(statement)
    conn.execute("DELETE FROM schema_version")
    conn.execute("INSERT INTO schema_version (version) VALUES (2)")
    conn.execute(
        "INSERT INTO run (run_id, plan_path, plan_sha256, chunk_id, branch, worktree, "
        "target_dir, pr, state, verified_sha, no_merge, milestone, fixup_attempts, "
        "error_reason, created_at, updated_at, compressed) "
        "VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        _V2_RUN_ROW,
    )
    conn.execute(
        "INSERT INTO event (ts, event_id, kind, actor, data_json, run_id, chunk_id, stage) "
        "VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        _V2_EVENT_ROW,
    )
    conn.execute("COMMIT")
    return conn


def test_migration_3_keeps_version_2_rows(tmp_path: Path) -> None:
    # The v2 -> v3 forward migration (stage-1 chunk-1 plan §4): the old
    # run and event rows read back unchanged, both queue tables exist,
    # and a second migrate is a no-op (the one-migration-entry law).
    conn = _make_v2_ledger(tmp_path / "ledger.db")
    assert migrate(conn) == 3
    run = get_run(conn, "run-v2-1")
    assert run is not None
    assert run.plan_path == ".artifacts/plans/old-plan.md"
    assert run.plan_sha256 == "sha256-v2"
    assert run.chunk_id == 3
    assert run.pr == 42
    assert run.compressed is True
    event = conn.execute(
        "SELECT ts, event_id, kind, actor, data_json, run_id, chunk_id, stage "
        "FROM event WHERE event_id = ?",
        ("event-v2-1",),
    ).fetchone()
    assert event == _V2_EVENT_ROW
    tables = {
        name
        for (name,) in conn.execute("SELECT name FROM sqlite_master WHERE type='table'").fetchall()
    }
    assert {"queue_entry", "queue_batch"} <= tables
    assert migrate(conn) == 3
    conn.close()
