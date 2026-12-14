# M3b Light-Palette Q1 Contrast Debt — Attribution & Step 2a Report (#1674, chunk M3b-2)

- **Date**: 2026-12-13
- **Branch**: `test/ui-m3b-light-palette-contrast` (base `origin/main` @ `f0679099`)
- **Plan**: `.artifacts/plans/2026-12-04-m3b-light-palette-contrast-plan.md`
- **Issue**: `#1674`
- **Scope landed in this pass**: **Step 1** (complete attribution settling U-1 and U-2 over the live 108-golden corpus) and **Step 2a** (surgical Q1 sampler corrections + 9 regression pins in `scripts/layout_review.py`). Zero Rust, Slint, palette, or golden PNG files were touched; **Step 2b** remains gated on operator sign-off of the remediation table in §4.

## 1. Headline Counts (Before / After Step 2a)

Run against `crates/taskboard-ui-slint/tests/goldens/` at `origin/main` @ `f0679099` (**108 goldens**; the earlier 52-finding count on `#1674` came from the 2026-11-25 63-golden corpus before new goldens — including expanded `board-*` scales, `today-habits`, `confirm-strip-*`, `export-dialog`, `habit-history`, `status-panel`, and `focus-overlay-light` updates — landed).

| Scope / Invariant | Before (`origin/main`) | After Step 2a | Delta |
|---|---:|---:|---:|
| **Q1 total (`fix-now`)** | **88** | **9** | **-79** |
| Q1 — light goldens | 34 | 0 | -34 |
| Q1 — dark goldens | 54 | 9 | -45 |
| A1 / A2 / T1 / M1 / C1 / I1 (combined) | 2501 | 2501 | 0 (byte-identical) |
| **Corpus total** | **2589** | **2510** | **-79** |

Per-class Q1 counts:

| Class | Before (Dark / Light / Total) | After (Dark / Light / Total) | Verdict |
|---|---:|---:|---|
| **C1** — Disabled `SegmentedControl` labels in `Theme.border` | 9 / 0 / **9** | 9 / 0 / **9** | **Real contrast debt (Step 2b)** |
| **C2** — Dark rounded-corner 1/255 rounding fringe (U-2) | 32 / 0 / **32** | 0 / 0 / **0** | Sampler artifact (fixed Step 2a) |
| **C3** — Solid non-text `surface-raised` container rects (`3.0` scale) | 4 / 0 / **4** | 0 / 0 / **0** | Sampler artifact (fixed Step 2a) |
| **C4** — Light-palette modal scrim (`focus-overlay-light-1.0-1000`) | 0 / 16 / **16** | 0 / 0 / **0** | Sampler artifact (fixed Step 2a) |
| **C5** — Isolated 2-px-wide single-stem glyphs (`l`/`i`, `ncomp=1`) | 9 / 8 / **17** | 0 / 0 / **0** | Sampler artifact (fixed Step 2a) |
| **C6** — Isolated 12x12 thin-stroke Lucide SVG icons (`<`, `+`, `clock`) | 0 / 10 / **10** | 0 / 0 / **0** | Sampler artifact (fixed Step 2a) |
| **Total** | **54 / 34 / 88** | **9 / 0 / 9** | **79 artifacts removed; 9/9 real findings preserved** |

## 2. Complete Per-Class Attribution (Settling U-1 and U-2)

Every one of the 88 baseline Q1 findings was mapped by zoomed crop inspection, raw pixel histogram, connected-component geometry, and `.slint` source trace:

