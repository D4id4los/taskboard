"""The direct HTTP backend: a stdlib POST to an OpenAI-compatible server (D3).

The Coding Plan refusal is construction-time (:class:`CodingPlanEndpointRefused`
raised in :class:`HttpBackend.__init__` before any transport object is
created — refusal by construction, D6). Transport errors and HTTP 5xx
back off ``base * 2**(attempt-1)`` through the injected sleeper,
``max_attempts`` total, then raise :class:`Transport` (the
``gh/client.py`` idiom); 4xx is :class:`LlmHttpError`, never retried; an
unparsable success body is :class:`Transport`, never retried. Every
attempt appends one ``llm.call`` event with its usage or an explicit
null and the ``messages``/``response_text`` payload (over 4 KiB the log
store spills it to a file — design §12's prompt and output files).
"""

import json
import urllib.error
import urllib.request
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from typing import TYPE_CHECKING, Protocol

from harness.clock import Clock
from harness.errors import ExitCode, HarnessError
from harness.llm.client import (
    CODING_PLAN_MARKERS,
    CodingPlanEndpointRefused,
    Completion,
    LlmPolicy,
    Message,
    TokenUsage,
    Transport,
    coding_plan_marker_of,
    optional_int,
    usage_document,
)
from harness.logstore import EventKind, EventStore, append, make_event
from harness.sleep import Sleeper

if TYPE_CHECKING:
    from harness.llm.providers import HttpProviderConfig

#: The ``json_schema`` rung's ``name`` field — any string the server
#: accepts; one constant so the request shape is pinned in one place.
SCHEMA_NAME = "response"


class LlmHttpError(HarnessError):
    """A 4xx reply — typed, never retried (exit 5). ``detail()`` carries the status."""

    exit_code = ExitCode.TOOLING

    def __init__(self, status: int) -> None:
        super().__init__(f"HTTP {status}")
        self.status = status

    def detail(self) -> dict[str, object]:
        return {"status": self.status}


@dataclass(frozen=True)
class HttpReply:
    """One HTTP exchange's outcome as the seam returns it."""

    status: int
    body: bytes


class HttpPoster(Protocol):
    """The one HTTP seam of the package; tests script it, never the network."""

    def post(
        self,
        url: str,
        body_bytes: bytes,
        headers: Mapping[str, str],
        timeout_seconds: float,
    ) -> HttpReply: ...


class RealHttpPoster:
    """The production poster around :mod:`urllib.request` (stdlib — the
    dependency law D2/D5). HTTP-level error replies (4xx/5xx) come back
    as :class:`HttpReply` values; transport failures (refused connection,
    timeout) raise ``OSError``."""

    def post(
        self,
        url: str,
        body_bytes: bytes,
        headers: Mapping[str, str],
        timeout_seconds: float,
    ) -> HttpReply:
        request = urllib.request.Request(url, data=body_bytes, headers=dict(headers), method="POST")
        try:
            with urllib.request.urlopen(request, timeout=timeout_seconds) as response:
                return HttpReply(status=response.status, body=response.read())
        except urllib.error.HTTPError as error:
            return HttpReply(status=error.code, body=error.read())


def _refuse_coding_plan(base_url: str) -> None:
    """Raise the typed refusal when the base URL carries a marker (D6)."""
    marker = coding_plan_marker_of(base_url)
    if marker is None:
        return
    error = CodingPlanEndpointRefused(
        f"base_url carries the Coding Plan marker {marker} "
        f"(refused markers: {', '.join(CODING_PLAN_MARKERS)})",
        base_url=base_url,
        marker=marker,
    )
    raise error


def request_body(
    messages: Sequence[Message],
    *,
    model: str,
    json_mode: bool,
    response_schema: Mapping[str, object] | None,
) -> dict[str, object]:
    """The OpenAI chat-completions request body (D3): ``model`` +
    ``messages``, plus ``response_format`` for the rung the caller asked
    for. No tool-call request is ever built — the tool rung is probe-only
    evidence (D3/D16)."""
    body: dict[str, object] = {
        "model": model,
        "messages": [{"role": message.role, "content": message.content} for message in messages],
    }
    if response_schema is not None:
        body["response_format"] = {
            "type": "json_schema",
            "json_schema": {"name": SCHEMA_NAME, "schema": dict(response_schema)},
        }
    elif json_mode:
        body["response_format"] = {"type": "json_object"}
    return body


def _document_of(body: bytes) -> object:
    try:
        return json.loads(body.decode("utf-8"))
    except (ValueError, UnicodeDecodeError) as error:
        raise Transport("success body is not valid JSON") from error


def _token_usage_of(usage: object) -> TokenUsage | None:
    """Only the integer fields the usage object carries; absent or null
    fields read as ``None``; no usage object reads as ``None`` (D3)."""
    if not isinstance(usage, dict):
        return None
    return TokenUsage(
        prompt_tokens=optional_int(usage.get("prompt_tokens")),
        completion_tokens=optional_int(usage.get("completion_tokens")),
        total_tokens=optional_int(usage.get("total_tokens")),
    )


