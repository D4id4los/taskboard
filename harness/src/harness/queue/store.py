"""The queue store's ledger-bound functions (stage-1 chunk-1 plan §6):
readers first, then the enqueue, batch formation and the claim-style
transitions. Every state change is one conditional ``UPDATE`` whose
changed-row count is returned (design P4) — no read-then-write.

Every function takes its connection first; a clock rides only where a
stamp is written. No decision lives here — the pure ones are in
:mod:`harness.queue.decisions`.
"""

import json
import sqlite3
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from datetime import datetime

from harness.clock import Clock
from harness.errors import Usage
from harness.queue.decisions import (
    EnqueueVerdict,
    ParkOutcome,
    enqueue_rule,
    park_rule,
)
from harness.queue.errors import BatchInFlight, MemberNotWaiting, TwoBatchesInFlight
from harness.queue.rows import (
    _BATCH_COLUMNS,
    _ENTRY_COLUMNS,
    BATCH_TERMINAL,
    BatchState,
    EntryState,
    QueueBatch,
    QueueEntry,
    _batch_of,
    _entry_of,
    _int_cell,
)


def get_entry(conn: sqlite3.Connection, pr: int) -> QueueEntry | None:
    row = conn.execute(f"SELECT {_ENTRY_COLUMNS} FROM queue_entry WHERE pr = ?", (pr,)).fetchone()
    return _entry_of(row) if row is not None else None


def get_batch(conn: sqlite3.Connection, batch_id: int) -> QueueBatch | None:
    row = conn.execute(
        f"SELECT {_BATCH_COLUMNS} FROM queue_batch WHERE batch_id = ?", (batch_id,)
    ).fetchone()
    return _batch_of(row) if row is not None else None


def enqueue(
    conn: sqlite3.Connection,
    *,
    pr: int,
    branch: str,
    head_sha: str,
    evidence_run_id: int,
    evidence_started_at: datetime,
    run_id: str | None,
    singleton: bool,
    clock: Clock,
) -> tuple[QueueEntry, EnqueueVerdict]:
    """The idempotent enqueue (plan §6): a new PR inserts; an entry
    waiting or batched on the same head is a no-op; a terminal entry
    (or a waiting entry whose head moved) re-activates on one
    conditional ``UPDATE`` that keeps ``enqueued_at`` — the PR's first
    place in the queue (D6). Both writes are claims: a lost race — the
    rival's insert or re-activation landed first — reads back as a
    no-op, never as a constraint error."""
    existing = get_entry(conn, pr)
    verdict = enqueue_rule(existing, head_sha)
    if verdict is EnqueueVerdict.NO_OP and existing is not None:
        return existing, verdict
    if verdict not in (EnqueueVerdict.ACCEPTED, EnqueueVerdict.REACTIVATED):
        assert existing is not None
        return existing, verdict
    stamp = clock.now().isoformat()
    if verdict is EnqueueVerdict.ACCEPTED:
        changed = conn.execute(
            "INSERT INTO queue_entry (pr, branch, head_sha, evidence_run_id, "
            "evidence_started_at, state, batch_id, position, run_id, attempts, singleton, "
            "eject_reason, eject_detail, enqueued_at, updated_at) "
            "VALUES (?, ?, ?, ?, ?, ?, NULL, NULL, ?, 0, ?, NULL, NULL, ?, ?) "
            "ON CONFLICT(pr) DO NOTHING",
            (
                pr,
                branch,
                head_sha,
                evidence_run_id,
                evidence_started_at.isoformat(),
                EntryState.WAITING.value,
                run_id,
                1 if singleton else 0,
                stamp,
                stamp,
            ),
        ).rowcount
        if changed == 0:
            stored = get_entry(conn, pr)
            assert stored is not None
            return stored, EnqueueVerdict.NO_OP
    else:
        assert existing is not None
        if existing.state in (EntryState.EJECTED, EntryState.DROPPED):
            guard = "pr = ? AND state IN (?, ?)"
            guard_params: tuple[object, ...] = (
                pr,
                EntryState.EJECTED.value,
                EntryState.DROPPED.value,
            )
        else:
            # Still waiting, and still not on the incoming head — the
            # claim encodes enqueue_rule's re-activation row at write
            # time, not at read time.
            guard = "pr = ? AND state = ? AND head_sha <> ?"
            guard_params = (pr, EntryState.WAITING.value, head_sha)
        changed = conn.execute(
            "UPDATE queue_entry SET head_sha = ?, evidence_run_id = ?, evidence_started_at = ?, "
            "singleton = ?, run_id = ?, attempts = 0, eject_reason = NULL, eject_detail = NULL, "
            f"state = ?, updated_at = ? WHERE {guard}",
            (
                head_sha,
                evidence_run_id,
                evidence_started_at.isoformat(),
                1 if singleton else 0,
                run_id,
                EntryState.WAITING.value,
                stamp,
                *guard_params,
            ),
        ).rowcount
        if changed == 0:
            # Another actor moved the row between the read and the
            # write; the stored row wins and the verdict folds into a
            # no-op (plan §6).
            stored = get_entry(conn, pr)
            assert stored is not None
            return stored, EnqueueVerdict.NO_OP
    stored = get_entry(conn, pr)
    assert stored is not None
    return stored, verdict


