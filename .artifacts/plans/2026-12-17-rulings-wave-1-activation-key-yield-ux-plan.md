# [Plan] UX Journey Plan — activation key yield on the toolbar (Decision 26.7, #1926)

<!--
How to use: written from `.artifacts/templates/ux-journey-plan.md`; the
guidance comment STAYS in the copy. Sections 2, 4, 6, 7 use fixed table
headers AND fixed level-2 heading titles — scripts/ux-coverage.sh parses
them. Step IDs are greppable tokens; tests embed them in snake_case
(US-1/S2 -> us1_s2). Cells avoid `|`.
-->

# [Plan] UX Journey Plan — activation key yield on the toolbar (Decision 26.7, #1926)

- **Date**: 2026-12-17
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the view chain yielding Return/Space to a focused
  activation widget, piloted on the toolbar's SegmentedControl. No
  implementation decisions beyond the command contract.
- **Origin**: operator ruling 2026-12-16 (Decision 26.7, comment on
  issue #1926 — ACCEPTANCE: the operator approved the sheet's drawing
  on 2026-12-16); ruling material
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  Q-1926; sheet `2026-12-16-design-batch-needs-design-mockups.html` §2-4.
- **Status**: ACCEPTED — dispatch may chunk from it (the operator
  ruling is the acceptance).
- **Surfaces touched**: the key-root capture (installed from the Rust
  adapter, `ui/app-window.slint` key-root; the adapter's key routing in
  `crates/taskboard-ui-slint/src/adapter/sync.rs` + `resolver.rs`),
  the toolbar switcher segments
  (`ui/compositions/toolbar.slint`,
  `ui/widgets/segmented-control.slint` + the `RadioStop` raw-key half,
  `ui/widgets/focus-stops.slint:32-40`).
- **Platform scope**: both

## 1. Scope & goals

What the user can now do that they couldn't: focus a toolbar view
segment with Tab and activate it with Return or Space. Today the
AppWindow key-root capture intercepts every stroke bound in the
visible view chain BEFORE the focused widget sees it (the §5.1 capture
law); on Board/Today the chain binds Return (`HabitEdit`,
`presets.rs:287`) and Space (`TaskComplete`, `presets.rs:688,707`), so
the standard focus-then-activate grammar silently does something else
and focus jumps. The pilot narrows the capture law for exactly the two
activation strokes when an activation stop widget
(`RadioStop`/`ActivationStop`/CheckBox) holds focus — toolbar only per
the ruling's phasing.

Non-goals (each with a home):
- No generalisation to every focusable control yet — the ruling
  pilots on the toolbar; widening is a measured follow-up. Home: the
  chunk's report names the widening candidates; a backlog issue if the
  pilot surfaces demand.
- No change to any non-activation stroke's capture (the view chain
  keeps every other binding).
- No change to the RadioStop raw-key half where the chain leaves the
  strokes unbound (the M2c grammar, `focus-stops.slint:32-40`) —
  journey `us91_s2` stays green.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| view.pick (activate a focused toolbar segment with Return/Space) | E US-1 (the toolbar rides every main view, including Board) | — | E US-1 (same toolbar over Today) | E US-1 (same toolbar) | E US-1 (same toolbar) | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | When NO activation widget holds focus, Return/Space keep their view-chain bindings exactly (HabitEdit / TaskComplete unchanged) | The capture law yields only when an activation stop holds focus; the chains' item verbs are untouched | The ruling's option-A text; the existing keymap journeys pin it |
| R-2 | Non-activation widgets (labels, read-only rows) do not receive the yield in this pilot — the capture keeps them out | Pilot scope: toolbar only, per the ruling's phasing | Issue #1926 ruling comment; widening candidates recorded in the chunk report |

## 3. User stories

### US-1 — Keyboard pick of a toolbar segment

- **Story**: As a keyboard (or screen-reader) user, when I Tab onto a
  toolbar view segment I want Return or Space to pick it, so the
  universal focus-then-activate grammar works on the main views.
- **Platforms**: both
- **Entry points**: the toolbar's SegmentedControl segments (Board /
  Today switcher), reached by Tab order from anywhere on the main
  views.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the Board segment holds focus, When Return is pressed,
    Then the segment activates (the view switches, typed outcome) and
    the chain's Return binding does NOT fire — verified by journey
    test.
  - AC-2: Given the Today segment holds focus, When Space is pressed,
    Then the segment activates likewise — verified by journey test.
  - AC-3: Given no activation widget holds focus, When Return/Space is
    pressed on the Today/Board chain, Then the chain's own verbs fire
    exactly as today — verified by the existing keymap journeys
    staying green.

