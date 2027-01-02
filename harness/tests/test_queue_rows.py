"""The queue row types and mappers (stage-1 chunk-1 plan §5, §9): the
frozen dataclasses, the column tuples, and the drift law — an unknown
enum cell, a naive timestamp or a malformed tips cell is loud, never
guessed.
"""

import json
import sqlite3
from collections.abc import Iterator
from datetime import UTC, datetime
from pathlib import Path

import pytest

from harness.clock import FrozenClock
from harness.dispatch.ledger import connect, migrate
from harness.queue.errors import QueueRowDrift
from harness.queue.rows import (
    BATCH_TERMINAL,
    BatchState,
    EntryState,
    QueueBatch,
    QueueEntry,
)
from harness.queue.store import get_batch, get_entry

_NOW = datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC)
_CLOCK = FrozenClock(_NOW)
_SHA_A = "a" * 40
_SHA_B = "b" * 40


@pytest.fixture
def conn(tmp_path: Path) -> Iterator[sqlite3.Connection]:
    connection = connect(tmp_path / "ledger.db")
    migrate(connection)
    yield connection
    connection.close()


_ENTRY_COLUMNS = (
    "pr, branch, head_sha, evidence_run_id, evidence_started_at, state, batch_id, "
    "position, run_id, attempts, singleton, eject_reason, eject_detail, "
    "enqueued_at, updated_at"
)

_BATCH_COLUMNS = (
    "batch_id, state, base_sha, branch, pr, head_sha, tips_json, next_position, "
    "next_since, evidence_run_id, note, claimed_by, created_at, updated_at"
)


def _insert_entry(
    conn: sqlite3.Connection,
    *,
    pr: int = 101,
    state: str = "waiting",
    batch_id: int | None = None,
    position: int | None = None,
    attempts: int = 0,
    singleton: int = 0,
    evidence_started_at: str | None = None,
    eject_reason: str | None = None,
    eject_detail: str | None = None,
    enqueued_at: str | None = None,
) -> None:
    placeholders = ", ".join("?" * 15)
    conn.execute(
        f"INSERT INTO queue_entry ({_ENTRY_COLUMNS}) VALUES ({placeholders})",
        (
            pr,
            "feat/some-branch",
            _SHA_A,
            7,
            evidence_started_at or _NOW.isoformat(),
            state,
            batch_id,
            position,
            "walk-1",
            attempts,
            singleton,
            eject_reason,
            eject_detail,
            enqueued_at or _NOW.isoformat(),
            _NOW.isoformat(),
        ),
    )


def _insert_batch(
    conn: sqlite3.Connection,
    *,
    batch_id: int = 1,
    state: str = "building",
    tips: str = "[]",
    next_since: str | None = None,
    note: str | None = None,
    claimed_by: str | None = None,
) -> None:
    placeholders = ", ".join("?" * 14)
    conn.execute(
        f"INSERT INTO queue_batch ({_BATCH_COLUMNS}) VALUES ({placeholders})",
        (
            batch_id,
            state,
            _SHA_B,
            "queue/1",
            None,
            None,
            tips,
            1,
            next_since,
            None,
            note,
            claimed_by,
            _NOW.isoformat(),
            _NOW.isoformat(),
        ),
    )


def test_entry_row_round_trips_every_column(conn: sqlite3.Connection) -> None:
    _insert_entry(conn, pr=101)
    entry = get_entry(conn, 101)
    assert entry == QueueEntry(
        pr=101,
        branch="feat/some-branch",
        head_sha=_SHA_A,
        evidence_run_id=7,
        evidence_started_at=_NOW,
        state=EntryState.WAITING,
        batch_id=None,
        position=None,
        run_id="walk-1",
        attempts=0,
        singleton=False,
        eject_reason=None,
        eject_detail=None,
        enqueued_at=_NOW,
        updated_at=_NOW,
    )


def test_batch_row_decodes_tips_in_position_order(conn: sqlite3.Connection) -> None:
    _insert_batch(conn, tips=json.dumps(["t1", "t2"]))
    batch = get_batch(conn, 1)
    assert batch == QueueBatch(
        batch_id=1,
        state=BatchState.BUILDING,
        base_sha=_SHA_B,
        branch="queue/1",
        pr=None,
        head_sha=None,
        tips=("t1", "t2"),
        next_position=1,
        next_since=None,
        evidence_run_id=None,
        note=None,
        claimed_by=None,
        created_at=_NOW,
        updated_at=_NOW,
    )


@pytest.mark.parametrize("state", ["waiting", "batched", "landed", "ejected", "dropped"])
def test_every_entry_state_cell_reads(conn: sqlite3.Connection, state: str) -> None:
    _insert_entry(conn, pr=200, state=state)
    entry = get_entry(conn, 200)
    assert entry is not None
    assert entry.state is EntryState(state)


@pytest.mark.parametrize(
    "state",
    ["building", "testing", "green", "landing", "split", "landed", "aborted"],
)
def test_every_batch_state_cell_reads(conn: sqlite3.Connection, state: str) -> None:
    _insert_batch(conn, batch_id=9, state=state)
    batch = get_batch(conn, 9)
    assert batch is not None
    assert batch.state is BatchState(state)


def test_unknown_entry_state_cell_is_drift(conn: sqlite3.Connection) -> None:
    _insert_entry(conn, pr=101)
    conn.execute("UPDATE queue_entry SET state = 'bogus' WHERE pr = 101")
    with pytest.raises(QueueRowDrift):
        get_entry(conn, 101)


def test_unknown_batch_state_cell_is_drift(conn: sqlite3.Connection) -> None:
    _insert_batch(conn)
    conn.execute("UPDATE queue_batch SET state = 'bogus' WHERE batch_id = 1")
    with pytest.raises(QueueRowDrift):
        get_batch(conn, 1)


def test_naive_timestamp_cell_is_drift(conn: sqlite3.Connection) -> None:
    _insert_entry(conn, pr=101, evidence_started_at="2027-01-02T09:00:00")
    with pytest.raises(QueueRowDrift):
        get_entry(conn, 101)


def test_malformed_tips_cell_is_drift(conn: sqlite3.Connection) -> None:
    _insert_batch(conn, tips="not-json")
    with pytest.raises(QueueRowDrift):
        get_batch(conn, 1)
    conn.execute("UPDATE queue_batch SET tips_json = '\"just-a-string\"' WHERE batch_id = 1")
    with pytest.raises(QueueRowDrift):
        get_batch(conn, 1)


def test_missing_rows_read_none(conn: sqlite3.Connection) -> None:
    assert get_entry(conn, 404) is None
    assert get_batch(conn, 404) is None


def test_batch_terminal_states_are_the_designs_three() -> None:
    # The in-flight law (stage-1 plan §5): split, landed, aborted are
    # terminal; everything else is in flight.
    assert frozenset({BatchState.SPLIT, BatchState.LANDED, BatchState.ABORTED}) == BATCH_TERMINAL
