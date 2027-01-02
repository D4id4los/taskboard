"""The ``pr-watch.sh`` wrappers: the status parser, status/wait/rebase.

The script is called, never ported (design §10): its ``--json``
document is the only check-state source and its exit contract
(``scripts/pr-watch.sh:46``) is the exit contract. Every child rides
the injected :class:`harness.runner.SubprocessRunner` as
``["bash", <script path>, <subcommand>, …]``; the script path resolves
through :func:`harness.config.script_path` — the copy of the checkout
the runner sits in. The script's human stdout is never parsed (F-P3).

Every script child logs one ``gate.run`` event after completion (D14);
the two writing children of the ``pr`` layer additionally log their
intent before the child runs.
"""

import json
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path

from harness.clock import Clock
from harness.errors import ExitCode, HarnessError, Tooling, Usage
from harness.gh.client import GhPolicy, Transport
from harness.logstore import EventKind, EventStore, append, make_event
from harness.runner import RunResult, SubprocessRunner
from harness.sleep import Sleeper

#: The script's own defaults (F-P3), passed through explicitly in argv.
WAIT_TIMEOUT_MINUTES = 90
WAIT_INTERVAL_SECONDS = 30

#: The script's lookup/transport exit (D1): could-not-check, distinct
#: from 4 (usage/precondition) so a wrapper bug can never masquerade as
#: weather (#2465).
EXIT_LOOKUP = 6


# --- the shared script-child seam (used by watch/bundle/merge) ---


def log_script_intent(
    store: EventStore, clock: Clock, *, argv: Sequence[str], subcommand: str
) -> None:
    """The before-event of a writing child (D14): the intent survives a
    kill mid-write."""
    _log_gate_run(store, clock, argv=argv, subcommand=subcommand, returncode=None)


def log_script_outcome(
    store: EventStore,
    clock: Clock,
    *,
    argv: Sequence[str],
    subcommand: str,
    returncode: int,
) -> None:
    """The after-event of a writing child that does not ride
    :func:`run_script_child` — the merge child goes through the gh
    client and ``pr open``'s push through the bare runner, so their
    outcomes log here."""
    _log_gate_run(store, clock, argv=argv, subcommand=subcommand, returncode=returncode)


def run_script_child(
    runner: SubprocessRunner,
    argv: Sequence[str],
    *,
    subcommand: str,
    store: EventStore,
    clock: Clock,
) -> RunResult:
    """Run one script child and log its ``gate.run`` event after
    completion (D14: argv, subcommand, returncode)."""
    result = runner.run(argv)
    _log_gate_run(store, clock, argv=argv, subcommand=subcommand, returncode=result.returncode)
    return result


def script_child_retrying(
    runner: SubprocessRunner,
    argv: Sequence[str],
    *,
    subcommand: str,
    store: EventStore,
    clock: Clock,
    sleeper: Sleeper,
    policy: GhPolicy | None = None,
) -> RunResult:
    """One script child under the bounded transport retry (D3.2): the
    script's lookup/transport exit (:data:`EXIT_LOOKUP`) retries
    ``policy.max_attempts`` times (the client's :class:`GhPolicy`
    defaults — 5 attempts, 2 s base, exponential; per-layer tuning is
    the injected override) through the injected sleeper, one ``gate.run``
    event per attempt (the client's own ``_log_attempt`` law);
    exhaustion raises the typed :class:`Transport`."""
    active = policy if policy is not None else GhPolicy()
    result = run_script_child(runner, argv, subcommand=subcommand, store=store, clock=clock)
    for attempt in range(1, active.max_attempts + 1):
        if result.returncode != EXIT_LOOKUP:
            return result
        if attempt < active.max_attempts:
            sleeper.sleep(active.base_seconds * 2 ** (attempt - 1))
            result = run_script_child(runner, argv, subcommand=subcommand, store=store, clock=clock)
    raise Transport(f"retries exhausted after {active.max_attempts} attempts (script exit 6)")


def _log_gate_run(
    store: EventStore,
    clock: Clock,
    *,
    argv: Sequence[str],
    subcommand: str,
    returncode: int | None,
) -> None:
    data: dict[str, object] = {"argv": list(argv), "subcommand": subcommand}
    if returncode is not None:
        data["returncode"] = returncode
    append(store, make_event(EventKind.GATE_RUN, "harness", data, clock=clock))


# --- the typed status surface (D2) ---


@dataclass(frozen=True)
class StatusCounts:
    """The script's ``counts`` object (``pass`` is a Python keyword, so
    the field carries the past-participle spelling; the wire keys stay
    the script's)."""

    passed: int
    failed: int
    pending: int
    skipped: int