| Class | Count | Example Golden + Rect (phys px) | Exact UI Element & `file:line` Token/Alpha Expression | Measured Ink / Bg RGB & Ratio (vs True Token Ratio) | Verdict |
|---|---:|---|---|---|---|
| **C1** | **9** (9 dark) | `settings-1.0-1000` `(702,215,32,16)` `"Stan"`, `(731,215,48,16)` `"dalone"`, `(168,505,22,15)` `"On"` (repeated in `settings-1.0-600`, `settings-1.0-1500`) | `SegmentedControl` disabled segment `RoleText` (`ui/widgets/segmented-control.slint:75-79`: `!root.enabled-at(index) -> Theme.border` on `Theme.surface`, line 53). Same disabled-label rule also lives in `TextButton` CTA (`ui/widgets/text-button.slint:106-110`: `!root.enabled && emphasis == cta -> Theme.border` on `Theme.surface`, line 79). No alpha/opacity applied. | Dark measured & true: `#7b8297` `(123,130,151)` on `#1d2028` `(29,32,40)` = **4.25:1** (< 4.5:1 AA Body). Light counterpart (`settings-light-1.0-1000` `"Standalone"`): `#6b7280` `(107,114,128)` on `#f7f8f8` `(247,248,248)` = **4.54:1** (razor-thin +0.04 margin on `surface`; **fails** on `surface-raised` 4.23:1, `surface-hover` 3.85:1, and M2c D-1 `surface-sunken` **3.75:1**). | **REAL CONTRAST DEBT (Step 2b)**. `token_tests.rs:195` tests `Theme.border` only at `MinRatio::NonText` (3.0:1), not `Body` (4.5:1). |
| **C2** (U-2) | **32** (32 dark) | `board-1.0-1000` `(0,62,10,12)`, `(150,62,12,12)` (28 rows across 14 `board-*` / `confirm-strip-*` / `labels-submenu-*` goldens); `today-habits-1.0-1000` `(10,191,12,12)` etc. (4 corners) | Rounded top corners of `BoardBar` active tab (`ui/compositions/board-bar.slint:295-298`: `border-top-*-radius: Theme.radius-medium; background: Theme.background`) and done `TaskCard` (`ui/widgets/task-card.slint:188-190`: `background: Theme.background; border-radius: Theme.radius-medium`). **Not a scrimmed golden** (`global_bg = (29,32,40)`). | Raw `(19,21,27)` on `(20,22,28)` (`local_max_dev = 1`, ratio **1.01:1**). Because `Theme.background` `(20,22,28)` sits at exact distance 12 (`== CONTENT_FLOOR`) from `global_bg` `(29,32,40)`, 1-byte premultiplied-alpha corner rounding `(19,21,27)` crosses global `CONTENT_FLOOR` (`|27-40|=13`), enters `detect_q1` as an 8x8..24x24 `ncomp=1` component, and triggers the unguarded dark scrim arm (`max <= 140`) -> recovered `(27,29,36)` on `(29,31,38)` -> **1.0:1**. | **SAMPLER ARTIFACT (U-2 settled)**. Confirmed across all 32 rows: **zero real invisible text hides among them**. |
| **C3** | **4** (4 dark) | `board-3.0-1000` `(515,22,29,44)`, `notification-3.0-1000` `(553,23,16,42)`, `today-3.0-1000` `(553,23,16,42)`; `icon-probe-3.0-392` `(102,58,96,48)` | (a) Squeezed empty `inbox-chip` `ActionChip` (`ui/compositions/toolbar.slint:94-114`, `chip-background: Theme.surface-raised`) in sub-minimum 3.0-scale 1000-px (`333` logical px) window: text elided completely, leaving an empty solid `surface-raised` rounded pill (`816/816` pixels = `(38,42,53)`). (b) `icon-probe-3.0-392`: two 44x44 `surface-raised` icon tiles (`3,846/3,872` pixels = `(38,42,53)`) carrying bright white/grey checkmarks (`(232,234,240)` / `(166,171,189)`, true contrast **12.01:1** / **6.27:1**), whose 20 glyph pixels are drowned out in the 95th percentile (`194` pixels) by the container fill. | Raw `(38,42,53)` on `(29,32,40)` (1.14:1) or `(20,22,28)` (1.26:1), both wrongly dark-scrim-unblended to 1.4:1 / 1.8:1 despite being unscrimmed canvases. | **SAMPLER ARTIFACT**. Non-text container rectangles + container fill drowning inner glyph pixels + false dark-scrim activation. |
| **C4** | **16** (16 light) | `focus-overlay-light-1.0-1000` `[0..4, 8..18]`, e.g. `(30,85,43,13)` `"Timers"`, `(38,882,23,13)` `"Idle"`, `(934,349,25,13)` | Backdrop content of `TodayView` under `Palette::LIGHT.scrim` (`palette.rs:129`, `#1a1c2280` = `(26,28,34)` @ 50% alpha; `global_bg = (136,137,140)`). **No alpha bug in UI.** | Light `#ffffff` under 50% `(26,28,34)` = `(140,141,144)` (`max = 144 > SCRIM_INK_MAX_CHANNEL = 140`), so 14 rows skipped scrim recovery completely (judged raw at 3.1–4.4:1), and 2 rows (`[4]` `bg=(131,133,137)`, `[18]` `bg=(136,137,140)`) were unblended with **dark** `SCRIM_RGB = (11,13,18)` instead of **light** `(26,28,34)`. Under true `(26,28,34)` recovery, all 16 rows measure **4.68:1–12.34:1** (100% compliant). | **SAMPLER ARTIFACT**. Missing light-scrim unblend arm in `detect_q1`. |
| **C5** | **17** (9 dark, 8 light) | Dark: `export-dialog-1.0-1000` `(339,124,6,12)` `i` of `"in 10m · at 09:30"` (`ui/compositions/timers.slint:77`, x7 modal goldens); `confirm-strip-danger-1.0-1000` `(320,73,6,13)` `l` of `"0 labels."` (`ui/widgets/confirm-strip.slint:90-92`); `status-panel-1.0-1000` `(514,731,6,15)` `l` of `"Force unlock"` (`ui/compositions/status-panel.slint:246`). Light: `settings-light-1.0-1000` `(260,170,6,15)` `l` of `"Nextcloud"`, `(748,170,6,15)` `l` of `"Standalone"`, `(170,215,6,15)` `l` of `"https://cloud.example.com"`; `task-view-light-1.0-1000` `(48,446,6,13)` `i` of `"No reminder rules to clear"` (`ui/compositions/rule-list.slint:244-249`); `today-light-1.0-1000` `(758,121,6,15)` + `today-two-column-light-1.0-1600` `(1208,121,6,15)` `l` of `"Normal"`; `focus-overlay-light-1.0-1000` `(758,121,6,15)` `l` of `"Normal"`, `(339,124,6,12)` `i` of `"in 10m"`. | Single narrow vertical stems (`l` / `i`, **2 physical px wide**, `ncomp = 1`) stranded from their parent word by `group_lines`'s non-transitive `(y0, x0)` sort (#1913). **Zero alpha in Slint** — all tokens are opaque (`text-primary`, `text-secondary`, `Semantic.danger`; plus `"Standalone"`'s `Theme.border` tracked in C1). | At 12–14 px Inter (`scale = 1.0`), a ~1.1-px stem on a fractional X coordinate splits across 2 pixel columns (~60–75% peak coverage, **zero fully-inked core pixels**). Even `Theme.text-primary` `#333333` on `#eef0f2` (true **11.06:1**) in `"Nextcloud"` / `"Normal"` drops to `(111,112,112)` = **4.35:1**; `Semantic.danger` `#eb8680` on `#14161c` (true **7.94:1**) drops to **4.49:1**; `text-secondary` `#5f6368` on `#eef0f2` (true **5.30:1**) drops to **3.68:1**. | **SAMPLER ARTIFACT (U-1 settled: Hypothesis B)**. Subpixel glyph-edge AA on 2-px-wide singleton stems (exact horizontal counterpart of `Q1_MIN_LINE_HEIGHT_PX = 8`). |
| **C6** | **10** (10 light) | `settings-light-1.0-1000` `(26,88,9,12)` `<` (`ui/views/settings-view.slint:759`); `task-view-light-1.0-1000` `(18,80,9,12)` `<` (`ui/views/task-view.slint:631/1009`), `(968,265,12,12)` `+` (`ui/views/task-view.slint:1561`); `today-light-1.0-1000` `(964,165,12,12)` green `+` (`ui/compositions/habits.slint:244`), `(918,811/847,16,16)` orange `clock` x2 (`ui/compositions/status-bar.slint:222`); same 3 in `today-two-column-light-1.0-1600`; `focus-overlay-light-1.0-1000` `(964,165,12,12)` green `+`. | `Icon` (`ui/widgets/icon.slint:95-140`, `Theme.icon-size = 12px`, `ncomp = 1`): 24x24 Lucide SVGs (`stroke-width="2"`) rasterized at 12x12 -> 1.0-px diagonal/half-pixel strokes. **Zero alpha in Slint** (opaque `colorize: Theme.text-secondary`, `Semantic.success`, `Semantic.overdue`). | No pixel reaches 100% alpha: `chevron-left` diagonal peaks at ~50% (`(172,174,177)` = **2.22:1** vs true **6.05:1**); `plus` half-pixel cross peaks at exact 75% at the 4 center pixels (`0.75*(29,111,62)+0.25*(255,255,255) = (85,147,110)` = **3.63:1** vs true **6.18:1**, neutral `(135,138,141)` = **3.47:1** vs true **6.05:1**); `clock` peaks at ~77% (`(165,112,76)` = **4.18:1** vs true **7.19:1**). Furthermore, icons are **NonText** (WCAG 1.4.11 floor 3.0:1; `layout_review.py:173` explicitly assigns icons to I1, not Q1). | **SAMPLER ARTIFACT (U-1 settled: Hypothesis B)**. Disproves the Stage-1 alpha-text hypothesis: the measured "(172,174,177)" and "(85,147,110)" colours are 50%/75% SVG raster coverage of opaque tokens, not `.with-alpha()` text. |

