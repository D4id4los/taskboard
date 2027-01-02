"""``queue add <pr> [--force-batch]`` (stage-1 chunk-4 plan D14, §6, §7):
entry point for PRs the harness did not dispatch (the operator's,
interactive sessions', Dependabot's).

Validation order (nothing is written until every check passes):
1. ``pull_get`` (Transport -> exit 2);
2. ``queue/`` head-branch refusal -> :class:`QueueBranchRefused` (exit 3);
3. ``evaluate_guards`` — the exact ``pr merge`` guard list, never
   re-implemented (P1, design §4 D12): a draft, red PR, dirty PR, wrong
   base, drifted head, or red ``main`` refuses with that guard's own
   type (exit 3);
4. ``member_is_linear`` -> :class:`NonLinearBranch` (exit 3);
5. evidence-run lookup (D2) -> :class:`NoEvidenceRun` (exit 3);
6. ``enqueue(run_id=None, singleton=force_batch, …)`` — idempotent;
   refuses an already-batched or already-landed entry or same-head
   ejected entry via chunk 1's :func:`enqueue_rule`;
7. plan over ``read_snapshot`` + ``decide_entry``:
   - ``force_batch`` -> ``"batch"`` (even when ``DIRECT`` was possible);
   - ``DIRECT`` -> ``"direct"``;
   - ``FORM_BATCH`` (no batch in flight) -> ``"batch"``;
   - ``WAIT`` (batch already in flight) -> ``"waiting"``.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from datetime import datetime
from typing import Literal

from harness.config import QUEUE_BRANCH_PREFIX
from harness.errors import Refused, Usage
from harness.gh.client import Transport
from harness.gh.pulls import pull_get
from harness.gh.runs import ci_pull_runs
from harness.output import render_table
from harness.pr.merge import evaluate_guards
from harness.queue.decisions import Decision, EnqueueVerdict, decide_entry
from harness.queue.errors import NoEvidenceRun, NonLinearBranch, QueueBranchRefused
from harness.queue.facts import evidence_run_of, read_snapshot
from harness.queue.git import member_is_linear
from harness.queue.rows import EntryState
from harness.queue.seams import QueueSeams, queue_note
from harness.queue.store import enqueue

ADD_SCHEMA = "harness/queue/add"
ADD_HEADERS = ("field", "value")

PlanKind = Literal["direct", "batch", "waiting"]
VerdictKind = Literal["accepted", "no_op", "reactivated"]


class AlreadyQueued(Refused):
    """``enqueue_rule`` refused re-enqueueing an already batched, landed,
    or same-head ejected entry (exit 3)."""

    def __init__(self, verdict: EnqueueVerdict, pr: int, state: str) -> None:
        super().__init__(f"PR #{pr} cannot be enqueued ({verdict.value} in state {state})")
        self.verdict = verdict
        self.pr = pr
        self.state = state

    def detail(self) -> dict[str, object]:
        return {"verdict": self.verdict.value, "pr": self.pr, "state": self.state}


@dataclass(frozen=True)
class QueueAddOutcome:
    """Typed result of ``harness queue add <pr> [--force-batch]``."""

    pr: int
    verdict: VerdictKind
    entry_state: str
    plan: PlanKind
    batch_id: int | None


def _evidence_started_at_iso(raw: str | None) -> datetime:
    if raw is None:
        raise Transport("evidence run carried no createdAt")
    try:
        instant = datetime.fromisoformat(raw)
    except ValueError as error:
        raise Transport(f"evidence run createdAt was not ISO: {error}") from error
    if instant.tzinfo is None:
        raise Transport("evidence run createdAt was naive")
    return instant


def _plan_of(
    seams: QueueSeams,
    *,
    pr: int,
    entry_state: EntryState,
    singleton: bool,
    evidence_started_at: datetime,
    batch_id: int | None,
    force_batch: bool,
) -> PlanKind:
    """Determine the reported plan (``direct`` | ``batch`` | ``waiting``)
    over chunk 1's pure ``decide_entry`` and a fresh snapshot."""
    if entry_state is EntryState.BATCHED:
        return "batch"
    if force_batch:
        snapshot = read_snapshot(seams)
        return "waiting" if snapshot.batch is not None else "batch"
    snapshot = read_snapshot(seams, evidence_started_at=evidence_started_at)
    from harness.queue.rows import QueueEntry

    probe = QueueEntry(
        pr=pr,
        branch="",
        head_sha="",
        evidence_run_id=0,
        evidence_started_at=evidence_started_at,
        state=EntryState.WAITING,
        batch_id=None,
        position=None,
        run_id=None,
        attempts=0,
        singleton=singleton,
        eject_reason=None,
        eject_detail=None,
        enqueued_at=evidence_started_at,
        updated_at=evidence_started_at,
    )
    verdict = decide_entry(probe, snapshot)
    if verdict is Decision.DIRECT:
        return "direct"
    if verdict is Decision.FORM_BATCH:
        return "batch"
    return "waiting"


