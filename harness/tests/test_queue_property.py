"""The queue's interleaving property (stage-1 chunk-1 plan §9): for
random interleavings of arrivals, formations, turn advances and admits,
two members are never admitted at once and member *i* never lands
before *i-1*.

Each example runs against a fresh in-memory ledger (the two pragmas of
``connect``, then ``migrate``) — no file, no second connection, no
fixture scope. The world keeps ``main`` where the batch expects it;
every invariant is asserted after every event, and a deterministic
drive-to-completion tail guarantees the non-vacuity guard.
"""

import sqlite3
from datetime import UTC, datetime

from hypothesis import given, settings
from hypothesis import strategies as st

from harness.clock import FrozenClock
from harness.config import MAX_BATCH
from harness.dispatch.ledger import migrate
from harness.queue.decisions import (
    Decision,
    MainPosition,
    QueueSnapshot,
    admit,
    decide_entry,
    formation_plan,
)
from harness.queue.rows import BatchState, EntryState, QueueBatch
from harness.queue.store import (
    BatchPatch,
    advance_turn,
    batch_in_flight,
    enqueue,
    form_batch,
    get_entry,
    mark_landed,
    members_of,
    transition_batch,
    waiting_entries,
)

_NOW = datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC)
_CLOCK = FrozenClock(_NOW)
_EVIDENCE_START = datetime(2027, 1, 2, 8, 0, 0, tzinfo=UTC)

#: The arrival pool: small enough that re-arrivals (the enqueue's
#: idempotency paths) actually occur.
_PRS = st.integers(min_value=1, max_value=8)

_event = st.one_of(
    st.tuples(st.just("arrive"), _PRS, st.booleans(), st.booleans()),
    st.just(("form",)),
    st.just(("advance",)),
    st.tuples(st.just("admit"), _PRS),
)


