"""The JSONL log store: envelope, append under the flock seam, spill, readers."""

import hashlib
import json
import threading
from dataclasses import dataclass, field
from pathlib import Path

import pytest

from harness.clock import Clock
from harness.errors import Usage
from harness.logstore import (
    EventKind,
    EventStore,
    append,
    make_event,
    show_events,
    tail_events,
)


def test_kind_enum_has_the_nine_design_members() -> None:
    # The drift gate for design §6's kind vocabulary.
    assert {member.name: member.value for member in EventKind} == {
        "GH_READ": "gh.read",
        "GH_WRITE": "gh.write",
        "LLM_CALL": "llm.call",
        "AGENT_SPAWN": "agent.spawn",
        "AGENT_EXIT": "agent.exit",
        "GATE_RUN": "gate.run",
        "STATE_TRANSITION": "state.transition",
        "REFUSAL": "refusal",
        "NOTE": "note",
    }


def test_event_envelope_fields(fake_clock: Clock) -> None:
    event = make_event(
        EventKind.NOTE,
        actor="harness",
        data={"k": "v"},
        clock=fake_clock,
        run_id="r1",
    )
    assert event.ts == fake_clock.now().isoformat()
    assert event.v == 1
    assert len(event.event_id) == 32
    assert event.kind is EventKind.NOTE
    assert event.actor == "harness"
    assert event.data == {"k": "v"}
    assert event.run_id == "r1"
    assert event.chunk_id is None
    assert event.stage is None


def test_append_is_one_json_line_per_event(tmp_path: Path, fake_clock: Clock) -> None:
    home = tmp_path / "home"
    store = EventStore(home=home)
    for i in range(3):
        append(store, make_event(EventKind.NOTE, "harness", {"i": i}, clock=fake_clock))
    lines = (home / "logs" / "events-2026-01-01.jsonl").read_text().splitlines()
    assert len(lines) == 3
    parsed = [json.loads(line) for line in lines]
    assert [document["data"]["i"] for document in parsed] == [0, 1, 2]
    assert parsed[0]["kind"] == "note"
    assert parsed[0]["ts"] == fake_clock.now().isoformat()


def test_append_redacts_secrets_before_the_write(tmp_path: Path, fake_clock: Clock) -> None:
    # The design §6 law: the redactor runs before anything is written.
    home = tmp_path / "home"
    store = EventStore(home=home)
    append(
        store,
        make_event(
            EventKind.GH_READ,
            "harness",
            {"token": "ghp_" + "a" * 30},
            clock=fake_clock,
        ),
    )
    line = (home / "logs" / "events-2026-01-01.jsonl").read_text().splitlines()[0]
    document = json.loads(line)
    assert document["data"] == {"token": "ghp_***"}


def test_spilled_payload_is_redacted_before_the_write(tmp_path: Path, fake_clock: Clock) -> None:
    # Design §6's law covers the spill file too: a payload over 4 KiB
    # carrying a secret is redacted before anything is written, and the
    # event's bytes/sha256 still describe the file that actually landed.
    home = tmp_path / "home"
    payload_dir = tmp_path / "payloads"
    store = EventStore(home=home)
    append(
        store,
        make_event(
            EventKind.GH_READ,
            "harness",
            {"blob": "x" * 5000, "token": "ghp_" + "a" * 30},
            clock=fake_clock,
        ),
        payload_dir=payload_dir,
    )
    raw = next(payload_dir.iterdir()).read_text()
    assert "ghp_***" in raw
    assert "ghp_" + "a" * 30 not in raw
    document = json.loads((home / "logs" / "events-2026-01-01.jsonl").read_text().splitlines()[0])
    spilled = Path(document["payload_path"])
    assert document["payload_bytes"] == spilled.stat().st_size
    assert document["payload_sha256"] == hashlib.sha256(spilled.read_bytes()).hexdigest()


