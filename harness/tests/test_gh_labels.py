"""The label schema: validator semantics and the AGENTS.md drift gate.

The drift test (T-2.8) parses the **real** ``AGENTS.md`` at the
repository root and fails when prose and the schema table disagree —
the ``stage-digest-check.sh`` move (design §7). It reads the file,
never edits it.
"""

from pathlib import Path

import pytest

from harness.gh.labels import (
    FLAKY_EXCEPTION_SET,
    LABEL_KINDS,
    OPTIONAL_LABELS,
    FlakyLabelSet,
    ForbiddenCombination,
    MissingKind,
    MultipleOfKind,
    UnknownLabel,
    parse_agents_flaky_set,
    parse_agents_label_kinds,
    parse_agents_optional_set,
    validate_labels,
)

#: The repository root, resolved from this test file (harness/tests/).
AGENTS_MD = Path(__file__).resolve().parents[2] / "AGENTS.md"

_CONFORMING = {
    "backlog",
    "bug",
    "p2",
    "effort:low",
    "scope:existing",
}


def test_schema_tables_match_the_design() -> None:
    assert {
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
    } == LABEL_KINDS
    assert frozenset({"needs-design", "under-watch", "watchlist"}) == OPTIONAL_LABELS
    assert frozenset({"flaky-test", "watchlist", "testing"}) == FLAKY_EXCEPTION_SET


@pytest.mark.parametrize(
    "labels",
    [
        _CONFORMING,
        {*_CONFORMING, "needs-design"},
        {*_CONFORMING, "under-watch"},
        {*_CONFORMING, "watchlist"},
        {*_CONFORMING, "needs-design", "watchlist"},
    ],
)
def test_conforming_set_validates_clean(labels: set[str]) -> None:
    assert validate_labels(labels) == []


def test_missing_and_multiple_kinds_are_typed() -> None:
    without_priority = {"backlog", "bug", "effort:low", "scope:existing"}
    violations = validate_labels(without_priority)
    assert MissingKind("priority") in violations
    assert len(violations) == 1

    two_categories = {"backlog", "bug", "ui", "p2", "effort:low", "scope:existing"}
    violations = validate_labels(two_categories)
    assert MultipleOfKind("category", ("bug", "ui")) in violations

    # The violation list is deterministic across calls (D2.7).
    assert validate_labels(two_categories) == validate_labels(two_categories)


def test_unknown_label_is_typed() -> None:
    violations = validate_labels({*_CONFORMING, "typo"})
    assert UnknownLabel("typo") in violations


def test_flaky_exception_is_exact() -> None:
    assert validate_labels({"flaky-test", "watchlist", "testing"}) == []
    assert FlakyLabelSet(("flaky-test", "p2", "testing")) in validate_labels(
        {"flaky-test", "testing", "p2"}
    )
    assert FlakyLabelSet(("flaky-test",)) in validate_labels({"flaky-test"})


def test_forbidden_combination_is_typed() -> None:
    violations = validate_labels({*_CONFORMING, "needs-design", "under-watch"})
    assert ForbiddenCombination(("needs-design", "under-watch")) in violations


_SAMPLE_TABLE = """
| Kind | Labels | Rule |
|---|---|---|
| Queue | `backlog` | every issue that is not a flaky test |
| Category | one or more of `architecture`, `testing` | what the work is |
| Priority | `p1` / `p2` / `p3` | p1: data loss |
| Effort | `effort:low` / `effort:medium` / `effort:high` | effort |
| Scope | `scope:existing` / `scope:new` | scope |
"""

_SAMPLE_PROSE_FLAKY = (
    "Flaky tests are the one exception: exactly `flaky-test` +\n`watchlist` + "
    "`testing` (the watchlist pass classifies them)."
)

_SAMPLE_PROSE_OPTIONAL = (
    "Three optional labels sit on top of a complete set: `needs-design` (a ruling),\n"
    "`under-watch` (monitored), and `watchlist` (cadence). Use existing labels only."
)


def test_agents_md_table_parser_reads_the_sample() -> None:
    assert parse_agents_label_kinds(_SAMPLE_TABLE) == {
        "queue": {"backlog"},
        "category": {"architecture", "testing"},
        "priority": {"p1", "p2", "p3"},
        "effort": {"effort:low", "effort:medium", "effort:high"},
        "scope": {"scope:existing", "scope:new"},
    }
    assert parse_agents_flaky_set(_SAMPLE_PROSE_FLAKY) == {"flaky-test", "watchlist", "testing"}
    assert parse_agents_optional_set(_SAMPLE_PROSE_OPTIONAL) == {
        "needs-design",
        "under-watch",
        "watchlist",
    }


def test_agents_md_drift_gate() -> None:
    # The binding-prose contract: AGENTS.md §7's table and prose are the
    # schema's law; this test goes red on a one-word edit of either
    # side. AGENTS.md is read, never edited (missing file fails loudly).
    text = AGENTS_MD.read_text(encoding="utf-8")
    assert parse_agents_label_kinds(text) == LABEL_KINDS
    assert parse_agents_flaky_set(text) == FLAKY_EXCEPTION_SET
    assert parse_agents_optional_set(text) == OPTIONAL_LABELS
