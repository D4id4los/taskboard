"""The commit verbs at the CLI layer: typed documents, exit codes, goldens.

The pure lints and the range enumerator have their own layers
(test_commitlint_lint.py, test_commitlint_range.py); this module pins
the verb wiring only — flag handling, payload documents, exit-code
mapping, the human table golden — and the range mode's document shape
(the B7 CLI assertions; the dispatch acceptance's commit-field pin).
"""

import json
from pathlib import Path
from typing import Any

import pytest
from fixtures.git_repo import commit_file, init_repo

from harness.cli import Seams, main
from harness.runner import FakeRunner, RealRunner

#: The range spelling the stage-3 verification and `dispatch verify` use.
_RANGE = "origin/main..HEAD"


def _seams(runner: FakeRunner | RealRunner | None = None) -> Seams:
    return Seams(
        runner=runner if runner is not None else FakeRunner([]),
        env={"HOME": "/home/operator"},
        isatty=False,
    )


def _run(
    argv: list[str], seams: Seams, capsys: pytest.CaptureFixture[str]
) -> tuple[int, dict[str, Any]]:
    code = main(argv, seams=seams)
    document: dict[str, Any] = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/commit/lint"
    assert document["v"] == 1
    return code, document


def _message_file(tmp_path: Path, text: str) -> Path:
    message = tmp_path / "message.txt"
    message.write_text(text, encoding="utf-8")
    return message


def test_commit_lint_message_file_json_is_typed(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    message = _message_file(tmp_path, "build(deps): bump notify to 7\n\nBump.\n")
    code, document = _run(
        ["--json", "commit", "lint", "--message-file", str(message)], _seams(), capsys
    )
    assert code == 1
    assert document["violations"] == [{"kind": "BadType", "type": "build"}]
    assert document["warnings"] == []


def test_commit_lint_message_mode_never_spawns_a_process(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    # FakeRunner([]) raises Tooling on ANY call, so exit 1 proves the
    # pure mode cost zero subprocesses.
    message = _message_file(tmp_path, "WIP: scratch\n\nWords.\n")
    code, document = _run(
        ["--json", "commit", "lint", "--message-file", str(message)], _seams(), capsys
    )
    assert code == 1
    kinds = {violation["kind"] for violation in document["violations"]}
    assert kinds == {"MissingSeparator", "WipSubject"}


def test_warnings_only_exits_zero(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    # The acceptance pin: warnings never change the exit code.
    subject = "feat(ui): " + "x" * 63  # 73 characters
    message = _message_file(tmp_path, f"{subject}\n\nWords.\n")
    code, document = _run(
        ["--json", "commit", "lint", "--message-file", str(message)], _seams(), capsys
    )
    assert code == 0
    assert document["violations"] == []
    assert document["warnings"] == [{"kind": "SubjectTooLong", "length": 73}]


def test_commit_lint_flag_combinations_are_usage(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    message = _message_file(tmp_path, "feat(ui): x\n\nWords.\n")
    assert main(["commit", "lint"], seams=_seams()) == 4
    assert (
        main(["commit", "lint", "--message-file", str(message), "--range", _RANGE], seams=_seams())
        == 4
    )
    assert (
        main(["commit", "lint", "--message-file", str(tmp_path / "absent.txt")], seams=_seams())
        == 4
    )
    capsys.readouterr()


def test_commit_lint_human_table_matches_golden(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    # One fixed violating message; the golden pins the human lint table
    # byte-for-byte (design §15's renderer pinning).
    message = _message_file(
        tmp_path,
        "fix(ui): " + "x" * 70 + "\n",  # 78-char subject, no body, wip-free
    )
    main(["commit", "lint", "--message-file", str(message)], seams=_seams())
    out = capsys.readouterr().out
    golden = Path(__file__).resolve().parent / "goldens" / "commit_lint_table.txt"
    assert out == golden.read_text(encoding="utf-8")


# --- The range mode at the CLI layer (B7's exit-code/document pins) ---


def _repo_with_bad_and_good_commits(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> tuple[str, str]:
    """The fixture: root, good (the range's base), bad. Returns the
    range base and the bad commit's sha."""
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    base = commit_file(repo, tmp_path, "fix(ui): the good commit", "Why.", "docs/a.org")
    bad = commit_file(repo, tmp_path, "build(deps): the bad bump", "Bump.", "docs/b.org")
    return base, bad


def test_range_violation_exits_1_with_commit_field(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    base, bad = _repo_with_bad_and_good_commits(tmp_path, monkeypatch)
    code, document = _run(
        ["--json", "commit", "lint", "--range", f"{base.strip()}..HEAD"],
        _seams(RealRunner()),
        capsys,
    )
    assert code == 1
    violation = document["violations"][0]
    assert violation["kind"] == "BadType"
    assert violation["commit"] == bad


def test_clean_range_exits_0(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    base = commit_file(repo, tmp_path, "fix(ui): the only commit", "Why.", "docs/a.org")
    code, document = _run(
        ["--json", "commit", "lint", "--range", f"{base.strip()}..HEAD"],
        _seams(RealRunner()),
        capsys,
    )
    assert code == 0
    assert document["violations"] == []
    assert document["warnings"] == []


def test_unresolvable_range_exits_5(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    assert (
        main(
            ["--json", "commit", "lint", "--range", "no-such-ref..HEAD"], seams=_seams(RealRunner())
        )
        == 5
    )
    capsys.readouterr()
