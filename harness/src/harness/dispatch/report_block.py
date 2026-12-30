"""The stage hand-off block: grammar, typed errors, the parser (D14).

A stage agent's **last** message ends with exactly one fenced ``yaml``
block keyed ``harness_stage_report`` (design §12); this module turns
that message into a frozen :class:`StageReport` or a typed
:class:`ReportBlockError` — never a crash (a missing or malformed block
is chunk 8's ``ReportMissing``/``ReportMalformed`` verification finding
by those names).

The fence grammar is the package's one fence scanner (D14's "the same
fence run-length rule as D11"): an opener is three-or-more backticks
with an optional lowercase info string, and a closer ends the block
only when its run is at least as long as the opener's — so a
four-backtick fence wraps a body containing three-backtick fences.
:func:`fenced_blocks` lives here and :mod:`harness.prompts.dispatch_plan`
imports it (both parsers own the same grammar; one copy).

The parser is a carrier, not a schema police: unknown top-level keys are
kept in :attr:`StageReport.extra` (a future field must not be dropped —
the evidence handoff forwards verbatim). The recorded corpus tolerances
(D14): ``tests_added`` is an integer count **or** a list of test ids;
``passed``/``failed`` are ``null`` on non-test gates; commit entries may
carry trailing `` # comment`` annotations, which YAML itself drops.
"""

import enum
import re
from collections.abc import Mapping
from dataclasses import dataclass, field
from typing import TypeGuard

import yaml

#: The fence-opener grammar shared with the dispatch-plan parser (D11).
FENCE_OPENER_PATTERN = r"^(`{3,})([a-z]*)\s*$"
FENCE_CLOSER_PATTERN = r"^(`{3,})\s*$"

#: The ``status`` values the block may carry (D14).
STATUS_VALUES: frozenset[str] = frozenset({"done", "blocked", "deferred"})

#: The fields StageReport owns; every other key lands in ``extra``.
_KNOWN_FIELDS: frozenset[str] = frozenset(
    {
        "v",
        "chunk",
        "stage",
        "status",
        "commits",
        "gates",
        "tests_added",
        "goldens_touched",
        "deviations",
        "out_of_scope",
        "blocker",
    }
)


class ReportBlockVariant(enum.Enum):
    """The two coarse error kinds; the design's finding names are the
    :class:`ReportMissing` / :class:`ReportMalformed` subclasses."""

    MISSING = "missing"
    MALFORMED = "malformed"


@dataclass(frozen=True)
class ReportBlockError:
    """The typed parse failure: the variant plus its detail (a reason,
    the offending field or line — D14)."""

    variant: ReportBlockVariant
    detail: Mapping[str, object] = field(default_factory=dict)


@dataclass(frozen=True)
class ReportMissing(ReportBlockError):
    """No block, a non-yaml last block, or a yaml block that is not a
    stage report — the chunk-8 verification finding by that name."""

    variant: ReportBlockVariant = field(default=ReportBlockVariant.MISSING, init=False)


@dataclass(frozen=True)
class ReportMalformed(ReportBlockError):
    """A block that is a stage report but violates the field grammar."""

    variant: ReportBlockVariant = field(default=ReportBlockVariant.MALFORMED, init=False)


@dataclass(frozen=True)
class GateReport:
    """One gate's evidence row (D14): ``passed``/``failed`` are null on
    non-test gates."""

    cmd: str
    exit: int
    passed: int | None
    failed: int | None


@dataclass(frozen=True)
class OutOfScopeItem:
    """One out-of-scope finding the harness files through the GitHub
    layer (the standing authorization of AGENTS.md §7, kept intact)."""

    title: str
    body: str


@dataclass(frozen=True)
class StageReport:
    """The parsed hand-off block: exactly the design §12 field names,
    plus the unknown keys the parser keeps (``extra``)."""

    v: int
    chunk: int
    stage: int
    status: str
    commits: tuple[str, ...]
    gates: tuple[GateReport, ...]
    tests_added: int | tuple[str, ...]
    goldens_touched: tuple[str, ...]
    deviations: tuple[str, ...]
    out_of_scope: tuple[OutOfScopeItem, ...]
    blocker: str | None
    extra: Mapping[str, object] = field(default_factory=dict)


def fenced_blocks(text: str) -> list[tuple[str, str]]:
    """Every fenced block as ``(info_string, body)`` in document order.

    The shared fence grammar (D11/D14): the opener's info string is the
    lowercase run after the backticks; a closer ends the block only when
    its backtick run is at least as long as the opener's; a fence that
    runs to EOF still yields its body (a truncated reply is data, and
    the report parser types whatever it finds)."""
    opener = re.compile(FENCE_OPENER_PATTERN)
    closer = re.compile(FENCE_CLOSER_PATTERN)
    lines = text.splitlines()
    blocks: list[tuple[str, str]] = []
    index = 0
    while index < len(lines):
        match = opener.match(lines[index])
        if match is None:
            index += 1
            continue
        body_lines: list[str] = []
        scan = index + 1
        while scan < len(lines):
            closing = closer.match(lines[scan])
            if closing is not None and len(closing.group(1)) >= len(match.group(1)):
                break
            body_lines.append(lines[scan])
            scan += 1
        blocks.append((match.group(2), "\n".join(body_lines) + ("\n" if body_lines else "")))
        index = scan + 1
    return blocks


