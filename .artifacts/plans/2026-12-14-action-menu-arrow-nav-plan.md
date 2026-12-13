# Action-Menu Left/Right + Space Navigation — Stage 1 Plan (`#1789`)

- **Date**: 2026-12-14
- **Kind**: Stage 1 implementation plan (planning only; Stage 2
  implements under the three-stage dispatch protocol)
- **Issue**: `#1789` (arrow-key submenu navigation + Space toggle on
  `Labels ▸` rows in `ActionMenu`)
- **Branch**: `feat/ui-action-menu-arrow-nav`
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-action-menu-arrow-nav`
- **Base**: `origin/main` @ `23a2b464`
- **UX journey plan**:
  `.artifacts/plans/2026-12-14-action-menu-arrow-nav-ux-plan.md`
  (accepted; `ux-coverage.sh` verified `checks: 41, FOUND: 10, MISSING: 31, AMBIGUOUS: 0, INVENTORY-MISS: 0, UNNOMINATED: 0`)
- **Operator ruling (2026-12-13, `#1789`)**:
  - `Left` at the root page = **no-op** (only `Escape` / Emacs `Ctrl+g`
    closes the menu).
  - `Right` on non-parent rows (regular leaf rows and `Labels ▸` toggle
    rows) = **strict no-op** (opens parent rows only).
  - Bind `Left` / `Right` in **all three presets** (`Standard`,
    `Emacs`, `Vi`) alongside preset-idiomatic twins (`h` / `l` in Vi,
    `Ctrl+b` / `Ctrl+f` in Emacs).
  - `Space` toggles focused `Labels ▸` toggle rows in place (live
    `AssignLabel` / `UnassignLabel`, menu stays open), and is a
    **no-op** on non-toggle menu rows.
  - No HTML mockup sheet needed (zero visual/chrome/layout delta).

## 0. Verified facts (exact `file:line` anchors, `origin/main` @ `23a2b464`)

1. **Existing menu `ActionId`s and registry tests**
   (`crates/taskboard-ui-slint/src/actions.rs`):
   - `ContextId::Menu` is declared at `:48` (`"menu"` at `:181`).
   - `ActionId::{MenuNext, MenuPrevious, MenuInvoke, MenuDismiss}` are
     declared at `:789-792` with slugs `"menu.next"`,
     `"menu.previous"`, `"menu.invoke"`, `"menu.dismiss"` at
     `:1030-1033`.
   - Their `REGISTRY` rows sit at `:3201-3240` with
     `contexts: &[ContextId::Menu, ContextId::Palette, ContextId::FocusMode]`,
     `category: Category::Menu`, `enabled: true`, `menu_rank: 900`,
     `menu_group: None`.
   - `tests::ALL` lists them at `:3446-3449` and asserts 1-to-1
     coverage with `REGISTRY` (`:3497-3500`).
   - `every_row_carries_a_description_and_spaced_top_ranks` (`:3582-3610`)
     requires every `REGISTRY` row to have a non-empty `description`,
     and skips rank-spacing checks for rows whose `contexts` contain
     `ContextId::Menu` (`:3597`).
   - `only_reserved_actions_stay_disabled` (`:3567-3575`) requires all
     non-reserved actions to have `enabled: true`.

2. **Group-less registry census trap**
   (`crates/taskboard-ui-slint/src/menu.rs`):
   - `menu.rs:1320-1342` maintains a hard `CENSUS` list of every
     `REGISTRY` entry with `menu_group: None` (containing `MenuNext`,
     `MenuPrevious`, `MenuInvoke`, `MenuDismiss` at `:1320-1323`). Any
     new `menu_group: None` `ActionId` MUST be added to `CENSUS` or the
     unit test fails.
   - All submenu parent rows across the crate are always minted with
     `enabled: true` (`menu.rs:254`, `:503`, `:627`, `:1030`), and all
     submenu child rows carry `submenu: None`.

