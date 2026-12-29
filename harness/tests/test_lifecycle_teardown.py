"""The guarded teardown verb (plan §3.8, tests 46-54, acceptance item 2).

Every guard's RED test: real fixture pair, ``pytest.raises(Refused)``,
and the recording runner holds **no** ``worktree remove`` argv — plus
the unit-level verdict variant via ``evaluate_guards`` and the scripted
double-evaluation proof (test 51).
"""

from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.capturing import RecordingRealRunner
from fixtures.git_repo import add_worktree, commit, git, git_out, make_repo_pair

from harness.clock import FrozenClock
from harness.errors import Refused, Tooling
from harness.logstore import EventKind, EventStore, show_events
from harness.runner import FakeResult, FakeRunner, RealRunner
from harness.worktrees.lifecycle import (
    GuardRefusal,
    TeardownFacts,
    TeardownRemoved,
    evaluate_guards,
    guard_clean_tree,
    guard_no_live_lease,
    guard_not_main_branch,
    guard_nothing_unpushed,
    guard_path_under_parent,
    teardown,
)

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))

_REMOVAL_GONE = "no worktree remove argv may appear"


def _fresh_pair(tmp_path: Path, *, branch: str = "feature-a") -> tuple[Path, Path]:
    """A fixture pair plus one registered, clean, pushed-contained lane."""
    _upstream, main = make_repo_pair(tmp_path)
    wt = add_worktree(main, branch, f"taskboard-WT-{branch}")
    return main, wt


def _run_teardown(
    tmp_path: Path,
    main: Path,
    path: Path,
    runner: RecordingRealRunner | FakeRunner,
    *,
    parent: Path | None = None,
    proc_root: Path | None = None,
    force: bool = False,
    reason: str | None = None,
    delete_branch: bool = False,
) -> TeardownRemoved:
    return teardown(
        main.resolve(),
        path.resolve(),
        parent=parent if parent is not None else tmp_path.resolve(),
        runner=runner,
        leases_home=tmp_path / "leases",
        proc_root=proc_root if proc_root is not None else tmp_path / "proc-absent",
        store=EventStore(home=tmp_path / "home"),
        clock=_NOW,
        scratch_dir=tmp_path / "scratch",
        run_id="run-1",
        force=force,
        reason=reason,
        delete_branch=delete_branch,
    )


def test_guard_path_outside_parent_refuses(tmp_path: Path) -> None:
    main, wt = _fresh_pair(tmp_path)
    runner = RecordingRealRunner()
    lanes = tmp_path / "lanes"  # the injected parent the guard checks against
    with pytest.raises(Refused) as refused:
        _run_teardown(tmp_path, main, wt, runner, parent=lanes)
    assert refused.value.reason == "NOT_UNDER_PARENT"
    assert not any("worktree" in c and "remove" in c for c in runner.calls)


