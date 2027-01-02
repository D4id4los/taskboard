"""The dispatch ledger: schema, run identity, transitions, stage runs,
live sessions (stage-1 plan §4, §6, §13 phase A; design §13).

Every test runs over a throwaway SQLite file, the JSONL event store in
the same tmp home, and the frozen clock — the ledger's timestamps are
pinned, never wall-clock (AGENTS §5's determinism law, Python edition).
"""

import sqlite3
from collections.abc import Iterator
from datetime import UTC, datetime
from pathlib import Path

import pytest

from harness.clock import FrozenClock
from harness.dispatch.ledger import (
    _MIGRATIONS,
    SCHEMA_VERSION,
    TERMINAL_STATES,
    DispatchEvent,
    DispatchEventKind,
    Run,
    RunAlreadyActive,
    RunState,
    TransitionDenied,
    apply_transition,
    connect,
    force_state,
    get_or_create_run,
    get_run,
    latest_stage_run,
    live_stage_runs,
    log_run_event,
    migrate,
    record_exit,
    record_spawn,
    update_run,
)
from harness.llm.client import TokenUsage
from harness.logstore import EventKind, EventStore, show_events

_NOW = datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC)
_CLOCK = FrozenClock(_NOW)


@pytest.fixture
def conn(tmp_path: Path) -> Iterator[sqlite3.Connection]:
    connection = connect(tmp_path / "ledger.db")
    migrate(connection)
    yield connection
    connection.close()


@pytest.fixture
def store(tmp_path: Path) -> EventStore:
    return EventStore(home=tmp_path)


def _make_run(conn: sqlite3.Connection) -> Run:
    return get_or_create_run(
        conn,
        plan_path=".artifacts/plans/dispatch-plan.md",
        plan_sha256="abc123",
        chunk_id=8,
        clock=_CLOCK,
    )


def test_migrate_creates_current_schema(conn: sqlite3.Connection) -> None:
    # v3 since the merge queue's chunk 1 (#2505): migration 3 added the
    # queue_entry and queue_batch tables — the drift-gate pin moves with
    # the measured truth.
    row = conn.execute("SELECT version FROM schema_version").fetchone()
    assert row is not None
    assert row[0] == SCHEMA_VERSION == 3
    tables = {
        name
        for (name,) in conn.execute("SELECT name FROM sqlite_master WHERE type='table'").fetchall()
    }
    assert {"schema_version", "run", "stage_run", "event", "queue_entry", "queue_batch"} <= tables


def test_migration_2_adds_compressed_column(tmp_path: Path) -> None:
    # The v1 -> v2 -> v3 path (stage-1 chunk-9 plan D8): a v1 file
    # migrates forward and the new column reads its default; the flag
    # round-trips.
    conn = connect(tmp_path / "ledger.db")
    conn.execute("BEGIN IMMEDIATE")
    for statement in _MIGRATIONS[0][1]:
        conn.execute(statement)
    conn.execute("DELETE FROM schema_version")
    conn.execute("INSERT INTO schema_version (version) VALUES (1)")
    conn.execute("COMMIT")
    assert migrate(conn) == 3
    run = get_or_create_run(conn, plan_path="p", plan_sha256="sha", chunk_id=9, clock=_CLOCK)
    assert run.compressed is False
    updated = update_run(conn, run.run_id, compressed=True)
    assert updated.compressed is True
    conn.close()


def test_create_run_stamps_identity(conn: sqlite3.Connection) -> None:
    run = _make_run(conn)
    assert run.state is RunState.ADMITTED
    assert run.created_at == _NOW.isoformat()
    assert run.updated_at == _NOW.isoformat()
    assert run.no_merge is False
    assert run.fixup_attempts == 0
    # A second call while the row is live refuses (typed, exit 3).
    with pytest.raises(RunAlreadyActive):
        _make_run(conn)
    # After a terminal state a fresh run_id mints; the old row stays.
    conn.execute("UPDATE run SET state = 'done' WHERE run_id = ?", (run.run_id,))
    fresh = _make_run(conn)
    assert fresh.run_id != run.run_id
    assert fresh.state is RunState.ADMITTED


def test_apply_transition_rejects_unknown_pair(conn: sqlite3.Connection, store: EventStore) -> None:
    run = _make_run(conn)
    with pytest.raises(TransitionDenied):
        apply_transition(
            conn,
            store=store,
            clock=_CLOCK,
            run_id=run.run_id,
            event=DispatchEvent(DispatchEventKind.STAGE_VERIFIED, stage=1),
        )
    unchanged = get_run(conn, run.run_id)
    assert unchanged is not None
    assert unchanged.state is RunState.ADMITTED


