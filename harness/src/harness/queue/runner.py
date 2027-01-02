"""``queue run`` — the poll and the loop (stage-1 chunk-3 plan §8,
D14-D16): one poll routes the one due step through the landed modules
(``advance`` for ``building``/``testing``, the landing doors for
``green``/``landing``, the finalize for a due or pending close); the
loop polls until the queue drains, an ejection or an abort ends it, or
a bound parks it — every wait through the injected sleeper, every
stamp through the injected clock. Could-not-check is a parkable,
counted wait (P3): never drained, never a merge on a guess — and a
batch in flight is never "drained" either: a poll with nothing for
this actor to do is a wait, counted like every other.
"""

import enum
from collections.abc import Mapping
from dataclasses import dataclass

from harness.config import QUEUE_POLL_LIMIT, QUEUE_POLL_SECONDS, TURN_SECONDS
from harness.dispatch.orchestrator import MAIN_RED_POLL_LIMIT
from harness.errors import Usage
from harness.gh.client import Transport
from harness.pr.merge import (
    BaseNotMain,
    ChecksFailing,
    ChecksPending,
    Draft,
    HeadDrifted,
    MainRed,
    MergeRefused,
    MergeStateNotClean,
    PrNotOpen,
    RequiredChecksUnknown,
    pr_merge,
)
from harness.pr.merge_watch import WatchTimedOut
from harness.queue.advance import advance
from harness.queue.build import QUEUE_ACTOR
from harness.queue.decisions import Decision, decide_entry, formation_plan
from harness.queue.errors import BatchInFlight, MemberNotWaiting, TreeUnreadable
from harness.queue.facts import read_snapshot
from harness.queue.finalize import Done, finalize
from harness.queue.finalize import FinalizePending as _OutcomePending
from harness.queue.landing import (
    MISMATCH_NOTE,
    Admission,
    Ejected,
    Lag,
    Landed,
    Mismatch,
    Parked,
    RedWait,
    Unconfirmed,
    admit_for_landing,
    after_landing,
    finish_stop,
    land_member,
)
from harness.queue.outcomes import (
    Aborted as AdvanceAborted,
)
from harness.queue.outcomes import (
    Built,
    Green,
    Split,
)
from harness.queue.rows import BatchState, EntryState, QueueBatch, QueueEntry
from harness.queue.seams import QueueSeams, queue_note
from harness.queue.store import (
    EntryPatch,
    batch_in_flight,
    finalize_pending_batches,
    form_batch,
    get_entry,
    transition_entry,
    waiting_entries,
)
from harness.queue.trees import read_main_position

__all__ = [
    "RUN_HEADERS",
    "Aborted",
    "Advanced",
    "Ejected",
    "FinalizePending",
    "Finalized",
    "Idle",
    "Lag",
    "Landed",
    "Mismatch",
    "Parked",
    "PollOutcome",
    "RedWait",
    "RunOutcome",
    "Unconfirmed",
    "run_document",
    "run_once",
    "run_queue",
    "run_rows",
]


# --- the poll outcome vocabulary (plan §8) ---


@dataclass(frozen=True)
class Advanced:
    """A due step moved the batch forward: built, green, split or
    stale-main rebuild."""

    kind: str
    batch_id: int | None = None


@dataclass(frozen=True)
class Aborted:
    """The batch aborted; the unlanded members are waiting again."""

    reason: str
    batch_id: int | None = None


@dataclass(frozen=True)
class Finalized:
    """A pending (or due) finalize completed."""

    batch_id: int


@dataclass(frozen=True)
class FinalizePending:
    """A finalize could not complete (the parkable wait, D10): the
    batch carries the ``finalize_pending`` note; the next poll
    retries."""

    batch_id: int


@dataclass(frozen=True)
class Idle:
    """Nothing is due: the queue is drained for this poll."""


PollOutcome = (
    Advanced
    | Landed
    | Mismatch
    | Ejected
    | Aborted
    | Finalized
    | FinalizePending
    | Lag
    | RedWait
    | Unconfirmed
    | Parked
    | Idle
)

