"""The ``ChatClient`` protocol, its types, and the llm layer's errors (D2).

Design §12 under P10 shapes this layer: the harness never holds or sends
the z.ai Coding Plan key, so a Coding Plan endpoint is refused *by
construction* — before any transport object exists
(:func:`coding_plan_marker_of`, :class:`CodingPlanEndpointRefused`).
``Transport`` is name-compatible with ``gh.client.Transport`` but owned
here: importing ``gh/`` from ``llm/`` would break the module law
(stage-1 plan D1).
"""

from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from typing import Protocol

from harness.errors import ExitCode, HarnessError

#: The two endpoint substrings the HTTP backend refuses by construction
#: (design §12). The z.ai Responses endpoint ``/api/v1`` is deliberately
#: NOT refused: a plain ``/v1`` suffix is also the local LMStudio
#: spelling, and the design names exactly two refused forms (D6).
CODING_PLAN_MARKERS: tuple[str, ...] = ("/api/coding/", "/api/anthropic")


class CodingPlanEndpointRefused(HarnessError):
    """A base URL pointing at a z.ai Coding Plan endpoint (exit 3).

    z.ai's terms limit the Coding Plan to officially supported tools
    (design fact 22, ruling Q3); the harness never sends that plan's
    key, so the refusal precedes any transport and makes no network
    call. ``detail()`` carries ``base_url`` and ``marker``."""

    exit_code = ExitCode.REFUSED

    def __init__(self, message: str, *, base_url: str, marker: str) -> None:
        super().__init__(message)
        self.base_url = base_url
        self.marker = marker

    def detail(self) -> dict[str, object]:
        return {"base_url": self.base_url, "marker": self.marker}


class Transport(HarnessError):
    """The model produced no structured artifact — could not check (exit 5)."""

    exit_code = ExitCode.TOOLING

    def __init__(self, cause: str) -> None:
        super().__init__(cause)
        self.cause = cause


class ProviderUnavailable(Transport):
    """The provider is not startable or reachable — and no network call
    was made for it (exit 5). Raised, never retried (D4); as a probe row
    it is data, not an error (D15)."""


@dataclass(frozen=True)
class Message:
    """One chat message; ``role`` is ``system`` | ``user`` | ``assistant``."""

    role: str
    content: str


@dataclass(frozen=True)
class TokenUsage:
    """Token accounting; ``None`` = the backend did not return the field."""

    prompt_tokens: int | None
    completion_tokens: int | None
    total_tokens: int | None


@dataclass(frozen=True)
class Completion:
    """One model completion: its text, its usage (or ``None``), the finish reason."""

    text: str
    usage: TokenUsage | None
    finish_reason: str | None


class ChatClient(Protocol):
    """The one model-call seam of the package (design §12).

    ``json_mode=True`` maps to the ``json_object`` rung; a
    ``response_schema`` maps to the ``json_schema`` rung and implies
    ``json_mode`` (recorded D2 extension so the probe's highest rung is
    reachable)."""

    def complete(
        self,
        messages: Sequence[Message],
        *,
        model: str,
        json_mode: bool = False,
        response_schema: Mapping[str, object] | None = None,
    ) -> Completion: ...


@dataclass(frozen=True)
class LlmPolicy:
    """The llm clients' tunables as injected configuration — the
    ``gh.client.GhPolicy`` shape, llm-tuned (D2)."""

    max_attempts: int = 5
    base_seconds: float = 2.0
    timeout_seconds: float = 120.0


def coding_plan_marker_of(base_url: str) -> str | None:
    """The refused Coding Plan marker the base URL carries, or ``None``.

    The check is a plain substring test over ``base_url`` for the two
    design-named markers (D6) — applied in the ``HttpBackend``
    constructor and in the providers factory, so a misconfigured file
    fails at load, not at first call."""
    for marker in CODING_PLAN_MARKERS:
        if marker in base_url:
            return marker
    return None


def optional_int(value: object) -> int | None:
    """The lenient wire mapping both backends share (D3/D4): an int reads
    as itself, anything else (absent, null, a bool) reads as ``None``."""
    return value if isinstance(value, int) and not isinstance(value, bool) else None


def usage_document(usage: TokenUsage | None) -> dict[str, int | None]:
    """The ``usage`` event field both backends log: every field carried,
    or an explicit null — never silently dropped (design §12's law)."""
    return {
        "prompt_tokens": usage.prompt_tokens if usage is not None else None,
        "completion_tokens": usage.completion_tokens if usage is not None else None,
        "total_tokens": usage.total_tokens if usage is not None else None,
    }
