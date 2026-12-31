"""``pr open``: detect, push with ``-u``, create, read back (D6).

The order is law (the acceptance's ordering pin): the existing-PR read
is the idempotency mechanism — a head with an open PR returns it and
never pushes or creates twice. The create rides the repo-pinned client
(``gh pr create --repo D4id4los/taskboard …``); the body comes from a
file, never argv; the created PR is read back through the same
``pr list`` read instead of parsing ``gh pr create``'s human URL line.

The push is a writing child, so its intent logs before it runs and its
outcome after (D14) — one outcome event per retry attempt. The push
carries the bounded unknown-outcome tolerance (#2465 D5.2): git
re-derives the remote state per attempt (a landed push re-runs as a
no-op success; ``--force-with-lease`` re-reads the leased ref), so a
re-issued push is never blind; exit 128 retries through the injected
sleeper and exhausts to the typed Transport (the outcome is unknown —
a park reconciles), any other nonzero exits immediately as the typed
Tooling (a deterministic refusal — a refusal is never retried).
"""

from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Literal

from harness.clock import Clock
from harness.config import REPOSITORY_SLUG
from harness.errors import Refused, Tooling
from harness.gh.client import GhClient, GhPolicy, Transport, optional_str, required_int, rows_of
from harness.logstore import EventStore
from harness.pr.watch import log_script_intent, log_script_outcome
from harness.runner import RunResult, SubprocessRunner
from harness.sleep import Sleeper

#: How the branch's push spells itself (D2.3): a plain ``-u`` push, or
#: ``--force-with-lease -u`` when history was rewritten — never a plain
#: ``--force`` (AGENTS §8).
PushMode = Literal["push", "force-with-lease"]

#: The default ``ux_line`` of every chunk body (D8): this dispatch has
#: no UX plan in origin — developer tooling, nothing a user of the app
#: can see.
NO_UX_DELTA_LINE = "No UX surface delta: developer tooling, nothing a user of the app can see."

#: The git push exit that means the outcome is UNKNOWN (network/transport
#: — git's fatal network errors exit 128): the retryable class of D5.2,
#: decided by the exit code alone, never by parsing stderr. Any other
#: nonzero (a remote rejection, non-fast-forward) is deterministic.
_GIT_PUSH_TRANSPORT_EXIT = 128

_TEMPLATE_DIR = Path(__file__).resolve().parent.parent / "templates" / "pr"


def _load(name: str) -> str:
    """The template file's text (the gh/templates.py loader habit; a
    missing template fails loudly)."""
    return (_TEMPLATE_DIR / name).read_text(encoding="utf-8")


def render_pr_body(
    *,
    summary: str,
    closes_lines: str,
    evidence: str,
    ux_line: str | None = None,
) -> str:
    """The ``body.md`` house layout (Summary / Closes / Stage evidence /
    UX surface) with mechanical substitution."""
    return _load("body.md").format(
        summary=summary,
        closes_lines=closes_lines,
        evidence=evidence,
        ux_line=ux_line if ux_line is not None else NO_UX_DELTA_LINE,
    )


@dataclass(frozen=True)
class ExistingPr:
    """An open PR already exists for the head; nothing was pushed."""

    number: int
    url: str | None


@dataclass(frozen=True)
class OpenedPr:
    """A PR was pushed and created; ref read back from the head listing."""

    number: int
    url: str | None


OpenOutcome = ExistingPr | OpenedPr


def pr_list_head_argv(branch: str) -> list[str]:
    """The existing-PR detection read (D6 step 2)."""
    return [
        "gh",
        "pr",
        "list",
        "--repo",
        REPOSITORY_SLUG,
        "--head",
        branch,
        "--state",
        "open",
        "--json",
        "number,url",
    ]


def pr_create_argv(branch: str, title: str, body_path: Path, *, draft: bool) -> list[str]:
    """The repo-pinned create argv; the body rides ``--body-file``,
    never argv (D6 step 4)."""
    argv = [
        "gh",
        "pr",
        "create",
        "--repo",
        REPOSITORY_SLUG,
        "--base",
        "main",
        "--head",
        branch,
        "--title",
        title,
        "--body-file",
        str(body_path),
    ]
    if draft:
        argv.append("--draft")
    return argv


def _branch_argv(worktree: Path) -> list[str]:
    return ["git", "-C", str(worktree), "rev-parse", "--abbrev-ref", "HEAD"]


def _push_argv(worktree: Path, branch: str, *, force_lease: bool) -> list[str]:
    argv = ["git", "-C", str(worktree), "push"]
    if force_lease:
        argv.append("--force-with-lease")
    argv.extend(["-u", "origin", branch])
    return argv


