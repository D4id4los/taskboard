"""The pure worktree classification and table rows (design §9, D5).

``classify`` is pure and total over already-collected facts — no I/O in
a classifier — first match wins, each row the design's precedence table
with D19's recorded additions (``foreign`` pinned at row 0, ``active``
as the fallback that carries the doctor's at-tip and grace KEEP rows).
"""

import enum
from collections.abc import Callable
from datetime import datetime, timedelta
from typing import TypeVar

from harness.cache.target_dir import TargetDirFacts
from harness.sleep import Sleeper
from harness.worktrees.collect import WorktreeFacts

_T = TypeVar("_T")


class WorktreeClass(enum.StrEnum):
    """The classification chain's classes, in evaluation order."""

    FOREIGN = "foreign"
    LEASED = "leased"
    DIRTY = "dirty"
    UNPUSHED = "unpushed"
    PR_OPEN = "pr_open"
    PR_MERGED = "pr_merged"
    PR_CLOSED = "pr_closed"
    STALE = "stale"
    ACTIVE = "active"


def _clean(facts: WorktreeFacts) -> bool:
    """The doctor's clean predicate (worktree-doctor.sh:215-217):
    porcelain empty — tracked changes AND untracked files both count."""
    return not facts.dirty and facts.untracked_count == 0


def classify(facts: WorktreeFacts, *, now: datetime, grace_hours: int) -> WorktreeClass:
    """First match wins (D5's table). All inputs are facts already
    collected; ``now`` is the injected clock's instant, ``grace_hours``
    the doctor's grace window as a call argument (D12 — never re-derived)."""
    if not facts.registered or not facts.path_under_parent or not facts.flat_named:
        return WorktreeClass.FOREIGN
    if facts.lease_live:
        return WorktreeClass.LEASED
    if facts.dirty or facts.untracked_count > 0:
        return WorktreeClass.DIRTY
    if (
        facts.unique_commits > 0
        and not facts.contained
        and (facts.upstream_sha is None or facts.ahead > 0)
    ):
        return WorktreeClass.UNPUSHED
    if facts.pr is not None:
        match facts.pr.state:
            case "OPEN":
                return WorktreeClass.PR_OPEN
            case "MERGED":
                return WorktreeClass.PR_MERGED
            case "CLOSED":
                return WorktreeClass.PR_CLOSED
    if (
        not facts.at_tip
        and (facts.contained or facts.unique_commits == 0)
        and _clean(facts)
        and facts.registered_mtime is not None
        and now > facts.registered_mtime
        and (now - facts.registered_mtime) > timedelta(hours=grace_hours)
    ):
        return WorktreeClass.STALE
    # Rows 0-7 did not fire: the doctor's KEEP shapes land here — at tip
    # (fresh or resume, worktree-doctor.sh:227-230), inside the grace
    # window, mtime unreadable, or in flight (pushed, not yet landed).
    return WorktreeClass.ACTIVE


#: The status human table's columns (design §9: the class, the facts it
#: rests on, the target-dir size and warmth). Every cell ASCII — the
#: golden tables are byte-for-byte.
STATUS_HEADERS: tuple[str, ...] = (
    "class",
    "branch",
    "head",
    "dirty",
    "unique",
    "pushed",
    "pr",
    "lease",
    "occupied",
    "size-kib",
    "warm",
    "path",
)

#: The no-apply prune view adds one marker column (D20): ``pr_merged``
#: rows are the sweep's candidates; the doctor is not run for
#: information alone (no dry-run switch, design §1 fact 9).
PRUNE_HEADERS: tuple[str, ...] = (*STATUS_HEADERS, "sweep")


def _short_head(head: str | None) -> str:
    return head[:8] if head else "-"


def _yes_no(value: bool) -> str:
    return "yes" if value else "no"


