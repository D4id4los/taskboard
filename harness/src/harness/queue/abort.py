"""``queue abort <batch>`` (stage-1 chunk-2 plan D13): a batch outside
the terminal states aborts through chunk 1's ``abort_batch`` — its
members return to waiting, marks kept — and then
:func:`~harness.queue.retire.retire_batch_pr` closes the batch PR and
deletes the local branch — commented on first with the members the
abort returned (chunk-3 plan D17). Refusals are typed and exit 3; a raw row
whose branch lacks the queue prefix is the caller's misuse (Usage,
exit 4, before any child)."""

from dataclasses import dataclass

from harness.config import QUEUE_BRANCH_PREFIX
from harness.errors import Usage
from harness.queue.errors import BatchNotInFlight, NoSuchBatch
from harness.queue.finalize import write_finalize_comment
from harness.queue.retire import retire_batch_pr
from harness.queue.rows import BATCH_TERMINAL, QueueBatch
from harness.queue.seams import QueueSeams, queue_note
from harness.queue.store import abort_batch, get_batch, members_of

#: The abort's ledger note and NOTE (D13) — the closing comment's, too.
_NOTE = "queue abort"
_OUTCOME = "aborted"


@dataclass(frozen=True)
class AbortDone:
    """The abort's typed receipt: the batch id, the batch PR it closed
    (``None`` when the batch had none), and the PRs returned to
    waiting."""

    batch_id: int
    closed_pr: int | None
    returned: tuple[int, ...]


def abort_queue_batch(seams: QueueSeams, batch_id: int) -> AbortDone:
    """Abort one in-flight batch: the ledger move first, the PR and the
    local branch retired after. Success is the typed receipt."""
    batch = _abortable_batch(seams, batch_id)
    # The member list is read before the abort: the returned members
    # leave the batch, and the closing comment names them.
    members = members_of(seams.ledger, batch_id)
    returned = abort_batch(seams.ledger, batch_id, note=_NOTE, clock=seams.clock)
    retire_batch_pr(
        seams,
        batch,
        body_path=write_finalize_comment(
            seams, batch, outcome=_OUTCOME, note=_NOTE, members=members
        ),
    )
    queue_note(
        seams,
        {
            "action": "abort",
            "batch_id": batch_id,
            "note": _NOTE,
            "returned": list(returned),
        },
    )
    return AbortDone(batch_id=batch_id, closed_pr=batch.pr, returned=returned)


def _abortable_batch(seams: QueueSeams, batch_id: int) -> QueueBatch:
    """The batch to abort, or the typed refusal: unknown, terminal, or
    a branch the queue may never delete."""
    batch = get_batch(seams.ledger, batch_id)
    if batch is None:
        raise NoSuchBatch(batch_id)
    if batch.state in BATCH_TERMINAL:
        raise BatchNotInFlight(batch_id, batch.state)
    if not batch.branch.startswith(QUEUE_BRANCH_PREFIX):
        raise Usage(f"refusing to abort a batch whose branch is {batch.branch}")
    return batch