def push_mode_of(runner: SubprocessRunner, worktree: Path, branch: str) -> PushMode:
    """The ship's push mode (D2.3): the remote-tracking ref absent ->
    plain push; present and an ancestor of HEAD -> plain push; present
    and not an ancestor (history rewritten — the resume-after-a-crash
    case) -> ``force-with-lease``, which leases the remote-tracking ref
    just read (AGENTS §8: ``--force-with-lease`` is mandatory; never a
    plain ``--force``)."""
    remote_ref = f"refs/remotes/origin/{branch}"
    seen = runner.run(["git", "-C", str(worktree), "rev-parse", "--verify", "--quiet", remote_ref])
    if seen.returncode != 0:
        return "push"
    ancestor = runner.run(
        ["git", "-C", str(worktree), "merge-base", "--is-ancestor", remote_ref, "HEAD"]
    )
    if ancestor.returncode == 0:
        return "push"
    return "force-with-lease"


def _push_retrying(
    runner: SubprocessRunner,
    argv: Sequence[str],
    *,
    store: EventStore,
    clock: Clock,
    sleeper: Sleeper,
) -> RunResult:
    """The bounded push retry (D5.2, the D3.2 helper's shape): git
    re-derives the remote state per attempt, so a re-issued push is
    never blind. Exit 128 retries ``GhPolicy().max_attempts`` times
    through the injected sleeper (one outcome event per attempt, D14);
    exhaustion is the typed Transport (the outcome is unknown — the
    walk's park reconciles: the resume recomputes ``push_mode_of``, and
    a landed-but-unacknowledged push reads as a no-op); any other
    nonzero exits immediately as the typed Tooling (a deterministic
    refusal — non-fast-forward and remote-rejected push exit 1)."""
    policy = GhPolicy()
    log_script_intent(store, clock, argv=list(argv), subcommand="push")
    result = runner.run(argv)
    log_script_outcome(
        store, clock, argv=list(argv), subcommand="push", returncode=result.returncode
    )
    for attempt in range(1, policy.max_attempts + 1):
        if result.returncode == 0:
            return result
        if result.returncode != _GIT_PUSH_TRANSPORT_EXIT:
            raise Tooling("git push failed")
        if attempt < policy.max_attempts:
            sleeper.sleep(policy.base_seconds * 2 ** (attempt - 1))
            result = runner.run(argv)
            log_script_outcome(
                store, clock, argv=list(argv), subcommand="push", returncode=result.returncode
            )
    raise Transport(f"retries exhausted after {policy.max_attempts} attempts (git push exited 128)")


def push_branch(
    runner: SubprocessRunner,
    worktree: Path,
    branch: str,
    *,
    force_lease: bool,
    store: EventStore,
    clock: Clock,
    sleeper: Sleeper,
) -> None:
    """The fixup round's own push (D7): ``--force-with-lease`` (no
    ``-u`` — the ship set the upstream), intent logged before the child
    and one outcome event per attempt, through the caller's store — the
    ``pr open`` push's own spelling. Exit 128 exhausts to the typed
    Transport, any other nonzero is the typed Tooling (D5.2); the fixup
    round records the Transport as a park and the Tooling as
    ``fixup:Tooling``."""
    argv = ["git", "-C", str(worktree), "push"]
    if force_lease:
        argv.append("--force-with-lease")
    argv.extend(["origin", branch])
    _push_retrying(runner, argv, store=store, clock=clock, sleeper=sleeper)


def _first_open_pr(client: GhClient, branch: str) -> ExistingPr | None:
    payload = client.call_json(pr_list_head_argv(branch), write=False)
    rows = rows_of(payload, "gh pr list stdout was not a JSON array of objects")
    if not rows:
        return None
    return ExistingPr(number=required_int(rows[0], "number"), url=optional_str(rows[0], "url"))


def pr_open(
    client: GhClient,
    runner: SubprocessRunner,
    worktree: Path,
    *,
    title: str,
    body_path: Path,
    draft: bool,
    push_mode: PushMode = "push",
) -> OpenOutcome:
    """Detect first, push with ``-u`` second, create third, read back
    fourth (D6). ``main`` is refused outright (AGENTS §8: never work on
    main); a branch read failure is Tooling; a failed push is Tooling.
    ``push_mode`` leases the push when history was rewritten (D2.3)."""
    branch_result = runner.run(_branch_argv(worktree))
    if branch_result.returncode != 0:
        raise Tooling("git rev-parse --abbrev-ref HEAD failed")
    branch = branch_result.stdout.decode().strip()
    if branch == "main":
        raise Refused("refusing to open a PR for main")

    existing = _first_open_pr(client, branch)
    if existing is not None:
        return existing

    push = _push_argv(worktree, branch, force_lease=push_mode == "force-with-lease")
    _push_retrying(runner, push, store=client.store, clock=client.clock, sleeper=client.sleeper)

    client.call_ok(pr_create_argv(branch, title, body_path, draft=draft), write=True)

    opened = _first_open_pr(client, branch)
    if opened is None:
        raise Transport("the created PR did not appear in the head listing")
    return OpenedPr(number=opened.number, url=opened.url)
