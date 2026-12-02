# Modal Dismiss Reachability & Keymap Scope-Head Fixes Plan (2026-12-02, issues #1742, #1743, #1744, #1745, #1747)

Branch `fix/ui-modal-dismiss-reachability`, single PR, one standalone commit per
issue (plus this plan commit). Fixes all five modal dismissal and keymap
scope-head bugs discovered by the `#1709` modal dismiss reachability gate
(`crates/taskboard-ui-slint/tests/inventory/modal_dismiss_reachability.rs`) and
deletes all five corresponding exemptions from the bidirectional exemption
ledgers.

**UX Journey Plan & Surface Census Applicability:** All five issues are pure bug
fixes restoring already-specified Escape / Emacs `Ctrl+g` / modal-masking
contracts documented in `docs/ux-surface-census.org` (`task.recur_set`,
`habit.history`, `habit.quota_edit`, `board.color`, `app.modal_tab_trap`) and
the existing keymap presets — no new user-visible capability is added or
changed. No new UX journey plan or surface-census edit is required.

**Out of scope:** `#1693` (`ModalSurface::UndoPicker`, `needs-design (OBS-14)`)
remains in `SCOPE_EXEMPTIONS` and `HARNESS_EXEMPTIONS` untouched.

---

## Cross-Cutting Architectural Invariants

1. **Zero new `ActionId` variants / zero `REGISTRY` churn:**
   - `#1742` (`RecurEditor`) binds existing `ActionId::ModeNormal` (already
     handled by `(Flow::EditRecur { .. }, UiEffect::SetMode(Mode::Normal))` in
     `adapter/interpret.rs`).
   - `#1743` (`HabitHistory`) and `#1744` (`HabitQuota`) bind existing
     `ActionId::MenuDismiss` (`UiEffect::MenuBack`), matching `Menu`, `Palette`,
     `NotificationSurface`, and `AlarmWindow`.
   - `#1745` (`BoardColorPick`) binds existing `ActionId::TaskMoveCancel`
     (`UiEffect::CancelMove`) with an explicit kept arm in `adapter/interpret.rs`.
   - `#1747` (`FocusMode`) fixes `UiEffect::MenuBack` in `adapter/effects.rs`,
     matching `ActionId::MenuDismiss`'s existing `REGISTRY` declaration
     (`contexts: &[ContextId::Menu, ContextId::Palette, ContextId::FocusMode]`).
   - Consequence: `structural__keymap_snapshots__registry.snap` stays byte-equal.
2. **Real total-masking contexts (no widening of `special_scope_arms`):**
   - `ContextId::HabitHistory`, `ContextId::HabitQuota`, and
     `ContextId::BoardColorPick` are added to `ContextId` (`actions.rs`) and
     `Preset::masks()` (`keymap/presets.rs`).
   - All three (plus existing `ContextId::RecurEditor`) truncate
     `Keymap::visible_chain` to a 1-element chain `[ContextId::<Modal>]`,
     masking underlying view bindings (`Today`, `Board`, `TaskDetail`,
     `ViNormal`, `Global`) while the overlay is open.
   - `Tab`/`Shift+Tab`/`Return`/`Space` remain unbound in `HabitHistory` and
     `HabitQuota`, so `intercept` returns `false` and Slint's native focus
     traversal and button activation continue working on their dialog/popover
     controls (`Prev`/`Next` month buttons; `-`/`+`/`Save quota` buttons).
