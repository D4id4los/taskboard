"""The chunking proposal: dataclasses, ``from_mapping``, the validator (D9).

Shape is a construction concern (``from_mapping`` raises
``TypeError``/``ValueError`` naturally — a chunk whose ``kind`` is off
the seven commit types or whose ``effort`` is off the three is a
construction error, not a validator violation); semantics live in
:func:`validate_proposal`, one frozen dataclass per D9 row. The bounds
are module constants, pinned by tests, tuned by editing the constant
only. The proposal is input to the operator's acceptance and then to a
planning agent — it is never a dispatch plan and never dispatches
anything (AGENTS §7; design §12).
"""

from collections.abc import Mapping, Sequence
from dataclasses import dataclass

#: The proposal document's schema (the model's reply; the written file's
#: outer envelope is ``harness/plan/propose`` — D10).
PROPOSAL_SCHEMA = "harness/plan/proposal"

#: The seven commit types (docs/coding_guidelines.org §7).
COMMIT_KINDS: tuple[str, ...] = ("feat", "fix", "refactor", "test", "docs", "ci", "chore")
EFFORT_KINDS: tuple[str, ...] = ("low", "medium", "high")

#: The labels that rule an issue out of any proposal (D9: a needs-design
#: or blocked-upstream issue needs a ruling or an upstream fix first).
RULED_OUT_LABELS: frozenset[str] = frozenset({"needs-design", "blocked-upstream"})

# --- the dossier's size bounds (D9, recorded) ---
MAX_DOSSIER_ISSUES = 60
MAX_DOSSIER_BODY_CHARS = 2000
MAX_PROPOSED_CHUNKS = 15
MAX_CHUNK_ISSUES = 8


@dataclass(frozen=True)
class IssueFacts:
    """What the validator may know about one issue: its number and labels."""

    number: int
    labels: tuple[str, ...]


@dataclass(frozen=True)
class ProposedChunk:
    """One proposed chunk of work (D9)."""

    id: str
    title: str
    kind: str  # one of COMMIT_KINDS
    issues: tuple[int, ...]
    depends_on: tuple[str, ...]
    effort: str  # one of EFFORT_KINDS
    risks: str
    acceptance: tuple[str, ...]
    ux_journey: str | None  # the accepted journey plan's path, or None


@dataclass(frozen=True)
class ChunkProposal:
    """The whole proposal: chunks in proposed order plus operator notes."""

    chunks: tuple[ProposedChunk, ...]
    notes: str


def _require_str(mapping: Mapping[str, object], key: str) -> str:
    value = mapping.get(key)
    if not isinstance(value, str):
        raise TypeError(f"{key} must be a string")
    return value


def _require_str_tuple(mapping: Mapping[str, object], key: str) -> tuple[str, ...]:
    value = mapping.get(key)
    if not isinstance(value, list) or not all(isinstance(item, str) for item in value):
        raise TypeError(f"{key} must be a list of strings")
    return tuple(value)


def _require_int_tuple(mapping: Mapping[str, object], key: str) -> tuple[int, ...]:
    value = mapping.get(key)
    if not isinstance(value, list) or not all(
        isinstance(item, int) and not isinstance(item, bool) for item in value
    ):
        raise TypeError(f"{key} must be a list of integers")
    return tuple(value)


def _chunk_of(row: object) -> ProposedChunk:
    if not isinstance(row, Mapping):
        raise TypeError("each chunk must be an object")
    kind = _require_str(row, "kind")
    if kind not in COMMIT_KINDS:
        raise ValueError(f"kind {kind!r} is not one of {COMMIT_KINDS}")
    effort = _require_str(row, "effort")
    if effort not in EFFORT_KINDS:
        raise ValueError(f"effort {effort!r} is not one of {EFFORT_KINDS}")
    journey = row.get("ux_journey")
    if journey is not None and not isinstance(journey, str):
        raise TypeError("ux_journey must be a string or null")
    chunk_id = _require_str(row, "id")
    if not chunk_id:
        raise ValueError("chunk id must be non-empty")
    return ProposedChunk(
        id=chunk_id,
        title=_require_str(row, "title"),
        kind=kind,
        issues=_require_int_tuple(row, "issues"),
        depends_on=_require_str_tuple(row, "depends_on"),
        effort=effort,
        risks=_require_str(row, "risks"),
        acceptance=_require_str_tuple(row, "acceptance"),
        ux_journey=journey,
    )


def from_mapping(mapping: Mapping[str, object]) -> ChunkProposal:
    """The typed constructor ``ask_typed`` builds with: shape violations
    raise ``TypeError``/``ValueError`` (D9's construction-error path)."""
    if mapping.get("schema") != PROPOSAL_SCHEMA:
        raise ValueError(f"schema must be {PROPOSAL_SCHEMA!r}")
    if mapping.get("v") != 1:
        raise ValueError("v must be 1")
    rows = mapping.get("chunks")
    if not isinstance(rows, list):
        raise TypeError("chunks must be a list")
    notes = mapping.get("notes")
    if not isinstance(notes, str):
        raise TypeError("notes must be a string")
    return ChunkProposal(chunks=tuple(_chunk_of(row) for row in rows), notes=notes)


# --- the validator's variants (D9's table, one dataclass each) ---


@dataclass(frozen=True)
class UnknownIssue:
    """A proposed issue is not in the known set."""

    number: int


