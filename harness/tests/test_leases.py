"""The lease format and liveness predicate (plan §3.4, tests 28-31).

Unit layer over a fake proc tree under ``tmp_path``; the live-self case
reads the real ``/proc`` (read-only, D9's injected-proc law).
"""

import json
from datetime import UTC, datetime
from pathlib import Path

from harness.clock import FrozenClock
from harness.worktrees.leases import (
    Lease,
    identity_for,
    is_live,
    lease_is_live,
    lease_path,
    load_lease,
    mint_lease,
    release_lease,
    save_lease,
)

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))


def _fake_proc(tmp_path: Path, *, boot_id: str = "boot-a") -> Path:
    proc = tmp_path / "proc"
    boot_dir = proc / "sys" / "kernel" / "random"
    boot_dir.mkdir(parents=True)
    (boot_dir / "boot_id").write_text(boot_id + "\n", encoding="utf-8")
    return proc


def _write_stat(proc: Path, pid: int, startticks: int, *, comm: str = "a(b) c") -> None:
    """A /proc/<pid>/stat text: comm may contain parens/spaces; the
    starttime is field 22 — index 19 after the last ')'."""
    pid_dir = proc / str(pid)
    pid_dir.mkdir(parents=True)
    fields = " ".join(str(i) for i in range(3, 22))  # fields 3..21
    pid_dir.joinpath("stat").write_text(
        f"{pid} ({comm}) {fields} {startticks} 0 0\n", encoding="utf-8"
    )


def test_minted_lease_roundtrips(tmp_path: Path) -> None:
    proc = _fake_proc(tmp_path)
    _write_stat(proc, 4242, 777)
    # Mint via a saved lease built from the fake identity: the minted
    # document must round-trip typed and carry the envelope.
    save_lease(
        tmp_path,
        "feature-a",
        Lease(
            run_id="run-1",
            stage=2,
            pid=4242,
            boot_id="boot-a",
            startticks=777,
            heartbeat_at=_NOW.now().isoformat(),
        ),
    )
    path = lease_path(tmp_path, "feature-a")
    document = json.loads(path.read_text(encoding="utf-8"))
    assert document["schema"] == "harness/wt/lease"
    assert document["v"] == 1
    loaded = load_lease(path)
    assert loaded == Lease(
        run_id="run-1",
        stage=2,
        pid=4242,
        boot_id="boot-a",
        startticks=777,
        heartbeat_at=_NOW.now().isoformat(),
    )
    assert is_live(loaded, proc) is True  # identity matches


def test_mint_stamps_clock_and_self_identity(tmp_path: Path) -> None:
    """mint_lease stamps heartbeat_at through the injected clock and the
    running process's own identity (real /proc, read-only)."""
    proc = Path("/proc")
    lease = mint_lease(tmp_path, "feature-b", run_id="run-9", stage=3, clock=_NOW)
    assert lease.run_id == "run-9"
    assert lease.stage == 3
    assert lease.heartbeat_at == _NOW.now().isoformat()
    self_identity = identity_for(lease.pid, proc)
    assert self_identity is not None
    assert lease.boot_id == self_identity.boot_id
    assert lease.startticks == self_identity.startticks
    assert lease_is_live(lease_path(tmp_path, "feature-b"), proc) is True


def test_live_requires_pid_boot_id_startticks_match(tmp_path: Path) -> None:
    proc = _fake_proc(tmp_path)
    _write_stat(proc, 4242, 777)
    lease = Lease(run_id="r", stage=2, pid=4242, boot_id="boot-a", startticks=777, heartbeat_at="")
    assert is_live(lease, proc) is True
    recycled_boot = Lease(
        run_id="r", stage=2, pid=4242, boot_id="boot-b", startticks=777, heartbeat_at=""
    )
    assert is_live(recycled_boot, proc) is False
    recycled_ticks = Lease(
        run_id="r", stage=2, pid=4242, boot_id="boot-a", startticks=778, heartbeat_at=""
    )
    assert is_live(recycled_ticks, proc) is False  # the recycled-pid guard


def test_dead_pid_is_not_live(tmp_path: Path) -> None:
    proc = _fake_proc(tmp_path)  # no <pid>/stat entry at all
    lease = Lease(run_id="r", stage=2, pid=999999, boot_id="boot-a", startticks=1, heartbeat_at="")
    assert identity_for(lease.pid, proc) is None
    assert is_live(lease, proc) is False


def test_corrupt_lease_file_is_not_live_and_not_an_error(tmp_path: Path) -> None:
    proc = _fake_proc(tmp_path)
    _write_stat(proc, 4242, 777)
    truncated = tmp_path / "leases" / "t.json"
    truncated.parent.mkdir()
    truncated.write_text('{"schema": "harness/wt/lease", "v": 1, "run_', encoding="utf-8")
    assert lease_is_live(truncated, proc) is False
    no_schema = tmp_path / "leases" / "s.json"
    no_schema.write_text('{"run_id": "r", "stage": 2}', encoding="utf-8")
    assert lease_is_live(no_schema, proc) is False
    missing = tmp_path / "leases" / "absent.json"
    assert lease_is_live(missing, proc) is False


def test_release_lease_removes_and_reports(tmp_path: Path) -> None:
    # Releasing one's own ticket (plan D6): the file is gone and the
    # report says so; a second release reports nothing removed.
    save_lease(
        tmp_path,
        "queue-1",
        Lease(
            run_id="queue-1",
            stage=0,
            pid=4242,
            boot_id="boot-a",
            startticks=777,
            heartbeat_at=_NOW.now().isoformat(),
        ),
    )
    assert release_lease(tmp_path, "queue-1") is True
    assert not lease_path(tmp_path, "queue-1").exists()
    assert release_lease(tmp_path, "queue-1") is False
