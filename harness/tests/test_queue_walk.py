"""The walk's queue step (stage-1 chunk-4 plan D5-D13, D16, D19, §8).

Covers the orchestrator's ``MERGING`` arm integration:
- ``ensure_entry``: idempotent enqueue with the walk as owner, ci-fix
  bypass, missing evidence run, re-activation on a new head only;
- ``queue_step``: shadow mode (writes nothing, logs one NOTE per poll,
  merges as today) and enforce mode (waiting/direct/batch/landing/proxy/
  ejection/park/resume).
"""

from __future__ import annotations

import json
from dataclasses import replace
from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.dispatch_world import ISSUE, World, make_world
from fixtures.gh_json import cli_json
from fixtures.git_repo import git

from harness.dispatch.ledger import (
    Run,
    RunState,
    force_state,
    get_or_create_run,
    update_run,
)
from harness.dispatch.orchestrator import Seams
from harness.errors import ExitCode
from harness.gh.runs import ci_pull_runs_argv
from harness.pr.merge import pr_draft_argv
from harness.queue.errors import NoEvidenceRun
from harness.queue.rows import EntryState
from harness.queue.store import eject_entry, enqueue, get_entry, transition_entry
from harness.queue.walk import ensure_entry
from harness.runner import FakeResult


def _run_at_merging(world: World) -> Run:
    """Shape a run row sitting at ``MERGING`` with its worktree and PR
    pinned to the worktree's real HEAD."""
    world.create_worktree()
    world.commit_change()
    head = world.head()
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="p" * 64,
        chunk_id=9,
        clock=world.clock,
    )
    run = update_run(
        world.ledger,
        run.run_id,
        branch=world.branch,
        worktree=str(world.worktree),
        pr=ISSUE,
        verified_sha=head,
    )
    return force_state(
        world.ledger,
        store=world.store,
        clock=world.clock,
        run_id=run.run_id,
        target=RunState.MERGING,
        event_note="fixture_merging",
    )


def _script_evidence_run(
    world: World,
    *,
    head: str | None = None,
    database_id: int = 7001,
    conclusion: str | None = "success",
    status: str = "completed",
    created_at: str = "2026-12-30T11:00:00Z",
) -> None:
    def _answer() -> FakeResult:
        sha = head if head is not None else world.head()
        return FakeResult(
            returncode=0,
            stdout=cli_json(
                {
                    "databaseId": database_id,
                    "headSha": sha,
                    "status": status,
                    "conclusion": conclusion,
                    "createdAt": created_at,
                    "event": "pull_request",
                    "headBranch": world.branch,
                }
            ),
        )

    world.runner.standing_lazy(ci_pull_runs_argv(world.branch), _answer)


def _script_pr_labels(world: World, labels: tuple[str, ...], *, is_draft: bool = False) -> None:
    payload = json.dumps(
        {
            "isDraft": is_draft,
            "labels": [{"name": name} for name in labels],
        }
    ).encode()
    world.runner.standing(
        pr_draft_argv(ISSUE),
        FakeResult(returncode=0, stdout=payload),
    )


def _enforce(world: World) -> Seams:
    return replace(world.seams, queue_mode="enforce")


def test_ensure_entry_enqueues_once_with_the_walk_as_owner(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    run = _run_at_merging(world)
    _script_evidence_run(world, database_id=7001)
    _script_pr_labels(world, ())
    seams = _enforce(world)

    first = ensure_entry(seams, run)
    assert first is not None
    assert first.pr == ISSUE
    assert first.branch == world.branch
    assert first.head_sha == run.verified_sha
    assert first.evidence_run_id == 7001
    assert first.run_id == run.run_id
    assert first.state is EntryState.WAITING
    assert first.singleton is False

    # Idempotent: a second call returns the stored entry without a duplicate write.
    second = ensure_entry(seams, run)
    assert second == first


def test_ensure_entry_reactivates_an_ejected_entry_on_a_new_head_only(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    run = _run_at_merging(world)
    _script_evidence_run(world, database_id=7002)
    _script_pr_labels(world, ())

    old_head = run.verified_sha or ""
    enqueue(
        world.ledger,
        pr=ISSUE,
        branch=world.branch,
        head_sha=old_head,
        evidence_run_id=7000,
        evidence_started_at=datetime(2026, 12, 30, 10, 0, 0, tzinfo=UTC),
        run_id=run.run_id,
        singleton=False,
        clock=world.clock,
    )
    # Move to batched then eject (eject_entry sources from BATCHED).
    transition_entry(
        world.ledger,
        ISSUE,
        sources=frozenset({EntryState.WAITING}),
        target=EntryState.BATCHED,
        clock=world.clock,
    )
    eject_entry(world.ledger, ISSUE, reason="conflict", detail="cherry-pick", clock=world.clock)

    # Same head stays ejected.
    same = ensure_entry(world.seams, run)
    assert same is not None
    assert same.state is EntryState.EJECTED

    # New head re-activates to WAITING.
    (world.worktree / "harness" / "src" / "fixture.py").write_text("x = 2\n", encoding="utf-8")
    git("add", "--", "harness/src/fixture.py", cwd=world.worktree)
    git("commit", "-q", "-m", "fix(harness): rebase fix (#2399)", cwd=world.worktree)
    new_head = world.head()
    updated_run = update_run(world.ledger, run.run_id, verified_sha=new_head)

    seams = _enforce(world)
    reactivated = ensure_entry(seams, updated_run)
    assert reactivated is not None
    assert reactivated.state is EntryState.WAITING
    assert reactivated.head_sha == new_head
    assert reactivated.evidence_run_id == 7002
    assert get_entry(world.ledger, ISSUE) == reactivated


def test_ensure_entry_refuses_without_an_evidence_run(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    run = _run_at_merging(world)
    _script_pr_labels(world, ())
    seams = _enforce(world)
    # Standing answer is already [] (no qualifying evidence run).
    with pytest.raises(NoEvidenceRun) as exc_info:
        ensure_entry(seams, run)
    assert exc_info.value.pr == ISSUE
    assert exc_info.value.head == run.verified_sha
    assert exc_info.value.exit_code == ExitCode.REFUSED
    assert get_entry(world.ledger, ISSUE) is None


def test_ci_fix_pr_is_never_enqueued(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    run = _run_at_merging(world)
    _script_evidence_run(world, database_id=7003)
    _script_pr_labels(world, ("ci-fix",))
    seams = _enforce(world)

    entry = ensure_entry(seams, run)
    assert entry is None
    assert get_entry(world.ledger, ISSUE) is None
    # Labels are checked once at enqueue time before creating a row.
    assert pr_draft_argv(ISSUE) in world.runner.calls
