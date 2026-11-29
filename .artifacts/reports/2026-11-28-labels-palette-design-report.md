# Labels palette design report — colour×tone grid and enlarged colour picker

- **Date**: 2026-11-28
- **Kind**: design round report — the accepted design for issues #1598
  and the swatch half of #1460 (operator ruling recorded on #1598,
  2026-11-28; "proposal (2)" accepted: the palette grid replaces the
  current swatch row; free colour selection stays available through the
  enlarged picker).
- **Status**: **ACCEPTED by the operator, 2026-11-28.** The operator
  ruled on all five open decisions (§8): hue bar below; one tab stop +
  2-D roving cursor; narrow regime compresses to the 24 px floor;
  board-bar strip deferred — with the added requirement that the
  deferred round mirrors the **whole colour-picking assembly** onto the
  board picker via **one shared widget** (§3.7); SV area is the wide
  band. The UX journey plan
  (`.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md`) is
  ACCEPTED and the dispatch plan
  (`.artifacts/plans/2026-11-28-labels-palette-dispatch-plan.md`) is
  READY.
- **Scope**: docs only; no production code in this round.

## 1. Current-state map of the dialog

The labels dialog is the window-level `ModalDialogHost` mount over the
task detail and the board (`ui/app-window.slint:1489` board mount,
sibling detail mount above it): `body-preferred-width:
Theme.menu-max-width` (360 logical px), `kind` flips between
`DialogKind.edit` / `DialogKind.confirm` with the form. The host's
width law (`docs/widget_interactions.org` §4, `theme.slint`):
`min(viewport − 2·space-2, min(dialog-max-width (560),
max(preferred, dialog-min-width (280))))` — at a 360 preferred width
the panel is 360 px, inner width `360 − 2·space-2 = 344 px`.

Inside, `LabelsPanel` (`ui/compositions/labels-overlay.slint`) renders
a `VerticalLayout` (padding/spacing `space-2`). The `if
(root.form-open)` mount (line 232) holds, top to bottom:

1. `title-field := TextField` — the label title (mask index 1).
2. `HorizontalLayout` — `colour-field := TextField` (the free-form
   six-hex draft, mask index 2) plus the 16 px (`space-4`) preview
   echo Rectangle.
3. `ColourPicker` (`ui/compositions/colour-picker.slint`) — mounted
   beside the field section, **total height
   `space-5 + space-4 + space-2` = 48 px**, a `HorizontalLayout` of two
   tiny `FocusScope` drag surfaces side by side: the hue strip
   (`width: space-4` = **16 px** wide, the ramp itself `space-5` = 24 px
   tall, centred) and the SV square (`width: space-4` = **16 px**, full
   48 px height). This is the screenshot's two miniatures: a ~10×30 hue
   sliver and a ~16×48 square. Both are tab stops with keyboard
   nudges (strip ±3° wrapping, square ±5 % sat/val clamped) — the
   keyboard parity is already right; only the pointer geometry is not.
4. The **swatch row** (line 314): a single `HorizontalLayout` of 27
   fixed `space-4` (16 px) cells (`for swatch[index] in root.swatches`
   → `presentation::derived_swatches()`), then a stretch spacer and
   the commit/discard `IconButton`s (32 px each, mask indices 3/4).
   In Slint a `width:` binding on a layout child fixes **both** min and
   max, so the row cannot compress: 27×16 + 28×8 spacing + 2×32 + gaps
   ≈ 656 px minimum against 344 px of inner width — the pre-existing
   overflow #1598 was filed for (the row and the buttons render
   off-panel; #1460's 32 px proposal would make it ≈1152 px, hence the
   deferral ruling).
5. Form-closed siblings (armed delete strip, restore section, roster
   list) — untouched by this design.

