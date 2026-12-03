# [Plan] Medium Batch M3a — Unified `ConfirmStrip` + Window Chrome (`#1463`, `#1777`, ruling 44b) & `TippedField.autofocus` + `TaskView` Conditional Mounts (`#1464`, `#1576`, ruling 45b)

- **Date**: 2026-12-03
- **Kind**: TDD implementation plan (dispatch chunk work order). Origin (UX law): `.artifacts/plans/2026-12-03-m3a-confirm-strip-and-autofocus-ux-plan.md` — ACCEPTED; chunk from it, never instead of it.
- **Base**: `origin/main` @ `64fee0b5` (worktree `taskboard-WT-feat-ui-m3a-confirm-strip-and-autofocus-polish`, branch `feat/ui-m3a-confirm-strip-and-autofocus-polish`). All `file:line` anchors below are against `64fee0b5`; re-anchor after each phase lands.
- **Issues**:
  - `#1463` (ruling 44b): unify all 16 hand-rolled armed-confirm copies behind `ConfirmStrip` with consistent **danger message tint** (`Semantic.danger`) and **dynamic `min-height`** on framed strips.
  - `#1777` (absorbed into ruling 44b): lift `board-delete-armed` (forward delete + `Flow::ConfirmBoardDeleteRedo`) from `BoardView` (`board-view.slint:174`) to window-level chrome in `AppWindow` (`app-window.slint`) so it is immediately visible on Today, Review, TaskDetail, Settings, StackDetail, PlanNextDay, Status, and Board.
  - `#1464` + `#1576` (ruling 45b): add `in property <bool> autofocus: false;` forwarding to `TippedField`, add explicit `autofocus: false` on `TaskView::effort-field`, add explicit `autofocus: true` on the 4 single-field inline prompt `TippedField`s, convert all 8 deferred `task-view.slint` sites (`nudge-preview` + 7 `!root.task.is-habit` task-only rows) from `visible:` to `if` mounts with push-edge geometry mirrors, and keep `section-header.slint` and `TaskView::done-box` `visible:`-gated with accurate comments.

## 0. SQLite, domain & wire-impact statement

**ZERO SQLite, domain, storage, or sync wire changes.**
- Zero edits to `crates/taskboard-domain`, `crates/taskboard-state`, `crates/taskboard-storage-sqlite`, `crates/taskboard-sync-nextcloud`, `crates/taskboard-sync-files`, `crates/taskboard-sync-files-nextcloud`, or `crates/taskboard-app`.
- Zero edits to Rust production files under `crates/taskboard-ui-slint/src/` — `models.rs:1388` already invokes `push_board` (which calls `window.set_board_delete_armed(...)` at `models.rs:2340` and `window.set_board_delete_caption(...)` at `models.rs:2375`) unconditionally on every view pass; `adapter/seams/board.rs:103-111` already installs `on_board_delete_strip_confirmed` and `on_board_delete_strip_cancelled` on `AppWindow`; `adapter/interpret.rs:1012` and `resolve()` (`adapter/interpret.rs:2432`, `(_, C::Cancel) => R::CancelOnly`) already handle confirm and Escape disarm from any view without navigating away.
- All production changes live strictly in `crates/taskboard-ui-slint/ui/**/*.slint`, accompanied by Rust probes, journey tests, structural inventory updates (`widget_policy_inventory.rs`), and docs (`docs/widget_interactions.org`, `docs/ux-surface-census.org`).

---

## 1. Phase 1 — `ConfirmStrip` L1 primitive expansion (`#1463`, ruling 44b) (TDD)

### 1.1 Write failing probe tests FIRST (`tests/small_widget_probe.slint` & `tests/small_widget_probe_tests.rs`)

Before editing `confirm-strip.slint`, add the new probe fixtures and tests covering `US-82/S1` and `US-82/S2` (watch compile/fail first, then implement):

1. In `crates/taskboard-ui-slint/tests/small_widget_probe.slint` (near T3, lines 92-105 & 186-202):
   - Import `ConfirmStripShape`, `ConfirmButtonStyle` alongside `ConfirmStrip`.
   - Mount four additional probe strips:
     - `framed-destructive-strip := ConfirmStrip`: `shape: ConfirmStripShape.framed; destructive: true;` — asserts danger message tint (`Semantic.danger`), danger confirm icon (`Semantic.danger`), and danger border (`Semantic.danger`).
     - `framed-restore-strip := ConfirmStrip`: `shape: ConfirmStripShape.framed; destructive: false;` — constrained to a narrow width (`Theme.space-15 * 2`) with a long consequence message (80+ chars) so text wraps to 3+ lines — asserts `wrapping-out == true`, `message-color-out == Theme.text-secondary`, `confirm-color-out == Semantic.success`, `border-color-out == Semantic.focus-ring`, and `strip-min-height-out > Theme.space-5 + Theme.space-2` (proving dynamic `min-height` expands past the old fixed floor).
     - `text-button-strip := ConfirmStrip`: `button-style: ConfirmButtonStyle.text; destructive: true; confirm-enabled: root.text-strip-confirm-enabled;` — asserts `TextButton` confirm/cancel mount, `confirm-enabled: false` blocks confirm clicks while Cancel stays clickable, and `message-color-out == Semantic.danger`.
     - `pending-strip := ConfirmStrip`: `destructive: true; confirm-visible: false;` — asserts Cancel mounts and routes while Confirm is unmounted (`BoardCeremonyLetter` `reconcile-pending` contract).
   - Expose out-properties for the probe tests (and expose `Theme.space-5 + Theme.space-2` as `theme-framed-floor` plus `Semantic.focus-ring` as `semantic-focus-ring`).
2. In `crates/taskboard-ui-slint/tests/small_widget_probe_tests.rs` (after line 205):
   - `us82_s1_confirm_strip_danger_tint_holds_in_inline_and_framed_shapes` — verifies inline & framed destructive (`Semantic.danger` message + confirm + framed border), inline & framed non-destructive (`Theme.text-secondary` message + `Semantic.success` confirm + `Semantic.focus-ring` framed border), `ConfirmButtonStyle.text` confirm/cancel routing + `confirm-enabled: false` gate, and `confirm-visible: false` Cancel-only posture.
   - `us82_s2_framed_confirm_strip_grows_min_height_for_wrapped_copy` — verifies `framed-restore-strip` wraps (`wrapping-out == true`) and its `strip-min-height-out` strictly exceeds `theme-framed-floor` (`Theme.space-5 + Theme.space-2`) at narrow width while a short framed strip keeps `>= theme-framed-floor`.