def _is_int(value: object) -> TypeGuard[int]:
    """A YAML int that is not a bool (``true`` parses as bool, never a count)."""
    return isinstance(value, int) and not isinstance(value, bool)


def _malformed(reason: str, **detail: object) -> ReportMalformed:
    return ReportMalformed(detail={"reason": reason, **detail})


def _str_list(value: object) -> tuple[str, ...] | None:
    if not isinstance(value, list) or not all(isinstance(item, str) for item in value):
        return None
    return tuple(value)


def _commits_of(value: object) -> tuple[str, ...] | None:
    """The commit list: strings, plus the recorded corpus tolerance — a
    plain all-digit short sha reads as a YAML int, and the carrier
    renders it back to its decimal string (a commit list carries shas,
    never numbers)."""
    if not isinstance(value, list):
        return None
    commits: list[str] = []
    for item in value:
        if isinstance(item, str):
            commits.append(item)
        elif _is_int(item):
            commits.append(str(item))
        else:
            return None
    return tuple(commits)


def _gates_of(value: object) -> tuple[GateReport, ...] | None:
    if not isinstance(value, list):
        return None
    gates: list[GateReport] = []
    for row in value:
        if not isinstance(row, dict):
            return None
        cmd = row.get("cmd")
        exit_code = row.get("exit")
        if not isinstance(cmd, str) or not cmd or not _is_int(exit_code):
            return None
        passed = row.get("passed")
        failed = row.get("failed")
        for count in (passed, failed):
            if count is not None and not _is_int(count):
                return None
        gates.append(
            GateReport(
                cmd=cmd,
                exit=exit_code,
                passed=passed,
                failed=failed,
            )
        )
    return tuple(gates)


def _out_of_scope_of(value: object) -> tuple[OutOfScopeItem, ...] | None:
    if not isinstance(value, list):
        return None
    items: list[OutOfScopeItem] = []
    for row in value:
        if not isinstance(row, dict):
            return None
        title = row.get("title")
        body = row.get("body")
        if not isinstance(title, str) or not isinstance(body, str):
            return None
        items.append(OutOfScopeItem(title=title, body=body))
    return tuple(items)


def _tests_added_of(value: object) -> int | tuple[str, ...] | None:
    if _is_int(value):
        return value
    as_list = _str_list(value)
    if as_list is not None:
        return as_list
    return None


def _stage_report_of(report: Mapping[str, object]) -> StageReport | ReportBlockError:
    for field_name in ("v", "chunk", "stage", "status", "commits", "gates", "tests_added"):
        if field_name not in report:
            return _malformed("missing_field", field=field_name)
    if report["v"] != 1:
        return _malformed("bad_version", field="v")
    chunk_value = report["chunk"]
    stage_value = report["stage"]
    if not _is_int(chunk_value) or chunk_value < 1:
        return _malformed("bad_type", field="chunk")
    if not _is_int(stage_value) or stage_value < 1:
        return _malformed("bad_type", field="stage")
    status = report["status"]
    if not isinstance(status, str) or status not in STATUS_VALUES:
        return _malformed("bad_status", field="status")
    commits = _commits_of(report["commits"])
    if commits is None:
        return _malformed("bad_type", field="commits")
    gates = _gates_of(report["gates"])
    if gates is None:
        return _malformed("bad_type", field="gates")
    tests_added = _tests_added_of(report["tests_added"])
    if tests_added is None:
        return _malformed("bad_type", field="tests_added")
    goldens = _str_list(report.get("goldens_touched", []))
    if goldens is None:
        return _malformed("bad_type", field="goldens_touched")
    deviations = _str_list(report.get("deviations", []))
    if deviations is None:
        return _malformed("bad_type", field="deviations")
    out_of_scope = _out_of_scope_of(report.get("out_of_scope", []))
    if out_of_scope is None:
        return _malformed("bad_type", field="out_of_scope")
    blocker = report.get("blocker")
    if blocker is not None and not isinstance(blocker, str):
        return _malformed("bad_type", field="blocker")
    if blocker == "":
        # The corpus's empty-string spelling reads as no blocker (the
        # field's meaning is one string or null; '' is YAML's "nothing"
        # in that stage's hand).
        blocker = None
    extra = {key: value for key, value in report.items() if key not in _KNOWN_FIELDS}
    return StageReport(
        v=1,
        chunk=chunk_value,
        stage=stage_value,
        status=status,
        commits=commits,
        gates=gates,
        tests_added=tests_added,
        goldens_touched=goldens,
        deviations=deviations,
        out_of_scope=out_of_scope,
        blocker=blocker,
        extra=extra,
    )


