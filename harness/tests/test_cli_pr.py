"""The ``pr`` verbs' CLI routing (D16): envelopes, exit codes and the
error documents ride through; the behaviours live in the library tests
above this layer. Assertions are on the JSON envelope structure and the
contract exit codes only.
"""

import json
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import (
    api_ok,
    cli_json,
    pr_view_object,
    ruleset_detail_json,
    ruleset_list_json,
    ruleset_list_row,
)
from fixtures.pr_watch_json import check_row, excerpt_row, status_document

from harness.cli import Seams, main
from harness.clock import Clock
from harness.pr.merge import ChecksFailing
from harness.runner import FakeResult, FakeRunner

_MEASURED = ("Code Quality & Linting", "Test Execution")
_HEAD = "b" * 40
_ACTIONS_URL = "https://github.com/D4id4los/taskboard/actions/runs/77/job/1234"


def _seams(
    runner: FakeRunner,
    tmp_path: Path,
    clock: Clock,
    sleeper: RecordingSleeper,
) -> Seams:
    return Seams(
        runner=runner,
        env={"HARNESS_HOME": str(tmp_path)},
        isatty=False,
        clock=clock,
        sleeper=sleeper,
    )


def _status_document_bytes() -> bytes:
    return status_document(head_ref_oid=_HEAD)


def _all_green_checks() -> tuple[dict[str, object], ...]:
    return tuple(check_row(check_class="PASS", name=name) for name in _MEASURED)


def test_pr_status_envelope_and_exit_ride_through(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
    capsys: pytest.CaptureFixture[str],
) -> None:
    for child_exit in (0, 1, 2, 3):
        runner = FakeRunner(
            [
                FakeResult(returncode=0, stdout=b"/wt\n"),
                FakeResult(returncode=child_exit, stdout=_status_document_bytes()),
            ]
        )
        code = main(
            ["--json", "pr", "status", "5"],
            seams=_seams(runner, tmp_path, fake_clock, sleeper_recorder),
        )
        document = json.loads(capsys.readouterr().out)
        assert document["schema"] == "harness/pr/status"
        assert document["v"] == 1
        assert code == child_exit


def test_pr_wait_envelope_outcome(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
    capsys: pytest.CaptureFixture[str],
) -> None:
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=b"12:00:00 2 pass, 0 pending, 0 fail\n"),
        FakeResult(returncode=0, stdout=_status_document_bytes()),
    ]
    code = main(
        ["--json", "pr", "wait", "5"],
        seams=_seams(fake_runner, tmp_path, fake_clock, sleeper_recorder),
    )
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/pr/wait"
    assert document["v"] == 1
    assert document["outcome"] == "Green"
    assert code == 0


def test_pr_merge_refusal_exit_3_document(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
    capsys: pytest.CaptureFixture[str],
) -> None:
    document = status_document(
        state="OPEN",
        head_ref_oid=_HEAD,
        checks=(*_all_green_checks(), check_row(check_class="FAIL", name="CI Test")),
        failed_excerpts=(excerpt_row(name="CI Test"),),
    )
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=document),
        FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
        FakeResult(
            returncode=0,
            # The main-CI listing (2027-01-01 plan §5.3) — green here:
            # the snapshot read precedes the guards, so even a
            # ChecksFailing refusal consumes it.
            stdout=cli_json({"databaseId": 4100, "status": "completed", "conclusion": "success"}),
        ),
    ]
    code = main(
        ["--json", "pr", "merge", "5", "--verified-sha", _HEAD],
        seams=_seams(fake_runner, tmp_path, fake_clock, sleeper_recorder),
    )
    document_out = json.loads(capsys.readouterr().out)
    assert document_out["schema"] == "harness/pr/merge"
    assert document_out["error"]["kind"] == "ChecksFailing"
    assert document_out["error"]["checks"] == ["CI Test"]
    assert code == 3
    # The typed error is the library variant (detail rides the document).
    error = ChecksFailing(("CI Test",))
    assert document_out["error"]["checks"] == error.detail()["checks"]


