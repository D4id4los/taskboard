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
from harness.config import QUEUE_PARK_ABORT_AT
from harness.dispatch.ledger import (
    _MIGRATIONS,
    connect,
    get_run,
    migrate,
)
from harness.errors import Usage
from harness.queue import store
from harness.queue.decisions import (
    EnqueueVerdict,
    ParkOutcome,
    RedOutcome,
    park_rule,
    red_batch_rule,
)
from harness.queue.errors import BatchInFlight, MemberNotWaiting, TwoBatchesInFlight
from harness.queue.rows import BatchState, EntryState, QueueBatch, QueueEntry
from harness.queue.store import (
    BatchPatch,
    EntryPatch,
    abort_batch,
    advance_turn,
    batch_in_flight,
    claim_build,
    eject_entry,
    eject_red_singleton,
    enqueue,
    finalize_batch,
    finalize_pending_batches,
    form_batch,
    get_batch,
    get_entry,
    mark_landed,
    members_of,
    record_park,
    release_claim,
    renumber_members,
    set_finalize_pending,
    split_batch,
    transition_batch,
    transition_entry,
    waiting_entries,
)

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


# --- batch formation (plan §6, §9) ---


def test_form_batch_is_one_transaction(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    members = [_enqueue(conn, pr=pr)[0] for pr in (11, 22, 33)]
    batch = form_batch(conn, members=members, base_sha=_SHA_B, clock=_CLOCK)
    assert batch.batch_id == 1
    assert batch.state is BatchState.BUILDING
    assert batch.branch == "queue/1"  # the branch is the id (plan D8)
    assert batch.base_sha == _SHA_B
    assert batch.tips == ()
    assert batch.next_position == 1
    assert batch.created_at == _NOW
    for expected_position, member in enumerate(members, start=1):
        row = get_entry(conn, member.pr)
        assert row is not None
        assert row.state is EntryState.BATCHED
        assert row.batch_id == batch.batch_id
        assert row.position == expected_position
        assert row.updated_at == _NOW
    # The members read back in position order.
    assert [entry.pr for entry in members_of(conn, batch.batch_id)] == [11, 22, 33]
    conn.close()


def test_form_batch_allocates_ids_in_order(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    first = form_batch(conn, members=[_enqueue(conn, pr=1)[0]], base_sha=_SHA_B, clock=_CLOCK)
    # The runway frees only once the first batch ended (design D8); the
    # id then continues after it.
    conn.execute("UPDATE queue_batch SET state = 'aborted' WHERE batch_id = ?", (first.batch_id,))
    second = form_batch(conn, members=[_enqueue(conn, pr=2)[0]], base_sha=_SHA_B, clock=_CLOCK)
    assert second.batch_id == first.batch_id + 1
    assert second.branch == "queue/2"
    conn.close()


def test_form_batch_refuses_to_form_an_empty_batch(tmp_path: Path) -> None:
    # A memberless batch would be in flight forever — every entry would
    # wait behind it. The caller's misuse is typed, before any statement.
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    with pytest.raises(Usage):
        form_batch(conn, members=(), base_sha=_SHA_B, clock=_CLOCK)
    assert batch_in_flight(conn) is None
    conn.close()


def test_form_batch_refuses_while_another_batch_is_in_flight(tmp_path: Path) -> None:
    # The one-in-flight law (design D8/D10) is the formation's own claim:
    # two actors that decided FORM_BATCH on the same empty snapshot, with
    # disjoint plans, must not both succeed. Under the forming
    # transaction's lock the second finds the first and is refused —
    # nothing of it stays in the ledger.
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    first = form_batch(conn, members=[_enqueue(conn, pr=11)[0]], base_sha=_SHA_B, clock=_CLOCK)
    late = _enqueue(conn, pr=22)[0]
    with pytest.raises(BatchInFlight) as refused:
        form_batch(conn, members=[late], base_sha=_SHA_B, clock=_CLOCK)
    assert refused.value.batch_id == first.batch_id
    assert conn.execute("SELECT COUNT(*) FROM queue_batch").fetchone() == (1,)
    late_row = get_entry(conn, 22)
    assert late_row is not None
    assert late_row.state is EntryState.WAITING
    conn.close()


def test_form_batch_rolls_back_when_a_member_stopped_waiting(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    members = [_enqueue(conn, pr=pr)[0] for pr in (11, 22)]
    # A second connection moves one member out of waiting before the
    # forming transaction runs.
    other = connect(tmp_path / "ledger.db")
    other.execute("UPDATE queue_entry SET state = 'dropped' WHERE pr = 22")
    with pytest.raises(MemberNotWaiting) as refused:
        form_batch(conn, members=members, base_sha=_SHA_B, clock=_CLOCK)
    assert refused.value.pr == 22
    # The ledger holds no batch row and no batched entry: the
    # transaction rolled back whole.
    remaining_batches = conn.execute("SELECT COUNT(*) FROM queue_batch").fetchone()
    assert remaining_batches is not None
    assert remaining_batches[0] == 0
    for member in members:
        row = get_entry(conn, member.pr)
        assert row is not None
        assert row.state is not EntryState.BATCHED
    conn.close()
    other.close()


def test_batch_in_flight_is_none_two_is_drift(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    # None: no batch exists.
    assert batch_in_flight(conn) is None
    # One: the batch outside the terminal states reads back.
    members = [_enqueue(conn, pr=pr)[0] for pr in (11, 22)]
    built = form_batch(conn, members=members, base_sha=_SHA_B, clock=_CLOCK)
    assert batch_in_flight(conn) == built
    # Two: the one-in-flight invariant is broken — loud, never guessed.
    conn.execute(
        "INSERT INTO queue_batch (batch_id, state, base_sha, branch, pr, head_sha, tips_json, "
        "next_position, next_since, evidence_run_id, note, claimed_by, created_at, updated_at) "
        "VALUES (9, 'building', ?, 'queue/9', NULL, NULL, '[]', 1, NULL, NULL, NULL, NULL, ?, ?)",
        (_SHA_B, _NOW.isoformat(), _NOW.isoformat()),
    )
    with pytest.raises(TwoBatchesInFlight):
        batch_in_flight(conn)
    conn.close()


# --- the claim-style transition primitives (plan §6, D7) ---


def _batch_fixture(conn: sqlite3.Connection) -> QueueBatch:
    members = [_enqueue(conn, pr=pr)[0] for pr in (11, 22)]
    return form_batch(conn, members=members, base_sha=_SHA_B, clock=_CLOCK)


def test_transition_refuses_a_wrong_source_state(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _batch_fixture(conn)
    # building -> landed is not a due-step row: the conditional UPDATE
    # matches no row and the caller re-reads (plan D5).
    changed = transition_batch(
        conn,
        batch.batch_id,
        sources=frozenset({BatchState.TESTING}),
        target=BatchState.LANDED,
        clock=_CLOCK,
    )
    assert changed is False
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.BUILDING  # unchanged
    # The fixture's members are batched, so a transition from WAITING
    # is the wrong-source case: it matches nothing and changes nothing.
    entry_changed = transition_entry(
        conn,
        11,
        sources=frozenset({EntryState.WAITING}),
        target=EntryState.LANDED,
        clock=_CLOCK,
    )
    assert entry_changed is False
    still = get_entry(conn, 11)
    assert still is not None
    assert still.state is EntryState.BATCHED
    conn.close()


def test_transition_with_empty_sources_is_usage(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _batch_fixture(conn)
    with pytest.raises(Usage):
        transition_batch(
            conn, batch.batch_id, sources=frozenset(), target=BatchState.TESTING, clock=_CLOCK
        )
    with pytest.raises(Usage):
        transition_entry(conn, 11, sources=frozenset(), target=EntryState.LANDED, clock=_CLOCK)
    conn.close()


def test_transition_patch_round_trips(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _batch_fixture(conn)
    # The build's outcome row: building -> testing with the PR, the
    # head and the per-position tips recorded.
    changed = transition_batch(
        conn,
        batch.batch_id,
        sources=frozenset({BatchState.BUILDING}),
        target=BatchState.TESTING,
        clock=_CLOCK,
        patch=BatchPatch(pr=55, head_sha=_SHA_A, tips=("t1", "t2"), evidence_run_id=99),
    )
    assert changed is True
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.TESTING
    assert row.pr == 55
    assert row.head_sha == _SHA_A
    assert row.tips == ("t1", "t2")
    assert row.evidence_run_id == 99
    assert row.updated_at == _NOW
    # The entry-side patch: leave_batch clears the assignment pair.
    moved = transition_entry(
        conn,
        11,
        sources=frozenset({EntryState.BATCHED}),
        target=EntryState.LANDED,
        clock=_CLOCK,
        patch=EntryPatch(leave_batch=True),
    )
    assert moved is True
    landed = get_entry(conn, 11)
    assert landed is not None
    assert landed.state is EntryState.LANDED
    assert landed.batch_id is None
    assert landed.position is None
    conn.close()


def test_two_connections_racing_claim_build_change_one_row(tmp_path: Path) -> None:
    # The claim law (design §5's due-step table): a claim that matches
    # no row means another actor builds. A real file under tmp_path,
    # two connections — the loser's claim and release change nothing.
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _batch_fixture(conn)
    other = connect(tmp_path / "ledger.db")
    winner = claim_build(conn, batch.batch_id, actor="walk-a", clock=_CLOCK)
    loser = claim_build(other, batch.batch_id, actor="walk-b", clock=_CLOCK)
    assert winner is True
    assert loser is False
    assert release_claim(other, batch.batch_id, actor="walk-b", clock=_CLOCK) is False
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.claimed_by == "walk-a"  # the loser changed nothing
    assert release_claim(conn, batch.batch_id, actor="walk-a", clock=_CLOCK) is True
    cleared = get_batch(conn, batch.batch_id)
    assert cleared is not None
    assert cleared.claimed_by is None
    conn.close()
    other.close()


# --- the composed transactions (plan §6, §9): parks, split, eject,
# --- abort, the turn, finalize ---


def _testing_batch(conn: sqlite3.Connection, prs: tuple[int, ...] = (11, 22)) -> QueueBatch:
    members = [_enqueue(conn, pr=pr)[0] for pr in prs]
    batch = form_batch(conn, members=members, base_sha=_SHA_B, clock=_CLOCK)
    assert transition_batch(
        conn,
        batch.batch_id,
        sources=frozenset({BatchState.BUILDING}),
        target=BatchState.TESTING,
        clock=_CLOCK,
    )
    return batch


def test_record_park_counts_then_aborts_at_three(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn)
    # First and second park only count on every member (design §5).
    assert record_park(conn, batch.batch_id, clock=_CLOCK) is ParkOutcome.COUNT
    members = members_of(conn, batch.batch_id)
    assert [member.attempts for member in members] == [1, 1]
    assert record_park(conn, batch.batch_id, clock=_CLOCK) is ParkOutcome.COUNT
    assert [member.attempts for member in members_of(conn, batch.batch_id)] == [2, 2]
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.TESTING
    # The third park aborts the batch and returns its members to
    # waiting — marks kept, attempts kept, the count never resets (D9).
    assert record_park(conn, batch.batch_id, clock=_CLOCK) is ParkOutcome.ABORT
    aborted = get_batch(conn, batch.batch_id)
    assert aborted is not None
    assert aborted.state is BatchState.ABORTED
    assert aborted.note == "parked_three_times"
    for member in members_of(conn, batch.batch_id):
        assert member.state is EntryState.WAITING
        assert member.attempts == 3
        assert member.batch_id is None
        assert member.position is None
    # An aborted batch parks nothing further: no member is batched, so
    # nothing moved and the outcome says so.
    assert record_park(conn, batch.batch_id, clock=_CLOCK) is None
    row = conn.execute("SELECT COUNT(*) FROM queue_entry WHERE attempts = 4").fetchone()
    assert row is not None
    assert row[0] == 0
    conn.close()


def test_record_park_on_a_batch_that_left_testing_moves_nothing(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn)
    assert transition_batch(
        conn,
        batch.batch_id,
        sources=frozenset({BatchState.TESTING}),
        target=BatchState.GREEN,
        clock=_CLOCK,
    )
    # A stale poll result arrives after the evidence turned green: the
    # park is not recorded on the members and the outcome is "nothing
    # moved" — never a count the batch did not take.
    assert record_park(conn, batch.batch_id, clock=_CLOCK) is None
    assert [member.attempts for member in members_of(conn, batch.batch_id)] == [0, 0]
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN
    conn.close()


def test_split_batch_returns_members_as_singletons(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn)
    returned = split_batch(conn, batch.batch_id, clock=_CLOCK)
    assert returned == (11, 22)  # position order
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.SPLIT
    for member in members_of(conn, batch.batch_id):
        assert member.state is EntryState.WAITING
        assert member.singleton is True  # the split marks them (design D7)
        assert member.batch_id is None
    conn.close()


def test_split_batch_drops_the_members_the_mapping_names(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn)
    returned = split_batch(
        conn, batch.batch_id, clock=_CLOCK, dropped={22: "head moved while queued"}
    )
    assert returned == (11,)  # only the waiting one returns
    dropped = get_entry(conn, 22)
    assert dropped is not None
    assert dropped.state is EntryState.DROPPED
    assert dropped.eject_detail == "head moved while queued"
    kept = get_entry(conn, 11)
    assert kept is not None
    assert kept.state is EntryState.WAITING
    assert kept.singleton is True
    conn.close()


def test_eject_red_singleton_ejects_and_aborts_the_batch(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn, prs=(33,))
    changed = eject_red_singleton(
        conn, batch.batch_id, reason="red", detail="test x failed", clock=_CLOCK
    )
    assert changed is True
    member = get_entry(conn, 33)
    assert member is not None
    assert member.state is EntryState.EJECTED
    assert member.eject_reason == "red"
    assert member.eject_detail == "test x failed"
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "ejected:33"  # plan D10's note
    conn.close()


def test_abort_batch_returns_only_members_behind_after_position(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn, prs=(11, 22, 33))
    # The stop-and-requeue rule (design D6/§7): the members behind the
    # mismatched position were tested with it and re-batch.
    returned = abort_batch(
        conn, batch.batch_id, note="tree_mismatch", clock=_CLOCK, after_position=2
    )
    assert returned == (33,)
    # At or behind the landing front: untouched, assignment included.
    for pr, position in ((11, 1), (22, 2)):
        ahead = get_entry(conn, pr)
        assert ahead is not None
        assert ahead.state is EntryState.BATCHED
        assert ahead.position == position
    behind = get_entry(conn, 33)
    assert behind is not None
    assert behind.state is EntryState.WAITING
    assert behind.batch_id is None
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "tree_mismatch"
    conn.close()


def test_abort_batch_returns_every_member_without_after_position(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn, prs=(11, 22))
    returned = abort_batch(conn, batch.batch_id, note="queue abort", clock=_CLOCK)
    assert returned == (11, 22)
    for member in members_of(conn, batch.batch_id):
        assert member.state is EntryState.WAITING
    conn.close()


def test_advance_turn_requires_the_expected_position(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn, prs=(11, 22, 33))
    assert transition_batch(
        conn,
        batch.batch_id,
        sources=frozenset({BatchState.TESTING}),
        target=BatchState.GREEN,
        clock=_CLOCK,
    )
    # Not the batch's turn: the guard refuses.
    assert advance_turn(conn, batch.batch_id, expected_position=2, clock=_CLOCK) is False
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.next_position == 1
    # The first turn advances and stamps when the turn began.
    assert advance_turn(conn, batch.batch_id, expected_position=1, clock=_CLOCK) is True
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.next_position == 2
    assert row.state is BatchState.LANDING
    assert row.next_since == _NOW
    conn.close()


def test_mark_landed_requires_the_batch_id(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn, prs=(11,))
    # A wrong batch id changes nothing.
    assert mark_landed(conn, 11, batch_id=999, clock=_CLOCK) is False
    assert mark_landed(conn, 11, batch_id=batch.batch_id, clock=_CLOCK) is True
    member = get_entry(conn, 11)
    assert member is not None
    assert member.state is EntryState.LANDED
    conn.close()


def test_finalize_pending_then_finalize(tmp_path: Path) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn, prs=(11,))
    assert transition_batch(
        conn,
        batch.batch_id,
        sources=frozenset({BatchState.TESTING}),
        target=BatchState.GREEN,
        clock=_CLOCK,
    )
    # The finalize PR's close failed: mark it pending; the reader lists it.
    assert set_finalize_pending(conn, batch.batch_id, clock=_CLOCK) is True
    pending = finalize_pending_batches(conn)
    assert [row.batch_id for row in pending] == [batch.batch_id]
    # finalize clears the note and the reader no longer lists it.
    assert finalize_batch(conn, batch.batch_id, clock=_CLOCK) is True
    assert finalize_pending_batches(conn) == []
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.LANDED
    assert row.note is None
    # A second finalize of a landed, note-less batch changes nothing.
    assert finalize_batch(conn, batch.batch_id, clock=_CLOCK) is False
    conn.close()


def test_finalize_pending_readers_cover_the_terminal_states(tmp_path: Path) -> None:
    """D9's widening (chunk-3 plan): an aborted batch whose close failed
    late carries ``finalize_pending`` and is listed and cleared like a
    landed one — its state is kept, only the note goes."""
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn, prs=(11,))
    conn.execute(
        "UPDATE queue_batch SET state = ?, note = ? WHERE batch_id = ?",
        (BatchState.ABORTED.value, "finalize_pending", batch.batch_id),
    )
    pending = finalize_pending_batches(conn)
    assert [row.batch_id for row in pending] == [batch.batch_id]
    assert finalize_batch(conn, batch.batch_id, clock=_CLOCK) is True
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED  # the state is kept
    assert row.note is None
    assert finalize_pending_batches(conn) == []
    conn.close()


def test_finalize_pending_readers_skip_a_noteless_aborted_batch(tmp_path: Path) -> None:
    """The abort reason is evidence, not a pending close: a terminal
    batch without the ``finalize_pending`` note is never listed and its
    note survives a finalize call."""
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _testing_batch(conn, prs=(11,))
    conn.execute(
        "UPDATE queue_batch SET state = ?, note = ? WHERE batch_id = ?",
        (BatchState.ABORTED.value, "landing_tree_mismatch", batch.batch_id),
    )
    assert finalize_pending_batches(conn) == []
    assert finalize_batch(conn, batch.batch_id, clock=_CLOCK) is False
    row = get_batch(conn, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "landing_tree_mismatch"
    conn.close()


def _waiting(pr: int) -> QueueEntry:
    """A minimal waiting row; red_batch_rule reads only the count."""
    return QueueEntry(
        pr=pr,
        branch="b",
        head_sha="h",
        evidence_run_id=1,
        evidence_started_at=_NOW,
        state=EntryState.WAITING,
        batch_id=None,
        position=None,
        run_id=None,
        attempts=0,
        singleton=False,
        eject_reason=None,
        eject_detail=None,
        enqueued_at=_NOW,
        updated_at=_NOW,
    )


def test_red_batch_rule_and_park_rule_tables() -> None:
    # The split rule (design D7): a red batch of one ejects, more split.
    assert red_batch_rule([_waiting(1)]) is RedOutcome.EJECT
    assert red_batch_rule([_waiting(1), _waiting(2)]) is RedOutcome.SPLIT
    with pytest.raises(Usage):
        red_batch_rule(())
    # The park rule: the abort bound is QUEUE_PARK_ABORT_AT.
    assert park_rule(0) is ParkOutcome.COUNT
    assert park_rule(1) is ParkOutcome.COUNT
    assert park_rule(2) is ParkOutcome.ABORT
    assert park_rule(QUEUE_PARK_ABORT_AT - 1) is ParkOutcome.ABORT
    with pytest.raises(Usage):
        park_rule(-1)


def test_eject_entry_reports_its_change(tmp_path: Path) -> None:
    # The ejection setter of plan §6's table: batched -> ejected with
    # its evidence; a waiting row is a wrong source and changes nothing.
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    _testing_batch(conn, prs=(11,))
    assert eject_entry(conn, 11, reason="conflict", detail="pick failed", clock=_CLOCK) is True
    ejected = get_entry(conn, 11)
    assert ejected is not None
    assert ejected.state is EntryState.EJECTED
    assert ejected.eject_reason == "conflict"
    assert ejected.eject_detail == "pick failed"
    conn.close()


def test_eject_entry_leaving_the_batch_clears_its_assignment(tmp_path: Path) -> None:
    # A member ejected from a batch that goes on without it (chunk-2
    # plan §15): the evidence stays, the assignment goes — the batch's
    # members are then exactly the members still in it.
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _batch_fixture(conn)
    assert (
        eject_entry(
            conn, 11, reason="conflict", detail="pick failed", clock=_CLOCK, leave_batch=True
        )
        is True
    )
    ejected = get_entry(conn, 11)
    assert ejected is not None
    assert ejected.state is EntryState.EJECTED
    assert ejected.eject_reason == "conflict"
    assert ejected.batch_id is None
    assert ejected.position is None
    assert [entry.pr for entry in members_of(conn, batch.batch_id)] == [22]
    conn.close()


def test_renumber_members_follows_the_named_order_for_batched_members_only(
    tmp_path: Path,
) -> None:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    batch = _batch_fixture(conn)  # 11 at position 1, 22 at position 2
    _enqueue(conn, pr=33)  # waiting elsewhere — never a member
    # 11 left at the build: 22 is now first.
    assert renumber_members(conn, batch.batch_id, [22], clock=_CLOCK) == 1
    survivor = get_entry(conn, 22)
    assert survivor is not None
    assert survivor.position == 1
    # A named PR that is not a batched member of this batch moves nothing
    # and is not counted.
    assert renumber_members(conn, batch.batch_id, [22, 33], clock=_CLOCK) == 1
    outsider = get_entry(conn, 33)
    assert outsider is not None
    assert outsider.position is None
    assert outsider.state is EntryState.WAITING
    assert renumber_members(conn, batch.batch_id, [22, 11], clock=_CLOCK) == 2
    positions = {entry.pr: entry.position for entry in members_of(conn, batch.batch_id)}
    assert positions == {22: 1, 11: 2}
    conn.close()


def test_waiting_entries_read_in_readiness_order(tmp_path: Path) -> None:
    # D6's order: enqueued_at, then pr. The first enqueue's place
    # survives a re-activation (the earlier stamp keeps the front).
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    assert waiting_entries(conn) == []
    earlier = _NOW - timedelta(minutes=5)
    for pr in (33, 11):
        _enqueue(conn, pr=pr)
    _enqueue(conn, pr=22, clock=FrozenClock(earlier))  # enqueued first
    # A batched row is not waiting; a re-activated row keeps its place.
    _insert_entry_state(conn, pr=44, state="batched")
    order = [entry.pr for entry in waiting_entries(conn)]
    assert order == [22, 11, 33]
    conn.close()
