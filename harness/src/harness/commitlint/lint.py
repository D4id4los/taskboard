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
from dataclasses import dataclass

#: The seven commit types (docs/coding_guidelines.org §7). Exact-case
#: match — the no-case-rule fact covers the subject's description, not
#: the type token; history carries none outside the seven's case.
COMMIT_TYPES: frozenset[str] = frozenset({"feat", "fix", "refactor", "test", "docs", "ci", "chore"})

#: A subject over this length warns but never violates (design §11: a
#: violation would reject over a third of real history).
SUBJECT_LENGTH_WARNING = 72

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


def _split_message(text: str) -> tuple[str, bool]:
    """The subject (first line, stripped) and whether a body follows
    (the text after the first blank line, stripped non-empty). The
    trailing newline of a ``git commit -F`` file is tolerated."""
    lines = text.split("\n")
    subject = lines[0].strip()
    body = "\n".join(lines[1:]).strip()
    return subject, bool(body)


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
