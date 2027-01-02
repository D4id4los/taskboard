"""The aggregate status view (design §18 chunk 9, stage-1 chunk-9 plan
D4/D6): ``harness status`` and ``harness milestone progress``.

This module is COMPOSITION ONLY — it calls no git and no gh, imports no
subprocess (T17's AST scan pins the law). The CLI wiring gathers with
the existing read functions and hands the typed parts here; the view
folds them into one JSON document (one schema string) and the one-screen
summary table. Every summary cell is a typed composition of counts, so
the golden table stays a function of typed fixture facts, never of free
prose — titles live in the JSON.

The unknown-usage law's sibling applies to reads: a cached part carries
what it gathered (its own ``fetched_at`` per P6), and a PR the view
could not check arrives as an unknown row (``state`` ``None``) — a
report never refuses on a check it could not make (the
``gates_status`` parity law).
"""

from collections.abc import Mapping, Sequence
from dataclasses import dataclass

from harness.config import MILESTONE_ORDER, STATUS_QUEUE_TOP
from harness.dispatch.ledger import Run
from harness.issues.due import DueEntry
from harness.issues.rank import RankEntry
from harness.issues.store import OPEN_STATE, StoredIssue


@dataclass(frozen=True)
class MilestoneProgressRow:
    """One milestone's cache-only counts."""

    milestone: str
    open: int
    closed: int


def milestone_progress(issues: Sequence[StoredIssue]) -> tuple[MilestoneProgressRow, ...]:
    """Cache-only counts (D6): rows only for milestones present in the
    cache; an issue without a milestone counts into no row; open is the
    OPEN state and closed everything else (the cache's only other
    state). Order: MILESTONE_ORDER first, unknown milestones
    alphabetically after — the ranking's order rule, implemented here
    directly so the aggregate view stays one level of abstraction."""
    counts: dict[str, list[int]] = {}
    for issue in issues:
        if issue.milestone is None:
            continue
        bucket = counts.setdefault(issue.milestone, [0, 0])
        if issue.state == OPEN_STATE:
            bucket[0] += 1
        else:
            bucket[1] += 1
    order = {name: index for index, name in enumerate(MILESTONE_ORDER)}
    return tuple(
        MilestoneProgressRow(milestone=name, open=rows[0], closed=rows[1])
        for name, rows in sorted(
            counts.items(),
            key=lambda item: (0, order[item[0]]) if item[0] in order else (1, item[0]),
        )
    )


def pr_disposition(checks: Mapping[str, int]) -> str:
    """The typed check-state disposition of one PR row: green when every
    check succeeded, failing when any failed, pending when any is
    pending, unknown when no check exists (total == 0 — the empty
    reading is not a green)."""
    if checks["failed"] > 0:
        return "failing"
    if checks["pending"] > 0:
        return "pending"
    if checks["total"] > 0:
        return "green"
    return "unknown"


def _due_document(entry: DueEntry) -> dict[str, object]:
    """The ``issue due`` row shape (the verb's own payload fields)."""
    return {
        "number": entry.number,
        "title": entry.title,
        "reason": entry.reason,
        "next_look_at": entry.next_look_at,
        "fetched_at": entry.fetched_at,
    }


def _rank_document(entry: RankEntry) -> dict[str, object]:
    """The ``issue rank`` row shape (the verb's own payload fields)."""
    return {
        "number": entry.number,
        "title": entry.title,
        "tier": entry.tier,
        "milestone": entry.milestone,
        "priority": entry.priority,
        "effort": entry.effort,
        "created_at": entry.created_at,
        "due": entry.due,
        "fetched_at": entry.fetched_at,
    }


def _run_document(run: Run) -> dict[str, object]:
    """One run row as the status carries it (the ``dispatch status``
    row's fields)."""
    return {
        "run_id": run.run_id,
        "chunk": run.chunk_id,
        "state": run.state.value,
        "pr": run.pr,
        "error_reason": run.error_reason,
    }


@dataclass(frozen=True)
class QueueBatchStatus:
    """Summary of the in-flight merge-queue batch for ``harness status``
    (stage-1 chunk-4 plan D17)."""

    batch_id: int
    state: str
    landed: int
    size: int


@dataclass(frozen=True)
class QueueStatusSection:
    """Merge-queue section of ``harness status`` (stage-1 chunk-4 plan
    D17): waiting count, ejected count, and the in-flight batch summary
    (or ``None`` when the runway is idle)."""

    waiting: int
    ejected: int
    batch: QueueBatchStatus | None = None


_EMPTY_MERGE_QUEUE = QueueStatusSection(waiting=0, ejected=0, batch=None)


def _merge_queue_document(section: QueueStatusSection) -> dict[str, object]:
    batch_doc: dict[str, object] | None = None
    if section.batch is not None:
        batch_doc = {
            "id": section.batch.batch_id,
            "state": section.batch.state,
            "landed": section.batch.landed,
            "size": section.batch.size,
        }
    return {
        "waiting": section.waiting,
        "ejected": section.ejected,
        "batch": batch_doc,
    }


