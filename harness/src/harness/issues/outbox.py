"""The outbox: queued writes and their idempotent replay (D3.15/D3.16).

A wrapped verb's transport failure queues exactly one row keyed by the
underlying write's ``marker_key`` and raises :class:`harness.issues.store.Queued`
(exit 3 with the row id in its typed detail). The replay walks all
pending entries in id order; per entry the boundary is two short
transactions with the ``gh`` call outside any — the chunk-2 verb's own
marker scan makes an already-landed write a zero-write no-op, so the
replay is exactly-once on GitHub and at-least-once in attempts (the
whole of v1's offline story: appends replay, no read-modify-write is
ever merged).
"""

import json
from collections.abc import Callable, Mapping
from dataclasses import dataclass

from harness.clock import Clock
from harness.errors import HarnessError, Tooling
from harness.gh.client import GhClient, canonical_payload, marker_key
from harness.gh.issues import issue_close, issue_comment, issue_edit, issue_link, issue_reopen
from harness.issues import store
from harness.logstore import EventKind, append, make_event


@dataclass(frozen=True)
class OutboxEntry:
    """One queued write, read back typed."""

    id: int
    idempotency_key: str
    verb: str
    payload: Mapping[str, object]
    state: str
    attempts: int
    created_at: str
    sent_at: str | None
    last_error: str | None


@dataclass(frozen=True)
class RetryOutcome:
    """The typed per-entry result of one replay run."""

    outbox_id: int
    verb: str
    sent: bool


@dataclass(frozen=True)
class RetryReport:
    """The replay's aggregate: outcomes in id order, then the counts."""

    resolved: int
    failed: int
    outcomes: tuple[RetryOutcome, ...]


_ENTRY_COLUMNS = (
    "id, idempotency_key, verb, payload_json, state, attempts, created_at, sent_at, last_error"
)


def enqueue(
    conn: store.Connection, *, verb: str, number: int, payload: Mapping[str, object], clock: Clock
) -> int:
    """Queue one write exactly once: the idempotency key is the
    underlying write's own ``marker_key(verb, number, payload)``; a
    second failure returns the existing row's id. The payload_json
    additionally carries ``number`` so the replay is self-contained."""
    key = marker_key(verb, number, payload)
    payload_json = canonical_payload({"number": number, **payload})
    created_at = clock.now().isoformat()
    with store.transaction(conn):
        conn.execute(
            "INSERT INTO outbox (idempotency_key, verb, payload_json, state, attempts, "
            "created_at) VALUES (?, ?, ?, 'pending', 0, ?) "
            "ON CONFLICT(idempotency_key) DO NOTHING",
            (key, verb, payload_json, created_at),
        )
        row = conn.execute("SELECT id FROM outbox WHERE idempotency_key = ?", (key,)).fetchone()
    if row is None:
        raise Tooling("outbox enqueue returned no row")
    entry_id = row[0]
    if not isinstance(entry_id, int) or isinstance(entry_id, bool):
        raise Tooling("outbox row id is not an integer")
    return entry_id


def list_entries(conn: store.Connection) -> tuple[OutboxEntry, ...]:
    """Every outbox row in id order (the ``issue outbox list`` reader)."""
    rows = conn.execute(f"SELECT {_ENTRY_COLUMNS} FROM outbox ORDER BY id").fetchall()
    return tuple(_entry_of(tuple(row)) for row in rows)


def retry(client: GhClient, conn: store.Connection, clock: Clock) -> RetryReport:
    """Replay every pending entry in id order. One failing entry does
    not stop the walk; each outcome is typed. One ``state.transition``
    event is logged per resolved entry."""
    outcomes: list[RetryOutcome] = []
    resolved = 0
    failed = 0
    for entry in pending_entries(conn):
        current = _read_entry(conn, entry.id)  # tx 1: the entry's fresh payload
        if current is None or current.state != "pending":
            continue  # resolved under us since the snapshot
        try:
            _replay_one(client, current)
        except HarnessError as error:
            _record_outcome(conn, current, clock=clock, error=error)
            _log_transition(client, current, sent=False, clock=clock)
            outcomes.append(RetryOutcome(outbox_id=current.id, verb=current.verb, sent=False))
            failed += 1
            continue
        _record_outcome(conn, current, clock=clock, error=None)
        _log_transition(client, current, sent=True, clock=clock)
        outcomes.append(RetryOutcome(outbox_id=current.id, verb=current.verb, sent=True))
        resolved += 1
    return RetryReport(resolved=resolved, failed=failed, outcomes=tuple(outcomes))


def pending_entries(conn: store.Connection) -> tuple[OutboxEntry, ...]:
    """The pending rows in id order — the replay's work set."""
    rows = conn.execute(
        f"SELECT {_ENTRY_COLUMNS} FROM outbox WHERE state = 'pending' ORDER BY id"
    ).fetchall()
    return tuple(_entry_of(tuple(row)) for row in rows)


