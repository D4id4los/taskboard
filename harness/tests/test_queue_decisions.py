"""The queue's pure decisions (stage-1 chunk-1 plan §7, §9): every
function is pure over the values a caller supplies — no runner, no
clock, no ledger handle. Table-driven, typed assertions only.
"""

from datetime import UTC, datetime

import pytest

from harness.config import QUEUE_PARK_ABORT_AT
from harness.queue.decisions import EnqueueVerdict, enqueue_rule
from harness.queue.rows import EntryState, QueueEntry

_NOW = datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC)
_SHA_A = "a" * 40
_SHA_B = "b" * 40


def _entry(
    *,
    state: EntryState = EntryState.WAITING,
    head_sha: str = _SHA_A,
    singleton: bool = False,
) -> QueueEntry:
    """A waiting entry with every field set; the tables vary only what
    the rows name."""
    return QueueEntry(
        pr=101,
        branch="feat/some-branch",
        head_sha=head_sha,
        evidence_run_id=7,
        evidence_started_at=_NOW,
        state=state,
        batch_id=None,
        position=None,
        run_id="walk-1",
        attempts=0,
        singleton=singleton,
        eject_reason=None,
        eject_detail=None,
        enqueued_at=_NOW,
        updated_at=_NOW,
    )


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