### 1.2 Expand `crates/taskboard-ui-slint/ui/widgets/confirm-strip.slint` (lines 1-62)

Grow `ConfirmStrip` while keeping ALL existing defaults 100% backwards-compatible for the 4 already-migrated consumers (`board-layout.slint:641`, `rule-list.slint:257`, `task-view.slint:1665`, `timers.slint:468`):

```slint
import { Theme, Typography, RoleText, Tone, Semantic } from "../theme.slint";
import { IconButton, IconKind } from "icon-button.slint";
import { TextButton } from "text-button.slint";

export enum ConfirmStripShape {
    inline,
    framed,
}

export enum ConfirmButtonStyle {
    icon,
    text,
}

export component ConfirmStrip inherits Rectangle {
    in property <string> message;
    // destructive => message danger (Semantic.danger) + confirm danger
    // (+ framed border Semantic.danger); otherwise message neutral
    // (Theme.text-secondary) + confirm success (+ framed border Semantic.focus-ring).
    in property <bool> destructive: true;
    in property <ConfirmStripShape> shape: ConfirmStripShape.inline;
    in property <ConfirmButtonStyle> button-style: ConfirmButtonStyle.icon;
    // Inline elides unless `wrap: true`; framed always word-wraps.
    in property <bool> wrap: false;
    in property <string> confirm-label;
    in property <string> cancel-label;
    in property <string> confirm-description: "";
    in property <string> cancel-description: "";
    in property <bool> confirm-enabled: true;
    in property <bool> confirm-visible: true;
    callback confirmed();
    callback cancelled();

    background: root.shape == ConfirmStripShape.framed ? Theme.surface-hover : transparent;
    border-radius: root.shape == ConfirmStripShape.framed ? Theme.radius-small : 0;
    border-width: root.shape == ConfirmStripShape.framed ? Theme.focus-ring-width : 0;
    border-color: root.destructive ? Semantic.danger : Semantic.focus-ring;
    // Ruling 44b: dynamic min-height derived from content so framed
    // wrapped copy expands vertically instead of clipping at a fixed
    // height, while preserving the space-5 + space-2 floor for short copy.
    min-height: root.shape == ConfirmStripShape.framed
        ? max(Theme.space-5 + Theme.space-2, strip.preferred-height)
        : strip.preferred-height;

    // Observation seams for small_widget_probe.
    out property <color> message-color-out: strip.message-out;
    out property <color> confirm-color-out: Semantic.tone-color(root.destructive ? Tone.danger : Tone.success);
    out property <color> border-color-out: root.border-color;
    out property <bool> wrapping-out: strip.wrapping-out;
    out property <length> strip-min-height-out: root.min-height;

    strip := HorizontalLayout {
        property <color> message-out: message-text.text-color;
        property <bool> wrapping-out: message-text.wrap == TextWrap.word-wrap;
        padding-left: root.shape == ConfirmStripShape.framed ? Theme.space-2 : 0;
        padding-right: root.shape == ConfirmStripShape.framed ? Theme.space-1 : 0;
        padding-top: root.shape == ConfirmStripShape.framed ? Theme.space-1 : 0;
        padding-bottom: root.shape == ConfirmStripShape.framed ? Theme.space-1 : 0;
        spacing: Theme.space-2;
        message-text := RoleText {
            role: Typography.caption;
            text-color: root.destructive
                ? Semantic.tone-color(Tone.danger)
                : Semantic.tone-color(Tone.neutral);
            text: root.message;
            vertical-alignment: center;
            horizontal-stretch: 1;
            wrap: root.shape == ConfirmStripShape.framed || root.wrap
                ? TextWrap.word-wrap
                : TextWrap.no-wrap;
            overflow: TextOverflow.elide;
        }
        if (root.confirm-visible && root.button-style == ConfirmButtonStyle.icon): IconButton {
            icon: IconKind.check;
            tone: root.destructive ? Tone.danger : Tone.success;
            label: root.confirm-label;
            description: root.confirm-description;
            enabled: root.confirm-enabled;
            clicked => { root.confirmed(); }
        }
        if (root.button-style == ConfirmButtonStyle.icon): IconButton {
            icon: IconKind.remove;
            tone: Tone.neutral;
            label: root.cancel-label;
            description: root.cancel-description;
            clicked => { root.cancelled(); }
        }
        if (root.confirm-visible && root.button-style == ConfirmButtonStyle.text): TextButton {
            label: root.confirm-label;
            enabled: root.confirm-enabled;
            clicked => { root.confirmed(); }
        }
        if (root.button-style == ConfirmButtonStyle.text): TextButton {
            label: root.cancel-label;
            enabled: true;
            clicked => { root.cancelled(); }
        }
    }
}
```

**Token-hook hygiene note**: every length is a `Theme.*` token or unitless `0` (zero raw `px` literals). `TextOverflow.elide` is ignored when `wrap: TextWrap.word-wrap` (same documented Slint pattern as `StatusNotice` at `status-notice.slint:61-64`).

---

## 2. Phase 2 — Window-level `board-delete-armed` chrome (`#1777`) & exhaustive 16-site migration (`#1463`) (TDD)

### 2.1 Complete 20-site `ConfirmStrip` census & migration plan

