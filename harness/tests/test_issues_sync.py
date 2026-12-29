"""The sync: full dump, then incremental with the boundary re-fetched
(stage-1 plan B4). The recording fake serves one child call per batch;
the clock is frozen; the store is a tmp_path file."""

import json
import sqlite3
from datetime import UTC, datetime
from pathlib import Path
from typing import Any

import pytest
from conftest import RecordingSleeper
from fixtures.capturing import CapturingRunner
from fixtures.gh_json import api_ok, comments_json, issue_rest_json
from fixtures.sync_rows import full_dump, incremental, sync_row

from harness.clock import Clock, FrozenClock
from harness.errors import Tooling
from harness.gh.client import GhClient, Transport
from harness.issues.store import get_cursor, get_issue, put_cursor, refresh_target
from harness.issues.sync import CURSOR_KEY, SYNC_BATCH_LIMIT, sync
from harness.logstore import EventStore

_FROZEN_ONE = FrozenClock(datetime(2026, 1, 10, 12, 0, 0, tzinfo=UTC))
_FROZEN_TWO = FrozenClock(datetime(2026, 1, 11, 12, 0, 0, tzinfo=UTC))
_INSTANT_ONE = _FROZEN_ONE.now().isoformat()
_INSTANT_TWO = _FROZEN_TWO.now().isoformat()


def _client(
    runner: CapturingRunner, tmp_path: Path, clock: Clock, sleeper: RecordingSleeper
) -> GhClient:
    return GhClient(runner=runner, clock=clock, sleeper=sleeper, store=EventStore(home=tmp_path))


def _rows() -> tuple[dict[str, Any], dict[str, Any]]:
    """Two full-dump rows; #2 carries the batch's max ``updatedAt``."""
    return (
        sync_row(number=1, title="older", updated_at="2026-01-03T00:00:00Z", body="one"),
        sync_row(number=2, title="boundary winner", updated_at="2026-01-05T00:00:00Z", body="two"),
    )


def test_sync_full_dump_populates_store_and_cursor(
    fake_runner: CapturingRunner,
    tmp_path: Path,
    tmp_store: sqlite3.Connection,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    fake_runner._scripted = [full_dump(*_rows())]
    report = sync(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder), tmp_store, _FROZEN_ONE
    )
    assert report.mode == "full"
    assert report.upserted == 2
    assert report.cursor_before is None
    assert report.cursor_after == "2026-01-05T00:00:00Z"  # max-instant row's original string
    assert report.fetched_at == _INSTANT_ONE
    stored = get_issue(tmp_store, 2)
    assert stored is not None
    assert stored.title == "boundary winner"
    assert stored.body == "two"
    assert stored.fetched_at == _INSTANT_ONE
    assert get_cursor(tmp_store, CURSOR_KEY) == "2026-01-05T00:00:00Z"