3. **`chain_oracle.rs` & `Ctrl+Shift+<letter>` saturation safety:**
   - Every new modal context is in `Preset::masks()`, so its reachable chain has
     a 1-element `visible_chain` → **zero** exact same-chain shadows, **zero**
     strict-prefix traps, and **zero** changes to `ENDORSED_SHADOWS`.
   - Only `Escape` (all three presets) and `Ctrl+g` (Emacs) are bound → **zero**
     changes to `Ctrl+Shift+<letter>` `SATURATION_SPECS`.
   - None of the new contexts are in `VIEW_CONTEXTS` → **zero** changes to the
     sibling-context lint.
   - All new reachable modal chains (`modal:BoardColorPick` via
     `MODAL_FLOW_TAGS`; `habit-history` and `habit-quota` via `KeymapShell`
     flags in `all_reachable_chains()`) are registered in `chain_oracle.rs` so
     the oracle permanently audits them.
4. **`scripts/mutation-accepted.txt` safety:**
   - Neither `presentation.rs` nor `view_state.rs` is edited, so zero accepted
     mutant line numbers shift.
5. **Keymap snapshot review:**
   - `crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`
     is refreshed via `INSTA_UPDATE=always scripts/memory-gate.sh cargo nextest
     run -p taskboard-ui-slint --test structural keymap_snapshots` and hand-reviewed
     to verify only the four modal contexts (`recur-editor`, `habit-history`,
     `habit-quota`, `board-color-pick`) are added across `standard`, `emacs`,
     and `vi`.

---

## Issue-by-Issue Design

### 1. #1742 — `RecurEditor` masks `ViInsert` with zero preset bindings

**Root cause:** `FlowTag::EditRecur::scope_head()` returns
`&[ContextId::RecurEditor, ContextId::ViInsert, ContextId::Global]`, and
`Preset::masks()` includes `ContextId::RecurEditor`, truncating
`visible_chain` to `[ContextId::RecurEditor]`. `presets.rs` defines zero rows in
`ContextId::RecurEditor`, so raw `Escape` resolves `Resolution::Unhandled` in
all three presets. `(Flow::EditRecur { .. }, UiEffect::SetMode(Mode::Normal))`
in `adapter/interpret.rs:592` already performs the clean close (`set_recur_draft_invalid(window, false)` + `view_state.end_edit_recur()`).

**Changes:**
- `crates/taskboard-ui-slint/src/keymap/presets.rs`:
  - Add a shared `MODAL_DISMISS_ROWS` slice chained into `Preset::Standard`,
    `Preset::Emacs`, and `Preset::Vi` containing:
    `(ActionId::ModeNormal, ContextId::RecurEditor, &["Escape"])`.
  - Add an `EMACS_MODAL_DISMISS_ROWS` slice chained into `Preset::Emacs`
    containing:
    `(ActionId::ModeNormal, ContextId::RecurEditor, &["Ctrl+g"])`.
    (`monopoly_declines` exempts `Escape` as non-monopolizable and `Ctrl+g` via
    `!stroke.ctrl`, so both close the editor even while a text field holds
    focus.)
- `crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`:
  - Refresh snapshot for the new `recur-editor` rows in all three presets.
- `crates/taskboard-ui-slint/tests/inventory/modal_dismiss_reachability.rs`:
  - Delete `ModalSurface::RecurEditor` from `SCOPE_EXEMPTIONS` and
    `HARNESS_EXEMPTIONS`.
  - Add `Self::RecurEditor` to `ModalSurface::emacs_has_ctrl_g_dismiss()` so
    Emacs raw `Ctrl+g` is enforced in the live mounted harness alongside raw
    `Escape` across all three presets.
- `crates/taskboard-ui-slint/tests/journeys/small_gated_journeys.rs`:
  - Strengthen `us2_s3_escape_cancels_staged_draft` to deliver raw Escape via
    `harness.stroke(stroke::parse("Escape").expect("parses"))` instead of
    bypassing the keymap via `harness.handle.dispatch_action(ActionId::ModeNormal)`
    (removing the stale headless-focus comment while keeping all existing
    assertions intact).

---

### 2. #1743 — `HabitHistory` dialog (`ModalDialogHost`) arms no keymap scope head

