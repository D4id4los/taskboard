"""The stacked-PR rebase dance (stage-1 plan §3.2): the happy path,
every guard refusal, the conflict abort, the pair-failure legs, the
up-to-date skip and the P5 logging table.

Real git only inside the fixture repositories (``fixtures/stack_repo``);
the verification pair is scripted (``PairScriptedRunner``) and never
executed; every assertion is typed or structural — never message text.
"""

from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.git_repo import git_out
from fixtures.stack_repo import (
    PairScriptedRunner,
    fully_landed,
    make_stack_fixture,
    stack_conflict_fixture,
)

from harness.clock import Clock, FrozenClock
from harness.errors import Refused, Tooling
from harness.git.stack import RebaseOutcome, rebase_stack
from harness.logstore import Event, EventKind, EventStore, show_events
from harness.pr.watch import RebaseConflict
from harness.runner import FakeResult, FakeRunner

_FROZEN = FrozenClock(datetime(2026, 1, 1, 12, 0, 0, tzinfo=UTC))


def _store(tmp_path: Path) -> EventStore:
    return EventStore(home=tmp_path / "home")


def _pair_runner(*scripted: FakeResult) -> PairScriptedRunner:
    return PairScriptedRunner(list(scripted))


def _gate_run_events(home: Path) -> list[Event]:
    return [event for event in show_events(home) if event.kind is EventKind.GATE_RUN]


def _refusal_events(home: Path) -> list[Event]:
    return [event for event in show_events(home) if event.kind is EventKind.REFUSAL]


def _frozen_clock() -> Clock:
    return _FROZEN


def test_rebase_stack_happy_path_drops_duplicates_and_pushes(tmp_path: Path) -> None:
    fx = make_stack_fixture(tmp_path)
    runner = _pair_runner(FakeResult(returncode=0), FakeResult(returncode=0))
    outcome = rebase_stack(
        runner,
        _store(tmp_path),
        _frozen_clock(),
        landed=fx.rewritten_tip,
        branch="stack-b",
        worktree=fx.clone,
    )
    assert isinstance(outcome, RebaseOutcome)
    assert outcome.dropped == 2
    assert outcome.rewritten is True
    assert outcome.verified is True
    assert outcome.pushed is True
    assert outcome.failed_stage is None
    assert outcome.branch == "stack-b"
    assert outcome.worktree == fx.clone
    assert outcome.landed_tip == fx.rewritten_tip
    assert outcome.head == git_out("rev-parse", "stack-b", cwd=fx.clone)
    assert outcome.head != outcome.pre_head
    # The fixture's pinned count: ahead 4 -> 2 (the acceptance's count).
    assert int(git_out("rev-list", "--count", "origin/main..stack-b", cwd=fx.clone)) == 2
    # D2's child table, pinned row-for-row.
    calls = runner.calls
    clone = str(fx.clone)
    assert calls[0] == ["git", "-C", clone, "rev-parse", "--abbrev-ref", "HEAD"]
    assert calls[1] == ["git", "-C", clone, "status", "--porcelain"]
    assert calls[2] == ["git", "-C", clone, "fetch", "origin", "--prune"]
    assert calls[3] == [
        "git",
        "-C",
        clone,
        "merge-base",
        "--is-ancestor",
        fx.rewritten_tip,
        "origin/main",
    ]
    assert calls[4] == ["git", "-C", clone, "rev-parse", "HEAD"]
    assert calls[5] == [
        "git",
        "-C",
        clone,
        "rebase",
        "--onto",
        "origin/main",
        fx.rewritten_tip,
        "stack-b",
    ]
    assert calls[6] == ["git", "-C", clone, "rev-parse", "HEAD"]
    assert calls[7] == [
        "git",
        "-C",
        clone,
        "rev-list",
        "--count",
        f"origin/main..{outcome.pre_head}",
    ]
    assert calls[8] == ["git", "-C", clone, "rev-list", "--count", f"origin/main..{outcome.head}"]
    assert calls[9] == ["cargo", "fmt", "--all", "--", "--check"]
    assert calls[10][0] == str(fx.clone / "scripts" / "memory-gate.sh")
    assert calls[10][1:] == [
        "cargo",
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ]
    assert calls[11] == ["git", "-C", clone, "push", "--force-with-lease", "origin", "stack-b"]
    assert len(calls) == 12
    # The pair runs at the rewritten tip's tree (cwd seam, D7/D8); the
    # git children keep the -C spelling and no cwd.
    assert runner.cwds[9] == fx.clone
    assert runner.cwds[10] == fx.clone
    assert runner.cwds[11] is None


