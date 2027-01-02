"""The queue build's git children (stage-1 chunk-2 plan §4): the argv
builders (pure) and the effects that need a worktree. Every child is
an argv list through the runner seam — never a shell string — and every
writing child logs its intent before it runs and its outcome after
(D5's subcommand vocabulary: ``queue-fetch``, ``queue-cherry-pick``,
``queue-cherry-pick-abort``, ``queue-reset``, ``queue-branch-delete``).

``refs/harness/pull/<pr>`` is the harness's own ref namespace (D2):
fetched from GitHub's ``refs/pull/<pr>/head``, never pushed, never a
branch — the member's head reads deterministically without parsing
``FETCH_HEAD``. The scratch lane shares the main checkout's object
store and refs, so a fetch in the main checkout serves the lane.
"""

from dataclasses import dataclass
from pathlib import Path

from harness.clock import Clock
from harness.errors import Tooling
from harness.logstore import EventStore
from harness.pr.watch import log_script_intent, log_script_outcome
from harness.runner import RunResult, SubprocessRunner


def fetch_argv(main: Path, pr: int) -> list[str]:
    """The member head's fetch into the harness namespace (D2)."""
    return [
        "git",
        "-C",
        str(main),
        "fetch",
        "--quiet",
        "origin",
        f"+refs/pull/{pr}/head:refs/harness/pull/{pr}",
    ]


def rev_parse_argv(worktree: Path, ref: str) -> list[str]:
    """The verify-quiet read of one ref (D2/D5 rows)."""
    return ["git", "-C", str(worktree), "rev-parse", "--verify", "--quiet", ref]


def merges_count_argv(main: Path, head: str) -> list[str]:
    """The linearity read (D4): merge commits in the member's own range."""
    return [
        "git",
        "-C",
        str(main),
        "rev-list",
        "--merges",
        "--count",
        f"origin/main..{head}",
    ]


def commits_count_argv(main: Path, head: str) -> list[str]:
    """The member's own commit count: ``origin/main..<head>`` — zero
    means its head is already on ``main``."""
    return ["git", "-C", str(main), "rev-list", "--count", f"origin/main..{head}"]


def cherry_pick_argv(scratch: Path, head: str) -> list[str]:
    """The member's pick onto the lane (D5): the range is exactly the
    member's own commits — ``main``'s newer commits are not ancestors
    of its head."""
    return ["git", "-C", str(scratch), "cherry-pick", f"origin/main..{head}"]


def cherry_pick_abort_argv(scratch: Path) -> list[str]:
    """The conflict path's abort (D5)."""
    return ["git", "-C", str(scratch), "cherry-pick", "--abort"]


def reset_argv(scratch: Path, base: str) -> list[str]:
    """The rebuild's reset to the new base (D7): the caller passes
    ``origin/main`` (the argv table's spelling)."""
    return ["git", "-C", str(scratch), "reset", "--hard", base]


def branch_delete_argv(main: Path, branch: str) -> list[str]:
    """The local batch branch's delete (D13)."""
    return ["git", "-C", str(main), "branch", "-D", branch]


def _child(runner: SubprocessRunner, argv: list[str]) -> RunResult:
    """One child process; an unstartable binary is could-not-check (the
    ``git/stack.py`` idiom)."""
    try:
        return runner.run(argv)
    except OSError as error:
        raise Tooling("the child process could not be spawned") from error


def _read_sha(runner: SubprocessRunner, argv: list[str]) -> str:
    """One rev-parse read; a nonzero exit or an empty name is Tooling."""
    result = _child(runner, argv)
    if result.returncode != 0:
        raise Tooling("git rev-parse failed")
    sha = result.stdout.decode(errors="replace").strip()
    if not sha:
        raise Tooling("git rev-parse printed no object name")
    return sha


def fetch_member_head(
    runner: SubprocessRunner, store: EventStore, clock: Clock, main: Path, pr: int
) -> str:
    """Fetch the member's head into ``refs/harness/pull/<pr>`` and read
    it (D2). The fetch is a writing child — intent before, outcome
    after; a nonzero exit of either child is Tooling."""
    argv = fetch_argv(main, pr)
    log_script_intent(store, clock, argv=argv, subcommand="queue-fetch")
    result = _child(runner, argv)
    log_script_outcome(
        store, clock, argv=argv, subcommand="queue-fetch", returncode=result.returncode
    )
    if result.returncode != 0:
        raise Tooling("git fetch of the member head failed")
    return _read_sha(runner, rev_parse_argv(main, f"refs/harness/pull/{pr}"))


def _count(runner: SubprocessRunner, argv: list[str], cause: str) -> int:
    """One ``rev-list --count`` read; a nonzero exit or a non-integer
    count is Tooling — never a guessed number."""
    result = _child(runner, argv)
    if result.returncode != 0:
        raise Tooling(f"{cause} failed")
    text = result.stdout.decode(errors="replace").strip()
    try:
        return int(text)
    except ValueError:
        raise Tooling(f"{cause} printed no integer") from None


