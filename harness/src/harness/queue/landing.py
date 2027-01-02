"""The landing step (stage-1 chunk-3 plan §5, §7): the admission of the
turn holder, the landing effect through the unchanged ``pr_merge``, and
the post-landing step. ``pr_merge`` is called exactly as the walk calls
it — same six arguments, ``pr`` the member's, ``verified_sha`` the head
recorded at enqueue (D7); the batch PR's number never reaches a merge
argv (P1). §7's outcome table classifies every typed exit of the
call and its returned verdict; the pure decisions take values, never
seams (design §3).
"""

import json
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from datetime import timedelta
from typing import Literal

from harness.clock import Clock
from harness.config import TURN_SECONDS
from harness.errors import HarnessError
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
from harness.queue.decisions import QueueSnapshot, Wait, WaitReason, admit
from harness.queue.errors import QueueRowDrift, TreeUnreadable
from harness.queue.finalize import finalize
from harness.queue.rows import BatchState, EntryState, QueueBatch, QueueEntry
from harness.queue.seams import QueueSeams, queue_note
from harness.queue.store import (
    BatchPatch,
    EntryPatch,
    abort_batch,
    advance_turn,
    eject_entry,
    get_batch,
    get_entry,
    mark_landed,
    members_of,
    transition_batch,
    transition_entry,
)
from harness.queue.trees import expected_tree, landing_tree_matches, read_main_position

#: The ledger note a mismatch abort carries (D11): the sequence stopped
#: because the landed tree differs from the tree the batch tested.
MISMATCH_NOTE = "landing_tree_mismatch"


# --- the typed outcomes (plan §5, §7) ---


@dataclass(frozen=True)
class Landed:
    """The member's landing completed and the tree check held."""


@dataclass(frozen=True)
class Mismatch:
    """The tree check failed after a confirmed landing (D11): the
    member counts as landed, the sequence stopped, the members behind it
    returned to waiting to re-batch on the new ``main``."""


@dataclass(frozen=True)
class Ejected:
    """The member's landing was refused; it ejected with the guard's
    name as evidence and the sequence stopped after it (design D6)."""

    reason: str
    pr: int


@dataclass(frozen=True)
class Lag:
    """GitHub's ``mergeStateStatus`` lags behind the previous landing
    (D14): no write; the caller re-polls."""


@dataclass(frozen=True)
class RedWait:
    """``main``'s latest completed CI run is red (D14): no write."""


@dataclass(frozen=True)
class Unconfirmed:
    """The merge was accepted but unconfirmed inside the watch window:
    the parkable wait (§7)."""


@dataclass(frozen=True)
class Parked:
    """Could-not-check (``Transport``): no write, resumable (P3)."""


LandingOutcome = Landed | Mismatch | Ejected | Lag | RedWait | Unconfirmed | Parked


@dataclass(frozen=True)
class Admission:
    """``admit_for_landing``'s verdict (plan §5): ``land`` carries the
    turn holder and its proxy flag; ``wait`` carries the typed reason;
    ``stale``/``requeued`` are D13's two ``main_moved`` shapes;
    ``already_landed``/``finalize_due``/``stop_due`` are D12's three
    crash-recovery shapes."""

    kind: Literal["land", "wait", "stale", "requeued", "already_landed", "finalize_due", "stop_due"]
    entry: QueueEntry | None = None
    proxy: bool = False
    wait: Wait | None = None
    batch: QueueBatch | None = None


def proxy_rule(entry: QueueEntry, turn_age: timedelta | None) -> bool:
    """Who lands this turn (D5): a walk-less entry has no walk to land
    it — at once; a turn older than ``TURN_SECONDS`` may be proxy-landed
    by any actor. A ``None`` age (a batch that just turned green) reads
    as age zero."""
    if entry.run_id is None:
        return True
    return turn_age is not None and turn_age >= timedelta(seconds=TURN_SECONDS)


def _turn_age(clock: Clock, batch: QueueBatch) -> timedelta | None:
    """The turn's age, or ``None`` when the batch has none yet (D5)."""
    if batch.next_since is None:
        return None
    return clock.now() - batch.next_since


