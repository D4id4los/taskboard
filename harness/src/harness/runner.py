"""The subprocess seam: argv lists in, a typed result out.

Every process spawn in the package goes through a
:class:`SubprocessRunner` so tests script :class:`FakeResult` values
instead of running children. This module never knows what git is — the
caller composes the argv.
"""

import subprocess
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Protocol

from harness.errors import Tooling


@dataclass(frozen=True)
class RunResult:
    """What one child process did."""

    argv: tuple[str, ...]
    returncode: int
    stdout: bytes
    stderr: bytes


@dataclass(frozen=True)
class FakeResult:
    """A scripted outcome a :class:`FakeRunner` replays."""

    returncode: int = 0
    stdout: bytes = b""
    stderr: bytes = b""


class SubprocessRunner(Protocol):
    """The one way the package starts a child process."""

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        """Run ``argv`` and capture its streams; never raise for a
        nonzero child exit. ``cwd=None`` inherits the caller's directory;
        a path runs the child there (the verification pair executes at
        the rewritten tip's tree, plan D8)."""
        ...


class RealRunner:
    """The production runner around :func:`subprocess.run`."""

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        completed = subprocess.run(
            list(argv),
            capture_output=True,
            check=False,
            cwd=cwd,
        )
        return RunResult(
            argv=tuple(argv),
            returncode=completed.returncode,
            stdout=completed.stdout,
            stderr=completed.stderr,
        )


class FakeRunner:
    """Replays scripted results in order and records every call.

    The script is installed by the constructor or by :meth:`replay` —
    never by assigning ``_scripted``: that leaves the cursor where the
    previous script was consumed, so the next call runs dry.
    """

    def __init__(self, scripted: Sequence[FakeResult]) -> None:
        self._scripted = list(scripted)
        self._cursor = 0
        self.calls: list[list[str]] = []
        self.cwds: list[Path | None] = []

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        self.calls.append(list(argv))
        self.cwds.append(cwd)
        if self._cursor >= len(self._scripted):
            # Consumed: a fresh script needs replay(), which rewinds
            # the cursor together with it.
            raise Tooling("FakeRunner ran dry: script another result")
        result = self._scripted[self._cursor]
        self._cursor += 1
        return RunResult(
            argv=tuple(argv),
            returncode=result.returncode,
            stdout=result.stdout,
            stderr=result.stderr,
        )

    def replay(self, scripted: Sequence[FakeResult]) -> None:
        """Install ``scripted`` as the script to serve next, from its
        first result, however far the previous script was consumed.

        After :meth:`replay` the next ``len(scripted)`` :meth:`run`
        calls return those results in order, each stamped with the
        caller's argv, and the call after them raises :class:`Tooling`.
        The record — ``calls`` and ``cwds`` — is kept: it holds what
        happened, and this changes only what happens next.
        """
        self._scripted = list(scripted)
        self._cursor = 0
