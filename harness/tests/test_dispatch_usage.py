"""The usage report (stage-1 chunk-9 plan D5): aggregation over the
ledger's stage runs, with the unknown-usage policy pinned — a stage
with unknown usage is reported as unknown, never as zero (poison, not
a partial sum: a partial sum reads as fact and understates spend).
"""

import json
import sqlite3
from collections.abc import Iterator
from datetime import UTC, datetime, timedelta
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.intercept import InterceptRunner

from harness.cli import Seams, main
from harness.clock import FrozenClock
from harness.dispatch.ledger import (
    connect,
    get_or_create_run,
    migrate,
    record_exit,
    record_spawn,
)
from harness.dispatch.usage import UsageRow, aggregate_usage, usage_rows
from harness.llm.client import TokenUsage, usage_document

_NOW = datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC)

_LATER = _NOW + timedelta(days=2)


def _doc(prompt: int, completion: int, total: int) -> str:
    return json.dumps(usage_document(TokenUsage(prompt, completion, total)))


def _spawn(
    conn: sqlite3.Connection,
    run_id: str,
    *,
    stage: int,
    attempt: int,
    model: str | None,
    started: datetime,
) -> int:
    return record_spawn(
        conn,
        run_id=run_id,
        stage=stage,
        attempt=attempt,
        agent_kind="planner",
        model=model,
        session_id=None,
        pid=None,
        boot_id=None,
        startticks=None,
        clock=FrozenClock(started),
    )


@pytest.fixture
def conn(tmp_path: Path) -> Iterator[sqlite3.Connection]:
    connection = connect(tmp_path / "ledger.db")
    migrate(connection)
    yield connection
    connection.close()


# --- the conn-level read (T24) ---


def test_usage_rows_reads_and_filters(conn: sqlite3.Connection) -> None:
    run_a = get_or_create_run(
        conn, plan_path="p", plan_sha256="a", chunk_id=8, clock=FrozenClock(_NOW)
    )
    spawn_1 = _spawn(conn, run_a.run_id, stage=1, attempt=1, model="m1", started=_NOW)
    record_exit(
        conn,
        spawn_1,
        exit_code=0,
        usage=TokenUsage(100, 40, 140),
        clock=FrozenClock(_NOW),
    )
    run_b = get_or_create_run(
        conn, plan_path="p", plan_sha256="b", chunk_id=9, clock=FrozenClock(_NOW)
    )
    _spawn(conn, run_b.run_id, stage=2, attempt=1, model=None, started=_LATER)
    # No record_exit for the second spawn: the crashed-child shape.
    assert usage_rows(conn, since_started_at=None) == (
        UsageRow(chunk_id=8, stage=1, attempt=1, model="m1", usage_json=_doc(100, 40, 140)),
        UsageRow(chunk_id=9, stage=2, attempt=1, model=None, usage_json=None),
    )
    cutoff = (_NOW + timedelta(days=1)).isoformat()
    assert usage_rows(conn, since_started_at=cutoff) == (
        UsageRow(chunk_id=9, stage=2, attempt=1, model=None, usage_json=None),
    )


# --- the pure aggregation (T22) ---


def test_usage_aggregates_groups() -> None:
    rows = (
        UsageRow(chunk_id=8, stage=1, attempt=1, model="glm-5.4", usage_json=_doc(100, 40, 140)),
        UsageRow(chunk_id=8, stage=1, attempt=2, model="glm-5.4", usage_json=_doc(200, 80, 280)),
        UsageRow(
            chunk_id=8, stage=2, attempt=1, model="glm-5.3-flash", usage_json=_doc(50, 20, 70)
        ),
        UsageRow(chunk_id=9, stage=0, attempt=1, model="glm-5.3-flash", usage_json=_doc(10, 5, 15)),
        UsageRow(
            chunk_id=9, stage=0, attempt=2, model="glm-5.3-flash", usage_json=_doc(20, 10, 30)
        ),
        UsageRow(chunk_id=9, stage=3, attempt=1, model=None, usage_json=_doc(5, 1, 6)),
    )
    groups = aggregate_usage(rows)
    assert [(group.chunk, group.stage, group.model) for group in groups] == [
        (8, 1, "glm-5.4"),
        (8, 2, "glm-5.3-flash"),
        (9, 0, "glm-5.3-flash"),
        (9, 3, None),
    ]
    first, second, fixup, third = groups
    # attempts is the row count; retries is the sum of (attempt - 1) —
    # the stage-0 fixup rounds count like any re-attempt.
    assert (first.attempts, first.retries) == (2, 1)
    assert (second.attempts, second.retries) == (1, 0)
    assert (fixup.attempts, fixup.retries) == (2, 1)
    assert (third.attempts, third.retries) == (1, 0)
    assert (first.prompt_tokens, first.completion_tokens, first.total_tokens) == (300, 120, 420)
    assert (fixup.prompt_tokens, fixup.completion_tokens, fixup.total_tokens) == (30, 15, 45)
    assert all(group.unknown_stages == 0 for group in groups)


