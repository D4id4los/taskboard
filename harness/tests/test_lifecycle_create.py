"""The guarded create verb (plan §3.6, tests 37-40): real git in the
fixture pair, the fake doctor bytes, every path injected."""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.capturing import RecordingRealRunner
from fixtures.git_repo import git, git_out, make_repo_pair

from harness.clock import FrozenClock
from harness.errors import Refused
from harness.logstore import EventStore
from harness.worktrees.lifecycle import WorktreeCreated, create

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))


def _create(
    main: Path,
    branch: str,
    tmp_path: Path,
    runner: RecordingRealRunner,
    *,
    resume: bool = False,
) -> WorktreeCreated:
    return create(
        main.resolve(),
        branch,
        parent=tmp_path.resolve(),
        runner=runner,
        leases_home=tmp_path / "leases",
        clock=_NOW,
        store=EventStore(home=tmp_path / "home"),
        scratch_dir=tmp_path / "scratch",
        run_id="run-1",
        stage=2,
        resume=resume,
        target_env={"TASKBOARD_TARGET_ROOT": str(tmp_path / "targets")},
    )


def _relative_order(calls: list[list[str]], needles: list[str]) -> bool:
    """Whether the needle-bearing calls appear in the given order."""
    positions = []
    for needle in needles:
        found = [i for i, c in enumerate(calls) if needle in c]
        if not found:
            return False
        positions.append(found[0])
    return positions == sorted(positions) and len(set(positions)) == len(positions)


def test_create_runs_doctor_first_then_add(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    runner = RecordingRealRunner()
    created = _create(main, "feature-x", tmp_path, runner)
    expected_path = tmp_path / "taskboard-WT-feature-x"
    assert isinstance(created, WorktreeCreated)
    assert created.path == expected_path.resolve()
    assert created.branch == "feature-x"
    assert created.head == git_out("rev-parse", "origin/main", cwd=main)
    assert created.target_dir == (tmp_path / "targets" / "feature-x").resolve()
    assert expected_path.exists()  # the real worktree under the injected parent
    order = _relative_order(
        runner.calls,
        [
            "origin/main:scripts/worktree-doctor.sh",
            "bash",
            "fetch",
            "refs/heads/feature-x",
            "worktree",
        ],
    )
    assert order  # doctor-show, doctor-run, fetch, branch checks, add
    add_calls = [c for c in runner.calls if "worktree" in c and "add" in c]
    assert add_calls == [
        [
            "git",
            "-C",
            str(main.resolve()),
            "worktree",
            "add",
            "-b",
            "feature-x",
            str(expected_path.resolve()),
            "origin/main",
        ]
    ]


def test_doctor_floor_refuses_with_zero_adds(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path, doctor_exit=1)
    runner = RecordingRealRunner()
    with pytest.raises(Refused) as refused:
        _create(main, "feature-x", tmp_path, runner)
    assert refused.value.reason == "DoctorFloor"
    assert not any("worktree" in c and "add" in c for c in runner.calls)


def test_existing_branch_refuses_without_resume(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)
    git("branch", "feature-y", cwd=main)  # exists locally, checked out nowhere
    runner = RecordingRealRunner()
    with pytest.raises(Refused):
        _create(main, "feature-y", tmp_path, runner)
    assert not any("worktree" in c and "add" in c for c in runner.calls)
    # --resume allows the existing branch: a plain add, no -b.
    resumed_path = tmp_path / "taskboard-WT-feature-y"
    created = _create(main, "feature-y", tmp_path, runner, resume=True)
    assert created.path == resumed_path.resolve()
    plain_adds = [c for c in runner.calls if "worktree" in c and "add" in c and "-b" not in c]
    assert plain_adds == [
        [
            "git",
            "-C",
            str(main.resolve()),
            "worktree",
            "add",
            str(resumed_path.resolve()),
            "feature-y",
        ]
    ]


def test_create_writes_a_lease(tmp_path: Path) -> None:
    from harness.worktrees.leases import lease_path, load_lease

    _upstream, main = make_repo_pair(tmp_path)
    runner = RecordingRealRunner()
    _create(main, "feature-x", tmp_path, runner, resume=False)
    path = lease_path(tmp_path / "leases", "feature-x")
    lease = load_lease(path)
    assert lease is not None
    assert lease.run_id == "run-1"
    assert lease.stage == 2
    assert lease.heartbeat_at == _NOW.now().isoformat()
    assert json.loads(path.read_text(encoding="utf-8"))["schema"] == "harness/wt/lease"
