"""The house dispatch-plan parser (design §12, stage-1 plan D11).

Parses a dispatch plan — chunk headings
``## <K>. Chunk <N> — <name> (`` `<branch>` ``[, #<issue>])``, the
``**Prompt <N>.<M> (<role>):**`` fenced blocks (three or four backticks),
the ``Covers``/``Acceptance`` bullets as raw lines, and the
``<<<EVIDENCE``/``EVIDENCE>>>`` slots — into a typed document or a typed
error, never an exception. Its fixtures are the template and this
repository's own dispatch plan: the tests pin measured counts, so the
parser is a drift gate in both directions (a document that moves flips
a test; the fix is re-pinning the measured truth).

The fence grammar is the package's one scanner's rules
(:mod:`harness.dispatch.report_block`'s opener/closer patterns, D11's
run-length rule); this module scans by line index because a prompt's
body must be tied to the label above it, and the evidence slots live
*inside* the prompt bodies (each stage-3 prompt carries the pair
verbatim).
"""

import enum
import re
from collections.abc import Mapping
from dataclasses import dataclass, field

from harness.dispatch.report_block import FENCE_CLOSER_PATTERN, FENCE_OPENER_PATTERN

_CHUNK_HEADING = re.compile(r"^## (\d+)\. Chunk (\d+) — (.+)$")
_PROMPT_LABEL = re.compile(r"^\*\*Prompt (\d+)\.(\d+) \(([a-z][a-z-]*)\):\*\*$")
_FIRST_BACKTICK_GROUP = re.compile(r"`([^`]+)`")
_TRAILING_ISSUE = re.compile(r"#(\d+)\s*\)\s*$")

_OPENER = re.compile(FENCE_OPENER_PATTERN)
_CLOSER = re.compile(FENCE_CLOSER_PATTERN)

_EVIDENCE_OPEN = "<<<EVIDENCE"
_EVIDENCE_CLOSE = "EVIDENCE>>>"

#: The bullets and labels that terminate a Covers/Acceptance block.
_BLOCK_TERMINATORS = ("- ", "## ", "**Prompt", _EVIDENCE_OPEN, _EVIDENCE_CLOSE)

#: The dispatcher's explicit docs-only marker (stage-1 chunk-9 plan D8):
#: a Covers-block line starting exactly with this prefix marks the chunk
#: compressed-eligible; the rest of the line is the justification. Never
#: inferred, never spelled any other way.
_DOCS_ONLY_MARKER = "- **docs-only**"


class PlanErrorVariant(enum.Enum):
    """The five typed parse errors of D11."""

    MALFORMED_HEADING = "malformed_heading"
    UNCLOSED_FENCE = "unclosed_fence"
    DUPLICATE_PROMPT_LABEL = "duplicate_prompt_label"
    MALFORMED_EVIDENCE_MARKER = "malformed_evidence_marker"
    NO_CHUNK_HEADINGS = "no_chunk_headings"


@dataclass(frozen=True)
class PlanParseError:
    """The typed parse failure: the variant plus its detail (the
    offending line or label)."""

    variant: PlanErrorVariant
    detail: Mapping[str, object] = field(default_factory=dict)


@dataclass(frozen=True)
class MalformedHeading(PlanParseError):
    """A ``Chunk`` heading whose tail carries no backticked branch."""

    variant: PlanErrorVariant = field(default=PlanErrorVariant.MALFORMED_HEADING, init=False)


@dataclass(frozen=True)
class UnclosedFence(PlanParseError):
    """A prompt label whose fence never closes."""

    variant: PlanErrorVariant = field(default=PlanErrorVariant.UNCLOSED_FENCE, init=False)


@dataclass(frozen=True)
class DuplicatePromptLabel(PlanParseError):
    """Two ``Prompt <N>.<M>`` labels with the same (chunk, stage)."""

    variant: PlanErrorVariant = field(default=PlanErrorVariant.DUPLICATE_PROMPT_LABEL, init=False)