| # | File & anchor (`64fee0b5`) | Action / flow | Target `ConfirmStrip` configuration | Notes & visual delta |
|---|---|---|---|---|
| 1 | `ui/app-window.slint` (lifted from `ui/views/board-view.slint:174-196`) | **Board delete & `ConfirmBoardDeleteRedo` (`#1777`)** | `shape: inline`, `button-style: icon`, `destructive: true`, `message: root.board-delete-caption`, `confirm-label: "Confirm delete board"`, `cancel-label: "Cancel delete board"`, `confirmed => root.board-delete-strip-confirmed()`, `cancelled => root.board-delete-strip-cancelled()` | Mounted in `AppWindow`'s main `VerticalLayout` directly after `toolbar := Toolbar` (`app-window.slint:700`) inside a padded `if (root.board-delete-armed): Rectangle` (`padding-left/right: Theme.space-4`, `padding-top/bottom: Theme.space-1`, matching `Toolbar`'s inset). Remove unused `board-delete-*` props/callbacks from `board-view.slint:108-116` and their forwarding lines at `app-window.slint:754-759`. **Directly closes `#1777`.** |
| 2 | `ui/views/board-view.slint:213-235` | Task multi-delete (`task-multi-delete-armed >= 0`) | `shape: inline`, `button-style: icon`, `destructive: true`, `message: "Deletes " + root.task-multi-delete-armed + " selected tasks."`, `confirm-label: "Confirm delete tasks"`, `cancel-label: "Cancel delete tasks"` | Byte-similar to old hand-rolled strip; also clean up now-unused `Typography`, `RoleText`, `Tone`, `IconButton`, `IconKind` imports at `board-view.slint:7-8`. |
| 3 | `ui/compositions/board-ceremony-letter.slint:89-134` | Board archive / reset / reconcile / reconcile-pending | Delegates directly to `ConfirmStrip` (`shape: inline`, `button-style: icon`, `destructive: true`, `confirm-visible: root.letter.mode != CeremonyLetterMode.none && root.letter.mode != CeremonyLetterMode.reconcile-pending && root.letter.mode != CeremonyLetterMode.reconcile-failed`, `min-height: strip.preferred-height`) | Removes duplicated strip grammar from `BoardCeremonyLetter` (and cleans up unused imports at `:16-17`); keeps `confirm-strip-danger-1.0-1000.png` and `confirm-strip-success-1.0-1000.png` pixel-identical. |
| 4 | `ui/views/review-view.slint:512-534` | Review journal armed delete (`reflection-remove-armed`) | `shape: inline`, `button-style: icon`, `destructive: true`, `message: "Deletes this journal entry; the row tombstones and the edit cannot be undone."`, `confirm-label: "Confirm delete entry"`, `cancel-label: "Cancel delete entry"`, `confirmed => root.reflection-remove-confirmed(0)`, `cancelled => root.reflection-remove-cancelled()` | Byte-similar to old hand-rolled strip. |
| 5 | `ui/compositions/recur-editor.slint:275-296` | Stop repeating / detach (`model.detach-armed`) | `shape: inline`, `button-style: icon`, `destructive: false`, `message: "The series stops repeating; the task stays as an ordinary task."`, `confirm-label: "Confirm stop repeating"`, `cancel-label: "Cancel stop repeating"` | Same secondary caption + success check + neutral cancel; verify `recur-editor-detach-armed-1.0-1000.png` (§7). |
| 6 | `ui/views/settings-view.slint:986-1006` | Remove sync connection (`item.armed`, account) | `shape: inline`, `button-style: text`, `destructive: true`, `confirm-enabled: !SettingsModel.busy`, `message: "Removes this connection and its remote bindings; local boards stay."`, `confirm-label: "Confirm remove"`, `cancel-label: "Cancel"` | Gains unified **danger message tint** (`Semantic.danger`, ruling 44b). |
| 7 | `ui/views/settings-view.slint:1170-1190` | Stop-Sync (`item.armed && files-board`) | `shape: inline`, `button-style: text`, `destructive: true`, `confirm-enabled: !SettingsModel.busy`, `message: "Stops file syncing for this board; the local copies stay."`, `confirm-label: "Confirm stop"`, `cancel-label: "Cancel"` | Gains unified **danger message tint** (ruling 44b). |
| 8 | `ui/views/settings-view.slint:1296-1316` | Disconnect remote (`item.armed && remote && bound`) | `shape: inline`, `button-style: text`, `destructive: true`, `confirm-enabled: !SettingsModel.busy`, `message: "Detaches this board from the connection; the board stays local."`, `confirm-label: "Confirm disconnect"`, `cancel-label: "Cancel"` | Gains unified **danger message tint** (ruling 44b). |
| 9 | `ui/views/settings-view.slint:1342-1362` | Create & bind local copy (`item.armed && remote && !bound`) | `shape: inline`, `button-style: text`, `destructive: false`, `confirm-enabled: !SettingsModel.busy`, `message: "Creates local board \"" + item.title + "\" bound to this remote."`, `confirm-label: "Confirm create"`, `cancel-label: "Cancel"` | Non-destructive (`Theme.text-secondary` message, preserves exact semantics). |
| 10 | `ui/compositions/status-panel.slint:216-231` | Status remediation (`StatusPanelFacts.remediation-armed >= 0`) | `shape: inline`, `button-style: text`, `destructive: true`, `confirm-enabled: !StatusPanelFacts.remediation-busy`, `message:` derived from `remediation-armed` (`0` kill holder / `1` force unlock / `2` restart daemon), `confirm-label: "Confirm"`, `cancel-label: "Cancel"`, `confirmed => root.status-remediation-armed(0)`, `cancelled => root.status-remediation-armed(1)` | Gains consequence caption + unified danger tint while keeping exact `Confirm`/`Cancel` labels and busy gate. |
| 11 | `ui/compositions/habits.slint:567-606` | Restore one deleted habit (`restore-armed-index >= 0`) | `shape: framed`, `button-style: icon`, `destructive: false`, `confirm-label: "Confirm restore"`, `confirm-description: "Restores the armed habit."`, `cancel-label: "Cancel restore"`, `cancel-description: "Disarms the restore without dispatching."`, callbacks keep `TooltipState.unhover()` | Retires fixed `height: Theme.space-5 + Theme.space-2` in favor of dynamic `min-height` (ruling 44b). |
| 12 | `ui/compositions/habits.slint:607-646` | Restore all deleted habits (`restore-all-armed`) | `shape: framed`, `button-style: icon`, `destructive: false`, exact labels/descriptions + `TooltipState.unhover()` | Same dynamic `min-height` win. |
| 13 | `ui/compositions/track-entries.slint:499-538` | Restore deleted time entry (`restore-armed-index >= 0`) | `shape: framed`, `button-style: icon`, `destructive: false`, exact labels/descriptions + `TooltipState.unhover()` | Same dynamic `min-height` win. |
| 14 | `ui/compositions/labels-overlay.slint:384-423` | Delete label (`!form-open && armed-index >= 0`) | `shape: framed`, `button-style: icon`, `destructive: true`, exact labels/descriptions + `TooltipState.unhover()` | **Fixes muted `Theme.text-secondary` copy → `Semantic.danger` message tint + dynamic `min-height` (ruling 44b)!** |
| 15 | `ui/compositions/labels-overlay.slint:437-476` | Restore one deleted label (`!form-open && has-deleted && restore-armed-index >= 0`) | `shape: framed`, `button-style: icon`, `destructive: false`, exact labels/descriptions + `TooltipState.unhover()` | Dynamic `min-height`. |
| 16 | `ui/compositions/labels-overlay.slint:512-551` | Restore all deleted labels (`!form-open && restore-all-armed`) | `shape: framed`, `button-style: icon`, `destructive: false`, exact labels/descriptions + `TooltipState.unhover()` | Dynamic `min-height`. |
| 17–20 | *Existing 4 sites*: `board-layout.slint:641`, `rule-list.slint:257`, `task-view.slint:1665`, `timers.slint:468` | Stack delete, clear all rules, recur convert, break rule remove | **UNCHANGED** — defaults match existing props 100% | Zero diff, zero risk. |