def members_of(conn: sqlite3.Connection, batch_id: int) -> list[QueueEntry]:
    """The batch's members in position order (plan §6)."""
    rows = conn.execute(
        f"SELECT {_ENTRY_COLUMNS} FROM queue_entry WHERE batch_id = ? ORDER BY position",
        (batch_id,),
    ).fetchall()
    return [_entry_of(row) for row in rows]


def waiting_entries(conn: sqlite3.Connection) -> list[QueueEntry]:
    """The waiting entries in readiness order (plan D6):
    ``enqueued_at`` — the first enqueue's place, kept across
    re-activations — then the PR number."""
    rows = conn.execute(
        f"SELECT {_ENTRY_COLUMNS} FROM queue_entry WHERE state = ? ORDER BY enqueued_at, pr",
        (EntryState.WAITING.value,),
    ).fetchall()
    return [_entry_of(row) for row in rows]


def ejected_entries(conn: sqlite3.Connection) -> list[QueueEntry]:
    """The ejected and dropped entries, newest first (the ``queue
    status`` projection, chunk-2 plan D12): ``updated_at`` descending,
    the PR number breaking a tie."""
    rows = conn.execute(
        f"SELECT {_ENTRY_COLUMNS} FROM queue_entry WHERE state IN (?, ?) "
        "ORDER BY updated_at DESC, pr DESC",
        (EntryState.EJECTED.value, EntryState.DROPPED.value),
    ).fetchall()
    return [_entry_of(row) for row in rows]


def batch_in_flight(conn: sqlite3.Connection) -> QueueBatch | None:
    """The one batch outside the terminal states, or ``None``; two is a
    broken invariant — loud, never guessed (plan §6)."""
    placeholders = ", ".join("?" * len(BATCH_TERMINAL))
    rows = conn.execute(
        f"SELECT {_BATCH_COLUMNS} FROM queue_batch WHERE state NOT IN ({placeholders})",
        tuple(state.value for state in BATCH_TERMINAL),
    ).fetchall()
    if not rows:
        return None
    if len(rows) > 1:
        raise TwoBatchesInFlight()
    return _batch_of(rows[0])


