"""The doctor seam (plan §3.5, tests 33-36): current copy, anchored
root, refuse-on-floor, copy removed after the run."""

from pathlib import Path

import pytest
from fixtures.capturing import RecordingRealRunner
from fixtures.git_repo import make_repo_pair

from harness.errors import Refused, Tooling
from harness.worktrees.doctor import DoctorRun, check


def test_check_runs_fetched_copy_with_anchored_root(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path)  # the fake doctor exits 0
    runner = RecordingRealRunner()
    scratch = tmp_path / "scratch"
    resolved = main.resolve()
    run = check(resolved, runner, scratch)
    assert isinstance(run, DoctorRun)
    assert run.exit_code == 0
    assert run.output_path.parent == scratch  # the injected scratch, never /tmp
    show_calls = [c for c in runner.calls if c[0] == "git" and "show" in c]
    assert show_calls == [
        ["git", "-C", str(resolved), "show", "origin/main:scripts/worktree-doctor.sh"]
    ]
    run_calls = [c for c in runner.calls if c[0] == "env"]
    assert run_calls == [["env", f"WORKTREE_DOCTOR_ROOT={resolved}", "bash", str(run.output_path)]]


def test_nonzero_doctor_refuses_with_doctorfloor(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path, doctor_exit=1)
    with pytest.raises(Refused) as refused:
        check(main.resolve(), RecordingRealRunner(), tmp_path / "scratch")
    assert refused.value.reason == "DoctorFloor"
    # D6: the captured stdout rides the refusal detail for the logstore
    # event — structural, not a text assertion on the message.
    assert isinstance(refused.value.detail().get("stdout"), str)


def test_doctor_copy_is_removed_after_run(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path, doctor_exit=1)
    scratch = tmp_path / "scratch"
    with pytest.raises(Refused):
        check(main.resolve(), RecordingRealRunner(), scratch)
    assert list(scratch.iterdir()) == []  # the stale-copy hazard is gone


def test_show_failure_is_tooling(tmp_path: Path) -> None:
    _upstream, main = make_repo_pair(tmp_path, doctor_exit=None)  # no doctor file
    with pytest.raises(Tooling):
        check(main.resolve(), RecordingRealRunner(), tmp_path / "scratch")
