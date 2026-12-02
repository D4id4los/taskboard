# UX Journey Plan Template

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

# [Plan] UX Journey Plan — Batch 2a Undo & Tracking Polish (#1693, #1657, #812, #1379, #1700)

- **Date**: 2026-12-02
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for Batch 2a undo and tracking polish. No implementation
  decisions beyond the command contract.
- **Origin**: Operator-accepted Design Batch 2a rulings (2026-12-02:
  rulings 8b `#1693`, 9a `#1657`, 10a `#812`, 11a `#1379`, 12a `#1700`),
  building on `.artifacts/plans/2026-11-24-habit-tracking-ux-plan.md`
  and `.artifacts/plans/2026-11-29-board-verb-undo-surfaces-plan.md`.
- **Status**: ACCEPTED — operator rulings 8b, 9a, 10a, 11a, 12a
  accepted 2026-12-02; Stage 2 implementation cleared.
- **Surfaces touched**: undo branch picker (`crates/taskboard-ui-slint/ui/compositions/action-menu.slint`,
  `crates/taskboard-ui-slint/ui/app-window.slint`, `crates/taskboard-ui-slint/ui/widgets/modal-dialog-host.slint`),
  status-bar tracking chip (`crates/taskboard-ui-slint/src/presentation.rs`,
  `crates/taskboard-ui-slint/src/models.rs`), keymap/keyscope
  (`crates/taskboard-ui-slint/src/actions.rs`, `keyscope.rs`,
  `keymap/presets.rs`), adapter seams (`crates/taskboard-ui-slint/src/adapter/seams/undo.rs`,
  `due.rs`, `sync.rs`), domain journal & command planners
  (`crates/taskboard-domain/src/journal.rs`, `command.rs`, `undo.rs`).
- **Platform scope**: both (desktop interactive; kiosk read-only /
  disabled-action gates preserved).

## 1. Scope & goals

Batch 2a closes five operator-accepted UX and domain consistency gaps
across the Undo branch picker and Habit/Task time tracking:

