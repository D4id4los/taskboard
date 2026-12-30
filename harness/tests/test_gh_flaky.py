"""The flaky-test bookkeeping (stage-1 plan §3.3): the title grammar,
the search-first matcher, the append path, the create path and its
guards — all at the unit layer over the recording fake. Nothing
touches the network; the observation always rides a file at the CLI.
"""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.capturing import CapturingRunner
from fixtures.gh_json import api_ok, cli_json, issue_cli_json, search_json

from harness.cli import Seams, main
from harness.clock import Clock, FrozenClock
from harness.errors import Tooling, Usage
from harness.gh.client import GhClient, GhPolicy
from harness.gh.issues import (
    FLAKY_SEARCH_LIMIT,
    Appended,
    Issue,
    PossibleDuplicate,
    Recorded,
    flaky_search_argv,
    flaky_title,
    issue_flaky_record,
    match_flaky_issue,
)
from harness.gh.labels import FLAKY_EXCEPTION_SET
from harness.logstore import EventKind, EventStore, show_events
from harness.runner import FakeResult, FakeRunner

_FROZEN = FrozenClock(datetime(2026, 1, 1, tzinfo=UTC))
_TEST = "cli_lock::k3_x"
_OBSERVATION = "second occurrence, 2026-12-30 run"
_CONTEXT = "wedges the gate"


def _client(
    runner: FakeRunner, tmp_path: Path, clock: Clock, sleeper: RecordingSleeper
) -> GhClient:
    return GhClient(
        runner=runner,
        clock=clock,
        sleeper=sleeper,
        store=EventStore(home=tmp_path),
        policy=GhPolicy(),
    )


def test_flaky_title_grammar() -> None:
    # The house convention (design §7, watchlist template step 7): the
    # binary names itself first, the context is the Why-filed slot.
    assert (
        flaky_title("taskboard-app", _TEST, _CONTEXT)
        == "flaky-test: taskboard-app cli_lock::k3_x (wedges the gate)"
    )


def _issue(number: int, title: str) -> Issue:
    return Issue.from_cli_json(issue_cli_json(number=number, title=title))


def test_match_flaky_issue_finds_title_hit() -> None:
    hit = match_flaky_issue(_TEST, [_issue(7, f"flaky-test: taskboard-app {_TEST} (ctx)")])
    assert hit is not None
    assert hit.number == 7


def test_match_flaky_issue_ignores_other_tests() -> None:
    hit = match_flaky_issue("k4_other", [_issue(7, f"flaky-test: taskboard-app {_TEST} (ctx)")])
    assert hit is None


def test_match_flaky_issue_prefers_lowest_number_on_ties() -> None:
    rows = [
        _issue(31, f"flaky-test: taskboard-app {_TEST} (later)"),
        _issue(12, f"flaky-test: taskboard-ui {_TEST} (earlier)"),
    ]
    hit = match_flaky_issue(_TEST, rows)
    assert hit is not None
    assert hit.number == 12


def test_flaky_search_argv_carries_label_state_and_cap() -> None:
    assert flaky_search_argv(_TEST, limit=FLAKY_SEARCH_LIMIT) == [
        "gh",
        "search",
        "issues",
        "--repo",
        "D4id4los/taskboard",
        _TEST,
        "--label",
        "flaky-test",
        "--state",
        "open",
        "--limit",
        str(FLAKY_SEARCH_LIMIT),
        "--json",
        "number,title,state,updatedAt",
    ]


