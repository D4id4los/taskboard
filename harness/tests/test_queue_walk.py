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
from collections.abc import Mapping
from dataclasses import replace
from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.dispatch_world import ISSUE, World, make_world
from fixtures.gh_json import cli_json
from fixtures.git_repo import git, git_out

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
from harness.gh.client import GhClient
from harness.gh.pulls import merged_pulls_argv, pull_get_argv
from harness.gh.runs import ci_pull_runs_argv
from harness.logstore import EventKind, show_events
from harness.pr.merge import merge_argv, pr_draft_argv
from harness.queue.decisions import Decision, decide_entry
from harness.queue.errors import NoEvidenceRun
from harness.queue.facts import read_snapshot
from harness.queue.rows import BatchState, EntryState
from harness.queue.store import (
    batch_in_flight,
    eject_entry,
    enqueue,
    get_entry,
    transition_entry,
    waiting_entries,
)
from harness.queue.walk import ensure_entry, queue_seams_of, queue_step
from harness.runner import FakeResult
from harness.sleep import Sleeper


class _SleepAdvancingClock:
    """Clock that advances ONLY on ``sleeper.sleep`` (so non-sleeping
    calls like ``pr_wait`` status reads see a stable clock while
    ``pr_watch_merge`` times out cleanly after its poll interval)."""

    def __init__(self, start: datetime) -> None:
        self._now = start

    def now(self) -> datetime:
        return self._now

    def advance(self, seconds: float) -> None:
        from datetime import timedelta

        self._now += timedelta(seconds=seconds)


class _SleepAdvancingSleeper:
    def __init__(self, clock: _SleepAdvancingClock, inner: Sleeper) -> None:
        self._clock = clock
        self._inner = inner
        self.requested: list[float] = []

    def sleep(self, seconds: float) -> None:
        self._clock.advance(seconds)
        self.requested.append(seconds)
        self._inner.sleep(seconds)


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


def _queue_notes(world: World, *, action: str) -> list[Mapping[str, object]]:
    """The ``dispatch.queue`` NOTEs of one action on the world's trail."""
    return [
        event.data
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE
        and event.data.get("verb") == "dispatch.queue"
        and event.data.get("action") == action
    ]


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
    enqueue_notes = _queue_notes(world, action="enqueue")
    assert len(enqueue_notes) == 1
    assert enqueue_notes[0]["verdict"] == "accepted"
    assert enqueue_notes[0]["evidence_run"] == 7001
    assert enqueue_notes[0]["head"] == run.verified_sha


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


@pytest.mark.parametrize(
    ("merged_rows", "in_flight", "decision", "merges_since"),
    [
        pytest.param([], False, "direct", 0, id="direct"),
        pytest.param(
            [{"number": 99, "mergedAt": "2026-12-30T11:30:00Z", "headRefOid": "a" * 40}],
            False,
            "form_batch",
            1,
            id="main-moved",
        ),
        pytest.param([], True, "wait", 0, id="batch-in-flight"),
    ],
)
def test_shadow_logs_the_decision_and_merges_whatever_it_is(
    tmp_path: Path,
    merged_rows: list[dict[str, object]],
    in_flight: bool,
    decision: str,
    merges_since: int,
) -> None:
    """D7, D14, D19: in shadow the step logs ONE NOTE with the decision
    and its facts, writes no row for the walk's PR, and the walk merges
    exactly as today — whatever the decision was (landings unchanged)."""
    world = make_world(tmp_path)
    assert world.seams.queue_mode == QUEUE_MODE == "shadow"
    _script_evidence_run(world, database_id=7100, created_at="2026-12-30T11:00:00Z")
    world.runner.standing(
        merged_pulls_argv(100),
        FakeResult(returncode=0, stdout=json.dumps(merged_rows).encode()),
    )
    if in_flight:
        from harness.queue.store import form_batch

        other, _ = enqueue(
            world.ledger,
            pr=1001,
            branch="dx/other",
            head_sha="b" * 40,
            evidence_run_id=7101,
            evidence_started_at=datetime(2026, 12, 30, 10, 0, 0, tzinfo=UTC),
            run_id="other-run",
            singleton=False,
            clock=world.clock,
        )
        form_batch(world.ledger, members=[other], base_sha="b" * 40, clock=world.clock)
    _ship_and_merge_children(world)

    spec = RunSpec(plan_path=world.plan_path, chunk=9, no_merge=False)
    outcome = run_dispatch(world.seams, spec)
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED

    # The guarded merge argv ran exactly once whatever the decision was.
    merges = [argv for argv in world.runner.calls if argv == merge_argv(ISSUE)]
    assert len(merges) == 1
    assert get_entry(world.ledger, ISSUE) is None
    notes = _queue_notes(world, action="decide")
    assert len(notes) == 1
    assert notes[0]["mode"] == "shadow"
    assert notes[0]["decision"] == decision
    assert notes[0]["evidence_run"] == 7100
    assert notes[0]["merges_since"] == merges_since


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
    assert entry.state is EntryState.LANDED
    assert entry.evidence_run_id == 7200
    assert waiting_entries(world.ledger) == []


