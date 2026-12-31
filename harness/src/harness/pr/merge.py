"""The guarded ``pr merge`` (D11) — the only code in the package that
merges (operator ruling 2026-12-29; design §10, §16).

Snapshot first (all reads before any guard): the script's
``status --json`` document, the draft read and the ruleset contexts.
Then the guard list, first match wins, each a typed ``HarnessError``
(exit 3) evaluated against that one snapshot immediately before the
call — every refusal produces zero merge argv and logs one ``refusal``
event. The merge call's argv is exactly
``gh pr merge <n> --repo D4id4los/taskboard --rebase`` (F-P6): never
``--admin``, never ``--auto``, never another method. A nonzero exit is
the typed :class:`MergeRefused`, never retried. On success the verb
confirms through :func:`harness.pr.merge_watch.pr_watch_merge` and
records the merge commit; a confirmation timeout propagates (exit 2 —
the merge was accepted, the orchestrator re-enters at ``watching``,
design §13).
"""

from pathlib import Path

from harness.clock import Clock
from harness.config import REPOSITORY_SLUG
from harness.errors import ExitCode, HarnessError, Tooling, Usage
from harness.gh.client import AttemptClassifier, GhClient, Transport
from harness.gh.rulesets import required_contexts
from harness.logstore import EventStore
from harness.pr.merge_watch import (
    WATCH_INTERVAL_SECONDS,
    WATCH_TIMEOUT_SECONDS,
    MergeOutcome,
    pr_watch_merge,
)
from harness.pr.watch import (
    PrStatus,
    log_script_intent,
    log_script_outcome,
    parse_status_document,
    script_child_retrying,
    status_child_argv,
)
from harness.runner import RunResult, SubprocessRunner
from harness.sleep import Sleeper

# --- the typed guard variants (D11; the payloads are D15 details) ---


class PrNotOpen(HarnessError):
    """The PR's lifecycle state is not OPEN (the recorded eighth guard:
    a MERGED/CLOSED PR can satisfy every other guard and would reach a
    doomed ``gh pr merge`` as an untyped GitHub refusal)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, state: str) -> None:
        super().__init__(f"PR state is {state}, not OPEN")
        self.state = state

    def detail(self) -> dict[str, object]:
        return {"state": self.state}


class Draft(HarnessError):
    """The PR is a draft (exit 3)."""

    exit_code = ExitCode.REFUSED


class BaseNotMain(HarnessError):
    """The PR's base branch is not ``main`` (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, base: str) -> None:
        super().__init__(f"PR base is {base}, not main")
        self.base = base

    def detail(self) -> dict[str, object]:
        return {"base": self.base}


class RequiredChecksUnknown(HarnessError):
    """The ruleset read yielded no contexts — the requirements are
    unknown, so the merge refuses rather than merges blind (exit 3)."""

    exit_code = ExitCode.REFUSED


class HeadDrifted(HarnessError):
    """The PR head is not the SHA stage 3 verified (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, expected: str, actual: str) -> None:
        super().__init__("the PR head drifted from the verified SHA")
        self.expected = expected
        self.actual = actual

    def detail(self) -> dict[str, object]:
        return {"expected": self.expected, "actual": self.actual}


class ChecksFailing(HarnessError):
    """At least one required-context check FAILed (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, checks: tuple[str, ...]) -> None:
        super().__init__("required checks failing")
        self.checks = checks

    def detail(self) -> dict[str, object]:
        return {"checks": list(self.checks)}


class ChecksPending(HarnessError):
    """Checks pending, or a required context with no check row — the
    recorded fold of design §10's guard list (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, pending: tuple[str, ...], missing_required: tuple[str, ...]) -> None:
        super().__init__("required checks pending or missing")
        self.pending = pending
        self.missing_required = missing_required

    def detail(self) -> dict[str, object]:
        return {"pending": list(self.pending), "missing_required": list(self.missing_required)}


class MergeStateNotClean(HarnessError):
    """``mergeStateStatus`` is not CLEAN (BEHIND/DIRTY/BLOCKED/…, exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, state: str) -> None:
        super().__init__(f"mergeStateStatus is {state}, not CLEAN")
        self.state = state

    def detail(self) -> dict[str, object]:
        return {"state": self.state}


