"""The collected per-worktree facts (plan §3.2, tests 1-13).

Real git in throwaway repos (D9); ``gh`` is always the fake; ``/proc``
is injected; every path is injected — no test touches a real worktree
or ``/var/tmp/taskboard-target``.
"""

import json
import shutil
from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.capturing import RecordingRealRunner
from fixtures.gh_json import pr_list_json, pr_list_row
from fixtures.git_repo import add_worktree, commit, git, git_out, make_repo_pair, update_origin_main

from harness.clock import FrozenClock
from harness.gh.client import GhClient, Transport
from harness.logstore import EventStore
from harness.runner import FakeResult, FakeRunner, RealRunner
from harness.worktrees.collect import CheckRollup, PrSummary, WorktreeFacts, collect, collect_pr

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))


class _NullSleeper:
    """A sleeper that fails the test if a retry ever backs off."""

    def sleep(self, seconds: float) -> None:
        raise AssertionError("no gh read in a collect test may retry")


def _gh_fake(scripted: list[bytes], tmp_path: Path) -> tuple[GhClient, FakeRunner]:
    runner = FakeRunner([FakeResult(returncode=0, stdout=s) for s in scripted])
    client = GhClient(
        runner=runner,
        clock=_NOW,
        sleeper=_NullSleeper(),
        store=EventStore(home=tmp_path / "home"),
    )
    return client, runner


def _collect(
    main: Path,
    tmp_path: Path,
    *,
    gh: GhClient | None = None,
    target_root: Path | None = None,
    proc_root: Path | None = None,
) -> tuple[list[WorktreeFacts], RecordingRealRunner]:
    """Run collect against a real fixture repo; gh faked, /proc absent.
    The target root always redirects into tmp_path — no test touches
    /var/tmp/taskboard-target (D9)."""
    runner = RecordingRealRunner()
    facts = collect(
        main.resolve(),
        parent=tmp_path.resolve(),
        git=runner,
        gh=gh if gh is not None else _gh_fake([pr_list_json(), pr_list_json()], tmp_path)[0],
        proc_root=proc_root if proc_root is not None else tmp_path / "proc-absent",
        leases_home=tmp_path / "leases",
        target_env={
            "TASKBOARD_TARGET_ROOT": str(target_root if target_root else tmp_path / "targets")
        },
    )
    return facts, runner


