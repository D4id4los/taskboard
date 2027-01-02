"""Forming the next batch from the waiting entries (design D8, D10;
stage-1 chunk-4 plan D6, D15): the one effect two callers share — a
walk whose entry decided ``FORM_BATCH``, and ``queue run`` driving
walk-less entries — so the formation rule, the base read and the one
transaction exist once. Two actors racing here are safe by the ledger:
the loser's ``form_batch`` raises and it re-reads on its next poll.
"""

from harness.queue.decisions import formation_plan
from harness.queue.errors import BatchInFlight, MemberNotWaiting
from harness.queue.rows import QueueBatch
from harness.queue.seams import QueueSeams, queue_note
from harness.queue.store import form_batch, waiting_entries
from harness.queue.trees import read_main_position


def form_next_batch(seams: QueueSeams) -> QueueBatch | None:
    """``formation_plan`` over every waiting entry — walked or
    walk-less, in readiness order — on ``main``'s current base, in one
    transaction (P4). ``None`` when the rule chooses nobody, another
    actor formed the batch first (``BatchInFlight``), or a chosen member
    stopped waiting (``MemberNotWaiting``): nothing of this formation
    stayed in the ledger and the caller re-reads."""
    waiting = waiting_entries(seams.ledger)
    by_pr = {entry.pr: entry for entry in waiting}
    chosen = [by_pr[pr] for pr in formation_plan(waiting)]
    if not chosen:
        return None
    main = read_main_position(seams.runner, seams.store, seams.clock, seams.main_checkout)
    try:
        batch = form_batch(
            seams.ledger,
            members=chosen,
            base_sha=main.sha,
            clock=seams.clock,
        )
    except (BatchInFlight, MemberNotWaiting):
        return None
    queue_note(
        seams,
        {
            "action": "build",
            "batch_id": batch.batch_id,
            "members": [member.pr for member in chosen],
        },
    )
    return batch
