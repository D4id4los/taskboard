"""The dispatch verbs' CLI wiring (stage-1 plan §13 phase H; design
§13's verb rows).

The status verb renders from a ledger fixture through the whole CLI
stack; the run verb's flag validation is pinned at the usage slot.
"""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.intercept import InterceptRunner

from harness.cli import VERBS, Seams, main
from harness.clock import FrozenClock
from harness.dispatch.ledger import (
    connect,
    get_or_create_run,
    migrate,
    update_run,
)


def _seams(tmp_path: Path) -> Seams:
    return Seams(
        runner=InterceptRunner(),
        env={"HARNESS_HOME": str(tmp_path / "home")},
        isatty=False,
        clock=FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC)),
        sleeper=RecordingSleeper(),
        main_checkout=tmp_path,
        doctor_scratch_dir=tmp_path / "scratch",
    )


def test_dispatch_verbs_registered() -> None:
    for verb in ("run", "status", "resume", "finish", "abort"):
        spec = VERBS[("dispatch", verb)]
        assert spec.schema == f"harness/dispatch/{verb}"


def test_dispatch_run_requires_plan(tmp_path: Path) -> None:
    seams = _seams(tmp_path)
    # No --plan: usage (exit 4) before any child runs.
    assert main(["dispatch", "run", "--chunk", "9"], seams=seams) == 4
    assert main(["dispatch", "run"], seams=seams) == 4


def test_dispatch_status_renders_run_rows(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    home = tmp_path / "home"
    home.mkdir()
    conn = connect(home / "ledger.db")
    migrate(conn)
    run = get_or_create_run(
        conn,
        plan_path=".artifacts/plans/plan.md",
        plan_sha256="sha",
        chunk_id=9,
        clock=FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC)),
    )
    update_run(conn, run.run_id, pr=2399)
    conn.close()
    seams = _seams(tmp_path)
    assert main(["--json", "dispatch", "status"], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/dispatch/status"
    assert document["count"] == 1
    row = document["runs"][0]
    assert row["run_id"] == run.run_id
    assert row["state"] == "admitted"
    assert row["chunk"] == 9
    assert row["pr"] == 2399
