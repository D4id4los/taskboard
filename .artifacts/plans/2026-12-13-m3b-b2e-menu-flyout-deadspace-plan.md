# M3b-B2e Chunk Plan — Menu Fly-Out C-4(a) Root Dead Space (`#1254`)

- **Date**: 2026-12-13
- **Kind**: Stage 1 chunk plan (planning only; Stage 2 implements, Stage 3 reviews and opens the PR)
- **Issue**: `#1254` (stacked window-level overlay hosts have no cross-host stacking contract; M3b Stage B, chunk **B2e** / pair **P5**)
- **Branch**: `fix/ui-m3b-b2e-menu-flyout-deadspace`
- **Base**: `origin/main` @ `9c52dc5d` (post-B2a, post-B2b `686c2208`, post-B2c `f0679099`, post-B2d `adc14fe4`/`9c52dc5d`, post-B3/B3b)
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-m3b-b2e-menu-flyout-deadspace`
- **Master plan**: `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-plan.md` (§2 Stage B, chunk B2e)
- **UX journey plan**: `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` (R-1 = hybrid + C-4 = option (a), accepted by operator 2026-12-04; US-5, W-6 — the final two `MISSING` steps across the entire UX plan)
- **Precondition**: satisfied — operator ruled R-1 (hybrid) + C-4(a) on 2026-12-04, and `AnchoredOverlayHost`'s C-4(a) knob (`child-open` / `child-dismissed`) landed in B1. No operator input is required before Stage 2.

---

## 0. Verified facts (exact `file:line` anchors on `origin/main` @ `9c52dc5d`)

1. **`KeyboardState` menu globals and `AppWindow` callbacks**: `crates/taskboard-ui-slint/ui/app-window.slint`
   - `KeyboardState` (`:132–151`): `menu-open` (`:135`), `menu-selected-index` (`:136`), `menu-root-selected-index` (`:140`), `menu-active-group` (`:141`, `-1` at root, `>= 0` parent row's root-page index while any submenu is open), `menu-submenu-entries` (`:142`), `menu-entries` (`:143`), `menu-quick-bar` (`:146`), `menu-pointer-anchored` (`:149`), `menu-pointer-x` (`:150`), `menu-pointer-y` (`:151`).
   - Callbacks (`:2761, 2764, 2781–2782, 2785`): `menu-entry-invoked(int)`, `menu-dismiss-requested()`, `menu-submenu-entry-invoked(int)`, `menu-level-back()`, `menu-quick-bar-invoked(int)`.
2. **`menu-host` (`AnchoredOverlayHost`) mount**: `crates/taskboard-ui-slint/ui/app-window.slint:2148–2200`
   - Mounted directly one brace level inside `key-root := FocusScope` (`if (KeyboardState.menu-open): menu-host := AnchoredOverlayHost { ... }`, `:2148`). **Structural constraint**: `tests/inventory/menu_key_scope_inventory.rs:26–50` asserts `src.depth[menu_at] == src.depth[span.0]` — `menu-host` MUST NOT be wrapped in an extra `menu-unit := Rectangle`.
   - `open: true;` (`:2149`), `placement: OverlayPlacement.below;` (`:2160`), `panel-preferred-width: 320px * Theme.base-scale;` (`:2161`), `panel-max-width: Theme.dialog-max-width;` (`:2162`), `walk-stops: 1;` (`:2163`).
   - `init` + `changed panel-{x,y,width,height}` (`:2164–2174`) mirror the realized host panel rect into `MenuPanelFacts.{x,y,width,height}` (`ui/menu-facts.slint:8–19`).
   - `dismissed => root.menu-dismiss-requested();` (`:2175`) — outside click closes the whole two-tier menu clean (`src/adapter/seams/context.rs:25–30`: `UiEffect::CloseMenu`, pinned by `tests/journeys/core_session_and_menu_journeys.rs:765–772`).
   - Root `ActionMenu` child (`:2176–2199`): `host-managed-facts: true` (`:2177`), `active-group: KeyboardState.menu-active-group` (`:2192`), `compact: Responsive.current-breakpoint == Breakpoint.compact` (`:2193`), `level-back() => root.menu-level-back()` (`:2198`).
   - Currently omits `child-open` (defaults `false` at `ui/widgets/anchored-overlay.slint:223`) and `child-dismissed` (unwired no-op at `:226`).
3. **Fly-out `ActionMenu` sibling**: `crates/taskboard-ui-slint/ui/app-window.slint:2209–2230`
   - Declared directly after `menu-host` on `if (KeyboardState.menu-open && KeyboardState.menu-active-group >= 0 && Responsive.current-breakpoint != Breakpoint.compact): ActionMenu { ... }` (`:2209–2210`).
   - Underlay-free (`SharedUnderlay` — NOT a host and NOT converted to `ChildOverlayPanel` per master plan §2 B2e `:395–396` and UX plan §1 `:63–66`), `is-flyout: true` (`:2224`), `entries: KeyboardState.menu-submenu-entries` (`:2222`), `invoke-entry(index) => root.menu-submenu-entry-invoked(index)` (`:2225`), empty default `quick-bar` (`:2226`).
4. **Dual-group Rust fold (hamburger `active_group` AND card/multi/habit context `task_group` → single `KeyboardState.menu-active-group`)**:
   - `crates/taskboard-ui-slint/src/shell.rs:19–36`: `MenuState` holds two mutually exclusive fields: `active_group: Option<MenuGroup>` (`:29`, hamburger main menu groups) and `task_group: Option<TaskMenuGroup>` (`:33`, card/multi-card/habit context families: `Convert`, `Reminders`, `Timers`, `Entries`, `Labels` — `src/menu.rs:111–120`).
   - `crates/taskboard-ui-slint/src/adapter/sync.rs:165–189`: `Adapter::active_submenu(&self)` (`:183–189`) folds `(self.shell.menu.active_group, self.shell.menu.task_group)` into a single `Option<menu::Submenu>`, and `sync()` (`:169–177`) projects it onto the single Slint property `KeyboardState.menu-active-group` (`-1` when `None`, else the parent row's index in `self.root_entries`).
   - `crates/taskboard-ui-slint/src/adapter/mod.rs:1646–1649`: `window.on_menu_level_back` dispatches `UiEffect::MenuBack`.
   - `crates/taskboard-ui-slint/src/adapter/effects.rs:182–214` + `src/shell.rs:244–266`: `UiEffect::MenuBack` checks `self.active_submenu().is_some()` (clearing `task_group` first, else `active_group`), restores `selected = root_selected` and `menu_entries = root_entries`, syncs `menu-active-group = -1`, and keeps `menu-open = true`. At root level (`active_submenu().is_none()`), `MenuBack` funnels into `apply_close_menu(window)` (`effects.rs:199–214`) and closes the menu.
   - **Verified consequence**: one Slint expression `KeyboardState.menu-active-group >= 0 && Responsive.current-breakpoint != Breakpoint.compact` governs **both** hamburger submenus and card/multi/habit context submenus (including `Labels ▸`, `Reminders ▸`, `Timers ▸`, `Entries ▸`) identically.
5. **`AnchoredOverlayHost` hit-test stacking order**: `crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint:265–276, 318–373`
   - Inside `AnchoredOverlayHost`: `dismissal := TouchArea` (`:265–276`, full-window underlay) declares BEFORE `panel := Rectangle` (`:318–373`).
   - Inside `panel`: `deadspace := TouchArea` (`:345–351`, `width: 100%; height: 100%; clicked => { if (root.child-open) { root.child-dismissed(); } }`) declares BEFORE `helper := AnchoredOverlay` (`:355–365`) and `panel-col := VerticalLayout { @children }` (`:367–372`, containing `ActionMenu`).
   - Because Slint hit-tests later siblings first, every `TouchArea` inside `ActionMenu` (`MenuRow::row-touch`, `IconButton::touch`, compact `back-hit`) wins over `AnchoredOverlayHost::deadspace`, while any uncovered pixel inside `panel` falls directly through to `deadspace`.
   - `TouchArea:AnchoredOverlayHost::deadspace` is already exempted in `tests/journeys/focus_coverage.rs:152`.
6. **`ActionMenu` internals & post-`#1689` dead-space geometry (CRITICAL SUBTLE DISCOVERY)**:
   - `crates/taskboard-ui-slint/ui/compositions/action-menu.slint:59–381`:
     - Root `ActionMenu` inherits `Rectangle` (`:59`) with **no panel-wide `TouchArea` and no panel-wide `FocusScope`** (verified by `tests/inventory/widget_policy_inventory.rs:102–103`: the sole `FocusScope` + `TouchArea` in `action-menu.slint` is compact-only `back-row`/`back-hit` at `:238–247`).
     - **`quick-bar-row := HorizontalLayout`** (`:178–214`, mounted when `root.quick-bar.length > 0` — single-card and multi-card task context menus via `src/adapter/seams/context.rs:65, 147–162, 212–221, 261`): has `padding-left: Theme.space-2` (8 px), `padding-right: Theme.space-2` (8 px), `padding-top: Theme.space-2` (8 px), `spacing: Theme.space-1` (4 px), holding fixed `Theme.space-6` × `Theme.space-6` (24×24 px) `IconButton` children (`:198–212`). None of the padding, gaps, or trailing horizontal band right of the icon buttons has a `TouchArea` → **live exposed root-panel dead space reaching `AnchoredOverlayHost::deadspace`!** Specifically, `(MenuPanelFacts.x + MenuPanelFacts.width - 4.0, MenuPanelFacts.y + 4.0)` sits inside `quick-bar-row`'s 8×8 px top-right padding — strictly inside `panel`/`deadspace`, strictly above every `IconButton` (`y < panel.y + 8`) and strictly above `flick` and every `MenuRow` (`y < panel.y + 32`).
     - **`flick := Flickable`** (`:216–336`): `content := VerticalLayout { padding: 0; spacing: 0; }` (`:222–224`, full-bleed hit coverage landed in `#1689`, commits `d923eaa9` and `43b416a2`). Every `MenuRow` (`ui/widgets/menu-row.slint:109–139`) mounts `row-touch := TouchArea { width: 100%; height: 100%; enabled: true; }` (even on disabled rows so hover/tooltip works while `clicked` is a guarded no-op, pinned by `tests/probes/menu_shell_probe_tests.rs:445–532`).
     - **Consequence for barless menus**: on barless menus (`AppMenu` hamburger menu, habit/board/stack context menus where `quick-bar: []`), `#1689` eliminated all outer padding and inter-row spacing inside `flick`, so **every single pixel** of `panel` is covered by a full-bleed `MenuRow::row-touch` (`us1_s1_action_menu_full_bleed_hit_coverage`, `menu_shell_probe_tests.rs:481–503` proves `(mx + 1, my + 2)` invokes row 0!). Journey tests clicking root dead space MUST therefore open a task card context menu (Board and Today) carrying `quick-bar-row`, rather than assuming `(panel.x + 2, panel.y + 2)` on a barless hamburger menu hits `deadspace`.
