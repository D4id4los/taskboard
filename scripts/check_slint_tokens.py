#!/usr/bin/env python3
"""Token lint gate for the Slint UI (GUI Phase 7, design §3.4).

Three error-class rules and one warning-class rule, enforced over every
``*.slint`` file under ``crates/taskboard-ui-slint/`` (any future .slint
location joins by construction — the scanner walks the whole tree):

1. No literal colours outside ``ui/theme.slint``: hex forms
   (``#rgb``, ``#rrggbb``, ``#rrggbbaa``, ``#aarrggbb``), ``rgb(``,
   ``rgba(``, ``hsl(``, and ``Colors.*`` named constants.
2. No literal font attributes outside ``ui/theme.slint``: any
   occurrence of ``font-size``, ``font-weight``, ``font-family``
   (writes and reads — the theme is the only legitimate mention).
3. No literal spacing dimensions in non-theme files: ``px``-suffixed
   literals in expressions bound to layout properties (``width``,
   ``height``, their min-/max- variants, ``x``, ``y``, ``padding*``,
   ``margin*``, ``*-spacing``, ``spacing``) — unless the value
   expression references a theme token (``Theme.``, ``Typography.``,
   ``Semantic.``) or is proportional/relative (percent values, ``fr``
   units). Pure arithmetic over other lengths carries no ``px`` literal
   and passes by construction.
4. WARNING (reported, never fails the lint): a bare ``Text {`` element
   instantiation inside a probe file (anything under ``tests/`` or
   ``probes/`` — compiled probes live in ``probes/`` since #1781, the
   pure-visual demo fixtures stay in ``tests/``) — a
   bare Text's font-size comes from the platform default and ignores
   ``Theme.base-scale``, silently pinning a mixed-scale frame into the
   layout atlas (#1880, ruling 2026-12-16). Probes use ``RoleText`` /
   role-carrying widgets; the ruling's doc note rides in the warning
   message itself. The production tree is out of scope by ruling.

The regex set is conservative on purpose: prefer a miss (a literal
slips through; the reviewer greps new .slint diffs as the second net)
over a false hit (a compliant expression fails).

No suppression escape hatch exists — no comment pragma, no per-file
waivers. Adding one later needs a recorded reason (design §3.4).

Usage: ``check_slint_tokens.py [--self-test]``; exit 0 = clean (or
warnings only — rule 4 is advisory), 1 = violations (or self-test
failure).
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
SCAN_ROOT = REPO_ROOT / "crates" / "taskboard-ui-slint"
# The single exemptions file (path suffix match): the theme module is the
# only place colours, font attributes, and px literals may appear.
THEME_SUFFIX = "ui/theme.slint"

# Comments are stripped before matching (both slint comment forms).
LINE_COMMENT = re.compile(r"//[^\n]*")
BLOCK_COMMENT = re.compile(r"/\*.*?\*/", re.DOTALL)

# Rule 1: literal colours.
HEX_COLOR = re.compile(r"#[0-9a-fA-F]{3,8}\b")
FUNC_COLOR = re.compile(r"\b(?:rgba?|hsla?)\s*\(")
NAMED_COLOR = re.compile(r"\bColors\s*\.")

# Rule 2: literal font attributes (property writes).
FONT_ATTR = re.compile(r"\bfont-(?:size|weight|family)\s*[:<]?=?")

# Rule 3: px literals bound to layout properties. The binding forms we
# recognise: `prop: expr;`, `prop <=> expr;`, `prop <=> { ... }`.
LAYOUT_PROPS = (
    r"(?:min-|max-)?(?:width|height)"
    r"|x|y"
    r"|(?:padding|margin)(?:-(?:top|bottom|left|right))?"
    r"|(?:[a-z-]+-)?spacing"
    # #1361: the drop-shadow geometry joins the set — a bare-px blur or
    # offset bypasses base-scale and desyncs across kiosk scales.
    r"|drop-shadow-(?:blur|offset)"
)
LAYOUT_BINDING = re.compile(
    rf"\b({LAYOUT_PROPS})\s*(?::|<=>)\s*([^;}}]+)[;}}]",
)
PX_LITERAL = re.compile(r"\b\d+(?:\.\d+)?px\b")
TOKEN_REF = re.compile(r"\b(?:Theme|Typography|Semantic)\s*\.")
PROPORTIONAL = re.compile(r"%|\bfr\b")

# Rule 4 (#1880, Decision 26.3): WARNING-class — a bare `Text {`
# element instantiation inside a probe file (anything under tests/ or
# probes/; the compiled probes moved to the crate-root probes/ dir in
# #1781, the demo fixtures stayed in tests/ — both are probe homes).
# A bare Text's font-size comes from the platform default and never
# multiplies Theme.base-scale, so a probe that stages the scale still
# renders a mixed-scale frame — and the layout atlas pixel-compares
# whatever was recorded, blessing the garbage silently. Warning, not
# error: soft rollout (ruling 2026-12-16); the doc note rides in the
# message. The lookbehind keeps RoleText and every longer identifier
# out of the net; scope is the probe-home prefixes, never the
# production tree.
PROBE_PREFIXES = ("tests/", "probes/")
BARE_TEXT = re.compile(r"(?<![A-Za-z0-9_-])Text\s*\{")
BARE_TEXT_MESSAGE = (
    "bare Text in a probe: a bare Text's font-size comes from the platform"
    " default and ignores Theme.base-scale, silently pinning a mixed-scale"
    " frame into the layout atlas — use RoleText (or another role-carrying"
    " widget) with a Typography.* role instead (ruling 2026-12-16, #1880)"
)

# Layout binding may span lines; normalise whitespace per statement.


def strip_comments(text: str) -> str:
    text = BLOCK_COMMENT.sub(" ", text)
    text = LINE_COMMENT.sub(" ", text)
    return text


def normalise(text: str) -> tuple[str, list[int]]:
    """Collapse whitespace so multi-line bindings match as statements.

    Returns the normalised text plus, per normalised character, the
    offset in ``text`` it came from — violation reports cite source
    line numbers, so matches on the collapsed text must map back.
    """
    out: list[str] = []
    offsets: list[int] = []
    in_run = False
    for i, ch in enumerate(text):
        if ch.isspace():
            if not in_run:
                out.append(" ")
                offsets.append(i)
                in_run = True
            continue
        out.append(ch)
        offsets.append(i)
        in_run = False
    return "".join(out), offsets


def scan_text(rel_path: str, text: str) -> list[tuple[int, str]]:
    """Returns (line, description) violations for one file's content.

    ``rel_path`` is the path relative to the scan root, used for the
    theme-file exemption.
    """
    if rel_path.endswith(THEME_SUFFIX):
        return []
    stripped = strip_comments(text)
    normalised, offsets = normalise(stripped)
    violations: list[tuple[int, str]] = []

    def line_of(match: re.Match[str]) -> int:
        return stripped.count("\n", 0, offsets[match.start()]) + 1

    for match in FUNC_COLOR.finditer(normalised):
        violations.append((line_of(match), f"literal colour call: {match.group(0)!r}"))
    for match in NAMED_COLOR.finditer(normalised):
        violations.append((line_of(match), f"named colour constant: {match.group(0)!r}"))
    for match in HEX_COLOR.finditer(normalised):
        # Hex runs may be legitimate non-colour tokens in principle; in
        # .slint sources a `#`-prefixed hex literal *is* the colour
        # syntax, so every hit is a violation.
        violations.append((line_of(match), f"literal colour: {match.group(0)!r}"))
    for match in FONT_ATTR.finditer(normalised):
        violations.append((line_of(match), f"literal font attribute: {match.group(0)!r}"))
    for match in LAYOUT_BINDING.finditer(normalised):
        expr = match.group(2)
        if TOKEN_REF.search(expr) or PROPORTIONAL.search(expr):
            continue
        for px in PX_LITERAL.finditer(expr):
            violations.append(
                (
                    line_of(match),
                    f"literal spacing dimension in {match.group(1)!r}: {px.group(0)!r}",
                )
            )
    return sorted(violations)


def scan_text_warnings(rel_path: str, text: str) -> list[tuple[int, str]]:
    """Returns (line, description) WARNINGs for one file's content.

    Warnings never fail the lint (exit 0) — rule 4's soft rollout.
    Scope: probe files only (a ``tests/`` or ``probes/`` prefix of the
    scan-root-relative path, #1781); the production tree is out of
    scope by ruling (#1880).
    """
    if not rel_path.startswith(PROBE_PREFIXES):
        return []
    stripped = strip_comments(text)
    normalised, offsets = normalise(stripped)

    def line_of(match: re.Match[str]) -> int:
        return stripped.count("\n", 0, offsets[match.start()]) + 1

    warnings: list[tuple[int, str]] = []
    for match in BARE_TEXT.finditer(normalised):
        warnings.append((line_of(match), BARE_TEXT_MESSAGE))
    return sorted(warnings)


def scan_tree(root: Path = SCAN_ROOT) -> tuple[list[str], list[str]]:
    """Scans every *.slint under ``root``; returns formatted violations.

    Returns ``(errors, warnings)`` — errors fail the lint, warnings are
    reported advisory-only (rule 4).
    """
    problems: list[str] = []
    warnings: list[str] = []
    for path in sorted(root.rglob("*.slint")):
        rel = str(path.relative_to(root))
        text = path.read_text(encoding="utf-8")
        for line, description in scan_text(rel, text):
            problems.append(f"{rel}:{line}: {description}")
        for line, description in scan_text_warnings(rel, text):
            warnings.append(f"{rel}:{line}: {description}")
    return problems, warnings


# ---------------------------------------------------------------------------
# Self-test: fixtures per rule — a violating snippet per rule fails, the
# theme-file exemption passes, the proportional exemption passes, a
# token-referencing expression passes (the changelog.py pattern).
# ---------------------------------------------------------------------------

def _self_test() -> int:
    failures: list[str] = []

    def expect_violations(name: str, rel: str, text: str, count: int = 1) -> None:
        got = scan_text(rel, text)
        if len(got) != count:
            failures.append(f"{name}: expected {count} violation(s), got {len(got)}: {got}")

    def expect_clean(name: str, rel: str, text: str) -> None:
        got = scan_text(rel, text)
        if got:
            failures.append(f"{name}: expected clean, got {got}")

    # Warning-channel helpers (rule 4): mirror the error-channel pair —
    # warnings assert on counts and structure, never on message text.
    def expect_warnings(name: str, rel: str, text: str, count: int = 1) -> None:
        got = scan_text_warnings(rel, text)
        if len(got) != count:
            failures.append(f"{name}: expected {count} warning(s), got {len(got)}: {got}")

    def expect_warning_clean(name: str, rel: str, text: str) -> None:
        got = scan_text_warnings(rel, text)
        if got:
            failures.append(f"{name}: expected warning-clean, got {got}")

    # Rule 1: literal colours fail outside the theme.
    expect_violations("rule1-hex", "ui/other.slint", 'rect { background: #ff0000; }')
    expect_violations("rule1-rgb", "ui/other.slint", "rect { background: rgb(10, 20, 30); }")
    expect_violations("rule1-named", "ui/other.slint", "rect { color: Colors.red; }")
    # Rule 1: comments do not smuggle violations in…
    expect_clean("rule1-comment", "ui/other.slint", "// was #ff0000 once\nrect {}")
    expect_clean("rule1-block-comment", "ui/other.slint", "/* rgb(1,2,3) */ rect {}")
    # …and out of the theme file everything literal is fine.
    expect_clean("rule1-theme", "ui/theme.slint", "background: #ff0000;\ncolor: rgb(1,2,3);")

    # Rule 2: font attribute writes fail outside the theme.
    expect_violations("rule2-size", "ui/other.slint", 'Text { font-size: 12px; }')
    expect_violations("rule2-weight", "ui/other.slint", 'Text { font-weight: 700; }')
    expect_clean("rule2-theme", "ui/theme.slint", 'Text { font-size: 12px; }')

    # Rule 3: px literals on layout props fail outside the theme.
    expect_violations("rule3-width", "ui/other.slint", "rect { width: 24px; }")
    expect_violations("rule3-padding", "ui/other.slint", "rect { padding-left: 8px; }")
    expect_violations("rule3-spacing", "ui/other.slint", "VerticalLayout { spacing: 4px; }")
    expect_violations("rule3-multiline", "ui/other.slint", "rect {\n  height:\n    10px;\n}")
    # Reported line numbers cite the source text, even where whitespace
    # collapsing shifted the match offsets (multi-space runs, wrapped
    # bindings): the report points at the binding's first line.
    got = scan_text("ui/other.slint", "rect {\n    width:\n        12px;\n}")
    if got != [(2, "literal spacing dimension in 'width': '12px'")]:
        failures.append(f"rule3-line-report: expected line 2, got {got}")
    # Rule 3 exemptions: token reference, proportional, pure arithmetic
    # over other lengths, and the theme file.
    expect_clean("rule3-token", "ui/other.slint", "rect { width: Theme.space-4; }")
    expect_clean("rule3-token-expr", "ui/other.slint", "rect { width: Theme.space-4 * 2; }")
    expect_clean("rule3-percent", "ui/other.slint", "rect { width: 50%; }")
    expect_clean("rule3-fr", "ui/other.slint", "HorizontalLayout { rect { width: 1fr; } }")
    expect_clean("rule3-arithmetic", "ui/other.slint", "rect { width: parent.width - Theme.space-1; }")
    expect_clean("rule3-theme", "ui/theme.slint", "property <length> s: 4px;")

    # #1361: the drop-shadow geometry is in rule 3's scope — a bare-px
    # blur/offset fails (it bypasses base-scale); a token reference or
    # a token-arithmetic expression passes.
    expect_violations("rule3-shadow-blur", "ui/other.slint", "rect { drop-shadow-blur: 12px; }")
    expect_violations("rule3-shadow-offset", "ui/other.slint", "rect { drop-shadow-offset: 0 2px; }")
    expect_clean("rule3-shadow-token", "ui/other.slint", "rect { drop-shadow-blur: Theme.shadow-blur; }")
    expect_clean("rule3-shadow-token-expr", "ui/other.slint", "rect { drop-shadow-offset: 0 Theme.space-1; }")
    # Other non-layout px literals (e.g. implicit-size) stay out of
    # rule 3's scope (conservative bias: prefer a miss over a false
    # hit; the reviewer greps diffs).
    expect_clean("rule3-non-layout", "ui/other.slint", "rect { implicit-size: 4px; }")

    # Rule 4 (#1880, Decision 26.3): WARNING-class — a bare `Text {`
    # instantiation in a probe file (tests/ prefix) warns; RoleText and
    # longer identifiers never do (the lookbehind), lowercase property
    # names and comments never do, the production tree (ui/) is out of
    # scope, and a warning must never land in the error channel (the
    # plain lint stays exit-0 — soft rollout).
    expect_warnings("rule4-bare-text-probe", "tests/widget_probe.slint",
                    'component P inherits Window {\n    Text {\n        text: "hi";\n    }\n}')
    expect_warnings("rule4-two-bare-texts", "tests/widget_probe.slint",
                    'VerticalLayout {\n    Text { text: "a"; }\n    Text { text: "b"; }\n}',
                    count=2)
    expect_warning_clean("rule4-role-text-probe", "tests/widget_probe.slint",
                         'RoleText { role: Typography.body; text: "hi"; }')
    expect_warning_clean("rule4-tail-identifier-probe", "tests/widget_probe.slint",
                         "CaptionText { }")
    expect_warning_clean("rule4-property-name-probe", "tests/widget_probe.slint",
                         'text: "x";\nother.text <=> text;')
    expect_warning_clean("rule4-comment-probe", "tests/widget_probe.slint",
                         "// Text { once\nrect {}")
    expect_warning_clean("rule4-ui-out-of-scope", "ui/other.slint", 'Text { text: "hi"; }')
    # #1781: the compiled probes' new crate-root home is in scope too —
    # a bare Text under probes/ warns exactly like one under tests/.
    expect_warnings("rule4-bare-text-probes-dir", "probes/widget_probe.slint",
                    'component P inherits Window {\n    Text {\n        text: "hi";\n    }\n}')
    # Severity separation: the bare-Text probe snippet leaves the ERROR
    # channel empty — rule 4 exists only in the warning channel.
    expect_clean("rule4-not-an-error", "tests/widget_probe.slint",
                 'component P inherits Window {\n    Text {\n        text: "hi";\n    }\n}')
    # Reported line numbers cite the source text (rule3-line-report's
    # discipline): the hit points at the instantiation's own line.
    got = scan_text_warnings(
        "tests/widget_probe.slint",
        'component P {\n    rect {}\n    Text {\n        text: "hi";\n    }\n}',
    )
    if [line for line, _ in got] != [3]:
        failures.append(f"rule4-line-report: expected line 3, got {got}")

    if failures:
        for failure in failures:
            print(f"self-test FAIL: {failure}", file=sys.stderr)
        return 1
    print("self-test OK: all lint fixtures behave as specified")
    return 0


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        return _self_test()
    problems, warnings = scan_tree()
    if warnings:
        # Advisory: printed into the committer's terminal, never fails
        # the hook or CI (soft rollout, ruling 2026-12-16).
        print(f"slint token lint: {len(warnings)} warning(s):", file=sys.stderr)
        for warning in warnings:
            print(f"  {warning}", file=sys.stderr)
    if problems:
        print(f"slint token lint: {len(problems)} violation(s):", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        print(
            "colours, font attributes, and spacing dimensions live in ui/theme.slint"
            " (design §3.3/§3.4); reference Theme./Typography./Semantic. tokens instead",
            file=sys.stderr,
        )
        return 1
    if warnings:
        print("slint token lint: clean (warnings above are advisory)")
    else:
        print("slint token lint: clean")
    return 0


if __name__ == "__main__":
    sys.exit(main())
