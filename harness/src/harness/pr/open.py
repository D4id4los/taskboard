"""``pr open``: detect, push with ``-u``, create, read back (D6).

The order is law (the acceptance's ordering pin): the existing-PR read
is the idempotency mechanism — a head with an open PR returns it and
never pushes or creates twice. The create rides the repo-pinned client
(``gh pr create --repo D4id4los/taskboard …``); the body comes from a
file, never argv; the created PR is read back through the same
``pr list`` read instead of parsing ``gh pr create``'s human URL line.

The push is a writing child, so its intent logs before it runs and its
outcome after (D14) — through the client's own store and clock.
"""

from dataclasses import dataclass
from pathlib import Path

from harness.config import REPOSITORY_SLUG
from harness.errors import Refused, Tooling
from harness.gh.client import GhClient, Transport, optional_str, required_int, rows_of
from harness.pr.watch import log_script_intent, log_script_outcome
from harness.runner import SubprocessRunner

#: The default ``ux_line`` of every chunk body (D8): this dispatch has
#: no UX plan in origin — developer tooling, nothing a user of the app
#: can see.
NO_UX_DELTA_LINE = "No UX surface delta: developer tooling, nothing a user of the app can see."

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


def _push_argv(worktree: Path, branch: str) -> list[str]:
    return ["git", "-C", str(worktree), "push", "-u", "origin", branch]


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
) -> OpenOutcome:
    """Detect first, push with ``-u`` second, create third, read back
    fourth (D6). ``main`` is refused outright (AGENTS §8: never work on
    main); a branch read failure is Tooling; a failed push is Tooling."""
    branch_result = runner.run(_branch_argv(worktree))
    if branch_result.returncode != 0:
        raise Tooling("git rev-parse --abbrev-ref HEAD failed")
    branch = branch_result.stdout.decode().strip()
    if branch == "main":
        raise Refused("refusing to open a PR for main")

    existing = _first_open_pr(client, branch)
    if existing is not None:
        return existing

    push = _push_argv(worktree, branch)
    log_script_intent(client.store, client.clock, argv=push, subcommand="push")
    push_result = runner.run(push)
    log_script_outcome(
        client.store, client.clock, argv=push, subcommand="push", returncode=push_result.returncode
    )
    if push_result.returncode != 0:
        raise Tooling("git push failed")

    client.call_ok(pr_create_argv(branch, title, body_path, draft=draft), write=True)

    opened = _first_open_pr(client, branch)
    if opened is None:
        raise Transport("the created PR did not appear in the head listing")
    return OpenedPr(number=opened.number, url=opened.url)