7. **Compact breakpoint threshold**: `crates/taskboard-ui-slint/src/responsive.rs:21, 41–50`
   - `COMPACT_MAX_WIDTH = 720.0` (`:21`); `logical_px < 720.0` maps to `Breakpoint::Compact` (`:45–46`). Window sizes `1000×900` → `Breakpoint::Regular` (fly-out mode), `600×800` → `Breakpoint::Compact` (replace mode with `"Back"` row inside root panel).
8. **Existing inventories, UX coverage baseline, and goldens**:
   - `tests/inventory/overlay_host_stacking_inventory.rs`: `SWEPT_ORDER` (`:150–156`: `AnchoredOverlayHost` + root `ActionMenu` + fly-out `ActionMenu`), `SWEPT_NAMED_SITES` (`:196`: `"menu-host"`), `PAIR_TABLE` (`:461–468`: `("menu-host", "fly-out ActionMenu", "SharedUnderlay", ...)`), `ChildOverlayPanel {` count (`8` at `:724`).
   - `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` currently reports: `checks: 40, FOUND: 31, MISSING: 4, AMBIGUOUS: 0, BOUND: 5, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`. The ONLY 4 `MISSING` checks are `US-5/S1`, `US-5/S2`, and the 2 `stack.menu-flyout.parent-dead-space` matrix cells citing US-5.
   - `tests/journeys/golden_visuals.rs:2013–2028` (`action-menu-1.0-{600,1000,1500}.png`) and `:2038–2084` (`labels-submenu-1.0-1000.png`).

