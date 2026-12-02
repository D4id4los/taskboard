# [Plan] UX Journey Plan — Batch 1 Card, Menu & Picker Polish

<!--
How to use: copy this file to
`.artifacts/plans/YYYY-MM-DD-<topic>-ux-plan.md`, and fill every
`<...>` placeholder. This guidance comment STAYS in the copy — it
instructs future readers; only the `<...>` placeholders go unfilled.

A UX journey plan is written BEFORE the dispatch plan that chunks the
feature (the dispatch plan's Origin must cite this file). It plans the
user-visible capability: stories, journeys, flows, and the wiring
contract. No implementation decisions beyond the command contract.
Full law: docs/ux_planning.org; trigger rule: AGENTS.md §7.

Sections 2, 4, 6, 7 use fixed table headers AND fixed level-2 heading
titles — scripts/ux-coverage.sh parses them. Do not rename columns or
section headings. Step IDs are greppable tokens; tests embed them in
snake_case (US-1/S2 -> us1_s2). Cells avoid `|`.
-->

- **Date**: 2026-12-02
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for Batch 1 Card, Menu & Picker Polish (#1689, #1690, #1692,
  #971, #1445, #1503). No implementation decisions beyond the command
  contract.
- **Origin**: Operator-accepted Design Batch 1 rulings 1a (#1689),
  2a (#1690), 3a (#1692), 5a (#971), 6a (#1445), 7a (#1503)
  (2026-12-02).
- **Status**: ACCEPTED — dispatch may chunk from it
- **Surfaces touched**: `ui/compositions/action-menu.slint`,
  `ui/widgets/menu-row.slint`, `ui/widgets/task-card.slint`,
  `ui/compositions/habits.slint`, `ui/widgets/dropdown.slint`,
  `ui/widgets/icon.slint`, `ui/assets/icons/dot.svg`,
  `ui/compositions/labels-overlay.slint`, `ui/app-window.slint`,
  `ui/widgets/colour-pickers.slint`
- **Platform scope**: both (desktop & kiosk where applicable per story)

## 1. Scope & goals

Six operator-accepted polish and usability improvements across menus,
task/habit cards, dropdowns, multi-selection quick bar, label colour
contrast feedback, and colour-picker accessibility:

1. **ActionMenu & UndoBranchPicker space-filling hit coverage (#1689,
   ruling 1a)**: Menu rows become full-bleed across the panel width and
   absorb inter-row spacing and outer vertical padding so pointer clicks
   between adjacent rows or at the outer edges never fall into dead
   bands. `MenuRow` keeps its internal 8 px horizontal padding so glyph
   and label alignment stays identical. Disabled rows allow hover (for
   tooltip/feedback) while treating click as a no-op. Section headers
   and dividers remain the only non-interactive bands.
2. **TaskCard & habit trailing-slot polish sweep (#1690, ruling 2a)**:
   TaskCard uses flat `padding-left: Theme.space-2` (8 px) so the done
   checkbox clears both member and anchor selection rings; both
   `track-control` (`task-card.slint`) and the habit trailing slot
   (`habits.slint`) vertically centre within the card row; non-done
   titles switch to `Typography.body-emphasized` (600, 14 px) while
   done titles remain on `Typography.caption` (400, dimmed).
3. **Dropdown none-indicator fix + urgency/importance dot indicator
   (#1692, ruling 3a)**: `DropdownFacts.indicator-kind()` maps
   `DropdownIndicator.none => IconKind.none` (retaining terminal else
   `IconKind.warn` per the loud-fallback law). A single circle/dot SVG
   (`ui/assets/icons/dot.svg` + `IconKind.dot` +
   `DropdownIndicator.dot`) is vendored so urgency and importance
   dropdown rows display a tone-coloured dot mirroring `level_tone`
   (unset = neutral/none, very-low..very-high coloured across the
   existing `DropdownTone` ramp).
4. **Multi-selection quick bar Complete & Delete buttons (#971, ruling
   5a)**: `multi_quick_bar` gains Complete (`IconKind.check`) and
   trailing Delete (`IconKind.trash`, rendered in danger tone via a
   new `tone` field on `QuickBarEntryModel`), reusing already-vendored
   glyphs and existing `ActionId::TaskComplete` / `ActionId::TaskDelete`
   dispatch paths.
5. **Runtime surface-contrast warning for user-chosen label colours
   (#1445, ruling 6a)**: `LabelsPanel` displays a non-blocking warning
   caption beside the preview swatch whenever the user-typed label fill
   has < 3:1 contrast against the card surface (WCAG SC 1.4.11),
   driven by a typed boolean (`colour-low-contrast`) computed from
   `presentation.rs`'s existing `relative_luminance` / `contrast_ratio`
   math.
6. **Colour picker SV square live `accessible-description` (#1503,
   ruling 7a)**: `sv-scope` in `ColourPickerAssembly` exposes a live
   `accessible-description` announcing the brightness/value axis so
   assistive technology reads both saturation (`accessible-value`) and
   brightness on the existing 1-D slider.

Non-goals (each with a home):

- True 2-D `AccessibleRole` for the SV square in Slint — blocked
  upstream on Slint 1.18.1's 1-D slider role; `#1503` will be moved to
  `blocked-upstream` after this PR merges (PR references `Refs #1503`,
  not `Closes #1503`).
- Blocking label creation on low surface contrast — warning is
  explicitly non-blocking per operator ruling 6a (`#1445`).

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| menu.hit_coverage | E (US-1) | E (US-1) | E (US-1) | E (US-1) | E (US-1) | — | — |
| task_card.visual_polish | D (US-2) | — | D (US-2) | — | — | — | — |
| priority.dot_indicator | — | E (US-3) | — | — | — | — | — |
| selection.quick_bar_complete_delete | E (US-4, desktop) | — | — | — | — | — | — |
| label.surface_contrast_warning | E (US-5, desktop) | E (US-5, desktop) | — | — | — | — | — |
| colour_picker.sv_live_a11y_description | E (US-6, desktop) | E (US-6, desktop) | — | — | — | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | Multi-selection quick bar Complete & Delete are desktop-only | Multi-selection and task editing are desktop-only; kiosk is passive display | #971 |
| R-2 | Label surface-contrast warning is non-blocking and desktop-only | Label editing is desktop-only; user retains freedom to save any valid hex colour | #1445 |
| R-3 | Colour picker SV live description is a partial mitigation, not a full 2-D role | Slint 1.18.1 `AccessibleRole` only supports 1-D sliders | #1503 |

## 3. User stories

### US-1 — Menu rows have full-bleed hit coverage without dead gaps (#1689)

- **Story**: As a pointer user clicking items in `ActionMenu` or
  `UndoBranchPicker`, I want the clickable row area to span the full
  panel width and meet adjacent rows seamlessly so that clicks near
  row edges or between rows never miss.
- **Platforms**: both
- **Entry points**: `ActionMenu` (global menu, context menu),
  `UndoBranchPicker`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an open `ActionMenu` When clicking near the left/right
    panel border or on the seam between two adjacent rows Then the
    target row invokes — verified by probe test
    `us1_s1_action_menu_full_bleed_hit_coverage`.
  - AC-2: Given a disabled row in `ActionMenu` When hovering it Then
    hover engages (tooltip/feedback possible), and When clicking it
    Then no action is invoked — verified by probe test
    `us1_s2_disabled_menu_row_hover_without_invoke`.

### US-2 — TaskCard and habit trailing slot align cleanly and emphasize active titles (#1690)

- **Story**: As a user scanning the Board or Today view, I want the
  done checkbox to clear selection rings, the track control and habit
  trailing controls to sit vertically centred, and active task titles
  to stand out from done titles.
- **Platforms**: both
- **Entry points**: `TaskCard` on Board and Today views, `HabitsSection`
  trailing slot
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a selected/anchor `TaskCard` and a done `TaskCard` When
    rendered Then `done-box` clears the selection ring, `track-control`
    is vertically centred, active titles use `Typography.body-emphasized`,
    and done titles use `Typography.caption` — verified by probe test
    `us2_s1_task_card_polish_geometry_and_typography`.

### US-3 — Dropdown none-indicator collapses cleanly and priority rows show toned dots (#1692)

- **Story**: As a user choosing task importance or urgency in
  TaskDetail, I want each level row to display a colour-coded dot
  indicator while `unset` / `none` indicators render no fallback
  warning icon.
- **Platforms**: both
- **Entry points**: `TaskDetail` importance and urgency `Dropdown`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given `DropdownIndicator.none` When mapped by
    `DropdownFacts.indicator-kind()` Then it returns `IconKind.none`
    (not `IconKind.warn`) — verified by probe test
    `us3_s1_dropdown_none_and_dot_indicator_mapping`.
  - AC-2: Given importance/urgency `DropdownRow` models When built by
    `dropdown_vocabulary_rows` Then `unset` uses `DropdownIndicator::None`
    and levels use `DropdownIndicator::Dot` with `DropdownTone`
    mirroring `level_tone` — verified by unit test in `src/models.rs`.

### US-4 — Multi-selection quick bar includes Complete and danger-toned Delete (#971)

- **Story**: As a desktop user with multiple tasks selected on the
  Board, I want Complete and Delete buttons directly in the context
  menu's quick bar so I can finish or delete a selection in one click.
- **Platforms**: desktop
- **Entry points**: Right-click context menu on a multi-task selection
  (`ActionMenu` quick bar)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a multi-task selection When opening the context menu Then
    the quick bar includes Complete (`IconKind.check`) and trailing
    Delete (`IconKind.trash`, danger tone), and clicking them invokes
    `invoke-quick-bar` — verified by probe test
    `us4_s1_multi_quick_bar_complete_and_delete_tone`.

### US-5 — Label form warns non-blockingly on low surface contrast (#1445)

- **Story**: As a desktop user typing or picking a custom label colour,
  I want a non-blocking warning caption beside the preview swatch when
  the colour has less than 3:1 contrast against the card surface so I
  can pick a legible colour without being prevented from saving.
- **Platforms**: desktop
- **Entry points**: `LabelsPanel` create/edit form (`colour-field`,
  `ColourPickerAssembly`)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a valid hex colour with < 3:1 contrast against the card
    surface When displayed in `LabelsPanel` Then `colour-low-contrast`
    is true and the warning caption is visible while commit remains
    enabled — verified by probe test
    `us5_s1_labels_low_contrast_warning_non_blocking`.

### US-6 — Colour picker SV square announces brightness via live accessible-description (#1503)

- **Story**: As a screen-reader user adjusting a colour in
  `ColourPickerAssembly`, I want `sv-scope` to expose a live
  `accessible-description` announcing the current brightness/value so I
  hear both saturation and brightness when nudging the 2-D square.
- **Platforms**: desktop
- **Entry points**: `ColourPickerAssembly` (`sv-scope`) in `LabelsPanel`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given `ColourPickerAssembly` in `both` mode When `val` changes
    (via property or Up/Down arrow nudge) Then `sv-scope`'s
    `accessible-description` updates live to reflect the new brightness
    — verified by probe test
    `us6_s1_sv_scope_live_accessible_description`.

## 4. Journey specs

### US-1 — Menu rows have full-bleed hit coverage without dead gaps

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | `ActionMenu` full-bleed row | Click at outer horizontal edge or vertical seam between rows | `invoke-entry` | Target row activates without dead-band miss | Escape or outside click dismisses menu |
| US-1/S2 | `ActionMenu` disabled row | Hover then click disabled row | — display only | Hover engages for tooltip; click is a no-op | Move pointer away to unhover; Escape dismisses |

### US-2 — TaskCard and habit trailing slot align cleanly and emphasize active titles

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | `TaskCard` & `HabitsSection` row | View active, selected/anchor, and done cards | — display only | Checkbox clears ring; track & habit controls centre vertically; active titles use body-emphasized, done titles use caption | Compact mode collapses tertiary rows cleanly |

### US-3 — Dropdown none-indicator collapses cleanly and priority rows show toned dots

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | `Dropdown` / `DropdownFlyout` | Open importance or urgency dropdown | — display only | `unset` renders no icon (`IconKind.none`); levels render `IconKind.dot` tinted by `DropdownTone` | Escape or outside click closes flyout without change |

### US-4 — Multi-selection quick bar includes Complete and danger-toned Delete

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | `ActionMenu` `quick-bar-row` | Click Complete or danger-toned Delete button in multi-selection quick bar | `invoke-quick-bar` | Dispatches `ActionId::TaskComplete` or `ActionId::TaskDelete` over the selection | Escape or outside click closes menu without dispatch |

### US-5 — Label form warns non-blockingly on low surface contrast

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-5/S1 | `LabelsPanel` colour preview row | Type or pick a colour with < 3:1 contrast against card surface | `colour-edited` | Warning caption appears beside swatch; commit button remains enabled | Pick higher-contrast colour to clear warning, or cancel form |

### US-6 — Colour picker SV square announces brightness via live accessible-description

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-6/S1 | `ColourPickerAssembly` `sv-scope` | Focus SV square and press Up/Down arrows | `sat-val-picked` | `accessible-description` updates live with brightness percentage | Tab moves focus out; Escape cancels form |

## 5. Interaction flows

```mermaid
flowchart LR
    A[User opens ActionMenu] -->|US-1/S1 edge/seam click| B[Row invoked]
    A -->|US-1/S2 disabled hover+click| C[Tooltip shown, click ignored]
    A -->|US-4/S1 multi-select quick bar| D[TaskComplete / TaskDelete]
```

```mermaid
flowchart LR
    L[LabelsPanel form open] -->|US-5/S1 low-contrast hex| W[Non-blocking warning caption shown]
    L -->|US-6/S1 SV Up/Down nudge| D[sv-scope accessible-description updates]
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `ui/compositions/action-menu.slint` | `ActionMenu` / `MenuRow` | — | — | — | — | index | US-1/S1, US-1/S2 | `probes/menu_shell_probe_tests.rs::us1_s1_action_menu_full_bleed_hit_coverage`, `probes/menu_shell_probe_tests.rs::us1_s2_disabled_menu_row_hover_without_invoke` |
| W-2 | `ui/widgets/task-card.slint` | `TaskCard` | — | — | — | — | — | US-2/S1 | `probes/task_card_hover_probe_tests.rs::us2_s1_task_card_polish_geometry_and_typography` |
| W-3 | `ui/widgets/dropdown.slint` | `Dropdown` / `DropdownFacts` | — | — | — | — | index | US-3/S1 | `probes/dropdown_probe_tests.rs::us3_s1_dropdown_none_and_dot_indicator_mapping` |
| W-4a | `ui/compositions/action-menu.slint` | `ActionMenu` (`quick-bar-row`) | — | — | `ActionId::TaskComplete` | — | index | US-4/S1 | `probes/quick_bar_gate_probe_tests.rs::us4_s1_multi_quick_bar_complete_and_delete_tone` |
| W-4b | `ui/compositions/action-menu.slint` | `ActionMenu` (`quick-bar-row`) | — | — | `ActionId::TaskDelete` | — | index | US-4/S1 | `probes/quick_bar_gate_probe_tests.rs::us4_s1_multi_quick_bar_complete_and_delete_tone` |
| W-5 | `ui/compositions/labels-overlay.slint` | `LabelsPanel` | — | — | — | — | — | US-5/S1 | `probes/labels_palette_probe_tests.rs::us5_s1_labels_low_contrast_warning_non_blocking` |
| W-6 | `ui/widgets/colour-pickers.slint` | `ColourPickerAssembly` (`sv-scope`) | — | — | — | — | — | US-6/S1 | `probes/colour_picker_assembly_probe_tests.rs::us6_s1_sv_scope_live_accessible_description` |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| — | None — all six items reuse existing `ActionId`s and `StateCommand`s | — | US-1..US-6 |

## 8. Verification plan

- **Journey / probe tests** (step-ID-named, under `crates/taskboard-ui-slint/tests/probes/`):
  - `probes/menu_shell_probe_tests.rs::us1_s1_action_menu_full_bleed_hit_coverage`
  - `probes/menu_shell_probe_tests.rs::us1_s2_disabled_menu_row_hover_without_invoke`
  - `probes/task_card_hover_probe_tests.rs::us2_s1_task_card_polish_geometry_and_typography`
  - `probes/dropdown_probe_tests.rs::us3_s1_dropdown_none_and_dot_indicator_mapping`
  - `probes/quick_bar_gate_probe_tests.rs::us4_s1_multi_quick_bar_complete_and_delete_tone`
  - `probes/labels_palette_probe_tests.rs::us5_s1_labels_low_contrast_warning_non_blocking`
  - `probes/colour_picker_assembly_probe_tests.rs::us6_s1_sv_scope_live_accessible_description`
- **Unit / presentation tests**:
  - `src/models.rs`: `dropdown_vocabulary_rows` emits `DropdownIndicator::None` for `unset` and `DropdownIndicator::Dot` with `level_tone`-mirrored `DropdownTone` for the 5 levels.
  - `src/menu.rs`: `multi_quick_bar` includes `TaskComplete` (`Check`, neutral) and trailing `TaskDelete` (`Trash`, danger).
  - `src/presentation.rs`: surface-contrast helper returns `true` for < 3:1 against card surface and `false` for >= 3:1 or invalid hex.
- **Inventory gates**: `icon_mapping`, `widget_policy_inventory`, `seam_inventory`, `source_scan`, `ui_purity_inventory`, `golden_visuals`.
- **Manual**: Visual inspection of all re-baselined golden PNGs in Stage 2/3.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-02-batch1-card-menu-picker-polish-ux-plan.md --gate` exits 0
- [ ] Every P1 story's probe and unit tests pass
- [ ] All re-baselined goldens visually inspected
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] PR description uses `Closes #1689, #1690, #1692, #971, #1445` and `Refs #1503` (never `Closes #1503`)