**Root cause:** `HabitHistoryView` mounts on `ModalDialogHost`
(`ui/app-window.slint:2065`) driven by `ViewState::habit_history_target`, with
no `ContextId`, no `KeymapShell` modal flag, no `scope_stack` arm, and no
dismissal binding. Underlying view bindings stay unmasked and raw `Escape` /
Emacs `Ctrl+g` leave `habit_history_open == true`.

**Changes (follows the `ExportDialog` non-flow modal precedent):**
- `crates/taskboard-ui-slint/src/actions.rs`:
  - Add `ContextId::HabitHistory` with `name() => "habit-history"`.
- `crates/taskboard-ui-slint/src/adapter/mod.rs`:
  - Add `ContextId::HabitHistory` to the non-routable modal-context arm in
    `UiHandle::set_view_context`.
- `crates/taskboard-ui-slint/src/shell.rs`:
  - Add `pub habit_history: bool` to `KeymapShell` (default `false`).
- `crates/taskboard-ui-slint/src/adapter/sync.rs`:
  - In `sync_view_context`, mirror the exact open predicate used by
    `models.rs::push_habit_history` so a vanished habit can never leave a
    phantom mask stuck on the keyboard (tombstoned habits remain in
    `state.habits.habits` with `deleted: true`, so tombstone history dialogs
    still arm the mask):
    ```rust
    self.shell.habit_history = self
        .view_state
        .habit_history()
        .0
        .is_some_and(|id| state.habits.habits.contains_key(&id));
    ```
- `crates/taskboard-ui-slint/src/keyscope.rs`:
  - In `scope_stack` (alongside `shell.export_dialog`):
    ```rust
    if shell.habit_history {
        return vec![
            ContextId::HabitHistory,
            ContextId::ViInsert,
            ContextId::Global,
        ];
    }
    ```
  - Add unit test in `keyscope.rs::tests` verifying `shell.habit_history` arms
    `[ContextId::HabitHistory, ContextId::ViInsert, ContextId::Global]`.
- `crates/taskboard-ui-slint/src/adapter/effects.rs`:
  - In `UiEffect::MenuBack`, align precedence with `scope_stack` (`if self.shell.menu.open` first so a hamburger menu opened over another overlay closes first) and add:
    ```rust
    } else if self.shell.habit_history {
        let outcomes = self.view_state.close_habit_history();
        self.apply_outcomes(window, &outcomes);
        self.finish_mutation(window);
    }
    ```
    (Exact mirror of `on_habit_history_close_requested` in `adapter/seams/board.rs:562`.)
- `crates/taskboard-ui-slint/src/keymap/presets.rs`:
  - Add `ContextId::HabitHistory` to `Preset::masks()`.
  - Add `(ActionId::MenuDismiss, ContextId::HabitHistory, &["Escape"])` to
    `MODAL_DISMISS_ROWS` (all three presets).
  - Add `(ActionId::MenuDismiss, ContextId::HabitHistory, &["Ctrl+g"])` to
    `EMACS_MODAL_DISMISS_ROWS` (Emacs preset).
- `crates/taskboard-ui-slint/src/keymap/mod.rs`:
  - Add `ContextId::HabitHistory` to `presets_mask_only_the_modal_contexts`.
- `crates/taskboard-ui-slint/src/keymap/chain_oracle.rs`:
  - Register the `habit-history` chain in `all_reachable_chains()` alongside
    `export-dialog`.
- `crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`:
  - Refresh snapshot for the new `habit-history` rows.
- `crates/taskboard-ui-slint/tests/inventory/modal_dismiss_reachability.rs`:
  - Set `ModalSurface::HabitHistory.dismiss_actions()` to
    `&[ActionId::MenuDismiss]`.
  - Add `Self::HabitHistory` to `ModalSurface::emacs_has_ctrl_g_dismiss()`.
  - In `ModalSurface::scope_stack_over_board()`, set `shell.habit_history = true; &[]`.
  - Delete `ModalSurface::HabitHistory` from `SCOPE_EXEMPTIONS` and
    `HARNESS_EXEMPTIONS`.