1. **Taxonomy-pure Undo branch picker (#1693, ruling 8b)**: opening the
   undo picker arms a dedicated masking `ContextId::UndoPicker`
   (`"undo-picker"`) and mounts on `ModalDialogHost` (with `scrim: false`
   so the invisible light-dismiss backdrop stays pixel-identical,
   retiring `#1406`'s undo-picker bullet). Raw `Escape` (all presets)
   and `Ctrl+g` (Emacs) dismiss the picker with zero commands
   dispatched; `SCOPE_EXEMPTIONS` and `HARNESS_EXEMPTIONS` in
   `modal_dismiss_reachability.rs` both become empty `&[]`.
2. **Redo-of-delete consent re-arm from the undo picker (#1657, ruling
   9a)**: clicking or keyboard-invoking a redo-of-delete row in the undo
   picker arms the board-delete redo confirmation strip
   (`Flow::ConfirmBoardDeleteRedo`) instead of dispatching an
   unconsented `RedoTo` that silently fails on
   `RedoConfirmationRequired`.
3. **Undoability visibility & engine-derived window caption (#812,
   ruling 10a)**: `UndoLabel` carries combined additive per-row facts
   (`redo_delete: Option<BoardId>` and `not_undoable: Option<NotUndoableReason>`),
   and `UndoView` publishes `total_recent: usize`. Non-undoable rows
   (e.g. `BoardCeremony`) render visually greyed/disabled in the picker
   before clicking, and the picker displays an engine-derived window
   caption (showing last 10 of N) rather than hardcoding `10` in Slint.
4. **Global `StopTracking` & habit tracking chip (#1379, ruling 11a)**:
   `StateCommand::StopTracking` closes open habit time entries alongside
   open task time entries; the status-bar tracking chip shows the newest
   open entry across both tasks and habits (using the habit title
   snapshot when a habit is running), and its stop button stops running
   habits.
5. **`LogHabit` closes that habit's open time entries (#1700, ruling
   12a)**: logging a habit closes that habit's own open time entries at
   the log stamp `now` (D-T6 parity; narrow close — same habit only;
   `SkipHabit`/`UnskipHabit` do not close; running task entries stay
   open). Undoing `LogHabit` restores the habit event, not the closed
   time entry.

Non-goals (each already homed):
- Remaining `#1406` overlay-host migrations (`focus-overlay-backdrop`,
  `menu-backdrop`, habit-pause four-strip band) — stay tracked on
  `#1406`.
- Board-scoped undo branch picker (`branch_children` per board) — stays
  tracked on `#355`.
- Retroactive habit time entry authoring or habit time reports — stay
  tracked in the `#1305` follow-up backlog.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| undo.picker-dismiss | E (US-50) | E (US-50) | E (US-50) | E (US-50) | — (R-1) | — (R-1) | — (R-2) |
| undo.picker-redo-delete-arm | E (US-51) | E (US-51) | E (US-51) | E (US-51) | — (R-1) | — (R-1) | E (existing) |
| undo.picker-row-status | D (US-52) | D (US-52) | D (US-52) | D (US-52) | — (R-1) | — (R-1) | D (existing) |
| tracking.stop-global | E (US-53) | E (US-53) | E (US-53) | E (US-53) | D (US-53) | — (R-1) | E (US-53) |
| habit.log-auto-close | — (R-3) | — (R-3) | E (US-54) | — (R-3) | — (R-1) | — (R-1) | E (US-54) |
| habit.create | — (R-3) | — (R-3) | C (existing) | — (R-3) | — (R-1) | — (R-1) | C (existing) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | No undo picker or habit log on Settings/Capture | Settings and Capture carry no entity-level undo/habit verbs; status bar remains display-only on Settings | standing posture |
| R-2 | No undo picker modal in CLI | CLI exposes `tasks undo` / `tasks redo` directly without an interactive modal overlay | standing posture |
| R-3 | No habit log on Board/TaskDetail/Review | Habits live outside boards (O-7 Q2) and mount in Today's habits section | standing (O-7 Q2) |

## 3. User stories

Decade band **50** (`US-50`–`US-54`) is unused across `crates/taskboard-ui-slint/tests/`.
Journey tests live in `crates/taskboard-ui-slint/tests/journeys/batch2a_undo_tracking_journeys.rs`.

### US-50 — dismiss the undo branch picker with raw Escape / Ctrl+g (#1693)

- **Story**: As a keyboard-first user I want the undo branch picker to
  mask underlying view bindings and dismiss on raw `Escape` (all
  presets) and `Ctrl+g` (Emacs) so that closing it never leaks into
  view-level actions.
- **Platforms**: desktop (kiosk never opens the undo picker).
- **Entry points**: `ActionId::AppUndoBranches` (opens picker), raw
  `Escape` / Emacs `Ctrl+g` (`ActionId::MenuDismiss`), outside click on
  `ModalDialogHost` (`undo_picker_dismissed`).
- **Priority**: P1.
- **Acceptance**:
  - AC-1: Given the undo picker open over any view, When `Escape` is
    pressed in Standard, Emacs, or Vi (or `Ctrl+g` in Emacs), Then the
    picker closes with zero `StateCommand`s dispatched — verified by
    journey test (`modal_dismiss_reachability.rs` with empty exemption
    ledgers + `batch2a_undo_tracking_journeys.rs`).
  - AC-2: Given the undo picker open, When `MenuNext`/`MenuPrev` and
    `MenuInvoke` are delivered in `ContextId::UndoPicker`, Then the
    cursor walks and invokes the highlighted row without leaking to the
    underlying view — verified by journey test.

### US-51 — arm board-delete redo consent from the undo picker (#1657)

- **Story**: As a desktop user I want picking a redo-of-delete row in
  the undo branch picker (by click or keyboard) to arm the board-delete
  redo confirmation strip so that I can confirm or cancel instead of
  hitting a silent engine refusal.
- **Platforms**: desktop.
- **Entry points**: `undo_branch_picked` callback (pointer click) and
  `MenuInvoke` on a branch row (keyboard).
- **Priority**: P1.
- **Acceptance**:
  - AC-1: Given a `DeleteBoard` entry in `UndoView::branch_children`,
    When the user clicks or keyboard-invokes that row, Then the picker
    closes, `Flow::ConfirmBoardDeleteRedo { entry, board }` arms, and
    zero `StateCommand`s are dispatched until confirmed — verified by
    journey test.
  - AC-2: Given `ConfirmBoardDeleteRedo` armed from the picker, When the
    user confirms, Then `StateCommand::RedoTo { target, consent: RedoConsent::Confirmed }`
    (or `Redo` when matching head's greatest child) dispatches —
    verified by journey test.

### US-52 — see non-undoable rows disabled and the engine-derived window caption (#812)

- **Story**: As a desktop user I want non-undoable rows (such as
  `BoardCeremony`) to appear visually disabled in the undo picker and
  the picker header to show the engine-derived window count so that I
  know what can be undone and how much history exists before clicking.
- **Platforms**: desktop.
- **Entry points**: `ActionId::AppUndoBranches` opening `UndoBranchPicker`.
- **Priority**: P1.
- **Acceptance**:
  - AC-1: Given a journal containing a `NotUndoable(BoardCeremony)`
    entry, When the undo picker opens, Then that row's model carries
    `undoable == false` (disabled/greyed in Slint) — verified by
    journey test and domain unit test.
  - AC-2: Given a journal with more than `UNDO_RECENT_WINDOW` (10)
    entries, When `UndoView::derive` runs, Then `total_recent` reports
    the full line count and the picker's window caption model reflects
    the engine-derived count — verified by domain unit test and journey
    test.

### US-53 — see and stop a running habit timer from the status bar (#1379)

- **Story**: As a user with a running habit timer I want the status-bar
  tracking chip to display the running habit and its stop button (and
  global `StopTracking`) to stop it so that habit tracking has full
  status-bar parity with task tracking.
- **Platforms**: both (chip displays on desktop and kiosk; stop button
  hidden in kiosk per `tracking_chip_action_visible`).
- **Entry points**: status-bar tracking chip stop button,
  `ActionId::TaskTrackStop`, CLI `taskboard track stop`.
- **Priority**: P1.
- **Acceptance**:
  - AC-1: Given an open `HabitTimeEntry`, When `presentation::tracking_chip`
    evaluates, Then it returns `Some(TrackingChip)` with the habit's
    title snapshot and start instant — verified by presentation unit
    test and journey test.
  - AC-2: Given an open `HabitTimeEntry`, When `StateCommand::StopTracking`
    executes, Then the habit entry is closed at `now` — verified by
    domain unit test and journey test.

### US-54 — logging a habit closes its own open time entries (#1700)

- **Story**: As a user tracking a habit I want logging that habit to
  automatically close its open time entry at the log timestamp so that
  completed habits do not leave orphan running timers (D-T6 parity).
- **Platforms**: desktop and CLI.
- **Entry points**: habit row log button, `ActionId::HabitLog`, CLI
  `taskboard habits log`.
- **Priority**: P1.
- **Acceptance**:
  - AC-1: Given an open `HabitTimeEntry` on habit A, When
    `StateCommand::LogHabit { habit: A }` executes at `now`, Then habit
    A's open entry closes with `end = Some(now)` and its id is returned
    in `CommandOutcome::HabitLogged::closed_entries` — verified by
    domain unit test and journey test.
  - AC-2: Given an open `HabitTimeEntry` on habit B (or an open task
    `TimeEntry`), When `LogHabit { habit: A }` or `SkipHabit { habit: A }`
    executes, Then habit B's and the task's open entries remain open —
    verified by domain unit test.
  - AC-3: Given a `LogHabit` that closed a habit time entry, When
    `StateCommand::Undo` executes, Then the habit completion event is
    tombstoned and the closed time entry remains closed — verified by
    domain undo test.

## 4. Journey specs

### US-50 — dismiss the undo branch picker with raw Escape / Ctrl+g

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-50/S1 | AppWindow / UndoBranchPicker (`ModalDialogHost`) | Press `ActionId::AppUndoBranches` chord | `ActionId::AppUndoBranches` | Picker opens; `keyscope` arms `ContextId::UndoPicker` at head | If journal is empty, picker still opens with empty lists and Escape closes it |
| US-50/S2 | UndoBranchPicker | Press raw `Escape` (all presets) or `Ctrl+g` (Emacs) | `ActionId::MenuDismiss` | Picker closes; `undo_picker_open == false`; zero `StateCommand`s | Outside click on `ModalDialogHost` fires `undo_picker_dismissed` with same result |

### US-51 — arm board-delete redo consent from the undo picker

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-51/S1 | UndoBranchPicker branch row | Click `undo_branch_picked` or press `MenuInvoke` on a `DeleteBoard` branch row | — (arms `Flow::ConfirmBoardDeleteRedo`) | Picker closes; board-delete redo confirmation strip mounts; zero `StateCommand`s | Escape or cancel button disarms strip with zero `StateCommand`s |
| US-51/S2 | BoardView confirm strip | Confirm the armed board-delete redo strip | `StateCommand::RedoTo` (with `RedoConsent::Confirmed`) | Consented redo executes; board delete re-applies | Stale target id or disappeared entry disarms cleanly on reconcile |

### US-52 — see non-undoable rows disabled and the engine-derived window caption

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-52/S1 | UndoBranchPicker target rows | Open picker with a `NotUndoable` entry in `recent` | `ActionId::AppUndoBranches` | Row renders with `undoable: false` (greyed/disabled) | Clicking a disabled row is a no-op; Escape closes picker |
| US-52/S2 | UndoBranchPicker header | Open picker when `total_recent > UNDO_RECENT_WINDOW` | `ActionId::AppUndoBranches` | Engine-derived `total_recent` populates window caption model | When `total_recent <= UNDO_RECENT_WINDOW`, caption omits truncation suffix |

### US-53 — see and stop a running habit timer from the status bar

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-53/S1 | StatusBar tracking chip | Start habit tracking, observe status bar | `StateCommand::StartHabitTracking` | Tracking chip mounts with habit title snapshot and elapsed start | In kiosk mode, chip displays without stop button |
| US-53/S2 | StatusBar tracking chip stop button | Click stop button or press `ActionId::TaskTrackStop` | `StateCommand::StopTracking` | Open habit time entry closes at `now`; tracking chip hides | Calling `StopTracking` with nothing open is an accepted no-op |

### US-54 — logging a habit closes its own open time entries

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-54/S1 | Today ▸ Habits row | Log habit while its timer is running | `StateCommand::LogHabit` | Completion event mints AND habit's own open time entry closes at `now` | Other habits' and tasks' open entries remain open; `SkipHabit`/`UnskipHabit` do not close |

## 5. Interaction flows

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> UndoPickerOpen : AppUndoBranches (US-50/S1)
    UndoPickerOpen --> Closed : Escape / Ctrl+g / outside-click (US-50/S2)
    UndoPickerOpen --> ConfirmBoardDeleteRedo : pick DeleteBoard branch row (US-51/S1)
    UndoPickerOpen --> Closed : pick normal row (UndoTo / RedoTo)
    ConfirmBoardDeleteRedo --> Closed : confirm -> RedoTo(Confirmed) (US-51/S2)
    ConfirmBoardDeleteRedo --> Closed : Escape / cancel (no dispatch)
```

```mermaid
flowchart TD
    A[Habit timer running] --> B[StatusBar tracking chip visible US-53/S1]
    B -->|Click stop / TaskTrackStop| C[StateCommand::StopTracking US-53/S2]
    A -->|Log habit row / HabitLog| D[StateCommand::LogHabit US-54/S1]
    C --> E[HabitTimeEntry closed at now]
    D --> E
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `ui/app-window.slint` | `ModalDialogHost` / `UndoBranchPicker` | `undo_branches_open` | `seams/undo.rs::install_undo_seams` | `AppUndoBranches` | — (pure UI open) | — | US-50/S1 | `batch2a_undo_tracking_journeys.rs::us50_s1_undo_picker_arms_context` |
| W-2 | `ui/app-window.slint` | `ModalDialogHost` / `UndoBranchPicker` | `undo_picker_dismissed` | `seams/undo.rs::install_undo_seams` | `MenuDismiss` | — (pure UI dismiss) | — | US-50/S2 | `batch2a_undo_tracking_journeys.rs::us50_s2_raw_escape_dismisses` |
| W-3 | `ui/compositions/action-menu.slint` | `UndoBranchPicker` branch row | `undo_branch_picked` | `seams/undo.rs::install_undo_seams` | `MenuInvoke` | — (arms `ConfirmBoardDeleteRedo`) | `JournalId` | US-51/S1 | `batch2a_undo_tracking_journeys.rs::us51_s1_branch_delete_arms_consent` |
| W-4 | `ui/views/board-view.slint` | Board-delete redo confirm strip | `undo_branch_picked` | `seams/undo.rs::install_undo_seams` | `MenuInvoke` | `StateCommand::RedoTo` | `JournalId` | US-51/S2 | `batch2a_undo_tracking_journeys.rs::us51_s2_confirm_dispatches_consented_redo_to` |
| W-5 | `ui/compositions/action-menu.slint` | `UndoBranchPicker` target row | `undo_target_picked` | `seams/undo.rs::install_undo_seams` | `AppUndoBranches` | — (pure display projection) | `JournalId` | US-52/S1 | `batch2a_undo_tracking_journeys.rs::us52_s1_not_undoable_row_disabled` |
| W-6 | `ui/compositions/action-menu.slint` | `UndoBranchPicker` header | `undo_branches_open` | `seams/undo.rs::install_undo_seams` | `AppUndoBranches` | — (pure display projection) | — | US-52/S2 | `batch2a_undo_tracking_journeys.rs::us52_s2_window_caption_derived` |
| W-7 | `ui/app-window.slint` | StatusBar tracking chip | `habits-track-asked` | `seams/habit.rs` | `HabitTrackToggle` | `StateCommand::StartHabitTracking` | `HabitId` | US-53/S1 | `batch2a_undo_tracking_journeys.rs::us53_s1_habit_tracking_chip_visible` |
| W-8 | `ui/app-window.slint` | StatusBar tracking chip stop button | `tracking-chip-stop-clicked` | `seams/track.rs` | `TaskTrackStop` | `StateCommand::StopTracking` | — | US-53/S2 | `batch2a_undo_tracking_journeys.rs::us53_s2_stop_closes_habit` |
| W-9 | `ui/compositions/habits.slint` | Habit row log control | `habits-log-clicked` | `seams/habit.rs` | `HabitLog` | `StateCommand::LogHabit` | `HabitId` | US-54/S1 | `batch2a_undo_tracking_journeys.rs::us54_s1_log_habit_closes_own_open_time_entry` |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | `StopTracking` | Unchanged variant; planner now also closes open `HabitTimeEntry` rows via `close_all_open_habits` | US-53 |
| StateCommand | `LogHabit` | Unchanged variant; planner now closes same-habit open `HabitTimeEntry` rows at `now` | US-54 |
| CommandOutcome | `TrackingStopped` | Additive `#[serde(default, skip_serializing_if = "Vec::is_empty")] habit_entries: Vec<HabitTimeEntry>` | US-53 |
| CommandOutcome | `HabitLogged` | Additive `#[serde(default, skip_serializing_if = "Vec::is_empty")] closed_entries: Vec<HabitTimeEntryId>` | US-54 |
| Projection | `UndoLabel` | Additive `redo_delete: Option<BoardId>`, `not_undoable: Option<NotUndoableReason>` (memory-only, never persisted) | US-51, US-52 |
| Projection | `UndoView` | Additive `total_recent: usize` (memory-only, never persisted) | US-52 |
| ContextId | `UndoPicker` | New masking context `"undo-picker"` (zero new `ActionId`s) | US-50 |

## 8. Verification plan

- **Journey tests** (step-ID-named, in `crates/taskboard-ui-slint/tests/journeys/batch2a_undo_tracking_journeys.rs`):
  - `us50_s1_undo_picker_arms_context`
  - `us50_s2_raw_escape_dismisses`
  - `us51_s1_branch_delete_arms_consent`
  - `us51_s2_confirm_dispatches_consented_redo_to`
  - `us52_s1_not_undoable_row_disabled`
  - `us52_s2_window_caption_derived`
  - `us53_s1_habit_tracking_chip_visible`
  - `us53_s2_stop_closes_habit`
  - `us54_s1_log_habit_closes_own_open_time_entry`
- **Inventory & existing journey upgrades**:
  - `tests/inventory/modal_dismiss_reachability.rs`: `SCOPE_EXEMPTIONS` and `HARNESS_EXEMPTIONS` empty `&[]`.
  - `undo_ui_branch_picker_journeys.rs` and `undo_family_browse_parity_journeys.rs`: upgrade `dispatch(ActionId::MenuDismiss)` to raw `Escape` / Emacs `Ctrl+g` strokes.
- **Domain & presentation unit tests**:
  - `journal.rs` tests for `UndoLabel::{redo_delete, not_undoable}` and `UndoView::total_recent`.
  - `command.rs` tests for `StopTracking` closing habit entries and `LogHabit` narrow-closing same-habit entries (and `SkipHabit`/`UnskipHabit`/other-habit/task non-close).
  - `undo.rs` test for undoing `LogHabit` restoring the habit event without re-opening the closed time entry.
  - `presentation.rs` tests for `tracking_chip` picking newest open entry across task and habit.
- **Kiosk gates**: tracking chip renders without stop button in kiosk mode; undo picker never opens in kiosk mode.
- **Manual**: Stage 3 visual walkthrough of `UndoBranchPicker` mounted on `ModalDialogHost` (`scrim: false`), disabled `NotUndoable` row styling, and status-bar habit chip.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-02-batch2a-undo-tracking-polish-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues
