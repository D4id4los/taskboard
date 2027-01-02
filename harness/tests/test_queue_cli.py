"""The queue CLI verbs (stage-1 chunk-2 plan §9, §10's
test_queue_cli.py catalogue): the envelope, the exit codes, the golden
human table. ``queue status`` reads the ledger only — the intercept
scripts nothing and refuses loudly if any child ran."""

import json
import sqlite3
from datetime import UTC, datetime, timedelta
from pathlib import Path

import pytest
from fixtures.git_repo import git, git_out, make_repo_pair
from fixtures.intercept import InterceptRunner

from harness.cli import Seams, main
from harness.clock import FrozenClock
from harness.config import harness_home
from harness.dispatch.ledger import LEDGER_DB_NAME, connect, migrate
from harness.queue.report import queue_status_rows
from harness.queue.rows import QueueBatch, QueueEntry
from harness.queue.store import enqueue, form_batch
from harness.runner import FakeResult

_NOW = FrozenClock(datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC))
_GOLDENS = Path(__file__).resolve().parent / "goldens"
_SHA_BASE = "b" * 40


def _seams(tmp_path: Path) -> tuple[InterceptRunner, Seams]:
    runner = InterceptRunner()
    seams = Seams(
        runner=runner,
        env={"HARNESS_HOME": str(tmp_path / "harness-home")},
        isatty=False,
    )
    return runner, seams


def _ledger(seams: Seams) -> sqlite3.Connection:
    path = harness_home(seams.env) / LEDGER_DB_NAME
    conn = connect(path)
    migrate(conn)
    return conn


def _entry(conn: sqlite3.Connection, *, pr: int, sha: str = "a" * 40) -> QueueEntry:
    entry, _verdict = enqueue(
        conn,
        pr=pr,
        branch=f"feat/branch-{pr}",
        head_sha=sha,
        evidence_run_id=1,
        evidence_started_at=_NOW.now(),
        run_id=None,
        singleton=False,
        clock=_NOW,
    )
    return entry


def _full_queue(conn: sqlite3.Connection) -> QueueBatch:
    """One building batch (two members assigned), one waiting entry
    marked singleton, one ejected and one dropped entry — the full
    table's fixture, all stamps from the frozen clock."""
    members = [_entry(conn, pr=101), _entry(conn, pr=102)]
    _entry(conn, pr=103)  # the lone waiting row of the table
    conn.execute("UPDATE queue_entry SET singleton = 1 WHERE pr = 103")
    batch = form_batch(conn, members=members, base_sha=_SHA_BASE, clock=_NOW)
    conn.execute(
        "INSERT INTO queue_entry (pr, branch, head_sha, evidence_run_id, "
        "evidence_started_at, state, batch_id, position, run_id, attempts, singleton, "
        "eject_reason, eject_detail, enqueued_at, updated_at) "
        "VALUES (?, ?, ?, ?, ?, ?, NULL, NULL, NULL, 0, 0, ?, ?, ?, ?)",
        (
            201,
            "feat/conflicter",
            "c" * 40,
            1,
            _NOW.now().isoformat(),
            "ejected",
            "conflict",
            "cherry-pick of " + "c" * 40 + " conflicted",
            _NOW.now().isoformat(),
            _NOW.now().isoformat(),
        ),
    )
    earlier = _minutes_ago(1)
    conn.execute(
        "INSERT INTO queue_entry (pr, branch, head_sha, evidence_run_id, "
        "evidence_started_at, state, batch_id, position, run_id, attempts, singleton, "
        "eject_reason, eject_detail, enqueued_at, updated_at) "
        "VALUES (?, ?, ?, ?, ?, ?, NULL, NULL, NULL, 0, 0, NULL, ?, ?, ?)",
        (
            202,
            "feat/drifter",
            "d" * 40,
            1,
            earlier.isoformat(),
            "dropped",
            "head_moved_at_build",
            earlier.isoformat(),
            earlier.isoformat(),
        ),
    )
    return batch


def _minutes_ago(minutes: int) -> datetime:
    return _NOW.now() - timedelta(minutes=minutes)


