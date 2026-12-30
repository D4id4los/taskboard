"""The chunk scheduler (stage-1 chunk-9 plan D1-D3, §5; design §18).

Every behavioural test drives the real ``run_ready_chunks`` loop over a
fully virtual world — the mutable clock stepped only by the
clock-advancing sleeper, the scripted spawner fake, and the fixture
ledger — so no model of the scheduler is tested: the properties' value
is that the loop itself cannot exceed the cap or break the stagger
under any completion order. Typed assertions on the outcome dataclasses
and the recorded launch instants; no sleeps, no wall clock, no network
(gh rides the scripted fake runner).
"""

import json
import shutil
import sqlite3
import uuid
from collections.abc import Callable, Sequence
from datetime import UTC, datetime, timedelta
from itertools import pairwise
from pathlib import Path

import pytest
from fixtures.capturing import ClockAdvancingSleeper, MutableClock
from hypothesis import given
from hypothesis import strategies as st

from harness.config import MAX_LIVE_SESSIONS, SCHEDULER_POLL_SECONDS, STAGGER_SECONDS
from harness.dispatch.ledger import connect, done_chunk_ids, migrate
from harness.dispatch.scheduler import (
    BlockedChunk,
    ChunkExit,
    SchedulerOutcome,
    SchedulerSeams,
    child_argv,
    classify_chunks,
    parse_needs,
    ready_chunks,
    run_ready_chunks,
)
from harness.errors import Usage
from harness.gh.client import GhClient
from harness.logstore import EventStore
from harness.prompts.dispatch_plan import ParsedDispatchPlan, parse_dispatch_plan
from harness.runner import FakeResult, FakeRunner

_NOW = datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC)


def _plan_text(chunks: Sequence[tuple[int, str]]) -> str:
    parts = ["# [Plan] Scheduler fixture\n"]
    for number, branch in chunks:
        parts.append(
            f"## {number}. Chunk {number} — the fixture chunk (`{branch}`, #{2390 + number})\n\n"
            "- **Covers**: the fixture chunk covers nothing real; the loop only needs the"
            " heading, branch and issue number.\n\n"
        )
    return "\n".join(parts)


def _parsed_plan(chunks: Sequence[tuple[int, str]]) -> ParsedDispatchPlan:
    parsed = parse_dispatch_plan(_plan_text(chunks))
    assert isinstance(parsed, ParsedDispatchPlan)
    return parsed


def _branch_rows(*, merged: bool) -> FakeResult:
    """One scripted ``gh pr list --state merged`` read (rows_of's wire
    layout): empty when the branch holds no merged PR — the existence
    fact a ``pr view`` read cannot give without conflating it with a
    broken read."""
    rows = [{"number": 2390}] if merged else []
    return FakeResult(returncode=0, stdout=json.dumps(rows).encode())


def _write_done_row(ledger: sqlite3.Connection, chunk: int, clock: MutableClock) -> None:
    """The spawner's stand-in for the child's own ledger write: a
    ``done`` run row, any plan sha."""
    stamp = clock.now().isoformat()
    ledger.execute(
        "INSERT INTO run (run_id, plan_path, plan_sha256, chunk_id, state, no_merge, "
        "fixup_attempts, created_at, updated_at) "
        "VALUES (?, 'plan.md', 'sha', ?, 'done', 0, 0, ?, ?)",
        (uuid.uuid4().hex, chunk, stamp, stamp),
    )


class _ScriptedHandle:
    """The ChunkRunHandle fake: the exit rides the virtual clock; the
    exit moment fires the spawner's ``on_exit`` hook (the DONE-row
    write that makes dependents ready)."""

    def __init__(
        self,
        *,
        pid: int,
        clock: MutableClock,
        start: datetime,
        duration: int,
        exit_code: int,
        on_exit: Callable[[], None] | None,
    ) -> None:
        self.pid = pid
        self.exited = False
        self._clock = clock
        self._start = start
        self._duration = duration
        self._exit_code = exit_code
        self._on_exit = on_exit

    def poll(self) -> int | None:
        if self.exited:
            return self._exit_code
        if self._clock.now() >= self._start + timedelta(seconds=self._duration):
            self.exited = True
            if self._on_exit is not None:
                self._on_exit()
            return self._exit_code
        return None


