"""The chunk-3 CLI verbs: routing, envelopes, exit codes (stage-1 plan
B8). The seams point HARNESS_HOME into tmp_path, the clock is frozen,
and the gh fake is scripted — the store is the real throwaway file."""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import api_ok, comments_json, issue_rest_json, transport_failure
from fixtures.sync_rows import full_dump, sync_row

from harness.cli import Seams, main
from harness.clock import FrozenClock
from harness.config import issues_db_path
from harness.errors import Tooling
from harness.gh.issues import Issue
from harness.issues import store as issues_store
from harness.issues.outbox import enqueue, list_entries
from harness.runner import FakeResult, FakeRunner

_FROZEN = FrozenClock(datetime(2026, 1, 1, 12, 0, 0, tzinfo=UTC))
_INSTANT = _FROZEN.now().isoformat()

_BACKLOG = ("backlog", "bug", "p2", "effort:low", "scope:existing")


def _seams(runner: FakeRunner, tmp_path: Path, sleeper: RecordingSleeper | None = None) -> Seams:
    return Seams(
        runner=runner,
        env={"HARNESS_HOME": str(tmp_path)},
        isatty=False,
        clock=_FROZEN,
        sleeper=sleeper if sleeper is not None else RecordingSleeper(),
    )


def _run(
    argv: list[str],
    runner: FakeRunner,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    sleeper: RecordingSleeper | None = None,
) -> tuple[int, dict[str, object]]:
    code = main(argv, seams=_seams(runner, tmp_path, sleeper))
    out = capsys.readouterr().out
    return code, json.loads(out) if out.strip() else {}


def _sub(document: dict[str, object], key: str) -> dict[str, object]:
    value = document[key]
    assert isinstance(value, dict)
    return value


def _script(runner: FakeRunner, results: list[FakeResult]) -> None:
    """Re-script a reused runner from its first result (assigning
    ``_scripted`` alone would leave the consumed cursor in place)."""
    runner._scripted = list(results)
    runner._cursor = 0


# --- the FakeRunner re-script seam (#2413) ---


def test_fake_runner_replay_serves_a_fresh_script_from_a_consumed_runner() -> None:
    # Consumed is observed through the seam's own ran-dry raise, never
    # by reading the cursor; the fresh script is then served in order
    # and runs dry on its own end.
    runner = FakeRunner([FakeResult(stdout=b"old")])
    assert runner.run(["1"]).stdout == b"old"
    with pytest.raises(Tooling):
        runner.run(["2"])
    runner.replay([FakeResult(stdout=b"a"), FakeResult(stdout=b"b")])
    first = runner.run(["3"])
    second = runner.run(["4"])
    assert (first.argv, first.stdout) == (("3",), b"a")
    assert (second.argv, second.stdout) == (("4",), b"b")
    with pytest.raises(Tooling):
        runner.run(["5"])


def test_fake_runner_replay_keeps_the_call_record() -> None:
    # The record is the observation (exactly-once pins read it across
    # phases): re-scripting changes what happens next, never what happened.
    runner = FakeRunner([FakeResult(stdout=b"1"), FakeResult(stdout=b"2")])
    runner.run(["one"])
    runner.run(["two"])
    runner.replay([FakeResult(stdout=b"3")])
    runner.run(["three"])
    assert runner.calls == [["one"], ["two"], ["three"]]
    assert runner.cwds == [None, None, None]


def _items(document: dict[str, object], key: str) -> list[dict[str, object]]:
    value = document[key]
    assert isinstance(value, list)
    return [entry for entry in value if isinstance(entry, dict)]


def _seed(tmp_path: Path, *issues: Issue) -> None:
    conn = issues_store.connect(issues_db_path({"HARNESS_HOME": str(tmp_path)}))
    issues_store.migrate(conn)
    issues_store.upsert_issues(conn, issues, fetched_at=_INSTANT)
    conn.close()


def _cached(number: int, *, title: str, labels: tuple[str, ...] = (), state: str = "OPEN") -> Issue:
    return Issue(
        number=number,
        title=title,
        state=state,
        created_at="2026-01-01T00:00:00Z",
        updated_at="2026-01-02T00:00:00Z",
        labels=labels,
        body=f"body of {number}",
    )


# --- issue sync ---


