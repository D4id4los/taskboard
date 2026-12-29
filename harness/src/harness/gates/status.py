"""The gate-status composition (design §9, D10): both gate scripts'
``--status`` documents parsed into typed statuses and composed.

The parser pins the scripts' documented machine-readable contract — the
``lock is FREE|HELD:`` lines (memory-gate.sh:389-391,
run-quality-gates.sh:352-354) and the ``MemAvailable N MiB (floor: M
MiB)`` lines (memory-gate.sh:414-416, run-quality-gates.sh:377-379);
the holder block and the waiting queue pass through verbatim. A status
query never refuses (the parity law both scripts state) and never
acquires either lock; a spawn failure is could-not-check (exit 5).
"""

import re
from dataclasses import dataclass
from pathlib import Path
from typing import Literal

from harness.errors import Tooling
from harness.runner import SubprocessRunner

_LOCK_LINE = re.compile(r"lock is (FREE|HELD): (.+)$")
_MEM_LINE = re.compile(r"MemAvailable (\d+) MiB \(floor: (\d+) MiB\)")
_MEM_UNREADABLE = re.compile(r"MemAvailable unreadable \(floor: (\d+) MiB\)")


@dataclass(frozen=True)
class GateStatus:
    """One gate script's parsed ``--status`` document."""

    lock: Literal["free", "held"]
    lock_path: str | None
    mem_available_mib: int | None
    floor_mib: int | None
    queue_lines: tuple[str, ...]
    raw: str


def parse_gate_status(stdout: str) -> GateStatus:
    """Parse the contract lines; anything else is the verbatim queue
    block (D10). Output without a lock line is producer drift — loud
    Tooling, never a guessed status."""
    lock: Literal["free", "held"] | None = None
    lock_path: str | None = None
    mem_available: int | None = None
    floor: int | None = None
    queue: list[str] = []
    for line in stdout.splitlines():
        lock_match = _LOCK_LINE.search(line)
        if lock_match is not None and lock is None:
            parsed = lock_match.group(1).lower()
            if parsed == "free":
                lock = "free"
            elif parsed == "held":
                lock = "held"
            lock_path = lock_match.group(2).strip()
            continue
        mem_match = _MEM_LINE.search(line)
        if mem_match is not None and mem_available is None and floor is None:
            mem_available = int(mem_match.group(1))
            floor = int(mem_match.group(2))
            continue
        unreadable = _MEM_UNREADABLE.search(line)
        if unreadable is not None and floor is None:
            floor = int(unreadable.group(1))
            continue
        queue.append(line)
    if lock is None:
        raise Tooling("gate --status stdout carried no machine-readable lock line")
    return GateStatus(
        lock=lock,
        lock_path=lock_path,
        mem_available_mib=mem_available,
        floor_mib=floor,
        queue_lines=tuple(queue),
        raw=stdout,
    )


def gate_status(main_checkout: Path, runner: SubprocessRunner, script: str) -> GateStatus:
    """Run one gate script's ``--status`` from the resolved main
    checkout; a status query never refuses and never runs cargo."""
    try:
        result = runner.run([str(main_checkout.resolve() / "scripts" / script), "--status"])
    except OSError as error:
        raise Tooling("the gate script could not be spawned") from error
    if result.returncode != 0:
        raise Tooling("gate --status exited nonzero")
    return parse_gate_status(result.stdout.decode(errors="replace"))


def gates_status(main_checkout: Path, runner: SubprocessRunner) -> dict[str, GateStatus]:
    """Both gates' statuses, composed (D10): exit 0 always — a status
    query is a report, whatever the reading."""
    return {
        "memory_gate": gate_status(main_checkout, runner, "memory-gate.sh"),
        "quality_gates": gate_status(main_checkout, runner, "run-quality-gates.sh"),
    }
