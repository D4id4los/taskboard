"""The HTTP backend (stage-1 plan D3/B2) over the scripted poster.

The Coding-Plan refusal is construction-time and precedes any transport
call; retries back off through the recording sleeper; every attempt logs
one ``llm.call`` event whose usage is an object or an explicit null; a
configured key rides the Authorization header and never the log bytes.
"""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.http_poster import ScriptedPoster

from harness.clock import FrozenClock
from harness.llm.client import (
    CodingPlanEndpointRefused,
    Completion,
    LlmPolicy,
    Message,
    Transport,
)
from harness.llm.http_backend import SCHEMA_NAME, HttpBackend, HttpReply, LlmHttpError
from harness.llm.providers import HttpProviderConfig
from harness.logstore import EventKind, EventStore, show_events

_CLOCK = FrozenClock(datetime(2026, 12, 30, 8, 0, 0, tzinfo=UTC))
_BASE_URL = "http://127.0.0.1:1234/v1"
_MODEL = "qwen/qwen3-coder-30b"
_MESSAGES = (Message(role="user", content="say hi in json"),)


def _config(base_url: str = _BASE_URL) -> HttpProviderConfig:
    return HttpProviderConfig(base_url=base_url, model=_MODEL)


def _backend(
    poster: ScriptedPoster,
    sleeper_recorder: RecordingSleeper,
    store: EventStore,
    *,
    api_key: str = "",
    policy: LlmPolicy | None = None,
) -> HttpBackend:
    return HttpBackend(
        poster,
        _config(),
        api_key=api_key,
        clock=_CLOCK,
        sleeper=sleeper_recorder,
        store=store,
        policy=policy,
    )


def _reply_body(
    text: str = '{"ok": true}',
    usage: dict[str, int] | None = None,
    finish_reason: str = "stop",
) -> bytes:
    document: dict[str, object] = {
        "choices": [{"message": {"content": text}, "finish_reason": finish_reason}],
    }
    if usage is not None:
        document["usage"] = usage
    return json.dumps(document).encode()


# --- the Coding Plan refusal (D6) ---