def form_batch(
    conn: sqlite3.Connection,
    *,
    members: Sequence[QueueEntry],
    base_sha: str,
    clock: Clock,
) -> QueueBatch:
    """One ``BEGIN IMMEDIATE`` transaction (design D10, plan D8): the
    batch row and every member's assignment commit together or not at
    all. The id allocates inside the lock; the branch is the id (D8).

    Two claims are this transaction's own. A memberless formation is
    the caller's misuse — an empty batch would hold the runway forever.
    And the one-in-flight law (design D8): under the IMMEDIATE lock no
    other actor forms a batch between the read and the insert, so an
    actor that finds a batch in flight is refused whole."""
    if not members:
        raise Usage("a batch needs at least one member")
    stamp = clock.now().isoformat()
    conn.execute("BEGIN IMMEDIATE")
    try:
        in_flight = batch_in_flight(conn)
        if in_flight is not None:
            raise BatchInFlight(in_flight.batch_id)
        row = conn.execute("SELECT COALESCE(MAX(batch_id), 0) + 1 FROM queue_batch").fetchone()
        assert row is not None
        batch_id = _int_cell(row[0])
        branch = f"queue/{batch_id}"
        conn.execute(
            "INSERT INTO queue_batch (batch_id, state, base_sha, branch, pr, head_sha, "
            "tips_json, next_position, next_since, evidence_run_id, note, claimed_by, "
            "created_at, updated_at) "
            "VALUES (?, ?, ?, ?, NULL, NULL, '[]', 1, NULL, NULL, NULL, NULL, ?, ?)",
            (batch_id, BatchState.BUILDING.value, base_sha, branch, stamp, stamp),
        )
        for position, member in enumerate(members, start=1):
            changed = conn.execute(
                "UPDATE queue_entry SET state = ?, batch_id = ?, position = ?, updated_at = ? "
                "WHERE pr = ? AND state = ?",
                (
                    EntryState.BATCHED.value,
                    batch_id,
                    position,
                    stamp,
                    member.pr,
                    EntryState.WAITING.value,
                ),
            ).rowcount
            if changed == 0:
                raise MemberNotWaiting(member.pr)
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    conn.execute("COMMIT")
    built = get_batch(conn, batch_id)
    assert built is not None
    return built


# --- the claim-style transition primitives (plan §6, D7) ---


@dataclass(frozen=True)
class BatchPatch:
    """The fields a batch transition may set; ``None`` leaves a field
    unchanged, ``clear_claim`` nulls ``claimed_by`` (plan §6)."""

    pr: int | None = None
    head_sha: str | None = None
    tips: tuple[str, ...] | None = None
    base_sha: str | None = None
    evidence_run_id: int | None = None
    note: str | None = None
    next_since: datetime | None = None
    claimed_by: str | None = None
    clear_claim: bool = False


@dataclass(frozen=True)
class EntryPatch:
    """The fields an entry transition may set; ``leave_batch`` clears
    the batch assignment pair (plan §6)."""

    head_sha: str | None = None
    evidence_run_id: int | None = None
    evidence_started_at: datetime | None = None
    run_id: str | None = None
    attempts: int | None = None
    singleton: bool | None = None
    eject_reason: str | None = None
    eject_detail: str | None = None
    leave_batch: bool = False


#: The frozen no-op patches as argument defaults (frozen dataclasses
#: are immutable, so one shared instance serves every call).
_NO_BATCH_PATCH: BatchPatch = BatchPatch()
_NO_ENTRY_PATCH: EntryPatch = EntryPatch()


def _assignments(fields: Sequence[tuple[str, object]]) -> tuple[str, list[object]]:
    """The SET clause and its parameters; ``updated_at`` is appended by
    the caller. Order follows the fields' sequence."""
    assignments = [f"{name} = ?" for name, _ in fields]
    parameters = [value for _, value in fields]
    return ", ".join(assignments), parameters


def transition_batch(
    conn: sqlite3.Connection,
    batch_id: int,
    *,
    sources: frozenset[BatchState],
    target: BatchState,
    clock: Clock,
    patch: BatchPatch = _NO_BATCH_PATCH,
) -> bool:
    """One conditional ``UPDATE``: the row moves only from one of the
    source states (the condition lives in the WHERE clause — no
    read-then-write, D7). False means "not mine"; the caller re-reads."""
    if not sources:
        raise Usage("a batch transition with no source states")
    fields: list[tuple[str, object]] = [("state", target.value)]
    if patch.pr is not None:
        fields.append(("pr", patch.pr))
    if patch.head_sha is not None:
        fields.append(("head_sha", patch.head_sha))
    if patch.tips is not None:
        fields.append(("tips_json", json.dumps(list(patch.tips))))
    if patch.base_sha is not None:
        fields.append(("base_sha", patch.base_sha))
    if patch.evidence_run_id is not None:
        fields.append(("evidence_run_id", patch.evidence_run_id))
    if patch.note is not None:
        fields.append(("note", patch.note))
    if patch.next_since is not None:
        fields.append(("next_since", patch.next_since.isoformat()))
    if patch.clear_claim:
        fields.append(("claimed_by", None))
    elif patch.claimed_by is not None:
        fields.append(("claimed_by", patch.claimed_by))
    fields.append(("updated_at", clock.now().isoformat()))
    set_clause, parameters = _assignments(fields)
    placeholders = ", ".join("?" * len(sources))
    changed = conn.execute(
        f"UPDATE queue_batch SET {set_clause} WHERE batch_id = ? AND state IN ({placeholders})",
        (*parameters, batch_id, *(state.value for state in sources)),
    ).rowcount
    return changed > 0


