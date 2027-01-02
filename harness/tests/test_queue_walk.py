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

from harness.config import QUEUE_MODE, QUEUE_POLL_LIMIT, QUEUE_POLL_SECONDS
from harness.dispatch.ledger import (
    Run,
    RunState,
    force_state,
    get_or_create_run,
    get_run,
    update_run,
)
from harness.dispatch.orchestrator import RunSpec, Seams, Verdict, run_dispatch
from harness.errors import ExitCode
from harness.gh.pulls import merged_pulls_argv, pull_get_argv
from harness.gh.runs import ci_pull_runs_argv
from harness.logstore import EventKind, show_events
from harness.pr.merge import merge_argv, pr_draft_argv
from harness.queue.errors import NoEvidenceRun
from harness.queue.rows import BatchState, EntryState
from harness.queue.store import batch_in_flight, eject_entry, enqueue, get_entry, transition_entry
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


def _ship_and_merge_children(world: World, *, script_labels: bool = True) -> None:
    """Full walk children from ``run_dispatch(..., no_merge=False)``
    through ``DONE``."""
    merge_sha = "m" * 40
    world.script_gh(
        FakeResult(returncode=0, stdout=b"[]"),  # pr_open ExistingPr check
        FakeResult(returncode=0),  # gh pr create
        FakeResult(
            returncode=0,
            stdout=json.dumps([{"number": ISSUE, "url": f"https://x/pr/{ISSUE}"}]).encode(),
        ),  # pr_open read-back
    )
    world.script_pull()  # verify_pr_facts pull
    world.script_gh(
        FakeResult(
            returncode=0, stdout=json.dumps({"body": f"Closes #{ISSUE}"}).encode()
        ),  # verify_pr_facts body
    )
    world.script_pull()  # _record_pr_facts
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(merge_sha)
    if script_labels:
        world.script_gh(
            FakeResult(
                returncode=0, stdout=json.dumps({"isDraft": False, "labels": []}).encode()
            ),  # _merge draft/labels
        )
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps([world.green_main_run()]).encode()),  # main CI
        FakeResult(returncode=0),  # gh pr merge
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": merge_sha}}).encode(),
        ),  # _merge confirmation
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": merge_sha}}).encode(),
        ),  # _finish_flow confirmation
    )
    world.script_pull()  # _finish_flow pull_get
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": ""}).encode()),  # run_closures body
    )


def _ship_only_children(world: World) -> None:
    """Children from ``run_dispatch`` up to the ``MERGING`` arm (no merge
    children — used when ``MERGING`` waits or forms a batch instead of
    merging)."""
    world.script_gh(
        FakeResult(returncode=0, stdout=b"[]"),  # pr_open ExistingPr check
        FakeResult(returncode=0),  # gh pr create
        FakeResult(
            returncode=0,
            stdout=json.dumps([{"number": ISSUE, "url": f"https://x/pr/{ISSUE}"}]).encode(),
        ),  # pr_open read-back
    )
    world.script_pull()  # verify_pr_facts pull
    world.script_gh(
        FakeResult(
            returncode=0, stdout=json.dumps({"body": f"Closes #{ISSUE}"}).encode()
        ),  # verify_pr_facts body
    )
    world.script_pull()  # _record_pr_facts
    world.script_reconcile_uptodate()
    world.script_watch_green()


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


def test_shadow_logs_the_decision_and_writes_no_row(tmp_path: Path) -> None:
    """D7, D19: in shadow mode the walk logs ONE dispatch.queue NOTE with
    its facts (even when main moved so the decision is form_batch), writes
    NO queue_entry row, and merges as today."""
    world = make_world(tmp_path)
    assert world.seams.queue_mode == QUEUE_MODE == "shadow"
    _script_evidence_run(world, database_id=7100, created_at="2026-12-30T11:00:00Z")
    # Main moved AFTER the evidence run started -> shadow decides form_batch,
    # logs it, writes nothing, and still merges.
    world.runner.standing(
        merged_pulls_argv(100),
        FakeResult(
            returncode=0,
            stdout=json.dumps(
                [
                    {
                        "number": 99,
                        "mergedAt": "2026-12-30T11:30:00Z",
                        "headRefOid": "a" * 40,
                    }
                ]
            ).encode(),
        ),
    )
    _ship_and_merge_children(world)

    spec = RunSpec(plan_path=world.plan_path, chunk=9, no_merge=False)
    outcome = run_dispatch(world.seams, spec)
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED

    # The guarded merge argv ran exactly once despite form_batch in shadow.
    assert [argv for argv in world.runner.calls if argv == merge_argv(ISSUE)] != []
    assert len([argv for argv in world.runner.calls if argv == merge_argv(ISSUE)]) == 1

    # No queue_entry row written in shadow mode.
    assert world.ledger.execute("SELECT COUNT(*) FROM queue_entry").fetchone()[0] == 0
    notes = [
        event.data
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.queue"
    ]
    assert len(notes) == 1
    assert notes[0]["action"] == "decide"
    assert notes[0]["mode"] == "shadow"
    assert notes[0]["decision"] == "form_batch"
    assert notes[0]["evidence_run"] == 7100
    assert notes[0]["merges_since"] == 1
    assert notes[0]["batch_id"] is None