---

## 1. Scope & non-goals

**In scope (chunk B2e / pair P5)**:
- Wire `AnchoredOverlayHost`'s C-4(a) dead-space knob (`child-open` and `child-dismissed`) on `menu-host` in `crates/taskboard-ui-slint/ui/app-window.slint`, gated on `KeyboardState.menu-active-group >= 0 && Responsive.current-breakpoint != Breakpoint.compact` and routed to `root.menu-level-back()`.
- Update `PAIR_TABLE`'s `menu-host` / `fly-out ActionMenu` basis text and add a structural contract test in `crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs`.
- Add the two UX-nominated journey tests (`us5_s1_menu_root_deadspace_level_back` and `us5_s2_menu_root_deadspace_absorbs_at_root_level`) to `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`, driving `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate` to **0 MISSING** across the entire UX plan.
- Verify `action-menu-1.0-{600,1000,1500}.png` and `labels-submenu-1.0-1000.png` stay byte-identical.

**Non-goals**:
- No re-hosting of the fly-out `ActionMenu` into `ChildOverlayPanel` and no `menu-unit` wrapper around `menu-host` (`SharedUnderlay` stays; `menu_key_scope_inventory.rs:44–49` requires `menu-host` directly inside `key-root`).
- No change to `menu-host`'s `dismissed => root.menu-dismiss-requested()` outside-click full close (round-1 D6; `core_session_and_menu_journeys.rs:765–772`).
- No change to `ActionMenu`'s `#1689` full-bleed row layout (`padding: 0; spacing: 0`) or disabled `MenuRow` no-op semantics (`menu-row.slint:112–128`).
- No right-button handler on `AnchoredOverlayHost::deadspace` (already tracked in `#1902`).
- No horizontal right-side flip for pointer-anchored fly-outs near the left viewport edge (filed as `#1917`).
- No `settle_sibling_popovers` fix on `RowMenu` (`Shift+F10`) / context-menu openers (filed as `#1916`).
- No edits to `docs/widget_interactions.org` or `docs/ux-surface-census.org` (chunk B4 owns the finalized law doc).
- No Rust production code, schema, wire, `StateCommand`, `UiRequest`, `ActionId`, or `mutation-accepted.txt` changes.

---

## 2. Recorded design decisions