def completion_of(document: object) -> Completion:
    """Map a success document: ``choices[0].message.content`` → text,
    ``choices[0].finish_reason`` → finish reason, ``usage`` →
    :class:`TokenUsage`. A document without that shape raises
    :class:`Transport` (unparsable, never retried)."""
    if not isinstance(document, dict):
        raise Transport("success body is not a JSON object")
    choices = document.get("choices")
    if not isinstance(choices, list) or not choices or not isinstance(choices[0], dict):
        raise Transport("success body carries no choices[0] object")
    choice = choices[0]
    message = choice.get("message")
    if not isinstance(message, dict) or not isinstance(message.get("content"), str):
        raise Transport("choices[0].message.content is not a string")
    finish_reason = choice.get("finish_reason")
    return Completion(
        text=message["content"],
        usage=_token_usage_of(document.get("usage")),
        finish_reason=finish_reason if isinstance(finish_reason, str) else None,
    )


def _payload_of(messages: Sequence[Message], *, response_text: str) -> dict[str, object]:
    """The event payload: the exact prompt messages and the reply text —
    design §12's prompt and output record (spilled past 4 KiB)."""
    return {
        "messages": [{"role": message.role, "content": message.content} for message in messages],
        "response_text": response_text,
    }


class HttpBackend:
    """The :class:`ChatClient` over an OpenAI-compatible endpoint (D3).

    The refusal precedes every other step of construction, so no
    transport object exists for a refused base URL."""

    def __init__(
        self,
        poster: HttpPoster,
        config: "HttpProviderConfig",
        api_key: str = "",
        *,
        clock: Clock,
        sleeper: Sleeper,
        store: EventStore,
        policy: LlmPolicy | None = None,
        run_id: str | None = None,
    ) -> None:
        _refuse_coding_plan(config.base_url)
        self._poster = poster
        self._config = config
        self._api_key = api_key
        self._clock = clock
        self._sleeper = sleeper
        self._store = store
        self._policy = policy if policy is not None else LlmPolicy()
        self._run_id = run_id

    def complete(
        self,
        messages: Sequence[Message],
        *,
        model: str,
        json_mode: bool = False,
        response_schema: Mapping[str, object] | None = None,
    ) -> Completion:
        body = request_body(
            messages, model=model, json_mode=json_mode, response_schema=response_schema
        )
        url = self._config.base_url.rstrip("/") + "/chat/completions"
        headers: dict[str, str] = {"Content-Type": "application/json"}
        if self._api_key:
            headers["Authorization"] = f"Bearer {self._api_key}"
        payload = _payload_of(messages, response_text="")
        for attempt in range(1, self._policy.max_attempts + 1):
            reply: HttpReply | None = None
            try:
                reply = self._poster.post(
                    url,
                    json.dumps(body).encode("utf-8"),
                    headers,
                    self._config.timeout_seconds,
                )
            except OSError:
                # Transport failure: logged, retryable, backed off below.
                self._log_attempt(model, attempt, json_mode, "os_error", None, payload)
            else:
                if 200 <= reply.status < 300:
                    try:
                        completion = completion_of(_document_of(reply.body))
                    except Transport as transport_error:
                        # Unparsable success body: logged, never retried (D3).
                        self._log_attempt(model, attempt, json_mode, "unparsable", None, payload)
                        raise transport_error
                    payload = _payload_of(messages, response_text=completion.text)
                    self._log_attempt(model, attempt, json_mode, "ok", completion, payload)
                    return completion
                if reply.status < 500:
                    # 4xx: the caller's request is wrong — typed, never retried.
                    error = LlmHttpError(reply.status)
                    self._log_attempt(model, attempt, json_mode, "http_4xx", None, payload)
                    raise error
                # 5xx: logged, retryable, backed off below.
                self._log_attempt(model, attempt, json_mode, "http_5xx", None, payload)
            if attempt < self._policy.max_attempts:
                self._sleeper.sleep(self._policy.base_seconds * 2 ** (attempt - 1))
        raise Transport(f"retries exhausted after {self._policy.max_attempts} attempts")

    def _log_attempt(
        self,
        model: str,
        attempt: int,
        json_mode: bool,
        outcome: str,
        completion: Completion | None,
        payload: dict[str, object],
    ) -> None:
        """One ``llm.call`` event per attempt: its usage object when the
        call produced one, an explicit null when it did not — never
        silently dropped (the chunk's own law, design §12)."""
        usage = usage_document(completion.usage) if completion is not None else None
        event = make_event(
            EventKind.LLM_CALL,
            "harness",
            {
                "backend": "http",
                "model": model,
                "attempt": attempt,
                "json_mode": json_mode,
                "outcome": outcome,
                "finish_reason": completion.finish_reason if completion else None,
                "usage": usage,
                **payload,
            },
            clock=self._clock,
            run_id=self._run_id,
        )
        append(self._store, event)