#: The one normalization rule (stage-1 plan risk 4: the real corpus
#: carries plain-scalar values that are not valid YAML — a ``cmd:``
#: value with ``": "`` inside, a list item that opens with a quoted
#: fragment, or a wrapped plain scalar whose ``": "`` would otherwise
#: mangle the shape into a mapping). Run BEFORE the parse: candidate
#: scalar values that would not read back as themselves get single-quote
#: escaped, with their folded continuation lines absorbed (a plain
#: scalar folds to one value; the join preserves what YAML would have
#: read). Structural values (flow tokens) and complete quoted scalars
#: are never touched; a block the rule cannot fix stays a typed
#: ``yaml_syntax`` error.
_MAPPING_LINE = re.compile(r"^(\s*(?:- )?)([A-Za-z_][A-Za-z0-9_.-]*?)(: )(.*)$")
_LIST_ITEM_LINE = re.compile(r"^(\s*)(- )(.*)$")


def _strip_comment(value: str) -> str:
    """The value up to an unquoted `` # `` comment start — YAML drops
    the tail, so the repair decision (and the repaired scalar) must see
    only what YAML would read as the scalar."""
    in_quote: str | None = None
    escaped = False
    for position, char in enumerate(value):
        if escaped:
            escaped = False
            continue
        if in_quote == "'":
            if char == "'":
                in_quote = None
            continue
        if in_quote == '"':
            if char == "\\":
                escaped = True
            elif char == '"':
                in_quote = None
            continue
        if char in "\"'":
            in_quote = char
        elif char == "#" and position > 0 and value[position - 1] in " \t":
            return value[:position].rstrip()
    return value


def _needs_repair(value: str) -> bool:
    scalar = _strip_comment(value)
    if scalar == "" or scalar.startswith(("[", "{")):
        return False
    if ": " in scalar:
        # A complete double-quoted scalar carrying ": " is valid YAML.
        return not (scalar.startswith('"') and scalar.endswith('"'))
    # A quoted fragment followed by plain text is not a valid scalar.
    return scalar.startswith('"') and not scalar.endswith('"')


def _quote_scalar(value: str) -> str:
    return "'" + value.replace("'", "''") + "'"


def _absorb_continuations(
    lines: list[str], index: int, base_indent: int, first: str
) -> tuple[str, int]:
    """The folded plain scalar beginning with ``first`` at ``lines[index]``:
    the value plus its continuation lines (deeper-indented, not new list
    items), joined the way YAML folds plain scalars — one space."""
    parts = [first.strip()]
    cursor = index + 1
    while cursor < len(lines):
        following = lines[cursor]
        if following.strip() == "":
            break
        line_indent = len(following) - len(following.lstrip())
        if line_indent <= base_indent or _LIST_ITEM_LINE.match(following) is not None:
            break
        parts.append(following.strip())
        cursor += 1
    return " ".join(parts), cursor


def _repair_plain_scalars(body: str) -> str:
    lines = body.split("\n")
    out: list[str] = []
    index = 0
    while index < len(lines):
        line = lines[index]
        mapping = _MAPPING_LINE.match(line)
        if mapping is not None:
            # The mapping interpretation wins over the list-item one: a
            # `- key: value` row is a mapping inside a sequence entry,
            # never a bare scalar.
            indent, key, separator, value = mapping.groups()
            scalar = _strip_comment(value)
            if _needs_repair(scalar):
                folded, next_index = _absorb_continuations(
                    lines, index, len(indent.expandtabs()), scalar
                )
                out.append(f"{indent}{key}{separator}{_quote_scalar(folded)}")
                index = next_index
                continue
            out.append(line)
            index += 1
            continue
        item = _LIST_ITEM_LINE.match(line)
        if item is not None:
            scalar = _strip_comment(item.group(3))
            if _needs_repair(scalar):
                indent, dash, _value = item.groups()
                folded, next_index = _absorb_continuations(
                    lines, index, len(indent.expandtabs()), scalar
                )
                out.append(f"{indent}{dash}{_quote_scalar(folded)}")
                index = next_index
                continue
        out.append(line)
        index += 1
    return "\n".join(out)


def parse_stage_report(text: str) -> StageReport | ReportBlockError:
    """Parse a stage agent's last message (D14): the candidate is the
    **last** fenced block and must carry the ``yaml`` info string; a
    yaml block that is not a stage report is prose, not a malformed
    report. Total — never raises."""
    blocks = fenced_blocks(text)
    if not blocks:
        return ReportMissing(detail={"reason": "no_fenced_block"})
    info, body = blocks[-1]
    if info != "yaml":
        return ReportMissing(detail={"reason": "not_yaml"})
    document = _load_document(body)
    if isinstance(document, ReportBlockError):
        return document
    if not isinstance(document, dict):
        return ReportMalformed(detail={"reason": "not_mapping"})
    report = document.get("harness_stage_report")
    if not isinstance(report, dict):
        return ReportMissing(detail={"reason": "not_a_report"})
    return _stage_report_of(report)


def _load_document(body: str) -> object | ReportBlockError:
    try:
        document: object = yaml.safe_load(_repair_plain_scalars(body))
        return document
    except yaml.YAMLError:
        return ReportMalformed(detail={"reason": "yaml_syntax"})