def test_a_direct_landing_leaves_the_next_lone_entry_alone(tmp_path: Path) -> None:
    """D1: the directly-landed entry leaves the waiting set, so the next
    entry whose evidence run postdates that merge is alone again and
    decides DIRECT — not FORM_BATCH on the ghost of the last landing."""
    world = make_world(tmp_path)
    _script_evidence_run(world, database_id=7200, created_at="2026-12-30T11:00:00Z")
    _script_pr_labels(world, ())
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
    assert (
        run_dispatch(
            _enforce(world), RunSpec(plan_path=world.plan_path, chunk=9, no_merge=False)
        ).state
        is RunState.DONE
    )

    later, _ = enqueue(
        world.ledger,
        pr=1002,
        branch="dx/later",
        head_sha="c" * 40,
        evidence_run_id=7300,
        evidence_started_at=datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC),
        run_id="later-run",
        singleton=False,
        clock=world.clock,
    )
    snapshot = read_snapshot(
        queue_seams_of(world.seams), evidence_started_at=later.evidence_started_at
    )
    assert snapshot.waiting == (1002,)
    assert decide_entry(later, snapshot) is Decision.DIRECT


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
    # Every enforce wait is one NOTE with its reason (D11): a wait that
    # never reaches the merge is still visible in the log.
    wait_notes = _queue_notes(world, action="wait")
    assert [note["reason"] for note in wait_notes] == ["queue_wait"] * QUEUE_POLL_LIMIT


def test_batched_entry_without_its_batch_fails_typed(tmp_path: Path) -> None:
    """A ``batched`` entry the ledger does not back — no batch id, no
    batch row, or a batch that ended while the member stayed — is a
    broken invariant: typed ``Tooling``, never a wait no poll could end."""
    from harness.errors import Tooling

    world = make_world(tmp_path)
    run = _run_at_merging(world)
    entry, _ = enqueue(
        world.ledger,
        pr=ISSUE,
        branch=world.branch,
        head_sha=run.verified_sha or "",
        evidence_run_id=7005,
        evidence_started_at=datetime(2026, 12, 30, 11, 0, 0, tzinfo=UTC),
        run_id=run.run_id,
        singleton=False,
        clock=world.clock,
    )
    # Waiting -> batched with no batch id (the store never writes this).
    transition_entry(
        world.ledger,
        ISSUE,
        sources=frozenset({EntryState.WAITING}),
        target=EntryState.BATCHED,
        clock=world.clock,
    )
    assert entry is not None
    with pytest.raises(Tooling):
        queue_step(_enforce(world), run)


def test_enforce_forms_the_batch_and_waits(tmp_path: Path) -> None:
    """D6, D10: when main moved after the evidence run started, enforce
    mode forms a batch atomically and waits (never reaches ``_merge``)."""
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

    # Also verify the full run_dispatch drive loop: poll 1 forms batch 1
    # and returns Wait("batch_formed"), never reaching _merge!
    # Pre-seed an entry in the ledger only? No: test queue_step directly
    # (for the batch_formed transition) AND run_dispatch (with an
    # in-flight batch or a formed batch whose build succeeds/waits).
    # First test queue_step directly on a fresh world:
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


def _tree_of(repo: Path, ref: str = "HEAD") -> str:
    return git_out("rev-parse", f"{ref}^{{tree}}", cwd=repo)


def _seed_green_batch(
    world: World,
    *,
    base_sha: str,
    tips: tuple[str, ...],
    members: tuple[tuple[int, str, str, str | None], ...],
    next_since: datetime | None = None,
    next_position: int = 1,
) -> int:
    """Seed a batch and its members directly in the ledger at ``GREEN``
    (with ``base_sha``, ``tips``, and ``next_since``)."""
    from harness.queue.store import BatchPatch, advance_turn, form_batch, transition_batch

    entries = []
    for pr, branch, head_sha, run_id in members:
        e, _ = enqueue(
            world.ledger,
            pr=pr,
            branch=branch,
            head_sha=head_sha,
            evidence_run_id=7300 + pr,
            evidence_started_at=datetime(2026, 12, 30, 11, 0, 0, tzinfo=UTC),
            run_id=run_id,
            singleton=False,
            clock=world.clock,
        )
        entries.append(e)
    batch = form_batch(world.ledger, members=entries, base_sha=base_sha, clock=world.clock)
    assert transition_batch(
        world.ledger,
        batch.batch_id,
        sources=frozenset({BatchState.BUILDING}),
        target=BatchState.TESTING,
        clock=world.clock,
        patch=BatchPatch(pr=9000 + batch.batch_id, head_sha=base_sha, tips=tips),
    )
    assert transition_batch(
        world.ledger,
        batch.batch_id,
        sources=frozenset({BatchState.TESTING}),
        target=BatchState.GREEN,
        clock=world.clock,
        patch=BatchPatch(next_since=next_since or world.clock.now()),
    )
    pos = 1
    while pos < next_position:
        assert advance_turn(world.ledger, batch.batch_id, expected_position=pos, clock=world.clock)
        pos += 1
    return batch.batch_id


def _batch_pr_row(batch_pr: int, head_oid: str) -> FakeResult:
    return FakeResult(
        returncode=0,
        stdout=json.dumps(
            {
                "number": batch_pr,
                "title": f"queue: #{ISSUE} → main",
                "state": "OPEN",
                "headRefName": "queue/1",
                "baseRefName": "main",
                "headRefOid": head_oid,
                "mergeStateStatus": "CLEAN",
                "mergeable": "MERGEABLE",
                "url": f"https://github.com/D4id4los/taskboard/pull/{batch_pr}",
            }
        ).encode(),
    )


