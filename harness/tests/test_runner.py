"""The SubprocessRunner protocol: argv lists in, a typed result out.

The ``cwd`` seam (chunk 10, plan D8): ``None`` inherits the caller's
directory (today's behaviour); a path runs the child there — the
verification pair executes at the rewritten tip's tree.
"""

import subprocess
import sys
from pathlib import Path

from harness.runner import FakeResult, FakeRunner, RealRunner


def test_real_runner_runs_argv_and_captures_streams() -> None:
    # A local interpreter subprocess: a process boundary, not a network.
    result = RealRunner().run([sys.executable, "-c", "print('ok')"])
    assert result.returncode == 0
    assert result.stdout == b"ok\n"
    assert result.stderr == b""


def test_real_runner_surfaces_nonzero_exit() -> None:
    # A failing child is data, never a raise.
    result = RealRunner().run([sys.executable, "-c", "raise SystemExit(3)"])
    assert result.returncode == 3


def test_fake_runner_replays_scripted_results_in_order() -> None:
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"a"),
            FakeResult(returncode=7, stderr=b"x"),
        ]
    )
    first = runner.run(["echo", "a"])
    second = runner.run(["echo", "b"])
    assert first.returncode == 0
    assert first.stdout == b"a"
    assert second.returncode == 7
    assert second.stderr == b"x"
    assert runner.calls == [["echo", "a"], ["echo", "b"]]


def test_real_runner_cwd_runs_in_directory(tmp_path: Path) -> None:
    # The child runs in the injected directory: git resolves that tree's
    # toplevel, not the caller's (D8; git is real, the repo is throwaway).
    repo = tmp_path / "repo"
    repo.mkdir()
    subprocess.run(["git", "init", "-q", str(repo)], check=True, capture_output=True)
    result = RealRunner().run(["git", "rev-parse", "--show-toplevel"], cwd=repo)
    assert result.returncode == 0
    assert Path(result.stdout.decode().strip()) == repo


def test_fake_runner_records_cwd(tmp_path: Path) -> None:
    # The fake records the kwarg in a parallel list; the argv record's
    # shape is unchanged (D8 — no landed call-shape assertion breaks).
    runner = FakeRunner([FakeResult(returncode=0, stdout=b"x")])
    target = tmp_path / "wt"
    target.mkdir()
    result = runner.run(["echo", "a"], cwd=target)
    assert result.returncode == 0
    assert runner.cwds == [target]
    assert runner.calls == [["echo", "a"]]
