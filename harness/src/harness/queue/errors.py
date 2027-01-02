"""The queue store's typed errors (stage-1 chunk-1 plan D1, §2 fact 5):
the ledger's refusal idiom — a subclass of ``Refused`` or ``Tooling``,
never a string. Caller bugs raise ``harness.errors.Usage`` directly.
"""

from harness.errors import Refused, Tooling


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