#: The bounds and park reasons (D14, D15): lag polls park after
#: ``TURN_SECONDS // QUEUE_POLL_SECONDS`` (GitHub's ``mergeStateStatus``
#: lags behind a landing), red polls at the walk's own limit — no second
#: set of numbers — and EVERY poll that changed nothing after
#: ``QUEUE_POLL_LIMIT``.
_LAG_BOUND = TURN_SECONDS // QUEUE_POLL_SECONDS
_LAG = "lag"
_RED = "red"
_CHECK = "check"
_HELD = "held"
_LAG_REASON = "merge_state_lag"
_RED_REASON = "main_red"
_CHECK_REASON = "could_not_check"
_UNCHANGED_REASON = "queue_wait"

#: What ``--once`` reports for a poll that left a wait of each class.
_ONCE_REASON = {
    _LAG: _LAG_REASON,
    _RED: _RED_REASON,
    _CHECK: _CHECK_REASON,
    _HELD: _UNCHANGED_REASON,
}


def _from_advance(outcome: object, batch_id: int) -> PollOutcome:
    """The chunk-2 advance outcome mapped into the poll vocabulary:
    progress is progress, everything else waits idle."""
    if isinstance(outcome, Built):
        return Advanced("built", batch_id)
    if isinstance(outcome, Green):
        return Advanced("green", batch_id)
    if isinstance(outcome, Split):
        return Advanced("split", batch_id)
    if isinstance(outcome, AdvanceAborted):
        return Aborted(outcome.reason.value, batch_id)
    return Idle()


def _from_admission(seams: QueueSeams, batch: QueueBatch, admission: Admission) -> PollOutcome:
    """The landing doors (D15): a proxy-due turn holder lands, the two
    crash shapes (already landed, a stop another actor began) complete,
    a due finalize runs, D13's two shapes map to stale/aborted, and a
    turn a live walk holds — or a lost claim — waits idle."""
    if admission.kind == "land" and admission.entry is not None:
        if not admission.proxy:
            # The member's own walk holds the turn; the run does not
            # steal it before TURN_SECONDS (D5).
            return Idle()
        return land_member(seams, batch, admission.entry, proxy=True)
    if admission.kind == "already_landed" and admission.entry is not None:
        return after_landing(seams, batch, admission.entry)
    if admission.kind == "stop_due" and admission.entry is not None:
        return finish_stop(seams, batch, admission.entry)
    if admission.kind == "finalize_due":
        return _finalize(seams, batch)
    if admission.kind == "stale":
        return Advanced("stale", batch.batch_id)
    if admission.kind == "requeued":
        return Aborted("main_moved", batch.batch_id)
    return Idle()


def _finalize(seams: QueueSeams, batch: QueueBatch) -> PollOutcome:
    result = finalize(seams, batch)
    if isinstance(result, Done):
        return Finalized(batch.batch_id)
    if isinstance(result, _OutcomePending):
        return FinalizePending(batch.batch_id)
    raise Usage("finalize returned no outcome")


