"""Retire a dead batch's PR (stage-1 chunk-2 plan D1/D13, §7): close it
through the one new ``gh pr close`` carrier when it exists and is open
(its lifecycle state read first through ``pull_get``), then delete the
local batch branch. The split path, ``queue abort`` and (chunk 3) the
finalize call this same function.

A close that fails — a broken read or a refused close — is a NOTE
(``retire_refused``), never a failure of the caller's transition: the
members are already waiting and the PR is the operator's to close
(``queue status`` shows the batch terminal). The branch delete is
guarded: only a name with the queue prefix is ever deleted (Usage
otherwise), and an already-gone branch is the tolerated shape (§13).
"""

from harness.config import QUEUE_BRANCH_PREFIX
from harness.errors import HarnessError, Usage
from harness.gh.pulls import pr_close_argv, pull_get
from harness.queue.git import delete_branch
from harness.queue.rows import QueueBatch
from harness.queue.seams import QueueSeams, queue_note


def retire_batch_pr(seams: QueueSeams, batch: QueueBatch) -> None:
    """Close the batch PR (open ones only) and delete the local branch;
    every failure of the close phase is a NOTE, the branch delete
    always runs."""
    if batch.pr is not None:
        try:
            if pull_get(seams.client, batch.pr).state == "OPEN":
                seams.client.call_ok(pr_close_argv(batch.pr), write=True)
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
