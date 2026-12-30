"""The gate-status composition (plan §3.10, tests 58-60): both
scripts' documented ``--status`` contract lines, parsed over fakes —
the parser never runs cargo and never acquires a lock."""

from collections.abc import Sequence
from pathlib import Path

import pytest

from harness.errors import Tooling
from harness.gates.status import GateStatus, gate_status, gates_status, parse_gate_status
from harness.runner import FakeResult, FakeRunner, RunResult

_MEMORY_FREE = (
    b"memory-gate: lock is FREE: /repo/.git/memory-gate.lock\n"
    b"memory-gate: MemAvailable 22000 MiB (floor: 8192 MiB)\n"
)
_QUALITY_HELD = (
    b"run-quality-gates: lock is HELD: /repo/.git/quality-gates.lock\n"
    b"  holder info (best effort - the lock itself lives in the kernel):\n"
    b"    pid 123\n"
    b"run-quality-gates: MemAvailable 15000 MiB (floor: 8192 MiB)\n"
    b"  waiting: agent-1\n"
)


def test_parses_memory_gate_status_contract() -> None:
    status = parse_gate_status(_MEMORY_FREE.decode())
    assert status == GateStatus(
        lock="free",
        lock_path="/repo/.git/memory-gate.lock",
        mem_available_mib=22000,
        floor_mib=8192,
        queue_lines=(),
        raw=_MEMORY_FREE.decode(),
    )


def test_parses_held_with_queue_lines() -> None:
    status = parse_gate_status(_QUALITY_HELD.decode())
    assert status.lock == "held"
    assert status.lock_path == "/repo/.git/quality-gates.lock"
    assert status.mem_available_mib == 15000
    assert status.floor_mib == 8192
    # The holder info and the waiting queue pass through verbatim (D10).
    assert status.queue_lines == (
        "  holder info (best effort - the lock itself lives in the kernel):",
        "    pid 123",
        "  waiting: agent-1",
    )


def test_unreadable_mem_is_a_fact_not_a_crash() -> None:
    stdout = (
        "memory-gate: lock is FREE: /p\nmemory-gate: MemAvailable unreadable (floor: 8192 MiB)\n"
    )
    status = parse_gate_status(stdout)
    assert status.mem_available_mib is None
    assert status.floor_mib == 8192


def test_drifted_output_is_tooling() -> None:
    with pytest.raises(Tooling):
        parse_gate_status("something unexpected\n")


def test_composes_both_gates() -> None:
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=_MEMORY_FREE),
            FakeResult(returncode=0, stdout=_QUALITY_HELD),
        ]
    )
    composed = gates_status(Path("/repo"), runner)
    assert set(composed) == {"memory_gate", "quality_gates"}
    assert composed["memory_gate"].lock == "free"
    assert composed["quality_gates"].lock == "held"
    assert [c[:1] for c in runner.calls] == [
        ["/repo/scripts/memory-gate.sh"],
        ["/repo/scripts/run-quality-gates.sh"],
    ]
    for call in runner.calls:
        assert call[1:] == ["--status"]


def test_spawn_failure_is_tooling(tmp_path: Path) -> None:
    """A missing script is could-not-check (exit 5), never a crash."""
    runner = _RaisingRunner()
    with pytest.raises(Tooling):
        gate_status(tmp_path, runner, "memory-gate.sh")


class _RaisingRunner:
    """The RealRunner's spawn-failure shape: a missing executable raises
    OSError from subprocess.run."""

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        raise FileNotFoundError(2, "No such file or directory", "memory-gate.sh")