def _status_for_pr(world: World, pr: int, head_oid: str) -> None:
    """Queue one ``pr-watch.sh status`` result naming ``pr`` and ``head_oid``."""
    doc = (
        '{"pr": "'
        + str(pr)
        + '", "state": "OPEN", "mergeStateStatus": "CLEAN",'
        + ' "behind": false, "headRefName": "dx/other",'
        + ' "baseRefName": "main", "headRefOid": "'
        + head_oid
        + '",'
        + ' "counts": {"pass": 1, "fail": 0, "pending": 0, "skip": 0},'
        + ' "advisory": {"pass": 0, "fail": 0, "pending": 0, "skip": 0},'
        + ' "checks": [{"class": "PASS", "name": "CI", "durationSeconds": 10, "url": null}],'
        + ' "failedExcerpts": []}'
    )
    world.script_bash(FakeResult(returncode=0, stdout=doc.encode()))


def _status_for_pr_standing(world: World, pr: int, head_oid: str) -> None:
    from harness.pr.watch import status_child_argv

    doc = (
        '{"pr": "'
        + str(pr)
        + '", "state": "OPEN", "mergeStateStatus": "CLEAN",'
        + ' "behind": false, "headRefName": "dx/other",'
        + ' "baseRefName": "main", "headRefOid": "'
        + head_oid
        + '",'
        + ' "counts": {"pass": 1, "fail": 0, "pending": 0, "skip": 0},'
        + ' "advisory": {"pass": 0, "fail": 0, "pending": 0, "skip": 0},'
        + ' "checks": [{"class": "PASS", "name": "CI", "durationSeconds": 10, "url": null}],'
        + ' "failedExcerpts": []}'
    )
    world.runner.standing(
        status_child_argv(world.seams.script, pr),
        FakeResult(returncode=0, stdout=doc.encode()),
    )
    # Also serve a standing pull_get for other_pr if needed by a park URL read.
    from harness.gh.pulls import pull_get_argv

    world.runner.standing(
        pull_get_argv(pr),
        FakeResult(
            returncode=0,
            stdout=json.dumps(
                {
                    "number": pr,
                    "title": "other PR",
                    "state": "OPEN",
                    "headRefName": "dx/other",
                    "baseRefName": "main",
                    "headRefOid": head_oid,
                    "mergeStateStatus": "CLEAN",
                    "mergeable": "MERGEABLE",
                    "url": f"https://github.com/D4id4los/taskboard/pull/{pr}",
                }
            ).encode(),
        ),
    )


def _finish_flow_only_children(world: World) -> None:
    """Children consumed by ``_finish_flow`` after ``MERGED`` (confirm,
    pull_get, closures body)."""
    merge_sha = "m" * 40
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": merge_sha}}).encode(),
        ),  # _finish_flow confirmation
    )
    world.script_pull()  # _finish_flow pull_get
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": ""}).encode()),  # run_closures body
    )


def test_enforce_lands_when_it_is_my_turn(tmp_path: Path) -> None:
    """D6, D11: batch green at position 1 matching this run's PR ->
    queue_step returns Proceed, ``_merge`` merges the member PR (never
    the batch PR), and ``complete_landing`` verifies the tree, marks
    landed, advances the turn, and finalizes the batch."""
    from harness.gh.pulls import pr_close_argv

    world = make_world(tmp_path)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    world.push_branch()
    head = world.head()
    base_sha = git_out("rev-parse", "origin/main", cwd=world.main)
    tip_tree = _tree_of(world.worktree, "HEAD")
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
    force_state(
        world.ledger,
        store=world.store,
        clock=world.clock,
        run_id=run.run_id,
        target=RunState.MERGING,
        event_note="fixture_merging",
    )
    batch_id = _seed_green_batch(
        world,
        base_sha=base_sha,
        tips=(tip_tree,),
        members=((ISSUE, world.branch, head, run.run_id),),
    )
    assert batch_id == 1
    batch_pr = 9000 + batch_id

    # Simulate GitHub advancing origin/main ONLY when gh pr merge runs
    # (so admit at position 1 sees origin/main == base_sha, and
    # complete_landing's fetch sees origin/main^{tree} == tip_tree!).
    git("push", "-q", str(world.upstream), f"{head}:refs/heads/tmp-landed", cwd=world.main)
    git("branch", "-f", "queue/1", base_sha, cwd=world.main)
    orig_run = world.runner.run

    def _advance_on_merge(argv, *, cwd=None):  # type: ignore[no-untyped-def]
        res = orig_run(argv, cwd=cwd)
        if list(argv) == merge_argv(ISSUE):
            git("update-ref", "refs/heads/main", "refs/heads/tmp-landed", cwd=world.upstream)
        return res

    world.runner.run = _advance_on_merge  # type: ignore[method-assign]

    # Start MERGING directly through _drive? No: seed run at MERGING and
    # enter via resume_run with a direct entry? No: in production a walk
    # reaches MERGING via READY_FOR_MERGE -> MERGING inside _drive (which
    # never runs pr_watch_merge first!). To test the full enforce turn flow
    # from READY_FOR_MERGE -> MERGING -> MERGED -> DONE, set run to
    # READY_FOR_MERGE (or let _drive run from READY_FOR_MERGE) — zero
    # AdvancingClock needed!
    # Wait: resume_run IS how a parked MERGING walk re-enters; if we start
    # from READY_FOR_MERGE for turn/proxy tests, we test the exact MERGING
    # arm without pr_watch_merge! Even better: test the exact MERGING arm
    # via READY_FOR_MERGE -> MERGING here, while the two resume tests test
    # resume_run at MERGING!
    force_state(
        world.ledger,
        store=world.store,
        clock=world.clock,
        run_id=run.run_id,
        target=RunState.READY_FOR_MERGE,
        event_note="fixture_ready",
    )
    world.script_merge_children("m" * 40)
    world.script_gh(
        FakeResult(
            returncode=0, stdout=json.dumps({"isDraft": False, "labels": []}).encode()
        ),  # _merge draft/labels
        FakeResult(returncode=0, stdout=json.dumps([world.green_main_run()]).encode()),  # main CI
        FakeResult(returncode=0),  # gh pr merge (member ISSUE)
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": "m" * 40}}).encode(),
        ),  # _merge confirmation
        _batch_pr_row(batch_pr, head),  # finalize idempotency check
        FakeResult(returncode=0),  # finalize comment batch PR
        FakeResult(returncode=0),  # finalize close batch PR
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": "m" * 40}}).encode(),
        ),  # _finish_flow confirmation
    )
    world.runner.append_lazy(
        "gh",
        lambda: FakeResult(returncode=0, stdout=world.pull_row(ISSUE, head)),
    )  # _finish_flow pull_get
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": ""}).encode()),  # run_closures body
    )

    from harness.dispatch.orchestrator import resume_run

    outcome = resume_run(_enforce(world), run.run_id)
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED

    # Only the member PR was merged — NEVER the batch PR.
    merges = [argv for argv in world.runner.calls if argv[:3] == ["gh", "pr", "merge"]]
    assert merges == [merge_argv(ISSUE)]
    assert all(str(batch_pr) not in argv for argv in merges)
    # Finalize commented on and closed the batch PR.
    assert any(argv[:4] == ["gh", "pr", "comment", str(batch_pr)] for argv in world.runner.calls)
    assert any(argv == pr_close_argv(batch_pr) for argv in world.runner.calls)
    # Entry marked LANDED, turn advanced, batch LANDED.
    entry = get_entry(world.ledger, ISSUE)
    assert entry is not None
    assert entry.state is EntryState.LANDED
    batch_after = batch_in_flight(world.ledger)
    assert batch_after is None
    row_b = world.ledger.execute(
        "SELECT state, next_position FROM queue_batch WHERE batch_id = ?", (batch_id,)
    ).fetchone()
    assert row_b == ("landed", 2)