class ScriptedRunSpawner:
    """The ChunkRunSpawner fake (stage-1 chunk-9 plan §5): scripted
    per-chunk ``(duration, exit_code)`` pairs on the virtual clock; the
    exit hook writes the chunk's DONE row into the fixture ledger so
    dependents become ready — the random completion orders."""

    def __init__(
        self,
        clock: MutableClock,
        ledger: sqlite3.Connection,
        scripts: dict[int, tuple[int, int]],
    ) -> None:
        self.clock = clock
        self.ledger = ledger
        self.scripts = scripts
        self.argvs: list[list[str]] = []
        self.launches: list[int] = []
        self.launch_instants: list[datetime] = []
        self.live_history: list[int] = []
        self.done_at_launch: list[frozenset[int]] = []
        self._handles: list[_ScriptedHandle] = []
        self._next_pid = 5000

    def spawn(self, argv: list[str]) -> _ScriptedHandle:
        chunk = int(argv[argv.index("--chunk") + 1])
        duration, exit_code = self.scripts[chunk]
        self.argvs.append(list(argv))
        self.launches.append(chunk)
        self.launch_instants.append(self.clock.now())
        self.done_at_launch.append(done_chunk_ids(self.ledger))
        self.live_history.append(sum(1 for handle in self._handles if not handle.exited) + 1)
        self._next_pid += 1

        def on_exit() -> None:
            _write_done_row(self.ledger, chunk, self.clock)

        handle = _ScriptedHandle(
            pid=self._next_pid,
            clock=self.clock,
            start=self.clock.now(),
            duration=duration,
            exit_code=exit_code,
            on_exit=on_exit if exit_code == 0 else None,
        )
        self._handles.append(handle)
        return handle


class _World:
    """The scheduler's virtual test world over one throwaway directory."""

    def __init__(
        self,
        root: Path,
        *,
        chunks: Sequence[tuple[int, str]],
        scripts: dict[int, tuple[int, int]],
        pulls: Sequence[FakeResult],
    ) -> None:
        self.root = root
        self.ledger = connect(root / "ledger.db")
        migrate(self.ledger)
        self.clock = MutableClock(_NOW)
        self.sleeper = ClockAdvancingSleeper(self.clock)
        self.runner = FakeRunner(list(pulls))
        client = GhClient(
            runner=self.runner, clock=self.clock, sleeper=self.sleeper, store=EventStore(home=root)
        )
        self.spawner = ScriptedRunSpawner(self.clock, self.ledger, scripts)
        self.plan_path = root / "dispatch-plan.md"
        self.plan_path.write_text(_plan_text(chunks), encoding="utf-8")
        self.seams = SchedulerSeams(
            client=client,
            ledger=self.ledger,
            clock=self.clock,
            sleeper=self.sleeper,
            spawner=self.spawner,
            python="python",
        )

    def run(
        self,
        *,
        needs: Sequence[str],
        max_parallel: int,
        no_merge: bool = False,
        milestone: str | None = None,
    ) -> SchedulerOutcome:
        return run_ready_chunks(
            self.seams,
            plan_path=self.plan_path,
            needs=needs,
            max_parallel=max_parallel,
            no_merge=no_merge,
            milestone=milestone,
        )


# --- pure functions (T1, T4-T6, T8) ---


def test_parse_needs_rows() -> None:
    assert parse_needs(("9=8", "10=2,5")) == {9: frozenset({8}), 10: frozenset({2, 5})}
    for row in ("9", "9=", "=8", "9=x", "9=9", "9=8,,7"):
        with pytest.raises(Usage):
            parse_needs((row,))


def test_classify_chunks_deps_done_in_ledger() -> None:
    parsed = _parsed_plan(
        (
            (8, "dx/harness-dispatch"),
            (9, "dx/harness-scheduling-status"),
            (11, "dx/harness-cutover"),
        )
    )
    plan = classify_chunks(
        parsed,
        {9: frozenset({8}), 11: frozenset({9})},
        done_ids=frozenset({8}),
        live_ids=frozenset(),
        merged_branches=frozenset(),
    )
    assert plan.eligible == (9,)
    assert plan.landed == (8,)
    assert plan.blocked == (BlockedChunk(chunk=11, deps=frozenset({9})),)
    assert plan.active == ()


def test_classify_chunks_merged_pr_satisfies() -> None:
    parsed = _parsed_plan(((2, "dx/harness-git-utils"), (10, "dx/harness-git-utils-facts")))
    plan = classify_chunks(
        parsed,
        {10: frozenset({2})},
        done_ids=frozenset(),
        live_ids=frozenset(),
        merged_branches=frozenset({"dx/harness-git-utils"}),
    )
    # The dep's MERGED PR satisfies the row; the dep chunk itself is
    # landed by the same fact (never relaunched).
    assert plan.eligible == (10,)
    assert plan.landed == (2,)
    assert plan.blocked == ()


def test_classify_chunks_active_run_not_eligible() -> None:
    parsed = _parsed_plan(((9, "dx/harness-scheduling-status"),))
    plan = classify_chunks(
        parsed,
        {},
        done_ids=frozenset(),
        live_ids=frozenset({9}),
        merged_branches=frozenset(),
    )
    assert plan.active == (9,)
    assert plan.eligible == ()
    assert plan.landed == ()
    assert plan.blocked == ()


