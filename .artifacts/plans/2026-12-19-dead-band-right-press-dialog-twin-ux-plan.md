# [Plan] UX Journey Plan — the modal dialog's dead band answers the right press (Decision 54, #2021)

<!--
How to use: written from `.artifacts/templates/ux-journey-plan.md`; the
guidance comment STAYS in the copy. Sections 2, 4, 6, 7 use fixed table
headers AND fixed level-2 heading titles — scripts/ux-coverage.sh parses
them. Step IDs are greppable tokens; tests embed them in snake_case
(US-1/S2 -> us1_s2). Cells avoid `|`.
-->

- **Date**: 2026-12-19
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the modal dialog twin of the nested-overlay dead band's
  right-button half. No implementation decisions beyond the command
  contract.
- **Origin**: operator ruling 2026-12-19 (Decision 54, option a on
  issue #2021 — ACCEPTANCE: the ruling IS the acceptance; no new
  mockup, the interaction is the ruled one). It extends the accepted
  sibling plan
  `.artifacts/plans/2026-12-17-rulings-wave-1-dead-band-right-press-ux-plan.md`
  (Decision 26.6, #1902, landed as PR #2024) whose US-1 ladder this
  plan continues with steps S5–S7; ruling material
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`.
- **Status**: ACCEPTED — dispatch may chunk from it (the operator
  ruling is the acceptance).
- **Surfaces touched**:
  `crates/taskboard-ui-slint/ui/widgets/modal-dialog-host.slint`
  (the #1823 panel-root dead space, lines ~278-284) and its two
  nested-child mounts, `ui/app-window.slint` `capture-host` (~:2342)
  and `track-entries-modal-host` (~:1774) — the mount routes are
  reused unchanged.
- **Platform scope**: desktop pointer (the kiosk renders read-only —
  the track entries overlay refuses on kiosk, the existing kiosk gate;
  the CLI has no pointer surface)

## 1. Scope & goals

What the user can now do that they couldn't: close ONLY the open
child overlay with a right-button press on a modal dialog's dead
space — the pixels the LEFT click already treats as "close the child"
(the #1823 C-4(a) knob). Today the modal host's dead space handles
`clicked` (left release) only
(`modal-dialog-host.slint:278-284`); the scrim's right-button-down
route exists (`modal-dialog-host.slint:226-235`, resolving by kind,
child-first at the mount while a child holds) but has no dead-band
half, so a right press there is silently absorbed. The anchored
family gained its half in the sibling round (Decision 26.6); this is
its modal twin (Decision 54).

Non-goals (each with a home):
- No change to the scrim's kind resolution on either button — the
  modal scrim keeps resolving `accepted`/`dismissed` (child-first at
  the mount while a child holds) — existing law, already probed
  (us3_s2's scrim legs).
- No change to the left-click C-4(a) behaviour — untouched (its
  capture leg is pinned by us3_s2's dead-space leg; the track-modal
  face's band pin is this round's S7).
- No change to `AnchoredOverlayHost`/`ChildOverlayPanel` (the landed
  twin's surfaces) and no change to the childless `ModalDialogHost`
  mounts (labels, recur, export, palette, habit-history, undo-picker
  — the `child-open` default keeps them byte-identical).

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| overlay.dismiss_child (right press on the modal dead band) | — (R-3) | — (R-3; the modal face excludes task-detail — the detail face's band is the landed twin's surface) | X US-1 (the track-entries modal face, #1711 centered mount) | — (R-3) | — (R-3) | X US-1 (capture-host's target dropdown, the #1823 knob) | — (R-3) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | A right press on the modal SCRIM still resolves the dialog by kind — `accepted`/`dismissed` (child-first at the mount while a child holds) — not just the child | The scrim is the established light-dismiss surface for both buttons on every host; only the dead band gains the child-only half | Existing law (`modal-dialog-host.slint:226-235`); pinned by us3_s2's scrim legs and this round's S6 control |
| R-2 | The dead band's LEFT click keeps its existing C-4(a) routing — unchanged | The ruling extends the grammar, it does not revise the left law | Issue #1902 / the C-4(a) ruling; us3_s2's dead-space leg + this round's S7 |
| R-3 | Desktop pointer law: no CLI cell (the CLI has no pointer surface) and no kiosk cells (the kiosk renders read-only; the entries overlay refuses on kiosk — the existing gate) | The wave-1 plan's R-4 carried over; the modal twin adds no new surface class | this plan (structural) |

## 3. User stories

### US-1 — Right press on the modal dead band closes only the child

- **Story**: When a child overlay is open over a modal dialog and I
  right-press the dialog's empty space, I want only the child to
  close, so the right hand learns the same lesson the left hand
  already knows on those pixels.
- **Platforms**: desktop (kiosk renders read-only)
- **Entry points**: any modal host with a nested child (the two
  mounts that bind `child-open`): the capture dialog's target-board
  dropdown and the track-entries centered modal's grid/quick-list
  children.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a nested child open over a modal dialog, When a
    right-button DOWN lands on the dialog's dead space, Then
    `child-dismissed` fires and the dialog stays open — verified by
    journey test (per mount).
  - AC-2: Given no child open, When a right-button DOWN lands on the
    dead band, Then nothing dismisses (the guard; the scrim's
    resolution stays reachable as the positive control) — verified by
    journey test.
  - AC-3: The left-click routing on the same pixels is unchanged and
    both hands agree — verified by journey test (the track-modal
    face's pairing pin; the capture face's left leg is the existing
    us3_s2 pin).

## 4. Journey specs

### US-1 — Right press resolves the child, the dialog survives

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S5 | Modal dialog dead band (child open; capture-host and track-entries-modal-host legs) | Right-button DOWN on the dead space | the dead band's dismissal route to `child-dismissed` (the widget-level callback both mounts already consume) | Only the child closes; the dialog stays open and armed; zero commands | The press lands on the child's own panel instead: the child's interactive content consumes it (unchanged) |
| US-1/S6 | Modal dialog dead band (no child) | Right-button DOWN on the dead space | — (the guard `child-open` keeps the route inert) | Nothing closes; zero commands. Positive control on the same journey: a right press on the SCRIM resolves the whole dialog (R-1) | — |
| US-1/S7 | Modal dialog dead band (child open) | LEFT click on the dead band | the existing `clicked` route to `child-dismissed` | Only the child closes — the C-4(a) law, unchanged; the child re-opens and the right press answers with the same outcome (both hands, one lesson) | — |

## 5. Interaction flows

```mermaid
flowchart TD
    P[Right press] --> Q{Where does it land?}
    Q -->|modal scrim| W[accepted/dismissed by kind, child-first while a child holds — unchanged, R-1]
    Q -->|modal dead band, child open| X[child-dismissed: only the child closes, US-1/S5]
    Q -->|modal dead band, no child| Y[inert, US-1/S6]
    Q -->|modal dead band, left click| Z[the existing C-4(a) route, unchanged, US-1/S7]
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/widgets/modal-dialog-host.slint | panel-root dead-band TouchArea (`deadspace`, widget-level `child-dismissed` — consumed by the `capture-host` and `track-entries-modal-host` instantiation sites in app-window.slint, no window-level seam; no command: the row is pure navigation/dismiss, see the steps) | — | the existing C-4(a) dismissal routing, reused unchanged | — | — | n/a (widget-internal gesture) | US-1/S5 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s5_right_press_on_modal_dead_band_closes_only_child |
| W-2 | ui/widgets/modal-dialog-host.slint | the same dead band's `child-open` guard (the childless band keeps absorbing both hands; the scrim control proves the host live; no command) | — | the guard, byte-identical default | — | — | n/a (widget-internal gesture) | US-1/S6 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s6_right_press_on_modal_dead_band_with_no_child_is_inert |
| W-3 | ui/widgets/modal-dialog-host.slint | the same dead band's left-click route (unchanged, the pairing pin — the track-modal face's band had no pin; no command) | — | the existing `clicked` route | — | — | n/a (widget-internal gesture) | US-1/S7 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s7_modal_dead_band_answers_both_hands |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| — | no new or changed command, callback, or ActionId — the modal host already exposes `child-dismissed` and both mounts already consume it; the delta is the dead band's right-button-down event leg only | — | US-1/S5 |

## 8. Verification plan

- **Journey tests** (step-ID-named): the three nominations in §6 —
  new legs in `m3b_overlay_stacking_journeys.rs` (the capture legs on
  the file's proven capture fixture; the track-modal legs on the
  batch2b typed recipe: Today walk, the #1638 `HabitHistory` →
  `TaskTrackEntries` flip, the #1711 centered mount), driving the
  harness's synthetic pointer events (`right_press_at` = the bare
  DOWN half).
- **Seam tests**: none new — `child-dismissed` reaches the existing
  mount routes (capture: `DropdownFacts.open = false`; track-modal:
  quick-then-grid), typed outcome = the child's open flag false, the
  dialog's true.
- **Fold/presentation tests**: none (no fold changes).
- **Kiosk gates**: the dead band renders on both platforms; the
  right-press half is pointer hardware — no kiosk-visibility delta;
  the entries overlay's existing kiosk refusal is untouched.
- **Manual**: feel/symmetry of the right-press grammar — judged at
  the stage-3 walkthrough (no merge-hold render: nothing changes at
  rest; the operator's ruling covers the behaviour).

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues (none arose)