def test_guard_main_branch_refuses(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    runner = RecordingRealRunner()
    with pytest.raises(Refused) as refused:
        _run_teardown(tmp_path, main, main, runner)  # the main checkout itself
    assert refused.value.reason == "MAIN_BRANCH"
    assert not any("worktree" in c and "remove" in c for c in runner.calls)


def test_guard_live_lease_refuses(tmp_path: Path) -> None:
    main, wt = _fresh_pair(tmp_path)
    from harness.cache.target_dir import resolve_slug
    from harness.worktrees.leases import mint_lease

    slug = resolve_slug(
        main.resolve(),
        "feature-a",
        RealRunner(),
        env={"TASKBOARD_TARGET_ROOT": str(tmp_path / "targets")},
    )
    mint_lease(
        tmp_path / "leases", slug, run_id="run-1", stage=2, clock=_NOW, proc_root=Path("/proc")
    )
    runner = RecordingRealRunner()
    with pytest.raises(Refused) as refused:
        _run_teardown(tmp_path, main, wt, runner, proc_root=Path("/proc"))
    assert refused.value.reason == "LIVE_LEASE"
    assert not any("worktree" in c and "remove" in c for c in runner.calls)


def test_guard_dirty_tree_refuses(tmp_path: Path) -> None:
    main, wt = _fresh_pair(tmp_path)
    (wt / "seed").write_text("edited\n", encoding="utf-8")
    runner = RecordingRealRunner()
    with pytest.raises(Refused) as refused:
        _run_teardown(tmp_path, main, wt, runner)
    assert refused.value.reason == "DIRTY_TREE"
    assert not any("worktree" in c and "remove" in c for c in runner.calls)
    # --force --reason bypasses exactly this guard: the removal happens.
    runner = RecordingRealRunner()
    removed = _run_teardown(tmp_path, main, wt, runner, force=True, reason="abandoned lane")
    assert isinstance(removed, TeardownRemoved)
    assert not wt.exists()
    removals = [c for c in runner.calls if "worktree" in c and "remove" in c]
    confirmations = [c for c in runner.calls if "worktree" in c and "list" in c]
    assert len(removals) == 1 and len(confirmations) == 1
    assert removals[0][-2:] == ["--force", str(wt.resolve())]


def test_guard_unpushed_refuses(tmp_path: Path) -> None:
    main, wt = _fresh_pair(tmp_path)
    commit(wt, "local only", {"local.txt": "local\n"})
    runner = RecordingRealRunner()
    with pytest.raises(Refused) as refused:
        _run_teardown(tmp_path, main, wt, runner)
    assert refused.value.reason == "UNPUSHED"
    assert not any("worktree" in c and "remove" in c for c in runner.calls)
    git("push", "-q", "origin", "feature-a", cwd=main)
    removed = _run_teardown(tmp_path, main, wt, RecordingRealRunner())
    assert isinstance(removed, TeardownRemoved)


def test_stale_lease_does_not_block_teardown(tmp_path: Path) -> None:
    """Test 32: a stale lease FILE present (dead pid, wrong boot) never
    blocks the removal — only a live lease does (D4)."""
    main, wt = _fresh_pair(tmp_path)
    from harness.worktrees.leases import Lease, save_lease

    save_lease(
        tmp_path / "leases",
        "feature-a",
        Lease(run_id="old", stage=2, pid=1, boot_id="dead-boot", startticks=7, heartbeat_at=""),
    )
    removed = _run_teardown(tmp_path, main, wt, RecordingRealRunner())
    assert isinstance(removed, TeardownRemoved)
    assert not wt.exists()


def test_guards_evaluated_twice_and_dirty_between_refuses(tmp_path: Path) -> None:
    """The scripted divergence: clean at entry, dirty at pre-removal —
    refused, the status argv consulted twice, zero removal argvs (D7)."""
    _upstream, main = _fresh_pair(tmp_path)
    resolved = (tmp_path / "taskboard-WT-feature-a").resolve()
    sha = git_out("rev-parse", "HEAD", cwd=main)
    slug_result = FakeResult(returncode=0, stdout=b"feature-a\n")
    clean = FakeResult(returncode=0, stdout=b"")
    dirty = FakeResult(returncode=0, stdout=b" M seed\n")
    ok = FakeResult(returncode=0)
    # Each evaluation: branch, head, status, merge-base, upstream, slug.
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"feature-a\n"),
            FakeResult(returncode=0, stdout=sha.encode()),
            clean,
            ok,
            FakeResult(returncode=0, stdout=sha.encode()),
            slug_result,
            FakeResult(returncode=0, stdout=b"feature-a\n"),
            FakeResult(returncode=0, stdout=sha.encode()),
            dirty,
            ok,
            FakeResult(returncode=0, stdout=sha.encode()),
            slug_result,
        ]
    )
    with pytest.raises(Refused) as refused:
        _run_teardown(tmp_path, main, resolved, runner)
    assert refused.value.reason == "DIRTY_TREE"
    status_calls = [c for c in runner.calls if c[-2:] == ["status", "--porcelain"]]
    assert len(status_calls) == 2
    assert not any("worktree" in c and "remove" in c for c in runner.calls)


def test_teardown_success_removes_and_confirms(tmp_path: Path) -> None:
    main, wt = _fresh_pair(tmp_path)
    runner = RecordingRealRunner()
    removed = _run_teardown(tmp_path, main, wt, runner)
    assert isinstance(removed, TeardownRemoved)
    assert removed.path == wt.resolve()
    assert removed.deleted_branch is False
    assert not wt.exists()  # the real worktree is gone
    calls: list[list[str]] = runner.calls
    removals = [i for i, c in enumerate(calls) if "worktree" in c and "remove" in c]
    confirmations = [i for i, c in enumerate(calls) if "worktree" in c and "list" in c]
    assert len(removals) == 1 and len(confirmations) == 1
    assert removals[0] < confirmations[0]  # removal, then the list confirmation
    assert calls[removals[0]] == [
        "git",
        "-C",
        str(main.resolve()),
        "worktree",
        "remove",
        "--force",
        str(wt.resolve()),
    ]
    # The guard evaluations were logged with every verdict (P5).
    events = show_events(tmp_path / "home")
    assert [event.kind for event in events] == [EventKind.NOTE, EventKind.NOTE]
    assert events[0].data["evaluation"] == "entry"
    assert events[1].data["evaluation"] == "pre-removal"
    guards = events[0].data["guards"]
    assert isinstance(guards, dict)
    assert guards["clean_tree"] is None