### D1 — `menu-host` C-4(a) knob wiring (`ui/app-window.slint:2148–2200`)
Add two bindings directly inside `menu-host := AnchoredOverlayHost` alongside `open` and `dismissed`:

```slint
        if (KeyboardState.menu-open): menu-host := AnchoredOverlayHost {
            open: true;
            // M3b B2e (pair P5, C-4(a) law, #1254): root-panel dead space
            // closes only the non-compact fly-out (level-back) while a
            // submenu is open, and absorbs silently at root level or in
            // compact replace mode (where no separate fly-out mounts).
            child-open: KeyboardState.menu-active-group >= 0
                && Responsive.current-breakpoint != Breakpoint.compact;
            ...
            dismissed => root.menu-dismiss-requested();
            child-dismissed => root.menu-level-back();
            ActionMenu { ... }
        }
```

Why `menu-host` stays un-wrapped and `dismissed` stays unchanged:
1. `menu_key_scope_inventory.rs:26–50` pins `menu-host :=` at `src.depth[span.0]` (exactly one brace level inside `key-root`); wrapping it in a `menu-unit` would violate that inventory for zero gain since the fly-out is already a `SharedUnderlay` sibling.
2. `dismissed => root.menu-dismiss-requested()` preserves the round-1 D6 contract (`core_session_and_menu_journeys.rs:765–772`: an outside click off both panels closes the entire two-tier menu in one click).

### D2 — Single `KeyboardState.menu-active-group >= 0` covers both hamburger and context submenus
`Adapter::active_submenu()` (`src/adapter/sync.rs:183–189`) folds both `shell.menu.active_group` (`MenuGroup`) and `shell.menu.task_group` (`TaskMenuGroup`, including `Labels ▸`, `Reminders ▸`, `Timers ▸`, `Entries ▸`, `Convert ▸`) into `KeyboardState.menu-active-group` (`sync.rs:169–177`), and `on_menu_level_back` → `UiEffect::MenuBack` (`effects.rs:182–198`, `shell.rs:251–258`) clears whichever is active and restores the root page cursor while keeping `menu-open = true`. Zero Rust production edits are required.

### D3 — Compact-mode gate matches the fly-out mount condition verbatim
`Responsive.current-breakpoint != Breakpoint.compact` matches the fly-out `ActionMenu`'s own mount gate (`app-window.slint:2209–2210`) term-for-term. In compact mode (`width < 720 px`), `ActionMenu` replaces `page` in-place with `submenu-entries` and mounts its explicit `"Back"` row (`action-menu.slint:98–99, 234–258`); no separate fly-out exists, so `child-open` evaluates to `false` and root dead-space clicks absorb silently.

### D4 — Complete hit-test & interaction matrix (verified end-to-end)

| Interaction on `menu-host` / `ActionMenu` | Path | Outcome |
|---|---|---|
| Left click on root panel dead space (`quick-bar-row` padding/gaps/empty band) with non-compact fly-out open (`Labels ▸`, `Reminders ▸`, etc.) | Falls through `ActionMenu` → hits `AnchoredOverlayHost::deadspace` (`child-open == true`) → `child-dismissed` → `menu-level-back()` | Closes ONLY the fly-out (`menu-active-group == -1`), root menu stays open (`menu-open == true`), root cursor restored on parent row, zero commands dispatched |
| Left click on root panel dead space at root level (`menu-active-group == -1`) | Hits `AnchoredOverlayHost::deadspace` (`child-open == false`) → absorbed no-op | Root menu stays open (`menu-open == true`, `menu-active-group == -1`), zero commands — never invokes `menu-level-back()` (which at root would close the menu) |
| Left click on root panel dead space in compact mode (`< 720 px`) with replaced submenu open (`menu-active-group >= 0`) | Hits `AnchoredOverlayHost::deadspace` (`child-open == false` via `!= Breakpoint.compact`) → absorbed no-op | Replaced submenu stays open (`menu-open == true`, `menu-active-group >= 0`), zero commands; `"Back"` row or Escape steps back |
| Left click on an enabled root `MenuRow` or quick-bar `IconButton` while fly-out is open | `panel-col` declares AFTER `deadspace` → hits `MenuRow::row-touch` / `IconButton::touch` first | Switches submenu or dispatches action normally (never intercepted by `deadspace`), on both card context and hamburger menus |
| Left click on a disabled root `MenuRow` while fly-out is open | Hits `MenuRow::row-touch` (`enabled: true`, `#1689`) → `if (root.enabled)` false → absorbed no-op | Hover/tooltip works; click is a no-op (disabled control, not dead space) |
| Left click on a fly-out `MenuRow` leaf | Fly-out `ActionMenu` declares AFTER `menu-host` → hits fly-out `MenuRow::row-touch` | `menu-submenu-entry-invoked(index)` acts (`Labels ▸` toggles in place keeping menu open; other leaves close and route) |
| Left/right click outside both panels | Hits `AnchoredOverlayHost::dismissal` → `dismissed` → `menu-dismiss-requested()` | Closes the whole two-tier menu clean (`menu-open == false`, round-1 D6 preserved) |
| `Escape` key | `MenuBack` ladder (`effects.rs:182–214`) | Escape 1 closes fly-out; Escape 2 closes root menu (unchanged) |

