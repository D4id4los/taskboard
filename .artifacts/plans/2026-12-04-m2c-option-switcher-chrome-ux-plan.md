# [Plan] UX Journey Plan — M2c Option-Switcher Chrome: One Ring Language for Segmented, Chips, Dropdown & Sibling Panels (#1708)

<!--
Copy of `.artifacts/templates/ux-journey-plan.md` (the guidance comment
STAYS in the copy per the template's law). Sections 2, 4, 6, 7 use the
fixed table headers AND fixed level-2 heading titles —
scripts/ux-coverage.sh parses them. Step IDs are greppable tokens;
tests embed them in snake_case (US-90/S1 -> us90_s1). The story
numbering starts at US-90 deliberately: the 90s are the first decade
band with zero existing `fn us<N>_s` members (bands 1–84 are occupied —
docs/ux_planning.org §2.3 decade-band sampling law). Cells avoid `|`.
-->

- **Date**: 2026-12-04
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the M2c option-switcher chrome round (`#1708`): the
  ruled re-chrome of `SegmentedControl`, `ToggleStrip` (chips), the
  dropdown field/flyout, and the three sibling flyout panels. No
  implementation decisions beyond the command contract.
- **Origin**: Operator rulings on the M2c mockup exploration
  (`.artifacts/reports/2026-12-04-m2c-option-switcher-mockups.html` +
  `.artifacts/reports/2026-12-04-m2c-option-switcher-mockups-report.md`,
  branch `feat/ui-m2c-option-switcher-mockups` at `f105a31d`), recorded
  2026-12-04 on issue #1708: **Q1 = A** (continuous outer ring, inset
  fills, inner-radius recipe) with *stronger selected/unselected
  contrast than the mockup showed*; **Q2 = inside** (blue focus ring
  just inside the selection, grey ring stays visible); **Q3 = B**
  (outlined per-slot chips, CheckBox-grammar borders) with the
  checked-glyph colour left open (one ruling pending); **Q4 = B** (one
  ring language) **with the universal "blue border = keyboard focus"
  mapping kept for the CURSORed row/field inside the OPEN dropdown**;
  **Q5 = yes** (the closed dropdown field wears the grey ring at
  rest); **Q6 = same pass** (the four time-field quick-lists, the
  date-picker panel, and the board colour strip re-chrome too); and
  **Q3-check DECIDED 2026-12-04**: the checked chip carries a green
  border + green check (the mockup's recommendation, the CheckBox
  grammar) — no open ruling remains for M2c.
  Standing direction: standardise — extend the shared widgets; no
  ad-hoc per-site surfaces; the widget absorbs a consumer's need once.
- **Status**: DRAFT — all operator rulings recorded as decided above
  (Q3-check included, 2026-12-04); awaiting operator acceptance of
  this plan; a dispatch plan may chunk from it once accepted.
- **Surfaces touched**: `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint`,
  `crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint`,
  `crates/taskboard-ui-slint/ui/widgets/dropdown.slint`,
  `crates/taskboard-ui-slint/ui/widgets/menu-shell.slint`,
  `crates/taskboard-ui-slint/ui/widgets/menu-row.slint`,
  `crates/taskboard-ui-slint/ui/widgets/quick-list-flyout.slint`,
  `crates/taskboard-ui-slint/ui/widgets/dropdown-flyout.slint`,
  `crates/taskboard-ui-slint/ui/compositions/date-picker.slint`,
  `crates/taskboard-ui-slint/ui/app-window.slint` (board colour strip),
  `crates/taskboard-ui-slint/ui/theme.slint`,
  `crates/taskboard-ui-slint/src/palette.rs`
- **Platform scope**: both — the toolbar segmented switcher and the
  dropdown fields render on desktop and kiosk alike (the 0.5 kiosk
  scale is an explicit legibility story, US-92); the weekday/mode
  chips render inside desktop-only editors (the recur editor and the
  habit editor — the kiosk gates keep those unmountable, R-2).

## 1. Scope & goals

Today the option-switcher family speaks three border languages at
once: the `SegmentedControl`'s grey container ring is painted over by
the selected segment's fill (the ring "suddenly stops" — the #1708
defect), the `ToggleStrip` speaks no border language at all (beside
ringed neighbours it reads as a different family, and unchecked slots
render nothing on the light palette), and the dropdown jumps border
languages mid-gesture — the closed field is borderless while the open
flyout wears a permanent focus-blue ring (blue that is never a real
focus state: the flyout deliberately never holds keyboard focus).

After this round the whole family speaks **one ring language**:

- **Grey 2px ring (`Theme.border`) = control chrome** — the segmented
  container, the dropdown's closed field, and every flyout panel
  (dropdown flyout, four time-field quick-lists, date-picker panel,
  board colour strip).
