"""The project seam: the repository's facts live here and nowhere else.

Paths (main checkout, worktree parent, harness home), the repository
slug, and the ``version`` verb's payload. The main checkout resolves
through the injected runner's ``git rev-parse --show-toplevel`` and is
``.resolve()``d — the path-duality fact (design §1 fact 1: the checkout
is reachable through ``/home/viktoria/src/taskboard``).
"""

import os
from collections.abc import Mapping
from dataclasses import dataclass, replace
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

#: The label set a harness-filed out-of-scope finding carries (stage-1
#: chunk-11 plan D7): the uniform-categorisation law (AGENTS §7)
#: requires a complete set AT FILING TIME, and the hand-off block's
#: grammar is {title, body} — the harness cannot judge category or
#: effort honestly, so it files the conservative default (dx / p3 /
#: effort:low / scope:existing) with the run's origin in the body for
#: triage's re-categorisation. Drift-pinned against LABEL_KINDS by
#: tests/test_dispatch_filing.py::test_filed_labels_satisfy_the_schema.
FILED_OUT_OF_SCOPE_LABELS: tuple[str, ...] = (
    "backlog",
    "dx",
    "p3",
    "effort:low",
    "scope:existing",
)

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

# --- the dispatch orchestrator's bounds (stage-1 plan D8, §7): the
# --- project's numeric facts sit in exactly one module (design §4). ---

#: The admission's memory floor, cross-referenced with the memory
#: gate's own ``MEMORY_GATE_MIN_AVAIL_MIB`` default (memory-gate.sh) —
#: never re-derived (P2).
MEMORY_FLOOR_MIB = 8192

#: The resource law's cap (docs/agent_dispatch.org §2): live stage
#: sessions in the ledger plus the dispatcher's own suite run.
MAX_LIVE_SESSIONS = 3

#: The staggered-starts bound of the resource law: the last live start
#: must be at least this many seconds ago (agent_dispatch §2).
STAGGER_SECONDS = 180

#: The admission wait loop's total deadline; exceeding it fails the run
#: resumably (``resume`` re-enters admission).
ADMISSION_WAIT_SECONDS = 3600

#: The admission loop's poll interval when a non-stagger wait applies.
ADMISSION_POLL_SECONDS = 30

#: The fixup loop's attempt bound (design §13: at most three attempts).
FIXUP_MAX_ATTEMPTS = 3

#: A stage agent that died a classified death (the output cap, a
#: provider stream error — #2514, #2518) before writing its report is
#: re-spawned on the same lane at most this many times per stage and
#: walk; the count is the walk's own (a `--from` re-entry starts
#: afresh).
STAGE_RETRY_MAX = 2

#: The pause before a re-spawn, through the injected sleeper.
STAGE_RETRY_DELAY_SECONDS = 60

#: The scheduler's child-reap poll interval (stage-1 chunk-9 plan D1):
#: the wait between polls when a launch is blocked on a completion.
SCHEDULER_POLL_SECONDS = 30

#: The status view's ranked-queue depth (stage-1 chunk-9 plan D4): the
#: entries the JSON carries; the summary cell counts the whole queue.
STATUS_QUEUE_TOP = 5

#: The scheduler's default parallelism (ruling Q4's default, stage-1
#: chunk-9 plan D1); ``--max-parallel`` overrides it, the cap of
#: MAX_LIVE_SESSIONS bounds it.
DEFAULT_MAX_PARALLEL = 2

#: The prompt ceiling before any spawn (D13): a single argv element's
#: MAX_ARG_STRLEN (128 KiB) with margin. A refusal, never a truncation.
PROMPT_MAX_BYTES = 122880

#: The abort path's SIGTERM-to-SIGKILL grace (D8).
ABORT_GRACE_SECONDS = 10


# --- the merge queue's constants (design plan §8; chunk 1, #2505): the
# --- seven the design names, none besides. ---

#: A batch branch is recognisable by this prefix (design §10); an entry
#: whose head branch carries it is refused at enqueue.
QUEUE_BRANCH_PREFIX = "queue/"

#: The batch cap (design D8, ruling Q5): a formed batch takes at most
#: this many members, in readiness order.
MAX_BATCH = 4

#: The queue step's poll interval for a waiting walk (design D11, §8):
#: one ``pr_status`` child per waiting walk per minute.
QUEUE_POLL_SECONDS = 60

#: The queue wait's poll bound (design D11): beyond it the walk parks
#: into the pending park (``reason="queue_wait"``, resumable).
QUEUE_POLL_LIMIT = 120

#: A member's turn bound (design D6): beyond it any actor may
#: proxy-land the member through the same ``pr_merge`` call.
TURN_SECONDS = 300

#: The parked-wait abort bound (design §5, §7): the third park of a
#: batch in ``testing`` aborts it; its unlanded members return to
#: waiting.
QUEUE_PARK_ABORT_AT = 3

#: The rollout mode (design D14): ``shadow`` computes every decision
#: and logs it as a NOTE but lets the walk merge as today; ``enforce``
#: acts on it. The default until the shadow week ends.
QUEUE_MODE = "shadow"


# --- the dispatch roster (stage-1 plan §10, decisions D16; ruling Q4) ---


@dataclass(frozen=True)
class RosterEntry:
    """One stage kind's agent identity: the committed
    ``.opencode/agents/<agent_id>.md`` file, the model, and the
    reasoning variant (``--variant`` rides configuration, not the
    agent file's frontmatter)."""

    agent_id: str
    model: str
    variant: str


#: The stage kinds' roster (Q4's models: planner and reviewer on
#: GLM-5.4, implementer and fixer on GLM-5.3-Flash; D16 — the fixer is
#: implementation-class work). The kind selects the entry; the runner
#: consumes it.
ROSTER: dict[str, RosterEntry] = {
    "planner": RosterEntry(
        agent_id="harness-planner",
        model="zai-coding-plan/glm-5.4",
        variant="high",
    ),
    "implementer": RosterEntry(
        agent_id="harness-implementer",
        model="zai-coding-plan/glm-5.3-flash",
        variant="high",
    ),
    "reviewer": RosterEntry(
        agent_id="harness-reviewer",
        model="zai-coding-plan/glm-5.4",
        variant="high",
    ),
    "fixer": RosterEntry(
        agent_id="harness-fixer",
        model="zai-coding-plan/glm-5.3-flash",
        variant="high",
    ),
}


def roster_for(kind: str, overrides: Mapping[str, str] | None = None) -> RosterEntry:
    """The roster entry a stage runs on: the committed entry, its
    reasoning variant replaced when the operator's harness config
    overrides it for this machine (``[roster]`` in ``config.toml`` —
    #2518: a model whose ``high`` bursts end turns empty is lowered
    locally). The model and the agent file stay the ruling's. An unknown
    kind raises ``KeyError``, as the bare table lookup always did."""
    entry = ROSTER[kind]
    variant = (overrides or {}).get(kind)
    return entry if variant is None else replace(entry, variant=variant)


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
