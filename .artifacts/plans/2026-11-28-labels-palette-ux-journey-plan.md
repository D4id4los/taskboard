# Labels palette UX Journey Plan — colour×tone grid and enlarged colour picker

<!--
Written from .artifacts/templates/ux-journey-plan.md. Guidance comment
STAYS in the copy per the template's own rule.
-->

# Labels palette amendment UX Journey Plan — the palette grid and the enlarged picker

- **Date**: 2026-11-28
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the labels colour-selection surface redesign (issues
  #1598 and the swatch half of #1460). No implementation decisions
  beyond the command contract.
- **Origin**: the operator's 2026-11-28 rulings on #1598 (grid =
  proposal (2); picker enlargement scope added) + the design round
  report `.artifacts/reports/2026-11-28-labels-palette-design-report.md`.
  This plan **amends** the labels journey's accepted shape (US-29 of
  `.artifacts/plans/2026-11-25-sound-today-colour-journeys-schedule-colour-ux-plan.md`)
  as the #1598 ruling requires.
- **Status**: **ACCEPTED by the operator, 2026-11-28** (rulings: hue
  bar below; grid = one tab stop + 2-D roving cursor; narrow regime
  compresses to the 24 px floor; board-bar strip deferred to #1620,
  which now mirrors the whole shared colour-picking assembly onto the
  board picker; SV area is the wide band). Dispatch may chunk.
  **Amended 2026-11-29** by the operator's widen ruling: US-40/AC-5 +
  US-40/S4 + wiring row W-7 added ("the dialog is wide enough for
  32 px cells and the full-width picker"); the correction recorded
  there: the labels dialog host was never the 280 px floor — chunk
  2's grid-plan §6 addendum mis-read the body child's preferred-width
  shadow off the stale a11y seam (#1023); the realized defect is the
  dialog body wrapper sizing its child at preferred width inside the
  360 px dialog (chunk-3 plan §1).
- **Surfaces touched**: `ui/widgets/colour-pickers.slint` (NEW — the
  shared `ColourPickerAssembly` widget, operator ruling 4's added
  requirement; owns the picker pair AND the swatch grid layouts),
  `ui/compositions/labels-overlay.slint` (the widget's first consumer),
  `ui/compositions/colour-picker.slint` (its grammar predecessor —
  superseded by the widget for the labels mount), the labels dialog's
  mask walk.
- **Platform scope**: desktop (the labels form is a desktop editing
  surface; kiosk renders no editing mounts — the adapter gates them).
- **Decade-band sample (#1250)**: bands 1–7, 21–32 in use; band 40 is
  the next fully-unused decade — this plan uses US-40.

## 1. Scope & goals

What the user can now do that they couldn't:

- Read the fixed palette as a **colour × tone grid** — one column per
  primary colour (nine bases), one row per tone (darker, base,
  lighter) — instead of a single 27-cell row that overflows the dialog
  and hides the commit buttons off-panel.
- Point-select a preset tone at the house 32 px target size (#1460's
  swatch half).
- Free-select a colour through an **enlarged picker**: the SV tone
  area full dialog-body width above the full-width hue bar (the
  operator's ≥ 2/3-width, ideally-full-width law), instead of two
  ~16 px miniatures.
- Reach every colour-selection control by keyboard: the grid as one
  tab stop with a two-dimensional roving cursor, the picker parts as
  tab stops with arrow nudges (unchanged grammar).

Non-goals (each with a home):

- The board colour picker's migration to the shared assembly —
  follow-up backlog issue #1620 (operator ruling 4, 2026-11-28: the
  deferred round mirrors the whole colour-picking assembly onto the
  board picker; design report §3.7 defines the widget).
- **Widget reuse is not journey material**: the "colour-picking layout
  is defined once and reused" requirement (operator ruling 4's added
  clause) is an engineering constraint, not a user-visible verb, so it
  carries **no journey step or test id here** — it lives in the
  dispatch plan's chunk-1 DoD (nothing colour-picking-layout-related
  hand-rolled in `labels-overlay.slint`).
- Touch-friendly 44/48 px sizing — standing backlog
  (`docs/widget_interactions.org` sizing note).
- Any mint/parse/seam delta — zero-delta by design; nothing to file.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| label.pick_preset_colour | E (desktop) | E (desktop) | — | — | — | — | E |
| label.pick_free_colour | E (desktop) | E (desktop) | — | — | — | — | E |
| label.type_colour_hex | E (desktop) | E (desktop) | — | — | — | — | E |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | Today/Review/Settings/Capture cells are — for all three verbs | the labels form mounts only over the task detail and the board (the accepted US-2 row-set composition); no other surface hosts label editing | the tag-color plan D-4's ruling, unchanged |
| R-2 | CLI cell is E via `label --color` free hex, not the grid | the CLI's `parse_color` vocabulary is free hex; the grid is a GUI preset affordance over the same mint | existing CLI surface, unchanged |

## 3. User stories

### US-40 — pick a preset tone from the colour×tone grid

- **Story**: As a desktop user editing a label, I want the fixed
  palette laid out as a grid with one column per primary colour and
  one row per tone, so that I can find and hit the tone I want without
  the palette overflowing the dialog.
- **Platforms**: desktop
- **Entry points**: the labels form's palette grid (mounted with the
  form over the task detail or the board); no keyboard chord (focus
  navigation only — the modal grammar).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the form open When the grid renders Then 27 cells in
    the `derived_swatches()` order map to cells (col = base 0..8, row
    = tone 0..2, flat = col·3+row) — verified by journey test.
  - AC-2: Given the form open When a cell is clicked Then the draft
    hex re-seeds to that cell's exact value (the existing
    `swatch-clicked` seam) — verified by journey test.
  - AC-3: Given the grid focused When arrows move the roving cursor
    and Enter activates Then the same re-seed dispatches — verified by
    journey test.
  - AC-4: Given the smallest reachable dialog width When the form is
    open Then the grid's right edge stays inside the panel (no
    off-panel cells or buttons) — verified by probe test.
  - AC-5: Given the form open at any reachable window width When the
    form renders Then the grid shows its full 32 px lattice and the
    picker pair spans the dialog body's inner width (the operator's
    2026-11-29 widen ruling: the dialog is wide enough for the full
    palette) — verified by probe test.

