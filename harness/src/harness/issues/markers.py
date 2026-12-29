"""The comment-marker parser: link lines back into typed links (D3.12).

Grammar (line-anchored): a link line is a kind prefix, a colon, then
one or more ``#<n>`` references separated by runs of spaces and/or
commas. The prefix table is derived from
:data:`harness.gh.issues.LINK_LINE_FORMATS` — the parser can never
drift from what chunk 2 writes — plus the recorded ``Relates:``
tolerance (D3.12) so the store reads everything the surface has ever
produced.

Totality: any line that does not start a kind at column 0, or whose
tail does not match the shape (including ``#0``, which is no issue
number), contributes nothing and never raises. Links come back unbound
(``number=0``) unless the caller passes the scanned issue's number.
"""

import re
from dataclasses import dataclass

from harness.gh.issues import LINK_LINE_FORMATS


@dataclass(frozen=True)
class ParsedLink:
    """One link marker: the issue whose comment carries it (``number``,
    bound by the caller — 0 while unbound), the referenced issue
    (``other``, always > 0) and the link kind."""

    number: int
    other: int
    kind: str


def parse_link_markers(text: str, *, number: int = 0) -> tuple[ParsedLink, ...]:
    """Every link line of ``text``, in line order; malformed input
    contributes nothing. Pass ``number`` to bind the links to the
    scanned issue."""
    links: list[ParsedLink] = []
    for line in text.splitlines():
        parsed = _link(line)
        if parsed is None:
            continue
        kind, numbers = parsed
        links.extend(ParsedLink(number=number, other=other, kind=kind) for other in numbers)
    return tuple(links)


def _line_kinds() -> dict[str, str]:
    kinds = {fmt.split(":")[0]: kind for kind, fmt in LINK_LINE_FORMATS.items()}
    # The dispatch prompt's spelling; same kind as chunk 2's `Related:`.
    kinds["Relates"] = "related"
    return kinds


_LINE_KINDS = _line_kinds()
_LINE_RES = {
    prefix: re.compile(rf"^{re.escape(prefix)}:[\s,]+#(\d+)(?:[\s,]+#\d+)*[\s,]*$")
    for prefix in _LINE_KINDS
}
_NUMBER = re.compile(r"#(\d+)")


def _link(line: str) -> tuple[str, tuple[int, ...]] | None:
    """The line's (kind, referenced numbers), or None when the line is
    not a well-formed link line."""
    for prefix, kind in _LINE_KINDS.items():
        if not line.startswith(prefix):
            continue
        if _LINE_RES[prefix].match(line) is None:
            return None  # the prefix started a link line; the tail is malformed
        numbers = tuple(
            other for other in (int(token) for token in _NUMBER.findall(line)) if other > 0
        )
        return kind, numbers
    return None