def _direct_landing(seams: QueueSeams, entry: QueueEntry) -> PollOutcome:
    """Direct landing for a lone walk-less waiting entry (stage-1 chunk-4
    plan D15): re-reads ``read_snapshot`` immediately before the merge
    call; if ``main`` moved under it, leaves the entry ``waiting`` and
    returns ``Idle`` so the next poll forms a batch; otherwise calls the
    unchanged ``pr_merge`` through the outcome table."""
    fresh = get_entry(seams.ledger, entry.pr)
    if fresh is None or fresh.state is not EntryState.WAITING or fresh.run_id is not None:
        return Idle()
    snapshot = read_snapshot(seams, evidence_started_at=fresh.evidence_started_at)
    if decide_entry(fresh, snapshot) is not Decision.DIRECT:
        return Idle()
    queue_note(seams, {"action": "land", "batch_id": None, "pr": fresh.pr, "direct": True})
    try:
        merged = pr_merge(
            seams.client,
            seams.runner,
            seams.watch_script,
            fresh.pr,
            verified_sha=fresh.head_sha,
            sleeper=seams.sleeper,
            clock=seams.clock,
            store=seams.store,
        )
    except PrNotOpen as closed:
        if closed.state == "MERGED":
            return _record_direct_landed(seams, fresh)
        return _eject_direct(seams, fresh, reason="pr_closed", detail=closed.state)
    except HeadDrifted as drifted:
        return _eject_direct(seams, fresh, reason="head_moved", detail=str(drifted.detail()))
    except (Draft, BaseNotMain, RequiredChecksUnknown, ChecksPending, ChecksFailing) as guard:
        return _eject_direct(seams, fresh, reason=type(guard).__name__, detail=str(guard.detail()))
    except MergeRefused as refused:
        return _eject_direct(seams, fresh, reason="merge_refused", detail=str(refused.detail()))
    except MergeStateNotClean as lag:
        queue_note(
            seams,
            {"action": "lag", "batch_id": None, "pr": fresh.pr, "state": lag.state},
        )
        return Lag()
    except MainRed as red:
        queue_note(
            seams,
            {"action": "main_red", "batch_id": None, "pr": fresh.pr, "run_id": red.run_id},
        )
        return RedWait()
    except WatchTimedOut:
        queue_note(
            seams,
            {"action": "park", "batch_id": None, "pr": fresh.pr, "reason": "merge_unconfirmed"},
        )
        return Unconfirmed()
    except Transport:
        queue_note(
            seams,
            {"action": "park", "batch_id": None, "pr": fresh.pr, "reason": "could_not_check"},
        )
        return Parked()
    if not merged.merged:
        return _eject_direct(seams, fresh, reason="pr_closed", detail="CLOSED")
    return _record_direct_landed(seams, fresh)


def _record_direct_landed(seams: QueueSeams, entry: QueueEntry) -> PollOutcome:
    """Transition a direct-landed walk-less entry from ``waiting`` to
    ``landed`` via one conditional UPDATE (P4)."""
    moved = transition_entry(
        seams.ledger,
        entry.pr,
        sources=frozenset({EntryState.WAITING}),
        target=EntryState.LANDED,
        clock=seams.clock,
    )
    if moved:
        queue_note(seams, {"action": "landed", "batch_id": None, "pr": entry.pr, "direct": True})
    return Landed()


def _eject_direct(seams: QueueSeams, entry: QueueEntry, *, reason: str, detail: str) -> PollOutcome:
    transition_entry(
        seams.ledger,
        entry.pr,
        sources=frozenset({EntryState.WAITING}),
        target=EntryState.EJECTED,
        clock=seams.clock,
        patch=EntryPatch(eject_reason=reason, eject_detail=detail),
    )
    queue_note(
        seams,
        {
            "action": "eject",
            "batch_id": None,
            "pr": entry.pr,
            "reason": reason,
            "detail": detail,
        },
    )
    return Ejected(reason=reason, pr=entry.pr)


def _drive_waiting_walk_less(seams: QueueSeams) -> PollOutcome:
    """Idle-branch waiting decision for walk-less entries (stage-1
    chunk-4 plan D15): iterate waiting walk-less entries in readiness
    order — ``DIRECT`` lands directly, ``FORM_BATCH`` forms one batch
    atomically, ``WAIT`` moves on. Walk-owned waiting entries belong to
    their own walks and are skipped here."""
    waiting = [entry for entry in waiting_entries(seams.ledger) if entry.run_id is None]
    if not waiting:
        return Idle()
    for entry in waiting:
        snapshot = read_snapshot(seams, evidence_started_at=entry.evidence_started_at)
        verdict = decide_entry(entry, snapshot)
        if verdict is Decision.DIRECT:
            return _direct_landing(seams, entry)
        if verdict is Decision.FORM_BATCH:
            all_waiting = waiting_entries(seams.ledger)
            plan = formation_plan(all_waiting)
            by_pr = {item.pr: item for item in all_waiting}
            chosen = [by_pr[pr] for pr in plan if pr in by_pr]
            if not chosen:
                continue
            main = read_main_position(seams.runner, seams.store, seams.clock, seams.main_checkout)
            try:
                batch = form_batch(
                    seams.ledger,
                    members=chosen,
                    base_sha=main.sha,
                    clock=seams.clock,
                )
            except (BatchInFlight, MemberNotWaiting):
                return Idle()
            queue_note(
                seams,
                {
                    "action": "build",
                    "batch_id": batch.batch_id,
                    "members": [m.pr for m in chosen],
                },
            )
            return Advanced("formed", batch.batch_id)
    return Idle()


