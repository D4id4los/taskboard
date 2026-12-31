"""Real-shaped hook payloads (stage-1 plan §2.1, D1).

The field set is the ZCode PreToolUse payload's, read from the source —
NOT a guess (the citations are the stage-1 plan's §2.1): the typed input
spreads ``BaseHookInput`` + ``PreToolUseHookInput`` fields
(``configured-runner-input.ts:18-37``) and adds the snake_case compat
aliases beside the camelCase originals; both spellings ride the real
payload, so the fixture carries both.
"""

import json
from typing import Any


def pretooluse_bash(command: str) -> dict[str, Any]:
    """A full ``Bash`` PreToolUse payload; the command rides
    ``tool_input.command`` (the Bash tool's schema,
    ``contracts/src/tools/bash.ts:36``)."""
    return {
        "agentName": "harness-implementer",
        "agent_type": "harness-implementer",
        "cwd": "/home/operator/src/taskboard",
        "hookEventName": "PreToolUse",
        "hook_event_name": "PreToolUse",
        "mode": "default",
        "permission_mode": "default",
        "sessionId": "ses_fixture",
        "session_id": "ses_fixture",
        "timestamp": "2026-12-31T12:00:00Z",
        "traceId": "trc_fixture",
        "turnId": "turn_fixture",
        "riskLevel": "medium",
        "sideEffectScope": "workspace",
        "toolCallId": "call_fixture",
        "toolName": "Bash",
        "tool_name": "Bash",
        "toolInput": {"command": command},
        "tool_input": {"command": command},
        "toolUseId": "call_fixture",
        "tool_use_id": "call_fixture",
        "transcriptPath": "/var/tmp/transcript.jsonl",
        "transcript_path": "/var/tmp/transcript.jsonl",
    }


def pretooluse_other(tool: str = "Read") -> dict[str, Any]:
    """A full non-Bash PreToolUse payload (a Read tool call)."""
    payload = pretooluse_bash("irrelevant")
    payload["toolName"] = tool
    payload["tool_name"] = tool
    payload["toolInput"] = {"file_path": "/some/file"}
    payload["tool_input"] = {"file_path": "/some/file"}
    return payload


def payload_bytes(payload: dict[str, Any]) -> bytes:
    """The wire form: one JSON object followed by ``\\n``
    (``configured-runner-input.ts:63``)."""
    return (json.dumps(payload) + "\n").encode()