def transition_entry(
    conn: sqlite3.Connection,
    pr: int,
    *,
    sources: frozenset[EntryState],
    target: EntryState,
    clock: Clock,
    patch: EntryPatch = _NO_ENTRY_PATCH,
) -> bool:
    """The entry-side primitive; same conditional-UPDATE law."""
    if not sources:
        raise Usage("an entry transition with no source states")
    fields: list[tuple[str, object]] = [("state", target.value)]
    if patch.head_sha is not None:
        fields.append(("head_sha", patch.head_sha))
    if patch.evidence_run_id is not None:
        fields.append(("evidence_run_id", patch.evidence_run_id))
    if patch.evidence_started_at is not None:
        fields.append(("evidence_started_at", patch.evidence_started_at.isoformat()))
    if patch.run_id is not None:
        fields.append(("run_id", patch.run_id))
    if patch.attempts is not None:
        fields.append(("attempts", patch.attempts))
    if patch.singleton is not None:
        fields.append(("singleton", 1 if patch.singleton else 0))
    if patch.eject_reason is not None:
        fields.append(("eject_reason", patch.eject_reason))
    if patch.eject_detail is not None:
        fields.append(("eject_detail", patch.eject_detail))
    if patch.leave_batch:
        fields.append(("batch_id", None))
        fields.append(("position", None))
    fields.append(("updated_at", clock.now().isoformat()))
    set_clause, parameters = _assignments(fields)
    placeholders = ", ".join("?" * len(sources))
    changed = conn.execute(
        f"UPDATE queue_entry SET {set_clause} WHERE pr = ? AND state IN ({placeholders})",
        (*parameters, pr, *(state.value for state in sources)),
    ).rowcount
    return changed > 0


def claim_build(conn: sqlite3.Connection, batch_id: int, *, actor: str, clock: Clock) -> bool:
    """The build claim (design §5's due-step table): a claim that
    matches no row means another actor builds."""
    changed = conn.execute(
        "UPDATE queue_batch SET claimed_by = ?, updated_at = ? "
        "WHERE batch_id = ? AND state = ? AND claimed_by IS NULL",
        (actor, clock.now().isoformat(), batch_id, BatchState.BUILDING.value),
    ).rowcount
    return changed > 0


def release_claim(conn: sqlite3.Connection, batch_id: int, *, actor: str, clock: Clock) -> bool:
    """Release the actor's own claim; another actor's claim is untouchable."""
    changed = conn.execute(
        "UPDATE queue_batch SET claimed_by = NULL, updated_at = ? "
        "WHERE batch_id = ? AND claimed_by = ?",
        (clock.now().isoformat(), batch_id, actor),
    ).rowcount
    return changed > 0


# --- the composed transactions (plan §6): each BEGIN IMMEDIATE ...
# --- COMMIT; a first statement that changes no row rolls back and
# --- reports "nothing moved". ---


def _begin(conn: sqlite3.Connection) -> None:
    conn.execute("BEGIN IMMEDIATE")


