"""The label schema: the one data table and its validator (design §7).

The table is the project's label-law extraction seam (design §4) — the
:class:`~harness.gh.labels.validate_labels` runs **before** every issue
create and label write, so a violation produces zero ``gh`` calls. The
drift test in ``tests/test_gh_labels.py`` parses ``AGENTS.md`` §7's
table and fails when prose and table disagree.
"""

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
