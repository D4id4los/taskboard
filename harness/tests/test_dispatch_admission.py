"""The admission check and its wait loop (stage-1 plan §7, §13 phase C;
design §13).

Data sources are injected: the doctor seam, a fake ``/proc/meminfo``,
the ledger's live sessions over a fake proc tree, and the quality-gate
suite slot read from a fake ``run-quality-gates.sh``. Waits ride a
sleeper that advances a mutable clock — the ``tokio::time::advance``
analogue; nothing sleeps for real and no wall clock is read.
"""

import sqlite3
from collections.abc import Callable, Iterator
from datetime import UTC, datetime, timedelta
from pathlib import Path
from typing import TypedDict

import pytest
from fixtures.capturing import MutableClock
from fixtures.git_repo import make_repo_pair

from harness.clock import FrozenClock
from harness.config import MAX_LIVE_SESSIONS, MEMORY_FLOOR_MIB, STAGGER_SECONDS
from harness.dispatch.admission import (
    AdmissionTimeout,
    CapExceeded,
    MemInfoUnreadable,
    MemoryFloor,
    StaggerUnmet,
    check_admission,
    wait_for_admission,
)
from harness.dispatch.ledger import connect, migrate, record_spawn
from harness.errors import Refused
from harness.gates.status import gate_status
from harness.runner import RealRunner

_BOOT = "boot-a"

_ABOVE_FLOOR = "MemAvailable:       16777216 kB\n"  # 16384 MiB
_BELOW_FLOOR = "MemAvailable:        2048000 kB\n"  # 2000 MiB


class TickingSleeper:
    """The recording sleeper that advances the mutable clock by exactly
    the requested wait — the deterministic stand-in for real time."""

    def __init__(self, clock: MutableClock) -> None:
        self.clock = clock
        self.requested: list[float] = []
        self.on_sleep: Callable[[], object] | None = None

    def sleep(self, seconds: float) -> None:
        self.requested.append(seconds)
        if self.on_sleep is not None:
            self.on_sleep()
        self.clock.tick(timedelta(seconds=seconds))


class FakeProc:
    """A fake proc tree with mutable liveness: ``make_live`` plants a
    pid's stat entry, ``kill`` removes it (the identity dies)."""

    def __init__(self, root: Path, boot_id: str = _BOOT) -> None:
        self.root = root
        (root / "sys" / "kernel" / "random").mkdir(parents=True, exist_ok=True)
        (root / "sys" / "kernel" / "random" / "boot_id").write_text(boot_id + "\n")

    def make_live(self, pid: int, startticks: int) -> None:
        pid_dir = self.root / str(pid)
        pid_dir.mkdir(exist_ok=True)
        fields = " ".join(str(i) for i in range(3, 22))
        (pid_dir / "stat").write_text(f"{pid} (agent) {fields} {startticks} 0 0\n")

    def kill(self, pid: int) -> None:
        (self.root / str(pid) / "stat").unlink(missing_ok=True)


@pytest.fixture
def ledger(tmp_path: Path) -> Iterator[sqlite3.Connection]:
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    yield conn
    conn.close()


@pytest.fixture
def repo_pair(tmp_path: Path) -> tuple[Path, Path]:
    return make_repo_pair(tmp_path, doctor_exit=0)


@pytest.fixture
def suite_script(tmp_path: Path, repo_pair: tuple[Path, Path]) -> Path:
    """The fake ``run-quality-gates.sh`` of the main checkout, lock
    free until the test says otherwise."""
    script = repo_pair[1] / "scripts" / "run-quality-gates.sh"
    script.parent.mkdir(exist_ok=True)
    script.write_text("#!/usr/bin/env bash\necho 'lock is FREE: /var/tmp/lock'\n")
    script.chmod(0o755)
    return script


def _spawn_live(conn: sqlite3.Connection, *, pid: int, startticks: int, started: datetime) -> None:
    record_spawn(
        conn,
        run_id="run-1",
        stage=1,
        attempt=1,
        agent_kind="planner",
        model=None,
        session_id=None,
        pid=pid,
        boot_id=_BOOT,
        startticks=startticks,
        clock=FrozenClock(started),
    )


class _AdmitKwargs(TypedDict):
    """The keyword bundle ``_admit_kwargs`` assembles — typed so the
    ``**`` unpack is checked against ``check_admission``'s signature,
    never silenced (no unjustified ``type: ignore``)."""

    main_checkout: Path
    runner: RealRunner
    scratch_dir: Path
    meminfo_path: Path
    proc_root: Path


