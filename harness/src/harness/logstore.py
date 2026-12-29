"""The JSONL event log (design §6).

Layout: ``<home>/logs/events-YYYY-MM-DD.jsonl``, append-only, one JSON
object per line. Writers take a per-file flock around one ``O_APPEND``
write of a whole line; readers never lock. A payload over 4 KiB spills
to a file and the event carries ``payload_path``/``payload_bytes``/
``payload_sha256``. The redactor (from :mod:`harness.output`) runs
before anything is written.
"""

import enum
import fcntl
import hashlib
import json
import os
import uuid
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import Protocol

from harness.clock import Clock
from harness.errors import Usage
from harness.output import ENVELOPE_VERSION, redact

#: A data payload above this many bytes is written to a file, never
#: inlined into the log line.
PAYLOAD_SPILL_BYTES = 4096


class EventKind(enum.Enum):
    """The nine event kinds of design §6 — the vocabulary is law."""

    GH_READ = "gh.read"
    GH_WRITE = "gh.write"
    LLM_CALL = "llm.call"
    AGENT_SPAWN = "agent.spawn"
    AGENT_EXIT = "agent.exit"
    GATE_RUN = "gate.run"
    STATE_TRANSITION = "state.transition"
    REFUSAL = "refusal"
    NOTE = "note"


@dataclass(frozen=True)
class Event:
    """One log line's typed content (the design §6 envelope)."""

    ts: str
    v: int
    event_id: str
    kind: EventKind
    actor: str
    data: Mapping[str, object]
    run_id: str | None = None
    chunk_id: str | None = None
    stage: int | None = None
    payload_path: str | None = None
    payload_bytes: int | None = None
    payload_sha256: str | None = None


def make_event(
    kind: EventKind,
    actor: str,
    data: Mapping[str, object],
    *,
    clock: Clock,
    run_id: str | None = None,
    chunk_id: str | None = None,
    stage: int | None = None,
) -> Event:
    """Stamp an event: ts from the injected clock, a fresh event id."""
    return Event(
        ts=clock.now().isoformat(),
        v=ENVELOPE_VERSION,
        event_id=uuid.uuid4().hex,
        kind=kind,
        actor=actor,
        data=data,
        run_id=run_id,
        chunk_id=chunk_id,
        stage=stage,
    )


class FileLock(Protocol):
    """The writer lock seam (D6): the real flock, or a recording fake."""

    def acquire(self) -> None:
        """Take the lock."""
        ...

    def release(self) -> None:
        """Drop the lock."""
        ...


class FcntlLock:
    """The real per-file ``flock(LOCK_EX)`` on the log file itself."""

    def __init__(self, path: Path) -> None:
        self._path = path
        self._fd: int | None = None

    def acquire(self) -> None:
        self._path.parent.mkdir(parents=True, exist_ok=True)
        self._fd = os.open(self._path, os.O_WRONLY | os.O_CREAT, 0o644)
        fcntl.flock(self._fd, fcntl.LOCK_EX)

    def release(self) -> None:
        if self._fd is not None:
            fcntl.flock(self._fd, fcntl.LOCK_UN)
            os.close(self._fd)
            self._fd = None


@dataclass(frozen=True)
class EventStore:
    """Where the log lives: the harness home (and its logs/ subtree)."""

    home: Path

    @property
    def logs_dir(self) -> Path:
        return self.home / "logs"


def event_document(event: Event) -> dict[str, object]:
    """The JSON document of one event — the write path and the log
    verbs' ``events`` payload share it, so both sides never drift."""
    document: dict[str, object] = {
        "ts": event.ts,
        "v": event.v,
        "event_id": event.event_id,
        "kind": event.kind.value,
        "actor": event.actor,
        "data": dict(event.data),
    }
    for name, value in (
        ("run_id", event.run_id),
        ("chunk_id", event.chunk_id),
        ("stage", event.stage),
    ):
        if value is not None:
            document[name] = value
    if event.payload_path is not None:
        document["payload_path"] = event.payload_path
        document["payload_bytes"] = event.payload_bytes
        document["payload_sha256"] = event.payload_sha256
    return document


