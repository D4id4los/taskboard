"""The assembler (stage-1 plan D13/B8) over the live plan's chunk 7.

The CHUNK_PROMPT part is the parsed body byte-for-byte (the acceptance
clause); the markers mirror the dispatch plan's own evidence-marker
idiom; the dynamic sections join in the fixed order and only when
given. Assembly is pure text composition — nothing is spawned.
"""

from pathlib import Path

import pytest

from harness.dispatch.agents import AgentDeath, AgentDeathKind
from harness.errors import HarnessError
from harness.prompts.assemble import (
    COMPRESSED_NOTE,
    KIND_RETRY,
    PromptNotFound,
    build_prompt,
    render_retry_note,
)
from harness.prompts.dispatch_plan import ParsedDispatchPlan, parse_dispatch_plan

_REPO_ROOT = Path(__file__).resolve().parents[2]
_LIVE_PLAN = (
    _REPO_ROOT
    / ".artifacts"
    / "plans"
    / "2026-12-29-pipeline-harness-implementation-dispatch-plan.md"
)

_DISCIPLINE = "DISCIPLINE PREAMBLE\n\nthe rules"


def _plan() -> ParsedDispatchPlan:
    result = parse_dispatch_plan(_LIVE_PLAN.read_text(encoding="utf-8"))
    assert isinstance(result, ParsedDispatchPlan)
    return result


def test_assembles_discipline_plus_verbatim_prompt() -> None:
    plan = _plan()
    prompt = build_prompt(plan, chunk=7, stage=1, discipline=_DISCIPLINE)
    assert [part.kind for part in prompt.parts] == ["DISCIPLINE", "CHUNK_PROMPT"]
    parsed_body = next(entry.body for entry in plan.prompts if (entry.chunk, entry.stage) == (7, 1))
    assert prompt.parts[1].text == parsed_body
    assert prompt.text == (
        f"<<<DISCIPLINE\n{_DISCIPLINE}\nDISCIPLINE>>>\n\n"
        f"<<<CHUNK_PROMPT\n{parsed_body}\nCHUNK_PROMPT>>>"
    )


def test_chunk_7_stage_1_body_is_the_plan_verbatim() -> None:
    # The acceptance clause pinned against the live plan's own slice.
    prompt = build_prompt(_plan(), chunk=7, stage=1)
    assert prompt.parts[1].text.startswith("You are the stage-1 PLANNING agent for chunk 7")
    assert prompt.parts[1].text.endswith(
        "Report: plan path, decisions, the probe's design, risks, estimated diff size.\n"
    )


def test_markers_preserved_byte_for_byte() -> None:
    prompt = build_prompt(
        _plan(), chunk=7, stage=2, evidence="E", landed="L", bundle="B", discipline="D"
    )
    lines = prompt.text.splitlines()
    assert lines[0] == "<<<DISCIPLINE"
    assert lines[2] == "DISCIPLINE>>>"
    assert "<<<CHUNK_PROMPT" in lines
    assert "CHUNK_PROMPT>>>" in lines
    assert "<<<EVIDENCE\nE\nEVIDENCE>>>" in prompt.text
    assert "<<<LANDED_STATE\nL\nLANDED_STATE>>>" in prompt.text
    assert "<<<FAILURE_BUNDLE\nB\nFAILURE_BUNDLE>>>" in prompt.text


def test_dynamic_sections_included_only_when_given() -> None:
    plan = _plan()
    bare = build_prompt(plan, chunk=7, stage=3, discipline="D")
    assert [part.kind for part in bare.parts] == ["DISCIPLINE", "CHUNK_PROMPT"]
    partial = build_prompt(plan, chunk=7, stage=3, evidence="E", bundle="B", discipline="D")
    assert [part.kind for part in partial.parts] == [
        "DISCIPLINE",
        "CHUNK_PROMPT",
        "EVIDENCE",
        "FAILURE_BUNDLE",
    ]
    full = build_prompt(
        plan, chunk=7, stage=3, evidence="E", landed="L", bundle="B", discipline="D"
    )
    assert [part.kind for part in full.parts] == [
        "DISCIPLINE",
        "CHUNK_PROMPT",
        "EVIDENCE",
        "LANDED_STATE",
        "FAILURE_BUNDLE",
    ]


def test_unknown_chunk_or_stage_is_typed_prompt_not_found() -> None:
    with pytest.raises(PromptNotFound):
        build_prompt(_plan(), chunk=99, stage=1)
    with pytest.raises(PromptNotFound):
        build_prompt(_plan(), chunk=7, stage=4)
    assert issubclass(PromptNotFound, HarnessError)


def test_discipline_parameter_is_injected_verbatim() -> None:
    prompt = build_prompt(_plan(), chunk=7, stage=1, discipline=_DISCIPLINE)
    assert prompt.parts[0].text == _DISCIPLINE


def test_compressed_note_part() -> None:
    # The compressed walk's note rides one part (stage-1 chunk-9 plan
    # D8): between DISCIPLINE and CHUNK_PROMPT, present only when given.
    plan = _plan()
    bare = build_prompt(plan, chunk=7, stage=1, discipline="D")
    assert [part.kind for part in bare.parts] == ["DISCIPLINE", "CHUNK_PROMPT"]
    with_note = build_prompt(
        plan, chunk=7, stage=1, discipline="D", compressed_note=COMPRESSED_NOTE
    )
    assert [part.kind for part in with_note.parts] == [
        "DISCIPLINE",
        "COMPRESSED",
        "CHUNK_PROMPT",
    ]
    assert with_note.parts[1].text == COMPRESSED_NOTE
    assert "<<<COMPRESSED\n" in with_note.text
    assert with_note.text.index("COMPRESSED>>>") < with_note.text.index("<<<CHUNK_PROMPT")


def test_build_prompt_places_the_retry_part_after_landed_state() -> None:
    plan = _plan()
    assert KIND_RETRY == "STAGE_RETRY"
    bare = build_prompt(
        plan, chunk=7, stage=3, evidence="E", landed="L", bundle="B", discipline="D"
    )
    assert KIND_RETRY not in [part.kind for part in bare.parts]
    full = build_prompt(
        plan,
        chunk=7,
        stage=3,
        evidence="E",
        landed="L",
        retry="R",
        bundle="B",
        discipline="D",
    )
    assert [part.kind for part in full.parts] == [
        "DISCIPLINE",
        "CHUNK_PROMPT",
        "EVIDENCE",
        "LANDED_STATE",
        "STAGE_RETRY",
        "FAILURE_BUNDLE",
    ]
    assert full.parts[4].text == "R"
    assert "<<<STAGE_RETRY\nR\nSTAGE_RETRY>>>" in full.text


def test_render_retry_note_names_the_attempts() -> None:
    # Pairwise-distinct numbers and a digit-free detail: every digit in
    # the note belongs to exactly one argument, so a dropped placeholder
    # fails its own line.
    death = AgentDeath(kind=AgentDeathKind.OUTPUT_CAP, detail="finish=length")
    note = render_retry_note(
        attempt=1,
        death=death,
        next_attempt=2,
        max_retries=3,
    )
    assert str(1) in note
    assert str(2) in note
    assert str(3) in note
    assert death.detail in note
    assert death.kind.value in note
