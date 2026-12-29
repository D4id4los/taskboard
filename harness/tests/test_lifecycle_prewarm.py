"""The prewarm verb (plan §3.7, tests 41-45): recorded, never executed.

The gate run is scripted via FakeResult values; the clock advances
through the ClockAdvancingRunner fixture — no sleeps, no wall clock.
"""

from datetime import UTC, datetime, timedelta
from pathlib import Path

from fixtures.capturing import ClockAdvancingRunner, MutableClock
from fixtures.git_repo import make_repo_pair

from harness.clock import FrozenClock
from harness.logstore import EventStore
from harness.runner import FakeResult
from harness.worktrees.lifecycle import AlreadyWarm, BuildFailed, GateTimeout, Warmed, prewarm

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))


def _target(tmp_path: Path, slug: str = "feature-x") -> Path:
    """The slug dir the helper resolves for branch feature-x."""
    target = tmp_path / "targets" / slug
    target.mkdir(parents=True)
    return target


def _helper_stdout(tmp_path: Path) -> bytes:
    """What the real helper prints for branch feature-x under the test's
    target root (the scripted fake replays it verbatim)."""
    return f"{tmp_path / 'targets' / 'feature-x'}\n".encode()


def _prewarm(
    tmp_path: Path, runner: ClockAdvancingRunner, clock: MutableClock
) -> tuple[Warmed | AlreadyWarm | GateTimeout | BuildFailed, Path]:
    _upstream, main = make_repo_pair(tmp_path)
    return prewarm(
        main.resolve(),
        "feature-x",
        runner=runner,
        clock=clock,
        store=EventStore(home=tmp_path / "home"),
        target_env={"TASKBOARD_TARGET_ROOT": str(tmp_path / "targets")},
    ), main


def test_prewarm_argv_env_is_the_law_spelling(tmp_path: Path) -> None:
    clock = MutableClock(_NOW.now())
    runner = ClockAdvancingRunner(
        [FakeResult(returncode=0, stdout=_helper_stdout(tmp_path)), FakeResult(returncode=0)],
        clock,
        timedelta(seconds=0),
    )
    outcome, main = _prewarm(tmp_path, runner, clock)
    assert outcome == Warmed(seconds=0.0)
    # The gate call is the law's exact spelling (acceptance item 4): one
    # env delta on the env(1) prefix, the rest of the environment
    # inherited. The helper read precedes it (D14).
    assert runner.calls[1] == [
        "env",
        f"CARGO_TARGET_DIR={tmp_path / 'targets' / 'feature-x'}",
        str(main.resolve() / "scripts" / "memory-gate.sh"),
        "cargo",
        "nextest",
        "run",
        "--workspace",
        "--no-run",
    ]
    assert runner.calls[0][-2:] == ["--print-only", "feature-x"]


def test_already_warm_short_circuits_without_gate_run(tmp_path: Path) -> None:
    clock = MutableClock(_NOW.now())
    runner = ClockAdvancingRunner(
        [FakeResult(returncode=0, stdout=_helper_stdout(tmp_path))], clock, timedelta(seconds=0)
    )
    target = _target(tmp_path)
    (target / "debug" / ".fingerprint").mkdir(parents=True)
    (target / "debug" / ".fingerprint" / "m").write_text("x", encoding="utf-8")
    outcome, _main = _prewarm(tmp_path, runner, clock)
    assert isinstance(outcome, AlreadyWarm)
    assert not any("memory-gate.sh" in c for c in runner.calls)  # zero gate runs


def test_warmed_carries_elapsed_seconds(tmp_path: Path) -> None:
    clock = MutableClock(_NOW.now())
    runner = ClockAdvancingRunner(
        [FakeResult(returncode=0, stdout=_helper_stdout(tmp_path)), FakeResult(returncode=0)],
        clock,
        timedelta(seconds=5),
    )
    outcome, _main = _prewarm(tmp_path, runner, clock)
    assert outcome == Warmed(seconds=5.0)


def test_build_failed_is_typed_with_exit_one(tmp_path: Path) -> None:
    clock = MutableClock(_NOW.now())
    runner = ClockAdvancingRunner(
        [
            FakeResult(returncode=0, stdout=_helper_stdout(tmp_path)),
            FakeResult(returncode=1, stdout=b"error: build failed", stderr=b"boom"),
        ],
        clock,
        timedelta(seconds=0),
    )
    outcome, _main = _prewarm(tmp_path, runner, clock)
    assert isinstance(outcome, BuildFailed)
    assert outcome.output != ""  # the child's streams ride the outcome (D8)


def test_budget_exceeded_is_gate_timeout_exit_two(tmp_path: Path) -> None:
    clock = MutableClock(_NOW.now())
    runner = ClockAdvancingRunner(
        [FakeResult(returncode=0, stdout=_helper_stdout(tmp_path)), FakeResult(returncode=0)],
        clock,
        timedelta(hours=2),  # way past the 3600s budget
    )
    outcome, _main = _prewarm(tmp_path, runner, clock)
    assert outcome == GateTimeout(elapsed=7200.0)
    # The gate.run event is the warm-mark record (D8): argv, exit,
    # seconds, warm_before — asserted as structure, not text.
    store = EventStore(home=tmp_path / "home")
    from harness.logstore import EventKind, show_events

    events = show_events(store.home)
    assert [event.kind for event in events] == [EventKind.GATE_RUN]
    payload = events[0].data
    assert payload["exit"] == 0
    assert payload["warm_before"] is False
    assert payload["seconds"] == 7200.0
    assert "argv" in payload
