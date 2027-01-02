"""The walk's queue step (stage-1 chunk-4 plan D1, D5-D13, D16, D19, §5):
idempotent enqueue, shadow and enforce decisions, landing turn routing,
proxy landing, post-merge completion, and ejection classification.

Every decision is a pure function over supplied values; every effect
composes chunk 1-3's queue package and never re-implements a guard or a
transition (design §3).
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from datetime import datetime
from typing import TYPE_CHECKING, Literal

from harness.dispatch.ledger import Run, log_run_event
from harness.errors import Tooling, Usage
from harness.gh.client import aware_instant
from harness.gh.runs import CiRun, ci_pull_runs
from harness.logstore import EventKind
from harness.pr.merge import CI_FIX_LABEL, pr_draft_and_labels
from harness.queue.advance import advance
from harness.queue.decisions import Decision, EnqueueVerdict, MergeEvent, decide_entry
from harness.queue.errors import NoEvidenceRun
from harness.queue.facts import evidence_run_of, read_snapshot
from harness.queue.finalize import Done, finalize
from harness.queue.finalize import FinalizePending as _FinalizePending
from harness.queue.formation import form_next_batch
from harness.queue.landing import (
    Ejected as LandingEjected,
)
from harness.queue.landing import (
    Lag,
    LandingOutcome,
    Mismatch,
    RedWait,
    Unconfirmed,
    admit_for_landing,
    after_landing,
    land_member,
    record_direct_landed,
)
from harness.queue.landing import (
    Parked as LandingParked,
)
from harness.queue.outcomes import Aborted as AdvanceAborted
from harness.queue.outcomes import (
    AdvanceOutcome,
    Built,
    Split,
)
from harness.queue.outcomes import (
    Green as AdvanceGreen,
)
from harness.queue.outcomes import (
    Parked as AdvanceParked,
)
from harness.queue.rows import BatchState, EntryState, QueueBatch, QueueEntry
from harness.queue.seams import QueueSeams
from harness.queue.store import enqueue, get_batch, get_entry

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


#: Ejection reasons that route to ``FIXUP_RUNNING`` (stage-1 chunk-4 plan
#: D6, D8), mapped to their pure transition outcome. Every other reason
#: — a landing-phase guard, a moved head, a closed PR — fails the run
#: with ``queue:<reason>``: the walk's own merge would have failed the
#: same way (D6).
_FIXUP_EJECT_OUTCOMES: dict[str, Literal["conflict", "red"]] = {
    "conflict": "conflict",
    "non_linear": "conflict",
    "red": "red",
    "dirty": "red",
}


def ejection_outcome(reason: str) -> Literal["conflict", "red"]:
    """Pure classification of a fixable queue-ejection reason into the
    ``queue_ejected`` transition outcome (stage-1 chunk-4 plan D8, §5):
    ``conflict``/``non_linear`` -> ``"conflict"``; ``red``/``dirty`` ->
    ``"red"``."""
    outcome = _FIXUP_EJECT_OUTCOMES.get(reason)
    if outcome is not None:
        return outcome
    raise Usage(f"unrecognized fixable queue ejection reason: {reason!r}")


def ejection_brief(entry: QueueEntry) -> str:
    """Pure dossier prefix for a fixup round entered after a queue
    ejection (stage-1 chunk-4 plan D8): names the ejection reason,
    detail, and batch/evidence context so the fixer agent sees why the
    queue ejected the PR even though its own checks were green."""
    lines = [
        f"Merge queue ejection: reason={entry.eject_reason or 'unknown'}.",
    ]
    if entry.batch_id is not None:
        lines.append(f"Batch ID: {entry.batch_id}.")
    if entry.eject_detail:
        lines.append(f"Ejection evidence: {entry.eject_detail}")
    return "\n".join(lines)


def ejection_fixup(entry: QueueEntry | None) -> tuple[Literal["bundle", "rebase"], str] | None:
    """The fixup task and dossier brief for an entry ejected for a
    fixable reason (D8), else ``None``. The member's own checks are
    green, so the task never comes from a PR status read:
    ``red``/``dirty`` take the failure bundle with the ejection's
    evidence, ``conflict``/``non_linear`` the rebase."""
    if entry is None or entry.state is not EntryState.EJECTED:
        return None
    reason = entry.eject_reason
    if reason is None or reason not in _FIXUP_EJECT_OUTCOMES:
        return None
    outcome = _FIXUP_EJECT_OUTCOMES[reason]
    task: Literal["bundle", "rebase"] = "bundle" if outcome == "red" else "rebase"
    return task, ejection_brief(entry)


def _classify_ejected(entry: QueueEntry) -> StepOutcome:
    """Classify an ``ejected`` entry per D6/D8."""
    reason = entry.eject_reason or "unknown"
    if reason in _FIXUP_EJECT_OUTCOMES:
        return Ejected(outcome=ejection_outcome(reason), reason=reason)
    return Fail(f"queue:{reason}")


def _classify_dropped_or_stale_ejected(entry: QueueEntry) -> StepOutcome:
    """Classify a ``dropped`` entry (or ``ejected`` with
    ``head_moved*``/``pr_closed`` on the same head) per D6."""
    reason = entry.eject_reason or entry.eject_detail or entry.state.value
    if reason == "pr_closed":
        return Fail("pr_closed")
    return Fail(f"queue:{reason}")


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


def _evidence_run_of_run(seams: OrchestratorSeams, run: Run) -> tuple[CiRun, datetime] | None:
    """The PR's newest qualifying evidence run and its aware start (D2),
    or ``None`` when the run pins no branch or no run qualifies — in
    shadow that is the ``no_evidence`` NOTE, in enforce a refusal
    (D5, D19)."""
    if run.branch is None or run.verified_sha is None:
        return None
    evidence = evidence_run_of(ci_pull_runs(seams.client, run.branch), run.verified_sha)
    if evidence is None:
        return None
    return evidence, aware_instant(evidence.created_at, "createdAt")


def _log_queue_note(seams: OrchestratorSeams, run: Run, data: dict[str, object]) -> None:
    """One ``dispatch.queue`` NOTE on the run's own ledger trail (design
    §5's event vocabulary) — the step's decisions, as the queue effects
    log theirs with no run."""
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={"verb": "dispatch.queue", **data},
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
    if existing is not None:
        existing_kind = step_kind(existing)
        if existing_kind == "merged":
            return AlreadyMerged()
        if existing_kind == "ejected":
            return _classify_ejected(existing)
        if existing_kind == "fail":
            return _classify_dropped_or_stale_ejected(existing)
    qseams = queue_seams_of(seams)
    found = _evidence_run_of_run(seams, run)
    if found is None:
        snapshot = read_snapshot(qseams)
        batch_id = snapshot.batch.batch_id if snapshot.batch is not None else None
        _log_queue_note(
            seams,
            run,
            {
                "action": "decide",
                "mode": "shadow",
                "decision": "no_evidence",
                "evidence_run": None,
                "merges_since": 0,
                "batch_id": batch_id,
            },
        )
        return Proceed()
    evidence, started_at = found
    snapshot = read_snapshot(qseams, evidence_started_at=started_at)
    # D7 writes no row, so the walk's PR waits only in this decision: it
    # joins the snapshot's waiting set as the newest, and a lone walk
    # over an unmoved main decides DIRECT — the count the shadow week
    # is for (D14).
    snapshot = replace(snapshot, waiting=(*snapshot.waiting, run.pr))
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
    _log_queue_note(
        seams,
        run,
        {
            "action": "decide",
            "mode": "shadow",
            "decision": verdict.value,
            "evidence_run": evidence.database_id,
            "merges_since": _merges_since(snapshot.merges, started_at),
            "batch_id": batch_id,
        },
    )
    return Proceed()


def _finalize_wait(seams: QueueSeams, batch: QueueBatch) -> Wait:
    """Run chunk 3's ``finalize`` for a due/pending batch PR and return a
    typed Wait; a Transport error propagates so the walk parks."""
    result = finalize(seams, batch)
    if isinstance(result, Done):
        return Wait("finalized")
    if isinstance(result, _FinalizePending):
        return Wait("finalize_pending")
    raise Tooling("finalize returned no outcome")


#: The batch states a ``batched`` member can legitimately sit under
#: (design §5): every other state disperses its members in the same
#: transaction, so a member left behind is a broken invariant.
_LIVE_BATCH_STATES = frozenset(
    {BatchState.BUILDING, BatchState.TESTING, BatchState.GREEN, BatchState.LANDING}
)


def _advance_wait_reason(outcome: AdvanceOutcome) -> str:
    """The wait an advance of this member's batch leaves the walk with
    (D6): the step's own vocabulary, logged with the wait."""
    if isinstance(outcome, Built):
        return "advance:built"
    if isinstance(outcome, AdvanceGreen):
        return "advance:green"
    if isinstance(outcome, Split):
        return "advance:split"
    if isinstance(outcome, AdvanceParked):
        return "advance:parked"
    if isinstance(outcome, AdvanceAborted):
        return "advance:aborted"
    return "advance:not_mine"


