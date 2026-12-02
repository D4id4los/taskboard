# Repeater double-refresh audit & single-pass guard plan (2026-12-02, issue #1751)

Branch `fix/ui-repeater-double-refresh-guard`, one PR (`Closes #1751`).
Follow-up to #1694 (fixed in PR #1752 for the immediate `select_column` half of
`on_board_add_task_activated`).

**Independence from PR #1752:** This plan has **zero file overlap** with PR #1752
(which modifies `seams/board.rs`, `adapter/tests.rs`, `keymap/mod.rs`,
`models.rs`, `inventory/source_scan.rs`, `tests/journeys.rs`,
`journeys/habit_tracking_journeys.rs`, probe files, and `ui/*.slint`).
This PR can land **independently of PR #1752** in either order — and its
`install_seam!` turn-level refresh batching protects every seam in
`seams/board.rs` automatically both before and after PR #1752 merges.
PR #1752's fix in `seams/board.rs` remains valuable and conflict-free (it removes
an unnecessary pre-route `select_column` call).

Out of scope: refactoring top-level Slint model structs to split scalars from
`ModelRc` fields (unnecessary once single-pass coalescing holds, and would not
cover nested row structs such as `TaskCardModel.decorations` /
`TaskCardModel.label_chips` anyway); taking any upstream GitHub action on Slint
(AGENTS §8).

---

## 1. Exact Slint 1.18.1 root-cause mechanics

Verified directly in `i-slint-core-1.18.1/model/repeater.rs`:

1. **`RepeaterTracker::row_changed` (lines 530–545):**
   ```rust
   fn row_changed(self: Pin<&Self>, row: usize) {
       let mut inner = self.inner.borrow_mut();
       let inner = &mut *inner;
       if let Some(c) = inner.instances.get_mut(row.wrapping_sub(inner.layout_state.offset)) {
           if !self.model.is_dirty() {
               if let Some(comp) = c.1.as_ref() {
                   let model = self.project_ref().model.get_untracked();
                   comp.update(row, model.row_data(row).unwrap_or_default());
                   c.0 = RepeatedInstanceState::Clean;
               }
           } else {
               c.0 = RepeatedInstanceState::Dirty;
           }
       }
   }
   ```
   When `self.model.is_dirty()` is `true`, `row_changed` marks `c.0 = Dirty`
   **without** calling `self.is_dirty.set(true)`. By contrast, `row_added`,
   `row_removed`, and `reset` (lines 547–615) all call `self.is_dirty.set(true)`
   unconditionally.

2. **`Repeater::model` & `Repeater::ensure_updated` (lines 663–690):**
   At the next frame, `ensure_updated` evaluates `self.model()`. When
   `model.is_dirty()` is `true`, it compares `old_model != m` (by `ModelRc`
   handle identity). For a persistent `MirroredRows` handle, `old_model == m`,
   so `self.data().is_dirty.set(true)` is **skipped**. `ensure_updated` then
   checks `if self.data().project_ref().is_dirty.get()` — which is `false` —
   and skips `update_all_instances`. The `Dirty` instance slot stays visually
   stranded until a later clean-model `row_changed` or a structural
   insert/remove/reset occurs.

3. **Plain `for` vs `ListView`:**
   - **Plain `for` repeaters (`ensure_updated`)** are **vulnerable**.
   - **`ListView` repeaters (`ensure_updated_listview_callback`, lines 770–785)**
     always invoke `update_visible_instances`, which checks
     `c.0 == RepeatedInstanceState::Dirty` in `RustRepeaterOps::ensure_updated`
     (line 471) regardless of `is_dirty`. They are not dropped by this specific
     bug today, though avoiding double refreshes protects them against any
     future Slint change and eliminates wasted layout/diff work.

4. **Why a single `models::push` pass is 100% immune:**
   Every model hierarchy in `crates/taskboard-ui-slint/src/models.rs` is pushed
   **strictly bottom-up**:
   - Leaves (`card_decorations`, `card_label_chips`, `habit_decorations`) diff
     first;
   - Inner row models (`column_tasks`, `today_sections`, `detail_tasks`,
     `plan_boxes`, `plan_pool`, `task_rules`, `task_rule_presets`, `review`,
     `review_entries`, `bar_segments`, `bar_rows`, `bar_archived_rows`) diff
     second;
   - Outer row models (`columns`, `today`, `habits`) diff third;
   - Top-level structs (`set_board_model`, `set_today_model`, `set_stack_model`,
     `set_task_model`, `set_board_bar_model`, `set_review_model`,
     `set_plan_model`) assign last.

   In a single pass, `set_row_data` fires **before** its enclosing struct
   property is reassigned (`!self.model.is_dirty()`), so `row_changed` updates
   the instance immediately. **Only a second `models::push` pass before the next
   frame's `ensure_updated`** can hit `self.model.is_dirty() == true`.

---

## 2. Complete audit — Part A: Structs holding both scalars and persistent `ModelRc`s

Audited every `MirroredRows` field and every `handle_or_insert_with()` call (16
sites) in `crates/taskboard-ui-slint/src/models.rs` and every `set_*_model` call
in `src/`:

| # | Struct & setter | Persistent `ModelRc` field(s) | Scalar / non-handle field(s) | Slint repeater kind | Vulnerable on double-refresh? |
|---|---|---|---|---|---|
| 1 | `BoardModel` (`set_board_model`, `models.rs:2474`) | `stacks` (`models.columns`) | `stack_create_open`, `delete_armed_stack`, `selected_stack`, `move_target` | **Plain `for`** (`board-layout.slint:370, 903`) | **YES (high)** — #1694's exact surface; row updates flip `create_open`, `rename_open`, `delete_armed`, `aim_gap`, `move_aim`, `title`, `width_px` |
| 2 | `BoardBarModel` (`set_board_bar_model`, `models.rs:1330`) | `segments` (`bar_segments`), `rows` (`bar_rows`), `archived_rows` (`bar_archived_rows`) | `selected`, `archived_enabled`, `archived_cue` | **Plain `for`** (`board-bar.slint:271`, `dropdown-flyout.slint:54`) | **YES** — if pass 1 changes `selected`/`archived_cue` and pass 2 edits a board title/color in place |
| 3 | `TaskDetailModel` (`set_task_model`, `models.rs:2893`) | `rules` (`task_rules`), `rule_presets` (`task_rule_presets`) | `due_open`, `scheduled_open`, `edit_open`, `description_edit_open`, `importance_open`, `urgency_open`, `labels_open`, `recur_pause_open`, `recur_confirm_open`, `is_habit`, `rules_muted`, etc. | **Plain `for`** (`rule-list.slint:125`, preset row) | **YES (medium)** — if pass 1 changes any detail scalar (e.g. closing `due_open`/`edit_open`/`priority_open`) and pass 2 changes `RuleRowModel.selected` (rule cursor) or `armed` |
| 4 | `PlanModel` (`set_plan_model`, `models.rs:4546`) | `boxes` (`plan_boxes`), `pool` (`plan_pool`) | `placing`, `focus_pane` | **Plain `for`** (`plan-next-day-view.slint:135, 239`) | **YES (medium)** — if pass 1 flips `placing` or `focus_pane` and pass 2 updates `PlanRowModel.cursor` |
| 5 | `TodayModel` (`set_today_model`, `models.rs:4026`) | `sections` (`models.today`) | `empty`, `tracked_day_total` (+ fresh `tracked_today` `ModelRc`) | **Plain `for`** (`today-view.slint:723, 904`) | **YES (low)** — `tracked_today` is a fresh `ModelRc` on every pass, so `TodayModel` compares unequal on EVERY pass! Pass 1 always dirties `today.sections`; a pass-2 `TodaySectionModel.count` change would drop |
| 6 | `StackDetailModel` (`set_stack_model`, `models.rs:2642`) | `tasks` (`detail_tasks`) | `title`, `create_open` | `ListView` (`stack-view.slint:100`) | Low (mitigated by `ListView` flushing `Dirty` rows) |
| 7 | `ReviewModel` (`set_review_model`, `models.rs:1827`) | `rows` (`review`), `reflection_rows` (`review_entries`) | `week`, `month`, `tracking_*`, `reflection_*`, `empty` (note `tracking_*.bars` / `reflection_*.bars` are fresh `ModelRc`s every pass) | `ListView` (`review-view.slint:434, 639`) | Low (mitigated by `ListView` flushing `Dirty` rows) |
| 8 | `StackColumnModel` (nested row in `models.columns`) | `tasks` (`column_tasks[stack]`) | `delete_armed`, `aim_gap`, `move_aim`, `title`, `create_open`, `rename_open`, `width_px` | `ListView` (`board-layout.slint:663, 1049`) | Low (mitigated by `ListView` flushing `Dirty` rows) |
| 9 | `TodaySectionModel` (nested row in `models.today`) | `rows` (`today_sections[i]`) | `label`, `count` | `ListView` (`today-view.slint:308`) | Low (mitigated by `ListView` flushing `Dirty` rows) |
| 10 | `TaskCardModel` (nested row in `column_tasks`, `detail_tasks`, `today_sections`, `habits`, `plan_boxes`, `plan_pool`, `DragState.ghost_model`) | `decorations` (`card_decorations[t]` / `habit_decorations[h]`), `label_chips` (`card_label_chips[t]`) | `title`, `emphasis`, `done`, `selected`, `anchor`, `track_state`, `dragging_source`, `label_chips_overflow`, etc. | **Plain `for`** (`task-card.slint:419, 474`) | **YES (low)** — if pass 1 changes `emphasis`/`selected` and pass 2 changes a decoration/chip row in place |

Standalone `push_rows` slots (`banner`, `notifications`, `timers`, `break_rules`,
`habits`, `palette`, `settings_rows`, `board_options`, `connection_items`,
`settings_facts`, and all 12 `HintModels` slots) install their `ModelRc` into
the window/global property **once** on first touch (`MirroredRows::push`), so
their outer `Repeater.model` property is never re-dirtied on subsequent
refreshes. Note that `HabitCardModel` (inside `habits`) still embeds
`TaskCardModel` (row #10 above).

---

## 3. Complete audit — Part B: Multi-refresh callback turns across `src/adapter/`

Audited every file under `crates/taskboard-ui-slint/src/adapter/` (all 23 files
in `seams/`, plus `mod.rs`, `refresh.rs`, `effects.rs`, `interpret.rs`,
`sync.rs`, `walk.rs`, `replies.rs`, `notices.rs`, `settings.rs`,
`settings_vm.rs`) and `src/lib.rs`.

### 3.1 Classification (a): Live bugs (can drop plain-`for` repeater updates on Slint 1.18.1)

| # | Site | Double-refresh chain in one callback turn | Concrete live failure scenario |
|---|---|---|---|
| **L1** | `interpret.rs:2294–2326` (`Resolve::SettleThenRun`) | Pass 1: `self.settle_flow(window, state)` -> `apply_outcomes` -> `refresh_forced`. Pass 2: `self.interpret(window, effect)` -> `apply_outcomes` -> `refresh_forced`. | **Board:** With `Flow::CreateStack` (`stack_create_open: true`), `Flow::Move` (`move_target >= 0`), or `Flow::ConfirmDelete(Stack)` (`delete_armed_stack >= 0`) open, pressing `n` (`TaskCreate`), `StackRename`, or `StackDelete` runs Pass 1 (clearing the `BoardModel` scalar, dirtying `board-model.stacks`) and Pass 2 (`models.columns.diff` setting `create_open` / `rename_open` / `delete_armed = true`). **The field/strip never mounts on the first keypress.** Also affects **TaskDetail** (`SettleThenRun` closing `EditDate`/`EditTitle` then arming `rule_cursor` via directional key -> drops `RuleRowModel.selected` highlight). |
| **L2** | `interpret.rs:58–64` + `walk.rs:580–592` (`settle_flows_on_leaving` + leaving effect) | Pass 1: `settle_flow` -> `refresh_forced`. Pass 2 (optional): `priority_open.take()` -> `refresh_forced`. Pass 3: leaving effect (`BoardNext`, `BoardPrevious`, `BoardSelect`, `NextView`, `PrevView`, `FocusBoard`, `FocusToday`) -> `apply_outcomes` -> `refresh_forced`. | **Board:** Board 1 and Board 2 both have `N` stacks (e.g., 2 stacks each). With `Flow::CreateStack` (or `Move` / `ConfirmDelete(Stack)`) open on Board 1, pressing `BoardNext`/`BoardPrevious` runs Pass 1 (`set_board_model` clearing `stack_create_open`, dirtying `board-model.stacks`) then Pass 2 (`models.columns.diff` calling `set_row_data(0..N)` with no insert/remove because both boards have `N` stacks). **Board 2's column titles & cards are dropped — Board 1's columns remain visually stranded!** |
| **L3** | `seams/board.rs:29–41` (`on_board_bar_segment_activated`) & `seams/context.rs:327–352` (`on_board_segment_context_requested`) | Pass 1: `settle_pointer_conflict` -> `settle_flow` -> `refresh_forced`. Pass 2: `route(ActionId::BoardSelect)` / `apply_outcomes(select_board)` -> `refresh_forced`. | **Exact same live failure as L2 via mouse:** Clicking (or right-clicking) Board 2 in the board bar while `Flow::CreateStack` / `Move` / `ConfirmDelete(Stack)` is open on a same-stack-count Board 1 strands Board 1's columns visually. |
| **L4** | `seams/board.rs:318–330` (`on_board_add_task_activated`, **still live even on PR #1752!**) | Pass 1: `settle_pointer_conflict` -> `settle_flow` -> `refresh_forced`. Pass 2: `route(ActionId::TaskCreate)` -> `refresh_forced`. | PR #1752 removed the pre-route `select_column` refresh, fixing the flowless inactive-stack case. However, if `Flow::CreateStack` / `Move` / `ConfirmDelete(Stack)` is open when the user clicks "Add task" on a stack, `settle_pointer_conflict` STILL runs Pass 1 (dirtying `board-model.stacks`) before `route(TaskCreate)` runs Pass 2 (`create_open = true`), **still dropping the create field on the first click!** |
| **L5** | `walk.rs:40–70` (`Adapter::settle_flow`) + `seams/board.rs:393–417` (`settle_pointer_conflict_keeping_selection`) | Inside `settle_flow`: Pass 1 (`clear_selection` -> `apply_outcomes`) + Pass 2 (`settle_foreign` -> `apply_outcomes`). Inside `settle_pointer_conflict`: Pass 1 (`settle_date_editor`) + Pass 2 (`commit_effort_editor`) + Pass 3/4 (`settle_flow`) — BEFORE the caller's own Pass 5! | When a board multi-selection is active alongside a flow that changes a `BoardModel` scalar, or on TaskDetail when `EditDate` + dirty `effort_editor` settle before another action, multiple `refresh_forced` passes run sequentially; if Pass 1 dirties `TaskDetailModel` / `BoardModel` and Pass 2 mutates `rules` / `columns`, updates drop. |

### 3.2 Classification (b): Benign / wasteful multi-pass seams (no plain-`for` row drop today, but redundant 2–3× derive work and fragile under future model changes)

| # | Site | Multi-pass sequence | Why benign today | Action in this PR |
|---|---|---|---|---|
| **B1** | `refresh.rs:51–109` (`apply_outcomes` loop) + `seams/drag.rs:82–84, 135–137, 178–180` (`on_board_card_dropped`, `on_board_gap_dropped`, `on_board_switcher_card_dropped`) & `view_state::settle_foreign` (depth ≥ 2) | `outcomes` contains ≥2 `FlowOutcome::RefreshNow` entries; `apply_outcomes` calls `refresh_forced` for each one. | All `view_state` mutations already completed before `apply_outcomes`, so Pass 2 derives identical rows (0 mutations). Wasteful 2× derive on every card drop. | Coalesce `RefreshNow` inside `apply_outcomes` (single `refresh_forced` per call) + turn-level batching. |
| **B2** | `refresh.rs:464–469` (`kiosk_habit_belt` inside `refresh_forced`) | Calls `self.apply_outcomes(window, &outcomes)` where `kiosk_habit_belt` returns `[RefreshNow]`, recursing into `refresh_forced` before the outer `refresh_forced` runs `models::push`. | Outer pass derives the exact same post-belt state (0 mutations in Pass 2). | Replace recursive `apply_outcomes` with `let _ = self.view_state.kiosk_habit_belt(self.kiosk);` + `sync_view_context(window)`. |
| **B3** | `seams/due.rs:124–126` (`on_task_date_picker_toggled`) & `seams/due.rs:332–361` (`begin_date_edit`) | `begin_date_edit`: `settle_pointer_conflict` + `apply_outcomes(begin_edit_date)` + `open_due_picker` (2–3 passes). `on_task_date_picker_toggled`: `open_due_picker` (`refresh_forced`) + `focus_handover = Field` + `refresh_forced` (2 passes). | Pass 2 only changes `TaskDetailModel` scalars / fresh `date_grid` (not persistent `rules`/`rule_presets`). | Clean both helpers to issue 1 pass + turn-level batching. |
| **B4** | `seams/tracking.rs:123–133, 146–183, 189–201, 426–444` (`on_track_form_add_requested`, `on_track_form_grid_toggled`, `on_track_form_grid_dismiss_requested`, `on_track_entry_row_activated`) | Each calls `apply_outcomes` (Pass 1) then seeds form/picker and calls `refresh_forced` (Pass 2). | Pass 2 only changes standalone window properties (`track_form_*`), never a persistent `MirroredRows` inside a dirtied struct. | Seed before `apply_outcomes` / drop redundant trailing `refresh_forced` + turn-level batching. |
| **B5** | `seams/habit.rs:645–661` (`on_habit_save_clicked`) | Loops `for outcome in settle_flow { apply_outcomes(&[outcome]) }` (Pass 1) then `close_habit_editor` -> `apply_outcomes` (Pass 2). | Pass 2 swaps `current_view` away from `TaskDetail`; `habits` uses standalone `push_rows` (not struct-embedded). | Combine outcomes into one `apply_outcomes` + turn-level batching. |
| **B6** | `seams/board.rs:193–197, 274–302, 423–458, 481–485`, `seams/context.rs:235–278`, `seams/today.rs:26–30, 225–231, 265–272`, `seams/recur.rs:69–105`, `effects.rs:1063–1111`, `seams/due.rs:368–376` | `settle_pointer_conflict` + follow-up `apply_outcomes`/`route`, or `focus_*` + `route(TaskEdit)`/`route(HabitEdit)`. | For card-focus/activate paths, Pass 2 either changes view (`TaskDetail`) or mutates `ListView`-backed card models (`column_tasks`, `today_sections`, `detail_tasks`) or standalone `habits`. Still fragile if Pass 1 dirtied `BoardModel` / `TodayModel` and Pass 2 ever mutates a column/section scalar. | Eliminated automatically by turn-level refresh batching in `install_seam!` (zero overlap with `seams/board.rs`). |
| **B7** | `walk.rs:538–570` (`step_walk_row`, `finish_walk_row`) | `end_armed_walk_child` calls `refresh_forced` (Pass 1), then caller applies returned `RefreshNow` (Pass 2). | `ReviewWalkModel` uses fresh `VecModel`s (no persistent `MirroredRows`). | Remove redundant `refresh_forced` in `end_armed_walk_child` (return `bool` / `RefreshNow` into the caller's outcomes) + turn-level batching. |
| **B8** | `seams/due.rs:143–160` (`on_date_picker_dismiss_requested`) & `seams/board.rs:463–472` (`commit_text`) & `seams/tracking.rs` / `refresh.rs:1397–1439` (`commit_track_form`) & `seams/recur.rs:400–404, 438–441` | Mutually exclusive branches or pure `DispatchOutcome::Command` routes (no `RefreshNow` in Pass 1). | At most 1 `refresh_forced` executes on every reachable path (`on_date_picker_dismiss_requested`: if `focus_steal` absorbed `settle_date_editor`, Pass 1 didn't run; if `settle_date_editor` ended the flow, `date_editor_mut()` is `None` so `picker_dropped` is `false`). | Protected by turn-level batching + runtime guard. |
| **B9** | `src/timers.rs:260–325` (`start_repaint_driver` 100 ms cadence tick) | `drain_auto_listings`, `drain_setting_replies`, `drain_reconcile_preview` each call `refresh_forced` / `apply_outcomes`, followed in the same tick by `if signal_dirty || time_boundary { refresh_forced / refresh }`. | Usually only one drain settles per tick, and `drain_auto_listings` / `drain_setting_replies` touch Settings rows (`push_rows`), while `drain_reconcile_preview` only flips `ceremony_letter` (standalone window property). Coinciding with a wall-minute/second boundary or `EngineSignal` still runs 2 `models::push` passes in one tick. | Batch the tick's adapter drains + trailing refresh under `begin_refresh_batch` / `end_refresh_batch` (outside the non-borrowed `invoke_export_*` / `invoke_status_*` callbacks, or batch lines 260–270 and 316–325 with a single flush at tick end). Zero overlap with PR #1752. |

### 3.3 Classification (c): Already fixed in PR #1752

- `seams/board.rs:318–330` (`on_board_add_task_activated`, `select_column` half):
  PR #1752 replaced `select_column(&mut a, &window, column)` with an in-place
  `a.view_state.select_stack(&state, stack)` before `a.route(&window, ActionId::TaskCreate)`.
  We **do not modify `seams/board.rs`**; the remaining `settle_pointer_conflict`
  half (L4 above) is resolved structurally via `install_seam!` refresh batching.

---

## 4. Design: Single-pass refresh coalescing + multi-layer guard

### 4.1 Layer 1 — Scoped single-pass refresh batching on `Adapter`

Add minimal turn-batching fields to `Adapter` (`src/adapter/mod.rs`):

```rust
/// Nesting depth of active refresh-coalescing turns (callbacks,
/// `intercept`, `route`, `interpret`). While `> 0`, `refresh_forced`
/// records `refresh_deferred = true` and syncs the shell's view
/// context without running `models::push` (#1751).
refresh_batch_depth: usize,
refresh_deferred: bool,
/// Set when `apply_outcomes` observes a flow end while batched;
/// flushed after the single `refresh_forced` at turn exit so
/// `FocusFacts` / `invoke_refocus_view` land on freshly pushed models.
pending_flow_ended: bool,
/// Set when `apply_effect` observes a `view_identity` swap while
/// batched; stores `walk_carried` so the exit handoff runs after the
/// single `refresh_forced` rebuilds `self.tables`.
pending_identity_handoff: Option<bool>,
/// First pre-turn `WalkFocus` captured by `push_focus_scroll_hint`
/// while batched; flushed after `refresh_forced` rebuilds `self.tables`.
pending_focus_scroll_hint: Option<crate::view_state::WalkFocus>,
/// Pending `ScrollUp`/`ScrollDown` direction captured while batched;
/// flushed after `refresh_forced` rebuilds `self.tables`.
pending_scroll_page_hint: Option<bool>,
/// True if `sync_view_context` ran while batched and deferred
/// `sync_focus_origin` to turn exit.
pending_focus_origin_sync: bool,
/// Runtime single-pass witness (#1751): counts `models::push` passes
/// executed during the outermost batch turn; asserted `<= 1` at exit.
#[cfg(any(debug_assertions, test))]
turn_derive_passes: usize,
```

#### Exact execution semantics (`src/adapter/refresh.rs`)

1. **`begin_refresh_batch(&mut self)`:**
   - If `self.refresh_batch_depth == 0`:
     `#[cfg(any(debug_assertions, test))] { self.turn_derive_passes = 0; }`
   - `self.refresh_batch_depth += 1;`

2. **`refresh_forced(&mut self, window: &AppWindow)`:**
   - At entry:
     ```rust
     if self.refresh_batch_depth > 0 {
         self.refresh_deferred = true;
         self.refresh_push_in_progress.set(true);
         // Keep `shell.view`/`focused_task`/`focused_stack`/modal flags
         // live for any subsequent `route()` / `dispatch_ctx()` in the
         // same turn without running `models::push`.
         self.sync_view_context(window);
         return;
     }
     ```
   - Where `self.derive_passes += 1` runs (right before `models::push`):
     ```rust
     #[cfg(any(debug_assertions, test))]
     {
         self.turn_derive_passes += 1;
     }
     ```
   - Direct callers with `refresh_batch_depth == 0` (such as `UiHandle::refresh`,
     `UiHandle::force_derive`, and unit test `a_forced_refresh_derives_on_an_unchanged_snapshot`)
     execute immediately — **zero behavioral change** for existing single-pass
     tests.

3. **`sync_focus_origin(&mut self, window: &AppWindow)` (`src/adapter/sync.rs`):**
   - Guard at top:
     ```rust
     if self.applying_outcomes || self.refresh_batch_depth > 0 {
         if self.refresh_batch_depth > 0 {
             self.pending_focus_origin_sync = true;
         }
         return;
     }
     ```
   - Prevents mid-turn `sync_view_context` / `finish_mutation` calls from
     prematurely consuming or overwriting `focus_origin` before the turn's
     final `models::push` lands.

4. **`apply_outcomes` (`src/adapter/refresh.rs`):**
   - Coalesce `FlowOutcome::RefreshNow` across the loop: set `needs_refresh = true`
     instead of calling `self.refresh_forced(window)` per element; invoke
     `if needs_refresh { self.refresh_forced(window); }` once after the loop.
   - For `if flow_ended`:
     - If `self.refresh_batch_depth > 0`:
       `self.pending_flow_ended = true;` (do NOT run `exit_focus_handoff` /
       `invoke_refocus_view` before the batched `models::push`!).
     - Else (unbatched direct call such as `apply_outcomes_for_test`): keep the
       exact existing inline `reset_editing_facts` + `exit_focus_handoff` /
       `invoke_refocus_view`.

5. **`apply_effect` (`src/adapter/effects.rs:422–451`) & `push_focus_scroll_hint` / `push_scroll_page_hint` (`src/adapter/interpret.rs`):**
   - In `apply_effect`'s `if self.view_state.view_identity() != before`:
     keep `dismiss_tooltip`, `self.focused_habit = None`, and
     `reset_editing_facts` immediate; if `self.refresh_batch_depth > 0`, store
     `self.pending_identity_handoff = Some(walk_carried)` instead of calling
     `exit_focus_handoff` / `invoke_refocus_view` before `models::push`.
   - In `push_focus_scroll_hint(window, before)`: if `self.refresh_batch_depth > 0`,
     record `self.pending_focus_scroll_hint.get_or_insert(before); return;` so
     the hint resolves against the freshly built `self.tables` right after the
     single `models::push`. (First `before` wins, preserving the true pre-turn
     focus across `SettleThenRun`.)
   - In `push_scroll_page_hint(window, down)`: if `self.refresh_batch_depth > 0`,
     record `self.pending_scroll_page_hint = Some(down); return;`.

6. **`end_refresh_batch(&mut self, window: &AppWindow)`:**
   - `self.refresh_batch_depth -= 1;`
   - If `self.refresh_batch_depth > 0`: return.
   - Now at `depth == 0` (outermost turn exit):
     1. Take `let deferred = std::mem::take(&mut self.refresh_deferred);`
        `let flow_ended = std::mem::take(&mut self.pending_flow_ended);`
        `let identity_handoff = self.pending_identity_handoff.take();`
        `let focus_origin_sync = std::mem::take(&mut self.pending_focus_origin_sync);`
        `let scroll_hint = self.pending_focus_scroll_hint.take();`
        `let page_hint = self.pending_scroll_page_hint.take();`
     2. If `deferred`:
        - If `flow_ended || identity_handoff.is_some()`:
          hold `self.applying_outcomes = true` across `self.refresh_forced(window)`
          so `refresh_forced`'s internal `sync_focus_origin` does not consume
          `focus_origin` ahead of `exit_focus_handoff` (preserving `apply_outcomes`'s
          exact D-F1 ordering law!).
        - Else: call `self.refresh_forced(window)` directly.
     3. Run deferred exit handoffs (now that `models::push` and `self.tables`
        are fresh!):
        - If `flow_ended`:
          `Self::reset_editing_facts(window);`
          If `matches!(self.view_state.flow(), Flow::None)`:
            `if !self.exit_focus_handoff(window) { window.invoke_refocus_view(); }`
        - If `let Some(walk_carried) = identity_handoff`:
          `if !self.exit_focus_handoff(window) && !walk_carried { window.invoke_refocus_view(); }`
        - Clear `self.applying_outcomes = false;`
     4. If `flow_ended || identity_handoff.is_some() || (focus_origin_sync && !deferred)`:
        call `self.sync_focus_origin(window);` so any newly opened focus site
        is recorded (or any flag-only closed focus site restores).
     5. If `let Some(before) = scroll_hint`:
        `self.push_focus_scroll_hint(window, before);`
     6. If `let Some(down) = page_hint`:
        `self.push_scroll_page_hint(window, down);`
     7. Assert the runtime invariant:
        ```rust
        #[cfg(any(debug_assertions, test))]
        debug_assert!(
            self.turn_derive_passes <= 1,
            "single callback turn executed {} refresh_forced passes (Slint 1.18.1 RepeaterTracker::row_changed hazard, #1751)",
            self.turn_derive_passes,
        );
        ```

   *Note on `quick-nonce` seams (`due.rs:212–214`, `tracking.rs:330–341`,
   `timer.rs:211–215, 267–268`):* Slint delivers `changed *-nonce` handlers
   asynchronously after the Rust callback closure returns. Because
   `end_refresh_batch` runs before the callback returns, both `models::push`
   (pushing unfiltered quick-list slots) and `set_*_nonce(nonce + 1)` have
   landed before Slint evaluates the `changed` handler. Stage 2 will verify all
   existing quick-list/timer-setter journeys pass untouched.

   *Note on `SettleThenRun` `focus_origin` drop (`interpret.rs:2301–2325`):*
   Because `sync_focus_origin` and `flow_ended` are deferred during `settle_flow`,
   `self.focus_origin` is still intact at line 2318 (`if self.focus_origin.as_ref().is_some_and(|origin| Some(origin.seam) == settled_site)`),
   so line 2323 cleanly drops the settled site's origin before `self.interpret(window, effect)`
   runs — matching the intended D-F1 comment verbatim!

7. **Batching entry points:**
   - `install_seam!` (`src/adapter/mod.rs`): in the three mutable window-bearing
     arms (`default`, `[else ($guard_return:expr)]`, `[try]`):
     ```rust
     $a.begin_refresh_batch();
     let seam_result = (|| $body)();
     $a.end_refresh_batch(&$w);
     seam_result
     ```
     Using an immediately-invoked closure `(|| $body)()` guarantees early
     `return;` / `return false;` statements inside seam bodies still run
     `end_refresh_batch(&$w)` on every exit path!
   - `Adapter::intercept` (`src/adapter/sync.rs`): wrap body in
     `begin_refresh_batch` / `end_refresh_batch` (covers `on_intercept_key`).
   - `Adapter::route` (`src/adapter/sync.rs`) and `Adapter::interpret`
     (`src/adapter/interpret.rs`): wrap in `begin_refresh_batch` /
     `end_refresh_batch` (re-entrant via `refresh_batch_depth`) so direct calls
     from unit tests (`interpret_for_test`, `route`, `apply_effect_for_test`)
     also get single-pass coalescing and the `turn_derive_passes <= 1` check.

8. **Direct cleanup of redundant multi-pass helpers (belt-and-braces, zero overlap with PR #1752):**
   - `src/adapter/refresh.rs`: remove recursive `self.apply_outcomes` on
     `kiosk_habit_belt` inside `refresh_forced`.
   - `src/adapter/walk.rs`: combine `clear_selection` + `settle_foreign` into
     one `apply_outcomes` in `settle_flow`; make `end_armed_walk_child` return
     `bool` instead of calling `refresh_forced` directly so `step_walk_row` and
     `finish_walk_row` emit one `RefreshNow`.
   - `src/adapter/seams/due.rs`: in `begin_date_edit`, seed the picker before
     the single refresh (or factor `seed_due_picker` without calling
     `refresh_forced`); in `on_task_date_picker_toggled`, set `focus_handover`
     before `open_due_picker` and remove the duplicate `refresh_forced`.
   - `src/adapter/seams/tracking.rs`: seed form/picker before `apply_outcomes`
     in `on_track_form_add_requested`, `on_track_entry_row_activated`, and
     `on_track_form_grid_toggled`; drop the duplicate trailing `refresh_forced`
     in `on_track_form_grid_dismiss_requested`.
   - `src/adapter/seams/habit.rs`: combine `settle_flow` + `close_habit_editor`
     outcomes into one `apply_outcomes` in `on_habit_save_clicked`.
   - `src/lib.rs`: keep `UiHandle::refresh` / `force_derive` /
     `dispatch_action` / `observe_system_event` unbatched (or wrap
     `dispatch_action` in `begin_refresh_batch` — it is a whole-turn entry
     point used by tests); `observe_system_event`'s internal
     `refresh(&window)` stays a plain single call at turn end, so no wrap is
     needed there. `src/timers.rs::start_repaint_driver`: batch the drain
     chain + trailing refresh into one `begin_refresh_batch` /
     `end_refresh_batch(&window)` pair, with the flush keeping
     `drain_delivery_health` / `drain_files_sync` / `drain_auto_listings`
     `dirty` booleans as the input to the single trailing refresh.

---

### 4.2 Layer 2 — Guards (Runtime + Structural + Upstream Canary + Red→Green Journeys)

1. **Runtime guard (`turn_derive_passes <= 1` `debug_assert!` in `end_refresh_batch`):**
   - Exercises every single callback turn across all 6,300+ tests and all debug
     builds with zero false positives and zero brittle text matching.

2. **Structural inventory test (`crates/taskboard-ui-slint/tests/inventory/repeater_refresh_guard.rs`, registered in `tests/structural.rs`):**
   - Zero overlap with `tests/inventory/source_scan.rs` (touched by PR #1752).
   - Scans `ADAPTER_MODULES` (matching `seam_inventory.rs`'s two-sided manifest
     style, no brittle regexes):
     - **Check 1 (no unbatched `window.on_*` installs):** Every `window.on_`
       callback in `src/adapter/` must either be wired via `install_seam!`
       (which enforces `begin_refresh_batch` / `end_refresh_batch`) OR appear
       in a tiny, explicitly justified allowlist:
       - `on_intercept_key` (`mod.rs`, delegates directly to batched `Adapter::intercept`),
       - `on_track_form_{start,end}_{stepped,picked}` (`seams/tracking.rs`,
         loop-installed single-refresh handlers),
       - `TodayClipFacts::on_section_height` (`seams/today.rs`, pure witness
         function with no `Adapter` borrow).
       Any new raw `window.on_*` closure that bypasses `install_seam!` fails CI
       immediately.
     - **Check 2 (`install_seam!` macro contract):** Asserts `begin_refresh_batch`
       and `end_refresh_batch` are present in `src/adapter/mod.rs`'s
       `install_seam!` macro and `turn_derive_passes <= 1` is asserted in
       `src/adapter/refresh.rs`.

3. **Slint 1.18.1 upstream canary probe (`crates/taskboard-ui-slint/src/repetition_probe_tests.rs`):**
   - Add `ProbeScalarBoard { selected: int, columns: [ProbeColumn] }` to
     `ProbeWindow` (leaving all existing probe types & tests untouched).
   - Add test `currently_pins_slint_1_18_1_repeater_drops_row_changed_after_dirty_struct_scalar`
     (named `currently_pins_...` per AGENTS §5):
     1. Mount `ProbeScalarBoard { selected: 0, columns }` (`open: false` on both
        rows), `settle`.
     2. Dirty the outer struct scalar ONLY: `window.set_scalar_board(ProbeScalarBoard { selected: 1, columns: same_rc })`.
     3. Mutate row 1 in-place via `columns.set_row_data(1, ProbeColumn { open: true, .. })`.
     4. `settle`: assert the conditional failed to mount (`0`), proving the
        Slint 1.18.1 bug is still active.
     - **Self-firing reminder:** When Slint is next bumped past 1.18.1 to a
       version that fixes `RepeaterTracker::row_changed`, this test will fail
       with `1 != 0`, automatically signaling the maintainer to re-verify #1751
       and update the canary to assert the fixed behavior!

4. **Red → Green regression tests (ZERO overlap with PR #1752):**
   - **Unit-tier batching pins (`crates/taskboard-ui-slint/src/flow_table_tests.rs`):**
     - `settle_then_run_coalesces_to_a_single_derive_pass` (`Flow::CreateStack`
       + `UiEffect::BeginCreate` increments `derive_passes` by exactly 1).
     - `leaving_settle_coalesces_to_a_single_derive_pass` (`Flow::CreateStack`
       + `UiEffect::BoardNext` increments `derive_passes` by exactly 1).
     - `settle_flow_with_selection_and_flow_coalesces_to_one_pass`.
     - `drag_drop_and_date_edit_coalesce_to_one_pass`.
   - **Headless-renderer live-bug journeys (new `crates/taskboard-ui-slint/tests/journeys/repeater_double_refresh_journeys.rs`, registered in `tests/journey_suites.rs`):**
     - **Journey 1 (L1 — `Resolve::SettleThenRun` on Board):** Mount Board with
       2 stacks, open `Flow::CreateStack` (`stack.create`), press `TaskCreate`
       (`n`) once -> render frame -> assert the inline task-create `TextField`
       mounts on the FIRST keypress and typing + Return dispatches `CreateTask`.
       *(Must FAIL pre-fix on Slint 1.18.1, PASS post-fix.)*
     - **Journey 2 (L2 & L3 — Board switch between equal-stack-count boards while
       `CreateStack` is open):** Mount 2 boards each with 2 stacks (distinct
       titles). Open `Flow::CreateStack` on Board 1. Switch to Board 2 (test
       both keyboard `BoardNext` and pointer board-bar segment click) -> render
       frame -> assert Board 2's stack titles appear in the rendered frame
       snapshot on the FIRST action. *(Must FAIL pre-fix on Slint 1.18.1, PASS
       post-fix.)*
     - **Journey 3 (L4 — `on_board_add_task_activated` with open `CreateStack`):**
       Mount Board with 2 stacks, open `Flow::CreateStack`, click "Add task" on
       Stack B once -> render frame -> assert Stack B's inline create `TextField`
       mounts on the FIRST click and typing + Return dispatches `CreateTask` on
       Stack B. *(Must FAIL pre-fix even on top of PR #1752, PASS post-fix.)*

---

## 5. Planned commit breakdown (Stage 2)

1. **`fix(ui): coalesce adapter refreshes to one pass per callback turn (#1751)`**
   - `crates/taskboard-ui-slint/src/adapter/mod.rs`
   - `crates/taskboard-ui-slint/src/adapter/refresh.rs`
   - `crates/taskboard-ui-slint/src/adapter/effects.rs`
   - `crates/taskboard-ui-slint/src/adapter/interpret.rs`
   - `crates/taskboard-ui-slint/src/adapter/sync.rs`
   - `crates/taskboard-ui-slint/src/adapter/walk.rs`
   - `crates/taskboard-ui-slint/src/adapter/seams/due.rs`
   - `crates/taskboard-ui-slint/src/adapter/seams/tracking.rs`
   - `crates/taskboard-ui-slint/src/adapter/seams/habit.rs`
   - `crates/taskboard-ui-slint/src/timers.rs`
   - `crates/taskboard-ui-slint/src/flow_table_tests.rs` (unit batching tests)
2. **`test(ui): add repeater double-refresh journeys, structural guard, and Slint 1.18.1 canary (#1751)`**
   - `crates/taskboard-ui-slint/src/repetition_probe_tests.rs`
   - `crates/taskboard-ui-slint/tests/inventory/repeater_refresh_guard.rs`
   - `crates/taskboard-ui-slint/tests/structural.rs`
   - `crates/taskboard-ui-slint/tests/journeys/repeater_double_refresh_journeys.rs`
   - `crates/taskboard-ui-slint/tests/journey_suites.rs`

*(TDD discipline for Stage 2: write the Red journeys in `repeater_double_refresh_journeys.rs` first, verify they fail against pre-fix code on Slint 1.18.1, then apply commit 1 and verify Green, then finalize commit order cleanly before Stage 3.)*

---

## 6. Verification gates & risks

- **Stage 2 verification (subagent discipline — NO `cargo llvm-cov`):**
  - Pre-commit hooks (`cargo fmt --check`, slint token lint, `cargo clippy --workspace --all-targets -- -D warnings`).
  - Targeted tests via `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint ...` (canary, structural inventory, `flow_table_tests`, `repeater_double_refresh_journeys`, `golden_visuals`).
  - Full workspace nextest via `scripts/run-quality-gates.sh cargo nextest run --workspace` (every existing test exercises the new `debug_assert!(self.turn_derive_passes <= 1)`!).
- **Key risks to watch in Stage 2:**
  1. **Existing tests expecting `invoke_refocus_view` / `FocusFacts` ordering:**
     Verify `focus_law_journeys`, `detail_focus_journeys`, `focus_coverage`, and
     `flow_table_tests` pass with zero regressions — especially `SettleThenRun`
     focus-origin dropping and `Escape` restoring detail cells.
  2. **Quick-list nonce timing (`date-quick-nonce`, `track-form-quick-nonce`,
     `timer-setter-quick-nonce`):** Verify `due_edit` / `tracking` / `timers`
     journeys still land focus on the unfiltered quick list after toggling.
  3. **Direct `apply_outcomes_for_test` / `interpret_for_test` callers in
     `flow_table_tests.rs`:** Wrapping `interpret` and `route` in
     `begin_refresh_batch` / `end_refresh_batch` means `derive_passes` in
     `SettleThenRun` tests will now be `1` instead of `2` — check if any
     existing test in `flow_table_tests.rs` asserts a specific `derive_passes`
     count on a compound operation (we grepped all 12 `derive_passes` assertions
     in `flow_table_tests.rs`; all 12 test single-step `refresh()` /
     `refresh_forced()` / `BoardCreate` and will stay 100% green).
  4. **Golden visuals:** Zero `.slint` or model changes; all 53 `golden_visuals`
     tests must pass byte-identically.
  5. **Second-tick / cadence behavior (`src/timers.rs` + `second_tick_tests.rs` +
     `flow_table_tests.rs:the_guard_skips_the_derive_while_the_snapshot_is_unchanged`):**
     After wrapping `start_repaint_driver`'s drain chain in batching, verify the
     wall-minute / wall-second boundaries and the `EngineSignal`-driven
     `refresh()` still land exactly one derive per tick, and that the existing
     `derive_passes` pins (mount's initial pass, unchanged-skip, publish, guard
     miss) keep their exact counts.

---

## 7. Issue #1751 lifecycle & Slint-bump follow-up

- **Recommendation:** **Close #1751 on this PR** (`Closes #1751`). Both
  deliverables requested by #1751 are fully discharged:
  1. Complete audit of all struct-embedded persistent `MirroredRows` models and
     all adapter seams + structural fix of all live double-refresh bugs +
     runtime & source-scan guards.
  2. Automated re-verification on the next Slint bump past 1.18.1 via the
     self-firing `currently_pins_slint_1_18_1_repeater_drops_row_changed_after_dirty_struct_scalar`
     canary test in `crates/taskboard-ui-slint/src/repetition_probe_tests.rs`.
- **Why not keep #1751 open as `under-watch`:** Once the canary test is checked
  in, any future Slint bump that fixes `RepeaterTracker::row_changed` fails
  `cargo nextest` loudly and points straight back to #1751 — zero chance of
  forgetting without leaving a stale backlog issue open. Furthermore, single-pass
  refresh coalescing remains a permanent performance win (1× vs 2–4× derives per
  interaction, aligned with AGENTS §1 low-power kiosk targets) and should stay
  even after Slint fixes the upstream bug.