@dataclass(frozen=True)
class MalformedEvidenceMarker(PlanParseError):
    """An unclosed ``<<<EVIDENCE`` or a closer without an opener."""

    variant: PlanErrorVariant = field(
        default=PlanErrorVariant.MALFORMED_EVIDENCE_MARKER, init=False
    )


@dataclass(frozen=True)
class NoChunkHeadings(PlanParseError):
    """The document carries no chunk heading at all."""

    variant: PlanErrorVariant = field(default=PlanErrorVariant.NO_CHUNK_HEADINGS, init=False)


@dataclass(frozen=True)
class ParsedChunk:
    """One chunk heading plus its raw Covers/Acceptance lines (the
    parser does not interpret the items; the drift gate uses counts).
    ``title`` is the heading's name — the tail before the backticked
    branch group, trailing separators stripped; the orchestrator's ship
    composes the PR title from it (D2, chunk 12). ``docs_only`` is the
    dispatcher's explicit ``- **docs-only**`` mark in the Covers block —
    the compressed walk's only eligibility fact (D8); never inferred
    from the chunk's content."""

    number: int
    branch: str
    title: str
    issue_number: int | None
    covers_lines: tuple[str, ...]
    acceptance_lines: tuple[str, ...]
    docs_only: bool = False


@dataclass(frozen=True)
class ParsedPrompt:
    """One verbatim prompt body, byte-for-byte as the fence carries it."""

    chunk: int
    stage: int
    role: str
    body: str


@dataclass(frozen=True)
class ParsedDispatchPlan:
    """The typed document: chunks in heading order, prompts sorted by
    (chunk, stage), the evidence slots in document order."""

    title: str
    chunks: tuple[ParsedChunk, ...]
    prompts: tuple[ParsedPrompt, ...]
    evidence_slots: tuple[str, ...]


def _fenced_body_after(lines: list[str], start: int) -> tuple[str, int] | None:
    """The first fenced body at or after ``start``: ``(body, resume_index)``,
    or ``None`` when no closer ends the opener's fence before EOF."""
    index = start
    while index < len(lines) and _OPENER.match(lines[index]) is None:
        index += 1
    if index >= len(lines):
        return None
    opener = _OPENER.match(lines[index])
    if opener is None:
        return None
    run = len(opener.group(1))
    scan = index + 1
    body_lines: list[str] = []
    while scan < len(lines):
        closer = _CLOSER.match(lines[scan])
        if closer is not None and len(closer.group(1)) >= run:
            body = "\n".join(body_lines) + ("\n" if body_lines else "")
            return body, scan + 1
        body_lines.append(lines[scan])
        scan += 1
    return None


def _bullet_block(lines: list[str], start: int) -> tuple[tuple[str, ...], int]:
    """The ``- **Covers**…`` / ``- **Acceptance**…`` bullet's raw lines
    (continuations until the next terminator); trailing blanks stripped,
    the terminator itself left for the main loop. The ``- **docs-only**``
    marker line is NOT a terminator — it is part of the Covers block it
    marks (D8)."""
    taken = [lines[start]]
    index = start + 1
    while index < len(lines) and not (
        lines[index].startswith(_BLOCK_TERMINATORS)
        and not lines[index].startswith(_DOCS_ONLY_MARKER)
    ):
        taken.append(lines[index])
        index += 1
    while taken and taken[-1].strip() == "":
        taken.pop()
    return tuple(taken), index


def _evidence_slots_of(lines: list[str], where: str) -> tuple[str, ...] | PlanParseError:
    """The ``<<<EVIDENCE``/``EVIDENCE>>>`` pairs inside one prompt body:
    each opener pairs with the next closer; the inner text is captured
    stripped (D11)."""
    slots: list[str] = []
    index = 0
    while index < len(lines):
        if lines[index] == _EVIDENCE_CLOSE:
            return MalformedEvidenceMarker(detail={"where": where, "line": lines[index]})
        if lines[index] != _EVIDENCE_OPEN:
            index += 1
            continue
        closer = next(
            (scan for scan in range(index + 1, len(lines)) if lines[scan] == _EVIDENCE_CLOSE),
            None,
        )
        if closer is None:
            return MalformedEvidenceMarker(detail={"where": where, "line": lines[index]})
        slots.append("\n".join(lines[index + 1 : closer]).strip())
        index = closer + 1
    return tuple(slots)


