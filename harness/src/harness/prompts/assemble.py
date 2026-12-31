"""The stage-prompt assembler (design §12, stage-1 plan D13).

``build_prompt`` composes the discipline preamble (rendered from the
template — the single source, never hand-copied), the chunk's verbatim
prompt body from the parsed dispatch plan, and the dynamic sections
(the stage-2 hand-off evidence, a resume's landed state, a fixup's
failure bundle) in that fixed order. Each part is wrapped in the
marker idiom the dispatch plan's own prompts already use
(``<<<EVIDENCE``/``EVIDENCE>>>``): ``<<<KIND`` newline, the part text,
newline, ``KIND>>>`` — recorded deviation from D13's literal
``<<<<KIND>``/``<KIND>>>`` spelling, which is unbalanced and matches no
marker idiom in the corpus (the mirrored idiom is the rule's stated
substance). Prompt assembly is pure text composition — nothing is
spawned here (the agent spawn is chunk 8).
"""

from dataclasses import dataclass

from harness.errors import ExitCode, HarnessError
from harness.prompts.discipline import render_discipline
from harness.prompts.dispatch_plan import ParsedDispatchPlan

#: The part kinds, in the fixed order the dynamic sections join in.
KIND_DISCIPLINE = "DISCIPLINE"
KIND_COMPRESSED = "COMPRESSED"
KIND_CHUNK_PROMPT = "CHUNK_PROMPT"
KIND_EVIDENCE = "EVIDENCE"
KIND_LANDED_STATE = "LANDED_STATE"
KIND_FAILURE_BUNDLE = "FAILURE_BUNDLE"

#: The compressed walk's note (stage-1 chunk-9 plan §7.6): one part, not
#: a discipline override — the shared discipline template's blast radius
#: stays out (D8's recorded alternative rejected).
COMPRESSED_NOTE = (
    "Compressed mode (docs/agent_dispatch.org §7): this chunk is marked"
    " docs-only in the dispatch plan, so one stage does all three — write"
    " the chunk plan first and commit it, then the edits, then the full"
    " gates, then report. Do not push and do not open a PR: the"
    " orchestrator ships after your report verifies (ruling Q5; #2461)."
    " State the compression choice in the plan."
)


class PromptNotFound(HarnessError):
    """The (chunk, stage) pair names no prompt in the plan (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, message: str, *, chunk: int, stage: int) -> None:
        super().__init__(message)
        self.chunk = chunk
        self.stage = stage

    def detail(self) -> dict[str, object]:
        return {"chunk": self.chunk, "stage": self.stage}


@dataclass(frozen=True)
class PromptPart:
    """One assembled part: its kind and its verbatim text."""

    kind: str
    text: str


@dataclass(frozen=True)
class Prompt:
    """The assembled prompt: the joined text and the parts it came from."""

    text: str
    parts: tuple[PromptPart, ...]


def _wrapped(kind: str, text: str) -> str:
    return f"<<<{kind}\n{text}\n{kind}>>>"


def build_prompt(
    plan: ParsedDispatchPlan,
    *,
    chunk: int,
    stage: int,
    evidence: str | None = None,
    landed: str | None = None,
    bundle: str | None = None,
    discipline: str | None = None,
    compressed_note: str | None = None,
) -> Prompt:
    """The complete stage prompt: DISCIPLINE, then the compressed note
    when the walk is compressed, CHUNK_PROMPT, then the dynamic sections
    in the fixed order EVIDENCE, LANDED_STATE, FAILURE_BUNDLE — each
    only when its content was given. The CHUNK_PROMPT part's text is the
    parsed body byte-for-byte."""
    found = next(
        (prompt for prompt in plan.prompts if prompt.chunk == chunk and prompt.stage == stage),
        None,
    )
    if found is None:
        raise PromptNotFound(
            f"no Prompt {chunk}.{stage} in the parsed plan", chunk=chunk, stage=stage
        )
    parts = [
        PromptPart(
            kind=KIND_DISCIPLINE, text=discipline if discipline is not None else render_discipline()
        ),
    ]
    if compressed_note is not None:
        parts.append(PromptPart(kind=KIND_COMPRESSED, text=compressed_note))
    parts.append(PromptPart(kind=KIND_CHUNK_PROMPT, text=found.body))
    for kind, content in (
        (KIND_EVIDENCE, evidence),
        (KIND_LANDED_STATE, landed),
        (KIND_FAILURE_BUNDLE, bundle),
    ):
        if content is not None:
            parts.append(PromptPart(kind=kind, text=content))
    text = "\n\n".join(_wrapped(part.kind, part.text) for part in parts)
    return Prompt(text=text, parts=tuple(parts))
