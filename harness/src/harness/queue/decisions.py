"""The queue's pure decisions (stage-1 chunk-1 plan §7): every function
here is pure over the values a caller supplies — no runner, no clock,
no ledger handle, no subprocess. Effects live in
:mod:`harness.queue.store`; chunks 2-4 decide when they run.
"""

import enum
from collections.abc import Sequence
from dataclasses import dataclass
from datetime import datetime
from typing import Literal

from harness.config import MAX_BATCH, QUEUE_PARK_ABORT_AT
from harness.errors import Usage
from harness.queue.rows import BatchState, EntryState, QueueBatch, QueueEntry


class EnqueueVerdict(enum.StrEnum):
    """What ``enqueue_rule`` says about a (possibly existing) entry."""

    ACCEPTED = "accepted"
    NO_OP = "no_op"
    REACTIVATED = "reactivated"
    REFUSED_LANDED = "refused_landed"
    REFUSED_BATCHED = "refused_batched"
    REFUSED_SAME_HEAD = "refused_same_head"


def enqueue_rule(existing: QueueEntry | None, head_sha: str) -> EnqueueVerdict:
    """The enqueue decision (plan §7's table): an entry already present
    is a no-op while it still waits or batches on the same head;
    a terminal entry re-activates only on a different head — an
    ejected PR is never silently stuck."""
    if existing is None:
        return EnqueueVerdict.ACCEPTED
    if existing.state in (EntryState.WAITING, EntryState.BATCHED):
        if existing.head_sha == head_sha:
            return EnqueueVerdict.NO_OP
        if existing.state is EntryState.BATCHED:
            return EnqueueVerdict.REFUSED_BATCHED
        return EnqueueVerdict.REACTIVATED
    if existing.state in (EntryState.EJECTED, EntryState.DROPPED):
        if existing.head_sha == head_sha:
            return EnqueueVerdict.REFUSED_SAME_HEAD
        return EnqueueVerdict.REACTIVATED
    return EnqueueVerdict.REFUSED_LANDED


class Decision(enum.StrEnum):
    """What a waiting entry should do next (design plan D1, D8)."""

    DIRECT = "direct"
    FORM_BATCH = "form_batch"
    WAIT = "wait"


class RedOutcome(enum.StrEnum):
    """What a red batch does (design plan D7): a batch of one has a
    culprit by definition; more than one member splits."""

    SPLIT = "split"
    EJECT = "eject"


class ParkOutcome(enum.StrEnum):
    """What a park of a batch in ``testing`` does (design plan §5):
    count on every member, or abort at the bound."""

    COUNT = "count"
    ABORT = "abort"


def red_batch_rule(members: Sequence[QueueEntry]) -> RedOutcome:
    """The red-batch rule (design plan D7): exactly one member is the
    culprit — eject it; more than one split into singletons. An empty
    sequence is the caller's misuse."""
    if not members:
        raise Usage("a red batch with no members")
    if len(members) == 1:
        return RedOutcome.EJECT
    return RedOutcome.SPLIT


def park_rule(attempts_before: int) -> ParkOutcome:
    """The parked-wait rule (design plan §5): the park that reaches
    ``QUEUE_PARK_ABORT_AT`` aborts the batch, every earlier one only
    counts. A negative count is the caller's misuse."""
    if attempts_before < 0:
        raise Usage("a park count cannot be negative")
    if attempts_before + 1 >= QUEUE_PARK_ABORT_AT:
        return ParkOutcome.ABORT
    return ParkOutcome.COUNT


class WaitReason(enum.StrEnum):
    """Why ``admit`` refused to land (design plan §5, D6 step 1)."""

    BATCH_NOT_GREEN = "batch_not_green"
    NOT_MY_TURN = "not_my_turn"
    MAIN_MOVED = "main_moved"
    MAIN_UNKNOWN = "main_unknown"


@dataclass(frozen=True)
class Wait:
    """A typed refusal to land; the caller retries on the next poll."""

    reason: WaitReason