---

### 3. #1744 — `HabitQuota` popover (`AnchoredOverlayHost`) arms no keymap scope head

**Root cause:** `HabitQuotaEditor` mounts on `AnchoredOverlayHost`
(`ui/app-window.slint:1244`) driven by `window.get_habits_quota_open()`, with no
`ContextId`, no `KeymapShell` modal flag, no `scope_stack` arm, and no Escape
dismissal path. Underlying Today bindings stay unmasked and raw `Escape` /
Emacs `Ctrl+g` leave `habits_quota_open == true`.

**Design choice:** Arm a real masking context head (`ContextId::HabitQuota`,
twin of `ExportDialog` and `HabitHistory`) rather than a pre-resolver
`special_scope_arms` carve-out. This masks non-Escape Today bindings (e.g.,
`HabitSkip`, `HabitLog`, `Space`, `j`, `k`) while the popover is open, supports
Emacs `Ctrl+g` uniformly, and keeps `modal_dismiss_reachability.rs` free of new
special-case bypasses.

**Changes:**
- `crates/taskboard-ui-slint/src/actions.rs`:
  - Add `ContextId::HabitQuota` with `name() => "habit-quota"`.
- `crates/taskboard-ui-slint/src/adapter/mod.rs`:
  - Add `ContextId::HabitQuota` to the non-routable modal-context arm in
    `UiHandle::set_view_context`.
- `crates/taskboard-ui-slint/src/shell.rs`:
  - Add `pub habit_quota: bool` to `KeymapShell` (default `false`).
- `crates/taskboard-ui-slint/src/adapter/sync.rs`:
  - In `sync_view_context`, pull the live window flag (self-healing at every
    intercept and mutation):
    ```rust
    self.shell.habit_quota = window.get_habits_quota_open();
    ```
  - In `disarm_habit_quota`, also set `self.shell.habit_quota = false;` so
    synchronous post-dismiss readers observe the cleared flag immediately.
- `crates/taskboard-ui-slint/src/keyscope.rs`:
  - In `scope_stack` (alongside `shell.habit_history`):
    ```rust
    if shell.habit_quota {
        return vec![
            ContextId::HabitQuota,
            ContextId::ViInsert,
            ContextId::Global,
        ];
    }
    ```
  - Add unit test in `keyscope.rs::tests` verifying `shell.habit_quota` arms
    `[ContextId::HabitQuota, ContextId::ViInsert, ContextId::Global]`.
- `crates/taskboard-ui-slint/src/adapter/effects.rs`:
  - In `UiEffect::MenuBack`:
    ```rust
    } else if self.shell.habit_quota {
        self.disarm_habit_quota(window);
    }
    ```
- `crates/taskboard-ui-slint/src/keymap/presets.rs`:
  - Add `ContextId::HabitQuota` to `Preset::masks()`.
  - Add `(ActionId::MenuDismiss, ContextId::HabitQuota, &["Escape"])` to
    `MODAL_DISMISS_ROWS` (all three presets).
  - Add `(ActionId::MenuDismiss, ContextId::HabitQuota, &["Ctrl+g"])` to
    `EMACS_MODAL_DISMISS_ROWS` (Emacs preset).
- `crates/taskboard-ui-slint/src/keymap/mod.rs`:
  - Add `ContextId::HabitQuota` to `presets_mask_only_the_modal_contexts`.
- `crates/taskboard-ui-slint/src/keymap/chain_oracle.rs`:
  - Register the `habit-quota` chain in `all_reachable_chains()` alongside
    `export-dialog` / `habit-history`.
- `crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`:
  - Refresh snapshot for the new `habit-quota` rows.