def test_apply_transition_writes_state_and_updates_timestamp(
    conn: sqlite3.Connection, store: EventStore
) -> None:
    run = _make_run(conn)
    later = FrozenClock(datetime(2026, 12, 30, 12, 5, 0, tzinfo=UTC))
    updated = apply_transition(
        conn,
        store=store,
        clock=later,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.PREPARE_DONE),
    )
    assert updated.state is RunState.PREPARED
    assert updated.updated_at == later.now().isoformat()
    # Readable from a fresh connection (the write committed).
    reread = get_run(conn, run.run_id)
    assert reread is not None
    assert reread.state is RunState.PREPARED


def test_transition_appends_state_transition_event(
    conn: sqlite3.Connection, store: EventStore
) -> None:
    run = _make_run(conn)
    apply_transition(
        conn,
        store=store,
        clock=_CLOCK,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.PREPARE_DONE),
    )
    logged = [e for e in show_events(store.home) if e.kind is EventKind.STATE_TRANSITION]
    assert len(logged) == 1
    event = logged[0]
    assert event.run_id == run.run_id
    mirrored = conn.execute(
        "SELECT event_id, kind, data_json FROM event WHERE run_id = ?", (run.run_id,)
    ).fetchall()
    assert len(mirrored) == 1
    mirror_event_id, mirror_kind, data_json = mirrored[0]
    assert mirror_event_id == event.event_id
    assert mirror_kind == EventKind.STATE_TRANSITION.value
    assert '"from"' in data_json
    assert '"to"' in data_json
    assert '"prepared"' in data_json


def test_stage_run_records_pid_before_exit(conn: sqlite3.Connection, store: EventStore) -> None:
    run = _make_run(conn)
    stage_run_id = record_spawn(
        conn,
        run_id=run.run_id,
        stage=2,
        attempt=1,
        agent_kind="implementer",
        model="zai-coding-plan/glm-5.3-flash",
        session_id="ses_abc",
        pid=4242,
        boot_id="boot-a",
        startticks=777,
        clock=_CLOCK,
    )
    row = latest_stage_run(conn, run.run_id, 2)
    assert row is not None
    assert row.id == stage_run_id
    assert row.pid == 4242
    assert row.boot_id == "boot-a"
    assert row.startticks == 777
    assert row.session_id == "ses_abc"
    assert row.ended_at is None
    assert row.exit_code is None
    usage = TokenUsage(prompt_tokens=10, completion_tokens=5, total_tokens=15)
    record_exit(
        conn,
        stage_run_id,
        exit_code=0,
        usage=usage,
        transcript_path="/var/tmp/t.txt",
        clock=_CLOCK,
    )
    done = latest_stage_run(conn, run.run_id, 2)
    assert done is not None
    assert done.exit_code == 0
    assert done.ended_at is not None
    assert done.usage_json is not None
    assert '"total_tokens": 15' in done.usage_json
    assert done.transcript_path == "/var/tmp/t.txt"


def test_live_sessions_counts_only_live_identities(
    conn: sqlite3.Connection, tmp_path: Path
) -> None:
    run = _make_run(conn)
    record_spawn(
        conn,
        run_id=run.run_id,
        stage=1,
        attempt=1,
        agent_kind="planner",
        model=None,
        session_id=None,
        pid=4242,
        boot_id="boot-a",
        startticks=777,
        clock=_CLOCK,
    )
    second = record_spawn(
        conn,
        run_id=run.run_id,
        stage=2,
        attempt=1,
        agent_kind="implementer",
        model=None,
        session_id=None,
        pid=4243,
        boot_id="boot-a",
        startticks=888,
        clock=_CLOCK,
    )
    record_exit(conn, second, exit_code=0, clock=_CLOCK)
    # Fake proc tree: 4242 alive with the recorded identity, 4243 dead.
    proc = tmp_path / "proc"
    boot_dir = proc / "sys" / "kernel" / "random"
    boot_dir.mkdir(parents=True)
    (boot_dir / "boot_id").write_text("boot-a\n", encoding="utf-8")
    fields = " ".join(str(i) for i in range(3, 22))
    pid_dir = proc / "4242"
    pid_dir.mkdir()
    (pid_dir / "stat").write_text(f"4242 (agent) {fields} 777 0 0\n", encoding="utf-8")
    live = live_stage_runs(conn, proc_root=proc)
    assert len(live) == 1
    assert live[0].pid == 4242
    # Terminal states are the archive's set; ADMITTED is not among them.
    assert RunState.DONE in TERMINAL_STATES
    assert RunState.ADMITTED not in TERMINAL_STATES


def test_fail_from_stage2_verified_lands_failed(
    conn: sqlite3.Connection, store: EventStore
) -> None:
    # #2460's literal repro (the cutover trial's crash, run 9788e122…):
    # a stage2_verified row whose stage-3 facts verification failed —
    # the FAIL event lands in FAILED with the reason verbatim, never a
    # TransitionDenied out of _fail itself.
    run = _make_run(conn)
    conn.execute("UPDATE run SET state = 'stage2_verified' WHERE run_id = ?", (run.run_id,))
    failed = apply_transition(
        conn,
        store=store,
        clock=_CLOCK,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.FAIL, reason="verify:BranchNotPushed+PrMissing"),
    )
    assert failed.state is RunState.FAILED
    assert failed.error_reason == "verify:BranchNotPushed+PrMissing"