@dataclass(frozen=True)
class CheckRow:
    """One ``checks`` row: class and name required (identity), the
    duration and url lenient (the script legitimately emits nulls).
    ``required`` is the ruleset's verdict on the check (#2521): False
    marks an advisory check — listed, never deciding an exit; a document
    from before the flag (no key) reads as every check required."""

    name: str
    check_class: str
    duration_seconds: int | None
    url: str | None
    required: bool = True


@dataclass(frozen=True)
class FailedExcerpt:
    """One ``failedExcerpts`` row."""

    name: str
    excerpt: str


@dataclass(frozen=True)
class PrStatus:
    """The parsed ``status --json`` document."""

    pr: int
    state: str
    merge_state_status: str
    behind: bool
    head_ref_name: str
    base_ref_name: str
    head_ref_oid: str
    counts: StatusCounts
    checks: tuple[CheckRow, ...]
    failed_excerpts: tuple[FailedExcerpt, ...]

    def advisory_failed(self) -> tuple[str, ...]:
        """The advisory checks that FAILed (#2521) — the NOTE's payload,
        never a verdict: the ruleset does not require them."""
        return tuple(
            row.name for row in self.checks if not row.required and row.check_class == "FAIL"
        )


@dataclass(frozen=True)
class StatusResult:
    """The ``pr status`` outcome: the typed status and the script's
    passthrough exit code (D3)."""

    status: PrStatus
    exit_code: int


def _required_str_field(row: Mapping[str, object], key: str) -> str:
    value = row.get(key)
    if not isinstance(value, str):
        raise Transport(f"the script's document field {key!r} is not a string")
    return value


def _required_bool_field(row: Mapping[str, object], key: str) -> bool:
    value = row.get(key)
    if not isinstance(value, bool):
        raise Transport(f"the script's document field {key!r} is not a boolean")
    return value


def _lenient_bool_field(row: Mapping[str, object], key: str, default: bool) -> bool:
    """A boolean that may be absent (a document from before the field
    existed); a present non-boolean is wire drift."""
    if key not in row:
        return default
    return _required_bool_field(row, key)


def _required_list_field(row: Mapping[str, object], key: str) -> list[object]:
    value = row.get(key)
    if not isinstance(value, list):
        raise Transport(f"the script's document field {key!r} is not an array")
    return value


def _required_count(row: Mapping[str, object], key: str) -> int:
    value = row.get(key)
    if isinstance(value, int) and not isinstance(value, bool):
        return value
    raise Transport(f"the script's counts field {key!r} is not an integer")


def _optional_int_field(row: Mapping[str, object], key: str) -> int | None:
    value = row.get(key)
    return value if isinstance(value, int) and not isinstance(value, bool) else None


def _optional_str_field(row: Mapping[str, object], key: str) -> str | None:
    value = row.get(key)
    return value if isinstance(value, str) else None


def _counts_of(document: Mapping[str, object]) -> StatusCounts:
    raw = document.get("counts")
    if not isinstance(raw, dict):
        raise Transport("the script's document field 'counts' is not an object")
    return StatusCounts(
        passed=_required_count(raw, "pass"),
        failed=_required_count(raw, "fail"),
        pending=_required_count(raw, "pending"),
        skipped=_required_count(raw, "skip"),
    )


def _checks_of(document: Mapping[str, object]) -> tuple[CheckRow, ...]:
    rows: list[CheckRow] = []
    for raw in _required_list_field(document, "checks"):
        if not isinstance(raw, dict):
            raise Transport("a check row is not an object")
        rows.append(
            CheckRow(
                name=_required_str_field(raw, "name"),
                check_class=_required_str_field(raw, "class"),
                duration_seconds=_optional_int_field(raw, "durationSeconds"),
                url=_optional_str_field(raw, "url"),
                required=_lenient_bool_field(raw, "required", True),
            )
        )
    return tuple(rows)


def _excerpts_of(document: Mapping[str, object]) -> tuple[FailedExcerpt, ...]:
    rows: list[FailedExcerpt] = []
    for raw in _required_list_field(document, "failedExcerpts"):
        if not isinstance(raw, dict):
            raise Transport("an excerpt row is not an object")
        rows.append(
            FailedExcerpt(
                name=_required_str_field(raw, "name"),
                excerpt=_required_str_field(raw, "excerpt"),
            )
        )
    return tuple(rows)


