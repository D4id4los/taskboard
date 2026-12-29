"""The ranking: a pure total order over the cached rows (design §8).

This module imports no IO module, no ``gh/`` module and no ``sqlite3``
(D3.8): its input is the frozen :class:`RankRow` the store layer fills
plus the injected ``now`` and the configured milestone order; its
output is frozen entries in final order. The tier cascade is a first
match in ``TIER_ORDER`` order over open rows, so every open row lands
in exactly one tier and the order is total (D3.7).

The label tables below mirror ``gh.labels``' — duplicated because
importing the gh module would break the purity law the property tests
rely on; ``tests/test_issues_rank.py`` pins the equality as a drift
gate.
"""

from collections.abc import Sequence
from dataclasses import dataclass
from datetime import UTC, datetime

from harness.issues.due import OPEN_STATE, is_due, parse_instant

TIER_ACTIONABLE = "actionable"
TIER_NEEDS_RULING = "needs_ruling"
TIER_BLOCKED_UPSTREAM = "blocked_upstream"
TIER_WATCH = "watch"
TIER_NEEDS_TRIAGE = "needs_triage"
TIER_SNOOZED = "snoozed"

#: The tiers in precedence order; the cascade is a first match.
TIER_ORDER: tuple[str, ...] = (
    TIER_ACTIONABLE,
    TIER_NEEDS_RULING,
    TIER_BLOCKED_UPSTREAM,
    TIER_WATCH,
    TIER_NEEDS_TRIAGE,
    TIER_SNOOZED,
)

#: The five required kinds and their labels — the mirror of
#: ``gh.labels.LABEL_KINDS`` (see the module docstring).
REQUIRED_KINDS: tuple[tuple[str, frozenset[str]], ...] = (
    ("queue", frozenset({"backlog"})),
    (
        "category",
        frozenset(
            {
                "architecture",
                "refactoring",
                "testing",
                "performance",
                "ui",
                "dx",
                "ci",
                "security",
                "documentation",
                "bug",
                "enhancement",
                "accessibility",
                "storage",
                "sync",
                "reliability",
                "observability",
                "scaling",
                "design",
                "chore",
            }
        ),
    ),
    ("priority", frozenset({"p1", "p2", "p3"})),
    ("effort", frozenset({"effort:low", "effort:medium", "effort:high"})),
    ("scope", frozenset({"scope:existing", "scope:new"})),
)

#: The mirror of ``gh.labels.FLAKY_EXCEPTION_SET``: a flaky issue's
#: complete label set, which carries ``watchlist`` without being a
#: watch item (D3.7 — it lands in needs_triage).
FLAKY_EXCEPTION_SET: frozenset[str] = frozenset({"flaky-test", "watchlist", "testing"})

#: The labels that disqualify a row from actionable regardless of its
#: required-kind completeness.
_DECORATIONS = frozenset(
    {"needs-design", "under-watch", "watchlist", "flaky-test", "blocked-upstream"}
)

_PRIORITY_RANKS: dict[str, int] = {"p1": 0, "p2": 1, "p3": 2}
_EFFORT_RANKS: dict[str, int] = {"effort:low": 0, "effort:medium": 1, "effort:high": 2}

_MIN_INSTANT = datetime.min.replace(tzinfo=UTC)


@dataclass(frozen=True)
class RankRow:
    """One cached row as the rank input (the store layer fills it)."""

    number: int
    title: str
    state: str
    labels: tuple[str, ...]
    milestone: str | None
    created_at: str
    next_look_at: str | None
    fetched_at: str


@dataclass(frozen=True)
class RankEntry:
    """One ranked row in final order."""

    number: int
    title: str
    tier: str
    milestone: str | None
    priority: str | None
    effort: str | None
    created_at: str
    due: bool
    fetched_at: str


def rank(
    rows: Sequence[RankRow], *, now: datetime, milestone_order: Sequence[str]
) -> tuple[RankEntry, ...]:
    """Tier every open row, then order by the within-tier key — a total
    order independent of input order."""
    entries = [_entry_of(row, now=now) for row in rows if row.state == OPEN_STATE]
    entries.sort(key=lambda entry: sort_key(entry, milestone_order=milestone_order))
    return tuple(entries)


def sort_key(entry: RankEntry, *, milestone_order: Sequence[str]) -> tuple[object, ...]:
    """The documented order: the tier (design §8's tier list, in
    precedence order), then the within-tier key — milestone (configured
    order, then unknown alphabetical, then none), priority, effort,
    created (oldest first), number. The order is a parameter — reading
    it from the config would import the runner seam and break this
    module's purity (D3.8)."""
    return (
        TIER_ORDER.index(entry.tier),
        _milestone_key(entry.milestone, milestone_order),
        _PRIORITY_RANKS.get(entry.priority or "", 3),
        _EFFORT_RANKS.get(entry.effort or "", 3),
        _instant_of(entry.created_at),
        entry.number,
    )


def _entry_of(row: RankRow, *, now: datetime) -> RankEntry:
    labels = frozenset(row.labels)
    return RankEntry(
        number=row.number,
        title=row.title,
        tier=_tier_of(row, labels, now=now),
        milestone=row.milestone,
        priority=_of_kind(labels, _PRIORITY_RANKS),
        effort=_of_kind(labels, _EFFORT_RANKS),
        created_at=row.created_at,
        due=is_due(row.state, row.labels, row.next_look_at, now=now),
        fetched_at=row.fetched_at,
    )


def _tier_of(row: RankRow, labels: frozenset[str], *, now: datetime) -> str:
    look = parse_instant(row.next_look_at) if row.next_look_at is not None else None
    snoozed = look is not None and look > now
    complete = _is_complete(labels)
    if "backlog" in labels and complete and not (labels & _DECORATIONS) and not snoozed:
        return TIER_ACTIONABLE
    if "needs-design" in labels:
        return TIER_NEEDS_RULING
    if "blocked-upstream" in labels:
        return TIER_BLOCKED_UPSTREAM
    if labels & {"under-watch", "watchlist"} and labels != FLAKY_EXCEPTION_SET:
        return TIER_WATCH
    if not complete:
        return TIER_NEEDS_TRIAGE
    if snoozed:
        return TIER_SNOOZED
    # Fall-through (D3.7): a complete, undecorated, unsnoozed row —
    # the cascade's base case — is actionable.
    return TIER_ACTIONABLE


def _is_complete(labels: frozenset[str]) -> bool:
    """Exactly one label of each required kind (D3.7); the flaky
    exception set carries none of them, so it is incomplete here."""
    return all(len(labels & kind_labels) == 1 for _kind, kind_labels in REQUIRED_KINDS)


def _of_kind(labels: frozenset[str], ranks: dict[str, int]) -> str | None:
    for label in ranks:
        if label in labels:
            return label
    return None


def _milestone_key(milestone: str | None, order: Sequence[str]) -> tuple[int, object]:
    if milestone is None:
        return (2, 0)  # no milestone ranks last (design §8)
    if milestone in order:
        return (0, order.index(milestone))
    return (1, milestone)  # unknown milestones: alphabetical


def _instant_of(value: str) -> datetime:
    """Chronology parses; an unparsable stored timestamp is local
    corruption read as oldest (the leniency is documented here)."""
    instant = parse_instant(value)
    return instant if instant is not None else _MIN_INSTANT