def test_rebase_stack_refuses_branch_main(tmp_path: Path) -> None:
    fx = make_stack_fixture(tmp_path)
    runner = _pair_runner()
    with pytest.raises(Refused) as raised:
        rebase_stack(
            runner,
            _store(tmp_path),
            _frozen_clock(),
            landed=fx.rewritten_tip,
            branch="main",
            worktree=fx.clone,
        )
    assert raised.value.reason == "BranchIsMain"
    assert runner.calls == []
    refusals = _refusal_events(tmp_path / "home")
    assert len(refusals) == 1
    assert refusals[0].data["verb"] == "git_rebase_stack"
    assert refusals[0].data["reason_kind"] == "BranchIsMain"


def test_rebase_stack_refuses_worktree_not_on_branch(tmp_path: Path) -> None:
    fx = make_stack_fixture(tmp_path)
    git_out("checkout", "-q", "main", cwd=fx.clone)
    runner = _pair_runner()
    with pytest.raises(Refused) as raised:
        rebase_stack(
            runner,
            _store(tmp_path),
            _frozen_clock(),
            landed=fx.rewritten_tip,
            branch="stack-b",
            worktree=fx.clone,
        )
    assert raised.value.reason == "WorktreeNotOnBranch"
    assert runner.calls == [
        ["git", "-C", str(fx.clone), "rev-parse", "--abbrev-ref", "HEAD"],
    ]
    assert len(_refusal_events(tmp_path / "home")) == 1


def test_rebase_stack_refuses_dirty_worktree(tmp_path: Path) -> None:
    fx = make_stack_fixture(tmp_path)
    (fx.clone / "a.txt").write_text("dirty\n", encoding="utf-8")
    runner = _pair_runner()
    with pytest.raises(Refused) as raised:
        rebase_stack(
            runner,
            _store(tmp_path),
            _frozen_clock(),
            landed=fx.rewritten_tip,
            branch="stack-b",
            worktree=fx.clone,
        )
    assert raised.value.reason == "DirtyWorktree"
    assert runner.calls[1] == ["git", "-C", str(fx.clone), "status", "--porcelain"]
    assert len(runner.calls) == 2
    assert len(_refusal_events(tmp_path / "home")) == 1


def test_rebase_stack_refuses_tip_not_ancestor(tmp_path: Path) -> None:
    fx = make_stack_fixture(tmp_path)
    runner = _pair_runner()
    with pytest.raises(Refused) as raised:
        rebase_stack(
            runner,
            _store(tmp_path),
            _frozen_clock(),
            landed=fx.a2,
            branch="stack-b",
            worktree=fx.clone,
        )
    assert raised.value.reason == "LandedTipNotAncestor"
    assert runner.calls[-1] == [
        "git",
        "-C",
        str(fx.clone),
        "merge-base",
        "--is-ancestor",
        fx.a2,
        "origin/main",
    ]
    assert not any("--onto" in call for call in runner.calls)
    assert len(_refusal_events(tmp_path / "home")) == 1


