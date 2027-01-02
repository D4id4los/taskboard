"""The queue's pure decisions (stage-1 chunk-1 plan §7): every function
here is pure over the values a caller supplies — no runner, no clock,
no ledger handle, no subprocess. Effects live in
:mod:`harness.queue.store`; chunks 2-4 decide when they run.
"""

import enum

from harness.queue.rows import EntryState, QueueEntry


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