def test_delete_branch_only_when_contained(tmp_path: Path) -> None:
    main, wt = _fresh_pair(tmp_path)
    runner = RecordingRealRunner()
    removed = _run_teardown(tmp_path, main, wt, runner, delete_branch=True)
    assert removed.deleted_branch is True
    assert [c for c in runner.calls if "branch" in c and "-d" in c] == [
        ["git", "-C", str(main.resolve()), "branch", "-d", "feature-a"]
    ]
    assert git("branch", "--list", "feature-a", cwd=main).stdout.decode().strip() == ""
    # The uncontained variant: the unpushed guard refuses first, so no
    # branch -d ever runs.
    pair2 = tmp_path / "pair2"
    pair2.mkdir()
    _upstream2, main2 = make_repo_pair(pair2)
    wt2 = add_worktree(main2, "feature-b", "taskboard-WT-feature-b")
    commit(wt2, "local", {"local.txt": "x\n"})
    runner2 = RecordingRealRunner()
    with pytest.raises(Refused):
        _run_teardown(tmp_path, main2, wt2, runner2, delete_branch=True)
    assert not any("branch" in c and "-d" in c for c in runner2.calls)


def test_removal_failure_is_tooling(tmp_path: Path) -> None:
    _upstream, main = _fresh_pair(tmp_path)
    resolved = (tmp_path / "taskboard-WT-feature-a").resolve()
    sha = git_out("rev-parse", "HEAD", cwd=main)
    ok = FakeResult(returncode=0)
    runner = FakeRunner(
        [
            # entry evaluation: branch, head, status, merge-base, upstream, slug
            FakeResult(returncode=0, stdout=b"feature-a\n"),
            FakeResult(returncode=0, stdout=sha.encode()),
            FakeResult(returncode=0, stdout=b""),
            ok,
            FakeResult(returncode=0, stdout=sha.encode()),
            FakeResult(returncode=0, stdout=b"feature-a\n"),
            # pre-removal evaluation
            FakeResult(returncode=0, stdout=b"feature-a\n"),
            FakeResult(returncode=0, stdout=sha.encode()),
            FakeResult(returncode=0, stdout=b""),
            ok,
            FakeResult(returncode=0, stdout=sha.encode()),
            FakeResult(returncode=0, stdout=b"feature-a\n"),
            # the removal itself fails
            FakeResult(returncode=128, stderr=b"fatal: something"),
        ]
    )
    with pytest.raises(Tooling):
        _run_teardown(tmp_path, main, resolved, runner)
    assert not any("worktree" in c and "list" in c for c in runner.calls)


# --- the unit-level guard verdicts (each guard a named function, D7) ---


def _unit_facts(**overrides: object) -> TeardownFacts:
    defaults: dict[str, object] = {
        "path": Path("/tmp/parent/taskboard-WT-feature"),
        "parent": Path("/tmp/parent"),
        "branch": "feature",
        "lease_live": False,
        "clean": True,
        "contained": True,
        "upstream_sha": "a" * 40,
        "head": "a" * 40,
        "force": False,
        "reason": None,
    }
    defaults.update(overrides)
    return TeardownFacts(**defaults)  # type: ignore[arg-type]


def test_unit_guard_verdicts() -> None:
    assert guard_path_under_parent(_unit_facts()) is None
    outside = _unit_facts(path=Path("/elsewhere/taskboard-WT-x"))
    assert guard_path_under_parent(outside) is GuardRefusal.NOT_UNDER_PARENT
    assert guard_not_main_branch(_unit_facts(branch="feature")) is None
    assert guard_not_main_branch(_unit_facts(branch="main")) is GuardRefusal.MAIN_BRANCH
    assert guard_not_main_branch(_unit_facts(branch=None)) is GuardRefusal.MAIN_BRANCH
    assert guard_no_live_lease(_unit_facts()) is None
    assert guard_no_live_lease(_unit_facts(lease_live=True)) is GuardRefusal.LIVE_LEASE
    assert guard_clean_tree(_unit_facts()) is None
    assert guard_clean_tree(_unit_facts(clean=False)) is GuardRefusal.DIRTY_TREE
    forced = _unit_facts(clean=False, force=True, reason="r")
    assert guard_clean_tree(forced) is None  # the --force --reason bypass
    assert guard_nothing_unpushed(_unit_facts()) is None
    no_remote = _unit_facts(contained=False, upstream_sha=None)
    assert guard_nothing_unpushed(no_remote) is GuardRefusal.UNPUSHED
    no_head = _unit_facts(contained=False, head=None)
    assert guard_nothing_unpushed(no_head) is GuardRefusal.UNPUSHED
    verdicts = evaluate_guards(_unit_facts(lease_live=True, clean=False))
    names = [name for name, refusal in verdicts]
    refusals = {name: refusal for name, refusal in verdicts}
    assert names == [
        "not_main_branch",
        "path_under_parent",
        "no_live_lease",
        "clean_tree",
        "nothing_unpushed",
    ]
    assert refusals["no_live_lease"] is GuardRefusal.LIVE_LEASE
    assert refusals["clean_tree"] is GuardRefusal.DIRTY_TREE
    assert refusals["not_main_branch"] is None and refusals["path_under_parent"] is None
