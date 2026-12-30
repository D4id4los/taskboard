"""The pull read verbs: the typed reads chunk 5 builds on (D2.14) plus
chunk 9's merged-branch list read (#2391).

A read failure is the bounded-retry Transport — never pr-watch.sh's
treat-failure-as-empty conflation (D2.1's recorded divergence): the
harness reports could-not-check instead of an empty check set.
"""

from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import pr_checks_json, pr_view_json, transport_failure

from harness.clock import Clock
from harness.gh.client import GhClient, Transport
from harness.gh.pulls import Check, Pull, branch_has_merged_pull, pull_checks, pull_get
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


def test_pull_get_returns_typed_pull(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [FakeResult(returncode=0, stdout=pr_view_json(number=17))]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    pull = pull_get(client, 17)
    assert pull == Pull(
        number=17,
        title="the title",
        state="OPEN",
        head_ref_name="feat/branch",
        base_ref_name="main",
        head_ref_oid="a" * 40,
        merge_state_status="CLEAN",
        mergeable="MERGEABLE",
        url="https://github.com/D4id4los/taskboard/pull/17",
    )
    argv = fake_runner.calls[0]
    assert argv[:5] == ["gh", "pr", "view", "17", "--repo"]
    assert "D4id4los/taskboard" in argv
    assert (
        "number,title,state,headRefName,baseRefName,headRefOid,mergeStateStatus,mergeable,url"
        in argv
    )


def test_branch_has_merged_pull_reads_the_list(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # The list read is the existence fact ``gh pr view`` cannot give: a
    # branch without a merged PR succeeds empty, a broken read Transports.
    fake_runner._scripted = [FakeResult(returncode=0, stdout=b'[{"number": 2390}]')]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    assert branch_has_merged_pull(client, "dx/landed") is True
    argv = fake_runner.calls[0]
    assert argv[:3] == ["gh", "pr", "list"]
    assert "--head" in argv and "dx/landed" in argv
    assert "--state" in argv and "merged" in argv
    assert "D4id4los/taskboard" in argv


def test_branch_without_merged_pull_reads_empty(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [FakeResult(returncode=0, stdout=b"[]")]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    assert branch_has_merged_pull(client, "dx/never-run") is False


def test_pull_checks_returns_typed_checks(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [FakeResult(returncode=0, stdout=pr_checks_json("check a", "check b"))]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    checks = pull_checks(client, 17)
    assert checks == (
        Check(name="check a", state="SUCCESS"),
        Check(name="check b", state="SUCCESS"),
    )
    argv = fake_runner.calls[0]
    assert argv[:5] == ["gh", "pr", "checks", "17", "--repo"]
    assert "name,state,link,startedAt,completedAt" in argv


def test_pull_read_failure_after_retries_is_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [transport_failure()] * 5
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Transport):
        pull_checks(client, 17)
    assert len(fake_runner.calls) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_pull_row_identity_is_required_loud() -> None:
    # Wire drift fails loudly at the parser (D2.15's law); it never
    # coerces to a silent number-0 pull or a nameless check.
    with pytest.raises(Transport):
        Pull.from_cli_json({"title": "no number"})
    with pytest.raises(Transport):
        Check.from_cli_json({"state": "SUCCESS"})