def queue_add(
    seams: QueueSeams,
    pr: int,
    *,
    force_batch: bool = False,
) -> QueueAddOutcome:
    """Validate and enqueue a PR without starting a merge (D14).

    Exit codes through the CLI: 0 accepted, 3 typed refusal, 2 transport
    (the package's parkable class — recorded deviation from design §6's
    "5" slip).
    """
    if pr < 1:
        raise Usage("PR number must be positive")
    pull = pull_get(seams.client, pr)
    if pull.head_ref_name.startswith(QUEUE_BRANCH_PREFIX):
        seams.client.log_refusal("queue_add", "QueueBranchRefused", {"branch": pull.head_ref_name})
        raise QueueBranchRefused(pull.head_ref_name)

    # Reuse pr_merge's exact guard list — zero duplicated guard checks (P1).
    evaluate_guards(
        seams.client,
        seams.runner,
        seams.watch_script,
        pr,
        verified_sha=pull.head_ref_oid,
        store=seams.store,
        clock=seams.clock,
        sleeper=seams.sleeper,
    )

    if not member_is_linear(seams.runner, seams.main_checkout, pull.head_ref_oid):
        seams.client.log_refusal("queue_add", "NonLinearBranch", {"pr": pr})
        raise NonLinearBranch(pr)

    runs = ci_pull_runs(seams.client, pull.head_ref_name)
    evidence = evidence_run_of(runs, pull.head_ref_oid)
    if evidence is None:
        seams.client.log_refusal(
            "queue_add", "NoEvidenceRun", {"pr": pr, "head": pull.head_ref_oid}
        )
        raise NoEvidenceRun(pr, pull.head_ref_oid)
    started_at = _evidence_started_at_iso(evidence.created_at)

    entry, verdict = enqueue(
        seams.ledger,
        pr=pr,
        branch=pull.head_ref_name,
        head_sha=pull.head_ref_oid,
        evidence_run_id=evidence.database_id,
        evidence_started_at=started_at,
        run_id=None,
        singleton=force_batch,
        clock=seams.clock,
    )
    if verdict not in (
        EnqueueVerdict.ACCEPTED,
        EnqueueVerdict.NO_OP,
        EnqueueVerdict.REACTIVATED,
    ):
        seams.client.log_refusal(
            "queue_add",
            "AlreadyQueued",
            {"verdict": verdict.value, "pr": pr, "state": entry.state.value},
        )
        raise AlreadyQueued(verdict, pr, entry.state.value)

    if verdict is EnqueueVerdict.NO_OP and force_batch and entry.state is EntryState.WAITING:
        # Keep an already-waiting entry's plan honest if --force-batch was passed.
        plan = _plan_of(
            seams,
            pr=entry.pr,
            entry_state=entry.state,
            singleton=entry.singleton or force_batch,
            evidence_started_at=entry.evidence_started_at,
            batch_id=entry.batch_id,
            force_batch=force_batch,
        )
    else:
        plan = _plan_of(
            seams,
            pr=entry.pr,
            entry_state=entry.state,
            singleton=entry.singleton,
            evidence_started_at=entry.evidence_started_at,
            batch_id=entry.batch_id,
            force_batch=force_batch,
        )

    verdict_str: VerdictKind = (
        "accepted"
        if verdict is EnqueueVerdict.ACCEPTED
        else "reactivated"
        if verdict is EnqueueVerdict.REACTIVATED
        else "no_op"
    )
    queue_note(
        seams,
        {
            "action": "enqueue",
            "pr": pr,
            "verdict": verdict_str,
            "plan": plan,
            "force_batch": force_batch,
            "batch_id": entry.batch_id,
        },
    )
    return QueueAddOutcome(
        pr=pr,
        verdict=verdict_str,
        entry_state=entry.state.value,
        plan=plan,
        batch_id=entry.batch_id,
    )


def add_document(outcome: QueueAddOutcome) -> dict[str, object]:
    """The ``harness/queue/add`` v1 JSON payload (D14, §6)."""
    return {
        "schema": ADD_SCHEMA,
        "v": 1,
        "pr": outcome.pr,
        "verdict": outcome.verdict,
        "entry_state": outcome.entry_state,
        "plan": outcome.plan,
        "batch_id": outcome.batch_id,
    }


def add_rows(document: Mapping[str, object]) -> tuple[tuple[str, ...], ...]:
    """Human table rows for ``queue add``."""

    def cell(key: str) -> str:
        value = document.get(key)
        return "-" if value is None else str(value)

    return (
        ("pr", cell("pr")),
        ("verdict", cell("verdict")),
        ("entry_state", cell("entry_state")),
        ("plan", cell("plan")),
        ("batch_id", cell("batch_id")),
    )


def add_table(document: Mapping[str, object]) -> str:
    return render_table(ADD_HEADERS, add_rows(document), ascii_mode=False, colour=False)