def test_porcelain_batch_yields_registered_facts(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    first = add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    second = add_worktree(main, "feature-b", "taskboard-WT-feature-b")
    git("worktree", "lock", str(second), cwd=main)
    facts, runner = _collect(main, tmp_path)
    porcelain_calls = [
        c
        for c in runner.calls
        if c[1:3] == ["-C", str(main.resolve())] and "worktree" in c and "list" in c
    ]
    assert len(porcelain_calls) == 1  # one batched call for all worktrees (D1)
    by_path = {fact.path: fact for fact in facts}
    assert by_path[first.resolve()].branch == "feature-a"
    assert by_path[first.resolve()].locked is False
    assert by_path[second.resolve()].locked is True
    assert all(fact.registered for fact in facts)
    assert all(fact.dir_exists for fact in facts)


def test_dirty_and_untracked_from_one_status_call(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    (wt / "seed").write_text("changed\n", encoding="utf-8")
    (wt / "extra.txt").write_text("untracked\n", encoding="utf-8")
    facts, runner = _collect(main, tmp_path)
    fact = next(f for f in facts if f.path == wt.resolve())
    assert fact.dirty is True
    assert fact.untracked_count == 1
    status_calls = [c for c in runner.calls if c[-2:] == ["status", "--porcelain"]]
    assert status_calls == [["git", "-C", str(wt.resolve()), "status", "--porcelain"]]


def test_unique_contained_cherry_from_main_checkout(tmp_path: Path) -> None:
    upstream, main = make_repo_pair(tmp_path)
    wt = add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    sha = commit(wt, "two", {"two.txt": "two\n"})
    git("push", "-q", "origin", "feature-a", cwd=main)
    # The rebase-merge lands the patch upstream with a shifted committer
    # date, so the SHA differs — the real rebase-merge shape.
    git("cherry-pick", sha, cwd=upstream, env={"GIT_COMMITTER_DATE": "@1900000000"})
    git("fetch", "-q", "origin", cwd=main)  # the clone receives the rewritten commit
    update_origin_main(main, git_out("rev-parse", "HEAD", cwd=upstream))
    fact = next(f for f in _collect(main, tmp_path)[0] if f.path == wt.resolve())
    assert fact.unique_commits == 1  # SHAs differ, so rev-list still counts it
    assert fact.contained is True  # the doctor's cherry predicate (doctor:368-382)


def test_upstream_pushed_ahead_behind(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    commit(wt, "one", {"one.txt": "one\n"})
    git("push", "-q", "origin", "feature-a", cwd=main)
    fact = next(f for f in _collect(main, tmp_path)[0] if f.path == wt.resolve())
    assert fact.pushed is True
    assert fact.ahead == 0
    assert fact.behind == 0
    commit(wt, "two", {"two.txt": "two\n"})
    fact = next(f for f in _collect(main, tmp_path)[0] if f.path == wt.resolve())
    assert fact.pushed is False
    assert fact.ahead == 1


def test_stale_registration_without_dir_still_yields_facts(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    head = git_out("rev-parse", "HEAD", cwd=wt)
    shutil.rmtree(wt)
    facts = _collect(main, tmp_path)[0]
    fact = next(f for f in facts if f.path == wt.resolve())
    assert fact.dir_exists is False
    assert fact.branch == "feature-a"
    assert fact.head == head
    assert fact.contained is True  # computed from the main checkout, not the dir


def test_pr_fact_empty_list_is_none(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    gh, gh_runner = _gh_fake([pr_list_json()], tmp_path)
    facts = _collect(main, tmp_path, gh=gh)[0]
    assert facts[0].pr is None
    assert len(gh_runner.calls) == 1
    assert gh_runner.calls[0][:3] == ["gh", "pr", "list"]
    assert "--head" in gh_runner.calls[0] and "feature-a" in gh_runner.calls[0]


def test_pr_fact_max_number_row_wins(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    rows = (pr_list_row(number=7, state="MERGED"), pr_list_row(number=9, state="OPEN"))
    gh, _ = _gh_fake([pr_list_json(*rows), json.dumps([]).encode()], tmp_path)
    fact = _collect(main, tmp_path, gh=gh)[0][0]
    assert fact.pr == PrSummary(number=9, state="OPEN", merge_state_status="CLEAN")
    assert fact.checks == CheckRollup(total=0, success=0, pending=0, failed=0)


def test_checks_rollup_counts_by_state(tmp_path: Path) -> None:
    rows = (
        {"name": "a", "state": "SUCCESS", "link": None, "startedAt": None, "completedAt": None},
        {"name": "b", "state": "SUCCESS", "link": None, "startedAt": None, "completedAt": None},
        {"name": "c", "state": "PENDING", "link": None, "startedAt": None, "completedAt": None},
    )
    summary, rollup = collect_pr(
        "feature-a",
        _gh_fake([pr_list_json(pr_list_row(number=7)), json.dumps(rows).encode()], tmp_path)[0],
    )
    assert summary is not None and summary.number == 7
    assert rollup == CheckRollup(total=3, success=2, pending=1, failed=0)


def test_target_dir_resolution_via_helper_print_only(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    targets = tmp_path / "targets"
    facts, runner = _collect(main, tmp_path, target_root=targets)
    fact = facts[0]
    assert fact.target is not None
    assert fact.target.path.name == "feature-a"  # the slug spelling of the branch
    assert fact.target.path == targets / "feature-a"
    for call in runner.calls:  # reads never pass --auto (D14)
        assert "--auto" not in call


def test_du_sizes_from_du_not_walk(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    targets = tmp_path / "targets" / "feature-a"
    (targets / "debug" / "deps").mkdir(parents=True)
    (targets / "debug" / "deps" / "blob.bin").write_bytes(b"x" * 4096)
    facts, runner = _collect(main, tmp_path, target_root=targets.parent)
    fact = facts[0]
    assert fact.target is not None
    du_calls = [c for c in runner.calls if c[:1] == ["du"]]
    assert du_calls == [
        ["du", "-sk", "--", str(targets)],
        ["du", "-sk", "--", str(targets / "debug" / "deps")],
    ]
    fresh = RealRunner()
    expected_dir = int(fresh.run(["du", "-sk", "--", str(targets)]).stdout.decode().split()[0])
    expected_sub = int(
        fresh.run(["du", "-sk", "--", str(targets / "debug" / "deps")]).stdout.decode().split()[0]
    )
    assert fact.target.bytes_kib == expected_dir
    assert fact.target.breakdown == {"debug/deps": expected_sub}


def test_warmth_markers_mirror_commit_clippy_mode(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    empty = tmp_path / "t-empty"
    classic = tmp_path / "t-classic"
    new_layout = tmp_path / "t-new"
    # The planted dirs are the slug dirs (<root>/feature-a); the markers
    # are commit-clippy-mode.sh:96-110's pair.
    (classic / "feature-a" / "debug" / ".fingerprint").mkdir(parents=True)
    (classic / "feature-a" / "debug" / ".fingerprint" / "m").write_text("x", encoding="utf-8")
    (new_layout / "feature-a" / "debug" / "build").mkdir(parents=True)
    (new_layout / "feature-a" / "debug" / "build" / "crate").write_text("x", encoding="utf-8")
    for root, warm in ((empty, False), (classic, True), (new_layout, True)):
        fact = _collect(main, tmp_path, target_root=root)[0][0]
        assert fact.target is not None
        assert fact.target.warm is warm


def test_cwd_occupied_via_injected_proc_root(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    first = add_worktree(main, "feature-a", "taskboard-WT-feature-a").resolve()
    second = add_worktree(main, "feature-b", "taskboard-WT-feature-b").resolve()
    proc_root = tmp_path / "proc"
    pid_dir = proc_root / "123"
    pid_dir.mkdir(parents=True)
    (pid_dir / "cwd").symlink_to(first)
    (proc_root / "456").mkdir(parents=True)  # a pid dir without cwd
    (proc_root / "non-numeric").mkdir()  # skipped
    facts = _collect(main, tmp_path, proc_root=proc_root)[0]
    by_path = {fact.path: fact for fact in facts}
    assert by_path[first].cwd_occupied is True
    assert by_path[second].cwd_occupied is False


def test_origin_main_unresolvable_is_a_fact_not_a_crash(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    git("update-ref", "-d", "refs/remotes/origin/main", cwd=main)
    fact = _collect(main, tmp_path)[0][0]
    assert fact.head is not None
    assert fact.at_tip is False
    assert fact.contained is False  # unresolvable origin/main proves nothing
    assert fact.pr is None  # classification still ran end-to-end


def test_collect_pr_wire_drift_is_loud(tmp_path: Path) -> None:
    """The PR fact's identity fields fail loudly on wire drift (D11/R2)."""
    gh, _ = _gh_fake([json.dumps({"number": "not-an-int"}).encode()], tmp_path)
    with pytest.raises(Transport):
        collect_pr("feature-a", gh)


def test_orphan_directory_is_collected_unregistered(tmp_path: Path) -> None:
    """A plain taskboard-WT-* dir under the parent with no registration
    enters the facts with registered=False and no git facts (D5 row 0)."""
    _upstream, main = make_repo_pair(tmp_path)
    add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    orphan = tmp_path / "taskboard-WT-orphan"
    orphan.mkdir()
    facts, _ = _collect(main, tmp_path)
    orphan_fact = next(f for f in facts if f.path == orphan)
    assert orphan_fact.registered is False
    assert orphan_fact.dir_exists is True
    assert orphan_fact.branch is None
    assert orphan_fact.head is None
    assert orphan_fact.dirty is False
