"""The queue's due step (stage-1 chunk-2 plan §7, §8): the evidence
wait on the batch PR — ``pr_wait`` called unchanged with its own
defaults, no green predicate of the queue's own (D5/D9) — and
``advance``'s routing: read, decide, act only after a won claim or a
conditional write; a lost one touches nothing and is ``NotMine``.

The outcome table is plan §7's: green (and BEHIND — the evidence is
complete, staleness is ``admit``'s business) marks the batch green;
DIRTY and a failing check run the chunk-1 red-batch rule — a batch of
one ejects its culprit, more split into singletons — and retire the
batch PR; a park counts, the third aborts (chunk-1 ``record_park``); a
closed batch PR aborts; any other merge state is Tooling (P3:
could-not-check is never green)."""

from typing import assert_never

from harness.errors import Tooling
from harness.gh.client import Transport
from harness.gh.rulesets import required_contexts
from harness.pr.watch import (
    BehindOrDirty,
    Failing,
    Green,
    PendingTimeout,
    PrClosed,
    pr_wait,
)
from harness.queue.build import QUEUE_ACTOR, build_batch
from harness.queue.decisions import ParkOutcome, RedOutcome, red_batch_rule
from harness.queue.outcomes import (
    Aborted,
    AbortReason,
    AdvanceOutcome,
    EvidenceOutcome,
    NoBatch,
    NotDue,
    NotMine,
    Parked,
    Split,
)
from harness.queue.retire import retire_batch_pr
from harness.queue.rows import BatchState, QueueBatch
from harness.queue.seams import QueueSeams, queue_note
from harness.queue.store import (
    BatchPatch,
    abort_batch,
    eject_red_singleton,
    get_batch,
    members_of,
    record_park,
    split_batch,
    transition_batch,
)


def _mark_green(seams: QueueSeams, batch: QueueBatch) -> EvidenceOutcome:
    """``testing -> green``, conditional; a lost condition is NotMine.
    The first turn's clock starts here (``next_since``, design D6): only
    ``advance_turn`` stamps it otherwise, so the first member's turn
    would never age into a proxy landing."""
    changed = transition_batch(
        seams.ledger,
        batch.batch_id,
        sources=frozenset({BatchState.TESTING}),
        target=BatchState.GREEN,
        clock=seams.clock,
        patch=BatchPatch(next_since=seams.clock.now()),
    )
    if not changed:
        queue_note(seams, {"action": "not_mine", "batch_id": batch.batch_id, "step": "evidence"})
        return NotMine()
    return Green()


def _red(seams: QueueSeams, batch: QueueBatch, *, reason: str, detail: str) -> EvidenceOutcome:
    """The red-batch rule (design D7, chunk-1 functions called, never
    re-implemented): a batch of one ejects its culprit with the
    evidence, more split into singletons; both outcomes retire the
    batch PR — a close that fails is a NOTE, never a split failure."""
    members = members_of(seams.ledger, batch.batch_id)
    if red_batch_rule(members) is RedOutcome.EJECT:
        moved = eject_red_singleton(
            seams.ledger, batch.batch_id, reason=reason, detail=detail, clock=seams.clock
        )
        if not moved:
            queue_note(
                seams, {"action": "not_mine", "batch_id": batch.batch_id, "step": "evidence"}
            )
            return NotMine()
    else:
        returned = split_batch(seams.ledger, batch.batch_id, clock=seams.clock)
        if not returned:
            queue_note(
                seams, {"action": "not_mine", "batch_id": batch.batch_id, "step": "evidence"}
            )
            return NotMine()
        queue_note(
            seams, {"action": "split", "batch_id": batch.batch_id, "returned": list(returned)}
        )
    retire_batch_pr(seams, batch)
    return Split()


def _park(seams: QueueSeams, batch: QueueBatch) -> EvidenceOutcome:
    """One park of a batch in ``testing``: counted, or the aborting
    third (chunk-1 ``record_park``)."""
    outcome = record_park(seams.ledger, batch.batch_id, clock=seams.clock)
    if outcome is ParkOutcome.COUNT:
        queue_note(seams, {"action": "park", "batch_id": batch.batch_id, "effect": "count"})
        return Parked()
    if outcome is ParkOutcome.ABORT:
        queue_note(
            seams,
            {
                "action": "abort",
                "batch_id": batch.batch_id,
                "note": AbortReason.PARKED_THREE_TIMES.value,
            },
        )
        return Aborted(reason=AbortReason.PARKED_THREE_TIMES)
    queue_note(seams, {"action": "not_mine", "batch_id": batch.batch_id, "step": "evidence"})
    return NotMine()


