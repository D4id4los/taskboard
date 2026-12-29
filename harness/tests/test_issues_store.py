"""The issue store: pragmas, migrations, row IO (stage-1 plan B2).

Every test runs on a throwaway SQLite file under ``tmp_path`` through
:func:`harness.issues.store.connect`; pragma values, row counts and
dataclass fields are the assertions — never message text.
"""

import json
import sqlite3
from datetime import UTC, datetime
from pathlib import Path

from harness.clock import FrozenClock
from harness.gh.issues import Issue
from harness.issues.store import (
    SCHEMA_VERSION,
    connect,
    get_issue,
    migrate,
    search_issues,
    upsert_issues,
)

_V1_TABLES = (
    "schema_version",
    "issue",
    "enrichment",
    "issue_link",
    "chunk_link",
    "outbox",
    "sync_cursor",
)

_INSTANT_ONE = FrozenClock(datetime(2026, 1, 1, 12, 0, 0, tzinfo=UTC)).now().isoformat()
_INSTANT_TWO = FrozenClock(datetime(2026, 1, 2, 12, 0, 0, tzinfo=UTC)).now().isoformat()


def _issue(number: int, *, title: str = "the title", labels: tuple[str, ...] = ()) -> Issue:
    return Issue(
        number=number,
        title=title,
        state="OPEN",
        created_at="2026-01-01T00:00:00Z",
        updated_at="2026-01-02T00:00:00Z",
        closed_at=None,
        labels=labels,
        milestone=None,
        body="the body",
    )


def test_connect_sets_wal_and_busy_timeout(tmp_path: Path) -> None:
    conn = connect(tmp_path / "issues.db")
    try:
        mode = conn.execute("PRAGMA journal_mode").fetchone()
        timeout = conn.execute("PRAGMA busy_timeout").fetchone()
        assert mode is not None and mode[0] == "wal"
        assert timeout is not None and timeout[0] == 5000
    finally:
        conn.close()


def test_migrate_migrates_v0_fixture_forward(tmp_path: Path) -> None:
    # A v0 fixture is the empty/absent state plus a foreign leftover
    # table: v1's tables are created and the foreign object is untouched
    # (the IF NOT EXISTS discipline never clobbers what it does not own).
    conn = connect(tmp_path / "issues.db")
    try:
        conn.execute("CREATE TABLE legacy_note (text TEXT NOT NULL)")
        conn.execute("INSERT INTO legacy_note (text) VALUES ('keep me')")
        version = migrate(conn)
        assert version == SCHEMA_VERSION == 1
        names = {
            str(row[0])
            for row in conn.execute("SELECT name FROM sqlite_master WHERE type='table'").fetchall()
        }
        assert set(_V1_TABLES) <= names
        row = conn.execute("SELECT version FROM schema_version").fetchone()
        assert row is not None and row[0] == 1
        note = conn.execute("SELECT text FROM legacy_note").fetchone()
        assert note is not None and note[0] == "keep me"
    finally:
        conn.close()


def test_migrate_twice_is_noop(tmp_store: sqlite3.Connection) -> None:
    assert migrate(tmp_store) == 1
    before = tmp_store.total_changes
    assert migrate(tmp_store) == 1
    assert tmp_store.total_changes == before


def test_upsert_issues_is_idempotent_and_stamps_fetched_at(
    tmp_store: sqlite3.Connection,
) -> None:
    first = (_issue(1, title="old title"), _issue(2))
    second = (_issue(1, title="new title"), _issue(2))
    assert upsert_issues(tmp_store, first, fetched_at=_INSTANT_ONE) == 2
    assert upsert_issues(tmp_store, second, fetched_at=_INSTANT_TWO) == 2
    stored = get_issue(tmp_store, 1)
    assert stored is not None
    assert stored.title == "new title"
    assert stored.fetched_at == _INSTANT_TWO
    assert get_issue(tmp_store, 2) is not None


def test_upsert_preserves_rows_outside_the_batch(tmp_store: sqlite3.Connection) -> None:
    assert upsert_issues(tmp_store, (_issue(1), _issue(2)), fetched_at=_INSTANT_ONE) == 2
    assert upsert_issues(tmp_store, (_issue(1),), fetched_at=_INSTANT_TWO) == 1
    outside = get_issue(tmp_store, 2)
    assert outside is not None
    assert outside.fetched_at == _INSTANT_ONE


def test_labels_stored_sorted_canonical_json(tmp_store: sqlite3.Connection) -> None:
    upsert_issues(
        tmp_store, (_issue(1, labels=("sync", "bug", "backlog")),), fetched_at=_INSTANT_ONE
    )
    stored = get_issue(tmp_store, 1)
    assert stored is not None
    assert stored.labels == ("backlog", "bug", "sync")
    row = tmp_store.execute("SELECT labels_json FROM issue WHERE number = 1").fetchone()
    assert row is not None
    assert row[0] == json.dumps(["backlog", "bug", "sync"], separators=(",", ":"))


def test_get_issue_returns_none_when_missing(tmp_store: sqlite3.Connection) -> None:
    assert get_issue(tmp_store, 404) is None


def test_search_issues_matches_title_substring_case_insensitive(
    tmp_store: sqlite3.Connection,
) -> None:
    upsert_issues(
        tmp_store,
        (
            _issue(1, title="Fix the worktree_plan doc"),
            _issue(2, title="the worktreeXplan decoy"),
            _issue(3, title="unrelated"),
        ),
        fetched_at=_INSTANT_ONE,
    )
    hits = search_issues(tmp_store, "WORKTREE_PLAN", limit=30)
    assert tuple(issue.number for issue in hits) == (1,)