@dataclass
class RecordingLock:
    """The fake flock: serializes writers and logs the acquire/release pairs."""

    actions: list[str] = field(default_factory=list)
    _mutex: threading.Lock = field(default_factory=threading.Lock)

    def acquire(self) -> None:
        self._mutex.acquire()
        self.actions.append("acquire")

    def release(self) -> None:
        self.actions.append("release")
        self._mutex.release()


def test_concurrent_writers_produce_whole_lines_under_the_flock_seam(
    tmp_path: Path, fake_clock: Clock
) -> None:
    home = tmp_path / "home"
    store = EventStore(home=home)
    lock = RecordingLock()

    def write_50(offset: int) -> None:
        for i in range(50):
            append(
                store,
                make_event(
                    EventKind.NOTE,
                    "agent:test",
                    {"i": offset + i},
                    clock=fake_clock,
                ),
                lock=lock,
            )

    threads = [threading.Thread(target=write_50, args=(offset,)) for offset in (0, 50)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()

    lines = (home / "logs" / "events-2026-01-01.jsonl").read_text().splitlines()
    assert len(lines) == 100
    parsed = [json.loads(line) for line in lines]
    # Every line whole: nothing torn, nothing lost, nothing duplicated.
    assert sorted(document["data"]["i"] for document in parsed) == list(range(100))
    # The flock is actually taken, exactly once per append, strictly paired.
    assert len(lock.actions) == 200
    assert lock.actions[0::2] == ["acquire"] * 100
    assert lock.actions[1::2] == ["release"] * 100


def test_large_payload_spills_to_a_file_with_size_and_sha256(
    tmp_path: Path, fake_clock: Clock
) -> None:
    home = tmp_path / "home"
    payload_dir = tmp_path / "payloads"
    store = EventStore(home=home)
    append(
        store,
        make_event(EventKind.NOTE, "harness", {"blob": "x" * 5000}, clock=fake_clock),
        payload_dir=payload_dir,
    )
    spilled = list(payload_dir.iterdir())
    assert len(spilled) == 1
    raw = spilled[0].read_bytes()
    assert len(raw) > 4096
    document = json.loads((home / "logs" / "events-2026-01-01.jsonl").read_text().splitlines()[0])
    assert document["payload_path"] == str(spilled[0])
    assert document["payload_bytes"] == len(raw)
    assert document["payload_sha256"] == hashlib.sha256(raw).hexdigest()
    assert document["data"] == {}


def test_show_filters_by_run_id(tmp_path: Path, fake_clock: Clock) -> None:
    home = tmp_path / "home"
    store = EventStore(home=home)
    append(store, make_event(EventKind.NOTE, "harness", {"i": 1}, clock=fake_clock, run_id="a"))
    append(store, make_event(EventKind.NOTE, "harness", {"i": 2}, clock=fake_clock, run_id="b"))
    append(store, make_event(EventKind.NOTE, "harness", {"i": 3}, clock=fake_clock, run_id="a"))
    events = show_events(home, run_id="a")
    assert [event.data["i"] for event in events] == [1, 3]
    assert all(event.run_id == "a" for event in events)


def test_tail_returns_last_n_events(tmp_path: Path, fake_clock: Clock) -> None:
    home = tmp_path / "home"
    store = EventStore(home=home)
    for i in range(5):
        append(store, make_event(EventKind.NOTE, "harness", {"i": i}, clock=fake_clock))
    events = tail_events(home, 2)
    assert [event.data["i"] for event in events] == [3, 4]


def test_tail_refuses_a_non_positive_count(tmp_path: Path) -> None:
    # The Python slice quirk makes seq[-0:] the WHOLE sequence, and a
    # negative count misbehaves too; a non-positive depth is verb misuse,
    # not a request for everything — the contract's usage slot.
    with pytest.raises(Usage):
        tail_events(tmp_path / "home", 0)
    with pytest.raises(Usage):
        tail_events(tmp_path / "home", -1)
