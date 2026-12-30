"""The proposal validator (stage-1 plan D9/B5): one test per variant plus
the three properties.

The properties are the non-vacuity pair the plan §4 mandates: every
generated cycle is rejected AND a valid acyclic topological proposal
passes — a validator that rejected everything would satisfy only the
first. The cycle strategy draws its extra edges strictly INTO the
rotated cycle (no edge leaves it), so the rotation is the graph's only
cycle and the reported members are exact.
"""

from dataclasses import dataclass

import pytest
from hypothesis import given
from hypothesis import strategies as st

from harness.planning.proposal import (
    MAX_CHUNK_ISSUES,
    MAX_PROPOSED_CHUNKS,
    ChunkProposal,
    IssueFacts,
    ProposedChunk,
    UnknownDependency,
    UnknownIssue,
    from_mapping,
    validate_proposal,
)

#: The alphabet the cycle/reuse strategies draw ids from (plan §4: a
#: fixed small alphabet).
_ALPHABET = ("a", "b", "c", "d", "e")


def _chunk(
    cid: str,
    issues: tuple[int, ...] = (1,),
    deps: tuple[str, ...] = (),
    kind: str = "fix",
    ux_journey: str | None = None,
) -> ProposedChunk:
    return ProposedChunk(
        id=cid,
        title=f"chunk {cid}",
        kind=kind,
        issues=issues,
        depends_on=deps,
        effort="low",
        risks="none recorded",
        acceptance=("it works",),
        ux_journey=ux_journey,
    )


def _proposal(*chunks: ProposedChunk) -> ChunkProposal:
    return ChunkProposal(chunks=chunks, notes="")


def _known(*numbers: int, labels: tuple[str, ...] = ("backlog",)) -> dict[int, IssueFacts]:
    return {number: IssueFacts(number=number, labels=labels) for number in numbers}


def _one(violations: tuple[object, ...], kind: type) -> object:
    found = [violation for violation in violations if type(violation) is kind]
    assert len(found) == 1, (kind.__name__, violations)
    return found[0]


# --- one test per variant (D9's table) ---


def test_unknown_issue_fires_for_a_number_outside_known() -> None:
    proposal = _proposal(_chunk("a", issues=(1, 2)))
    violation = _one(
        validate_proposal(proposal, known=_known(1)),
        UnknownIssue,
    )
    assert isinstance(violation, UnknownIssue)
    assert violation.number == 2


def test_issue_reuse_fires_with_both_chunk_ids() -> None:
    proposal = _proposal(_chunk("a", issues=(7,)), _chunk("b", issues=(7, 8)))
    from harness.planning.proposal import IssueReuse

    violation = _one(validate_proposal(proposal, known=_known(7, 8)), IssueReuse)
    assert isinstance(violation, IssueReuse)
    assert violation.number == 7
    assert violation.chunk_ids == ("a", "b")


def test_empty_chunk_fires() -> None:
    from harness.planning.proposal import EmptyChunk

    violation = _one(
        validate_proposal(_proposal(_chunk("a", issues=())), known=_known(1)),
        EmptyChunk,
    )
    assert isinstance(violation, EmptyChunk)
    assert violation.chunk_id == "a"


def test_chunk_too_large_fires_at_the_bound() -> None:
    from harness.planning.proposal import ChunkTooLarge

    issues = tuple(range(1, MAX_CHUNK_ISSUES + 2))
    violation = _one(
        validate_proposal(_proposal(_chunk("a", issues=issues)), known=_known(*issues)),
        ChunkTooLarge,
    )
    assert isinstance(violation, ChunkTooLarge)
    assert (violation.chunk_id, violation.count, violation.limit) == (
        "a",
        MAX_CHUNK_ISSUES + 1,
        MAX_CHUNK_ISSUES,
    )


def test_unknown_dependency_fires() -> None:
    violation = _one(
        validate_proposal(_proposal(_chunk("a", deps=("ghost",))), known=_known(1)),
        UnknownDependency,
    )
    assert isinstance(violation, UnknownDependency)
    assert (violation.chunk_id, violation.dependency) == ("a", "ghost")


def test_dependency_cycle_fires_with_the_members() -> None:
    from harness.planning.proposal import DependencyCycle

    proposal = _proposal(_chunk("a", deps=("b",)), _chunk("b", deps=("a",)))
    violation = _one(validate_proposal(proposal, known=_known(1)), DependencyCycle)
    assert isinstance(violation, DependencyCycle)
    assert set(violation.chunk_ids) == {"a", "b"}


def test_ruled_out_issue_fires_per_label() -> None:
    from harness.planning.proposal import RuledOutIssue

    proposal = _proposal(_chunk("a", issues=(5,)))
    violations = validate_proposal(proposal, known=_known(5, labels=("backlog", "needs-design")))
    ruled = [violation for violation in violations if isinstance(violation, RuledOutIssue)]
    assert [ruled_violation.label for ruled_violation in ruled] == ["needs-design"]


