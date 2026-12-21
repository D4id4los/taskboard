# [Plan] UX Journey Plan — habit move dropdown rule (Decision 26.1, #1968)

<!--
How to use: written from `.artifacts/templates/ux-journey-plan.md`; the
guidance comment STAYS in the copy. Sections 2, 4, 6, 7 use fixed table
headers AND fixed level-2 heading titles — scripts/ux-coverage.sh parses
them. Step IDs are greppable tokens; tests embed them in snake_case
(US-1/S2 -> us1_s2). Cells avoid `|`.
-->

# [Plan] UX Journey Plan — habit move dropdown rule (Decision 26.1, #1968)

- **Date**: 2026-12-17
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the habit edit form's Board row: the move dropdown is
  offered whenever at least one active board the habit is not in
  exists; the closed field names the current board with its status;
  the open list shows only active boards. No implementation decisions
  beyond the command contract.
- **Origin**: operator ruling 2026-12-16 (Decision 26.1, comment on
  issue #1968 — ACCEPTANCE: the operator approved the sheet's drawing
  on 2026-12-16); ruling material
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  Q-1968; sheet `2026-12-16-design-batch-needs-design-mockups.html`.
- **Status**: ACCEPTED — dispatch may chunk from it (the operator
  ruling is the acceptance).
- **Surfaces touched**: the habit edit form's Board row
  (`crates/taskboard-ui-slint/ui/views/task-view.slint`
  `DropdownConsumer.habit-edit-board` consumer; the fold
  `habit_edit_board_projection`,
  `crates/taskboard-ui-slint/src/presentation.rs:10060-10096`).
- **Platform scope**: desktop / kiosk / both (the habit edit form
  renders on both; no kiosk divergence below)

## 1. Scope & goals

What the user can now do that they couldn't: rescue a habit sitting on
an archived (or otherwise not-live) board when only ONE active board
exists — today the picker is offered only when `options.len() > 1`
(`presentation.rs:10094`), so with one live board the form renders a
read-only field naming the dead board and the move is unreachable in
the GUI. Additionally the closed field makes the current board's
status visible (e.g. "Home renos (archived)") instead of the bare
title.

Non-goals (each with a home):
- No change to the create-habit board picker's "one option is no
  offer" law — only the edit row's offer rule changes (ruling text).
- No change to the staged-pick death law (a staged pick whose board
  died selects nothing) — already pinned,
  `presentation.rs:10076-10083`. Home: existing tests, no new work.
- No CLI change — `habits update --board` (#1766 chunk 5) already
  covers automation.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| habit.move_board (edit form) | — (habit edit form opens over the habit's surface; the row lives in the shared edit form) | E US-1 (the dropdown offer + pick) | E US-1 (same edit form when opened from Today) | — | — | — | E (existing `habits update --board`, out of scope here) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | When NO active board exists that the habit is not in (the habit is on the sole active board), the dropdown is NOT offered — the row stays read-only | The ruled rule is "at least one ACTIVE board the habit is not in exists"; zero such boards means nothing to move to | This plan (the ruling's own boundary); the chunk's tests pin it |
| R-2 | The open list NEVER contains the current (possibly archived) board — only active boards are options | Ruling: "when opened, it lists ONLY the active boards as options" | Issue #1968 ruling comment |

## 3. User stories

### US-1 — Rescue a habit from a dead board with one live alternative

- **Story**: As a user whose habit sits on an archived board, I want
  the edit form to offer the board dropdown even when only one active
  board exists, so I can move the habit back onto a visible board.
- **Platforms**: both
- **Entry points**: the habit edit form's Board row (the
  `habit-edit-board` dropdown consumer); opened via the habit edit
  verb from the Today/Board surfaces (existing entry points,
  `habit_board_reassign_journeys.rs` opener).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given one archived current board and exactly one live board
    the habit is not in, When the edit form renders, Then the fold
    offers the picker (`picker_offered == true`) — verified by
    journey test.
  - AC-2: Given the picker offered and the user picks the live board,
    When saving, Then the habit's board is re-homed (a
    `StateCommand::UpdateHabit` with the staged board lands) —
    verified by journey test.
  - AC-3: Given the habit sits on the sole active board (no
    alternative), When the edit form renders, Then the picker is not
    offered and the row stays read-only — verified by fold test.

### US-2 — The closed field names the current board with its status

- **Story**: When I open the edit form of a habit on an archived
  board, I want the closed Board row to read the board's name with its
  status (e.g. "Home renos (archived)"), so the system state is clear
  before I open anything.
- **Platforms**: both
- **Entry points**: the same edit form, closed-field render.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an archived current board, When the fold renders the
    closed field, Then the label equals the board title AND the
    projection carries an explicit archived flag (the row composes the
    status suffix from the flag — the exact copy is presentation
    formatting, asserted structurally, never by text equality) —
    verified by fold test.
  - AC-2: Given a live current board, When the fold renders, Then the
    label equals the board title with no status flag — verified by
    fold test (the existing empty-label and read-only pins
    (`presentation.rs:13920`, `:13958`) stay green).

## 4. Journey specs

