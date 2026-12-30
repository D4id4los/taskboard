"""The wt verbs through ``main()`` (plan §3.11, tests 62-63, 66, 68):
fakes end-to-end through the injected Seams; the golden table with
fixed ids/shas; the doctor-floor telemetry; the watch loop."""

import json
from collections.abc import Sequence
from datetime import UTC, datetime
from pathlib import Path

import pytest

from harness.cli import Seams, main
from harness.clock import FrozenClock
from harness.runner import FakeResult, FakeRunner, RealRunner, RunResult
from harness.worktrees.status import watch

_SHA = "abcd1234" + "0" * 32
_MAIN = "/repo/main"
_WT = "/repo/taskboard-WT-feature-x"
_TARGET = "/repo-target/feature-x"

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))


def _porcelain() -> str:
    return (
        f"worktree {_MAIN}\nHEAD {_SHA}\nbranch refs/heads/main\n\n"
        f"worktree {_WT}\nHEAD {_SHA}\nbranch refs/heads/feature-x\n\n"
    )


def _scripted_status(tmp_path: Path) -> FakeRunner:
    """The exact wt-status call sequence over one at-tip, clean,
    pushed lane with no PR and no target dir (D1's order)."""
    return FakeRunner(
        [
            FakeResult(returncode=0, stdout=_SHA.encode()),  # origin/main tip
            FakeResult(returncode=0, stdout=_porcelain().encode()),  # porcelain batch
            FakeResult(returncode=0, stdout=b"0\n"),  # rev-list --count
            FakeResult(returncode=0),  # merge-base --is-ancestor
            FakeResult(returncode=0, stdout=_SHA.encode()),  # upstream sha
            FakeResult(returncode=0, stdout=b"0\t0\n"),  # left-right count
            FakeResult(returncode=0, stdout=b"[]"),  # gh pr list: no PR
            FakeResult(returncode=0, stdout=b"feature-x\n"),  # --slug
            FakeResult(returncode=0, stdout=f"{_TARGET}\n".encode()),  # --print-only
            FakeResult(returncode=1),  # du: the dir does not exist
        ]
    )


def _status_seams(tmp_path: Path, runner: FakeRunner) -> Seams:
    return Seams(
        runner=runner,
        env={"HARNESS_HOME": str(tmp_path / "home")},
        isatty=False,
        clock=_NOW,
        main_checkout=Path(_MAIN),
    )


def test_wt_status_json_envelope(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    code = main(
        ["--json", "wt", "status"], seams=_status_seams(tmp_path, _scripted_status(tmp_path))
    )
    document = json.loads(capsys.readouterr().out)
    assert code == 0
    assert document["schema"] == "harness/wt/status"
    assert document["v"] == 1
    assert document["count"] == 1
    row = document["worktrees"][0]
    assert row["class"] == "active"
    assert row["branch"] == "feature-x"
    assert row["head"] == _SHA
    assert row["at_tip"] is True
    assert row["pushed"] is True
    assert row["pr"] is None
    assert row["lease_live"] is False
    assert row["cwd_occupied"] is False
    assert row["target"]["path"] == _TARGET
    assert row["target"]["bytes_kib"] == 0


def test_wt_status_human_matches_golden(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    out_path = Path(__file__).resolve().parent / "goldens"
    code = main(["wt", "status"], seams=_status_seams(tmp_path, _scripted_status(tmp_path)))
    assert code == 0
    assert capsys.readouterr().out == (out_path / "wt_status_table.txt").read_text(encoding="utf-8")


def test_wt_create_doctor_floor_is_exit_three(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    from fixtures.git_repo import make_repo_pair

    pair = tmp_path / "pair"
    pair.mkdir()
    _upstream, main_repo = make_repo_pair(pair, doctor_exit=1)
    seams = Seams(
        runner=_RealRecordingShim(),
        env={
            "HARNESS_HOME": str(tmp_path / "home"),
            "TASKBOARD_TARGET_ROOT": str(tmp_path / "targets"),
        },
        isatty=False,
        clock=_NOW,
        main_checkout=main_repo.resolve(),
        doctor_scratch_dir=tmp_path / "scratch",
    )
    code = main(["--json", "wt", "create", "--branch", "feature-x"], seams=seams)
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert code == 3
    assert document["schema"] == "harness/wt/create"
    assert document["error"]["kind"] == "Refused"
    # The refusal event with the doctor's detail is in the logstore (P5).
    from harness.logstore import EventKind, show_events

    events = show_events(tmp_path / "home")
    assert [event.kind for event in events] == [EventKind.REFUSAL]
    assert events[0].data["verb"] == "wt.create"
    assert events[0].data["reason"] == "DoctorFloor"


class _RealRecordingShim(RealRunner):
    """RealRunner with a call record (the CLI-level create test needs
    real git for the fixture repo, recording for the assertions)."""

    def __init__(self) -> None:
        self.calls: list[list[str]] = []

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        self.calls.append(list(argv))
        return super().run(argv, cwd=cwd)


def test_watch_loop_renders_twice_then_stops(tmp_path: Path) -> None:
    """D18: the recorder-sleeper ends the loop after 2 sleeps — two
    renders, the interval sequence asserted, no wall clock."""
    rendered: list[int] = []
    collected: list[int] = []
    sleeps: list[float] = []

    class _EndsAfterTwo:
        def sleep(self, seconds: float) -> None:
            sleeps.append(seconds)
            if len(sleeps) >= 2:
                raise StopIteration

    def _collect() -> None:
        collected.append(1)

    with pytest.raises(StopIteration):
        watch(
            _collect,
            lambda frame: rendered.append(1),
            interval_seconds=30.0,
            sleeper=_EndsAfterTwo(),
            ticks=None,
        )
    assert len(rendered) == 2
    assert len(collected) == 2  # render(collect()) each tick
    assert sleeps == [30.0, 30.0]
