"""The queue build's git children (stage-1 chunk-2 plan §4, §10): real
git in throwaway repository pairs — the private-ref fetch, the
linearity read, the pick with its conflict abort, the rebuild reset,
and the guarded local-branch delete.

Typed assertions only; the fixture pair idiom is ``git_repo.py``'s and
every child is an argv list (no shell string anywhere).
"""

from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.git_repo import add_worktree, commit, git, git_out, make_repo_pair, update_origin_main
from fixtures.intercept import InterceptRunner

from harness.clock import FrozenClock
from harness.errors import Tooling
from harness.logstore import EventKind, EventStore, show_events
from harness.queue.git import (
    Conflict,
    Picked,
    branch_delete_argv,
    cherry_pick_abort_argv,
    cherry_pick_argv,
    commits_count_argv,
    delete_branch,
    fetch_argv,
    fetch_member_head,
    member_commit_count,
    member_is_linear,
    merges_count_argv,
    pick_member,
    reset_argv,
    reset_to,
    rev_parse_argv,
)

_NOW = FrozenClock(datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC))


def _store(tmp_path: Path) -> EventStore:
    return EventStore(home=tmp_path / "home")


def _scratch(main: Path, name: str) -> Path:
    """A detached worktree at ``origin/main`` — the lane's git state
    without the lifecycle ceremony (the build tests exercise ``create``
    itself; these tests observe the children)."""
    path = main.parent / name
    git("worktree", "add", "--detach", str(path), "origin/main", cwd=main)
    return path


def _member(upstream: Path, main: Path, name: str, pr: int, files: dict[str, str]) -> str:
    """A member branch off ``origin/main``, pushed; the upstream gains
    ``refs/pull/<pr>/head`` at its tip (GitHub's pull-head ref)."""
    slug = name.replace("/", "-")
    worktree = add_worktree(main, name, f"wt-{slug}")
    sha = commit(worktree, f"{name} (#2506)", files)
    git("push", "-q", "-u", "origin", name, cwd=worktree)
    git("update-ref", f"refs/pull/{pr}/head", sha, cwd=upstream)
    return sha


def test_argv_builders_are_lists_with_the_pinned_spellings(tmp_path: Path) -> None:
    main = tmp_path / "main"
    scratch = tmp_path / "scratch"
    assert fetch_argv(main, 7) == [
        "git",
        "-C",
        str(main),
        "fetch",
        "--quiet",
        "origin",
        "+refs/pull/7/head:refs/harness/pull/7",
    ]
    assert rev_parse_argv(main, "refs/harness/pull/7") == [
        "git",
        "-C",
        str(main),
        "rev-parse",
        "--verify",
        "--quiet",
        "refs/harness/pull/7",
    ]
    assert merges_count_argv(main, "abc") == [
        "git",
        "-C",
        str(main),
        "rev-list",
        "--merges",
        "--count",
        "origin/main..abc",
    ]
    assert commits_count_argv(main, "abc") == [
        "git",
        "-C",
        str(main),
        "rev-list",
        "--count",
        "origin/main..abc",
    ]
    assert cherry_pick_argv(scratch, "abc") == [
        "git",
        "-C",
        str(scratch),
        "cherry-pick",
        "origin/main..abc",
    ]
    assert cherry_pick_abort_argv(scratch) == [
        "git",
        "-C",
        str(scratch),
        "cherry-pick",
        "--abort",
    ]
    assert reset_argv(scratch, "origin/main") == [
        "git",
        "-C",
        str(scratch),
        "reset",
        "--hard",
        "origin/main",
    ]
    assert branch_delete_argv(main, "queue/1") == [
        "git",
        "-C",
        str(main),
        "branch",
        "-D",
        "queue/1",
    ]


def test_fetch_member_head_reads_the_private_ref(tmp_path: Path) -> None:
    upstream, main = make_repo_pair(tmp_path)
    pushed = _member(upstream, main, "feat/one", 7, {"one.txt": "1\n"})
    head = fetch_member_head(InterceptRunner(), _store(tmp_path), _NOW, main, 7)
    assert head == pushed


def test_fetch_member_head_logs_intent_then_outcome(tmp_path: Path) -> None:
    upstream, main = make_repo_pair(tmp_path)
    pushed = _member(upstream, main, "feat/one", 7, {"one.txt": "1\n"})
    runner = InterceptRunner()
    head = fetch_member_head(runner, _store(tmp_path), _NOW, main, 7)
    assert head == pushed
    (fetch_index,) = [i for i, c in enumerate(runner.calls) if "fetch" in c]
    assert runner.calls[fetch_index] == fetch_argv(main, 7)
    events = [e for e in show_events(tmp_path / "home") if e.kind is EventKind.GATE_RUN]
    assert len(events) == 2
    assert events[0].data["subcommand"] == "queue-fetch"
    assert events[0].data["argv"] == fetch_argv(main, 7)
    assert "returncode" not in events[0].data
    assert events[1].data["subcommand"] == "queue-fetch"
    assert events[1].data["returncode"] == 0