def _heading_title_of(tail: str) -> str:
    """The heading's title: the tail before the backticked branch
    group, trailing separators stripped (D2's recorded derivation — the
    heading title is the chunk's own name, deterministic)."""
    return tail.split("`", 1)[0].rstrip(" -—(").strip()


def _chunk_heading_of(line: str) -> ParsedChunk | PlanParseError | None:
    match = _CHUNK_HEADING.match(line)
    if match is None:
        return None
    tail = match.group(3)
    branch = _FIRST_BACKTICK_GROUP.search(tail)
    if branch is None:
        return MalformedHeading(detail={"line": line})
    issue = _TRAILING_ISSUE.search(tail)
    return ParsedChunk(
        number=int(match.group(2)),
        branch=branch.group(1),
        title=_heading_title_of(tail),
        issue_number=int(issue.group(1)) if issue is not None else None,
        covers_lines=(),
        acceptance_lines=(),
    )


def parse_dispatch_plan(text: str) -> ParsedDispatchPlan | PlanParseError:
    """Parse a house dispatch plan into the typed document (D11)."""
    lines = text.split("\n")
    title = next((line[2:].strip() for line in lines if line.startswith("# ")), "")
    chunks: list[ParsedChunk] = []
    prompts: list[ParsedPrompt] = []
    evidence_slots: list[str] = []
    seen_labels: set[tuple[int, int]] = set()
    index = 0
    while index < len(lines):
        line = lines[index]
        heading = _chunk_heading_of(line)
        if isinstance(heading, PlanParseError):
            return heading
        if heading is not None:
            chunks.append(heading)
            index += 1
            continue
        label = _PROMPT_LABEL.match(line)
        if label is not None:
            chunk_number, stage_number, role = (
                int(label.group(1)),
                int(label.group(2)),
                label.group(3),
            )
            label_text = f"Prompt {chunk_number}.{stage_number}"
            if (chunk_number, stage_number) in seen_labels:
                return DuplicatePromptLabel(detail={"label": label_text})
            seen_labels.add((chunk_number, stage_number))
            fenced = _fenced_body_after(lines, index + 1)
            if fenced is None:
                return UnclosedFence(detail={"label": label_text})
            body, resume = fenced
            prompts.append(
                ParsedPrompt(chunk=chunk_number, stage=stage_number, role=role, body=body)
            )
            slots = _evidence_slots_of(body.split("\n"), label_text)
            if isinstance(slots, PlanParseError):
                return slots
            evidence_slots.extend(slots)
            index = resume
            continue
        if chunks and line.startswith("- **Covers**"):
            block, index = _bullet_block(lines, index)
            chunks[-1] = ParsedChunk(
                number=chunks[-1].number,
                branch=chunks[-1].branch,
                title=chunks[-1].title,
                issue_number=chunks[-1].issue_number,
                covers_lines=block,
                acceptance_lines=chunks[-1].acceptance_lines,
                docs_only=any(line.startswith(_DOCS_ONLY_MARKER) for line in block),
            )
            continue
        if chunks and line.startswith("- **Acceptance**"):
            block, index = _bullet_block(lines, index)
            chunks[-1] = ParsedChunk(
                number=chunks[-1].number,
                branch=chunks[-1].branch,
                title=chunks[-1].title,
                issue_number=chunks[-1].issue_number,
                covers_lines=chunks[-1].covers_lines,
                acceptance_lines=block,
                docs_only=chunks[-1].docs_only,
            )
            continue
        index += 1
    if not chunks:
        return NoChunkHeadings(detail={"title": title})
    prompts.sort(key=lambda prompt: (prompt.chunk, prompt.stage))
    return ParsedDispatchPlan(
        title=title,
        chunks=tuple(chunks),
        prompts=tuple(prompts),
        evidence_slots=tuple(evidence_slots),
    )
