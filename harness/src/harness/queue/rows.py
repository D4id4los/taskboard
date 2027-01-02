"""The queue row types and mappers (stage-1 chunk-1 plan §5): the
frozen dataclasses over the schema-v3 tables, the column tuples in DDL
order, and the drift law — an unknown enum cell, a naive timestamp or a
malformed tips cell raises :class:`~harness.queue.errors.QueueRowDrift`,
loud, never guessed (the ledger's ``_int_cell`` law applied to the
queue's richer cells).
"""

import enum
import json
from dataclasses import dataclass
from datetime import datetime

from harness.queue.errors import QueueRowDrift


class EntryState(enum.StrEnum):
    """The queue entry's states (design plan §5's DDL comment)."""

    WAITING = "waiting"
    BATCHED = "batched"
    LANDED = "landed"
    EJECTED = "ejected"
    DROPPED = "dropped"


class BatchState(enum.StrEnum):
    """The batch's states (design plan §5's DDL comment)."""

    BUILDING = "building"
    TESTING = "testing"
    GREEN = "green"
    LANDING = "landing"
    SPLIT = "split"
    LANDED = "landed"
    ABORTED = "aborted"


#: A batch in one of these states is finished; exactly one batch outside
#: them may exist (the in-flight law, design plan D10/D8).
BATCH_TERMINAL: frozenset[BatchState] = frozenset(
    {BatchState.SPLIT, BatchState.LANDED, BatchState.ABORTED}
)


@dataclass(frozen=True)
class QueueEntry:
    """One ``queue_entry`` row; column order follows the DDL."""

    pr: int
    branch: str
    head_sha: str
    evidence_run_id: int
    evidence_started_at: datetime
    state: EntryState
    batch_id: int | None
    position: int | None
    run_id: str | None
    attempts: int
    singleton: bool
    eject_reason: str | None
    eject_detail: str | None
    enqueued_at: datetime
    updated_at: datetime


@dataclass(frozen=True)
class QueueBatch:
    """One ``queue_batch`` row; column order follows the DDL. ``tips``
    holds TREE ids — ``HEAD^{tree}`` at each position, in order (plan
    D17) — never commit SHAs: GitHub's rebase-merge writes new SHAs,
    so only a tree can match ``main`` after a landing."""

    batch_id: int
    state: BatchState
    base_sha: str
    branch: str
    pr: int | None
    head_sha: str | None
    tips: tuple[str, ...]
    next_position: int
    next_since: datetime | None
    evidence_run_id: int | None
    note: str | None
    claimed_by: str | None
    created_at: datetime
    updated_at: datetime


_ENTRY_COLUMNS = (
    "pr, branch, head_sha, evidence_run_id, evidence_started_at, state, batch_id, "
    "position, run_id, attempts, singleton, eject_reason, eject_detail, "
    "enqueued_at, updated_at"
)

_BATCH_COLUMNS = (
    "batch_id, state, base_sha, branch, pr, head_sha, tips_json, next_position, "
    "next_since, evidence_run_id, note, claimed_by, created_at, updated_at"
)


def _int_cell(value: object) -> int:
    """A required SQLite integer cell; anything else is schema drift —
    loud, never guessed."""
    if isinstance(value, int) and not isinstance(value, bool):
        return value
    raise QueueRowDrift("a queue row carried a non-integer cell")


def _int_or_none(value: object) -> int | None:
    if value is None:
        return None
    return _int_cell(value)


def _str_cell(value: object) -> str:
    if isinstance(value, str):
        return value
    raise QueueRowDrift("a queue row carried a non-text cell")


def _str_or_none(value: object) -> str | None:
    if value is None:
        return None
    return _str_cell(value)


def _instant_cell(value: object) -> datetime:
    """A required aware ISO instant (plan D3): a naive stamp or a
    non-ISO cell is drift."""
    stamp = _str_cell(value)
    try:
        moment = datetime.fromisoformat(stamp)
    except ValueError:
        raise QueueRowDrift("a queue row carried a non-ISO timestamp") from None
    if moment.tzinfo is None:
        raise QueueRowDrift("a queue row carried a naive timestamp")
    return moment


def _instant_or_none(value: object) -> datetime | None:
    if value is None:
        return None
    return _instant_cell(value)


def _entry_state_cell(value: object) -> EntryState:
    cell = _str_cell(value)
    try:
        return EntryState(cell)
    except ValueError:
        raise QueueRowDrift("a queue row carried an unknown entry-state cell") from None


def _batch_state_cell(value: object) -> BatchState:
    cell = _str_cell(value)
    try:
        return BatchState(cell)
    except ValueError:
        raise QueueRowDrift("a queue row carried an unknown batch-state cell") from None


def _tips_cell(value: object) -> tuple[str, ...]:
    """The ``tips_json`` cell as a tuple in position order; a cell that
    is not a JSON list of strings is drift (plan D3)."""
    raw: object
    try:
        raw = json.loads(_str_cell(value))
    except json.JSONDecodeError:
        raise QueueRowDrift("a queue row carried a malformed tips cell") from None
    if not isinstance(raw, list) or not all(isinstance(tip, str) for tip in raw):
        raise QueueRowDrift("a queue row carried a malformed tips cell")
    return tuple(raw)


def _entry_of(row: tuple[object, ...]) -> QueueEntry:
    return QueueEntry(
        pr=_int_cell(row[0]),
        branch=_str_cell(row[1]),
        head_sha=_str_cell(row[2]),
        evidence_run_id=_int_cell(row[3]),
        evidence_started_at=_instant_cell(row[4]),
        state=_entry_state_cell(row[5]),
        batch_id=_int_or_none(row[6]),
        position=_int_or_none(row[7]),
        run_id=_str_or_none(row[8]),
        attempts=_int_cell(row[9]),
        singleton=bool(row[10]),
        eject_reason=_str_or_none(row[11]),
        eject_detail=_str_or_none(row[12]),
        enqueued_at=_instant_cell(row[13]),
        updated_at=_instant_cell(row[14]),
    )


def _batch_of(row: tuple[object, ...]) -> QueueBatch:
    return QueueBatch(
        batch_id=_int_cell(row[0]),
        state=_batch_state_cell(row[1]),
        base_sha=_str_cell(row[2]),
        branch=_str_cell(row[3]),
        pr=_int_or_none(row[4]),
        head_sha=_str_or_none(row[5]),
        tips=_tips_cell(row[6]),
        next_position=_int_cell(row[7]),
        next_since=_instant_or_none(row[8]),
        evidence_run_id=_int_or_none(row[9]),
        note=_str_or_none(row[10]),
        claimed_by=_str_or_none(row[11]),
        created_at=_instant_cell(row[12]),
        updated_at=_instant_cell(row[13]),
    )
