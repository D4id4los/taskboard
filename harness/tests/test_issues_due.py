"""Due looks: the predicate's boundaries, snooze, look, due rows
(stage-1 plan B6). The clock is frozen; the store is a tmp_path file;
assertions are typed enrichment fields and reason constants."""

import sqlite3
from datetime import UTC, datetime, timedelta

import pytest

from harness.clock import FrozenClock
from harness.errors import Usage
from harness.gh.issues import Issue
from harness.issues.due import (
    REASON_OVERDUE,
    REASON_UNSNOOZED_BLOCKED_UPSTREAM,
    due_reason,
    due_rows,
    is_due,
    look,
    parse_instant,
    snooze,
)
from harness.issues.store import NotCached, upsert_issues

NOW = datetime(2026, 6, 1, 12, 0, 0, tzinfo=UTC)
_FROZEN = FrozenClock(NOW)
_INSTANT = NOW.isoformat()

_BACKLOG = ("backlog", "bug", "p2", "effort:low", "scope:existing")


def _seed(
    conn: sqlite3.Connection,
    number: int,
    *,
    labels: tuple[str, ...] = _BACKLOG,
    state: str = "OPEN",
) -> None:
    upsert_issues(
        conn,
        (
            Issue(
                number=number,
                title=f"issue {number}",
                state=state,
                created_at="2026-01-01T00:00:00Z",
                updated_at="2026-01-02T00:00:00Z",
                labels=labels,
            ),
        ),
        fetched_at=_INSTANT,
    )


# --- the predicate ---


def test_due_predicate_overdue_boundary() -> None:
    # `next_look_at == now` is due (the design's `<=`).
    assert is_due("OPEN", (), NOW.isoformat(), now=NOW) is True
    assert is_due("OPEN", (), (NOW - timedelta(seconds=1)).isoformat(), now=NOW) is True
    assert is_due("OPEN", (), (NOW + timedelta(seconds=1)).isoformat(), now=NOW) is False


def test_due_excludes_future_and_unsnoozed_plain_rows() -> None:
    assert is_due("OPEN", (), (NOW + timedelta(days=1)).isoformat(), now=NOW) is False
    assert is_due("OPEN", (), None, now=NOW) is False
    assert is_due("OPEN", (), "not an instant", now=NOW) is False
    assert is_due("CLOSED", (), NOW.isoformat(), now=NOW) is False


def test_naive_stamp_reads_as_absent_not_a_crash() -> None:
    # The leniency contract (parse_instant/due_reason's docstrings): local
    # corruption reads as absent. A parsable-but-naive stamp (no UTC
    # offset) is corruption too — gh delivers Zulu and every in-package
    # writer stamps aware — and must not raise on the naive/aware
    # comparison downstream.
    assert parse_instant("2026-06-01T12:00:00") is None
    assert due_reason("OPEN", (), "2026-06-01T12:00:00", now=NOW) is None
    assert is_due("OPEN", (), "2026-06-01T12:00:00", now=NOW) is False


def test_due_includes_unsnoozed_blocked_upstream() -> None:
    assert is_due("OPEN", ("blocked-upstream",), None, now=NOW) is True
    assert due_reason("OPEN", ("blocked-upstream",), None, now=NOW) == (
        REASON_UNSNOOZED_BLOCKED_UPSTREAM
    )
    assert due_reason("OPEN", (), NOW.isoformat(), now=NOW) == REASON_OVERDUE
    assert due_reason("OPEN", (), None, now=NOW) is None


# --- snooze ---


def test_snooze_sets_next_look_at_absolute_and_relative(tmp_store: sqlite3.Connection) -> None:
    _seed(tmp_store, 7)
    enriched = snooze(tmp_store, 7, until="2026-07-01T00:00:00Z", reason=None, clock=_FROZEN)
    assert enriched.next_look_at == datetime(2026, 7, 1, tzinfo=UTC).isoformat()
    enriched_relative = snooze(tmp_store, 7, until="+30d", reason=None, clock=_FROZEN)
    assert enriched_relative.next_look_at == (NOW + timedelta(days=30)).isoformat()
    with pytest.raises(Usage):
        snooze(tmp_store, 7, until="tomorrow", reason=None, clock=_FROZEN)


def test_snooze_stores_reason_as_upstream_note(tmp_store: sqlite3.Connection) -> None:
    _seed(tmp_store, 7)
    enriched = snooze(tmp_store, 7, until="+1d", reason="wait for the upstream fix", clock=_FROZEN)
    assert enriched.upstream_note == "wait for the upstream fix"
    assert enriched.upstream_last_checked_at is None  # snooze is not a look
    again = snooze(tmp_store, 7, until="+2d", reason=None, clock=_FROZEN)
    assert again.upstream_note == "wait for the upstream fix"  # absent reason keeps the note


# --- look ---


def test_look_stamps_checked_at_and_default_cadence(tmp_store: sqlite3.Connection) -> None:
    _seed(tmp_store, 7)
    enriched = look(tmp_store, 7, found=None, until=None, clock=_FROZEN)
    assert enriched.upstream_last_checked_at == _INSTANT
    assert enriched.next_look_at == (NOW + timedelta(days=30)).isoformat()


def test_look_until_overrides_cadence(tmp_store: sqlite3.Connection) -> None:
    _seed(tmp_store, 7)
    enriched = look(tmp_store, 7, found=None, until="+7d", clock=_FROZEN)
    assert enriched.next_look_at == (NOW + timedelta(days=7)).isoformat()


def test_look_found_stores_note(tmp_store: sqlite3.Connection) -> None:
    _seed(tmp_store, 7)
    enriched = look(tmp_store, 7, found="upstream says the fix landed", until=None, clock=_FROZEN)
    assert enriched.upstream_note == "upstream says the fix landed"
    again = look(tmp_store, 7, found=None, until=None, clock=_FROZEN)
    assert again.upstream_note == "upstream says the fix landed"  # absent note keeps it


def test_snooze_and_look_require_a_cached_row(tmp_store: sqlite3.Connection) -> None:
    with pytest.raises(NotCached):
        snooze(tmp_store, 404, until="+1d", reason=None, clock=_FROZEN)
    with pytest.raises(NotCached):
        look(tmp_store, 404, found=None, until=None, clock=_FROZEN)


# --- the listing ---


def test_due_rows_lists_overdue_and_unsnoozed_with_reasons(tmp_store: sqlite3.Connection) -> None:
    _seed(tmp_store, 1)  # plain, never snoozed: not due
    _seed(tmp_store, 2)
    snooze(tmp_store, 2, until=(NOW - timedelta(days=1)).isoformat(), reason=None, clock=_FROZEN)
    _seed(tmp_store, 3, labels=(*_BACKLOG, "blocked-upstream"))  # unsnoozed blocked
    entries = due_rows(tmp_store, now=NOW)
    assert tuple((entry.number, entry.reason) for entry in entries) == (
        (2, REASON_OVERDUE),
        (3, REASON_UNSNOOZED_BLOCKED_UPSTREAM),
    )
    assert entries[0].title == "issue 2"
    assert entries[0].fetched_at == _INSTANT