def test_flaky_record_appends_to_existing_issue(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    hit_title = flaky_title("taskboard-app", _TEST, _CONTEXT)
    runner = CapturingRunner(
        [
            FakeResult(
                returncode=0,
                stdout=search_json(issue_cli_json(number=5, title=hit_title)),
            ),
            api_ok(b"[]"),  # the marker scan: no comments yet
            api_ok(json.dumps({"id": 77, "html_url": "https://github.com/x#c77"}).encode()),
        ]
    )
    client = _client(runner, tmp_path, fake_clock, sleeper_recorder)
    outcome = issue_flaky_record(client, test=_TEST, observation=_OBSERVATION)
    assert isinstance(outcome, Appended)
    assert outcome.issue == 5
    assert outcome.comment.id == 77
    assert outcome.title == flaky_title("taskboard-app", _TEST, _CONTEXT)
    writes = [call for call in runner.calls if "--method" in call]
    assert len(writes) == 1
    assert len(runner.request_payloads) == 1
    body = runner.request_payloads[0]["body"]
    assert isinstance(body, str)
    assert body.split("\n", 1)[0].startswith("<!-- harness:")
    assert _OBSERVATION in body
    assert f"`{_TEST}`" in body


def test_flaky_record_creates_issue_with_exception_labels(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    runner = CapturingRunner(
        [
            FakeResult(returncode=0, stdout=search_json()),  # no flaky issue yet
            FakeResult(
                returncode=0,
                stdout=cli_json(issue_cli_json(number=9, title="backlog: unrelated work")),
            ),
            api_ok(json.dumps({"number": 42, "html_url": "https://github.com/x/42"}).encode()),
        ]
    )
    client = _client(runner, tmp_path, fake_clock, sleeper_recorder)
    outcome = issue_flaky_record(
        client,
        test=_TEST,
        observation=_OBSERVATION,
        binary="taskboard-app",
        context=_CONTEXT,
    )
    assert isinstance(outcome, Recorded)
    assert outcome.issue.number == 42
    assert outcome.title == flaky_title("taskboard-app", _TEST, _CONTEXT)
    writes = [call for call in runner.calls if "--method" in call]
    assert len(writes) == 1  # one create write, zero comment writes
    assert len(runner.request_payloads) == 1
    payload = runner.request_payloads[0]
    assert payload["title"] == flaky_title("taskboard-app", _TEST, _CONTEXT)
    assert payload["labels"] == sorted(FLAKY_EXCEPTION_SET)
    assert payload["labels"] == ["flaky-test", "testing", "watchlist"]


def test_flaky_record_create_is_refused_on_similar_open_title(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    runner = CapturingRunner(
        [
            FakeResult(returncode=0, stdout=search_json()),  # search-first: no hit
            FakeResult(
                returncode=0,
                stdout=cli_json(
                    issue_cli_json(number=11, title=flaky_title("taskboard-app", _TEST, _CONTEXT))
                ),
            ),
        ]
    )
    client = _client(runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(PossibleDuplicate):
        issue_flaky_record(
            client,
            test=_TEST,
            observation=_OBSERVATION,
            binary="taskboard-app",
            context=_CONTEXT,
        )
    assert not any("--method" in call for call in runner.calls)  # zero writes
    refusals = [e for e in show_events(tmp_path) if e.kind is EventKind.REFUSAL]
    assert len(refusals) == 1
    assert refusals[0].data["verb"] == "issue_create"


def test_flaky_record_search_cap_is_tooling(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    rows = [
        issue_cli_json(number=i, title=f"flaky-test: taskboard-app test_{i} (ctx)")
        for i in range(FLAKY_SEARCH_LIMIT)
    ]
    runner = CapturingRunner([FakeResult(returncode=0, stdout=search_json(*rows))])
    client = _client(runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Tooling):
        issue_flaky_record(client, test=_TEST, observation=_OBSERVATION)
    assert len(runner.calls) == 1  # the search read; nothing after it


def test_flaky_record_requires_test_and_observation(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    observation_file = tmp_path / "obs.md"
    observation_file.write_text(_OBSERVATION, encoding="utf-8")
    runner = FakeRunner([])
    seams = Seams(
        runner=runner, env={"HARNESS_HOME": str(tmp_path / "home")}, isatty=False, clock=_FROZEN
    )
    assert (
        main(
            ["--json", "issue", "flaky-record", "--observation-file", str(observation_file)],
            seams=seams,
        )
        == 4
    )
    assert runner.calls == []
    assert main(["--json", "issue", "flaky-record", "--test", _TEST], seams=seams) == 4
    assert runner.calls == []


def test_flaky_record_create_requires_binary_and_context(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    runner = CapturingRunner([FakeResult(returncode=0, stdout=search_json())])
    client = _client(runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Usage):
        issue_flaky_record(client, test=_TEST, observation=_OBSERVATION)
    # The usage refusal comes after the search reads, before any write.
    assert not any("--method" in call for call in runner.calls)
    assert len(runner.calls) == 1
