"""The SubprocessRunner protocol: argv lists in, a typed result out."""

import sys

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
