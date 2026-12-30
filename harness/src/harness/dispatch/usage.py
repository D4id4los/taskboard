"""The usage report (design §5's ``usage report`` row, stage-1 chunk-9
plan D5): tokens and retries per (chunk, stage, model) from the
ledger's stage runs.

The module mirrors ``issues/due.py``'s shape (the house precedent):
the conn-taking read and the pure fold live together. The unknown
policy is the acceptance's pin — a stage with unknown usage is
reported as unknown, never as zero: a partial sum reads as fact and
understates spend, a zero coerces absence into data, and ``None`` plus
a count is the only honest rendering (design §12's explicit-null law
at the event layer, applied to the report).
"""

import json
import sqlite3
from collections.abc import Mapping
from dataclasses import dataclass

from harness.errors import Tooling

_USAGE_FIELDS = ("prompt_tokens", "completion_tokens", "total_tokens")


@dataclass(frozen=True)
class UsageRow:
    """One contributing stage run: the report's raw input."""

    chunk_id: int
    stage: int
    attempt: int
    model: str | None
    usage_json: str | None


@dataclass(frozen=True)
class UsageGroup:
    """One (chunk, stage, model) aggregate. A ``None`` token field means
    at least one contributing row's value is unknown — poison, never a
    partial sum and never zero; ``unknown_stages`` counts the wholly
    unknown rows so the known rows stay visible."""

    chunk: int
    stage: int
    model: str | None
    attempts: int
    retries: int
    prompt_tokens: int | None
    completion_tokens: int | None
    total_tokens: int | None
    unknown_stages: int


def _int_cell(value: object, cause: str) -> int:
    if isinstance(value, int) and not isinstance(value, bool):
        return value
    raise Tooling(cause)


def _text_cell(value: object) -> str | None:
    return value if isinstance(value, str) else None


def usage_rows(conn: sqlite3.Connection, *, since_started_at: str | None) -> tuple[UsageRow, ...]:
    """Every stage run joined to its run's chunk, ordered by the run's
    creation then the stage row's id; ``since_started_at`` filters on
    the row's start stamp (ISO compare)."""
    query = (
        "SELECT run.chunk_id, stage_run.stage, stage_run.attempt, stage_run.model, "
        "stage_run.usage_json FROM stage_run JOIN run ON stage_run.run_id = run.run_id"
    )
    parameters: tuple[object, ...] = ()
    if since_started_at is not None:
        query += " WHERE stage_run.started_at >= ?"
        parameters = (since_started_at,)
    query += " ORDER BY run.created_at, stage_run.id"
    rows = conn.execute(query, parameters).fetchall()
    return tuple(
        UsageRow(
            chunk_id=_int_cell(row[0], "usage row chunk_id is not an integer"),
            stage=_int_cell(row[1], "usage row stage is not an integer"),
            attempt=_int_cell(row[2], "usage row attempt is not an integer"),
            model=_text_cell(row[3]),
            usage_json=_text_cell(row[4]),
        )
        for row in rows
    )


def _row_document(usage_json: str | None) -> Mapping[str, int | None] | None:
    """One row's parsed usage document, or ``None`` when the row is
    wholly unknown: no exit was ever recorded (the crashed-child shape)
    or the stored text is not a JSON object (local corruption, read as
    absent — the ``due.parse_instant`` leniency)."""
    if usage_json is None:
        return None
    try:
        parsed = json.loads(usage_json)
    except ValueError:
        return None
    if not isinstance(parsed, dict):
        return None
    return parsed


def _is_unknown_row(document: Mapping[str, int | None] | None) -> bool:
    """A row is unknown when nothing was recorded, or every field is
    explicitly null (the backend-returned-nothing shape that
    ``usage_document`` writes)."""
    if document is None:
        return True
    return all(document.get(field) is None for field in _USAGE_FIELDS)


def _field_values(rows: tuple[UsageRow, ...], field: str) -> tuple[int, bool]:
    """The field's known sum and whether any contributing row lacks it —
    the per-field poison rule."""
    total = 0
    missing = False
    for row in rows:
        document = _row_document(row.usage_json)
        if document is None:
            missing = True
            continue
        value = document.get(field)
        if isinstance(value, int) and not isinstance(value, bool):
            total += value
        else:
            missing = True
    return total, missing


def aggregate_usage(rows: tuple[UsageRow, ...]) -> tuple[UsageGroup, ...]:
    """Group by (chunk, stage, model) ascending — groups without a
    model sort after modelled groups within their (chunk, stage); sum
    the attempts and retries; apply the unknown policy per token
    field."""
    grouped: dict[tuple[int, int, str | None], tuple[UsageRow, ...]] = {}
    for row in rows:
        key = (row.chunk_id, row.stage, row.model)
        grouped[key] = (*grouped.get(key, ()), row)
    groups: list[UsageGroup] = []
    for (chunk, stage, model), members in grouped.items():
        unknown_stages = sum(1 for row in members if _is_unknown_row(_row_document(row.usage_json)))
        fields = {field: _field_values(members, field) for field in _USAGE_FIELDS}
        groups.append(
            UsageGroup(
                chunk=chunk,
                stage=stage,
                model=model,
                attempts=len(members),
                retries=sum(max(row.attempt - 1, 0) for row in members),
                prompt_tokens=None if fields["prompt_tokens"][1] else fields["prompt_tokens"][0],
                completion_tokens=(
                    None if fields["completion_tokens"][1] else fields["completion_tokens"][0]
                ),
                total_tokens=None if fields["total_tokens"][1] else fields["total_tokens"][0],
                unknown_stages=unknown_stages,
            )
        )
    groups.sort(
        key=lambda group: (group.chunk, group.stage, group.model is None, group.model or "")
    )
    return tuple(groups)