### Key Conclusions on U-1 and U-2

- **U-1 settled**: **Zero** of the 34 light-golden Q1 findings are alpha-blended text or `Palette::LIGHT` table defects. Every single light finding was a sampler artifact: 16 light-scrim unblend misfires (C4), 8 stranded 2-px vertical stems (C5), and 10 thin-stroke 12x12 Lucide SVG icons (C6). Across the entire 108-golden corpus, the **only** real Q1 contrast debt is **C1**: `Theme.border` (`#7b8297`, a 3.0:1 NonText token) rendered as Body text on `Theme.surface` (`#1d2028`) = **4.25:1** in disabled `SegmentedControl` segments (`settings-1.0-{600,1000,1500}`, 9 findings; and the same rule lives in disabled CTA `TextButton`s).
- **U-2 settled**: All 32 ~1.0:1 dark "scrim-recovered pair" rows are 1/255 rounded-corner rounding fringes `(19,21,27)` on unscrimmed `Theme.background` `(20,22,28)` (`local_max_dev = 1`). **Zero** real invisible text hides among them. Furthermore, fixing the unguarded dark-scrim predicate closed a **pre-existing silent false-negative bug**: previously, any dim dark grey text (`max(ink) <= 140`, e.g. `(95,100,115)` at 2.8:1) on an unscrimmed dark `Theme.surface` `(29,32,40)` canvas was falsely unblended past 4.5:1 and silently waived.

