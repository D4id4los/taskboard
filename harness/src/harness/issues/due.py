"""Due looks: the shared predicate and the look verbs (design §8).

The predicate is the one both ``issue due`` and the ranking's ``due``
column compute with (D3.11); ``now`` reaches every function through its
parameter, never the wall clock. The conn-taking verbs live here too so
the enrichment merge has one home; ``rank.py`` imports only the pure
predicate.
"""

from collections.abc import Iterable
from datetime import datetime

#: The store's verbatim gh state spelling for an open issue; sync is
#: the only writer and rank/due compare against this constant (D3.2).
OPEN_STATE = "OPEN"


def is_due(state: str, labels: Iterable[str], next_look_at: str | None, *, now: datetime) -> bool:
    """Open, and either a scheduled look is at or before ``now``, or the
    issue is unsnoozed ``blocked-upstream`` (nothing waits for a first
    manual step — design §8). An unparsable ``next_look_at`` is local
    corruption read as absent: never due, never snoozed (the leniency
    is deliberate and documented at this type)."""
    if state != OPEN_STATE:
        return False
    if next_look_at is None:
        return "blocked-upstream" in frozenset(labels)
    look = parse_instant(next_look_at)
    return look is not None and look <= now


def parse_instant(value: str) -> datetime | None:
    """An ISO instant reader for store-written timestamps; ``None`` when
    unparsable (the caller decides loud vs lenient)."""
    try:
        return datetime.fromisoformat(value)
    except ValueError:
        return None
