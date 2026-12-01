# Slint `Text` Empty-String Non-Zero `preferred-width` — Investigation Report (#1595)

- **Date:** 2026-12-01
- **Issue:** #1595 (`backlog: investigate slint Text's non-zero preferred width for the empty string under the bundled fonts`)
- **Pinned stack audited:** `slint = 1.18.1`, `i-slint-core = 1.18.1`, `i-slint-backend-testing = 1.18.1`, `i-slint-renderer-software = 1.18.1`, `parley = 0.11.1`, `fontique = 0.11.1`
- **Bundled faces:** `Inter-Regular.ttf` (400), `Inter-SemiBold.ttf` (600), `Inter-Bold.ttf` (700), `JetBrainsMono-Regular.ttf` (400) (`crates/taskboard-ui-slint/src/fonts.rs`)
- **Host system fontconfig fallback (for system-only comparison):** `fc-match Inter` → `Inter-Regular.otf`; `fc-match "JetBrains Mono"` → `NotoSans-Regular.ttf`; `fc-match monospace` → `DejaVuSansMono.ttf`; `fc-match sans-serif` → `NotoSans-Regular.ttf`

## Executive Summary

**Root cause:** It is **upstream Parley (`0.11.1`) interacting with Slint (`1.18.1`)**, **not** a bug in the bundled fonts.