def status_table_rows(
    facts_with_class: list[tuple[WorktreeFacts, WorktreeClass]],
) -> tuple[tuple[str, ...], ...]:
    """The human table's rows."""
    rows: list[tuple[str, ...]] = []
    for facts, cls in facts_with_class:
        target = facts.target
        rows.append(
            (
                cls.value,
                facts.branch or "-",
                _short_head(facts.head),
                _yes_no(facts.dirty or facts.untracked_count > 0),
                str(facts.unique_commits),
                _yes_no(facts.pushed),
                str(facts.pr.number) if facts.pr is not None else "-",
                _yes_no(facts.lease_live),
                _yes_no(facts.cwd_occupied),
                str(target.bytes_kib) if target is not None else "-",
                _yes_no(target.warm) if target is not None else "-",
                str(facts.path),
            )
        )
    return tuple(rows)


def prune_table_rows(
    facts_with_class: list[tuple[WorktreeFacts, WorktreeClass]],
) -> tuple[tuple[str, ...], ...]:
    """The status rows plus the ``sweep`` marker column (D20)."""
    rows: list[tuple[str, ...]] = []
    for facts, cls in facts_with_class:
        base = status_table_rows([(facts, cls)])[0]
        rows.append((*base, "candidate" if cls is WorktreeClass.PR_MERGED else ""))
    return tuple(rows)


def status_row_document(facts: WorktreeFacts, cls: WorktreeClass) -> dict[str, object]:
    """One JSON row: every fact the table shows plus the class (D17)."""
    document: dict[str, object] = {
        "class": cls.value,
        "path": str(facts.path),
        "name": facts.name,
        "branch": facts.branch,
        "head": facts.head,
        "bare": facts.bare,
        "detached": facts.detached,
        "locked": facts.locked,
        "prunable": facts.prunable,
        "dir_exists": facts.dir_exists,
        "dirty": facts.dirty,
        "untracked_count": facts.untracked_count,
        "unique_commits": facts.unique_commits,
        "contained": facts.contained,
        "at_tip": facts.at_tip,
        "upstream_sha": facts.upstream_sha,
        "ahead": facts.ahead,
        "behind": facts.behind,
        "pushed": facts.pushed,
        "lease_live": facts.lease_live,
        "cwd_occupied": facts.cwd_occupied,
        "registered_mtime": (
            facts.registered_mtime.isoformat() if facts.registered_mtime is not None else None
        ),
    }
    # The PR/target columns are always present (None when absent) so
    # consumers match on one row shape.
    document["pr"] = (
        {
            "number": facts.pr.number,
            "state": facts.pr.state,
            "mergeStateStatus": facts.pr.merge_state_status,
        }
        if facts.pr is not None
        else None
    )
    document["checks"] = (
        {
            "total": facts.checks.total,
            "success": facts.checks.success,
            "pending": facts.checks.pending,
            "failed": facts.checks.failed,
        }
        if facts.checks is not None
        else None
    )
    document["target"] = _target_document(facts.target) if facts.target is not None else None
    return document


def _target_document(target: TargetDirFacts) -> dict[str, object]:
    return {
        "path": str(target.path),
        "slug": target.slug,
        "bytes_kib": target.bytes_kib,
        "breakdown": dict(target.breakdown),
        "warm": target.warm,
        "mtime": target.mtime.isoformat() if target.mtime is not None else None,
    }


def watch(
    collect: Callable[[], "_T"],
    render: Callable[["_T"], None],
    *,
    interval_seconds: float,
    sleeper: Sleeper,
    ticks: int | None,
) -> None:
    """The ``--watch`` loop (D18): render → sleep → re-collect, forever
    when ``ticks`` is None. The loop terminates through the injected
    sleeper (a recording sleeper raises to end it deterministically in
    tests); no wall-clock read — the clock enters only through
    ``classify``'s ``now``."""
    remaining = ticks
    while remaining is None or remaining > 0:
        render(collect())
        if remaining is not None:
            remaining -= 1
        if remaining is None or remaining > 0:
            sleeper.sleep(interval_seconds)
