"""The label schema: the one data table and its validator (design §7).

The table is the project's label-law extraction seam (design §4) — the
:class:`~harness.gh.labels.validate_labels` runs **before** every issue
create and label write, so a violation produces zero ``gh`` calls. The
drift test in ``tests/test_gh_labels.py`` parses ``AGENTS.md`` §7's
table and fails when prose and table disagree.
"""

import re
from collections.abc import Iterable
from dataclasses import dataclass

from harness.errors import ExitCode, HarnessError

#: The five required kinds, one label each at issue time (AGENTS §7).
LABEL_KINDS: dict[str, frozenset[str]] = {
    "queue": frozenset({"backlog"}),
    "category": frozenset(
        {
            "architecture",
            "refactoring",
            "testing",
            "performance",
            "ui",
            "dx",
            "ci",
            "security",
            "documentation",
            "bug",
            "enhancement",
            "accessibility",
            "storage",
            "sync",
            "reliability",
            "observability",
            "scaling",
            "design",
            "chore",
        }
    ),
    "priority": frozenset({"p1", "p2", "p3"}),
    "effort": frozenset({"effort:low", "effort:medium", "effort:high"}),
    "scope": frozenset({"scope:existing", "scope:new"}),
}

#: Labels that may ride on top of a complete set.
OPTIONAL_LABELS: frozenset[str] = frozenset({"needs-design", "under-watch", "watchlist"})

#: The one exact-set exception (AGENTS §7): a flaky-test issue's complete
#: label set — no queue/priority/effort/scope labels.
FLAKY_EXCEPTION_SET: frozenset[str] = frozenset({"flaky-test", "watchlist", "testing"})


@dataclass(frozen=True)
class MissingKind:
    """No label of a required kind was present."""

    kind: str


@dataclass(frozen=True)
class MultipleOfKind:
    """Two or more labels of a required kind were present."""

    kind: str
    labels: tuple[str, ...]


@dataclass(frozen=True)
class UnknownLabel:
    """A label outside every table."""

    label: str


@dataclass(frozen=True)
class FlakyLabelSet:
    """``flaky-test`` present without being exactly the exception set."""

    labels: tuple[str, ...]


@dataclass(frozen=True)
class ForbiddenCombination:
    """``needs-design`` together with ``under-watch`` — an item needing a
    design ruling is not an accepted end state (D2.7)."""

    labels: tuple[str, ...]


LabelViolation = MissingKind | MultipleOfKind | UnknownLabel | FlakyLabelSet | ForbiddenCombination


class LabelSchemaViolation(HarnessError):
    """A write was refused because the label set violates the schema (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, violations: tuple[LabelViolation, ...]) -> None:
        super().__init__("label schema violation")
        self.violations = violations


def validate_labels(labels: Iterable[str]) -> list[LabelViolation]:
    """The typed violations of one label set, in a deterministic order
    (D2.7): the flaky exception first, then the per-kind checks in table
    order, then unknown labels sorted, then the forbidden combination.

    Pure; the write verbs run this BEFORE any ``gh`` call, so a
    violation produces zero ``gh`` calls.
    """
    present = frozenset(labels)
    if "flaky-test" in present:
        if present == FLAKY_EXCEPTION_SET:
            return []
        return [FlakyLabelSet(tuple(sorted(present)))]

    violations: list[LabelViolation] = []
    for kind, kind_labels in LABEL_KINDS.items():
        of_kind = tuple(sorted(present & kind_labels))
        if len(of_kind) == 0:
            violations.append(MissingKind(kind))
        elif len(of_kind) > 1:
            violations.append(MultipleOfKind(kind, of_kind))
    known = OPTIONAL_LABELS | frozenset().union(*LABEL_KINDS.values())
    violations.extend(UnknownLabel(label) for label in sorted(present - known))
    if "needs-design" in present and "under-watch" in present:
        violations.append(ForbiddenCombination(("needs-design", "under-watch")))
    return violations


# --- AGENTS.md §7 drift-gate parsers (D2.7) ---

_TABLE_HEADER = "| Kind | Labels | Rule |"
_KIND_PREFIX = "one or more of"
_TICKED = re.compile(r"`([^`]+)`")


def parse_agents_label_kinds(agents_md_text: str) -> dict[str, frozenset[str]]:
    """Parse the §7 markdown table: the header row ``| Kind | Labels |
    Rule |``, its separator, then the rows until the first line not
    starting with ``|``. Every line is lstripped first (the table is
    indented inside the bullet). A missing header raises (the drift
    gate fails loudly)."""
    lines = [line.lstrip() for line in agents_md_text.splitlines()]
    header_index = lines.index(_TABLE_HEADER)
    kinds: dict[str, frozenset[str]] = {}
    for row in lines[header_index + 1 :]:
        if not row.startswith("|"):
            break
        cells = [cell.strip() for cell in row.split("|")]
        kind = cells[1].lower()
        if not kind or set(kind) == {"-"}:
            continue
        labels_cell = cells[2]
        if labels_cell.startswith(_KIND_PREFIX):
            labels_cell = labels_cell[len(_KIND_PREFIX) :]
        labels = frozenset(
            token.strip().strip("`") for token in re.split(r"[,/]", labels_cell) if token.strip()
        )
        kinds[kind] = labels
    return kinds


def _backticked_in_span(text: str, start_anchor: str, end_anchor: str) -> frozenset[str]:
    normalized = " ".join(text.split())
    start = normalized.index(start_anchor) + len(start_anchor)
    end = normalized.index(end_anchor, start)
    return frozenset(_TICKED.findall(normalized[start:end]))


def parse_agents_flaky_set(agents_md_text: str) -> frozenset[str]:
    """The flaky exception's labels from the §7 prose (the span between
    the sentence's anchor and its opening parenthesis; the prose wraps
    across lines, hence span-based extraction)."""
    return _backticked_in_span(agents_md_text, "Flaky tests are the one exception: exactly", "(")


def parse_agents_optional_set(agents_md_text: str) -> frozenset[str]:
    """The three optional labels from the §7 prose. The end anchor
    matters: ``under-watch``/``watchlist`` reappear later in the same
    bullet, and a whole-block extraction would over-collect."""
    return _backticked_in_span(
        agents_md_text, "Three optional labels sit on top of a complete set:", "Use existing labels"
    )
