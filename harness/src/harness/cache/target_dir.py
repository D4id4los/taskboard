"""The scheme-D target-dir reads: helper resolution, sizes, warmth.

This module only CALLS ``scripts/target-dir-for-branch.sh`` — the slug
rule, the default root and the budgets stay in the script (P2: wrap,
never port). Reads use ``--print-only``/``--slug``; ``--auto`` is the
gate wrappers' private mode and appears in no read path here (D14).
Environment deltas ride an ``env(1)`` argv prefix (D15): ``env(1)``
preserves the inherited environment, argv lists stay argv lists.
"""

import contextlib
import os
from collections.abc import Mapping
from dataclasses import dataclass, field
from datetime import UTC, datetime
from pathlib import Path

from harness.errors import Tooling
from harness.runner import SubprocessRunner

#: The five break-down subdirs ``cache status`` du's individually, only
#: when they exist (D3).
BREAKDOWN_SUBDIRS = ("debug/deps", "debug/build", "debug/incremental", "debug/.fingerprint", "tmp")


@dataclass(frozen=True)
class TargetDirFacts:
    """One branch's scheme-D target dir, read via the helper (D14)."""

    path: Path
    slug: str
    bytes_kib: int
    breakdown: Mapping[str, int] = field(default_factory=dict)
    warm: bool = False
    mtime: datetime | None = None


def _helper_argv(repo: Path, args: list[str], env: Mapping[str, str] | None) -> list[str]:
    script = str(repo / "scripts" / "target-dir-for-branch.sh")
    argv = [script, *args]
    if env:
        argv = ["env", *[f"{key}={value}" for key, value in env.items()], *argv]
    return argv


def resolve_slug(
    repo: Path, branch: str, runner: SubprocessRunner, env: Mapping[str, str] | None = None
) -> str:
    """The branch's slug, from the helper — never a second spelling of
    the sanitization rule (P2, D14)."""
    result = runner.run(_helper_argv(repo, ["--slug", branch], env))
    slug = result.stdout.decode(errors="replace").strip() if result.returncode == 0 else ""
    if not slug:
        raise Tooling("target-dir-for-branch.sh --slug failed")
    return slug


def resolve_target_dir(
    repo: Path, branch: str, runner: SubprocessRunner, env: Mapping[str, str] | None = None
) -> Path:
    """The branch target dir via ``--print-only`` (no writes, no
    ``--auto``)."""
    result = runner.run(_helper_argv(repo, ["--print-only", branch], env))
    out = result.stdout.decode(errors="replace").strip() if result.returncode == 0 else ""
    if not out:
        raise Tooling("target-dir-for-branch.sh --print-only failed")
    return Path(out)


def du_size_kib(directory: Path, runner: SubprocessRunner) -> int:
    """One ``du -sk -- <dir>``; unreadable or unparseable reads 0 KiB —
    the doctor's own posture (worktree-doctor.sh:441-445). Never a
    Python walk (D3)."""
    result = runner.run(["du", "-sk", "--", str(directory)])
    if result.returncode != 0:
        return 0
    try:
        return int(result.stdout.decode(errors="replace").split()[0])
    except (IndexError, ValueError):
        return 0


def is_warm(target_dir: Path) -> bool:
    """The warmth markers ``commit-clippy-mode.sh:96-110`` reads: either
    a non-empty ``debug/.fingerprint`` (classic layout) or a non-empty
    ``debug/build`` (Cargo >= 1.100 layout). An unreadable or missing
    marker is not provably warm — the conservative default."""
    debug = target_dir / "debug"
    for marker in (".fingerprint", "build"):
        try:
            with os.scandir(debug / marker) as entries:
                if any(entries):
                    return True
        except OSError:
            continue
    return False


def _mtime(directory: Path) -> datetime | None:
    with contextlib.suppress(OSError):
        return datetime.fromtimestamp(directory.stat().st_mtime, tz=UTC)
    return None


def target_dir_facts(
    repo: Path,
    branch: str,
    runner: SubprocessRunner,
    env: Mapping[str, str] | None = None,
) -> TargetDirFacts:
    """Slug, path, size, break-down and warmth in one read (D1's
    "2 per distinct branch": ``--slug`` + ``--print-only``, deduped by
    the caller)."""
    slug = resolve_slug(repo, branch, runner, env)
    path = resolve_target_dir(repo, branch, runner, env)
    bytes_kib = du_size_kib(path, runner)
    breakdown: dict[str, int] = {}
    for sub in BREAKDOWN_SUBDIRS:
        sub_path = path / sub
        if sub_path.is_dir():
            breakdown[sub] = du_size_kib(sub_path, runner)
    return TargetDirFacts(
        path=path,
        slug=slug,
        bytes_kib=bytes_kib,
        breakdown=breakdown,
        warm=is_warm(path),
        mtime=_mtime(path),
    )