3. **Keymap presets, masking, and parity tests**
   (`crates/taskboard-ui-slint/src/keymap/presets.rs`, `src/keymap/mod.rs`, `src/keymap/chain_oracle.rs`):
   - `Preset::rows` (`presets.rs:43-106`) chains shared slices (such as
     `MODAL_DISMISS_ROWS` at `:468`, `EMACS_MODAL_DISMISS_ROWS` at
     `:507`) to avoid SonarCloud CPD duplication across presets.
   - `Preset::masks` (`presets.rs:112-151`) includes `ContextId::Menu`
     (`:118`), `ContextId::Palette` (`:119`), and `ContextId::FocusMode`
     (`:120`) as total masks.
   - Current `ContextId::Menu` bindings:
     - `STANDARD_S1` (`presets.rs:989-993`): `Down`, `Up`, `Return`,
       `Escape`.
     - `EMACS_S1` (`presets.rs:1690-1695`): `Ctrl+n`, `Ctrl+p`,
       `Return`, `Ctrl+g`, `Escape`.
     - `VI_S0B` (`presets.rs:2033-2037`): `j`, `k`, `Return`, `Escape`.
   - `Space` is spelled `"Space"` (`keymap/stroke.rs:22,292,476`;
     `presets.rs:675,694,830,1915`). Chorded letters use lowercase
     (`"Ctrl+f"`, `"Ctrl+b"`) per `preset_chorded_letter_rows_spell_canonically`
     (`keymap/mod.rs:1342`).
   - `every_preset_covers_the_core_verbs` (`keymap/mod.rs:591-678`, menu
     quartet at `:617-620`) enforces preset parity across Standard,
     Emacs, and Vi.
   - `presets_are_intra_context_conflict_free` (`keymap/mod.rs:1290`),
     `presets_are_prefix_shadow_free` (`keymap/mod.rs:1447`), and
     `chain_oracle.rs` verify zero intra-context collisions, zero
     prefix traps, and zero unendorsed cross-context shadows.
   - Because `scope_stack` returns `vec![ContextId::Menu]` when
     `shell.menu.open` (`keyscope.rs:198-200`), and `Palette` /
     `FocusMode` never include `ContextId::Menu`
     (`keyscope.rs:219-226,1497,1507`), scoping the three new actions
     strictly to `&[ContextId::Menu]` guarantees zero interception in
     Search Palette or Focus Mode text inputs.

4. **Key doorway & activation reservation**
   (`crates/taskboard-ui-slint/src/adapter/sync.rs`, `src/keyscope.rs`):
   - `Adapter::intercept_inner` (`adapter/sync.rs:380-555`) delivers
     raw strokes through `self.resolver.feed(stroke, &chain, &self.keymap)`
     and calls `self.route(window, id)` (`:547`).
   - `keyscope::activation_reserved` (`keyscope.rs:521-532`) checks
     `!menu_open` (`:528`), so bare `Space` is never stolen by an
     underlying activation stop while `ActionMenu` is open.

5. **Router and `UiEffect`**
   (`crates/taskboard-ui-slint/src/router.rs`):
   - `UiEffect::{MenuBack, MenuNext, MenuPrevious}` live at `:112-114`,
     `UiEffect::InvokeSelected` at `:154`.
   - `UiEffect::class()` (`:658-669`) groups menu effects under
     `EffectClass::Menu`.
   - `ActionRouter::dispatch` maps `MenuNext`, `MenuPrevious`,
     `MenuInvoke`, `MenuDismiss` at `:1612-1618`.
   - `router.rs::tests::ui_internal_actions_yield_effects` (`:3515-3542`)
     pins these exact mappings.