def test_blocked_upstream_rules_out_too() -> None:
    from harness.planning.proposal import RuledOutIssue

    proposal = _proposal(_chunk("a", issues=(5,)))
    violations = validate_proposal(
        proposal, known=_known(5, labels=("backlog", "blocked-upstream"))
    )
    ruled = [violation for violation in violations if isinstance(violation, RuledOutIssue)]
    assert [ruled_violation.label for ruled_violation in ruled] == ["blocked-upstream"]


def test_missing_ux_journey_fires_for_feat_without_one() -> None:
    from harness.planning.proposal import MissingUxJourney

    violation = _one(
        validate_proposal(_proposal(_chunk("a", kind="feat")), known=_known(1)),
        MissingUxJourney,
    )
    assert isinstance(violation, MissingUxJourney)
    assert violation.chunk_id == "a"


def test_feat_with_a_journey_and_non_feat_kinds_do_not_fire_missing() -> None:
    from harness.planning.proposal import MissingUxJourney

    proposal = _proposal(
        _chunk("a", kind="feat", ux_journey=".artifacts/plans/journey.md"),
        _chunk("b", kind="fix"),
    )
    violations = validate_proposal(proposal, known=_known(1, 2))
    assert not any(isinstance(violation, MissingUxJourney) for violation in violations)


def test_order_not_topological_fires_for_a_later_dependency() -> None:
    from harness.planning.proposal import OrderNotTopological

    # "b" is listed after "a" but "a" depends on it: valid DAG, wrong order.
    proposal = _proposal(_chunk("a", deps=("b",)), _chunk("b"))
    violation = _one(validate_proposal(proposal, known=_known(1)), OrderNotTopological)
    assert isinstance(violation, OrderNotTopological)
    assert (violation.position, violation.chunk_id, violation.depends_on) == (0, "a", ("b",))


def test_proposal_too_large_fires_over_the_chunk_cap() -> None:
    from harness.planning.proposal import ProposalTooLarge

    chunks = tuple(_chunk(f"c{i}") for i in range(MAX_PROPOSED_CHUNKS + 1))
    violation = _one(
        validate_proposal(_proposal(*chunks), known=_known(1)),
        ProposalTooLarge,
    )
    assert isinstance(violation, ProposalTooLarge)
    assert (violation.chunk_count, violation.limit) == (
        MAX_PROPOSED_CHUNKS + 1,
        MAX_PROPOSED_CHUNKS,
    )


# --- construction (D9: shape errors are construction errors) ---


def test_from_mapping_builds_the_full_document() -> None:
    document = {
        "schema": "harness/plan/proposal",
        "v": 1,
        "notes": "n",
        "chunks": [
            {
                "id": "c1",
                "title": "t",
                "kind": "fix",
                "issues": [1, 2],
                "depends_on": [],
                "effort": "low",
                "risks": "r",
                "acceptance": ["a"],
                "ux_journey": None,
            }
        ],
    }
    proposal = from_mapping(document)
    assert proposal.chunks[0].issues == (1, 2)
    assert proposal.chunks[0].ux_journey is None


def test_from_mapping_rejects_an_off_enum_kind_and_effort() -> None:
    chunk: dict[str, object] = {
        "id": "c1",
        "title": "t",
        "kind": "sparkle",
        "issues": [1],
        "depends_on": [],
        "effort": "low",
        "risks": "",
        "acceptance": [],
        "ux_journey": None,
    }
    document: dict[str, object] = {
        "schema": "harness/plan/proposal",
        "v": 1,
        "notes": "",
        "chunks": [chunk],
    }
    with pytest.raises(ValueError):
        from_mapping(document)
    chunk["kind"] = "fix"
    chunk["effort"] = "immense"
    with pytest.raises(ValueError):
        from_mapping(document)


def test_a_valid_proposal_has_no_violations() -> None:
    proposal = _proposal(
        _chunk("a", issues=(1, 2)),
        _chunk("b", issues=(3,), deps=("a",), kind="feat", ux_journey="j.md"),
    )
    assert validate_proposal(proposal, known=_known(1, 2, 3)) == ()


# --- properties (plan §4) ---


@dataclass(frozen=True)
class _CycleCase:
    ids: tuple[str, ...]
    cycle: tuple[str, ...]
    extra_into_edges: tuple[tuple[str, str], ...]
    issues: tuple[int, ...]


_cycle_cases = st.integers(min_value=1, max_value=len(_ALPHABET)).flatmap(
    lambda size: st.integers(min_value=1, max_value=size).flatmap(
        lambda cycle_size: st.tuples(
            st.permutations(_ALPHABET[:size]),
            st.permutations(_ALPHABET[:size][:cycle_size]),
            st.lists(
                st.tuples(
                    st.sampled_from(_ALPHABET[:size]),
                    st.sampled_from(_ALPHABET[:size][:cycle_size]),
                ),
                max_size=size,
            ),
            st.permutations(range(1, size + 1)),
        ).map(
            lambda draw: _CycleCase(
                ids=tuple(draw[0]),
                cycle=tuple(draw[1]),
                extra_into_edges=tuple(
                    (source, target)
                    for source, target in draw[2]
                    if source not in draw[1] and source != target
                ),
                issues=tuple(draw[3]),
            )
        )
    )
)