def parse_status_document(raw: bytes) -> PrStatus:
    """Parse the script's ``--json`` document into the typed status.

    Identity fields fail loudly on wire drift (D2.15's law applied to
    the script's wire); ``pr`` arrives as a JSON string (F-P2) and must
    be a digit string.
    """
    try:
        loaded: object = json.loads(raw)
    except json.JSONDecodeError as error:
        raise Transport(f"the script's stdout was not JSON: {error.msg}") from error
    if not isinstance(loaded, dict):
        raise Transport("the script's document was not a JSON object")
    raw_pr = _required_str_field(loaded, "pr")
    if not raw_pr.isdigit():
        raise Transport("the script's document field 'pr' is not a digit string")
    return PrStatus(
        pr=int(raw_pr),
        state=_required_str_field(loaded, "state"),
        merge_state_status=_required_str_field(loaded, "mergeStateStatus"),
        behind=_required_bool_field(loaded, "behind"),
        head_ref_name=_required_str_field(loaded, "headRefName"),
        base_ref_name=_required_str_field(loaded, "baseRefName"),
        head_ref_oid=_required_str_field(loaded, "headRefOid"),
        counts=_counts_of(loaded),
        checks=_checks_of(loaded),
        failed_excerpts=_excerpts_of(loaded),
    )


# --- the verb wrappers ---


def _required_flag(required: Sequence[str]) -> list[str]:
    """The ``--required`` flag's argv when the ruleset's contexts are
    known; empty (unknown requirements) means every check counts, the
    pre-#2521 behaviour."""
    return ["--required", ",".join(required)] if required else []


def status_child_argv(script_path: Path, pr: int, *, required: Sequence[str] = ()) -> list[str]:
    """The ``status --json`` child argv (D1), filtered to the ruleset's
    required contexts when they are known (#2521)."""
    return ["bash", str(script_path), "status", str(pr), "--json", *_required_flag(required)]


def wait_child_argv(
    script_path: Path,
    pr: int,
    *,
    timeout_minutes: int,
    interval_seconds: int,
    required: Sequence[str] = (),
) -> list[str]:
    """The ``wait`` child argv with the explicit defaults (D4), filtered
    to the ruleset's required contexts when they are known (#2521)."""
    return [
        "bash",
        str(script_path),
        "wait",
        str(pr),
        "--timeout",
        str(timeout_minutes),
        "--interval",
        str(interval_seconds),
        *_required_flag(required),
    ]


def rebase_argv(script_path: Path, pr: int, worktree: Path, *, branch: str | None) -> list[str]:
    """The ``rebase`` child argv; ``--branch`` rides through when given (D5)."""
    argv = ["bash", str(script_path), "rebase", str(pr), str(worktree)]
    if branch is not None:
        argv.extend(["--branch", branch])
    return argv


def pr_status(
    runner: SubprocessRunner,
    script: Path,
    pr: int,
    *,
    store: EventStore,
    clock: Clock,
    sleeper: Sleeper,
    policy: GhPolicy | None = None,
    required: Sequence[str] = (),
) -> StatusResult:
    """``pr-watch.sh status <pr> --json`` with D3's exit mapping: the
    script's 0/1/2/3 pass through as-is; 4 is usage; 6 is the transport
    class (retried through the injected sleeper, D3.2); anything else is
    could-not-check. ``required`` filters the verdict to the ruleset's
    contexts (#2521); empty means unknown — every check counts."""
    result = script_child_retrying(
        runner,
        status_child_argv(script, pr, required=required),
        subcommand="status",
        store=store,
        clock=clock,
        sleeper=sleeper,
        policy=policy,
    )
    if result.returncode == int(ExitCode.USAGE):
        raise Usage
    if result.returncode not in (0, 1, 2, 3):
        raise Tooling(f"pr-watch.sh status exited {result.returncode}")
    return StatusResult(status=parse_status_document(result.stdout), exit_code=result.returncode)


# --- the wait outcome table (D4) ---


@dataclass(frozen=True)
class Green:
    """All checks green (an open PR), or merged since the child's read.
    ``advisory_failed`` names the checks the ruleset does not require
    that FAILed anyway (#2521) — reported, never deciding the verdict."""

    advisory_failed: tuple[str, ...] = ()


@dataclass(frozen=True)
class Failing:
    """At least one check FAILed; rows from the document's excerpts."""

    checks: tuple[FailedExcerpt, ...]


@dataclass(frozen=True)
class BehindOrDirty:
    """The PR is BEHIND or DIRTY while no check failed."""

    merge_state: str


@dataclass(frozen=True)
class PendingTimeout:
    """The child timed out with checks still pending."""


@dataclass(frozen=True)
class PrClosed:
    """The PR closed (without merging)."""


