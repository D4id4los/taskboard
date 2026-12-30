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
from harness.runner import FakeResult


def _seams(tmp_path: Path, runner: InterceptRunner | None = None) -> Seams:
    return Seams(
        runner=runner if runner is not None else InterceptRunner(),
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


def _all_ready_seams(tmp_path: Path) -> Seams:
    """The scheduler's CLI fixture: a fresh harness home whose ledger
    already holds a live run row for the plan's one chunk, so nothing is
    eligible, nothing is in flight and nothing is landed — the refused
    path, with no child spawn. The entry classification's one gh list
    read is scripted (the live run's chunk holds no merged PR — its
    honest fact); an unscripted gh child is refused by the fixture."""
    home = tmp_path / "home"
    home.mkdir()
    conn = connect(home / "ledger.db")
    migrate(conn)
    get_or_create_run(
        conn,
        plan_path="dispatch-plan.md",
        plan_sha256="sha",
        chunk_id=9,
        clock=FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC)),
    )
    conn.close()
    runner = InterceptRunner()
    runner.script("gh", (FakeResult(returncode=0, stdout=b"[]"),))
    return _seams(tmp_path, runner)


def test_dispatch_run_all_ready_flag_accepted(tmp_path: Path) -> None:
    seams = _all_ready_seams(tmp_path)
    plan = tmp_path / "dispatch-plan.md"
    plan.write_text(
        "# [Plan] Fixture\n\n"
        "## 1. Chunk 9 — the fixture chunk (`dx/fixture-chunk`, #2399)\n\n"
        "- **Covers**: the fixture chunk.\n\n",
        encoding="utf-8",
    )
    # The ready precondition did not hold (the chunk's run is live);
    # refused with nothing changed — never usage, never a child spawn.
    assert main(["dispatch", "run", "--all-ready", "--plan", str(plan)], seams=seams) == 3


def test_dispatch_run_scheduler_flag_conflicts_are_usage(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    seams = _all_ready_seams(tmp_path)
    plan = tmp_path / "dispatch-plan.md"
    plan.write_text(
        "# [Plan] Fixture\n\n"
        "## 1. Chunk 9 — the fixture chunk (`dx/fixture-chunk`, #2399)\n\n"
        "- **Covers**: the fixture chunk.\n\n",
        encoding="utf-8",
    )
    # The positive control: --max-parallel inside the cap is accepted
    # (the same refused world, never exit 4).
    assert (
        main(
            [
                "--json",
                "dispatch",
                "run",
                "--all-ready",
                "--plan",
                str(plan),
                "--max-parallel",
                "3",
            ],
            seams=seams,
        )
        == 3
    )
    capsys.readouterr()  # drain the control's document
    refusals = (
        ["dispatch", "run", "--all-ready", "--plan", str(plan), "--chunk", "9"],
        ["dispatch", "run", "--all-ready", "--plan", str(plan), "--max-parallel", "5"],
        ["dispatch", "run", "--all-ready", "--plan", str(plan), "--max-parallel", "0"],
        ["dispatch", "run", "--all-ready", "--compressed", "--plan", str(plan)],
        ["dispatch", "run", "--needs", "9=8", "--plan", str(plan)],
        ["dispatch", "run", "--compressed", "--from", "watching", "--plan", str(plan)],
    )
    for argv in refusals:
        assert main(["--json", *argv], seams=seams) == 4
        document = json.loads(capsys.readouterr().out)
        assert document["error"]["kind"] == "Usage"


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
