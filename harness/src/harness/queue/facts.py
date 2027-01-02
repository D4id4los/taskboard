"""The queue's snapshot assembly and pure gh-payload parsers
(stage-1 chunk-4 plan D1-D4, §5):

- :func:`evidence_run_of` — the newest completed successful CI run for
  the exact head SHA (D2);
- :func:`merge_events_of` — strict parser over ``merged_pulls`` rows
  (D3);
- :func:`window_saturated` — whether a full merge window sits strictly
  after the evidence start (D3: saturation reads as moved);
- :func:`read_snapshot` — assembles :class:`QueueSnapshot` from the
  ledger and ``merged_pulls`` with no git call (D4).
"""

from collections.abc import Sequence
from datetime import datetime

from harness.gh.client import aware_instant, required_int, rows_of
from harness.gh.pulls import merged_pulls as _raw_merged_pulls
from harness.gh.runs import CiRun
from harness.queue.decisions import MergeEvent, QueueSnapshot
from harness.queue.seams import QueueSeams
from harness.queue.store import batch_in_flight, waiting_entries

#: The recent-merges window depth (stage-1 chunk-4 plan D3, §4).
MERGED_PULLS_LIMIT = 100


def evidence_run_of(runs: Sequence[CiRun], head_sha: str) -> CiRun | None:
    """The newest CI run whose ``head_sha`` equals ``head_sha``
    exactly, ``status == "completed"``, and ``conclusion == "success"``
    (stage-1 chunk-4 plan D2). A run for an older head, an in-progress
    run, a failure or a cancellation is not evidence."""
    qualifying = [
        run
        for run in runs
        if run.head_sha == head_sha and run.status == "completed" and run.conclusion == "success"
    ]
    if not qualifying:
        return None
    return max(qualifying, key=lambda run: run.database_id)


def merge_events_of(payload: object) -> tuple[MergeEvent, ...]:
    """Parse a ``gh pr list --state merged --json number,mergedAt,headRefOid``
    payload into :class:`MergeEvent` rows (stage-1 chunk-4 plan D3).

    Wire drift — a non-list, a non-object row, a non-integer ``number``,
    a missing or naive ``mergedAt`` — raises :class:`Transport`.
    """
    rows = rows_of(payload, "merged pulls payload was not a JSON array of objects")
    return tuple(
        MergeEvent(
            pr=required_int(row, "number"),
            merged_at=aware_instant(row.get("mergedAt"), "mergedAt"),
        )
        for row in rows
    )


def window_saturated(
    merges: Sequence[MergeEvent], limit: int, evidence_started_at: datetime
) -> bool:
    """Whether the recent-merges window is full and its oldest merge
    still sits strictly after ``evidence_started_at`` (stage-1 chunk-4
    plan D3): ``min(merged_at)`` is the honest oldest merge on any
    ordering. Saturation alone cannot say whether ``main`` moved — the
    evidence start is the second half of the comparison."""
    if limit <= 0 or len(merges) < limit:
        return False
    return min(merge.merged_at for merge in merges) > evidence_started_at


def read_snapshot(
    seams: QueueSeams,
    *,
    evidence_started_at: datetime | None = None,
) -> QueueSnapshot:
    """Assemble :class:`QueueSnapshot` from the ledger and GitHub's
    recent merges into ``main`` (stage-1 chunk-4 plan D3-D4).

    Reads no git: the walk's entry decision needs no git state, while
    ``admit``'s ``main`` tree read stays in
    :mod:`harness.queue.landing`. Without an ``evidence_started_at``
    (a caller that only needs the batch) the merge window is passed
    through; with one, a window saturated strictly after it appends a
    sentinel ``MergeEvent(pr=0, merged_at=evidence_started_at)`` so
    :func:`~harness.queue.decisions.nothing_merged_since` reads False
    without modifying chunk 1's strict-time comparison (D3).
    """
    batch = batch_in_flight(seams.ledger)
    waiting = tuple(entry.pr for entry in waiting_entries(seams.ledger))
    merges = tuple(
        MergeEvent(pr=pr, merged_at=merged_at)
        for pr, merged_at in _raw_merged_pulls(seams.client, limit=MERGED_PULLS_LIMIT)
    )
    if evidence_started_at is not None and window_saturated(
        merges, MERGED_PULLS_LIMIT, evidence_started_at
    ):
        merges = (*merges, MergeEvent(pr=0, merged_at=evidence_started_at))
    return QueueSnapshot(batch=batch, waiting=waiting, merges=merges, main=None)