## 3. Step 2a Sampler Fixes Implemented (`scripts/layout_review.py`)

All changes are strictly scoped to `detect_q1`, `unblend_scrim`, Q1 constants, and `--self-test` — leaving `group_lines` and all non-Q1 invariants (`A1`, `A2`, `T1`, `M1`, `C1`, `I1`, `G1`–`G3`) byte-identical across the 108-golden corpus:

1. **Local-noise floor (`Q1_LOCAL_NOISE_FLOOR = 2`)**: skips regions where `max(|content - bg|) <= 2` (matches the documented `TRACK_DEV_LOW = 2` ±2/255 rounding/AA floor), eliminating C2 (U-2) without silencing even ~1.05:1 real text (`dev >= 3`).
2. **Palette-aware scrim recovery + canvas guard**:
   - Dark scrim (`SCRIM_RGB = (11,13,18)`) activates **only** when `max(global_bg) <= DARK_SCRIM_GLOBAL_BG_MAX` (`30`), `max(bg) <= DARK_SCRIM_SURFACE_MAX` (`44`), and `max(ink) <= SCRIM_INK_MAX_CHANNEL` (`140`). Closes the unscrimmed dark-grey false negative and prevents false unblending on `Theme.surface` `(29,32,40)` and `surface-raised` `(38,42,53)`.
   - Light scrim (`LIGHT_SCRIM_RGB = (26,28,34)`, `Palette::LIGHT.scrim`) activates **only** when both `global_bg` and local `bg` sit in `[115, 148]` (`50%` `#1a1c22` over light surfaces `#dfe3e8..#ffffff`) and `max(ink) <= 148`; unscrimmed modal panels (`bg >= 223`) stay verbatim. Eliminates C4 while catching any real sub-floor light text under or above the light scrim.
