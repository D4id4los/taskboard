# [Plan] Design Batch 2a — Undo & Tracking Polish (`feat/ui-batch2a-undo-tracking-polish`)

- **Date**: 2026-12-02
- **Kind**: TDD-first Stage 2 implementation plan for Operator-Accepted
  Design Batch 2a (rulings 8b `#1693`, 9a `#1657`, 10a `#812`, 11a
  `#1379`, 12a `#1700`).
- **Origin**: Accepted UX journey plan
  `.artifacts/plans/2026-12-02-batch2a-undo-tracking-polish-ux-plan.md`
  (US-50–US-54, W-1–W-5, R-1–R-3).
- **Status**: READY — written against `HEAD` (`17917838`) in worktree
  `../taskboard-WT-feat-ui-batch2a-undo-tracking-polish`.
- **Branch**: `feat/ui-batch2a-undo-tracking-polish`.

## 0. Key Architectural Confirmations

1. **Zero persisted-schema or wire-format changes**:
   - `UndoView` and `UndoLabel` (`crates/taskboard-domain/src/journal.rs`)
     are memory-only, `Serialize`-only projections derived at publish in
     `UndoView::derive` / `UndoView::derive_for_board`. They are never
     persisted to SQLite and never written to sync wire sections.
   - `CommandOutcome::TrackingStopped` and `CommandOutcome::HabitLogged`
     (`crates/taskboard-domain/src/command.rs`) are in-memory command
     receipts, never persisted to SQLite or sync wire sections. New
     fields use `#[serde(default, skip_serializing_if = "Vec::is_empty")]`
     so existing JSON/receipt tests and `#993` byte-stability hold.
   - Zero SQLite migrations, zero wire-format changes.
2. **PR granularity & Batch 1 overlap**:
   - **Recommended: 1 PR** (default per AGENTS §8 for one coherent
     batch), rebased cleanly if Design Batch 1 lands first. Overlap with
     Batch 1 is localized to `action-menu.slint` (`UndoBranchPicker`),
     `presentation.rs` (`tracking_chip`), and `adapter/sync.rs`
     (`sync_undo_picker_models`).
   - **Optional 2-PR split** (if Batch 1 is still open and Tracking
     should land immediately): PR-A = Tracking (`#1700` + `#1379`, zero
     overlap with `action-menu.slint` / `adapter/sync.rs`), PR-B = Undo
     (`#1693` + `#1657` + `#812`). The commit breakdown below keeps the
     two tracks cleanly separated so either 1 PR or 2 PRs is trivial.
3. **`#1406` scrim decision (`ModalDialogHost`)**:
   - `ModalDialogHost` (`ui/widgets/modal-dialog-host.slint`) gains
     `in property <bool> scrim: true;` (default `true`, all existing
     consumers pixel-identical).
   - `app-window.slint` retires the hand-rolled `undo-picker-backdrop`
     `TouchArea` and mounts `UndoBranchPicker` inside `ModalDialogHost`
     with `scrim: false`, preserving the invisible light-dismiss
     backdrop with zero golden churn and retiring `#1406`'s undo-picker
     bullet.

## 1. Commit Breakdown & Exact File Touch List

### Track A — Tracking (`#1700` + `#1379`)

