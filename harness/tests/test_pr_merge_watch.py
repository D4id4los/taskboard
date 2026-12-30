"""``watch-merge`` (D10): poll ``gh pr view --json state,mergeCommit``
until MERGED or CLOSED, type the timeout, and never merge.

The reads ride the recording runner with canned single-object rows; the
clock and sleeper are injected (AdvancingClock crosses the deadline
deterministically); nothing touches the network and no real time
passes.
"""

from datetime import UTC, datetime, timedelta
from pathlib import Path

from conftest import RecordingSleeper
from fixtures.clocks import AdvancingClock
from fixtures.gh_json import pr_view_object

from harness.clock import Clock, FrozenClock
from harness.gh.client import GhClient
from harness.logstore import EventKind, EventStore, show_events
from harness.pr.merge_watch import (
    WATCH_INTERVAL_SECONDS,
    WATCH_TIMEOUT_SECONDS,
    MergeOutcome,
    WatchTimedOut,
    pr_watch_merge,
)
from harness.runner import FakeResult, FakeRunner

#: The event-stamping clock of a fake client (separate from any
#: AdvancingClock a test drives the verb's deadline with).
fake_clock_frozen = FrozenClock(datetime(2026, 1, 1, tzinfo=UTC))


def _client(
    runner: FakeRunner, tmp_path: Path, clock: Clock, sleeper: RecordingSleeper
) -> GhClient:
    return GhClient(runner=runner, clock=clock, sleeper=sleeper, store=EventStore(home=tmp_path))


def _row(*, state: str, oid: str | None = None) -> FakeResult:
    # F-P5's wire shape: mergeCommit is {"oid": …} for a merged PR,
    # null otherwise.
    commit = {"oid": oid} if oid is not None else None
    return FakeResult(returncode=0, stdout=pr_view_object(state=state, mergeCommit=commit))


def test_watch_merge_returns_merged_with_sha(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    oid = "m" * 40
    fake_runner._scripted = [_row(state="MERGED", oid=oid)]
    outcome = pr_watch_merge(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        5,
        interval_seconds=WATCH_INTERVAL_SECONDS,
        timeout_seconds=WATCH_TIMEOUT_SECONDS,
        sleeper=sleeper_recorder,
        clock=fake_clock,
    )
    assert outcome == MergeOutcome(merged=True, merge_commit_sha=oid)
    assert sleeper_recorder.requested == []


def test_watch_merge_returns_closed_without_sha(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [_row(state="CLOSED")]
    outcome = pr_watch_merge(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        5,
        interval_seconds=WATCH_INTERVAL_SECONDS,
        timeout_seconds=WATCH_TIMEOUT_SECONDS,
        sleeper=sleeper_recorder,
        clock=fake_clock,
    )
    assert outcome == MergeOutcome(merged=False, merge_commit_sha=None)


def test_watch_merge_polls_until_terminal(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        _row(state="OPEN"),
        _row(state="OPEN"),
        _row(state="MERGED", oid="f" * 40),
    ]
    outcome = pr_watch_merge(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        5,
        interval_seconds=60,
        timeout_seconds=600,
        sleeper=sleeper_recorder,
        clock=fake_clock,
    )
    assert outcome.merged is True
    assert len(fake_runner.calls) == 3
    assert sleeper_recorder.requested == [60.0, 60.0]
    assert fake_runner.calls[0] == [
        "gh",
        "pr",
        "view",
        "5",
        "--repo",
        "D4id4los/taskboard",
        "--json",
        "state,mergeCommit",
    ]


def test_watch_merge_times_out(
    fake_runner: FakeRunner, tmp_path: Path, sleeper_recorder: RecordingSleeper
) -> None:
    # The verb's clock advances one step per deadline check; the client
    # stamps its attempt events with a separate frozen clock so the
    # fixture's step accounting counts only the verb's reads.
    advancing = AdvancingClock(datetime(2026, 1, 1, tzinfo=UTC), timedelta(seconds=60))
    fake_runner._scripted = [_row(state="OPEN") for _ in range(10)]
    client = _client(fake_runner, tmp_path, fake_clock_frozen, sleeper_recorder)
    try:
        pr_watch_merge(
            client,
            5,
            interval_seconds=60,
            timeout_seconds=600,
            sleeper=sleeper_recorder,
            clock=advancing,
        )
        raised = False
    except WatchTimedOut as error:
        raised = True
        assert error.state == "OPEN"
        assert int(error.exit_code) == 2
    assert raised
    assert len(fake_runner.calls) == 10
    assert sleeper_recorder.requested == [60.0] * 9


def test_watch_merge_never_merges(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        _row(state="OPEN"),
        _row(state="MERGED", oid="f" * 40),
    ]
    pr_watch_merge(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        5,
        interval_seconds=60,
        timeout_seconds=600,
        sleeper=sleeper_recorder,
        clock=fake_clock,
    )
    elements = [element for call in fake_runner.calls for element in call]
    assert "merge" not in elements
    assert all(call[:2] == ["gh", "pr"] for call in fake_runner.calls)
    assert {event.kind for event in show_events(tmp_path)} == {EventKind.GH_READ}
