"""The commit-range enumerator: mandated argv shapes and real fixture repos.

Two layers, per the plan's B6/B7: scripted :class:`FakeRunner` results
pin the dispatch-mandated git argv spellings (the machine interface);
throwaway ``git init`` repositories under ``tmp_path`` observe the
enumeration, merge skipping, duplicate grouping and typed tooling
errors against real git. The CLI exit codes are the verb's layer
(test_cli_commit.py).
"""

import subprocess
from collections.abc import Sequence
from pathlib import Path

import pytest

from harness.commitlint.lint import BadType, DuplicateSubject, MissingSpdx
from harness.commitlint.range import lint_range
from harness.errors import Tooling
from harness.runner import FakeResult, FakeRunner, RealRunner, RunResult

#: The range spelling the stage-3 verification and `dispatch verify` use.
_RANGE = "origin/main..HEAD"


# --- B6: the mandated argv shapes over a scripted runner (plan D8/D9) ---


def test_range_pins_the_mandated_git_argv() -> None:
    sha1, sha2 = "a" * 40, "b" * 40
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=f"{sha1}\n{sha2}\n".encode()),
            FakeResult(returncode=0, stdout=b"feat(ui): first subject\n\nFirst body.\n"),
            FakeResult(returncode=0, stdout=b""),
            FakeResult(returncode=0, stdout=b"feat(ui): second subject\n\nSecond body.\n"),
            FakeResult(returncode=0, stdout=b""),
        ]
    )
    findings = lint_range(runner, _RANGE)
    assert runner.calls[0] == ["git", "rev-list", "--reverse", "--no-merges", _RANGE]
    assert [call for call in runner.calls if call[1] == "show" and call[2] == "-s"] == [
        ["git", "show", "-s", "--format=%B", sha1],
        ["git", "show", "-s", "--format=%B", sha2],
    ]
    assert [call for call in runner.calls if call[1] == "diff-tree"] == [
        [
            "git",
            "diff-tree",
            "--no-commit-id",
            "--name-status",
            "--diff-filter=A",
            "-r",
            "--root",
            sha1,
        ],
        [
            "git",
            "diff-tree",
            "--no-commit-id",
            "--name-status",
            "--diff-filter=A",
            "-r",
            "--root",
            sha2,
        ],
    ]
    assert [finding.sha for finding in findings.commits] == [sha1, sha2]
    assert all(finding.violations == () and finding.warnings == () for finding in findings.commits)


def test_rs_added_file_content_is_fetched_per_path() -> None:
    sha = "c" * 40
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=f"{sha}\n".encode()),
            FakeResult(returncode=0, stdout=b"feat(ui): subject\n\nBody.\n"),
            # A modified file must not fetch; the added .rs must.
            FakeResult(
                returncode=0,
                stdout=b"M\tcrates/taskboard-domain/src/old.rs\n"
                b"A\tcrates/taskboard-domain/src/lib.rs\n",
            ),
            FakeResult(returncode=0, stdout=b"fn with_no_header() {}\n"),
        ]
    )
    findings = lint_range(runner, _RANGE)
    assert ["git", "show", f"{sha}:crates/taskboard-domain/src/lib.rs"] in runner.calls
    assert findings.commits[0].violations == (MissingSpdx(crate="taskboard-domain", tier="lib"),)


def test_non_rs_added_files_are_never_fetched() -> None:
    sha = "d" * 40
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=f"{sha}\n".encode()),
            FakeResult(returncode=0, stdout=b"docs(plan): the words\n\nWords.\n"),
            FakeResult(returncode=0, stdout=b"A\tdocs/x.org\n"),
        ]
    )
    findings = lint_range(runner, _RANGE)
    # Exactly rev-list + message show + diff-tree: no content fetch call.
    assert len(runner.calls) == 3
    assert findings.commits[0].violations == ()


# --- B7: range behaviour on real fixture repositories ---


def _run_git(args: Sequence[str], cwd: Path) -> str:
    completed = subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True)
    return completed.stdout