def test_child_argv_spelling() -> None:
    plan = Path("/var/tmp/taskboard-harness/dispatch-plan.md")
    assert child_argv("py", plan, 9, no_merge=True, milestone="m") == [
        "py",
        "-m",
        "harness.cli",
        "dispatch",
        "run",
        "--plan",
        str(plan),
        "--chunk",
        "9",
        "--no-merge",
        "--milestone",
        "m",
    ]
    bare = child_argv("py", plan, 10, no_merge=False, milestone=None)
    assert "--no-merge" not in bare
    assert "--milestone" not in bare
    assert bare[:6] == ["py", "-m", "harness.cli", "dispatch", "run", "--plan"]


# --- the gathering seam (T7) ---


def test_ready_chunks_reads_ledger_and_gh(tmp_path: Path) -> None:
    chunks = (
        (8, "dx/harness-dispatch"),
        (9, "dx/harness-scheduling-status"),
        (2, "dx/harness-git-utils"),
        (11, "dx/harness-cutover"),
    )
    world = _World(
        tmp_path,
        chunks=chunks,
        scripts={},
        pulls=(
            # One list read per chunk without a DONE row, in ascending
            # chunk order (2, 9, 11): 2 merged, 9 and 11 not. The done
            # chunk (8) is never read.
            _branch_rows(merged=True),
            _branch_rows(merged=False),
            _branch_rows(merged=False),
        ),
    )
    _write_done_row(world.ledger, 8, world.clock)
    plan = ready_chunks(
        world.seams,
        _parsed_plan(chunks),
        {9: frozenset({8}), 11: frozenset({9, 2})},
    )
    assert plan.eligible == (9,)
    assert plan.landed == (2, 8)
    assert plan.blocked == (BlockedChunk(chunk=11, deps=frozenset({9})),)
    assert plan.active == ()
    assert len(world.runner.calls) == 3


# --- the loop (T9-T13) ---


def test_scheduler_launches_ready_chunks_and_reports(tmp_path: Path) -> None:
    world = _World(
        tmp_path,
        chunks=((8, "dx/a"), (9, "dx/b")),
        scripts={8: (1, 0), 9: (1, 0)},
        pulls=(_branch_rows(merged=False), _branch_rows(merged=False)),
    )
    outcome = world.run(needs=(), max_parallel=2)
    assert outcome.started == (ChunkExit(chunk=8, exit_code=0), ChunkExit(chunk=9, exit_code=0))
    assert outcome.failed == ()
    assert outcome.landed == ()
    assert outcome.active == ()
    assert outcome.blocked == ()


def test_scheduler_child_failure_is_exit_one(tmp_path: Path) -> None:
    world = _World(
        tmp_path, chunks=((8, "dx/a"),), scripts={8: (1, 1)}, pulls=(_branch_rows(merged=False),)
    )
    outcome = world.run(needs=(), max_parallel=2)
    assert outcome.started == (ChunkExit(chunk=8, exit_code=1),)
    assert outcome.failed == (8,)


def test_scheduler_staggers_consecutive_launches(tmp_path: Path) -> None:
    world = _World(
        tmp_path,
        chunks=((8, "dx/a"), (9, "dx/b")),
        scripts={8: (60, 0), 9: (0, 0)},
        pulls=(_branch_rows(merged=False), _branch_rows(merged=False)),
    )
    outcome = world.run(needs=(), max_parallel=2)
    first, second = world.spawner.launch_instants
    assert (second - first).total_seconds() >= STAGGER_SECONDS
    # The one wait between the launches is the exact remaining mark to
    # the stagger boundary — never a fractional under-wait.
    assert world.sleeper.requested == [float(STAGGER_SECONDS)]
    assert outcome.started == (ChunkExit(chunk=8, exit_code=0), ChunkExit(chunk=9, exit_code=0))


def test_scheduler_reap_then_launch_dependent(tmp_path: Path) -> None:
    world = _World(
        tmp_path,
        chunks=((9, "dx/a"), (11, "dx/b")),
        scripts={9: (60, 0), 11: (0, 0)},
        # The entry reads, ascending: chunks 9 and 11 hold no merged PR.
        pulls=(_branch_rows(merged=False), _branch_rows(merged=False)),
    )
    outcome = world.run(needs=("11=9",), max_parallel=2)
    assert outcome.started == (ChunkExit(chunk=9, exit_code=0), ChunkExit(chunk=11, exit_code=0))
    # The dependent was blocked at entry (the snapshot is the entry
    # state) and launched once its dep's DONE row landed.
    assert outcome.blocked == (BlockedChunk(chunk=11, deps=frozenset({9})),)
    assert world.sleeper.requested == [
        float(SCHEDULER_POLL_SECONDS),
        float(SCHEDULER_POLL_SECONDS),
        120.0,
    ]


