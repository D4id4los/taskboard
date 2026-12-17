# [Plan] UX Journey Plan — dead-band right press closes only the child (Decision 26.6, #1902)

<!--
How to use: written from `.artifacts/templates/ux-journey-plan.md`; the
guidance comment STAYS in the copy. Sections 2, 4, 6, 7 use fixed table
headers AND fixed level-2 heading titles — scripts/ux-coverage.sh parses
them. Step IDs are greppable tokens; tests embed them in snake_case
(US-1/S2 -> us1_s2). Cells avoid `|`.
-->

# [Plan] UX Journey Plan — dead-band right press closes only the child (Decision 26.6, #1902)

- **Date**: 2026-12-17
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the nested-overlay dead band's right-button half. No
  implementation decisions beyond the command contract.
- **Origin**: operator ruling 2026-12-16 (Decision 26.6, comment on
  issue #1902 — ACCEPTANCE: the operator approved the sheet's drawing
  on 2026-12-16); ruling material
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  Q-1902; sheet `2026-12-16-design-batch-needs-design-mockups.html` §2-3.
- **Status**: ACCEPTED — dispatch may chunk from it (the operator
  ruling is the acceptance).
- **Surfaces touched**:
  `crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint`
  (parent dead band, lines ~345-349),
  `crates/taskboard-ui-slint/ui/widgets/child-overlay-panel.slint`
  (lines ~204-207).
- **Platform scope**: both

## 1. Scope & goals

What the user can now do that they couldn't: close ONLY the open child
overlay with a right-button press on the parent panel's dead band —
the pixels the LEFT click already treats as "close the child"
(C-4(a)). Today the dead band's `TouchArea` handles `clicked` (left
release) only (`anchored-overlay.slint:345-349`,
`child-overlay-panel.slint:204-207`); the light-dismiss family's
right-button-down route exists on the underlay/scrim
(`anchored-overlay.slint:174-177,270-273`) but has no dead-band half,
so a right press there is silently absorbed.

Non-goals (each with a home):
- No change to the scrim/underlay dismissal (right press there still
  dismisses the whole overlay) — existing law, already probed.
- No change to the left-click C-4(a) behaviour — untouched.
- No change to `on-anchor` overlays (no dead band there) — the
  guards `placement != OverlayPlacement.on-anchor` stay.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| overlay.dismiss_child (right press on parent dead band) | X US-1 (board-hosted nested overlays) | X US-1 (task-detail-hosted nested overlays) | X US-1 (today-hosted nested overlays) | — | — | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | A right press on the SCRIM still dismisses the whole overlay (parent included) — not just the child | The scrim is the established light-dismiss surface for both buttons; only the dead band gains the child-only half | Existing law (`anchored-overlay.slint:174-177`); already pinned by probes |
| R-2 | The dead band's LEFT click keeps its existing C-4(a) routing — unchanged | The ruling extends the grammar, it does not revise the left law | Issue #1902 / the C-4(a) ruling; existing probes |

## 3. User stories

### US-1 — Right press on the dead band closes only the child

- **Story**: When a child overlay is open over a parent panel and I
  right-press the parent's empty space, I want only the child to
  close, so the right hand learns the same lesson the left hand
  already knows on those pixels.
- **Platforms**: both
- **Entry points**: any nested-overlay host (parent panel with an open
  child): the board, task detail, and today hosts that mount
  `AnchoredOverlay`/`ChildOverlayPanel` nesting.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a nested overlay open, When a right-button DOWN lands
    on the parent's dead band, Then `child-dismissed` fires and the
    parent stays open — verified by journey test (per host family).
  - AC-2: Given no child open, When a right-button down lands on the
    dead band, Then nothing dismisses — verified by journey test.
  - AC-3: The left-click routing on the same pixels is unchanged —
    verified by the existing probes staying green.

## 4. Journey specs

### US-1 — Right press resolves the child, the parent survives

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Parent panel dead band (child open) | Right-button DOWN on the dead band | the dead band's dismissal route to `child-dismissed` (the widget-level callback both hosts already expose) | Only the child closes; the parent overlay stays open and armed | The press lands on the child's own panel instead: the child's interactive content consumes it (unchanged) |
| US-1/S2 | Parent panel dead band (no child) | Right-button DOWN on the dead band | — (the guard `child-open` keeps the route inert) | Nothing closes | — |
| US-1/S3 | Scrim/underlay (the contrast twin) | Right-button DOWN on the scrim | the existing underlay dismissal (`root.dismissed()`) | The WHOLE overlay closes — unchanged | — |
| US-1/S4 | Parent panel dead band (child open) | LEFT click on the dead band | the existing `clicked` route to `child-dismissed` | Only the child closes — the C-4(a) law, unchanged | — |

## 5. Interaction flows

```mermaid
flowchart TD
    P[Right press] --> Q{Where does it land?}
    Q -->|scrim / underlay| W[dismiss the whole overlay, unchanged]
    Q -->|parent dead band, child open| X[child-dismissed: only the child closes, US-1/S1]
    Q -->|parent dead band, no child| Y[inert, US-1/S2]
    Q -->|child panel| Z[the child's content consumes it, unchanged]
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/widgets/anchored-overlay.slint | parent dead-band TouchArea (`deadspace`, widget-level `child-dismissed` — consumed by the host instantiation sites in app-window.slint, no window-level seam; no command: the row is pure navigation/dismiss, see the steps) | — | the existing C-4(a) dismissal routing, reused unchanged | — | — | n/a (widget-internal gesture) | US-1/S1 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s1_right_press_on_parent_dead_band_closes_only_child |
| W-2 | ui/widgets/child-overlay-panel.slint | child host dead-band TouchArea (`deadspace`, widget-level `child-dismissed`; no command — pure navigation/dismiss per the steps) | — | the same C-4(a) routing | — | — | n/a (widget-internal gesture) | US-1/S2 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s2_right_press_with_no_child_open_is_inert |
| W-3 | ui/widgets/anchored-overlay.slint | the scrim/underlay (the contrast twin — unchanged; no command) | — | the existing underlay dismissal | — | — | n/a | US-1/S3 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s3_right_press_on_scrim_dismisses_the_whole_overlay |
| W-4 | ui/widgets/anchored-overlay.slint | parent dead-band left-click route (unchanged; no command) | — | the existing `clicked` route | — | — | n/a | US-1/S4 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s4_left_click_on_dead_band_unchanged |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| — | no new or changed command, callback, or ActionId — both hosts already expose `child-dismissed`; the delta is the dead band's right-button-down event leg only | — | US-1/S1 |

## 8. Verification plan

- **Journey tests** (step-ID-named): the two nominations in §6 — new
  legs in `m3b_overlay_stacking_journeys.rs` (one per host family),
  driving the harness's synthetic pointer events.
- **Seam tests**: `child-dismissed` reaches the existing adapter seam;
  typed outcome = the child's open flag false, the parent's true.
- **Fold/presentation tests**: none beyond the journeys (no fold
  changes).
- **Kiosk gates**: the dead band renders on both platforms; the
  right-press half is pointer hardware, no kiosk-visibility delta —
  no gate rows.
- **Manual**: feel/symmetry of the right-press grammar — judged at
  the stage-3 walkthrough and the operator's merge-hold render.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues (none arose)