def test_enforce_proxy_lands_a_stale_turn_holder(tmp_path: Path) -> None:
    """D6, §14: when another member holds the turn and its turn age >=
    TURN_SECONDS (``admission.proxy == True``), this walk proxy-lands it
    through ``land_member(..., proxy=True)``, waits, and on the next poll
    lands its own PR."""
    from datetime import timedelta

    from harness.config import TURN_SECONDS
    from harness.pr.merge import merge_argv as _merge_argv

    world = make_world(tmp_path)
    base_sha = git_out("rev-parse", "origin/main", cwd=world.main)
    other_pr = 3001
    other_branch = "dx/other-stale"

    # Create run worktree FIRST so no branch-exists refusal occurs, then
    # build the two member trees on top of base_sha.
    run = _run_at_merging(world)
    world.push_branch()
    wt_a = tmp_path / "wt-a"
    wt_b = tmp_path / "wt-b"
    git("worktree", "add", "-b", other_branch, str(wt_a), base_sha, cwd=world.main)
    (wt_a / "file_a.txt").write_text("a\n", encoding="utf-8")
    git("add", "file_a.txt", cwd=wt_a)
    git("commit", "-q", "-m", "feat(harness): a (#3001)", cwd=wt_a)
    head_a = git_out("rev-parse", "HEAD", cwd=wt_a)
    tree_a = _tree_of(wt_a, "HEAD")
    git("worktree", "remove", "--force", str(wt_a), cwd=world.main)

    git("worktree", "add", "-b", "tmp-b", str(wt_b), base_sha, cwd=world.main)
    (wt_b / "file_b.txt").write_text("b\n", encoding="utf-8")
    git("add", "file_b.txt", cwd=wt_b)
    git("commit", "-q", "-m", "feat(harness): b (#2399)", cwd=wt_b)
    head_b = git_out("rev-parse", "HEAD", cwd=wt_b)
    git("checkout", "-q", head_a, cwd=wt_b)
    git("cherry-pick", head_b, cwd=wt_b)
    tree_ab = _tree_of(wt_b, "HEAD")
    rebased_a = git_out("commit-tree", tree_a, "-p", base_sha, "-m", "a", cwd=world.main)
    rebased_ab = git_out("commit-tree", tree_ab, "-p", rebased_a, "-m", "ab", cwd=world.main)
    git("worktree", "remove", "--force", str(wt_b), cwd=world.main)

    # Fetch rebased commits into upstream so update-ref sees them later.
    git("push", "-q", str(world.upstream), f"{rebased_a}:refs/heads/tmp-a", cwd=world.main)
    git("push", "-q", str(world.upstream), f"{rebased_ab}:refs/heads/tmp-ab", cwd=world.main)

    git("reset", "--hard", head_b, cwd=world.worktree)
    update_run(world.ledger, run.run_id, verified_sha=head_b)
    refreshed = get_run(world.ledger, run.run_id)
    assert refreshed is not None
    run = refreshed

    stale_since = world.clock.now() - timedelta(seconds=TURN_SECONDS + 10)
    _seed_green_batch(
        world,
        base_sha=base_sha,
        tips=(tree_a, tree_ab),
        members=(
            (other_pr, other_branch, head_a, "dead-walk"),
            (ISSUE, world.branch, head_b, run.run_id),
        ),
        next_since=stale_since,
    )
    git("branch", "-f", "queue/1", base_sha, cwd=world.main)
    _park_url_standing(world)

    orig_run = world.runner.run
    merged_prs: list[int] = []

    def _advance_on_any_merge(argv, *, cwd=None):  # type: ignore[no-untyped-def]
        res = orig_run(argv, cwd=cwd)
        if list(argv) == _merge_argv(other_pr):
            merged_prs.append(other_pr)
            git("update-ref", "refs/heads/main", "refs/heads/tmp-a", cwd=world.upstream)
        elif list(argv) == _merge_argv(ISSUE):
            merged_prs.append(ISSUE)
            git("update-ref", "refs/heads/main", "refs/heads/tmp-ab", cwd=world.upstream)
        return res

    world.runner.run = _advance_on_any_merge  # type: ignore[method-assign]

    _status_for_pr_standing(world, other_pr, head_a)
    # Enter via READY_FOR_MERGE -> MERGING (tests the MERGING arm's proxy
    # landing directly without pr_watch_merge preamble).
    force_state(
        world.ledger,
        store=world.store,
        clock=world.clock,
        run_id=run.run_id,
        target=RunState.READY_FOR_MERGE,
        event_note="fixture_ready",
    )
    batch_pr = 9001
    world.script_merge_children("m" * 40)
    world.script_gh(
        # 1. Proxy merge for other_pr (#3001):
        FakeResult(returncode=0, stdout=json.dumps({"isDraft": False, "labels": []}).encode()),
        FakeResult(returncode=0, stdout=json.dumps([world.green_main_run()]).encode()),
        FakeResult(returncode=0),
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": "a" * 40}}).encode(),
        ),
        # 2. Own merge for ISSUE (#2399) on poll 2:
        FakeResult(returncode=0, stdout=json.dumps({"isDraft": False, "labels": []}).encode()),
        FakeResult(returncode=0, stdout=json.dumps([world.green_main_run()]).encode()),
        FakeResult(returncode=0),
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": "m" * 40}}).encode(),
        ),
        # 3. Finalize batch PR after member 2 lands:
        _batch_pr_row(batch_pr, head_b),
        FakeResult(returncode=0),  # comment
        FakeResult(returncode=0),  # close
        # 4. _finish_flow confirmation:
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": "m" * 40}}).encode(),
        ),
    )
    world.runner.append_lazy(
        "gh",
        lambda: FakeResult(returncode=0, stdout=world.pull_row(ISSUE, head_b)),
    )
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": ""}).encode()),
    )

    from harness.dispatch.orchestrator import resume_run

    outcome = resume_run(_enforce(world), run.run_id)
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    # Member 1 was proxy-landed first, then member 2 (this walk's own PR).
    assert merged_prs == [other_pr, ISSUE]
    e1 = get_entry(world.ledger, other_pr)
    e2 = get_entry(world.ledger, ISSUE)
    assert e1 is not None and e1.state is EntryState.LANDED
    assert e2 is not None and e2.state is EntryState.LANDED
    proxy_notes = [
        event.data
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE
        and event.data.get("verb") == "dispatch.queue"
        and event.data.get("action") == "land"
        and event.data.get("proxy") is True
    ]
    assert len(proxy_notes) == 1
    assert proxy_notes[0]["pr"] == other_pr
    # The walk's one wait — after the proxy landing, before its own turn
    # — names what became of the member it landed.
    assert [note["reason"] for note in _queue_notes(world, action="wait")] == ["proxy_landed"]