## 4. Journey specs

### US-1 — Return/Space pick the focused segment

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Toolbar SegmentedControl | Tab until a segment holds focus | — display only | The segment shows its focused state (the RadioStop focus ring) | Shift+Tab walks back out (existing tab-stop grammar) |
| US-1/S2 | Focused Board segment | Press Return | the segment's activation (the existing `switcher-board-clicked` path — the raw-key half fires `activated()`) | The Board view is picked; focus lands per the view switch's restore law | If the capture consult fails to yield (a regression), the chain's HabitEdit binding would fire instead — pinned impossible by AC-1's negative assertion |
| US-1/S3 | Focused Today segment | Press Space | the segment's activation (`switcher-today-clicked` path) | The Today view is picked | Same negative pin for Space (the chain's TaskComplete must not fire) |
| US-1/S4 | Any main view, no focused stop widget | Press Return / Space | the existing view-chain bindings (unchanged) | The chain's verb fires (HabitEdit / TaskComplete) exactly as today | — |

## 5. Interaction flows

```mermaid
flowchart TD
    K[Return or Space pressed] --> C{key-root capture consult}
    C -->|an activation stop holds focus| Y[yield: the widget's raw-key half fires activated]
    Y --> A[segment picks the view, US-1/S2-S3]
    C -->|no activation stop focused| N[the view chain resolves the stroke as today]
    N --> V[HabitEdit / TaskComplete etc., US-1/S4]
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | src/adapter/sync.rs + src/resolver.rs | the key-root capture consult (no slint callback — the delta is the capture's yield consult ahead of the chain resolution; no command — activation dispatches through the segments' own pick path, see the steps) | — | the adapter's key routing (the same seam the §5.1 capture law is installed from) | — | — | n/a (window-level key routing; the focused-stop consult is the contract) | US-1/S2 | crates/taskboard-ui-slint/tests/journeys/toolbar_activation_journeys.rs::us1_s2_return_picks_the_focused_board_segment |
| W-2 | ui/widgets/focus-stops.slint | RadioStop raw-key half (unchanged, `focus-stops.slint:32-40` — fires the segment's pick path; no command) | toolbar-switcher-today-clicked | unchanged (the raw-key half routes to the segment's existing pick path) | — | — | n/a | US-1/S3 | crates/taskboard-ui-slint/tests/journeys/toolbar_activation_journeys.rs::us1_s3_space_picks_the_focused_today_segment |
| W-3 | ui/compositions/toolbar.slint | view switcher segments (the today twin `toolbar-switcher-today-clicked` rides the same seams; no command) | toolbar-switcher-board-clicked | adapter/seams/toolbar.rs on_toolbar_switcher_board_clicked / on_toolbar_switcher_today_clicked (existing seams, unchanged) | — | — | n/a | US-1/S4 | crates/taskboard-ui-slint/tests/journeys/toolbar_activation_journeys.rs::us1_s4_chain_verbs_fire_when_no_stop_is_focused |
| W-4 | ui/widgets/focus-stops.slint | the segment stop's focus ring (display only — no dispatch; the Commands cell is empty because tabbing only moves focus) | — | the tab-stop focus machinery, unchanged | — | — | n/a | US-1/S1 | crates/taskboard-ui-slint/tests/journeys/toolbar_activation_journeys.rs::us1_s1_tab_focuses_the_board_segment |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| — | no new or changed command, request, or ActionId — the delta is the capture's yield consult; activation rides the segments' existing seams | — | US-1/S2, US-1/S3, US-1/S4 |

## 8. Verification plan

- **Journey tests** (step-ID-named):
  `crates/taskboard-ui-slint/tests/journeys/toolbar_activation_journeys.rs`
  (new file; synthetic key events through the harness; assertions are
  typed — the picked view and the absence of the chain verb's effect).
- **Seam tests**: the existing `switcher-*-clicked` adapter seams are
  unchanged; the journey asserts their effect.
- **Fold/presentation tests**: the existing keymap consistency tests
  (the M2c `us91_s2` journey and the keymap suites) must stay green —
  the yield must not change any chain binding's table.
- **Kiosk gates**: keyboard routing is input-layer, identical on both
  platforms — no gate rows.
- **Manual**: focus ring visibility on the segments while focused —
  judged at the stage-3 walkthrough and the operator's merge-hold
  render. `docs/architecture.org` §5.1's capture law gains the
  recorded yield exception (a chunk deliverable, not a test).

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues (the widening candidates are
  recorded in the chunk report; a `backlog:` issue if demand surfaces)
