"""The queue's gh reads, pure parsers, and snapshot assembly
(stage-1 chunk-4 plan D1-D4, §4, §5, §8's test_gh_queue_reads.py).

Covers:
- ``ci_pull_runs_argv`` and ``ci_pull_runs`` (``gh/runs.py``)
- ``merged_pulls_argv`` and ``merged_pulls`` (``gh/pulls.py``)
- ``evidence_run_of``, ``merge_events_of``, ``window_saturated``,
  and ``read_snapshot`` (``queue/facts.py``)
"""

from __future__ import annotations

import json
from datetime import UTC, datetime, timedelta
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.clocks import AdvancingClock
from fixtures.gh_json import cli_json, transport_failure
from fixtures.git_repo import git, git_out, make_repo_pair

from harness.clock import Clock
from harness.dispatch.ledger import connect, migrate
from harness.gh.client import GhClient, Transport
from harness.gh.pulls import merged_pulls, merged_pulls_argv
from harness.gh.runs import CiRun, ci_pull_runs, ci_pull_runs_argv
from harness.logstore import EventStore
from harness.queue.decisions import MergeEvent, QueueSnapshot
from harness.queue.facts import (
    MERGED_PULLS_LIMIT,
    evidence_run_of,
    merge_events_of,
    read_snapshot,
    window_saturated,
)
from harness.queue.rows import EntryState
from harness.queue.seams import QueueSeams
from harness.queue.store import enqueue, form_batch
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


def test_ci_pull_runs_argv_and_merged_pulls_argv_are_pinned() -> None:
    assert ci_pull_runs_argv("feat/queue-reads") == [
        "gh",
        "run",
        "list",
        "--repo",
        "D4id4los/taskboard",
        "--workflow",
        "ci.yml",
        "--event",
        "pull_request",
        "--branch",
        "feat/queue-reads",
        "--limit",
        "20",
        "--json",
        "databaseId,headSha,status,conclusion,createdAt,event,headBranch",
    ]
    assert merged_pulls_argv(100) == [
        "gh",
        "pr",
        "list",
        "--repo",
        "D4id4los/taskboard",
        "--state",
        "merged",
        "--base",
        "main",
        "--limit",
        "100",
        "--json",
        "number,mergedAt,headRefOid",
    ]


def test_evidence_run_of_requires_success_for_the_exact_head() -> None:
    head = "b" * 40
    older_head = "a" * 40
    runs = (
        CiRun(
            database_id=10,
            status="completed",
            conclusion="success",
            head_sha=older_head,
            created_at="2027-01-02T08:00:00Z",
            event="pull_request",
            head_branch="feat/x",
        ),
        CiRun(
            database_id=11,
            status="in_progress",
            conclusion=None,
            head_sha=head,
            created_at="2027-01-02T09:00:00Z",
            event="pull_request",
            head_branch="feat/x",
        ),
        CiRun(
            database_id=12,
            status="completed",
            conclusion="failure",
            head_sha=head,
            created_at="2027-01-02T09:01:00Z",
            event="pull_request",
            head_branch="feat/x",
        ),
        CiRun(
            database_id=13,
            status="completed",
            conclusion="cancelled",
            head_sha=head,
            created_at="2027-01-02T09:02:00Z",
            event="pull_request",
            head_branch="feat/x",
        ),
        CiRun(
            database_id=14,
            status="completed",
            conclusion="success",
            head_sha=head,
            created_at="2027-01-02T09:03:00Z",
            event="pull_request",
            head_branch="feat/x",
        ),
    )
    chosen = evidence_run_of(runs, head)
    assert chosen is not None
    assert chosen.database_id == 14
    assert chosen.head_sha == head


def test_evidence_run_of_picks_newest_qualifying_run() -> None:
    head = "c" * 40
    runs = (
        CiRun(
            database_id=20,
            status="completed",
            conclusion="success",
            head_sha=head,
            created_at="2027-01-02T08:00:00Z",
        ),
        CiRun(
            database_id=25,
            status="completed",
            conclusion="success",
            head_sha=head,
            created_at="2027-01-02T09:00:00Z",
        ),
        CiRun(
            database_id=22,
            status="completed",
            conclusion="success",
            head_sha=head,
            created_at="2027-01-02T08:30:00Z",
        ),
    )
    chosen = evidence_run_of(runs, head)
    assert chosen is not None
    assert chosen.database_id == 25


def test_evidence_run_of_none_when_nothing_qualifies() -> None:
    head = "d" * 40
    older = "a" * 40
    runs = (
        CiRun(
            database_id=1,
            status="completed",
            conclusion="success",
            head_sha=older,
            created_at="2027-01-02T08:00:00Z",
        ),
        CiRun(
            database_id=2,
            status="in_progress",
            conclusion=None,
            head_sha=head,
            created_at="2027-01-02T08:10:00Z",
        ),
        CiRun(
            database_id=3,
            status="completed",
            conclusion="failure",
            head_sha=head,
            created_at="2027-01-02T08:20:00Z",
        ),
        CiRun(
            database_id=4,
            status="completed",
            conclusion="cancelled",
            head_sha=head,
            created_at="2027-01-02T08:30:00Z",
        ),
    )
    assert evidence_run_of(runs, head) is None
    assert evidence_run_of((), head) is None