def member_is_linear(runner: SubprocessRunner, main: Path, head: str) -> bool:
    """True only when ``origin/main..<head>`` carries zero merge commits
    (D4)."""
    return _count(runner, merges_count_argv(main, head), "git rev-list --merges --count") == 0


def member_commit_count(runner: SubprocessRunner, main: Path, head: str) -> int:
    """How many commits the member brings that ``origin/main`` lacks:
    zero means its head is already on ``main`` (a PR merged outside the
    queue) — nothing to pick, and an empty pick range is a git error,
    not a conflict."""
    return _count(runner, commits_count_argv(main, head), "git rev-list --count")


@dataclass(frozen=True)
class Picked:
    """The member's commits are on the lane: the new tip commit and the
    position's TREE id (D5/D17)."""

    tip: str
    tree: str


@dataclass(frozen=True)
class Conflict:
    """The pick failed in any way; the abort ran and the lane is
    verified back at ``pre_tip`` (D5)."""


PickOutcome = Picked | Conflict


def pick_member(
    runner: SubprocessRunner,
    store: EventStore,
    clock: Clock,
    scratch: Path,
    *,
    head: str,
    pre_tip: str,
) -> PickOutcome:
    """Cherry-pick ``origin/main..<head>`` onto the lane (D5). A zero
    exit records the tip and the position's tree; any nonzero exit is
    a conflict for this member: abort, verify the branch is byte-exact
    at ``pre_tip`` (the ``_abort_to_pre_state`` law), report
    :class:`Conflict` — the caller ejects and continues."""
    argv = cherry_pick_argv(scratch, head)
    log_script_intent(store, clock, argv=argv, subcommand="queue-cherry-pick")
    result = _child(runner, argv)
    log_script_outcome(
        store, clock, argv=argv, subcommand="queue-cherry-pick", returncode=result.returncode
    )
    if result.returncode == 0:
        tip = _read_sha(runner, rev_parse_argv(scratch, "HEAD"))
        tree = _read_sha(runner, rev_parse_argv(scratch, "HEAD^{tree}"))
        return Picked(tip=tip, tree=tree)
    _abort_pick(runner, store, clock, scratch, pre_tip=pre_tip)
    return Conflict()


def _abort_pick(
    runner: SubprocessRunner, store: EventStore, clock: Clock, scratch: Path, *, pre_tip: str
) -> None:
    """The conflict path's only children (D5): abort, then verify."""
    argv = cherry_pick_abort_argv(scratch)
    log_script_intent(store, clock, argv=argv, subcommand="queue-cherry-pick-abort")
    result = _child(runner, argv)
    log_script_outcome(
        store,
        clock,
        argv=argv,
        subcommand="queue-cherry-pick-abort",
        returncode=result.returncode,
    )
    if result.returncode != 0:
        raise Tooling("git cherry-pick --abort failed")
    if _read_sha(runner, rev_parse_argv(scratch, "HEAD")) != pre_tip:
        raise Tooling("the aborted pick left the branch elsewhere")


def reset_to(
    runner: SubprocessRunner, store: EventStore, clock: Clock, scratch: Path, *, base: str
) -> str:
    """The rebuild's reset (D7): the lane moves hard to ``base`` (the
    caller passes ``origin/main``); the new head is returned."""
    argv = reset_argv(scratch, base)
    log_script_intent(store, clock, argv=argv, subcommand="queue-reset")
    result = _child(runner, argv)
    log_script_outcome(
        store, clock, argv=argv, subcommand="queue-reset", returncode=result.returncode
    )
    if result.returncode != 0:
        raise Tooling("git reset --hard failed")
    return _read_sha(runner, rev_parse_argv(scratch, "HEAD"))


def read_head(runner: SubprocessRunner, scratch: Path) -> str:
    """The lane's tip commit (§5 step 6 reads it before the teardown)."""
    return _read_sha(runner, rev_parse_argv(scratch, "HEAD"))


def delete_branch(
    runner: SubprocessRunner, store: EventStore, clock: Clock, main: Path, branch: str
) -> bool:
    """The guarded local-branch delete (D13): a nonzero ``branch -D``
    is Tooling only when the branch still resolves afterwards — the
    already-gone branch is the tolerated rebuild shape (plan §13).
    True when this call removed it, False when it was already gone."""
    argv = branch_delete_argv(main, branch)
    log_script_intent(store, clock, argv=argv, subcommand="queue-branch-delete")
    result = _child(runner, argv)
    log_script_outcome(
        store,
        clock,
        argv=argv,
        subcommand="queue-branch-delete",
        returncode=result.returncode,
    )
    if result.returncode == 0:
        return True
    still = _child(runner, rev_parse_argv(main, f"refs/heads/{branch}"))
    if still.returncode == 0:
        raise Tooling("git branch -D failed")
    return False