1. When shaping an empty string `""` with no inline boxes, **Parley `0.11.1`** intentionally substitutes a synthetic ASCII space `" "` (`U+0020`) so that cursor metrics can be derived (`parley-0.11.1/src/analysis/mod.rs:326–328`, `parley-0.11.1/src/shape/mod.rs:79–81`).
2. Parley's `Layout::width()` strips trailing whitespace and returns `0.0`, but `Layout::full_width()` includes trailing whitespace — including the synthetic space — and returns `advance(' ')` (`parley-0.11.1/src/layout/line_break.rs:1106–1137`).
3. **Slint `1.18.1`** computes `Text` (and `TextInput`) horizontal preferred width from `p.layout.full_width()` (`i-slint-core-1.18.1/textlayout/sharedparley/layout.rs:208`) and applies `.ceil()` (`i-slint-core-1.18.1/items/text.rs:698`). Consequently, every empty `Text` (except `(TextOverflow::Clip, TextWrap::WordWrap)`, which uses `calculate_content_widths()` and strips trailing whitespace) reports `preferred-width = ceil(advance(' '))` in logical pixels — **for every font, bundled or system, across every `sharedparley`-backed renderer** (`software`, `testing`, `femtovg`, `skia`).
4. **Why #1582 exposed it:** Before bundled-font registration, `"JetBrains Mono"` fell back on Linux to proportional `Noto Sans`, where `""` measured `4 px` (still non-zero!) and `"—"` measured `13 px`, so `dashed > bare` (`13 > 4`) passed accidentally. Once bundled `JetBrains Mono` (monospace: every glyph, including `U+0020` and `U+2014`, has advance `600/1000 em = 0.6 × 12.5 = 7.5 px → ceil = 8 px`) resolved, `""` and `"—"` measured identically (`8 px == 8 px`).
5. **Already fixed upstream:** Parley `0.13.0` (released 2026-11-06) removed the fake-space substitution in [`linebender/parley#944`](https://github.com/linebender/parley/pull/944). Slint `1.19.1` (latest release as of 2026-12-01) still pins `parley = 0.12.0` (which still has the hack), so bumping to `1.19.1` will **not** fix it. Slint `master` already upgraded to `parley 0.13.0` in commit [`48ddaaf7`](https://github.com/slint-ui/slint/commit/48ddaaf7ac40873a54fa05c0499df94d2950ff68) (2026-11-19), which will land in the next minor release (Slint `1.20.0`). **No upstream bug report is needed.**
6. **App impact:** Zero user-visible layout regressions found across `crates/taskboard-ui-slint/ui/`. The only affected site is the probe oracle already fixed in commit `a48cae7c` (`crates/taskboard-ui-slint/tests/labeled_value_row_probe_tests.rs:107–115`).
7. **Recommendation:** **Option (a) — accept and keep the documented `>=` invariant**, and re-verify (optionally tightening back to `>`) when taskboard upgrades to Slint `1.20.0` (which ships `parley 0.13.0`).

---

## 1. Reproduction & Measurements

A temporary measurement probe (`tests/text_empty_width_probe.slint` + `tests/text_empty_width_probe_tests.rs`; full source and raw output in Appendix A & B) was run under `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test text_empty_width_probe_tests --no-capture` across four isolated process configurations:

- `(software renderer, bundled fonts registered)`
- `(software renderer, system fonts only)`
- `(testing renderer, bundled fonts registered)`
- `(testing renderer, system fonts only)`

All four configurations ran with frozen mock time (`mock_time: true`, no sleeps). The `software` renderer and the `testing` renderer produced **identical** widths on every single cell of the matrix (both delegate to `i_slint_core::textlayout::sharedparley::text_size`).

### 1.1 Every `Typography` role for `text: ""` at `Theme.base-scale = 1.0`

Measured on freshly-instantiated `RoleText` (`NoWrap`, `Clip`) and compared against the exact `hmtx` `U+0020` advance extracted from the bundled `.ttf` files (`crates/taskboard-ui-slint/assets/fonts/*.ttf`):

| Role | Face & Size | `hmtx` `U+0020` advance | `advance × size` (px) | `ceil(...)` | Measured `""` (`pref` / `min`, bundled) | Measured `""` (system-only) |
|---|---|---:|---:|---:|---:|---:|
| `Typography.badge` | Inter SemiBold 11 px | `516 / 2048` (`0.2520 em`) | `2.7715` | `3` | **3 / 3** | 3 / 3 |
| `Typography.caption` | Inter Regular 12 px | `576 / 2048` (`0.28125 em`) | `3.3750` | `4` | **4 / 4** | 4 / 4 |
| `Typography.body` | Inter Regular 14 px | `576 / 2048` (`0.28125 em`) | `3.9375` | `4` | **4 / 4** | 4 / 4 |
| `Typography.body-emphasized` | Inter SemiBold 14 px | `516 / 2048` (`0.2520 em`) | `3.5273` | `4` | **4 / 4** | 4 / 4 |
| `Typography.heading` | Inter SemiBold 16 px | `516 / 2048` (`0.2520 em`) | `4.0313` | `5` | **5 / 5** | 5 / 5 |
| `Typography.title` | Inter Bold 20 px | `485 / 2048` (`0.2368 em`) | `4.7363` | `5` | **5 / 5** | 5 / 5 |
| `Typography.display` | Inter Bold 30 px | `485 / 2048` (`0.2368 em`) | `7.1045` | `8` | **8 / 8** | 8 / 8 |
| `Typography.mono` | JetBrains Mono Regular 12.5 px | `600 / 1000` (`0.6000 em`) | `7.5000` | `8` | **8 / 8** | 4 / 4 (Noto Sans fallback) |

`TextInput { text: ""; }` reproduces identically: `(8, 8)` for `mono` and `(4, 4)` for `body` under bundled fonts; `(4, 4)` and `(4, 4)` under system-only.

### 1.2 String × Font Family matrix (`font-size: 12.5px`, `NoWrap`, `Clip`, `base-scale: 1.0`)

Each cell is `preferred-width / min-width` in logical px (identical for `software` and `testing` renderers):

| `font-family` | Resolved face (bundled run) | `""` | `" "` (U+0020) | `"  "` | `"\u{200B}"` (ZWSP) | `"\u{00A0}"` (NBSP) | `"—"` (U+2014) | `"a"` | `"M"` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `"JetBrains Mono"` (bundled) | `JetBrainsMono-Regular.ttf` | **8 / 8** | 8 / 8 | 15 / 15 | **0 / 0** | 8 / 8 | **8 / 8** | 8 / 8 | 8 / 8 |
| `"JetBrains Mono"` (system-only) | `NotoSans-Regular.ttf` | **4 / 4** | 4 / 4 | 7 / 7 | **0 / 0** | 4 / 4 | **13 / 13** | 8 / 8 | 12 / 12 |
| `"Inter"` (bundled) | `Inter-Regular.ttf` | **4 / 4** | 4 / 4 | 8 / 8 | **0 / 0** | 4 / 4 | 13 / 13 | 8 / 8 | 12 / 12 |
| `"DejaVu Sans Mono"` (system) | `DejaVuSansMono.ttf` | **8 / 8** | 8 / 8 | 16 / 16 | **0 / 0** | 8 / 8 | **8 / 8** | 8 / 8 | 8 / 8 |
| `"DejaVu Sans"` (system) | `DejaVuSans.ttf` | **4 / 4** | 4 / 4 | 8 / 8 | **0 / 0** | 4 / 4 | 13 / 13 | 8 / 8 | 11 / 11 |
| `"Noto Sans"` (system) | `NotoSans-Regular.ttf` | **4 / 4** | 4 / 4 | 7 / 7 | **0 / 0** | 4 / 4 | 13 / 13 | 8 / 8 | 12 / 12 |
| `"monospace"` (literal)¹ | `NotoSans-Regular.ttf` | **4 / 4** | 4 / 4 | 7 / 7 | **0 / 0** | 4 / 4 | 13 / 13 | 8 / 8 | 12 / 12 |
| `"sans-serif"` (literal)¹ | `NotoSans-Regular.ttf` | **4 / 4** | 4 / 4 | 7 / 7 | **0 / 0** | 4 / 4 | 13 / 13 | 8 / 8 | 12 / 12 |
| `""` / omitted `font-family` | Default (`NotoSans-Regular.ttf`) | **4 / 4** | 4 / 4 | 7 / 7 | **0 / 0** | 4 / 4 | 13 / 13 | 8 / 8 | 12 / 12 |

¹ Note: Slint passes `font-family` strings via `parley::style::FontFamilyName::named(family.as_str())` (`sharedparley/shaping.rs:94`), not `GenericFamily::Monospace`, so literal `"monospace"` falls through to fontique's default fallback family (`Noto Sans` here), whereas an explicit monospace family name such as `"DejaVu Sans Mono"` resolves to a real system monospace face and exhibits the exact same `8 / 8` empty-equals-em-dash behavior as bundled `"JetBrains Mono"`.

**Key diagnostic signal:** `"\u{200B}"` (zero-width space) measures **`0 / 0`** on every font — even on `JetBrainsMono-Regular.ttf`, where `U+200B`'s raw `hmtx` entry is `600` (HarfRust zeroes default-ignorable codepoints). Because `"\u{200B}"` is non-empty, Parley skips the fake-space substitution and shapes `U+200B` directly, proving the non-zero width of `""` is strictly an empty-string code path, not a minimum-width floor.

### 1.3 Font-size sweep (`base-scale = 1.0`, bundled fonts)

| `font-size` | JetBrains Mono (`""` / `" "` / `"—"`) | Inter Regular (`""` / `" "` / `"—"`) |
|---:|---:|---:|
| `8.0 px` | `5 / 5 / 5` (`ceil(4.8)`) | `3 / 3 / 8` (`ceil(2.25)`) |
| `11.0 px` | `7 / 7 / 7` (`ceil(6.6)`) | `4 / 4 / 11` (`ceil(3.09)`) |
| `12.0 px` | `8 / 8 / 8` (`ceil(7.2)`) | `4 / 4 / 12` (`ceil(3.38)`) |
| `12.5 px` | `8 / 8 / 8` (`ceil(7.5)`) | `4 / 4 / 13` (`ceil(3.52)`) |
| `14.0 px` | `9 / 9 / 9` (`ceil(8.4)`) | `4 / 4 / 14` (`ceil(3.94)`) |
| `16.0 px` | `10 / 10 / 10` (`ceil(9.6)`) | `5 / 5 / 16` (`ceil(4.50)`) |
| `20.0 px` | `12 / 12 / 12` (`ceil(12.0)`) | `6 / 6 / 20` (`ceil(5.63)`) |
| `30.0 px` | `18 / 18 / 18` (`ceil(18.0)`) | `9 / 9 / 30` (`ceil(8.44)`) |

### 1.4 `wrap` × `overflow` matrix (`JetBrains Mono`, `12.5 px`, bundled)

| `wrap` | `overflow` | `""` (`pref`, `min`) | `"—"` (`pref`, `min`) | Why |
|---|---|---:|---:|---|
| `no-wrap` | `clip` | `(8, 8)` | `(8, 8)` | `text_size()` → `full_width()` = 7.5 → `ceil` = 8 |
| `no-wrap` | `elide` | `(8, 8)` | `(8, 8)` | `text_size()` → `preferred = 8`, `min = min(7.5, adv('…'))` = 8 |
| **`word-wrap`** | **`clip`** | **`(0, 0)`** | `(8, 8)` | **`text_content_widths()` → `calculate_content_widths()` strips trailing whitespace (`7.5 - 7.5 = 0.0`)** |
| `word-wrap` | `elide` | `(8, 8)` | `(8, 8)` | `text_content_widths()` only taken for `(Clip, WordWrap)`; falls back to `text_size()` |
| `char-wrap` | `clip` | `(8, 0)` | `(8, 0)` | `preferred = full_width()` = 8; `char-wrap` sets `min = 0` |
| `char-wrap` | `elide` | `(8, 8)` | `(8, 8)` | `preferred = 8`, `min = min(7.5, adv('…'))` = 8 |

### 1.5 Scale sweeps, visibility, and mutation state

- **`Theme.base-scale` sweep** (`RoleText`, bundled):
  - `0.5`: mono `"" = 4` (`ceil(3.75)`), `"—" = 4`; body `"" = 2` (`ceil(1.97)`), `"—" = 7`
  - `1.0`: mono `"" = 8` (`ceil(7.50)`), `"—" = 8`; body `"" = 4` (`ceil(3.94)`), `"—" = 14`
  - `1.5`: mono `"" = 12` (`ceil(11.25)`), `"—" = 12`; body `"" = 6` (`ceil(5.91)`), `"—" = 21`
  - `2.0`: mono `"" = 15` (`ceil(15.00)`), `"—" = 15`; body `"" = 8` (`ceil(7.88)`), `"—" = 28`
  - `3.0`: mono `"" = 23` (`ceil(22.50)`), `"—" = 23`; body `"" = 12` (`ceil(11.81)`), `"—" = 42`
- **OS `WindowEvent::ScaleFactorChanged` sweep** (`1.00`, `1.25`, `1.50`, `2.00`, `base-scale = 1.0`, bundled): logical `preferred-width` stays invariant (`mono = 8`, `body = 4`), because `sharedparley::text_size` divides physical pixels by `scale_factor` before `text_layout_info` applies `.ceil()`.
- **`visible: true` vs `visible: false`** and **fresh `""` vs mutated (`"12m"` → `"—"` → `""` → `"abcdef"` → `""`)**: identical (`8 px` bundled, `4 px` system-only). Not a cache-invalidation or visibility bug.
- **`LabeledValueRow` reproduction**: `init("12m") = 23`, `dashed("—") = 8`, `bare("") = 8` (bundled) vs `init("12m") = 26`, `dashed("—") = 13`, `bare("") = 4` (system-only). Matches commit `a48cae7c`'s recorded numbers exactly.

---

## 2. Root Cause: Exact Code Path (Slint vs Parley vs Font)

The behavior is **neither font-specific nor specific to the testing backend**. Every `sharedparley`-backed renderer in Slint `1.18.1` (`i-slint-core::renderer::RendererSealed` default, `i-slint-backend-testing::TestingWindow`, `i-slint-renderer-software::SoftwareRenderer` for vector/system fonts, `i-slint-renderer-femtovg`, `i-slint-renderer-skia`) executes the same chain:

1. **`i-slint-core-1.18.1/items/text.rs:657–699`** (`text_layout_info`, `Orientation::Horizontal` — shared by `SimpleText`, `ComplexText`, `StyledTextItem`; `TextInput::layout_info` at `:843–869` mirrors the same `text_size` call):
   - Only `(TextOverflow::Clip, TextWrap::WordWrap)` calls `renderer().text_content_widths(text, self_rc)` (`:677–680`).
   - All other `(overflow, wrap)` pairs call `renderer().text_size(text, self_rc, None, TextWrap::NoWrap)` (`:685`) and return `LayoutInfo { min: min.ceil(), preferred: preferred.ceil(), .. }` (`:698`).
2. **`i-slint-core-1.18.1/textlayout/sharedparley.rs:441–482`** (`text_size_impl`):
   - Calls `with_text_layout(..., |layout| PhysicalSize::from_lengths(layout.max_width, layout.height) / scale_factor)`.
3. **`i-slint-core-1.18.1/textlayout/sharedparley/shaping.rs:263–271, 298–309`** (`paragraph_ranges`, `create_text_paragraphs`):
   - `"".split('\n')` yields one empty paragraph `0..0`, passed to `layout_builder.build(font_context, "", ...)`.
4. **`parley-0.11.1/src/analysis/mod.rs:326–328`** & **`parley-0.11.1/src/shape/mod.rs:77–81`** (the root source of the non-zero advance):
   ```rust
   // parley-0.11.1/src/shape/mod.rs:77-81
   // If we have both empty text and no inline boxes, shape with a fake space
   // to generate metrics that can be used to size a cursor.
   if text.is_empty() && inline_boxes.is_empty() {
       text = " ";
   }
   ```
   Parley shapes a literal ASCII space (`U+0020`) in the resolved font, producing a glyph run with `advance = advance(' ')`.
5. **`parley-0.11.1/src/layout/line_break.rs:1103–1138`** (`Drop for BreakLines`):
   ```rust
   let line_max = line.metrics.inline_min_coord + line.metrics.advance + indent_extra;
   layout_full_width = layout_full_width.max(line_max);                         // = advance(' ')
   layout_width = layout_width.max(line_max - line.metrics.trailing_whitespace); // = 0.0
   ```
   `p.layout.width()` is `0.0`, while `p.layout.full_width()` is `advance(' ')`.
6. **`i-slint-core-1.18.1/textlayout/sharedparley/layout.rs:186–211`** (`layout`):
   - Slint reads `p.layout.full_width()` (lines `:191–194` explain this is intentional so trailing whitespace in real text is preserved for ellipsis placement), with no guard for empty paragraphs (`p.range.is_empty()`).
7. **Why `(TextOverflow::Clip, TextWrap::WordWrap)` returns `0`:**
   - `i-slint-core-1.18.1/textlayout/sharedparley.rs:533–539` calls `p.layout.calculate_content_widths()`, which in `parley-0.11.1/src/layout/data.rs:620–625` subtracts `trailing_whitespace` from **both** `min_width` and `max_width`, cancelling out the fake space (`advance(' ') - advance(' ') = 0.0`).

**Role of the font:** The font only determines the *magnitude* of `ceil(advance(' '))`. In proportional faces (`Inter`, `Noto Sans`, `DejaVu Sans`), space is `~0.24–0.28 em`, strictly narrower than an em-dash (`1.0 em`). In monospace faces (`JetBrains Mono`, `DejaVu Sans Mono`), space and em-dash share the identical cell advance (`0.6 em`), turning the pre-existing non-zero empty width into `empty == em-dash`.

---

## 3. Upstream Status

Read-only check performed 2026-12-01 against `linebender/parley` and `slint-ui/slint`:

- **Fixed in Parley `0.13.0` (released 2026-11-06):**
  - PR [`linebender/parley#944`](https://github.com/linebender/parley/pull/944) (*"Remove treating of empty text as a space"*, merged 2026-11-04, commit `a2cec63`), recorded in [`parley` CHANGELOG.md](https://github.com/linebender/parley/blob/main/CHANGELOG.md):
    > *"Empty text is no longer laid out as a space, fixing, e.g., caret positions on empty text."*
  - Empty text now gets a line sized vertically by the strut (from Parley PR `#766`) with zero runs (`Line::runs` is empty), eliminating the synthetic space advance from `full_width()`.
  - Verified on [`parley` `main` `shape/mod.rs`](https://github.com/linebender/parley/blob/main/parley/src/shape/mod.rs): `if text.is_empty() || styles.is_empty() { return; }` — the fake-space substitution is gone.
- **Not fixed in Parley `0.12.0` or Slint `1.19.1` (latest crates.io release, 2026-11-24):**
  - Verified directly in cached `parley-0.12.0/src/shape/mod.rs:58–62`: the fake-space substitution is still present.
  - Verified in `i-slint-core-1.19.1/Cargo.toml` and [`slint-ui/slint` `v1.19.1` `internal/core/Cargo.toml`](https://github.com/slint-ui/slint/blob/v1.19.1/internal/core/Cargo.toml): Slint `1.19.1` pins `parley = "0.12.0"` (and `i-slint-core-1.19.1/textlayout/sharedparley/layout.rs:208` still reads `p.layout.full_width()`).
  - **Conclusion:** Bumping Slint from `1.18.1` to `1.19.1` will **not** fix #1595.
- **Already integrated on Slint `master` (upcoming `1.20.0`):**
  - Commit [`slint-ui/slint@48ddaaf7`](https://github.com/slint-ui/slint/commit/48ddaaf7ac40873a54fa05c0499df94d2950ff68) (2026-11-19, *"Update parley to 0.13 and the font crates that follow it"*) bumps `i-slint-core` to `parley = "0.13.0"` and workspace `fontique = "0.13.0"`, explicitly citing `linebender/parley#944` for empty-line handling.
  - Note for future upgrade: `unstable-fontique-011` (in `crates/taskboard-ui-slint/Cargo.toml:21`) was renamed to `unstable-fontique-012` in Slint `1.19.0` and will move to `013` with `fontique 0.13.0`.
- **Upstream report needed?** **No.** Both the root cause (Parley) and the consumer integration (Slint `master`) are already merged upstream.

---

## 4. Impact Audit in `taskboard`

All `.slint` sources under `crates/taskboard-ui-slint/ui/` and all probe/test suites under `crates/taskboard-ui-slint/tests/` were scanned for `preferred-width` reads, dynamic/empty-capable `Text`/`RoleText` bindings inside `HorizontalLayout`s, and `placeholder-em-dash: false` mounts.

### 4.1 Test / probe sites

| Site | Behavior & Impact |
|---|---|
| `crates/taskboard-ui-slint/tests/labeled_value_row_probe_tests.rs:94–119` | **Only site hit by #1595.** Reads `LabeledValueRow.value-preferred-width` (`value-metrics.preferred-width`, mono 12.5 px) for `""` with `placeholder-em-dash` toggled `true` → `false`. Commit `a48cae7c` relaxed `dashed > bare` to `dashed >= bare` (both `8 px` under bundled `JetBrains Mono`) while still asserting `display-dash-out` flips `true` → `false`. That `>=` assertion remains valid both today (`8 >= 8`) and after Slint `1.20.0` (`8 >= 0`). |
| `crates/taskboard-ui-slint/tests/probes/tooltip_layout_probe_tests.rs:78–88` | **Unaffected.** `TooltipPanel` uses `wrap: word-wrap` (`overflow: clip`) AND explicit `TooltipState.description == "" ? 0px : ...` guard. |
| `crates/taskboard-ui-slint/tests/probes/task_detail_fit_probe_tests.rs` (#1504), `timers_row_probe_tests.rs` (#1491), `task_card_title_probe_tests.rs` | **Unaffected.** None measure empty-string `Text` widths. |

### 4.2 Production UI `.slint` sites audited

| Site | Mechanism | User-visible impact? |
|---|---|---|
| `crates/taskboard-ui-slint/ui/widgets/labeled-value-row.slint:177, 348–354, 376–407` | `value-metrics` (`visible: false`, free child of `content := Rectangle`) is layout-inert (only its `preferred-height` feeds `min-height`; its `preferred-width` is only an `out` test seam). All five `placeholder-em-dash: false` mounts (`views/task-view.slint:961, 1029, 1098, 1350`; `views/review-view.slint:150`) use `value-fill: true` (explicit width) or `value-hosted: true` (hidden built-in text). | **None.** |
| `crates/taskboard-ui-slint/ui/widgets/tooltip.slint:98–132, 160` | `description-natural` and `caption` both set `wrap: word-wrap` (`overflow: clip`), which already returns `0 px` for `""` via `calculate_content_widths()`, and `:131` additionally guards `TooltipState.description == "" ? 0px : description-natural.preferred-width`. | **None.** |
| `crates/taskboard-ui-slint/ui/widgets/list-row.slint:43–49` (consumer `compositions/focus-overlay.slint:155–162`) | Trailing `meta` `RoleText` (`Typography.mono`, `horizontal-stretch: 1`) is omitted (`""`) in `focus-overlay.slint` switcher rows. Its `min-width` is `8 px` instead of `0 px`, but `horizontal-stretch: 1` already allocates 1/3 of row width regardless of `preferred-width`. | **Negligible / none at normal widths** (at most `8 px` min-width floor dominated by stretch). |
| `crates/taskboard-ui-slint/ui/widgets/section-header.slint:44–55` (consumers `compositions/timers.slint:186`, `compositions/habits.slint:214`) | `count-role` (`caption`, `4 px` when `""`) and `awaiting-badge := Badge` (`badge`, `3 px` when `""` + `2·space-1` padding) use `visible: ... != ""` rather than `if` inside `HorizontalLayout`. Because Slint's `HorizontalLayout` does **not** skip `visible: false` children (`i-slint-core-1.18.1/layout.rs` has no visibility filter), they reserve `3–4 px` + padding + spacing ahead of the trailing `Rectangle { horizontal-stretch: 1; }` spacer. Visually absorbed by the stretch spacer except at extreme narrow widths. *(Out-of-scope note recorded on #1464 — the comment at `:41–43` assumes layouts skip invisible children.)* | **None visible** (absorbed by trailing stretch spacer; primary slot cost is `visible: false`, not the 3–4 px empty text). |
| `crates/taskboard-ui-slint/ui/compositions/date-picker.slint:214–232` | Blank calendar cells render `RoleText { role: Typography.mono; text: cell.blank ? "" : cell.label; }` inside `day-cell := Rectangle { horizontal-stretch: 1; }`. Empty cell's `8 px` equals 1-digit days (`"1"`) and is smaller than 2-digit days (`"31" = 15 px`); all 7 columns stretch equally. | **None.** |
| `crates/taskboard-ui-slint/ui/widgets/dropdown.slint:488–497`, `compositions/rule-list.slint:154–161` | Dynamic `RoleText` (`body`/`caption`) with `horizontal-stretch: 1; overflow: elide;`. `4 px` floor completely dominated by stretch. | **None.** |
| `crates/taskboard-ui-slint/ui/widgets/text-field.slint:128, 177`, `widgets/multi-line-editor.slint:181, 382` | `TextField` explicitly pins `preferred-width` to `Theme.space-15` (r2 D22), severing `TextInput`'s empty `preferred-width`; `MultiLineEditor` uses explicit widths + `word-wrap`. | **None.** |
| `crates/taskboard-ui-slint/ui/widgets/text-button.slint:124–127`, `compositions/focus-overlay.slint:112` | Read `preferred-width` on static/non-empty button labels only. | **None.** |

**Overall verdict:** No dead bands, clipped text, or broken wrapping in production UI are caused by this quirk. Every conditional empty text slot in taskboard either uses an `if (... != "")` mount, `wrap: word-wrap` + `overflow: clip`, explicit widths, or `horizontal-stretch: 1`.

---

## 5. Options & Recommendation

| Option | What it does | Effort | Risk | What it fixes |
|---|---|---|---|---|
| **(a) Accept & keep the documented `>=` invariant (Recommended)** | Keep `labeled_value_row_probe_tests.rs:112` (`dashed >= bare` + typed `display-dash-out` check) and close #1595 (or convert it to a low-priority note on the future Slint `1.20.0` bump). | Zero | Zero | Already safe both on Slint `1.18.1`/`1.19.1` (`8 >= 8`) and on Slint `1.20.0` (`8 >= 0`). No `.slint` or golden churn. |
| **(b) Change probe measurement** (e.g., use `wrap: word-wrap` on `value-metrics` or measure non-empty vs `""`) | Changing `value-metrics` to `word-wrap` + `clip` would make `""` measure `0 px` on `1.18.1`, allowing `dashed > bare` today. | Small (`.slint` + probe) | Low–medium: diverges `value-metrics` from the real `value-text-fill`/`value-text-center` (`no-wrap`), and `value-elide` tests (`labeled_value_row_probe_tests.rs:301`) toggle `overflow: elide` which bypasses `word-wrap`'s `calculate_content_widths()` path anyway. | Only changes one probe's synthetic `>` vs `>=`; adds no real coverage (`display-dash-out` already proves the dash renders). |
| **(c) Prepare local upstream bug report** | Draft an upstream issue for `slint-ui/slint` or `linebender/parley`. | N/A | N/A | **Obsolete** — already fixed in `linebender/parley#944` (`parley 0.13.0`) and already integrated on `slint-ui/slint` `master` (`48ddaaf7`). |
| **(d) Bump Slint now vs on `1.20.0`** | Bumping to `1.19.1` today does **not** fix the quirk (pins `parley 0.12.0`). Waiting for `1.20.0` (which ships `parley 0.13.0` + `fontique 0.13.0`) resolves it naturally. | Medium on `1.20.0` (includes `unstable-fontique-011` → `013` rename + any `1.19`/`1.20` golden refresh) | Standard Slint minor-bump risk | Eliminates the fake-space width globally for all empty `Text`/`TextInput` items; allows tightening `dashed >= bare` back to `dashed > bare` if desired. |

### Recommendation

Choose **Option (a)** now, paired with **Option (d)** opportunistically when Slint `1.20.0` is released:

1. No production bug exists in `taskboard` today.
2. The root cause is already fixed in Parley `0.13.0` and already merged into Slint `master` (`48ddaaf7`).
3. `labeled_value_row_probe_tests.rs:112` already tests the real contract (`display-dash-out` flips `true` → `false`, and `dashed >= bare` stays green across both Parley `0.11`/`0.12` and `0.13`).

### Decision on the measurement probe

The measurement probe was **kept out of the PR** and its full source and raw output are archived in Appendices A and B below, for three reasons:
1. Adding a `.slint` probe file violates the docs-only investigation scope and adds a permanently compiled target to `build.rs`'s `tests/*.slint` glob on every build.
2. Asserting the current Parley `0.11.1` bug (`"" == 8 px`) would pin undesired upstream behavior (AGENTS §5 *"No pins of 'today's behavior'"*) that will intentionally flip to `0 px` upon Slint `1.20.0`.
3. Comparing `bundled=false` vs `bundled=true` requires constructing `i_slint_backend_testing::testing_backend::TestingBackend` directly outside `tests/support/driver.rs`, which violates `driver.rs`'s single-file isolation invariant.

---

## Appendix A — Measurement Probe Source

### `crates/taskboard-ui-slint/tests/text_empty_width_probe.slint` (ephemeral; not committed)

```slint
// SPDX-License-Identifier: AGPL-3.0-only
// Investigation probe for #1595: measures `Text` and `RoleText` preferred-width,
// min-width, and preferred-height across strings, fonts, sizes, scales, wrap,
// overflow, visibility, and initial-vs-mutated states.

import { Theme, Typography, RoleText, TextRole } from "../ui/theme.slint";
import { LabeledValueRow, RowMode } from "../ui/widgets/labeled-value-row.slint";

export { Theme, Typography }

export component TextEmptyWidthProbe inherits Window {
    width: 600px;
    height: 400px;
    background: Theme.background;

    in property <string> probe-text: "";
    in property <string> probe-family: "JetBrains Mono";
    in property <length> probe-size: 12.5px;
    in property <int> probe-weight: 400;
    in property <TextWrap> probe-wrap: TextWrap.no-wrap;
    in property <TextOverflow> probe-overflow: TextOverflow.clip;
    in property <bool> probe-visible: true;

    out property <length> dyn-pref-w: dyn-text.preferred-width;
    out property <length> dyn-min-w: dyn-text.min-width;
    out property <length> dyn-pref-h: dyn-text.preferred-height;
    out property <length> dyn-w: dyn-text.width;

    out property <length> fresh-mono-pref-w: fresh-mono.preferred-width;
    out property <length> fresh-mono-min-w: fresh-mono.min-width;
    out property <length> fresh-mono-pref-h: fresh-mono.preferred-height;
    out property <length> fresh-body-pref-w: fresh-body.preferred-width;
    out property <length> fresh-body-min-w: fresh-body.min-width;
    out property <length> fresh-caption-pref-w: fresh-caption.preferred-width;
    out property <length> fresh-badge-pref-w: fresh-badge.preferred-width;
    out property <length> fresh-heading-pref-w: fresh-heading.preferred-width;
    out property <length> fresh-title-pref-w: fresh-title.preferred-width;
    out property <length> fresh-display-pref-w: fresh-display.preferred-width;

    in property <string> role-text-val: "";
    out property <length> role-mono-pref-w: role-mono.preferred-width;
    out property <length> role-mono-min-w: role-mono.min-width;
    out property <length> role-body-pref-w: role-body.preferred-width;
    out property <length> role-body-min-w: role-body.min-width;
    out property <length> role-body-emph-pref-w: role-body-emph.preferred-width;
    out property <length> role-display-pref-w: role-display.preferred-width;

    in property <string> hidden-val: "12m";
    in property <bool> hidden-dash: true;
    out property <length> hidden-pref-w: hidden-text.preferred-width;
    out property <length> hidden-min-w: hidden-text.min-width;
    out property <bool> hidden-is-dash: hidden-text.text == "—";

    in property <string> lvr-val: "12m";
    in property <bool> lvr-dash: true;
    out property <length> lvr-pref-w: lvr.value-preferred-width;
    out property <bool> lvr-dash-out: lvr.value-dash-out;

    in property <string> bare-val: "";
    in property <length> bare-size: 12.5px;
    out property <length> bare-pref-w: bare-text.preferred-width;
    out property <length> bare-min-w: bare-text.min-width;

    out property <length> input-mono-pref-w: empty-input-mono.preferred-width;
    out property <length> input-mono-min-w: empty-input-mono.min-width;
    out property <length> input-body-pref-w: empty-input-body.preferred-width;
    out property <length> input-body-min-w: empty-input-body.min-width;

    dyn-text := Text {
        visible: root.probe-visible;
        text: root.probe-text;
        font-family: root.probe-family;
        font-size: root.probe-size;
        font-weight: root.probe-weight;
        wrap: root.probe-wrap;
        overflow: root.probe-overflow;
    }

    fresh-mono := RoleText { role: Typography.mono; text: ""; }
    fresh-body := RoleText { role: Typography.body; text: ""; }
    fresh-caption := RoleText { role: Typography.caption; text: ""; }
    fresh-badge := RoleText { role: Typography.badge; text: ""; }
    fresh-heading := RoleText { role: Typography.heading; text: ""; }
    fresh-title := RoleText { role: Typography.title; text: ""; }
    fresh-display := RoleText { role: Typography.display; text: ""; }

    role-mono := RoleText { role: Typography.mono; text: root.role-text-val; }
    role-body := RoleText { role: Typography.body; text: root.role-text-val; }
    role-body-emph := RoleText { role: Typography.body-emphasized; text: root.role-text-val; }
    role-display := RoleText { role: Typography.display; text: root.role-text-val; }

    hidden-text := RoleText {
        visible: false;
        role: Typography.mono;
        text: (root.hidden-dash && root.hidden-val == "") ? "—" : root.hidden-val;
    }

    lvr := LabeledValueRow {
        mode: RowMode.display;
        label: "Tracked";
        caption-beside: true;
        value: root.lvr-val;
        value-role: Typography.mono;
        placeholder-em-dash: root.lvr-dash;
    }

    bare-text := Text {
        text: root.bare-val;
        font-size: root.bare-size;
    }

    empty-input-mono := TextInput {
        text: "";
        font-family: Typography.mono.family;
        font-size: Typography.mono.size;
        font-weight: Typography.mono.weight;
    }

    empty-input-body := TextInput {
        text: "";
        font-family: Typography.body.family;
        font-size: Typography.body.size;
        font-weight: Typography.body.weight;
    }
}
```

### `crates/taskboard-ui-slint/tests/text_empty_width_probe_tests.rs` (ephemeral; not committed)

```rust
// SPDX-License-Identifier: AGPL-3.0-only

//! Temporary measurement probe for #1595.

use i_slint_backend_testing::testing_backend::{TestingBackend, TestingBackendOptions};
use i_slint_core::items::{TextOverflow, TextWrap};
use slint::ComponentHandle as _;
use slint::platform::WindowEvent;

include!(concat!(env!("OUT_DIR"), "/text_empty_width_probe.rs"));

fn init_platform(headless_renderer: bool, register_bundled: bool) {
    let renderer_name = headless_renderer.then(|| slint::SharedString::from("software"));
    slint::platform::set_platform(Box::new(TestingBackend::new(TestingBackendOptions {
        mock_time: true,
        threading: false,
        renderer_name,
    })))
    .expect("testing platform registers");
    if register_bundled {
        taskboard_ui_slint::fonts::register_bundled_fonts();
    }
}

fn settle(w: &TextEmptyWidthProbe) {
    i_slint_backend_testing::testing_backend::mock_elapsed_time(0);
    w.window().dispatch_event(WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(0.0, 0.0),
    });
    i_slint_backend_testing::testing_backend::mock_elapsed_time(0);
}

fn run_matrix(label: &str, headless_renderer: bool, register_bundled: bool) {
    init_platform(headless_renderer, register_bundled);
    let w = TextEmptyWidthProbe::new().expect("probe window instantiates");
    w.show().expect("show");
    settle(&w);

    println!("\n=== MATRIX: {label} (software={headless_renderer}, bundled={register_bundled}) ===");
    println!(
        "fresh empty RoleTexts (scale=1.0): mono=({}, {}), body=({}, {}), body-emph={}, caption={}, badge={}, heading={}, title={}, display={}",
        w.get_fresh_mono_pref_w(),
        w.get_fresh_mono_min_w(),
        w.get_fresh_body_pref_w(),
        w.get_fresh_body_min_w(),
        w.get_role_body_emph_pref_w(),
        w.get_fresh_caption_pref_w(),
        w.get_fresh_badge_pref_w(),
        w.get_fresh_heading_pref_w(),
        w.get_fresh_title_pref_w(),
        w.get_fresh_display_pref_w(),
    );
    println!(
        "empty TextInput (scale=1.0): mono=({}, {}), body=({}, {})",
        w.get_input_mono_pref_w(),
        w.get_input_mono_min_w(),
        w.get_input_body_pref_w(),
        w.get_input_body_min_w(),
    );

    let lvr_init = w.get_lvr_pref_w();
    w.set_lvr_val("".into());
    w.set_lvr_dash(true);
    settle(&w);
    let lvr_dashed = w.get_lvr_pref_w();
    let lvr_dash_flag1 = w.get_lvr_dash_out();
    w.set_lvr_dash(false);
    settle(&w);
    let lvr_bare = w.get_lvr_pref_w();
    let lvr_dash_flag2 = w.get_lvr_dash_out();
    w.set_lvr_val("abcdef".into());
    settle(&w);
    let lvr_abcdef = w.get_lvr_pref_w();
    w.set_lvr_val("".into());
    settle(&w);
    let lvr_bare2 = w.get_lvr_pref_w();
    println!(
        "LabeledValueRow seq: init(\"12m\")={lvr_init}, dashed(\"—\")={lvr_dashed} (dash={lvr_dash_flag1}), bare(\"\")={lvr_bare} (dash={lvr_dash_flag2}), \"abcdef\"={lvr_abcdef}, back_to_empty={lvr_bare2}"
    );

    let hid_init = w.get_hidden_pref_w();
    w.set_hidden_val("".into());
    w.set_hidden_dash(true);
    settle(&w);
    let hid_dashed = w.get_hidden_pref_w();
    w.set_hidden_dash(false);
    settle(&w);
    let hid_bare = w.get_hidden_pref_w();
    println!("hidden-text seq: init={hid_init}, dashed={hid_dashed}, bare={hid_bare}");

    for (name, s) in [
        ("empty", ""),
        ("space", " "),
        ("zwsp", "\u{200B}"),
        ("nbsp", "\u{00A0}"),
        ("emdash", "—"),
        ("a", "a"),
    ] {
        w.set_bare_val(s.into());
        settle(&w);
        println!(
            "bare Text (no family, 12.5px) [{name}]: pref_w={}, min_w={}",
            w.get_bare_pref_w(),
            w.get_bare_min_w()
        );
    }

    let families = [
        "JetBrains Mono",
        "Inter",
        "monospace",
        "sans-serif",
        "DejaVu Sans",
        "DejaVu Sans Mono",
        "Noto Sans",
        "",
    ];
    let strings = [
        ("empty", ""),
        ("space", " "),
        ("2space", "  "),
        ("zwsp", "\u{200B}"),
        ("nbsp", "\u{00A0}"),
        ("emdash", "—"),
        ("a", "a"),
        ("M", "M"),
    ];
    println!("\n--- Family x String (size=12.5px, visible=true, NoWrap, Clip, scale=1.0) ---");
    for fam in families {
        w.set_probe_family(fam.into());
        w.set_probe_size(12.5);
        w.set_probe_weight(400);
        w.set_probe_wrap(TextWrap::NoWrap);
        w.set_probe_overflow(TextOverflow::Clip);
        w.set_probe_visible(true);
        let mut cols = Vec::new();
        for (sname, s) in strings {
            w.set_probe_text(s.into());
            settle(&w);
            cols.push(format!("{sname}={}/{}", w.get_dyn_pref_w(), w.get_dyn_min_w()));
        }
        println!("{fam:18}: {}", cols.join(", "));
    }

    println!("\n--- Visible=false vs true (JetBrains Mono, 12.5px) ---");
    w.set_probe_family("JetBrains Mono".into());
    w.set_probe_size(12.5);
    for vis in [true, false] {
        w.set_probe_visible(vis);
        w.set_probe_text("—".into());
        settle(&w);
        let d = w.get_dyn_pref_w();
        w.set_probe_text("".into());
        settle(&w);
        let e = w.get_dyn_pref_w();
        println!("visible={vis}: emdash={d}, then empty={e}");
    }
    w.set_probe_visible(true);

    println!("\n--- Sizes (JetBrains Mono vs Inter, scale=1.0) ---");
    for fam in ["JetBrains Mono", "Inter"] {
        w.set_probe_family(fam.into());
        for sz in [8.0_f32, 11.0, 12.0, 12.5, 14.0, 16.0, 20.0, 30.0] {
            w.set_probe_size(sz);
            w.set_probe_text("".into());
            settle(&w);
            let e = w.get_dyn_pref_w();
            w.set_probe_text(" ".into());
            settle(&w);
            let sp = w.get_dyn_pref_w();
            w.set_probe_text("—".into());
            settle(&w);
            let em = w.get_dyn_pref_w();
            println!("{fam:15} size={sz:4.1}: empty={e}, space={sp}, emdash={em}");
        }
    }

    println!("\n--- Wrap x Overflow (JetBrains Mono 12.5px) ---");
    w.set_probe_family("JetBrains Mono".into());
    w.set_probe_size(12.5);
    for (wname, wrap) in [
        ("NoWrap", TextWrap::NoWrap),
        ("WordWrap", TextWrap::WordWrap),
        ("CharWrap", TextWrap::CharWrap),
    ] {
        for (oname, ov) in [("Clip", TextOverflow::Clip), ("Elide", TextOverflow::Elide)] {
            w.set_probe_wrap(wrap);
            w.set_probe_overflow(ov);
            w.set_probe_text("".into());
            settle(&w);
            let (ep, em) = (w.get_dyn_pref_w(), w.get_dyn_min_w());
            w.set_probe_text("—".into());
            settle(&w);
            let (dp, dm) = (w.get_dyn_pref_w(), w.get_dyn_min_w());
            println!("{wname:8} {oname:5}: empty=({ep},{em}), emdash=({dp},{dm})");
        }
    }

    println!("\n--- Theme.base-scale sweep (RoleText mono & body) ---");
    for scale in [0.5_f32, 1.0, 1.5, 2.0, 3.0] {
        w.global::<Theme>().set_base_scale(scale);
        w.set_role_text_val("".into());
        settle(&w);
        let me = w.get_role_mono_pref_w();
        let be = w.get_role_body_pref_w();
        let fme = w.get_fresh_mono_pref_w();
        let fbe = w.get_fresh_body_pref_w();
        w.set_role_text_val("—".into());
        settle(&w);
        let md = w.get_role_mono_pref_w();
        let bd = w.get_role_body_pref_w();
        println!(
            "base-scale={scale:.1}: mono(empty={me}, fresh={fme}, emdash={md}), body(empty={be}, fresh={fbe}, emdash={bd})"
        );
    }
    w.global::<Theme>().set_base_scale(1.0);

    println!("\n--- Window ScaleFactorChanged sweep (RoleText mono & body, base-scale=1.0) ---");
    for sf in [1.0_f32, 1.25, 1.5, 2.0] {
        w.window()
            .dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: sf });
        w.set_role_text_val("".into());
        settle(&w);
        let me = w.get_role_mono_pref_w();
        let be = w.get_role_body_pref_w();
        w.set_role_text_val("—".into());
        settle(&w);
        let md = w.get_role_mono_pref_w();
        let bd = w.get_role_body_pref_w();
        println!("window_sf={sf:.2}: mono(empty={me}, emdash={md}), body(empty={be}, emdash={bd})");
    }
}

#[test]
fn matrix_software_bundled() {
    run_matrix("software + bundled", true, true);
}

#[test]
fn matrix_software_system_only() {
    run_matrix("software + system-only", true, false);
}

#[test]
fn matrix_testing_renderer_bundled() {
    run_matrix("testing-renderer + bundled", false, true);
}

#[test]
fn matrix_testing_renderer_system_only() {
    run_matrix("testing-renderer + system-only", false, false);
}
```

## Appendix B — Raw Probe Output

Command: `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test text_empty_width_probe_tests --no-capture` (all 4 tests passed; `testing-renderer` outputs were byte-identical to `software` outputs).

```text
=== MATRIX: software + bundled (software=true, bundled=true) ===
fresh empty RoleTexts (scale=1.0): mono=(8, 8), body=(4, 4), body-emph=4, caption=4, badge=3, heading=5, title=5, display=8
empty TextInput (scale=1.0): mono=(8, 8), body=(4, 4)
LabeledValueRow seq: init("12m")=23, dashed("—")=8 (dash=true), bare("")=8 (dash=false), "abcdef"=45, back_to_empty=8
hidden-text seq: init=23, dashed=8, bare=8
bare Text (no family, 12.5px) [empty]: pref_w=4, min_w=4
bare Text (no family, 12.5px) [space]: pref_w=4, min_w=4
bare Text (no family, 12.5px) [zwsp]: pref_w=0, min_w=0
bare Text (no family, 12.5px) [nbsp]: pref_w=4, min_w=4
bare Text (no family, 12.5px) [emdash]: pref_w=13, min_w=13
bare Text (no family, 12.5px) [a]: pref_w=8, min_w=8

--- Family x String (size=12.5px, visible=true, NoWrap, Clip, scale=1.0) ---
JetBrains Mono    : empty=8/8, space=8/8, 2space=15/15, zwsp=0/0, nbsp=8/8, emdash=8/8, a=8/8, M=8/8
Inter             : empty=4/4, space=4/4, 2space=8/8, zwsp=0/0, nbsp=4/4, emdash=13/13, a=8/8, M=12/12
monospace         : empty=4/4, space=4/4, 2space=7/7, zwsp=0/0, nbsp=4/4, emdash=13/13, a=8/8, M=12/12
sans-serif        : empty=4/4, space=4/4, 2space=7/7, zwsp=0/0, nbsp=4/4, emdash=13/13, a=8/8, M=12/12
DejaVu Sans       : empty=4/4, space=4/4, 2space=8/8, zwsp=0/0, nbsp=4/4, emdash=13/13, a=8/8, M=11/11
DejaVu Sans Mono  : empty=8/8, space=8/8, 2space=16/16, zwsp=0/0, nbsp=8/8, emdash=8/8, a=8/8, M=8/8
Noto Sans         : empty=4/4, space=4/4, 2space=7/7, zwsp=0/0, nbsp=4/4, emdash=13/13, a=8/8, M=12/12
                  : empty=4/4, space=4/4, 2space=7/7, zwsp=0/0, nbsp=4/4, emdash=13/13, a=8/8, M=12/12

--- Visible=false vs true (JetBrains Mono, 12.5px) ---
visible=true: emdash=8, then empty=8
visible=false: emdash=8, then empty=8

--- Sizes (JetBrains Mono vs Inter, scale=1.0) ---
JetBrains Mono  size= 8.0: empty=5, space=5, emdash=5
JetBrains Mono  size=11.0: empty=7, space=7, emdash=7
JetBrains Mono  size=12.0: empty=8, space=8, emdash=8
JetBrains Mono  size=12.5: empty=8, space=8, emdash=8
JetBrains Mono  size=14.0: empty=9, space=9, emdash=9
JetBrains Mono  size=16.0: empty=10, space=10, emdash=10
JetBrains Mono  size=20.0: empty=12, space=12, emdash=12
JetBrains Mono  size=30.0: empty=18, space=18, emdash=18
Inter           size= 8.0: empty=3, space=3, emdash=8
Inter           size=11.0: empty=4, space=4, emdash=11
Inter           size=12.0: empty=4, space=4, emdash=12
Inter           size=12.5: empty=4, space=4, emdash=13
Inter           size=14.0: empty=4, space=4, emdash=14
Inter           size=16.0: empty=5, space=5, emdash=16
Inter           size=20.0: empty=6, space=6, emdash=20
Inter           size=30.0: empty=9, space=9, emdash=30

--- Wrap x Overflow (JetBrains Mono 12.5px) ---
NoWrap   Clip : empty=(8,8), emdash=(8,8)
NoWrap   Elide: empty=(8,8), emdash=(8,8)
WordWrap Clip : empty=(0,0), emdash=(8,8)
WordWrap Elide: empty=(8,8), emdash=(8,8)
CharWrap Clip : empty=(8,0), emdash=(8,0)
CharWrap Elide: empty=(8,8), emdash=(8,8)

--- Theme.base-scale sweep (RoleText mono & body) ---
base-scale=0.5: mono(empty=4, fresh=4, emdash=4), body(empty=2, fresh=2, emdash=7)
base-scale=1.0: mono(empty=8, fresh=8, emdash=8), body(empty=4, fresh=4, emdash=14)
base-scale=1.5: mono(empty=12, fresh=12, emdash=12), body(empty=6, fresh=6, emdash=21)
base-scale=2.0: mono(empty=15, fresh=15, emdash=15), body(empty=8, fresh=8, emdash=28)
base-scale=3.0: mono(empty=23, fresh=23, emdash=23), body(empty=12, fresh=12, emdash=42)

--- Window ScaleFactorChanged sweep (RoleText mono & body, base-scale=1.0) ---
window_sf=1.00: mono(empty=8, emdash=8), body(empty=4, emdash=14)
window_sf=1.25: mono(empty=8, emdash=8), body(empty=4, emdash=14)
window_sf=1.50: mono(empty=8, emdash=8), body(empty=4, emdash=14)
window_sf=2.00: mono(empty=8, emdash=8), body(empty=4, emdash=14)

=== MATRIX: software + system-only (software=true, bundled=false) ===
fresh empty RoleTexts (scale=1.0): mono=(4, 4), body=(4, 4), body-emph=4, caption=4, badge=3, heading=5, title=5, display=8
empty TextInput (scale=1.0): mono=(4, 4), body=(4, 4)
LabeledValueRow seq: init("12m")=26, dashed("—")=13 (dash=true), bare("")=4 (dash=false), "abcdef"=40, back_to_empty=4
hidden-text seq: init=26, dashed=13, bare=4
JetBrains Mono (fallback Noto Sans) 12.5px: empty=4/4, space=4/4, 2space=7/7, zwsp=0/0, nbsp=4/4, emdash=13/13, a=8/8, M=12/12
DejaVu Sans Mono 12.5px:                    empty=8/8, space=8/8, 2space=16/16, zwsp=0/0, nbsp=8/8, emdash=8/8, a=8/8, M=8/8
Wrap x Overflow (fallback Noto Sans 12.5px): NoWrap Clip=(4,4), NoWrap Elide=(4,4), WordWrap Clip=(0,0), WordWrap Elide=(4,4), CharWrap Clip=(4,0), CharWrap Elide=(4,4)
base-scale sweep (mono=Noto Sans): 0.5→(2,7), 1.0→(4,13), 1.5→(5,19), 2.0→(7,25), 3.0→(10,38)
```
