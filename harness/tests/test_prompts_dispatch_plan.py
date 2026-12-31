"""The dispatch-plan parser (stage-1 plan D11/B7).

The two fixtures are LIVE files (the drift gate works in both
directions): the dispatch-plan template and THIS repository's own
dispatch plan. When either document moves, the count pins flip the test
and the fix is re-pinning with the new measured counts — never
loosening the assertion. The evidence slots live inside the review
prompts' bodies (each stage-3 prompt carries the
``<<<EVIDENCE``/``EVIDENCE>>>`` pair verbatim).
"""

import re
from pathlib import Path

from harness.dispatch.report_block import FENCE_CLOSER_PATTERN, FENCE_OPENER_PATTERN
from harness.prompts.dispatch_plan import (
    DuplicatePromptLabel,
    MalformedEvidenceMarker,
    MalformedHeading,
    NoChunkHeadings,
    ParsedDispatchPlan,
    UnclosedFence,
    parse_dispatch_plan,
)

_REPO_ROOT = Path(__file__).resolve().parents[2]
_TEMPLATE = _REPO_ROOT / ".artifacts" / "templates" / "dispatch-plan.md"
_LIVE_PLAN = (
    _REPO_ROOT
    / ".artifacts"
    / "plans"
    / "2026-12-29-pipeline-harness-implementation-dispatch-plan.md"
)


def _parse(path: Path) -> ParsedDispatchPlan:
    result = parse_dispatch_plan(path.read_text(encoding="utf-8"))
    assert isinstance(result, ParsedDispatchPlan)
    return result


# --- the live fixtures (the drift gate) ---


def test_parses_template_fixture_counts() -> None:
    plan = _parse(_TEMPLATE)
    assert len(plan.chunks) == 2
    assert len(plan.prompts) == 3
    assert plan.evidence_slots == ()
    first, stub = plan.chunks
    assert (first.number, first.branch) == (1, "<branch>")
    assert first.issue_number is None
    assert first.covers_lines != ()
    assert first.acceptance_lines != ()
    # The stub chunk parses total: a heading with no body carries empty
    # covers, acceptance and no prompts.
    assert (stub.number, stub.branch) == (2, "<branch>")
    assert stub.covers_lines == ()
    assert stub.acceptance_lines == ()
    assert [prompt.stage for prompt in plan.prompts] == [1, 2, 3]
    assert [prompt.role for prompt in plan.prompts] == [
        "planning",
        "implementation",
        "review",
    ]


def test_parses_real_plan_counts() -> None:
    plan = _parse(_LIVE_PLAN)
    assert len(plan.chunks) == 11
    assert len(plan.prompts) == 33
    assert len(plan.evidence_slots) == 11


def test_real_plan_prompt_roles() -> None:
    plan = _parse(_LIVE_PLAN)
    by_chunk: dict[int, list[str]] = {}
    for prompt in plan.prompts:
        by_chunk.setdefault(prompt.chunk, []).append(f"{prompt.stage}:{prompt.role}")
    assert sorted(by_chunk) == list(range(1, 12))
    for chunk, entries in by_chunk.items():
        assert entries == [
            "1:planning",
            "2:implementation",
            "3:review",
        ], (chunk, entries)
    chunk7 = _parse(_LIVE_PLAN)
    assert [(p.chunk, p.stage) for p in chunk7.prompts if p.chunk == 7] == [
        (7, 1),
        (7, 2),
        (7, 3),
    ]


def test_real_plan_chunk_headings_carry_branches_and_issues() -> None:
    plan = _parse(_LIVE_PLAN)
    seven = next(chunk for chunk in plan.chunks if chunk.number == 7)
    assert seven.branch == "dx/harness-llm-prompts"
    assert seven.issue_number == 2389
    assert all(chunk.branch.startswith("dx/") for chunk in plan.chunks)
    assert all(chunk.issue_number is not None for chunk in plan.chunks)


def test_real_plan_evidence_slots_are_captured() -> None:
    plan = _parse(_LIVE_PLAN)
    assert all("(EVIDENCE)" in slot for slot in plan.evidence_slots)


# --- the grammar's typed errors and rules (synthetic fixtures) ---


def _synthetic(body: str) -> str:
    return body


def test_four_backtick_fence_wraps_three_backtick_body() -> None:
    text = (
        "# T\n\n"
        "## 1. Chunk 1 — one (`dx/one`)\n\n"
        "**Prompt 1.1 (planning):**\n\n"
        "````text\n"
        "outer body\n"
        "```yaml\n"
        "inner: fenced\n"
        "```\n"
        "still outer\n"
        "````\n"
    )
    result = parse_dispatch_plan(text)
    assert isinstance(result, ParsedDispatchPlan)
    assert len(result.prompts) == 1
    assert result.prompts[0].body == ("outer body\n```yaml\ninner: fenced\n```\nstill outer\n")


def test_unclosed_fence_is_typed_error() -> None:
    text = (
        "# T\n\n"
        "## 1. Chunk 1 — one (`dx/one`)\n\n"
        "**Prompt 1.1 (planning):**\n\n"
        "```text\n"
        "never closed\n"
    )
    result = parse_dispatch_plan(text)
    assert isinstance(result, UnclosedFence)
    assert result.detail["label"] == "Prompt 1.1"