def run_once(seams: QueueSeams, *, actor: str = QUEUE_ACTOR) -> PollOutcome:
    """One poll (D15): a batch in flight routes its due step; none —
    the oldest pending finalize; then walk-less waiting entries (chunk-4
    plan D15); then idle. Could-not-check parks: a counted, resumable
    wait, never drained (P3)."""
    try:
        batch = batch_in_flight(seams.ledger)
        if batch is None:
            pending = finalize_pending_batches(seams.ledger)
            if pending:
                return _finalize(seams, pending[0])
            return _drive_waiting_walk_less(seams)
        if batch.state in (BatchState.BUILDING, BatchState.TESTING):
            return _from_advance(advance(seams, batch.batch_id, actor=actor), batch.batch_id)
        return _from_admission(seams, batch, admit_for_landing(seams, batch.batch_id))
    except (Transport, TreeUnreadable):
        return Parked()


# --- the run document (D16) and the loop ---


class RunExit(enum.IntEnum):
    """``queue run``'s exit codes (D16): drained, parked, ejected,
    aborted."""

    DRAINED = 0
    EJECTED = 1
    PARKED = 2
    ABORTED = 3


RUN_SCHEMA = "harness/queue/run"
RUN_HEADERS = ("field", "value")


def run_document(
    *,
    once: bool,
    outcome: str,
    batch_id: int | None,
    pr: int | None,
    polls: int,
    reason: str | None,
) -> dict[str, object]:
    """The ``harness/queue/run`` v1 payload (D16)."""
    return {
        "schema": RUN_SCHEMA,
        "v": 1,
        "once": once,
        "outcome": outcome,
        "batch_id": batch_id,
        "pr": pr,
        "polls": polls,
        "reason": reason,
    }


def run_rows(document: Mapping[str, object]) -> tuple[tuple[str, ...], ...]:
    """The human table's rows — the golden's bytes."""

    def cell(key: str) -> str:
        value = document.get(key)
        return "-" if value is None else str(value)

    return (
        ("outcome", cell("outcome")),
        ("batch_id", cell("batch_id")),
        ("pr", cell("pr")),
        ("polls", cell("polls")),
        ("reason", cell("reason")),
    )


@dataclass(frozen=True)
class RunOutcome:
    """The loop's result: the D16 document and the verb's exit code."""

    document: dict[str, object]
    exit_code: int


def _wait_class(outcome: PollOutcome) -> str | None:
    """The no-change class of a poll that is neither terminal nor
    progress — ``_LAG``, ``_RED``, ``_CHECK`` (could-not-check, a
    finalize that could not complete) or ``_HELD`` (a batch is in flight
    and nothing is this actor's to do) — or ``None`` for a poll that
    moved the queue."""
    if isinstance(outcome, Lag):
        return _LAG
    if isinstance(outcome, RedWait):
        return _RED
    if isinstance(outcome, (Parked, FinalizePending)):
        return _CHECK
    if isinstance(outcome, Idle):
        return _HELD
    return None


def _bound_reason(*, lag: int, red: int, unchanged: int) -> str | None:
    """The park reason once a count reaches its bound, else ``None``."""
    if lag >= _LAG_BOUND:
        return _LAG_REASON
    if red >= MAIN_RED_POLL_LIMIT:
        return _RED_REASON
    if unchanged >= QUEUE_POLL_LIMIT:
        return _UNCHANGED_REASON
    return None


def _ids(in_flight: QueueBatch | None) -> tuple[int | None, int | None]:
    """The in-flight batch's id and its PR: the document's ``batch_id``
    and, except for an ejection (which names the member), its ``pr``."""
    if in_flight is None:
        return None, None
    return in_flight.batch_id, in_flight.pr