*Note*: `track-entries.slint:423` (`DeleteTimeEntry` single-icon two-click arm-then-confirm button) is deliberately NOT a strip (D-TS5) and stays untouched.

### 2.2 Window-level placement in `crates/taskboard-ui-slint/ui/app-window.slint`

1. Import `ConfirmStrip` at the top of `app-window.slint`.
2. Immediately after `toolbar := Toolbar { ... }` (line 699), BEFORE `if (root.current-view == View.board): BoardView`:
   ```slint
   // Window-level board-delete & redo confirmation strip (#1777 + #1463,
   // ruling 44b): mounts in window chrome so Flow::ConfirmBoardDeleteRedo
   // (armed from Today, Review, TaskDetail, or any other view via AppRedo
   // or UndoBranchPicker) and Flow::ConfirmDelete(Board) are always
   // immediately visible with Confirm/Cancel affordances.
   if (root.board-delete-armed): board-delete-banner := Rectangle {
       background: Theme.surface;
       min-height: board-delete-banner-layout.preferred-height;
       board-delete-banner-layout := HorizontalLayout {
           padding-left: Theme.space-4;
           padding-right: Theme.space-4;
           padding-top: Theme.space-1;
           padding-bottom: Theme.space-1;
           board-delete-confirm-strip := ConfirmStrip {
               horizontal-stretch: 1;
               destructive: true;
               message: root.board-delete-caption;
               confirm-label: "Confirm delete board";
               cancel-label: "Cancel delete board";
               confirmed => root.board-delete-strip-confirmed();
               cancelled => root.board-delete-strip-cancelled();
           }
       }
   }
   ```
   *(Check `app_window_max_probe_tests` — `AppWindow` already carries `max-width: Theme.layout-severing-max-width`, and `board-delete-banner` has no `max-width` cap.)*
3. Remove the 6 now-dead forwarding bindings from `BoardView { ... }` at `app-window.slint:754-759` and their 6 property/callback declarations from `ui/views/board-view.slint:108-116`. Verified: zero probes (`board_demo_probe.slint`, `board_window_max_probe.slint`) reference `board-delete-*` on `BoardView`.

### 2.3 Journey tests for Phase 2 (`crates/taskboard-ui-slint/tests/journeys/m3a_confirm_strip_and_autofocus_journeys.rs`)

Register `mod m3a_confirm_strip_and_autofocus_journeys;` in `crates/taskboard-ui-slint/tests/journey_suites.rs`. Write RED tests first (before moving `board-delete-armed` out of `BoardView`!):
1. `us81_s1_board_delete_redo_strip_mounts_on_today_review_and_task_detail`:
   - Mount over a state with a `DeleteBoard` branch child (and/or `redo_delete` head).
   - For each active view in `[View::Today, View::Review, View::TaskDetail]`:
     - Arm `Flow::ConfirmBoardDeleteRedo` (via `AppUndoBranches` + branch pick, and also test bare `AppRedo` on Today).
     - Assert `window.get_current_view() == expected_view` AND `window.get_board_delete_armed()`.
     - **Real element-tree oracle (the exact check `#1777` lacked!)**: call `driver.find_by_label("Confirm delete board")` and `driver.find_by_label("Cancel delete board")` and assert BOTH are `Some(...)` with non-zero bounding box size! (Fails RED on `64fee0b5` before the lift; passes GREEN after!)
2. `us81_s2_board_delete_redo_strip_confirms_and_cancels_from_non_board_views`:
   - Confirm leg on `View::Today` and `View::TaskDetail`: click `"Confirm delete board"` via `driver.click_by_label("Confirm delete board")` → assert exact `StateCommand::RedoTo { target, consent: RedoConsent::ForEntry(target) }` (and bare `StateCommand::Redo { consent: RedoConsent::ForEntry(entry) }`) dispatches once and `"Confirm delete board"` unmounts.
   - Cancel leg on `View::Review` and `View::Today`: click `"Cancel delete board"` via `driver.click_by_label("Cancel delete board")` → assert zero commands, strip unmounts, `current-view` unchanged.
   - Escape leg on `View::TaskDetail` and `View::Today`: deliver raw `Escape` stroke → assert zero commands, `board-delete-armed == false`, strip unmounts, `current-view` unchanged (does NOT navigate back out of `TaskDetail`).
3. `us82_s3_migrated_confirm_strips_route_confirm_cancel_and_busy_gates`:
   - Exercises real `click_by_label` on migrated sites across the three anatomies (e.g., review journal delete confirm & cancel -> `StateCommand::DeleteReflection`; recur-editor detach confirm & cancel; labels-overlay label delete confirm & cancel -> `StateCommand::RemoveLabel`; board multi-delete confirm & cancel) asserting exact typed commands and zero-command cancel disarms.

---

## 3. Phase 3 — `TippedField.autofocus` forwarding (`#1464` + `#1576`, ruling 45b) (TDD)

### 3.1 Write failing probe tests FIRST (`tests/small_widget_probe.slint` & `tests/small_widget_probe_tests.rs`)

1. In `crates/taskboard-ui-slint/tests/small_widget_probe.slint`:
   - Import `TippedField` from `../ui/widgets/tipped-field.slint`.
   - Mount two probe `TippedField` instances (order matters: mount `autofocus-tipped` BEFORE `default-tipped`, or in separate conditional flags so the two tests are 100% independent and cannot race each other!):
     - `in-out property <bool> mount-default-tipped: false;` → `if (root.mount-default-tipped): default-tipped := TippedField { label: "Default tipped"; help: "Does not autofocus."; }` + `out property <bool> default-tipped-focused: ...` (via push-edge mirror `root.default-tipped-focused = self.focused` in `init` + `changed`!).
     - `in-out property <bool> mount-autofocus-tipped: false;` → `if (root.mount-autofocus-tipped): autofocus-tipped := TippedField { label: "Autofocus tipped"; help: "Grabs focus on mount."; autofocus: true; }` + `out property <bool> autofocus-tipped-focused`.
