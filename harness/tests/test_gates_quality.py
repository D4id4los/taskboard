"""The package gates and the Rust-relevant suite gate
(stage-1 plan §9, §13 phase E; design §13).

The argv shapes are data pinned by tests; the gate children ride the
injected runner (the fakes script the exits, the recording fixture
shows the cwds). A gate run logs one ``gate.run`` event with argv, cwd
and exit.
"""

from datetime import UTC, datetime
from pathlib import Path

from harness.clock import FrozenClock
from harness.gates.quality import (
    GateOutcome,
    package_gate_argv,
    run_package_gates,
    run_rust_gate,
    rust_gate_argv,
    rust_relevant,
)
from harness.logstore import EventKind, EventStore, show_events
from harness.runner import FakeResult, FakeRunner

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))
_WORKTREE = Path("/wt/taskboard-WT-dx-harness-dispatch")


def test_package_gate_argv_is_the_four_commands() -> None:
    harness_dir = _WORKTREE / "harness"
    argvs = package_gate_argv(harness_dir)
    assert argvs == (
        ("uv", "run", "ruff", "check", "."),
        ("uv", "run", "ruff", "format", "--check", "."),
        ("uv", "run", "mypy", "."),
        ("uv", "run", "pytest", "."),
    )


def test_rust_relevant_classification() -> None:
    assert rust_relevant(["crates/app/src/main.rs"])
    assert rust_relevant(["Cargo.toml"])
    assert rust_relevant(["Cargo.lock"])
    assert rust_relevant([".cargo/config.toml"])
    assert rust_relevant(["docs/x.rs.txt", "Cargo.lock"])
    assert not rust_relevant(["docs/x.rs.txt"])
    assert not rust_relevant(["harness/src/main.py"])
    assert not rust_relevant([])


def test_rust_gate_argv_wraps_the_script() -> None:
    argv = rust_gate_argv(_WORKTREE)
    assert argv == (
        str(_WORKTREE / "scripts" / "run-quality-gates.sh"),
        "cargo",
        "nextest",
        "run",
        "--workspace",
    )


def test_run_package_gates_records_children_and_events(tmp_path: Path) -> None:
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b""),
            FakeResult(returncode=0, stdout=b""),
            FakeResult(returncode=0, stdout=b""),
            FakeResult(returncode=0, stdout=b"4 passed"),
        ]
    )
    harness_dir = _WORKTREE / "harness"
    outcomes = run_package_gates(
        runner,
        harness_dir=harness_dir,
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    # The four children in order, each with cwd = the worktree's harness/.
    assert runner.calls == [list(argv) for argv in package_gate_argv(harness_dir)]
    assert runner.cwds == [harness_dir] * 4
    assert all(isinstance(outcome, GateOutcome) for outcome in outcomes)
    assert all(outcome.exit_code == 0 for outcome in outcomes)
    events = show_events(tmp_path)
    assert [event.kind for event in events] == [EventKind.GATE_RUN] * 4
    assert events[0].data["cwd"] == str(harness_dir)


def test_run_rust_gate_wraps_and_records(tmp_path: Path) -> None:
    runner = FakeRunner([FakeResult(returncode=0, stdout=b"")])
    outcome = run_rust_gate(
        runner,
        worktree=_WORKTREE,
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert outcome.exit_code == 0
    assert runner.calls[0] == list(rust_gate_argv(_WORKTREE))
    assert runner.cwds[0] == _WORKTREE
    events = show_events(tmp_path)
    assert len(events) == 1
    assert events[0].kind is EventKind.GATE_RUN
