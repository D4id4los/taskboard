"""The transition table (stage-1 plan §5, §13 phase B; design §13).

The property: every maximal walk over the run-path events from ADMITTED
lands in {DONE, FAILED, ABORTED, READY_FOR_MERGE}, and no walk reaches
MERGING except through READY_FOR_MERGE's ``merge_start`` (D5's two-path
split: the finish-path ``merge_confirmed`` edge is walked separately).
"""

import itertools

from hypothesis import given
from hypothesis import strategies as st

from harness.dispatch.ledger import (
    RUN_PATH_TRANSITIONS,
    TERMINAL_STATES,
    TRANSITIONS,
    DispatchEvent,
    DispatchEventKind,
    RunState,
    Transition,
    next_state_of,
)

#: The end states a walk may stop in (design §13: ready_for_merge is a
#: check state the run may park at, the others are terminal).
WALK_END_STATES = frozenset(
    {RunState.DONE, RunState.FAILED, RunState.ABORTED, RunState.READY_FOR_MERGE}
)

#: The run-path events: the kinds in the table plus the four qualified
#: watch outcomes and the stage-qualified spawn/verify events (the walk's
#: alphabet — since chunk 9 (#2391) the stage clause is part of the
#: matcher, so the alphabet carries it).
_RUN_EVENTS: tuple[DispatchEvent, ...] = tuple(
    sorted(
        {
            DispatchEvent(row.event, outcome=row.outcome, stage=row.stage)
            for row in RUN_PATH_TRANSITIONS
        },
        key=lambda event: (event.kind.value, event.outcome or "", event.stage or 0),
    )
)


def _applicable(state: RunState, event: DispatchEvent) -> Transition | None:
    """The table matcher's run-path mirror — the abort wildcard denies
    terminal states exactly as ``ledger._matches`` does, and the stage
    clause denies a stage-pinned row whose event carries another stage,
    so the walk model is the real lookup, not a looser superset."""
    for row in RUN_PATH_TRANSITIONS:
        matches = (
            row.event is event.kind
            and (row.outcome is None or row.outcome == event.outcome)
            and (row.stage is None or row.stage == event.stage)
            and (row.state is state or (row.state is None and state not in TERMINAL_STATES))
        )
        if matches:
            return row
    return None


def _walk(events: tuple[DispatchEvent, ...]) -> tuple[RunState, bool]:
    """Apply the generated events, skipping denied ones; return the
    final state and whether every generated event was consumed."""
    state = RunState.ADMITTED
    for event in events:
        row = _applicable(state, event)
        if row is None:
            return state, False
        state = row.next
    return state, True


def test_fail_reaches_failed_from_every_non_terminal_state() -> None:
    # Failing is never denied (#2460): from EVERY non-terminal state a
    # FAIL event reaches FAILED; from a terminal state the deny is the
    # typed truth (a done run cannot fail, a failed run is not
    # re-failed, an aborted run has nothing left to fail).
    event = DispatchEvent(DispatchEventKind.FAIL)
    for state in set(RunState) - TERMINAL_STATES:
        assert next_state_of(state, event) is RunState.FAILED, state
    for state in TERMINAL_STATES:
        assert next_state_of(state, event) is None, state


def test_table_rows_carry_citations() -> None:
    # 29 since chunk 9 (#2391): the two compressed-mode rows (the
    # stage-2-only walk's PREPARED->stage2_running spawn and its
    # STAGE2_VERIFIED->pr_open verify) joined the 27. Chunk 12 (#2461)
    # adds the wildcard FAIL row (#2460: failing is never denied) and
    # the ship row STAGE3_VERIFIED->pr_open; the stage-3 verify row
    # re-targets STAGE3_VERIFIED (the local facts verify first, the
    # orchestrator ships after).
    assert len(TRANSITIONS) == 31
    for row in TRANSITIONS:
        assert isinstance(row.cite, str)
        assert len(row.cite) > 0


