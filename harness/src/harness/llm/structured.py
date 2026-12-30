"""Structured calls over a :class:`ChatClient` (design §12, D8).

This module grows in two TDD steps per the stage-1 plan: the probe's
``extractable`` verdict needs :func:`extract_json` first (B1); the
string-aware brace counting that :func:`extract_json` must use is forced
by the property tests, and ``ask_typed``/``render_violations`` follow in
B4.
"""

import json
import re

from harness.llm.client import Transport

#: A fenced code block's opener: three or more backticks, optional
#: lowercase info string (D11's fence rule, shared grammar).
_FENCE_OPENER = re.compile(r"^(`{3,})([a-z]*)\s*$")
_FENCE_CLOSER = re.compile(r"^(`{3,})\s*$")


class ExtractionFailed(Transport):
    """The model produced no structured artifact (exit 5) — a Transport
    subclass per D8, so callers classify it as could-not-check."""


def _fenced_span(text: str) -> str | None:
    """The fenced block whose info string is ``json``, else the first
    fenced block; ``None`` when the reply carries no fenced block.

    A closer ends the block only when its backtick run is at least as
    long as the opener's (D11's run-length rule), so a four-backtick
    fence wraps a body containing three-backtick fences."""
    preferred: str | None = None
    first: str | None = None
    lines = text.splitlines()
    index = 0
    while index < len(lines):
        opener = _FENCE_OPENER.match(lines[index])
        if opener is None:
            index += 1
            continue
        body_lines: list[str] = []
        closer_index = index + 1
        while closer_index < len(lines):
            closer = _FENCE_CLOSER.match(lines[closer_index])
            if closer is not None and len(closer.group(1)) >= len(opener.group(1)):
                break
            body_lines.append(lines[closer_index])
            closer_index += 1
        else:
            # Unclosed fence: the run to EOF is still a candidate span.
            body = "\n".join(body_lines)
            if preferred is None and opener.group(2) == "json":
                preferred = body
            if first is None:
                first = body
            break
        body = "\n".join(body_lines)
        if preferred is None and opener.group(2) == "json":
            preferred = body
        if first is None:
            first = body
        index = closer_index + 1
    return preferred if preferred is not None else first


def _balanced_object_span(text: str) -> str | None:
    """The first balanced ``{…}`` object span, or ``None``.

    B1 ships naive brace counting; the B4 property tests force the
    string-literal-aware version (a ``"}"`` inside a string literal must
    not close the object)."""
    start = text.find("{")
    if start < 0:
        return None
    depth = 0
    for offset, char in enumerate(text[start:], start=start):
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return text[start : offset + 1]
    return None


def extract_json(text: str) -> object:
    """Extract one JSON value from a model reply (D8's extraction order):
    a fenced block with info string ``json``, else the first fenced
    block, else the first balanced ``{…}`` object. Any failure — no
    artifact, or a span that is not valid JSON — raises
    :class:`ExtractionFailed`."""
    span = _fenced_span(text)
    if span is None:
        span = _balanced_object_span(text)
    if span is None:
        raise ExtractionFailed("no fenced JSON block and no balanced object in the reply")
    try:
        return json.loads(span)
    except ValueError as error:
        raise ExtractionFailed("the captured span is not valid JSON") from error