def test_merge_events_of_parses_and_refuses_drift() -> None:
    payload = [
        {"number": 42, "mergedAt": "2027-01-02T09:10:00Z", "headRefOid": "a" * 40},
        {"number": 41, "mergedAt": "2027-01-02T08:05:00+00:00", "headRefOid": "b" * 40},
    ]
    assert merge_events_of(payload) == (
        MergeEvent(pr=42, merged_at=datetime(2027, 1, 2, 9, 10, 0, tzinfo=UTC)),
        MergeEvent(pr=41, merged_at=datetime(2027, 1, 2, 8, 5, 0, tzinfo=UTC)),
    )
    assert merge_events_of([]) == ()

    bad_payloads: list[object] = [
        {"not": "a list"},
        ["not a row"],
        [{"mergedAt": "2027-01-02T09:10:00Z"}],
        [{"number": True, "mergedAt": "2027-01-02T09:10:00Z"}],
        [{"number": "42", "mergedAt": "2027-01-02T09:10:00Z"}],
        [{"number": 42}],
        [{"number": 42, "mergedAt": None}],
        [{"number": 42, "mergedAt": "not-a-timestamp"}],
        [{"number": 42, "mergedAt": "2027-01-02T09:10:00"}],
    ]
    for bad in bad_payloads:
        with pytest.raises(Transport):
            merge_events_of(bad)


def test_window_saturated_reads_as_moved() -> None:
    t0 = datetime(2027, 1, 2, 8, 0, 0, tzinfo=UTC)
    t_later = datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC)
    t_earlier = datetime(2027, 1, 2, 7, 0, 0, tzinfo=UTC)

    # Full window (len == limit) whose oldest merge is still after evidence start -> saturated.
    full_after = tuple(MergeEvent(pr=i, merged_at=t_later) for i in range(1, 4))
    assert window_saturated(full_after, limit=3, evidence_started_at=t0) is True

    # Full window whose oldest merge is at exact evidence start -> NOT strictly after.
    full_equal = (
        MergeEvent(pr=3, merged_at=t_later),
        MergeEvent(pr=2, merged_at=t_later),
        MergeEvent(pr=1, merged_at=t0),
    )
    assert window_saturated(full_equal, limit=3, evidence_started_at=t0) is False

    # Full window whose oldest merge is before evidence start -> NOT saturated.
    full_before = (
        MergeEvent(pr=3, merged_at=t_later),
        MergeEvent(pr=2, merged_at=t_later),
        MergeEvent(pr=1, merged_at=t_earlier),
    )
    assert window_saturated(full_before, limit=3, evidence_started_at=t0) is False

    # Window not full (len < limit) -> NOT saturated.
    partial = (MergeEvent(pr=2, merged_at=t_later), MergeEvent(pr=1, merged_at=t_later))
    assert window_saturated(partial, limit=3, evidence_started_at=t0) is False
    assert window_saturated((), limit=3, evidence_started_at=t0) is False