@given(_cycle_cases)
def test_every_generated_cycle_rejected(case: _CycleCase) -> None:
    from harness.planning.proposal import DependencyCycle

    rotation = {
        member: case.cycle[(index + 1) % len(case.cycle)] for index, member in enumerate(case.cycle)
    }
    deps: dict[str, tuple[str, ...]] = {}
    for member in case.ids:
        edges = [rotation[member]] if member in rotation else []
        edges.extend(target for source, target in case.extra_into_edges if source == member)
        deps[member] = tuple(dict.fromkeys(edges))
    chunks = tuple(
        _chunk(member, issues=(case.issues[index],), deps=deps[member])
        for index, member in enumerate(case.ids)
    )
    known = _known(*case.issues)
    violation = _one(validate_proposal(_proposal(*chunks), known=known), DependencyCycle)
    assert isinstance(violation, DependencyCycle)
    assert set(violation.chunk_ids) == set(case.cycle)


@given(_cycle_cases)
def test_cycle_free_variant_of_the_same_graph_has_no_cycle_violation(case: _CycleCase) -> None:
    from harness.planning.proposal import DependencyCycle

    # The same graph with the rotation edges dropped (deps kept pointing
    # into the cycle set only when they come from outside) is acyclic:
    # edges only ever point INTO the cycle set, none leave it.
    cycle_set = set(case.cycle)
    deps: dict[str, tuple[str, ...]] = {}
    for member in case.ids:
        if member in cycle_set:
            deps[member] = ()
        else:
            deps[member] = tuple(
                dict.fromkeys(
                    target for source, target in case.extra_into_edges if source == member
                )
            )
    chunks = tuple(
        _chunk(member, issues=(case.issues[index],), deps=deps[member])
        for index, member in enumerate(case.ids)
    )
    known = _known(*case.issues)
    violations = validate_proposal(_proposal(*chunks), known=known)
    assert not any(isinstance(violation, DependencyCycle) for violation in violations)


@dataclass(frozen=True)
class _ValidCase:
    ids: tuple[str, ...]
    deps: tuple[tuple[str, str], ...]
    issues: tuple[int, ...]
    feat_positions: tuple[int, ...]


_valid_cases = st.integers(min_value=1, max_value=len(_ALPHABET)).flatmap(
    lambda size: st.tuples(
        st.permutations(_ALPHABET[:size]),
        st.lists(
            st.tuples(
                st.integers(min_value=0, max_value=size - 1),
                st.integers(min_value=0, max_value=size - 1),
            ),
            max_size=size,
        ),
        st.permutations(range(1, size + 1)),
        st.lists(st.booleans(), min_size=size, max_size=size),
    ).map(
        lambda draw: _ValidCase(
            ids=tuple(draw[0]),
            # A valid LISTING lists dependencies first: the later-indexed
            # chunk depends on the earlier-indexed one.
            deps=tuple(
                (draw[0][target], draw[0][source]) for source, target in draw[1] if source < target
            ),
            issues=tuple(draw[2]),
            feat_positions=tuple(i for i, flag in enumerate(draw[3]) if flag),
        )
    )
)


@given(_valid_cases)
def test_valid_acyclic_topological_proposal_passes(case: _ValidCase) -> None:
    deps: dict[str, tuple[str, ...]] = {member: () for member in case.ids}
    for source, target in case.deps:
        deps[source] = tuple(dict.fromkeys(deps[source] + (target,)))
    chunks = tuple(
        _chunk(
            member,
            issues=(case.issues[index],),
            deps=deps[member],
            kind="feat" if index in case.feat_positions else "fix",
            ux_journey="j.md" if index in case.feat_positions else None,
        )
        for index, member in enumerate(case.ids)
    )
    known = _known(*case.issues)
    assert validate_proposal(_proposal(*chunks), known=known) == ()


_reuse_cases = st.tuples(
    st.sampled_from(_ALPHABET),
    st.sampled_from(_ALPHABET),
    st.permutations(range(1, 6)),
).filter(lambda draw: draw[0] != draw[1])


@given(_reuse_cases)
def test_every_issue_reuse_rejected(draw: tuple[str, str, tuple[int, ...]]) -> None:
    from harness.planning.proposal import IssueReuse

    # A valid two-chunk proposal; the last issue lands in both chunks.
    first, second, issues = draw
    chunks = (
        _chunk(first, issues=(issues[0], issues[-1])),
        _chunk(second, issues=(issues[-1],)),
    )
    violation = _one(validate_proposal(_proposal(*chunks), known=_known(*issues)), IssueReuse)
    assert isinstance(violation, IssueReuse)
    assert violation.number == issues[-1]
    assert violation.chunk_ids == tuple(sorted((first, second)))