def test_issue_sync_json_envelope_and_mode(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    fake_runner._scripted = [full_dump(sync_row(number=1, title="one"))]
    code, document = _run(["--json", "issue", "sync"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert document["schema"] == "harness/issue/sync"
    assert document["v"] == 1
    assert document["mode"] == "full"
    assert document["upserted"] == 1
    assert document["fetched_at"] == _INSTANT
    assert document["cursor_after"] == "2026-01-02T00:00:00Z"


def test_issue_sync_cli_full_then_incremental(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    fake_runner._scripted = [
        full_dump(sync_row(number=1, title="one")),
        full_dump(sync_row(number=1, title="one")),
    ]
    code, first = _run(["--json", "issue", "sync"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert first["mode"] == "full"
    code, second = _run(["--json", "issue", "sync"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert second["mode"] == "incremental"
    search = fake_runner.calls[1][fake_runner.calls[1].index("--search") + 1]
    assert search == "updated:>=2026-01-02T00:00:00Z"  # the cursor qualifier


# --- issue show ---


def test_issue_show_reads_store_without_gh(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _seed(tmp_path, _cached(42, title="cached"))
    code, document = _run(["--json", "issue", "show", "42"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert document["fetched_at"] == _INSTANT
    assert _sub(document, "issue")["title"] == "cached"
    assert fake_runner.calls == []


def test_issue_show_refresh_runs_sync_first(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    fake_runner._scripted = [full_dump(sync_row(number=42, title="fresh from gh", body="b42"))]
    code, document = _run(
        ["--json", "issue", "show", "42", "--refresh"], fake_runner, tmp_path, capsys
    )
    assert code == 0
    assert _sub(document, "issue")["title"] == "fresh from gh"
    assert document["fetched_at"] == _INSTANT  # the sync restamped it
    assert len(fake_runner.calls) == 1  # the dump; the row read touches nothing


def test_issue_show_uncached_is_exit_three(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    code, document = _run(["--json", "issue", "show", "404"], fake_runner, tmp_path, capsys)
    assert code == 3
    assert _sub(document, "error")["kind"] == "NotCached"
    assert fake_runner.calls == []


# --- issue search ---


def test_issue_search_searches_the_store(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _seed(tmp_path, _cached(7, title="worktree plan"), _cached(9, title="unrelated"))
    code, document = _run(["--json", "issue", "search", "worktree"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert document["schema"] == "harness/issue/search"
    assert document["count"] == 1
    assert _items(document, "issues")[0]["number"] == 7
    assert document["fetched_at"] == _INSTANT
    assert fake_runner.calls == []
    # An empty result is data, not a failure.
    code, document = _run(
        ["--json", "issue", "search", "nothing-matches"], fake_runner, tmp_path, capsys
    )
    assert code == 0
    assert document["count"] == 0
    assert document["fetched_at"] is None


# --- issue rank ---


def test_issue_rank_envelope_top_and_tiers(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _seed(
        tmp_path,
        _cached(1, title="plain", labels=_BACKLOG),
        _cached(2, title="blocked", labels=(*_BACKLOG, "blocked-upstream")),
        _cached(3, title="flaky", labels=("flaky-test", "watchlist", "testing")),
        _cached(4, title="closed", labels=_BACKLOG, state="CLOSED"),
    )
    code, document = _run(["--json", "issue", "rank"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert document["schema"] == "harness/issue/rank"
    assert document["now"] == _INSTANT
    entries = _items(document, "entries")
    assert [entry["number"] for entry in entries] == [1, 2, 3]  # closed excluded; tier order
    by_number = {entry["number"]: entry for entry in entries}
    assert by_number[1]["tier"] == "actionable"
    assert by_number[2]["tier"] == "blocked_upstream"
    assert by_number[2]["due"] is True
    assert by_number[3]["tier"] == "needs_triage"
    code, document = _run(["--json", "issue", "rank", "--top", "1"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert [_items(document, "entries")[0]["number"]] == [1]  # --top truncates after the sort


# --- issue due ---


def test_issue_due_envelope_and_now_flag(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _seed(
        tmp_path,
        _cached(2, title="blocked", labels=(*_BACKLOG, "blocked-upstream")),
        _cached(3, title="plain", labels=_BACKLOG),
    )
    code, document = _run(["--json", "issue", "due"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert document["schema"] == "harness/issue/due"
    entries = _items(document, "entries")
    assert [entry["number"] for entry in entries] == [2]
    assert entries[0]["reason"] == "unsnoozed_blocked_upstream"
    assert fake_runner.calls == []


def test_issue_due_bad_now_is_usage(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    code, document = _run(
        ["--json", "issue", "due", "--now", "not-a-date"], fake_runner, tmp_path, capsys
    )
    assert code == 4
    assert _sub(document, "error")["kind"] == "Usage"
    assert fake_runner.calls == []


# --- issue snooze / look ---


def test_issue_snooze_and_look_route_to_store(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _seed(tmp_path, _cached(7, title="target", labels=_BACKLOG))
    code, document = _run(
        ["--json", "issue", "snooze", "7", "--until", "+30d", "--reason", "later"],
        fake_runner,
        tmp_path,
        capsys,
    )
    assert code == 0
    assert document["schema"] == "harness/issue/snooze"
    enrichment = _sub(document, "enrichment")
    assert enrichment["next_look_at"] == "2026-01-31T12:00:00+00:00"
    assert enrichment["upstream_note"] == "later"
    code, document = _run(
        ["--json", "issue", "look", "7", "--found", "checked upstream"],
        fake_runner,
        tmp_path,
        capsys,
    )
    assert code == 0
    assert document["schema"] == "harness/issue/look"
    enrichment = _sub(document, "enrichment")
    assert enrichment["upstream_last_checked_at"] == _INSTANT
    assert enrichment["next_look_at"] == "2026-01-31T12:00:00+00:00"  # 30 d from the frozen now
    assert enrichment["upstream_note"] == "checked upstream"
    assert fake_runner.calls == []


def test_issue_snooze_bad_until_is_usage(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _seed(tmp_path, _cached(7, title="target", labels=_BACKLOG))
    code, document = _run(
        ["--json", "issue", "snooze", "7", "--until", "someday"], fake_runner, tmp_path, capsys
    )
    assert code == 4
    assert _sub(document, "error")["kind"] == "Usage"


# --- issue outbox ---


def test_issue_outbox_list_envelope(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    conn = issues_store.connect(issues_db_path({"HARNESS_HOME": str(tmp_path)}))
    issues_store.migrate(conn)
    enqueue(conn, verb="issue_comment", number=7, payload={"body": "x"}, clock=_FROZEN)
    conn.close()
    code, document = _run(["--json", "issue", "outbox-list"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert document["schema"] == "harness/issue/outbox-list"
    entries = _items(document, "entries")
    assert len(entries) == 1
    assert entries[0]["verb"] == "issue_comment"
    assert entries[0]["state"] == "pending"


def _queue_one_via_failure(
    runner: FakeRunner,
    tmp_path: Path,
    sleeper: RecordingSleeper,
    capsys: pytest.CaptureFixture[str],
    body: str = "a note",
) -> None:
    _script(
        runner,
        [
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
            api_ok(comments_json()),
            api_ok(comments_json()),
            *([transport_failure()] * 5),
        ],
    )
    path = tmp_path / f"body-{abs(hash(body))}.md"
    path.write_text(body, encoding="utf-8")
    code = main(
        ["--json", "issue", "comment", "7", "--body-file", str(path)],
        seams=_seams(runner, tmp_path, sleeper),
    )
    capsys.readouterr()  # drain the queueing verb's own document
    assert code == 3


def test_issue_outbox_retry_exit_codes(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    sleeper = RecordingSleeper()
    _queue_one_via_failure(fake_runner, tmp_path, sleeper, capsys)
    _script(
        fake_runner,
        [
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 9, "html_url": "u9"}).encode()),
        ],
    )
    code, document = _run(["--json", "issue", "outbox-retry"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert document["schema"] == "harness/issue/outbox-retry"
    assert document["resolved"] == 1
    assert document["failed"] == 0
    # A failing replay is exit 5 (could-not-complete), still typed. A
    # distinct body: the sent row's key would only return the landed row.
    _queue_one_via_failure(fake_runner, tmp_path, sleeper, capsys, body="another note")
    _script(fake_runner, [transport_failure()] * 5)
    code, document = _run(
        ["--json", "issue", "outbox-retry"], fake_runner, tmp_path, capsys, sleeper
    )
    assert code == 5
    assert document["failed"] == 1


def test_acting_close_queues_on_transport_exit_three(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    evidence = tmp_path / "ev.md"
    evidence.write_text("the evidence", encoding="utf-8")
    _script(
        fake_runner,
        [
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
            api_ok(comments_json()),
            api_ok(comments_json()),
            *([transport_failure()] * 5),
        ],
    )
    code, document = _run(
        [
            "--json",
            "issue",
            "close",
            "7",
            "--evidence-file",
            str(evidence),
        ],
        fake_runner,
        tmp_path,
        capsys,
        RecordingSleeper(),
    )
    assert code == 3
    error = _sub(document, "error")
    assert error["kind"] == "Queued"
    outbox_id = error["outbox_id"]
    assert isinstance(outbox_id, int)
    conn = issues_store.connect(issues_db_path({"HARNESS_HOME": str(tmp_path)}))
    entries = list_entries(conn)
    conn.close()
    assert len([entry for entry in entries if entry.state == "pending"]) == 1