def _closed(seams: QueueSeams, batch: QueueBatch) -> EvidenceOutcome:
    """Someone closed the batch PR: the batch aborts and its members
    return to waiting."""
    returned = abort_batch(
        seams.ledger, batch.batch_id, note=AbortReason.BATCH_PR_CLOSED.value, clock=seams.clock
    )
    if not returned:
        queue_note(seams, {"action": "not_mine", "batch_id": batch.batch_id, "step": "evidence"})
        return NotMine()
    queue_note(
        seams,
        {
            "action": "abort",
            "batch_id": batch.batch_id,
            "note": AbortReason.BATCH_PR_CLOSED.value,
        },
    )
    return Aborted(reason=AbortReason.BATCH_PR_CLOSED)


def _required_or_all(seams: QueueSeams) -> tuple[str, ...]:
    """The ruleset's required contexts, the evidence wait's filter
    (chunk-3 plan D19, #2521): the checks the ruleset does not require
    are advisory — a red or pending one neither fails the wait nor
    holds it (the Rust coverage job runs ~3 minutes longer than the
    tests). An unreadable ruleset is NOT a park: the filter falls back
    to empty — unknown requirements, every check deciding, the
    pre-#2521 behaviour — under ONE ``dispatch.queue`` NOTE, exactly as
    the walk's ``_watch_required`` (re-implemented here: the queue is
    not the walk), and ``pr merge``'s own live ruleset read still
    guards every member landing."""
    try:
        return required_contexts(seams.client)
    except Transport:
        queue_note(seams, {"action": "evidence", "required_contexts": "unknown"})
        return ()


def await_evidence(seams: QueueSeams, batch: QueueBatch) -> EvidenceOutcome:
    """§7's outcome table over one unchanged ``pr_wait`` call (its own
    90 min / 30 s defaults, D9), filtered to the ruleset's required
    contexts (D19). ``testing`` without a recorded PR is Tooling — the
    row cannot be in this shape (§8)."""
    if batch.pr is None:
        raise Tooling("a batch in testing carries no batch PR")
    waited = pr_wait(
        seams.runner,
        seams.watch_script,
        batch.pr,
        store=seams.store,
        clock=seams.clock,
        sleeper=seams.sleeper,
        required=_required_or_all(seams),
    )
    note: dict[str, object] = {
        "action": "evidence",
        "batch_id": batch.batch_id,
        "pr": batch.pr,
        "verdict": type(waited).__name__,
    }
    if isinstance(waited, Green) and waited.advisory_failed:
        # A green with FAILed advisory checks is green — the NOTE names
        # them (#2521); the shape is otherwise byte-identical.
        note["advisory_failed"] = list(waited.advisory_failed)
    queue_note(seams, note)
    if isinstance(waited, Green):
        return _mark_green(seams, batch)
    if isinstance(waited, BehindOrDirty):
        if waited.merge_state == "BEHIND":
            return _mark_green(seams, batch)
        if waited.merge_state == "DIRTY":
            return _red(seams, batch, reason="dirty", detail="DIRTY")
        raise Tooling(f"pr-watch.sh reported merge state {waited.merge_state}")
    if isinstance(waited, Failing):
        return _red(
            seams,
            batch,
            reason="red",
            detail=", ".join(check.name for check in waited.checks),
        )
    if isinstance(waited, PendingTimeout):
        return _park(seams, batch)
    if isinstance(waited, PrClosed):
        return _closed(seams, batch)
    assert_never(waited)


def advance(seams: QueueSeams, batch_id: int, *, actor: str = QUEUE_ACTOR) -> AdvanceOutcome:
    """§8: read the batch fresh, route the one due step. ``building``
    builds, ``testing`` waits for the evidence, everything else is
    ``NotDue``; an unknown id is ``NoBatch``. Re-read before act: each
    step's write names the state it read, and the loser of a race is
    ``NotMine`` — the next actor's poll performs the step (D11)."""
    batch = get_batch(seams.ledger, batch_id)
    if batch is None:
        return NoBatch()
    if batch.state is BatchState.BUILDING:
        return build_batch(seams, batch, actor=actor)
    if batch.state is BatchState.TESTING:
        return await_evidence(seams, batch)
    return NotDue()
