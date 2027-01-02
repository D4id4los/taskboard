"""The tree check (stage-1 chunk-3 plan §4, §10's test_queue_trees.py
catalogue): the named-ref fetch, ``main``'s SHA and tree reads, and the
pure tree comparison. Real git in the fixture pair; could-not-check is
the typed :class:`TreeUnreadable` — never a guessed equality (P3).
"""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.git_repo import add_worktree, commit, git, git_out, make_repo_pair
from fixtures.intercept import InterceptRunner

from harness.clock import Clock, FrozenClock
from harness.dispatch.ledger import connect, migrate
from harness.errors import Tooling
from harness.logstore import EventStore
from harness.queue.errors import QueueRowDrift, TreeUnreadable
from harness.queue.git import rev_parse_argv
from harness.queue.rows import QueueBatch
from harness.queue.store import enqueue, form_batch, get_batch
from harness.queue.trees import (
    expected_tree,
    fetch_main_argv,
    fetch_queue_refs,
    landing_tree_matches,
    read_main_position,
)
from harness.runner import FakeResult

_NOW = FrozenClock(datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC))


def _world(tmp_path: Path) -> tuple[Path, Path, InterceptRunner, EventStore]:
    """The fixture pair (``upstream`` plays origin), an intercepting
    runner (git falls through to the real binary) and a log store."""
    upstream, main = make_repo_pair(tmp_path)
    return upstream, main, InterceptRunner(), EventStore(home=tmp_path / "home")


def _clock() -> Clock:
    return _NOW


def test_fetch_main_updates_origin_main(tmp_path: Path) -> None:
    _upstream, main, runner, store = _world(tmp_path)
    stale = git_out("rev-parse", "refs/remotes/origin/main", cwd=main)
    mover = add_worktree(main, "main-mover", "wt-mover")
    new_sha = commit(mover, "main moves (#2507)", {"main.txt": "moved\n"})
    git("push", "-q", "origin", "main-mover:main", cwd=mover)
    # A push updates the pushing repo's remote-tracking ref too; the
    # fetch is the unit under test, so the clone is made stale by
    # construction before it runs.
    git("update-ref", "refs/remotes/origin/main", stale, cwd=main)
    assert git_out("rev-parse", "refs/remotes/origin/main", cwd=main) != new_sha
    fetch_queue_refs(runner, store, _clock(), main)
    assert git_out("rev-parse", "refs/remotes/origin/main", cwd=main) == new_sha


def test_read_main_position_reads_the_sha_and_its_tree(tmp_path: Path) -> None:
    _upstream, main, runner, store = _world(tmp_path)
    position = read_main_position(runner, store, _clock(), main)
    assert position.sha == git_out("rev-parse", "refs/remotes/origin/main", cwd=main)
    assert position.tree == git_out("rev-parse", "refs/remotes/origin/main^{tree}", cwd=main)


def test_rebased_commits_elsewhere_keep_the_batch_tree(tmp_path: Path) -> None:
    """The fact D2 rests on: the batch's recorded tree matches ``main``
    after the member's commits land as rebase-merged copies — new
    commit SHAs, the same tree."""
    _upstream, main, runner, store = _world(tmp_path)
    member = add_worktree(main, "feat/one", "wt-member")
    sha = commit(member, "feat: one (#2507)", {"one.txt": "1\n"})
    git("push", "-q", "-u", "origin", "feat/one", cwd=member)
    lane = add_worktree(main, "queue/1", "wt-queue")
    git("cherry-pick", sha, cwd=lane)
    tested_tree = git_out("rev-parse", "HEAD^{tree}", cwd=lane)
    landing = add_worktree(main, "landing-sim", "wt-landing")
    git("cherry-pick", sha, cwd=landing, env={"GIT_COMMITTER_DATE": "2027-01-02T10:00:00 +0000"})
    landed_sha = git_out("rev-parse", "HEAD", cwd=landing)
    assert landed_sha != git_out("rev-parse", "HEAD", cwd=lane)
    # The merge lands on the remote; the queue's fetch then reads it.
    git("push", "-q", "origin", "landing-sim:main", cwd=landing)
    position = read_main_position(runner, store, _clock(), main)
    assert position.sha == landed_sha
    assert landing_tree_matches(position, tested_tree) is True


def test_unreadable_main_is_tree_unreadable(tmp_path: Path) -> None:
    _upstream, main, runner, store = _world(tmp_path)
    broken = tmp_path / "not-a-repo"
    broken.mkdir()
    with pytest.raises(TreeUnreadable):
        read_main_position(runner, store, _clock(), broken)
    # An empty object name is could-not-check too (plan D4).
    runner.standing(
        rev_parse_argv(main, "refs/remotes/origin/main"), FakeResult(returncode=0, stdout=b"")
    )
    with pytest.raises(TreeUnreadable):
        read_main_position(runner, store, _clock(), main)


def test_failed_fetch_is_tree_unreadable(tmp_path: Path) -> None:
    _upstream, main, runner, store = _world(tmp_path)
    runner.standing(
        fetch_main_argv(main), FakeResult(returncode=128, stdout=b"", stderr=b"fetch boom")
    )
    with pytest.raises(TreeUnreadable):
        read_main_position(runner, store, _clock(), main)


def test_non_hex_object_name_is_tooling(tmp_path: Path) -> None:
    _upstream, main, runner, store = _world(tmp_path)
    runner.standing(
        rev_parse_argv(main, "refs/remotes/origin/main^{tree}"),
        FakeResult(returncode=0, stdout=b"not-hex\n"),
    )
    with pytest.raises(Tooling):
        read_main_position(runner, store, _clock(), main)


def _batch_with_tips(tmp_path: Path, tips: tuple[str, ...]) -> QueueBatch:
    """A green-shaped batch row carrying ``tips`` as its recorded trees."""
    _upstream, main = make_repo_pair(tmp_path)
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    entry, _verdict = enqueue(
        conn,
        pr=101,
        branch="feat/one",
        head_sha="a" * 40,
        evidence_run_id=1,
        evidence_started_at=_NOW.now(),
        run_id=None,
        singleton=False,
        clock=_NOW,
    )
    base = git_out("rev-parse", "origin/main", cwd=main)
    batch = form_batch(conn, members=[entry], base_sha=base, clock=_NOW)
    conn.execute("UPDATE queue_batch SET tips_json = ?", (json.dumps(list(tips)),))
    rebuilt = get_batch(conn, batch.batch_id)
    assert rebuilt is not None
    return rebuilt


def test_expected_tree_is_position_indexed_and_drift_is_typed(tmp_path: Path) -> None:
    batch = _batch_with_tips(tmp_path, ("t1", "t2"))
    assert expected_tree(batch, 1) == "t1"
    assert expected_tree(batch, 2) == "t2"
    with pytest.raises(QueueRowDrift):
        expected_tree(batch, 3)