def record_park(conn: sqlite3.Connection, batch_id: int, *, clock: Clock) -> ParkOutcome | None:
    """One park of a batch in ``testing`` (design §5): the count rises
    on every member; the park that reaches ``QUEUE_PARK_ABORT_AT`` (the
    pure ``park_rule``) aborts the batch in the same transaction and
    returns its members to waiting — marks kept, counts kept (a
    member's count is never reset by a split or an abort, plan D9).

    ``None`` means nothing moved: no member was batched, or the batch
    had already left ``testing`` when the park arrived. The caller
    re-reads; a park the batch did not take is never reported as one."""
    stamp = clock.now().isoformat()
    _begin(conn)
    try:
        # The claim is the design's own condition: a park is a fact about
        # a batch in testing, so the count rises only while it is.
        counted = conn.execute(
            "UPDATE queue_entry SET attempts = attempts + 1, updated_at = ? "
            "WHERE batch_id = ? AND state = ? "
            "AND EXISTS (SELECT 1 FROM queue_batch WHERE batch_id = ? AND state = ?)",
            (stamp, batch_id, EntryState.BATCHED.value, batch_id, BatchState.TESTING.value),
        ).rowcount
        if counted == 0:
            conn.execute("ROLLBACK")
            return None
        members = members_of(conn, batch_id)
        # The read-back counts this park; park_rule speaks of the count
        # before it.
        if not any(park_rule(member.attempts - 1) is ParkOutcome.ABORT for member in members):
            conn.execute("COMMIT")
            return ParkOutcome.COUNT
        aborted = conn.execute(
            "UPDATE queue_batch SET state = ?, note = ?, updated_at = ? "
            "WHERE batch_id = ? AND state = ?",
            (
                BatchState.ABORTED.value,
                "parked_three_times",
                stamp,
                batch_id,
                BatchState.TESTING.value,
            ),
        ).rowcount
        if aborted == 0:
            # Unreachable under the IMMEDIATE lock — the increment's
            # EXISTS found the batch in testing — but counts that rose
            # without their abort would strand the members, so the
            # transaction is not trusted past its rowcount.
            conn.execute("ROLLBACK")
            return None
        for member in members:
            conn.execute(
                "UPDATE queue_entry SET state = ?, batch_id = NULL, position = NULL, "
                "updated_at = ? WHERE pr = ? AND state = ?",
                (
                    EntryState.WAITING.value,
                    stamp,
                    member.pr,
                    EntryState.BATCHED.value,
                ),
            )
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    conn.execute("COMMIT")
    return ParkOutcome.ABORT


def split_batch(
    conn: sqlite3.Connection,
    batch_id: int,
    *,
    clock: Clock,
    dropped: Mapping[int, str] = {},
) -> tuple[int, ...]:
    """The red batch's split (design D7): the batch ends ``split``; the
    members the mapping names drop with their detail, every other one
    returns to waiting marked singleton. Returns the waiting PRs in
    position order."""
    stamp = clock.now().isoformat()
    _begin(conn)
    try:
        split = conn.execute(
            "UPDATE queue_batch SET state = ?, updated_at = ? WHERE batch_id = ? AND state = ?",
            (BatchState.SPLIT.value, stamp, batch_id, BatchState.TESTING.value),
        ).rowcount
        if split == 0:
            conn.execute("ROLLBACK")
            return ()
        members = members_of(conn, batch_id)
        returned: list[int] = []
        for member in members:
            if member.pr in dropped:
                conn.execute(
                    "UPDATE queue_entry SET state = ?, eject_detail = ?, updated_at = ? "
                    "WHERE pr = ? AND state = ?",
                    (
                        EntryState.DROPPED.value,
                        dropped[member.pr],
                        stamp,
                        member.pr,
                        EntryState.BATCHED.value,
                    ),
                )
                continue
            moved = conn.execute(
                "UPDATE queue_entry SET state = ?, singleton = 1, batch_id = NULL, "
                "position = NULL, updated_at = ? WHERE pr = ? AND state = ?",
                (EntryState.WAITING.value, stamp, member.pr, EntryState.BATCHED.value),
            ).rowcount
            if moved:
                returned.append(member.pr)
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    conn.execute("COMMIT")
    return tuple(returned)