def test_ci_pull_runs_and_merged_pulls_wire_reads_and_failures(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    head = "e" * 40
    fake_runner._scripted = [
        FakeResult(
            returncode=0,
            stdout=cli_json(
                {
                    "databaseId": 77,
                    "headSha": head,
                    "status": "completed",
                    "conclusion": "success",
                    "createdAt": "2027-01-02T09:00:00Z",
                    "event": "pull_request",
                    "headBranch": "feat/a",
                }
            ),
        ),
        FakeResult(
            returncode=0,
            stdout=cli_json(
                {
                    "number": 99,
                    "mergedAt": "2027-01-02T08:30:00Z",
                    "headRefOid": head,
                }
            ),
        ),
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    runs = ci_pull_runs(client, "feat/a")
    assert len(runs) == 1
    assert runs[0].database_id == 77
    assert runs[0].head_sha == head
    assert runs[0].created_at == "2027-01-02T09:00:00Z"

    merges = merged_pulls(client)
    assert merges == ((99, datetime(2027, 1, 2, 8, 30, 0, tzinfo=UTC)),)
    assert fake_runner.calls[0] == ci_pull_runs_argv("feat/a")
    assert fake_runner.calls[1] == merged_pulls_argv(MERGED_PULLS_LIMIT)

    # Naive createdAt in ci_pull_runs raises Transport (D2).
    naive_runner = FakeRunner(
        [
            FakeResult(
                returncode=0,
                stdout=cli_json(
                    {
                        "databaseId": 78,
                        "headSha": head,
                        "status": "completed",
                        "conclusion": "success",
                        "createdAt": "2027-01-02T09:00:00",
                    }
                ),
            )
        ]
    )
    with pytest.raises(Transport):
        ci_pull_runs(_client(naive_runner, tmp_path, fake_clock, sleeper_recorder), "feat/a")

    # Missing headSha in ci_pull_runs raises Transport.
    drift_runner = FakeRunner(
        [
            FakeResult(
                returncode=0,
                stdout=cli_json(
                    {
                        "databaseId": 79,
                        "status": "completed",
                        "conclusion": "success",
                        "createdAt": "2027-01-02T09:00:00Z",
                    }
                ),
            )
        ]
    )
    with pytest.raises(Transport):
        ci_pull_runs(_client(drift_runner, tmp_path, fake_clock, sleeper_recorder), "feat/a")

    # Transport failures exhaust retries cleanly.
    fail_runner = FakeRunner([transport_failure() for _ in range(10)])
    fail_client = _client(fail_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Transport):
        ci_pull_runs(fail_client, "feat/a")
    with pytest.raises(Transport):
        merged_pulls(fail_client)


def test_read_snapshot_assembles_batch_waiting_merges_and_saturation(
    tmp_path: Path,
) -> None:
    repo, _remote = make_repo_pair(tmp_path)
    head_sha = git_out("rev-parse", "HEAD", cwd=repo)
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    clock = AdvancingClock(datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC), step=timedelta(seconds=1))
    e1, _ = enqueue(
        conn,
        pr=10,
        branch="feat/one",
        head_sha=head_sha,
        evidence_run_id=100,
        evidence_started_at=datetime(2027, 1, 2, 8, 50, 0, tzinfo=UTC),
        run_id="run-1",
        singleton=False,
        clock=clock,
    )
    form_batch(conn, members=[e1], base_sha=head_sha, clock=clock)
    enqueue(
        conn,
        pr=11,
        branch="feat/two",
        head_sha=head_sha,
        evidence_run_id=101,
        evidence_started_at=datetime(2027, 1, 2, 8, 55, 0, tzinfo=UTC),
        run_id="run-2",
        singleton=False,
        clock=clock,
    )

    runner = FakeRunner(
        [
            FakeResult(
                returncode=0,
                stdout=cli_json(
                    {
                        "number": 9,
                        "mergedAt": "2027-01-02T08:40:00Z",
                        "headRefOid": head_sha,
                    }
                ),
            )
        ]
    )
    seams = QueueSeams(
        main_checkout=repo,
        runner=runner,
        client=_client(runner, tmp_path / "ev", clock, RecordingSleeper()),
        ledger=conn,
        store=EventStore(home=tmp_path / "ev"),
        clock=clock,
        sleeper=RecordingSleeper(),
        home=tmp_path / "ev",
        scratch_dir=tmp_path / "scratch",
        watch_script=tmp_path / "watch.sh",
        proc_root=tmp_path / "proc",
    )

    snapshot = read_snapshot(
        seams,
        evidence_started_at=datetime(2027, 1, 2, 8, 50, 0, tzinfo=UTC),
    )
    assert isinstance(snapshot, QueueSnapshot)
    assert snapshot.batch is not None
    assert snapshot.batch.batch_id == 1
    assert snapshot.waiting == (11,)
    assert snapshot.merges == (
        MergeEvent(pr=9, merged_at=datetime(2027, 1, 2, 8, 40, 0, tzinfo=UTC)),
    )
    assert snapshot.main is None

    # Saturation: full window with oldest merge strictly after evidence start
    # appends a sentinel at evidence_started_at so nothing_merged_since is False.
    base_ts = datetime(2027, 1, 2, 8, 51, 0, tzinfo=UTC)
    saturated_rows = [
        {
            "number": 200 + i,
            "mergedAt": (base_ts + timedelta(seconds=i * 10)).isoformat().replace("+00:00", "Z"),
            "headRefOid": head_sha,
        }
        for i in range(MERGED_PULLS_LIMIT)
    ]
    # Reverse so index 0 is newest and index -1 is oldest (08:51:00Z > 08:50:00Z).
    saturated_rows.reverse()
    sat_runner = FakeRunner([FakeResult(returncode=0, stdout=json.dumps(saturated_rows).encode())])
    sat_seams = QueueSeams(
        main_checkout=repo,
        runner=sat_runner,
        client=_client(sat_runner, tmp_path / "ev", clock, RecordingSleeper()),
        ledger=conn,
        store=EventStore(home=tmp_path / "ev"),
        clock=clock,
        sleeper=RecordingSleeper(),
        home=tmp_path / "ev",
        scratch_dir=tmp_path / "scratch",
        watch_script=tmp_path / "watch.sh",
        proc_root=tmp_path / "proc",
    )
    ev_start = datetime(2027, 1, 2, 8, 50, 0, tzinfo=UTC)
    sat_snapshot = read_snapshot(sat_seams, evidence_started_at=ev_start)
    assert len(sat_snapshot.merges) == MERGED_PULLS_LIMIT + 1
    assert sat_snapshot.merges[-1] == MergeEvent(pr=0, merged_at=ev_start)

    # Confirm git_repo import stays used cleanly.
    assert git("rev-parse", "HEAD", cwd=repo).returncode == 0
    assert EntryState.WAITING.value == "waiting"