def test_fail_event_lands_reason_verbatim(conn: sqlite3.Connection, store: EventStore) -> None:
    run = _make_run(conn)
    failed = apply_transition(
        conn,
        store=store,
        clock=_CLOCK,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.FAIL, reason="verify:NoCommits"),
    )
    assert failed.state is RunState.FAILED
    assert failed.error_reason == "verify:NoCommits"


def test_log_run_event_mirrors_into_both_sinks(conn: sqlite3.Connection, store: EventStore) -> None:
    run = _make_run(conn)
    log_run_event(
        conn,
        store,
        _CLOCK,
        kind=EventKind.NOTE,
        data={"verb": "dispatch", "note": "hello"},
        run_id=run.run_id,
        chunk_id="8",
    )
    logged = show_events(store.home)
    assert len(logged) == 1
    rows = conn.execute("SELECT event_id, kind, actor, data_json, chunk_id FROM event").fetchall()
    assert len(rows) == 1
    assert rows[0][0] == logged[0].event_id
    assert rows[0][1] == EventKind.NOTE.value
    assert rows[0][2] == "harness"


def test_update_run_sets_prepare_facts(conn: sqlite3.Connection) -> None:
    run = _make_run(conn)
    updated = update_run(
        conn,
        run.run_id,
        branch="dx/harness-dispatch",
        worktree="/wt/path",
        target_dir="/var/tmp/taskboard-target/dx-harness-dispatch",
        pr=2390,
        verified_sha="cafe1234",
        no_merge=True,
        milestone="pipeline-harness",
    )
    assert updated.branch == "dx/harness-dispatch"
    assert updated.worktree == "/wt/path"
    assert updated.pr == 2390
    assert updated.verified_sha == "cafe1234"
    assert updated.no_merge is True
    assert updated.milestone == "pipeline-harness"
    reread = get_run(conn, run.run_id)
    assert reread is not None
    assert reread.pr == 2390


def test_transition_table_carries_the_queue_ejected_rows(
    conn: sqlite3.Connection, store: EventStore
) -> None:
    """Stage-1 chunk-4 plan D8, §8: ``MERGING --queue_ejected--> FIXUP_RUNNING``
    for both ``conflict`` and ``red`` outcomes, without recording an
    ``error_reason``; an unknown outcome is denied."""
    for outcome in ("conflict", "red"):
        run = _make_run(conn)
        conn.execute(
            "UPDATE run SET state = ? WHERE run_id = ?",
            (RunState.MERGING.value, run.run_id),
        )
        moved = apply_transition(
            conn,
            store=store,
            clock=_CLOCK,
            run_id=run.run_id,
            event=DispatchEvent(DispatchEventKind.QUEUE_EJECTED, outcome=outcome),
        )
        assert moved.state is RunState.FIXUP_RUNNING
        assert moved.error_reason is None
        # Clear to terminal so a fresh run can be minted for the next iteration.
        conn.execute(
            "UPDATE run SET state = ? WHERE run_id = ?",
            (RunState.DONE.value, run.run_id),
        )

    run = _make_run(conn)
    conn.execute(
        "UPDATE run SET state = ? WHERE run_id = ?",
        (RunState.MERGING.value, run.run_id),
    )
    with pytest.raises(TransitionDenied):
        apply_transition(
            conn,
            store=store,
            clock=_CLOCK,
            run_id=run.run_id,
            event=DispatchEvent(DispatchEventKind.QUEUE_EJECTED, outcome="other"),
        )


def test_force_state_clears_error_reason(conn: sqlite3.Connection, store: EventStore) -> None:
    """#2517 / stage-retry D8: ``force_state`` clears ``error_reason`` to
    NULL on re-entry, and a subsequent non-failing transition keeps it
    ``None``."""
    run = _make_run(conn)
    failed = apply_transition(
        conn,
        store=store,
        clock=_CLOCK,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.FAIL, reason="verify:NoCommits"),
    )
    assert failed.state is RunState.FAILED
    assert failed.error_reason == "verify:NoCommits"

    forced = force_state(
        conn,
        store=store,
        clock=_CLOCK,
        run_id=run.run_id,
        target=RunState.PREPARED,
        event_note="from_entry",
    )
    assert forced.state is RunState.PREPARED
    assert forced.error_reason is None

    spawned = apply_transition(
        conn,
        store=store,
        clock=_CLOCK,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.AGENT_SPAWN, stage=1),
    )
    assert spawned.error_reason is None

    verified = apply_transition(
        conn,
        store=store,
        clock=_CLOCK,
        run_id=run.run_id,
        event=DispatchEvent(DispatchEventKind.STAGE_VERIFIED, stage=1),
    )
    assert verified.state is RunState.STAGE1_VERIFIED
    assert verified.error_reason is None
