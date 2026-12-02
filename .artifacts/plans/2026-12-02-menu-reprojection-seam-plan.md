# Plan: Named menu re-projection seam (#1008)

**Date:** 2026-12-02
**Issue:** #1008 (`backlog: named menu re-projection seam — armed-flow menus rebuild rows in place instead of special-casing the arm flip at the adapter`)
**Branch:** `refactor/ui-menu-reprojection-seam` (this worktree)
**Origin:** H2 planning pass 2026-11-18 (round 9 chunk 6); triage 2026-11-30 (`needs-design`, three decisions to settle); r7 chunk-B6 verify-pass 2026-11-25 (premise verified current).
**Kind:** purely internal UI-adapter refactoring — **zero intended visual or behavioral change**. No new verb, badge, view, or setting → the UX-journey-plan law (AGENTS §7, `docs/ux_planning.org`) does not apply (pure internals exemption).

## 1. Context & Verification Findings

### 1.1 The one-off being generalized

Round 9 chunk 6 (O-7 Q3) implemented the habit armed-confirm grammar's in-menu flip as `Adapter::reproject_habit_menu` (`crates/taskboard-ui-slint/src/adapter/effects.rs:855-874`): rebuild the open habit menu's root page plus its ACTIVE page over the recorded subject, same anchor, cursor clamped. It is a habit-specific one-off; the issue asks for a named seam so armed-flow flips declare re-projection without hand-rolling per-flow rebuilds.

### 1.2 Current re-projection call sites (all four armed-flow flips + the arming home)

| Site | File:lines (HEAD `17917838`) | Flip |
|---|---|---|
| `arm_habit_convert` (the ONE arming home: row seam and menu-routed effect converge) | `adapter/effects.rs:824-848`, call at `:846` | arm on → confirm enables |
| `UiEffect::HabitConvertCancel` interpret arm | `adapter/interpret.rs:411-418`, call at `:415` | disarm → confirm greys, cancel row leaves |
| `UiEffect::HabitRemoveArm` interpret arm | `adapter/interpret.rs:425-448`, call at `:434` | arm on → remove-confirm enables, arm row greys |
| `UiEffect::HabitRemoveCancel` interpret arm | `adapter/interpret.rs:452-457`, call at `:454` | disarm → confirm greys |

Related machinery (untouched by the seam, only doc restatements): `MenuKind` (`adapter/mod.rs:115-120`, doc `:85-90`, field `:456-458`), the Main-menu refresh-time re-grey (D27c, `adapter/refresh.rs:1064-1102` — a different, already-named lane), the object-menu openers (`adapter/seams/context.rs:40-74`, `:197-227`, D-1 comments at `:60-62`/`:213-215`), `sync_menu_models` (`adapter/sync.rs:224-233`), the habit page builders `habit_menu_entries` / `habit_submenu_page` (`adapter/effects.rs:956-984`, `:1019-1039`), and `habit_menu_states` (`:882-951`) whose verdicts the re-projection re-derives.

### 1.3 Gates & lanes checked