### D5 — Zero Rust production / schema / seam / mutation / golden delta
- **Rust production code**: zero edits (only `ui/app-window.slint` changes in production).
- **Schema / wire / `StateCommand` / `UiRequest` / `ActionId`**: zero delta.
- **`mutation-accepted.txt`**: zero delta.
- **Goldens**: zero pixel delta (`child-open` / `child-dismissed` are hit-routing bindings only; `action-menu-1.0-{600,1000,1500}.png` and `labels-submenu-1.0-1000.png` paint identically).

### D6 — Duplication hygiene (SonarCloud ≤3% gate)
- Use `fixture::golden_state_enriched_at(fixture::PINNED_NOW)` directly (already carries 4 live labels on board segment 1, zero duplicated label-seed helper).
- Factor compact helpers in `m3b_overlay_stacking_journeys.rs` (`menu_active_group`, `open_board_card_context_menu`, `root_deadspace_point`, `assert_menu_level_back_only`) rather than duplicating setup/assertion blocks across `us5_s1` and `us5_s2`.
- Reuse `overlay_host_stacking_inventory.rs`'s existing `key_root_span`, `block_after`, `blanked_ui`, and `blanked_rust` helpers.

---

## 3. Exact test, inventory, UX-coverage gate, and golden canary plan

### 3.1 `crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs`
1. **`SWEPT_ORDER` (`:108–185`), `SWEPT_NAMED_SITES` (`:190–199`), and `ChildOverlayPanel` count (`8` at `:724`)**: **unchanged** (`menu-host` and fly-out `ActionMenu` stay in place).
2. **`PAIR_TABLE` (`:461–468`)**: keep `("menu-host", "fly-out ActionMenu", "SharedUnderlay", ...)` and update its basis string to record the B2e C-4(a) dead-space knob (`menu-host` binds `child-open: KeyboardState.menu-active-group >= 0 && Responsive.current-breakpoint != Breakpoint.compact` and `child-dismissed => root.menu-level-back()` so root-panel dead space closes only the non-compact fly-out, while outside underlay clicks keep `menu-dismiss-requested()` full close).
3. **New structural test `the_menu_host_carries_the_c4_deadspace_knob_gated_off_in_compact_mode`**:
   - Scans `menu-host := AnchoredOverlayHost` inside `key_root_span(&src)`:
     - Asserts `child-open:` contains BOTH `KeyboardState.menu-active-group >= 0` AND `Responsive.current-breakpoint != Breakpoint.compact`.
     - Asserts `child-dismissed =>` routes `root.menu-level-back()`.
     - Asserts `dismissed => root.menu-dismiss-requested();` remains intact (round-1 D6 outside-click full close).
   - Scans the fly-out `ActionMenu` mount gate immediately after `menu-host` inside `key_root_span`:
     - Asserts the fly-out's `if (...)` gate carries the identical `KeyboardState.menu-active-group >= 0` and `Responsive.current-breakpoint != Breakpoint.compact` terms so the knob and fly-out mount condition cannot drift.
   - Scans `src/adapter/sync.rs` (`fn active_submenu` + `set_menu_active_group`) and `src/shell.rs` (`UiEffect::MenuBack =>`):
     - Asserts `active_submenu` folds BOTH `self.shell.menu.active_group` and `self.shell.menu.task_group` into `set_menu_active_group`, and `MenuBack` clears both `task_group` and `active_group` before falling through to close.

### 3.2 `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
Share small helpers (`menu_active_group`, `root_deadspace_point`, `open_board_card_context_menu`) using `crate::journeys_support::facts` and `fixture::golden_state_enriched_at(fixture::PINNED_NOW)`:
- `root_deadspace_point(harness)`: reads `facts(harness)` (`MenuPanelFacts.{x, y, width, height}`), asserts `width > 0.0 && height > 0.0` and `menu_quick_bar.row_count() > 0`, and returns `(x + width - 4.0, y + 4.0)` — strictly inside `quick-bar-row`'s 8×8 px top-right padding (above all 24×24 `IconButton`s and above `flick`), and asserts when a fly-out is open that `flyout_x + flyout_width <= x` (zero overlap with the root panel).