6. **Shell state machine and adapter effect handlers**
   (`crates/taskboard-ui-slint/src/shell.rs`, `src/adapter/effects.rs`,
   `src/adapter/mod.rs`):
   - `KeymapShell::apply` (`shell.rs:230-464`) handles
     `UiEffect::MenuBack` at `:253-275` (steps back `task_group`, then
     `active_group`, restoring `menu.selected = menu.root_selected` and
     `menu.len = menu_len`; at root closes `undo_picker` or resets
     `self.menu = MenuState::default()`).
   - `KeymapShell::selected_entry` (`shell.rs:469-474`) returns
     `Some(self.menu.selected)` only when `self.menu.open && self.menu.len > 0`.
   - `Adapter::apply_effect_inner` handles `UiEffect::MenuBack` at
     `adapter/effects.rs:182-272` (when `self.shell.menu.open` and
     `self.active_submenu().is_some()`, restores `menu_entries` from
     `root_entries` and calls `sync_menu_models` + `finish_mutation`;
     at root funnels through `apply_close_menu`).
   - `Adapter::activate_submenu` (`adapter/effects.rs:644-711`) parks
     `root_selected`, resets `selected = 0`, builds the group / Labels
     / task / habit submenu page (populating `menu_label_ids` for
     `Labels`), updates `shell.menu.len`, and calls `sync_menu_models`
     + `finish_mutation`.
   - `Adapter::toggle_menu_label` (`adapter/effects.rs:774-807`) checks
     `if self.kiosk { return; }` first (`:779`), computes
     `checked_by_all` over `label_menu_subjects()`, dispatches
     `StateCommand::AssignLabel` or `StateCommand::UnassignLabel` per
     subject, keeps the menu open, and calls `finish_mutation`.
   - **Important**: `adapter/mod.rs:1646-1650` wires Slint's
     `on_menu_level_back` callback to `UiEffect::MenuBack` (existing
     journeys such as `m2b_tracking_pill_and_labels_journeys.rs:409,419`
     invoke `invoke_menu_level_back()` twice to exercise the Escape
     ladder). Leave `on_menu_level_back` untouched.

7. **Exhaustive `UiEffect` test tables and `insta` snapshots**:
   - `crates/taskboard-ui-slint/src/flow_table_tests.rs` exhaustively
     matches `UiEffect` in `EK` (`:183-199`), `effect_key` (`:313-328`),
     `all_effects` (`:1688-1701`), `dismiss_class` (`:3135-3229`), and
     `walk_effects` (`:3360-3418`).
   - `crates/taskboard-ui-slint/tests/inventory/keymap_snapshots.rs`
     snapshots `REGISTRY` into
     `tests/inventory/snapshots/structural__keymap_snapshots__registry.snap`
     and all three resolved preset keymaps into
     `tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`.
   - `crates/taskboard-ui-slint/ui/compositions/action-menu.slint`
     requires zero changes (no new callbacks, no visual delta).
   - `docs/ux-surface-census.org` records `app.menu` at `:747` and
     `task.label_toggle_menu` at `:1405`.

## 1. File-by-file implementation specification

### 1.1 `crates/taskboard-ui-slint/src/actions.rs`
1. Add three `ActionId` variants immediately after `MenuDismiss` (`:792`), with concise doc comments citing `#1789`:
   - `MenuSubmenuOpen`
   - `MenuLevelBack`
   - `MenuToggle`
2. Add `ActionId::id()` arms immediately after `Self::MenuDismiss` (`:1033`):
   - `Self::MenuSubmenuOpen => "menu.submenu-open",`
   - `Self::MenuLevelBack => "menu.level-back",`
   - `Self::MenuToggle => "menu.toggle",`
3. Add three `ActionEntry` rows to `REGISTRY` immediately after `ActionId::MenuDismiss` (`:3240`), ALL scoped strictly to `&[ContextId::Menu]` (never `Palette`, never `FocusMode`):
   - `ActionId::MenuSubmenuOpen`:
     - `label: "Open submenu"`
     - `contexts: &[ContextId::Menu]`
     - `category: Category::Menu`
     - `enabled: true`
     - `menu_rank: 900`
     - `description: "Opens the submenu of the menu row under the cursor."`
     - `menu_group: None`
   - `ActionId::MenuLevelBack`:
     - `label: "Step back in menu"`
     - `contexts: &[ContextId::Menu]`
     - `category: Category::Menu`
     - `enabled: true`
     - `menu_rank: 900`
     - `description: "Returns from an open submenu to the menu's root page without closing the menu."`
     - `menu_group: None`
   - `ActionId::MenuToggle`:
     - `label: "Toggle menu item"`
     - `contexts: &[ContextId::Menu]`
     - `category: Category::Menu`
     - `enabled: true`
     - `menu_rank: 900`
     - `description: "Toggles the focused toggleable menu row in place without closing the menu."`
     - `menu_group: None`
