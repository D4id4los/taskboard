"""End-to-end classification in throwaway repositories (plan §3.3,
tests 19-27): every class once, real git, fake gh, injected paths."""

import json
import subprocess
from datetime import UTC, datetime, timedelta
from pathlib import Path

from fixtures.gh_json import pr_list_json, pr_list_row
from fixtures.git_repo import add_worktree, commit, git, make_repo_pair

from harness.cache.target_dir import resolve_slug
from harness.clock import FrozenClock
from harness.gh.client import GhClient
from harness.logstore import EventStore
from harness.runner import FakeResult, FakeRunner, RealRunner
from harness.worktrees.collect import collect
from harness.worktrees.leases import Lease, mint_lease, save_lease
from harness.worktrees.status import WorktreeClass, classify

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))


def _gh(scripted: list[bytes], tmp_path: Path) -> GhClient:
    return GhClient(
        runner=FakeRunner([FakeResult(returncode=0, stdout=s) for s in scripted]),
        clock=_NOW,
        sleeper=_NoRetry(),
        store=EventStore(home=tmp_path / "home"),
    )


class _NoRetry:
    def sleep(self, seconds: float) -> None:
        raise AssertionError("no gh read in a classification test may retry")


def _run(
    main: Path, tmp_path: Path, gh: GhClient | None = None, *, proc_root: Path | None = None
) -> dict[Path, WorktreeClass]:
    """collect + classify over the fixture pair; class per worktree path."""
    facts = collect(
        main.resolve(),
        parent=tmp_path.resolve(),
        git=RealRunner(),
        gh=gh if gh is not None else _gh([pr_list_json(), pr_list_json()], tmp_path),
        proc_root=proc_root if proc_root is not None else tmp_path / "proc-absent",
        leases_home=tmp_path / "leases",
        target_env={"TASKBOARD_TARGET_ROOT": str(tmp_path / "targets")},
    )
    return {fact.path: classify(fact, now=_NOW.now(), grace_hours=2) for fact in facts}


def _lane(main: Path, branch: str = "feature-a") -> Path:
    return add_worktree(main, branch, f"taskboard-WT-{branch}")


def test_class_active_in_fixture_repo(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = _lane(main)
    classes = _run(main, tmp_path)
    assert classes[wt.resolve()] is WorktreeClass.ACTIVE


def test_class_dirty_in_fixture_repo(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = _lane(main)
    (wt / "seed").write_text("edited\n", encoding="utf-8")
    assert _run(main, tmp_path)[wt.resolve()] is WorktreeClass.DIRTY


def test_class_unpushed_in_fixture_repo(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = _lane(main)
    commit(wt, "local only", {"local.txt": "local\n"})
    assert _run(main, tmp_path)[wt.resolve()] is WorktreeClass.UNPUSHED


def test_class_pr_open_in_fixture_repo(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = _lane(main)
    gh = _gh(
        [pr_list_json(pr_list_row(number=7, state="OPEN")), json.dumps([]).encode()],
        tmp_path,
    )
    assert _run(main, tmp_path, gh)[wt.resolve()] is WorktreeClass.PR_OPEN


def test_class_pr_merged_in_fixture_repo(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = _lane(main)
    gh = _gh(
        [pr_list_json(pr_list_row(number=7, state="MERGED")), json.dumps([]).encode()],
        tmp_path,
    )
    assert _run(main, tmp_path, gh)[wt.resolve()] is WorktreeClass.PR_MERGED


def test_class_pr_closed_in_fixture_repo(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = _lane(main)
    gh = _gh(
        [pr_list_json(pr_list_row(number=7, state="CLOSED")), json.dumps([]).encode()],
        tmp_path,
    )
    assert _run(main, tmp_path, gh)[wt.resolve()] is WorktreeClass.PR_CLOSED


def test_class_stale_in_fixture_repo(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = _lane(main)
    # origin/main advances past the worktree's tip; the tip stays an
    # ancestor (contained, not at tip) — the doctor's REMOVE shape.
    commit(main, "advance", {"adv.txt": "adv\n"})
    git("push", "-q", "origin", "main", cwd=main)
    # The age stamp anchors to the frozen oracle, not the wall clock
    # (AGENTS §5 clock discipline): 10 hours before classify's ``now``,
    # as an epoch so no local-timezone reading enters. The stamp is a
    # real filesystem mtime (the doctor test's touch -d idiom,
    # worktree-doctor-test.sh:8-12), so the real age input is exercised.
    admin = main / ".git" / "worktrees" / wt.name / "gitdir"
    stamp = (_NOW.now() - timedelta(hours=10)).timestamp()
    RealRunner().run(["touch", "-d", f"@{int(stamp)}", str(admin)])
    assert _run(main, tmp_path)[wt.resolve()] is WorktreeClass.STALE


def test_class_foreign_in_fixture_repo(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    orphan = tmp_path / "taskboard-WT-xyz"
    orphan.mkdir()
    classes = _run(main, tmp_path)
    assert classes[orphan] is WorktreeClass.FOREIGN


def test_class_leased_in_fixture_repo(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    wt = _lane(main)
    slug = resolve_slug(
        main.resolve(),
        "feature-a",
        RealRunner(),
        env={"TASKBOARD_TARGET_ROOT": str(tmp_path / "targets")},
    )
    home = tmp_path / "leases"
    mint_lease(home, slug, run_id="run-1", stage=2, clock=_NOW)
    # The live case reads the real /proc for the running test's own
    # identity — the injected /proc the acceptance law permits (D9).
    assert _run(main, tmp_path, proc_root=Path("/proc"))[wt.resolve()] is WorktreeClass.LEASED
    # The stale-lease variant: a dead pid's lease never classifies leased.
    reaped = subprocess.Popen(["true"])
    reaped.wait()
    save_lease(
        home,
        slug,
        Lease(run_id="old", stage=2, pid=reaped.pid, boot_id="b", startticks=1, heartbeat_at=""),
    )
    assert _run(main, tmp_path)[wt.resolve()] is not WorktreeClass.LEASED