1. **`us5_s1_menu_root_deadspace_level_back`** (UX plan §4 US-5/S1, §6 W-6 — exact nomination):
   - **Board card context menu + `Labels ▸` fly-out (`TaskMenuGroup::Labels`, `1000×900`)**:
     - Seed `golden_state_enriched_at(fixture::PINNED_NOW)` with `task0.duedate = Some(local_midnight())` (so `task0` also appears on Today view without wall-clock flakiness). Switch to Board view and activate board segment `1` (the board carrying `stack_a`/`task0` and its 4 live labels).
     - Open card context menu at `(650.0, 200.0)` so `MenuPanelFacts.x ≈ 490` and the fly-out mounts cleanly to the left (`flyout_x + flyout_width <= panel_x`).
     - Click `"Labels"` → assert `menu_open`, `menu_active_group >= 0`, `flyout_width > 0.0`, `flyout_x + flyout_width <= panel_x`.
     - Click `root_deadspace_point(harness)` → assert `menu_active_group == -1`, `menu_open == true`, zero commands dispatched!
   - **Root-row hit-test order + fly-out leaf interaction + second submenu (`Reminders ▸`)**:
     - Click `"Reminders"` → assert `menu_active_group >= 0` (reminders index).
     - While `"Reminders"` fly-out is open, click `"Labels"` on the ROOT panel → assert `menu_active_group` switched to `"Labels"`'s index (proving root menu rows hit-test ABOVE `AnchoredOverlayHost::deadspace` and are never stolen by it).
     - Click a fly-out leaf (`"urgent"`) → assert `StateCommand::UnassignLabel` dispatches and menu stays open (fly-out rows still hit-test above `menu-host`).
     - Click `root_deadspace_point(harness)` again → assert `menu_active_group == -1`, `menu_open == true`, zero extra commands.
     - Click outside both panels `(10.0, 450.0)` → assert `!menu_open` (outside click still dismisses the whole menu).
   - **Today view context menu leg (covers UX plan §2 Today matrix cell)**:
     - Switch to `Today` view (`ActionId::NavFocusToday` or `NavPrevView`), invoke `today_row_context_requested(0, 0, 650.0, 200.0)`, open `"Reminders"` (or `"Labels"`), assert `menu_active_group >= 0` and `flyout_x + flyout_width <= panel_x`, click `root_deadspace_point(harness)` → assert `menu_active_group == -1`, `menu_open == true`, zero commands; close with Escape.
   - **Hamburger menu (`AppMenu`, `MenuGroup`) coexistence leg**:
     - Open hamburger menu (`ActionId::AppMenu`) at `1000×900`, click `"View & navigation"` → assert `menu_active_group >= 0` (proving `MenuGroup` drives the exact same `menu-active-group` bit `menu-host.child-open` reads) and `flyout_width > 0.0`.
     - Click another enabled root parent row (`"Board"`) while the fly-out is open → assert `menu_active_group` switched cleanly (barless `#1689` full-bleed root rows still hit-test normally above `deadspace`).
     - Click outside `(10.0, 450.0)` → assert `!menu_open` (round-1 D6 preserved).

2. **`us5_s2_menu_root_deadspace_absorbs_at_root_level`** (UX plan §4 US-5/S2, §6 W-6 — exact nomination):
   - **Root-level dead-space absorption (non-compact, `1000×900`, `menu-active-group == -1`)**:
     - Open Board card context menu at `(650.0, 200.0)` at root level (`menu_active_group == -1`).
     - Click `root_deadspace_point(harness)` → assert `menu_open == true` (absorbed silently — NEVER called `menu-level-back()`, which at root level closes the menu!), `menu_active_group == -1`, zero commands.
   - **Compact-mode gate (`600×800` → `Breakpoint::Compact`, `menu-active-group >= 0`)**:
     - Resize to `(600, 800)` (`< COMPACT_MAX_WIDTH = 720.0`), settle, and assert `Responsive.current_breakpoint == Breakpoint::Compact`.
     - Open Board card context menu at `(400.0, 200.0)`, click `"Labels"` → assert `menu_open == true` and `menu_active_group >= 0` (compact replace mode with `"Back"` row inside the panel, no separate fly-out).
     - Click `root_deadspace_point(harness)` → assert `menu_open == true` AND `menu_active_group >= 0` (the `!= Breakpoint.compact` gate keeps `child-open == false` so dead space absorbs silently instead of stepping back!).
     - Click `"Back"` (`click_by_label("Back")`) → assert `menu_open == true` and `menu_active_group == -1` (explicit Back row still steps back).
     - Press `Escape` → assert `!menu_open`.

### 3.3 UX journey plan coverage gate
- `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` requires **zero edits** — W-6 (`:448`) already nominates the exact two function names in `m3b_overlay_stacking_journeys.rs`.
- Run `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate` and verify exit code **0** with **40 checks: 35 FOUND, 5 BOUND, 0 MISSING, 0 AMBIGUOUS, 0 INVENTORY-MISS, 0 WAIVED, 0 UNNOMINATED** across the entire UX plan!

### 3.4 Existing suites & inventories expected zero delta
- `tests/inventory/menu_key_scope_inventory.rs` (`menu-host` stays one level inside `key-root`)
- `tests/inventory/widget_policy_inventory.rs` (zero new `key-pressed`/`TouchArea {`/`FocusScope {`/`visible:`)
- `tests/inventory/seam_inventory.rs` (zero new or removed Rust seams)
- `tests/journeys/focus_coverage.rs` (`ActionMenu` walk + `AnchoredOverlayHost::deadspace` exemption unchanged)
- `tests/journeys/core_session_and_menu_journeys.rs` (outside-click close, two-tier nav in regular/compact modes unchanged)
- `tests/journeys/m2b_tracking_pill_and_labels_journeys.rs` (`Labels ▸` toggle and step-back unchanged)
- `tests/journeys/reminders_menus_and_palette_journeys.rs` (wide/compact parent clicks unchanged)
- `tests/probes/menu_shell_probe_tests.rs` & `tests/probes/action_menu_bar_probe_tests.rs` (`#1689` full-bleed rows and quick-bar hit tests unchanged)