def eject_red_singleton(
    conn: sqlite3.Connection,
    batch_id: int,
    *,
    reason: str,
    detail: str,
    clock: Clock,
) -> bool:
    """A red batch of one (design D7, plan D10): the member ejects with
    its evidence and the batch ends ``aborted`` with the ``ejected:<pr>``
    note — nothing waits after an ejection. True when both statements
    changed their rows."""
    stamp = clock.now().isoformat()
    _begin(conn)
    try:
        members = members_of(conn, batch_id)
        if len(members) != 1:
            conn.execute("ROLLBACK")
            return False
        ejected = conn.execute(
            "UPDATE queue_entry SET state = ?, eject_reason = ?, eject_detail = ?, "
            "updated_at = ? WHERE pr = ? AND state = ?",
            (
                EntryState.EJECTED.value,
                reason,
                detail,
                stamp,
                members[0].pr,
                EntryState.BATCHED.value,
            ),
        ).rowcount
        aborted = conn.execute(
            "UPDATE queue_batch SET state = ?, note = ?, updated_at = ? "
            "WHERE batch_id = ? AND state = ?",
            (
                BatchState.ABORTED.value,
                f"ejected:{members[0].pr}",
                stamp,
                batch_id,
                BatchState.TESTING.value,
            ),
        ).rowcount
        if ejected == 0 or aborted == 0:
            conn.execute("ROLLBACK")
            return False
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    conn.execute("COMMIT")
    return True


def abort_batch(
    conn: sqlite3.Connection,
    batch_id: int,
    *,
    note: str,
    clock: Clock,
    after_position: int | None = None,
) -> tuple[int, ...]:
    """Abort from any non-terminal state (design §5's due-step table);
    the members beyond ``after_position`` (all of them when ``None``)
    return to waiting with their marks kept — the stop-and-requeue rule
    of design D6/§7. Returns the waiting PRs."""
    stamp = clock.now().isoformat()
    sources = frozenset(BatchState) - BATCH_TERMINAL
    placeholders = ", ".join("?" * len(sources))
    _begin(conn)
    try:
        aborted = conn.execute(
            f"UPDATE queue_batch SET state = ?, note = ?, updated_at = ? "
            f"WHERE batch_id = ? AND state IN ({placeholders})",
            (
                BatchState.ABORTED.value,
                note,
                stamp,
                batch_id,
                *(state.value for state in sources),
            ),
        ).rowcount
        if aborted == 0:
            conn.execute("ROLLBACK")
            return ()
        members = members_of(conn, batch_id)
        returned: list[int] = []
        for member in members:
            # All members return unless a cutoff names a position they
            # sit at or before (a None position has not landed yet).
            if (
                after_position is not None
                and member.position is not None
                and member.position <= after_position
            ):
                continue
            moved = conn.execute(
                "UPDATE queue_entry SET state = ?, batch_id = NULL, position = NULL, "
                "updated_at = ? WHERE pr = ? AND state = ?",
                (EntryState.WAITING.value, stamp, member.pr, EntryState.BATCHED.value),
            ).rowcount
            if moved:
                returned.append(member.pr)
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    conn.execute("COMMIT")
    return tuple(returned)


def mark_landed(conn: sqlite3.Connection, pr: int, *, batch_id: int, clock: Clock) -> bool:
    """The member's landing (design D3): the entry moves to ``landed``
    only while it is still a member of this batch. The batch assignment
    stays — the turn bookkeeping reads it."""
    changed = conn.execute(
        "UPDATE queue_entry SET state = ?, updated_at = ? "
        "WHERE pr = ? AND state = ? AND batch_id = ?",
        (
            EntryState.LANDED.value,
            clock.now().isoformat(),
            pr,
            EntryState.BATCHED.value,
            batch_id,
        ),
    ).rowcount
    return changed > 0


def advance_turn(
    conn: sqlite3.Connection, batch_id: int, *, expected_position: int, clock: Clock
) -> bool:
    """The turn (design D6): from ``green`` or ``landing``, the
    ``next_position`` counter advances only when it still names the
    expected position — the turn is claimed by the conditional UPDATE,
    never by a read-then-write."""
    stamp = clock.now().isoformat()
    changed = conn.execute(
        "UPDATE queue_batch SET state = ?, next_position = next_position + 1, "
        "next_since = ?, updated_at = ? WHERE batch_id = ? AND next_position = ? "
        "AND state IN (?, ?)",
        (
            BatchState.LANDING.value,
            stamp,
            stamp,
            batch_id,
            expected_position,
            BatchState.GREEN.value,
            BatchState.LANDING.value,
        ),
    ).rowcount
    return changed > 0