@pytest.mark.parametrize("marker", ["/api/coding/", "/api/anthropic"])
def test_refuses_coding_plan_base_url(
    marker: str, sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster()
    with pytest.raises(CodingPlanEndpointRefused):
        HttpBackend(
            poster,
            HttpProviderConfig(base_url=f"https://api.z.ai{marker}paas/v4"),
            clock=_CLOCK,
            sleeper=sleeper_recorder,
            store=EventStore(home=tmp_path / "home"),
        )


def test_refusal_precedes_any_transport_call(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster()
    with pytest.raises(CodingPlanEndpointRefused):
        HttpBackend(
            poster,
            HttpProviderConfig(base_url=f"{_BASE_URL}/api/coding/paas/v4"),
            clock=_CLOCK,
            sleeper=sleeper_recorder,
            store=EventStore(home=tmp_path / "home"),
        )
    assert poster.calls == []


# --- the request shape (D3) ---


def test_sends_openai_chat_completions_body(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster(scripted=[HttpReply(200, _reply_body())])
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    backend.complete(_MESSAGES, model=_MODEL, json_mode=True)
    assert len(poster.calls) == 1
    call = poster.calls[0]
    assert call.url == f"{_BASE_URL}/chat/completions"
    assert call.timeout_seconds == 120.0
    body = json.loads(call.body_bytes)
    assert body["model"] == _MODEL
    assert body["messages"] == [{"role": "user", "content": "say hi in json"}]
    assert body["response_format"] == {"type": "json_object"}
    assert call.headers["Content-Type"] == "application/json"


def test_response_schema_maps_to_json_schema_rung(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster(scripted=[HttpReply(200, _reply_body())])
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    schema = {"type": "object", "properties": {"ok": {"type": "boolean"}}}
    backend.complete(_MESSAGES, model=_MODEL, response_schema=schema)
    body = json.loads(poster.calls[0].body_bytes)
    assert body["response_format"] == {
        "type": "json_schema",
        "json_schema": {"name": SCHEMA_NAME, "schema": schema},
    }


def test_plain_call_sends_no_response_format(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster(scripted=[HttpReply(200, _reply_body())])
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    backend.complete(_MESSAGES, model=_MODEL)
    assert "response_format" not in json.loads(poster.calls[0].body_bytes)


# --- the response mapping (D3) ---


def test_parses_text_usage_finish_reason(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster(
        scripted=[
            HttpReply(
                200,
                _reply_body(
                    usage={"prompt_tokens": 3, "completion_tokens": 2, "total_tokens": 5},
                    finish_reason="length",
                ),
            )
        ]
    )
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    completion = backend.complete(_MESSAGES, model=_MODEL)
    assert isinstance(completion, Completion)
    assert completion.text == '{"ok": true}'
    assert completion.finish_reason == "length"
    assert completion.usage is not None
    assert (completion.usage.prompt_tokens, completion.usage.total_tokens) == (3, 5)


def test_usage_absent_reads_as_none(sleeper_recorder: RecordingSleeper, tmp_path: Path) -> None:
    poster = ScriptedPoster(scripted=[HttpReply(200, _reply_body())])
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    completion = backend.complete(_MESSAGES, model=_MODEL)
    assert completion.usage is None


def test_partial_usage_fields_read_as_none(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster(scripted=[HttpReply(200, _reply_body(usage={"total_tokens": 7}))])
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    completion = backend.complete(_MESSAGES, model=_MODEL)
    assert completion.usage is not None
    assert completion.usage.total_tokens == 7
    assert completion.usage.prompt_tokens is None


# --- the bounded retry (D3) ---


def test_transport_error_retries_with_backoff(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster(
        scripted=[
            OSError("refused"),
            OSError("refused"),
            OSError("refused"),
            OSError("refused"),
            HttpReply(200, _reply_body()),
        ]
    )
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    completion = backend.complete(_MESSAGES, model=_MODEL)
    assert completion.text == '{"ok": true}'
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]
    assert len(poster.calls) == 5


def test_http_500_retries_and_exhausts_to_transport(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster(scripted=[HttpReply(500, b"boom") for _ in range(5)])
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    with pytest.raises(Transport):
        backend.complete(_MESSAGES, model=_MODEL)
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]
    assert len(poster.calls) == 5


def test_http_4xx_is_typed_and_never_retried(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster(scripted=[HttpReply(404, b"nope")])
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    with pytest.raises(LlmHttpError) as excinfo:
        backend.complete(_MESSAGES, model=_MODEL)
    assert excinfo.value.status == 404
    assert sleeper_recorder.requested == []
    assert len(poster.calls) == 1


def test_unparsable_success_body_is_transport_never_retried(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster(scripted=[HttpReply(200, b"not json")])
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    with pytest.raises(Transport):
        backend.complete(_MESSAGES, model=_MODEL)
    assert sleeper_recorder.requested == []
    assert len(poster.calls) == 1


# --- the event log (the chunk's own law) ---


def test_every_attempt_logs_llm_call_with_usage(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    home = tmp_path / "home"
    poster = ScriptedPoster(
        scripted=[
            HttpReply(500, b"boom"),
            HttpReply(
                200,
                _reply_body(usage={"prompt_tokens": 3, "completion_tokens": 2, "total_tokens": 5}),
            ),
        ]
    )
    backend = _backend(poster, sleeper_recorder, EventStore(home=home))
    backend.complete(_MESSAGES, model=_MODEL)
    events = [event for event in show_events(home) if event.kind is EventKind.LLM_CALL]
    assert len(events) == 2
    assert [event.data["attempt"] for event in events] == [1, 2]
    assert [event.data["outcome"] for event in events] == ["http_5xx", "ok"]
    assert events[0].data["usage"] is None  # the explicit null
    usage_object = events[1].data["usage"]
    assert isinstance(usage_object, dict)
    assert usage_object["total_tokens"] == 5
    assert events[1].data["finish_reason"] == "stop"


def test_prompt_and_output_spill_to_payload_files(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    home = tmp_path / "home"
    long_content = "x" * 5000
    poster = ScriptedPoster(scripted=[HttpReply(200, _reply_body(text=long_content))])
    backend = _backend(poster, sleeper_recorder, EventStore(home=home))
    backend.complete(_MESSAGES, model=_MODEL)
    events = [event for event in show_events(home) if event.kind is EventKind.LLM_CALL]
    assert len(events) == 1
    assert events[0].payload_path is not None
    assert events[0].payload_bytes is not None and events[0].payload_bytes > 4096
    spilled = Path(events[0].payload_path or "").read_text(encoding="utf-8")
    assert long_content in spilled
    assert events[0].payload_sha256 is not None


# --- the key rule (D3/D7) ---


def test_key_from_config_is_sent_as_bearer_and_never_logged(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    key = "sk-" + "a" * 30
    home = tmp_path / "home"
    poster = ScriptedPoster(scripted=[HttpReply(200, _reply_body())])
    backend = _backend(poster, sleeper_recorder, EventStore(home=home), api_key=key)
    backend.complete(_MESSAGES, model=_MODEL)
    assert poster.calls[0].headers["Authorization"] == f"Bearer {key}"
    log_text = "\n".join(
        path.read_text(encoding="utf-8") for path in sorted((home / "logs").glob("events-*.jsonl"))
    )
    assert key not in log_text


def test_no_key_sends_no_authorization_header(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    poster = ScriptedPoster(scripted=[HttpReply(200, _reply_body())])
    backend = _backend(poster, sleeper_recorder, EventStore(home=tmp_path / "home"))
    backend.complete(_MESSAGES, model=_MODEL)
    assert "Authorization" not in poster.calls[0].headers
