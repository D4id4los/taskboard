"""The queue's pure decisions (stage-1 chunk-1 plan §7, §9): every
function is pure over the values a caller supplies — no runner, no
clock, no ledger handle. Table-driven, typed assertions only.
"""

from datetime import UTC, datetime, timedelta

import pytest

from harness.config import MAX_BATCH, QUEUE_PARK_ABORT_AT
from harness.errors import Usage
from harness.queue.decisions import (
    Decision,
    EnqueueVerdict,
    MainPosition,
    MergeEvent,
    QueueSnapshot,
    Wait,
    WaitReason,
    admit,
    decide_entry,
    enqueue_rule,
    formation_plan,
    main_is_where_batch_expects,
    nothing_merged_since,
)
from harness.queue.rows import (
    BatchState,
    EntryState,
    QueueBatch,
    QueueEntry,
)

_NOW = datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC)
_SHA_A = "a" * 40
_SHA_B = "b" * 40
_TREE_0 = "tree-at-base"
_MAIN_AT_BASE = MainPosition(sha="b" * 40, tree=_TREE_0)


def _entry(
    *,
    pr: int = 101,
    state: EntryState = EntryState.WAITING,
    head_sha: str = _SHA_A,
    singleton: bool = False,
    position: int | None = None,
    batch_id: int | None = None,
) -> QueueEntry:
    """A waiting entry with every field set; the tables vary only what
    the rows name."""
    return QueueEntry(
        pr=pr,
        branch="feat/some-branch",
        head_sha=head_sha,
        evidence_run_id=7,
        evidence_started_at=_NOW,
        state=state,
        batch_id=batch_id,
        position=position,
        run_id="walk-1",
        attempts=0,
        singleton=singleton,
        eject_reason=None,
        eject_detail=None,
        enqueued_at=_NOW,
        updated_at=_NOW,
    )


def _batch(
    *,
    batch_id: int = 1,
    state: BatchState = BatchState.BUILDING,
    base_sha: str = _SHA_B,
    branch: str = "queue/1",
    pr: int | None = None,
    head_sha: str | None = None,
    tips: tuple[str, ...] = (),
    next_position: int = 1,
    note: str | None = None,
) -> QueueBatch:
    """A building batch with every field set; the tables vary per row."""
    return QueueBatch(
        batch_id=batch_id,
        state=state,
        base_sha=base_sha,
        branch=branch,
        pr=pr,
        head_sha=head_sha,
        tips=tips,
        next_position=next_position,
        next_since=None,
        evidence_run_id=None,
        note=note,
        claimed_by=None,
        created_at=_NOW,
        updated_at=_NOW,
    )


def _snapshot(
    *,
    batch: QueueBatch | None = None,
    waiting: tuple[int, ...] = (101,),
    merges: tuple[MergeEvent, ...] = (),
    main: MainPosition | None = _MAIN_AT_BASE,
) -> QueueSnapshot:
    return QueueSnapshot(batch=batch, waiting=waiting, merges=merges, main=main)


@pytest.mark.parametrize(
    ("existing_state", "existing_head", "head_sha", "expected"),
    [
        (None, _SHA_A, _SHA_A, EnqueueVerdict.ACCEPTED),
        (EntryState.WAITING, _SHA_A, _SHA_A, EnqueueVerdict.NO_OP),
        (EntryState.WAITING, _SHA_A, _SHA_B, EnqueueVerdict.REACTIVATED),
        (EntryState.BATCHED, _SHA_A, _SHA_A, EnqueueVerdict.NO_OP),
        (EntryState.BATCHED, _SHA_A, _SHA_B, EnqueueVerdict.REFUSED_BATCHED),
        (EntryState.LANDED, _SHA_A, _SHA_A, EnqueueVerdict.REFUSED_LANDED),
        (EntryState.LANDED, _SHA_A, _SHA_B, EnqueueVerdict.REFUSED_LANDED),
        (EntryState.EJECTED, _SHA_A, _SHA_B, EnqueueVerdict.REACTIVATED),
        (EntryState.EJECTED, _SHA_A, _SHA_A, EnqueueVerdict.REFUSED_SAME_HEAD),
        (EntryState.DROPPED, _SHA_A, _SHA_B, EnqueueVerdict.REACTIVATED),
        (EntryState.DROPPED, _SHA_A, _SHA_A, EnqueueVerdict.REFUSED_SAME_HEAD),
    ],
)
def test_enqueue_rule_table(
    existing_state: EntryState | None,
    existing_head: str,
    head_sha: str,
    expected: EnqueueVerdict,
) -> None:
    # For the ACCEPTED row there is no existing entry; its head cell is
    # a placeholder the rule never reads.
    existing = (
        None if existing_state is None else _entry(state=existing_state, head_sha=existing_head)
    )
    assert enqueue_rule(existing, head_sha) is expected


