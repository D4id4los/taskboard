# M3b Overlay Stacking Contract UX Journey Plan — cross-host stacking for window-level overlay hosts (#1254)

- **Date**: 2026-12-04
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the stacked-host click contract (what a click between
  two mounted window-level overlays does). No implementation decisions
  beyond the command contract.
- **Origin**: backlog issue #1254 (found during #1206's diagnosis; the
  concrete instance's fix lives on `origin/main`:
  `app-window.slint:1183–1199`, the picker's re-anchor keep-alive);
  the M3b design round (round map in the sibling implementation
  plan).
- **Status**: DRAFT — carries the operator rulings R-1…R-3 below;
  dispatch of the contract-changing slice waits for acceptance.
- **Surfaces touched**: `ui/widgets/anchored-overlay.slint` (the
  dismissal underlay `:250–262`), `ui/widgets/modal-dialog-host.slint`
  (the scrim's dismissal TouchArea `:190–210`), the host mounts in
  `ui/app-window.slint`, `docs/widget_interactions.org` (the contract
  doc's home).
- **Platform scope**: desktop (window-level overlay hosts are a
  desktop pointer surface; kiosk renders read-only).

## 1. Scope & goals

What the user gets: a predictable answer to "when two overlays are up
at once, what does a click on the older one do?" — every stacked pair
behaves per one written law instead of per mount-order accident, and
the one pair that exhibited the broken shape (#1206: the picker's
underlay eating the due-editor's clicks) stays fixed by contract, not
by luck.

Non-goals (each with a home):

- **No visual change** — the contract governs hit-testing and mount
  rules, not pixels (except where R-1(b)'s forwarding visibly
  re-routes a click; that IS the ruled change).
- **No re-hosting of the fly-out `ActionMenu` sibling**
  (`app-window.slint:1876–1907` — a plain absolute element sharing
  the menu host's underlay; a sanctioned non-host pattern) unless the
  sweep surfaces a defect; the sweep's verdict is R-2's evidence.
- **No z-order re-ordering** of the sanctioned modal-over-dropdown
  stack (#813, `app-window.slint:1684–1686`, `:2254–2256` — the
  ordering note is the standing law; the sweep re-asserts it, never
  re-litigates it).

## 2. Capability × surface matrix

The "capability" here is pointer behavior over stacked overlays; the
rows are the stacked pairs, not entity verbs (this plan changes no
entity verb — every `StateCommand` cell is a display/cancel-shaped
path that exists today).

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| stack.editor-picker.click-older-panel | — | D (US-1, desktop) | — | — | — | — | — |
| stack.track-panel-grid.click-older-panel | — | — | D (US-2, desktop) | — | — | — | — |
| stack.modal-dropdown.click-flyout | — | D (US-3, desktop) | D (US-3/S3, desktop) | — | D (US-3/S3, desktop) | — | — |
| stack.pair-exclusivity.law | D (US-4, desktop) | D (US-4, desktop) | D (US-4, desktop) | — | D (US-4, desktop) | — | — |

**Rulings** (every deliberate absence + the contract itself):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | THE contract choice for stacked window-level hosts | Option (a) **adapter-level mutual exclusion** — opening a second host closes the first (the editor+picker pair would die as a pair; today they coexist by design). Option (b) **underlay-click forwarding** — an outside click aimed at an older overlay's panel is delivered to that panel instead of dismissing (the host grows a hit-test-through rule; the perceivable change: clicks on a covered older panel act instead of dismissing the newer host). Option (c) **the documented one-host-per-anchor-family law + re-anchor** — the #1206 route generalized: at most one window-level host per anchor family, stacked needs are met by re-anchoring the newer panel onto the older host's realized panel rect (`AnchorMirror` keep-alive, the existing pattern at `app-window.slint:1183–1199`); zero perceivable delta on today's live pairs. RECOMMENDED: (c) — it formalizes what already works, needs no hit-test machinery in the host, and matches the operator's standardise-not-hand-roll direction; (b) is the fallback if the sweep (R-2) finds a pair where re-anchoring cannot express the need (the track-grid pair is that candidate — its grid is anchored INSIDE the older panel, so "don't overlap" is impossible; today's behavior there is "first click dismisses the grid, second click lands", which (c) accepts and documents, (b) would improve, (a) would break) | this plan §3; `docs/widget_interactions.org` (the law's home, landed by the implementation chunk) |
| R-2 | The sweep verdict: every live stacked pair's disposition under the ruled contract | The implementation chunk's stage A produces the exhaustive pair table (candidates verified on `origin/main`: editor-overlay + date-picker `app-window.slint:1166/:1227`; track-entries panel + track-form grid `:1374/:1512`; modal dialogs + dropdown-host `:1447/:1554/:1616` vs `:2258`; menu-host + fly-out `:1814/:1876`; timer-setter/habit-quota exclusivity `:1299/:1318` — UNVERIFIED adapter-side, the sweep settles). Each pair gets: sanctioned-by-law / re-anchored / forward-rebuilt (only under R-1(b)) / made-exclusive. RECOMMENDED: accept the sweep's table as the contract's annex; changes only where the table marks a defect | sibling implementation plan §Stages stage A |
| R-3 | Does the picker re-anchoring law generalize into the host API? | Option (a) yes — document the `AnchorMirror`-keep-alive pattern as THE sanctioned stacking tool (a named pattern in `docs/widget_interactions.org` with its probe); zero new host API. Option (b) partially — grow `AnchoredOverlayHost` with an `anchor: sibling-panel` convenience (a new knob; only if the sweep finds ≥2 more re-anchor sites). RECOMMENDED: (a) — one live site does not justify a knob; revisit if the sweep says otherwise | sibling implementation plan |

## 3. User stories

### US-1 — The date-picker pair keeps working (the #1206 contract face)

- **Story**: As a desktop user editing a task's due date I want the
  calendar picker to never block the editor's fields so that I can
  type and pick in one sitting.
- **Platforms**: desktop
- **Entry points**: the due/scheduled editor's calendar toggle (the
  existing `task-date-picker-toggled` seam).
- **Priority**: P1 (the regression face of the contract; today's
  behavior is the floor).
- **Acceptance**:
  - AC-1: Given the editor overlay mounted and the picker open, When
    the editor's clear affordance is clicked, Then the click reaches
    the editor (never resolves to the picker's dismissal) — verified
    by journey test (the #1206 regression pin, now named in the
    contract's terms).

### US-2 — The track-entries grid over its own panel behaves per the ruled contract

- **Story**: As a desktop user picking a date inside the time-entries
  form I want clicks outside the grid but inside the entries panel to
  do what the ruled contract says (dismiss the grid first, never
  silently lose the click) so that the panel's controls are never
  dead while the grid is open.
- **Platforms**: desktop
- **Entry points**: the form's date-grid toggle (the existing
  `track-form-grid-toggled` seam).
- **Priority**: P1 (the sweep's discriminating pair — whichever
  contract is ruled, this pair's behavior is pinned to it).
- **Acceptance**:
  - AC-1: Given the panel mounted and the grid open, When a click
    lands on the panel area the grid does not cover, Then the outcome
    is the ruled one — (c): the grid dismisses (its underlay) and a
    second click reaches the panel; (b): the panel receives the
    click (forwarding); verified by journey test per the ruled
    outcome.

### US-3 — Dropdowns inside modal dialogs keep their sanctioned order

- **Story**: As a desktop user opening a dropdown inside a modal
  dialog I want the flyout to paint and hit-test above the scrim so
  that modal-embedded pickers work (#813's law).
- **Platforms**: desktop
- **Entry points**: any modal-embedded dropdown (labels form swatch
  menu, priority/urgency pickers, settings rows).
- **Priority**: P1 (the standing order is pinned as part of the
  contract annex).
- **Acceptance**:
  - AC-1: Given a modal mounted and its dropdown open, When a flyout
    row is clicked, Then the row acts (never the modal's dismissal) —
    verified by journey test (the #813 pin, re-asserted by the
    contract's stage A tests).

### US-4 — At most one popover per anchor family (the law's user face)

- **Story**: As a desktop user I want two same-family popovers to
  never fight over one anchor so that no popover mounts in a place
  another popover's underlay makes dead.
- **Platforms**: desktop
- **Entry points**: any popover opener while a same-family popover is
  armed (the sweep's exclusivity rows: timer-setter vs habit-quota —
  UNVERIFIED whether the adapter already excludes them; the sweep
  settles and pins).
- **Priority**: P1 (the law statement + its structural test).
- **Acceptance**:
  - AC-1: Given the sweep's exclusivity table, When a pair marked
    exclusive has its second opener fire, Then the first popover is
    already closed (or closes) and no dead zone exists — verified by
    journey test per the sweep's rows (structural facts, not
    timing).

## 4. Journey specs

### US-1 — editor + picker (the re-anchored pair)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Due editor, calendar button | click toggle | `task-date-picker-toggled` seam (existing) | the picker host mounts re-anchored on the editor panel's realized rect (`app-window.slint:1183–1199`) | Toggling again unmounts the picker |
| US-1/S2 | Editor panel, the clear affordance | click it (through the picker's underlay space) | the editor's existing clear seam | the edit's clear stages/commits per the editor's own law — never the picker's dismissal | Escape closes the picker first, then the editor (today's ladder) |
| US-1/S3 | Picker panel, a day cell | click it | `task-date-day-clicked` (existing) | the date lands in the editor's field | outside click dismisses the picker only (`app-window.slint:1222–1226` — the editor stays armed) |

### US-2 — track panel + grid (the discriminating pair)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Entries panel, the form's grid toggle | click | `track-form-grid-toggled` (existing) | the grid host mounts anchored inside the panel's field rect (`:1512–1537`; the anchor mirror at `track-entries.slint:230–252`) | the toggle flips again |
| US-2/S2 | The panel area the grid does not cover | click (the ruled probe) | per R-1: (c) `track-form-grid-dismiss-requested` then the panel's own row on a second click; (b) the panel's row seam directly | per R-1 — the pinned outcome | Escape dismisses the grid first (the existing doorway arm) |
| US-2/S3 | Grid panel, a day cell | click | `track-form-day-clicked` (existing) | the date lands in the form field | outside click dismisses the grid only |

### US-3 — modal + dropdown (the sanctioned order)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Modal dialog, an embedded dropdown opener | click | the row's existing seam | `DropdownFacts.open` arms; `dropdown-host` mounts ABOVE the scrim (`:2254–2258`, the #813 order) | the dropdown's own dismiss |
| US-3/S2 | Flyout row | click | the row's existing seam | the row acts; the modal stays | the flyout's Escape ladder declines to the modal's |
| US-3/S3 | Settings/detail rows (the twin sites) | as S1/S2 | as S1/S2 | as S1/S2 | as S1/S2 |

### US-4 — family exclusivity (the law's pin)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | Timer row popover armed, the quota opener | fire it | the opener's existing seam | per the sweep's exclusivity row: the opener is inert-while-armed or the first popover closes (pinned, not timing-dependent) | Escape closes the armed popover |

## 5. Interaction flows

```mermaid
flowchart TD
    Older[Older host mounted: editor / track panel / modal] --> Newer[Newer host mounts: picker / grid / dropdown]
    Newer -->|click inside newer panel| NewerActs[the newer panel acts]
    Newer -->|click on older panel, ruled c| DismissNewer[the newer underlay dismisses the newer host only]
    DismissNewer --> SecondClick[second click reaches the older panel]
    Newer -->|click on older panel, ruled b| Forward[the click is forwarded to the older panel]
    Newer -->|click outside both| DismissTop[the topmost host dismisses / the modal's kind rule]
```

State machine (stacked mounting under the ruled contract; N = the
sanctioned stack depth per family):

```mermaid
stateDiagram-v2
    [*] --> OlderMounted
    OlderMounted --> Stacked : newer host mounts (sanctioned family)
    Stacked --> OlderMounted : newer dismissed (underlay / Escape / its commit)
    Stacked --> OlderMounted : click-forward delivered (ruled b only)
    OlderMounted --> [*] : older dismissed / settled
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/app-window.slint | `AnchoredOverlayHost` ×2 (editor, picker) | — pins an EXISTING affordance, nothing new (the pinned seams are task-date-picker-toggled / task-date-day-clicked / date-picker-dismiss-requested) | — existing seams, unchanged | — | — no command (presentation flows only) | the pairs are fixed mounts, not list rows | US-1/S1, US-1/S2, US-1/S3 | tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s1_picker_toggle_mounts_reanchored; tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s2_editor_affordance_click_reaches_editor_under_picker; tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s3_day_click_lands_in_the_editor_field |
| W-2 | ui/app-window.slint + ui/compositions/track-entries.slint | `AnchoredOverlayHost` ×2 (panel, grid) | — pins an EXISTING affordance, nothing new (the pinned seams are track-form-grid-toggled / track-form-day-clicked / track-form-grid-dismiss-requested) | — existing seams, unchanged | — | — no command (presentation flows only) | fixed mounts | US-2/S1, US-2/S2, US-2/S3 | tests/journeys/m3b_overlay_stacking_journeys.rs::us2_s1_grid_toggle_mounts_inside_panel_field; tests/journeys/m3b_overlay_stacking_journeys.rs::us2_s2_panel_click_per_ruled_contract; tests/journeys/m3b_overlay_stacking_journeys.rs::us2_s3_grid_day_click_lands_in_form_field |
| W-3 | ui/app-window.slint | `ModalDialogHost` + `dropdown-host` | — pins an EXISTING affordance (#813's sanctioned order), nothing new | — existing seams, unchanged | — | — no command (presentation flows only) | fixed mounts | US-3/S1, US-3/S2, US-3/S3 | tests/journeys/m3b_overlay_stacking_journeys.rs::us3_s1_dropdown_mounts_above_modal_scrim; tests/journeys/m3b_overlay_stacking_journeys.rs::us3_s2_flyout_row_click_reaches_row_above_modal; tests/journeys/m3b_overlay_stacking_journeys.rs::us3_s3_settings_dropdown_twin_behaves_alike |
| W-4 | docs/widget_interactions.org | — the law doc (no widget) | — | — | — | — display only | n/a | US-4/S1 (the law statement) | tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s1_exclusive_pair_opener_pinned |

All rows are PINS of existing affordances (the template's
new-or-changed bar is deliberately met with "nothing new" — the
chunk's code face is the host/document layer, and under the
recommended R-1(c) no callback or command changes at all); every
row's Callback cell reads as absence with the pinned existing seam
named for the reviewer. Under R-1(b) ONLY, W-1/W-2's host layer grows
the forwarding rule (a host-level hit-test change, no new callbacks —
the wiring delta is inside `anchored-overlay.slint`, discovered by
the same journeys, and §6 is amended by the accepted-ruling erratum
before dispatch).

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| — | — | No new or changed `StateCommand` / `UiRequest` / `ActionId` under R-1(c) (the recommended ruling): the contract is host-layer hit-testing + documented mount law. Under R-1(b) the delta is still callback-free (the host internally re-routes an underlay click to the older host's panel); under R-1(a) the delta is adapter-side mount exclusivity (also callback-free). All three rulings keep §7 empty — the ruling decides host internals, not the command contract. | US-1…US-4 |

## 8. Verification plan

- **Journey tests** (step-ID-named, per-plan file
  `tests/journeys/m3b_overlay_stacking_journeys.rs`, decade band 26 —
  sampled unused per the #1250 convention):
  `us1_s2_editor_affordance_click_reaches_editor_under_picker`,
  `us2_s2_panel_click_per_ruled_contract`,
  `us3_s2_flyout_row_click_reaches_row_above_modal`,
  `us4_s1_exclusive_pair_opener_pinned`.
- **Seam tests**: the sweep's structural pins — for every host mount,
  the mount-order list (source-order assertions over
  `app-window.slint`) locks the sanctioned z-order (#813's note
  becomes a tested fact); the exclusivity table's pairs pin their
  adapter-side presentation states.
- **Fold/presentation tests**: the re-anchor keep-alive's fact writes
  (`DatePickerFacts.picker-anchor-*` mirror) — the existing
  probe/journey set re-run unchanged.
- **Kiosk gates**: n/a (desktop pointer surface).
- **Manual**: the FEEL of the ruled track-grid behavior (whether the
  two-click path reads acceptable) — the walkthrough judges it; a
  MAJOR finding routes back to the operator (the R-1 fallback to
  (b) for this pair).
- **The analyzer**: unchanged — no pixel deltas under R-1(c).

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
  homed
- [ ] The contract law + annex landed in `docs/widget_interactions.org`;
  the census slice updated
- [ ] All matrix absences carry rulings; non-goals homed (the fly-out
  re-hosting stays #1125-adjacent unless the sweep says otherwise)