# --- the unknown-usage policy (T23, the acceptance's pin) ---


def test_usage_unknown_is_never_zero() -> None:
    # (a) The lone crashed-child shape: no exit was ever recorded.
    (group,) = aggregate_usage((UsageRow(8, 1, 1, "m", None),))
    assert group.prompt_tokens is None
    assert group.completion_tokens is None
    assert group.total_tokens is None
    assert (group.attempts, group.retries, group.unknown_stages) == (1, 0, 1)
    # (b) Poison, not a partial sum: the known row's numbers never
    # leak into a group with an unknown contributor.
    (mixed,) = aggregate_usage(
        (
            UsageRow(8, 1, 1, "m", _doc(100, 40, 140)),
            UsageRow(8, 1, 2, "m", None),
        )
    )
    assert mixed.prompt_tokens is None
    assert mixed.completion_tokens is None
    assert mixed.total_tokens is None
    assert (mixed.attempts, mixed.retries, mixed.unknown_stages) == (2, 1, 1)
    # (c) The explicit-null document the backend-returned-nothing
    # shape writes: unknown, never zero.
    (nulls,) = aggregate_usage(
        (
            UsageRow(
                8,
                1,
                1,
                "m",
                json.dumps(
                    {
                        "prompt_tokens": None,
                        "completion_tokens": None,
                        "total_tokens": None,
                    }
                ),
            ),
        )
    )
    assert nulls.prompt_tokens is None
    assert nulls.completion_tokens is None
    assert nulls.total_tokens is None
    assert nulls.unknown_stages == 1
    # (d) Two known rows sum normally.
    (known,) = aggregate_usage(
        (
            UsageRow(8, 1, 1, "m", _doc(100, 40, 140)),
            UsageRow(8, 1, 2, "m", _doc(140, 40, 180)),
        )
    )
    assert (known.prompt_tokens, known.completion_tokens, known.total_tokens) == (240, 80, 320)
    assert known.unknown_stages == 0


# --- the CLI verb (T25) ---


def _seams(tmp_path: Path) -> Seams:
    return Seams(
        runner=InterceptRunner(),
        env={"HARNESS_HOME": str(tmp_path / "home")},
        isatty=False,
        clock=FrozenClock(_NOW),
        sleeper=RecordingSleeper(),
    )


def _fixture_ledger(home: Path) -> None:
    home.mkdir()
    conn = connect(home / "ledger.db")
    migrate(conn)
    run_a = get_or_create_run(
        conn, plan_path="p", plan_sha256="a", chunk_id=8, clock=FrozenClock(_NOW)
    )
    spawn_1 = _spawn(conn, run_a.run_id, stage=1, attempt=1, model="glm-5.4", started=_NOW)
    record_exit(conn, spawn_1, exit_code=0, usage=TokenUsage(100, 40, 140), clock=FrozenClock(_NOW))
    run_b = get_or_create_run(
        conn, plan_path="p", plan_sha256="b", chunk_id=9, clock=FrozenClock(_NOW)
    )
    _spawn(conn, run_b.run_id, stage=2, attempt=1, model=None, started=_LATER)
    conn.close()


def test_usage_report_cli(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    _fixture_ledger(tmp_path / "home")
    seams = _seams(tmp_path)
    assert main(["--json", "usage", "report"], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/usage/report"
    assert document["v"] == 1
    by_key = {
        (group["chunk"], group["stage"], group["model"]): group for group in document["groups"]
    }
    known = by_key[(8, 1, "glm-5.4")]
    assert (known["prompt_tokens"], known["completion_tokens"], known["total_tokens"]) == (
        100,
        40,
        140,
    )
    assert known["unknown_stages"] == 0
    unknown = by_key[(9, 2, None)]
    assert unknown["prompt_tokens"] is None
    assert unknown["attempts"] == 1
    assert unknown["unknown_stages"] == 1


def test_usage_report_since_filters(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    _fixture_ledger(tmp_path / "home")
    seams = _seams(tmp_path)
    assert main(["--json", "usage", "report", "--since", "+1d"], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    keys = [(group["chunk"], group["stage"]) for group in document["groups"]]
    assert keys == [(9, 2)]