def test_queue_park_abort_constant_is_three() -> None:
    # The abort bound is the design's law (design §5, §7): the third
    # park aborts the batch. Drift gate for the constant's value.
    assert QUEUE_PARK_ABORT_AT == 3


# --- decide_entry (plan §7: the design's decision table) ---


def test_decide_entry_table() -> None:
    # Each conjunct of the direct rule probes independently: the typed
    # alternative comes from the design's §5.
    not_waiting = _entry(state=EntryState.LANDED)
    assert decide_entry(not_waiting, _snapshot()) is Decision.WAIT
    in_flight = _entry()
    assert decide_entry(in_flight, _snapshot(batch=_batch())) is Decision.WAIT
    marked = _entry(singleton=True)
    assert decide_entry(marked, _snapshot()) is Decision.FORM_BATCH
    assert decide_entry(_entry(), _snapshot()) is Decision.DIRECT
    # A merge strictly before the evidence run's start is not movement:
    # main's prior history never blocks a lone direct landing.
    history = _snapshot(merges=(MergeEvent(pr=50, merged_at=_NOW - timedelta(microseconds=1)),))
    assert decide_entry(_entry(), history) is Decision.DIRECT
    moved = _snapshot(merges=(MergeEvent(pr=50, merged_at=_NOW),))
    assert decide_entry(_entry(), moved) is Decision.FORM_BATCH
    crowded = _snapshot(waiting=(101, 102))
    assert decide_entry(_entry(), crowded) is Decision.FORM_BATCH


def test_nothing_merged_since_is_strict() -> None:
    # Equal counts as moved (plan D12): a merge in the same instant as
    # the evidence run's start is movement.
    start = datetime(2027, 1, 2, 8, 0, 0, tzinfo=UTC)
    assert nothing_merged_since(start, ()) is True
    just_before = start - timedelta(microseconds=1)
    assert nothing_merged_since(start, (MergeEvent(pr=1, merged_at=just_before),)) is True
    equal = MergeEvent(pr=1, merged_at=start)
    assert nothing_merged_since(start, (equal,)) is False
    after = MergeEvent(pr=1, merged_at=start + timedelta(seconds=1))
    assert nothing_merged_since(start, (after,)) is False
    mixed = (
        MergeEvent(pr=1, merged_at=just_before),
        MergeEvent(pr=2, merged_at=start + timedelta(seconds=1)),
    )
    assert nothing_merged_since(start, mixed) is False


# --- formation_plan (plan §7, design D8) ---


def test_formation_plan_table() -> None:
    assert formation_plan(()) == ()
    # Order kept and capped at MAX_BATCH.
    five = [_entry(pr=pr) for pr in (11, 22, 33, 44, 55)]
    assert formation_plan(five) == (11, 22, 33, 44)
    assert len(formation_plan(five)) == MAX_BATCH
    # A singleton first forms alone.
    marked = [_entry(pr=101, singleton=True), _entry(pr=102)]
    assert formation_plan(marked) == (101,)
    # Singletons behind a plain entry are skipped (they batch alone later).
    behind = [_entry(pr=101), _entry(pr=102, singleton=True)]
    assert formation_plan(behind) == (101,)
    assert formation_plan([_entry(pr=102, singleton=True)]) == (102,)
    # A non-positive cap is the caller's misuse, typed.
    with pytest.raises(Usage):
        formation_plan([_entry()], max_batch=0)
    with pytest.raises(Usage):
        formation_plan([_entry()], max_batch=-1)