def append(
    store: EventStore,
    event: Event,
    *,
    lock: FileLock | None = None,
    payload_dir: Path | None = None,
) -> None:
    """Append one event as one redacted JSON line under the flock.

    ``lock`` defaults to the real ``fcntl`` flock; ``payload_dir``
    defaults to ``<home>/payloads/`` (D15: the orchestrator chunk
    relocates the default through this seam without an API change).
    """
    document = event_document(event)
    # The redactor runs before ANYTHING is written (design §6): the spill
    # file is a write of the payload, so it passes through the table too,
    # and bytes/sha256 describe the redacted bytes the file carries.
    payload = redact(json.dumps(document["data"])).encode()
    if len(payload) > PAYLOAD_SPILL_BYTES:
        spill_dir = payload_dir if payload_dir is not None else store.home / "payloads"
        spill_dir.mkdir(parents=True, exist_ok=True)
        spill_path = spill_dir / f"{event.event_id}.json"
        spill_path.write_bytes(payload)
        document["data"] = {}
        document["payload_path"] = str(spill_path)
        document["payload_bytes"] = len(payload)
        document["payload_sha256"] = hashlib.sha256(payload).hexdigest()

    log_path = store.logs_dir / f"events-{event.ts[:10]}.jsonl"
    line = redact(json.dumps(document)) + "\n"
    writer = lock if lock is not None else FcntlLock(log_path)
    writer.acquire()
    try:
        log_path.parent.mkdir(parents=True, exist_ok=True)
        fd = os.open(log_path, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o644)
        try:
            os.write(fd, line.encode())
        finally:
            os.close(fd)
    finally:
        writer.release()


def _required_str(document: Mapping[str, object], key: str) -> str:
    value = document.get(key)
    if not isinstance(value, str):
        raise ValueError(f"log line is missing the {key} string")
    return value


def _optional_str(document: Mapping[str, object], key: str) -> str | None:
    value = document.get(key)
    return value if isinstance(value, str) else None


def _optional_int(document: Mapping[str, object], key: str) -> int | None:
    value = document.get(key)
    return value if isinstance(value, int) else None


def _event_from_document(document: Mapping[str, object]) -> Event:
    data = document.get("data", {})
    if not isinstance(data, dict):
        raise ValueError("log line data is not an object")
    version = document.get("v", 0)
    return Event(
        ts=_required_str(document, "ts"),
        v=version if isinstance(version, int) else 0,
        event_id=_required_str(document, "event_id"),
        kind=EventKind(_required_str(document, "kind")),
        actor=_required_str(document, "actor"),
        data=data,
        run_id=_optional_str(document, "run_id"),
        chunk_id=_optional_str(document, "chunk_id"),
        stage=_optional_int(document, "stage"),
        payload_path=_optional_str(document, "payload_path"),
        payload_bytes=_optional_int(document, "payload_bytes"),
        payload_sha256=_optional_str(document, "payload_sha256"),
    )


def _read_all(logs_dir: Path) -> list[Event]:
    events: list[Event] = []
    for log_path in sorted(logs_dir.glob("events-*.jsonl")):
        for line in log_path.read_text().splitlines():
            if line:
                events.append(_event_from_document(json.loads(line)))
    return events


def show_events(home: Path, *, run_id: str | None = None) -> list[Event]:
    """Read events in write order, optionally filtered to one run."""
    events = _read_all(home / "logs")
    if run_id is None:
        return events
    return [event for event in events if event.run_id == run_id]


def tail_events(home: Path, count: int) -> list[Event]:
    """The last ``count`` events in write order.

    A non-positive count is verb misuse (the contract's usage slot): the
    slice quirk ``seq[-0:]`` would otherwise return the whole log.
    """
    if count <= 0:
        raise Usage
    return _read_all(home / "logs")[-count:]
