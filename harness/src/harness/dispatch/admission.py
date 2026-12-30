"""The admission check (design §13, stage-1 plan §7, decision D7).

``check_admission`` is one pass over the injected sources — the doctor
seam, ``MemAvailable``, the ledger's live stage sessions plus the
suite's gate slot, and the stagger clock — returning the wait-class
refusals as typed data or raising the fail-class errors. ``wait_for_admission``
is the orchestrator's loop (P3: the harness may wait; it never asks an
agent to): only wait-class refusals sleep, through the injected
sleeper, until the sources admit or the deadline crosses (the typed
:class:`AdmissionTimeout`; ``resume`` re-enters admission — resumable,
never sticky).

Wait classes: the memory floor, the live-session cap, the stagger.
Fail classes: the doctor (fails the run before anything is created),
an unreadable meminfo (could-not-check), the deadline.
"""

from __future__ import annotations

import sqlite3
from dataclasses import dataclass
from datetime import datetime, timedelta
from pathlib import Path

from harness.clock import Clock
from harness.config import (
    ADMISSION_POLL_SECONDS,
    ADMISSION_WAIT_SECONDS,
    MAX_LIVE_SESSIONS,
    MEMORY_FLOOR_MIB,
    STAGGER_SECONDS,
)
from harness.dispatch.ledger import live_stage_runs
from harness.errors import ExitCode, HarnessError, Tooling
from harness.gates.status import gate_status
from harness.runner import SubprocessRunner
from harness.sleep import Sleeper
from harness.worktrees.doctor import check as doctor_check

#: The meminfo line the floor reads (the kernel's fixed spelling).
_MEMINFO_KEY = "MemAvailable:"


class MemInfoUnreadable(Tooling):
    """``MemAvailable`` could not be read — could-not-check, fail-safe."""

    def __init__(self, meminfo_path: Path) -> None:
        super().__init__("MemAvailable unreadable")
        self.meminfo_path = meminfo_path

    def detail(self) -> dict[str, object]:
        return {"meminfo_path": str(self.meminfo_path)}


class AdmissionTimeout(HarnessError):
    """The wait loop's deadline crossed with refusals standing (exit 2:
    neither admitted nor refused — ``resume`` re-enters admission)."""

    exit_code = ExitCode.PENDING

    def __init__(self, refusals: tuple[object, ...]) -> None:
        super().__init__("admission deadline crossed")
        self.refusals = refusals

    def detail(self) -> dict[str, object]:
        return {"refusals": [type(r).__name__ for r in self.refusals]}


@dataclass(frozen=True)
class MemoryFloor:
    """``MemAvailable`` below the floor — the orchestrator waits."""

    available_mib: int
    floor_mib: int


@dataclass(frozen=True)
class CapExceeded:
    """Live sessions (plus the suite's slot) at the cap — waits."""

    live: int
    cap: int


@dataclass(frozen=True)
class StaggerUnmet:
    """A live session started less than the stagger ago — waits, the
    sleep running exactly to the ``last_start + stagger`` mark when it
    is the only unmet condition."""

    wait_seconds: float


WaitRefusal = MemoryFloor | CapExceeded | StaggerUnmet


@dataclass(frozen=True)
class AdmissionReport:
    """One pass's wait-class refusals (empty = admitted)."""

    refusals: tuple[WaitRefusal, ...] = ()


def mem_available_mib(meminfo_path: Path) -> int:
    """Parse ``MemAvailable:`` (kB) into MiB; a missing key or file is
    the typed could-not-check — never a guessed reading."""
    try:
        text = meminfo_path.read_text(encoding="utf-8")
    except OSError as error:
        raise MemInfoUnreadable(meminfo_path) from error
    for line in text.splitlines():
        if line.startswith(_MEMINFO_KEY):
            fields = line.split()
            if len(fields) >= 2 and fields[1].isdigit():
                return int(fields[1]) // 1024
            break
    raise MemInfoUnreadable(meminfo_path)


