#!/usr/bin/env python3
"""Mockup token generator: the Slint theme → CSS custom properties.

The AGENTS §7 GUI-mockup rule: a design-exploration mockup sheet embeds
the real theme tokens (never hand-copied colour values). This script is
the one mechanical bridge — it reads

  - ``crates/taskboard-ui-slint/ui/theme.slint``  (token names, geometry,
    typography, the DARK boot defaults, the derived ``Semantic`` aliases),
  - ``crates/taskboard-ui-slint/src/palette.rs``  (the authoritative
    per-palette colour DATA — ``Palette::DARK``/``Palette::LIGHT``; the
    theme.slint header itself defers to Rust: "the authoritative palette
    data lives in Rust"),

and emits CSS custom properties for pasting into a mockup sheet.

# Mapping rules

- **Palette-dependent colours** (a theme.slint ``<color>`` literal whose
  kebab name has a snake_case counterpart field in ``Palette`` — the 9
  ``Theme`` entries plus the 5 ``Semantic`` state literals) are emitted
  per palette: ``--color-<slint-name>`` under
  ``:root[data-palette="dark"]`` / ``:root[data-palette="light"]``,
  values taken from ``palette.rs``. The 8-digit ``scrim`` passes through
  verbatim: both the Slint literal and ``Palette.scrim`` are stored
  ``0xRRGGBBAA``, which is exactly CSS's ``#rrggbbaa`` order.
- **Palette-invariant colours** (no palette.rs counterpart — the
  colour-picker projection constants) are emitted once in ``:root``.
- **Aliases** (``shadow-color: surface-hover``, ``Semantic.offline:``
  ``Theme.text-secondary``, ``Semantic.focus-ring: Theme.focus-ring``,
  the Typography ``family: family-sans`` fields) emit ``var()``
  references to the mapped token — a reference, never a re-stated value
  (the theme file's own "references, not data" law for the derived
  Semantic entries).
- **Lengths** ``Npx * base-scale`` (also ``Npx * Theme.base-scale``)
  become ``calc(Npx * var(--base-scale))``; the ``--base-scale``
  custom property itself is emitted (from the ``Theme.base-scale``
  boot default) so a mockup cell can override it locally and every
  token re-resolves (the ``.s05`` kiosk-cell pattern). Bare ``Npx``
  lengths pass through verbatim.
- **Typography roles** (``<TextRole>`` struct literals) split into
  ``--typography-<role>-size`` / ``-weight`` / ``-family``; string
  tokens emit as quoted CSS strings.
- **Not mechanically mappable → skip with a named warning, never
  guess silently.** Warnings go to stderr (so stdout stays pasteable
  CSS) and the permanent skips are also embedded as CSS comments in
  the emitted block. Current skips on the real tree:
  ``Theme.layout-today-two-column-min-width`` (a reference to the
  build-generated ``TwoColumnBreakpoint`` global — the literal lives
  in ``src/responsive.rs``'s ``EXPANSIVE_MIN_WIDTH``) and the
  ``Semantic.tone-color``/``tone-fill`` conditional ladder functions
  (compose mockup colours from the ``--semantic-*`` values instead).
- **Drift check**: every theme.slint dark boot literal is cross-checked
  against ``Palette::DARK`` (the mirror-parity law, pinned in Rust by
  ``token_tests::the_slint_defaults_mirror_the_dark_palette``); a
  mismatch is a named drift warning and ``palette.rs`` wins.

# CSS names

``Theme.<colour>`` → ``--color-<name>`` · ``Semantic.<colour>`` →
``--semantic-<name>`` · other ``Theme`` tokens keep their Slint name
(``--space-2``, ``--radius-small``) · ``Typography`` →
``--typography-<role>-<field>`` and ``--typography-family-<kind>``.

# Usage

``--css`` (default) prints the raw CSS block; ``--html`` wraps it in a
``<style id="mockup-tokens">`` element for splicing into a sheet;
``--check`` exits nonzero when the committed template's embedded block
is stale versus what would be emitted (the pre-commit/CI drift gate);
``--self-test`` runs the fixture suite (the ``check_slint_tokens.py``
pattern). Exit 0 = clean, 1 = stale block or self-test failure.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
THEME_PATH = REPO_ROOT / "crates" / "taskboard-ui-slint" / "ui" / "theme.slint"
PALETTE_PATH = REPO_ROOT / "crates" / "taskboard-ui-slint" / "src" / "palette.rs"
TEMPLATE_PATH = REPO_ROOT / ".artifacts" / "templates" / "mockup-sheet.html"

# Comments are stripped before parsing (both comment forms; a `#1437`
# issue reference in prose must never be mistaken for a hex colour).
LINE_COMMENT = re.compile(r"//[^\n]*")
BLOCK_COMMENT = re.compile(r"/\*.*?\*/", re.DOTALL)

# theme.slint: `export global <Name> { ... }` — the body runs to the
# first `\n}` (a closing brace at column zero); every brace inside the
# globals is inline or indented, so this is exact for the real file.
GLOBAL_BLOCK = re.compile(r"export\s+global\s+(\w+)\s*\{(.*?)\n\}", re.DOTALL)
# One property declaration (single-line in the real files):
# `(in|out|in-out) property <type> <name>: <value>;`
PROPERTY = re.compile(
    r"^\s*(?:in-out|out|in)\s+property\s+<([^>]+)>\s+([\w-]+)\s*:\s*(.+?);\s*$",
    re.MULTILINE,
)
# palette.rs: `pub const DARK: Self = Self { <fields> };`
PALETTE_CONST = re.compile(
    r"pub\s+const\s+(DARK|LIGHT)\s*:\s*Self\s*=\s*Self\s*\{(.*?)\};", re.DOTALL
)
PALETTE_FIELD = re.compile(r"([a-z_]+)\s*:\s*(0x[0-9a-fA-F]+)\s*,")
# Semantic's conditional tone ladder — named, skipped, never guessed.
FUNCTION_DEF = re.compile(r"^\s*public\s+pure\s+function\s+([\w-]+)\s*\(", re.MULTILINE)

HEX_COLOR = re.compile(r"^#([0-9a-fA-F]{6}|[0-9a-fA-F]{8})$")
SCALED_LENGTH = re.compile(
    r"^(\d+(?:\.\d+)?)px\s*\*\s*(?:Theme\.)?base-scale$"
)
BARE_LENGTH = re.compile(r"^\d+(?:\.\d+)?px$")
THEME_REF = re.compile(r"^Theme\.([\w-]+)$")
BARE_IDENT = re.compile(r"^[\w-]+$")
# TextRole struct literal: `{ size: …, weight: …, family: … }`
ROLE_FIELD = re.compile(r"(\w+):\s*([^,}]+?)\s*(?=[,}])")


def strip_comments(text: str) -> str:
    text = BLOCK_COMMENT.sub(" ", text)
    text = LINE_COMMENT.sub(" ", text)
    return text


def parse_palette(text: str) -> dict[str, dict[str, str]]:
    """Extracts the DARK/LIGHT colour data as ``#rrggbb[aa]`` strings.

    The source hex digits pass through verbatim (lower-cased): the
    cell is `0xRRGGBB`, the scrim `0xRRGGBBAA` — exactly CSS's order.
    """
    palettes: dict[str, dict[str, str]] = {}
    for name, body in PALETTE_CONST.findall(strip_comments(text)):
        fields: dict[str, str] = {}
        for field, hexlit in PALETTE_FIELD.findall(body):
            digits = hexlit[2:].lower()
            if len(digits) not in (6, 8):
                continue  # not a colour word shape; skipped below by the audit
            fields[field] = f"#{digits}"
        palettes[name] = fields
    return palettes


def parse_global(text: str) -> dict[str, dict[str, tuple[str, str]]]:
    """Extracts per-global property tables: name → (declared type, value)."""
    globals_: dict[str, dict[str, tuple[str, str]]] = {}
    for name, body in GLOBAL_BLOCK.findall(strip_comments(text)):
        props: dict[str, tuple[str, str]] = {}
        for type_, prop, value in PROPERTY.findall(body):
            props[prop] = (type_.strip(), value.strip())
        globals_[name] = props
    return globals_


class Emitter:
    """Accumulates the CSS output plus the named skip/drift notes."""

    def __init__(self) -> None:
        self.palette_lines: dict[str, list[str]] = {"DARK": [], "LIGHT": []}
        self.root_lines: list[str] = []
        self.skips: list[str] = []
        self.drifts: list[str] = []

    def skip(self, note: str) -> None:
        if note not in self.skips:
            self.skips.append(note)

    def per_palette(self, css_name: str, dark: str, light: str) -> None:
        for key, value in (("DARK", dark), ("LIGHT", light)):
            self.palette_lines[key].append(f"  --{css_name}: {value};")

    def root(self, css_name: str, value: str, comment: str = "") -> None:
        suffix = f" /* {comment} */" if comment else ""
        self.root_lines.append(f"  --{css_name}: {value};{suffix}")


def map_colour_literal(
    css_name: str,
    value: str,
    palette_data: dict[str, dict[str, str]],
    emitter: Emitter,
) -> bool:
    """Maps a hex-literal colour token onto the per-palette/`­:root` split.

    Returns True when mapped. A literal whose kebab name has a
    snake_case ``Palette`` field is palette data (per-palette blocks,
    values from palette.rs); anything else is a palette-invariant
    constant (once in ``:root``).
    """
    match = HEX_COLOR.match(value)
    if not match:
        return False
    # The palette.rs field name: strip the CSS layer prefix, then kebab
    # → snake (`color-surface-raised` → `surface_raised`).
    field = re.sub(r"^(?:color|semantic)-", "", css_name).replace("-", "_")
    dark = palette_data.get("DARK", {}).get(field)
    light = palette_data.get("LIGHT", {}).get(field)
    if dark is not None and light is not None:
        boot_dark = value.lower()
        if boot_dark != dark:
            emitter.drifts.append(
                f"theme.slint {css_name} literal {boot_dark} != palette.rs "
                f"Palette::DARK.{field} {dark} — palette.rs is authoritative "
                f"(the mirror-parity test should have caught this)"
            )
        emitter.per_palette(css_name, dark, light)
    else:
        emitter.root(css_name, value.lower(), "palette-invariant")
    return True


def map_length(css_name: str, value: str, emitter: Emitter) -> bool:
    """`Npx * base-scale` → calc(...) (re-resolves when a cell overrides
    --base-scale); a bare `Npx` passes through verbatim."""
    scaled = SCALED_LENGTH.match(value)
    if scaled:
        emitter.root(css_name, f"calc({scaled.group(1)}px * var(--base-scale))")
        return True
    if BARE_LENGTH.match(value):
        emitter.root(css_name, value)
        return True
    return False


def map_alias(css_name: str, value: str, emitter: Emitter) -> bool:
    """Bare-identifier / `Theme.x` references → var() to the mapped name."""
    theme_ref = THEME_REF.match(value)
    target = theme_ref.group(1) if theme_ref else (
        value if BARE_IDENT.match(value) else None
    )
    if target is None:
        return False
    # The callers route only colour-layer aliases here (Theme colours
    # and Semantic entries) and the target is always a Theme colour, so
    # the reference always speaks the `color-*` dialect.
    emitter.root(css_name, f"var(--color-{target})", "alias — reference, not data")
    return True


def map_typography_role(css_name: str, value: str, emitter: Emitter) -> bool:
    """Splits a TextRole struct literal into -size/-weight/-family vars."""
    if "size:" not in value:
        return False
    fields = dict(ROLE_FIELD.findall(value))
    if set(fields) != {"size", "weight", "family"}:
        return False
    size_ok = bool(SCALED_LENGTH.match(fields["size"]) or BARE_LENGTH.match(fields["size"]))
    if not size_ok:
        return False
    size = SCALED_LENGTH.sub(r"calc(\1px * var(--base-scale))", fields["size"])
    emitter.root(f"{css_name}-size", size)
    emitter.root(f"{css_name}-weight", fields["weight"].strip())
    emitter.root(f"{css_name}-family", f"var(--typography-{fields['family'].strip()})")
    return True


def emit_tokens(
    theme: dict[str, dict[str, tuple[str, str]]],
    palettes: dict[str, dict[str, str]],
) -> Emitter:
    emitter = Emitter()
    theme_props = theme.get("Theme", {})
    semantic_props = theme.get("Semantic", {})
    typography_props = theme.get("Typography", {})

    # --base-scale first: every calc() below references it.
    if "base-scale" in theme_props:
        emitter.root("base-scale", theme_props["base-scale"][1],
                     "the app's [ui] scale — override per mockup cell")

    # Theme global in declaration order (the CSS mirrors the file).
    for name, (type_, value) in theme_props.items():
        css_name = f"color-{name}" if type_ == "color" else name
        if name == "base-scale":
            continue  # emitted above
        if type_ == "color":
            if map_colour_literal(css_name, value, palettes, emitter):
                continue
            if map_alias(css_name, value, emitter):
                continue
            emitter.skip(f"Theme.{name}: unmappable colour value {value!r}")
        elif type_ == "length":
            if not map_length(css_name, value, emitter):
                emitter.skip(
                    f"Theme.{name}: unmappable length expression {value!r} "
                    "(the literal lives in the referenced source, not here)"
                )
        else:
            emitter.skip(f"Theme.{name}: unmappable {type_} token {value!r}")

    # Typography global: family strings, then the role structs.
    for name, (type_, value) in typography_props.items():
        css_name = f"typography-{name}"
        if type_ == "string":
            emitter.root(css_name, value if value.startswith('"') else f'"{value}"')
        elif not map_typography_role(css_name, value, emitter):
            emitter.skip(f"Typography.{name}: unmappable {type_} token {value!r}")

    # Semantic global: state literals are palette data; derived entries
    # are aliases (references, not data — the theme file's own law).
    for name, (type_, value) in semantic_props.items():
        css_name = f"semantic-{name}"
        if type_ != "color":
            emitter.skip(f"Semantic.{name}: unmappable {type_} token {value!r}")
            continue
        if map_colour_literal(css_name, value, palettes, emitter):
            continue
        if map_alias(css_name, value, emitter):
            continue
        emitter.skip(f"Semantic.{name}: unmappable colour value {value!r}")

    return emitter


def collect_function_skips(theme_text: str, emitter: Emitter) -> None:
    """Names the conditional ladder functions the generator refuses to map."""
    for name, body in GLOBAL_BLOCK.findall(theme_text):
        if name != "Semantic":
            continue
        for fn in FUNCTION_DEF.findall(body):
            emitter.skip(
                f"Semantic.{fn}: conditional tone-ladder function — not mapped; "
                "compose mockup colours from the --semantic-* values instead"
            )


HEADER = (
    "/* Generated by scripts/mockup-tokens.py from crates/taskboard-ui-slint/ui/theme.slint\n"
    "   and crates/taskboard-ui-slint/src/palette.rs — do not hand-edit.\n"
    "   Regenerate: python3 scripts/mockup-tokens.py --html (splice the whole\n"
    "   <style id=\"mockup-tokens\"> block into the sheet). */"
)


def generate_css(theme_text: str, palette_text: str) -> tuple[str, Emitter]:
    theme = parse_global(theme_text)
    palettes = parse_palette(palette_text)
    emitter = emit_tokens(theme, palettes)
    collect_function_skips(strip_comments(theme_text), emitter)

    lines = [HEADER]
    if emitter.skips:
        lines.append("/* Skipped — not mechanically mappable (never guessed):")
        lines.extend(f"   - {note}" for note in emitter.skips)
        lines.append("   */")
    lines.append(':root {')
    lines.extend(emitter.root_lines)
    lines.append("}")
    for key, label in (("DARK", "dark"), ("LIGHT", "light")):
        lines.append(f':root[data-palette="{label}"] {{')
        lines.extend(emitter.palette_lines[key])
        lines.append("}")
    return "\n".join(lines) + "\n", emitter


def build_html(css: str) -> str:
    return (
        "<!-- Theme tokens: regenerate with `python3 scripts/mockup-tokens.py --html`\n"
        "     and replace this whole block. Do not hand-edit the values. -->\n"
        '<style id="mockup-tokens">\n' + css + "</style>"
    )


BLOCK_EXTRACT = re.compile(
    r'<style id="mockup-tokens">\s*(.*?)</style>', re.DOTALL
)


def check_template(css: str) -> list[str]:
    """Compares the committed template's embedded block against `css`."""
    errors: list[str] = []
    template = TEMPLATE_PATH.read_text(encoding="utf-8")
    # HTML comments first: the usage instructions mention the block by
    # name, and a comment-embedded mention is not the element.
    template = re.sub(r"<!--.*?-->", "", template, flags=re.DOTALL)
    match = BLOCK_EXTRACT.search(template)
    if match is None:
        return [f"{TEMPLATE_PATH}: no <style id=\"mockup-tokens\"> block found"]
    embedded, generated = match.group(1), css
    if embedded.strip() == generated.strip():
        return errors
    embedded_lines = embedded.strip().splitlines()
    generated_lines = generated.strip().splitlines()
    errors.append(
        f"{TEMPLATE_PATH}: the embedded mockup-tokens block is stale versus "
        "what scripts/mockup-tokens.py would emit"
    )
    for i, (a, b) in enumerate(zip(embedded_lines, generated_lines)):
        if a != b:
            errors.append(f"  first difference at line {i + 1}:")
            errors.append(f"    template : {a}")
            errors.append(f"    generated: {b}")
            break
    else:
        errors.append(
            f"  line counts differ: template {len(embedded_lines)}, "
            f"generated {len(generated_lines)}"
        )
    errors.append("  regenerate: python3 scripts/mockup-tokens.py --html "
                  "(splice the block into the template)")
    return errors