def _proxy_wait_reason(outcome: LandingOutcome) -> str:
    """The wait a proxy landing leaves this walk with (D6, §14): its own
    PR is not the turn holder's, so it waits whatever became of the
    member it landed for."""
    if isinstance(outcome, Lag):
        return "lag"
    if isinstance(outcome, RedWait):
        return "main_red"
    if isinstance(outcome, Unconfirmed):
        return "merge_unconfirmed"
    if isinstance(outcome, LandingParked):
        return "could_not_check"
    if isinstance(outcome, Mismatch):
        return "tree_mismatch"
    if isinstance(outcome, LandingEjected):
        return "proxy_ejected"
    return "proxy_landed"


def _batched_step(seams: OrchestratorSeams, run: Run, entry: QueueEntry) -> StepOutcome:
    """Enforce-mode routing for a ``batched`` entry (D6, §14):
    ``building``/``testing`` advance and wait (or re-read if the advance
    ejected or dropped this member); ``green``/``landing`` go through
    ``admit_for_landing`` (narrowing on ``admission.kind`` per §14's
    table). A batch the ledger does not back, or one that ended with
    this member still batched, is a broken invariant — typed ``Tooling``,
    never a wait that no poll could end."""
    if entry.batch_id is None:
        raise Tooling(f"a batched entry carries no batch: pr {entry.pr}")
    batch = get_batch(seams.ledger, entry.batch_id)
    if batch is None or batch.state not in _LIVE_BATCH_STATES:
        state = "no" if batch is None else f"a {batch.state.value}"
        raise Tooling(f"a batched entry sits under {state} batch: pr {entry.pr}")
    qseams = queue_seams_of(seams)
    if batch.state in (BatchState.BUILDING, BatchState.TESTING):
        outcome = advance(qseams, batch.batch_id)
        refreshed = get_entry(seams.ledger, entry.pr)
        if refreshed is not None and refreshed.state is EntryState.EJECTED:
            return _classify_ejected(refreshed)
        if refreshed is not None and refreshed.state is EntryState.DROPPED:
            return _classify_dropped_or_stale_ejected(refreshed)
        return Wait(_advance_wait_reason(outcome))
    admission = admit_for_landing(qseams, batch.batch_id)
    if admission.kind == "land":
        assert admission.entry is not None
        assert admission.batch is not None
        if admission.entry.pr == run.pr:
            return Proceed()
        if admission.proxy:
            # The walk is the proxy actor (D6): it lands the stale turn
            # holder through the same door, then waits for its own turn.
            proxy_outcome = land_member(qseams, admission.batch, admission.entry, proxy=True)
            return Wait(_proxy_wait_reason(proxy_outcome))
        return Wait("not_my_turn")
    if admission.kind == "wait":
        reason = admission.wait.reason.value if admission.wait is not None else "queue_wait"
        return Wait(reason)
    if admission.kind in ("stale", "requeued"):
        return Wait("requeued")
    if admission.kind == "already_landed":
        assert admission.entry is not None
        assert admission.batch is not None
        if admission.entry.pr == run.pr:
            complete_landing(seams, run)
            return AlreadyMerged()
        after_landing(qseams, admission.batch, admission.entry)
        return Wait("stop_due")
    if admission.kind == "finalize_due":
        assert admission.batch is not None
        return _finalize_wait(qseams, admission.batch)
    # ``stop_due`` (§14): the runner completes the stop; the walk waits.
    return Wait("stop_due")


def complete_landing(seams: OrchestratorSeams, run: Run) -> None:
    """Post-merge completion step at the top of the ``MERGED`` arm (D11).
    A ``batched`` entry runs chunk 3's ``after_landing`` (tree check,
    ``landed``, advance turn, finalize if last). A ``waiting`` entry is
    this walk's own DIRECT landing: it is recorded ``landed`` here, or it
    would keep counting as company for every later lone entry (D1).
    ``TreeUnreadable`` / ``Transport`` propagates so the ``MERGED`` arm
    parks cleanly; ``Mismatch`` logs a NOTE and returns so the finish
    flow proceeds."""
    if run.pr is None:
        return
    entry = get_entry(seams.ledger, run.pr)
    if entry is None:
        return
    qseams = queue_seams_of(seams)
    if entry.state is EntryState.WAITING:
        record_direct_landed(qseams, entry)
        return
    if entry.state is not EntryState.BATCHED or entry.batch_id is None:
        return
    batch = get_batch(seams.ledger, entry.batch_id)
    if batch is None:
        return
    after_landing(qseams, batch, entry)


def _enforce_step(seams: OrchestratorSeams, run: Run) -> StepOutcome:
    """Enforce mode (D5, D6, D11): idempotent enqueue, then route by entry state."""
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
    if kind == "batch":
        return _batched_step(seams, run, entry)
    if kind == "ejected":
        return _classify_ejected(entry)
    if kind == "fail":
        return _classify_dropped_or_stale_ejected(entry)
    if kind == "decide":
        qseams = queue_seams_of(seams)
        snapshot = read_snapshot(qseams, evidence_started_at=entry.evidence_started_at)
        verdict = decide_entry(entry, snapshot)
        if verdict is Decision.DIRECT:
            return Proceed()
        if verdict is Decision.WAIT:
            return Wait("queue_wait")
        # FORM_BATCH (D6): one transaction on main's current base; a lost
        # race or a member that stopped waiting re-reads on the next poll.
        formed = form_next_batch(qseams)
        return Wait("batch_formed") if formed is not None else Wait("queue_wait")
    raise Usage(f"unhandled entry state: {kind}")  # pragma: no cover