def test_queue_status_envelope_and_golden(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    runner, seams = _seams(tmp_path)
    # The empty queue: exit 0, the JSON envelope, the header-only table.
    assert main(["--json", "queue", "status"], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/queue/status"
    assert document["v"] == 1
    assert document["in_flight"] is None
    assert document["waiting"] == []
    assert document["ejected"] == []
    # The empty queue renders the header only: no row of any kind.
    assert queue_status_rows(document) == ()
    assert main(["queue", "status"], seams=seams) == 0
    capsys.readouterr()

    # The full queue: the human table is the golden, byte-for-byte.
    conn = _ledger(seams)
    _full_queue(conn)
    conn.close()
    assert main(["queue", "status"], seams=seams) == 0
    out = capsys.readouterr().out
    assert out == (_GOLDENS / "queue_status_table.txt").read_text(encoding="utf-8")
    # No child ran anywhere: the verb is ledger-only (D12).
    assert runner.calls == []


def test_queue_status_json_projection(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    _runner, seams = _seams(tmp_path)
    conn = _ledger(seams)
    batch = _full_queue(conn)
    conn.close()
    assert main(["--json", "queue", "status"], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    in_flight = document["in_flight"]
    assert in_flight["batch_id"] == batch.batch_id
    assert in_flight["state"] == "building"
    assert in_flight["branch"] == f"queue/{batch.batch_id}"
    assert in_flight["base_sha"] == _SHA_BASE
    assert in_flight["pr"] is None
    assert in_flight["tips"] == []
    # The batch's members in position order (design §6: the in-flight
    # batch with its members in order).
    assert [(row["pr"], row["position"], row["state"]) for row in in_flight["members"]] == [
        (101, 1, "batched"),
        (102, 2, "batched"),
    ]
    # The waiting entries in readiness order, the ejected newest first
    # (the dropped drifter left earlier than the ejected conflicter).
    assert [row["pr"] for row in document["waiting"]] == [103]
    assert document["waiting"][0]["singleton"] is True
    assert [row["pr"] for row in document["ejected"]] == [201, 202]
    assert document["ejected"][0]["eject_reason"] == "conflict"
    assert document["ejected"][1]["eject_reason"] is None
    assert document["ejected"][1]["eject_detail"] == "head_moved_at_build"


# --- queue abort (D13) ---


def _abort_seams(tmp_path: Path) -> tuple[InterceptRunner, Seams]:
    """The abort world: the fixture pair is the main checkout (the
    guarded branch delete is real git); gh is scripted."""
    _upstream, main = make_repo_pair(tmp_path)
    runner = InterceptRunner()
    seams = Seams(
        runner=runner,
        env={"HARNESS_HOME": str(tmp_path / "harness-home")},
        isatty=False,
        main_checkout=main.resolve(),
    )
    return runner, seams


def _script_open_pr(runner: InterceptRunner) -> None:
    """The retire's gh children: the PR state read, then — for an OPEN
    PR — the closing comment and the close."""
    runner.script(
        "gh",
        [
            FakeResult(
                returncode=0,
                stdout=json.dumps(
                    {"number": 55, "title": "queue: #101 → main", "state": "OPEN"}
                ).encode(),
            ),
            FakeResult(returncode=0),
            FakeResult(returncode=0),
        ],
    )


def test_queue_abort_closes_the_pr_once_and_deletes_the_branch(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    runner, seams = _abort_seams(tmp_path)
    conn = _ledger(seams)
    batch = _full_queue(conn)
    conn.execute(
        "UPDATE queue_batch SET state = 'building', pr = 55 WHERE batch_id = ?", (batch.batch_id,)
    )
    conn.close()
    git("branch", f"queue/{batch.batch_id}", cwd=seams.main_checkout)
    _script_open_pr(runner)
    assert main(["--json", "queue", "abort", str(batch.batch_id)], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/queue/abort"
    assert document["v"] == 1
    assert document["batch_id"] == batch.batch_id
    assert document["closed_pr"] == 55
    # The members returned to waiting.
    conn = _ledger(seams)
    rows = conn.execute("SELECT pr, state FROM queue_entry WHERE pr IN (101, 102)").fetchall()
    conn.close()
    assert rows == [(101, "waiting"), (102, "waiting")]
    # Exactly one close naming the batch PR; the local branch is gone.
    closes = [c for c in runner.calls if c[:3] == ["gh", "pr", "close"]]
    assert closes == [
        ["gh", "pr", "close", "55", "--repo", "D4id4los/taskboard", "--delete-branch"]
    ]
    assert not [c for c in runner.calls if c[:3] == ["gh", "pr", "merge"]]
    assert git_out("branch", "--list", f"queue/{batch.batch_id}", cwd=seams.main_checkout) == ""
    # The PR was commented on first (chunk-3 plan D17): the body rides
    # --body-file, never argv, and names the members the abort returned.
    comments = [c for c in runner.calls if c[:3] == ["gh", "pr", "comment"]]
    assert len(comments) == 1
    assert comments[0][4:6] == ["--repo", "D4id4los/taskboard"]
    body = Path(comments[0][comments[0].index("--body-file") + 1]).read_text(encoding="utf-8")
    rows = [line for line in body.splitlines() if line.startswith("| ")]
    assert {int(line.split("|")[2].strip().lstrip("#")) for line in rows[1:]} == {101, 102}
    assert "queue abort" in body


def test_queue_abort_refuses_unknown_batch(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _runner, seams = _abort_seams(tmp_path)
    assert main(["--json", "queue", "abort", "9"], seams=seams) == 3
    document = json.loads(capsys.readouterr().out)
    assert document["error"]["kind"] == "NoSuchBatch"
    assert document["error"]["batch_id"] == 9
    assert _runner.calls == [["git", "rev-parse", "--show-toplevel"]]


def test_queue_abort_refuses_a_terminal_batch(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _runner, seams = _abort_seams(tmp_path)
    conn = _ledger(seams)
    batch = _full_queue(conn)
    conn.execute("UPDATE queue_batch SET state = 'landed' WHERE batch_id = ?", (batch.batch_id,))
    conn.close()
    assert main(["--json", "queue", "abort", str(batch.batch_id)], seams=seams) == 3
    document = json.loads(capsys.readouterr().out)
    assert document["error"]["kind"] == "BatchNotInFlight"
    assert document["error"]["state"] == "landed"
    assert _runner.calls == [["git", "rev-parse", "--show-toplevel"]]


def test_queue_abort_refuses_a_branch_without_the_queue_prefix(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _runner, seams = _abort_seams(tmp_path)
    conn = _ledger(seams)
    batch = _full_queue(conn)
    # A raw row whose branch lacks the prefix: the caller's misuse is
    # Usage (exit 4), refused before any child of the abort's own — the
    # one child that ran is the CLI wiring's script lookup, which
    # precedes the verb (the recorded D13 deviation).
    conn.execute(
        "UPDATE queue_batch SET state = 'building', branch = 'main', pr = 55 WHERE batch_id = ?",
        (batch.batch_id,),
    )
    conn.close()
    assert main(["--json", "queue", "abort", str(batch.batch_id)], seams=seams) == 4
    document = json.loads(capsys.readouterr().out)
    assert document["error"]["kind"] == "Usage"
    assert _runner.calls == [["git", "rev-parse", "--show-toplevel"]]


# --- queue run (stage-1 chunk-3 plan D16) ---


def test_queue_run_envelope_and_golden(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    runner, seams = _seams(tmp_path)
    # The empty queue: one poll finds nothing due — drained, exit 0.
    assert main(["--json", "queue", "run"], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/queue/run"
    assert document["v"] == 1
    assert document["once"] is False
    assert document["outcome"] == "drained"
    assert document["batch_id"] is None
    assert document["pr"] is None
    assert document["polls"] == 1
    assert document["reason"] is None
    # The empty queue's poll is ledger-only; the children that ran are
    # the CLI wiring's own lookups (this fixture injects no main
    # checkout, so both the checkout resolution and the script lookup
    # probe — the abort tests inject one and see a single probe).
    assert runner.calls == [["git", "rev-parse", "--show-toplevel"]] * 2
    # The human table is the golden, byte-for-byte.
    assert main(["queue", "run"], seams=seams) == 0
    out = capsys.readouterr().out
    assert out == (_GOLDENS / "queue_run_table.txt").read_text(encoding="utf-8")
