# [Plan] Batch 2b — Keymap & History Polish (`#1638`, `#1711`, `#1712`, `#1724`, `#1360`)

- **Date**: 2026-12-02
- **Branch**: `feat/ui-batch2b-keymap-history-polish`
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-batch2b-keymap-history-polish`
- **UX Journey Plan**: `.artifacts/plans/2026-12-02-batch2b-keymap-history-polish-ux-plan.md`
- **Issues**: `Closes #1711, Closes #1638, Closes #1712, Closes #1724, Closes #1360`

## 1. Summary of Changes

All five operator-accepted rulings (2026-12-02 rulings 13a, 14a, 15a, 16a, 17a) live in `crates/taskboard-ui-slint` and land in one cohesive PR with 4 clean, standalone commits.

### Commit 1 — `fix(ui): make Ctrl+Shift+i subject-aware on Today and mount TrackEntries over Today (#1711, #1638)`
- **`crates/taskboard-ui-slint/src/adapter/sync.rs`**:
  - In `route` (adjacent to the `HabitMoveUp`/`HabitMoveDown` subject-aware flip at `:980-1003`), when `self.view_state.view() == ViewId::Today && !self.kiosk && id == ActionId::HabitHistory` and `self.view_state.walk_subject()` is `Some(RowSubject::Task(task))`, flip `id = ActionId::TaskTrackEntries` (and ensure the track-entries opener resolves `task` from the walk subject / one-shot target so `Flow::TrackEntries { task }` opens without requiring `TaskDetail`).
- **`crates/taskboard-ui-slint/src/models.rs`**:
  - Key `track_rows`, `tables.track_entries`, `track_entries_total`, and `track_open` (`:2823-2891`) on the active `Flow::TrackEntries { task } | Flow::TrackEntryForm { task, .. }` in `vs.surfaces().above_levels()` (falling back to `vs.subject_task()`), rather than requiring `vs.subject_task() == Some(*task)`.