WaitOutcome = Green | Failing | BehindOrDirty | PendingTimeout | PrClosed


def pr_wait(
    runner: SubprocessRunner,
    script: Path,
    pr: int,
    *,
    timeout_minutes: int = WAIT_TIMEOUT_MINUTES,
    interval_seconds: int = WAIT_INTERVAL_SECONDS,
    store: EventStore,
    clock: Clock,
    sleeper: Sleeper,
    policy: GhPolicy | None = None,
    required: Sequence[str] = (),
) -> WaitOutcome:
    """``pr-watch.sh wait`` as a child the harness simply waits for (P3),
    then ONE typed ``status --json`` read whose document feeds the
    outcome (D4) — the child's own stdout is human progress text and is
    never parsed (F-P3). The wait child itself is NOT retried (it is
    already a bounded retry loop whose only failure exit is the
    deadline, D3.1/D3.2); the follow-up read is checked and retried
    (D1: 6 -> the retried transport path, 4 -> Usage — a snapshot argv
    bug is a programming error, exactly as :func:`pr_status` types it —
    other non-status codes -> Tooling). Exit 2 with a MERGED read-back
    is Green: the read is fresher than the child's timeout."""
    child = run_script_child(
        runner,
        wait_child_argv(
            script,
            pr,
            timeout_minutes=timeout_minutes,
            interval_seconds=interval_seconds,
            required=required,
        ),
        subcommand="wait",
        store=store,
        clock=clock,
    )
    if child.returncode == int(ExitCode.USAGE):
        raise Usage
    if child.returncode not in (0, 1, 2, 3):
        raise Tooling(f"pr-watch.sh wait exited {child.returncode}")
    read = script_child_retrying(
        runner,
        status_child_argv(script, pr, required=required),
        subcommand="status",
        store=store,
        clock=clock,
        sleeper=sleeper,
        policy=policy,
    )
    if read.returncode == int(ExitCode.USAGE):
        raise Usage
    if read.returncode not in (0, 1, 2, 3):
        raise Tooling(f"pr-watch.sh status exited {read.returncode}")
    document = parse_status_document(read.stdout)
    if child.returncode == 1:
        return Failing(checks=document.failed_excerpts)
    if child.returncode == 3:
        return BehindOrDirty(merge_state=document.merge_state_status)
    # Child exit 0 or 2: the document's lifecycle state decides.
    advisory_failed = document.advisory_failed()
    if document.state == "MERGED":
        return Green(advisory_failed=advisory_failed)
    if document.state == "CLOSED":
        return PrClosed()
    if child.returncode == 2:
        return PendingTimeout()
    return Green(advisory_failed=advisory_failed)


# --- the rebase wrapper (D5) ---


@dataclass(frozen=True)
class Rebased:
    """The script rebased (and pushed, or had nothing to do)."""


class RebaseConflict(HarnessError):
    """The script's ``EX_CONFLICT`` (exit 5), passed through unmapped —
    the variant carries the semantics, the code the script's contract
    (D5; the house-contract alignment question is #2417)."""

    exit_code = ExitCode.TOOLING

    def __init__(self) -> None:
        super().__init__("rebase conflict — resolve by hand")


def pr_rebase(
    runner: SubprocessRunner,
    script: Path,
    pr: int,
    worktree: Path,
    *,
    branch: str | None,
    store: EventStore,
    clock: Clock,
    sleeper: Sleeper,
    policy: GhPolicy | None = None,
) -> Rebased:
    """``pr-watch.sh rebase <pr> <worktree> [--branch <b>]``.

    The child is a writing invocation (the script pushes with
    ``--force-with-lease``), so its intent logs before the child runs
    and its outcome after (D14) — one outcome event per retry attempt
    (D3.2). Exit 0 -> Rebased; the script's EX_CONFLICT (5) ->
    RebaseConflict; its dirty-tree/lineage refusals (4) -> Usage — the
    harness does not re-derive which one (D5); its lookup/transport
    exit (6) rides the retried path (D3.2); anything else -> Tooling."""
    argv = rebase_argv(script, pr, worktree, branch=branch)
    log_script_intent(store, clock, argv=argv, subcommand="rebase")
    result = script_child_retrying(
        runner,
        argv,
        subcommand="rebase",
        store=store,
        clock=clock,
        sleeper=sleeper,
        policy=policy,
    )
    if result.returncode == 0:
        return Rebased()
    if result.returncode == 5:
        raise RebaseConflict()
    if result.returncode == int(ExitCode.USAGE):
        raise Usage
    raise Tooling(f"pr-watch.sh rebase exited {result.returncode}")