- **Blue (`Semantic.focus-ring`) = keyboard focus only** — the focused
  segment's ring sits *just inside* the selection (Q2) while the grey
  container ring stays visible as a second cue; the open dropdown's
  CURSORed (ladder-highlighted) row carries a blue focus border
  (Q4's kept universal mapping); the closed field's ring swaps
  grey → blue under real keyboard focus.
- **Selected vs unselected segment backgrounds carry a visible,
  token-tested contrast pair** (Q1's strengthened ask): a new
  sunken track step under the unselected segments and a per-palette
  selected-fill token (dark keeps today's raised value; light pops a
  white island) — the pair measures 1.31:1 dark / 1.29:1 light
  (from 1.14:1 / 1.07:1 today), with the selected label's
  text-primary/text-secondary flip as the second cue (the full token
  decision with the WCAG math and the impossible-3:1 proof lives in
  the implementation plan `.artifacts/plans/2026-12-04-m2c-option-switcher-chrome-plan.md` §D-1).
- **Multi-select chips** (`ToggleStrip`, Q3-B) self-delimit per slot:
  a 1px `Theme.border` outline at rest, `surface-hover` hover fill,
  checked = 2px `Semantic.success` border + the check glyph in
  `Semantic.success` (Q3-check, decided 2026-12-04 — the CheckBox
  grammar's green-on-green), blue focus ring inside when focused —
  the CheckBox grammar the app already speaks.

Zero engine delta: every journey below dispatches the exact commands
the affordances dispatch today; this is a presentation round.

**Non-goals** (each with a home):
- Text fields stay borderless at rest — the dropdown becomes the only
  always-ringed *field* (Q5's accepted trade-off). Home: recorded
  ruling, no issue.
- The dropdown closed field gains no hover affordance in this round —
  #1810 owns that gap; this round only re-chromes borders.
- The remaining permanent-blue PANEL chrome outside Q6's letter — the
  action-menu panel (`action-menu.slint:147-149`), the search-palette
  panel (`search-palette.slint:46-47`), and the modal dialog panel
  (`modal-dialog-host.slint:243-244`, consumed by the recur editor
  among others) — keeps today's look; filed as a backlog issue so the
  one-ring-language pass has a recorded completion candidate. Home:
  the `backlog:` issue opened alongside this plan.
- Cursor-as-blue-ring sites that already speak the ruled language
  (rule-list cursor rows, notification-surface cursor rows,
  date-picker cell cursor, board selected-stack) are unchanged — they
  already match "blue border = the cursor/focus row" (R-5).
- No ToggleStrip golden corpus is added here (the widget appears in no
  committed golden — coverage gap #1809); the chips stage adds probe
  assertions, not goldens. Home: #1809.
- No new `StateCommand`, `UiRequest`, `ActionId`, schema, or wire
  change. Home: none (§7).

## 2. Capability × surface matrix

<!-- Rows: every verb on every entity this feature touches — CREATE VERBS
ENUMERATED BY DEFAULT. Cells: D display, E edit, C create, X remove +
story ID. "—" = deliberately absent; every "—" on a core verb needs a
ruling below. Platform-qualify where kiosk differs: "E (desktop)".
Header row is a parser contract — do not rename or reorder columns. -->

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| option.pick (SegmentedControl) | E — US-90/S2, US-91/S2 | E — US-90/S2, US-91/S2 | E — US-90/S2 | E — US-90/S2 | E — US-90/S1, US-90/S2, US-91/S1, US-92/S3 | D — US-90/S1 | — (R-1) |
| option.toggle (ToggleStrip chips) | — (R-2) | E (desktop) — US-93/S1, US-93/S2, US-93/S3, US-93/S4 | E (desktop) — US-93/S1, US-93/S2 | — (R-2) | — (R-2) | — (R-2) | — (R-1) |
| option.pick (Dropdown field + flyout) | E — US-94/S1, US-94/S5 | E — US-94/S1, US-94/S3, US-94/S4, US-94/S5, US-94/S6 | E — US-94/S1 | E — US-94/S1 | E — US-94/S1, US-94/S2, US-94/S5 | E — US-94/S5 | — (R-1) |
| time.pick (quick-list flyouts) | — (R-2) | E (desktop) — US-95/S1 | E (desktop) — US-95/S1 | — (R-2) | E (desktop) — US-95/S1 | — (R-2) | — (R-1) |
| date.pick (date-picker panel) | — (R-2) | E (desktop) — US-95/S2 | — (R-2) | E (desktop) — US-95/S2 | — (R-2) | — (R-2) | — (R-1) |
| board.colour-pick (colour strip) | E — US-95/S3 | — (R-2) | — (R-2) | — (R-2) | — (R-2) | — (R-2) | — (R-1) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | CLI has none of these surfaces | Presentation-only round (`#1708` is a visual redesign of Slint widgets); every CLI verb these widgets mirror already exists and is untouched. | — (structural, no backlog) |
| R-2 | Chips, quick-lists, date-picker, and the colour strip are desktop-editor/overlay surfaces | The weekday/mode chips live in the recur editor and the habit editor (kiosk gates keep editors unmountable); quick-lists and the date-picker open from desktop editors; the board colour strip opens from the board bar's desktop affordance. The toolbar segmented switcher and dropdown fields DO render on kiosk and carry no platform qualifier. | — (standing kiosk law) |
| R-3 | The dropdown closed field gains no hover affordance | #1810 owns the hover gap; mixing it into the chrome round would couple two rulings. | #1810 |
| R-4 | No new verbs are minted | Every matrix cell is an existing verb whose presentation is re-chromed; the round's delta is tokens + widget chrome (§7 zero). | — (structural) |
| R-5 | Existing cursor-as-blue sites unchanged | Rule-list, notification-surface, date-picker cell cursor, and board selected-stack already render the cursor as a blue focus border — the exact language Q4 keeps; re-touching them would be churn without a delta. | — (structural) |

## 3. User stories

### US-90 — The segmented control's selection reads unambiguously at rest and under the pointer

- **Story**: As a user picking an option with the pointer (Board/Today
  switcher, settings pickers, recur pattern), I want the selected
  segment to be unmistakable — a continuous grey ring around the
  group, the selection fill tucked inside it, and a visible
  brightness step between the selected and unselected backgrounds —
  so the control never reads as if its border is cut off.
- **Platforms**: both (toolbar switcher renders on kiosk at 0.5)
- **Entry points**: every `SegmentedControl` mount — the toolbar view
  switcher (`toolbar.slint:64`), the settings pickers
  (`settings-view.slint:940` et al.), the recur pattern pickers
  (`recur-editor.slint:133` et al.), the timers insistence pickers,
  the habit quota picker, the export-dialog pickers, the timer-setter
  pickers
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the control at rest in any selection position (first,
    middle, last), When rendered, Then the grey container ring is
    continuous around the whole group, the segment row is inset by
    the border, segment corners use the inner-radius recipe
    (`radius-small − focus-ring-width`), the selected fill paints the
    selection token, and the unselected span paints the sunken track
    token — verified by probe (`us90_s1`) and the re-baselined goldens.
  - AC-2: Given a pointer click on an enabled segment, When clicked,
    Then the exact pre-round dispatch happens unchanged (the widget's
    `picked(int)` and the consumer's existing command) — verified by
    journey test (`us90_s2`).
  - AC-3: Given the pointer hovering an unselected segment, When
    hovered, Then the segment shows the hover fill and its label
    lifts to the primary text tone (the IconButton neutral-hover
    precedent) — a cue that stays visible on both palettes over the
    sunken track — verified by probe (`us90_s3`).
  - AC-4: Given a disabled segment (`segment-enabled` false), When
    rendered and clicked, Then its label renders dimmed (the recorded
    disabled tone) and the pick is swallowed with zero dispatches —
    verified by journey test (`us90_s4`).

### US-91 — Segment keyboard focus shows the blue ring inside the selection while the grey ring stays visible (Q2)

- **Story**: As a keyboard user walking onto a segmented control, I
  want the focused segment to carry the blue focus ring just inside
  the selection while the grey container ring stays visible around
  the group, so focus is unambiguous without destroying the
  group's chrome.
- **Platforms**: both
- **Entry points**: Tab / arrow walk onto any `SegmentedControl`
  segment (the `RadioStop` grammar); Return or Space on the focused
  segment
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a segment holds keyboard focus, When rendered, Then
    the 2px blue ring paints just inside that segment's fill/box and
    the container's grey ring remains visible around the whole group
    (no blue-over-grey overpaint, no replaced ring) — verified by
    probe (`us91_s1`).
  - AC-2: Given the focused segment is enabled, When Return or Space
    is pressed, Then `picked(int)` fires for that index (the
    `RadioStop` raw-key half, unchanged) — verified by journey test
    (`us91_s2`).
  - AC-3: Given the focused segment is disabled, When Return or Space
    is pressed, Then the activation is swallowed with zero dispatches
    (the r2 D32 pick gate, unchanged) — verified by journey test
    (`us91_s3`).

### US-92 — The family's chrome holds at kiosk 0.5, desktop 3.0, and in the light palette

- **Story**: When I run the app at the kiosk scale (0.5), at a large
  desktop scale (3.0), or on the light palette, I want the ruled
  chrome (ring, sunken track, selection fill, focus ring) to fold
  cleanly and stay unambiguous, so neither kiosk panels nor the light
  palette regress below today's legibility.
- **Platforms**: both
- **Entry points**: app start with `[ui] scale` 0.5 / 3.0; the
  settings palette picker (live palette switch); the golden harness's
  scale/palette axes
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given base-scale 0.5, When the segmented control renders,
    Then every dimension folds over `base-scale` (1px ring, 1px inner
    radius, scaled track) with no sub-pixel shimmer introduced, and
    the re-baselined kiosk goldens hold — verified by journey test +
    goldens (`us92_s1`).
  - AC-2: Given base-scale 3.0, When the segmented control renders,
    Then the same recipe folds (6px ring, 6px inner radius) and the
    3.0-axis goldens hold — verified by journey test + goldens
    (`us92_s2`).
  - AC-3: Given the light palette (fresh start or live switch via the
    settings picker), When the segmented control renders, Then the
    selection fill token is the white island, the track the light
    sunken grey, and the pair reads unambiguous (the 1.29:1 pair plus
    the label-tone cue) — verified by journey test (`us92_s3`).

### US-93 — Weekday/mode toggle chips speak the outlined-chip grammar (Q3-B)

- **Story**: As a user toggling weekdays in the recur editor or modes
  in the habit editor, I want each slot to self-delimit as a chip —
  a grey outline at rest, the CheckBox grammar's success-green state
  when checked — so the multi-select strip reads as chips and stops
  rendering as nothing (light palette) beside ringed neighbours.
- **Platforms**: desktop (editor-gated, R-2)
- **Entry points**: the recur editor's weekly arm (`recur-editor.slint:165`),
  the task view's weekday strip (`task-view.slint:768`) and mode strip
  (`task-view.slint:887`)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an unchecked chip, When rendered, Then the slot
    carries a 1px `Theme.border` outline (empty square inside, the
    #1465 glyph gate unchanged) in both palettes — verified by probe
    (`us93_s1`).
  - AC-2: Given a chip toggled on (pointer or key), When the model
    pushes the checked bit, Then the chip's border becomes 2px
    `Semantic.success` and the check glyph renders in the checked arm
    colourized `Semantic.success` (Q3-check, decided 2026-12-04:
    green border + green check — replacing today's bright-white
    glyph) — and the click dispatches the exact pre-round
    `picked(int)` → model push — verified by journey test (`us93_s2`).
  - AC-3: Given a chip holds keyboard focus, When rendered, Then the
    blue focus ring paints just inside the chip outline (grey or
    green border stays visible) — verified by probe (`us93_s3`).
  - AC-4: Given a strip in the `icons` posture (mode selectors), When
    rendered checked or unchecked, Then the semantic icon renders in
    both states (the `slot-shows-icon` gate unchanged) inside the
    same chip chrome — verified by probe (`us93_s4`).
  - AC-5 (operator render review, 2026-12-14): Given the recur
    weekday strip's long a11y names, When the chips render, Then each
    chip carries a short visible label in front (Mon..Sun, pushed
    chrono-side; the a11y names stay long; the `labelled` posture's
    users unchanged) — verified by probe (`us93_s5`) and the fit
    measurements (one row, no wrap/clip, dialog panel width, at 1.0
    and 0.5, both palettes).

### US-94 — The dropdown speaks one ring language with a blue cursor row (Q4 + Q5)

- **Story**: As a user opening a dropdown (board switcher, capture
  target, task importance/urgency, settings pickers), I want the
  closed field, the open panel, and the row cursor to speak one
  border language — grey rings for chrome, blue strictly for focus
  and the cursor row — so the closed/open transition stops jumping
  languages and blue stops impersonating permanent chrome.
- **Platforms**: both (dropdown fields render on kiosk)
- **Entry points**: every `Dropdown` mount — the board bar switcher
  (`board-bar.slint:178,229`), the capture target
  (`capture-overlay.slint:59`), the habit create board picker
  (`habits.slint:332`), the task importance/urgency pickers
  (`task-view.slint:1359,1391`), the settings pickers
  (`settings-view.slint:537`); open via click, `open-requested`, or
  the field scope's ladder keys
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the dropdown closed and unfocused, When rendered,
    Then the field wears the 2px grey ring at rest (Q5) — verified by
    probe (`us94_s1`).
  - AC-2: Given the closed field holds keyboard focus, When rendered,
    Then the field's ring is blue (grey → blue under real focus,
    unchanged geometry) — verified by probe (`us94_s2`).
  - AC-3: Given the dropdown open, When rendered, Then the field
    keeps its grey ring, the flyout panel wears the grey ring (the
    MenuShell border re-pointed, shared by both flyout widgets), and
    no permanent blue remains on the panel — verified by journey test
    (`us94_s3`).
  - AC-4: Given the ladder cursor (or pointer hover union) on a row
    of the open dropdown, When rendered, Then the cursor row carries
    a 2px blue focus border in addition to today's hover-fill
    background — the kept universal mapping (Q4) — verified by
    journey test (`us94_s4`).
  - AC-5: Given a row activated (click or ladder commit), When the
    pick lands, Then the exact pre-round dispatch happens (the
    consumer's existing command via `row-activated`), the select-close
    marker closes the panel, and the field refocuses — verified by
    journey test (`us94_s5`).
  - AC-6: Given the open dropdown, When Escape is pressed, Then the
    panel closes with zero commands and the field refocuses (the
    recorded walk contract, unchanged) — verified by journey test
    (`us94_s6`).

### US-95 — The sibling panels join the family (Q6)

- **Story**: As a user of the time-field quick-lists, the date-picker
  panel, or the board colour strip, I want those panels to wear the
  same grey ring as the dropdown (with the blue cursor border on
  their cursor rows where the grammar has one), so no
  permanently-blue panel survives inside the option-picker family.
- **Platforms**: desktop (editor/overlay-gated, R-2)
- **Entry points**: the four time-field quick-list flyouts
  (`app-window.slint:1768-1789`, mounted from `TimeFieldFacts`), the
  date-picker panel (`date-picker.slint`), the board colour strip
  (`app-window.slint:1710`)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a time-field quick-list flyout open, When rendered,
    Then the panel wears the grey ring (inherited from the re-pointed
    MenuShell) and its cursor/highlighted rows carry the blue cursor
    border (the MenuRow grammar, absorbed once) — verified by journey
    test (`us95_s1`).
  - AC-2: Given the date-picker panel open, When rendered, Then the
    panel wears the grey ring (its cell cursor's existing blue/success
    grammar unchanged) — verified by journey test (`us95_s2`).
  - AC-3: Given the board colour strip open, When rendered, Then the
    strip panel wears the grey ring and the selected swatch's ring
    re-languages off focus-blue (the selection ink per D-6 in the
    implementation plan), while `board-color-picked` dispatches
    unchanged — verified by journey test (`us95_s3`).

## 4. Journey specs

### US-90 — Segmented control rest + pointer

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-90/S1 | `SegmentedControl` (`segmented-control.slint`) at any mount, any selection position | none — rest render | — display only (chrome grammar) | grey container ring continuous; segment row inset by the border; inner-radius corners; selected fill = `Theme.selection-fill`; unselected span = `Theme.surface-sunken`; label tones selected=text-primary, unselected=text-secondary | a consumer mounting zero/one options renders the degenerate group without a broken ring (the existing contract) |
| US-90/S2 | any segmented mount (e.g. toolbar view switcher) | click an enabled segment | the consumer's pre-round command via `picked(int)` (e.g. the toolbar's view switch, the settings picker's `UiRequest`) | selection index updates from the caller's echo (r2 D27 reply-sourced echo unchanged); fill + label move | a click on a disabled segment dispatches nothing (swallowed at the widget) |
| US-90/S3 | unselected segment under the pointer | hover | — display only (hover cue) | hover fill paints and the label lifts to text-primary (visible on both palettes over the sunken track) | unhover restores the rest render; the tooltip blanket rule (#1474) is unchanged |
| US-90/S4 | segmented mount with `segment-enabled` false on one slot | click the disabled segment | — (zero dispatches) | label renders the recorded disabled tone; pick swallowed (r2 D32) | the swallow IS the escape — no partial state |

### US-91 — Segment keyboard focus (Q2 inside)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-91/S1 | focused segment (`RadioStop` holds focus) | Tab / arrow walk onto the control | — display only (focus geometry) | 2px `Semantic.focus-ring` ring paints just inside the focused segment's box; the container's grey ring stays visible around the whole group | moving the walk off the control restores the rest render (ring is focus-gated as today) |
| US-91/S2 | focused enabled segment | press Return or Space | the consumer's command via `picked(int)` (the RadioStop raw-key half, unchanged) | same as US-90/S2 | disabled segments absorb the stroke (US-91/S3) |
| US-91/S3 | focused disabled segment | press Return or Space | — (zero dispatches) | ring renders, activation swallowed (r2 D32 pick gate) | the swallow IS the escape |

### US-92 — Palette and scale legibility

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-92/S1 | the app at base-scale 0.5 (kiosk) | none — render + golden capture | — display only | every chrome dimension folds over `base-scale` (1px ring, 1px inner radius, scaled track/insets); the re-baselined `kiosk-*` goldens hold | if a kiosk frame hides the toolbar, the kiosk goldens are exempt from the segmented re-baseline (verify at implementation) |
| US-92/S2 | the app at base-scale 3.0 | none — render + golden capture | — display only | the recipe folds (6px ring, 6px inner radius); the 3.0-axis goldens hold | unreachable sub-minimum widths are fixture noise per the manifest's axis law, not defects |
| US-92/S3 | the settings palette picker (dark → light) | pick the light palette | the picker's existing palette-switch request | the live push swaps the palette; selection fill = white island, track = light sunken grey; the mirror-parity and contrast token tests hold per palette | switching back to dark restores the dark values byte-identically (the push is total — `palette.rs::apply`) |

### US-93 — Toggle chips (Q3-B)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-93/S1 | unchecked chip slot (`toggle-strip.slint`) | none — rest render | — display only (chip grammar) | 1px `Theme.border` outline per slot; empty square inside (the #1465 glyph gate); identical on both palettes | the strip's `labelled`/`descriptions` postures render unchanged beside the chip |
| US-93/S2 | checked-bound chip (e.g. a weekday in the weekly arm) | click the chip (or Return/Space via the IconButton scope) | the pre-round dispatch via `picked(int)` (the recur mask update the editor already emits) | the model push flips the bit; border becomes 2px `Semantic.success`; the check glyph renders in the checked arm colourized `Semantic.success` (Q3-check, decided 2026-12-04) | toggling again re-dispatches the mask update and restores the rest outline |
| US-93/S3 | focused chip | Tab onto a slot | — display only (focus geometry) | blue ring just inside the chip outline; the rest/checked border stays visible | the walk moves on; the outline is permanent, the ring focus-gated |
| US-93/S4 | `icons`-posture strip (the mode strip) | none — render both states | — display only | the semantic icon renders in BOTH states (the `slot-shows-icon` gate unchanged) inside the same chip chrome | the founding check-glyph posture is US-93/S1–S3; no posture regresses |

### US-94 — Dropdown one ring language (Q4 + Q5)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-94/S1 | closed dropdown field (any mount) | none — rest render | — display only (field chrome) | field wears the 2px `Theme.border` ring at rest (Q5); raised fill and radius unchanged | a disabled field renders the ring with the disabled content tones (the existing `field-enabled` gate) |
| US-94/S2 | closed field holding keyboard focus | Tab onto the field | — display only (focus cue) | the ring re-colours grey → `Semantic.focus-ring` (same geometry, the universal focus law) | blur restores grey |
| US-94/S3 | open dropdown (field + flyout panel) | open via click / `open-requested` / ladder key | — display only (open-state chrome; the open request's existing routing unchanged) | the field keeps its grey ring while open; the flyout panel (MenuShell) wears the grey ring; zero permanent blue on the panel | dismissing (light-dismiss / re-click) restores the closed render |
| US-94/S4 | cursor row of the open dropdown (`MenuRow.highlighted`) | ladder keys move the cursor (or pointer hover unions in) | — display only (cursor cue) | the cursor row carries a 2px `Semantic.focus-ring` border plus today's hover-fill background — the kept Q4 mapping | moving the cursor off a row removes its border; the panel's grey ring is untouched by the cursor |
| US-94/S5 | open dropdown row | activate a row (click or ladder commit) | the consumer's pre-round command via `row-activated` (e.g. the capture target pick) | the select-close marker closes the panel; the field refocuses before unmount (the recorded walk contract) | a busy row routes the existing busy ceremony unchanged |
| US-94/S6 | open dropdown | press Escape | — (zero commands) | panel closes, field refocuses, zero dispatches | the modal-dismiss reachability inventory stays green |

### US-95 — Sibling panels (Q6)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-95/S1 | a time-field quick-list flyout (`QuickListFlyout`, four mounts) | open from a time field's ladder | — display only (panel chrome; the ladder's existing routing unchanged) | panel ring grey (MenuShell re-point); cursor rows carry the blue cursor border (MenuRow absorbed once) | dismissal paths unchanged (the panel FocusScope's own grammar) |
| US-95/S2 | the date-picker panel (`date-picker.slint`) | open from a due/scheduled editor | — display only (panel chrome) | panel ring grey; the cell cursor's existing blue/success grammar unchanged (already the ruled language) | Escape / re-click dismissal unchanged |
| US-95/S3 | the board colour strip (`app-window.slint:1710`) | open from the board bar; pick a swatch | the existing colour-pick request via `board-color-picked` | strip panel ring grey; the selected swatch's ring re-languages off focus-blue (D-6); dismissal unchanged | an out-of-band strip dismissal (view switch) leaves no stale chrome |

## 5. Interaction flows

```mermaid
flowchart TD
  subgraph seg["US-90/91/92: SegmentedControl one chrome"]
    P1[Pointer click] -->|US-90/S2| D1[picked(int) → consumer command unchanged]
    K1[Tab / arrows] -->|US-91/S1| F1[Blue ring inside segment<br/>grey group ring stays]
    F1 -->|US-91/S2 Return/Space| D1
    F1 -->|US-91/S3 disabled| S1[Swallowed, zero dispatches]
    R1[Render at 0.5 / 3.0 / light] -->|US-92/S1-S3| G1[Token-folded chrome<br/>goldens re-baselined]
  end
  subgraph chips["US-93: ToggleStrip chips"]
    C1[Click chip] -->|US-93/S2| D2[picked(int) → model push<br/>border 1px grey → 2px success]
    C2[Tab onto chip] -->|US-93/S3| F2[Blue ring inside chip outline]
  end
  subgraph dd["US-94: Dropdown one ring language"]
    O1[Open field] -->|US-94/S3| O2[Field grey ring + panel grey ring]
    O2 -->|US-94/S4 ladder keys| C3[Cursor row: blue focus border + hover fill]
    C3 -->|US-94/S5 commit| D3[row-activated → consumer command<br/>select-close, field refocuses]
    O2 -->|US-94/S6 Escape| D4[Close, zero commands, field refocuses]
    O0[Closed field] -->|US-94/S1 rest, S2 focus| O3[Grey ring at rest<br/>grey → blue under focus]
  end
  subgraph sib["US-95: Sibling panels"]
    Q1[Quick-list flyout] -->|US-95/S1| Q2[Grey panel ring + blue cursor rows]
    DP1[Date-picker panel] -->|US-95/S2| DP2[Grey panel ring]
    BC1[Board colour strip] -->|US-95/S3| BC2[Grey panel ring + selection-ink swatch ring<br/>board-color-picked unchanged]
  end
```

```mermaid
stateDiagram-v2
  [*] --> ClosedField: dropdown closed
  ClosedField --> ClosedFieldFocused: Tab (ring grey → blue)
  ClosedFieldFocused --> ClosedField: blur (blue → grey)
  ClosedField --> Open: click / open-requested / ladder key
  Open --> Open: cursor moves (blue cursor border follows)
  Open --> ClosedField: pick (row-activated → command, select-close)
  Open --> ClosedFieldFocused: Escape (zero commands, refocus)
```

## 6. Wiring inventory

<!-- One row per NEW or CHANGED affordance. Row addressing: ItemAddr
kind for list rows (the UI is id-less; callbacks + action ids + command
variants are the contract, not element ids). A row with — in Commands
must say why in Journey steps (pure navigation/display). Test column:
file::name embedding the step-ID token.
Header row is a parser contract — do not rename or reorder columns.

<!-- ERRATUM (2026-12-14, stage-2 landing): the segmented probe rows'
(W-1/W-2/W-5) Test-column file side is re-pointed
`small_widget_probe_tests.rs` -> `crates/taskboard-ui-slint/tests/
probes/widget_framework_probe_tests.rs` — the SegmentedControl proof
mount lives in the widget-framework probe (the implementation plan
§2.1's spelling: the mount at `widget_framework_probe.slint`, tests in
`tests/probes/widget_framework_probe_tests.rs`); the small-widget
probe mounts no `SegmentedControl`. Cell grammar, fn names, and
§4/§2/§7 untouched. The stage-3 rows (W-11..W-16) keep their
`small_widget_probe_tests.rs` spellings until their own stages land.
-->

<!-- ERRATUM (2026-12-14, stage-3 landing): the chip probe rows'
(W-11/W-13/W-14) Test-column file side is re-pointed
`small_widget_probe_tests.rs` -> `crates/taskboard-ui-slint/tests/
probes/widget_framework_probe_tests.rs` — the ToggleStrip proof mount
lives in the widget-framework probe (the implementation plan §3.1's
spelling: the mount at `widget_framework_probe.slint`, tests in
`tests/probes/widget_framework_probe_tests.rs` — the mask-flip control
the chip arms read is the probe's fixture); the small-widget probe's
static strips carry no flip control. Cell grammar, fn names, and
§4/§2/§7 untouched. The stage-4 rows (W-15/W-16) keep their
`small_widget_probe_tests.rs` spellings until their own stage lands.
-->

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint` | `SegmentedControl` (inset row, inner-radius corners, `selection-fill`/`surface-sunken` paints) | — | — | — | — | — | US-90/S1 (pure display re-chrome: the `picked(int)` grammar and every consumer command are untouched) | `crates/taskboard-ui-slint/tests/probes/widget_framework_probe_tests.rs::us90_s1_segmented_rest_rings_track_and_selection_fills` |
| W-2 | `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint` | `SegmentedControl` (unselected hover: hover fill + label lift, palette-robust over the sunken track) | — | — | — | — | — | US-90/S3 (pure display hover cue; no dispatch change) | `crates/taskboard-ui-slint/tests/probes/widget_framework_probe_tests.rs::us90_s3_unselected_hover_washes_and_lifts_label` |
| W-3 | `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint` | `SegmentedControl` (disabled segment: dimmed label, swallowed pick — the r2 D32 gate re-verified through the chrome change) | — | — | — | — | — | US-90/S4 (zero dispatches by design; the swallow is the escape) | `m2c_option_switcher_chrome_journeys.rs::us90_s4_disabled_segment_renders_dimmed_and_swallows_pick` |
| W-4 | `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint` | `SegmentedControl` (pointer pick routing — unchanged grammar, re-verified through the chrome change; the widget-level `picked` callback is wired consumer-side, no new adapter seam) | — | — | — | — | — | US-90/S2 (the exact pre-round dispatch asserted) | `m2c_option_switcher_chrome_journeys.rs::us90_s2_pointer_pick_still_dispatches_existing_command` |
| W-5 | `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint` | `SegmentedControl` (focused segment's blue ring just inside, grey ring kept) | — | — | — | — | — | US-91/S1 (pure display focus geometry; the RadioStop grammar is untouched) | `crates/taskboard-ui-slint/tests/probes/widget_framework_probe_tests.rs::us91_s1_focus_ring_sits_inside_with_grey_ring_visible` |
| W-6 | `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint` | `SegmentedControl` (Return/Space pick on the focused segment — unchanged RadioStop raw-key half, re-verified) | — | — | — | — | — | US-91/S2 (the exact pre-round dispatch asserted) | `m2c_option_switcher_chrome_journeys.rs::us91_s2_return_space_picks_focused_segment` |
| W-7 | `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint` | `SegmentedControl` (focused disabled segment: ring renders, activation swallowed — r2 D32 re-verified) | — | — | — | — | — | US-91/S3 (zero dispatches by design) | `m2c_option_switcher_chrome_journeys.rs::us91_s3_disabled_focused_segment_swallows_activation` |
| W-8 | `crates/taskboard-ui-slint/ui/theme.slint` + `crates/taskboard-ui-slint/src/palette.rs` | token layer (`surface-sunken`, `selection-fill`, `radius-inner`; palette fields + push; token-test pair table) | — | — | — | — | — | US-92/S1 (data + derived recipe; the 0.5 fold asserts through the journey probe and goldens) | `m2c_option_switcher_chrome_journeys.rs::us92_s1_half_scale_geometry_folds_and_golden_holds` |
| W-9 | `crates/taskboard-ui-slint/ui/theme.slint` + `crates/taskboard-ui-slint/src/palette.rs` | token layer (the 3.0 fold of the same recipe) | — | — | — | — | — | US-92/S2 (data + derived recipe; the 3.0 fold asserts through the journey probe and goldens) | `m2c_option_switcher_chrome_journeys.rs::us92_s2_triple_scale_geometry_folds_and_golden_holds` |
| W-10 | `crates/taskboard-ui-slint/ui/theme.slint` + `crates/taskboard-ui-slint/src/palette.rs` + `crates/taskboard-ui-slint/ui/views/settings-view.slint` | token layer + the settings palette picker (light-palette values, live push) | — | — | — | — | — | US-92/S3 (the palette switch rides the existing picker request; no new seam) | `m2c_option_switcher_chrome_journeys.rs::us92_s3_light_palette_pair_and_live_switch` |
| W-11 | `crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint` | `ToggleStrip` (per-slot chip wrapper: 1px grey outline, empty square per the #1465 gate) | — | — | — | — | — | US-93/S1 (pure display chip grammar; `picked(int)` and the model push untouched; the glyph colour is the decided Q3-check: success green) | `crates/taskboard-ui-slint/tests/probes/widget_framework_probe_tests.rs::us93_s1_unchecked_chip_carries_rest_outline` |
| W-12 | `crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint` | `ToggleStrip` (checked chip: 2px `Semantic.success` border + success-coloured check glyph per the decided Q3-check; toggle routing unchanged, re-verified) | — | — | — | — | — | US-93/S2 (the exact pre-round dispatch asserted through the chrome change) | `m2c_option_switcher_chrome_journeys.rs::us93_s2_chip_toggle_paints_success_and_dispatches` |
| W-13 | `crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint` | `ToggleStrip` (focused chip: blue ring inside the chip outline) | — | — | — | — | — | US-93/S3 (pure display focus geometry; the IconButton focus scope is untouched) | `crates/taskboard-ui-slint/tests/probes/widget_framework_probe_tests.rs::us93_s3_chip_focus_ring_inside_outline` |
| W-14 | `crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint` | `ToggleStrip` (icons posture: semantic glyphs render in both states inside the chip chrome; the `slot-shows-icon` gate unchanged) | — | — | — | — | — | US-93/S4 (pure display posture parity) | `crates/taskboard-ui-slint/tests/probes/widget_framework_probe_tests.rs::us93_s4_mode_icons_render_in_both_states` |
| W-15 | `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` | `Dropdown` (closed field's permanent rest ring — Q5) | — | — | — | — | — | US-94/S1 (pure display field chrome; the open ladder and select-close routing are untouched) | `crates/taskboard-ui-slint/tests/probes/dropdown_probe_tests.rs::us94_s1_closed_field_grey_ring_at_rest` (re-homed 2026-12-14 per the stage-4 plan §1.2.2: the sanctioned Dropdown probe window is `dropdown_probe.slint`, not `small_widget_probe.slint` — the dedicated probe's typed field-chrome seams) |
| W-16 | `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` | `Dropdown` (closed field focus: ring grey → blue, same geometry) | — | — | — | — | — | US-94/S2 (pure display focus cue) | `crates/taskboard-ui-slint/tests/probes/dropdown_probe_tests.rs::us94_s2_closed_field_focus_swaps_grey_to_blue` (re-homed 2026-12-14 per the stage-4 plan §1.2.2 — same probe re-anchor as W-15) |
| W-17 | `crates/taskboard-ui-slint/ui/widgets/menu-shell.slint` + `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` | `MenuShell` (panel border → `Theme.border`; inherited by `DropdownFlyout` + `QuickListFlyout`) + the field's ring kept while open | — | — | — | — | — | US-94/S3 (pure display panel chrome; no callback or command changes) | `m2c_option_switcher_chrome_journeys.rs::us94_s3_open_state_grey_field_ring_and_grey_panel` |
| W-18 | `crates/taskboard-ui-slint/ui/widgets/menu-row.slint` | `MenuRow` (highlighted/cursor row gains the 2px blue focus border over the hover fill; absorbed once for dropdown flyout, quick-list, and action-menu rows) | — | — | — | — | — | US-94/S4 (pure display cursor cue; `invoked`/`hovered` routing untouched) | `m2c_option_switcher_chrome_journeys.rs::us94_s4_cursor_row_carries_blue_focus_border` |
| W-19 | `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` + `crates/taskboard-ui-slint/ui/widgets/dropdown-flyout.slint` | `Dropdown` + `DropdownFlyout` (pick routing — unchanged grammar, re-verified through the chrome change) | — | — | — | — | — | US-94/S5 (the exact pre-round `row-activated` dispatch, select-close, field refocus) | `m2c_option_switcher_chrome_journeys.rs::us94_s5_pick_selects_closes_and_dispatches` |
| W-20 | `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` | `Dropdown` (escape close — unchanged zero-dispatch contract, re-verified) | — | — | — | — | — | US-94/S6 (zero commands; the modal-dismiss reachability inventory stays green) | `m2c_option_switcher_chrome_journeys.rs::us94_s6_escape_closes_without_dispatch` |
| W-21 | `crates/taskboard-ui-slint/ui/widgets/quick-list-flyout.slint` | `QuickListFlyout` (grey panel ring + blue cursor rows via the shared MenuShell/MenuRow absorption) | — | — | — | — | — | US-95/S1 (pure display panel chrome; the ladder's existing routing untouched) | `m2c_option_switcher_chrome_journeys.rs::us95_s1_quick_list_flyout_grey_ring_blue_cursor` |
| W-22 | `crates/taskboard-ui-slint/ui/compositions/date-picker.slint` | date-picker panel (border → grey ring; cell grammar unchanged) | — | — | — | — | — | US-95/S2 (pure display panel chrome) | `m2c_option_switcher_chrome_journeys.rs::us95_s2_date_picker_panel_grey_ring` |
| W-23 | `crates/taskboard-ui-slint/ui/app-window.slint` | board colour strip (panel border → grey ring; selected swatch ring re-language; `board-color-picked` untouched) | — | — | — | — | — | US-95/S3 (pure display panel chrome) | `m2c_option_switcher_chrome_journeys.rs::us95_s3_board_colour_strip_grey_ring_and_selected_swatch` |

Every row is a pure display re-chrome row (tokens, borders, focus
geometry) or an unchanged-grammar re-verification row — no affordance
is added, removed, or re-routed, so no new adapter seam, callback, or
command exists to name (the reason is restated per row in the
Journey-steps column); the pre-existing widget callbacks
(`picked`, `row-activated`, `board-color-picked`) and their consumers'
pre-round commands are pinned by the W-4/W-6/W-12/W-19/W-23 journey
tests and enumerated in §7's zero-delta rows.

## 7. Command-contract delta

<!-- Every new/changed StateCommand, UiRequest, ActionId the journeys
imply — enumerated here BEFORE engine chunks are planned. Header row is
a parser contract — do not rename or reorder columns. -->

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | (none) | — zero new or changed `StateCommand` variants: every dispatch in §4 is a consumer's pre-round variant routed through the unchanged `picked(int)` / `row-activated` / `board-color-picked` callbacks (US-90/S2, US-91/S2, US-93/S2, US-94/S5, US-95/S3) | US-90, US-91, US-93, US-94, US-95 |
| UiRequest | (none) | — zero new or changed `UiRequest` variants; the palette switch (US-92/S3) uses the existing settings palette request, the colour strip (US-95/S3) the existing colour-pick request | US-92, US-95 |
| ActionId | (none) | — zero new or changed `ActionId`s; the segmented walk (RadioStop) and the dropdown/time-field ladders keep their existing action grammar | US-91, US-94 |

## 8. Verification plan

- **Journey tests** (step-ID-named; root `crates/taskboard-ui-slint/tests/`,
  per-plan file `tests/journeys/m2c_option_switcher_chrome_journeys.rs`):
  `us90_s2_pointer_pick_still_dispatches_existing_command`,
  `us90_s4_disabled_segment_renders_dimmed_and_swallows_pick`,
  `us91_s2_return_space_picks_focused_segment`,
  `us91_s3_disabled_focused_segment_swallows_activation`,
  `us92_s1_half_scale_geometry_folds_and_golden_holds`,
  `us92_s2_triple_scale_geometry_folds_and_golden_holds`,
  `us92_s3_light_palette_pair_and_live_switch`,
  `us93_s2_chip_toggle_paints_success_and_dispatches`,
  `us94_s3_open_state_grey_field_ring_and_grey_panel`,
  `us94_s4_cursor_row_carries_blue_focus_border`,
  `us94_s5_pick_selects_closes_and_dispatches`,
  `us94_s6_escape_closes_without_dispatch`,
  `us95_s1_quick_list_flyout_grey_ring_blue_cursor`,
  `us95_s2_date_picker_panel_grey_ring`,
  `us95_s3_board_colour_strip_grey_ring_and_selected_swatch`
- **Probe tests** (widget-internal display states, step-ID-named;
  `small_widget_probe_tests.rs`):
  `us90_s1_segmented_rest_rings_track_and_selection_fills`,
  `us90_s3_unselected_hover_washes_and_lifts_label`,
  `us91_s1_focus_ring_sits_inside_with_grey_ring_visible`,
  `us93_s1_unchecked_chip_carries_rest_outline`,
  `us93_s3_chip_focus_ring_inside_outline`,
  `us93_s4_mode_icons_render_in_both_states`,
  `us94_s1_closed_field_grey_ring_at_rest`,
  `us94_s2_closed_field_focus_swaps_grey_to_blue`
- **Seam/contract tests**: the pre-round dispatch pins
  (`us90_s2`, `us91_s2`, `us93_s2`, `us94_s5`, `us94_s6`, `us95_s3`)
  assert exact typed commands/requests — the no-text-assertion law
  holds (chrome is asserted as token values via probe out-properties,
  never as rendered text).
- **Token tests**: `token_tests.rs` grows the pair table for the two
  new colour tokens (both palettes; every ladder leg) and the
  mirror-parity rows — the contrast decision's numbers live there
  (implementation plan §D-1).
- **Kiosk gates**: `kiosk-and-account-cards` journeys + the kiosk
  golden rows (`kiosk-board-0.5-1000`, `kiosk-today-0.5-1000`,
  `today-habits-kiosk-0.5-1000`) verify the 0.5 chrome and that the
  desktop-editor chips stay unmountable on kiosk.
- **Golden re-baseline** (per the implementation plan §goldens): the
  segmented stage re-blesses the toolbar-bearing scenes (~72 of 78);
  the dropdown/siblings stage re-blesses the settings (4), task-view
  (9), capture-overlay (3) families plus `due-editor-datepicker-1.0-1000`
  and the to-verify rows (`board-0.5-600`, `board-light-0.5-600`,
  `action-menu-*`).
- **Manual**: stage-3 walkthrough judges the actual contrast
  legibility on both palettes (the numbers are token-tested; whether
  the result *reads* well is human), the hover label-lift's
  sufficiency on the light palette, and the chip line-weight in the
  dense recur form.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m2c-option-switcher-chrome-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] The Q3-check ruling (checked chip = green border + green check)
      is landed in the chips stage — decided 2026-12-04, no open
      ruling remains
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
      homed (including the manual contrast judgment above)
- [ ] All matrix absences carry rulings; census updated
      (`docs/ux-surface-census.org` + `docs/widget_interactions.org`)
- [ ] Non-goals filed (the remaining-blue-panels backlog issue;
      #1810 and #1809 remain owned where they are)