def _suite_slot_held(main_checkout: Path, runner: SubprocessRunner) -> bool:
    """The dispatcher's own suite run counts as ONE slot (agent_dispatch
    §2). An unreadable gate status counts as held — fail-safe: the cap
    then waits, never over-admits."""
    try:
        return gate_status(main_checkout, runner, "run-quality-gates.sh").lock == "held"
    except Tooling:
        return True


def check_admission(
    conn: sqlite3.Connection,
    *,
    clock: Clock,
    main_checkout: Path,
    runner: SubprocessRunner,
    scratch_dir: Path,
    meminfo_path: Path,
    proc_root: Path,
    floor_mib: int = MEMORY_FLOOR_MIB,
    cap: int = MAX_LIVE_SESSIONS,
    stagger_seconds: int = STAGGER_SECONDS,
) -> AdmissionReport:
    """One admission pass. Raises the fail classes (the doctor's
    ``DoctorFloor`` through the seam; :class:`MemInfoUnreadable`);
    returns the wait classes."""
    # The doctor first: a nonzero exit refuses before anything is
    # created (design §13) — the seam raises the typed DoctorFloor.
    doctor_check(main_checkout, runner, scratch_dir)
    refusals: list[WaitRefusal] = []
    available = mem_available_mib(meminfo_path)
    if available < floor_mib:
        refusals.append(MemoryFloor(available_mib=available, floor_mib=floor_mib))
    live = live_stage_runs(conn, proc_root=proc_root)
    live_count = len(live) + (1 if _suite_slot_held(main_checkout, runner) else 0)
    if live_count >= cap:
        refusals.append(CapExceeded(live=live_count, cap=cap))
    if live:
        last_start = max(datetime.fromisoformat(row.started_at) for row in live)
        remaining = stagger_seconds - (clock.now() - last_start).total_seconds()
        if remaining > 0:
            refusals.append(StaggerUnmet(wait_seconds=remaining))
    return AdmissionReport(refusals=tuple(refusals))


def _sleep_for(refusals: tuple[WaitRefusal, ...], poll_seconds: int) -> float:
    """The stagger-only wait sleeps exactly to the 180 s mark (the
    plan's pinned acceptance); otherwise the poll interval, never past
    an unmet stagger."""
    stagger = next((r for r in refusals if isinstance(r, StaggerUnmet)), None)
    if stagger is not None and len(refusals) == 1:
        return stagger.wait_seconds
    if stagger is not None:
        return min(stagger.wait_seconds, float(poll_seconds))
    return float(poll_seconds)


def wait_for_admission(
    conn: sqlite3.Connection,
    *,
    clock: Clock,
    sleeper: Sleeper,
    main_checkout: Path,
    runner: SubprocessRunner,
    scratch_dir: Path,
    meminfo_path: Path,
    proc_root: Path,
    floor_mib: int = MEMORY_FLOOR_MIB,
    cap: int = MAX_LIVE_SESSIONS,
    stagger_seconds: int = STAGGER_SECONDS,
    poll_seconds: int = ADMISSION_POLL_SECONDS,
    wait_seconds: int = ADMISSION_WAIT_SECONDS,
) -> None:
    """The wait loop (P3): check, sleep through the injected sleeper,
    re-check, until the sources admit or the deadline crosses."""
    deadline = clock.now() + timedelta(seconds=wait_seconds)
    while True:
        report = check_admission(
            conn,
            clock=clock,
            main_checkout=main_checkout,
            runner=runner,
            scratch_dir=scratch_dir,
            meminfo_path=meminfo_path,
            proc_root=proc_root,
            floor_mib=floor_mib,
            cap=cap,
            stagger_seconds=stagger_seconds,
        )
        if not report.refusals:
            return
        if clock.now() >= deadline:
            raise AdmissionTimeout(report.refusals)
        sleeper.sleep(_sleep_for(report.refusals, poll_seconds))
