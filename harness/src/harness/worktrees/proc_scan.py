"""The ``/proc/*/cwd`` occupancy scan (design §9, plan D2).

Best-effort and total: every unreadable entry (vanished pid, permission,
ENOENT race) is skipped silently — the scan only ever *blocks* a
removal, so a skipped entry can never remove a live worktree, and
counting it could only ever protect nothing. A ``cwd`` readlink ending
in ``" (deleted)"`` names a directory that no longer exists; it cannot
protect a real path, so it is skipped too (fail-safe direction).
"""

import os
from pathlib import Path

#: Suffix the kernel appends to readlinks of unlinked paths.
_DELETED_SUFFIX = " (deleted)"


def scan_cwds(proc_root: Path = Path("/proc")) -> frozenset[Path]:
    """The resolved cwd of every live process, or an empty set on a
    missing ``proc_root`` (tests inject a fake tree; production passes
    the default)."""
    try:
        entries = list(os.listdir(proc_root))
    except OSError:
        return frozenset()
    cwds: set[Path] = set()
    for name in entries:
        if not name.isdigit():
            continue
        try:
            target = os.readlink(proc_root / name / "cwd")
        except OSError:
            continue
        if target.endswith(_DELETED_SUFFIX):
            continue
        cwds.add(Path(target).resolve())
    return frozenset(cwds)


def cwd_occupied(path: Path, cwds: frozenset[Path]) -> bool:
    """Whether any process cwd is ``path`` itself or below it."""
    return any(cwd == path or cwd.is_relative_to(path) for cwd in cwds)