def test_already_merged_by_a_proxy_transitions_without_a_merge_argv(tmp_path: Path) -> None:
    """D6, D10: when a proxy already landed this run's PR and completed
    ``after_landing`` (entry is ``landed``), the walk transitions to
    ``MERGED`` without issuing a merge argv and completes finish."""
    world = make_world(tmp_path)
    run = _run_at_merging(world)
    world.push_branch()
    head = run.verified_sha or ""
    # Seed entry already LANDED.
    from harness.queue.store import mark_landed

    enqueue(
        world.ledger,
        pr=ISSUE,
        branch=world.branch,
        head_sha=head,
        evidence_run_id=7400,
        evidence_started_at=datetime(2026, 12, 30, 11, 0, 0, tzinfo=UTC),
        run_id=run.run_id,
        singleton=False,
        clock=world.clock,
    )
    batch_id = _seed_green_batch(
        world,
        base_sha=head,
        tips=(_tree_of(world.worktree, "HEAD"),),
        members=((ISSUE, world.branch, head, run.run_id),),
    )
    mark_landed(world.ledger, ISSUE, batch_id=batch_id, clock=world.clock)

    # resume_run checks pr_watch_merge first (1st MERGED), then _finish_flow
    # checks pr_watch_merge (2nd MERGED), pull_get, closures body.
    merge_sha = "m" * 40
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": merge_sha}}).encode(),
        ),
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": merge_sha}}).encode(),
        ),
    )
    world.script_pull()
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": ""}).encode()),
    )

    from harness.dispatch.orchestrator import resume_run

    outcome = resume_run(_enforce(world), run.run_id)
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    # Zero merge argvs anywhere.
    assert [argv for argv in world.runner.calls if argv[:3] == ["gh", "pr", "merge"]] == []


