"""The commit-range enumerator: mandated argv shapes and real fixture repos.

Two layers, per the plan's B6/B7: scripted :class:`FakeRunner` results
pin the dispatch-mandated git argv spellings (the machine interface);
throwaway ``git init`` repositories under ``tmp_path`` observe the
enumeration, merge skipping, duplicate grouping and typed tooling
errors against real git. The CLI exit codes are the verb's layer
(test_cli_commit.py).
"""

from collections.abc import Sequence
from pathlib import Path

import pytest
from fixtures.git_repo import commit_file, init_repo, run_git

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


def test_range_lints_each_commit(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    # A root commit the range's base sits behind: `base..HEAD` excludes
    # the base itself, so the two linted commits are the good one and
    # the bad one.
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    base = commit_file(repo, tmp_path, "fix(ui): Tab walks into the calendar", "Why.", "docs/a.org")
    bad = commit_file(repo, tmp_path, "build(deps): bump notify to 7", "Bump.", "docs/b.org")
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
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    base = commit_file(repo, tmp_path, "fix(ui): the base commit", "Why.", "docs/a.org")
    run_git(["checkout", "-b", "side"], cwd=repo)
    commit_file(repo, tmp_path, "build(deps): the side bump", "Bump.", "docs/b.org")
    run_git(["checkout", "main"], cwd=repo)
    run_git(["merge", "--no-ff", "-m", "Merge branch 'side'", "side"], cwd=repo)
    merge_sha = run_git(["rev-parse", "HEAD"], cwd=repo).strip()
    findings = lint_range(RealRunner(), f"{base}..HEAD")
    assert merge_sha not in [finding.sha for finding in findings.commits]
    assert len(findings.commits) == 1
    assert isinstance(findings.commits[0].violations[0], BadType)


def test_duplicate_subject_reported_once_with_both_shas(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "chore(repo): the root commit", "Why.", "docs/0.org")
    base = commit_file(repo, tmp_path, "fix(ui): the base", "Why.", "docs/a.org")
    first = commit_file(repo, tmp_path, "docs(plan): the same title", "First.", "docs/b.org")
    second = commit_file(repo, tmp_path, "docs(plan): the same title", "Second.", "docs/c.org")
    findings = lint_range(RealRunner(), f"{base}..HEAD")
    assert findings.duplicates == (
        DuplicateSubject(subject="docs(plan): the same title", commits=(first, second)),
    )
    assert [finding.sha for finding in findings.commits] == [first, second]


def test_unresolvable_range_raises_tooling(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "fix(ui): the base", "Why.", "docs/a.org")
    with pytest.raises(Tooling):
        lint_range(RealRunner(), "no-such-ref..HEAD")


def test_missing_binary_raises_tooling(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    class _AbsentBinaryRunner:
        """The stub whose child never starts (the absent-binary OSError)."""

        def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
            raise FileNotFoundError("git")

    repo = init_repo(tmp_path, monkeypatch)
    commit_file(repo, tmp_path, "fix(ui): the base", "Why.", "docs/a.org")
    with pytest.raises(Tooling):
        lint_range(_AbsentBinaryRunner(), "origin/main..HEAD")