class _World:
    """The model's ledger and its mirrors: what formed, what landed,
    and whether a landing happened since the last turn advance."""

    def __init__(self) -> None:
        self.conn = sqlite3.connect(":memory:", isolation_level=None)
        self.conn.execute("PRAGMA busy_timeout=5000")
        migrate(self.conn)
        self.batches_formed = 0
        self.members_landed = 0
        self.landed_positions: list[int] = []
        self.lands_since_advance = 0

    def close(self) -> None:
        self.conn.close()

    def in_flight(self) -> QueueBatch | None:
        return batch_in_flight(self.conn)

    def main_now(self, batch: QueueBatch | None) -> MainPosition | None:
        """The world keeps ``main`` where the batch expects it: the
        base SHA for the first position, the previous tip's tree
        afterwards — the tree comparison the admit gate reads."""
        if batch is None:
            return None
        index = batch.next_position - 2
        tree = batch.tips[index] if 0 <= index < len(batch.tips) else "tree-0"
        return MainPosition(sha=batch.base_sha, tree=tree)

    def snapshot(self) -> QueueSnapshot:
        batch = self.in_flight()
        waiting = tuple(entry.pr for entry in waiting_entries(self.conn))
        return QueueSnapshot(batch=batch, waiting=waiting, merges=(), main=self.main_now(batch))

    def arrive(self, pr: int, singleton: bool, moved: bool) -> None:
        enqueue(
            self.conn,
            pr=pr,
            branch=f"feat/{pr}",
            head_sha=f"head-{pr}-{moved}",
            evidence_run_id=1,
            evidence_started_at=_EVIDENCE_START,
            run_id=None,
            singleton=singleton,
            clock=_CLOCK,
        )

    def form(self) -> None:
        # One batch in flight at a time (design D8); the world never
        # finalizes, so a formed batch stays in flight for the example.
        if self.in_flight() is not None:
            return
        waiting = waiting_entries(self.conn)
        plan = formation_plan(waiting)
        if not plan:
            return
        by_pr = {entry.pr: entry for entry in waiting}
        members = [by_pr[pr] for pr in plan]
        if members[0].singleton:
            assert plan == (members[0].pr,)  # invariant 3a: alone
        assert len(plan) <= MAX_BATCH  # invariant 3b: the cap
        form_batch(self.conn, members=members, base_sha=f"base-{self.batches_formed}", clock=_CLOCK)
        self.batches_formed += 1
        self.landed_positions = []
        self.lands_since_advance = 0

    def advance(self) -> None:
        batch = self.in_flight()
        if batch is None:
            return
        if batch.state in (BatchState.BUILDING, BatchState.TESTING):
            # The build finished: one tree per member is recorded and
            # the evidence is green.
            count = len(members_of(self.conn, batch.batch_id))
            assert transition_batch(
                self.conn,
                batch.batch_id,
                sources=frozenset({BatchState.BUILDING, BatchState.TESTING}),
                target=BatchState.GREEN,
                clock=_CLOCK,
                patch=BatchPatch(tips=tuple(f"tree-{i}" for i in range(1, count + 1))),
            )
            self.lands_since_advance = 0
            return
        count = len(members_of(self.conn, batch.batch_id))
        if self.lands_since_advance == 1 and len(self.landed_positions) < count:
            # The turn passes only past a landed member — never a skip.
            consumed = len(self.landed_positions)
            assert advance_turn(
                self.conn,
                batch.batch_id,
                expected_position=batch.next_position,
                clock=_CLOCK,
            )
            self.lands_since_advance = 0
            # P4's stale-actor probe: an actor retrying the turn that
            # was just consumed is refused — a repeated step is a
            # no-op, never a second skip.
            assert (
                advance_turn(
                    self.conn,
                    batch.batch_id,
                    expected_position=consumed,
                    clock=_CLOCK,
                )
                is False
            )

    def admit(self, pr: int) -> None:
        batch = self.in_flight()
        snapshot = self.snapshot()
        # Invariant 4, over every waiting entry, on every admit event:
        # a DIRECT verdict demands the lone, unmarked, in-flight-free
        # conjunction the design's decision names.
        for waiting_entry in waiting_entries(self.conn):
            decision = decide_entry(waiting_entry, snapshot)
            if decision is Decision.DIRECT:
                assert snapshot.batch is None
                assert waiting_entry.singleton is False
                assert snapshot.waiting == (waiting_entry.pr,)
        member = get_entry(self.conn, pr)
        if member is None or member.state is not EntryState.BATCHED or batch is None:
            return
        verdict = admit(member, batch, snapshot)
        if verdict != "LAND":
            return
        assert self.lands_since_advance == 0  # invariant 1
        assert member.position == len(self.landed_positions) + 1  # invariant 2
        assert mark_landed(self.conn, pr, batch_id=batch.batch_id, clock=_CLOCK)
        self.landed_positions.append(member.position)
        self.lands_since_advance += 1
        self.members_landed += 1

    def check_invariants(self) -> None:
        assert self.lands_since_advance <= 1  # invariant 1
        assert self.landed_positions == list(range(1, len(self.landed_positions) + 1))
        # Invariant 4 rides every admit event's sweep.

    def drive_to_completion(self) -> None:
        """The landing loop, run to the end: the non-vacuity guard and
        the order invariant get teeth independent of the draw."""
        for _ in range(2 * MAX_BATCH + 2):
            self.advance()
            for pr in range(1, 9):
                self.admit(pr)
            self.check_invariants()


def _apply(world: _World, event: tuple[object, ...]) -> None:
    # The drawn tuples narrow by kind; the asserts pin the strategy's
    # contract, never a message.
    kind = event[0]
    if kind == "arrive":
        pr, singleton, moved = event[1], event[2], event[3]
        assert isinstance(pr, int)
        assert isinstance(singleton, bool)
        assert isinstance(moved, bool)
        world.arrive(pr, singleton, moved)
    elif kind == "form":
        world.form()
    elif kind == "advance":
        world.advance()
    elif kind == "admit":
        pr = event[1]
        assert isinstance(pr, int)
        world.admit(pr)
    else:
        raise AssertionError(f"unreachable event kind: {kind!r}")
    world.check_invariants()


@settings(max_examples=200)
@given(events=st.lists(_event, min_size=1, max_size=40), lead_singleton=st.booleans())
def test_interleavings_never_admit_two_members_or_out_of_order(
    events: list[tuple[object, ...]], lead_singleton: bool
) -> None:
    world = _World()
    try:
        # The seed: three arrivals in readiness order, the leader
        # possibly marked — a singleton-first batch forms alone.
        world.arrive(1, lead_singleton, False)
        world.arrive(3, True, False)
        world.arrive(2, False, False)
        for event in events:
            _apply(world, event)
        if world.batches_formed == 0:
            world.form()
        world.drive_to_completion()
        # Non-vacuity, with teeth: a batch formed and the drive loop
        # completed it — every member landed, and invariant 2 says the
        # landed positions are exactly the ordered prefix 1..k (a
        # skipped member leaves a gap and fails here).
        assert world.batches_formed >= 1
        batch = world.in_flight()
        assert batch is not None
        assert len(world.landed_positions) == len(members_of(world.conn, batch.batch_id))
    finally:
        world.close()