def _stale_or_requeue(seams: QueueSeams, batch: QueueBatch) -> Admission:
    """D13's two ``main_moved`` shapes: at position 1 nothing landed —
    the batch is stale and rebuilds on the new ``main``; after a landed
    prefix the tested combination is broken — the batch aborts and the
    members behind the prefix return to waiting."""
    if batch.next_position == 1:
        changed = transition_batch(
            seams.ledger,
            batch.batch_id,
            sources=frozenset({BatchState.GREEN, BatchState.LANDING}),
            target=BatchState.BUILDING,
            clock=seams.clock,
            patch=BatchPatch(clear_claim=True, note="stale_main"),
        )
        if not changed:
            return Admission(kind="wait", batch=batch, wait=Wait(WaitReason.BATCH_NOT_GREEN))
        queue_note(seams, {"action": "stale", "batch_id": batch.batch_id})
        return Admission(kind="stale", batch=batch)
    members = members_of(seams.ledger, batch.batch_id)
    returned = abort_batch(
        seams.ledger,
        batch.batch_id,
        note="main_moved",
        clock=seams.clock,
        after_position=batch.next_position - 1,
    )
    if not returned:
        return Admission(kind="wait", batch=batch, wait=Wait(WaitReason.BATCH_NOT_GREEN))
    queue_note(
        seams,
        {"action": "requeue", "batch_id": batch.batch_id, "returned": list(returned)},
    )
    # The dead batch's PR is finalized like every stop's: the members
    # re-batch into a NEW batch with its own PR.
    finalize_stopped(seams, batch.batch_id, members=members)
    return Admission(kind="requeued", batch=batch)


def admit_for_landing(seams: QueueSeams, batch_id: int) -> Admission:
    """The reads and the pure ``admit`` for the turn holder (plan §5):
    the batch fresh from the ledger, the entry at ``next_position`` in
    D12's four shapes, ``main`` read through the tree check's children,
    then the pure decision. ``MAIN_MOVED`` is D13's stale/requeue pair;
    every other refusal is the typed wait the caller re-polls."""
    batch = get_batch(seams.ledger, batch_id)
    if batch is None or batch.state not in (BatchState.GREEN, BatchState.LANDING):
        return Admission(kind="wait", batch=batch, wait=Wait(WaitReason.BATCH_NOT_GREEN))
    members = members_of(seams.ledger, batch_id)
    entry = next((member for member in members if member.position == batch.next_position), None)
    if entry is None:
        # The last member landed and the turn advanced past it: finalize
        # is due (D12's third shape).
        return Admission(kind="finalize_due", batch=batch)
    if entry.state is EntryState.LANDED:
        # An actor died between mark_landed and advance_turn; the next
        # actor completes the step (D12's second shape).
        return Admission(kind="already_landed", entry=entry, batch=batch)
    if entry.state is EntryState.EJECTED:
        # An actor died between the ejection and the stop's abort (the
        # landing-phase stop is two writes): the next actor completes
        # the stop (D12's fourth shape) — the ejection is not repeated.
        return Admission(kind="stop_due", entry=entry, batch=batch)
    if entry.state is not EntryState.BATCHED:
        raise QueueRowDrift(f"entry {entry.pr} sits at the turn in state {entry.state.value}")
    main = read_main_position(seams.runner, seams.store, seams.clock, seams.main_checkout)
    verdict = admit(entry, batch, QueueSnapshot(batch=batch, waiting=(), merges=(), main=main))
    if verdict == "LAND":
        return Admission(
            kind="land",
            entry=entry,
            proxy=proxy_rule(entry, _turn_age(seams.clock, batch)),
            batch=batch,
        )
    # A non-LAND verdict is the typed Wait itself.
    if verdict.reason is WaitReason.MAIN_MOVED:
        return _stale_or_requeue(seams, batch)
    return Admission(kind="wait", entry=entry, batch=batch, wait=verdict)


# --- the landing effect and §7's outcome table ---


def _eject_detail(error: HarnessError) -> str:
    """The refusal's structured payload as the ejection's evidence."""
    return json.dumps(error.detail(), sort_keys=True)


def finalize_stopped(seams: QueueSeams, batch_id: int, *, members: Sequence[QueueEntry]) -> None:
    """A stopped batch's PR goes through :func:`finalize` — the one
    close (comment, close, branch delete) that marks the batch
    ``finalize_pending`` when it fails, so the next poll retries (D9):
    a dead batch's PR never stays open unnoticed, and no verb can
    close it late (``queue abort`` refuses a terminal batch). Idempotent
    by state: a late second actor finds the PR closed and changes
    nothing. ``members`` is the batch's member list read BEFORE the
    stop's abort — the closing comment names the members the abort is
    returning, which have left the batch by the time it renders."""
    stopped = get_batch(seams.ledger, batch_id)
    if stopped is not None:
        finalize(seams, stopped, members=members)


