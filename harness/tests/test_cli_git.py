"""The chunk-10 git verb: routing, envelope, exit codes, the golden table.

Every test scripts a :class:`FakeRunner` through ``main()``; the seams
carry the injected clock. The exit codes are the contract's: 0 happy,
1 pair-failure (red), 3 refusal, 4 usage, 5 conflict/tooling.
"""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper

from harness.cli import Seams, main
from harness.clock import FrozenClock
from harness.runner import FakeResult, FakeRunner

_FROZEN = FrozenClock(datetime(2026, 1, 1, tzinfo=UTC))
_SHA_PRE = "e" * 40
_SHA_NEW = "f" * 40
_LANDED = "c" * 40


def _seams(runner: FakeRunner, tmp_path: Path) -> Seams:
    return Seams(
        runner=runner,
        env={"HARNESS_HOME": str(tmp_path / "home")},
        isatty=False,
        clock=_FROZEN,
        sleeper=RecordingSleeper(),
    )


def _run(
    argv: list[str], runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> tuple[int, dict[str, object]]:
    code = main(argv, seams=_seams(runner, tmp_path))
    out = capsys.readouterr().out
    return code, json.loads(out) if out.strip() else {}


def _happy_scripted(fmt_returncode: int = 0) -> FakeRunner:
    """The dance's full child table, scripted green end to end (or up
    to a red fmt leg for the pair-failure variant)."""
    return FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"stack-b\n"),  # on-branch guard
            FakeResult(returncode=0),  # clean-tree guard
            FakeResult(returncode=0),  # fetch
            FakeResult(returncode=0),  # landed-tip guard
            FakeResult(returncode=0, stdout=f"{_SHA_PRE}\n".encode()),  # pre-head
            FakeResult(returncode=0),  # the rebase
            FakeResult(returncode=0, stdout=f"{_SHA_NEW}\n".encode()),  # post-head
            FakeResult(returncode=0, stdout=b"4\n"),  # count pre
            FakeResult(returncode=0, stdout=b"2\n"),  # count new
            FakeResult(returncode=fmt_returncode),  # fmt
            FakeResult(returncode=0),  # gated clippy
            FakeResult(returncode=0),  # push
        ]
    )


def test_git_rebase_stack_envelope_and_exit_codes(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    argv = [
        "--json",
        "git",
        "rebase-stack",
        "--landed",
        _LANDED,
        "--branch",
        "stack-b",
        "--worktree",
        str(tmp_path / "wt"),
    ]
    code, document = _run(argv, _happy_scripted(), tmp_path, capsys)
    assert code == 0
    assert document["schema"] == "harness/git/rebase-stack"
    assert document["v"] == 1
    assert document["outcome"] == "RebaseOutcome"
    assert document["branch"] == "stack-b"
    assert document["landed_tip"] == _LANDED
    assert document["pre_head"] == _SHA_PRE
    assert document["head"] == _SHA_NEW
    assert document["rewritten"] is True
    assert document["dropped"] == 2
    assert document["verified"] is True
    assert document["pushed"] is True
    assert document["failed_stage"] is None

    # Refusal variant: the worktree sits on main → exit 3.
    not_on_branch = FakeRunner([FakeResult(returncode=0, stdout=b"main\n")])
    code, document = _run(argv, not_on_branch, tmp_path, capsys)
    assert code == 3
    refused = document["error"]
    assert isinstance(refused, dict)
    assert refused["kind"] == "Refused"

    # Conflict variant: the rebase fails, the abort restores → exit 5.
    conflict = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"stack-b\n"),
            FakeResult(returncode=0),
            FakeResult(returncode=0),
            FakeResult(returncode=0),
            FakeResult(returncode=0, stdout=f"{_SHA_PRE}\n".encode()),
            FakeResult(returncode=1),  # the conflicted rebase
            FakeResult(returncode=0),  # the abort
            FakeResult(returncode=0, stdout=f"{_SHA_PRE}\n".encode()),  # restored
        ]
    )
    code, document = _run(argv, conflict, tmp_path, capsys)
    assert code == 5
    conflicted = document["error"]
    assert isinstance(conflicted, dict)
    assert conflicted["kind"] == "RebaseConflict"

    # Missing --landed is usage → exit 4 (its error document is captured
    # and discarded so the next _run reads only its own output).
    assert (
        main(
            ["--json", "git", "rebase-stack", "--branch", "stack-b"],
            seams=_seams(_happy_scripted(), tmp_path),
        )
        == 4
    )
    capsys.readouterr()

    # Pair failure (fmt red) → exit 1, the contract's red slot.
    code, document = _run(argv, _happy_scripted(fmt_returncode=1), tmp_path, capsys)
    assert code == 1
    assert document["failed_stage"] == "fmt"
    assert document["pushed"] is False


def test_git_rebase_stack_human_table_matches_golden(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    goldens = Path(__file__).resolve().parent / "goldens"
    code = main(
        [
            "git",
            "rebase-stack",
            "--landed",
            _LANDED,
            "--branch",
            "stack-b",
            "--worktree",
            str(tmp_path / "wt"),
        ],
        seams=_seams(_happy_scripted(), tmp_path),
    )
    assert code == 0
    assert capsys.readouterr().out == (goldens / "git_rebase_stack_table.txt").read_text(
        encoding="utf-8"
    )
