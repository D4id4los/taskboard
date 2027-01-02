"""Retire a dead batch's PR (stage-1 chunk-2 plan D1/D13, §7): close it
through the one new ``gh pr close`` carrier when it exists and is open
(its lifecycle state read first through ``pull_get``), then delete the
local batch branch. The split path and ``queue abort`` call
:func:`retire_batch_pr`; the landing stops and the finalize call
:func:`close_batch_pr` with their own failure policy (chunk-3 plan D9).

Chunk 3's D17 widening: a caller may pass ``body_path`` — the rendered
closing comment's file — and an OPEN batch PR is commented on through
``pr_comment_argv`` before the close (the body rides ``--body-file``,
never argv). Callers without a comment keep the chunk-2 shape.

A close that fails — a broken read or a refused close — is a NOTE
(``retire_refused``), never a failure of the caller's transition: the
members are already waiting and the PR is the operator's to close
(``queue status`` shows the batch terminal). The branch delete is
guarded: only a name with the queue prefix is ever deleted (Usage
otherwise), and an already-gone branch is the tolerated shape (§13).
"""

from pathlib import Path

from harness.config import QUEUE_BRANCH_PREFIX
from harness.errors import HarnessError, Usage
from harness.gh.pulls import pr_close_argv, pr_comment_argv, pull_get
from harness.queue.git import delete_branch
from harness.queue.rows import QueueBatch
from harness.queue.seams import QueueSeams, queue_note


def close_batch_pr(seams: QueueSeams, batch: QueueBatch, *, body_path: Path | None = None) -> None:
    """Comment on (when ``body_path`` names the rendered closing
    comment's file) and close the batch PR — an OPEN one only, its
    lifecycle state read fresh first; a CLOSED or MERGED PR gets nothing
    on GitHub, a batch without a PR nothing at all. The one place the
    package issues the batch PR's comment and close: the client's
    failures (``Transport``) propagate, and the caller owns the policy."""
    if batch.pr is None:
        return
    if pull_get(seams.client, batch.pr).state != "OPEN":
        return
    if body_path is not None:
        seams.client.call_ok(pr_comment_argv(batch.pr, body_path), write=True)
    seams.client.call_ok(pr_close_argv(batch.pr), write=True)


def retire_batch_pr(seams: QueueSeams, batch: QueueBatch, *, body_path: Path | None = None) -> None:
    """Close the batch PR (open ones only, commented on when
    ``body_path`` is given) and delete the local branch; every failure
    of the close phase is a NOTE, the branch delete always runs."""
    try:
        close_batch_pr(seams, batch, body_path=body_path)
    except HarnessError:
        queue_note(
            seams,
            {
                "action": "retire_refused",
                "batch_id": batch.batch_id,
                "pr": batch.pr,
            },
        )
    delete_local_branch(seams, batch)


def delete_local_branch(seams: QueueSeams, batch: QueueBatch) -> None:
    """The guarded local-branch delete (D13): a ``Usage`` refusal
    before any child when the name lacks the queue prefix."""
    if not batch.branch.startswith(QUEUE_BRANCH_PREFIX):
        raise Usage(f"refusing to delete a non-queue branch: {batch.branch}")
    delete_branch(seams.runner, seams.store, seams.clock, seams.main_checkout, batch.branch)
