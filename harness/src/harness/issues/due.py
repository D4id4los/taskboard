"""Due looks: the shared predicate and the look verbs (design §8).

The predicate is the one both ``issue due`` and the ranking's ``due``
column compute with (D3.11); ``now`` reaches every function through its
parameter, never the wall clock. The conn-taking verbs live here so the
enrichment merge has one home; ``rank.py`` imports only the pure
predicate side.
"""

import re
from collections.abc import Iterable
from dataclasses import dataclass
from datetime import UTC, datetime, timedelta

from harness.clock import Clock
from harness.config import DEFAULT_LOOK_CADENCE_DAYS
from harness.errors import Usage
from harness.issues import store
from harness.issues.store import OPEN_STATE as OPEN_STATE  # explicit re-export for rank.py
from harness.issues.store import Enrichment, NotCached

#: The typed reason an open row is due (D3.11's listing rows).
REASON_OVERDUE = "overdue"
REASON_UNSNOOZED_BLOCKED_UPSTREAM = "unsnoozed_blocked_upstream"

_RELATIVE_UNTIL = re.compile(r"^\+(\d+)d$")


def due_reason(
    state: str, labels: Iterable[str], next_look_at: str | None, *, now: datetime
) -> str | None:
    """Why an open row is due: a scheduled look at or before ``now``
    (overdue), or unsnoozed ``blocked-upstream`` (nothing waits for a
    first manual step — design §8). ``None`` = not due. An unparsable
    ``next_look_at`` is local corruption read as absent: never due,
    never snoozed (the leniency is deliberate, documented here)."""
    if state != OPEN_STATE:
        return None
    if next_look_at is None:
        if "blocked-upstream" in frozenset(labels):
            return REASON_UNSNOOZED_BLOCKED_UPSTREAM
        return None
    look_at = parse_instant(next_look_at)
    if look_at is not None and look_at <= now:
        return REASON_OVERDUE
    return None


def is_due(state: str, labels: Iterable[str], next_look_at: str | None, *, now: datetime) -> bool:
    return due_reason(state, labels, next_look_at, now=now) is not None


def parse_instant(value: str) -> datetime | None:
    """An ISO instant reader for store-written timestamps; ``None`` when
    unparsable (the caller decides loud vs lenient). A stamp without a
    UTC offset reads as unparsable too — gh delivers Zulu and every
    in-package writer stamps aware, so an offset-less value is local
    corruption, and returning it would raise on the naive/aware
    comparison downstream."""
    try:
        instant = datetime.fromisoformat(value)
    except ValueError:
        return None
    return instant if instant.tzinfo is not None else None


def parse_until(text: str, *, now: datetime) -> datetime:
    """The ``--until`` grammar (D3.10): an ISO date/datetime — a naive
    one reads as UTC — or the relative ``+Nd`` form; ``Usage`` (exit 4)
    otherwise."""
    match = _RELATIVE_UNTIL.match(text)
    if match is not None:
        return now + timedelta(days=int(match.group(1)))
    try:
        instant = datetime.fromisoformat(text)
    except ValueError as error:
        raise Usage from error
    if instant.tzinfo is None:
        return instant.replace(tzinfo=UTC)
    return instant


@dataclass(frozen=True)
class DueEntry:
    """One row of the ``issue due`` listing."""

    number: int
    title: str
    reason: str
    next_look_at: str | None
    fetched_at: str


def due_rows(conn: store.Connection, *, now: datetime) -> tuple[DueEntry, ...]:
    """Every open issue whose look is due, in number order, each with
    its typed reason."""
    entries: list[DueEntry] = []
    for stored, next_look_at in store.open_issues_with_look(conn):
        reason = due_reason(stored.state, stored.labels, next_look_at, now=now)
        if reason is None:
            continue
        entries.append(
            DueEntry(
                number=stored.number,
                title=stored.title,
                reason=reason,
                next_look_at=next_look_at,
                fetched_at=stored.fetched_at,
            )
        )
    return tuple(entries)


def snooze(
    conn: store.Connection, number: int, *, until: str, reason: str | None, clock: Clock
) -> Enrichment:
    """Set the issue's next look (private enrichment; the issue table is
    never touched — P6). The target row must be cached (``NotCached``)."""
    _require_cached(conn, number)
    now = clock.now()
    existing = store.get_enrichment(conn, number)
    enrichment = Enrichment(
        number=number,
        next_look_at=parse_until(until, now=now).isoformat(),
        upstream_last_checked_at=None if existing is None else existing.upstream_last_checked_at,
        upstream_note=_merge_note(existing, reason),
        triage_state=None if existing is None else existing.triage_state,
        updated_at=now.isoformat(),
    )
    store.put_enrichment(conn, enrichment)
    return enrichment


def look(
    conn: store.Connection, number: int, *, found: str | None, until: str | None, clock: Clock
) -> Enrichment:
    """Stamp an upstream check: ``upstream_last_checked_at = now`` and,
    without ``--until``, ``next_look_at = now + 30 d`` (the configured
    cadence). The target row must be cached (``NotCached``)."""
    _require_cached(conn, number)
    now = clock.now()
    existing = store.get_enrichment(conn, number)
    if until is not None:
        next_look_at: str | None = parse_until(until, now=now).isoformat()
    else:
        next_look_at = (now + timedelta(days=DEFAULT_LOOK_CADENCE_DAYS)).isoformat()
    enrichment = Enrichment(
        number=number,
        next_look_at=next_look_at,
        upstream_last_checked_at=now.isoformat(),
        upstream_note=_merge_note(existing, found),
        triage_state=None if existing is None else existing.triage_state,
        updated_at=now.isoformat(),
    )
    store.put_enrichment(conn, enrichment)
    return enrichment


def _require_cached(conn: store.Connection, number: int) -> None:
    if store.get_issue(conn, number) is None:
        raise NotCached(f"issue {number} is not cached; run issue sync first")


def _merge_note(existing: Enrichment | None, note: str | None) -> str | None:
    """An absent note keeps the stored one (the merge is read, then
    written — never a GitHub-owned field)."""
    if note is not None:
        return note
    if existing is not None:
        return existing.upstream_note
    return None