def queue_step(seams: OrchestratorSeams, run: Run) -> StepOutcome:
    """The queue step at the top of the walk's ``MERGING`` arm
    (stage-1 chunk-4 plan D6, D7, D19).

    In shadow the step never returns :class:`Wait` — it logs its one
    NOTE and lets the walk merge as today (D7); in enforce every wait
    is one NOTE before the arm sleeps (D11), so a silent minute never
    hides in the log."""
    if seams.queue_mode == "shadow":
        return _shadow_step(seams, run)
    step = _enforce_step(seams, run)
    if isinstance(step, Wait):
        _log_queue_note(seams, run, {"action": "wait", "mode": "enforce", "reason": step.reason})
    return step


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
    if run.pr is None or run.branch is None or run.verified_sha is None:
        raise Usage("a walk at MERGING pins its PR, its branch and its verified head")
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
        and existing.head_sha == run.verified_sha
    ):
        return existing
    if existing is None:
        _, labels = pr_draft_and_labels(seams.client, run.pr)
        if CI_FIX_LABEL in labels:
            return None
    found = _evidence_run_of_run(seams, run)
    if found is None:
        raise NoEvidenceRun(run.pr, run.verified_sha)
    evidence, started_at = found
    entry, verdict = enqueue(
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
    if verdict is not EnqueueVerdict.NO_OP:
        _log_queue_note(
            seams,
            run,
            {
                "action": "enqueue",
                "mode": "enforce",
                "pr": run.pr,
                "verdict": verdict.value,
                "head": run.verified_sha,
                "evidence_run": evidence.database_id,
            },
        )
    return entry