- **`crates/taskboard-ui-slint/ui/app-window.slint`**:
  - Mount `TrackEntriesPanel` over Today (when `root.task-model.track-entries-open` and not on `TaskDetail`) via `ModalDialogHost` (centered modal fallback outside `TaskDetail`, so Today never depends on `TaskDetail`'s `TrackPanelFacts`), wiring the same callbacks and closing back to Today symmetrically with `HabitHistory`.
- **Tests**:
  - Add `us1_s1_today_task_history_opens_and_us1_s2_dismisses` (plus kiosk refusal) in `crates/taskboard-ui-slint/tests/journeys/batch2b_keymap_history_polish_journeys.rs`.

### Commit 2 — `fix(ui): anchor HabitScheduleEdit and HabitReminderEdit sections and fix Snooze autofocus (#1712)`
- **`crates/taskboard-ui-slint/src/router.rs`**:
  - Introduce `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum HabitEditAnchor { Default, Schedule, Reminder }`.
  - Change `UiEffect::HabitEdit` to `UiEffect::HabitEdit(HabitEditAnchor)`.
  - Route `ActionId::HabitEdit` -> `UiEffect::HabitEdit(HabitEditAnchor::Default)`, `ActionId::HabitScheduleEdit` -> `UiEffect::HabitEdit(HabitEditAnchor::Schedule)`, `ActionId::HabitReminderEdit` -> `UiEffect::HabitEdit(HabitEditAnchor::Reminder)`.
- **`crates/taskboard-ui-slint/src/adapter/interpret.rs`, `src/adapter/effects.rs`, `src/shell.rs`, `src/flow_table_tests.rs`**:
  - Update pattern matches on `UiEffect::HabitEdit(anchor)`.
  - On open (desktop only; kiosk remains inert), pass the anchor to the Slint window (`focus_habit_editor_section(anchor_index)` or property/callback) after mounting the editor.
- **`crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint`**:
  - Add a `public function focus-first()` (or `focus-checked()`) hook if needed so `weekday-strip` and `mode-strip` can receive keyboard focus cleanly.
- **`crates/taskboard-ui-slint/ui/views/task-view.slint`**:
  - Explicitly set `autofocus: false;` on all non-title `TextField`s in the habit editor (`:611`, `:623`, `:718`, `:803`, `:811`, `:825`) so `Snooze` (`:825`) no longer steals focus on mount.
  - Add a `public function focus-habit-section(anchor: int)` on `TaskView` (forwarded from `AppWindow`) that focuses the target control and scrolls `page` (`Flickable`) to reveal it:
    - `Default (0)` -> Title `TextField` (`viewport-y = 0`)
    - `Schedule (1)` -> `weekday-strip` (PerWeek) / `Anchor day of month` `TextField` (PerMonth) / `Quota period` or `Anchor time` fallback (PerDay), scrolling `page` to the section
    - `Reminder (2)` -> `mode-strip` (or `Offset days` `TextField`), scrolling `page` to the section
- **Tests**:
  - Add `us2_s1_s2_s3_habit_editor_anchor_focus_and_scroll` (plus kiosk inertness) in `crates/taskboard-ui-slint/tests/journeys/batch2b_keymap_history_polish_journeys.rs`.

### Commit 3 — `fix(ui): make Keymap::first_binding_display shadow-aware and drop dead Alt+Left NavFocusBoard (#1724)`
- **`crates/taskboard-ui-slint/src/keymap/mod.rs`**:
  - In `Keymap::first_binding_display` (`:150-169`), filter candidate sequences in each visible context by checking that:
    1. `self.resolve(chain, seq) == Some(action)` (not shadowed by a higher-precedence context), and
    2. No strict prefix `seq[..k]` (`1 <= k < seq.len()`) resolves to a different action (`self.resolve(chain, &seq[..k]).is_none()`), preventing strict-prefix traps from being advertised.
- **`crates/taskboard-ui-slint/src/keymap/presets.rs`**:
  - Remove dead `(ActionId::NavFocusBoard, ContextId::Global, &["Alt+Left"])` in Standard (`:583`) and Emacs (`:1182`).
  - Fix the stale comment at `:1177-1181` (Emacs's primary is `Ctrl+x Ctrl+b`).
  - Keep Vi's unshadowed `Alt+Left`.
- **`crates/taskboard-ui-slint/src/keymap/chain_oracle.rs`**:
  - Remove the two `NavFocusLeft > NavFocusBoard` `Alt+Left` entries for `Preset::Standard` and `Preset::Emacs` (`:684-700`).
- **Snapshots & Tests**:
  - Refresh `crates/taskboard-ui-slint/tests/snapshots/*resolved_preset_keymaps*.snap`.
  - Add unit tests in `src/keymap/mod.rs` and `us3_s1_shadow_aware_hints_and_nav_focus_board` in `batch2b_keymap_history_polish_journeys.rs`.

### Commit 4 — `refactor(ui): route AlarmWindow keys through Keymap::resolve (#1360)`
- **`crates/taskboard-ui-slint/src/adapter/settings_vm.rs`**:
  - Widen `pub(in crate::adapter) fn to_stroke` (`:423`) to `pub(crate) fn to_stroke`.
- **`crates/taskboard-ui-slint/ui/alarm-window.slint`**:
  - Add `pure callback intercept-key(string, KeyboardModifiers) -> bool;` on `AlarmWindow`.
  - Replace the 6 hardcoded key branches (`:162-182`) in `FocusScope::key-pressed(e)` with `root.intercept-key(e.text, e.modifiers) ? accept : reject`.
- **`crates/taskboard-ui-slint/src/lib.rs`**:
  - Add `keymap: crate::keymap::Keymap` (cloned from `settings.keymap`) to `AlarmLanes`.
- **`crates/taskboard-ui-slint/src/alarms.rs`**:
  - Pass `&lanes.keymap` into `install_alarm_callbacks`.
  - Wire `window.on_intercept_key(...)` to convert `(text, modifiers)` via `to_stroke`, resolve via `keymap.resolve(&[ContextId::AlarmWindow], &[stroke])`, and dispatch `MenuPrevious` -> `select(-1)`, `MenuNext` -> `select(1)`, `AlarmDismiss` -> `dismiss(selected)`, `AlarmSnooze` -> `snooze(selected)`, `AlarmCancel` -> `cancel(selected)`, `MenuDismiss` -> `escape_requested()`, returning `true` when handled and `false` otherwise.
  - Note: `alarms.rs` is outside `src/adapter/`, so `repeater_refresh_guard.rs` (which scans `src/adapter/` for `window.on_*`) is unaffected; verify `alarm_window_structural.rs` and `modal_dismiss_reachability.rs` stay green.
- **Tests**:
  - Add unit/integration test verifying default `AlarmWindow` keys AND a custom `Keymap` override for `AlarmDismiss` / `AlarmSnooze` / `AlarmCancel`.

## 2. File Touch List

- `crates/taskboard-ui-slint/src/adapter/sync.rs`
- `crates/taskboard-ui-slint/src/adapter/interpret.rs`
- `crates/taskboard-ui-slint/src/adapter/effects.rs`
- `crates/taskboard-ui-slint/src/adapter/settings_vm.rs`
- `crates/taskboard-ui-slint/src/alarms.rs`
- `crates/taskboard-ui-slint/src/flow_table_tests.rs`
- `crates/taskboard-ui-slint/src/keymap/chain_oracle.rs`
- `crates/taskboard-ui-slint/src/keymap/mod.rs`
- `crates/taskboard-ui-slint/src/keymap/presets.rs`
- `crates/taskboard-ui-slint/src/lib.rs`
- `crates/taskboard-ui-slint/src/models.rs`
- `crates/taskboard-ui-slint/src/router.rs`
- `crates/taskboard-ui-slint/src/shell.rs`
- `crates/taskboard-ui-slint/ui/alarm-window.slint`
- `crates/taskboard-ui-slint/ui/app-window.slint`
- `crates/taskboard-ui-slint/ui/views/task-view.slint`
- `crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint`
- `crates/taskboard-ui-slint/tests/journey_suites.rs` (register new journey module)
- `crates/taskboard-ui-slint/tests/journeys/batch2b_keymap_history_polish_journeys.rs` (new)
- `crates/taskboard-ui-slint/tests/snapshots/` (`resolved_preset_keymaps` snapshot refresh)

## 3. Audit: `scripts/mutation-accepted.txt` & Inventory Tests

- **`scripts/mutation-accepted.txt`**: Audited via `grep` — **0 entries** reference any of the touched files (`models.rs`, `sync.rs`, `interpret.rs`, `router.rs`, `alarms.rs`, `keymap/mod.rs`, `keymap/presets.rs`, `lib.rs`). No line-number shifts expected.
- **Inventory tests to verify**:
  - `chain_oracle` (updated for Standard/Emacs `Alt+Left` removal)
  - `keymap_snapshots` (refreshed `resolved_preset_keymaps.snap`)
  - `modal_dismiss_reachability` (`TrackEntries` & `AlarmWindow` dismissibility)
  - `repeater_refresh_guard` (no unbatched `window.on_*` added under `src/adapter/`)
  - `seam_inventory` (no new uninventoried `AppWindow` callbacks)
  - `alarm_window_structural` (`AlarmWindow` structural invariants)

## 4. Verification Commands (Stage 2)

All cargo invocations MUST route through `scripts/memory-gate.sh` (never run `cargo llvm-cov` inside a subagent):

```sh
scripts/memory-gate.sh cargo fmt --all -- --check
scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
scripts/ux-coverage.sh .artifacts/plans/2026-12-02-batch2b-keymap-history-polish-ux-plan.md --gate
```