def test_resume_at_merging_merged_goes_to_merged_without_a_merge(tmp_path: Path) -> None:
    """D12: ``dispatch resume`` at ``MERGING`` checks ``pr_watch_merge``
    first — a merged PR moves to ``MERGED`` (and finishes) with zero
    merge argvs."""
    world = make_world(tmp_path)
    run = _run_at_merging(world)
    world.push_branch()
    merge_sha = "m" * 40
    # pr_watch_merge reads MERGED on first poll, then _finish_flow reads
    # MERGED, pull_get, closures body.
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": merge_sha}}).encode(),
        ),
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": merge_sha}}).encode(),
        ),
    )
    world.script_pull()
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": ""}).encode()),
    )

    from harness.dispatch.orchestrator import resume_run

    outcome = resume_run(_enforce(world), run.run_id)
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    assert [argv for argv in world.runner.calls if argv[:3] == ["gh", "pr", "merge"]] == []


def test_resume_at_merging_unmerged_reenters_the_arm(tmp_path: Path) -> None:
    """D12: ``dispatch resume`` at ``MERGING`` when the PR is still OPEN
    keeps the row at ``MERGING`` and re-enters the ``MERGING`` arm's
    queue step instead of forcing back to ``WATCHING``."""
    world = make_world(tmp_path)
    run = _run_at_merging(world)
    world.push_branch()
    head = run.verified_sha or ""
    base_sha = git_out("rev-parse", "origin/main", cwd=world.main)
    git("push", "-q", str(world.upstream), f"{head}:refs/heads/tmp-landed", cwd=world.main)
    git("branch", "-f", "queue/1", base_sha, cwd=world.main)
    orig_run = world.runner.run

    def _advance_on_merge_resume(argv, *, cwd=None):  # type: ignore[no-untyped-def]
        res = orig_run(argv, cwd=cwd)
        if list(argv) == merge_argv(ISSUE):
            git("update-ref", "refs/heads/main", "refs/heads/tmp-landed", cwd=world.upstream)
        return res

    world.runner.run = _advance_on_merge_resume  # type: ignore[method-assign]
    batch_id = _seed_green_batch(
        world,
        base_sha=base_sha,
        tips=(_tree_of(world.worktree, "HEAD"),),
        members=((ISSUE, world.branch, head, run.run_id),),
    )
    assert batch_id == 1

    from datetime import timedelta

    from fixtures.clocks import AdvancingClock

    from harness.dispatch.orchestrator import resume_run

    advancing = AdvancingClock(world.clock.now(), step=timedelta(seconds=601))
    seams = replace(
        _enforce(world),
        clock=advancing,
        client=GhClient(
            runner=world.runner, clock=advancing, sleeper=world.sleeper, store=world.store
        ),
    )
    # Exact gh sequence:
    # 1. resume_run -> pr_watch_merge poll 1: OPEN -> WatchTimedOut
    # 2. Re-entered MERGING arm -> Proceed -> _merge -> finalize -> finish
    batch_pr = 9001
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"state": "OPEN"}).encode()),
        FakeResult(returncode=0, stdout=json.dumps({"isDraft": False, "labels": []}).encode()),
        FakeResult(returncode=0, stdout=json.dumps([world.green_main_run()]).encode()),
        FakeResult(returncode=0),  # gh pr merge ISSUE
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": "m" * 40}}).encode(),
        ),  # _merge confirmation
        _batch_pr_row(batch_pr, head),  # finalize idempotency check
        FakeResult(returncode=0),  # finalize comment
        FakeResult(returncode=0),  # finalize close
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": "m" * 40}}).encode(),
        ),  # _finish_flow confirmation
    )
    world.script_merge_children("m" * 40)
    world.runner.append_lazy(
        "gh",
        lambda: FakeResult(returncode=0, stdout=world.pull_row(ISSUE, head)),
    )
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": ""}).encode()),
    )

    outcome = resume_run(seams, run.run_id)
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    # It merged ONCE via the re-entered MERGING arm (never went back to WATCHING).
    assert [argv for argv in world.runner.calls if argv == merge_argv(ISSUE)] != []
    assert len([argv for argv in world.runner.calls if argv == merge_argv(ISSUE)]) == 1
    assert [
        argv for argv in world.runner.calls if argv[:2] == ["bash", str(world.seams.script)]
    ] == [
        argv
        for argv in world.runner.calls
        if argv[:2] == ["bash", str(world.seams.script)] and argv[2] == "status"
    ]
    # Zero `wait` calls — proves it re-entered MERGING directly, NOT WATCHING!
    assert [
        argv
        for argv in world.runner.calls
        if argv[:2] == ["bash", str(world.seams.script)] and argv[2] == "wait"
    ] == []


