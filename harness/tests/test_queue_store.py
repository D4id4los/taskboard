"""The merge queue's ledger store (stage-1 chunk-1 plan §6, §9): the
schema v3 migration, the enqueue, batch formation and every claim-style
transition.

Every test runs over a throwaway SQLite file under ``tmp_path`` and the
frozen clock — the ledger's timestamps are pinned, never wall-clock
(AGENTS §5's determinism law, Python edition).
"""

import sqlite3
from datetime import UTC, datetime, timedelta
from pathlib import Path

import pytest

from harness.clock import FrozenClock
from harness.dispatch.ledger import (
    _MIGRATIONS,
    connect,
    get_run,
    migrate,
)
from harness.queue import store
from harness.queue.decisions import EnqueueVerdict
from harness.queue.rows import EntryState, QueueEntry
from harness.queue.store import enqueue, get_entry

_NOW = datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC)
_CLOCK = FrozenClock(_NOW)
_SHA_A = "a" * 40
_SHA_B = "b" * 40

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


# --- the enqueue (plan §6, §9) ---


def _enqueue(
    conn: sqlite3.Connection,
    *,
    pr: int = 101,
    branch: str = "feat/some-branch",
    head_sha: str = _SHA_A,
    evidence_run_id: int = 7,
    evidence_started_at: datetime = _NOW,
    run_id: str | None = "walk-1",
    singleton: bool = False,
    clock: FrozenClock = _CLOCK,
) -> tuple[QueueEntry, EnqueueVerdict]:
    return enqueue(
        conn,
        pr=pr,
        branch=branch,
        head_sha=head_sha,
        evidence_run_id=evidence_run_id,
        evidence_started_at=evidence_started_at,
        run_id=run_id,
        singleton=singleton,
        clock=clock,
    )


def _insert_entry_state(
    conn: sqlite3.Connection,
    *,
    pr: int,
    state: str,
    head_sha: str = _SHA_A,
    attempts: int = 0,
    eject_reason: str | None = None,
    eject_detail: str | None = None,
    enqueued_at: datetime = _NOW,
) -> None:
    """A raw row in a non-waiting state — the refusal and transition
    fixtures write the state they need directly."""
    conn.execute(
        "INSERT INTO queue_entry (pr, branch, head_sha, evidence_run_id, evidence_started_at, "
        "state, batch_id, position, run_id, attempts, singleton, eject_reason, eject_detail, "
        "enqueued_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        (
            pr,
            "feat/old",
            head_sha,
            3,
            enqueued_at.isoformat(),
            state,
            None,
            None,
            None,
            attempts,
            0,
            eject_reason,
            eject_detail,
            enqueued_at.isoformat(),
            enqueued_at.isoformat(),
        ),
    )


def test_enqueue_accepts_then_is_no_op_for_same_head(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    entry, verdict = _enqueue(conn)
    assert verdict is EnqueueVerdict.ACCEPTED
    assert entry.state is EntryState.WAITING
    assert entry.attempts == 0
    assert entry.singleton is False
    assert entry.enqueued_at == _NOW
    assert entry.updated_at == _NOW
    again, verdict = _enqueue(conn)
    assert verdict is EnqueueVerdict.NO_OP
    assert again == entry
    conn.close()


def test_enqueue_reactivates_an_ejected_entry_on_a_new_head(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    earlier = _NOW - timedelta(days=1)
    _insert_entry_state(
        conn,
        pr=101,
        state="ejected",
        attempts=2,
        eject_reason="conflict",
        eject_detail="the detail",
        enqueued_at=earlier,
    )
    entry, verdict = _enqueue(
        conn, head_sha=_SHA_B, singleton=True, evidence_run_id=9, evidence_started_at=_NOW
    )
    assert verdict is EnqueueVerdict.REACTIVATED
    assert entry.state is EntryState.WAITING
    assert entry.head_sha == _SHA_B
    assert entry.evidence_run_id == 9
    assert entry.attempts == 0
    assert entry.singleton is True
    assert entry.eject_reason is None
    assert entry.eject_detail is None
    assert entry.enqueued_at == earlier  # the first enqueue's place (plan D6)
    assert entry.updated_at == _NOW
    conn.close()


def test_enqueue_reactivates_a_waiting_entry_whose_head_moved(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    _enqueue(conn)
    moved, verdict = _enqueue(conn, head_sha=_SHA_B, evidence_run_id=11)
    assert verdict is EnqueueVerdict.REACTIVATED
    assert moved.state is EntryState.WAITING
    assert moved.head_sha == _SHA_B
    assert moved.evidence_run_id == 11
    conn.close()


def test_enqueue_a_lost_insert_race_reads_back_as_a_no_op(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # Two actors read "no entry" for the same PR and the rival's INSERT
    # lands first. The loser's insert is a claim that matched no row:
    # the stored row wins and the verdict folds into a no-op (the
    # enqueue's lost-race law, plan §6) — never a constraint error.
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    rival, _ = _enqueue(conn)
    real_get_entry = store.get_entry
    stale: list[int] = []

    def stale_first_read(connection: sqlite3.Connection, pr: int) -> QueueEntry | None:
        if not stale:
            stale.append(pr)
            return None  # this actor's read pre-dated the rival's insert
        return real_get_entry(connection, pr)

    monkeypatch.setattr(store, "get_entry", stale_first_read)
    entry, verdict = _enqueue(conn)
    assert verdict is EnqueueVerdict.NO_OP
    assert entry == rival
    conn.close()


def test_enqueue_refusal_verdicts_write_nothing(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    _insert_entry_state(conn, pr=201, state="landed")
    _insert_entry_state(conn, pr=202, state="batched")
    _insert_entry_state(conn, pr=203, state="ejected", eject_reason="conflict")
    before = {pr: get_entry(conn, pr) for pr in (201, 202, 203)}
    verdicts = {
        201: _enqueue(conn, pr=201, head_sha=_SHA_B)[1],
        202: _enqueue(conn, pr=202, head_sha=_SHA_B)[1],
        203: _enqueue(conn, pr=203, head_sha=_SHA_A)[1],
    }
    assert verdicts[201] is EnqueueVerdict.REFUSED_LANDED
    assert verdicts[202] is EnqueueVerdict.REFUSED_BATCHED
    assert verdicts[203] is EnqueueVerdict.REFUSED_SAME_HEAD
    after = {pr: get_entry(conn, pr) for pr in (201, 202, 203)}
    assert after == before  # not one refused row moved
    conn.close()
