"""The queue's typed outcomes for the due steps (stage-1 chunk-2 plan
§5, §7, §8): one vocabulary shared by the build, the evidence wait and
``advance`` — discriminated by class or enum member, never by a bare
string. The shared module keeps ``build.py`` and ``advance.py``
cycle-free: both consume, neither owns the other's outcome."""

import enum
from dataclasses import dataclass

from harness.pr.watch import Green

__all__ = [
    "AbortReason",
    "Aborted",
    "AdvanceOutcome",
    "Built",
    "EvidenceOutcome",
    "Green",
    "NoBatch",
    "NotDue",
    "NotMine",
    "Parked",
    "Split",
]


class AbortReason(enum.StrEnum):
    """Why a batch aborted — the ledger ``note`` carries the value."""

    #: Every member dropped or was ejected before a branch existed.
    NO_MEMBERS = "no_members"
    #: The third park of a run that never produced a verdict (§5).
    PARKED_THREE_TIMES = "parked_three_times"
    #: Someone closed the batch PR.
    BATCH_PR_CLOSED = "batch_pr_closed"


@dataclass(frozen=True)
class Built:
    """The batch built and opened (§5): the batch PR's number, the lane
    tip at push time, the per-position TREE tips (D17), the base it was
    built on."""

    pr: int
    head: str
    tips: tuple[str, ...]
    base: str


# ``Green`` is re-exported from ``pr.watch`` — the evidence outcome IS
# the wait's verdict class (plan §7's ``Green`` row); a same-named
# queue-local class would be a silent-isinstance footgun.


@dataclass(frozen=True)
class Split:
    """The batch went red or dirty: its members dispersed — a split
    into singletons, or a red batch of one ejected (§7)."""


@dataclass(frozen=True)
class Parked:
    """A park was counted on the batch in ``testing`` (§7)."""


@dataclass(frozen=True)
class Aborted:
    """The batch aborted; ``reason`` is the typed :class:`AbortReason`."""

    reason: AbortReason


@dataclass(frozen=True)
class NotMine:
    """A lost claim or a lost conditional write — nothing was touched
    (plan D11/D15); the next actor's poll performs the step."""


@dataclass(frozen=True)
class NotDue:
    """The batch sits outside ``building``/``testing`` (§8)."""


@dataclass(frozen=True)
class NoBatch:
    """No batch row carries the id (§8)."""


BuildOutcome = Built | Aborted | NotMine
EvidenceOutcome = Green | Split | Parked | Aborted | NotMine
AdvanceOutcome = Built | Green | Split | Parked | Aborted | NotMine | NotDue | NoBatch