def _seed_ejected_entry(
    world: World,
    run: Run,
    *,
    reason: str,
    detail: str,
    batch_id: int | None = 1,
) -> None:
    """Seed ``run.pr`` in ``queue_entry`` as ``EJECTED`` with ``reason``
    and ``detail`` (real SQL via chunk 1's store primitives)."""
    from harness.queue.store import BatchPatch, form_batch, transition_batch

    head = run.verified_sha or ""
    e, _ = enqueue(
        world.ledger,
        pr=ISSUE,
        branch=world.branch,
        head_sha=head,
        evidence_run_id=7500,
        evidence_started_at=datetime(2026, 12, 30, 11, 0, 0, tzinfo=UTC),
        run_id=run.run_id,
        singleton=False,
        clock=world.clock,
    )
    if reason == "dropped":
        transition_entry(
            world.ledger,
            ISSUE,
            sources=frozenset({EntryState.WAITING}),
            target=EntryState.BATCHED,
            clock=world.clock,
        )
        batch = form_batch(world.ledger, members=[e], base_sha=head, clock=world.clock)
        from harness.queue.store import split_batch

        split_batch(world.ledger, batch.batch_id, clock=world.clock, dropped={ISSUE: detail})
        return
    if batch_id is not None:
        batch = form_batch(world.ledger, members=[e], base_sha=head, clock=world.clock)
        transition_batch(
            world.ledger,
            batch.batch_id,
            sources=frozenset({BatchState.BUILDING}),
            target=BatchState.TESTING,
            clock=world.clock,
            patch=BatchPatch(pr=9000 + batch.batch_id, head_sha=head),
        )
        eject_entry(world.ledger, ISSUE, reason=reason, detail=detail, clock=world.clock)
        transition_batch(
            world.ledger,
            batch.batch_id,
            sources=frozenset({BatchState.TESTING}),
            target=BatchState.ABORTED,
            clock=world.clock,
            patch=BatchPatch(note=f"ejected:{ISSUE}"),
        )
    else:
        transition_entry(
            world.ledger,
            ISSUE,
            sources=frozenset({EntryState.WAITING}),
            target=EntryState.BATCHED,
            clock=world.clock,
        )
        eject_entry(world.ledger, ISSUE, reason=reason, detail=detail, clock=world.clock)