@dataclass(frozen=True)
class MergeEvent:
    """One merge into ``main`` — the fact D1's rule reads."""

    pr: int
    merged_at: datetime


@dataclass(frozen=True)
class MainPosition:
    """Where ``main`` is now: its head SHA and its tree hash."""

    sha: str
    tree: str


@dataclass(frozen=True)
class QueueSnapshot:
    """The facts one queue decision needs (plan §7): the in-flight
    batch, the waiting entries in readiness order, the merges into
    ``main``, and main's position. Chunk 4 fills it from git and gh
    reads; a ``main`` of ``None`` means could-not-read (P3)."""

    batch: QueueBatch | None
    waiting: tuple[int, ...]
    merges: tuple[MergeEvent, ...]
    main: MainPosition | None


def nothing_merged_since(evidence_started_at: datetime, merges: Sequence[MergeEvent]) -> bool:
    """True only when every merge is strictly before the evidence
    run's start (plan D12): a merge in the same instant counts as
    movement."""
    return all(merge.merged_at < evidence_started_at for merge in merges)


def decide_entry(entry: QueueEntry, snapshot: QueueSnapshot) -> Decision:
    """The entry-level decision (design plan D1, D8): a lone waiting
    entry with no batch in flight and an unmoved ``main`` lands
    directly; a marked entry or company forms a batch; anything else
    waits."""
    if entry.state is not EntryState.WAITING or snapshot.batch is not None:
        return Decision.WAIT
    if entry.singleton:
        return Decision.FORM_BATCH
    alone = snapshot.waiting == (entry.pr,)
    if alone and nothing_merged_since(entry.evidence_started_at, snapshot.merges):
        return Decision.DIRECT
    return Decision.FORM_BATCH


def formation_plan(waiting: Sequence[QueueEntry], max_batch: int = MAX_BATCH) -> tuple[int, ...]:
    """The batch formation rule (design plan D8): FIFO over the waiting
    entries, capped; a singleton forms a batch alone and singletons
    behind a plain entry are skipped — they batch alone later. A
    non-positive cap is the caller's misuse."""
    if max_batch < 1:
        raise Usage("the batch cap must be positive")
    if not waiting:
        return ()
    if waiting[0].singleton:
        return (waiting[0].pr,)
    return tuple(entry.pr for entry in waiting if not entry.singleton)[:max_batch]


def main_is_where_batch_expects(
    batch: QueueBatch, position: int, main: MainPosition | None
) -> bool:
    """D6 step 1's position check (plan §7): position 1 compares the
    base SHA; a later position compares the TREE of the previous tip —
    GitHub's rebase-merge writes new SHAs, so a SHA comparison there
    would refuse every honest landing. ``batch.tips`` holds TREE ids
    (plan D17): the builder records ``HEAD^{tree}`` per position."""
    if main is None:
        return False
    if position == 1:
        return main.sha == batch.base_sha
    tip_index = position - 2
    if tip_index < 0 or tip_index >= len(batch.tips):
        return False
    return main.tree == batch.tips[tip_index]


def admit(entry: QueueEntry, batch: QueueBatch, snapshot: QueueSnapshot) -> Literal["LAND"] | Wait:
    """The landing gate (design plan D6 step 1): land only on a live
    sequence — ``green`` or the ``landing`` state ``advance_turn``
    keeps after each turn — the entry's turn, and main where the batch
    expects it; every refusal is a typed wait reason, checked in the
    design's order. ``building``/``testing`` have no evidence yet and
    the terminal states are over; both refuse."""
    if batch.state not in (BatchState.GREEN, BatchState.LANDING):
        return Wait(WaitReason.BATCH_NOT_GREEN)
    if batch.next_position != entry.position:
        return Wait(WaitReason.NOT_MY_TURN)
    if snapshot.main is None:
        return Wait(WaitReason.MAIN_UNKNOWN)
    if not main_is_where_batch_expects(batch, entry.position, snapshot.main):
        return Wait(WaitReason.MAIN_MOVED)
    return "LAND"