**Data model** (`crates/taskboard-ui-slint/src/presentation.rs:600-659`):
`SWATCHES` is the 9-base const vocabulary
(`31cc7c 3a70d6 e05a4e edbf45 9d68d9 8f8f8f e0823c 8a5730 2abfb2` —
green, blue, red, yellow, purple, grey, orange, brown, turquoise);
`tone_ladder` derives each base's 3-tone ladder
(`[l−0.15, l, l+0.15]` in HSL lightness, hue and saturation held);
`derived_swatches()` flattens **ladder-major**: flat index
`i = base·3 + tone`, tone 0 = darker, 1 = base, 2 = lighter. The panel
consumes it as one flat `ModelRc`; `swatch-clicked(int)` carries the
flat index, `swatch-selected` mirrors it back; the adapter
(`labels_overlay_swatch_clicked` seam) re-seeds the draft hex. The US-28
picker projection (`picker-hue/sat/val/hue-colour`, adapter-sewn) keeps
the typed field as the single truth.

**Tests pinning the current shape** (they travel with the redesign —
regenerated or extended, never weakened):

| Test | Pins | Fate under this design |
|---|---|---|
| `tests/journeys/golden_visuals.rs::the_labels_overlay_golden_holds` (D7 golden, `labels-overlay`) | the form-closed roster render | regenerate (`TASKBOARD_REGEN_GOLDENS=1`); a new form-open golden is added by chunk 2 |
| `tests/journeys/schedule_colour_journeys.rs::us29_s1_swatch_row_shows_the_tone_ladder_grid` | 27-swatch model row count + exact-hex re-seed on `swatch_clicked(3)` | survives verbatim — the grid keeps the flat 27-row model and the index contract |
| `tests/journeys/schedule_colour_journeys.rs::us28_s1..s4` (picker ↔ hex two-way link, invalid hold, keyboard nudges) | the projection seams and nudge semantics | survive verbatim — no seam delta (§3.6) |
| `tests/probes/editor_inset_probe_tests.rs` (labels-overlay in its inset family) | the form's editor inset grammar | extended for the grid/picker rows |
| `tests/journeys/detail_focus_journeys.rs` overlay walk probes (`walk_overlay_to`) | the mask walk extent (form-open = 6 stops) | extended — the extent grows (§3.5); existing walk tests keep passing with the amended extent |

## 2. The grid: colour × tone

The operator's words: "visually create a table where each primary
colour is a column … different tones are different rows".

### 2.1 Columns, rows, and the cell → stored colour mapping

