"""Structured calls (stage-1 plan D8/B4): extraction, ask_typed, feedback.

The property tests force the string-literal-aware brace counting (a
naive counter fails on ``"}"`` inside a string literal and on balanced
prose braces before the payload); ``ask_typed`` is exercised over the
:class:`fixtures.chat_client.FakeChatClient` only. Generated strings in
the round-trip strategy never carry triple backticks — a fence-terminator
sequence inside a reply is a fence-grammar pathology the dispatch-plan
parser owns, not an extraction behaviour.
"""

import contextlib
import json
from dataclasses import dataclass

import pytest
from fixtures.chat_client import ChatCall, FakeChatClient
from hypothesis import given, settings
from hypothesis import strategies as st

from harness.errors import Usage
from harness.llm.client import Completion, Message, TokenUsage
from harness.llm.structured import (
    CONSTRUCTION_FAILED_KIND,
    MAX_ATTEMPTS,
    ConstructionFailed,
    ExtractionFailed,
    Rejected,
    ask_typed,
    extract_json,
    render_feedback,
    render_violations,
)


@dataclass(frozen=True)
class BadNumber:
    """The test validator's violation: one typed finding."""

    number: int


def _construct(mapping: object) -> dict[str, object]:
    if not isinstance(mapping, dict) or "numbers" not in mapping:
        raise ValueError("payload is not the numbers document")
    return dict(mapping)


def _validator(value: dict[str, object]) -> tuple[BadNumber, ...]:
    numbers = value.get("numbers")
    if numbers == [1, 2, 3]:
        return ()
    return (BadNumber(number=1),)


# --- extraction (D8's order: json fence, any fence, balanced object) ---


def test_extracts_fenced_json_block() -> None:
    text = 'Here you go:\n\n```json\n{"numbers": [1, 2, 3]}\n```\n\nDone.'
    assert extract_json(text) == {"numbers": [1, 2, 3]}


def test_extracts_first_balanced_object_with_trailing_prose() -> None:
    text = 'Sure. {"numbers": [1, 2, 3]} — hope that helps!'
    assert extract_json(text) == {"numbers": [1, 2, 3]}


def test_plain_fence_without_info_string_extracts() -> None:
    text = '```\n{"numbers": [1, 2, 3]}\n```'
    assert extract_json(text) == {"numbers": [1, 2, 3]}


def test_braces_inside_string_literals_do_not_close_the_object() -> None:
    text = '{"text": "a } brace and a \\" escaped quote", "n": 1}'
    assert extract_json(text) == {"text": 'a } brace and a " escaped quote', "n": 1}


def test_prose_braces_before_the_object_are_skipped() -> None:
    text = 'an example {not: valid} then the answer {"numbers": [1]}'
    assert extract_json(text) == {"numbers": [1]}


def test_no_artifact_raises_extraction_failed() -> None:
    with pytest.raises(ExtractionFailed):
        extract_json("no json here at all")


# --- property tests (plan §4) ---


def _json_values() -> st.SearchStrategy[object]:
    """Arbitrary JSON values; text leaves never carry triple backticks
    (a fence-terminator sequence is the fence grammar's pathology, not
    an extraction behaviour — see the module docstring)."""
    leaf = (
        st.none()
        | st.booleans()
        | st.integers(min_value=-(10**12), max_value=10**12)
        | st.floats(allow_nan=False, allow_infinity=False)
        | st.text(max_size=40).filter(lambda s: "```" not in s)
    )
    return st.recursive(
        leaf,
        extend=lambda inner: (
            st.lists(inner, max_size=4)
            | st.dictionaries(
                st.text(max_size=20).filter(lambda s: "```" not in s),
                inner,
                max_size=4,
            )
        ),
        max_leaves=12,
    )


_json_objects = _json_values().filter(lambda value: isinstance(value, dict))


def _embeddings(payload: str) -> dict[str, str]:
    return {
        "bare": payload,
        "json_fence": f"```json\n{payload}\n```",
        "plain_fence": f"```\n{payload}\n```",
        "prose": f"The reply follows.\n\n{payload}\n\nThat was the reply.",
        "prose_with_braces": (
            f"an example {{not: valid}} and an unmatched {{ brace, then {payload} tail }} here"
        ),
    }


@settings(max_examples=200, deadline=None)
@given(_json_objects)
def test_extraction_round_trip_property(value: object) -> None:
    payload = json.dumps(value)
    for name, embedded in _embeddings(payload).items():
        assert extract_json(embedded) == value, name


@settings(max_examples=300, deadline=None)
@given(st.text(max_size=500))
def test_extraction_total_on_garbage_property(text: str) -> None:
    with contextlib.suppress(ExtractionFailed):
        extract_json(text)


# --- ask_typed (D8) ---


def _client_replaying(*texts: str) -> FakeChatClient:
    return FakeChatClient(
        scripted=[
            Completion(text=text, usage=TokenUsage(1, 1, 2), finish_reason="stop") for text in texts
        ]
    )


def test_ask_typed_first_attempt_valid() -> None:
    client = _client_replaying('{"numbers": [1, 2, 3]}')
    result = ask_typed(
        client, "give numbers", model="m", construct=_construct, validator=_validator
    )
    assert result == {"numbers": [1, 2, 3]}
    assert len(client.calls) == 1
    assert client.calls[0].json_mode is True


def test_ask_typed_second_attempt_carries_violations() -> None:
    client = _client_replaying('{"numbers": [9]}', '{"numbers": [1, 2, 3]}')
    result = ask_typed(
        client, "give numbers", model="m", construct=_construct, validator=_validator
    )
    assert result == {"numbers": [1, 2, 3]}
    assert len(client.calls) == 2
    first: ChatCall = client.calls[0]
    second: ChatCall = client.calls[1]
    assert first.messages[0].content == "give numbers"
    # The retry prompt is the original plus the composed feedback block,
    # built from the same pure functions the loop uses (no hand strings).
    assert second.messages == (
        Message(role="user", content=render_feedback("give numbers", (BadNumber(number=1),))),
    )


def test_ask_typed_exhausts_to_rejected_listing_every_attempt() -> None:
    client = _client_replaying("no json", '{"numbers": [9]}', '{"numbers": [8]}')
    result = ask_typed(
        client, "give numbers", model="m", construct=_construct, validator=_validator, attempts=3
    )
    assert isinstance(result, Rejected)
    assert len(result.attempts) == 3
    assert [record.attempt for record in result.attempts] == [1, 2, 3]
    assert result.attempts[0].violations == ()  # the extraction failure
    assert result.attempts[0].construction_failed is False
    assert result.attempts[1].violations == ("BadNumber",)
    assert result.attempts[2].violations == ("BadNumber",)
    assert len(client.calls) == 3


def test_ask_typed_attempt_bound_enforced() -> None:
    client = _client_replaying()
    for bad_attempts in (0, MAX_ATTEMPTS + 1):
        with pytest.raises(Usage):
            ask_typed(
                client,
                "p",
                model="m",
                construct=_construct,
                validator=_validator,
                attempts=bad_attempts,
            )
    assert client.calls == []


def test_construction_failure_is_a_violation_and_retrying() -> None:
    client = _client_replaying('{"wrong": true}', '{"numbers": [1, 2, 3]}')
    result = ask_typed(
        client, "give numbers", model="m", construct=_construct, validator=_validator
    )
    assert result == {"numbers": [1, 2, 3]}
    second = client.calls[1]
    assert second.messages[0].content == render_feedback("give numbers", (ConstructionFailed(),))

    client2 = _client_replaying('{"wrong": 1}', '{"wrong": 2}')
    rejected = ask_typed(
        client2, "give numbers", model="m", construct=_construct, validator=_validator
    )
    assert isinstance(rejected, Rejected)
    assert rejected.attempts[0].violations == (CONSTRUCTION_FAILED_KIND,)
    assert rejected.attempts[0].construction_failed is True
    assert rejected.attempts[1].construction_failed is True


# --- render_violations (D8) ---


def test_render_violations_lines_are_typed() -> None:
    rendered = render_violations((BadNumber(number=1), BadNumber(number=2)))
    lines = rendered.splitlines()
    assert len(lines) == 2
    assert lines[0].startswith("1. BadNumber:")
    assert lines[0].endswith("number=1")
    assert lines[1].startswith("2. BadNumber:")
    assert lines[1].endswith("number=2")


def test_render_violations_empty_is_empty() -> None:
    assert render_violations(()) == ""
