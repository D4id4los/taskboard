"""The CI run-list read and the pure main-CI verdict (2027-01-01 plan
§5.3): the verdict script's field set and decision, typed — the latest
completed push run decides, in-progress runs are ignored, no completed
run and a broken read are the parkable Transport-class unknown, never
conflated with green (the lane-watch law).
"""

from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import cli_json, transport_failure

from harness.clock import Clock
from harness.gh.client import GhClient, Transport
from harness.gh.runs import (
    CiRun,
    MainFailed,
    MainGreen,
    MainUnknown,
    ci_main_push_runs,
    ci_main_runs_argv,
    main_ci_verdict,
)
from harness.logstore import EventStore
from harness.runner import FakeResult, FakeRunner


def _client(
    runner: FakeRunner, tmp_path: Path, clock: Clock, sleeper: RecordingSleeper
) -> GhClient:
    return GhClient(
        runner=runner,
        clock=clock,
        sleeper=sleeper,
        store=EventStore(home=tmp_path),
    )


def test_run_list_argv_is_repo_pinned_with_the_script_spelling() -> None:
    argv = ci_main_runs_argv()
    assert argv[:3] == ["gh", "run", "list"]
    assert "--repo" in argv and "D4id4los/taskboard" in argv
    assert "--workflow" in argv and "ci.yml" in argv
    assert "--branch" in argv and "main" in argv
    assert "--event" in argv and "push" in argv
    assert "--json" in argv and "databaseId,status,conclusion" in argv


def test_run_list_returns_typed_rows(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        FakeResult(
            returncode=0,
            stdout=cli_json(
                {"databaseId": 11, "status": "completed", "conclusion": "failure"},
                {"databaseId": 12, "status": "in_progress", "conclusion": None},
            ),
        )
    ]
    runs = ci_main_push_runs(_client(fake_runner, tmp_path, fake_clock, sleeper_recorder))
    assert runs == (
        CiRun(database_id=11, status="completed", conclusion="failure"),
        CiRun(database_id=12, status="in_progress", conclusion=None),
    )


def test_run_list_broken_read_is_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # The bounded retry exhausts: Transport — the parkable class, never
    # an empty set (the lane-watch law).
    fake_runner._scripted = [transport_failure() for _ in range(5)]
    with pytest.raises(Transport):
        ci_main_push_runs(_client(fake_runner, tmp_path, fake_clock, sleeper_recorder))
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_run_row_wire_drift_is_loud(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # databaseId and status are identity fields (D2.15's law): a row
    # without them is wire drift, the loud Transport — the shell
    # verdict script's "a run without the fields is not green" mapped
    # onto the harness's could-not-check class.
    fake_runner._scripted = [FakeResult(returncode=0, stdout=cli_json({"databaseId": 1}))]
    with pytest.raises(Transport):
        ci_main_push_runs(_client(fake_runner, tmp_path, fake_clock, sleeper_recorder))


def test_verdict_green_when_the_latest_completed_run_succeeded() -> None:
    runs = (
        CiRun(database_id=11, status="completed", conclusion="failure"),
        CiRun(database_id=12, status="completed", conclusion="success"),
    )
    verdict = main_ci_verdict(runs)
    assert isinstance(verdict, MainGreen)


def test_verdict_red_conclusions_and_the_deciding_run() -> None:
    for conclusion in ("failure", "timed_out", "cancelled", "skipped"):
        runs = (CiRun(database_id=10, status="completed", conclusion=conclusion),)
        verdict = main_ci_verdict(runs)
        assert isinstance(verdict, MainFailed)
        assert verdict.run == CiRun(database_id=10, status="completed", conclusion=conclusion)


def test_verdict_ignores_in_progress_runs() -> None:
    # The latest COMPLETED run decides; an in-progress run is not the
    # authority yet.
    runs = (
        CiRun(database_id=12, status="in_progress", conclusion=None),
        CiRun(database_id=11, status="completed", conclusion="success"),
    )
    verdict = main_ci_verdict(runs)
    assert isinstance(verdict, MainGreen)
    runs = (
        CiRun(database_id=12, status="in_progress", conclusion=None),
        CiRun(database_id=11, status="completed", conclusion="failure"),
    )
    verdict = main_ci_verdict(runs)
    assert isinstance(verdict, MainFailed)
    assert verdict.run.database_id == 11


def test_verdict_no_completed_run_is_unknown() -> None:
    runs = (CiRun(database_id=12, status="in_progress", conclusion=None),)
    verdict = main_ci_verdict(runs)
    assert isinstance(verdict, MainUnknown)
    assert main_ci_verdict(()) == MainUnknown(cause="no completed CI push run on main")