@dataclass(frozen=True)
class IssueReuse:
    """One issue in two or more chunks."""

    number: int
    chunk_ids: tuple[str, ...]


@dataclass(frozen=True)
class EmptyChunk:
    """A chunk proposing no issues."""

    chunk_id: str


@dataclass(frozen=True)
class ChunkTooLarge:
    """A chunk over the per-chunk issue bound."""

    chunk_id: str
    count: int
    limit: int


@dataclass(frozen=True)
class UnknownDependency:
    """A dependency naming no chunk listed in the proposal."""

    chunk_id: str
    dependency: str


@dataclass(frozen=True)
class DependencyCycle:
    """The dependency graph is not a DAG; the members of the reported cycle."""

    chunk_ids: tuple[str, ...]


@dataclass(frozen=True)
class RuledOutIssue:
    """An issue carrying ``needs-design`` or ``blocked-upstream`` was proposed."""

    number: int
    label: str


@dataclass(frozen=True)
class MissingUxJourney:
    """User-visible work (``feat``) with no accepted journey plan cited
    (AGENTS §7's law; ``feat`` is the user-visible kind — D9's mapping)."""

    chunk_id: str


@dataclass(frozen=True)
class OrderNotTopological:
    """A listed chunk depends on a chunk listed after it (a valid DAG in
    the wrong order)."""

    position: int
    chunk_id: str
    depends_on: tuple[str, ...]


@dataclass(frozen=True)
class ProposalTooLarge:
    """More proposed chunks than the bound."""

    chunk_count: int
    limit: int


def _find_cycle(ids: Sequence[str], edges: Mapping[str, Sequence[str]]) -> tuple[str, ...] | None:
    """One cycle's members in DFS path order, or ``None``. Edges to ids
    outside ``ids`` are ignored here — :class:`UnknownDependency` owns
    them; a self-dependency is the one-member cycle."""
    WHITE, GREY, BLACK = 0, 1, 2
    id_set = set(ids)
    color = {chunk_id: WHITE for chunk_id in ids}
    for root in ids:
        if color[root] != WHITE:
            continue
        color[root] = GREY
        path = [root]
        stack = [iter(edges.get(root, ()))]
        while stack:
            advanced = False
            for nxt in stack[-1]:
                if nxt not in id_set:
                    continue
                if color[nxt] == GREY:
                    return tuple(path[path.index(nxt) :])
                if color[nxt] == WHITE:
                    color[nxt] = GREY
                    path.append(nxt)
                    stack.append(iter(edges.get(nxt, ())))
                    advanced = True
                    break
            if not advanced:
                color[path.pop()] = BLACK
                stack.pop()
    return None


def validate_proposal(
    proposal: ChunkProposal, *, known: Mapping[int, IssueFacts]
) -> tuple[object, ...]:
    """Every violation, in a deterministic order: document-level, then
    per-chunk shape-and-semantics, then the cross-chunk checks (reuse,
    dependencies, cycles, listing order)."""
    violations: list[object] = []
    if len(proposal.chunks) > MAX_PROPOSED_CHUNKS:
        violations.append(
            ProposalTooLarge(chunk_count=len(proposal.chunks), limit=MAX_PROPOSED_CHUNKS)
        )
    ids = [chunk.id for chunk in proposal.chunks]
    id_set = set(ids)
    position_of = {chunk_id: position for position, chunk_id in enumerate(ids)}

    for chunk in proposal.chunks:
        if not chunk.issues:
            violations.append(EmptyChunk(chunk_id=chunk.id))
        elif len(chunk.issues) > MAX_CHUNK_ISSUES:
            violations.append(
                ChunkTooLarge(chunk_id=chunk.id, count=len(chunk.issues), limit=MAX_CHUNK_ISSUES)
            )
        for number in chunk.issues:
            facts = known.get(number)
            if facts is None:
                violations.append(UnknownIssue(number=number))
            else:
                for label in facts.labels:
                    if label in RULED_OUT_LABELS:
                        violations.append(RuledOutIssue(number=number, label=label))
        if chunk.kind == "feat" and chunk.ux_journey is None:
            violations.append(MissingUxJourney(chunk_id=chunk.id))

    owners: dict[int, list[str]] = {}
    for chunk in proposal.chunks:
        for number in sorted(set(chunk.issues)):
            owners.setdefault(number, []).append(chunk.id)
    for number in sorted(owners):
        if len(owners[number]) > 1:
            violations.append(IssueReuse(number=number, chunk_ids=tuple(sorted(owners[number]))))

    for chunk in proposal.chunks:
        for dependency in chunk.depends_on:
            if dependency not in id_set:
                violations.append(UnknownDependency(chunk_id=chunk.id, dependency=dependency))

    edges = {
        chunk.id: tuple(dependency for dependency in chunk.depends_on if dependency in id_set)
        for chunk in proposal.chunks
    }
    cycle = _find_cycle(ids, edges)
    if cycle is not None:
        violations.append(DependencyCycle(chunk_ids=cycle))

    for position, chunk in enumerate(proposal.chunks):
        later = tuple(
            dependency
            for dependency in chunk.depends_on
            if dependency in position_of and position_of[dependency] > position
        )
        if later:
            violations.append(
                OrderNotTopological(position=position, chunk_id=chunk.id, depends_on=later)
            )
    return tuple(violations)
