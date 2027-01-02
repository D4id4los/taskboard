"""Advisory run leases (design §9, plan D4).

One file per worktree under ``<home>/leases/<slug>.json`` — the memory
gate's ticket discipline (#2210) read as a fact: live = pid alive AND
same ``boot_id`` AND same ``startticks`` (a recycled pid never
resurrects an old lease). Leases are advisory to status and binding to
teardown; nothing in the package steals or kills a live holder (#1110).
A missing, corrupt, mismatched or identity-unreadable lease is stale —
a stale lease never blocks teardown and never errors status.
"""

import json
import os
from dataclasses import asdict, dataclass
from pathlib import Path

from harness.clock import Clock
from harness.errors import Tooling

#: The lease document's envelope (the schema/v law applied to the lease:
#: chunk 8's orchestrator and future tooling read it as data).
LEASE_SCHEMA = "harness/wt/lease"


@dataclass(frozen=True)
class ProcessIdentity:
    """The recycled-pid guard's identity triple (boot-scoped)."""

    pid: int
    boot_id: str
    startticks: int


@dataclass(frozen=True)
class Lease:
    """One lease document's typed content."""

    run_id: str
    stage: int
    pid: int
    boot_id: str
    startticks: int
    heartbeat_at: str


def lease_path(home: Path, slug: str) -> Path:
    """``<home>/leases/<slug>.json`` — the slug comes from the helper
    (D14), never a second sanitization spelling."""
    return home / "leases" / f"{slug}.json"


def identity_for(pid: int, proc_root: Path) -> ProcessIdentity | None:
    """The process's boot-scoped identity, or ``None`` when unreadable
    (the pid is dead or the entry vanished — any OSError is ``None``)."""
    try:
        boot_id = (proc_root / "sys" / "kernel" / "random" / "boot_id").read_text().strip()
        stat_text = (proc_root / str(pid) / "stat").read_text()
    except OSError:
        return None
    # Field 22 (starttime) — the comm may contain parens/spaces, so the
    # fields are counted after the LAST ')': the remainder starts at
    # field 3 (state), shifting starttime to index 22 - 3 = 19.
    after_comm = stat_text.rpartition(")")[2].split()
    if len(after_comm) <= 19:
        return None
    return ProcessIdentity(pid=pid, boot_id=boot_id, startticks=int(after_comm[19]))


def self_identity(proc_root: Path = Path("/proc")) -> ProcessIdentity:
    """The running process's identity; minting refuses without one."""
    identity = identity_for(os.getpid(), proc_root)
    if identity is None:
        raise Tooling("own process identity unreadable: cannot mint a lease")
    return identity


def mint_lease(
    home: Path,
    slug: str,
    *,
    run_id: str,
    stage: int,
    clock: Clock,
    proc_root: Path = Path("/proc"),
) -> Lease:
    """Mint and persist a lease for the running process; the heartbeat
    is stamped through the injected clock (D4)."""
    identity = self_identity(proc_root)
    lease = Lease(
        run_id=run_id,
        stage=stage,
        pid=identity.pid,
        boot_id=identity.boot_id,
        startticks=identity.startticks,
        heartbeat_at=clock.now().isoformat(),
    )
    save_lease(home, slug, lease)
    return lease


def save_lease(home: Path, slug: str, lease: Lease) -> None:
    """Write the lease document (schema/v envelope, D4)."""
    path = lease_path(home, slug)
    path.parent.mkdir(parents=True, exist_ok=True)
    document: dict[str, object] = {"schema": LEASE_SCHEMA, "v": 1, **asdict(lease)}
    path.write_text(json.dumps(document) + "\n", encoding="utf-8")


def _int_field(value: object) -> int | None:
    return value if isinstance(value, int) and not isinstance(value, bool) else None


def load_lease(path: Path) -> Lease | None:
    """Read one lease document; missing, corrupt, envelope-less or
    wrong-typed reads ``None`` (never raises — a stale lease is a fact,
    not an error)."""
    try:
        document: object = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return None
    if not isinstance(document, dict):
        return None
    if document.get("schema") != LEASE_SCHEMA or document.get("v") != 1:
        return None
    run_id = document.get("run_id")
    boot_id = document.get("boot_id")
    heartbeat_at = document.get("heartbeat_at")
    stage = _int_field(document.get("stage"))
    pid = _int_field(document.get("pid"))
    startticks = _int_field(document.get("startticks"))
    if not (
        isinstance(run_id, str)
        and isinstance(boot_id, str)
        and isinstance(heartbeat_at, str)
        and stage is not None
        and pid is not None
        and startticks is not None
    ):
        return None
    return Lease(
        run_id=run_id,
        stage=stage,
        pid=pid,
        boot_id=boot_id,
        startticks=startticks,
        heartbeat_at=heartbeat_at,
    )


def is_live(lease: Lease, proc_root: Path) -> bool:
    """Liveness = identity readable now ∧ same boot_id ∧ same
    startticks (#2210's recycled-pid guard, as a fact read)."""
    identity = identity_for(lease.pid, proc_root)
    return (
        identity is not None
        and identity.boot_id == lease.boot_id
        and identity.startticks == lease.startticks
    )


def lease_is_live(path: Path, proc_root: Path) -> bool:
    """The path-level fact: a missing, corrupt or stale lease is not
    live (and never an error)."""
    lease = load_lease(path)
    if lease is None:
        return False
    return is_live(lease, proc_root)


def release_lease(home: Path, slug: str) -> bool:
    """Remove one lease ticket and report whether a file was removed
    (chunk-2 plan D6): the actor releases its OWN ticket before a
    guarded teardown — releasing one's own ticket is not stealing from
    a live holder (#1110). An absent ticket reports False; any other
    OSError is loud."""
    try:
        lease_path(home, slug).unlink()
    except FileNotFoundError:
        return False
    return True