3. **Container-fill peel**: when `> 50%` of `content` shares one flat fill colour AND pixels exist deviating strictly farther from `bg` than `fill_dev + CONTENT_FLOOR`, peels the flat fill into `bg` and samples the inner foreground pixels against it. Fixes `icon-probe-3.0-392` (C3) and catches low-contrast glyphs inside filled tiles/chips.
4. **Multi-component text-line law (`Q1_MIN_LINE_COMPONENTS = 2`, `Q1_MIN_LINE_WIDTH_PX = 3`)**: mirrors `detect_i1:1024`'s existing boundary ("a single-component 'line' is the icon component itself — glyph-height != text"), separating grouped text lines (Q1) from NonText icons, pulsing `StatusDot`s, squeezed empty pills, and stranded 2-px vertical stems (C3/C5/C6).
5. **Regression tests**: 9 new pins added to `scripts/layout_review.py --self-test` (all **75/75** checks pass): unscrimmed dark-grey sub-floor (`max <= 140`), real `Theme.border`-on-`Theme.surface` (4.25:1) preservation, light-scrim compliant & sub-floor pairs, unscrimmed white modal panel on light-scrim canvas, U-2 1/255 local-noise guard, container-fill peel (compliant & sub-floor), and singleton icon / 2-px stem exclusion.

## 4. Proposed Step 2b Remediation Table (Gated on Operator Sign-Off)

Only **one** real contrast-debt class remains (**Class C1**: disabled labels bound to `Theme.border`):

- **Role & sites**:
  1. `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint:79` — disabled segment label (`!root.enabled-at(index)` on `Theme.surface`, line 53).
  2. `crates/taskboard-ui-slint/ui/widgets/text-button.slint:108` — disabled CTA button label (`!root.enabled && emphasis == TextButtonEmphasis.cta` on `Theme.surface`, line 79).
- **Root structural cause**: `Theme.border` is declared and tested as `MinRatio::NonText` (≥ 3.0:1, `token_tests.rs:195`), yet these two widgets bind it to Body text (≥ 4.5:1). Meanwhile, `TextButton(normal)` (`text-button.slint:108`), `IconButton` (`icon-button.slint:128`), and read-only `TextField` (`text-field.slint:206`) **already use `Theme.text-secondary`** for disabled/read-only state.
- **Critical Light-palette arithmetic**: In `Palette::LIGHT`, `Theme.text-secondary` (`#5f6368`) already sits at **5.69:1 on `surface`**, **4.82:1 on `surface-hover`**, and **4.69:1 on `surface-sunken`** (`#dfe3e8`, the M2c D-1 `#1708` option-switcher track). Any new `text-disabled` token that clears 4.5:1 on `surface-sunken` has essentially zero luminance headroom below `#5f6368` (`#5e646e` = 4.62:1 on `surface-sunken`, visually indistinguishable from `#5f6368` at 1.01:1!).

### Comparison of Options for Class C1

