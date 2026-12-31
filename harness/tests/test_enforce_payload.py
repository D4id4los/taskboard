"""The hook payload parser (stage-1 plan D1).

The carrier law: read only the fields the decision needs (a carrier,
not a schema police); every failure is the typed ``PayloadError`` with
its reason variant — asserted structurally, never by message text.
"""

import json

from fixtures.hook_payloads import pretooluse_bash

from harness.enforce import HookPayload, PayloadError, PayloadReason, parse_payload


def test_payload_reads_both_field_spellings() -> None:
    snake = {"tool_name": "Bash", "tool_input": {"command": "gh issue list"}}
    camel = {"toolName": "Bash", "toolInput": {"command": "gh issue list"}}
    for payload in (snake, camel):
        parsed = parse_payload(json.dumps(payload))
        assert isinstance(parsed, HookPayload)
        assert parsed.tool_name == "Bash"
        assert parsed.command == "gh issue list"


def test_payload_real_shape_parses() -> None:
    parsed = parse_payload(json.dumps(pretooluse_bash("harness issue rank")))
    assert isinstance(parsed, HookPayload)
    assert parsed.tool_name == "Bash"
    assert parsed.command == "harness issue rank"


def test_payload_string_tool_input_is_decoded() -> None:
    # Some tools serialize the input as a JSON string (D1's decoding
    # step); the carrier decodes it once.
    payload = {"tool_name": "Bash", "tool_input": json.dumps({"command": "cargo build"})}
    parsed = parse_payload(json.dumps(payload))
    assert isinstance(parsed, HookPayload)
    assert parsed.command == "cargo build"


def test_payload_invalid_json_is_json_syntax() -> None:
    error = parse_payload("{not json")
    assert isinstance(error, PayloadError)
    assert error.reason is PayloadReason.JSON_SYNTAX


def test_payload_non_object_document_is_json_syntax() -> None:
    error = parse_payload("[1, 2]")
    assert isinstance(error, PayloadError)
    assert error.reason is PayloadReason.JSON_SYNTAX


def test_payload_missing_tool_name_is_typed() -> None:
    error = parse_payload(json.dumps({"tool_input": {"command": "gh issue list"}}))
    assert isinstance(error, PayloadError)
    assert error.reason is PayloadReason.MISSING_TOOL_NAME


def test_payload_non_string_tool_name_is_typed() -> None:
    error = parse_payload(json.dumps({"tool_name": 7, "tool_input": {"command": "x"}}))
    assert isinstance(error, PayloadError)
    assert error.reason is PayloadReason.MISSING_TOOL_NAME


def test_payload_non_object_tool_input_is_typed() -> None:
    error = parse_payload(json.dumps({"tool_name": "Bash", "tool_input": [1]}))
    assert isinstance(error, PayloadError)
    assert error.reason is PayloadReason.TOOL_INPUT_NOT_OBJECT


def test_payload_missing_command_is_typed() -> None:
    error = parse_payload(json.dumps({"tool_name": "Bash", "tool_input": {"file": "x"}}))
    assert isinstance(error, PayloadError)
    assert error.reason is PayloadReason.MISSING_COMMAND


def test_payload_error_maps_to_tooling_exit_code() -> None:
    # D1's exit contract: a payload error is could-not-check (5), and
    # ZCode's fail-open posture lets the call through.
    error = parse_payload("nope")
    assert isinstance(error, PayloadError)
    assert int(error.exit_code) == 5