def _init_repo(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    repo = tmp_path / "repo"
    repo.mkdir()
    _run_git(["init", "-b", "main"], cwd=repo)
    _run_git(["config", "user.email", "agent@example.invalid"], cwd=repo)
    _run_git(["config", "user.name", "Agent"], cwd=repo)
    _run_git(["config", "commit.gpgsign", "false"], cwd=repo)
    monkeypatch.chdir(repo)
    return repo


def _commit_file(repo: Path, tmp_path: Path, subject: str, body: str, filename: str) -> str:
    message = tmp_path / "commit-msg.txt"
    message.write_text(f"{subject}\n\n{body}\n", encoding="utf-8")
    target = repo / filename
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("content\n", encoding="utf-8")
    _run_git(["add", "--", filename], cwd=repo)
    _run_git(["commit", "-F", str(message)], cwd=repo)
    return _run_git(["rev-parse", "HEAD"], cwd=repo).strip()


def test_range_lints_each_commit(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    repo = _init_repo(tmp_path, monkeypatch)
    # A root commit the range's base sits behind: `base..HEAD` excludes
    # the base itself, so the two linted commits are the good one and
    # the bad one.
    _commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    base = _commit_file(
        repo, tmp_path, "fix(ui): Tab walks into the calendar", "Why.", "docs/a.org"
    )
    bad = _commit_file(repo, tmp_path, "build(deps): bump notify to 7", "Bump.", "docs/b.org")
    findings = lint_range(RealRunner(), f"{base}..HEAD")
    assert [finding.sha for finding in findings.commits] == [bad]
    assert findings.commits[0].violations == (BadType(type="build"),)
    assert findings.duplicates == ()
    # From the root's parent spelling, both commits are inside the range
    # (the plan's two-entry shape).
    findings_all = lint_range(RealRunner(), "HEAD~2..HEAD")
    assert [finding.sha for finding in findings_all.commits] == [base, bad]
    assert findings_all.commits[0].violations == ()
    assert isinstance(findings_all.commits[1].violations[0], BadType)


def test_range_skips_merge_commits(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    repo = _init_repo(tmp_path, monkeypatch)
    _commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    base = _commit_file(repo, tmp_path, "fix(ui): the base commit", "Why.", "docs/a.org")
    _run_git(["checkout", "-b", "side"], cwd=repo)
    _commit_file(repo, tmp_path, "build(deps): the side bump", "Bump.", "docs/b.org")
    _run_git(["checkout", "main"], cwd=repo)
    _run_git(["merge", "--no-ff", "-m", "Merge branch 'side'", "side"], cwd=repo)
    merge_sha = _run_git(["rev-parse", "HEAD"], cwd=repo).strip()
    findings = lint_range(RealRunner(), f"{base}..HEAD")
    assert merge_sha not in [finding.sha for finding in findings.commits]
    assert len(findings.commits) == 1
    assert isinstance(findings.commits[0].violations[0], BadType)


def test_duplicate_subject_reported_once_with_both_shas(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = _init_repo(tmp_path, monkeypatch)
    _commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    base = _commit_file(repo, tmp_path, "fix(ui): the base", "Why.", "docs/a.org")
    first = _commit_file(repo, tmp_path, "docs(plan): the same title", "First.", "docs/b.org")
    second = _commit_file(repo, tmp_path, "docs(plan): the same title", "Second.", "docs/c.org")
    findings = lint_range(RealRunner(), f"{base}..HEAD")
    assert findings.duplicates == (
        DuplicateSubject(subject="docs(plan): the same title", commits=(first, second)),
    )
    assert [finding.sha for finding in findings.commits] == [first, second]


def test_unresolvable_range_raises_tooling(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    repo = _init_repo(tmp_path, monkeypatch)
    _commit_file(repo, tmp_path, "fix(ui): the base", "Why.", "docs/a.org")
    with pytest.raises(Tooling):
        lint_range(RealRunner(), "no-such-ref..HEAD")


def test_missing_binary_raises_tooling(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    class _AbsentBinaryRunner:
        """The stub whose child never starts (the absent-binary OSError)."""

        def run(self, argv: Sequence[str]) -> RunResult:
            raise FileNotFoundError("git")

    repo = _init_repo(tmp_path, monkeypatch)
    _commit_file(repo, tmp_path, "fix(ui): the base", "Why.", "docs/a.org")
    with pytest.raises(Tooling):
        lint_range(_AbsentBinaryRunner(), "origin/main..HEAD")