def _replay_one(client: GhClient, entry: OutboxEntry) -> None:
    """The same chunk-2 verb function over the real client (D3.15); its
    internal marker scan makes an already-landed write a no-op."""
    handler = _REPLAY.get(entry.verb)
    if handler is None:
        raise Tooling(f"outbox verb {entry.verb!r} has no replay handler")
    number = _payload_int(entry.payload, "number")
    args = {key: value for key, value in entry.payload.items() if key != "number"}
    handler(client, number, args)


def _read_entry(conn: store.Connection, outbox_id: int) -> OutboxEntry | None:
    row = conn.execute(f"SELECT {_ENTRY_COLUMNS} FROM outbox WHERE id = ?", (outbox_id,)).fetchone()
    if row is None:
        return None
    return _entry_of(tuple(row))


def _record_outcome(
    conn: store.Connection, entry: OutboxEntry, *, clock: Clock, error: HarnessError | None
) -> None:
    """tx 2 of the replay boundary: sent, or attempts+1 still pending."""
    with store.transaction(conn):
        if error is None:
            conn.execute(
                "UPDATE outbox SET state = 'sent', sent_at = ?, attempts = attempts + 1, "
                "last_error = NULL WHERE id = ?",
                (clock.now().isoformat(), entry.id),
            )
        else:
            conn.execute(
                "UPDATE outbox SET attempts = attempts + 1, last_error = ? WHERE id = ?",
                (type(error).__name__, entry.id),
            )


def _log_transition(client: GhClient, entry: OutboxEntry, *, sent: bool, clock: Clock) -> None:
    event = make_event(
        EventKind.STATE_TRANSITION,
        "harness",
        {
            "verb": "outbox_retry",
            "outbox_id": entry.id,
            "entry_verb": entry.verb,
            "outcome": "sent" if sent else "failed",
        },
        clock=clock,
        run_id=client.run_id,
    )
    append(client.store, event)


def _entry_of(cells: tuple[object, ...]) -> OutboxEntry:
    payload_raw = cells[3]
    if not isinstance(payload_raw, str):
        raise Tooling("outbox row payload_json is not a string")
    payload = json.loads(payload_raw)
    if not isinstance(payload, dict):
        raise Tooling("outbox row payload_json is not a JSON object")
    attempts = cells[5]
    sent_at = cells[7]
    last_error = cells[8]
    entry_id = cells[0]
    if not isinstance(entry_id, int) or isinstance(entry_id, bool):
        raise Tooling("outbox row id is not an integer")
    if not isinstance(attempts, int) or isinstance(attempts, bool):
        raise Tooling("outbox row attempts is not an integer")
    return OutboxEntry(
        id=entry_id,
        idempotency_key=_text(cells[1], "idempotency_key"),
        verb=_text(cells[2], "verb"),
        payload=payload,
        state=_text(cells[4], "state"),
        attempts=attempts,
        created_at=_text(cells[6], "created_at"),
        sent_at=sent_at if isinstance(sent_at, str) else None,
        last_error=last_error if isinstance(last_error, str) else None,
    )


def _text(value: object, field: str) -> str:
    if isinstance(value, str):
        return value
    raise Tooling(f"outbox row field {field!r} is not a string")


def _payload_int(payload: Mapping[str, object], field: str) -> int:
    value = payload.get(field)
    if isinstance(value, int) and not isinstance(value, bool):
        return value
    raise Tooling(f"outbox payload field {field!r} is not an integer")


def _payload_text(payload: Mapping[str, object], field: str) -> str:
    value = payload.get(field)
    if isinstance(value, str):
        return value
    raise Tooling(f"outbox payload field {field!r} is not a string")


def _payload_opt(payload: Mapping[str, object], field: str) -> str | None:
    value = payload.get(field)
    return value if isinstance(value, str) else None


def _replay_comment(client: GhClient, number: int, args: Mapping[str, object]) -> None:
    issue_comment(client, number, _payload_text(args, "body"))


def _replay_close(client: GhClient, number: int, args: Mapping[str, object]) -> None:
    issue_close(client, number, _payload_text(args, "evidence"))


def _replay_reopen(client: GhClient, number: int, args: Mapping[str, object]) -> None:
    issue_reopen(client, number, _payload_text(args, "new_information"))


def _replay_edit(client: GhClient, number: int, args: Mapping[str, object]) -> None:
    issue_edit(client, number, title=_payload_opt(args, "title"), body=_payload_opt(args, "body"))


def _replay_link(client: GhClient, number: int, args: Mapping[str, object]) -> None:
    issue_link(client, number, _payload_int(args, "target"), kind=_payload_text(args, "kind"))


#: D3.16's queueing scope: the comment-family appends only.
_REPLAY: dict[str, Callable[[GhClient, int, Mapping[str, object]], object]] = {
    "issue_comment": _replay_comment,
    "issue_close": _replay_close,
    "issue_reopen": _replay_reopen,
    "issue_edit": _replay_edit,
    "issue_link": _replay_link,
}