#### Commit 1: `feat(domain): close open habit entries on StopTracking and LogHabit (#1379, #1700)`
- `crates/taskboard-domain/src/command.rs`:
  - `StateCommand::StopTracking` (~line 2930): check both
    `app.tracking.entries` and `app.habits.time_log` for open entries;
    if neither has any open entry, return `Ok(no_op())`. Otherwise call
    `close_all_open(app, now)` AND `close_all_open_habits(app, now)`,
    emit `PersistenceAction::UpsertHabitTimeEntry` for each closed habit
    row plus board flushes as appropriate, and return
    `CommandOutcome::TrackingStopped { entries: closed_rows, habit_entries: closed_habit_rows }`
    where `habit_entries` carries
    `#[serde(default, skip_serializing_if = "Vec::is_empty")]`.
  - `StateCommand::LogHabit { habit: id }` (~line 3360): close open
    entries in `app.habits.time_log` where `entry.habit == *id && entry.end.is_none()`
    at `now` (narrow close: same habit only; `SkipHabit`/`UnskipHabit`
    untouched; running task entries untouched). Emit
    `PersistenceAction::UpsertHabitTimeEntry` for each closed row. Add
    `#[serde(default, skip_serializing_if = "Vec::is_empty")] closed_entries: Vec<crate::ids::HabitTimeEntryId>`
    to `CommandOutcome::HabitLogged`.
  - Unit tests in `command.rs`: `StopTracking` closes open habit entry
    (alone and alongside task entry), no-op when both empty; `LogHabit`
    closes own open entry, leaves other habit's entry and task entry
    open, `SkipHabit`/`UnskipHabit` do not close.
- `crates/taskboard-domain/src/undo.rs`:
  - Document the undo-inverse ruling next to `StateCommand::LogHabit`
    (lines 816–827): undoing `LogHabit` restores the habit completion
    event, NOT the closed habit time entry.
  - Unit test in `crates/taskboard-domain/src/undo/tests.rs`: undoing a
    `LogHabit` that closed an open habit time entry tombstones the event
    and leaves the time entry closed.
- `crates/taskboard-ui-slint/tests/support/fake_engine.rs`:
  - Update `StateCommand::StopTracking` (~line 989) and `LogHabit` arms
    to mirror closing open habit time entries so journey tests exercise
    the real state transition.

#### Commit 2: `feat(ui): show running habit in status-bar tracking chip (#1379)`
- `crates/taskboard-ui-slint/src/presentation.rs`:
  - Widen `TrackingChip` (~line 1609) to carry `subject: RowSubject`
    (or `Task(TaskId) | Habit(HabitId)`) alongside `title: String` and
    `start: DateTime<Utc>`.
  - Widen `tracking_chip(state: &AppState) -> Option<TrackingChip>`
    (~line 1621) to compare `state.tracking.newest_open()` and
    `state.habits.newest_open_time_entry()` (or newest open in
    `state.habits.time_log` by `(start, id)`) and return the newest open
    entry across both families, using `entry.habit_title.clone()` when a
    habit is running.
  - Unit tests in `presentation.rs`: habit-only open, task-only open,
    both open picks newest.
- `crates/taskboard-ui-slint/src/models.rs`:
  - Update `tracking_chip` call site(s) if `TrackingChip` field shape
    changes (status-bar stop button already dispatches
    `StateCommand::StopTracking`).

### Track B — Undo Picker (`#1657` + `#812` + `#1693`)

#### Commit 3: `feat(domain): add UndoLabel row facts and UndoView total_recent (#1657, #812)`
- `crates/taskboard-domain/src/journal.rs`:
  - Extend `UndoLabel` (~line 457) with:
    - `pub redo_delete: Option<BoardId>` (derived via
      `redo_delete_of_entry(entry).map(|t| t.board)`).
    - `pub not_undoable: Option<NotUndoableReason>` (derived from
      `match entry.facts { UndoFacts::NotUndoable(r) => Some(r), _ => None }`).
  - Extend `UndoView` with `pub total_recent: usize` (full count of
    entries in the line for `derive`, or in-scope entries for
    `derive_for_board`, before `.take(UNDO_RECENT_WINDOW)`).
  - Unit tests in `crates/taskboard-domain/src/journal/tests.rs`:
    `UndoLabel` carries `redo_delete` for `DeleteBoard` and
    `not_undoable` for `BoardCeremony`; `total_recent` reflects full
    line depth beyond `UNDO_RECENT_WINDOW`.

