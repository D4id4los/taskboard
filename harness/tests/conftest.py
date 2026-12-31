"""Shared fixtures: the seams every harness test is a pure function over.

Three fixtures are mandated by the stage-1 plan (D3): ``fake_runner`` (a
:class:`harness.runner.FakeRunner` scripted with ``FakeResult`` values),
``fake_clock`` (a :class:`harness.clock.FrozenClock` pinned per test) and
``sleeper_recorder`` (records requested sleeps instead of sleeping — the
design §15 ``Sleeper`` analogue, test infrastructure only; the production
``Sleeper`` lands with the first chunk that needs one).

The session-scoped ``no_network_audit`` fixture (D10, #2465) makes the
fake world's integrity a suite property: a Python audit hook records
every audit event that implies reaching the network and the session
teardown asserts the record stays empty.
"""

import os
import sqlite3
import sys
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


# --- the no-network suite property (D10, #2465) ---

#: The audit events that imply REACHING the network. Deliberately not
#: ``socket.__new__``: that event also fires for socketpairs (asyncio's
#: and multiprocessing's self-pipes and similar wake-up pipes) with no
#: network touched — recording it would false-positive at session
#: teardown and name no test (the dispatcher's 2026-12-31 note).
_NETWORK_AUDIT_EVENTS = frozenset(
    {
        "socket.connect",
        "socket.getaddrinfo",
        "socket.gethostbyname",
        "socket.gethostbyaddr",
        "socket.sendto",
    }
)


class NetworkAuditRecorder:
    """The no-network fixture's recorder: every network-implying audit
    event is stamped with the current test id (``PYTEST_CURRENT_TEST``)
    so the teardown assertion names the offender."""

    def __init__(self) -> None:
        self.events: list[tuple[str, str | None]] = []

    def hook(self, event: str, args: tuple[object, ...]) -> None:
        if event in _NETWORK_AUDIT_EVENTS:
            self.events.append((event, os.environ.get("PYTEST_CURRENT_TEST")))


@pytest.fixture(scope="session", autouse=True)
def no_network_audit() -> Iterator[NetworkAuditRecorder]:
    """D10: the suite passes with an unauthenticated gh and with no
    network — as a PERMANENTLY proven property, not a check. The hook
    records instead of raising (a raising hook can be swallowed by a
    broad ``except`` in code under test; the teardown assert cannot);
    ``tests/test_no_network_audit.py`` proves the hook is installed
    and records, so the zero-assert can never pass vacuously."""
    recorder = NetworkAuditRecorder()
    sys.addaudithook(recorder.hook)
    yield recorder
    assert recorder.events == [], (
        "the harness suite reached the network: "
        f"{recorder.events!r} — every gh child must stay scripted "
        "(fixtures/intercept.py) and every bash child is a fixture "
        "row; a real gh or a real socket is a finding"
    )