def test_duplicate_prompt_label_is_typed_error() -> None:
    text = (
        "# T\n\n"
        "## 1. Chunk 1 — one (`dx/one`)\n\n"
        "**Prompt 1.1 (planning):**\n\n"
        "```text\nfirst\n```\n\n"
        "**Prompt 1.1 (review):**\n\n"
        "```text\nsecond\n```\n"
    )
    result = parse_dispatch_plan(text)
    assert isinstance(result, DuplicatePromptLabel)
    assert result.detail["label"] == "Prompt 1.1"


def test_malformed_heading_is_typed_error() -> None:
    text = "# T\n\n## 1. Chunk 1 — no branch token here\n"
    result = parse_dispatch_plan(text)
    assert isinstance(result, MalformedHeading)
    assert "no branch token" in str(result.detail["line"])


def test_unclosed_evidence_marker_is_typed_error() -> None:
    text = (
        "# T\n\n"
        "## 1. Chunk 1 — one (`dx/one`)\n\n"
        "**Prompt 1.1 (planning):**\n\n"
        "```text\n"
        "<<<EVIDENCE\n"
        "never closed\n"
        "```\n"
    )
    result = parse_dispatch_plan(text)
    assert isinstance(result, MalformedEvidenceMarker)


def test_evidence_closer_without_opener_is_typed_error() -> None:
    text = (
        "# T\n\n"
        "## 1. Chunk 1 — one (`dx/one`)\n\n"
        "**Prompt 1.1 (planning):**\n\n"
        "```text\n"
        "EVIDENCE>>>\n"
        "```\n"
    )
    result = parse_dispatch_plan(text)
    assert isinstance(result, MalformedEvidenceMarker)


def test_no_chunk_headings_is_typed_error() -> None:
    result = parse_dispatch_plan("# Just a document\n\nNo chunks here.\n")
    assert isinstance(result, NoChunkHeadings)


def test_prompt_body_byte_identical_to_fence_content() -> None:
    body_text = "line one\n  indented two\n\nlast line\n"
    text = (
        "# T\n\n"
        "## 1. Chunk 1 — one (`dx/one`)\n\n"
        "**Prompt 1.1 (planning):**\n\n"
        "```text\n"
        f"{body_text}"
        "```\n"
    )
    result = parse_dispatch_plan(text)
    assert isinstance(result, ParsedDispatchPlan)
    assert result.prompts[0].body == body_text


def test_fence_patterns_stay_shared_with_report_block() -> None:
    # The grammar constants are the report_block module's; the dispatch
    # plan parser imports them (one fence grammar, D11/D14).
    assert re.compile(FENCE_OPENER_PATTERN).match("```text") is not None
    assert re.compile(FENCE_CLOSER_PATTERN).match("```") is not None


def test_chunk_title_parsed_from_heading() -> None:
    # The PR title's source (D2, ruling Q5/#2461 option A): the chunk
    # heading's tail before the backticked branch group, trailing
    # separators stripped; the branch and issue groups never leak in;
    # an em-dash inside the title survives intact.
    result = parse_dispatch_plan(
        "# T\n\n"
        "## 9. Chunk 9 — the fixture chunk (`dx/fixture-chunk`, #2399)\n\n"
        "## 2. Chunk 2 — no issue here (`dx/no-issue`)\n\n"
        "## 3. Chunk 3 — the em—dash title — kept (`dx/em`, #1)\n"
    )
    assert isinstance(result, ParsedDispatchPlan)
    nine, two, three = result.chunks
    assert nine.title == "the fixture chunk"
    assert two.title == "no issue here"
    assert three.title == "the em—dash title — kept"


def test_docs_only_marker_parsed() -> None:
    # D8's explicit marker: the Covers block carries a line starting
    # exactly ``- **docs-only**`` — the dispatcher's mark, never
    # inferred. The marker line is part of the Covers block.
    marked = _synthetic(
        "# T\n\n"
        "## 9. Chunk 9 — the marked chunk (`dx/marked`, #1)\n\n"
        "- **Covers**: the marked chunk.\n"
        "- **docs-only**: documentation only, the dispatcher's own mark.\n\n"
        "**Prompt 9.1 (planning):**\n\n"
        "```text\nbody\n```\n"
    )
    result = parse_dispatch_plan(marked)
    assert isinstance(result, ParsedDispatchPlan)
    nine = result.chunks[0]
    assert nine.docs_only is True
    assert any(line.startswith("- **docs-only**") for line in nine.covers_lines)
    # The unmarked chunk stays False (the default; never inferred).
    unmarked = _synthetic(
        "# T\n\n"
        "## 9. Chunk 9 — the plain chunk (`dx/plain`, #1)\n\n"
        "- **Covers**: the plain chunk.\n\n"
        "**Prompt 9.1 (planning):**\n\n"
        "```text\nbody\n```\n"
    )
    result = parse_dispatch_plan(unmarked)
    assert isinstance(result, ParsedDispatchPlan)
    assert result.chunks[0].docs_only is False