def test_rebase_stack_conflict_aborts_and_restores(tmp_path: Path) -> None:
    fx = stack_conflict_fixture(tmp_path)
    pre_sha = git_out("rev-parse", "stack-b", cwd=fx.clone)
    runner = _pair_runner()
    with pytest.raises(RebaseConflict):
        rebase_stack(
            runner,
            _store(tmp_path),
            _frozen_clock(),
            landed=fx.rewritten_tip,
            branch="stack-b",
            worktree=fx.clone,
        )
    calls = runner.calls
    assert any("rebase" in call and "--onto" in call for call in calls)
    assert ["git", "-C", str(fx.clone), "rebase", "--abort"] in calls
    # No pair, no push on any conflict path (the acceptance's letter).
    assert not any(call[0] == "cargo" for call in calls)
    assert not any(call[0].endswith("memory-gate.sh") for call in calls)
    assert not any("push" in call for call in calls)
    # The branch is exactly as it was; no rebase state remains.
    assert git_out("rev-parse", "stack-b", cwd=fx.clone) == pre_sha
    assert not (fx.clone / ".git" / "rebase-merge").exists()


def test_rebase_stack_conflict_abort_failure_is_tooling(tmp_path: Path) -> None:
    sha = "a" * 40
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"stack-b\n"),  # on-branch guard
            FakeResult(returncode=0),  # clean-tree guard
            FakeResult(returncode=0),  # fetch
            FakeResult(returncode=0),  # landed-tip guard
            FakeResult(returncode=0, stdout=f"{sha}\n".encode()),  # pre-head
            FakeResult(returncode=1),  # the conflicted rebase
            FakeResult(returncode=128),  # the abort itself fails
        ]
    )
    with pytest.raises(Tooling):
        rebase_stack(
            runner,
            _store(tmp_path),
            _frozen_clock(),
            landed="b" * 40,
            branch="stack-b",
            worktree=tmp_path / "wt",
        )
    assert not any("push" in call for call in runner.calls)


def test_rebase_stack_default_worktree_is_the_current_checkout(tmp_path: Path) -> None:
    fx = make_stack_fixture(tmp_path)
    git_out("checkout", "-q", "main", cwd=fx.clone)
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=f"{fx.clone}\n".encode()),  # toplevel
            FakeResult(returncode=0, stdout=b"main\n"),  # on-branch guard
        ]
    )
    with pytest.raises(Refused) as raised:
        rebase_stack(
            runner,
            _store(tmp_path),
            _frozen_clock(),
            landed=fx.rewritten_tip,
            branch="stack-b",
            worktree=None,
        )
    assert raised.value.reason == "WorktreeNotOnBranch"
    assert runner.calls[0] == ["git", "rev-parse", "--show-toplevel"]
    assert runner.calls[1][:3] == ["git", "-C", str(fx.clone)]


def test_rebase_stack_up_to_date_skips_pair_and_push(tmp_path: Path) -> None:
    fx = make_stack_fixture(tmp_path)
    tip = fully_landed(fx.clone, fx.upstream, fx.b1, fx.b2)
    runner = _pair_runner(FakeResult(returncode=0), FakeResult(returncode=0))
    first = rebase_stack(
        runner,
        _store(tmp_path),
        _frozen_clock(),
        landed=tip,
        branch="stack-b",
        worktree=fx.clone,
    )
    assert first.rewritten is True
    second = rebase_stack(
        runner,
        _store(tmp_path),
        _frozen_clock(),
        landed=tip,
        branch="stack-b",
        worktree=fx.clone,
    )
    assert second.rewritten is False
    assert second.dropped == 0
    assert second.verified is False
    assert second.pushed is False
    assert second.failed_stage is None
    assert second.head == second.pre_head
    first_children = len(runner.calls) - _second_call_children(runner, first)
    assert first_children > 0
    # The second call ran no pair and no push (D11's skip path).
    assert not any(
        call[0] == "cargo" or call[0].endswith("memory-gate.sh") or "push" in call
        for call in runner.calls[first_children:]
    )


def _second_call_children(runner: PairScriptedRunner, first: RebaseOutcome) -> int:
    """Children of the second call: everything after the first call's
    push (the first call ends at its own push argv)."""
    push_argv = [
        "git",
        "-C",
        str(first.worktree),
        "push",
        "--force-with-lease",
        "origin",
        first.branch,
    ]
    index = next(i for i, call in enumerate(runner.calls) if call == push_argv)
    return len(runner.calls) - (index + 1)


