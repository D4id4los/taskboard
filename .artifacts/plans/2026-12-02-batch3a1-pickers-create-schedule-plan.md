# Plan: Batch 3a-1 — Target-Board Pickers, Remote Board Create Confirm & `TaskStartToday`

**Date:** 2026-12-02
**Branch:** `feat/ui-batch3a1-pickers-create-schedule`
**Base HEAD:** `2e48438c`
**Origin:** Operator-accepted Design Batch 3a-1 (2026-12-02 rulings 18a/#813, 19a/#1314, 20a/#820, 23a/#1448) and accepted UX journey plan `.artifacts/plans/2026-12-02-batch3a1-pickers-create-schedule-ux-plan.md` (stories `US-51`–`US-54`, wiring `W-1`–`W-8`, rulings `R-1`–`R-5`).
**Issues:** `#813`, `#1314`, `#820`, `#1448` (out of scope: `#1766` habit-edit board reassignment).

---

## 1. Critical Pre-Implementation Findings (verified on `2e48438c`)

### 1.1 `dropdown-host` z-order in `ui/app-window.slint` (CRITICAL — `#813`)

In `crates/taskboard-ui-slint/ui/app-window.slint` on `HEAD`:
- `dropdown-host` (`if (DropdownFacts.open): dropdown-host := AnchoredOverlayHost`) is declared at **lines 1580–1671**.
- `ActionMenu` (`menu-backdrop` + `ActionMenu` + submenu flyout) is declared at **lines 1788–1880**.
- `TooltipPanel` is declared at **lines 1914–1916**.
- `CaptureOverlay`'s `ModalDialogHost` is declared at **lines 1935–1960** (followed by `RecurEditor` `:1970`, `ExportDialog` `:2003`, `SearchPalette` `:2037`, `HabitHistoryView` `:2065`, `ReviewWalkOverlay` `:2096`, abort confirm `:2167`, `FocusOverlay` `:2201`, and `board-drag-open` ghost `:2223`).

Because Slint paints and hit-tests later siblings **on top of** earlier siblings, leaving `dropdown-host` at line 1580 while mounting a `Dropdown` inside `CaptureOverlay` (line 1935) makes the capture target flyout paint **behind** `CaptureOverlay`'s modal scrim and dialog panel, and any click on a flyout row would hit `ModalDialogHost`'s scrim (`DialogKind.edit` → `accepted` → commits & closes capture!).

**Required fix in `ui/app-window.slint` + menu openers:**
1. Move the entire `if (DropdownFacts.open): dropdown-host := AnchoredOverlayHost { ... }` block **after** the `ModalDialogHost` / `FocusOverlay` block (after line 2222, just ahead of `TooltipPanel` and the `board-drag-open` ghost). Every current and future `ModalDialogHost` consumer hosting a `Dropdown` then gets its flyout rendered and hit-tested above its scrim and dialog panel.
2. Move `if (TooltipState.pending || TooltipState.visible): TooltipPanel { ... }` immediately **after** `dropdown-host` (just before `board-drag-open` ghost) so `DropdownFlyout`'s `row-hovered` tooltips (and tooltips on modal dialogs) continue to paint on top of `dropdown-host` (`TooltipPanel` has no `TouchArea`, so clicks pass through).
3. Preserve the `ActionMenu` modal-takeover invariant (`app-window.slint:1566`: no flyout survives under an open menu) explicitly in Rust: call `window.global::<crate::DropdownFacts>().set_open(false);` inside `UiEffect::OpenMenu` (`src/adapter/effects.rs:89`) and `open_context_menu` / `open_context_menu_with` (`src/adapter/seams/context.rs:41,198`).
4. Close consumer-owned dropdowns on host teardown so a flyout can never outlive its dialog/form:
   - When `Flow::Capture` closes or re-opens, close `DropdownFacts` if `consumer == DropdownConsumer::CaptureTarget`.
   - When habit create commits or disarms (`disarm_habit_create`, `HabitCreateToggle` off-arm, `on_habits_create_confirmed` success), close `DropdownFacts` if `consumer == DropdownConsumer::HabitCreateBoard`.

### 1.2 `CaptureOverlay` multi-control focus-loss trap (CRITICAL — `#813`)

On `HEAD`, `capture-overlay.slint:43` wires `capture-field`'s `focus-lost() => root.text-flow-focus-lost();`. In `adapter/seams/task.rs:80` → `view_state.rs:4475`, `text-flow-focus-lost` calls `settle_flow`, whose `Flow::Capture` arm calls `self.close_capture()`.

With a target `Dropdown` added inside `CaptureOverlay`, pressing `Tab` (or clicking the `Dropdown`) moves Slint focus off `capture-field` onto `Dropdown::field-scope`, firing `capture-field`'s `focus-lost()` — which would **immediately close `CaptureOverlay`**!

**Required fix (matching the `FocusOverlay` multi-control precedent documented at `view_state.rs:4479-4485`):**
- Remove `focus-lost() => root.text-flow-focus-lost();` from `capture-field` in `ui/compositions/capture-overlay.slint`.
- Remove the now-unused `callback text-flow-focus-lost();` declaration from `CaptureOverlay` and its forwarding line at `ui/app-window.slint:1958` (keeps `view_mount_inventory.rs` clean with zero dead callbacks).
- Update `CaptureOverlay`'s `ModalDialogHost` `walk-stops` at `ui/app-window.slint:1940` from `walk-stops: 1;` to `walk-stops: 2;` (stop 0 = `capture-field`, stop 1 = target `Dropdown`).
- Keep `Flow::Capture => self.close_capture()` in `view_state.rs:4475` untouched for foreign-flow settles (`OpenMenu`, `BeginCapture`, view switches). All interactive exits remain intact: `Return` commits & stays open (empty closes), `Escape` closes via `ModeNormal`, and outside scrim click routes `ModalDialogHost::accepted` → `capture_accepted(); capture_dismiss_requested()`.

### 1.3 Keyboard interception & Escape precedence (`keyscope.rs` + `adapter/sync.rs`)

Verified exact execution order in `Adapter::intercept_inner` (`src/adapter/sync.rs:356-449`) and `special_scope_arms` (`:593-665`):
- **Typing in `capture-field`:** `text_focus_count == 1`, `shell.mode == Mode::Insert` → `monopoly_declines` delivers all bare printables; `Return` commits capture; `Tab` is unbound in `ViInsert`/`Global` so Slint native Tab traversal moves focus to target `Dropdown`'s `field-scope`.
- **Focused closed `Dropdown` in `CaptureOverlay`:** `Dropdown`'s `field-scope` increments `EditingFacts.activation-focus-count` (`dropdown.slint:452`) while `text_focus_count == 0` (`shell.mode` stays `Mode::Insert` because `Flow::Capture != Flow::None` at `sync.rs:365`). `activation_reserved` (`keyscope.rs:356`, `sync.rs:415`) is `true` for bare `Return`/`Space` (`!menu_open && !palette`), yielding `Return`/`Space` to `Dropdown`'s `key-pressed` to open the flyout instead of committing capture! Bare `Escape` is NOT activation-reserved, so `Escape` with the dropdown closed still resolves `ModeNormal` → closes `CaptureOverlay`.
- **Open `Dropdown` flyout in `CaptureOverlay` OR `HabitsSection`:** `special_scope_arms` checks `window.global::<crate::DropdownFacts>().get_open()` at `sync.rs:619` **ahead of** `habit_create_dismisses` (`:648`) and **ahead of** the keymap resolver! Thus `Up`/`Down`/`Ctrl+n`/`Ctrl+p`/`Escape`/`Return` decline cleanly to `Dropdown::field-scope.key-pressed`, closing ONLY the flyout on `Escape` and selecting the highlighted row on `Return`.
  - Update the doc comment on `LadderGlobal::TaskDetailPriority` (or rename to `LadderGlobal::Dropdown` — internal to `taskboard-ui-slint`, check `keyscope.rs` unit tests!) and `sync.rs:619-625` to note that this arm serves all generic `DropdownFacts` consumers (`TaskImportance`, `TaskUrgency`, `CaptureTarget`, `HabitCreateBoard`).

### 1.4 Zero line-shift discipline for `scripts/mutation-accepted.txt`

Audited `scripts/mutation-accepted.txt` against `HEAD`:
- `crates/taskboard-ui-slint/src/presentation.rs`: 46 accepted entries, **highest line is `8887`** (`habit_month_flipped` at `:8885`); `#[cfg(test)]` starts at line `8898`.
  - **Rule for Stage 2:** place the new shared `target_board_options` helper + `TargetBoardOption` + `CAPTURE_INBOX_LABEL` in `presentation.rs` **strictly after line 8890** (immediately before `#[cfg(test)]` at line `8898`), and add its unit tests inside a `#[cfg(test)]` block after line `8898`. **Result: 0 line shifts in `presentation.rs`.**
- `crates/taskboard-ui-slint/src/view_state.rs`: 1 accepted entry at line **`1905`** (`ViewState::switch_plan_pane`, `:1899-1908`).
  - **Rule for Stage 2:** keep `capture_target: Option<BoardId>` on `Adapter` (mirroring `habit_create_board` and `label_form`/`priority_open` at `adapter/refresh.rs:762-772`, zero edits above line `1908` in `view_state.rs`), and add `pub fn commit_capture_to(&mut self, board: Option<BoardId>) -> Vec<FlowOutcome>` at line ~`3374` (delegating `commit_capture(&mut self)` to `self.commit_capture_to(None)`). **Result: 0 line shifts in `view_state.rs`.**
- No other file touched by Batch 3a-1 appears in `scripts/mutation-accepted.txt`. **Zero edits to `scripts/mutation-accepted.txt` required.**
- **No new text-producing mutants:** format `CaptureOverlay`'s dynamic hint caption in Slint markup using `in property <bool> target-is-inbox` + `in property <string> target-label` instead of adding a phrase-returning Rust function to `presentation.rs`.

---

## 2. Detailed Design per Deliverable

### 2.0 Shared Live-Board Picker Projection (`#813` + `#1314`)

In `crates/taskboard-ui-slint/src/presentation.rs` (placed right after `habit_month_flipped` at line ~8892, before `#[cfg(test)]`):

```rust
pub const CAPTURE_INBOX_LABEL: &str = "Inbox (global)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetBoardOption {
    pub board: Option<BoardId>,
    pub label: String,
    pub selected: bool,
}

/// Projects the ordered target-board options for a live-board picker
/// (#813 capture funnel with `include_inbox = true`; #1314 Today habit
/// create with `include_inbox = false`). Returns `(options, selected_index,
/// active_field_label)`.
///
/// Re-validates `selected` against `live_boards(state)`: if `selected` is
/// absent, archived, or deleted, falls back to index 0 (`Inbox (global)`
/// when `include_inbox` is true; the first live board per D-4 otherwise).
#[must_use]
pub fn target_board_options(
    state: &AppState,
    selected: Option<BoardId>,
    include_inbox: bool,
) -> (Vec<TargetBoardOption>, usize, String)
```

In `crates/taskboard-ui-slint/src/models.rs` (or a small helper in `adapter/refresh.rs`), convert `Vec<TargetBoardOption>` to `Vec<DropdownRow>` (`indicator: DropdownIndicator::None`, `tone: DropdownTone::Neutral`, `selected: opt.selected`, `busy: false`).

### 2.1 Item 1 — Capture Funnel Target-Board Picker (`#813`, ruling 18a, `US-51`)

- **`ui/widgets/dropdown.slint`**: add `capture-target` (and `habit-create-board` for Item 2) to `export enum DropdownConsumer`.
- **`ui/compositions/capture-overlay.slint`**:
  - Import `Dropdown`, `DropdownConsumer`, `DropdownRow` from `"../widgets/dropdown.slint"`.
  - Add properties:
    - `in property <[DropdownRow]> target-rows: [];`
    - `in property <int> target-index: 0;`
    - `in property <string> target-label: "Inbox (global)";`
    - `in property <bool> target-is-inbox: true;`
  - Add callback: `callback capture-target-picked(int);`
  - Remove `callback text-flow-focus-lost();` and remove `focus-lost() => root.text-flow-focus-lost();` on `capture-field` (§1.2).
  - Layout inside `VerticalLayout`:
    1. `capture-field := TextField { ... }` (unchanged placeholder/label/text/edited/accepted; stays stop 0, grabs focus on mount via `MaskWalkFacts` watcher).
    2. Target picker row (`HorizontalLayout`, `spacing: Theme.space-2`): `RoleText` (`role: Typography.caption`, `text-color: Theme.text-secondary`, `text: "Target"`, `vertical-alignment: center`) + `Dropdown` (`horizontal-stretch: 1`, `rows: root.target-rows`, `selected-index: root.target-index`, `field-text: root.target-label`, `field-label: "Capture target"`, `field-description: "Board or inbox receiving captured tasks."`, `consumer: DropdownConsumer.capture-target`, `row-activated(i) => { root.capture-target-picked(i); }`).
    3. Dynamic hint caption `RoleText`:
       ```slint
       text: root.target-is-inbox
           ? "Return commits into the inbox and stays open · Escape closes"
           : "Return commits into " + root.target-label + " and stays open · Escape closes";
       ```
- **`ui/app-window.slint`**:
  - Window properties:
    - `in-out property <[DropdownRow]> capture-target-rows: [];`
    - `in-out property <int> capture-target-index: 0;`
    - `in-out property <string> capture-target-label: "Inbox (global)";`
    - `in-out property <bool> capture-target-is-inbox: true;`
  - Window callback: `pure callback capture-target-picked(int);`
  - On `CaptureOverlay` mount inside `ModalDialogHost`:
    - `walk-stops: 2;`
    - Forward `target-rows`, `target-index`, `target-label`, `target-is-inbox`, and `capture-target-picked(i) => root.capture-target-picked(i)`.
    - Remove `text-flow-focus-lost() => root.text-flow-focus-lost();`.
  - Move `dropdown-host` after all `ModalDialogHost` / `FocusOverlay` mounts, and move `TooltipPanel` immediately after `dropdown-host` (§1.1).
  - In `dropdown-host`'s `DropdownFlyout::row-activated(index)`: add `else if (DropdownFacts.consumer == DropdownConsumer.capture-target) { root.capture-target-picked(index); }` (and `habit-create-board` arm for Item 2).
- **`src/view_state.rs`**:
  - At `commit_capture` (line ~3374): factor `pub fn commit_capture_to(&mut self, board: Option<BoardId>) -> Vec<FlowOutcome>` emitting `StateCommand::CaptureTask { title: thought, board }` (keeping `Flow::Capture` and `Mode::Insert`, clearing buffer); `pub fn commit_capture(&mut self)` delegates to `self.commit_capture_to(None)`.
- **`src/adapter/`**:
  - `adapter/mod.rs`: add `capture_target: Option<BoardId>` field to `Adapter` (initialized `None`); add `capture_targets: Vec<Option<BoardId>>` to `IdTables` (in `models.rs` where `IdTables` is defined — check exact struct location).
  - `adapter/sync.rs` / `adapter/refresh.rs`:
    - When `!matches!(self.view_state.flow(), Flow::Capture)`, reset `self.capture_target = None` and close `DropdownFacts` if `consumer == DropdownConsumer::CaptureTarget`.
    - Push `capture-target-rows`, `capture-target-index`, `capture-target-label`, `capture-target-is-inbox` from `presentation::target_board_options(&state, self.capture_target, true)` and store `tables.capture_targets`. If `self.capture_target` was `Some(id)` and is no longer live in `live_boards(&state)`, clear `self.capture_target = None` so the field and commit agree.
  - `adapter/seams/board.rs`:
    - Install `window.on_capture_target_picked` via `install_seam!`: look up `a.tables.capture_targets.get(idx)` (absorb out-of-range), assign `a.capture_target = target`, call `a.refresh_forced(&window)`.
    - Factor `Adapter::commit_capture(&mut self) -> Vec<FlowOutcome>`: load `state`, re-validate `self.capture_target` against `live_boards(&state)` (if `Some(id)` is no longer live, reset `self.capture_target = None`), then call `self.view_state.commit_capture_to(self.capture_target)`.
    - Call `a.commit_capture()` from BOTH `on_capture_accepted` (`seams/board.rs:523`) AND `(Flow::Capture, UiEffect::Activate)` (`interpret.rs:590`)!
  - `tests/inventory/seam_inventory.rs`: add `"capture_target_picked"`.

### 2.2 Item 2 — Habit Create Target-Board Picker on Today (`#1314`, ruling 19a, `US-52`)

- **`ui/widgets/dropdown.slint`**: add `habit-create-board` to `DropdownConsumer` (paired with `capture-target`).
- **`ui/compositions/habits.slint`**:
  - Import `Dropdown`, `DropdownConsumer`, `DropdownRow` from `"../widgets/dropdown.slint"`.
  - Add properties to `HabitsSection`:
    - `in property <bool> create-board-picker-visible: false;`
    - `in property <[DropdownRow]> create-board-rows: [];`
    - `in property <int> create-board-index: 0;`
    - `in property <string> create-board-label: "";`
  - Add callback: `callback create-board-picked(int);`
  - Inside `if (root.editing-enabled && root.create-open): VerticalLayout` right below Row 1's `HorizontalLayout` and above the invalid-quota `StatusNotice`, add conditional Row 2 (mount-gated `if`, NEVER `visible:` per `widget_policy_inventory.rs`!):
    ```slint
    if (root.create-board-picker-visible): HorizontalLayout {
        spacing: Theme.space-2;
        RoleText {
            role: Typography.caption;
            text-color: Theme.text-secondary;
            text: "Board";
            vertical-alignment: center;
        }
        Dropdown {
            horizontal-stretch: 1;
            rows: root.create-board-rows;
            selected-index: root.create-board-index;
            field-text: root.create-board-label;
            field-label: "Habit board";
            field-description: "Board that owns the new habit.";
            field-enabled: root.editing-enabled;
            consumer: DropdownConsumer.habit-create-board;
            row-activated(index) => { root.create-board-picked(index); }
        }
    }
    ```
- **`ui/views/today-view.slint`**:
  - Import `DropdownRow` from `"../widgets/dropdown.slint"`.
  - Declare forwarding properties & callback on `TodayView`:
    - `in property <bool> habits-create-board-picker-visible: false;`
    - `in property <[DropdownRow]> habits-create-board-rows: [];`
    - `in property <int> habits-create-board-index: 0;`
    - `in property <string> habits-create-board-label: "";`
    - `callback habits-create-board-picked(int);`
  - Forward all 5 bindings on **BOTH** `HabitsBlock` mounts in `today-view.slint` — the wide two-column arm (`:748`) AND the narrow single-column arm (`:843`)!
- **`ui/app-window.slint`**:
  - Window properties: `habits-create-board-picker-visible`, `habits-create-board-rows`, `habits-create-board-index`, `habits-create-board-label`.
  - Window callback: `pure callback habits-create-board-picked(int);`
  - Forward all 5 bindings into `TodayView` (`:781+`).
  - In `dropdown-host`'s `DropdownFlyout::row-activated(index)`: add `else if (DropdownFacts.consumer == DropdownConsumer.habit-create-board) { root.habits-create-board-picked(index); }`.
- **`src/adapter/`**:
  - `adapter/mod.rs`: add `habit_create_board: Option<BoardId>` (initialized `None`); add `habit_create_boards: Vec<BoardId>` to `IdTables`.
  - `adapter/refresh.rs` (around line 1115):
    - Reconcile `self.habit_create_board`: if `Some(id)` is no longer in `live_boards(&state)`, clear to `None`.
    - Call `presentation::target_board_options(&state, self.habit_create_board, false)`.
    - Push `habits-create-board-picker-visible` (`!self.kiosk && options.len() > 1`), `habits-create-board-rows`, `habits-create-board-index`, `habits-create-board-label`, and update `self.tables.habit_create_boards`.
  - `adapter/sync.rs` (`disarm_habit_create` `:702`) + `adapter/interpret.rs` (`HabitCreateToggle` off-arm `:501`): clear `self.habit_create_board = None` and close `DropdownFacts` if `consumer == DropdownConsumer::HabitCreateBoard`.
  - `adapter/seams/habit.rs`:
    - Install `window.on_habits_create_board_picked` via `install_seam!`: resolve `a.tables.habit_create_boards.get(idx)`, set `a.habit_create_board = Some(board)`, call `a.refresh_forced(&window)`.
    - Update `on_habits_create_confirmed` (`:232-288`): load fresh `state` and `let live = taskboard_domain::order::live_boards(&state);`.
      - If `live.is_empty()` → `a.disarm_habit_create(&window); return false;`
      - If `let Some(picked) = a.habit_create_board`:
        - If `live.iter().any(|b| b.id == picked)` → `board = picked`.
        - Else (picked board vanished in a race before refresh) → reset `a.habit_create_board = None`, `drop(state)`, `a.refresh_forced(&window)`, `return false;` (keeps typed title/quota so the user sees the updated live board and never silently lands a habit on an unintended board!).
      - Else (`a.habit_create_board == None`, default / single-board) → `board = live[0].id` (D-4 first-live-board law).
      - On successful commit, clear `a.habit_create_board = None` and close `DropdownFacts` if `consumer == DropdownConsumer::HabitCreateBoard`.
  - `tests/inventory/seam_inventory.rs`: add `"habits_create_board_picked"`.

### 2.3 Item 3 — Settings Unbound Remote-Board Create Confirm Strip (`#820`, ruling 20a, `US-53`)

- **`ui/views/settings-view.slint`** (`:1261-1336`):
  - Wrap the `if item.kind == ConnectionItemKind.remote:` branch in a `VerticalLayout { spacing: Theme.space-1; ... }` so the resting row is a `HorizontalLayout` (identical geometry to today) and the conditional armed strip renders cleanly below it at full row width (never crushing `remote-picker` at 600px).
  - Change line 1330 button label from `"Create local board"` → **`"Create & bind local copy"`**.
  - Mount the 1-step confirm strip (matching `settings-view.slint:1294-1314` Disconnect strip verbatim, using `if`, never `visible:`):
    ```slint
    if item.armed && item.kind == ConnectionItemKind.remote && !item.bound: HorizontalLayout {
        spacing: Theme.space-2;
        RoleText {
            role: Typography.caption;
            text-color: Theme.text-secondary;
            text: "Creates local board \"" + item.title + "\" bound to this remote.";
            vertical-alignment: center;
            horizontal-stretch: 1;
            overflow: elide;
        }
        TextButton {
            label: "Confirm create";
            enabled: !SettingsModel.busy;
            clicked => { root.remove-confirmed(index); }
        }
        TextButton {
            label: "Cancel";
            enabled: true;
            clicked => { root.remove-cancelled(); }
        }
    }
    ```
- **`src/adapter/settings.rs`**:
  - Change `settings_create_item` (`:1736-1762`) to **arm** instead of immediately dispatching:
    - Guard: require `matches!(self.settings.items.get(item), Some(ItemAddr::Remote { bound: None, .. }))` and `self.settings.pending.is_none()`.
    - Call `self.settings_arm_item(item); self.push_settings(window);` (zero requests dispatched on first click).
  - Extract `fn settings_send_create(&mut self, window: &AppWindow, connector: &str, remote: RemoteBoardId)` (mirroring `settings_send_remove` `:1431` and `settings_send_detach` `:1452`).
  - In `settings_remove_confirmed` (`:1386-1406`): add the arm
    ```rust
    ItemAddr::Remote {
        connector,
        remote,
        bound: None,
    } => self.settings_send_create(window, &connector, remote),
    ```
  - `settings_remove_cancelled` already clears `self.settings.armed_item = None; self.push_settings(window);`.
  - No new window callbacks needed (`settings_create_clicked`, `settings_remove_confirmed`, `settings_remove_cancelled` are already installed and listed in `seam_inventory.rs`).
- **Update existing journey test**: `tests/journeys/files_roster_and_sync_journeys.rs:1190` (`create_local_board_routes_and_the_row_renders_bound`) — assert `invoke_settings_create_clicked(row)` arms the row with 0 requests, then `invoke_settings_remove_confirmed(row)` dispatches the single `UiRequest::CreateLocalBoard`.

### 2.4 Item 4 — Start-Only `ActionId::TaskStartToday` Quick Verb (`#1448`, ruling 23a, `US-54`)

- **`src/actions.rs`**:
  - Add `TaskStartToday` variant to `ActionId` (`:356`), mapping `Self::TaskStartToday => "task.start-today"` in `ActionId::id()` (`:864`).
  - Add `ActionEntry` to `REGISTRY` right after `TaskUnschedule` (`:1887`):
    - `id: ActionId::TaskStartToday`
    - `label: "Start today"`
    - `contexts: TASK_CONTEXTS`
    - `category: Category::Task`
    - `enabled: true`
    - `menu_rank: 106` (unique within `MenuGroup::Task`; sorts directly after `TaskUnschedule` in `TASK_CURATED_CORE` and on Board/Today/StackDetail group pages, before `ReminderSnooze` `110`)
    - `description: "Stamps the focused task's scheduled start to today at the day window's start without changing its due date; confirmation-free."`
    - `menu_group: Some(MenuGroup::Task)`
  - Fix stale pre-`#1428` descriptions:
    - `TaskScheduleToday` (`:1865`): `"Schedules the focused task for today by stamping its start at today's window start and its due date at today's window end; confirmation-free."`
    - `TaskScheduleTomorrow` (`:1875`): `"Schedules the focused task for tomorrow by stamping its start at tomorrow's window start and its due date at tomorrow's window end; confirmation-free."`
  - Add `ActionId::TaskStartToday` to `ALL` in `actions.rs::tests::registry_covers_every_action_exactly_once` (`:3395`).
- **`src/router.rs`**:
  - Add `ActionId::TaskStartToday` arm in `ActionRouter::dispatch` (`:2250`):
    ```rust
    ActionId::TaskStartToday => match (ctx.focused_task, ctx.day_window, ctx.today_first_instant) {
        (Some(id), Some(_), Some(first)) => DispatchOutcome::Command(StateCommand::UpdateTask {
            id,
            changes: taskboard_domain::TaskChanges {
                scheduled: Some(Some(first)),
                ..taskboard_domain::TaskChanges::default()
            },
        }),
        _ => DispatchOutcome::NoTarget,
    },
    ```
  - Add unit tests in `router.rs` pinning `scheduled: Some(Some(first))`, `duedate: None`, and `NoTarget` when unfocused or missing `today_first_instant`.
- **`src/menu.rs`**:
  - Add `ActionId::TaskStartToday` to `TASK_CURATED_CORE` (`:246`), `TASK_CONTEXT` (`:602`), and `TASK_CONTEXT_MULTI` (`:448`: `&[ActionId::TaskComplete, ActionId::TaskStartToday, ActionId::TaskDelete]`, destructive `TaskDelete` last per BF-W-N2).
  - Do **NOT** modify `task_quick_bar` (`:715`) or `multi_quick_bar` (`:773`) — stays at 4 visible quick-bar icons!
  - Update `menu.rs::tests::group_page_projects_the_groups_rows_with_hints` (`:1215`) and add unit tests verifying `TaskStartToday` is in `task_context_page` and `TASK_CONTEXT_MULTI` (before `TaskDelete`) and absent from both quick bars.
- **`src/adapter/sync.rs`**:
  - Add `| ActionId::TaskStartToday` to `route_inner`'s multi-select verb intercept (`:878-885`).
  - Add `ActionId::TaskStartToday` arm to `route_selection_verb` (`:786`) dispatching per-member `StateCommand::UpdateTask { id: member, changes: TaskChanges { scheduled: Some(Some(first)), ..Default::default() } }` in `selection_anchor_order(&state)`.
- **Keymap / Presets:** NO edits to `src/keymap/presets.rs` (menu-only per ruling 23a; `resolved_preset_keymaps.snap` stays unchanged!).
- **Update existing journey test**: `tests/journeys/focus_restore_and_board_interaction_journeys.rs:1264-1268` (`us4_s3_multi_menu_withholds_single_target_rows`) — update expected multi row vec from `["task.complete", "task.delete"]` to `["task.complete", "task.start-today", "task.delete"]`.
- **Snapshot update:** regenerate `tests/inventory/snapshots/structural__keymap_snapshots__registry.snap` via `INSTA_UPDATE=always` (inspect diff line-by-line: must show ONLY the new `task.start-today` entry and the two updated `#1428` descriptions on `task.schedule-today` / `task.schedule-tomorrow`; `resolved_preset_keymaps.snap` must have ZERO diff).

---

## 3. Exact File Touch List (Stage 2)

| File | Deliverable(s) | Change summary |
|---|---|---|
| `crates/taskboard-ui-slint/src/presentation.rs` | `#813`, `#1314` | Add `CAPTURE_INBOX_LABEL`, `TargetBoardOption`, `target_board_options` **below line 8890** (zero mutation-accepted shifts) + unit tests |
| `crates/taskboard-ui-slint/src/models.rs` | `#813`, `#1314` | Add `capture_targets` + `habit_create_boards` to `IdTables` (and `DropdownRow` mapper if hosted here) |
| `crates/taskboard-ui-slint/src/view_state.rs` | `#813` | Add `commit_capture_to(&mut self, board: Option<BoardId>)` at line ~3374 (**below line 1908**, zero mutation-accepted shifts) + unit test |
| `crates/taskboard-ui-slint/src/keyscope.rs` | `#813`, `#1314` | Document/widen generic `DropdownFacts` ladder arm covering `CaptureTarget` & `HabitCreateBoard` |
| `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` | `#813`, `#1314` | Add `DropdownConsumer::{capture-target, habit-create-board}` |
| `crates/taskboard-ui-slint/ui/compositions/capture-overlay.slint` | `#813` | Add inline target `Dropdown` row, dynamic caption, `capture-target-picked`; drop `text-flow-focus-lost` |
| `crates/taskboard-ui-slint/ui/compositions/habits.slint` | `#1314` | Add conditional Row 2 board `Dropdown` (`if root.create-board-picker-visible:`) + `create-board-picked` |
| `crates/taskboard-ui-slint/ui/views/today-view.slint` | `#1314` | Forward 4 board-picker properties + `habits-create-board-picked` through **both** `HabitsBlock` arms (`:748` and `:843`) |
| `crates/taskboard-ui-slint/ui/views/settings-view.slint` | `#820` | Honest `"Create & bind local copy"` label + conditional armed confirm strip on unbound remote rows |
| `crates/taskboard-ui-slint/ui/app-window.slint` | `#813`, `#1314` | Move `dropdown-host` above `ModalDialogHost` + `TooltipPanel` above `dropdown-host`; wire `capture-target-*` & `habits-create-board-*` props/callbacks; `CaptureOverlay` `walk-stops: 2` |
| `crates/taskboard-ui-slint/src/adapter/mod.rs` | `#813`, `#1314` | Add `capture_target: Option<BoardId>` and `habit_create_board: Option<BoardId>` fields |
| `crates/taskboard-ui-slint/src/adapter/refresh.rs` | `#813`, `#1314` | Push capture target & habit create board picker models via shared `target_board_options`; reconcile vanished boards; clear `capture_target` outside `Flow::Capture` |
| `crates/taskboard-ui-slint/src/adapter/sync.rs` | `#813`, `#1314`, `#1448` | Reset `habit_create_board` + close `HabitCreateBoard` dropdown in `disarm_habit_create`; add `TaskStartToday` multi-select dispatch in `route_inner` + `route_selection_verb` |
| `crates/taskboard-ui-slint/src/adapter/effects.rs` | `#813` | Close `DropdownFacts` in `UiEffect::OpenMenu` |
| `crates/taskboard-ui-slint/src/adapter/seams/context.rs` | `#813` | Close `DropdownFacts` in `open_context_menu` / `open_context_menu_with` |
| `crates/taskboard-ui-slint/src/adapter/seams/board.rs` | `#813` | Install `on_capture_target_picked`; route `on_capture_accepted` via re-validating `Adapter::commit_capture` |
| `crates/taskboard-ui-slint/src/adapter/interpret.rs` | `#813`, `#1314` | Route `(Flow::Capture, UiEffect::Activate)` via `self.commit_capture()`; reset `habit_create_board` + close dropdown on `HabitCreateToggle` off-arm |
| `crates/taskboard-ui-slint/src/adapter/seams/habit.rs` | `#1314` | Install `on_habits_create_board_picked`; re-validate `habit_create_board` against fresh `live_boards` in `on_habits_create_confirmed` |
| `crates/taskboard-ui-slint/src/adapter/settings.rs` | `#820` | Change `settings_create_item` to arm strip; add `ItemAddr::Remote { bound: None }` arm to `settings_remove_confirmed` calling `settings_send_create` |
| `crates/taskboard-ui-slint/src/actions.rs` | `#1448` | Add `ActionId::TaskStartToday` (`"task.start-today"`, rank 106), fix stale `#1428` descriptions (`:1865`, `:1875`), update `ALL` test |
| `crates/taskboard-ui-slint/src/router.rs` | `#1448` | Add `ActionId::TaskStartToday` dispatch arm + unit tests |
| `crates/taskboard-ui-slint/src/menu.rs` | `#1448` | Add `TaskStartToday` to `TASK_CURATED_CORE`, `TASK_CONTEXT`, `TASK_CONTEXT_MULTI` (before `TaskDelete`); keep quick bars unchanged; update/add unit tests |
| `crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs` | `#813`, `#1314` | Add `"capture_target_picked"` and `"habits_create_board_picked"` |
| `crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__registry.snap` | `#1448` | Regenerated registry snapshot (reviewed by hand) |
| `crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs` + `tests/journey_suites.rs` | All 4 | New per-plan journey test module implementing all 13 `us51_s1`..`us54_s3` journeys |
| `crates/taskboard-ui-slint/tests/journeys/files_roster_and_sync_journeys.rs` | `#820` | Update `create_local_board_routes_and_the_row_renders_bound` for 1-step arm → confirm |
| `crates/taskboard-ui-slint/tests/journeys/focus_restore_and_board_interaction_journeys.rs` | `#1448` | Update `us4_s3_multi_menu_withholds_single_target_rows` for `task.start-today` in `TASK_CONTEXT_MULTI` |
| `crates/taskboard-ui-slint/tests/goldens/` (`capture-overlay-*`, `settings-*`, `action-menu-*`) | `#813`, `#820`, `#1448` | Regenerate affected goldens via `TASKBOARD_REGEN_GOLDENS=1` and verify visually |
| `docs/ux-surface-census.org` | All 4 | Record the 4 landed capabilities + ruling R-3 (distinct board-create grammars) + ruling R-5 (menu-only `TaskStartToday`) |

---

## 4. Recommended Commit Breakdown (Stage 2)

Every commit stands alone (clean build + tests, rebase-merge hygiene):

1. **`feat(ui): add target-board picker to quick-capture overlay and lift dropdown-host z-order (#813)`**
   - Shared `target_board_options` helper in `presentation.rs` (below line 8890), `commit_capture_to` in `view_state.rs` (below line 1908), `DropdownConsumer::capture-target`, `dropdown-host` + `TooltipPanel` z-order lift in `app-window.slint`, `CaptureOverlay` inline picker + multi-control focus-loss fix + `walk-stops: 2`, adapter seams & menu-open dropdown dismissal, `seam_inventory.rs`, `US-51` journeys.
2. **`feat(ui): add target-board picker to Today habit create form (#1314)`**
   - `DropdownConsumer::habit-create-board`, conditional Row 2 in `habits.slint`, dual-arm `HabitsBlock` forwarding in `today-view.slint`, `app-window.slint` wiring, `adapter/seams/habit.rs` re-validation + `refresh.rs`/`sync.rs`/`interpret.rs`, `seam_inventory.rs`, `US-52` journeys.
3. **`feat(ui): add 1-step confirm strip and clear label for Settings remote board create (#820)`**
   - `settings-view.slint` `"Create & bind local copy"` + armed confirm strip, `adapter/settings.rs` arm/confirm/cancel wiring, updated `files_roster_and_sync_journeys.rs`, `US-53` journeys.
4. **`feat(ui): add menu-only TaskStartToday quick verb and fix schedule descriptions (#1448)`**
   - `actions.rs` (`TaskStartToday` + stale `#1428` description fixes), `router.rs`, `menu.rs`, `adapter/sync.rs` multi-select dispatch, regenerated `registry.snap` (verifying `resolved_preset_keymaps.snap` untouched), updated `focus_restore_and_board_interaction_journeys.rs`, `US-54` journeys.
5. **`chore(ui): refresh affected goldens and update UX surface census for Batch 3a-1`**
   - Regenerate only the actually-changed goldens (`capture-overlay-*`, `settings-*`, `action-menu-*`) via `TASKBOARD_REGEN_GOLDENS=1`, update `docs/ux-surface-census.org`, confirm `scripts/ux-coverage.sh ... --gate` exits 0.

---

## 5. Inventory, Snapshot & Golden Verification Checklist

| Gate / Artefact | Expected Stage-2 Status |
|---|---|
| `tests/inventory/seam_inventory.rs` | +2 entries (`capture_target_picked`, `habits_create_board_picked`); total matches `window.on_` count |
| `tests/inventory/view_mount_inventory.rs` | Green: `CaptureOverlay::capture-target-picked` forwarded in `app-window.slint`; `HabitsSection::create-board-picked` forwarded in BOTH `HabitsBlock` sites of `today-view.slint` and `app-window.slint` |
| `tests/inventory/repeater_refresh_guard.rs` | Green: both new seams installed via `install_seam!`, zero allowlist additions, `turn_derive_passes <= 1` holds |
| `tests/inventory/widget_policy_inventory.rs` | Green: zero new `key-pressed`, `TouchArea {`, `FocusScope {`, or `visible:` (all new sections use `if (...)` mount gating) |
| `tests/inventory/modal_dismiss_reachability.rs` | Green: `FlowTag` set unchanged; raw-stroke Escape still dismisses `CaptureOverlay` with zero commands across Standard/Emacs/Vi |
| `tests/inventory/severing_census.rs` | Green: no new view files; `TodayView` and `SettingsView` sever lines unchanged |
| `tests/inventory/ui_purity_inventory.rs` | Green: zero new IO/async/clock patterns |
| `tests/inventory/keymap_snapshots.rs` (`registry.snap`) | Updated via `INSTA_UPDATE=always` — ONLY `task.start-today` added + `task.schedule-today`/`task.schedule-tomorrow` descriptions fixed |
| `tests/inventory/keymap_snapshots.rs` (`resolved_preset_keymaps.snap`) | **Unchanged** (0 diff — `TaskStartToday` is menu-only) |
| `src/keymap/` chain oracle & saturation gates | Green unchanged (0 new preset rows) |
| `tests/journeys/focus_coverage.rs` (`capture_has_no_pointer_only_controls`) | Green (`Dropdown` exposes `field-scope` tab stop + `AccessibleRole.button`) |
| `tests/journeys/golden_visuals.rs` | Regenerate `capture-overlay-*`, `settings-*`, `action-menu-*` (and `settings-light-*` if affected); Today/Board/Task/Review goldens stay byte-identical |
| `scripts/mutation-accepted.txt` | **Unchanged** (0 line shifts — `presentation.rs` edits strictly after line 8890, `view_state.rs` edits strictly after line 1908) |
| `scripts/ux-coverage.sh .artifacts/plans/2026-12-02-batch3a1-pickers-create-schedule-ux-plan.md --gate` | Exits `0` (42/42 `FOUND`, 0 `MISSING`, 0 `AMBIGUOUS`, 0 `INVENTORY-MISS`, 0 `UNNOMINATED`) |

---

## 6. Stage-2 Verification Commands

Every cargo invocation routes through `scripts/memory-gate.sh` or `scripts/run-quality-gates.sh` (never bare `cargo`; never `cargo llvm-cov` inside a subagent; never `--no-verify`; never push/PR from Stage 2):

```sh
# 1. Targeted snapshot regen (only after actions.rs edit, inspect git diff immediately):
scripts/memory-gate.sh env INSTA_UPDATE=always cargo nextest run -p taskboard-ui-slint --test structural keymap_snapshots

# 2. Targeted golden regen (only for affected golden families, inspect git status/diff):
scripts/memory-gate.sh env TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(/capture_overlay|the_settings|action_menu/)'

# 3. Full UI crate lint + tests (flock-wrapped):
scripts/memory-gate.sh cargo fmt --all -- --check
scripts/memory-gate.sh cargo clippy -p taskboard-ui-slint --all-targets -- -D warnings
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint

# 4. UX completeness gate (must exit 0):
scripts/ux-coverage.sh .artifacts/plans/2026-12-02-batch3a1-pickers-create-schedule-ux-plan.md --gate

# 5. Confirm zero unintended drift in mutation-accepted anchors:
git diff --stat scripts/mutation-accepted.txt crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap
```

Stage 3 executes the review-stage cognitive walkthrough + six-heuristic rubric over `US-51`–`US-54`, re-runs `scripts/ux-coverage.sh ... --gate`, and opens the PR referencing `Closes #813`, `Closes #1314`, `Closes #820`, `Closes #1448`.