def finish_stop(seams: QueueSeams, batch: QueueBatch, entry: QueueEntry) -> Ejected:
    """Complete a landing-phase stop (§7): the sequence stops after the
    already-ejected member — the members behind it return to waiting, a
    landed prefix stays landed (design D6: they were tested with it) —
    and the dead batch's PR is finalized. The caller either just wrote
    the ejection (``_stop_ejected``) or found it at the turn (crash
    recovery, D12's fourth shape); the evidence is the ledger row's,
    read fresh. Every write is conditional, so a second actor
    completing the same stop changes nothing."""
    if entry.position is None:
        raise QueueRowDrift(f"entry {entry.pr} carries no position")
    evidence = get_entry(seams.ledger, entry.pr)
    if (
        evidence is None
        or evidence.state is not EntryState.EJECTED
        or evidence.eject_reason is None
    ):
        raise QueueRowDrift(f"entry {entry.pr} is not an ejected member")
    members = members_of(seams.ledger, batch.batch_id)
    returned = abort_batch(
        seams.ledger,
        batch.batch_id,
        note=f"ejected:{entry.pr}",
        clock=seams.clock,
        after_position=entry.position - 1,
    )
    queue_note(
        seams,
        {
            "action": "eject",
            "batch_id": batch.batch_id,
            "pr": entry.pr,
            "reason": evidence.eject_reason,
            "detail": evidence.eject_detail,
            "returned": list(returned),
        },
    )
    finalize_stopped(seams, batch.batch_id, members=members)
    return Ejected(reason=evidence.eject_reason, pr=entry.pr)


def _stop_ejected(
    seams: QueueSeams, batch: QueueBatch, entry: QueueEntry, *, reason: str, detail: str
) -> Ejected:
    """§7's stop rows: the member ejects with the refusal as evidence,
    then the sequence stops after it."""
    eject_entry(seams.ledger, entry.pr, reason=reason, detail=detail, clock=seams.clock)
    return finish_stop(seams, batch, entry)


def record_direct_landed(seams: QueueSeams, entry: QueueEntry) -> Landed:
    """A directly-landed member leaves ``waiting`` for ``landed`` through
    one conditional UPDATE (design D1, P4). Whoever sees the merged PR
    first records it — the walk after its own merge, or ``queue run``
    after its direct landing — and a second actor changes nothing. Until
    it is recorded the entry counts as company for every later lone
    entry, which would then form a batch instead of landing directly."""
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


def land_member(
    seams: QueueSeams, batch: QueueBatch, entry: QueueEntry, *, proxy: bool
) -> LandingOutcome:
    """The landing effect (plan §5): ``pr_merge`` called exactly as the
    walk calls it — the member's PR, the head recorded at enqueue (D7) —
    then §7's outcome table. The tree check's could-not-check after a
    confirmed merge parks too: the ledger is untouched and the next
    actor completes the landing through the racing-actor path (P3).
    ``Usage``/``Tooling`` are a harness bug and propagate."""
    if entry.position is None:
        raise QueueRowDrift(f"entry {entry.pr} carries no position")
    queue_note(
        seams,
        {
            "action": "land",
            "batch_id": batch.batch_id,
            "pr": entry.pr,
            "position": entry.position,
            "proxy": proxy,
        },
    )
    try:
        return _landing_attempt(seams, batch, entry)
    except TreeUnreadable:
        queue_note(
            seams,
            {
                "action": "park",
                "batch_id": batch.batch_id,
                "pr": entry.pr,
                "reason": "could_not_check",
            },
        )
        return Parked()


def _merge_outcome(
    seams: QueueSeams,
    entry: QueueEntry,
    *,
    batch_id: int | None,
    landed: Callable[[], LandingOutcome],
    refused: Callable[[str, str], LandingOutcome],
) -> LandingOutcome:
    """§7's outcome table over ONE ``pr_merge`` call, shared by the batch
    landing and the direct landing so the two never classify a typed
    exit differently. ``landed`` runs after a confirmed merge — or a
    racing actor's; ``refused`` receives the ejection's reason and
    evidence when a guard stopped the landing. Could-not-check parks:
    the ledger is untouched and the next actor completes the landing
    (P3). ``Usage``/``Tooling`` are a harness bug and propagate."""
    try:
        merged = pr_merge(
            seams.client,
            seams.runner,
            seams.watch_script,
            entry.pr,
            verified_sha=entry.head_sha,
            sleeper=seams.sleeper,
            clock=seams.clock,
            store=seams.store,
        )
    except PrNotOpen as closed:
        if closed.state == "MERGED":
            return landed()
        return refused("pr_closed", closed.state)
    except HeadDrifted as drifted:
        return refused("head_moved", _eject_detail(drifted))
    except (Draft, BaseNotMain, RequiredChecksUnknown, ChecksPending, ChecksFailing) as guard:
        return refused(type(guard).__name__, _eject_detail(guard))
    except MergeRefused as refused_merge:
        return refused("merge_refused", _eject_detail(refused_merge))
    except MergeStateNotClean as lag:
        queue_note(
            seams,
            {"action": "lag", "batch_id": batch_id, "pr": entry.pr, "state": lag.state},
        )
        return Lag()
    except MainRed as red:
        queue_note(
            seams,
            {"action": "main_red", "batch_id": batch_id, "pr": entry.pr, "run_id": red.run_id},
        )
        return RedWait()
    except WatchTimedOut:
        queue_note(
            seams,
            {"action": "park", "batch_id": batch_id, "pr": entry.pr, "reason": "merge_unconfirmed"},
        )
        return Unconfirmed()
    except Transport:
        queue_note(
            seams,
            {"action": "park", "batch_id": batch_id, "pr": entry.pr, "reason": "could_not_check"},
        )
        return Parked()
    if not merged.merged:
        # The confirmation watch read the member PR CLOSED: the merge
        # child ran, nothing landed. ``pr_merge`` returns rather than
        # raises here (the walk fails the run as ``merge_unconfirmed``)
        # — the ``pr_closed`` row read late, never a landing.
        return refused("pr_closed", "CLOSED")
    return landed()


