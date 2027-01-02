"""The finalize and its retry (stage-1 chunk-3 plan §6, D9, D10, D17):
comment on and close the batch PR — never merged (P1) — delete the
local ``queue/<n>`` branch behind the prefix guard, and write the
ledger last, so a retry is a no-op by state.

The PR's lifecycle state is read fresh: OPEN gets the rendered closing
comment through ``--body-file`` (D17: the body never rides argv) and
the close; CLOSED/MERGED get nothing on GitHub. Any ``Transport`` on
the way marks the batch ``finalize_pending`` — ``green``/``landing``
move to ``landed`` (chunk 1's ``set_finalize_pending``); a terminal
batch keeps its state and takes the note (D9's widened readers), the
abort reason moving into the NOTE. The pending outcome is a NOTE, not
a park: the queue moves on and ``finalize_pending_batches`` is retried
by the next poll.
"""

from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

from harness.config import QUEUE_BRANCH_PREFIX
from harness.errors import Usage
from harness.gh.client import Transport
from harness.queue.retire import close_batch_pr, delete_local_branch
from harness.queue.rows import BATCH_TERMINAL, BatchState, QueueBatch, QueueEntry
from harness.queue.seams import QueueSeams, queue_note
from harness.queue.store import (
    BatchPatch,
    finalize_batch,
    get_batch,
    members_of,
    set_finalize_pending,
    transition_batch,
)

_TEMPLATE_DIR = Path(__file__).resolve().parent.parent / "templates" / "queue"

_LANDED_LINE = (
    "Landed every member through `harness pr merge`; this pull request is closed, never merged."
)


def _load(name: str) -> str:
    """The template file's text; a missing template fails loudly."""
    return (_TEMPLATE_DIR / name).read_text(encoding="utf-8")


def render_finalize_comment(
    *,
    batch_id: int,
    outcome: str,
    note: str | None,
    members: Sequence[QueueEntry],
) -> str:
    """The closing comment (plan §9): mechanical substitution over
    ``templates/queue/finalize.md`` — ``landed`` states the members and
    that this PR is closed, never merged; ``aborted``/``split`` state
    the stopping note and the re-batch."""
    if outcome == "landed":
        line = _LANDED_LINE
    else:
        line = (
            f"Stopped: `{note}`. The members beyond the stopped position "
            "returned to the queue and re-batch on the current `main`."
        )
    member_rows = "\n".join(
        f"| {member.position} | #{member.pr} | `{member.head_sha}` |" for member in members
    )
    return _load("finalize.md").format(
        batch_id=batch_id, outcome=outcome, line=line, member_rows=member_rows
    )


def write_finalize_comment(
    seams: QueueSeams,
    batch: QueueBatch,
    *,
    outcome: str,
    note: str | None,
    members: Sequence[QueueEntry] | None = None,
) -> Path:
    """The comment's file under ``<home>/runs/queue-<id>/`` (D17): the
    members in position order. A stopped batch names the members its
    abort returned to waiting — they have left the batch by the time the
    comment renders, so the caller passes the list it read BEFORE the
    abort; ``None`` reads the ledger now (a landed sequence still holds
    every member)."""
    if members is None:
        members = members_of(seams.ledger, batch.batch_id)
    path = seams.home / "runs" / f"queue-{batch.batch_id}" / "finalize-comment.md"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        render_finalize_comment(
            batch_id=batch.batch_id,
            outcome=outcome,
            note=note,
            members=members,
        ),
        encoding="utf-8",
    )
    return path


@dataclass(frozen=True)
class Done:
    """The batch PR was closed (or was already closed), the local branch
    is gone, and the ledger row says done."""


@dataclass(frozen=True)
class FinalizePending:
    """The PR's close could not complete (``Transport``): the batch
    carries the ``finalize_pending`` note; the next poll retries."""


FinalizeOutcome = Done | FinalizePending


def _outcome_word(batch: QueueBatch) -> str:
    """The comment's outcome word: a sequence being completed reads
    ``landed``; a terminal batch names its own end."""
    if batch.state in (BatchState.GREEN, BatchState.LANDING):
        return "landed"
    return batch.state.value


def _mark_pending(seams: QueueSeams, batch: QueueBatch) -> FinalizePending:
    """D10's pending path: ``green``/``landing`` move to ``landed``
    through chunk 1's ``set_finalize_pending``; a terminal batch keeps
    its state and takes the note — D9, the abort reason moving into the
    NOTE (``lost_note``) where the events keep it."""
    fresh = get_batch(seams.ledger, batch.batch_id)
    moved = set_finalize_pending(seams.ledger, batch.batch_id, clock=seams.clock)
    lost_note: str | None = None
    if not moved and fresh is not None and fresh.state in BATCH_TERMINAL:
        changed = transition_batch(
            seams.ledger,
            batch.batch_id,
            sources=frozenset({fresh.state}),
            target=fresh.state,
            clock=seams.clock,
            patch=BatchPatch(note="finalize_pending"),
        )
        if changed:
            lost_note = fresh.note
    queue_note(
        seams,
        {
            "action": "finalize_pending",
            "batch_id": batch.batch_id,
            "pr": batch.pr,
            "lost_note": lost_note,
        },
    )
    return FinalizePending()


def finalize(
    seams: QueueSeams, batch: QueueBatch, *, members: Sequence[QueueEntry] | None = None
) -> FinalizeOutcome:
    """D10's order, idempotent by state: the prefix guard before any
    child, the PR closed through :func:`close_batch_pr` (read fresh —
    comment then close when OPEN; the comment renders first, a harmless
    local file for a PR already closed), the local branch deleted, the
    ledger write last. ``members`` is the stopped batch's pre-abort
    member list (see :func:`write_finalize_comment`)."""
    if not batch.branch.startswith(QUEUE_BRANCH_PREFIX):
        raise Usage(f"refusing to finalize a batch whose branch is {batch.branch}")
    if batch.pr is not None:
        try:
            close_batch_pr(
                seams,
                batch,
                body_path=write_finalize_comment(
                    seams,
                    batch,
                    outcome=_outcome_word(batch),
                    note=batch.note,
                    members=members,
                ),
            )
        except Transport:
            return _mark_pending(seams, batch)
    delete_local_branch(seams, batch)
    finalize_batch(seams.ledger, batch.batch_id, clock=seams.clock)
    queue_note(seams, {"action": "finalize", "batch_id": batch.batch_id, "pr": batch.pr})
    return Done()
