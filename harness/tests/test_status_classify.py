"""The pure classification precedence (plan §3.3, tests 14-18).

Facts objects built literally (no git); ``FrozenClock`` for ``now``.
``classify`` is pure, total, first match wins (D5).
"""

from datetime import UTC, datetime, timedelta
from pathlib import Path

from harness.worktrees.collect import PrSummary, WorktreeFacts
from harness.worktrees.status import WorktreeClass, classify

_NOW = datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC)
_SHA = "a" * 40


def _facts(**overrides: object) -> WorktreeFacts:
    """A clean, contained, pushed, young lane at the base defaults; each
    test overrides the facts its row needs."""
    defaults: dict[str, object] = {
        "path": Path("/tmp/parent/taskboard-WT-feature"),
        "name": "taskboard-WT-feature",
        "registered": True,
        "path_under_parent": True,
        "flat_named": True,
        "branch": "feature",
        "head": _SHA,
        "dir_exists": True,
        "dirty": False,
        "untracked_count": 0,
        "unique_commits": 0,
        "contained": True,
        "at_tip": False,
        "upstream_sha": _SHA,
        "ahead": 0,
        "behind": 0,
        "pushed": True,
        "registered_mtime": _NOW - timedelta(hours=1),
        "pr": None,
        "checks": None,
        "lease_live": False,
        "cwd_occupied": False,
    }
    defaults.update(overrides)
    return WorktreeFacts(**defaults)  # type: ignore[arg-type]


def _aged(**overrides: object) -> WorktreeFacts:
    return _facts(registered_mtime=_NOW - timedelta(hours=10), **overrides)


def test_precedence_first_match_wins() -> None:
    # The order pin: each row asserts facts that satisfy TWO rows and
    # checks the earlier one wins (D5's first-match table).
    leased_orphan = _facts(registered=False, lease_live=True)
    assert classify(leased_orphan, now=_NOW, grace_hours=2) is WorktreeClass.FOREIGN
    dirty_unpushed = _facts(dirty=True, unique_commits=1, contained=False, upstream_sha=None)
    assert classify(dirty_unpushed, now=_NOW, grace_hours=2) is WorktreeClass.DIRTY
    assert (
        classify(
            _facts(
                unique_commits=1,
                contained=False,
                upstream_sha=None,
                pr=PrSummary(number=1, state="OPEN", merge_state_status="CLEAN"),
            ),
            now=_NOW,
            grace_hours=2,
        )
        is WorktreeClass.UNPUSHED
    )
    merged = _aged(pr=PrSummary(number=1, state="MERGED", merge_state_status="CLEAN"))
    assert classify(merged, now=_NOW, grace_hours=2) is WorktreeClass.PR_MERGED
    closed = _aged(pr=PrSummary(number=1, state="CLOSED", merge_state_status="CLEAN"))
    assert classify(closed, now=_NOW, grace_hours=2) is WorktreeClass.PR_CLOSED


def test_leased_wins_over_dirty() -> None:
    # Acceptance item 1, named explicitly (D5 row 1 over row 2).
    facts = _facts(lease_live=True, dirty=True, untracked_count=3)
    assert classify(facts, now=_NOW, grace_hours=2) is WorktreeClass.LEASED


def test_unregistered_is_foreign_without_facts() -> None:
    # D5 row 0: an orphan's minimal facts classify foreign and never
    # reach an earlier row.
    orphan = _facts(registered=False, branch=None, head=None, dir_exists=True)
    assert classify(orphan, now=_NOW, grace_hours=2) is WorktreeClass.FOREIGN
    outside = _facts(path_under_parent=False)
    assert classify(outside, now=_NOW, grace_hours=2) is WorktreeClass.FOREIGN
    nested = _facts(flat_named=False)
    assert classify(nested, now=_NOW, grace_hours=2) is WorktreeClass.FOREIGN


def test_stale_requires_age_past_grace_and_not_at_tip() -> None:
    # D5 row 7 / D19: the doctor's REMOVE shape minus the tip guard.
    assert classify(_facts(at_tip=True), now=_NOW, grace_hours=2) is WorktreeClass.ACTIVE
    young = _facts(at_tip=False, registered_mtime=_NOW - timedelta(hours=1))
    assert classify(young, now=_NOW, grace_hours=2) is WorktreeClass.ACTIVE
    assert classify(_aged(), now=_NOW, grace_hours=2) is WorktreeClass.STALE
    unreadable = _facts(registered_mtime=None)  # unreadable evidence never triggers
    assert classify(unreadable, now=_NOW, grace_hours=2) is WorktreeClass.ACTIVE


def test_unpushed_mirrors_the_teardown_guard() -> None:
    # D5 row 3: "unique commits on no remote" widened to mirror the
    # teardown guard's ahead-of-upstream refusal.
    ahead = _facts(unique_commits=1, contained=False, upstream_sha=_SHA, ahead=1, pushed=False)
    assert classify(ahead, now=_NOW, grace_hours=2) is WorktreeClass.UNPUSHED
    no_remote = _facts(unique_commits=1, contained=False, upstream_sha=None, pushed=False)
    assert classify(no_remote, now=_NOW, grace_hours=2) is WorktreeClass.UNPUSHED
    contained = _facts(unique_commits=1, contained=True, upstream_sha=None, pushed=False)
    assert classify(contained, now=_NOW, grace_hours=2) is not WorktreeClass.UNPUSHED