def _admit_kwargs(
    tmp_path: Path,
    repo_pair: tuple[Path, Path],
    meminfo: Path,
    proc_root: Path,
) -> _AdmitKwargs:
    return {
        "main_checkout": repo_pair[1],
        "runner": RealRunner(),
        "scratch_dir": tmp_path / "doctor-scratch",
        "meminfo_path": meminfo,
        "proc_root": proc_root,
    }


def test_doctor_refusal_fails_before_any_wait(tmp_path: Path, ledger: sqlite3.Connection) -> None:
    case_dir = tmp_path / "doctor-case"
    case_dir.mkdir()
    _upstream, main = make_repo_pair(case_dir, doctor_exit=1)
    clock = MutableClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))
    sleeper = TickingSleeper(clock)
    meminfo = tmp_path / "doctor-case" / "meminfo"
    meminfo.write_text(_ABOVE_FLOOR)
    with pytest.raises(Refused) as excinfo:
        wait_for_admission(
            ledger,
            clock=clock,
            sleeper=sleeper,
            **_admit_kwargs(
                tmp_path,
                (_upstream, main),
                meminfo,
                FakeProc(tmp_path / "doctor-proc").root,
            ),
        )
    assert excinfo.value.reason == "DoctorFloor"
    # A doctor refusal fails the run before anything is created: no
    # wait was ever requested.
    assert sleeper.requested == []


