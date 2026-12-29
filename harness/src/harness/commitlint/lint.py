"""The pure commit-message and commit-diff lints (design §11).

Both entry points are pure functions over data: message text, or the
already-fetched added-file listing of a commit. Violations and warnings
are typed dataclasses (P9) in two separate channels — a warning never
changes an exit code, a violation does.

The rule set is the stage-1 plan's measured admission (its §1
conformance table): ``BadType``, ``MissingScope``, ``EmptyScope``,
``MissingSeparator``, ``WipSubject``, ``MissingBody``,
``DuplicateSubject``, ``MissingSpdx`` are violations;
``SubjectTooLong``, ``UnsafeRootMissing`` are warnings. No other rule
may join without a new measurement.
"""

import re
from collections.abc import Sequence
from dataclasses import dataclass

#: The seven commit types (docs/coding_guidelines.org §7). Exact-case
#: match — the no-case-rule fact covers the subject's description, not
#: the type token; history carries none outside the seven's case.
COMMIT_TYPES: frozenset[str] = frozenset({"feat", "fix", "refactor", "test", "docs", "ci", "chore"})

#: A subject over this length warns but never violates (design §11: a
#: violation would reject over a third of real history).
SUBJECT_LENGTH_WARNING = 72

#: The two exact SPDX header lines (AGENTS §6, plan D6): AGPL for the
#: app and UI crates, MIT OR Apache-2.0 for every other crate. The
#: header must be the file's line 1, exact bytes — the tree's existing
#: convention.
SPDX_AGPL_LINE = "// SPDX-License-Identifier: AGPL-3.0-only"
SPDX_LIB_LINE = "// SPDX-License-Identifier: MIT OR Apache-2.0"

#: The AGPL tier's crates; every other ``taskboard-*`` crate is lib-tier.
AGPL_CRATES: frozenset[str] = frozenset({"taskboard-app", "taskboard-ui-slint"})

#: The attribute every crate root except ``taskboard-ui-slint`` must
#: carry (AGENTS §6); warning-scoped here (design §11).
FORBID_ATTR = "#![forbid(unsafe_code)]"

_SEPARATOR = ": "
_WIP_TOKEN = re.compile(r"\bwip\b", re.IGNORECASE)
_BARE_TYPE = re.compile(r"^(?P<type>[a-z]+)$")
_SCOPED_TYPE = re.compile(r"^(?P<type>[a-z]+)\((?P<scope>[^)]+)\)$")
_EMPTY_SCOPE = re.compile(r"^(?P<type>[a-z]+)\(\)$")


@dataclass(frozen=True)
class BadType:
    """The header's type token is outside the seven."""

    type: str


@dataclass(frozen=True)
class MissingScope:
    """A bare ``<type>:`` header — the grammar requires a scope."""

    type: str


@dataclass(frozen=True)
class EmptyScope:
    """A ``<type>():`` header — the scope parentheses are empty."""

    type: str


@dataclass(frozen=True)
class MissingSeparator:
    """No ``<type>(<scope>): `` structure at all (no ``": "``, or a
    compound header outside the single-pair grammar)."""


@dataclass(frozen=True)
class WipSubject:
    """The subject contains the word token ``wip`` (case-insensitive)."""


@dataclass(frozen=True)
class MissingBody:
    """No body after the subject (AGENTS §8: subjects carry a body)."""


@dataclass(frozen=True)
class DuplicateSubject:
    """Two or more commits in one range share a subject."""

    subject: str
    commits: tuple[str, ...]


@dataclass(frozen=True)
class MissingSpdx:
    """A new ``.rs`` file lacks its crate tier's SPDX header line."""

    crate: str
    tier: str  # "agpl" | "lib"


@dataclass(frozen=True)
class SubjectTooLong:
    """The subject is over :data:`SUBJECT_LENGTH_WARNING` characters."""

    length: int


@dataclass(frozen=True)
class UnsafeRootMissing:
    """A crate root (``lib.rs``/``main.rs``) lacks
    ``#![forbid(unsafe_code)]`` — warning only (``taskboard-ui-slint``
    is carved out by AGENTS §6)."""

    crate: str


#: One typed channel per severity; the plan's D5 shape (a findings
#: dataclass makes a forgotten warning channel unrepresentable).
CommitViolation = (
    BadType
    | MissingScope
    | EmptyScope
    | MissingSeparator
    | WipSubject
    | MissingBody
    | DuplicateSubject
    | MissingSpdx
)
CommitWarning = SubjectTooLong | UnsafeRootMissing


@dataclass(frozen=True)
class MessageFindings:
    """The two channels of one commit message's lint."""

    violations: tuple[CommitViolation, ...]
    warnings: tuple[CommitWarning, ...]


@dataclass(frozen=True)
class DiffFindings:
    """The two channels of one commit's added-files lint."""

    violations: tuple[CommitViolation, ...]
    warnings: tuple[CommitWarning, ...]