def test_sync_full_dump_argv_fields(
    fake_runner: CapturingRunner,
    tmp_path: Path,
    tmp_store: sqlite3.Connection,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    fake_runner._scripted = [full_dump()]
    sync(_client(fake_runner, tmp_path, fake_clock, sleeper_recorder), tmp_store, _FROZEN_ONE)
    assert len(fake_runner.calls) == 1  # one child call per batch (D3.19)
    argv = fake_runner.calls[0]
    assert argv[0:5] == ["gh", "issue", "list", "--repo", "D4id4los/taskboard"]
    assert argv[argv.index("--state") + 1] == "all"
    assert argv[argv.index("--limit") + 1] == str(SYNC_BATCH_LIMIT)
    assert "--search" not in argv  # a full dump carries no qualifier
    fields = argv[argv.index("--json") + 1].split(",")
    assert "body" in fields


def test_sync_incremental_uses_inclusive_boundary_search(
    fake_runner: CapturingRunner,
    tmp_path: Path,
    tmp_store: sqlite3.Connection,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    put_cursor(tmp_store, CURSOR_KEY, "2026-01-05T00:00:00Z", updated_at=_INSTANT_ONE)
    boundary = sync_row(number=7, title="boundary", updated_at="2026-01-05T00:00:00Z")
    fake_runner._scripted = [incremental(boundary)]
    report = sync(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder), tmp_store, _FROZEN_TWO
    )
    assert report.mode == "incremental"
    assert report.cursor_before == "2026-01-05T00:00:00Z"
    argv = fake_runner.calls[0]
    assert argv[argv.index("--search") + 1] == "updated:>=2026-01-05T00:00:00Z"
    assert argv[argv.index("--limit") + 1] == str(SYNC_BATCH_LIMIT)
    stored = get_issue(tmp_store, 7)
    assert stored is not None  # the boundary row itself rides along (fact 1)
    assert report.cursor_after == "2026-01-05T00:00:00Z"


def test_sync_re_run_is_idempotent(
    fake_runner: CapturingRunner,
    tmp_path: Path,
    tmp_store: sqlite3.Connection,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    fake_runner._scripted = [full_dump(*_rows()), full_dump(*_rows())]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    sync(client, tmp_store, _FROZEN_ONE)
    sync(client, tmp_store, _FROZEN_TWO)
    stored = get_issue(tmp_store, 1)
    assert stored is not None
    # Row count unchanged, gh-owned fields unchanged, batch rows restamped.
    assert stored.title == "older"
    assert stored.updated_at == "2026-01-03T00:00:00Z"
    assert stored.fetched_at == _INSTANT_TWO
    cursor = get_cursor(tmp_store, CURSOR_KEY)
    assert cursor == "2026-01-05T00:00:00Z"


def test_sync_cap_is_typed_tooling_and_store_unchanged(
    fake_runner: CapturingRunner,
    tmp_path: Path,
    tmp_store: sqlite3.Connection,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    capped = tuple(
        sync_row(number=number, title=f"r{number}") for number in range(SYNC_BATCH_LIMIT)
    )
    fake_runner._scripted = [full_dump(*capped)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Tooling):
        sync(client, tmp_store, _FROZEN_ONE)
    assert get_issue(tmp_store, 0) is None
    assert get_cursor(tmp_store, CURSOR_KEY) is None  # the refusal leaves the store untouched


def test_sync_batch_failure_is_all_or_nothing(
    fake_runner: CapturingRunner,
    tmp_path: Path,
    tmp_store: sqlite3.Connection,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    good = sync_row(number=1, title="good")
    drifted = {"title": "no number field", "state": "OPEN", "updatedAt": "2026-01-02T00:00:00Z"}
    fake_runner._scripted = [full_dump(good, drifted)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Transport):
        sync(client, tmp_store, _FROZEN_ONE)
    assert get_issue(tmp_store, 1) is None  # nothing partial survives (D3.6)
    assert get_cursor(tmp_store, CURSOR_KEY) is None


def test_sync_since_overrides_cursor(
    fake_runner: CapturingRunner,
    tmp_path: Path,
    tmp_store: sqlite3.Connection,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    put_cursor(tmp_store, CURSOR_KEY, "2026-01-05T00:00:00Z", updated_at=_INSTANT_ONE)
    row = sync_row(number=9, title="rolled back", updated_at="2026-01-20T00:00:00Z")
    fake_runner._scripted = [incremental(row)]
    report = sync(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        tmp_store,
        _FROZEN_TWO,
        since="2026-01-10T00:00:00Z",
    )
    argv = fake_runner.calls[0]
    assert argv[argv.index("--search") + 1] == "updated:>=2026-01-10T00:00:00Z"
    assert report.cursor_after == "2026-01-20T00:00:00Z"  # the batch max, not the old cursor


def test_refresh_target_updates_row_and_links(
    fake_runner: CapturingRunner,
    tmp_path: Path,
    tmp_store: sqlite3.Connection,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    page = comments_json(
        "Blocked by: #12, #34",
        "Relates: #7",
        "mid-line mention of Blocked by: #99 is not a link line",
        start_id=50,
    )
    script = [
        api_ok(json.dumps(issue_rest_json(number=7, title="fresh")).encode()),
        api_ok(page),
        api_ok(json.dumps(issue_rest_json(number=7, title="fresh")).encode()),
        api_ok(page),
    ]
    runner = CapturingRunner(script)
    client = _client(runner, tmp_path, fake_clock, sleeper_recorder)
    stored = refresh_target(client, tmp_store, 7, clock=_FROZEN_ONE)
    assert stored.title == "fresh"
    assert stored.fetched_at == _INSTANT_ONE
    links = tmp_store.execute(
        "SELECT number, other, kind FROM issue_link WHERE number = 7"
    ).fetchall()
    assert sorted(tuple(row) for row in links) == [
        (7, 7, "related"),
        (7, 12, "blocked-by"),
        (7, 34, "blocked-by"),
    ]
    # The refresh is idempotent: a second run changes nothing.
    refresh_target(client, tmp_store, 7, clock=_FROZEN_TWO)
    links_again = tmp_store.execute(
        "SELECT number, other, kind FROM issue_link WHERE number = 7"
    ).fetchall()
    assert sorted(tuple(row) for row in links_again) == sorted(tuple(row) for row in links)
    assert get_issue(tmp_store, 7) is not None


def test_refresh_target_replaces_stale_links(
    fake_runner: CapturingRunner,
    tmp_path: Path,
    tmp_store: sqlite3.Connection,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    tmp_store.execute("INSERT INTO issue_link (number, other, kind) VALUES (5, 99, 'related')")
    fake_runner._scripted = [
        api_ok(json.dumps(issue_rest_json(number=5)).encode()),
        api_ok(comments_json()),  # the fresh pages carry no markers
    ]
    refresh_target(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        tmp_store,
        5,
        clock=_FROZEN_ONE,
    )
    links = tmp_store.execute("SELECT other FROM issue_link WHERE number = 5").fetchall()
    assert links == []  # set semantics: the stale row is gone


def test_refresh_target_gets_the_target_first(
    fake_runner: CapturingRunner,
    tmp_path: Path,
    tmp_store: sqlite3.Connection,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    fake_runner._scripted = [
        api_ok(json.dumps(issue_rest_json(number=7)).encode()),
        api_ok(comments_json()),
    ]
    refresh_target(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        tmp_store,
        7,
        clock=_FROZEN_ONE,
    )
    first_path = fake_runner.calls[0][-1]
    assert first_path == "repos/D4id4los/taskboard/issues/7"  # the REST get, before anything
    second_path = fake_runner.calls[1][-1]
    assert "comments?" in second_path
