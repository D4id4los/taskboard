"""The commit-range enumerator (design §11; plan D8/D9).

Orchestrates the named git operations over the injected runner and
feeds the pure lints in :mod:`harness.commitlint.lint`: enumerate a
range (merges excluded at the source, chronological order), read each
commit's message and ADDED-file listing, fetch `.rs`-under-``crates/``
contents lazily, group duplicated subjects. Git failures are typed
:class:`harness.errors.Tooling` — the package never parses git's
stderr (chunk-1 law D2.3), so the cause cannot be classified further.
"""

from dataclasses import dataclass

from harness.commitlint.lint import (
    AddedFile,
    CommitViolation,
    CommitWarning,
    DuplicateSubject,
    commit_subject,
    lint_commit_diff,
    lint_commit_message,
)
from harness.errors import Tooling
from harness.runner import SubprocessRunner

#: The dispatch-mandated added-file listing spelling plus one flag:
#: ``--root`` (plan D8) — a root commit's added files are invisible
#: without it, and fixture repositories' first commits would silently
#: pass the SPDX lint. Appended after the mandated flags so the
#: mandated substring stays contiguous.
_DIFF_TREE_FLAGS = (
    "diff-tree",
    "--no-commit-id",
    "--name-status",
    "--diff-filter=A",
    "-r",
    "--root",
)


@dataclass(frozen=True)
class CommitFindings:
    """One enumerated commit's two lint channels."""

    sha: str
    violations: tuple[CommitViolation, ...]
    warnings: tuple[CommitWarning, ...]


@dataclass(frozen=True)
class RangeFindings:
    """A whole range: the per-commit findings in enumeration order and
    one ``DuplicateSubject`` per subject carried by more than one
    commit."""

    commits: tuple[CommitFindings, ...]
    duplicates: tuple[DuplicateSubject, ...]


def _run_git_text(runner: SubprocessRunner, argv: list[str]) -> str:
    """One git child's stdout as text; nonzero or unstartable is
    :class:`Tooling` (exit 5 — could not check)."""
    try:
        result = runner.run(argv)
    except OSError as error:
        raise Tooling("git could not run") from error
    if result.returncode != 0:
        raise Tooling("git failed")
    return result.stdout.decode(errors="replace")


def _added_files(runner: SubprocessRunner, sha: str) -> tuple[AddedFile, ...]:
    """The commit's ADDED files, parsed defensively (only lines whose
    first tab-separated field is exactly ``A``); contents are fetched
    lazily — only `.rs` paths under ``crates/`` have a tier to check."""
    listing = _run_git_text(runner, ["git", *_DIFF_TREE_FLAGS, sha])
    paths = [
        fields[1]
        for line in listing.splitlines()
        if len(fields := line.split("\t")) >= 2 and fields[0] == "A"
    ]
    contents = []
    for path in paths:
        if path.startswith("crates/") and path.endswith(".rs"):
            content = _run_git_text(runner, ["git", "show", f"{sha}:{path}"])
            contents.append(AddedFile(path=path, content=content))
    return tuple(contents)


def lint_range(runner: SubprocessRunner, range_spec: str) -> RangeFindings:
    """Lint every non-merge commit of ``range_spec`` (e.g.
    ``origin/main..HEAD``): message lint and diff lint per commit,
    duplicate subjects across the range."""
    listing = _run_git_text(runner, ["git", "rev-list", "--reverse", "--no-merges", range_spec])
    shas = [line for line in listing.splitlines() if line]
    commits: list[CommitFindings] = []
    shas_by_subject: dict[str, list[str]] = {}
    for sha in shas:
        message = _run_git_text(runner, ["git", "show", "-s", "--format=%B", sha])
        message_findings = lint_commit_message(message)
        added = _added_files(runner, sha)
        diff_findings = lint_commit_diff(added)
        commits.append(
            CommitFindings(
                sha=sha,
                violations=message_findings.violations + diff_findings.violations,
                warnings=message_findings.warnings + diff_findings.warnings,
            )
        )
        shas_by_subject.setdefault(commit_subject(message), []).append(sha)
    duplicates = tuple(
        DuplicateSubject(subject=subject, commits=tuple(group))
        for subject, group in shas_by_subject.items()
        if len(group) > 1
    )
    return RangeFindings(commits=tuple(commits), duplicates=duplicates)