def eject_entry(
    conn: sqlite3.Connection,
    pr: int,
    *,
    reason: str,
    detail: str,
    clock: Clock,
    leave_batch: bool = False,
) -> bool:
    """A member's ejection with its evidence (design D4's conflict
    row, D6's turn refusal): the entry moves ``batched -> ejected``.
    ``leave_batch`` also clears its assignment — the ejection of a
    member whose batch goes on without it (chunk-2 plan §15): a batch's
    ``members_of`` is then exactly the members still in it, which the
    count-based rules (the red-batch rule) assume."""
    return transition_entry(
        conn,
        pr,
        sources=frozenset({EntryState.BATCHED}),
        target=EntryState.EJECTED,
        clock=clock,
        patch=EntryPatch(eject_reason=reason, eject_detail=detail, leave_batch=leave_batch),
    )


def renumber_members(
    conn: sqlite3.Connection, batch_id: int, prs: Sequence[int], *, clock: Clock
) -> int:
    """Positions follow the picked order once a member left a batch that
    goes on (chunk-2 plan §15): the *i*-th named PR takes position *i*,
    so ``position`` stays the index into ``tips`` (design §5's DDL) and
    the turn, which starts at 1, never waits on a departed member. Only
    batched members of this batch move; the count of rows that did is
    returned — fewer than named means the batch changed underneath."""
    stamp = clock.now().isoformat()
    _begin(conn)
    moved = 0
    try:
        for position, pr in enumerate(prs, start=1):
            moved += conn.execute(
                "UPDATE queue_entry SET position = ?, updated_at = ? "
                "WHERE pr = ? AND batch_id = ? AND state = ?",
                (position, stamp, pr, batch_id, EntryState.BATCHED.value),
            ).rowcount
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    conn.execute("COMMIT")
    return moved


def set_finalize_pending(conn: sqlite3.Connection, batch_id: int, *, clock: Clock) -> bool:
    """The batch PR's close could not happen (design §7): the landed
    sequence notes ``finalize_pending`` for the next ``queue run``."""
    return transition_batch(
        conn,
        batch_id,
        sources=frozenset({BatchState.GREEN, BatchState.LANDING}),
        target=BatchState.LANDED,
        clock=clock,
        patch=BatchPatch(note="finalize_pending"),
    )


def finalize_batch(conn: sqlite3.Connection, batch_id: int, *, clock: Clock) -> bool:
    """The finalize (design D6's after-the-last-member step): a
    ``green``/``landing`` batch ends ``landed`` with the note cleared;
    a ``finalize_pending`` batch clears its note — chunk-3 plan D9
    widened the pending path to the three terminal states, so an
    aborted/split batch whose close failed late completes too (its
    state is kept). A terminal, note-less batch is already finished —
    False."""
    stamp = clock.now().isoformat()
    direct = conn.execute(
        "UPDATE queue_batch SET state = ?, note = NULL, updated_at = ? "
        "WHERE batch_id = ? AND state IN (?, ?)",
        (
            BatchState.LANDED.value,
            stamp,
            batch_id,
            BatchState.GREEN.value,
            BatchState.LANDING.value,
        ),
    ).rowcount
    if direct > 0:
        return True
    placeholders = ", ".join("?" * len(BATCH_TERMINAL))
    pending = conn.execute(
        f"UPDATE queue_batch SET note = NULL, updated_at = ? "
        f"WHERE batch_id = ? AND state IN ({placeholders}) AND note = ?",
        (
            stamp,
            batch_id,
            *(state.value for state in BATCH_TERMINAL),
            "finalize_pending",
        ),
    ).rowcount
    return pending > 0


def finalize_pending_batches(conn: sqlite3.Connection) -> list[QueueBatch]:
    """The batches still carrying ``finalize_pending``, oldest first
    (plan §6) — ``queue run`` retries their closes. Chunk-3 plan D9
    widened the reader to the three terminal states: a batch that ends
    aborted or split with a landed prefix also has a PR to close."""
    placeholders = ", ".join("?" * len(BATCH_TERMINAL))
    rows = conn.execute(
        f"SELECT {_BATCH_COLUMNS} FROM queue_batch WHERE state IN ({placeholders}) "
        "AND note = ? ORDER BY created_at, batch_id",
        (*(state.value for state in BATCH_TERMINAL), "finalize_pending"),
    ).fetchall()
    return [_batch_of(row) for row in rows]