- `tests/inventory/repeater_refresh_guard.rs` — scans `src/adapter/` for unbatched callback installs and pins the batch brackets + `turn_derive_passes <= 1`. The seam adds **no callback install and no new batch brackets** (all call sites already sit inside `interpret`/`apply_effect` batches) → unaffected.
- `tests/inventory/ui_purity_inventory.rs`, `seam_inventory.rs`, `view_mount_inventory.rs`, `severing_census.rs`, `modal_dismiss_reachability.rs` — no new patterns, callbacks, markup, or shell state → unaffected. No `.slint` file is touched.
- `flow_table_tests.rs` pins the `UiEffect` matrix — **no effect variant is added or removed** → unaffected.
- `scripts/mutation-accepted.txt` — none of the files Stage 2 touches (`adapter/effects.rs`, `adapter/interpret.rs`, `adapter/mod.rs`, `adapter/refresh.rs`, `adapter/seams/context.rs`, `src/adapter/tests.rs`) carries an accepted-mutant line (the accepted UI entries live only in `presentation.rs` and `view_state.rs`, both untouched). **No line-shift bookkeeping is required.**
- Refresh coalescing (#1751): the seam is a pure model push (`sync_menu_models`) — it must NOT open a refresh batch and must NOT call `refresh_forced` (the interpret arms keep their own forced passes; e.g. `HabitConvertArm`'s `refresh_forced` at `interpret.rs:405` re-greys the strips). The `turn_derive_passes <= 1` debug assertion then holds unchanged.

## 2. Seam Design (resolves the triage's three decisions)

### 2.1 Decision 1 — shape: a single named re-projection method (not a typed effect, not a hook field)

**Adopted:** `pub(in crate::adapter) fn Adapter::reproject_open_menu(&mut self, window: &AppWindow)` in `adapter/effects.rs`, absorbing `reproject_habit_menu` (which is deleted). Kind/subject-keyed: guard on `shell.menu.open` ∧ `menu_kind == MenuKind::Object`, then dispatch on `menu_row_subject` — the Habit leg is today's body verbatim; the Task/`None` legs are explicit no-ops that name their future adopters.

**Rejected — typed `UiEffect::MenuRefresh` effect:** `UiEffect` is the user-intent vocabulary, exhaustively classified by `EffectClass` (`router.rs`), `KeymapShell::apply` (`shell.rs:208`), and the flow-table gates (`flow_table_tests.rs`); an adapter-internal staging flip is not an intent, and adding a variant would churn the intent matrix, `shell.rs`'s effect match, and the flow-table tests for zero behavior. Effects also run `apply_effect`'s identity-diff tooltip tail — the wrong lane for a model push.

**Rejected — per-armed-kind re-projection hook (stored projector enum/closure per opener):** the A1 type policy (coding guidelines §2.1) keeps A2+ machinery out while enums-with-data suffice — `menu_row_subject: Option<RowSubject>` already names the subject; a second projector fact would duplicate it and add a keep-in-sync invariant at every opener (four today). It enters only if a future flow needs a projection that cannot read its subject off `menu_row_subject`.

### 2.2 Decision 2 — which armed flows adopt at introduction

Exactly the flows that already re-project — the habit quartet (`HabitConvertArm`/`HabitConvertCancel`, `HabitRemoveArm`/`HabitRemoveCancel`). No new adoptions: H4's staged-confirm delete already landed as the habit staged remove (a quartet member), #927's reconcile disarm landed as the `MenuSubject` close reconcile (`refresh.rs:576-584` — it closes, it never re-projects, and stays that way), and the M1 multi-selection bar does not exist yet (named in the seam doc as the Task leg's future adopter). `arm_series_convert` arms the task-detail recur strip, not a menu — out of scope.

### 2.3 Decision 3 — the D-1 built-once pin, restated

New wording (doc comments only): *an object menu's model is built once at open and never re-derived while open — except through the one named re-projection seam (`reproject_open_menu`), which only an armed-flow flip of a subject that adopted the seam may invoke; every other subject (task menus, id-list/stack/board menus) keeps the built-once pin, and the seam no-ops for them.* The Main menu's D27c re-grey (`refresh.rs:1064`) is a separate, already-named lane and is not the seam.

### 2.4 The seam (Stage 2 lands exactly this shape)

```rust
/// The open menu's named re-projection seam (#1008): an armed-flow
/// state flip rebuilds the OPEN menu's pages in place — same anchor,
/// same kind; the ACTIVE page re-derives (the flip must land in the
/// page the user sees, never yank the menu back to its root); the
/// cursor clamps to the new length. No-op unless the open menu IS an
/// object menu whose subject adopted the seam (the D-1 built-once
/// pin, restated: built-once remains the default; re-derivation while
/// open happens only here).
pub(in crate::adapter) fn reproject_open_menu(&mut self, window: &AppWindow) {
    if !self.shell.menu.open || self.menu_kind != MenuKind::Object {
        return;
    }
    // The adopted quartet (H2 D4 / H4 D4). Task subjects have not
    // adopted the seam (the M1 multi-selection bar is the named
    // future consumer) — their built-once pin stands.
    let Some(crate::presentation::RowSubject::Habit(subject)) = self.menu_row_subject else {
        return;
    };
    let entries = self.habit_menu_entries(subject);
    self.root_entries = entries;
    self.menu_entries = match self.shell.menu.task_group {
        Some(family) => self.habit_submenu_page(family),
        None => self.root_entries.clone(),
    };
    self.shell.menu.len = self.menu_entries.len();
    self.shell.menu.selected = self
        .shell
        .menu
        .selected
        .min(self.menu_entries.len().saturating_sub(1));
    self.sync_menu_models(window);
}
```

Fidelity notes: today's `reproject_habit_menu` guards on `menu_row_subject` + `shell.menu.open`; `menu_kind != Object` is unreachable whenever `menu_row_subject` is `Some(Habit)` (only the object-menu openers ever set it), so the explicit kind guard is a faithful strengthening. The no-menu-open case (keyboard-path `arm_habit_convert` over a walk landing) no-ops exactly as today. One latent off-by-one is tightened in place: `selected.min(len)` allowed `selected == len` (one past the last 0-based row) when a 3-row armed submenu shrank to 2 rows on cancel with the cursor on the cancel row; `.min(len.saturating_sub(1))` keeps `selected` in bounds (`0` when empty).

## 3. Exact Files & Changes (Stage 2)

1. **`crates/taskboard-ui-slint/src/adapter/effects.rs`** — replace `reproject_habit_menu` (`:850-874`) with `reproject_open_menu` (§2.4); `arm_habit_convert`'s call (`:846`) and doc (`:843-845`) name the seam; `MenuKind` import already present (`:8`). No signature or other body changes.
2. **`crates/taskboard-ui-slint/src/adapter/interpret.rs`** — the three call sites (`:415`, `:434`, `:454`) call `reproject_open_menu`; arm comments (`:400-404`, `:408-410`, `:419-423`, `:449-451`) name the seam instead of "the re-projection inside the arm". No arm logic changes.
3. **`crates/taskboard-ui-slint/src/adapter/mod.rs`** — comment-only: `MenuKind` doc (`:85-90`) and the `menu_kind` field doc (`:456-458`) carry the §2.3 restatement. No fields, no enum changes.
4. **`crates/taskboard-ui-slint/src/adapter/refresh.rs`** — comment-only: the Main-menu re-grey block (`:1064-1069`) notes the seam as the object menu's one named exception. No behavior change; the habit branch at `:1078-1096` (Main-menu D27c) stays.
5. **`crates/taskboard-ui-slint/src/adapter/seams/context.rs`** — comment-only: the two openers' D-1 comments (`:60-62`, `:213-215`) restate the pin against the seam.
6. **`crates/taskboard-ui-slint/src/adapter/tests.rs`** — the new seam pins (§4).

Explicitly out of scope: no `router.rs`/`shell.rs`/`menu.rs` changes, no `.slint` changes, no journey-test edits (the journeys are the regression fence), no kiosk-path changes (the kiosk arms return before arming — `interpret.rs:386`, `:424` — so the seam is never reached there).

## 4. Tests (new unit pins, `src/adapter/tests.rs` `ui_small_inventory_tests`)

Typed/structural only — no text assertions (AGENTS §5); the lowest layer that can address the seam directly is the adapter tier, and the behavior itself stays pinned by the existing journeys (below).

- **T1 `reproject_seam_no_ops_while_the_menu_is_closed`** — rig without a menu; call `reproject_open_menu` directly; assert `test_menu_models_reset()` stays true and the menu stays closed.
- **T2 `reproject_seam_no_ops_on_a_task_subject_menu`** — open the task context menu directly via `a.open_task_context_menu(rig.handle.window(), 300.0, 300.0, &[], Some(crate::presentation::RowSubject::Task(task)))` (or after `rig.route(ActionId::ViewBoard)` via `invoke_board_task_context_requested(0, 0, 300.0, 300.0)`); snapshot the projected `(action, enabled)` vec from `get_menu_entries`; call `reproject_open_menu`; assert the vec is equal and the menu is still open (the D-1 pin for non-adopting object menus).
- **T3 `reproject_seam_flips_the_habit_page_at_the_kept_anchor`** — open the habit menu (`invoke_habits_context_requested(0, 120.0, 120.0)`); capture `menu_pointer_anchored` and pointer x/y; `rig.route(ActionId::HabitRemove)` (root-page remove arm); assert still open, anchor + x/y unchanged, `habit.remove-cancel` now present on `get_menu_entries()`, `habit.remove-confirm` enabled, `habit.remove` disabled; a second direct `reproject_open_menu` call leaves the projected `(action, enabled)` vec equal (idempotence — the flip is not additive).
- **T4 `reproject_seam_clamps_the_cursor_when_the_armed_page_shrinks`** — open the habit menu, enter the Convert submenu (find the `submenu.is_some()` parent row on `root_entries`, walk to it with `MenuNext`, `MenuInvoke`), `rig.route(ActionId::HabitConvertArm)` (3 submenu rows), step `MenuNext` to the last row (index 2, `habit.convert-cancel`), then `rig.route(ActionId::HabitConvertCancel)` (shrinks back to 2 rows); assert `get_menu_selected_index() < ` the shrunk `get_menu_submenu_entries().row_count()` (pins the `.saturating_sub(1)` clamp).

Existing journeys that must stay green **unchanged** (the zero-behavior-change proof): `habits_journey.rs` — `us2_s2_menu_arm_enables_the_confirm_inside_the_menu` (:214), `the_menu_cancel_disarms_inside_the_menu` (:285), `h4_remove_s1_remove_arms_and_the_confirm_flips` (:634), `h4_remove_s2_confirm_tombstones_and_closes` (:707), `the_kiosk_habit_menu_opens_with_every_verb_greyed` (:333); `task_detail_card_and_overlay_journeys.rs` — `us3_s1_open_context_menu_survives_the_dwell_interval` (:457), `us3_s2_main_menu_dwell_regrey_stands` (:496), `us4_s2_a_deleted_subject_disarms_the_pinned_menu` (:1119); `small_gated_journeys.rs` — `us7_s2_row_menu_key_opens_habit_menu` (:886). The seam's derive-pass cost is already enforced structurally by `end_refresh_batch`'s `turn_derive_passes <= 1` debug assertion inside every existing batch — no extra test.

## 5. Commit Structure & Verification

Stage 1 (this commit): `docs(plans): stage-1 plan for the menu re-projection seam (#1008)` — this file only.

Stage 2 (one commit, one coherent deliverable): `refactor(ui): name the armed-flow menu re-projection seam (#1008)` — files 1–6 of §3. Pre-commit hooks run as-is (never `--no-verify`); every cargo invocation routes through `scripts/memory-gate.sh`. Stage 2 verification:

- `scripts/memory-gate.sh cargo clippy -p taskboard-ui-slint --all-targets -- -D warnings`
- `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint` (flock-wrapped; journeys + adapter units + inventory gates in one pass)
- `cargo fmt --all -- --check`
- No `cargo llvm-cov` (dispatcher-owned), no push, no PR from this stage.

Stage 3 opens the PR with `Closes #1008`; the PR description states the zero-visual-change contract and the restated D-1 pin.