4. Add `ActionId::MenuSubmenuOpen`, `ActionId::MenuLevelBack`, `ActionId::MenuToggle` to `tests::ALL` immediately after `ActionId::MenuDismiss` (`:3449`).

### 1.2 `crates/taskboard-ui-slint/src/menu.rs`
1. Add `ActionId::MenuSubmenuOpen`, `ActionId::MenuLevelBack`, `ActionId::MenuToggle` to `CENSUS` in `menu.rs` tests immediately after `ActionId::MenuDismiss` (`:1323`).

### 1.3 `crates/taskboard-ui-slint/src/keymap/presets.rs`
1. Define one shared constant (avoiding SonarCloud CPD duplication across all three presets):
   ```rust
   /// Arrow-key submenu navigation + Space toggle rows shared by all
   /// three presets in `ContextId::Menu` (#1789, operator ruling
   /// 2026-12-13). Scoped strictly to `ContextId::Menu` so `Palette`
   /// and `FocusMode` text inputs never intercept Left/Right/Space.
   const MENU_SUBMENU_ROWS: &[(ActionId, ContextId, &[&str])] = &[
       (ActionId::MenuSubmenuOpen, ContextId::Menu, &["Right"]),
       (ActionId::MenuLevelBack, ContextId::Menu, &["Left"]),
       (ActionId::MenuToggle, ContextId::Menu, &["Space"]),
   ];
   ```
2. Chain `MENU_SUBMENU_ROWS` in all three `Preset::rows` arms (`Standard`, `Emacs`, `Vi` at `:45-105`).
3. Add preset-idiomatic twins:
   - In `EMACS_S1` immediately after `(ActionId::MenuDismiss, ContextId::Menu, &["Escape"])` (`:1695`):
     ```rust
     (ActionId::MenuSubmenuOpen, ContextId::Menu, &["Ctrl+f"]),
     (ActionId::MenuLevelBack, ContextId::Menu, &["Ctrl+b"]),
     ```
   - In `VI_S0B` immediately after `(ActionId::MenuDismiss, ContextId::Menu, &["Escape"])` (`:2037`):
     ```rust
     (ActionId::MenuSubmenuOpen, ContextId::Menu, &["l"]),
     (ActionId::MenuLevelBack, ContextId::Menu, &["h"]),
     ```
4. Do NOT add any bindings for the three new actions in `Palette`, `FocusMode`, `UndoPicker`, `AlarmWindow`, `NotificationSurface`, or `Editor`.

### 1.4 `crates/taskboard-ui-slint/src/keymap/mod.rs`
1. Add `ActionId::MenuSubmenuOpen`, `ActionId::MenuLevelBack`, `ActionId::MenuToggle` to `core` in `every_preset_covers_the_core_verbs` (`:620`).
2. Add unit test `every_preset_binds_menu_arrow_nav_and_keeps_palette_focus_isolated`:
   - In `&[ContextId::Menu]`, assert all three presets resolve `Right` -> `MenuSubmenuOpen`, `Left` -> `MenuLevelBack`, `Space` -> `MenuToggle`; Vi resolves `l` -> `MenuSubmenuOpen`, `h` -> `MenuLevelBack`; Emacs resolves `Ctrl+f` -> `MenuSubmenuOpen`, `Ctrl+b` -> `MenuLevelBack`.
   - In `&[ContextId::Palette, ContextId::ViInsert, ContextId::Global]` and `&[ContextId::FocusMode, ContextId::ViInsert, ContextId::Global]`, assert none of `Left`, `Right`, `Space`, `h`, `l`, `Ctrl+b`, `Ctrl+f` resolve to `MenuSubmenuOpen`, `MenuLevelBack`, or `MenuToggle` in any preset.

### 1.5 `crates/taskboard-ui-slint/src/router.rs`
1. Add three `UiEffect` variants right after `MenuPrevious` (`:114`):
   - `MenuSubmenuOpen`
   - `MenuLevelBack`
   - `MenuToggleSelected`