| Option | Change | Dark Hex & Ratios (`bg` / `surf` / `raised` / `hover` / `sunken`) | Light Hex & Ratios (`bg` / `surf` / `raised` / `hover` / `sunken`) | `token_tests.rs` Impact | Goldens Touched (U-3) |
|---|---|---|---|---|---|
| **Option 1 (RECOMMENDED)** — Rebind disabled labels to `Theme.text-secondary` | Replace `Theme.border` with `Theme.text-secondary` at `segmented-control.slint:79` and `text-button.slint:108`; retire the "disabled `Theme.border` label law" comments (`text-button.slint:104`, `modal-dialog-host.slint:67`, `timer-setter.slint:29`). | `#a6abbd` (existing): **7.91 / 7.12 / 6.27 / 5.34 / 8.18** | `#5f6368` (existing): **6.05 / 5.69 / 5.30 / 4.82 / 4.69** | None (47 pairs unchanged; `Theme.border` returns to pure NonText duty; `hover_token_is_distinct_from_its_parents` and `the_selection_pair_pins_the_d1_numbers` untouched). | **4 goldens** (exact list below). |
| **Option 2A** — Add derived opaque `Theme.text-disabled` paired on `BASE_SURFACES` (`[background, surface]`) | Add `text_disabled: u32` to `Palette` (`palette.rs`), `in-out property <color> text-disabled` to `theme.slint`, bind both sites, add 2 Body pairs (`BASE_SURFACES`) to `token_tests.rs` (47 -> 49 pairs). | `#8a91a6` (1.37:1 dimmer than `text-secondary`): **5.75 / 5.18** / 4.56 / 3.88 / **5.96** | `#626975` (1.09:1 lighter than `text-secondary`): **5.53 / 5.20** / 4.84 / 4.41 / 4.29 *(note: fails 4.5:1 on `surface-sunken` if M2c D-1 migrates `SegmentedControl` onto `surface-sunken`!)* | +2 Body pairs on `BASE_SURFACES`; completeness, mirror-parity, and `light_lookup` updated; `Palette` grows 16 -> 17 fields. | **4 goldens** (exact list below). |
| **Option 2B** — Add derived opaque `Theme.text-disabled` paired on `BASE_SURFACES + SURFACE_SUNKEN` | Same as 2A, paired on `[background, surface, surface-sunken]` (47 -> 50 pairs) for M2c D-1 future-proofing. | `#8a91a6`: **5.75 / 5.18** / 4.56 / 3.88 / **5.96** | `#5e646e`: **5.96 / 5.60** / 5.22 / 4.75 / **4.62** *(visually identical to `text-secondary #5f6368` in Light mode: 1.01:1 delta)*. | +3 Body pairs; `Palette` grows 16 -> 17 fields. | **4 goldens** (exact list below). |
| **Option 3 (Not recommended)** — Lift `Theme.border` base token | Change `Palette::DARK.border` `#7b8297` -> `#8a91a6` (and optionally Light `#6b7280` -> `#626975`). | `#8a91a6`: **5.75 / 5.18 / 4.56 / 3.88 / 5.96** | `#626975`: **5.53 / 5.20 / 4.84 / 4.41 / 4.29** | Keep `Theme.border` as NonText (still a semantic role violation) or promote to Body (fails on `surface-hover`). | **~90+ goldens** (every hairline, card border, input border, and divider shifts across nearly the whole corpus). |
| **Option 4 (Not recommended)** — Waive disabled controls under WCAG 1.4.3 inactive-UI exemption | Leave `.slint` and `palette.rs` unchanged; record waiver on `#1674`. | `#7b8297`: **4.25:1** on `surface` | `#6b7280`: **4.54:1** on `surface` (**3.75:1** on `surface-sunken`) | Contradicts #1450 zero-waiver precedent; leaves 9 Q1 `fix-now` findings open in `layout_review.py`. | **0 goldens**. |

### Exact Golden Re-Baseline Set for Step 2b (U-3, Options 1 / 2A / 2B)

Only **4 goldens** in the 108-golden corpus render a disabled `SegmentedControl` or disabled CTA `TextButton`:

1. `crates/taskboard-ui-slint/tests/goldens/settings-1.0-600.png` — disabled `Standalone` (`Backend`) and `On` (`Files`) segment labels re-tint from `#7b8297` to chosen token.
2. `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1000.png` — same cause at 1000 px width.
3. `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1500.png` — same cause at 1500 px width.
4. `crates/taskboard-ui-slint/tests/goldens/settings-light-1.0-1000.png` — disabled `Standalone` (`Backend`) segment label re-tints from `#6b7280` to chosen token.