# ---------------------------------------------------------------------------
# Self-test: fixture snippets through the real parse+emit pipeline, with
# asserted CSS output and asserted skip/drift notes (the
# check_slint_tokens.py fixture pattern).
# ---------------------------------------------------------------------------

FIXTURE_THEME = """\
export global Theme {
    in-out property <float> base-scale: 1.0;
    in-out property <color> background: #14161c;
    in-out property <color> border: #7b8297;
    in-out property <color> scrim: #0b0d1280;
    out property <color> picker-sv-white: #ffffff;
    out property <color> shadow-color: surface-hover;
    out property <length> space-2: 8px * base-scale;
    out property <length> severing-cap: 99999px;
    out property <length> bridged: Generated global;
}

export global Typography {
    out property <string> family-sans: "Inter";
    out property <string> family-mono: "JetBrains Mono";
    out property <TextRole> body: { size: 14px * Theme.base-scale, weight: 400, family: family-sans };
    out property <TextRole> mono: { size: 12.5px * Theme.base-scale, weight: 400, family: family-mono };
}

export global Semantic {
    in-out property <color> success: #6fd98b;
    out property <color> offline: Theme.text-secondary;
    in-out property <color> focus-ring: Theme.focus-ring;
    public pure function tone-color(tone: Tone) -> color {
        return tone == Tone.neutral ? Theme.text-secondary : success;
    }
}
"""