2. Add all three to the `EffectClass::Menu` arm in `UiEffect::class()` (`:658-669`).
3. Add three dispatch arms in `ActionRouter::dispatch` right after `ActionId::MenuDismiss` (`:1618`):
   - `ActionId::MenuSubmenuOpen => DispatchOutcome::UiEffect(UiEffect::MenuSubmenuOpen),`
   - `ActionId::MenuLevelBack => DispatchOutcome::UiEffect(UiEffect::MenuLevelBack),`
   - `ActionId::MenuToggle => DispatchOutcome::UiEffect(UiEffect::MenuToggleSelected),`
4. Extend `router.rs::tests::ui_internal_actions_yield_effects` (`:3515-3542`) to assert all three outcomes.

### 1.6 `crates/taskboard-ui-slint/src/shell.rs`
1. Add private helper on `KeymapShell`:
   ```rust
   fn step_menu_back_if_submenu(&mut self, menu_len: usize) -> bool {
       if self.menu.task_group.is_some() {
           self.menu.task_group = None;
           self.menu.selected = self.menu.root_selected;
           self.menu.len = menu_len;
           true
       } else if self.menu.active_group.is_some() {
           self.menu.active_group = None;
           self.menu.selected = self.menu.root_selected;
           self.menu.len = menu_len;
           true
       } else {
           false
       }
   }
   ```
2. Update `UiEffect::MenuBack` (`:253-275`) to call `if !self.step_menu_back_if_submenu(menu_len)` before checking `self.undo_picker` / resetting `self.menu = MenuState::default()`.
3. Add `UiEffect::MenuLevelBack` arm:
   ```rust
   UiEffect::MenuLevelBack => {
       if self.menu.open {
           let _ = self.step_menu_back_if_submenu(menu_len);
       }
   }
   ```
4. Add `UiEffect::MenuSubmenuOpen | UiEffect::MenuToggleSelected` to the shell-invisible `=> {}` arm (`:461`).
5. Add unit test `menu_level_back_steps_back_from_submenu_and_noops_at_root` pinning `task_group` step-back, `active_group` step-back, `root_selected` restoration, root no-op (`menu.open` stays `true`, `selected` unchanged), and closed-menu no-op.

### 1.7 `crates/taskboard-ui-slint/src/adapter/effects.rs`
1. Extract private helper on `Adapter` (eliminating duplication between `MenuBack`'s submenu leg and `MenuLevelBack`):
   ```rust
   fn step_menu_level_back(&mut self, window: &AppWindow) {
       self.shell.apply(&UiEffect::MenuLevelBack, self.root_entries.len());
       self.menu_entries = self.root_entries.clone();
       self.menu_label_ids.clear();
       self.sync_menu_models(window);
       self.finish_mutation(window);
   }
   ```
2. Update `UiEffect::MenuBack` (`:182-215`): when `self.shell.menu.open`:
   - if `self.active_submenu().is_some()` -> `self.step_menu_level_back(window);`
   - else -> `self.apply_close_menu(window);`
   (Leave every non-menu modal arm in `MenuBack` at `:215-272` untouched.)
3. Add the three new arms in `apply_effect_inner` right next to `MenuBack`:
   ```rust
   UiEffect::MenuLevelBack => {
       if self.shell.menu.open && self.active_submenu().is_some() {
           self.step_menu_level_back(window);
       }
   }
   UiEffect::MenuSubmenuOpen => {
       if let Some(index) = self.shell.selected_entry()
           && let Some(sub) = self.menu_entries.get(index).and_then(|e| e.submenu)
       {
           self.activate_submenu(window, sub);
       }
   }
   UiEffect::MenuToggleSelected => {
       if self.shell.menu.open
           && self.shell.menu.task_group == Some(crate::menu::TaskMenuGroup::Labels)
           && let Some(index) = self.shell.selected_entry()
           && let Some(&label) = self.menu_label_ids.get(index)
       {
           self.toggle_menu_label(window, label);
       }
   }
   ```
   (Verify: `adapter/mod.rs:1646` `on_menu_level_back` keeps routing `UiEffect::MenuBack`.)

### 1.8 `crates/taskboard-ui-slint/src/flow_table_tests.rs`
1. Add `MenuSubmenuOpen`, `MenuLevelBack`, `MenuToggleSelected` to:
   - `enum EK` (`:188`)
   - `effect_key` (`:316`)
   - `all_effects` (`:1694`)
   - `dismiss_class` under `DismissClass::Survive` (`:3212` — none of the three dismiss tooltips or swap views when the menu is closed)
   - `walk_effects` (`:3391`)

### 1.9 `crates/taskboard-ui-slint/tests/inventory/snapshots/`
1. Regenerate the two `insta` snapshots:
   - `crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__registry.snap`
   - `crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`
   using:
   `INSTA_UPDATE=always scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test structural keymap_snapshots`
2. Inspect `git diff` of both `.snap` files by hand to confirm ONLY the 3 new `REGISTRY` rows and the expected `menu` context bindings across `standard`, `emacs`, and `vi` changed (zero unintended changes in `palette`, `focus-mode`, `undo-picker`, or any view context).

### 1.10 Journey suite (`crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs` + `tests/journey_suites.rs`)
1. Register `#[path = "journeys/action_menu_arrow_nav_journeys.rs"] mod action_menu_arrow_nav_journeys;` in `crates/taskboard-ui-slint/tests/journey_suites.rs` (alphabetical order, immediately after `action_roundup_and_walk_journeys`).
2. Write the 10 step-ID-named journey tests matching `.artifacts/plans/2026-12-14-action-menu-arrow-nav-ux-plan.md` §6 verbatim, exercising raw key strokes through `harness.stroke(parse(...).unwrap())` (never text assertions — typed state/model/command assertions only):
   - `us1_s1_right_opens_hamburger_submenu`
   - `us1_s2_right_and_preset_twins_open_card_context_submenus` (Standard `Right`, Vi `l` & `Right`, Emacs `Ctrl+f` & `Right` over `Labels ▸` and `Reminders ▸`)
   - `us2_s1_left_and_preset_twins_step_back_and_restore_cursor` (Standard `Left`, Vi `h` & `Left`, Emacs `Ctrl+b` & `Left`, verifying `menu_active_group == -1`, `menu_open == true`, and `menu_selected_index == parent_index`)
   - `us2_s2_left_at_root_is_noop_and_escape_still_closes` (all three presets: `Left` + Vi `h` + Emacs `Ctrl+b` at root leave `menu_open == true` and cursor unchanged with zero commands; `Escape` and Emacs `Ctrl+g` close)
   - `us3_s1_right_on_root_leaf_is_strict_noop` (including destructive `task.delete` row: zero commands, `menu_open == true`, `menu_active_group == -1`)
   - `us3_s2_right_on_labels_toggle_and_submenu_leaf_is_strict_noop` (both `Labels ▸` toggle row and `Reminders ▸` leaf row: zero commands, check state unchanged, submenu stays open)
   - `us4_s1_space_toggles_label_in_place_across_presets` (Standard, Emacs, Vi: `Space` dispatches `AssignLabel` / `UnassignLabel`, keeps menu and `Labels ▸` submenu open, flips `check_state` after `harness.engine.settle`)
   - `us4_s2_space_on_non_toggle_menu_rows_is_noop` (root parent row, root leaf row, and `Reminders ▸` leaf row: zero commands, page & cursor unchanged, menu stays open)
   - `us5_s1_kiosk_space_on_label_toggle_dispatches_nothing` (`UiSettings { kiosk: true, .. }` -> open `Labels ▸` -> `Space` -> zero commands, `menu_open == true`)
   - `us5_s2_palette_and_focus_mode_do_not_intercept_menu_arrows_or_space` (open Palette and FocusMode -> inject `Left`, `Right`, `Space`, and preset twins -> overlays stay open, zero menu actions/commands fired)

### 1.11 `docs/ux-surface-census.org`
1. Update the `app.menu` row (`:747`) with a concise dated note recording `#1789` (`MenuSubmenuOpen`, `MenuLevelBack`, `MenuToggle` in `ContextId::Menu`, preset twins, and `tests/journeys/action_menu_arrow_nav_journeys.rs`).
2. Update the M2b `task.label_toggle_menu` row (`:1405`) noting `Space` (`ActionId::MenuToggle`) as the in-place toggle twin alongside `Return`.

## 2. Golden, inventory, schema & mutation impact

- **Goldens**: **Zero pixel diffs expected.** `ui/compositions/action-menu.slint` is untouched; `action-menu-1.0-{600,1000,1500}.png` and `labels-submenu-1.0-1000.png` stay byte-identical.
- **Snapshots**: Exactly 2 `insta` snapshots updated (`structural__keymap_snapshots__registry.snap`, `structural__keymap_snapshots__resolved_preset_keymaps.snap`), hand-reviewed.
- **Inventories**: Zero edits needed in `seam_inventory.rs`, `modal_dismiss_reachability.rs`, `menu_key_scope_inventory.rs`, `widget_policy_inventory.rs`, `view_mount_inventory.rs`, `ui_purity_inventory.rs`; all expected green.
- **Schema / wire / `StateCommand` impact**: NONE (no merge hold).
- **`mutation-accepted.txt` impact**: NONE.

## 3. Commit structure & TDD discipline (2026-12-13 ruling)

- **No deliberately red commits on the branch.** Follow TDD locally:
  1. Write the unit tests (`keymap/mod.rs`, `router.rs`, `shell.rs`) and journey suite (`action_menu_arrow_nav_journeys.rs`) first, run targeted tests via `scripts/memory-gate.sh`, and record the red failure output.
  2. Implement the production changes (`actions.rs`, `menu.rs`, `keymap/presets.rs`, `router.rs`, `shell.rs`, `adapter/effects.rs`, `flow_table_tests.rs`), regenerate and hand-review the two `insta` snapshots, and update `docs/ux-surface-census.org`.
  3. Land tests + implementation + reviewed snapshots + census update together in one clean, self-contained green commit:
     `feat(ui): add Left/Right submenu navigation and Space label toggle in action menu (#1789)`
     with the TDD red-run evidence recorded in the commit body.
- Never use `--no-verify`. Every commit must build cleanly and pass pre-commit hooks on its own.

## 4. Verification gates

1. `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-action-menu-arrow-nav-ux-plan.md --gate --root /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-action-menu-arrow-nav; echo exit=$?` — must exit `0` (`0 MISSING, 0 AMBIGUOUS, 0 INVENTORY-MISS, 0 UNNOMINATED`).
2. `scripts/run-quality-gates.sh` (fmt, clippy `--workspace --all-targets -- -D warnings`, `cargo nextest run --workspace`, `cargo test --doc --workspace`, `cargo deny check`) — all green.
3. Verify zero golden diffs (`git diff --stat -- crates/taskboard-ui-slint/tests/goldens/` is empty).
4. **No local coverage trio** (operator ruling 2026-12-04: CI's Code Coverage job is the oracle).

## 5. Paste-ready Stage-2 and Stage-3 dispatch prompts

### Stage 2 (Implementer) prompt

```text
Work ONLY inside worktree `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-action-menu-arrow-nav` (branch `feat/ui-action-menu-arrow-nav`). Read `.artifacts/templates/stage-digests/implementer.md` first, then read BOTH plans:
- `.artifacts/plans/2026-12-14-action-menu-arrow-nav-ux-plan.md`
- `.artifacts/plans/2026-12-14-action-menu-arrow-nav-plan.md`

Implement `#1789` (action-menu Left/Right submenu navigation + Space toggle on `Labels ▸` rows) following §1–§4 of the Stage-1 plan strictly:
1. TDD locally first (no deliberately red commits per 2026-12-13 ruling — record the red-run evidence in the final commit body).
2. Implement `actions.rs` (`MenuSubmenuOpen`, `MenuLevelBack`, `MenuToggle` scoped strictly to `&[ContextId::Menu]`), `menu.rs` (`CENSUS`), `keymap/presets.rs` (shared `MENU_SUBMENU_ROWS` + Vi `h`/`l` + Emacs `Ctrl+b`/`Ctrl+f`), `keymap/mod.rs`, `router.rs`, `shell.rs`, `adapter/effects.rs`, `flow_table_tests.rs`, `docs/ux-surface-census.org`, and the 10 step-ID-named journey tests in `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs` (registered in `tests/journey_suites.rs`).
3. Regenerate ONLY the two keymap `insta` snapshots (`INSTA_UPDATE=always scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test structural keymap_snapshots`) and inspect their diff by hand. Confirm zero golden PNG diffs.
4. Run `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-action-menu-arrow-nav-ux-plan.md --gate --root /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-action-menu-arrow-nav; echo exit=$?` and confirm exit 0.

Long-command & gate discipline (verbatim):
- Every `cargo` command routes through `scripts/memory-gate.sh <cmd>` (targeted runs) or `scripts/run-quality-gates.sh` (full suite); never run bare `cargo`.
- Commands over ~3 minutes run in the background; no sleep-loop pollers. Commit all landed work before any wait.
- Never `--no-verify`. No push, no PR.
- Do NOT run the local coverage trio (`cargo llvm-cov`); CI's Code Coverage job is the oracle (operator ruling 2026-12-04).
- Gate on pre-commit hooks + flock-wrapped `scripts/run-quality-gates.sh` (fmt, clippy, nextest, doctest, deny).
- Out-of-scope defects become `backlog:` GitHub issues (search first); report issue numbers.

Report: commit SHA(s), `ux-coverage.sh --gate` output + exit code, snapshot diff summary, quality-gate results, and any backlog issues filed.
```

### Stage 3 (Reviewer) prompt

```text
Work ONLY inside worktree `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-action-menu-arrow-nav` (branch `feat/ui-action-menu-arrow-nav`). Read `.artifacts/templates/stage-digests/reviewer.md` first, then read:
- `.artifacts/plans/2026-12-14-action-menu-arrow-nav-ux-plan.md`
- `.artifacts/plans/2026-12-14-action-menu-arrow-nav-plan.md`

Review all commits since `origin/main` (`23a2b464`):
1. Verify every operator ruling on `#1789` (2026-12-13): `Left` at root = no-op; `Right` on non-parent rows (leaf & `Labels ▸` toggle) = strict no-op; `Left`/`Right` bound in all 3 presets + Vi `h`/`l` + Emacs `Ctrl+b`/`Ctrl+f`; `Space` toggles `Labels ▸` in place and no-ops on non-toggle rows + kiosk refusal; `Palette` & `FocusMode` unaffected.
2. Check for SonarCloud CPD duplication (especially `presets.rs` and `effects.rs`/`shell.rs`), no text assertions (AGENTS.md §5), `insta` snapshot diffs hand-verified, zero golden PNG diffs, and `docs/ux-surface-census.org` updated.
3. Re-run `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-action-menu-arrow-nav-ux-plan.md --gate --root /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-action-menu-arrow-nav; echo exit=$?` (must exit 0) and execute the UX walkthrough protocol (`docs/ux_planning.org`).
4. Fix any review findings cleanly (amend/fixup, no WIP commits, never `--no-verify`), then run `scripts/run-quality-gates.sh`.

Long-command & gate discipline (verbatim):
- Every `cargo` command routes through `scripts/memory-gate.sh <cmd>` or `scripts/run-quality-gates.sh`; never run bare `cargo`.
- Commands over ~3 minutes run in the background; no sleep-loop pollers. Commit all landed work before any wait.
- Never `--no-verify`. Do NOT run the local coverage trio (`cargo llvm-cov`); CI's Code Coverage job is the oracle (operator ruling 2026-12-04).
- Scope ends at PR-open (push + open PR ONLY if the dispatcher's Stage-3 message explicitly authorizes pushing/opening the PR; otherwise stop at local green handoff).
- Out-of-scope defects become `backlog:` GitHub issues (search first); report issue numbers.
```