def test_memory_floor_waits_then_admits(
    tmp_path: Path,
    ledger: sqlite3.Connection,
    repo_pair: tuple[Path, Path],
    suite_script: Path,
) -> None:
    proc_root = FakeProc(tmp_path / "floor-proc").root
    meminfo = tmp_path / "meminfo"
    meminfo.write_text(_BELOW_FLOOR)
    clock = MutableClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))
    report = check_admission(
        ledger,
        clock=clock,
        **_admit_kwargs(tmp_path, repo_pair, meminfo, proc_root),
    )
    assert report.refusals == (
        MemoryFloor(available_mib=2048000 // 1024, floor_mib=MEMORY_FLOOR_MIB),
    )
    # The wait loop: between polls the box recovers (the first sleep
    # rewrites meminfo), then the recovered reading admits.
    sleeper = TickingSleeper(clock)
    sleeper.on_sleep = lambda: meminfo.write_text(_ABOVE_FLOOR)
    wait_for_admission(
        ledger,
        clock=clock,
        sleeper=sleeper,
        **_admit_kwargs(tmp_path, repo_pair, meminfo, proc_root),
    )
    assert sleeper.requested == [30.0]


def test_stagger_waits_exactly_the_180s_mark(
    tmp_path: Path,
    ledger: sqlite3.Connection,
    repo_pair: tuple[Path, Path],
    suite_script: Path,
) -> None:
    proc = FakeProc(tmp_path / "stagger-proc")
    t0 = datetime(2026, 12, 30, 11, 0, 0, tzinfo=UTC)
    proc.make_live(5001, 1000)
    _spawn_live(ledger, pid=5001, startticks=1000, started=t0)
    meminfo = tmp_path / "stagger-meminfo"
    meminfo.write_text(_ABOVE_FLOOR)
    clock = MutableClock(t0 + timedelta(seconds=100))
    report = check_admission(
        ledger,
        clock=clock,
        **_admit_kwargs(tmp_path, repo_pair, meminfo, proc.root),
    )
    assert len(report.refusals) == 1
    refusal = report.refusals[0]
    assert isinstance(refusal, StaggerUnmet)
    assert refusal.wait_seconds == pytest.approx(STAGGER_SECONDS - 100)
    # The wait loop sleeps exactly the remaining seconds to the 180 s
    # mark when the stagger is the only unmet condition (the plan's
    # pinned acceptance), then admits.
    sleeper = TickingSleeper(clock)
    wait_for_admission(
        ledger,
        clock=clock,
        sleeper=sleeper,
        **_admit_kwargs(tmp_path, repo_pair, meminfo, proc.root),
    )
    assert sleeper.requested == [80.0]


def test_cap_exceeded_waits_then_admits(
    tmp_path: Path,
    ledger: sqlite3.Connection,
    repo_pair: tuple[Path, Path],
    suite_script: Path,
) -> None:
    proc = FakeProc(tmp_path / "cap-proc")
    t0 = datetime(2026, 12, 30, 11, 0, 0, tzinfo=UTC)
    for index in range(MAX_LIVE_SESSIONS):
        proc.make_live(6000 + index, 100 + index)
        _spawn_live(ledger, pid=6000 + index, startticks=100 + index, started=t0)
    meminfo = tmp_path / "cap-meminfo"
    meminfo.write_text(_ABOVE_FLOOR)
    clock = MutableClock(t0 + timedelta(hours=1))
    report = check_admission(
        ledger,
        clock=clock,
        **_admit_kwargs(tmp_path, repo_pair, meminfo, proc.root),
    )
    assert report.refusals == (CapExceeded(live=MAX_LIVE_SESSIONS, cap=MAX_LIVE_SESSIONS),)
    # One identity dies between polls: the loop admits.
    sleeper = TickingSleeper(clock)
    sleeper.on_sleep = lambda: proc.kill(6000)
    wait_for_admission(
        ledger,
        clock=clock,
        sleeper=sleeper,
        **_admit_kwargs(tmp_path, repo_pair, meminfo, proc.root),
    )
    assert sleeper.requested == [30.0]


def test_suite_lock_held_counts_as_slot(
    tmp_path: Path,
    ledger: sqlite3.Connection,
    repo_pair: tuple[Path, Path],
    suite_script: Path,
) -> None:
    proc = FakeProc(tmp_path / "slot-proc")
    t0 = datetime(2026, 12, 30, 11, 0, 0, tzinfo=UTC)
    for index in range(MAX_LIVE_SESSIONS - 1):
        proc.make_live(7000 + index, 100 + index)
        _spawn_live(ledger, pid=7000 + index, startticks=100 + index, started=t0)
    meminfo = tmp_path / "slot-meminfo"
    meminfo.write_text(_ABOVE_FLOOR)
    main = repo_pair[1]
    runner = RealRunner()
    clock = MutableClock(t0 + timedelta(hours=1))
    suite_script.write_text("#!/usr/bin/env bash\necho 'lock is HELD: /var/tmp/lock'\n")
    suite_script.chmod(0o755)
    assert gate_status(main, runner, "run-quality-gates.sh").lock == "held"
    report = check_admission(
        ledger,
        clock=clock,
        **_admit_kwargs(tmp_path, repo_pair, meminfo, proc.root),
    )
    cap_refusal = report.refusals[0]
    assert isinstance(cap_refusal, CapExceeded)
    assert cap_refusal.live == MAX_LIVE_SESSIONS  # two sessions + the suite slot
    # The lock frees: two sessions alone admit.
    suite_script.write_text("#!/usr/bin/env bash\necho 'lock is FREE: /var/tmp/lock'\n")
    suite_script.chmod(0o755)
    clean = check_admission(
        ledger,
        clock=clock,
        **_admit_kwargs(tmp_path, repo_pair, meminfo, proc.root),
    )
    assert clean.refusals == ()


def test_meminfo_unreadable_fails(
    tmp_path: Path,
    ledger: sqlite3.Connection,
    repo_pair: tuple[Path, Path],
    suite_script: Path,
) -> None:
    proc_root = FakeProc(tmp_path / "mem-proc").root
    clock = MutableClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))
    with pytest.raises(MemInfoUnreadable):
        check_admission(
            ledger,
            clock=clock,
            **_admit_kwargs(
                tmp_path,
                repo_pair,
                tmp_path / "meminfo-missing",
                proc_root,
            ),
        )


def test_admission_timeout_fails_resumably(
    tmp_path: Path,
    ledger: sqlite3.Connection,
    repo_pair: tuple[Path, Path],
    suite_script: Path,
) -> None:
    proc_root = FakeProc(tmp_path / "timeout-proc").root
    meminfo = tmp_path / "timeout-meminfo"
    meminfo.write_text(_BELOW_FLOOR)  # the floor never recovers
    clock = MutableClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))
    sleeper = TickingSleeper(clock)
    with pytest.raises(AdmissionTimeout):
        wait_for_admission(
            ledger,
            clock=clock,
            sleeper=sleeper,
            **_admit_kwargs(tmp_path, repo_pair, meminfo, proc_root),
            wait_seconds=90,
            poll_seconds=30,
        )
    # The loop polled to its deadline, then failed: three poll waits.
    assert sleeper.requested == [30.0, 30.0, 30.0]
    # A resume re-enters admission: the same sources admit once the
    # floor recovers — the refusal is resumable, never sticky.
    meminfo.write_text(_ABOVE_FLOOR)
    clean = check_admission(
        ledger,
        clock=clock,
        **_admit_kwargs(tmp_path, repo_pair, meminfo, proc_root),
    )
    assert clean.refusals == ()
