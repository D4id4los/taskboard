"""The project seam: the repository's facts live here and nowhere else.

Paths (main checkout, worktree parent, harness home), the repository
slug, and the ``version`` verb's payload. The main checkout resolves
through the injected runner's ``git rev-parse --show-toplevel`` and is
``.resolve()``d — the path-duality fact (design §1 fact 1: the checkout
is reachable through ``/home/viktoria/src/taskboard``).
"""

import os
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path

from harness import __version__
from harness.errors import Tooling
from harness.runner import SubprocessRunner

REPOSITORY_SLUG = "D4id4los/taskboard"

#: The issue store's file under the harness home (design §6's layout;
#: mutable state stays outside the checkout, ruling Q6).
ISSUES_DB_NAME = "issues.db"

#: The ranking's milestone wave order, active wave first (stage-1 plan
#: D3.8/D3.20); a milestone absent from the tuple ranks after it,
#: alphabetically; no milestone ranks last. Content is not pinned by
#: tests — edit freely as waves change.
MILESTONE_ORDER: tuple[str, ...] = ("pipeline-harness", "v0.2", "nextcloud-files-sync")

#: The default look-back cadence ``issue look`` applies when ``--until``
#: is absent (design §8's "now + 30 d (config)").
DEFAULT_LOOK_CADENCE_DAYS = 30

# --- the chunk-4 path/constant facts (D12): named, cross-referenced,
# --- never re-derived from the scripts they belong to (P2: the floors,
# --- budgets and eviction rules live in the scripts alone). ---

#: The doctor seam's scratch root (D6): the fetched doctor copy is
#: written here — under /var/tmp, never /tmp (the #1043 tmpfs law).
#: Tests inject their own scratch dir; this is the production default.
DOCTOR_SCRATCH_DIR = Path("/var/tmp/taskboard-harness")

#: The scheme-D target root (D12): the helper's own default
#: (target-dir-for-branch.sh:32) and the doctor's audit root
#: (worktree-doctor.sh:137). The helper resolves per-branch dirs from
#: it; the harness never computes one itself.
TARGET_ROOT = Path("/var/tmp/taskboard-target")

#: The worktree grace window (D12): the doctor's
#: ``WORKTREE_DOCTOR_GRACE_HOURS`` default (worktree-doctor.sh:264).
#: classify() takes it as an argument; the doctor's own knob stays the
#: doctor's.
WORKTREE_GRACE_HOURS = 2

#: The prewarm harness-side budget (D8/D12): cross-referenced with the
#: memory gate's own MEMORY_GATE_TIMEOUT (3600) — the gate holds the
#: run; this bound is the verb's elapsed-time verdict.
PREWARM_TIMEOUT_SECONDS = 3600

#: The ``wt status --watch`` refresh interval (D18).
STATUS_WATCH_SECONDS = 30


@dataclass(frozen=True)
class VersionInfo:
    """The ``harness version`` payload: the smoke verb's facts."""

    version: str
    repository_slug: str
    main_checkout: Path
    harness_home: Path


def harness_home(env: Mapping[str, str] | None = None) -> Path:
    """Resolve ``${HARNESS_HOME:-${XDG_STATE_HOME:-$HOME/.local/state}/taskboard-harness}``.

    The environment is an injected mapping (default ``os.environ``), so
    tests never mutate global state. Mutable harness state lives outside
    the checkout by ruling Q6.
    """
    resolved = os.environ if env is None else env
    override = resolved.get("HARNESS_HOME")
    if override:
        return Path(override)
    xdg = resolved.get("XDG_STATE_HOME")
    if xdg:
        return Path(xdg) / "taskboard-harness"
    home = resolved.get("HOME")
    if home is None:
        raise Tooling("HOME is unset: the harness-home default cannot resolve")
    return Path(home) / ".local" / "state" / "taskboard-harness"


def issues_db_path(env: Mapping[str, str] | None = None) -> Path:
    """The issue store's SQLite file: ``<harness_home>/issues.db``."""
    return harness_home(env) / ISSUES_DB_NAME


def main_checkout(runner: SubprocessRunner) -> Path:
    """The physical path of the repository checkout the runner sits in."""
    result = runner.run(["git", "rev-parse", "--show-toplevel"])
    if result.returncode != 0:
        raise Tooling("git rev-parse --show-toplevel failed")
    return Path(result.stdout.decode().strip()).resolve()


def script_path(runner: SubprocessRunner, name: str) -> Path:
    """A committed ``scripts/`` entry's path in the checkout the runner
    sits in (D1): a worktree's copy is the same commit, so the wrapper
    and the wrapped script are version-locked by construction."""
    return main_checkout(runner) / "scripts" / name


def worktree_parent(runner: SubprocessRunner) -> Path:
    """The parent of the resolved checkout (the worktree neighbourhood)."""
    return main_checkout(runner).parent


def version_info(runner: SubprocessRunner, env: Mapping[str, str] | None = None) -> VersionInfo:
    """Assemble the ``harness version`` payload over the injected seams."""
    return VersionInfo(
        version=__version__,
        repository_slug=REPOSITORY_SLUG,
        main_checkout=main_checkout(runner),
        harness_home=harness_home(env),
    )
