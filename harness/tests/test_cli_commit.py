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
from fixtures.git_repo import commit_file, init_repo, run_git
from fixtures.recording import RecordingRunner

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


def test_duplicate_subject_document_exits_1(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    # The range verb catches a duplicated subject: exactly one
    # DuplicateSubject document carrying the subject and both shas in
    # enumeration order, and no per-commit field (the finding is
    # range-scoped, D14).
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    base = commit_file(repo, tmp_path, "fix(ui): the base", "Why.", "docs/a.org")
    first = commit_file(repo, tmp_path, "docs(plan): the same title", "First.", "docs/b.org")
    second = commit_file(repo, tmp_path, "docs(plan): the same title", "Second.", "docs/c.org")
    code, document = _run(
        ["--json", "commit", "lint", "--range", f"{base}..HEAD"],
        _seams(RealRunner()),
        capsys,
    )
    assert code == 1
    assert document["violations"] == [
        {
            "kind": "DuplicateSubject",
            "subject": "docs(plan): the same title",
            "commits": [first, second],
        }
    ]
    assert document["warnings"] == []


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


# --- B9: commit make success and argv pins ---


def _make(
    argv: list[str], runner: RecordingRunner, capsys: pytest.CaptureFixture[str]
) -> tuple[int, dict[str, Any]]:
    seams = Seams(runner=runner, env={"HOME": "/home/operator"}, isatty=False)
    code = main(["--json", "commit", "make", *argv], seams=seams)
    document: dict[str, Any] = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/commit/make"
    assert document["v"] == 1
    return code, document


def _write_target(repo: Path, filename: str, content: str = "new content\n") -> None:
    target = repo / filename
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(content, encoding="utf-8")


def test_commit_make_commits_explicit_paths_with_file_message(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    _write_target(repo, "docs/new.org")
    message = tmp_path / "message.txt"
    message.write_text("fix(ui): the new file\n\nWhy.\n", encoding="utf-8")
    runner = RecordingRunner()
    code, document = _make(["--message-file", str(message), "docs/new.org"], runner, capsys)
    assert code == 0
    assert document["committed"] is True
    # The message comes from the file via -F: the committed message is
    # the file's bytes (pins -F over -m); %B adds one newline after the
    # raw message.
    assert run_git(["log", "-1", "--format=%B"], cwd=repo) == "fix(ui): the new file\n\nWhy.\n\n"
    add_call = ["git", "add", "--", "docs/new.org"]
    commit_call = ["git", "commit", "-F", str(message)]
    assert add_call in runner.calls
    assert commit_call in runner.calls
    assert runner.calls.index(add_call) < runner.calls.index(commit_call)


def test_commit_make_paths_with_spaces_stay_one_argv(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    _write_target(repo, "a b.txt")
    message = tmp_path / "message.txt"
    message.write_text("fix(ui): the spaced file\n\nWhy.\n", encoding="utf-8")
    runner = RecordingRunner()
    code, _ = _make(["--message-file", str(message), "a b.txt"], runner, capsys)
    assert code == 0
    assert ["git", "add", "--", "a b.txt"] in runner.calls


def test_commit_make_all_flag_uses_add_all(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    _write_target(repo, "docs/new.org")
    message = tmp_path / "message.txt"
    message.write_text("fix(ui): the all commit\n\nWhy.\n", encoding="utf-8")
    runner = RecordingRunner()
    code, document = _make(["--message-file", str(message), "--all"], runner, capsys)
    assert code == 0
    assert document["committed"] is True
    assert ["git", "add", "--all"] in runner.calls


def test_commit_make_requires_message_file_and_paths_or_all(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    init_repo(tmp_path, monkeypatch)
    message = tmp_path / "message.txt"
    message.write_text("fix(ui): x\n\nWhy.\n", encoding="utf-8")
    runner = RecordingRunner()
    assert _make(["docs/a.org"], runner, capsys)[0] == 4  # no --message-file
    assert (
        _make(["--message-file", str(message)], runner, capsys)[0] == 4
    )  # neither paths nor --all
    assert (
        _make(["--message-file", str(message), "--all", "docs/a.org"], runner, capsys)[0] == 4
    )  # both paths and --all
    assert runner.calls == []  # every refusal preceded any git call


def test_commit_make_leading_ddash_is_normalised(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    # D11: REMAINDER's "--" handling differs across interpreters; the
    # strip makes both spellings land the same add argv.
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    _write_target(repo, "docs/new.org")
    message = tmp_path / "message.txt"
    message.write_text("fix(ui): the ddash commit\n\nWhy.\n", encoding="utf-8")
    runner = RecordingRunner()
    code, _ = _make(["--message-file", str(message), "--", "docs/new.org"], runner, capsys)
    assert code == 0
    assert ["git", "add", "--", "docs/new.org"] in runner.calls


# --- B10: commit make refusals ---


def test_commit_make_refuses_before_git_when_lint_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    _write_target(repo, "docs/new.org")
    message = tmp_path / "message.txt"
    message.write_text("build(deps): bump notify to 7\n\nBump.\n", encoding="utf-8")
    runner = RecordingRunner()
    code, document = _make(["--message-file", str(message), "docs/new.org"], runner, capsys)
    assert code == 3
    assert document["committed"] is False
    assert document["violations"] == [{"kind": "BadType", "type": "build"}]
    assert document["warnings"] == []
    assert runner.calls == []  # nothing ran against git


def _failing_pre_commit(repo: Path) -> None:
    hooks = repo / ".hooks"
    hooks.mkdir()
    hook = hooks / "pre-commit"
    hook.write_text("#!/bin/sh\nexit 1\n", encoding="utf-8")
    hook.chmod(0o755)
    run_git(["config", "core.hooksPath", ".hooks"], cwd=repo)


def test_commit_make_hook_failure_is_refused_exit_3(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    commits_before = run_git(["rev-list", "--count", "HEAD"], cwd=repo).strip()
    _failing_pre_commit(repo)
    _write_target(repo, "docs/new.org")
    message = tmp_path / "message.txt"
    message.write_text("fix(ui): the hooked commit\n\nWhy.\n", encoding="utf-8")
    code, document = _make(
        ["--message-file", str(message), "docs/new.org"], RecordingRunner(), capsys
    )
    assert code == 3
    assert document["committed"] is False
    assert document["stage"] == "git-commit"
    assert document["returncode"] == 1
    # No new commit, and the staged file survives in the index (pins the
    # add-before-commit order).
    assert run_git(["rev-list", "--count", "HEAD"], cwd=repo).strip() == commits_before
    assert run_git(["diff", "--cached", "--name-only"], cwd=repo).strip() == "docs/new.org"


def test_commit_make_add_failure_is_refused_exit_3(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    commits_before = run_git(["rev-list", "--count", "HEAD"], cwd=repo).strip()
    message = tmp_path / "message.txt"
    message.write_text("fix(ui): the refused add\n\nWhy.\n", encoding="utf-8")
    code, document = _make(
        ["--message-file", str(message), "docs/absent.org"], RecordingRunner(), capsys
    )
    assert code == 3
    assert document["committed"] is False
    assert document["stage"] == "git-add"
    assert document["returncode"] == 128
    assert run_git(["rev-list", "--count", "HEAD"], cwd=repo).strip() == commits_before


def test_no_no_verify_anywhere_in_recorded_argv(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    # The acceptance's machine-interface pin: every argv the verb built
    # across the success, --all and refusal scenarios carries neither
    # --no-verify nor -A (the recording runner is the oracle).
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    _failing_pre_commit(repo)
    good = tmp_path / "good.txt"
    good.write_text("fix(ui): a good message\n\nWhy.\n", encoding="utf-8")
    bad = tmp_path / "bad.txt"
    bad.write_text("build(deps): bump notify\n\nBump.\n", encoding="utf-8")
    runner = RecordingRunner()
    _write_target(repo, "docs/one.org")
    _make(["--message-file", str(good), "docs/one.org"], runner, capsys)  # hook refusal
    _write_target(repo, "docs/two.org")
    _make(["--message-file", str(good), "--all"], runner, capsys)  # hook refusal, --all shape
    _make(["--message-file", str(bad), "docs/one.org"], runner, capsys)  # lint refusal
    assert len(runner.calls) >= 2  # the git touches of the two hook-refused runs
    flattened = [element for call in runner.calls for element in call]
    assert "--no-verify" not in flattened
    assert "-A" not in flattened
