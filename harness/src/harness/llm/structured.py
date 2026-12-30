"""Structured calls over a :class:`ChatClient` (design §12, D8).

:func:`extract_json` implements D8's extraction order — a fenced block
whose info string is ``json``, else the first fenced block, else the
first balanced ``{…}`` object. The brace counting honours string
literals and escapes (the plan §4 round-trip property forces this), and
a balanced prefix that is not valid JSON is skipped in favour of the
first object that *parses* (recorded deviation: the plan's own
prose-with-braces embedding cannot be extracted by a
first-span-and-fail reader).

:func:`ask_typed` is the bounded propose loop: extract, construct with
typed errors, validate, and on a failure retry with the violations
rendered back — never more than ``MAX_ATTEMPTS``, never an unbounded
loop. Every attempt of a :class:`Rejected` result is kept on the
record; the caller logs the give-up at the verb layer (the
``gh/client.py`` ``log_refusal`` idiom).
"""

import dataclasses
import json
import re
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass

from harness.errors import Usage
from harness.llm.client import ChatClient, Message, Transport

#: A fenced code block's opener: three or more backticks, optional
#: lowercase info string (D11's fence rule, shared grammar).
_FENCE_OPENER = re.compile(r"^(`{3,})([a-z]*)\s*$")
_FENCE_CLOSER = re.compile(r"^(`{3,})\s*$")

#: The attempt bound: the default and the ceiling (D8) — there is no
#: unbounded loop anywhere in the layer.
DEFAULT_ATTEMPTS = 2
MAX_ATTEMPTS = 4

VIOLATIONS_OPEN = "<<<VIOLATIONS"
VIOLATIONS_CLOSE = "VIOLATIONS>>>"

#: The fixed sentence that closes every retry feedback (D8).
JSON_ONLY_SENTENCE = "Reply with the corrected JSON document only — no prose, no fences."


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
        body = "\n".join(body_lines)
        if preferred is None and opener.group(2) == "json":
            preferred = body
        if first is None:
            first = body
        index = closer_index + 1 if closer_index < len(lines) else closer_index
    return preferred if preferred is not None else first


def _balanced_object_candidates(text: str) -> Sequence[str]:
    """Balanced ``{…}`` spans, left to right, brace counting that honours
    string literals and escapes (a ``}`` inside a string does not close
    the object). A failed candidate is resumed from its *next* brace, so
    an object nested inside a larger non-JSON balanced span is still
    found (the plan §4 prose-with-braces embedding)."""
    candidates: list[str] = []
    index = text.find("{")
    while 0 <= index < len(text):
        end = _object_end(text, index)
        if end is None:
            index = text.find("{", index + 1)
            continue
        candidates.append(text[index : end + 1])
        index = text.find("{", index + 1)
    return candidates


def _object_end(text: str, start: int) -> int | None:
    """The index of the brace that closes the object opened at
    ``start``, or ``None`` when the text runs out first."""
    depth = 0
    in_string = False
    escaped = False
    for index in range(start, len(text)):
        char = text[index]
        if in_string:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == '"':
                in_string = False
            continue
        if char == '"':
            in_string = True
        elif char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return index
    return None


def extract_json(text: str) -> object:
    """Extract one JSON value from a model reply (D8): the ``json``
    fence, else the first fence, else the first balanced ``{…}`` object
    that parses. Any failure — no artifact, or no candidate that is
    valid JSON — raises :class:`ExtractionFailed`."""
    span = _fenced_span(text)
    if span is not None:
        try:
            return json.loads(span)
        except ValueError:
            pass  # a fence that does not carry JSON falls through to the object scan
    for candidate in _balanced_object_candidates(text):
        try:
            return json.loads(candidate)
        except ValueError:
            continue
    raise ExtractionFailed("no fenced JSON block and no balanced object in the reply")


def render_violations(violations: Sequence[object]) -> str:
    """One numbered line per violation — ``"<n>. <Kind>: <field>=<value>"``,
    fields in dataclass order (D8)."""
    lines: list[str] = []
    for index, violation in enumerate(violations, start=1):
        kind = type(violation).__name__
        fields: Mapping[str, object] = {}
        if dataclasses.is_dataclass(violation) and not isinstance(violation, type):
            fields = dataclasses.asdict(violation)
        if fields:
            rendered = ", ".join(f"{name}={value}" for name, value in fields.items())
            lines.append(f"{index}. {kind}: {rendered}")
        else:
            lines.append(f"{index}. {kind}")
    return "\n".join(lines)