### 3.5 Golden canary verification (byte-identical, never re-baseline)
Run via `scripts/memory-gate.sh`:
- `the_action_menu_golden_holds` → `crates/taskboard-ui-slint/tests/goldens/action-menu-1.0-1000.png`
- `the_action_menu_goldens_hold_across_the_breakpoints` → `action-menu-1.0-600.png` and `action-menu-1.0-1500.png`
- `the_labels_submenu_golden_holds` (if named thus; run `-E 'test(action_menu_golden) | test(labels_submenu)'`) → `labels-submenu-1.0-1000.png`
Assert `git status` shows zero modifications under `crates/taskboard-ui-slint/tests/goldens/`. Any pixel diff is a defect — fix on the branch, never re-baseline.

---

## 4. Commit sequence (2026-12-13 no-deliberately-red-commit ruling)

1. **`docs(plan): M3b-B2e menu fly-out C-4(a) dead-space plan`** — this plan document only (landed by Stage 1; pre-commit hooks green).
2. **`fix(ui): M3b-B2e route menu-host root dead space to level-back (#1254)`** — ONE standalone GREEN implementation commit carrying:
   - `crates/taskboard-ui-slint/ui/app-window.slint` (`child-open` + `child-dismissed` on `menu-host`)
   - `crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs` (`PAIR_TABLE` basis + `the_menu_host_carries_the_c4_deadspace_knob_gated_off_in_compact_mode`)
   - `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs` (`us5_s1_menu_root_deadspace_level_back` + `us5_s2_menu_root_deadspace_absorbs_at_root_level`)
   - **TDD red-run evidence recorded in the commit body**: write the new journey tests and structural inventory test BEFORE editing `app-window.slint`, run targeted `nextest` to verify `us5_s1_menu_root_deadspace_level_back` fails (dead-space click absorbs while `child-open` defaults `false`, leaving `menu_active_group >= 0`) and `the_menu_host_carries_the_c4_deadspace_knob_gated_off_in_compact_mode` fails, record the exact failing assertions in the commit body, then apply the `app-window.slint` edit and commit everything green together — no deliberately red commit on the branch.

No fixup commits; amend/reword before PR open. No push or PR from Stage 2; Stage 3 reviews and opens the PR.

---

## 5. Out-of-scope defects & backlog issues

- **Filed during Stage 1 — `#1916`**: `backlog: RowMenu (Shift+F10) and context-menu openers do not run settle_sibling_popovers over mask-less popovers` (`interpret.rs:389–392` → `effects.rs:1206–1245` → `seams/context.rs:240–272` omit `settle_sibling_popovers(window, None)`, allowing `Shift+F10` on Today view to open `menu-host` over an armed mask-less `timer-setter` or `habits-pause` popover).
- **Filed during Stage 1 — `#1917`**: `backlog: ActionMenu fly-out always clamps left and overlaps the root panel when a pointer-anchored context menu opens near the left edge` (`app-window.slint:2214–2216` clamps left-only without a right-side flip fallback, visibly overlapping the root panel in `labels-submenu-1.0-1000.png`).
- **Already tracked (no duplicate opened)**:
  - `#1902`: `AnchoredOverlayHost::deadspace` / `ModalDialogHost::deadspace` has no right-button dismissal half (dead-space right-click absorbs).
  - `#1911`: modal-takeover openers other than `OpenMenu` do not close an open view-level `DropdownFacts` flyout.

---

## 6. Stage-2 & Stage-3 execution notes & review traps

### Long-command discipline (verbatim from `docs/agent_dispatch.org` §2 — non-negotiable)
- **No coverage trio outside CI** (operator ruling 2026-12-04): never run `cargo llvm-cov nextest` locally; CI's Code Coverage check is the oracle.
- **Every `cargo` invocation** (targeted tests, clippy, builds) routes through `scripts/memory-gate.sh <command>` — never bare `cargo`.
- **Full workspace gate** uses `scripts/run-quality-gates.sh cargo nextest run --workspace` (never `scripts/run-quality-gates.sh` with no arguments). If the flock is contended and no other useful work remains, commit all landed work, report `"gate deferred: lock held by <holder>"`, and end the stage cleanly rather than blocking until inactivity cutoff.
- **Commands expected over ~5 minutes** run backgrounded; commit all landed work before any wait.
- **No push / no PR from Stage 2**; Stage 3 ends at PR-open (dispatcher owns CI watch via `scripts/pr-watch.sh`, teardown, and at-merge closures). Never use `--no-verify`.