# --- main_is_where_batch_expects (plan §7, design D6 step 1) ---


def test_main_is_where_batch_expects_table() -> None:
    # Position 1 is admitted by SHA: main's head equals the base.
    first = _batch(base_sha=_SHA_B, tips=())
    assert main_is_where_batch_expects(first, 1, MainPosition(sha=_SHA_B, tree="any")) is True
    assert main_is_where_batch_expects(first, 1, MainPosition(sha="c" * 40, tree=_TREE_0)) is False
    # Position i > 1 is admitted by the TREE of position i-1: GitHub's
    # rebase-merge writes new SHAs, so a SHA comparison would refuse
    # every honest landing (plan §7).
    second = _batch(base_sha=_SHA_B, tips=("tree-1",))
    assert main_is_where_batch_expects(second, 2, MainPosition(sha="d" * 40, tree="tree-1")) is True
    assert main_is_where_batch_expects(second, 2, MainPosition(sha="d" * 40, tree="other")) is False
    # A later position reads its OWN predecessor: position 3 the tree of
    # position 2, never position 1's.
    third = _batch(base_sha=_SHA_B, tips=("tree-1", "tree-2"))
    assert main_is_where_batch_expects(third, 3, MainPosition(sha="e" * 40, tree="tree-2")) is True
    assert main_is_where_batch_expects(third, 3, MainPosition(sha="e" * 40, tree="tree-1")) is False
    # An unreadable main position is never "where the batch expects".
    assert main_is_where_batch_expects(first, 1, None) is False
    assert main_is_where_batch_expects(second, 2, None) is False
    # A missing tip (the batch has not reached that position) refuses.
    assert main_is_where_batch_expects(first, 2, MainPosition(sha=_SHA_B, tree=_TREE_0)) is False


# --- admit (plan §7: the design's wait-reason order) ---


def _landable_batch() -> QueueBatch:
    return _batch(state=BatchState.GREEN, base_sha=_SHA_B, tips=("tree-1",), next_position=2)


def test_admit_table() -> None:
    mine = _entry(pr=101, position=2, batch_id=1)
    green = _landable_batch()
    # All three conjuncts hold -> LAND.
    expect = _snapshot(batch=green, main=MainPosition(sha="e" * 40, tree="tree-1"))
    assert admit(mine, green, expect) == "LAND"
    assert isinstance(admit(mine, green, expect), str)
    # A landing batch is the live sequence: the next member admits from
    # LANDING (advance_turn moves the batch there after the first turn;
    # the design's D6 sequence then admits member 2).
    landing = _batch(state=BatchState.LANDING, base_sha=_SHA_B, tips=("tree-1",), next_position=2)
    assert admit(mine, landing, expect) == "LAND"
    # The wait reasons, in the design's order.
    assert admit(mine, _batch(state=BatchState.TESTING), expect) == Wait(WaitReason.BATCH_NOT_GREEN)
    assert admit(mine, _batch(state=BatchState.ABORTED), expect) == Wait(WaitReason.BATCH_NOT_GREEN)
    wrong_turn = _batch(state=BatchState.GREEN, next_position=1, tips=())
    assert admit(mine, wrong_turn, expect) == Wait(WaitReason.NOT_MY_TURN)
    assert admit(mine, green, _snapshot(batch=green, main=None)) == Wait(WaitReason.MAIN_UNKNOWN)
    moved = _snapshot(batch=green, main=MainPosition(sha="e" * 40, tree="elsewhere"))
    assert admit(mine, green, moved) == Wait(WaitReason.MAIN_MOVED)


def test_admit_main_unknown_precedes_main_moved() -> None:
    # P3: could-not-check is never green — an unreadable main position
    # is MAIN_UNKNOWN even when the position would also mismatch.
    mine = _entry(pr=101, position=2, batch_id=1)
    green = _landable_batch()
    assert admit(mine, green, _snapshot(batch=green, main=None)) == Wait(WaitReason.MAIN_UNKNOWN)