def compose_status_document(
    *,
    due: Sequence[DueEntry],
    queue_top: Sequence[RankEntry],
    milestones: Sequence[MilestoneProgressRow],
    worktrees: Sequence[dict[str, object]],
    runs: Sequence[Run],
    prs: Sequence[dict[str, object]],
    generated_at: str,
    merge_queue: QueueStatusSection = _EMPTY_MERGE_QUEUE,
) -> dict[str, object]:
    """One document, one schema string: the gathered parts folded into
    the payload. ``queue_top`` carries the whole queue's count plus the
    top STATUS_QUEUE_TOP entries; the worktree and PR parts are the
    gather side's row documents, passed through verbatim; ``merge_queue``
    carries the merge queue's waiting/ejected counts and in-flight batch
    summary (D17)."""
    entries = list(queue_top)
    return {
        "due": [_due_document(entry) for entry in due],
        "queue_top": {
            "count": len(entries),
            "entries": [_rank_document(entry) for entry in entries[:STATUS_QUEUE_TOP]],
        },
        "queue": _merge_queue_document(merge_queue),
        "milestones": [
            {"milestone": row.milestone, "open": row.open, "closed": row.closed}
            for row in milestones
        ],
        "worktrees": list(worktrees),
        "runs": [_run_document(run) for run in runs],
        "prs": list(prs),
        "generated_at": generated_at,
    }


def _lane_count(worktrees: Sequence[Mapping[str, object]], class_value: str) -> int:
    return sum(1 for row in worktrees if row.get("class") == class_value)


def _lane_dirty(worktrees: Sequence[Mapping[str, object]]) -> int:
    """The status table's own dirty rule: tracked changes or untracked
    files count."""
    dirty = 0
    for row in worktrees:
        untracked = row.get("untracked_count")
        if row.get("dirty") is True or (isinstance(untracked, int) and untracked > 0):
            dirty += 1
    return dirty


def _watched_green(prs: Sequence[Mapping[str, object]]) -> int:
    green = 0
    for row in prs:
        checks = row.get("checks")
        if isinstance(checks, Mapping) and pr_disposition(checks) == "green":
            green += 1
    return green


def status_summary_rows(document: Mapping[str, object]) -> tuple[tuple[str, str], ...]:
    """The one-screen table: seven fixed sections, each summary cell a
    typed composition of counts (``-`` when an issue/worktree/PR section
    has no rows; ``due`` and ``runs`` always count; ``merge_queue`` shows
    ``idle`` when nothing waits and no batch is in flight, else
    ``<n> waiting; batch <id> <state> <landed>/<size>`` or ``<n> waiting``
    — stage-1 chunk-4 plan D17)."""
    due = document["due"]
    queue = document["queue_top"]
    milestones = document["milestones"]
    worktrees = document["worktrees"]
    runs = document["runs"]
    prs = document["prs"]
    merge_queue = document.get("queue")
    assert isinstance(due, list) and isinstance(queue, dict)
    assert isinstance(milestones, list) and isinstance(worktrees, list)
    assert isinstance(runs, list) and isinstance(prs, list)
    assert isinstance(merge_queue, Mapping)
    queue_entries = queue["entries"]
    assert isinstance(queue_entries, list)
    queue_cell = (
        f"{queue['count']} cached; top: #{queue_entries[0]['number']} actionable"
        if queue_entries
        else "-"
    )
    open_sum = sum(int(row["open"]) for row in milestones)
    closed_sum = sum(int(row["closed"]) for row in milestones)
    milestone_cell = (
        f"{len(milestones)} milestones; {open_sum} open / {closed_sum} closed"
        if milestones
        else "-"
    )
    worktree_cell = (
        f"{len(worktrees)} lanes; {_lane_count(worktrees, 'active')} active,"
        f" {_lane_dirty(worktrees)} dirty"
        if worktrees
        else "-"
    )
    green = _watched_green(prs)
    pr_cell = f"{len(prs)} watched; {green} green" if prs else "-"
    waiting = int(merge_queue["waiting"])
    batch = merge_queue.get("batch")
    if isinstance(batch, Mapping):
        merge_queue_cell = (
            f"{waiting} waiting; batch {batch['id']} {batch['state']}"
            f" {batch['landed']}/{batch['size']}"
        )
    elif waiting > 0:
        merge_queue_cell = f"{waiting} waiting"
    else:
        merge_queue_cell = "idle"
    return (
        ("due", f"{len(due)} due"),
        ("queue", queue_cell),
        ("milestones", milestone_cell),
        ("worktrees", worktree_cell),
        ("runs", f"{len(runs)} in flight"),
        ("prs", pr_cell),
        ("merge_queue", merge_queue_cell),
    )
