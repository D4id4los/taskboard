"""The package gates and the Rust-relevant suite gate (design §13,
stage-1 plan §9, decision D11): the four package-gate commands of the
shared execution model, and the Rust-relevant classification that adds
the workspace suite through ``scripts/run-quality-gates.sh`` — the
wrapper's own flock and preflight floor apply (P2: nothing is
re-implemented; the orchestrator merely runs the wrapper child, whose
run counts as a slot toward the resource cap).

Every gate child is logged as one ``gate.run`` event with argv, cwd
and exit (the pr/watch.py child idiom, D14).
"""

from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path

from harness.clock import Clock
from harness.errors import Tooling
from harness.logstore import EventKind, EventStore, append, make_event
from harness.runner import SubprocessRunner


def package_gate_argv() -> tuple[tuple[str, ...], ...]:
    """Exactly the four commands of the shared execution model
    (dispatch §1 item 7); each runs with ``cwd = harness_dir`` — the
    worktree's ``harness/`` — which the runner carries, not the argv."""
    return (
        ("uv", "run", "ruff", "check", "."),
        ("uv", "run", "ruff", "format", "--check", "."),
        ("uv", "run", "mypy", "."),
        ("uv", "run", "pytest", "."),
    )


def rust_relevant(changed_files: Iterable[str]) -> bool:
    """The Rust-relevant path class of dispatch §1 item 7: a ``.rs``
    file, a root ``Cargo.toml``/``Cargo.lock``, or a ``.cargo/*.toml``.
    A chunk touching any of them additionally gets the workspace suite
    gate."""
    for path in changed_files:
        if path.endswith(".rs"):
            return True
        if path in ("Cargo.toml", "Cargo.lock"):
            return True
        if path.startswith(".cargo/") and path.endswith(".toml"):
            return True
    return False


def rust_gate_argv(worktree: Path) -> tuple[str, ...]:
    """The suite gate: the wrapper script (resolved inside the run's
    worktree — the version-locked copy) with its nextest arguments;
    ``cwd = worktree``."""
    return (
        str(worktree / "scripts" / "run-quality-gates.sh"),
        "cargo",
        "nextest",
        "run",
        "--workspace",
    )


@dataclass(frozen=True)
class GateOutcome:
    """One gate child's recorded outcome."""

    argv: tuple[str, ...]
    cwd: Path
    exit_code: int

    @property
    def command(self) -> str:
        """The gate's command spelling (the evidence row's ``cmd``)."""
        return " ".join(self.argv)

    @property
    def ok(self) -> bool:
        return self.exit_code == 0


def _run_gate(
    runner: SubprocessRunner,
    *,
    argv: tuple[str, ...],
    cwd: Path,
    store: EventStore,
    clock: Clock,
) -> GateOutcome:
    try:
        result = runner.run(argv, cwd=cwd)
    except OSError as error:
        # A gate child that cannot spawn (no ``uv`` on PATH, a missing
        # cwd) is could-not-check — loud Tooling, never a silent green
        # (the stage-1 plan's risk table, design §13's posture).
        raise Tooling("the gate child could not be spawned") from error
    outcome = GateOutcome(argv=argv, cwd=cwd, exit_code=result.returncode)
    append(
        store,
        make_event(
            EventKind.GATE_RUN,
            "harness",
            {"argv": list(argv), "cwd": str(cwd), "returncode": result.returncode},
            clock=clock,
        ),
    )
    return outcome


def run_package_gates(
    runner: SubprocessRunner,
    *,
    harness_dir: Path,
    store: EventStore,
    clock: Clock,
) -> tuple[GateOutcome, ...]:
    """The four package gates in order, each logged (D11)."""
    return tuple(
        _run_gate(runner, argv=argv, cwd=harness_dir, store=store, clock=clock)
        for argv in package_gate_argv()
    )


def run_rust_gate(
    runner: SubprocessRunner,
    *,
    worktree: Path,
    store: EventStore,
    clock: Clock,
) -> GateOutcome:
    """The workspace suite gate through the wrapper (P2); the run
    counts as a slot toward the cap (agent_dispatch §2) — the
    orchestrator schedules it where no agent spawn overlaps."""
    return _run_gate(runner, argv=rust_gate_argv(worktree), cwd=worktree, store=store, clock=clock)