### US-1 — Rescue move with a single live alternative

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Habit edit form, Board row | Open the editor on a habit whose board is archived with one live alternative | — display only (the fold's `picker_offered` is true; the row renders the dropdown affordance) | The dropdown affordance renders (previously a read-only field) | If no alternative exists the affordance is absent (R-1) — the row stays read-only; the user's escape is the CLI or creating a board |
| US-1/S2 | Board row dropdown | Open the list | — display only | The list shows ONLY active boards (R-2); the current archived board is not an option | An empty roster cannot occur when the picker is offered (the offer rule implies at least one option) |
| US-1/S3 | Board row dropdown option | Pick the live board | `habit-edit-board-picked(index)` (existing window callback) | The pick is staged in the draft; the row shows the staged selection | The staged board dies before save: the staged-and-dead pick selects NOTHING (the existing staged-pick death law, `presentation.rs:10076-10083`) |
| US-1/S4 | Edit form save | Save the move | `StateCommand::UpdateHabit` (existing board leg) | The habit is re-homed onto the picked live board; the editor closes | The engine's typed rejections apply unchanged (board-not-live etc.); no new rejection path |

### US-2 — Closed field names the current board with status

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Habit edit form, Board row (closed) | Open the editor on a habit whose board is archived | — display only | The closed field reads the board title with the archived status visible; the archived flag rides the projection | Current board missing entirely (deleted/unknown): the existing empty-label posture is unchanged (`presentation.rs:10077-10089`) — no status suffix on an empty label |
| US-2/S2 | Habit edit form, Board row (closed) | Open the editor on a habit whose board is live | — display only | The closed field reads the bare title; no status flag | A board that dies while the form is open re-derives the fold on the next state publish — the row re-renders per US-2/S1 |

## 5. Interaction flows

```mermaid
flowchart TD
    E[Open habit edit form] --> F{habit_edit_board_projection}
    F -->|>=1 active board the habit is not in| P[dropdown offered, US-1/S1]
    F -->|no alternative, current archived| R[read-only field + status suffix, US-2/S1]
    F -->|no alternative, current live| R2[read-only field, bare title, R-1]
    P --> L[open list: active boards only, US-1/S2]
    L --> K[pick stages the draft, US-1/S3]
    K --> S[save: UpdateHabit board leg, US-1/S4]
    K -->|staged board died| N[selects nothing, existing law]
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/views/task-view.slint | habit edit Board row dropdown | habit-edit-board-picked | adapter/sync.rs on_habit_edit_board_picked (existing seam, unchanged) | — | StateCommand::UpdateHabit | option index (`int`) into `habit_edit_board_options` | US-1/S3 | crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s3_pick_stages_the_draft |
| W-2 | ui/views/task-view.slint | habit edit Board row dropdown (the save arm) | habit-edit-board-picked | adapter/sync.rs on_habit_edit_board_picked (same seam) | — | StateCommand::UpdateHabit | option index (`int`) | US-1/S4 | crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s4_save_re_homes_via_update_habit |
| W-2 | src/presentation.rs | habit_edit_board_projection fold — offer rule (no callback: the fold only derives the row's affordance state, display only) | — | the fold's output feeds the row's affordance + label properties | — | — | — | US-1/S1 | crates/taskboard-ui-slint/src/presentation.rs::us1_s1_picker_offered_for_single_live_alternative |
| W-3 | src/presentation.rs | habit_edit_board_projection fold — options contents (display only) | — | as W-2 | — | — | — | US-1/S2 | crates/taskboard-ui-slint/src/presentation.rs::us1_s2_open_list_active_boards_only |
| W-5 | src/presentation.rs | habit_edit_board_projection fold — status flag (display only) | — | the flag rides the projection struct to the row | — | — | — | US-2/S1 | crates/taskboard-ui-slint/src/presentation.rs::us2_s1_archived_current_board_flag |
| W-6 | src/presentation.rs | habit_edit_board_projection fold — live-board no-flag twin (display only) | — | as W-5 | — | — | — | US-2/S2 | crates/taskboard-ui-slint/src/presentation.rs::us2_s2_live_current_board_no_flag |
| W-7 | src/presentation.rs | habit_edit_board_projection fold — sole-active-board pin (display only) | — | as W-2 | — | — | — | US-1/S1 (the R-1 escape arm) | crates/taskboard-ui-slint/src/presentation.rs::us1_s1_hides_picker_when_no_alternative_exists |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | UpdateHabit | existing command reused verbatim, no payload change — the board field set to the picked live board | US-1/S4 |

## 8. Verification plan

- **Journey tests** (step-ID-named; two tests, one behavior each —
  AMENDED 2026-12-21, #2029: this bullet previously named one combined
  test that no fn bears; the landed pair follows §6's nominations and
  the one-behavior-one-test law):
  `crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s3_pick_stages_the_draft`
  and
  `crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s4_save_re_homes_via_update_habit`
  (shared fixture: one archived + one live board, habit on the archived
  one; S3 asserts the pick stages with zero commands, S4 asserts the
  save re-homes via the landed `StateCommand::UpdateHabit`).
- **Seam tests**: the existing `habit-edit-board-picked` adapter seam
  is unchanged; the journey's save step asserts the landed
  `StateCommand::UpdateHabit` (typed outcome).
- **Fold/presentation tests**: W-2/W-3/W-4 — enum/flag assertions
  (`picker_offered`, the new archived flag, options contents), never
  label-text equality; the existing pins
  `habit_edit_board_projection_missing_current_board_renders_empty_label`
  (`presentation.rs:13958`) and the archived read-only pin
  (`presentation.rs:13920`) must stay green.
- **Kiosk gates**: the edit form renders identically on kiosk; no
  affordance is desktop-only — no gate rows.
- **Manual**: the suffix rendering ("Home renos (archived)") is
  presentation formatting judged at the stage-3 walkthrough; the merge
  hold shows the operator the real-widget render.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues (none arose — the non-goals
  above all have existing homes)
