"""A recording runner over the real subprocess seam (plan D15).

Wraps :class:`harness.runner.RealRunner`, records every argv list it
delegates, and returns the real child's result — the machine interface
for pinning the mandated argv shapes and their order against real git,
and for the acceptance's "no ``--no-verify`` anywhere" assertion (the
recording runner is the oracle; a source-level scan would false-positive
on docstrings).
"""

from collections.abc import Sequence
from pathlib import Path

from harness.runner import RealRunner, RunResult


class RecordingRunner:
    """The delegating recorder: every child runs for real, every argv
    list stays observable."""

    def __init__(self) -> None:
        self._real = RealRunner()
        self.calls: list[list[str]] = []

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        self.calls.append(list(argv))
        return self._real.run(argv, cwd=cwd)