def test_shadow_no_evidence_logs_note_and_merges(tmp_path: Path) -> None:
    """D19: in shadow mode an absent evidence run is never a refusal —
    the NOTE records ``decision == 'no_evidence'`` and the walk merges."""
    world = make_world(tmp_path)
    # Default standing answer for ci_pull_runs_argv is [] (no evidence).
    _ship_and_merge_children(world)

    outcome = run_dispatch(world.seams, RunSpec(plan_path=world.plan_path, chunk=9, no_merge=False))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    assert len([argv for argv in world.runner.calls if argv == merge_argv(ISSUE)]) == 1
    assert world.ledger.execute("SELECT COUNT(*) FROM queue_entry").fetchone()[0] == 0
    notes = [
        event.data
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.queue"
    ]
    assert len(notes) == 1
    assert notes[0]["decision"] == "no_evidence"
    assert notes[0]["evidence_run"] is None


def _park_url_standing(world: World) -> None:
    world.runner.standing(
        pull_get_argv(ISSUE),
        FakeResult(returncode=0, stdout=world.pull_row(ISSUE, "0" * 40)),
    )


def test_enforce_direct_proceeds_to_the_merge(tmp_path: Path) -> None:
    """D6, D10: in enforce mode a lone waiting entry with nothing merged
    since its evidence run started proceeds directly to ``_merge``."""
    world = make_world(tmp_path)
    _script_evidence_run(world, database_id=7200, created_at="2026-12-30T11:00:00Z")
    _script_pr_labels(world, ())
    # Merged BEFORE evidence run started -> nothing merged since -> DIRECT.
    world.runner.standing(
        merged_pulls_argv(100),
        FakeResult(
            returncode=0,
            stdout=json.dumps(
                [{"number": 90, "mergedAt": "2026-12-30T10:00:00Z", "headRefOid": "a" * 40}]
            ).encode(),
        ),
    )
    _ship_and_merge_children(world, script_labels=False)

    outcome = run_dispatch(
        _enforce(world), RunSpec(plan_path=world.plan_path, chunk=9, no_merge=False)
    )
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    assert len([argv for argv in world.runner.calls if argv == merge_argv(ISSUE)]) == 1
    entry = get_entry(world.ledger, ISSUE)
    assert entry is not None
    assert entry.state is EntryState.WAITING
    assert entry.evidence_run_id == 7200


def test_enforce_wait_never_reaches_merge_and_parks_queue_wait(tmp_path: Path) -> None:
    """D6, D10: in enforce mode when a batch is already in flight, a new
    entry waits (never reaches ``_merge``), sleeps QUEUE_POLL_SECONDS
    QUEUE_POLL_LIMIT times, and parks with reason ``queue_wait`` (exit 2,
    row unchanged at MERGING)."""
    world = make_world(tmp_path)
    _script_evidence_run(world, database_id=7201, created_at="2026-12-30T11:00:00Z")
    _script_pr_labels(world, ())
    _park_url_standing(world)
    _ship_only_children(world)
    # Pre-populate an in-flight batch for another PR so decide_entry -> WAIT.
    other_head = "b" * 40
    other, _ = enqueue(
        world.ledger,
        pr=1001,
        branch="dx/other",
        head_sha=other_head,
        evidence_run_id=7100,
        evidence_started_at=datetime(2026, 12, 30, 10, 0, 0, tzinfo=UTC),
        run_id="other-run",
        singleton=False,
        clock=world.clock,
    )
    from harness.queue.store import form_batch

    form_batch(world.ledger, members=[other], base_sha=other_head, clock=world.clock)

    outcome = run_dispatch(
        _enforce(world), RunSpec(plan_path=world.plan_path, chunk=9, no_merge=False)
    )
    assert outcome.state is RunState.MERGING
    assert outcome.verdict is Verdict.PENDING
    assert [argv for argv in world.runner.calls if argv == merge_argv(ISSUE)] == []
    assert world.sleeper.requested == [QUEUE_POLL_SECONDS] * QUEUE_POLL_LIMIT
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.MERGING
    park_notes = [
        event.data
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE
        and event.data.get("verb") == "dispatch.park"
        and event.data.get("reason") == "queue_wait"
    ]
    assert len(park_notes) == 1
    assert park_notes[0]["attempts"] == QUEUE_POLL_LIMIT


def test_enforce_forms_the_batch_and_waits(tmp_path: Path) -> None:
    """D6, D10: when main moved after the evidence run started, enforce
    mode forms a batch atomically and returns Wait('batch_formed')."""
    world = make_world(tmp_path)
    _script_evidence_run(world, database_id=7202, created_at="2026-12-30T11:00:00Z")
    _script_pr_labels(world, ())
    # Main moved AFTER evidence run started -> decide_entry -> FORM_BATCH.
    world.runner.standing(
        merged_pulls_argv(100),
        FakeResult(
            returncode=0,
            stdout=json.dumps(
                [{"number": 91, "mergedAt": "2026-12-30T11:15:00Z", "headRefOid": "a" * 40}]
            ).encode(),
        ),
    )

    from harness.queue.walk import Wait, queue_step

    run = _run_at_merging(world)
    step = queue_step(_enforce(world), run)
    assert isinstance(step, Wait)
    assert step.reason == "batch_formed"
    assert [argv for argv in world.runner.calls if argv == merge_argv(ISSUE)] == []
    entry = get_entry(world.ledger, ISSUE)
    assert entry is not None
    assert entry.state is EntryState.BATCHED
    assert entry.batch_id == 1
    batch = batch_in_flight(world.ledger)
    assert batch is not None
    assert batch.batch_id == 1
    assert batch.state is BatchState.BUILDING
