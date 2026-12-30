"""Tri-mode rendering under the ``schema``/``v`` envelope; the redactor.

Every JSON document is an envelope (``schema`` + ``v``) with the
verb's payload merged under it. Human output is a box table — colour
only when stdout is a TTY and ``NO_COLOR`` is unset, ``--ascii``
replacing the symbols. The redactor's pattern table is the extension
point every log write passes through (:mod:`harness.logstore` imports
it).
"""

import json
import os
import re
from collections.abc import Mapping, Sequence

from harness.errors import HarnessError

ENVELOPE_VERSION = 1

#: The secret redaction table (design §6): ``(pattern, replacement)``
#: pairs, applied in order before anything is written. Length floors on
#: the token classes keep the masks off ordinary prose; new token
#: prefixes extend this table, nothing else.
REDACTIONS: tuple[tuple[re.Pattern[str], str], ...] = (
    (re.compile(r"ghp_[0-9A-Za-z_]{20,}"), "ghp_***"),
    (re.compile(r"github_pat_[0-9A-Za-z_]{20,}"), "github_pat_***"),
    (re.compile(r"sk-[0-9A-Za-z_-]{20,}"), "sk-***"),
    (re.compile(r"Bearer [0-9A-Za-z._~+/=-]+"), "Bearer ***"),
)


def envelope(schema: str) -> dict[str, object]:
    """The envelope every JSON document carries."""
    return {"schema": schema, "v": ENVELOPE_VERSION}


def render_json(schema: str, payload: Mapping[str, object]) -> str:
    """The full JSON document: envelope plus payload, one line."""
    document = dict(envelope(schema))
    document.update(payload)
    return json.dumps(document) + "\n"


def error_document(schema: str, error: HarnessError) -> dict[str, object]:
    """The JSON error document: envelope plus the typed error kind, with
    the variant's structured ``detail()`` payload merged after it
    (D3.17, D15) — an empty detail renders byte-identically to before,
    and ``kind`` stays authoritative over any detail key of that name."""
    document = envelope(schema)
    error_object: dict[str, object] = {"kind": type(error).__name__}
    for key, value in error.detail().items():
        if key != "kind":
            error_object[key] = value
    document["error"] = error_object
    return document


def colour_enabled(isatty: bool, env: Mapping[str, str] | None = None) -> bool:
    """Colour only on a TTY and only with ``NO_COLOR`` unset/empty."""
    resolved = os.environ if env is None else env
    return isatty and not resolved.get("NO_COLOR")


def redact(text: str) -> str:
    """Apply the redaction table, in order, once."""
    for pattern, replacement in REDACTIONS:
        text = pattern.sub(replacement, text)
    return text


# Box-drawing symbols and their --ascii replacements.
_UNICODE_SYMBOLS = {
    "tl": "┌",
    "tr": "┐",
    "bl": "└",
    "br": "┘",
    "hz": "─",
    "vt": "│",
    "lt": "├",
    "rt": "┤",
    "tm": "┬",
    "bm": "┴",
}
_ASCII_SYMBOLS = {
    "tl": "+",
    "tr": "+",
    "bl": "+",
    "br": "+",
    "hz": "-",
    "vt": "|",
    "lt": "+",
    "rt": "+",
    "tm": "+",
    "bm": "+",
}

_BOLD = "\x1b[1m"
_RESET = "\x1b[0m"


def render_table(
    headers: Sequence[str],
    rows: Sequence[Sequence[str]],
    *,
    ascii_mode: bool,
    colour: bool,
) -> str:
    """Render headers and rows as one human table.

    The header line is bolded when ``colour``; symbols come from the
    ascii set when ``ascii_mode``. Cells are used verbatim (alignment
    is by ``len`` — the harness's tables carry ASCII data).
    """
    symbols = _ASCII_SYMBOLS if ascii_mode else _UNICODE_SYMBOLS
    widths = [len(header) for header in headers]
    for row in rows:
        for index, cell in enumerate(row):
            widths[index] = max(widths[index], len(cell))

    def rule(left: str, mid: str, right: str) -> str:
        return left + mid.join(symbols["hz"] * (width + 2) for width in widths) + right

    def line(cells: Sequence[str]) -> str:
        cells_out = (f" {cell:<{widths[index]}} " for index, cell in enumerate(cells))
        return symbols["vt"] + symbols["vt"].join(cells_out) + symbols["vt"]

    lines = [rule(symbols["tl"], symbols["tm"], symbols["tr"])]
    header_line = line(headers)
    lines.append(f"{_BOLD}{header_line}{_RESET}" if colour else header_line)
    lines.append(rule(symbols["lt"], symbols["tm"], symbols["rt"]))
    lines.extend(line(row) for row in rows)
    lines.append(rule(symbols["bl"], symbols["bm"], symbols["br"]))
    return "\n".join(lines) + "\n"
