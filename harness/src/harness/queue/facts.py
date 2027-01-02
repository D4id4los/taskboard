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

from harness.gh.client import Transport, required_int, required_str, rows_of
from harness.gh.pulls import merged_pulls as _raw_merged_pulls
from harness.gh.runs import CiRun
from harness.queue.decisions import MergeEvent, QueueSnapshot
from harness.queue.seams import QueueSeams
from harness.queue.store import batch_in_flight, waiting_entries

#: The recent-merges window depth (stage-1 chunk-4 plan D3, §4).
MERGED_PULLS_LIMIT = 100


def _parse_aware_instant(raw: str) -> datetime:
    try:
        instant = datetime.fromisoformat(raw)
    except ValueError as error:
        raise Transport(f"gh timestamp was not ISO: {error}") from error
    if instant.tzinfo is None:
        raise Transport("gh timestamp was naive")
    return instant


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
    events: list[MergeEvent] = []
    for row in rows:
        pr = required_int(row, "number")
        raw_merged = required_str(row, "mergedAt")
        events.append(MergeEvent(pr=pr, merged_at=_parse_aware_instant(raw_merged)))
    return tuple(events)


def window_saturated(
    merges: Sequence[MergeEvent],
    limit: int,
    evidence_started_at: datetime | None = None,
) -> bool:
    """Whether the recent-merges window is full and every observed
    merge sits strictly after ``evidence_started_at`` (stage-1 chunk-4
    plan D3).

    When ``evidence_started_at`` is supplied, compares against
    ``min(merge.merged_at)`` (which equals ``merges[-1].merged_at`` for
    newest-first listings and stays honest on unsorted inputs). When
    omitted, a full window checks ``min(m.merged_at) > merges[-1].merged_at``.
    """
    if limit <= 0 or len(merges) < limit:
        return False
    oldest = min(merge.merged_at for merge in merges)
    boundary = evidence_started_at if evidence_started_at is not None else merges[-1].merged_at
    return oldest > boundary


def read_snapshot(
    seams: QueueSeams,
    *,
    evidence_started_at: datetime | None = None,
) -> QueueSnapshot:
    """Assemble :class:`QueueSnapshot` from the ledger and GitHub's
    recent merges into ``main`` (stage-1 chunk-4 plan D3-D4).

    Reads no git: the walk's entry decision needs no git state, while
    ``admit``'s ``main`` tree read stays in
    :mod:`harness.queue.landing`. When the merge window is saturated
    strictly after ``evidence_started_at``, appends a sentinel
    ``MergeEvent(pr=0, merged_at=boundary)`` so
    :func:`~harness.queue.decisions.nothing_merged_since` reads False
    without modifying chunk 1's strict-time comparison.
    """
    batch = batch_in_flight(seams.ledger)
    waiting = tuple(entry.pr for entry in waiting_entries(seams.ledger))
    raw = _raw_merged_pulls(seams.client, limit=MERGED_PULLS_LIMIT)
    merges = tuple(MergeEvent(pr=pr, merged_at=merged_at) for pr, merged_at in raw)
    if window_saturated(merges, MERGED_PULLS_LIMIT, evidence_started_at):
        sentinel_at = (
            evidence_started_at
            if evidence_started_at is not None
            else min(merge.merged_at for merge in merges)
        )
        merges = (*merges, MergeEvent(pr=0, merged_at=sentinel_at))
    return QueueSnapshot(batch=batch, waiting=waiting, merges=merges, main=None)
