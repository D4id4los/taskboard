"""The comment-marker parser: total on malformed input (stage-1 plan B3).

The kind table is built from ``gh.issues.LINK_LINE_FORMATS``, so the
parser can never drift from what chunk 2 writes; ``Relates:`` is the
recorded tolerance (D3.12). Assertions are typed links — never text.
"""

from hypothesis import given
from hypothesis import strategies as st

from harness.gh.issues import LINK_KINDS, LINK_LINE_FORMATS
from harness.issues.markers import ParsedLink, parse_link_markers


def test_parses_chunk2_link_spellings() -> None:
    # One per LINK_LINE_FORMATS spelling: the prefix's kind mapping is
    # derived from the table, so this pin is drift-proof by construction.
    for kind, fmt in LINK_LINE_FORMATS.items():
        line = fmt.format(number=7)
        assert parse_link_markers(line, number=3) == (ParsedLink(number=3, other=7, kind=kind),)


def test_parses_comma_separated_lists() -> None:
    assert parse_link_markers("Blocked by: #12, #34", number=1) == (
        ParsedLink(number=1, other=12, kind="blocked-by"),
        ParsedLink(number=1, other=34, kind="blocked-by"),
    )
    assert parse_link_markers("Blocked by: #12 #34", number=1) == (
        ParsedLink(number=1, other=12, kind="blocked-by"),
        ParsedLink(number=1, other=34, kind="blocked-by"),
    )


def test_relates_alias_maps_to_related() -> None:
    assert parse_link_markers("Relates: #7", number=2) == (
        ParsedLink(number=2, other=7, kind="related"),
    )


def test_link_lines_anchor_at_line_start() -> None:
    assert parse_link_markers("see Blocked by: #5 later", number=1) == ()


def test_malformed_corpus_yields_no_links() -> None:
    corpus = ["Blocked by", "Blocked by: #x", "Relates #7", "#12", "Blocked by: #", ""]
    for line in corpus:
        assert parse_link_markers(line, number=1) == ()


def test_several_link_lines_accumulate() -> None:
    text = "Blocked by: #12\nRelates: #7\n\nsome prose\nBlocks: #34"
    assert parse_link_markers(text, number=9) == (
        ParsedLink(number=9, other=12, kind="blocked-by"),
        ParsedLink(number=9, other=7, kind="related"),
        ParsedLink(number=9, other=34, kind="blocks"),
    )


@given(st.text(max_size=500))
def test_parser_is_total_on_arbitrary_text(text: str) -> None:
    links = parse_link_markers(text, number=5)
    for link in links:
        assert link.kind in LINK_KINDS
        assert link.other > 0
        assert link.number == 5