#### Commit 4: `feat(ui): arm board-delete redo consent and show row facts in undo picker (#1657, #812)`
- `crates/taskboard-ui-slint/src/view_state.rs`:
  - Ensure `Flow::ConfirmBoardDeleteRedo` (lines 637, 4683–4730)
    supports both bare `Redo` and targeted `RedoTo { target, consent: RedoConsent::Confirmed }`
    (e.g. a `targeted: bool` or `RedoKind` field on
    `ConfirmBoardDeleteRedo` so `commit_board_delete_redo` dispatches
    `RedoTo { target: entry, consent: RedoConsent::Confirmed }` when
    armed from a picker branch row, and `Redo { consent: RedoConsent::Confirmed }`
    when armed from bare `AppRedo`).
- `crates/taskboard-ui-slint/src/adapter/seams/undo.rs` &
  `crates/taskboard-ui-slint/src/adapter/seams/due.rs`:
  - In `on_undo_branch_picked` (`undo.rs:43`) and the keyboard invoke
    twin (`due.rs:713`): check the picked `target` in
    `state.undo.branch_children`; if `row.redo_delete` is `Some(board)`,
    close the picker and arm `begin_board_delete_redo` (targeted)
    instead of dispatching `RedoTo { consent: RedoConsent::None }`.
  - In `on_undo_target_picked` (`undo.rs:36`) and keyboard twin
    (`due.rs:710`): if the picked row has `not_undoable.is_some()`,
    treat as disabled no-op.
- `crates/taskboard-ui-slint/src/adapter/sync.rs` (~line 192):
  - Populate new `UndoPickerRowModel` fields (`undoable: bool`,
    `needs_consent: bool`) and push `undo_picker_window_caption`
    derived from `presentation::undo_picker_window_caption(undo.recent.len(), undo.total_recent)`.
- `crates/taskboard-ui-slint/src/presentation.rs`:
  - Add `pub fn undo_picker_window_caption(shown: usize, total: usize) -> String`
    at the bottom of `presentation.rs` (below line 8887 to avoid
    shifting any `mutation-accepted.txt` lines).
- `crates/taskboard-ui-slint/ui/compositions/action-menu.slint` &
  `ui/globals.slint` (or wherever `UndoPickerRowModel` / `KeyboardState`
  are defined):
  - Add `undoable: bool` to `UndoPickerRowModel` and
    `undo-picker-window-caption: string` to `KeyboardState`.
  - Visually grey/disable `MenuRow` when `!row.undoable` and render the
    engine-derived window caption in `UndoBranchPicker`.

#### Commit 5: `feat(ui): mount UndoBranchPicker on ModalDialogHost with ContextId::UndoPicker (#1693)`
- `crates/taskboard-ui-slint/src/actions.rs`:
  - Add `ContextId::UndoPicker` (`"undo-picker"`). Zero new `ActionId`s
    (`registry.snap` stays untouched!).
- `crates/taskboard-ui-slint/src/keyscope.rs` & `src/adapter/mod.rs`:
  - When `shell.undo_picker` is true, push `ContextId::UndoPicker` at
    the head of `scope_stack` (mirroring `HabitHistory` / `HabitQuota`
    at `keyscope.rs:155–164` and `adapter/mod.rs:1629–1630`).
- `crates/taskboard-ui-slint/src/keymap/presets.rs` &
  `src/keymap/mod.rs`:
  - Add `ContextId::UndoPicker` to masking contexts; bind `Escape` →
    `MenuDismiss` (all presets), `Ctrl+g` → `MenuDismiss` (Emacs),
    plus `MenuNext` / `MenuPrev` / `MenuInvoke` in `ContextId::UndoPicker`
    across Standard, Emacs, and Vi.
  - Update `tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`
    (via `INSTA_UPDATE=always` on the snapshot test). Verify
    `structural__keymap_snapshots__registry.snap` is untouched.
- `crates/taskboard-ui-slint/ui/widgets/modal-dialog-host.slint`:
  - Add `in property <bool> scrim: true;` and gate the scrim fill on
    `root.scrim ? Theme.scrim : transparent`.