def test_fetch_failure_is_tooling(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    with pytest.raises(Tooling):
        fetch_member_head(InterceptRunner(), _store(tmp_path), _NOW, main, 404)


def test_member_commit_count_is_zero_once_main_contains_the_head(tmp_path: Path) -> None:
    upstream, main = make_repo_pair(tmp_path)
    pushed = _member(upstream, main, "feat/one", 7, {"one.txt": "1\n"})
    runner = InterceptRunner()
    assert member_commit_count(runner, main, pushed) == 1
    # The PR merged outside the queue: its head is on main — nothing
    # is left to pick.
    git("push", "-q", "origin", f"{pushed}:refs/heads/main", cwd=main)
    update_origin_main(main, pushed)
    assert member_commit_count(runner, main, pushed) == 0


def test_member_is_linear_accepts_a_linear_branch(tmp_path: Path) -> None:
    upstream, main = make_repo_pair(tmp_path)
    head = _member(upstream, main, "feat/one", 7, {"one.txt": "1\n"})
    assert member_is_linear(InterceptRunner(), main, head) is True


def test_member_is_linear_refuses_a_merge_commit(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    worktree = add_worktree(main, "feat/mergey", "wt-mergey")
    commit(worktree, "m1 (#2506)", {"a.txt": "1\n"})
    git("checkout", "-q", "-b", "side", "origin/main", cwd=worktree)
    commit(worktree, "s1 (#2506)", {"b.txt": "1\n"})
    git("checkout", "-q", "feat/mergey", cwd=worktree)
    git("merge", "-q", "--no-ff", "-m", "merge side (#2506)", "side", cwd=worktree)
    head = git_out("rev-parse", "HEAD", cwd=worktree)
    assert member_is_linear(InterceptRunner(), main, head) is False


def test_pick_member_records_the_tip_in_order(tmp_path: Path) -> None:
    upstream, main = make_repo_pair(tmp_path)
    one = _member(upstream, main, "feat/one", 7, {"one.txt": "1\n"})
    two = _member(upstream, main, "feat/two", 8, {"two.txt": "2\n"})
    scratch = _scratch(main, "wt-queue-git")
    base = git_out("rev-parse", "origin/main", cwd=main)
    runner = InterceptRunner()
    picked_one = pick_member(runner, _store(tmp_path), _NOW, scratch, head=one, pre_tip=base)
    assert isinstance(picked_one, Picked)
    picked_two = pick_member(
        runner, _store(tmp_path), _NOW, scratch, head=two, pre_tip=picked_one.tip
    )
    assert isinstance(picked_two, Picked)
    # Each position's tree is its pick's tree (D17: tips hold TREE ids
    # — HEAD^{tree} — never commit SHAs).
    assert picked_one.tree == git_out("rev-parse", f"{picked_one.tip}^{{tree}}", cwd=main)
    assert picked_two.tree == git_out("rev-parse", f"{picked_two.tip}^{{tree}}", cwd=main)
    assert picked_two.tip == git_out("rev-parse", "HEAD", cwd=scratch)
    # The landing order is the commit order on the lane: the picks are
    # new SHAs (cherry-pick rewrites), so the order asserts on the
    # files each pick introduces.
    order = git_out("rev-list", "--reverse", f"origin/main..{picked_two.tip}", cwd=main)
    commits = order.splitlines()
    assert len(commits) == 2
    first_files = git_out("show", "--name-only", "--format=", commits[0], cwd=main)
    second_files = git_out("show", "--name-only", "--format=", commits[1], cwd=main)
    assert first_files == "one.txt"
    assert second_files == "two.txt"


def test_pick_member_conflict_restores_the_pre_pick_tip(tmp_path: Path) -> None:
    upstream, main = make_repo_pair(tmp_path)
    one = _member(upstream, main, "feat/one", 7, {"shared.txt": "one\n"})
    two = _member(upstream, main, "feat/two", 8, {"shared.txt": "two\n"})
    scratch = _scratch(main, "wt-queue-git")
    base = git_out("rev-parse", "origin/main", cwd=main)
    runner = InterceptRunner()
    picked_one = pick_member(runner, _store(tmp_path), _NOW, scratch, head=one, pre_tip=base)
    assert isinstance(picked_one, Picked)
    conflict = pick_member(
        runner, _store(tmp_path), _NOW, scratch, head=two, pre_tip=picked_one.tip
    )
    assert isinstance(conflict, Conflict)
    # The scratch branch is exactly where the pick began (D5).
    assert git_out("rev-parse", "HEAD", cwd=scratch) == picked_one.tip
    assert git_out("status", "--porcelain", cwd=scratch) == ""


def test_reset_to_moves_the_branch_to_the_new_base(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    lane = add_worktree(main, "queue/1", "wt-queue-reset")
    commit(lane, "divergent (#2506)", {"lane.txt": "1\n"})
    new_base = commit(main, "main moved (#2506)", {"main.txt": "1\n"})
    update_origin_main(main, new_base)
    head = reset_to(InterceptRunner(), _store(tmp_path), _NOW, lane, base="origin/main")
    assert head == new_base
    assert git_out("rev-parse", "refs/heads/queue/1", cwd=main) == new_base


def test_delete_branch_removes_and_tolerates_a_missing_branch(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    git("branch", "queue/9", cwd=main)
    runner = InterceptRunner()
    assert delete_branch(runner, _store(tmp_path), _NOW, main, "queue/9") is True
    assert git_out("branch", "--list", "queue/9", cwd=main) == ""
    # Already gone: the tolerated path, False, never Tooling (§13).
    assert delete_branch(runner, _store(tmp_path), _NOW, main, "queue/9") is False
