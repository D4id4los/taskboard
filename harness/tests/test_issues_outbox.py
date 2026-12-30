"""The outbox: exactly-one-row queueing and the idempotent replay
(stage-1 plan B7 + §4.6). The fake's call count IS the exactly-once
assertion; the clock is frozen; nothing touches the network."""

import json
import sqlite3
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.capturing import CapturingRunner
from fixtures.gh_json import api_ok, comments_json, issue_rest_json, transport_failure

from harness.clock import FrozenClock
from harness.errors import ExitCode, HarnessError
from harness.gh.client import GhClient, marker_key
from harness.issues.outbox import OutboxEntry, enqueue, list_entries, retry
from harness.issues.store import comment_cached, link_cached
from harness.logstore import EventKind, EventStore, show_events
from harness.runner import FakeResult

_FROZEN = FrozenClock(datetime(2026, 1, 1, 12, 0, 0, tzinfo=UTC))
_INSTANT = _FROZEN.now().isoformat()


def _client(runner: CapturingRunner, tmp_path: Path, sleeper: RecordingSleeper) -> GhClient:
    return GhClient(runner=runner, clock=_FROZEN, sleeper=sleeper, store=EventStore(home=tmp_path))


def _script(runner: CapturingRunner, results: list[FakeResult]) -> None:
    runner._scripted = list(results)
    runner._cursor = 0


def _comment_failure_script() -> list[FakeResult]:
    """Refresh (get + comments), the verb's own marker scan, then five
    transport failures of the POST (the client's bounded retry)."""
    return [
        api_ok(json.dumps(issue_rest_json(number=7)).encode()),
        api_ok(comments_json()),
        api_ok(comments_json()),
        *([transport_failure()] * 5),
    ]


def _write_argvs(runner: CapturingRunner) -> list[list[str]]:
    return [argv for argv in runner.calls if "--method" in argv]


def _pending(conn: sqlite3.Connection) -> list[OutboxEntry]:
    return [entry for entry in list_entries(conn) if entry.state == "pending"]