2. In `crates/taskboard-ui-slint/tests/small_widget_probe_tests.rs`:
   - `us83_s1_tipped_field_defaults_to_no_autofocus`: set `mount_default_tipped(true)`, settle, assert `!window.get_default_tipped_focused()`. (Fails RED today because `TippedField` silently inherits `TextField`'s `autofocus: true`!)
   - `us83_s2_tipped_field_forwards_explicit_autofocus_true`: set `mount_autofocus_tipped(true)`, settle, assert `window.get_autofocus_tipped_focused()`.

### 3.2 Update `crates/taskboard-ui-slint/ui/widgets/tipped-field.slint`

- Lines 20-23: update the forwarding boundary comment (`autofocus` is now forwarded with safe default `false`; only `secret` stays unreached on bare `TextField`).
- After line 37 (`selected-on-focus`): add:
  ```slint
  // Safe default (#1464/#1576, ruling 45b): tipped fields never
  // silently steal focus on conditional mount; single-field inline
  // prompts opt in explicitly with `autofocus: true`.
  in property <bool> autofocus: false;
  ```
- Inside `field := TextField { ... }` (lines 57-76): add `autofocus: root.autofocus;`.

### 3.3 Exhaustive 17-site `TippedField` audit + `TaskView::effort-field` (`TextField`)

Every single `TippedField` instantiation in the entire codebase (verified by repo-wide grep on `64fee0b5`):

| # | File & line | Element | Setting | Rationale |
|---|---|---|---|---|
| 1 | `ui/views/task-view.slint:1068` | `if (root.task.edit-open): title-field` | **Explicit `autofocus: true;`** | Single-field inline prompt opened by `F2` / click; tests type immediately (`usability_components`, `detail_focus_journeys`). |
| 2 | `ui/views/task-view.slint:1609` | `if (root.task.recur-pause-open): pause-field` | **Explicit `autofocus: true;`** | Single-field inline prompt opened by `Ctrl+Shift+y` / Pause click; immediate `YYYY-MM-DD` typing. |
| 3 | `ui/compositions/due-editor.slint:80` | `due-field` | **Explicit `autofocus: true;`** | Single-field overlay opened by due/scheduled edit; `changed field-focus-on-mount` only fires on transitions, so mount autofocus is required for immediate date typing. |
| 4 | `ui/compositions/habits.slint:362` | `if (root.editing-enabled && root.pause-open): ... pause-field` | **Explicit `autofocus: true;`** | Single-field inline prompt opened by habit Pause; immediate `YYYY-MM-DD` typing. |
| 5 | `ui/compositions/rule-list.slint:209` | `custom-field` | Default `autofocus: false` (explicitly note in comment) | Always mounted inside `RuleList` (now `if (!root.task.is-habit)` mounted) — **root cause #1 of `#1576` focus theft!** |
| 6 | `ui/views/task-view.slint:651` | `habit-title-field` | Default `autofocus: false` | Inside `habit-body`; `dispatch-anchor()` (`task-view.slint:600-625`, `#1712`) explicitly calls `habit-title-field.grab-focus()` on `anchor == 0` and focuses Schedule/Reminder controls on `anchor == 1/2`. Leaving `autofocus: false` prevents transient focus flash before anchor dispatch. *(Verify `batch2b_keymap_history_polish_journeys::us2_s1..s3` and `habit_surface_journeys` all pass!)* |
| 7–12 | `ui/compositions/recur-editor.slint:140, 154, 189, 201, 227, 237` | `every-field`, `weekly-field`, `monthly-day-field`, `monthly-nth-field`, `until-field`, `count-field` | Default `autofocus: false` | Multi-field modal where `panel-scope` (`recur-editor.slint:120`) owns modal focus; stops conditional pattern/bound branches from stealing focus away from `SegmentedControl` or `panel-scope` on switch/mount. |
| 13–17 | `ui/compositions/export-dialog.slint:141, 151, 161, 169, 177` | Since, Until, Task filter, Board filter, Destination file | Default `autofocus: false` | Multi-field form; stops the 5th field ("Destination file") from stealing focus on dialog open. |
| — | `ui/views/task-view.slint:1351` *(bare `TextField`)* | `effort-field` | **Add explicit `autofocus: false;`** | Bare `TextField` (whose default remains `true`) inside `effort-row` (now `if (!root.task.is-habit)` mounted) — **root cause #2 of `#1576` focus theft!** Keyboard opener `BeginEffortEdit` already focuses it explicitly via `FocusFacts.anchor-kind == 6` (`task-view.slint:1370-1376`). |

---

## 4. Phase 4 — `TaskView` 8 `visible:` → `if` conversions + kept `visible:` comments (`#1464` + `#1576`, ruling 45b) (TDD)

### 4.1 Write failing structural probe FIRST (`tests/probes/gating_mount_probe_tests.rs`)

`tests/gating_mount_probe.slint` ALREADY mounts `task-instance := TaskView` (band 2) and `habit-instance := TaskView` (band 3) with `task-model`, `habit-task-model`, and `habit-model` in-properties (noted in `#1576` Stage-3 comment!).

1. Add `out property` mirrors to `tests/gating_mount_probe.slint` if helpful for checking geometry on both bands (`task-effort-height: task-instance.effort-rect-height;`, `task-description-height: task-instance.description-rect-height;`, `habit-effort-height: habit-instance.effort-rect-height;`, `habit-description-height: habit-instance.description-rect-height;`, `habit-content-height: habit-instance.detail-page-content-height;`).
2. Add `us84_s1_habit_variant_unmounts_all_seven_task_rows_and_hidden_nudge_preview` in `crates/taskboard-ui-slint/tests/probes/gating_mount_probe_tests.rs`:
   - Populate `task_model` with `is_habit: false` (normal task) and `habit_task_model` with `is_habit: true` + `habit_model` with `nudge_preview.visible = false`.
   - Assert each of the 7 task-only row IDs (`TaskView::task-header-row`, `TaskView::metadata-row`, `TaskView::priority-row`, `TaskView::effort-row`, `TaskView::tracked-row`, `TaskView::rule-list`, `TaskView::description-section`) resolves to **exactly `1`** instance across the two `TaskView` bands (mounted ONLY on `task-instance`, **0** on `habit-instance` — fails RED on `64fee0b5` where each resolves to `2`!).
   - Assert `TaskView::nudge-preview` resolves to **`0`** instances when `nudge-preview.visible == false` (and `1` when flipped to `true`!).
   - Assert `task_effort_height > 0.0` and `task_description_height > 0.0` (proving the push-edge geometry mirrors stay live on the task variant), while `habit_effort_height == 0.0` and `habit_description_height == 0.0`.

### 4.2 Convert the 8 sites in `crates/taskboard-ui-slint/ui/views/task-view.slint`

Exact 8 `visible:` → `if` conversions (and IDs for `gating_mount_probe`):

| # | Current anchor (`64fee0b5`) | Current gating | Converted `if` mount | Focus / geometry notes |
|---|---|---|---|---|
| 1 | `task-view.slint:979-986` | `RoleText { ... visible: root.habit.nudge-preview.visible; }` | `if (root.habit.nudge-preview.visible): nudge-preview := RoleText { ... }` | Inside `habit-body`; no child focusables, no root refs. |
| 2 | `task-view.slint:1011-1144` | `HorizontalLayout { visible: !root.task.is-habit; ... }` | `if (!root.task.is-habit): task-header-row := HorizontalLayout { ... }` | Contains `done-box` (kept `visible: root.task.can-done;` — see §4.4) and `if (root.task.edit-open): title-field := TippedField { autofocus: true; ... }`. |
| 3 | `task-view.slint:1147-1233` | `HorizontalLayout { visible: !root.task.is-habit; ... }` | `if (!root.task.is-habit): metadata-row := HorizontalLayout { ... }` | Houses `stack-column`, `due-column`, `scheduled-column`, `state-column`; carries push-edge mirrors directly on `metadata-row` (§4.3) — zero wrapper `Rectangle`, zero extra spacing. |
| 4 | `task-view.slint:1246-1331` | `HorizontalLayout { visible: !root.task.is-habit; ... }` | `if (!root.task.is-habit): priority-row := HorizontalLayout { ... }` | Houses `importance-dd`, `urgency-dd` (`Dropdown` does not autofocus). |
| 5 | `task-view.slint:1342-1388` | `effort-row := LabeledValueRow { visible: !root.task.is-habit; ... }` | `if (!root.task.is-habit): effort-row := LabeledValueRow { ... }` | **Must add `autofocus: false;` to `effort-field := TextField` (`:1351`)**; carries push-edge mirror for `root.effort-rect-x/y/height` directly on `effort-row` (§4.3). |
| 6 | `task-view.slint:1476-1536` | `LabeledValueRow { visible: !root.task.is-habit; ... }` | `if (!root.task.is-habit): tracked-row := LabeledValueRow { ... }` | Houses `entries-button` + `AnchorMirror` (`TrackPanelFacts`). |
| 7 | `task-view.slint:1541-1562` | `RuleList { visible: !root.task.is-habit; ... }` | `if (!root.task.is-habit): rule-list := RuleList { ... }` | `RuleList::custom-field` inherits `TippedField.autofocus: false` (Phase 3), eliminating the `#1576` focus steal on mount. |
| 8 | `task-view.slint:1690-1771` | `description-section := VerticalLayout { visible: !root.task.is-habit; vertical-stretch: 1; ... }` | `if (!root.task.is-habit): description-section := VerticalLayout { vertical-stretch: 1; ... }` | Carries push-edge mirror for `root.description-rect-y/height` directly on `description-section` (§4.3); keeps `vertical-stretch: 1` directly inside `content := VerticalLayout`. Display `MultiLineEditor` already has `autofocus: false;` (`:1731`). |

### 4.3 Push-edge geometry mirrors (`task-view.slint:461-506`)

Because Slint root-level bindings cannot name elements inside `if`-mounted branches:
1. Replace lines `461-473` with unitless-zero `out property <length>` declarations (matching `alarm-window.slint:84` — token-hook clean, zero `px` literals):
   ```slint
   out property <length> stack-rect-x: 0;
   out property <length> stack-rect-y: 0;
   out property <length> stack-rect-width: 0;
   out property <length> stack-rect-height: 0;
   out property <length> state-rect-x: 0;
   out property <length> state-rect-y: 0;
   out property <length> state-rect-width: 0;
   out property <length> state-rect-height: 0;
   out property <length> effort-rect-x: 0;
   out property <length> effort-rect-y: 0;
   out property <length> effort-rect-height: 0;
   out property <length> description-rect-y: 0;
   out property <length> description-rect-height: 0;
   ```
2. Delete the root-level `AnchorMirror` (`:479-490`) and `push-due-anchor()` / `push-scheduled-anchor()` (`:495-506`).
3. Inside `if (!root.task.is-habit): metadata-row := HorizontalLayout`, declare branch-local mirror properties + `init` / `changed` handlers (zero extra layout children, zero spacing cost) that push:
   - `DatePickerFacts.anchor-x/y/width/height` from `root.task.due-open ? due-column.value-* : scheduled-column.value-*` (plus `function push-due-anchor()` / `function push-scheduled-anchor()` called from `due-column.edit-asked` and `scheduled-column.edit-asked`),
   - `root.stack-rect-x/y/width/height` from `stack-column`,
   - `root.state-rect-x/y/width/height` from `state-column`.
4. Directly on `effort-row := LabeledValueRow`, add `init` + `changed` mirror properties pushing `root.effort-rect-x/y/height`.
5. Directly on `description-section := VerticalLayout`, add `init` + `changed` mirror properties pushing `root.description-rect-y/height`.
6. Verify `overlay_migration_probe_tests` (`om_*`) and `task_detail_fit_probe_tests` ALL pass green unchanged!

### 4.4 Two retained `visible:` sites — accurate comments (ruling 45b)

1. **`crates/taskboard-ui-slint/ui/widgets/section-header.slint:41-55`**:
   - Keep `visible: root.count != "";` on `count-role` and `visible: root.status-badge-text != "";` on `awaiting-badge`.
   - Replace the FALSE comment at `:41-43` (*"layouts skip invisible children, so the paint is the conditional mount's exact shape"*) with an accurate comment:
     > Kept `visible:` (not `if`) per ruling 45b (#1464) so the `count-x-out` / `badge-x-out` observation seams stay unconditionally addressable. On Slint 1.18.1 (`i-slint-core/layout.rs`), `HorizontalLayout` does **not** filter out invisible children — hidden `count-role` / `awaiting-badge` still occupy minimal empty-text cells plus `Theme.space-2` spacing ahead of the trailing `Rectangle { horizontal-stretch: 1; }` spacer, which absorbs the reserved space at normal widths.
2. **`crates/taskboard-ui-slint/ui/views/task-view.slint:1029-1031`**:
   - Keep `done-box := CheckBox { visible: root.task.can-done; ... }` inside `if (!root.task.is-habit): task-header-row`.
   - Add an accurate comment explaining the deliberate reserved-slot intent per ruling 45b (#1464):
     > Deliberately `visible:`-gated (not `if`, ruling 45b / #1464): inside the task header's `HorizontalLayout`, keeping `done-box` mounted when `can-done == false` (tracker tasks) reserves its square slot + `Theme.space-3` spacing so the title column stays horizontally aligned between ordinary and tracker tasks. On the habit variant (`is-habit == true`), the enclosing `task-header-row` unmounts completely via `if`, so `done-box` leaks zero vertical space there.

### 4.5 Journey test for Phase 4 (`crates/taskboard-ui-slint/tests/journeys/m3a_confirm_strip_and_autofocus_journeys.rs`)

Add `us84_s2_task_view_if_mounts_preserve_control_ladder_and_chords`:
- Opens `TaskView` on a task with reminder rules and a recurring series:
  - Asserts `window.global::<EditingFacts>().get_text_focus_count() == 0` immediately on mount (neither `effort-field` nor `RuleList::custom-field` stole focus!).
  - Sends raw `F2` → asserts `task_model.edit_open == true` AND `text_focus_count == 1` (`title-field` explicit `autofocus: true`), then `Escape` → asserts `edit_open == false` and `text_focus_count == 0`.
  - Arms the rule cursor and sends `Ctrl+Shift+a` → disarms cleanly; sends `Ctrl+Shift+y` → opens `recur_pause_open` with `pause-field` focused (`autofocus: true`).
- Opens `RecurEditor` (`SeriesEdit`) and `ExportDialog` (`ExportDialogOpen`) → asserts `EditingFacts.text_focus_count == 0` on mount (none of the multi-field `TippedField`s stole focus) and raw `Escape` closes cleanly with zero commands.
- Also confirm ALL pre-existing `#1576` tests pass unchanged: `us10_s1_disarm_chord_disarms_cursor`, `us11_s1_series_pause_chord_resolves`, `us11_s2_series_resume_chord_resolves`, `us12_s1_kind_toggle_chord_resolves`, `us1_s2_undo_restores_removed_rule_row`, `usability_components::the_text_field_keeps_its_layout_cell_while_text_grows`, `overlay_migration_probe_tests`, `task_detail_fit_probe_tests`, `batch2b_keymap_history_polish_journeys::us2_s1..s3`.

---

## 5. Structural Inventory Impact Audit

| Inventory file | Exact expected delta |
|---|---|
| `crates/taskboard-ui-slint/tests/inventory/widget_policy_inventory.rs` | **`views/task-view.slint` `visible:` count drops `15` → `7`** (line 134 + doc comment at line 87: remaining `7` = `6` struct field declarations `*-visible:`/`visible:` + `1` deliberate `done-box` `visible:` slot). Zero other file counts change (none of the 16 migrated confirm strips used `visible:`, `TouchArea {`, `FocusScope {`, or `key-pressed`; `app-window.slint` stays at `18` `visible:`, `7` `TouchArea {`, `1` `FocusScope {`, `1` `key-pressed`). |
| `crates/taskboard-ui-slint/tests/inventory/view_mount_inventory.rs` | **0 exemption changes.** Removing `board-delete-confirmed` / `board-delete-cancelled` from `BoardView` (`board-view.slint:115-116`) and their forwarding lines (`app-window.slint:758-759`) keeps `BoardView`'s callback set total; `ConfirmStrip` lives in `ui/widgets/` (exempt by boundary rule). |
| `crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs` | **0 changes.** `board_delete_strip_confirmed` and `board_delete_strip_cancelled` (`seam_inventory.rs:163-164`) remain installed at `adapter/seams/board.rs:103,107` and wired on `AppWindow`. |
| `crates/taskboard-ui-slint/tests/inventory/modal_dismiss_reachability.rs` | **0 exemption changes** (`SCOPE_EXEMPTIONS`, `HARNESS_EXEMPTIONS`, `EMACS_CTRL_G_EXEMPTIONS` all stay `&[]`). All 19 modal surfaces pass raw Escape / Emacs `Ctrl+g` across all 3 presets. |
| `crates/taskboard-ui-slint/tests/inventory/severing_census.rs` & `ui_purity_inventory.rs` & `source_scan.rs` | **0 changes.** No new exported view components, no new Rust production IO/locks, no hover-only `TouchArea` introduced after `IconButton`. |

---

## 6. `scripts/mutation-accepted.txt` Line-Shift Audit

Verified against `origin/main` @ `64fee0b5`:
- Total UI crate entries in `scripts/mutation-accepted.txt`: **75**
  - `crates/taskboard-ui-slint/src/presentation.rs`: 74 entries
  - `crates/taskboard-ui-slint/src/view_state.rs`: 1 entry (line 1912)
- **M3a touches ZERO Rust production files under `crates/*/src/`.**
- **Expected `scripts/mutation-accepted.txt` impact: 0 line shifts, 0 additions, 0 removals.**
- Contingency guard: if Stage 2 unexpectedly edits `presentation.rs` or `view_state.rs`, it MUST re-verify shifted lines with `scripts/mutants-gate.sh -p taskboard-ui-slint --file <file> --list` and update `scripts/mutation-accepted.txt` in the SAME commit (the `#1718` law).

---

## 7. Exact Golden PNG Impact Audit (77 committed PNGs)

| Golden group | Count | Expected pixel impact & rationale |
|---|---|---|
| `recur-editor-modal-1.0-1000.png`, `recur-editor-detach-armed-1.0-1000.png` | **2** | **Candidate update (0–2 PNGs).** `TippedField` default `autofocus` changes `true` → `false`, so `every-field` in `RecurEditor` will no longer briefly claim focus before `panel-scope.focus()`; and `recur-editor.slint:275-296` migrates its detach strip to `ConfirmStrip` (adding `overflow: elide` + `min-height: strip.preferred-height`). Run `golden_visuals` first WITHOUT regen: if pixels are identical, touch nothing; if either PNG diffs cleanly (expected: removal of any spurious focus ring on `every-field` or subpixel strip-height alignment), regenerate ONLY the drifting PNG(s) with `TASKBOARD_REGEN_GOLDENS=1`, visually inspect via `Read`, and confirm deterministic across a second run. |
| `confirm-strip-danger-1.0-1000.png`, `confirm-strip-success-1.0-1000.png` | 2 | **Expected 0-pixel delta.** Both render `BoardCeremonyLetter` (reset counts / reconcile preview); delegating to `ConfirmStrip { shape: inline; destructive: true; ... }` preserves exact `RoleText` (`caption`, `Semantic.danger`, `elide`), `IconButton` pair (`Tone.danger` check / `Tone.neutral` remove), `spacing: Theme.space-2`, and `min-height: strip.preferred-height`. |
| `task-view-{0.5,1.5,3.0}-{500,900}.png`, `task-view-focus-cell-1.0-900.png`, `task-view-light-1.0-1000.png`, `task-view-overdue-banner-1.0-1000.png`, `due-editor-datepicker-1.0-1000.png`, `labels-overlay-1.0-1000.png`, `labels-form-open-1.0-1000.png`, `track-entries-1.0-1000.png` | 13 | **Expected 0-pixel delta.** All 13 render the task variant (`is-habit == false`) where all 7 `if (!root.task.is-habit)` rows mount identically (zero wrapper `Rectangle`s), `DueEditor::due-field` keeps explicit `autofocus: true`, and neither `labels-overlay` nor `track-entries` arms a confirm/restore strip in its golden fixture. |
| All remaining goldens (`board-*`, `today-*`, `kiosk-*`, `review-*`, `settings-*`, `search-palette-*`, `action-menu-*`, `capture-overlay-*`, `focus-overlay-*`, `plan-next-day-*`, `alarm-window-*`, `notification-*`, `icon-probe-*`) | 60 | **Expected 0-pixel delta.** None mount an armed confirm strip or the habit editor, and `section-header.slint` / `done-box` edits are comments only. |

**Total expected golden PNG updates: 0 to 2 PNGs** (`recur-editor-modal-1.0-1000.png` and/or `recur-editor-detach-armed-1.0-1000.png` only if pixel diff occurs).

---

## 8. Documentation & Census Updates

In the final commit (or with each respective phase):
1. `docs/widget_interactions.org` (lines 252-263 & 279):
   - Update `ConfirmStrip` contract to document `ConfirmStripShape` (`inline` / `framed`), `ConfirmButtonStyle` (`icon` / `text`), danger message tint (`Semantic.danger` on all `destructive: true` strips), dynamic `min-height` on `framed`, `confirm-enabled`, `confirm-visible`, and the complete migrated consumer list (20 sites; zero hand-rolled copies left).
   - Document `TippedField.autofocus` forwarding (default `false`; explicit `autofocus: true` on single-field inline prompts).
2. `docs/ux-surface-census.org`:
   - Annotate `board.delete` / `journal.branch_pick` with the M3a `#1777` note (board-delete & board-delete-redo `ConfirmStrip` mounted in `AppWindow` chrome below `Toolbar`, visible on every view).
   - Annotate the task-detail surface slice with the M3a `#1464`/`#1576` completion note (8 `task-view.slint` `if` conversions + `TippedField.autofocus: false`, `done-box` and `SectionHeader` deliberately retained `visible:` per ruling 45b).

---

## 9. Commit Sequence & Stage-2 / Stage-3 Gates

Standalone rebase-merge commits (every commit builds cleanly and passes pre-commit hooks — NEVER `--no-verify`, NEVER `cargo llvm-cov` inside subagents, ALWAYS route `cargo` through `scripts/memory-gate.sh`):

1. `feat(ui): unify ConfirmStrip with danger tint, dynamic min-height, and window-level board-delete chrome (#1463, #1777)` — Phase 1 + Phase 2 (`confirm-strip.slint`, `app-window.slint`, `board-view.slint`, `board-ceremony-letter.slint`, `review-view.slint`, `recur-editor.slint`, `settings-view.slint`, `status-panel.slint`, `habits.slint`, `track-entries.slint`, `labels-overlay.slint`, `small_widget_probe*`, `m3a_confirm_strip_and_autofocus_journeys.rs` US-81/US-82 tests).
2. `fix(ui): forward TippedField.autofocus (default false) and convert 8 task-view visible: sites to if mounts (#1464, #1576)` — Phase 3 + Phase 4 (`tipped-field.slint`, `due-editor.slint`, `habits.slint`, `rule-list.slint`, `task-view.slint`, `section-header.slint`, `widget_policy_inventory.rs`, `small_widget_probe*`, `gating_mount_probe*`, `m3a_confirm_strip_and_autofocus_journeys.rs` US-84 test, plus any verified `recur-editor-*.png` golden updates if pixels changed).
3. `docs(ui): update widget_interactions and ux-surface-census for M3a (#1463, #1777, #1464, #1576)` — §8 docs + census updates.

### Stage-2 Self-Check Gate (all required before handoff)
- `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test structural` (verifies `widget_policy_inventory`, `view_mount_inventory`, `seam_inventory`, `modal_dismiss_reachability`, `severing_census`, `ui_purity_inventory`)
- `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test probe_composition` (verifies `small_widget_probe_tests`, `gating_mount_probe_tests`, `overlay_migration_probe_tests`, `task_detail_fit_probe_tests`)
- `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(m3a_confirm_strip_and_autofocus) | test(batch2a) | test(batch2b) | test(board_verb_undo) | test(board_ceremonies) | test(us10_s1) | test(us11_s1) | test(us11_s2) | test(us12_s1) | test(us1_s2_undo_restores_removed_rule_row) | test(the_text_field_keeps_its_layout_cell) | test(golden_visuals)'`
- `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`
- `scripts/memory-gate.sh cargo fmt --all -- --check`
- `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-m3a-confirm-strip-and-autofocus-ux-plan.md --gate` exits **0** (zero `MISSING`, zero `AMBIGUOUS`, zero `INVENTORY-MISS`, zero `UNNOMINATED`).
