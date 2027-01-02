"""The walk's queue step (stage-1 chunk-4 plan D1, D5-D13, D16, D19, §5):
idempotent enqueue, shadow and enforce decisions, landing turn routing,
proxy landing, post-merge completion, and ejection classification.

Every decision is a pure function over supplied values; every effect
composes chunk 1-3's queue package and never re-implements a guard or a
transition (design §3).
"""

from __future__ import annotations

from dataclasses import dataclass
from datetime import datetime
from typing import TYPE_CHECKING, Literal

from harness.dispatch.ledger import Run, log_run_event
from harness.gh.client import Transport
from harness.gh.runs import CiRun, ci_pull_runs
from harness.logstore import EventKind
from harness.queue.decisions import Decision, MergeEvent, decide_entry, formation_plan
from harness.queue.errors import BatchInFlight, MemberNotWaiting, NoEvidenceRun
from harness.queue.facts import evidence_run_of, read_snapshot
from harness.queue.rows import EntryState, QueueEntry
from harness.queue.seams import QueueSeams
from harness.queue.store import enqueue, form_batch, get_entry, waiting_entries
from harness.queue.trees import read_main_position

if TYPE_CHECKING:
    from harness.dispatch.orchestrator import Seams as OrchestratorSeams


@dataclass(frozen=True)
class Proceed:
    """The walk may fall through to ``_merge``."""


@dataclass(frozen=True)
class AlreadyMerged:
    """The PR already landed (e.g. via proxy landing); transition to
    ``MERGED`` without issuing a second merge argv."""


@dataclass(frozen=True)
class Wait:
    """The walk must wait and re-poll (enforce mode only)."""

    reason: str


@dataclass(frozen=True)
class Ejected:
    """The PR was ejected for a fixable build/evidence reason; move to
    ``FIXUP_RUNNING`` with the outcome and evidence."""

    outcome: Literal["conflict", "red"]
    reason: str


@dataclass(frozen=True)
class Fail:
    """The PR cannot proceed; fail the run with ``reason``."""

    reason: str


StepOutcome = Proceed | AlreadyMerged | Wait | Ejected | Fail


def step_kind(
    entry: QueueEntry | None,
) -> Literal["proceed", "decide", "batch", "land", "merged", "ejected", "fail"]:
    """Pure classification of an entry's state (stage-1 chunk-4 plan §5)."""
    if entry is None:
        return "proceed"
    if entry.state is EntryState.WAITING:
        return "decide"
    if entry.state is EntryState.BATCHED:
        return "batch"
    if entry.state is EntryState.LANDED:
        return "merged"
    if entry.state is EntryState.EJECTED:
        return "ejected"
    return "fail"


def queue_seams_of(seams: OrchestratorSeams) -> QueueSeams:
    """Project the orchestrator's :class:`Seams` onto :class:`QueueSeams`
    without constructing any dependency inside the queue package."""
    return QueueSeams(
        main_checkout=seams.main_checkout,
        runner=seams.runner,
        client=seams.client,
        ledger=seams.ledger,
        store=seams.store,
        clock=seams.clock,
        sleeper=seams.sleeper,
        home=seams.home,
        scratch_dir=seams.scratch_dir,
        watch_script=seams.script,
        proc_root=seams.proc_root,
        target_env=seams.target_env,
    )


def _evidence_started_at(run: CiRun) -> datetime:
    """The evidence run's aware ``createdAt`` instant (D2); a missing or
    naive cell raises :class:`Transport`."""
    if run.created_at is None:
        raise Transport("evidence run carried no createdAt")
    try:
        instant = datetime.fromisoformat(run.created_at)
    except ValueError as error:
        raise Transport(f"evidence run createdAt was not ISO: {error}") from error
    if instant.tzinfo is None:
        raise Transport("evidence run createdAt was naive")
    return instant


def _evidence_run_read(seams: OrchestratorSeams, run: Run) -> tuple[CiRun | None, datetime | None]:
    """Read the PR's CI runs for ``run.branch`` and return the newest
    qualifying run and its aware start instant, or ``(None, None)`` when
    none qualifies (D2, D19)."""
    if run.branch is None:
        return None, None
    head = run.verified_sha or ""
    runs = ci_pull_runs(seams.client, run.branch)
    evidence = evidence_run_of(runs, head)
    if evidence is None:
        return None, None
    return evidence, _evidence_started_at(evidence)


def _log_shadow_decision(
    seams: OrchestratorSeams,
    run: Run,
    *,
    decision: str,
    evidence_run: int | None,
    merges_since: int,
    batch_id: int | None,
) -> None:
    """Emit the shadow-mode NOTE (D7, §6) on the run's ledger trail."""
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={
            "verb": "dispatch.queue",
            "action": "decide",
            "mode": "shadow",
            "decision": decision,
            "evidence_run": evidence_run,
            "merges_since": merges_since,
            "batch_id": batch_id,
        },
        run_id=run.run_id,
    )


def _merges_since(merges: tuple[MergeEvent, ...], started_at: datetime) -> int:
    return sum(1 for event in merges if event.merged_at >= started_at)


