"""The cache table (plan §3.9, tests 55-57): per-dir facts, the
doctor-run prune, and the no-apply form that never runs the doctor."""

from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.capturing import RecordingRealRunner
from fixtures.gh_json import pr_list_json
from fixtures.git_repo import add_worktree, make_repo_pair

from harness.cache.status import cache_prune_apply, collect_cache_status
from harness.clock import FrozenClock
from harness.errors import Refused
from harness.gh.client import GhClient
from harness.logstore import EventStore
from harness.runner import FakeResult, FakeRunner, RealRunner
from harness.worktrees.collect import WorktreeFacts, collect

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))


def _gh(tmp_path: Path, scripted: list[bytes] | None = None) -> GhClient:
    return GhClient(
        runner=FakeRunner([FakeResult(returncode=0, stdout=s) for s in (scripted or [])]),
        clock=_NOW,
        sleeper=_NoRetry(),
        store=EventStore(home=tmp_path / "home"),
    )


class _NoRetry:
    def sleep(self, seconds: float) -> None:
        raise AssertionError("no gh read in a cache test may retry")


def _facts(main: Path, tmp_path: Path, target_root: Path) -> list[WorktreeFacts]:
    return collect(
        main.resolve(),
        parent=tmp_path.resolve(),
        git=RealRunner(),
        gh=_gh(tmp_path, [pr_list_json(), pr_list_json()]),
        proc_root=tmp_path / "proc-absent",
        leases_home=tmp_path / "leases",
        target_env={"TASKBOARD_TARGET_ROOT": str(target_root)},
    )


def _planted(target_root: Path) -> dict[str, Path]:
    """Two target dirs: one carrying a .taskboard-branch marker, one
    anonymous."""
    landed = target_root / "feature-a"
    landed.mkdir(parents=True)
    (landed / "debug" / "deps").mkdir(parents=True)
    (landed / "debug" / "deps" / "x").write_text("y", encoding="utf-8")
    (landed / ".taskboard-branch").write_text("feature-a\n", encoding="utf-8")
    anonymous = target_root / "no-branch-marker"
    anonymous.mkdir()
    return {"marked": landed, "anonymous": anonymous}


def test_cache_rows_carry_branch_bytes_warm_used_by_class(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = add_worktree(main, "feature-a", "taskboard-WT-feature-a")
    active_lane = add_worktree(main, "feature-b", "taskboard-WT-feature-b")
    target_root = tmp_path / "targets"
    planted = _planted(target_root)
    active = target_root / "feature-b"
    active.mkdir()
    (active / ".taskboard-branch").write_text("feature-b\n", encoding="utf-8")
    runner = RecordingRealRunner()
    rows = collect_cache_status(
        main.resolve(), target_root, runner, _facts(main, tmp_path, target_root)
    )
    by_path = {row.path: row for row in rows}
    marked = by_path[planted["marked"]]
    assert marked.branch == "feature-a"
    assert marked.bytes_kib > 0  # real du over the planted tree
    assert marked.warm is False  # no warmth marker planted
    assert marked.used_by == wt.resolve()  # a surviving worktree has the branch
    assert marked.doctor_class == "active"  # not evictable while checked out
    anonymous = by_path[planted["anonymous"]]
    assert anonymous.branch is None
    assert anonymous.used_by is None
    assert anonymous.doctor_class == "never proven"
    assert by_path[active].doctor_class == "active"
    assert by_path[active].used_by == active_lane.resolve()
    du_calls = [c for c in runner.calls if c[:1] == ["du"]]
    assert len(du_calls) == 3  # one du per existing dir (D3)


def test_cache_class_landed_requires_contained_refs(tmp_path: Path) -> None:
    """A marked dir whose branch has no surviving worktree and whose
    refs are all contained reads landed (evictable) — D13's mirror."""
    _upstream, main = make_repo_pair(tmp_path)
    target_root = tmp_path / "targets"
    planted = _planted(target_root)  # feature-a: no worktree registered here
    from fixtures.git_repo import git

    git("branch", "feature-a", cwd=main)  # the refs exist and are contained
    rows = collect_cache_status(
        main.resolve(), target_root, RecordingRealRunner(), _facts(main, tmp_path, target_root)
    )
    marked = next(row for row in rows if row.path == planted["marked"])
    assert marked.used_by is None
    assert marked.doctor_class == "landed"


def test_cache_class_unproven_when_refs_missing(tmp_path: Path) -> None:
    """A marked dir whose branch has no refs at all is never proven —
    the doctor's own 'cannot prove landed' KEEP."""
    _upstream, main = make_repo_pair(tmp_path)
    target_root = tmp_path / "targets"
    ghost = target_root / "ghost"
    ghost.mkdir(parents=True)
    (ghost / ".taskboard-branch").write_text("no-such-branch\n", encoding="utf-8")
    rows = collect_cache_status(
        main.resolve(), target_root, RecordingRealRunner(), _facts(main, tmp_path, target_root)
    )
    row = next(r for r in rows if r.path == ghost)
    assert row.doctor_class == "never proven"


def test_cache_prune_apply_runs_doctor_and_refuses_on_floor(tmp_path: Path) -> None:
    pair = tmp_path / "pair1"
    pair.mkdir()
    _upstream, main = make_repo_pair(pair, doctor_exit=1)
    runner = RecordingRealRunner()
    with pytest.raises(Refused) as refused:
        cache_prune_apply(main.resolve(), runner, tmp_path / "scratch1")
    assert refused.value.reason == "DoctorFloor"
    pair2 = tmp_path / "pair2"
    pair2.mkdir()
    _upstream2, main2 = make_repo_pair(pair2, doctor_exit=0)
    runner2 = RecordingRealRunner()
    run = cache_prune_apply(main2.resolve(), runner2, tmp_path / "scratch2")
    assert run.exit_code == 0


def test_cache_prune_without_apply_never_runs_doctor(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path, doctor_exit=0)
    target_root = tmp_path / "targets"
    _planted(target_root)
    runner = RecordingRealRunner()
    collect_cache_status(main.resolve(), target_root, runner, _facts(main, tmp_path, target_root))
    # The no-apply form renders the table only: zero doctor argvs (D20).
    assert not any("worktree-doctor" in " ".join(c) for c in runner.calls)