@dataclass(frozen=True)
class AddedFile:
    """One ADDED file of a commit: its repo-relative path and its full
    content as fetched (``git show <sha>:<path>``). The diff lint's
    input; a pre-existing file is never this lint's business."""

    path: str
    content: str


def _type_verdict(type_token: str) -> CommitViolation | None:
    """The type check's verdict (plan D3): a token outside the seven is
    always ``BadType``, whatever the scope shape."""
    if type_token not in COMMIT_TYPES:
        return BadType(type_token)
    return None


def _header_violations(header: str) -> list[CommitViolation]:
    """Classify one ``<header>:`` against the grammar (plan D3): at
    most one header violation — the type check has priority over the
    scope/separator verdict, mirroring the bare-type shape
    (``BadType`` else ``MissingScope``)."""
    match = _SCOPED_TYPE.match(header)
    if match is not None:
        verdict = _type_verdict(match.group("type"))
        return [verdict] if verdict is not None else []
    match = _EMPTY_SCOPE.match(header)
    if match is not None:
        type_token = match.group("type")
        verdict = _type_verdict(type_token)
        return [verdict] if verdict is not None else [EmptyScope(type_token)]
    match = _BARE_TYPE.match(header)
    if match is not None:
        type_token = match.group("type")
        verdict = _type_verdict(type_token)
        return [verdict] if verdict is not None else [MissingScope(type_token)]
    # Neither shape: the compound form (the measured three outliers).
    return [MissingSeparator()]


def commit_subject(text: str) -> str:
    """The subject of a commit message: the first line, stripped. The
    one definition the message lint and the range's duplicate grouping
    share."""
    return text.split("\n", 1)[0].strip()


def _split_message(text: str) -> tuple[str, bool]:
    """The subject and whether a body follows (the text after the first
    blank line, stripped non-empty). The trailing newline of a
    ``git commit -F`` file is tolerated."""
    lines = text.split("\n")
    body = "\n".join(lines[1:]).strip()
    return commit_subject(text), bool(body)


def lint_commit_message(text: str) -> MessageFindings:
    """The message lint: subject rules, body rule, length warning.

    Rules evaluate independently (plan D3.3): a malformed header does
    not suppress the wip, body or length verdicts.
    """
    subject, has_body = _split_message(text)
    violations: list[CommitViolation] = []
    if _SEPARATOR in subject:
        violations.extend(_header_violations(subject.split(_SEPARATOR, 1)[0]))
    else:
        violations.append(MissingSeparator())
    if _WIP_TOKEN.search(subject) is not None:
        violations.append(WipSubject())
    if not has_body:
        violations.append(MissingBody())
    warnings: list[CommitWarning] = []
    if len(subject) > SUBJECT_LENGTH_WARNING:
        warnings.append(SubjectTooLong(len(subject)))
    return MessageFindings(violations=tuple(violations), warnings=tuple(warnings))


def _crate_of(path: str) -> str | None:
    """The ``taskboard-*`` crate a ``crates/<crate>/…`` path belongs to;
    ``None`` (nothing to lint) outside that shape — no crate, no tier."""
    parts = path.split("/")
    if len(parts) < 3 or parts[0] != "crates" or not parts[1].startswith("taskboard-"):
        return None
    return parts[1]


def _spdx_line_for(crate: str) -> str:
    return SPDX_AGPL_LINE if crate in AGPL_CRATES else SPDX_LIB_LINE


def _is_crate_root(path: str) -> bool:
    parts = path.split("/")
    return parts[-2] == "src" and parts[-1] in ("lib.rs", "main.rs")


def lint_commit_diff(files: Sequence[AddedFile]) -> DiffFindings:
    """The diff lint over a commit's ADDED files (design §11): each new
    ``.rs`` under ``crates/<crate>/`` carries its crate tier's SPDX line
    as line 1 (else ``MissingSpdx``), and a crate root of any crate but
    ``taskboard-ui-slint`` carries ``#![forbid(unsafe_code)]`` (else the
    ``UnsafeRootMissing`` warning). Non-``.rs`` and out-of-``crates/``
    files are skipped.
    """
    violations: list[CommitViolation] = []
    warnings: list[CommitWarning] = []
    for added in files:
        crate = _crate_of(added.path)
        if crate is None or not added.path.endswith(".rs"):
            continue
        first_line = added.content.split("\n", 1)[0]
        if first_line != _spdx_line_for(crate):
            violations.append(
                MissingSpdx(crate=crate, tier="agpl" if crate in AGPL_CRATES else "lib")
            )
        if (
            crate != "taskboard-ui-slint"
            and _is_crate_root(added.path)
            and FORBID_ATTR not in added.content.splitlines()
        ):
            warnings.append(UnsafeRootMissing(crate=crate))
    return DiffFindings(violations=tuple(violations), warnings=tuple(warnings))
