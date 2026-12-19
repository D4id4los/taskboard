# [Plan] UX Journey Plan — always-on TextButton border (Decision 26.4, #1867)

<!--
How to use: written from `.artifacts/templates/ux-journey-plan.md`; the
guidance comment STAYS in the copy. Sections 2, 4, 6, 7 use fixed table
headers AND fixed level-2 heading titles — scripts/ux-coverage.sh parses
them. Step IDs are greppable tokens; tests embed them in snake_case
(US-1/S2 -> us1_s2). Cells avoid `|`.
-->

# [Plan] UX Journey Plan — always-on TextButton border (Decision 26.4, #1867)

- **Date**: 2026-12-17
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for extending the always-on border to every normal-size
  TextButton, as drawn on the approved sheet. No implementation
  decisions beyond the command contract.
- **Origin**: operator ruling 2026-12-16 (Decision 26.4, comment on
  issue #1867 — ACCEPTANCE: the operator approved the sheet's option-A
  drawing on 2026-12-16); ruling material
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  Q-1867; sheet `2026-12-16-design-batch-needs-design-mockups.html` §2-1.
- **Status**: ACCEPTED — dispatch may chunk from it (the operator
  ruling is the acceptance).
- **Surfaces touched**:
  `crates/taskboard-ui-slint/ui/widgets/text-button.slint`
  (`border-thickness()`, lines 97-104 — the normal-size arm's
  `0`-at-rest leg); every surface that renders a resting normal-size
  TextButton (the golden corpus re-baseline).
- **Platform scope**: both

## 1. Scope & goals

What the user can now perceive that they couldn't: every normal-size
TextButton reads as pressable AT REST — the border paints always, not
only on hover or keyboard focus. Today `cta` and `compact` emphases
paint always (`text-button.slint:97-104`) but the normal-size arm
returns `0` unless hovered/focused, so large quiet buttons (status
panel's "Restart daemon" / "Refresh") read as plain labels — the exact
failure the #700 ruling was about, recurring on other surfaces.

Non-goals (each with a home):
- No change to border COLOUR rules (hover/focus may still tint — only
  the at-rest thickness leg changes to the always-on value).
- No change to disabled buttons' treatment (the #1674 disabled-label
  law stays; the disabled posture is unchanged).
- No change to the `cta`/`compact` arms (already always-on).
- No token value changes — `Theme.focus-ring-width` reused as-is.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| button.affordance (resting border display on normal-size TextButton) | D US-1 (any normal TextButton hosted on board surfaces) | D US-1 | D US-1 (today/status surfaces) | D US-1 | D US-1 (settings forms) | D US-1 | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | Disabled TextButtons do not gain the at-rest border change (their posture stays the #1674 law) | The affordance is for pressable controls; disabled buttons are not pressable | Existing law #1674 (`text-button.slint` disabled-label block); existing tests pin it |
| R-2 | The border thickness value is the existing `Theme.focus-ring-width` constant — no new token | The sheet's drawing reuses the compact/cta always-on thickness | Issue #1867 ruling comment ("as drawn") |

## 3. User stories

### US-1 — Resting buttons read as pressable

- **Story**: As a kiosk viewer scanning the status panel at rest, I
  want every normal-size button to show its border without hovering,
  so I can tell buttons from plain labels.
- **Platforms**: both
- **Entry points**: any surface rendering a normal-size TextButton at
  rest (status panel, settings forms, confirm surfaces, the widget
  catalogue).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a normal-size TextButton, enabled, not hovered and not
    focused, When it renders, Then its border thickness is the
    always-on value (structural widget-state assertion, not pixel
    text) — verified by probe/golden re-baseline.
  - AC-2: Every committed golden whose frame contains such a resting
    button is re-baselined with the pixel-level cause named (resting
    normal TextButton border appears) — verified by the golden corpus
    update.

## 4. Journey specs

### US-1 — The resting border, everywhere the widget renders

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Status panel verbs (Restart daemon / Refresh twins) | — display only (render at rest) | — display only | Both full-width buttons show their border without interaction | Hover/focus tint behaviour is unchanged on top of the always-on border |
| US-1/S2 | Settings and confirm-surface normal buttons | — display only | — display only | Same always-on border | Disabled buttons keep the #1674 posture (R-1) |
| US-1/S3 | Widget catalogue probe | — display only | — display only | The catalogue's TextButton rows render the at-rest border, pinning the widget in isolation | — |

## 5. Interaction flows

Pure display change — no multi-surface flow; the journey is a render
state, not a dispatch chain.

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/widgets/text-button.slint | TextButton `border-thickness()` normal-size arm (pure display — no affordance dispatches, the border is a render property only) | — | — (no adapter seam; widget-internal render) | — | — | n/a (single shared widget, no row list) | US-1/S1 | crates/taskboard-ui-slint/tests/atlas/surfaces.rs::us1_s1_status_panel_resting_border_golden_rebaseline |
| W-2 | ui/widgets/text-button.slint | the same arm over the settings/confirm surfaces (display only) | — | — | — | — | n/a | US-1/S2 | crates/taskboard-ui-slint/tests/atlas/legacy_remount.rs::us1_s2_settings_confirm_resting_border_golden_rebaseline |
| W-3 | ui/widgets/text-button.slint | the same arm pinned by the widget catalogue (display only) | — | — | — | — | n/a | US-1/S3 | crates/taskboard-ui-slint/tests/atlas/catalogue.rs::us1_s3_widget_catalogue_resting_border_golden_rebaseline |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| — | no new or changed command, request, or ActionId — a pure visual delta inside one shared widget | — | US-1/S1-S3 |

## 8. Verification plan

- **Journey tests** (step-ID-named): the §6 nomination — the golden
  re-baseline is the evidence; the corpus diff is reviewed at stage 3
  with the cause named per golden.
- **Seam tests**: none (no dispatch).
- **Fold/presentation tests**: none (no fold).
- **Kiosk gates**: the widget renders identically on both platforms;
  the 0.5-scale frames are part of the re-baseline — covered by the
  corpus, no extra gate rows.
- **Manual**: contrast/weight of the at-rest border on both palettes
  at 1.0 and 0.5 — judged at the operator's merge-hold render (this
  chunk is merge-held) and the stage-3 walkthrough.

## 9. Definition of done

<!-- Implementation bindings (#1285): the §6 nominations name invented
     evidence fns; the behavior-bearing captures live in the atlas
     binary (the status panel, settings remount and catalogue cells are
     atlas members, not golden_visuals members). Aliased per the gate's
     #1285 law by chunk 10's stage-1 plan
     (.artifacts/plans/2026-12-19-textbutton-resting-border-plan.md §4);
     AC-1's structural half is the widget-probe pin
     tests/probes/widget_framework_probe_tests.rs::
     the_normal_regular_text_button_paints_its_border_at_rest. -->
- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0

test-alias: us1_s1_status_panel_resting_border_golden_rebaseline -> crates/taskboard-ui-slint/tests/atlas/surfaces.rs::the_status_panel_atlas_cell_holds
test-alias: us1_s2_settings_confirm_resting_border_golden_rebaseline -> crates/taskboard-ui-slint/tests/atlas/legacy_remount.rs::the_settings_remount_cells_hold
test-alias: us1_s3_widget_catalogue_resting_border_golden_rebaseline -> crates/taskboard-ui-slint/tests/atlas/catalogue.rs::the_widget_catalogue_cells_hold_across_the_three_scales
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues (none arose)