- **Columns (left → right)**: the nine bases of `SWATCHES`, in the
  const's order (green, blue, red, yellow, purple, grey, orange,
  brown, turquoise). The order is the rendered default history (Deck
  green first, then the original six, then the three #1439 additions)
  — kept verbatim so existing defaults and tests do not move.
- **Rows (top → bottom)**: the three tones per ladder, in
  `tone_ladder` order: darker, base, lighter. The base tone sits in
  the middle row — the visually "native" colour of each column lands
  at eye height in the grid, darker/lighter flanking it, which is the
  legible reading of "different tones are different rows".
- **Cell → stored colour**: cell `(col, row)` is flat index
  `col·3 + row` — **exactly** the `derived_swatches()` order today.
  Enumeration: `(0,0)→31cc7c-ladder darker, (0,1)→31cc7c, (0,2)→
  31cc7c lighter, (1,0)→3a70d6 darker, … (8,2)→2abfb2 lighter`
  (27 cells). A click/nudge dispatches the existing
  `swatch-clicked(flat_index)`; the adapter's mint re-seeds the draft
  to that exact 6-hex body; `swatch-selected` mirrors the flat index
  back and the grid draws its ring on the mapped cell. **Zero adapter
  delta, zero command delta** — the grid is a layout + interaction
  change over the identical model.

### 2.2 Geometry

- Cell size: `space-6` = **32 px** — the #1460 pointer-target law's
  swatch half lands here (the operator's ruling moved it into this
  round). Cells are colour-only targets, so the full 32 px square is
  the hit target; no invisible pads needed.
- Gap: `space-1` = **4 px**. Neighbour-centre distance 36 px ≥ 32 px,
  so adjacent 32 px targets never intersect (the WCAG 2.5.8 spacing
  analysis in #1460 closes: the grid has a clean ≥32 px posture).
- Grid extent: 9·32 + 8·4 = **320 px** ≤ 344 px inner width — fits the
  360 px dialog with 24 px slack. Height: 3 rows = 96 px + 2 gaps
  = **104 px**.
- Construction: a Slint `GridLayout` (9 explicit columns × 3 rows)
  with `min-width`/`max-width` bound to `space-6` **explicitly** —
  never a bare `width:` binding, whose min==max fix is exactly the
  overflow defect being repaired (#1598's root cause). The dialog's
  `body-preferred-width` stays `Theme.menu-max-width`.

### 2.3 States

- **Selected**: `border-width: Theme.focus-ring-width`,
  `border-color: Semantic.focus-ring` — the existing swatch ring
  grammar, unchanged.
- **Hover**: a `TouchArea`-driven outline —
  `Theme.border` → `Semantic.focus-ring` border swap on
  `has-hover` (subtle, non-displacing; no layout shift).
- **Focus**: the selected cell also carries the focus ring when the
  grid holds keyboard focus (§2.4's roving cursor); the focused cell's
  ring is the same `Semantic.focus-ring` token — one visual grammar
  for "armed", hover never fakes it.

### 2.4 Keyboard navigation (the keyboard-first law)

- The grid is **one tab stop** in the form's walk (not 27 — 27 tab
  stops would triple the overlay walk and bury the commit pair).
- Inside the stop, a roving cursor: ←/→ move across the colour
  columns, ↑/↓ move across the tone rows (clamped at the edges),
  Home/End jump to the first/last column, Enter/Space (and the
  FocusScope's `accessible-action-activate`) dispatch
  `swatch-clicked(cursor)` — the identical seam a pointer click rides.
- The cursor initialises to `swatch-selected` when the grid gains
  focus (recognition over recall: focus lands on the armed tone).
- `accessible-role: grid`-equivalent posture: the scope carries
  `accessible-label: "Label colour palette"`; cells are not
  individually addressable to AT beyond the scope's value echo (the
  armed hex lives in the colour field's accessible value already — no
  duplication).

### 2.5 Narrow-dialog behaviour

The panel's width law bottoms at `dialog-min-width` 280 px (inner
264 px) only when the viewport itself is under 376 px; the app's
minimum window geometry keeps the dialog at 360 px in practice. The
design still defines the shrink posture rather than overflowing:

- The grid's cells bind `min-width`/`max-width` separately: max
  `space-6`, min `space-5` (24 px — the WCAG AA floor, never below).
  With 24 px cells + 4 px gaps the grid is 248 px ≤ 264 px: at every
  reachable panel width the grid compresses to fit, never clips, and
  never drops below AA hit targets.
- Below 24 px-per-cell there is no further adaptation — that regime is
  unreachable at the app's minimum window size; if it ever becomes
  reachable (a future micro-window posture), the fallback is a
  horizontal `Flickable` over the fixed grid, not smaller cells
  (filed as a non-goal here).

### 2.6 Kiosk vs desktop posture

The kiosk is a passive display (AGENTS §1): the labels form is a
desktop editing surface; on kiosk the adapter already gates the
editing mounts. All lengths are `Npx * base-scale` token expressions,
so the 32 px cells, 4 px gaps and the picker geometry scale
proportionally under `[ui] scale` — no kiosk branch, no separate
geometry (the 2026-11-25 operator posture in `theme.slint`). The
32 px law's own note ("base-scale raises everything on high-density
screens") carries the high-DPI half.

## 3. The enlarged free picker

The operator's requirement: the base-colour bar and the tone square in
the standard arrangement (bar above or below the square, not beside),
taken together ≥ two-thirds of the dialog width, ideally full width.

### 3.1 Hue bar placement: below the tone square

**Decision (operator ruling, 2026-11-28): the hue bar goes below the SV
square.** Justification:
- The square is the precision surface — it deserves the dominant,
  first-read position directly under the colour field whose draft it
  rewrites; the eye path runs field → preview → square → hue bar,
  matching refine-then-shift-hue usage (most picks start near an
  already-chosen hue).
- A horizontal bar under a 2-D area is the established slider-footer
  grammar (GTK/chromium colour dialogs) — the operator named it "the
  standard arrangement"; above vs below are equally standard, and
  below keeps the square adjacent to the field row it serves.
- Keyboard order matches visual order: tab reaches the square first,
  then the strip — the current tab order (strip, square) would flip,
  which is the only behavioural cost and it aligns with the layout.

### 3.2 Size — the two-thirds/full-width law

- The picker switches from the current side-by-side `HorizontalLayout`
  to a **`VerticalLayout` spanning the dialog body's full inner
  width** (344 px at the 360 dialog): 344/360 ≈ **96 % of the dialog
  width** — comfortably past both the two-thirds floor (240 px) and
  the "ideally full width" bar.
- **SV area**: width 100 % of inner width; **height 64 px**
  (`space-8`; erratum 2026-11-29: originally mis-spelled as
  `space-7 + space-2`, which computes 56 px). The operator said "the square area for
  choosing the precise tone" — a two-dimensional surface, which the
  existing SV square of #1503/#US-28 already is (white→saturation
  across, value→black down over the pure hue); this design **reuses it
  enlarged**, it does not invent a second widget. A literal 344 px
  square would triple the dialog's height for no precision gain —
  344×64 gives 8.6× the current 16×48 pointer area and full-resolution
  horizontal saturation travel.
- **Hue bar**: width 100 %, **height 24 px** (`space-5` — a 1-D slider
  band, matching the TextButton compact height; a taller band buys no
  precision on one axis).
- Pair height: 64 + space-2 + 24 = **96 px**, plus its own tab stops
  unchanged (two: square, then strip).

### 3.3 The pair's layout in the dialog

Form stack, after the change (top → bottom):

1. title field
2. colour field + 32 px preview echo (the echo grows `space-4` →
   `space-6` so the picked tone is legible at the field — the
   operator's "the preview is too small" note)
3. the picker pair: SV area, then hue bar beneath it
4. the palette grid
5. commit / discard pair

The picker and the grid are adjacent so the two selection modes (free
HSV and preset tones) read as one colour section; the typed hex field
stays the single truth above both (the D-3/D-5 discipline, untouched).

### 3.4 What happens to the existing swatch row

It is **replaced** by the grid (accepted proposal (2)): the
`HorizontalLayout` of 27 cells + spacer + buttons unmounts; the grid
takes the model verbatim (§2.1); the commit/discard buttons keep their
own row (they were pinned into the overflowing row — separating them
fixes the off-panel-button defect by construction). The #1460 swatch
half (16 px → 32 px) lands inside the grid cell size.

### 3.5 Focus walk / mask extent

The form-open mask extent grows from **6 to 9** stops: panel scope,
title, colour field, SV area, hue strip, grid, commit, discard, close.
The `watch-extent` binding, the mount's index consumption, and the
`seam_inventory`-pinned walk probes travel with it. This is the
implementation chunk's likeliest silent-breakage point — the
dispatch plan names it per prompt.

### 3.6 Seam / command delta

**None.** Every gesture rides the existing seams: `swatch-clicked(int)`
(grid), `hue-picked(float)` / `sat-val-picked(float, float)` (enlarged
picker, same semantics), `colour-edited(string)` (field). Keyboard
nudge steps stay as-is (±3° / ±5 %). The journey plan's §7 records the
empty delta explicitly; no `seam_inventory.rs` additions.

### 3.7 The shared colour-picking assembly widget (operator ruling 4's added requirement)

The operator's deferred-round ruling adds a structural requirement: the
layout of **all** colour-picking elements — the free picker pair (tone
area + hue bar) **and** the colour×tone swatch grid — is defined in
**one place** under `ui/widgets/` and re-used wherever colour is
picked. This round defines that place; the follow-up round (#1620)
consumes it on the board side.

**The widget**: `ColourPickerAssembly`, in
`crates/taskboard-ui-slint/ui/widgets/colour-pickers.slint` (SPDX
`AGPL-3.0-only` header per the crate's convention). It owns:

- The **tone area + hue bar pair** (the free picker): vertical
  arrangement, bar below the area (§3.1), the ≥ 2/3 / full-width law
  (§3.2), the 64 px / 24 px band heights.
- The **colour×tone swatch grid**: the 9×3 `GridLayout`, 32 px cells /
  4 px gaps (§2.2), the selection/hover/focus ring grammar (§2.3), the
  roving-cursor keyboard model — one tab stop, arrows move, Enter
  activates (§2.4, ruling 2).
- The **narrow-regime compression**: cells compress to the 24 px AA
  floor, explicit `min-width`/`max-width` bindings, Flickable only as
  the unreachable-regime fallback (§2.5, ruling 3).
- The **relative arrangement** of the two elements when both are
  mounted (§3.3's stack posture: picker pair, then grid, reading as one
  colour section).

**API surface** (properties + callbacks only — no business logic; the
UI is a dumb presentation client, AGENTS §1):

- `in property <[color]> swatches` / `in property <int> swatch-selected`
  — the grid's model and armed index (the existing flat
  `col·3+row` contract, unchanged).
- `in property <float> hue` / `sat` / `val` + `in property <color>
  hue-colour` — the picker pair's projection (the US-28 seams, read
  only).
- `in property <PickMode> mode` — `grid-only | free-only | both`
  (enum declared in the widget file); mounts/unmounts the assembly's
  elements accordingly.
- `callback swatch-clicked(int)` / `hue-picked(float)` /
  `sat-val-picked(float, float)` — the identical existing seams,
  forwarded verbatim; zero adapter delta (§3.6).

The widget contains no colour math, no mint/parse, no model mutation —
everything it renders arrives via the properties, everything it does
leaves via the callbacks.

**Consumer sequencing — decision (i): the board colour picker is left
untouched in this round; it migrates in the #1620 follow-up.** Reason:
today's board picker is **not a thin call site** — it is a hand-rolled
inline strip inside `app-window.slint` (the `board-color-host`
`AnchoredOverlayHost` mount, ~lines 1672–1721: its own 16 px cells,
selection border, `TouchArea`s, and the panel geometry law). A
"cheap" migration is not available; migrating it now would drag the
overlay-host plumbing, `BoardBarFacts` anchoring, and its own walk
stop into this round's chunks, tripling the diff against the
docs-only scope. The labels overlay dialog becomes the assembly's
**first consumer in this round** (both dispatch chunks land it); the
board picker becomes the **second consumer in the deferred round**
(#1620), where its inline strip is deleted and re-mounted as
`ColourPickerAssembly { mode: grid-only; }` inside the existing host.

## 4. Accessibility

- **Targets**: 32 px grid cells (house law, #1460 closed); the SV area
  and hue bar are large drag surfaces with keyboard parity (existing
  nudge grammar).
- **Non-text contrast (SC 1.4.11)**: every cell carries the existing
  `Theme.hairline-width` `Theme.border` border (added to the current
  cells — light tone ladders on `Theme.surface-raised` alone do not
  guarantee 3:1); the SV area and bar keep their focus rings.
- **Focus ring**: `Semantic.focus-ring` everywhere, house token; the
  roving cursor's ring is the same token as the selection ring
  (§2.3).
- **Text on chosen tones**: the dialog renders no text on the swatch
  cells (the colour lives in the field's value and the 32 px preview
  echo), so there is no text-contrast surface introduced; the
  roster/chip consumers' existing contrast discipline is out of scope.
- **AT posture**: the grid scope is a labelled accessible region with
  value echo; the picker parts keep their `slider` roles and
  accessible-action increments (unchanged).

## 5. Text-mode mockups

Before (screenshot-true; the picker pair as two miniatures, the 27-cell
row running off the panel — `…` = clipped):

```text
┌ Labels ────────────────────────────────────────┐
│                                          ✕ │
│ Cooking                                      │
│ ┌ bababa ────────────────────────────────┐ ■ │
│ ▏hue▕▏SV▕  ← ~16 px miniatures             │
│ ▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪ ▱ ✕ → off-panel │
└────────────────────────────────────────────────┘
```

After:

```text
┌ Labels ────────────────────────────────────────┐
│                                          ✕ │
│ Cooking                                      │
│ ┌ bababa ────────────────────────────────┐ ■ │  ← 32 px preview
│ ┌ SV tone area (344 × 64) ─────────────┐ │
│ │        ◎                              │ │  ← 2-D drag surface
│ └───────────────────────────────────────┘ │
│ ┌ hue bar (344 × 24) ───────────────────┐ │  ← below the square
│ └───────────────────────────────────────┘ │
│  tone →   dark   base   light             │
│  green    ▪      ▪      ▪                 │
│  blue     ▪      ◎      ▪                 │   ← 32 px cells,
│  red      ▪      ▪      ▪                 │     4 px gaps;
│  yellow   ▪      ▪      ▪                 │     ◎ = selected
│  purple   ▪      ▪      ▪                 │
│  grey     ▪      ▪      ▪                 │
│  orange   ▪      ▪      ▪                 │
│  brown    ▪      ▪      ▪                 │
│  turqu.   ▪      ▪      ▪                 │
│                          ✓   ✕ │  ← commit/discard on-panel
└────────────────────────────────────────────────┘
```

(The row labels "green…turqu." are illustrative in this mockup only —
the rendered grid is colour-only, no per-row text; AT coverage comes
from the scope's label and the field's value echo.)

## 6. Risks

1. **Mask-walk regression** (extent 6 → 9): the walk probes and the
   `MaskWalkFacts` consumption arithmetic must travel together; a
   missed stop silently strands the walk before the commit pair.
   Mitigation: chunk 2 owns the extent edit and the probe extension in
   the same commit; `detail_focus_journeys.rs` runs in the chunk gate.
2. **Slint width-binding min==max trap**: any cell or picker length
   bound with a bare `width:` inside a layout reintroduces #1598's
   overflow class. Mitigation: the plan mandates explicit
   `min-width`/`max-width` bindings; the probe test asserts the
   grid's right edge ≤ the panel's inner right edge with the form
   open (the #1598 verification experiment, promoted to a pinned test).
3. **Golden churn**: the D7 golden and a new form-open golden need
   `TASKBOARD_REGEN_GOLDENS=1` regeneration; the regen protocol's
   designed post-write failure must not be mistaken for a failing gate.
4. **Tab-order flip** (square before strip): a behaviour change inside
   US-28's accepted shape; the journey plan amendment (US-40) records
   it as a ruling so stage 3 reviews it as intended, not as drift.
5. **Board colour strip divergence (bounded by ruling 4)**: the
   board-bar picker (`us29_s2`, `us12`) keeps its hand-rolled inline
   strip this round (`app-window.slint`'s `board-color-host` mount),
   so the two pickers' visual grammar diverges until the deferred
   round. Ruling 4 bounds the divergence's lifetime: #1620 now
   mandates deleting the inline strip and re-mounting the shared
   `ColourPickerAssembly` (§3.7), so the divergence is temporary by
   construction rather than an open question.

## 7. Size estimate

- Chunk 1 (the shared `ColourPickerAssembly` widget, §3.7): ~180
  lines slint (the widget file: picker pair + grid + mode enum) +
  widget-level tests — **M**.
- Chunk 2 (dialog integration via the widget + flat-index mapping +
  grid keyboard model): ~80 lines slint in `labels-overlay.slint` +
  ~40 lines probe/journey tests — **S/M**.
- Chunk 3 (picker enlargement inside the widget + walk extent +
  goldens): walk/probe edits, two golden regens — **M**.
- Combined diff: roughly 300–400 lines including tests; no domain,
  adapter, or command changes.

## 8. Decisions — RESOLVED by operator rulings (2026-11-28)

All five open decisions are ruled; no open decision remains. The
operator's rulings, and where each lands in this report:

| # | Decision | Ruling | Where |
|---|---|---|---|
| 1 | Hue bar above vs below the square | **below** | §3.1 |
| 2 | Grid keyboard model | **one tab stop + 2-D roving cursor** (arrows move, Enter activates) | §2.4 |
| 3 | Narrow-dialog posture | **cells compress to the 24 px floor**; Flickable only as the unreachable-regime fallback | §2.5 |
| 4 | Board colour strip | **deferred** — with the added requirement that the deferred issue mirrors the **whole colour-picking assembly** from the labels onto the board colour picker: the layout of all colour-picking elements (free picker + colour swatches) is defined in **one place** in `widgets/` and re-used in both | §3.7, #1620 |
| 5 | SV area aspect | **wide band** (344×64), not a literal square | §3.2 |

## 9. Non-goals (each already homed)

- Board-bar colour strip / board picker assembly migration — decision
  4's follow-up issue, #1620 (mirror the shared `ColourPickerAssembly`,
  §3.7, onto the board colour picker).
- Touch-friendly (44/48 px) sizing mode — standing backlog
  (`docs/widget_interactions.org` §sizing note), untouched.
- Any change to the colour mint/parse vocabulary, the CLI's
  `parse_color`, or the picker projection seams — zero-delta by design.