def _shadow_step(seams: OrchestratorSeams, run: Run) -> StepOutcome:
    """Shadow mode (D7, D19): compute the hypothetical entry's decision,
    log ONE NOTE per poll, write NO ``queue_entry`` row, and let the walk
    merge as today."""
    if run.pr is None:
        return Proceed()
    existing = get_entry(seams.ledger, run.pr)
    if existing is not None and existing.state is EntryState.LANDED:
        return AlreadyMerged()
    qseams = queue_seams_of(seams)
    evidence, started_at = _evidence_run_read(seams, run)
    if evidence is None or started_at is None:
        snapshot = read_snapshot(qseams)
        batch_id = snapshot.batch.batch_id if snapshot.batch is not None else None
        _log_shadow_decision(
            seams,
            run,
            decision="no_evidence",
            evidence_run=None,
            merges_since=0,
            batch_id=batch_id,
        )
        return Proceed()
    snapshot = read_snapshot(qseams, evidence_started_at=started_at)
    batch_id = snapshot.batch.batch_id if snapshot.batch is not None else None
    hypothetical = QueueEntry(
        pr=run.pr,
        branch=run.branch or "",
        head_sha=run.verified_sha or "",
        evidence_run_id=evidence.database_id,
        evidence_started_at=started_at,
        state=EntryState.WAITING,
        batch_id=None,
        position=None,
        run_id=run.run_id,
        attempts=0,
        singleton=False,
        eject_reason=None,
        eject_detail=None,
        enqueued_at=started_at,
        updated_at=started_at,
    )
    verdict = decide_entry(hypothetical, snapshot)
    _log_shadow_decision(
        seams,
        run,
        decision=verdict.value,
        evidence_run=evidence.database_id,
        merges_since=_merges_since(snapshot.merges, started_at),
        batch_id=batch_id,
    )
    return Proceed()


def _enforce_step(seams: OrchestratorSeams, run: Run) -> StepOutcome:
    """Enforce mode (D5, D6): idempotent enqueue, then route by entry state."""
    try:
        entry = ensure_entry(seams, run)
    except NoEvidenceRun:
        return Fail("queue:NoEvidenceRun")
    kind = step_kind(entry)
    if kind == "proceed":
        return Proceed()
    assert entry is not None
    if kind == "merged":
        return AlreadyMerged()
    if kind == "decide":
        qseams = queue_seams_of(seams)
        snapshot = read_snapshot(qseams, evidence_started_at=entry.evidence_started_at)
        verdict = decide_entry(entry, snapshot)
        if verdict is Decision.DIRECT:
            return Proceed()
        if verdict is Decision.WAIT:
            return Wait("queue_wait")
        # FORM_BATCH: compute formation plan and form atomically (D6).
        plan = formation_plan(waiting_entries(seams.ledger))
        members_by_pr = {e.pr: e for e in waiting_entries(seams.ledger)}
        chosen = [members_by_pr[pr] for pr in plan if pr in members_by_pr]
        if not chosen:
            return Wait("queue_wait")
        main = read_main_position(seams.runner, seams.store, seams.clock, seams.main_checkout)
        try:
            form_batch(
                seams.ledger,
                members=chosen,
                base_sha=main.sha,
                clock=seams.clock,
            )
        except (BatchInFlight, MemberNotWaiting):
            return Wait("queue_wait")
        return Wait("batch_formed")
    return Fail(f"queue:unhandled_state:{kind}")


def queue_step(seams: OrchestratorSeams, run: Run) -> StepOutcome:
    """The queue step at the top of the walk's ``MERGING`` arm
    (stage-1 chunk-4 plan D6, D7, D19)."""
    if seams.queue_mode == "shadow":
        return _shadow_step(seams, run)
    return _enforce_step(seams, run)


def _resolve_evidence(seams: OrchestratorSeams, run: Run) -> tuple[CiRun, datetime]:
    """Read the PR's evidence run for ``run.branch`` (D2); an absent
    qualifying run raises :class:`NoEvidenceRun` (exit 3, nothing
    written)."""
    evidence, started_at = _evidence_run_read(seams, run)
    if evidence is None or started_at is None:
        raise NoEvidenceRun(run.pr or 0, run.verified_sha or "")
    return evidence, started_at


def ensure_entry(seams: OrchestratorSeams, run: Run) -> QueueEntry | None:
    """Idempotent enqueue for a walk at ``MERGING`` (stage-1 chunk-4
    plan D5, D13).

    Returns the stored :class:`QueueEntry`, or ``None`` when the PR
    carries ``ci-fix`` (D13: ``ci-fix`` PRs bypass the queue).

    - An existing ``waiting``, ``batched``, or ``landed`` row returns as
      is without any ``gh`` read.
    - An existing ``ejected`` or ``dropped`` row on the same head returns
      as is (nothing written).
    - For a new row, checks ``ci-fix`` labels once at enqueue time before
      reading the evidence run; a ``ci-fix`` PR is never enqueued.
    - Otherwise reads the evidence run (D2; raises
      :class:`NoEvidenceRun` when absent) and calls chunk 1's
      :func:`enqueue`.
    """
    if run.pr is None:
        raise ValueError("walk at MERGING carries no PR number")
    existing = get_entry(seams.ledger, run.pr)
    if existing is not None and existing.state in (
        EntryState.WAITING,
        EntryState.BATCHED,
        EntryState.LANDED,
    ):
        return existing
    if (
        existing is not None
        and existing.state in (EntryState.EJECTED, EntryState.DROPPED)
        and existing.head_sha == (run.verified_sha or "")
    ):
        return existing
    if existing is None:
        from harness.pr.merge import CI_FIX_LABEL, _draft_and_labels_of

        _, labels = _draft_and_labels_of(seams.client, run.pr)
        if CI_FIX_LABEL in labels:
            return None
    evidence, started_at = _resolve_evidence(seams, run)
    if run.branch is None or run.verified_sha is None:
        raise ValueError("walk at MERGING carries no branch or verified_sha")
    entry, _verdict = enqueue(
        seams.ledger,
        pr=run.pr,
        branch=run.branch,
        head_sha=run.verified_sha,
        evidence_run_id=evidence.database_id,
        evidence_started_at=started_at,
        run_id=run.run_id,
        singleton=False,
        clock=seams.clock,
    )
    return entry
