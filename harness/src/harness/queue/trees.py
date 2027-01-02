"""The tree check's git children and the pure comparison (stage-1
chunk-3 plan D2/D3/D4, §4): after each landing ``main``'s TREE must
equal the tree the batch tested at that position — GitHub's rebase-merge
writes new commit SHAs, so only a tree can prove the landing (P6).

The fetch names ONE ref (D3): a prune-everything fetch is not the
queue's to issue, and the batch branch is never fetched — its
per-position trees live in the ledger's ``tips``. Could-not-check is
never "equal" (P3): a failed fetch or an unreadable ref raises
:class:`~harness.queue.errors.TreeUnreadable`; an object name that is
not hex is :class:`~harness.errors.Tooling`.
"""

import string
from pathlib import Path

from harness.clock import Clock
from harness.errors import Tooling
from harness.logstore import EventStore
from harness.pr.watch import log_script_intent, log_script_outcome
from harness.queue.decisions import MainPosition
from harness.queue.errors import QueueRowDrift, TreeUnreadable
from harness.queue.git import rev_parse_argv
from harness.queue.rows import QueueBatch
from harness.runner import RunResult, SubprocessRunner

#: The refspellings the tree check reads (plan §4's argv table): the
#: fetched tip and its tree, both under the remote-tracking namespace.
_MAIN_REF = "refs/remotes/origin/main"
_MAIN_TREE_REF = "refs/remotes/origin/main^{tree}"


def fetch_main_argv(main: Path) -> list[str]:
    """The one named ref the queue's reads fetch (D3): ``main`` only."""
    return [
        "git",
        "-C",
        str(main),
        "fetch",
        "--quiet",
        "origin",
        "+refs/heads/main:refs/remotes/origin/main",
    ]


def _child(runner: SubprocessRunner, argv: list[str]) -> RunResult:
    """One child process; an unstartable binary is could-not-check."""
    try:
        return runner.run(argv)
    except OSError as error:
        raise TreeUnreadable("the git child could not be spawned") from error


def _read_object_name(runner: SubprocessRunner, main: Path, ref: str) -> str:
    """One verify-quiet rev-parse read (plan §4): a nonzero exit or an
    empty name is :class:`TreeUnreadable`; a non-hex name is
    :class:`Tooling` — never a guessed object."""
    result = _child(runner, rev_parse_argv(main, ref))
    if result.returncode != 0:
        raise TreeUnreadable(f"git rev-parse failed for {ref}")
    name = result.stdout.decode(errors="replace").strip()
    if not name:
        raise TreeUnreadable(f"git rev-parse printed no object name for {ref}")
    if not all(char in string.hexdigits for char in name):
        raise Tooling(f"git rev-parse printed a non-hex object name for {ref}")
    return name


def fetch_queue_refs(runner: SubprocessRunner, store: EventStore, clock: Clock, main: Path) -> None:
    """The named-ref fetch (D3): a writing child — intent before,
    outcome after; a nonzero exit is :class:`TreeUnreadable`."""
    argv = fetch_main_argv(main)
    log_script_intent(store, clock, argv=argv, subcommand="queue-fetch")
    result = _child(runner, argv)
    log_script_outcome(
        store, clock, argv=argv, subcommand="queue-fetch", returncode=result.returncode
    )
    if result.returncode != 0:
        raise TreeUnreadable("git fetch of main failed")


def read_main_position(
    runner: SubprocessRunner, store: EventStore, clock: Clock, main: Path
) -> MainPosition:
    """Fetch ``main``, then read its SHA and its tree (plan §4): the two
    facts every admission and every post-landing check reads."""
    fetch_queue_refs(runner, store, clock, main)
    sha = _read_object_name(runner, main, _MAIN_REF)
    tree = _read_object_name(runner, main, _MAIN_TREE_REF)
    return MainPosition(sha=sha, tree=tree)


def landing_tree_matches(main: MainPosition, expected_tree: str) -> bool:
    """The post-landing comparison (D2): trees, never commit SHAs —
    the landed member's commits are rebase-merged copies."""
    return main.tree == expected_tree


def expected_tree(batch: QueueBatch, position: int) -> str:
    """The tree the batch tested at ``position`` (plan §4):
    ``tips[position - 1]``; a position without a recorded tree is ledger
    drift — loud, never guessed."""
    index = position - 1
    if index < 0 or index >= len(batch.tips):
        raise QueueRowDrift(f"batch {batch.batch_id} carries no tree for position {position}")
    return batch.tips[index]
