"""The cache and gates verbs through ``main()`` (plan §3.11, tests
64-65, 67): fakes end-to-end through the injected Seams; the golden
table with a fixed fixture root."""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest

from harness.cli import Seams, main
from harness.clock import FrozenClock
from harness.runner import FakeResult, FakeRunner

_SHA = "abcd1234" + "0" * 32
_MAIN = "/repo/main"
_WT = "/repo/taskboard-WT-feature-x"

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))

_MEMORY_FREE = (
    b"memory-gate: lock is FREE: /repo/.git/memory-gate.lock\n"
    b"memory-gate: MemAvailable 22000 MiB (floor: 8192 MiB)\n"
)
_QUALITY_HELD = (
    b"run-quality-gates: lock is HELD: /repo/.git/quality-gates.lock\n"
    b"  holder info (best effort):\n"
    b"run-quality-gates: MemAvailable 15000 MiB (floor: 8192 MiB)\n"
    b"  waiting: agent-1\n"
)


def _porcelain() -> str:
    return (
        f"worktree {_MAIN}\nHEAD {_SHA}\nbranch refs/heads/main\n\n"
        f"worktree {_WT}\nHEAD {_SHA}\nbranch refs/heads/feature-x\n\n"
    )


def _scripted_cache(tmp_path: Path) -> FakeRunner:
    """The collect sequence, then one du per planted target dir (sorted
    order: anonymous first)."""
    return FakeRunner(
        [
            FakeResult(returncode=0, stdout=_SHA.encode()),
            FakeResult(returncode=0, stdout=_porcelain().encode()),
            FakeResult(returncode=0, stdout=b"0\n"),
            FakeResult(returncode=0),
            FakeResult(returncode=0, stdout=_SHA.encode()),
            FakeResult(returncode=0, stdout=b"0\t0\n"),
            FakeResult(returncode=0, stdout=b"[]"),
            FakeResult(returncode=0, stdout=b"feature-x\n"),
            FakeResult(returncode=0, stdout=b"/repo-target/feature-x\n"),
            FakeResult(returncode=1),
            FakeResult(returncode=0, stdout=b"4\t/tmp/x\n"),  # du anonymous
            FakeResult(returncode=0, stdout=b"4\t/tmp/x\n"),  # du feature-x
        ]
    )


def _cache_seams(tmp_path: Path, runner: FakeRunner) -> Seams:
    targets = tmp_path / "targets"
    marked = targets / "feature-x"
    marked.mkdir(parents=True)
    (marked / ".taskboard-branch").write_text("feature-x\n", encoding="utf-8")
    (targets / "anonymous").mkdir()
    return Seams(
        runner=runner,
        env={
            "HARNESS_HOME": str(tmp_path / "home"),
            "TASKBOARD_TARGET_ROOT": str(targets),
        },
        isatty=False,
        clock=_NOW,
        main_checkout=Path(_MAIN),
    )


def test_cache_status_json_envelope(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    code = main(
        ["--json", "cache", "status"], seams=_cache_seams(tmp_path, _scripted_cache(tmp_path))
    )
    document = json.loads(capsys.readouterr().out)
    assert code == 0
    assert document["schema"] == "harness/cache/status"
    assert document["v"] == 1
    assert document["target_root"] == str(tmp_path / "targets")
    dirs = {d["path"]: d for d in document["dirs"]}
    assert len(dirs) == 2
    marked = dirs[str(tmp_path / "targets" / "feature-x")]
    assert marked["branch"] == "feature-x"
    assert marked["bytes_kib"] == 4
    assert marked["warm"] is False
    assert marked["used_by"] == _WT
    assert marked["class"] == "active"
    anonymous = dirs[str(tmp_path / "targets" / "anonymous")]
    assert anonymous["branch"] is None
    assert anonymous["class"] == "never proven"


def test_cache_status_human_matches_golden(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    goldens = Path(__file__).resolve().parent / "goldens"
    code = main(["cache", "status"], seams=_cache_seams(tmp_path, _scripted_cache(tmp_path)))
    assert code == 0
    assert capsys.readouterr().out == (goldens / "cache_status_table.txt").read_text(
        encoding="utf-8"
    )


def test_gates_status_via_main_exit_zero(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=_MEMORY_FREE),
            FakeResult(returncode=0, stdout=_QUALITY_HELD),  # HELD: still exit 0
        ]
    )
    seams = Seams(
        runner=runner,
        env={"HARNESS_HOME": str(tmp_path / "home")},
        isatty=False,
        clock=_NOW,
        main_checkout=Path(_MAIN),
    )
    code = main(["--json", "gates", "status"], seams=seams)
    document = json.loads(capsys.readouterr().out)
    assert code == 0  # the parity law: a status query never refuses
    assert document["schema"] == "harness/gates/status"
    assert document["v"] == 1
    assert document["memory_gate"]["lock"] == "free"
    assert document["memory_gate"]["mem_available_mib"] == 22000
    assert document["quality_gates"]["lock"] == "held"
    assert document["quality_gates"]["queue"] == [
        "  holder info (best effort):",
        "  waiting: agent-1",
    ]