def _done(
    *,
    once: bool,
    outcome: str,
    reason: str | None,
    batch_id: int | None,
    pr: int | None,
    polls: int,
    code: RunExit,
) -> RunOutcome:
    """The loop's return for one poll (D16): the document and the
    verb's exit code."""
    return RunOutcome(
        document=run_document(
            once=once,
            outcome=outcome,
            batch_id=batch_id,
            pr=pr,
            polls=polls,
            reason=reason,
        ),
        exit_code=int(code),
    )


def _terminal(
    outcome: PollOutcome, in_flight: QueueBatch | None, *, once: bool, polls: int
) -> RunOutcome | None:
    """The run's end when a poll ends it (D16), else ``None``: drained —
    only with nothing in flight —, ejected (the member and its reason),
    aborted (a tree mismatch is an abort of the batch), or an unconfirmed
    merge parked."""
    batch_id, batch_pr = _ids(in_flight)
    if isinstance(outcome, Idle) and in_flight is None:
        return _done(
            once=once,
            outcome="drained",
            reason=None,
            batch_id=None,
            pr=None,
            polls=polls,
            code=RunExit.DRAINED,
        )
    if isinstance(outcome, Ejected):
        return _done(
            once=once,
            outcome="ejected",
            reason=outcome.reason,
            batch_id=batch_id,
            pr=outcome.pr,
            polls=polls,
            code=RunExit.EJECTED,
        )
    if isinstance(outcome, Mismatch):
        outcome = Aborted(MISMATCH_NOTE, batch_id)
    if isinstance(outcome, Aborted):
        aborted_id = outcome.batch_id if outcome.batch_id is not None else batch_id
        return _done(
            once=once,
            outcome="aborted",
            reason=outcome.reason,
            batch_id=aborted_id,
            pr=batch_pr,
            polls=polls,
            code=RunExit.ABORTED,
        )
    if isinstance(outcome, Unconfirmed):
        return _done(
            once=once,
            outcome="parked",
            reason="merge_unconfirmed",
            batch_id=batch_id,
            pr=batch_pr,
            polls=polls,
            code=RunExit.PARKED,
        )
    return None


def run_queue(seams: QueueSeams, *, once: bool, actor: str = QUEUE_ACTOR) -> RunOutcome:
    """The loop (D15): poll; a terminal outcome returns; a poll that
    moved the queue restarts the counts; a poll that changed nothing
    counts toward its bounds — lag, red, and every no-change poll
    (``queue_wait``) — and sleeps through the injected sleeper before
    the next poll. ``--once`` performs one poll and reports what the
    poll left: ``drained`` when nothing is due or the poll moved the
    queue, ``parked`` with the wait's reason otherwise — the caller
    re-runs."""
    lag = red = unchanged = 0
    polls = 0
    while True:
        in_flight = batch_in_flight(seams.ledger)
        batch_id, batch_pr = _ids(in_flight)
        polls += 1
        outcome = run_once(seams, actor=actor)
        ended = _terminal(outcome, in_flight, once=once, polls=polls)
        if ended is not None:
            return ended
        waited = _wait_class(outcome)
        if waited is None:
            # Progress (a landing, an advance, a finalize): the counts
            # restart.
            lag = red = unchanged = 0
            if once:
                return _done(
                    once=True,
                    outcome="drained",
                    reason=None,
                    batch_id=batch_id,
                    pr=batch_pr,
                    polls=polls,
                    code=RunExit.DRAINED,
                )
            seams.sleeper.sleep(QUEUE_POLL_SECONDS)
            continue
        unchanged += 1
        if waited == _LAG:
            lag += 1
        if waited == _RED:
            red += 1
        reason = (
            _ONCE_REASON[waited] if once else _bound_reason(lag=lag, red=red, unchanged=unchanged)
        )
        if reason is not None:
            if reason == _UNCHANGED_REASON and not once:
                queue_note(
                    seams,
                    {
                        "action": "park",
                        "batch_id": batch_id,
                        "reason": _UNCHANGED_REASON,
                        "polls": polls,
                    },
                )
            return _done(
                once=once,
                outcome="parked",
                reason=reason,
                batch_id=batch_id,
                pr=batch_pr,
                polls=polls,
                code=RunExit.PARKED,
            )
        seams.sleeper.sleep(QUEUE_POLL_SECONDS)