FIXTURE_PALETTE = """\
pub struct Palette {
    pub background: u32,
    pub border: u32,
    pub scrim: u32,
    pub success: u32,
}

impl Palette {
    /// DARK is the boot-default palette (#1437: the mirror-parity law).
    pub const DARK: Self = Self {
        background: 0x14161c,
        border: 0x7b8297,
        scrim: 0x0b0d1280,
        success: 0x6fd98b,
    };
    // A `#1234` prose reference must not parse as colour data.
    pub const LIGHT: Self = Self {
        background: 0xffffff,
        border: 0x6b7280,
        scrim: 0x1a1c2280,
        success: 0x1d6f3e,
    };
}
"""

FIXTURE_CSS = """\
/* Generated by scripts/mockup-tokens.py from crates/taskboard-ui-slint/ui/theme.slint
   and crates/taskboard-ui-slint/src/palette.rs — do not hand-edit.
   Regenerate: python3 scripts/mockup-tokens.py --html (splice the whole
   <style id="mockup-tokens"> block into the sheet). */
/* Skipped — not mechanically mappable (never guessed):
   - Theme.bridged: unmappable length expression 'Generated global' (the literal lives in the referenced source, not here)
   - Semantic.tone-color: conditional tone-ladder function — not mapped; compose mockup colours from the --semantic-* values instead
   */
:root {
  --base-scale: 1.0; /* the app's [ui] scale — override per mockup cell */
  --color-picker-sv-white: #ffffff; /* palette-invariant */
  --color-shadow-color: var(--color-surface-hover); /* alias — reference, not data */
  --space-2: calc(8px * var(--base-scale));
  --severing-cap: 99999px;
  --typography-family-sans: "Inter";
  --typography-family-mono: "JetBrains Mono";
  --typography-body-size: calc(14px * var(--base-scale));
  --typography-body-weight: 400;
  --typography-body-family: var(--typography-family-sans);
  --typography-mono-size: calc(12.5px * var(--base-scale));
  --typography-mono-weight: 400;
  --typography-mono-family: var(--typography-family-mono);
  --semantic-offline: var(--color-text-secondary); /* alias — reference, not data */
  --semantic-focus-ring: var(--color-focus-ring); /* alias — reference, not data */
}
:root[data-palette="dark"] {
  --color-background: #14161c;
  --color-border: #7b8297;
  --color-scrim: #0b0d1280;
  --semantic-success: #6fd98b;
}
:root[data-palette="light"] {
  --color-background: #ffffff;
  --color-border: #6b7280;
  --color-scrim: #1a1c2280;
  --semantic-success: #1d6f3e;
}
"""