### US-41 — free-select a colour with the enlarged picker

- **Story**: As a desktop user editing a label, I want the hue bar
  below a full-width SV tone area, both together spanning the dialog
  body, so that precise free colour selection is possible with a small,
  controlled pointer movement.
- **Platforms**: desktop
- **Entry points**: the labels form's picker pair (mounted with the
  form).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the form open When the picker renders Then the SV
    area and hue bar span the dialog body's inner width (≥ 2/3 of the
    dialog width) with the bar below the square — verified by probe
    test.
  - AC-2: Given a picker gesture (drag or click) When it re-emits
    Then the draft rewrites exactly as US-28/S1 does today — verified
    by journey test (the existing us28_s1 semantics, re-pinned on the
    enlarged geometry).
  - AC-3: Given keyboard focus on either picker part When arrows
    nudge Then the projection re-emits wrapped/clamped (±3° hue,
    ±5 % sat/val) — verified by journey test (existing us28_s4
    semantics).

## 4. Journey specs

### US-40 — the preset grid

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-40/S1 | labels form; palette grid cell | click cell (col,row) | `swatch-clicked(col*3+row)` (adapter seam `labels_overlay_swatch_clicked`) | draft hex re-seeds to the cell's exact 6-hex body; the cell draws the selection ring; the field text refreshes (AC-4's re-seed rule) | invalid-commit absorbed: an empty title keeps the form open (the commit funnel's inert convention); Escape discards the form via `form-cancelled` |
| US-40/S2 | labels form; grid FocusScope (one tab stop) | Tab to the grid, arrows move the roving cursor, Enter/Space activates | `swatch-clicked(cursor)` — the identical seam | same re-seed; the cursor initialises to `swatch-selected` on focus | arrows clamp at the grid edges (no wrap); Tab/Shift-Tab leave the grid; Escape discards the form |
| US-40/S3 | labels form; grid at the narrowest dialog width | open the form at minimum window size | — display only (probe-pinned) | cells compress to the 24 px floor; nothing clips or renders off-panel | if the regime ever allows sub-24 px cells the fallback is a Flickable (design report §2.5); today unreachable at the app's minimum window size |
| US-40/S4 | labels form; the dialog body at the default window size | open the form (no gesture — display only) | — display only (probe-pinned) | the grid renders its full 32 px lattice and the picker pair spans the dialog body's inner width (AC-5) | the sub-376 px viewport regime compresses to the 24 px floor and is unreachable at the app's minimum window size (480 px) |

### US-41 — the enlarged picker

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-41/S1 | labels form; SV tone area (tab stop 1 of the pair) | drag or click a point | `sat-val-picked(s, v)` (adapter seam `labels_overlay_sat_val_picked`) | the adapter rewrites the draft hex; the 32 px preview echo and the SV thumb follow | an invalid intermediate never reaches the draft (the adapter-gated projection); Escape discards the form |
| US-41/S2 | labels form; hue bar (tab stop 2 of the pair) | drag or click a position | `hue-picked(h)` (adapter seam `labels_overlay_hue_picked`) | the draft's hue rewrites; the SV area's base fill and thumbs re-project | same invalid-hold discipline; Escape discards |
| US-41/S3 | labels form; either picker part focused | arrow keys (square: Left/Right sat, Up/Down val; strip: Left/Right hue) | the same `hue-picked`/`sat-val-picked` seams | wrapped (strip ±3°) or clamped (square ±5 %) re-emission | nudges never commit; Escape discards the form |

## 5. Interaction flows

```mermaid
flowchart TD
    entry1[Task-detail row: Add/Edit label] --> S0[form-open mount]
    entry2[Board bar: Labels > New/Edit] --> S0
    S0 --> field[type hex in colour field]
    S0 --> grid[US-40/S1-S2: grid cell click or keyboard]
    S0 --> sv[US-41/S1: SV area drag]
    S0 --> hue[US-41/S2: hue bar drag]
    field --> draft[draft hex: single truth]
    grid --> draft
    sv --> draft
    hue --> draft
    draft --> commit[US-40 commit: Save/Return]
    draft --> cancel[Escape / Discard]
    commit --> closed[form closes, label persisted]
    cancel --> closed2[form closes, draft dropped]
```

```mermaid
stateDiagram-v2
    [*] --> FormClosed
    FormClosed --> FormOpen : add/edit requested
    FormOpen --> FormOpen : grid cursor moves (no dispatch until activate)
    FormOpen --> DraftRewritten : swatch-clicked / hue-picked / sat-val-picked / colour-edited
    DraftRewritten --> DraftRewritten : further gestures (invalid intermediates held adapter-side)
    DraftRewritten --> FormClosed : commit accepted
    FormOpen --> FormClosed : Escape / Discard / outside click
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/widgets/colour-pickers.slint | `ColourPickerAssembly` palette grid cells | labels-overlay-swatch-clicked | labels_overlay_swatch_clicked | — | — | flat index = col·3+row over the pushed 27-row model; no command — the adapter re-seeds the draft (existing seam) | US-40/S1 | crates/taskboard-ui-slint/tests/journeys/labels_palette_journeys.rs::us40_s1_grid_cell_click_reseeds_the_draft |
| W-2 | ui/widgets/colour-pickers.slint | `ColourPickerAssembly` grid FocusScope (roving cursor) | labels-overlay-swatch-clicked | labels_overlay_swatch_clicked | — | — | the cursor's flat index; no command — keyboard activation rides the identical seam | US-40/S2 | crates/taskboard-ui-slint/tests/journeys/labels_palette_journeys.rs::us40_s2_grid_keyboard_reseeds_the_draft |
| W-3 | ui/widgets/colour-pickers.slint | `ColourPickerAssembly` SV tone area (enlarged) | labels-overlay-sat-val-picked | labels_overlay_sat_val_picked | — | — | no command — projection seam, the draft stays the single truth | US-41/S1 | crates/taskboard-ui-slint/tests/journeys/labels_palette_journeys.rs::us41_s1_sv_drag_writes_the_draft_hex |
| W-4 | ui/widgets/colour-pickers.slint | `ColourPickerAssembly` hue bar (enlarged, below) | labels-overlay-hue-picked | labels_overlay_hue_picked | — | — | no command — projection seam, the draft stays the single truth | US-41/S2 | crates/taskboard-ui-slint/tests/journeys/labels_palette_journeys.rs::us41_s2_hue_drag_writes_the_draft_hex |
| W-5 | ui/widgets/colour-pickers.slint | `ColourPickerAssembly` picker pair + grid + labels-overlay walk extent | — | — | — | — | pure display/probe row: geometry and walk-extent pins, no dispatch exists | US-40/S3 | crates/taskboard-ui-slint/tests/probes/labels_palette_probe_tests.rs::us40_s3_grid_stays_inside_the_panel_at_min_width |
| W-6 | ui/widgets/colour-pickers.slint | `ColourPickerAssembly` picker keyboard nudges (unchanged grammar, enlarged geometry) | labels-overlay-hue-picked | labels_overlay_hue_picked | — | — | no command — the nudges re-emit the unchanged seams; the evidence is the existing US-28/S4 journey test, bound by the §8 test-alias line | US-41/S3 | schedule_colour_journeys.rs::us41_s3_keyboard_nudges_reach_any_colour |
| W-7 | ui/widgets/modal-dialog-host.slint | the dialog body's fill law (the operator's 2026-11-29 widen ruling: the body child fills the R-6-sized panel, so the grid's full 32 px lattice and the full-width picker pair are reachable) | — | — | — | — | pure display/probe row: geometry pins, no dispatch exists | US-40/S4 | crates/taskboard-ui-slint/tests/probes/labels_palette_probe_tests.rs::us40_s4_grid_and_picker_fill_the_dialog_body |

(The surface file is the shared `ColourPickerAssembly` widget —
operator ruling 4's added requirement, design report §3.7; the labels
overlay is its first consumer and forwards the callbacks verbatim.)

test-alias: us41_s3_keyboard_nudges_reach_any_colour -> crates/taskboard-ui-slint/tests/journeys/schedule_colour_journeys.rs::us28_s4_keyboard_nudges_reach_any_colour

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| — | (none) | The design is seam-neutral: every gesture rides the existing `swatch-clicked` / `hue-picked` / `sat-val-picked` / `colour-edited` callbacks and their adapter seams; no new `StateCommand`, `UiRequest`, or `ActionId` exists (design report §3.6). | US-40, US-41 |

## 8. Verification plan

- **Journey tests** (step-ID-named, new file
  `crates/taskboard-ui-slint/tests/journeys/labels_palette_journeys.rs`):
  `us40_s1_grid_cell_click_reseeds_the_draft`,
  `us40_s2_grid_keyboard_reseeds_the_draft`,
  `us41_s1_sv_drag_writes_the_draft_hex`,
  `us41_s2_hue_drag_writes_the_draft_hex`.
- **Seam tests**: the existing us28_s1–s4 and us29_s1 assertions in
  `tests/journeys/schedule_colour_journeys.rs` re-run verbatim (they
  pin the seam semantics this plan preserves); no new seam assertions.
- **Fold/presentation tests**: the flat-index → (col,row) mapping
  property (`derived_swatches()` order unchanged) in
  `presentation.rs` unit tests — enum/flag and index assertions, never
  label text.
- **Kiosk gates**: the labels form's editing mounts render absent on
  kiosk (the adapter's existing D-4 gating) — the probe asserts the
  board mount's `shows-assignment: false` posture is unaffected; no
  new kiosk affordance exists.
- **Manual**: the visual quality of the enlarged picker and grid
  (thumb visibility, ring contrast, hover subtlety) — judged at stage
  3's walkthrough against the D7 + form-open goldens.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
  homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues
