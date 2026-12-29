"""The issue verbs: typed reads, guarded writes, markers, similarity.

Part 1 (T-3.1-3.6) covers the reads; part 2 (T-3.7-3.23) the guarded
writes. Every test scripts the recording fake with canned shapes; the
clock and sleeper are injected; nothing touches the network.
"""

import json
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import (
    api_error,
    api_ok,
    cli_json,
    issue_cli_json,
    issue_rest_json,
    transport_failure,
)

from harness.clock import Clock
from harness.gh.client import GhClient, GhPolicy, HttpError, Transport
from harness.gh.issues import Issue, Label, issue_get, issue_list, issue_search, label_list
from harness.logstore import EventStore
from harness.runner import FakeResult, FakeRunner


def _client(
    runner: FakeRunner,
    tmp_path: Path,
    clock: Clock,
    sleeper: RecordingSleeper,
    policy: GhPolicy | None = None,
) -> GhClient:
    return GhClient(
        runner=runner,
        clock=clock,
        sleeper=sleeper,
        store=EventStore(home=tmp_path),
        policy=policy if policy is not None else GhPolicy(),
    )


def _cli_result(payload: list[dict[str, object]]) -> FakeResult:
    return FakeResult(returncode=0, stdout=cli_json(*payload))


def test_issue_list_returns_typed_issues(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    rows = [
        issue_cli_json(number=101, title="first", labels=["bug", "p2"], milestone="v1.2.0"),
        issue_cli_json(
            number=102, title="second", state="CLOSED", closed_at="2026-03-01T00:00:00Z"
        ),
    ]
    fake_runner._scripted = [_cli_result(rows)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    issues = issue_list(client, state="open", limit=50)
    assert issues == (
        Issue(
            number=101,
            title="first",
            state="OPEN",
            created_at="2026-01-01T00:00:00Z",
            updated_at="2026-01-02T00:00:00Z",
            labels=("bug", "p2"),
            milestone="v1.2.0",
        ),
        Issue(
            number=102,
            title="second",
            state="CLOSED",
            created_at="2026-01-01T00:00:00Z",
            updated_at="2026-01-02T00:00:00Z",
            closed_at="2026-03-01T00:00:00Z",
        ),
    )
    # The carrier and its field set are pinned structurally (D2.1).
    argv = fake_runner.calls[0]
    assert argv[:5] == ["gh", "issue", "list", "--repo", "D4id4los/taskboard"]
    assert "--state" in argv and "open" in argv
    assert "--limit" in argv and "50" in argv
    assert "number,title,state,createdAt,updatedAt,closedAt,labels,milestone" in argv


def test_issue_list_failure_after_retries_is_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [transport_failure()] * 5
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Transport):
        issue_list(client)
    assert len(fake_runner.calls) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_issue_search_returns_typed_issues(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        _cli_result(
            [
                {
                    "number": 7,
                    "title": "searched",
                    "state": "OPEN",
                    "updatedAt": "2026-01-03T00:00:00Z",
                },
                {
                    "number": 9,
                    "title": "other",
                    "state": "CLOSED",
                    "updatedAt": "2026-01-04T00:00:00Z",
                },
            ]
        )
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    issues = issue_search(client, "searched", limit=10)
    assert issues == (
        Issue(number=7, title="searched", state="OPEN", updated_at="2026-01-03T00:00:00Z"),
        Issue(number=9, title="other", state="CLOSED", updated_at="2026-01-04T00:00:00Z"),
    )
    argv = fake_runner.calls[0]
    assert argv[:5] == ["gh", "search", "issues", "--repo", "D4id4los/taskboard"]
    assert "searched" in argv
    assert "number,title,state,updatedAt" in argv


def test_issue_get_rest_returns_typed_issue(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    row = issue_rest_json(
        number=42,
        title="rest issue",
        body="the body",
        labels=["bug"],
        milestone="v2.0.0",
        state_reason="completed",
        closed_at="2026-04-01T00:00:00Z",
    )
    fake_runner._scripted = [api_ok(json.dumps(row).encode())]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    issue = issue_get(client, 42)
    assert issue == Issue(
        number=42,
        title="rest issue",
        state="open",
        created_at="2026-01-01T00:00:00Z",
        updated_at="2026-01-02T00:00:00Z",
        closed_at="2026-04-01T00:00:00Z",
        labels=("bug",),
        milestone="v2.0.0",
        body="the body",
        state_reason="completed",
        url="https://github.com/D4id4los/taskboard/issues/42",
    )
    assert fake_runner.calls[0][:4] == [
        "gh",
        "api",
        "--include",
        "repos/D4id4los/taskboard/issues/42",
    ]


def test_issue_get_404_is_typed_and_not_retried(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [api_error(404)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(HttpError) as raised:
        issue_get(client, 40404)
    assert raised.value.status == 404
    assert len(fake_runner.calls) == 1
    assert sleeper_recorder.requested == []


def test_label_list_returns_typed_labels(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        _cli_result([{"name": "bug", "color": "d73a4a", "description": None, "isDefault": False}])
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    labels = label_list(client)
    assert labels == (Label(name="bug", color="d73a4a", description=None, is_default=False),)
    argv = fake_runner.calls[0]
    assert argv[:5] == ["gh", "label", "list", "--repo", "D4id4los/taskboard"]