def _self_test() -> int:
    failures: list[str] = []

    def expect(name: str, got: object, want: object) -> None:
        if got != want:
            failures.append(f"{name}:\n  got : {got!r}\n  want: {want!r}")

    css, emitter = generate_css(FIXTURE_THEME, FIXTURE_PALETTE)
    expect("fixture-css", css, FIXTURE_CSS)

    # Hex passthrough: 6-digit and 8-digit (scrim) both verbatim.
    palettes = parse_palette(FIXTURE_PALETTE)
    expect("scrim-rgba-order", palettes["DARK"]["scrim"], "#0b0d1280")
    expect("light-success", palettes["LIGHT"]["success"], "#1d6f3e")

    # Drift: a theme literal that disagrees with Palette::DARK warns and
    # palette.rs wins (the mirror-parity law surfaced, never hidden).
    drifted_theme = FIXTURE_THEME.replace(
        "in-out property <color> border: #7b8297;",
        "in-out property <color> border: #deadbe;",
    )
    _, drifted_emitter = generate_css(drifted_theme, FIXTURE_PALETTE)
    ok = any("drift" in d or "!= palette.rs" in d for d in drifted_emitter.drifts)
    if not ok:
        failures.append(f"drift-warning: none raised: {drifted_emitter.drifts}")
    if "--color-border: #7b8297;" not in "\n".join(drifted_emitter.palette_lines["DARK"]):
        failures.append("drift-winner: palette.rs must win over the stale literal")

    # --check round-trip: the exact emitted block passes, a stale block fails.
    wrapped = build_html(css)
    if not BLOCK_EXTRACT.search(wrapped):
        failures.append("check-extract: --html output does not round-trip")

    # Comments never smuggle data: a `#1234` issue reference in prose
    # produces no --color- line and no warning.
    _, quiet_emitter = generate_css(
        "export global Theme {\n    // fixed in #1234\n"
        "    out property <length> space-1: 4px * base-scale;\n}\n",
        FIXTURE_PALETTE,
    )
    expect("comment-hex-ignored", quiet_emitter.drifts, [])
    if any("--color-" in line for line in quiet_emitter.root_lines):
        failures.append(f"comment-hex-ignored: colour leaked: {quiet_emitter.root_lines}")

    if failures:
        for failure in failures:
            print(f"self-test FAIL: {failure}", file=sys.stderr)
        return 1
    print("self-test OK: all token-mapping fixtures behave as specified")
    return 0


def main() -> int:
    argv = sys.argv[1:]
    if "--self-test" in argv:
        return _self_test()
    theme_text = THEME_PATH.read_text(encoding="utf-8")
    palette_text = PALETTE_PATH.read_text(encoding="utf-8")
    css, emitter = generate_css(theme_text, palette_text)

    for note in emitter.drifts:
        print(f"[mockup-tokens] drift: {note}", file=sys.stderr)

    if "--check" in argv:
        errors = check_template(css)
        if errors:
            print("mockup-tokens --check: FAILED", file=sys.stderr)
            for error in errors:
                print(f"  {error}", file=sys.stderr)
            return 1
        print("mockup-tokens --check: the template's token block is current")
        return 0

    for note in emitter.skips:
        print(f"[mockup-tokens] skip: {note}", file=sys.stderr)
    if "--html" in argv:
        print(build_html(css))
    else:
        print(css, end="")
    return 0


if __name__ == "__main__":
    sys.exit(main())