class MergeRefused(HarnessError):
    """GitHub refused the merge call itself (exit 3, never retried)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, returncode: int) -> None:
        super().__init__("gh pr merge refused")
        self.returncode = returncode

    def detail(self) -> dict[str, object]:
        return {"returncode": self.returncode}


# --- the argv builders (D11; D13 pins the registry entry) ---


def merge_argv(number: int) -> list[str]:
    """The ONLY argv builder in the package that produces a merge:
    exactly seven elements, repository-pinned, ``--rebase`` and nothing
    else (F-P6; operator ruling 2026-12-29)."""
    return ["gh", "pr", "merge", str(number), "--repo", REPOSITORY_SLUG, "--rebase"]


def pr_draft_argv(number: int) -> list[str]:
    """The draft read (D7): ``isDraft`` is in neither the script's
    document nor ``Pull``'s field set, so the merge reads it directly
    rather than extending chunk-2's row (#2416 tracks the gap)."""
    return ["gh", "pr", "view", str(number), "--repo", REPOSITORY_SLUG, "--json", "isDraft"]


def _classify_merge(result: RunResult) -> HarnessError | None:
    """The merge classifier (D11): any nonzero exit is the typed
    :class:`MergeRefused` — a refusal is deterministic, so it is never
    retried (the argv and returncode are already in the attempt log,
    P5)."""
    if result.returncode == 0:
        return None
    return MergeRefused(result.returncode)


#: The classifier under the :class:`AttemptClassifier` alias, handed to
#: :meth:`GhClient.call_raw` (D12).
CLASSIFY_MERGE: AttemptClassifier = _classify_merge


def _draft_of(client: GhClient, pr: int) -> bool:
    payload = client.call_json(pr_draft_argv(pr), write=False)
    if not isinstance(payload, dict):
        raise Transport("gh pr view stdout was not a JSON object")
    value = payload.get("isDraft")
    if not isinstance(value, bool):
        raise Transport("gh pr view isDraft is not a boolean")
    return value


def _snapshot_document(
    runner: SubprocessRunner,
    script: Path,
    pr: int,
    *,
    store: EventStore,
    clock: Clock,
    sleeper: Sleeper,
) -> PrStatus:
    """One checked, retried ``status --json`` snapshot read (D1/D3.2):
    6 rides the transport retry path, 4 is Usage (a snapshot argv bug is
    a programming error, exactly as ``pr_status`` types it), other
    non-status codes are Tooling."""
    child = script_child_retrying(
        runner,
        status_child_argv(script, pr),
        subcommand="status",
        store=store,
        clock=clock,
        sleeper=sleeper,
    )
    if child.returncode == int(ExitCode.USAGE):
        raise Usage
    if child.returncode not in (0, 1, 2, 3):
        raise Tooling(f"pr-watch.sh status exited {child.returncode}")
    return parse_status_document(child.stdout)


def _first_guard(
    document: PrStatus, is_draft: bool, contexts: tuple[str, ...], verified_sha: str
) -> HarnessError | None:
    """The guard list, first match wins, evaluated against the one
    snapshot (D11's table; PrNotOpen is the recorded eighth guard)."""
    if document.state != "OPEN":
        return PrNotOpen(document.state)
    if is_draft:
        return Draft()
    if document.base_ref_name != "main":
        return BaseNotMain(document.base_ref_name)
    if not contexts:
        return RequiredChecksUnknown()
    if verified_sha != document.head_ref_oid:
        return HeadDrifted(expected=verified_sha, actual=document.head_ref_oid)
    failing = tuple(row.name for row in document.checks if row.check_class == "FAIL")
    if failing:
        return ChecksFailing(failing)
    pending = tuple(row.name for row in document.checks if row.check_class == "PENDING")
    check_names = {row.name for row in document.checks}
    missing = tuple(context for context in contexts if context not in check_names)
    if pending or missing:
        return ChecksPending(pending=pending, missing_required=missing)
    if document.merge_state_status != "CLEAN":
        return MergeStateNotClean(document.merge_state_status)
    return None


def pr_merge(
    client: GhClient,
    runner: SubprocessRunner,
    script: Path,
    pr: int,
    *,
    verified_sha: str,
    sleeper: Sleeper,
    clock: Clock,
    store: EventStore,
) -> MergeOutcome:
    """The guarded merge on green (D11): snapshot, guard, merge,
    confirm."""
    document = _snapshot_document(runner, script, pr, store=store, clock=clock, sleeper=sleeper)
    is_draft = _draft_of(client, pr)
    contexts = required_contexts(client)

    guard = _first_guard(document, is_draft, contexts, verified_sha)
    if guard is not None:
        client.log_refusal("pr_merge", type(guard).__name__, guard.detail())
        raise guard

    merge = merge_argv(pr)
    log_script_intent(store, clock, argv=merge, subcommand="merge")
    client.call_raw(merge, write=True, classifier=CLASSIFY_MERGE)
    log_script_outcome(store, clock, argv=merge, subcommand="merge", returncode=0)
    return pr_watch_merge(
        client,
        pr,
        interval_seconds=WATCH_INTERVAL_SECONDS,
        timeout_seconds=WATCH_TIMEOUT_SECONDS,
        sleeper=sleeper,
        clock=clock,
    )