def test_rebase_stack_fmt_failure_stops_push(tmp_path: Path) -> None:
    fx = make_stack_fixture(tmp_path)
    runner = _pair_runner(FakeResult(returncode=1))
    outcome = rebase_stack(
        runner,
        _store(tmp_path),
        _frozen_clock(),
        landed=fx.rewritten_tip,
        branch="stack-b",
        worktree=fx.clone,
    )
    assert outcome.failed_stage == "fmt"
    assert outcome.verified is False
    assert outcome.pushed is False
    assert not any(call[0].endswith("memory-gate.sh") for call in runner.calls)
    assert not any("push" in call for call in runner.calls)


def test_rebase_stack_clippy_failure_stops_push(tmp_path: Path) -> None:
    fx = make_stack_fixture(tmp_path)
    runner = _pair_runner(FakeResult(returncode=0), FakeResult(returncode=1))
    outcome = rebase_stack(
        runner,
        _store(tmp_path),
        _frozen_clock(),
        landed=fx.rewritten_tip,
        branch="stack-b",
        worktree=fx.clone,
    )
    assert outcome.failed_stage == "clippy"
    assert outcome.verified is False
    assert outcome.pushed is False
    assert not any("push" in call for call in runner.calls)


def test_rebase_stack_push_failure_is_tooling(tmp_path: Path) -> None:
    sha = "a" * 40
    worktree = tmp_path / "wt"
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"stack-b\n"),
            FakeResult(returncode=0),
            FakeResult(returncode=0),  # fetch
            FakeResult(returncode=0),  # landed-tip guard
            FakeResult(returncode=0, stdout=f"{sha}\n".encode()),
            FakeResult(returncode=0),  # the rebase itself
            FakeResult(returncode=0, stdout=f"{'b' * 40}\n".encode()),
            FakeResult(returncode=0, stdout=b"4\n"),
            FakeResult(returncode=0, stdout=b"2\n"),
            FakeResult(returncode=0),  # fmt
            FakeResult(returncode=0),  # gated clippy
            FakeResult(returncode=1),  # the push fails
        ]
    )
    with pytest.raises(Tooling):
        rebase_stack(
            runner,
            _store(tmp_path),
            _frozen_clock(),
            landed="c" * 40,
            branch="stack-b",
            worktree=worktree,
        )
    push_argv = ["git", "-C", str(worktree), "push", "--force-with-lease", "origin", "stack-b"]
    events = _gate_run_events(tmp_path / "home")
    positions = [i for i, event in enumerate(events) if event.data["argv"] == push_argv]
    assert len(positions) == 2
    assert positions[0] < positions[1]
    assert "returncode" not in events[positions[0]].data
    assert "returncode" in events[positions[1]].data


def test_rebase_stack_logs_intent_and_outcome_for_writers(tmp_path: Path) -> None:
    fx = make_stack_fixture(tmp_path)
    runner = _pair_runner(FakeResult(returncode=0), FakeResult(returncode=0))
    rebase_stack(
        runner,
        _store(tmp_path),
        _frozen_clock(),
        landed=fx.rewritten_tip,
        branch="stack-b",
        worktree=fx.clone,
    )
    calls = runner.calls
    observed: list[tuple[tuple[str, ...], bool]] = []
    for event in _gate_run_events(tmp_path / "home"):
        raw_argv = event.data["argv"]
        assert isinstance(raw_argv, list)
        assert all(isinstance(item, str) for item in raw_argv)
        observed.append((tuple(str(item) for item in raw_argv), "returncode" in event.data))
    assert observed == [
        (tuple(calls[2]), True),  # fetch: one outcome
        (tuple(calls[5]), False),  # rebase: intent, then outcome
        (tuple(calls[5]), True),
        (tuple(calls[9]), True),  # fmt: one outcome
        (tuple(calls[10]), False),  # gated clippy: intent, then outcome
        (tuple(calls[10]), True),
        (tuple(calls[11]), False),  # push: intent, then outcome
        (tuple(calls[11]), True),
    ]
