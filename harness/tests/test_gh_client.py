"""The gh client core: wire classification, retry, logging (T-1.1-1.11).

Every test scripts the recording fake (chunk-1's ``FakeRunner``) with
canned wire shapes from ``fixtures/gh_json.py``; the clock and sleeper
are injected; nothing touches the network and nothing sleeps.
"""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import api_error, api_ok, failures, transport_failure

from harness.clock import Clock
from harness.gh.client import GhClient, GhPolicy, HttpError, RateLimited, Transport, marker_key
from harness.logstore import EventKind, EventStore, show_events
from harness.runner import FakeRunner
from harness.sleep import Sleeper

_ISSUE_PATH_ARGV = ["gh", "api", "--include", "repos/D4id4los/taskboard/issues/1"]


def _client(
    runner: FakeRunner,
    tmp_path: Path,
    clock: Clock,
    sleeper: Sleeper,
    policy: GhPolicy | None = None,
) -> GhClient:
    return GhClient(
        runner=runner,
        clock=clock,
        sleeper=sleeper,
        store=EventStore(home=tmp_path),
        policy=policy if policy is not None else GhPolicy(),
    )


def test_api_success_splits_headers_and_body(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [api_ok(b'{"n": 1}')]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    response = client.call(_ISSUE_PATH_ARGV, write=False)
    assert response.json_body == {"n": 1}
    assert response.headers.get("x-ratelimit-remaining") is None
    events = show_events(tmp_path)
    assert [event.kind for event in events] == [EventKind.GH_READ]


def test_http_error_is_typed_with_status_and_not_retried(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [api_error(404)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(HttpError) as raised:
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert raised.value.status == 404
    assert len(fake_runner.calls) == 1
    assert sleeper_recorder.requested == []


def test_rate_limit_is_typed_and_not_retried(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        api_error(
            403,
            headers={"X-Ratelimit-Remaining": "0", "X-Ratelimit-Reset": "1798579660"},
        )
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(RateLimited) as raised:
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert raised.value.reset_at == datetime.fromtimestamp(1798579660, tz=UTC)
    assert len(fake_runner.calls) == 1
    assert sleeper_recorder.requested == []


def test_transport_retries_bounded_then_succeeds(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    scripted = [*failures(4, transport_failure), api_ok(b'{"n": 2}')]
    fake_runner._scripted = scripted
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    response = client.call(_ISSUE_PATH_ARGV, write=False)
    assert response.json_body == {"n": 2}
    assert len(fake_runner.calls) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_transport_after_bound_is_typed_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = failures(5, transport_failure)
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Transport):
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert len(fake_runner.calls) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_http_5xx_retries_then_is_typed_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = failures(5, lambda: api_error(502))
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Transport):
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert len(fake_runner.calls) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_other_4xx_is_not_retried(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [api_error(422)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(HttpError) as raised:
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert raised.value.status == 422
    assert len(fake_runner.calls) == 1
    assert sleeper_recorder.requested == []


def test_policy_constants_are_injected(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = failures(2, transport_failure)
    policy = GhPolicy(max_attempts=2, base_seconds=3.0)
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder, policy=policy)
    with pytest.raises(Transport):
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert len(fake_runner.calls) == 2
    assert sleeper_recorder.requested == [3.0]


def test_every_attempt_logs_one_read_or_write_event(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [*failures(2, transport_failure), api_ok(b"{}")]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    client.call(_ISSUE_PATH_ARGV, write=True)
    events = show_events(tmp_path)
    assert [event.kind for event in events] == [EventKind.GH_WRITE] * 3
    assert [event.data.get("attempt") for event in events] == [1, 2, 3]

    fake_runner_read = FakeRunner([api_ok(b"{}")])
    client_read = _client(fake_runner_read, tmp_path, fake_clock, sleeper_recorder)
    client_read.call(_ISSUE_PATH_ARGV, write=False)
    events = show_events(tmp_path)
    assert [event.kind for event in events] == [EventKind.GH_WRITE] * 3 + [EventKind.GH_READ]


def test_logged_argv_is_redacted(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    token = "ghp_" + "a1B2c3D4e5F6g7H8i9J0k1L2m3"
    assert len(token) >= 30  # the redactor's length floor on this class
    fake_runner._scripted = [api_ok(b"{}")]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    client.call(
        ["gh", "api", "--include", "-H", f"Authorization: token {token}", "repos/x"], write=False
    )
    events = show_events(tmp_path)
    logged_argv: list[str] = []
    for event in events:
        argv = event.data.get("argv")
        assert isinstance(argv, list)
        logged_argv.extend(str(element) for element in argv)
    redacted = [element for element in logged_argv if "ghp_" in element]
    assert redacted == ["Authorization: token ghp_***"]
    assert token not in json.dumps([event.data for event in events])


def test_marker_key_is_deterministic_uuid5() -> None:
    payload_a = {"title": "t", "labels": ["bug"]}
    payload_b = {"labels": ["bug"], "title": "t"}
    same = marker_key("issue_comment", 7, payload_a)
    assert same == marker_key("issue_comment", 7, payload_b)
    assert same != marker_key("issue_comment", 8, payload_a)
    assert same != marker_key("issue_create", 7, payload_a)
    assert same != marker_key("issue_comment", 7, {"title": "other"})
