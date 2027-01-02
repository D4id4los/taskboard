"""The queue store's typed errors (stage-1 chunk-1 plan D1, §2 fact 5):
the ledger's refusal idiom — a subclass of ``Refused`` or ``Tooling``,
never a string. Caller bugs raise ``harness.errors.Usage`` directly.
"""

from typing import TYPE_CHECKING

from harness.errors import ExitCode, Refused, Tooling
from harness.gh.client import Transport

if TYPE_CHECKING:
    # A type-only import: rows.py imports this module's drift error, so
    # a runtime import would close a cycle.
    from harness.queue.rows import BatchState


class QueueRowDrift(Tooling):
    """A queue row carried a cell outside its type — an unknown enum
    cell, a naive timestamp, a malformed tips list. Schema drift is
    loud, never guessed (the ledger's ``_int_cell`` law, plan D3/D4)."""


class MemberNotWaiting(Refused):
    """A batch formation's member stopped waiting before the forming
    transaction reached it; the transaction rolled back (plan §6).
    ``pr`` names the member."""

    def __init__(self, pr: int) -> None:
        super().__init__("MemberNotWaiting")
        self.pr = pr

    def detail(self) -> dict[str, object]:
        return {"pr": self.pr}


class TwoBatchesInFlight(Tooling):
    """Two batch rows outside the terminal states exist — the ledger's
    one-in-flight invariant is broken (plan §6, ``batch_in_flight``)."""

    def __init__(self) -> None:
        super().__init__("two queue batches are in flight")


class BatchInFlight(Refused):
    """A batch formation found another batch in flight under the
    forming transaction's lock (design D8: one batch is in flight at a
    time); nothing of this formation stayed in the ledger and the
    caller re-reads. ``batch_id`` names the batch that holds the
    runway."""

    def __init__(self, batch_id: int) -> None:
        super().__init__("BatchInFlight")
        self.batch_id = batch_id

    def detail(self) -> dict[str, object]:
        return {"batch_id": self.batch_id}


class NoSuchBatch(Refused):
    """``queue abort`` named a batch the ledger does not know (plan
    D13). ``batch_id`` names the miss."""

    def __init__(self, batch_id: int) -> None:
        super().__init__("NoSuchBatch")
        self.batch_id = batch_id

    def detail(self) -> dict[str, object]:
        return {"batch_id": self.batch_id}


class BatchNotInFlight(Refused):
    """The named batch is already terminal — nothing to abort (plan
    D13). ``state`` names the terminal state it sits in."""

    def __init__(self, batch_id: int, state: "BatchState") -> None:
        super().__init__("BatchNotInFlight")
        self.batch_id = batch_id
        self.state = state

    def detail(self) -> dict[str, object]:
        return {"batch_id": self.batch_id, "state": self.state.value}


class TreeUnreadable(Transport):
    """A queue tree read could not check (stage-1 chunk-3 plan D4): the
    fetch or a ``rev-parse`` failed, or printed nothing. The parkable
    class — exit 2, the row unchanged, resumable. Never "equal", never a
    refusal (P3: could-not-check is never green)."""

    exit_code = ExitCode.PENDING


class NoEvidenceRun(Refused):
    """No completed successful CI run exists for the PR's exact head SHA
    (stage-1 chunk-4 plan D2, §7, design §7 row 1): nothing can vouch
    for the tree that would land."""

    def __init__(self, pr: int, head: str) -> None:
        super().__init__(f"no completed green CI run for PR #{pr} at {head}")
        self.pr = pr
        self.head = head

    def detail(self) -> dict[str, object]:
        return {"pr": self.pr, "head": self.head}


class QueueBranchRefused(Refused):
    """The PR's head branch carries the ``queue/`` prefix (stage-1
    chunk-4 plan D14, §7, design §10): a batch branch can never be
    enqueued."""

    def __init__(self, branch: str) -> None:
        super().__init__(f"branch {branch!r} carries the queue/ prefix")
        self.branch = branch

    def detail(self) -> dict[str, object]:
        return {"branch": self.branch}


class NonLinearBranch(Refused):
    """The PR's head carries merge commits in ``origin/main..<head>``
    (stage-1 chunk-4 plan D14, §7, design D4): non-linear branches are
    refused at enqueue before anything is written."""

    def __init__(self, pr: int) -> None:
        super().__init__(f"PR #{pr} carries merge commits in origin/main..head")
        self.pr = pr

    def detail(self) -> dict[str, object]:
        return {"pr": self.pr}