def test_scheduler_nothing_ready_refuses(tmp_path: Path) -> None:
    world = _World(
        tmp_path,
        chunks=((8, "dx/a"), (9, "dx/b")),
        scripts={},
        pulls=(_branch_rows(merged=False), _branch_rows(merged=False)),
    )
    outcome = world.run(needs=("9=8", "8=9"), max_parallel=2)
    assert outcome.started == ()
    assert outcome.blocked == (
        BlockedChunk(chunk=8, deps=frozenset({9})),
        BlockedChunk(chunk=9, deps=frozenset({8})),
    )
    assert outcome.landed == ()
    assert outcome.active == ()
    assert outcome.failed == ()


def test_scheduler_never_relaunches_own_merged_pr(tmp_path: Path) -> None:
    # D2's landed rule covers the chunk itself: a chunk whose PR is
    # merged and whose DONE row is missing (the fresh-ledger cover) is
    # landed — never relaunched — even when no needs row names it.
    world = _World(
        tmp_path,
        chunks=((9, "dx/nine"), (11, "dx/eleven")),
        scripts={11: (0, 0)},
        # The entry reads, ascending: 9's PR is merged, 11's is not.
        pulls=(_branch_rows(merged=True), _branch_rows(merged=False)),
    )
    outcome = world.run(needs=("11=9",), max_parallel=2)
    assert world.spawner.launches == [11]
    assert outcome.landed == (9,)
    assert outcome.started == (ChunkExit(chunk=11, exit_code=0),)


# --- the two properties (stage-1 chunk-9 plan §5) ---


def _chain_world(root: Path, durations: Sequence[int]) -> _World:
    """The chain world: chunks 1..n, needs k→k-1, one scripted duration
    per chunk — readiness unblocks in chunk order as children complete
    (the random completion orders ride the drawn durations). No chunk
    holds a DONE row or a merged PR at entry, so every chunk is read
    once, ascending."""
    chunks = tuple((n, f"dx/fixture-{n}") for n in range(1, len(durations) + 1))
    scripts = {
        number: (duration, 0)
        for number, duration in zip(range(1, len(durations) + 1), durations, strict=True)
    }
    pulls = tuple(_branch_rows(merged=False) for _ in durations)
    return _World(root, chunks=chunks, scripts=scripts, pulls=pulls)


@given(
    durations=st.lists(st.integers(min_value=1, max_value=1800), min_size=3, max_size=8),
    max_parallel=st.integers(min_value=1, max_value=MAX_LIVE_SESSIONS),
)
def test_scheduler_cap_property(
    durations: list[int], max_parallel: int, tmp_path_factory: pytest.TempPathFactory
) -> None:
    root = tmp_path_factory.mktemp("scheduler-cap")
    try:
        world = _chain_world(root, durations)
        needs = tuple(f"{k}={k - 1}" for k in range(2, len(durations) + 1))
        outcome = world.run(needs=needs, max_parallel=max_parallel)
        # Non-vacuity: every drawn chunk launches (a scheduler that
        # never launches fails here — min_size 3 guarantees three).
        assert len(world.spawner.launches) == len(durations)
        assert max(world.spawner.live_history) <= max_parallel
        assert max(world.spawner.live_history) <= MAX_LIVE_SESSIONS
        # Every launch's chunk had all its chain deps DONE in the
        # ledger at its launch instant.
        for chunk, done_snapshot in zip(
            world.spawner.launches, world.spawner.done_at_launch, strict=True
        ):
            deps = frozenset({chunk - 1}) if chunk > 1 else frozenset()
            assert deps <= done_snapshot
        assert outcome.failed == ()
    finally:
        shutil.rmtree(root, ignore_errors=True)


@given(
    durations=st.lists(st.integers(min_value=1, max_value=1800), min_size=2, max_size=6),
    max_parallel=st.integers(min_value=2, max_value=MAX_LIVE_SESSIONS),
)
def test_scheduler_stagger_property(
    durations: list[int], max_parallel: int, tmp_path_factory: pytest.TempPathFactory
) -> None:
    root = tmp_path_factory.mktemp("scheduler-stagger")
    try:
        world = _chain_world(root, durations)
        needs = tuple(f"{k}={k - 1}" for k in range(2, len(durations) + 1))
        world.run(needs=needs, max_parallel=max_parallel)
        instants = world.spawner.launch_instants
        assert all(
            (later - earlier).total_seconds() >= STAGGER_SECONDS
            for earlier, later in pairwise(instants)
        )
        # Every wait is a whole number of seconds — the exact remaining
        # mark (T11/T12 pin both shapes), never a fractional under-wait
        # or a zero-spin.
        assert all(
            seconds > 0 and float(seconds).is_integer() for seconds in world.sleeper.requested
        )
    finally:
        shutil.rmtree(root, ignore_errors=True)
