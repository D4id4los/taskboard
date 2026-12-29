"""Shared fixtures: the seams every harness test is a pure function over.

Three fixtures are mandated by the stage-1 plan (D3): ``fake_runner`` (a
:class:`harness.runner.FakeRunner` scripted with ``FakeResult`` values),
``fake_clock`` (a :class:`harness.clock.FrozenClock` pinned per test) and
``sleeper_recorder`` (records requested sleeps instead of sleeping — the
design §15 ``Sleeper`` analogue, test infrastructure only; the production
``Sleeper`` lands with the first chunk that needs one).
"""

import sqlite3
from collections.abc import Iterator
from dataclasses import dataclass, field
from datetime import UTC, datetime
from pathlib import Path
from typing import Protocol

import pytest

from harness.clock import FrozenClock
from harness.issues import store
from harness.runner import FakeRunner


class Sleeper(Protocol):
    """What wait-bearing library code will inject from chunk 2 on."""

    def sleep(self, seconds: float) -> None:
        """Pause for ``seconds`` — recorded, never slept, under test."""


@dataclass
class RecordingSleeper:
    """The Sleeper fake: a script of requested waits, no clock touched."""

    requested: list[float] = field(default_factory=list)

    def sleep(self, seconds: float) -> None:
        self.requested.append(seconds)


@pytest.fixture
def fake_runner() -> FakeRunner:
    return FakeRunner([])


@pytest.fixture
def fake_clock() -> FrozenClock:
    return FrozenClock(datetime(2026, 1, 1, 12, 0, 0, tzinfo=UTC))


@pytest.fixture
def sleeper_recorder() -> RecordingSleeper:
    return RecordingSleeper()


@pytest.fixture
def tmp_store(tmp_path: Path) -> Iterator[sqlite3.Connection]:
    """A migrated store connection over a throwaway SQLite file."""
    conn = store.connect(tmp_path / "issues.db")
    store.migrate(conn)
    yield conn
    conn.close()