def test_transport_failure_queues_exactly_one_row(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    runner = CapturingRunner([])
    _script(runner, _comment_failure_script())
    with pytest.raises(HarnessError) as raised:
        comment_cached(
            _client(runner, tmp_path, sleeper_recorder), tmp_store, 7, "a note", clock=_FROZEN
        )
    assert type(raised.value).__name__ == "Queued"
    pending = _pending(tmp_store)
    assert len(pending) == 1
    assert pending[0].idempotency_key == marker_key("issue_comment", 7, {"body": "a note"})
    assert pending[0].verb == "issue_comment"
    assert pending[0].attempts == 0
    assert pending[0].created_at == _INSTANT
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_second_failure_reuses_the_same_row(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    runner = CapturingRunner([])
    _script(runner, _comment_failure_script())
    client = _client(runner, tmp_path, sleeper_recorder)
    with pytest.raises(HarnessError):
        comment_cached(client, tmp_store, 7, "a note", clock=_FROZEN)
    first = _pending(tmp_store)
    _script(runner, _comment_failure_script())
    with pytest.raises(HarnessError):
        comment_cached(client, tmp_store, 7, "a note", clock=_FROZEN)
    second = _pending(tmp_store)
    assert len(second) == 1  # still exactly one row
    assert second[0].id == first[0].id


def test_queued_error_is_typed_refused_with_outbox_id(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    from harness.issues.store import Queued

    runner = CapturingRunner([])
    _script(runner, _comment_failure_script())
    with pytest.raises(Queued) as raised:
        comment_cached(
            _client(runner, tmp_path, sleeper_recorder), tmp_store, 7, "a note", clock=_FROZEN
        )
    error = raised.value
    assert error.exit_code == ExitCode.REFUSED
    assert isinstance(error, HarnessError)
    pending = _pending(tmp_store)
    assert error.detail()["outbox_id"] == pending[0].id
    assert error.detail()["verb"] == "issue_comment"


def test_replay_posts_once_and_marks_sent(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    runner = CapturingRunner([])
    _script(runner, _comment_failure_script())
    with pytest.raises(HarnessError):
        comment_cached(
            _client(runner, tmp_path, sleeper_recorder), tmp_store, 7, "a note", clock=_FROZEN
        )
    # The replay: the marker scan (empty page) finds nothing, so the
    # marked comment posts exactly once. A fresh runner records only the
    # replay's own calls — the exactly-once pin reads its argv history.
    replay_runner = CapturingRunner(
        [
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 9, "html_url": "https://x#c9"}).encode()),
        ]
    )
    report = retry(_client(replay_runner, tmp_path, sleeper_recorder), tmp_store, _FROZEN)
    assert report.resolved == 1
    assert report.failed == 0
    posts = [
        argv for argv in _write_argvs(replay_runner) if argv[argv.index("--method") + 1] == "POST"
    ]
    assert len(posts) == 1
    entries = list_entries(tmp_store)
    assert entries[0].state == "sent"
    assert entries[0].sent_at == _INSTANT
    assert entries[0].attempts == 1
    # A second replay over the empty pending set: exit-0-shaped, zero calls.
    report_again = retry(_client(replay_runner, tmp_path, sleeper_recorder), tmp_store, _FROZEN)
    assert report_again.resolved == 0 and report_again.failed == 0
    assert len(replay_runner.calls) == 2


def test_replay_after_landing_is_zero_write(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    key = marker_key("issue_comment", 7, {"body": "a note"})
    runner = CapturingRunner([])
    _script(runner, _comment_failure_script())
    with pytest.raises(HarnessError):
        comment_cached(
            _client(runner, tmp_path, sleeper_recorder), tmp_store, 7, "a note", clock=_FROZEN
        )
    # The crash happened after the write landed: the scan page already
    # carries the marker, so the replay posts nothing.
    replay_runner = CapturingRunner(
        [api_ok(comments_json(f"<!-- harness:{key} -->\n\na note", start_id=6))]
    )
    report = retry(_client(replay_runner, tmp_path, sleeper_recorder), tmp_store, _FROZEN)
    assert report.resolved == 1
    assert _write_argvs(replay_runner) == []
    entries = list_entries(tmp_store)
    assert entries[0].state == "sent"
    assert entries[0].attempts == 1


def test_replay_failure_keeps_pending_and_bumps_attempts(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    runner = CapturingRunner([])
    _script(runner, _comment_failure_script())
    with pytest.raises(HarnessError):
        comment_cached(
            _client(runner, tmp_path, sleeper_recorder), tmp_store, 7, "a note", clock=_FROZEN
        )
    client = _client(runner, tmp_path, sleeper_recorder)
    _script(runner, [transport_failure()] * 5)
    report = retry(client, tmp_store, _FROZEN)
    assert report.failed == 1 and report.resolved == 0
    entry = list_entries(tmp_store)[0]
    assert entry.state == "pending"
    assert entry.attempts == 1
    assert entry.last_error is not None
    _script(runner, [transport_failure()] * 5)
    retry(client, tmp_store, _FROZEN)
    assert list_entries(tmp_store)[0].attempts == 2


def test_replay_processes_pending_in_id_order_with_typed_outcomes(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    runner = CapturingRunner([])
    client = _client(runner, tmp_path, sleeper_recorder)
    _script(runner, _comment_failure_script())
    with pytest.raises(HarnessError):
        comment_cached(client, tmp_store, 7, "a note", clock=_FROZEN)
    _script(
        runner,
        [
            api_ok(json.dumps(issue_rest_json(number=3)).encode()),
            api_ok(comments_json()),
            *([transport_failure()] * 5),
        ],
    )
    with pytest.raises(HarnessError):
        link_cached(client, tmp_store, 3, 7, kind="blocked-by", clock=_FROZEN)
    pending = _pending(tmp_store)
    assert [entry.verb for entry in pending] == ["issue_comment", "issue_link"]
    # The first entry resolves (scan + POST), the second fails again.
    _script(
        runner,
        [
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 9, "html_url": "https://x#c9"}).encode()),
            *([transport_failure()] * 5),
        ],
    )
    report = retry(client, tmp_store, _FROZEN)
    assert report.resolved == 1 and report.failed == 1
    assert [(outcome.outbox_id, outcome.sent) for outcome in report.outcomes] == [
        (pending[0].id, True),
        (pending[1].id, False),
    ]


def test_outbox_list_rows_carry_state(tmp_store: sqlite3.Connection) -> None:
    outbox_id = enqueue(
        tmp_store, verb="issue_comment", number=7, payload={"body": "x"}, clock=_FROZEN
    )
    entries = list_entries(tmp_store)
    assert len(entries) == 1
    entry = entries[0]
    assert entry.id == outbox_id
    assert entry.state == "pending"
    assert entry.attempts == 0
    assert entry.sent_at is None
    assert entry.payload == {"number": 7, "body": "x"}
    assert entry.created_at == _INSTANT


def test_replay_logs_one_state_transition_per_resolved_entry(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    runner = CapturingRunner([])
    _script(runner, _comment_failure_script())
    with pytest.raises(HarnessError):
        comment_cached(
            _client(runner, tmp_path, sleeper_recorder), tmp_store, 7, "a note", clock=_FROZEN
        )
    _script(
        runner,
        [
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 9, "html_url": "https://x#c9"}).encode()),
        ],
    )
    retry(_client(runner, tmp_path, sleeper_recorder), tmp_store, _FROZEN)
    events = show_events(tmp_path)
    transitions = [event for event in events if event.kind is EventKind.STATE_TRANSITION]
    assert len(transitions) == 1
    assert transitions[0].data["outcome"] == "sent"