### Stage-2 execution checklist
1. Add the structural test + `PAIR_TABLE` update in `overlay_host_stacking_inventory.rs` and the two US-5 journeys (`us5_s1_menu_root_deadspace_level_back`, `us5_s2_menu_root_deadspace_absorbs_at_root_level`) in `m3b_overlay_stacking_journeys.rs` first; run targeted `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint -E 'test(us5_s1_menu_root_deadspace) | test(us5_s2_menu_root_deadspace) | test(the_menu_host_carries_the_c4_deadspace)'` to capture **red evidence** against the pre-B2e `menu-host`.
2. Add `child-open` and `child-dismissed` to `menu-host` in `crates/taskboard-ui-slint/ui/app-window.slint`.
3. Run targeted verification via `scripts/memory-gate.sh`:
   - `overlay_host_stacking_inventory`, `menu_key_scope_inventory`, `widget_policy_inventory`, `seam_inventory`
   - `m3b_overlay_stacking_journeys`, `core_session_and_menu_journeys`, `m2b_tracking_pill_and_labels_journeys`, `reminders_menus_and_palette_journeys`, `focus_coverage` (menu tests), `menu_shell_probe_tests`, `action_menu_bar_probe_tests`
   - Golden canaries: `the_action_menu_golden_holds`, `the_action_menu_goldens_hold_across_the_breakpoints`, and the `labels_submenu` golden test.
4. Run `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate` and verify exit 0 with **0 MISSING** (40 checks: 35 FOUND, 5 BOUND).
5. Commit the single green implementation commit (with red-run evidence in the commit body; pre-commit hooks must pass without `--no-verify`).
6. Run `scripts/run-quality-gates.sh cargo nextest run --workspace` (or defer cleanly per flock-deferral law if contended).

### Stage-3 review traps (chunk-specific focus)
- **(a) Compact-mode gate**: verify `menu-host.child-open` includes `&& Responsive.current-breakpoint != Breakpoint.compact`, and `us5_s2` actively exercises `Breakpoint::Compact` (`600×800`) with a submenu open so omitting the compact gate would make `us5_s2` fail.
- **(b) Root-level gate**: verify `us5_s2` clicks dead space at root level (`menu-active-group == -1`) and asserts `menu_open == true` (omitting `menu-active-group >= 0` would close the whole menu via `menu-level-back()`).
- **(c) Dual-group coverage**: verify both card-context submenus (`Labels ▸`, `Reminders ▸` via `task_group`) AND hamburger submenus (`MenuGroup` via `active_group`) are verified through the single `KeyboardState.menu-active-group` projection, and that root rows remain clickable above `deadspace` in both.
- **(d) No `menu-unit` wrapper / no fly-out re-hosting**: verify `menu_key_scope_inventory.rs` stays green (`menu-host` one level inside `key-root`) and `dismissed => root.menu-dismiss-requested()` is untouched (outside click closes the whole two-tier menu).
- **(e) Zero golden drift**: `git diff --stat origin/main -- crates/taskboard-ui-slint/tests/goldens/` must be empty, and `action-menu-1.0-{600,1000,1500}.png` + `labels-submenu-1.0-1000.png` green.
- **(f) UX gate & walkthrough feel judgment**: re-run `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate` (must exit 0 with 0 MISSING) and execute the Stage-3 walkthrough protocol for US-5 (per UX plan §3 US-5 / §8, judge the feel of root dead-space level-back; a MAJOR feel finding routes back to the operator rather than being improvised away).
- **(g) SonarCloud duplication ≤3%**: check `m3b_overlay_stacking_journeys.rs` helpers for clean deduplication (no copy-pasted setup/assertion blocks).

---

## 7. Risks & operator-input verdict

- **Risk 1 — Post-`#1689` dead-space reality on barless menus**: `#1689` made barless `ActionMenu` (hamburger menu) 100% full-bleed rows (`padding: 0; spacing: 0`, `MenuRow::row-touch` `enabled: true`), so only menus with `quick-bar-row` (task card single/multi context menus) expose clickable root-panel dead space today. Mitigated by §3.2 explicitly targeting `quick-bar-row`'s 8×8 px top-right padding on Board/Today card context menus (where `Labels ▸` and `Reminders ▸` live) while verifying hamburger `MenuGroup` coexistence separately.
- **Risk 2 — Fly-out overlap when context menu opens near the left edge (`#1917`)**: opening a card context menu at `x < 400` causes the left-clamped fly-out to overlap the root panel's left half. Mitigated in `us5_s1`/`us5_s2` by opening the context menu at `x = 650.0` (in `1000×900`) and asserting `flyout_x + flyout_width <= panel_x` as a precondition.
- **Risk 3 — P5 perceivable feel delta**: UX plan §3 US-5 / §8 notes that root dead space changing from absorb → level-back is the one deliberate perceivable delta in M3b Stage B; Stage 3's walkthrough judges the feel, and any MAJOR finding routes back to the operator.
- **Operator input required before Stage 2**: **NONE.** All rulings (R-1 hybrid, C-4(a), no-red-commit discipline) are settled.
