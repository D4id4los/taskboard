"""The target-dir table (design §9, D13): a display mirror of the
doctor's per-dir KEEP reasons, computed from git facts — the eviction
decision and both budgets stay in the doctor alone (P2: the harness
adds no eviction code; ``cache prune --apply`` is the doctor run)."""

import enum
from dataclasses import dataclass
from pathlib import Path

from harness.cache.target_dir import du_size_kib, is_warm
from harness.runner import SubprocessRunner
from harness.worktrees.collect import WorktreeFacts, contained_in_origin_main
from harness.worktrees.doctor import DoctorRun
from harness.worktrees.doctor import check as doctor_check


class CacheClass(enum.StrEnum):
    """The display mirror of the doctor's per-dir KEEP reasons (D13).

    ``kept`` extends D13's three-value set with the doctor's own
    "primary branch" KEEP (worktree-doctor.sh:472-473): without it a
    planted ``main`` dir would display as evictable-landed, which the
    doctor never does. Display only — no eviction decision rides on it.
    """

    LANDED = "landed"
    ACTIVE = "active"
    KEPT = "kept"
    NEVER_PROVEN = "never proven"


@dataclass(frozen=True)
class TargetDirRow:
    """One target dir's row of the cache table (design §9)."""

    path: Path
    branch: str | None
    bytes_kib: int
    warm: bool
    used_by: Path | None
    doctor_class: CacheClass


def _branch_marker(target_dir: Path) -> str | None:
    """The verbatim branch name the helper recorded (.taskboard-branch,
    read the doctor's way: not a symlink, is a file)."""
    marker = target_dir / ".taskboard-branch"
    if marker.is_symlink() or not marker.is_file():
        return None
    return marker.read_text(encoding="utf-8").strip() or None


def _ref_sha(runner: SubprocessRunner, main: Path, ref: str) -> str | None:
    result = runner.run(["git", "-C", str(main), "rev-parse", "--verify", "--quiet", ref])
    return result.stdout.decode(errors="replace").strip() if result.returncode == 0 else None


def _doctor_class(
    main: Path, branch: str | None, used_by: Path | None, runner: SubprocessRunner
) -> CacheClass:
    """The mirror of worktree-doctor.sh:464-490's KEEP reasons: landed =
    provably contained and no surviving worktree; active = a surviving
    worktree; kept = the primary branch; never proven = no marker, no
    refs, or a ref that is not contained."""
    if branch is None:
        return CacheClass.NEVER_PROVEN
    if branch == "main":
        return CacheClass.KEPT
    if used_by is not None:
        return CacheClass.ACTIVE
    checked = 0
    for ref in (f"refs/heads/{branch}", f"refs/remotes/origin/{branch}"):
        sha = _ref_sha(runner, main, ref)
        if sha is None:
            continue
        checked += 1
        if not contained_in_origin_main(runner, main, sha):
            return CacheClass.NEVER_PROVEN
    if checked == 0:
        return CacheClass.NEVER_PROVEN
    return CacheClass.LANDED


def collect_cache_status(
    main_checkout: Path,
    target_root: Path,
    runner: SubprocessRunner,
    worktrees: list[WorktreeFacts],
) -> list[TargetDirRow]:
    """One row per target dir under the root (skipping symlinks and
    non-dirs, the doctor's own posture). Sizes come from one ``du -sk``
    per directory (D3), never a Python walk."""
    main = main_checkout.resolve()
    rows: list[TargetDirRow] = []
    if not target_root.is_dir():
        return rows
    for target_dir in sorted(target_root.iterdir()):
        if target_dir.is_symlink() or not target_dir.is_dir():
            continue
        branch = _branch_marker(target_dir)
        used_by = (
            next((fact.path for fact in worktrees if fact.branch == branch), None)
            if branch is not None
            else None
        )
        rows.append(
            TargetDirRow(
                path=target_dir,
                branch=branch,
                bytes_kib=du_size_kib(target_dir, runner),
                warm=is_warm(target_dir),
                used_by=used_by,
                doctor_class=_doctor_class(main, branch, used_by, runner),
            )
        )
    return rows


def cache_prune_apply(
    main_checkout: Path, runner: SubprocessRunner, scratch_dir: Path
) -> DoctorRun:
    """``cache prune --apply`` IS the doctor run (D13): it fetches,
    sweeps and evicts landed dirs under its own budgets; a nonzero exit
    refuses. The harness adds nothing."""
    return doctor_check(main_checkout.resolve(), runner, scratch_dir)


#: The cache human table's columns; every cell ASCII (golden-pinned).
#: The ``dir`` cell is the directory name — the root lives in the JSON
#: payload, so the table carries no fixture-varying path.
CACHE_HEADERS: tuple[str, ...] = ("dir", "branch", "size-kib", "warm", "used-by", "class")


def cache_table_rows(rows: list[TargetDirRow]) -> tuple[tuple[str, ...], ...]:
    """The cache table's rows."""
    return tuple(
        (
            row.path.name,
            row.branch or "-",
            str(row.bytes_kib),
            "yes" if row.warm else "no",
            str(row.used_by) if row.used_by is not None else "-",
            row.doctor_class.value,
        )
        for row in rows
    )


def cache_row_document(row: TargetDirRow) -> dict[str, object]:
    """One JSON row of the cache table (D17)."""
    return {
        "path": str(row.path),
        "branch": row.branch,
        "bytes_kib": row.bytes_kib,
        "warm": row.warm,
        "used_by": str(row.used_by) if row.used_by is not None else None,
        "class": row.doctor_class.value,
    }