@dataclass(frozen=True)
class ConstructionFailed:
    """The synthetic violation a typed-construction failure renders as
    (D8): the JSON was structured but the constructor could not take it."""


#: The kind name an attempt record carries for that failure — the class
#: name, so the record and the rendered feedback never disagree.
CONSTRUCTION_FAILED_KIND: str = ConstructionFailed.__name__


def render_feedback(prompt: str, violations: Sequence[object]) -> str:
    """The retry contract (D8): the original prompt, then the fixed
    ``VIOLATIONS`` marker pair carrying :func:`render_violations`'s
    output, then the fixed JSON-only sentence. Pure — the ask_typed
    tests assert equality against this function."""
    return "\n".join(
        (
            prompt,
            "",
            VIOLATIONS_OPEN,
            render_violations(violations),
            VIOLATIONS_CLOSE,
            "",
            JSON_ONLY_SENTENCE,
        )
    )


@dataclass(frozen=True)
class AttemptRecord:
    """One failed attempt of a :class:`Rejected` result (D8).

    ``violations`` carries the violation *kind names* in validator
    order; an empty tuple with ``construction_failed=False`` marks an
    attempt that produced no extractable artifact at all, and a
    non-empty tuple with ``construction_failed=True`` is the synthetic
    :data:`CONSTRUCTION_FAILED_KIND` (the JSON was structured but the
    constructor could not take it)."""

    attempt: int
    violations: tuple[str, ...]
    construction_failed: bool


@dataclass(frozen=True)
class Rejected:
    """Every attempt, kept (D8) — the caller logs the give-up."""

    attempts: tuple[AttemptRecord, ...]


def ask_typed[T](
    client: ChatClient,
    prompt: str,
    *,
    model: str,
    construct: Callable[[Mapping[str, object]], T],
    validator: Callable[[T], Sequence[object]],
    attempts: int = DEFAULT_ATTEMPTS,
    response_schema: Mapping[str, object] | None = None,
) -> T | Rejected:
    """Extract, construct, validate — retry with the violations fed back,
    bounded by ``attempts`` (D8). ``attempts`` outside ``1..MAX_ATTEMPTS``
    is :class:`Usage` before any client call; the construction's typed
    errors never escape (a construction failure is the synthetic
    :data:`CONSTRUCTION_FAILED_KIND` violation, and the loop retries)."""
    if not 1 <= attempts <= MAX_ATTEMPTS:
        raise Usage
    messages = (Message(role="user", content=prompt),)
    records: list[AttemptRecord] = []
    for attempt in range(1, attempts + 1):
        completion = client.complete(
            messages, model=model, json_mode=True, response_schema=response_schema
        )
        try:
            payload = extract_json(completion.text)
        except ExtractionFailed:
            records.append(AttemptRecord(attempt=attempt, violations=(), construction_failed=False))
            messages = (Message(role="user", content=render_feedback(prompt, ())),)
            continue
        if not isinstance(payload, dict):
            # Structured JSON but not an object: the constructor cannot
            # take it — the construction-failure path, not a silent artifact.
            records.append(
                AttemptRecord(
                    attempt=attempt,
                    violations=(CONSTRUCTION_FAILED_KIND,),
                    construction_failed=True,
                )
            )
            messages = (
                Message(role="user", content=render_feedback(prompt, (ConstructionFailed(),))),
            )
            continue
        try:
            value = construct(payload)
        except Exception:
            records.append(
                AttemptRecord(
                    attempt=attempt,
                    violations=(CONSTRUCTION_FAILED_KIND,),
                    construction_failed=True,
                )
            )
            messages = (
                Message(role="user", content=render_feedback(prompt, (ConstructionFailed(),))),
            )
            continue
        violations = tuple(validator(value))
        if violations:
            records.append(
                AttemptRecord(
                    attempt=attempt,
                    violations=tuple(type(violation).__name__ for violation in violations),
                    construction_failed=False,
                )
            )
            messages = (Message(role="user", content=render_feedback(prompt, violations)),)
            continue
        return value
    return Rejected(attempts=tuple(records))