def _landing_attempt(seams: QueueSeams, batch: QueueBatch, entry: QueueEntry) -> LandingOutcome:
    """The batch landing: a refusal ejects the member and stops the
    sequence after it (design D6); a confirmed merge runs the
    post-landing step."""
    return _merge_outcome(
        seams,
        entry,
        batch_id=batch.batch_id,
        landed=lambda: after_landing(seams, batch, entry),
        refused=lambda reason, detail: _stop_ejected(
            seams, batch, entry, reason=reason, detail=detail
        ),
    )


def land_directly(seams: QueueSeams, entry: QueueEntry) -> LandingOutcome:
    """A lone walk-less entry's direct landing (design D1, chunk-4 plan
    D15): the same ``pr_merge`` call and the same outcome table as a
    batch landing, with no batch behind it — a confirmed merge records
    the entry landed, a refusal ejects it with the guard's evidence."""
    queue_note(seams, {"action": "land", "batch_id": None, "pr": entry.pr, "direct": True})
    return _merge_outcome(
        seams,
        entry,
        batch_id=None,
        landed=lambda: record_direct_landed(seams, entry),
        refused=lambda reason, detail: _eject_direct(seams, entry, reason=reason, detail=detail),
    )


def _eject_direct(seams: QueueSeams, entry: QueueEntry, *, reason: str, detail: str) -> Ejected:
    """A refused direct landing ejects the waiting entry — one
    conditional UPDATE carrying the refusal as evidence."""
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
        {"action": "eject", "batch_id": None, "pr": entry.pr, "reason": reason, "detail": detail},
    )
    return Ejected(reason=reason, pr=entry.pr)


def after_landing(seams: QueueSeams, batch: QueueBatch, entry: QueueEntry) -> LandingOutcome:
    """The post-landing step (plan §5): the tree check first (P6 — the
    guarantee is verified, not assumed), then the writes. Equal: the
    member is recorded landed and the turn advances. Unequal (D11): the
    member's PR *did* merge, so it still counts as landed — its walk's
    finish flow must run — and the sequence stops; the members behind it
    return to waiting. Could-not-check (a failed fetch, an unreadable
    tree) is the parkable class and never counts as equal (P3): no
    write, resumable."""
    if entry.position is None:
        raise QueueRowDrift(f"entry {entry.pr} carries no position")
    main = read_main_position(seams.runner, seams.store, seams.clock, seams.main_checkout)
    tested = expected_tree(batch, entry.position)
    if not landing_tree_matches(main, tested):
        queue_note(
            seams,
            {
                "action": "tree_mismatch",
                "batch_id": batch.batch_id,
                "pr": entry.pr,
                "position": entry.position,
                "main_tree": main.tree,
                "expected_tree": tested,
            },
        )
        mark_landed(seams.ledger, entry.pr, batch_id=batch.batch_id, clock=seams.clock)
        members = members_of(seams.ledger, batch.batch_id)
        abort_batch(
            seams.ledger,
            batch.batch_id,
            note=MISMATCH_NOTE,
            clock=seams.clock,
            after_position=entry.position,
        )
        finalize_stopped(seams, batch.batch_id, members=members)
        return Mismatch()
    mark_landed(seams.ledger, entry.pr, batch_id=batch.batch_id, clock=seams.clock)
    queue_note(
        seams,
        {
            "action": "landed",
            "batch_id": batch.batch_id,
            "pr": entry.pr,
            "position": entry.position,
        },
    )
    advanced = advance_turn(
        seams.ledger, batch.batch_id, expected_position=entry.position, clock=seams.clock
    )
    if advanced and entry.position == len(members_of(seams.ledger, batch.batch_id)):
        # The last member landed and the turn claim is ours: finalize
        # (§6). A lost race or a pending close is the next poll's
        # FinalizeDue / finalize_pending_batches retry.
        finalize(seams, batch)
    return Landed()
