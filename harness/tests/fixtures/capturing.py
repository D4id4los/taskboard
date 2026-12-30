"""Recording runners: request-payload capture and real-child recording.

- :class:`CapturingRunner` — a fake that parses each ``--input`` file at
  the moment gh would have read it (write verbs unlink their request
  files best-effort after the call, D2.19, so the payload is only
  observable mid-flight).
- :class:`RecordingRealRunner` — delegates to :class:`RealRunner` and
  records every argv, so "zero ``worktree add`` calls" is observable
  while the child processes are real (the fixture-repo tests).
- :class:`ClockAdvancingRunner` — a fake that advances an injected clock
  by a fixed step per run, so elapsed-time outcomes (:class:`Warmed`)
  are observable without sleeping (D8/D9).
"""

import json
from collections.abc import Sequence
from datetime import datetime, timedelta
from pathlib import Path

from harness.runner import FakeResult, FakeRunner, RealRunner, RunResult


class MutableClock:
    """A test clock whose instant the test (or a runner fixture) moves.

    Library code sees the :class:`harness.clock.Clock` protocol only;
    ``tick`` is the test-side handle (the ``tokio::time::advance``
    analogue — time moves when the test says so, never on its own).
    """

    def __init__(self, instant: datetime) -> None:
        self._instant = instant

    def now(self) -> datetime:
        return self._instant

    def tick(self, delta: timedelta) -> None:
        self._instant = self._instant + delta


class ClockAdvancingSleeper:
    """The recording sleeper that advances a mutable clock by exactly
    the requested wait (design §15's virtual-time sleeper — the
    ``tokio::time::advance`` analogue): waits move virtual time, never
    the wall clock, so wait-bearing loops terminate deterministically."""

    def __init__(self, clock: MutableClock) -> None:
        self.clock = clock
        self.requested: list[float] = []

    def sleep(self, seconds: float) -> None:
        self.requested.append(seconds)
        self.clock.tick(timedelta(seconds=seconds))


class CapturingRunner(FakeRunner):
    """FakeRunner that records every ``--input`` file's parsed content."""

    def __init__(self, scripted: Sequence[FakeResult]) -> None:
        super().__init__(scripted)
        self.request_payloads: list[dict[str, object]] = []

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        elements = list(argv)
        for index, element in enumerate(elements):
            if element == "--input" and index + 1 < len(elements):
                self.request_payloads.append(
                    json.loads(Path(elements[index + 1]).read_text(encoding="utf-8"))
                )
        return super().run(argv, cwd=cwd)


class RecordingRealRunner(RealRunner):
    """The real runner plus the call record the fixture tests assert on."""

    def __init__(self) -> None:
        self.calls: list[list[str]] = []
        self.cwds: list[Path | None] = []

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        self.calls.append(list(argv))
        self.cwds.append(cwd)
        return super().run(argv, cwd=cwd)


class ClockAdvancingRunner(FakeRunner):
    """FakeRunner that advances a mutable clock by ``step`` per run.

    The clock is injected (a :class:`MutableClock`), so the test owns
    the mutation; the runner never reads the wall clock itself (D9).
    """

    def __init__(
        self, scripted: Sequence[FakeResult], clock: MutableClock, step: timedelta
    ) -> None:
        super().__init__(scripted)
        self._clock = clock
        self._step = step

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        result = super().run(argv, cwd=cwd)
        self._clock.tick(self._step)
        return result