- `crates/taskboard-ui-slint/tests/inventory/modal_dismiss_reachability.rs`:
  - Set `ModalSurface::HabitQuota.dismiss_actions()` to
    `&[ActionId::MenuDismiss]`.
  - Add `Self::HabitQuota` to `ModalSurface::emacs_has_ctrl_g_dismiss()`.
  - In `ModalSurface::scope_stack_over_board()`, set `shell.habit_quota = true; &[]`.
  - Delete `ModalSurface::HabitQuota` from `SCOPE_EXEMPTIONS` and
    `HARNESS_EXEMPTIONS`.
- `crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs`:
  - Strengthen `us36_s1_quit_chord_reachable_from_today` to dismiss the quota
    popover via raw `harness.stroke(parse("Escape"))` instead of bypassing via
    `harness.handle.window().invoke_habits_quota_dismissed()`, asserting
    `!harness.handle.window().get_habits_quota_open()` before the `Ctrl+Shift+q`
    leg.

---

### 4. #1745 — `BoardColorPick` arms no masking keymap context head

**Root cause:** `FlowTag::BoardColorPick::scope_head()` returns `&[]`, leaving
`scope_stack` on `[Board, ViNormal, Global]` while `board-color-strip-open` is
mounted. Raw `Escape` only closed it indirectly via `Global`/`ViNormal`
`ActionId::TaskMoveCancel` → foreign-flow settle, while non-Escape board
bindings remained completely unmasked underneath the overlay.

**Changes:**
- `crates/taskboard-ui-slint/src/actions.rs`:
  - Add `ContextId::BoardColorPick` with `name() => "board-color-pick"`.
- `crates/taskboard-ui-slint/src/adapter/mod.rs`:
  - Add `ContextId::BoardColorPick` to the non-routable modal-context arm in
    `UiHandle::set_view_context`.
- `crates/taskboard-ui-slint/src/surfaces.rs`:
  - Add `FlowTag::BoardColorPick` arm to `FlowTag::scope_head()`:
    ```rust
    FlowTag::BoardColorPick => &[
        ContextId::BoardColorPick,
        ContextId::ViInsert,
        ContextId::Global,
    ],
    ```
  - Update `surfaces.rs::tests::scope_head_declares_the_masking_modals_and_nothing_else`
    to assert `FlowTag::BoardColorPick.scope_head()`.
- `crates/taskboard-ui-slint/src/adapter/interpret.rs`:
  - Add an explicit kept arm for clean dismissal without foreign-flow conflict
    re-dispatch (so canceling the swatch strip does not also run
    `(Flow::None, UiEffect::CancelMove)` and clear board selection underneath):
    ```rust
    (Flow::BoardColorPick { .. }, UiEffect::CancelMove) => {
        self.view_state.cancel_board_color()
    }
    ```
    (Matches `flow_table_tests.rs` expectation `exp(Z, N)` — zero commands,
    returns to `Flow::None`.)
- `crates/taskboard-ui-slint/src/keymap/presets.rs`:
  - Add `ContextId::BoardColorPick` to `Preset::masks()`.
  - Add `(ActionId::TaskMoveCancel, ContextId::BoardColorPick, &["Escape"])` to
    `MODAL_DISMISS_ROWS` (all three presets).
  - Add `(ActionId::TaskMoveCancel, ContextId::BoardColorPick, &["Ctrl+g"])` to
    `EMACS_MODAL_DISMISS_ROWS` (Emacs preset).
- `crates/taskboard-ui-slint/src/keymap/mod.rs`:
  - Add `ContextId::BoardColorPick` to `presets_mask_only_the_modal_contexts`.
- `crates/taskboard-ui-slint/src/keymap/chain_oracle.rs`:
  - Add `FlowTag::BoardColorPick` to `MODAL_FLOW_TAGS` (`[FlowTag; 6]` → `[FlowTag; 7]`).
- `crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`:
  - Refresh snapshot for the new `board-color-pick` rows.
