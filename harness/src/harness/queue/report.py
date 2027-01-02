"""``queue status``'s document and table (stage-1 chunk-2 plan §9, D12):
the ledger facts only — no ``gh``, no git child, and no SQL of its own
(the readers are the store's). The JSON document carries the in-flight
batch with its members in position order (design §6), the waiting
entries in readiness order and the ejected/dropped entries newest
first; the human table renders the same document. Exit 0 always — a
report never refuses."""

import sqlite3
from collections.abc import Mapping
from dataclasses import asdict

from harness.output import render_table
from harness.queue.rows import EntryState, QueueBatch, QueueEntry
from harness.queue.store import batch_in_flight, ejected_entries, members_of, waiting_entries
from harness.status import QueueBatchStatus, QueueStatusSection

#: The table's one header row; the CLI renders the same rows. The
#: queue-specific spelling avoids the worktrees-status name it would
#: otherwise collide with in the CLI's namespace.
QUEUE_STATUS_HEADERS = ("kind", "id", "state", "detail")


def _batch_document(batch: QueueBatch) -> dict[str, object]:
    """The JSON projection of the batch row: datetimes as ISO strings,
    the tips as a list."""
    document: dict[str, object] = asdict(batch)
    document["state"] = batch.state.value
    document["tips"] = list(batch.tips)
    document["next_since"] = batch.next_since.isoformat() if batch.next_since is not None else None
    document["created_at"] = batch.created_at.isoformat()
    document["updated_at"] = batch.updated_at.isoformat()
    return document


def _entry_document(entry: QueueEntry) -> dict[str, object]:
    """The JSON projection of one entry row: the facts triage reads."""
    return {
        "pr": entry.pr,
        "state": entry.state.value,
        "branch": entry.branch,
        "head_sha": entry.head_sha,
        "batch_id": entry.batch_id,
        "position": entry.position,
        "singleton": entry.singleton,
        "attempts": entry.attempts,
        "eject_reason": entry.eject_reason,
        "eject_detail": entry.eject_detail,
    }


def status_document(conn: sqlite3.Connection) -> dict[str, object]:
    """The ``harness/queue/status`` v1 payload (D12): the in-flight
    batch (with ``members`` in position order) or null, the waiting
    entries, the ejected ones."""
    batch = batch_in_flight(conn)
    in_flight: dict[str, object] | None = None
    if batch is not None:
        in_flight = _batch_document(batch)
        in_flight["members"] = [
            _entry_document(entry) for entry in members_of(conn, batch.batch_id)
        ]
    return {
        "in_flight": in_flight,
        "waiting": [_entry_document(entry) for entry in waiting_entries(conn)],
        "ejected": [_entry_document(entry) for entry in ejected_entries(conn)],
    }


def _detail_of(entry: Mapping[str, object]) -> str:
    """The human detail cell: the ejection's evidence, or the branch
    (the singleton mark appended)."""
    reason = entry.get("eject_reason")
    detail = entry.get("eject_detail")
    if isinstance(reason, str):
        return f"{reason}: {detail}"
    if isinstance(detail, str):
        return detail
    branch = entry.get("branch")
    if entry.get("singleton") is True and isinstance(branch, str):
        return f"{branch} singleton"
    return branch if isinstance(branch, str) else ""


def _member_detail(entry: Mapping[str, object]) -> str:
    """A member's detail cell: its position in the landing order."""
    return f"position {entry.get('position')}"


def queue_status_rows(doc: Mapping[str, object]) -> tuple[tuple[str, ...], ...]:
    """The table's rows over the document: the batch, then its members
    in position order, then the waiting entries, then the ejected
    ones."""
    rows: list[tuple[str, ...]] = []
    in_flight = doc.get("in_flight")
    if isinstance(in_flight, Mapping):
        tips = in_flight.get("tips")
        rows.append(
            (
                "batch",
                str(in_flight.get("batch_id")),
                str(in_flight.get("state")),
                f"{in_flight.get('branch')} pr {in_flight.get('pr') or '-'} "
                f"tips {len(tips) if isinstance(tips, list) else 0}",
            )
        )
        for entry in _entries_of(in_flight, "members"):
            rows.append(
                ("member", str(entry.get("pr")), str(entry.get("state")), _member_detail(entry))
            )
    for entry in _entries_of(doc, "waiting"):
        rows.append(("waiting", str(entry.get("pr")), str(entry.get("state")), _detail_of(entry)))
    for entry in _entries_of(doc, "ejected"):
        rows.append(("ejected", str(entry.get("pr")), str(entry.get("state")), _detail_of(entry)))
    return tuple(rows)


def _entries_of(doc: Mapping[str, object], key: str) -> list[Mapping[str, object]]:
    """The document's entry rows under ``key``: the mapping rows only —
    the JSON payload still carries anything else verbatim."""
    entries = doc.get(key)
    if not isinstance(entries, list):
        return []
    return [entry for entry in entries if isinstance(entry, Mapping)]


def status_table(doc: Mapping[str, object]) -> str:
    """The human table over the document — the golden's bytes."""
    return render_table(
        QUEUE_STATUS_HEADERS, queue_status_rows(doc), ascii_mode=False, colour=False
    )


def merge_queue_section(ledger: sqlite3.Connection) -> QueueStatusSection:
    """The ``queue`` section of ``harness status`` (stage-1 chunk-4 plan
    D17): the waiting and ejected counts and the in-flight batch's
    summary — the ledger facts only, read through the store's readers,
    so the CLI holds none of the arithmetic."""
    batch = batch_in_flight(ledger)
    summary: QueueBatchStatus | None = None
    if batch is not None:
        members = members_of(ledger, batch.batch_id)
        summary = QueueBatchStatus(
            batch_id=batch.batch_id,
            state=batch.state.value,
            landed=sum(1 for member in members if member.state is EntryState.LANDED),
            size=len(members),
        )
    return QueueStatusSection(
        waiting=len(waiting_entries(ledger)),
        ejected=len(ejected_entries(ledger)),
        batch=summary,
    )
