# [Plan] UX Journey Plan — Habit target-board reassign (#1766)

<!-- Written from the ux-journey-plan.md template; guidance comment
retained per the template's own instruction. -->

- **Date**: 2026-12-14
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for reassigning a habit's target board from the habit edit
  form. No implementation decisions beyond the command contract.
- **Origin**: issue #1766; operator ruling 2026-12-13 (recorded on the
  issue): `HabitChanges.board` on `UpdateHabit` (atomic save, one undo
  step, moved habit appends to the target board's end);
  `HabitClocks.board` + a `Moved` wire record for cross-device sync;
  UI posture = a `Board` + shared `Dropdown` row mirroring #1314's
  create picker, staged in `HabitEditDraft`, committed on Save habit;
  read-only board label on kiosk AND single-board setups.
- **Status**: ACCEPTED — operator ruling 2026-12-14 ("I accept the
  plan"), recorded on issue #1766; dispatch chunks from it. The same
  ruling confirmed R-3: `habits update` gains a `--board` argument.
- **Surfaces touched**: `ui/views/task-view.slint` (habit-body form),
  `src/adapter/refresh.rs`, `src/adapter/seams/habit.rs`,
  `src/router.rs` (`HabitEditDraft`), `ui/widgets/dropdown.slint`
  (consumer variant), `crates/taskboard-app/src/commands/habits.rs`
  (CLI cell, R-3).
- **Platform scope**: desktop. The habit editor is unmountable on
  kiosk today (the kiosk structural refusal `adapter/interpret.rs:747`
  drops `UiEffect::HabitEdit`; census D7), so the kiosk needs no new
  code — the read-only posture is built into the row's shared anatomy
  (R-2), honouring the operator's "minimize special cases" ruling.

## 1. Scope & goals

A user can reassign an existing habit to a different board from the
habit edit form: a `Board` row joins the form, mirroring #1314's
create-picker anatomy (one `Board` caption label + one shared
`Dropdown`). The change is staged in the edit draft and takes effect
only on **Save habit** — atomic with any other edits in the same save,
one undo step. The moved habit appears appended at the end of the
target board's habit list, disappears from the source board, and its
history, completion events, and time entries travel with it (they are
keyed by habit id, not by board). Undo of a move restores both the
board and the list order. Where a dropdown cannot be offered (single
board; kiosk should the editor ever mount there), the same row renders
the current board's name read-only; an archived current board shows
its name as the read-only current selection until the user picks a
live board.

Non-goals (each with a home):

- No drag-and-drop or inline board move on habit cards (the edit-form
  row is the only GUI verb). Home: backlog issue to be filed at
  acceptance if the operator wants the verb explored.
- No cross-board habit *reorder* semantics beyond append-at-end (the
  moved habit always lands last on the target board; fine ordering is
  the existing intra-board reorder verbs). Home: #1766 records the
  ruling; further ordering work stays out of scope.
- No board column/context line on Today habit cards beyond what the
  existing aggregation already renders (the 2026-11-24 Today
  aggregation note in the census owns that display). Home: existing
  census row `task.location_display`.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| habit.board_edit | — (R-1) | E (desktop; kiosk: editor unmountable — D7) US-1 | — (R-1) | — (R-1) | — (R-1) | — (R-1) | E (R-3, US-3) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | `habit.board_edit` absent on Board, Today, Review, Settings, Capture | Habit editing lives exclusively on the shared task-detail editor (census `habit.edit` precedent); no inline card affordance is added. | This plan; census row lands with the UI chunk |
| R-2 | Kiosk: no separate affordance or gate | The editor is unmountable on kiosk today (`adapter/interpret.rs:747`, census D7). The read-only label posture ships inside the row's shared anatomy, so a future kiosk editor mount shows the read-only label with zero kiosk-specific code — the operator's 2026-12-13 "minimize special cases" ruling. | This plan |
| R-3 | CLI: **add** `--board <board>` to `habits update` (recommended) | The engine command carries the field anyway; the CLI is the automation surface and already routes order/reorder through `update`. A deliberate gap would leave automation unable to express a persisted field. Cost is one clap arg + routing. Confirmation is operator question Q-1. | Chunk 5 of the implementation plan lands it |
| R-4 | Dropdown lists live boards only; the archived-current-board case shows the archived board's name as the read-only current selection until the user picks another | Operator ruling 2026-12-13. A picked board is re-validated against fresh live boards at save (the #1314 stale-pick law). | US-3 |

## 3. User stories

### US-1 — Reassign a habit's target board from the edit form

- **Story**: As a desktop user I want to change which board owns a
  habit from the habit edit form so that the habit lives where my
  routine now puts it, without recreating it or losing its history.
- **Platforms**: desktop (multi-board; kiosk N/A — R-2)
- **Entry points**: `ActionId::HabitEdit` — Today habit-row activation
  or context menu, search palette row, habit chord; opens the
  task-detail editor with the habit variant mount discriminator.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a multi-board desktop and a live habit, When the user
    opens the editor, Then the Board row renders with the habit's
    current board selected — verified by journey test.
  - AC-2: Given a staged board pick, When the user saves, Then the
    habit's board changes, its order appends to the end of the target
    board's live sequence, it disappears from the source board, and
    its events/time entries are unchanged — verified by journey test +
    domain command test.
  - AC-3: Given a staged board pick whose board is deleted before the
    save, When the user saves, Then the staged pick is dropped, the
    board stays unchanged, and any other staged edits still save —
    verified by journey test.

### US-2 — Discarding the edit leaves the board unchanged

- **Story**: When I open the habit editor and change my mind, I want
  cancel/Escape to discard the staged board pick so that no accidental
  move lands.
- **Platforms**: desktop
- **Entry points**: the editor's cancel affordance (Back chevron),
  `habit-editor-cancelled`, raw Escape / Emacs Ctrl+g in the
  `HabitEditor` context (the #1780 funnel).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a staged board pick, When the user cancels, Then zero
    `StateCommand`s dispatch and the habit's board is unchanged —
    verified by journey test (the #1780 zero-command law).

### US-3 — Read-only postures: single board, archived current board, kiosk anatomy

- **Story**: When I run a single-board setup (or open a habit whose
  board is archived), I want the Board row to show the current board
  read-only so that the row is honest about what a save would do
  without offering a picker that has nothing to offer.
- **Platforms**: desktop single-board; the same anatomy serves kiosk
  should the editor ever mount there (R-2)
- **Entry points**: same as US-1.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a single-board desktop, When the editor opens, Then
    the Board row renders the current board's name read-only, no
    dropdown mounts, and save dispatches no board change — verified by
    journey test.
  - AC-2: Given a habit whose current board is archived on a
    multi-board desktop, When the editor opens, Then the row shows the
    archived board's name as the current selection and the dropdown
    lists only live boards; until the user picks one, saving leaves
    the board as-is — verified by journey test.
  - AC-3 (CLI, R-3): Given the CLI, When `habits update <habit>
    --board <board>` runs, Then the same `UpdateHabit` board change
    routes — verified by CLI exact-command test.

### US-4 — Undo restores board and order

- **Story**: When I move a habit to another board (alone or mixed
  with other edits in the same save), I want one undo to put it back
  on the original board at its original list position so that a
  mistaken move costs one keystroke.
- **Platforms**: desktop
- **Entry points**: the global undo verb (`ActionId::Undo` family,
  Ctrl+Z).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a habit moved B1 to B2 (with or without other field
    edits in the same save), When the user undoes, Then the habit is
    back on B1 at its pre-move order — verified by domain undo test +
    journey test.

## 4. Journey specs

### US-1 — Reassign a habit's target board

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Today habit row / context menu | Open the habit editor | `ActionId::HabitEdit` | Task-detail editor mounts with the habit variant; the Board row renders with the current board | No habit subject: `NoTarget` notice, nothing mounts |
| US-1/S2 | habit-body Board row (label + `Dropdown`) | Open the board dropdown | — display only | Dropdown lists the live boards, current board selected; archived boards absent | Single board or kiosk anatomy: dropdown not mounted, label read-only (US-3 takes over) |
| US-1/S3 | Dropdown row | Pick a different board | — nothing (staged) | Draft stages the pick; label updates; no command, no state change | Board list changed under the open dropdown: vanished board not selectable |
| US-1/S4 | Save habit affordance | Save | `StateCommand::UpdateHabit` with `changes.board = Some(target)` (plus any other staged edits — one command, one undo step) | Habit re-homed; order appends to the target board's end; source board no longer lists it; history/events/time entries unchanged; editor closes to the recorded origin | Target board deleted between pick and save: staged pick dropped (the #1314 stale-pick law), remaining edits save, board unchanged; if a stale pick ever reached the planner anyway it refuses typed (`HabitBoardNotLive`), nothing partially applies |
| US-1/S5 | — | — | — | Cross-device: the move propagates via the sync fold; on other devices the habit leaves the old board's section and joins the new one, facts intact | A device that also edited the habit offline: per-field LWW clocks settle both writes; convergence is pinned by the fold proptest + the two-device walk in the implementation plan |

### US-2 — Discard leaves the board unchanged

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Editor + Board row | Stage a board pick | — nothing | Draft stages; no command | — |
| US-2/S2 | Back chevron / Escape | Cancel the editor | — nothing (the #1780 funnel) | Draft discarded, zero commands, board unchanged, editor closes to the recorded origin | Editor not mounted: the funnel no-ops |

### US-3 — Read-only postures

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | habit-body Board row on a single-board desktop | Open the editor, inspect the Board row | — display only | Row shows the current board's name read-only; no dropdown mounts | — |
| US-3/S2 | Same row, habit on an archived board, multi-board desktop | Open the dropdown | — display only | Archived current board shown as the read-only current selection in the label; dropdown lists live boards only | User saves without picking: board stays as-is (untouched leg) |
| US-3/S3 | CLI `habits update` | Run `habits update <habit> --board <board>` | `StateCommand::UpdateHabit` | Same board change routes; `--board` refusal typed when the board is not live | Unknown board selector: typed CLI error, nothing applies |

### US-4 — Undo restores board and order

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | Editor | Move a habit B1 to B2 and save | `StateCommand::UpdateHabit` | Move applied (US-1/S4 semantics); one journal entry | Refusals as US-1/S4 |
| US-4/S2 | Global undo | Undo | `ActionId::Undo` inverse | Habit back on B1 at the pre-move order; other fields restored atomically (the `PreImage::Habit` snapshot) | Undo past the entry: nothing to undo notice |

## 5. Interaction flows

```mermaid
flowchart TD
    TodayRow[Today habit row] -->|ActionId::HabitEdit| Editor[Habit editor - habit-body]
    ContextMenu[Context menu] -->|ActionId::HabitEdit| Editor
    Editor -->|US-1/S2 open| Dropdown[Board dropdown - live boards]
    Dropdown -->|US-1/S3 pick| Staged[Staged in HabitEditDraft - no command]
    Staged -->|US-1/S4 Save habit| UpdateHabit[UpdateHabit changes.board]
    Staged -->|US-2/S2 cancel| Discard[Zero commands - board unchanged]
    UpdateHabit --> Moved[Habit on target board, appended - facts travel]
    Moved -->|US-4/S2 undo| Restored[Back on source board at old order]
    Editor -->|single board / archived current| ReadOnly[Read-only board label US-3]
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/views/task-view.slint | `RoleText` Board label + `Dropdown` (the #1314 anatomy; widget-level gesture `row-activated`) | habit-edit-board-picked | `adapter/seams/habit.rs` new `on_habit_edit_board_picked` | — | — draft write only (the commit is W-2) | `TaskDetailModel::is-habit` discriminator, draft-backed | US-1/S1, US-1/S2, US-1/S3 | crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s1_editor_opens_with_current_board_selected; crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s2_board_row_lists_live_boards; crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s3_pick_stages_without_dispatch |
| W-2 | ui/views/task-view.slint + adapter/seams/habit.rs | Save affordance (existing) | habit-save-clicked | `on_habit_save_clicked` (existing, changed) | — | StateCommand::UpdateHabit | draft-backed save gate | US-1/S4, US-1/S5, US-4/S1 | crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s4_save_moves_habit_and_appends_order; crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s5_stale_pick_dropped_other_edits_survive; crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us4_s1_move_is_one_atomic_undo_step |
| W-3 | src/adapter/refresh.rs | `DropdownFacts` | — display only (a projection push, no callback) | new `push_habit_edit_board` (the `push_habit_create_board` twin) | — | — display only | options, label and visibility projected per state | US-3/S1, US-3/S2 | crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us3_s1_single_board_renders_read_only_label; crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us3_s2_archived_current_shown_read_only_until_picked |
| W-4 | src/router.rs | — | — | `HabitEditDraft.board` (new staged field) + `from_habit` init + `changes` mapping | — | — draft write only (the commit is W-2) | draft field | US-2/S1 | crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us2_s1_stage_never_dispatches |
| W-5 | ui/widgets/dropdown.slint | `DropdownConsumer` | — | — enum variant only (the consumer rides W-1's seam) | — | — type only | new variant `habit-edit-board` | US-1/S2 | crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s2_board_row_lists_live_boards |
| W-6 | crates/taskboard-app/src/commands/habits.rs | — | — | — CLI arg routing only | — | StateCommand::UpdateHabit | CLI `habits update --board` (R-3) | US-3/S3 | crates/taskboard-app/tests/cli_habit_board.rs::us3_s3_cli_update_board_routes_the_change |
| W-7 | ui/views/task-view.slint + adapter/seams/habit.rs | Back chevron / Escape funnel | habit-editor-cancelled | `cancel_habit_editor` funnel (existing, the #1780 law) | — | — cancel (no command dispatched) | n/a | US-2/S2 | crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us2_s2_cancel_discards_zero_commands |
| W-8 | adapter (global undo route) | — | — | the existing undo inverse route (no new seam) | — | — inverse of W-2's command (no new command) | n/a | US-4/S2 | crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us4_s2_undo_restores_board_and_order |

W-1's reason for `—` in ActionId: the pick is the dropdown row's own
gesture; no keyboard `ActionId` is added (the editor's field walk
reaches the row, per the shared form's existing keyboard contract).
W-3/W-4/W-5 likewise carry no command: they stage or project — the
save gate (W-2) is the only dispatcher.

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | `UpdateHabit` (changed payload) | `HabitChanges.board: Option<BoardId>` added — plain single option (a board is reassigned, never cleared; `None` = untouched). Planner: refuses a non-live target typed; on change stamps `clocks.board` and `clocks.order`, sets `order = append_order_after(target board's live orders excluding the habit)`, flushes BOTH boards. Atomic with the other `HabitChanges` legs — one save, one undo step. | US-1, US-3, US-4 |

No new `UiRequest`, no new `ActionId`, no new seam callback beyond
`habit-edit-board-picked`.

## 8. Verification plan

- **LANDED (2026-12-15, chunk 4)**: the eleven GUI journey tests of
  this section exist and pass on `feat/ui-habit-board-edit-row`
  (`habit_board_reassign_journeys.rs`, `us1_s1`…`us4_s2`); `US-3/S3`
  (W-6, the CLI test) remains chunk 5's. Zero committed goldens moved
  (no capture in the corpus mounts the habit editor — stage-1 plan §4
  verification).
- **Journey tests** (step-ID-named,
  `crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs`):
  `us1_s1_editor_opens_with_current_board_selected`,
  `us1_s2_board_row_lists_live_boards`,
  `us1_s3_pick_stages_without_dispatch`,
  `us1_s4_save_moves_habit_and_appends_order`,
  `us1_s5_stale_pick_dropped_other_edits_survive`,
  `us2_s1_stage_never_dispatches`,
  `us2_s2_cancel_discards_zero_commands`,
  `us3_s1_single_board_renders_read_only_label`,
  `us3_s2_archived_current_shown_read_only_until_picked`,
  `us4_s1_move_is_one_atomic_undo_step`,
  `us4_s2_undo_restores_board_and_order`;
  CLI: `crates/taskboard-app/tests/cli_habit_board.rs::us3_s3_cli_update_board_routes_the_change`.
- **Seam tests**: exact-command assertions on `on_habit_save_clicked`
  (the `UpdateHabit` payload's `board` leg, sparse when untouched) and
  the CLI routing test in W-6 (`crates/taskboard-app/tests/` — the
  workspace-root resolution contract).
- **Fold/presentation tests**: the domain fold proptest + two-device
  convergence walk live in the implementation plan's chunk 3
  (taskboard-domain); the presentation-side assertions are typed
  (options list, selected index, visibility flag) — never label text.
- **Kiosk gates**: the editor stays unmountable on kiosk (R-2); the
  read-only anatomy needs no kiosk gate beyond the existing D7
  posture; no journey step claims kiosk dispatch.
- **Manual**: dropdown keyboard walk and the archived-board label
  typography — covered by the stage-3 walkthrough protocol.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md --gate --root .` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census `habit.board_edit` row landed (chunk 4; CLI cell chunk 5)
- [ ] Non-goals filed as backlog issues