No other golden renders a disabled `SegmentedControl` segment or disabled CTA `TextButton` (verified across `export-dialog-1.0-1000`, `recur-editor-modal-1.0-1000`, `widget-catalogue-*`, `capture-overlay-*`, and `focus-overlay-*`). Under Options 1, 2A, or 2B, post-Step-2b Q1 `fix-now` drops from **9 -> 0** across all 108 goldens.

## 5. Operator Sign-Off Questions for Step 2b

1. **Q1 (Token choice for disabled `SegmentedControl` and disabled CTA `TextButton` labels — Class C1)**: Which option should Step 2b execute?
   - **Option 1 (Recommended)**: Rebind both sites (`segmented-control.slint:79`, `text-button.slint:108`) to `Theme.text-secondary` (`#a6abbd` dark = 7.12:1 on `surface`; `#5f6368` light = 5.69:1 on `surface` / 4.69:1 on `surface-sunken`), matching `TextButton(normal)`, `IconButton`, and read-only `TextField` with zero new palette tokens and 4 golden re-baselines.
   - **Option 2A**: Add derived opaque `Theme.text-disabled` (`#8a91a6` dark = 5.18:1 on `surface`; `#626975` light = 5.20:1 on `surface`, 4.29:1 on `surface-sunken`) paired on `BASE_SURFACES` (preserves a visibly dimmer disabled label in Dark mode, but note light `surface-sunken` drops below 4.5:1 if `SegmentedControl` moves onto `surface-sunken`).
   - **Option 2B**: Add derived opaque `Theme.text-disabled` (`#8a91a6` dark = 5.18:1 on `surface` / 5.96:1 on `surface-sunken`; `#5e646e` light = 5.60:1 on `surface` / 4.62:1 on `surface-sunken`, visually equal to `text-secondary` in Light mode) paired on `[background, surface, surface-sunken]`.
   - **Option 4**: Accept the 4.25:1 dark disabled-label contrast as a WCAG 1.4.3 inactive-UI exemption and skip Step 2b.
2. **Q2 (Golden re-baseline authorization)**: Confirm that re-baselining the 4 settings goldens (`settings-1.0-{600,1000,1500}.png` and `settings-light-1.0-1000.png`) is approved for Step 2b under the chosen option.

## 6. Out-of-Scope Issues Recorded

Per `AGENTS.md` §7, two out-of-scope analyzer bugs discovered during attribution were filed as backlog issues:

- `#1912` — `backlog: layout_review.py content_mask blinds T1 and Q1 inside modal dialog panels` (corner-sampled `global_bg` collapses unscrimmed light/dark modal panels into giant connected components discarded by `classify_glyphs`).
- `#1913` — `backlog: layout_review.py group_lines non-transitive (y0, x0) sort fragments words at ascenders` (splits `"Standalone"` into `"Stan"` + `"dalone"` + `"l"` and strands 2-px `l`/`i` stems; fixing it shifts T1 across 24 goldens, so kept out of Step 2a).

## 7. Step 2b Landed Outcome (2026-12-13 Operator Ruling: Option 1 + Approved Golden Re-Baseline)

The operator ruled **Q1 = Option 1** (rebind disabled `SegmentedControl` and disabled CTA `TextButton` labels from `Theme.border` to `Theme.text-secondary`) and **Q2 = Approved** (re-baseline the 4 affected settings goldens).

- **Slint changes**:
  - `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint`: extracted `public pure function segment-label-color(index: int) -> color` and rebound disabled/unselected labels to `Theme.text-secondary` (selected stays `Theme.text-primary`).
  - `crates/taskboard-ui-slint/ui/widgets/text-button.slint`: simplified `label-color()` to `root.enabled ? Theme.text-primary : Theme.text-secondary` across both `normal` and `cta` emphasis, and added `out property <color> label-color-out: label-text.text-color`.
  - Retired stale disabled-`Theme.border` comments in `ui/widgets/modal-dialog-host.slint` and `ui/compositions/timer-setter.slint`.