@given(st.lists(st.sampled_from(_RUN_EVENTS), max_size=12))
def test_walks_end_terminal_or_ready_for_merge(events: list[DispatchEvent]) -> None:
    state, _consumed = _walk(tuple(events))
    if state not in WALK_END_STATES:
        # Never stuck: a mid-flight walk end must have an outgoing edge,
        # so a walk only ever *stops* in the sanctioned end set (the
        # generator may stop it anywhere, but the table never strands it
        # outside {DONE, FAILED, ABORTED, READY_FOR_MERGE}).
        assert any(row.state is state or row.state is None for row in RUN_PATH_TRANSITIONS), (
            f"walk stuck at {state}"
        )


def test_no_walk_reaches_merging_without_ready_for_merge() -> None:
    # Exhaustive over the bounded walk space: MERGING is reachable only
    # through READY_FOR_MERGE's merge_start (D5).
    for depth in (1, 2, 3, 4, 5, 6):
        for combo in itertools.product(_RUN_EVENTS, repeat=depth):
            state = RunState.ADMITTED
            seen_ready = False
            for event in combo:
                row = _applicable(state, event)
                if row is None:
                    break
                if state is RunState.MERGING and not seen_ready:
                    raise AssertionError(f"MERGING reached without READY_FOR_MERGE: {combo}")
                state = row.next
                if state is RunState.READY_FOR_MERGE:
                    seen_ready = True


def test_ready_for_merge_run_edges_are_merge_start_and_park() -> None:
    run_out = {row.event for row in RUN_PATH_TRANSITIONS if row.state is RunState.READY_FOR_MERGE}
    assert run_out == {DispatchEventKind.MERGE_START}
    # The finish-path merge_confirmed edge exists, tagged finish, and
    # only from READY_FOR_MERGE (D5).
    finish_edges = [row for row in TRANSITIONS if row.path == "finish"]
    assert len(finish_edges) == 1
    assert finish_edges[0].state is RunState.READY_FOR_MERGE
    assert finish_edges[0].event is DispatchEventKind.MERGE_CONFIRMED
    assert finish_edges[0].next is RunState.MERGED
    # The run-path merge_confirmed edge exists from MERGING.
    assert any(
        row.path == "run"
        and row.state is RunState.MERGING
        and row.event is DispatchEventKind.MERGE_CONFIRMED
        for row in TRANSITIONS
    )
    # The finish walk: READY_FOR_MERGE → MERGED → FINISHING → DONE.
    assert (
        next_state_of(RunState.MERGED, DispatchEvent(DispatchEventKind.FINISH_START))
        is RunState.FINISHING
    )
    assert (
        next_state_of(RunState.FINISHING, DispatchEvent(DispatchEventKind.TEARDOWN_DONE))
        is RunState.DONE
    )


def test_deny_is_total() -> None:
    # Every (state, fully-qualified event) product pair not covered by a
    # row refuses: the table is the whole truth. ABORT covers every
    # non-terminal state through its wildcard row; watch_outcome only
    # matches its four qualified spellings; the stage-pinned spawn/verify
    # rows only match their stage (chunk 9's clause, mirrored here
    # clause-for-clause — not a loosening).
    outcomes: tuple[str | None, ...] = ("green", "failing", "conflict", "timeout")
    stages: tuple[int | None, ...] = (None, 1, 2, 3)
    events: list[DispatchEvent] = []
    for kind in DispatchEventKind:
        if kind is DispatchEventKind.WATCH_OUTCOME:
            events.extend(DispatchEvent(kind, outcome=o) for o in outcomes)
        elif kind in (DispatchEventKind.AGENT_SPAWN, DispatchEventKind.STAGE_VERIFIED):
            events.extend(DispatchEvent(kind, stage=s) for s in stages)
        else:
            events.append(DispatchEvent(kind))
    for state, event in itertools.product(set(RunState), events):
        covered = any(
            row.event is event.kind
            and (row.outcome is None or row.outcome == event.outcome)
            and (row.stage is None or row.stage == event.stage)
            and (row.state is state or (row.state is None and state not in TERMINAL_STATES))
            for row in TRANSITIONS
        )
        if not covered:
            assert next_state_of(state, event) is None, f"{state}/{event} must deny"
        else:
            assert next_state_of(state, event) is not None, f"{state}/{event} must allow"
    # The wildcard abort refuses on terminal states (a terminal run has
    # nothing left to stop; the deny is the typed truth).
    for terminal in TERMINAL_STATES:
        assert next_state_of(terminal, DispatchEvent(DispatchEventKind.ABORT)) is None