def test_pr_open_envelope(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
    capsys: pytest.CaptureFixture[str],
) -> None:
    body = tmp_path / "body.md"
    body.write_text("body", encoding="utf-8")
    fake_runner._scripted = [
        # pr open never resolves the script path, so the branch read is
        # the first runner call of this verb.
        FakeResult(returncode=0, stdout=b"feat/branch\n"),
        FakeResult(returncode=0, stdout=b"[]"),
        FakeResult(returncode=0),
        FakeResult(returncode=0),
        FakeResult(
            returncode=0,
            stdout=b'[{"number": 12, "url": "https://github.com/D4id4los/taskboard/pull/12"}]',
        ),
    ]
    code = main(
        [
            "--json",
            "pr",
            "open",
            "--worktree",
            "/wt",
            "--title",
            "t",
            "--body-file",
            str(body),
        ],
        seams=_seams(fake_runner, tmp_path, fake_clock, sleeper_recorder),
    )
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/pr/open"
    assert document["outcome"] == "OpenedPr"
    assert document["number"] == 12
    assert code == 0


def test_pr_bundle_envelope_paths(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
    capsys: pytest.CaptureFixture[str],
) -> None:
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(
            returncode=1,
            stdout=status_document(
                head_ref_oid=_HEAD,
                checks=(check_row(check_class="FAIL", name="CI Test", url=_ACTIONS_URL),),
                failed_excerpts=(excerpt_row(name="CI Test"),),
            ),
        ),
        FakeResult(
            returncode=0,
            stdout=pr_view_object(
                commits=[], changedFiles=1, additions=2, deletions=3, baseRefOid="d" * 40
            ),
        ),
        FakeResult(returncode=0, stdout=b"log line\n"),
    ]
    code = main(
        ["--json", "pr", "bundle", "5"],
        seams=_seams(fake_runner, tmp_path, fake_clock, sleeper_recorder),
    )
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/pr/bundle"
    assert document["bundle_path"].startswith(str(tmp_path))
    assert document["failed"][0]["full_log_path"] is not None
    assert Path(document["bundle_path"]).exists()
    assert Path(document["failed"][0]["full_log_path"]).exists()
    assert code == 0


def test_pr_watch_merge_envelope(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
    capsys: pytest.CaptureFixture[str],
) -> None:
    fake_runner._scripted = [
        FakeResult(
            returncode=0,
            stdout=pr_view_object(state="MERGED", mergeCommit={"oid": "f" * 40}),
        ),
    ]
    code = main(
        ["--json", "pr", "watch-merge", "5"],
        seams=_seams(fake_runner, tmp_path, fake_clock, sleeper_recorder),
    )
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/pr/watch-merge"
    assert document["merged"] is True
    assert document["merge_commit_sha"] == "f" * 40
    assert code == 0


def test_pr_rebase_conflict_exit_5(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
    capsys: pytest.CaptureFixture[str],
) -> None:
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=5),
    ]
    code = main(
        ["--json", "pr", "rebase", "5", "/wt-branch"],
        seams=_seams(fake_runner, tmp_path, fake_clock, sleeper_recorder),
    )
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/pr/rebase"
    assert document["error"]["kind"] == "RebaseConflict"
    assert code == 5


def test_pr_merge_missing_verified_sha_is_usage(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
    capsys: pytest.CaptureFixture[str],
) -> None:
    code = main(
        ["--json", "pr", "merge", "5"],
        seams=_seams(fake_runner, tmp_path, fake_clock, sleeper_recorder),
    )
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/pr/merge"
    assert document["error"]["kind"] == "Usage"
    assert code == 4


def test_verified_sha_flag_required(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
    capsys: pytest.CaptureFixture[str],
) -> None:
    # The empty spelling is a misuse too (D11: no format validation, but
    # never an empty comparison basis).
    code = main(
        ["--json", "pr", "merge", "5", "--verified-sha", ""],
        seams=_seams(fake_runner, tmp_path, fake_clock, sleeper_recorder),
    )
    assert code == 4
    assert json.loads(capsys.readouterr().out)["error"]["kind"] == "Usage"


def test_pr_verb_table_covers_the_seven_verbs() -> None:
    from harness.cli import VERBS

    pr_verbs = {key for key in VERBS if key[0] == "pr"}
    assert pr_verbs == {
        ("pr", "status"),
        ("pr", "wait"),
        ("pr", "rebase"),
        ("pr", "open"),
        ("pr", "bundle"),
        ("pr", "watch-merge"),
        ("pr", "merge"),
    }
    schemas = {spec.schema for key, spec in VERBS.items() if key[0] == "pr"}
    assert schemas == {
        "harness/pr/status",
        "harness/pr/wait",
        "harness/pr/rebase",
        "harness/pr/open",
        "harness/pr/bundle",
        "harness/pr/watch-merge",
        "harness/pr/merge",
    }