- **Tests added (TDD red -> green)**:
  - `crates/taskboard-ui-slint/src/token_tests.rs`: `disabled_segmented_control_labels_use_text_secondary_and_meet_aa_body` and `disabled_text_button_labels_use_text_secondary` (structural markup guard + explicit AA Body >= 4.5:1 floor on dark/light `surface` and `surface-sunken`).
  - `crates/taskboard-ui-slint/tests/probes/widget_framework_probe_tests.rs` (+ `tests/widget_framework_probe.slint`): `g_disabled_cta_text_button_label_uses_text_secondary` and `g_disabled_segmented_control_label_uses_text_secondary` (runtime Slint colour equality against `Theme.text-secondary`).
- **Goldens re-baselined (exact 4 of 108; all other 104 untouched)**:
  - `crates/taskboard-ui-slint/tests/goldens/settings-1.0-600.png` — 564 px changed inside `"Standalone"` `(403,217)..(476,228)` and `"On"` `(136,507)..(153,518)` (`#7b8297 -> #a6abbd` on `#1d2028`, 4.25:1 -> 7.12:1).
  - `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1000.png` — 561 px changed inside `"Standalone"` `(703,217)..(776,228)` and `"On"` `(170,507)..(187,518)` (`#7b8297 -> #a6abbd`).
  - `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1500.png` — 564 px changed inside `"Standalone"` `(1078,217)..(1151,228)` and `"On"` `(211,507)..(228,518)` (`#7b8297 -> #a6abbd`).
  - `crates/taskboard-ui-slint/tests/goldens/settings-light-1.0-1000.png` — 448 px changed inside `"Standalone"` `(703,172)..(776,183)` (`#6b7280 -> #5f6368` on `#f7f8f8`, 4.54:1 -> 5.69:1).
- **Post-Step-2b `layout_review.py` corpus verification (108 goldens)**:

| Stage | Q1 `fix-now` (Dark / Light / Total) | `layout_review.py --self-test` |
|---|---:|---:|
| Baseline (`origin/main`) | 54 / 34 / **88** | 66 / 66 |
| After Step 2a (sampler fixes) | 9 / 0 / **9** | 75 / 75 |
| **After Step 2b (Option 1 + 4 goldens)** | **0 / 0 / 0** | **75 / 75** |

All 9 C1 findings are resolved (`88 -> 9 -> 0` Q1 `fix-now` across all 108 goldens; `A1` shifted +1 `accept-as-legacy` on `settings-light-1.0-1000` at the darker `"Standalone"` edge, zero new `fix-now`).

- **Stage-3 post-rebase review onto `origin/main` @ `23a2b464` (109 goldens)**:
  - PR #1881 added `crates/taskboard-ui-slint/tests/goldens/settings-account-cascade-overlay-1.0-1000.png` (capturing `SettingsView` under the dark scrim before `#1674` rebound `SegmentedControl`), which immediately surfaced **2** real Class C1 Q1 `fix-now` findings (`"Stan"` + `"dalone"`, scrim-recovered 4.2:1). Re-baselining `settings-account-cascade-overlay-1.0-1000.png` changed exactly **449 px** inside `"Standalone"` `(703,172)..(776,183)` (`(66,70,84) -> (87,91,103)`, 50%-scrimmed `#7b8297 -> #a6abbd`), bringing post-rebase Q1 `fix-now` to **0 across all 109 committed goldens**.
  - Tightened `dark_scrim_canvas` in `scripts/layout_review.py` to exclude unscrimmed `Theme.background` `#14161c` `(20,22,28)` (`alarm-window-*`, `icon-probe-*`, `widget-catalogue-*`), with a TDD regression pin (`--self-test` **74/74** `PASS` assertions — `64` baseline + `9` Step 2a + `1` Stage-3 review; `76` output lines), and extracted `_peel_container_fill` / `_resolve_q1_scrim_rgb` / `_eval_q1_line` to keep `detect_q1` below SonarQube's cognitive-complexity limit.