def test_queue_ejected_conflict_moves_to_fixup_running_with_the_rebase_task(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """D8, D10: an ejected entry with ``reason='conflict'`` moves via
    ``MERGING --queue_ejected(conflict)--> FIXUP_RUNNING`` and runs the
    fixer with the rebase task carrying ``ejection_brief`` (NO pr_status
    or pr_bundle call because the member PR's own checks are green)."""
    from fixtures.agent_runner import AgentPlaybook

    world = make_world(tmp_path)
    run = _run_at_merging(world)
    world.push_branch()
    _seed_ejected_entry(world, run, reason="conflict", detail="src/lib.rs: conflict")
    captured_prompts: list[str] = []

    def _fixer_noop() -> None:
        pass

    orig_spawn = world.agent.spawn

    def _capture_spawn(prompt: str, *args: object, **kwargs: object) -> object:
        captured_prompts.append(prompt)
        return orig_spawn(prompt, *args, **kwargs)  # type: ignore[arg-type]

    monkeypatch.setattr(world.agent, "spawn", _capture_spawn)
    world.agent.playbooks[("fixer", 1)] = AgentPlaybook(
        final_text="resolved", session_id="ses_f1", on_exit=_fixer_noop
    )
    # After fixup pushes -> WATCHING -> READY_FOR_MERGE -> park (no_merge=True).
    world.script_pull()  # _fixup_round pull_get
    world.script_pull()  # park lenient URL
    world.script_reconcile_uptodate()
    world.script_watch_green()

    from datetime import timedelta

    from fixtures.clocks import AdvancingClock

    from harness.dispatch.orchestrator import resume_run

    advancing = AdvancingClock(world.clock.now(), step=timedelta(seconds=601))
    seams = replace(
        _enforce(world),
        clock=advancing,
        client=GhClient(
            runner=world.runner, clock=advancing, sleeper=world.sleeper, store=world.store
        ),
    )
    update_run(world.ledger, run.run_id, no_merge=True)
    world.script_gh(FakeResult(returncode=0, stdout=json.dumps({"state": "OPEN"}).encode()))

    outcome = resume_run(seams, run.run_id)
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    assert world.agent.spawn_count("fixer") == 1
    # The ejection counted on the existing fixup_attempts bound (D8).
    row = get_run(world.ledger, run.run_id)
    assert row is not None and row.fixup_attempts == 1
    # The transition event records QUEUE_EJECTED with outcome 'conflict'.
    transitions = [
        ev.data
        for ev in show_events(world.home)
        if ev.kind is EventKind.STATE_TRANSITION and ev.data.get("event") == "queue_ejected"
    ]
    assert len(transitions) == 1
    assert transitions[0]["from"] == "merging"
    assert transitions[0]["to"] == "fixup_running"
    # Fixer received the rebase task with ejection brief, NOT pr_bundle (zero diffstat calls).
    assert len(captured_prompts) == 1
    assert "conflict" in captured_prompts[0]
    assert "src/lib.rs: conflict" in captured_prompts[0]
    assert not any("--json" in argv and "baseRefOid" in argv for argv in world.runner.calls)


def test_queue_ejected_red_moves_to_fixup_running_with_the_bundle_task(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """D8, D10: an ejected entry with ``reason='red'`` moves via
    ``MERGING --queue_ejected(red)--> FIXUP_RUNNING`` and prepends
    ``ejection_brief`` to the ``pr_bundle`` dossier (NO ``_fixup_task``
    pr_status call before ``pr_bundle``)."""
    from fixtures.agent_runner import AgentPlaybook

    world = make_world(tmp_path)
    run = _run_at_merging(world)
    world.push_branch()
    _seed_ejected_entry(world, run, reason="red", detail="Test Execution")
    captured_prompts: list[str] = []
    orig_spawn = world.agent.spawn

    def _capture_spawn(prompt: str, *args: object, **kwargs: object) -> object:
        captured_prompts.append(prompt)
        return orig_spawn(prompt, *args, **kwargs)  # type: ignore[arg-type]

    monkeypatch.setattr(world.agent, "spawn", _capture_spawn)
    world.agent.playbooks[("fixer", 1)] = AgentPlaybook(final_text="fixed", session_id="ses_f1")
    for _ in range(11):
        world.script_gh(
            FakeResult(returncode=0, stdout=json.dumps({"state": "OPEN"}).encode())
        )  # pr_watch_merge (600s / 60s + 1 final check -> WatchTimedOut -> MERGING)
    world.script_status(check="FAIL")  # pr_bundle status
    world.runner.append_lazy(
        "gh",
        lambda: FakeResult(
            returncode=0,
            stdout=json.dumps(
                {
                    "number": ISSUE,
                    "title": "the fixture PR",
                    "url": f"https://github.com/D4id4los/taskboard/pull/{ISSUE}",
                    "commits": [],
                    "changedFiles": 1,
                    "additions": 1,
                    "deletions": 0,
                    "baseRefOid": world._current_head(),
                }
            ).encode(),
        ),
    )  # pr_bundle diffstat
    world.script_gh(
        FakeResult(
            returncode=0, stdout=world.pull_row(ISSUE, run.verified_sha or "")
        ),  # fixup pull
    )
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # park lenient URL

    from harness.dispatch.orchestrator import resume_run

    clk = _SleepAdvancingClock(world.clock.now())
    slp = _SleepAdvancingSleeper(clk, world.sleeper)
    seams = replace(
        _enforce(world),
        clock=clk,
        sleeper=slp,
        client=GhClient(runner=world.runner, clock=clk, sleeper=slp, store=world.store),
    )
    update_run(world.ledger, run.run_id, no_merge=True)

    outcome = resume_run(seams, run.run_id)
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    assert world.agent.spawn_count("fixer") == 1
    transitions = [
        ev.data
        for ev in show_events(world.home)
        if ev.kind is EventKind.STATE_TRANSITION and ev.data.get("event") == "queue_ejected"
    ]
    assert len(transitions) == 1
    assert transitions[0]["from"] == "merging"
    assert transitions[0]["to"] == "fixup_running"
    assert len(captured_prompts) == 1
    assert "Test Execution" in captured_prompts[0]
    assert "# PR 2399 failure bundle" in captured_prompts[0]


def test_fixup_exhaustion_counts_queue_ejections(tmp_path: Path) -> None:
    """D8, D11: queue ejections count on the existing ``fixup_attempts``
    counter — after ``FIXUP_MAX_ATTEMPTS`` (3) ejections, the run
    transitions via ``FIXUP_EXHAUSTED`` to ``FAILED``."""
    from datetime import timedelta

    from fixtures.clocks import AdvancingClock

    from harness.config import FIXUP_MAX_ATTEMPTS
    from harness.dispatch.orchestrator import resume_run

    world = make_world(tmp_path)
    run = _run_at_merging(world)
    world.push_branch()
    _seed_ejected_entry(world, run, reason="conflict", detail="repeat conflict")
    # Pre-seed fixup_attempts == FIXUP_MAX_ATTEMPTS so entering FIXUP_RUNNING
    # immediately exhausts the bound.
    world.ledger.execute(
        "UPDATE run SET fixup_attempts = ? WHERE run_id = ?",
        (FIXUP_MAX_ATTEMPTS, run.run_id),
    )
    advancing = AdvancingClock(world.clock.now(), step=timedelta(seconds=601))
    seams = replace(
        _enforce(world),
        clock=advancing,
        client=GhClient(
            runner=world.runner, clock=advancing, sleeper=world.sleeper, store=world.store
        ),
    )
    world.script_gh(FakeResult(returncode=0, stdout=json.dumps({"state": "OPEN"}).encode()))

    outcome = resume_run(seams, run.run_id)
    assert outcome.state is RunState.FAILED
    assert outcome.verdict is Verdict.FAILED
    assert outcome.error_reason == "fixup_exhausted"
    assert world.agent.spawn_count("fixer") == 0
    events = [
        ev.data.get("event")
        for ev in show_events(world.home)
        if ev.kind is EventKind.STATE_TRANSITION
    ]
    assert "queue_ejected" in events
    assert "fixup_exhausted" in events


def test_ejected_head_moved_fails_the_run(tmp_path: Path) -> None:
    """D6: an entry ejected for ``head_moved`` on the same head fails the
    run directly (never routes to fixup, never merges)."""
    from datetime import timedelta

    from fixtures.clocks import AdvancingClock

    from harness.dispatch.orchestrator import resume_run

    world = make_world(tmp_path)
    run = _run_at_merging(world)
    world.push_branch()
    _seed_ejected_entry(
        world, run, reason="head_moved", detail="expected a, actual b", batch_id=None
    )

    advancing = AdvancingClock(world.clock.now(), step=timedelta(seconds=601))
    seams = replace(
        _enforce(world),
        clock=advancing,
        client=GhClient(
            runner=world.runner, clock=advancing, sleeper=world.sleeper, store=world.store
        ),
    )
    world.script_gh(FakeResult(returncode=0, stdout=json.dumps({"state": "OPEN"}).encode()))

    outcome = resume_run(seams, run.run_id)
    assert outcome.state is RunState.FAILED
    assert outcome.verdict is Verdict.FAILED
    assert outcome.error_reason == "queue:head_moved"
    assert world.agent.spawn_count("fixer") == 0
    assert [argv for argv in world.runner.calls if argv[:3] == ["gh", "pr", "merge"]] == []