- `crates/taskboard-ui-slint/ui/app-window.slint` (~line 1886):
  - Retire `undo-picker-backdrop := TouchArea` and mount
    `UndoBranchPicker` inside `ModalDialogHost { scrim: false; dismissed => root.undo_picker_dismissed(); ... }`.
- `crates/taskboard-ui-slint/tests/inventory/modal_dismiss_reachability.rs`:
  - Empty `SCOPE_EXEMPTIONS` and `HARNESS_EXEMPTIONS` (`&[]`).
  - Add `Self::UndoPicker` to `emacs_has_ctrl_g_dismiss()`.
- `crates/taskboard-ui-slint/tests/journeys/undo_ui_branch_picker_journeys.rs` &
  `undo_family_browse_parity_journeys.rs`:
  - Upgrade `harness.dispatch(ActionId::MenuDismiss)` (lines 244 and
    156) to raw `Escape` / Emacs `Ctrl+g` strokes.

#### Commit 6: `test(ui): add Batch 2a UX journey tests and update mutation-accepted line shifts`
- `crates/taskboard-ui-slint/tests/journeys/batch2a_undo_tracking_journeys.rs`
  (wired into `tests/journey_suites.rs`):
  - Implement all 9 journey tests nominated in the UX plan §6/§8:
    - `us50_s1_undo_picker_arms_context`
    - `us50_s2_raw_escape_dismisses`
    - `us51_s1_branch_delete_arms_consent`
    - `us51_s2_confirm_dispatches_consented_redo_to`
    - `us52_s1_not_undoable_row_disabled`
    - `us52_s2_window_caption_derived`
    - `us53_s1_habit_tracking_chip_visible`
    - `us53_s2_stop_closes_habit`
    - `us54_s1_log_habit_closes_own_open_time_entry`
- `scripts/mutation-accepted.txt`:
  - Update shifted line numbers (see §2 below).

## 2. `scripts/mutation-accepted.txt` Shift Audit

Every touched file was checked against `scripts/mutation-accepted.txt`
at `HEAD` (`17917838`):

| File | Accepted lines | Edit site(s) | Shift impact |
|---|---|---|---|
| `crates/taskboard-domain/src/command.rs` | `1144`, `2216`, `2230`, `3440` | `StopTracking` (`2930`), `LogHabit` (`3360`) | **`3440:23` WILL shift** by net line delta of `StopTracking` + `LogHabit` edits. Lines `1144`, `2216`, `2230` unaffected. |
| `crates/taskboard-domain/src/undo.rs` | `343`, `1377`, `1501`, `1519`, `3651`, `3664`, `3811`, `3812` | Comment next to `LogHabit` (`816–827`) | **Lines `1377`–`3812` WILL shift** by net comment line delta. Line `343` unaffected. |
| `crates/taskboard-ui-slint/src/presentation.rs` | `110`, `443`, `601`, `751..803`, `1309..1537`, `2252..8887` | `tracking_chip` (`1621`); new `undo_picker_window_caption` placed **below `8887`** | **Lines `2252`–`8887` WILL shift** by net line delta of `tracking_chip` edit. Lines `110..1537` unaffected. |
| `crates/taskboard-domain/src/journal.rs` | none | `UndoLabel`, `UndoView` | No shift. |
| `crates/taskboard-ui-slint/src/view_state.rs` | none | `ConfirmBoardDeleteRedo` | No shift. |

Stage 2 MUST re-verify exact line numbers in `scripts/mutation-accepted.txt`
after all edits land.

## 3. Verification Commands (Stage 2)

All `cargo` commands route through `scripts/memory-gate.sh` (never run
`cargo llvm-cov` inside a subagent):

```sh
scripts/memory-gate.sh cargo fmt --all -- --check
scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
scripts/memory-gate.sh cargo nextest run -p taskboard-domain -p taskboard-ui-slint
scripts/ux-coverage.sh .artifacts/plans/2026-12-02-batch2a-undo-tracking-polish-ux-plan.md --gate
```