- `crates/taskboard-ui-slint/tests/inventory/modal_dismiss_reachability.rs`:
  - Reclassify `FlowTag::BoardColorPick` from
    `FlowSurfaceClass::NonMaskingOverlay` to `FlowSurfaceClass::MaskingModal`.
  - Add `Self::BoardColorPick` to `ModalSurface::emacs_has_ctrl_g_dismiss()`.
  - Delete `ModalSurface::BoardColorPick` from `SCOPE_EXEMPTIONS`.
  - Add a dedicated masking test in `modal_dismiss_reachability.rs` proving that
    while `BoardColorPick` is open on a live mounted `AppWindow`, non-Escape
    board bindings (e.g. `Space` → `TaskComplete`, `n` → `TaskCreate` / `b` →
    `BoardNext`) are masked (strip stays open, zero `StateCommand`s dispatched,
    board does not switch), and raw `Escape` then closes the strip cleanly.

---

### 5. #1747 — Emacs `Ctrl+g` in `FocusMode` fails to close `focus_overlay`

**Root cause:** `presets.rs:1612` binds
`(ActionId::MenuDismiss, ContextId::FocusMode, &["Ctrl+g"])` (consistent with
`actions.rs:3145`, where `MenuDismiss`'s `REGISTRY` entry already lists
`ContextId::FocusMode`, and with `MenuNext`/`MenuPrevious`/`MenuInvoke` in
`adapter/effects.rs`, which all handle `FocusMode`). However,
`adapter/effects.rs:147` `UiEffect::MenuBack` never checked
`self.shell.focus_overlay`, so Emacs `Ctrl+g` resolved to a no-op and left
`focus_overlay_open == true`.

**Changes:**
- `crates/taskboard-ui-slint/src/adapter/effects.rs`:
  - In `UiEffect::MenuBack`, add the `else if self.shell.focus_overlay` arm
    matching `UiEffect::ToggleFocusMode`'s close path (`adapter/interpret.rs:236`):
    ```rust
    } else if self.shell.focus_overlay {
        Self::dismiss_tooltip(window);
        let outcomes = self.view_state.close_focus_mode();
        self.apply_outcomes(window, &outcomes);
        self.finish_mutation(window);
    }
    ```
    (Because `MenuBack` runs inside `apply_effect`'s `match effect` ahead of the
    `view_identity() != before` tail, closing `FocusMode` here runs the exact
    same `reset_editing_facts` + `exit_focus_handoff` / `refocus_view` teardown
    as `ToggleFocusMode`.)
- `crates/taskboard-ui-slint/tests/inventory/modal_dismiss_reachability.rs`:
  - Delete `ModalSurface::FocusMode` from `EMACS_CTRL_G_EXEMPTIONS` (leaving
    `EMACS_CTRL_G_EXEMPTIONS` empty: `&[]`).

---

## Exact File Touch List

### Production code (`crates/taskboard-ui-slint/src/`)
1. `crates/taskboard-ui-slint/src/actions.rs` — add `ContextId::{HabitHistory, HabitQuota, BoardColorPick}` and `ContextId::name()` arms.
2. `crates/taskboard-ui-slint/src/surfaces.rs` — add `FlowTag::BoardColorPick` arm to `FlowTag::scope_head()` + unit test update.
3. `crates/taskboard-ui-slint/src/shell.rs` — add `habit_history: bool` and `habit_quota: bool` to `KeymapShell`.
4. `crates/taskboard-ui-slint/src/keyscope.rs` — add `shell.habit_history` and `shell.habit_quota` arms to `scope_stack()` + unit tests.
5. `crates/taskboard-ui-slint/src/keymap/presets.rs` — add `ContextId::{HabitHistory, HabitQuota, BoardColorPick}` to `Preset::masks()`; add `MODAL_DISMISS_ROWS` (all 3 presets) and `EMACS_MODAL_DISMISS_ROWS` (Emacs) to `Preset::rows()`.
6. `crates/taskboard-ui-slint/src/keymap/mod.rs` — update `presets_mask_only_the_modal_contexts` expected list.
7. `crates/taskboard-ui-slint/src/keymap/chain_oracle.rs` — add `FlowTag::BoardColorPick` to `MODAL_FLOW_TAGS`; add `habit-history` and `habit-quota` chains to `all_reachable_chains()`.
8. `crates/taskboard-ui-slint/src/adapter/mod.rs` — add `ContextId::{HabitHistory, HabitQuota, BoardColorPick}` to `UiHandle::set_view_context`.
9. `crates/taskboard-ui-slint/src/adapter/sync.rs` — sync `self.shell.habit_history` and `self.shell.habit_quota` in `sync_view_context()`; clear `self.shell.habit_quota = false` in `disarm_habit_quota()`.
10. `crates/taskboard-ui-slint/src/adapter/effects.rs` — align `UiEffect::MenuBack` menu-first precedence and add `focus_overlay` (`#1747`), `habit_history` (`#1743`), and `habit_quota` (`#1744`) close arms.
11. `crates/taskboard-ui-slint/src/adapter/interpret.rs` — add kept `(Flow::BoardColorPick { .. }, UiEffect::CancelMove) => self.view_state.cancel_board_color()` arm.

### Tests & Snapshots (`crates/taskboard-ui-slint/tests/`)
12. `crates/taskboard-ui-slint/tests/inventory/modal_dismiss_reachability.rs` — delete all 5 exemptions (`#1742`, `#1743`, `#1744`, `#1745`, `#1747`); keep `#1693` (`UndoPicker`) untouched; reclassify `BoardColorPick` as `MaskingModal`; wire `HabitHistory`/`HabitQuota` scope & dismiss actions; enforce Emacs `Ctrl+g` on `RecurEditor`, `HabitHistory`, `HabitQuota`, `BoardColorPick`, and `FocusMode`; add non-Escape board-binding masking harness test for `BoardColorPick` (and Today-binding masking check for `HabitHistory`/`HabitQuota`).
13. `crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap` — regenerated and hand-reviewed for the 4 modal contexts across all 3 presets.
14. `crates/taskboard-ui-slint/tests/journeys/small_gated_journeys.rs` — strengthen `us2_s3_escape_cancels_staged_draft` to send raw `Escape` through `Harness::stroke`.
15. `crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs` — strengthen `us36_s1_quit_chord_reachable_from_today` to dismiss the quota popover via raw `Escape` through `Harness::stroke`.

---

## Verification Plan (Stage 2 & Stage 3)

Per sub-agent dispatch discipline (`docs/agent_dispatch.org`), all cargo
commands run via `scripts/memory-gate.sh` (never bare `cargo`, never
`cargo llvm-cov` inside a subagent):

1. TDD red→green per issue: verify the bidirectional gate in
   `modal_dismiss_reachability.rs` fails with `StaleExemption` once each fix
   lands and turns green once its exemption is deleted.
2. Targeted suites via `scripts/memory-gate.sh`:
   - `cargo nextest run -p taskboard-ui-slint --lib` (`keymap::chain_oracle`,
     `keymap::tests`, `keyscope::tests`, `surfaces::tests`, `flow_table_tests`)
   - `cargo nextest run -p taskboard-ui-slint --test structural`
     (`modal_dismiss_reachability`, `keymap_snapshots`, all inventory gates)
   - `cargo nextest run -p taskboard-ui-slint --test journeys -E 'test(us2_s3_escape_cancels_staged_draft) | test(us36_s1_quit_chord_reachable_from_today) | test(us4_s) | test(us7_s)'`
3. Pre-handoff quality checks via `scripts/memory-gate.sh`:
   - `cargo fmt --all -- --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo nextest run --workspace`
   - `cargo test --doc --workspace`
   - `cargo deny check`
