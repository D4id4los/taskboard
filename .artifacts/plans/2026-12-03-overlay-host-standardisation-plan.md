# Overlay-Host Standardisation (`#1406`) — Stage 1 Plan

- **Date**: 2026-12-03
- **Kind**: Stage 1 implementation plan (planning only; Stage 2 implements)
- **Issue**: `#1406` (*overlay-host shape decisions the `#1350` backdrop migrations need*)
- **Branch**: `refactor/ui-overlay-host-standardisation`
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-ui-overlay-host-standardisation`
- **Base**: `origin/main` @ `bc28285e`
- **Operator ruling**: Standardise the two remaining `#1406` host-shape decisions (`panel-max-width` on `AnchoredOverlayHost` + `on-anchor` placement arm) and migrate both remaining hand-rolled backdrops (`menu-backdrop` and the habit-pause four-strip band) onto `AnchoredOverlayHost` so `#1406` can close. (*"I am trying to move the UI code away from hand-rolling everything ad-hoc."*)
- **Feasibility verdict**: **FEASIBLE — pixel-identical and behavior-preserving** (see §3).
- **UX journey plan**: **Not required** under `AGENTS.md` §7 / `docs/ux_planning.org` §1 — refactor-only, visually inert, zero new or changed user-visible capabilities (see §4 for nominated verification journeys and byte-identical golden list).
- **Stage 1 verification note**: Per the Stage 1 CPU constraint, no `cargo` commands were executed during planning. Every source fact below is directly verified by file read; the three Slint 1.18.1 compile/layout behaviors that require execution are explicitly marked **UNVERIFIED** for Stage 2 to pin first in TDD Step 1.

---

## 0. Status of `#1406`'s Three Shape Decisions

| # | Decision | Status on `origin/main` (`bc28285e`) | Disposition in this plan |
|---|---|---|---|
| 1 | Scrim toggle (`scrim: bool`) on `ModalDialogHost` | **DONE** — `scrim: bool = true` landed in PR `#1778` (`UndoBranchPicker` migrated with `scrim: false`); open PR `#1795` migrates `FocusOverlay` onto `ModalDialogHost { scrim: true }` (`Refs #1406`). | Out of scope (already shipped / in flight on PR `#1795`). |
| 2 | `panel-max-width` knob on `AnchoredOverlayHost` + `menu-backdrop` migration | **NOT DONE** — `AnchoredOverlayHost` has no cap term; `menu-backdrop` + root `ActionMenu` still hand-roll backdrop and geometry in `app-window.slint`. | **In scope** (§2.1, §2.2). |
| 3 | `on-anchor` placement on `AnchoredOverlayHost` + habit-pause four-strip migration | **NOT DONE** — `OverlayPlacement` only has `auto`, `below`, `above`; the habit-pause band is still four hand-rolled `TouchArea` strips in `app-window.slint`. | **In scope** (§2.3). |

---

## 1. Verified Facts (Exact `file:line` Anchors)

All paths below are relative to `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-ui-overlay-host-standardisation/`.

### 1.1 `AnchoredOverlay` & `AnchoredOverlayHost` (`crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint`)

- **Placement enum** (`:73-77`):
  ```slint
  export enum OverlayPlacement {
      auto,
      below,
      above,
  }
  ```
- **Pure geometry calculator `AnchoredOverlay`** (`:94-128`):
  - `below-y` (`:112`): `self.anchor-y + self.anchor-height + Theme.space-1`
  - `below-fits` (`:113-114`): `self.below-y + self.overlay-height <= self.viewport-floor`
  - `flipped` (`:115-116`): `self.placement == OverlayPlacement.above || (self.placement == OverlayPlacement.auto && !self.below-fits)`
  - `computed-y` (`:118-123`): `max(Theme.space-2, min(self.flipped ? self.anchor-y - self.overlay-height - Theme.space-1 : self.below-y, self.viewport-floor - self.overlay-height - Theme.space-2))`
  - `computed-x` (`:124-127`): `max(Theme.space-2, min(self.anchor-x, self.viewport-width - self.overlay-width - Theme.space-2))`
- **Host `AnchoredOverlayHost`** (`:130-247`):
  - Root fills the window (`width: 100%; height: 100%;`, `:133-134`).
  - Current width input (`:147`): `in property <length> panel-preferred-width: Theme.menu-min-width;` — **no upper cap property**.
  - `MaskWalkFacts` arming (`:163-180`): on `init` and `changed open`, writes `MaskWalkFacts.extent = root.walk-stops; MaskWalkFacts.cursor = 0;` when `root.open`; on `changed watch-mask-nonce`, clamps `MaskWalkFacts.cursor` if `MaskWalkFacts.armed`.
  - Observation seams (`:184-190`): `panel-x`, `panel-y`, `panel-width`, `panel-height`, `flipped`, `mask-extent`, `mask-cursor`.
  - Dismissal underlay (`:194-205`): full-window `dismissal := TouchArea { width: 100%; height: 100%; enabled: root.open; clicked => root.dismissed(); pointer-event(event) => right-down -> root.dismissed(); }`.
  - Panel (`:207-246`):
    - Position (`:209-210`): `x: helper.computed-x; y: helper.computed-y;`
    - **Current width law** (`:214-215`):
      ```slint
      width: min(root.viewport-width - 2 * Theme.space-2,
                 max(root.panel-preferred-width, panel-col.preferred-width));
      ```
    - Height (`:216`): `height: panel-col.preferred-height;`
    - Absorbing dead-space `TouchArea` (`:221-224`): unconditional `TouchArea { width: 100%; height: 100%; }` declared before `panel-col`.
    - Geometry helper (`:228-238`): `helper := AnchoredOverlay { ... }`.
    - Body container (`:240-245`): `panel-col := VerticalLayout { width: 100%; height: 100%; @children }`.

### 1.2 Theme Tokens (`crates/taskboard-ui-slint/ui/theme.slint`)

- `layout-severing-max-width` (`:105`): `99999px` (existing effectively-unbounded length token; passes token lint without bare `px` outside `theme.slint`).
- `dialog-max-width` (`:182`): `560px * base-scale`.
- `menu-min-width` (`:183`): `200px * base-scale`; `menu-max-width` (`:184`): `360px * base-scale`.
- `panel-width` (`:192`): `420px * base-scale`; `panel-width-narrow` (`:193`): `300px * base-scale`; `panel-width-slim` (`:194`): `280px * base-scale`.

### 1.3 Action Menu & `menu-backdrop` (`app-window.slint`, `action-menu.slint`, `toolbar.slint`, `menu-facts.slint`)

- **`menu-backdrop`** (`crates/taskboard-ui-slint/ui/app-window.slint:1797-1810`):
  - `if (KeyboardState.menu-open): menu-backdrop := TouchArea { width: 100%; height: 100%; init => TooltipState.unhover(); clicked => root.menu-dismiss-requested(); pointer-event(right-down) => root.menu-dismiss-requested(); }`.
- **Root `ActionMenu`** (`crates/taskboard-ui-slint/ui/app-window.slint:1815-1859`):
  - `init => TooltipState.unhover();` (`:1816`).
  - **Width law** (`:1824-1826`):
    ```slint
    width: min(root.width - 2 * Theme.space-2,
               max(320px * Theme.base-scale,
                   min(self.preferred-width, Theme.dialog-max-width)));
    ```
  - **`x` law** (`:1829-1833`): pointer-centered (`KeyboardState.menu-pointer-x - self.width / 2`) or right-aligned under the hamburger (`toolbar.menu-anchor-x + toolbar.menu-anchor-width - self.width`), clamped to `[Theme.space-2, root.width - self.width - Theme.space-2]`. Note that `Toolbar` has `padding-right: Theme.space-4` (`toolbar.slint:49`), so at `1000px` wide the hamburger's right edge is `984px` (`16px` inset, NOT `8px`).
  - **`y` law** (`:1834-1838`): `menu-pointer-y + Theme.space-1` or `toolbar.menu-anchor-y + toolbar.menu-anchor-height + Theme.space-1`, clamped to `[Theme.space-2, status.y - self.height - Theme.space-1]` (never flips above).
  - **`available-height`** (`:1842-1846`): `max(0px, status.y - anchor_bottom - Theme.space-1 - 2 * Theme.space-2)` — guarantees `below-y + height <= status.y - 2 * Theme.space-2` whenever the anchor sits above `status.y - space-1 - 2*space-2`.
- **Submenu flyout `ActionMenu`** (`crates/taskboard-ui-slint/ui/app-window.slint:1868-1889`):
  - Mounted when `KeyboardState.menu-open && KeyboardState.menu-active-group >= 0 && Responsive.current-breakpoint != Breakpoint.compact` with `is-flyout: true`.
  - Anchored to the LEFT of `MenuPanelFacts.x` (`MenuPanelFacts.x - Theme.space-1 - self.width`), sharing the root menu's dismissal backdrop (no backdrop of its own).
- **`ActionMenu` internals** (`crates/taskboard-ui-slint/ui/compositions/action-menu.slint`):
  - `:108`: `height: min(self.preferred-height, self.available-height);`.
  - `:112-134`: `mirror-facts()` writes `MenuPanelFacts.{x,y,width,height}` from `self.{x,y,width,height}` (or `flyout-*` when `is-flyout`). **Critical trap**: inside `AnchoredOverlayHost`'s `panel-col`, `ActionMenu`'s local `self.x`/`self.y` are `(0, 0)` — not window coordinates (the same trap documented on `flyout-host` at `app-window.slint:1743-1745`).
- **Rust dismissal & focus wiring**:
  - `crates/taskboard-ui-slint/src/adapter/seams/context.rs:21-29`: `install_menu_dismiss_seam` (`window.on_menu_dismiss_requested`).
  - `crates/taskboard-ui-slint/src/adapter/sync.rs:1489-1515`: `open_focus_site` reports `FocusSeam::ActionMenu`; `mask_armed` explicitly excludes `ActionMenu` (it owns its row-walk grammar).

### 1.4 Habit-Pause Four-Strip Band (`app-window.slint`, `habits.slint`, `menu-facts.slint`, `src/`)

- **Live inline editor** (`crates/taskboard-ui-slint/ui/compositions/habits.slint:354-394`):
  - Mounted inline inside `HabitsSection`'s `VerticalLayout` (`if (!root.collapsed && root.editing-enabled && root.pause-open): VerticalLayout`): pushes habit rows down and clips inside `TodayView`'s `Flickable`.
  - `AnchorMirror` (`:360-371`) mirrors `pause-editor.absolute-position.{x,y}` and `pause-editor.{width,height}` into `HabitPauseFacts.anchor-{x,y,width,height}` (`crates/taskboard-ui-slint/ui/menu-facts.slint:82-87`).
  - `pause-editor := HorizontalLayout` (`:372-393`) holds `pause-field := TippedField`, a check `IconButton`, and a cancel `IconButton`.
- **Four-strip light-dismiss band** (`crates/taskboard-ui-slint/ui/app-window.slint:1232-1291`):
  - Four `if (root.habits-pause-open): TouchArea` blocks positioned at the window's overlay layer (above `TodayView`, before `habits-quota-open` at `:1292`):
    - Above (`:1241-1252`): `x: 0; y: 0; width: root.width; height: max(0, HabitPauseFacts.anchor-y);`
    - Below (`:1253-1265`): `x: 0; y: anchor-y + anchor-height; width: root.width; height: max(0, root.height - self.y);`
    - Left (`:1266-1278`): `x: 0; y: anchor-y; width: max(0, anchor-x); height: anchor-height;`
    - Right (`:1279-1291`): `x: anchor-x + anchor-width; y: anchor-y; width: max(0, root.width - self.x); height: anchor-height;`
  - Each strip invokes `root.habits-pause-cancelled()` on left `PointerEventKind.down`.
- **Rust dismissal & focus wiring**:
  - `crates/taskboard-ui-slint/src/adapter/seams/habit.rs:166-222`: `on_habits_pause_asked`, `on_habits_pause_until_picked`, `on_habits_pause_cancelled` (`a.disarm_habit_pause(&window)`).
  - `crates/taskboard-ui-slint/src/adapter/sync.rs:695-698`: doorway Escape intercept (`keyscope::habit_pause_dismisses(window.get_habits_pause_open(), stroke)`) calling `self.disarm_habit_pause(window)` (`:752-757`).
  - `crates/taskboard-ui-slint/src/adapter/refresh.rs:1125-1126`: pushes `habits_pause_open` and `habits_pause_mountable`.
  - `crates/taskboard-ui-slint/src/adapter/sync.rs:1501-1515`: `mask_armed` is `false` for habit-pause (not a masked modal).

### 1.5 Inventories Currently Counting These Sites

- `crates/taskboard-ui-slint/tests/inventory/widget_policy_inventory.rs:93`: `("app-window.slint", "TouchArea {", 7)` — verified live sites in `app-window.slint`:
  - `:1241, :1253, :1266, :1279` (4 habit-pause strips)
  - `:1730` (1 board-color swatch inside `board-color-host`)
  - `:1797` (1 `menu-backdrop`)
  - `:2212` (1 `focus-overlay-backdrop`, retired in open PR `#1795`)
- `crates/taskboard-ui-slint/tests/inventory/widget_policy_inventory.rs:95`: `("app-window.slint", "visible:", 18)` (none of the migrated sites use `visible:`).
- `crates/taskboard-ui-slint/tests/journeys/focus_coverage.rs`:
  - `:126`: `"TouchArea:AppWindow::menu-backdrop"` in `EXEMPT`.
  - `:1167`: `assert_modal_scan` matches backdrop exemptions by `hit.ends_with("-backdrop") || hit.ends_with("::dismissal")`.
  - `:1737`: `menu_has_no_pointer_only_controls` asserts `&["TouchArea:AppWindow::menu-backdrop"]`.
- `view_mount_inventory.rs`, `seam_inventory.rs`, `modal_dismiss_reachability.rs`, `severing_census.rs`, `ui_purity_inventory.rs`: verified unaffected (details in §6).

---

## 2. Design

### 2.1 `panel-max-width` Knob on `AnchoredOverlayHost`

In `crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint`:

1. Add property on `AnchoredOverlayHost` (matching `panel-preferred-width` naming at `:147`):
   ```slint
   // Optional upper cap on the content-lifted panel width (#1406):
   // bounds `panel-col.preferred-width` inside `max(panel-preferred-width, …)`.
   // Default `Theme.layout-severing-max-width` (effectively unbounded) so
   // every existing consumer stays bit-identical.
   in property <length> panel-max-width: Theme.layout-severing-max-width;
   ```
2. Update the panel width formula (for beside-anchor modes; see §2.3 for `on-anchor`):
   ```slint
   width: min(root.viewport-width - 2 * Theme.space-2,
              max(root.panel-preferred-width,
                  min(panel-col.preferred-width, root.panel-max-width)));
   ```
3. **Precedence & backward compatibility**:
   - Default `panel-max-width == Theme.layout-severing-max-width` (`99999px`) ⇒ `min(panel-col.preferred-width, 99999px) == panel-col.preferred-width` ⇒ mathematically identical to the previous formula for all 8 existing `AnchoredOverlayHost` consumers and every existing probe.
   - Outer `viewport-width - 2 * Theme.space-2` still always wins on narrow windows (e.g., `320px` window → `304px` panel).
   - Inside `max(panel-preferred-width, min(panel-col.preferred-width, panel-max-width))`, `panel-preferred-width` acts as the floor and `panel-max-width` caps content growth — matching `ActionMenu`'s exact width law (`app-window.slint:1824-1826`) term-for-term.
   - Uses `Theme.layout-severing-max-width` (no bare `px` literal; passes `scripts/check_slint_tokens.py`).

### 2.2 Migrating `menu-backdrop` + Root `ActionMenu` onto `AnchoredOverlayHost`

1. **`ActionMenu` facts-mirror guard** (`crates/taskboard-ui-slint/ui/compositions/action-menu.slint`):
   - Add `in property <bool> host-managed-facts: false;` (default `false` so `is-flyout: true` and standalone `menu_shell_probe.slint:286` keep mirroring unchanged).
   - Guard `mirror-facts()` (`:122-134`):
     ```slint
     public function mirror-facts() {
         if (root.host-managed-facts) {
             return;
         }
         ...
     }
     ```
   - This prevents `ActionMenu`'s host-local `self.x = 0px, self.y = 0px` inside `AnchoredOverlayHost.panel-col` from clobbering `MenuPanelFacts.{x,y}` (which both the submenu flyout and the menu journeys read).

2. **Replace `menu-backdrop` + root `ActionMenu` in `crates/taskboard-ui-slint/ui/app-window.slint:1797-1859`**:
   ```slint
   if (KeyboardState.menu-open): menu-host := AnchoredOverlayHost {
       open: true;
       anchor-x: KeyboardState.menu-pointer-anchored
           ? KeyboardState.menu-pointer-x - self.panel-width / 2
           : toolbar.menu-anchor-x + toolbar.menu-anchor-width - self.panel-width;
       anchor-y: KeyboardState.menu-pointer-anchored
           ? KeyboardState.menu-pointer-y
           : toolbar.menu-anchor-y;
       anchor-width: KeyboardState.menu-pointer-anchored ? 0 : toolbar.menu-anchor-width;
       anchor-height: KeyboardState.menu-pointer-anchored ? 0 : toolbar.menu-anchor-height;
       viewport-width: root.width;
       viewport-floor: status.y;
       placement: OverlayPlacement.below;
       panel-preferred-width: 320px * Theme.base-scale;
       panel-max-width: Theme.dialog-max-width;
       walk-stops: 1;
       init => {
           TooltipState.unhover();
           MenuPanelFacts.x = self.panel-x;
           MenuPanelFacts.y = self.panel-y;
           MenuPanelFacts.width = self.panel-width;
           MenuPanelFacts.height = self.panel-height;
       }
       changed panel-x => { MenuPanelFacts.x = self.panel-x; }
       changed panel-y => { MenuPanelFacts.y = self.panel-y; }
       changed panel-width => { MenuPanelFacts.width = self.panel-width; }
       changed panel-height => { MenuPanelFacts.height = self.panel-height; }
       dismissed => root.menu-dismiss-requested();
       ActionMenu {
           host-managed-facts: true;
           available-height: max(0px,
               status.y - (KeyboardState.menu-pointer-anchored
                           ? KeyboardState.menu-pointer-y
                           : toolbar.menu-anchor-y + toolbar.menu-anchor-height)
                   - Theme.space-1 - 2 * Theme.space-2);
           entries: KeyboardState.menu-entries;
           submenu-entries: KeyboardState.menu-submenu-entries;
           quick-bar: KeyboardState.menu-quick-bar;
           selected-index: KeyboardState.menu-selected-index;
           root-selected-index: KeyboardState.menu-root-selected-index;
           active-group: KeyboardState.menu-active-group;
           compact: Responsive.current-breakpoint == Breakpoint.compact;
           invoke-entry(index) => root.menu-entry-invoked(index);
           invoke-submenu-entry(index) => root.menu-submenu-entry-invoked(index);
           invoke-quick-bar(index) => root.menu-quick-bar-invoked(index);
           level-back() => root.menu-level-back();
       }
   }
   ```
   *(Note: use bare `0` — not `0px` — in `anchor-width`/`anchor-height` so `scripts/check_slint_tokens.py` rule 3 stays clean; `available-height` already contains `Theme.space-1` so `0px` passes as today.)*

3. **Geometry equivalence proof**:
   - **Width**: `min(root.width - 2*space-2, max(320px * base-scale, min(panel-col.preferred-width, Theme.dialog-max-width)))` — byte-identical to `:1824-1826`.
   - **`x`**: `panel-width` depends only on `viewport-width`, `panel-preferred-width`, `panel-max-width`, and `panel-col.preferred-width` (no dependence on `anchor-x`, so no cycle). With `anchor-x = toolbar.menu-anchor-x + toolbar.menu-anchor-width - self.panel-width`, at `width = 1000` (`scale = 1.0`) `anchor-x = 984 - W`, and `helper.computed-x = max(8, min(984 - W, 992 - W)) = max(8, 984 - W)` — exact pixel match with `:1829-1833` at every breakpoint (`320`, `600`, `1000`, `1500`) and for pointer-centered context menus (`menu-pointer-x - W / 2`).
   - **`y`**: `placement: OverlayPlacement.below` sets `flipped = false`, giving `below-y = anchor-y + anchor-height + Theme.space-1`. Because `ActionMenu.available-height = status.y - anchor_bottom - space-1 - 2*space-2`, `below-y + height <= status.y - 2*space-2 < status.y - space-2`, so the bottom clamp never triggers for any hamburger menu or normal context menu (0px delta). Only an extreme context-menu right-click within `space-2` of `status.y` gains the `space-2` (8px) standard margin instead of `space-1` (4px).
   - **Submenu flyout (`:1868-1889`)**: Remains a sibling `ActionMenu { is-flyout: true }` mounted **immediately after `menu-host`**. It MUST NOT mount a second `AnchoredOverlayHost`: a second host would paint a second full-window dismissal `TouchArea` *above* `menu-host`, stealing clicks on the root menu panel. As a later sibling after `menu-host`, hit-testing order is identical to today: flyout → root `ActionMenu` → `menu-host`'s `dismissal` underlay.

### 2.3 `OverlayPlacement.on-anchor` & Habit-Pause Four-Strip Migration

1. **Extend `OverlayPlacement`** (`crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint:73-77`):
   ```slint
   // The placement mode: `auto` applies below-then-flip; `below`/`above`
   // pin one side beside the anchor; `on-anchor` places over the live
   // anchor rect with a four-strip light-dismiss ring around it so fields
   // inside the anchor absorb their own clicks (#1406).
   export enum OverlayPlacement {
       auto,
       below,
       above,
       on-anchor,
   }
   ```

2. **Pure geometry calculator `AnchoredOverlay`** (`anchored-overlay.slint:115-128`):
   - `flipped`: unchanged (`false` for `on-anchor`).
   - `computed-x`: `self.placement == OverlayPlacement.on-anchor ? self.anchor-x : <existing beside-anchor clamp>`.
   - `computed-y`: `self.placement == OverlayPlacement.on-anchor ? self.anchor-y : <existing beside-anchor clamp>`.
   - Why unclamped to `Theme.space-2` for `on-anchor`: the cutout MUST match the live anchor rect `(anchor-x, anchor-y, anchor-width, anchor-height)` verbatim (even if the scrolled inline editor is near a viewport edge), otherwise the cutout would misalign with the live fields underneath.

3. **Private `DismissStrip` helper** in `anchored-overlay.slint`:
   ```slint
   component DismissStrip inherits Rectangle {
       in property <bool> enabled: true;
       callback dismissed();
       dismissal := TouchArea {
           width: 100%;
           height: 100%;
           enabled: root.enabled;
           pointer-event(event) => {
               if (event.kind == PointerEventKind.down
                       && (event.button == PointerEventButton.left
                           || event.button == PointerEventButton.right)) {
                   root.dismissed();
               }
           }
       }
   }
   ```
   - **Why a private `DismissStrip` with inner `dismissal := TouchArea`**:
     1. Deduplicates the `pointer-event` handler across all four strips.
     2. Fires on `PointerEventKind.down` for left (matching the existing habit-pause press-time cancel, `us4_s2_outside_click_cancels_clean`) AND right (matching `AnchoredOverlayHost`'s r4 D2 right-click dismissal parity), without binding `clicked` (so a press+release can never double-fire).
     3. Gives all four strips ONE qualified element id (`TouchArea:DismissStrip::dismissal`) whose `::dismissal` suffix automatically matches `focus_coverage.rs:1167`'s modal-backdrop filter.

4. **Light-dismiss ring & non-absorbing `panel` in `AnchoredOverlayHost`** (`anchored-overlay.slint:192-246`):
   - **Beside-anchor modes (`root.placement != OverlayPlacement.on-anchor`)**:
     - Full-window `if (root.placement != OverlayPlacement.on-anchor): dismissal := TouchArea { ... }` (exact same element id `"TouchArea:AnchoredOverlayHost::dismissal"` as today).
     - `panel` keeps its `if (root.placement != OverlayPlacement.on-anchor): TouchArea { width: 100%; height: 100%; }` dead-space absorber and beside-anchor width/height laws.
   - **`on-anchor` mode (`root.placement == OverlayPlacement.on-anchor`)**:
     - Full-window `dismissal` is **not mounted**; `panel`'s absorbing `TouchArea` is **not mounted**.
     - Four `DismissStrip` elements mount under `if (root.placement == OverlayPlacement.on-anchor && root.open)` framing the exact complement of `(anchor-x, anchor-y, anchor-width, anchor-height)` inside `root.width × root.height`:
       - Top: `x: 0; y: 0; width: root.width; height: max(0, root.anchor-y);`
       - Bottom: `x: 0; y: root.anchor-y + root.anchor-height; width: root.width; height: max(0, root.height - self.y);`
       - Left: `x: 0; y: root.anchor-y; width: max(0, root.anchor-x); height: max(0, root.anchor-height);`
       - Right: `x: root.anchor-x + root.anchor-width; y: root.anchor-y; width: max(0, root.width - self.x); height: max(0, root.anchor-height);`
       *(Bare `0` everywhere in `max(0, ...)` — avoids `scripts/check_slint_tokens.py` rule 3 flagging `0px`.)*
     - `panel` sets `width: root.anchor-width; height: root.anchor-height;` (so `panel-x/y/width/height` observation seams report the exact live anchor rect), has transparent background and no `TouchArea`, so pointer events inside the anchor rect pass cleanly through to the live underlying `pause-editor` fields (`TippedField`, check `IconButton`, cancel `IconButton`) in `TodayView`. Any future `on-anchor` consumer that *does* pass `@children` also gets them mounted cleanly inside `panel` at the anchor rect with the same four-strip outside dismissal.

5. **Migrating the habit-pause band in `crates/taskboard-ui-slint/ui/app-window.slint:1241-1291`**:
   Replace all 51 lines of the four hand-rolled `TouchArea` strips with one `AnchoredOverlayHost` mount (keeping the exact same z-order slot between `TodayView` and `habits-quota-open`, and keeping `pause-editor` inline in `habits.slint:354-394` untouched):
   ```slint
   if (root.habits-pause-open): habits-pause-host := AnchoredOverlayHost {
       open: true;
       placement: OverlayPlacement.on-anchor;
       anchor-x: HabitPauseFacts.anchor-x;
       anchor-y: HabitPauseFacts.anchor-y;
       anchor-width: HabitPauseFacts.anchor-width;
       anchor-height: HabitPauseFacts.anchor-height;
       viewport-width: root.width;
       viewport-floor: status.y;
       walk-stops: 1;
       dismissed => root.habits-pause-cancelled();
   }
   ```

---

## 3. Feasibility Verdict for the On-Anchor Migration

**Verdict: FEASIBLE — pixel-identical and behavior-preserving.**

- **Why it works without layout regression**: Keeping `pause-editor` inline inside `HabitsSection` (`habits.slint:354-394`) preserves its inline push-down of habit rows and `TodayView` Flickable clipping, while moving the four-strip light-dismiss cutout into `AnchoredOverlayHost` (`OverlayPlacement.on-anchor`) retires all four hand-rolled `TouchArea` strips from `app-window.slint`.
- **Why inside clicks still reach the editor**: In `on-anchor` mode, `AnchoredOverlayHost` omits both the full-window `dismissal` `TouchArea` and `panel`'s absorbing `TouchArea`, mounting only the four `DismissStrip`s outside `(anchor-x, anchor-y, anchor-width, anchor-height)`. The transparent `panel` Rectangle intercepts zero pointer events, so clicks inside the anchor rect fall straight through to `pause-field` (`TippedField`) and its two `IconButton`s underneath.
- **Items marked UNVERIFIED (due to Stage 1 CPU/no-cargo constraint) — Stage 2 must verify first**:
  1. **UNVERIFIED**: Slint 1.18.1 compiles `AnchoredOverlayHost` instantiated with empty `@children` (`habits-pause-host`) and passes pointer events cleanly through its transparent, `TouchArea`-free `panel` to an interactive element behind the host (pinned in TDD Step 1 on `widget_framework_probe`).
  2. **UNVERIFIED**: Slint 1.18.1 evaluates `ActionMenu`'s `height: min(self.preferred-height, self.available-height)` inside `AnchoredOverlayHost`'s `panel-col := VerticalLayout` with no binding loop and identical realized height at both non-overflowing (`1000×900`, `1500×900`, `600×900`) and overflowing (`819×480`, `320×400`) geometries.
  3. **UNVERIFIED**: Slint 1.18.1 accepts `menu-host`'s `anchor-x` binding reading `self.panel-width` with no binding cycle across mount and window resize. (Fallback if Slint's static cycle checker rejects `self.panel-width` inside `anchor-x`: add an `in property <OverlayHorizontalAlign> horizontal-align: OverlayHorizontalAlign.start;` knob (`start`, `end`, `center`) on `AnchoredOverlay`/`AnchoredOverlayHost`, which computes `anchor-x`, `anchor-x + anchor-width - overlay-width`, or `anchor-x - overlay-width / 2` internally — zero cycle possible and even cleaner for callers.)

---

## 4. UX Journey Plan Assessment & Golden / Journey Oracle

### 4.1 Is a UX Journey Plan Required?

**No.** Under `AGENTS.md` §7 and `docs/ux_planning.org` §1, a UX journey plan is required when a change *"adds or changes a user-visible capability — any new verb, badge, view, or setting a human can perceive or act on"*. This refactor adds no verbs, badges, views, settings, or intentional visual changes (matching `.artifacts/plans/2026-11-25-centralization-residue-plan.md` line 9). The two tiny edge-case alignments — right-click outside the habit-pause editor now also dismisses via `DismissStrip`, and an extreme bottom-edge context-menu click clamps at `space-2` (8px) instead of `space-1` (4px) — bring both sites into alignment with the existing `AnchoredOverlayHost` contract and alter zero verbs or goldens.

### 4.2 Goldens That Must Stay Byte-Identical (Zero Re-Baselines Permitted)

Every existing golden in `crates/taskboard-ui-slint/tests/goldens/manifest.toml` must pass unchanged, in particular:
- **Action menu family**: `action-menu-1.0-600.png` (compact replace mode), `action-menu-1.0-1000.png` (regular two-tier + flyout), `action-menu-1.0-1500.png` (expansive two-tier + flyout).
- **Today / habits family**: `today-habits-1.0-1000.png`, `today-habits-kiosk-0.5-1000.png` *(note: no committed golden currently captures the habit-pause editor open)*.
- **Existing `AnchoredOverlayHost` consumers** (proving default `panel-max-width` and non-`on-anchor` paths are untouched): `due-editor-datepicker-1.0-1000.png`, `track-entries-1.0-1000.png`.

### 4.3 Nominated Journey Tests ("No Visible Change + Same Dismissal/Reachability")

- **Existing journeys** (must stay green untouched):
  - `core_session_and_menu_journeys::the_menu_panel_stays_inside_the_window_at_every_size` (`1000×800`, `600×800`, `320×400` narrow fallback = `304px`)
  - `core_session_and_menu_journeys::the_two_tier_menu_navigates_levels_in_both_modes` (flyout left of `MenuPanelFacts.x`, compact Back)
  - `core_session_and_menu_journeys::outside_click_and_hamburger_click_dismiss_menu`
  - `usability_components::the_menu_panel_bottom_border_stays_above_the_status_bar` (`819×480` kiosk scroll, `0.5`/`3.0` scales)
  - `habit_surface_journeys::us4_s1_escape_cancels_pause_editor` and `us4_s2_outside_click_cancels_clean`
  - `modal_dismiss_reachability` (`ModalSurface::Menu` across `Standard`, `Emacs`, `Vi`)
- **New journey tests nominated for Stage 2**:
  1. `habit_surface_journeys::habit_pause_on_anchor_host_preserves_inside_clicks_and_dismisses_on_all_four_outside_bands` — mounts Today with a habit, opens the pause editor, clicks INSIDE the editor rect (verifying `habits_pause_open` stays `true` and clicking the inline cancel button disarms cleanly), then re-opens and clicks each of the four outside bands (above, below, left, right of `HabitPauseFacts`) plus a right-click outside, asserting each dismisses with zero `StateCommand`s dispatched, and verifies Escape dismissal still writes nothing.
  2. `core_session_and_menu_journeys::action_menu_host_preserves_width_cap_flyout_anchor_and_dismissal` — opens the ActionMenu on `AppWindow` at `1000×900`, `600×800`, and `320×400`, asserts `MenuPanelFacts` width stays within `[320, 560]` (and `304` at `320px`), verifies inside-panel click does not dismiss, left-click and right-click outside dismiss with zero commands, and submenu flyout stays left of `MenuPanelFacts.x` with `MenuPanelFacts.x > 0`.

---

## 5. TDD Implementation Steps (Test First, Lowest Layer)

1. **Step 1 — Probe tests first (`widget_framework_probe.slint` + `tests/probes/widget_framework_probe_tests.rs`)**:
   - Extend `WidgetFrameworkProbeWindow` with:
     - `probe-overlay-max-width` (bound to `anchored.panel-max-width`, default `Theme.layout-severing-max-width`).
     - An interactive control (`TouchArea` counter `anchor-clicked-count`) inside `anchor-rect` so `on-anchor` pass-through can be proved directly at the lowest layer.
     - An `on-anchor` probe host (`anchored-on-anchor := AnchoredOverlayHost` with `placement: OverlayPlacement.on-anchor` and empty `@children`, or toggling `anchored.placement` — prefer a dedicated empty-children `on-anchor` mount alongside the existing `anchored` mount so both empty-children pass-through AND dynamic `panel-max-width` are tested without perturbing existing G-2..G-5 fixtures).
   - Write failing tests FIRST (red):
     - `g_anchored_panel_max_width_caps_content_growth_while_default_is_uncapped`: with `probe-content-width = 700px` and `probe-overlay-preferred = 320px` at `win-w = 1000px`, default `panel-max-width` allows `700px`; setting `panel-max-width = 560px` caps `a-panel-w == 560px`; shrinking `win-w` to `320px` still applies outer viewport margin (`304px`).
     - `g_anchored_on_anchor_places_on_rect_passes_inside_clicks_and_dismisses_on_all_four_strips`: opens `on-anchor` host over `anchor-rect`, asserts `panel-{x,y,width,height} == anchor-{x,y,w,h}` and `!flipped`, clicks inside `anchor-rect` and asserts `anchor-clicked-count == 1` and `dismissed == 0`, then clicks above, below, left, right (plus right-click outside) and asserts each increments `dismissed` and closes without double-firing.
     - `g_anchored_on_anchor_closed_leaves_no_dismiss_strips`: while closed (`open: false`), clicks outside `anchor-rect` do not fire `dismissed`.
2. **Step 2 — Implement host extensions (`ui/widgets/anchored-overlay.slint`)**:
   - Add `panel-max-width: Theme.layout-severing-max-width`, `OverlayPlacement.on-anchor`, private `DismissStrip`, updated `AnchoredOverlay` `computed-x`/`computed-y`, conditional `dismissal` / four `DismissStrip`s / conditional absorbing `TouchArea`, and `on-anchor` `panel` sizing.
   - Verify Step 1 probe tests go green (`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test probe_composition widget_framework_probe`).
   - Run `python3 scripts/check_slint_tokens.py` (must be clean).
3. **Step 3 — Migrate `menu-backdrop` + root `ActionMenu` (`ui/compositions/action-menu.slint`, `ui/app-window.slint`)**:
   - Add `in property <bool> host-managed-facts: false;` guard to `ActionMenu::mirror-facts()`.
   - Replace `menu-backdrop` + root `ActionMenu` with `menu-host := AnchoredOverlayHost` per §2.2 (keeping the submenu flyout sibling untouched).
   - Add nominated journey test `action_menu_host_preserves_width_cap_flyout_anchor_and_dismissal` in `tests/journeys/core_session_and_menu_journeys.rs`.
   - Run menu journeys, `menu_shell_probe`, `modal_dismiss_reachability`, and the three `action-menu-1.0-{600,1000,1500}` golden tests — all MUST pass with **zero golden pixel diff**! (If `anchor-x` reading `self.panel-width` triggers a Slint cycle diagnostic, apply the §3 `OverlayHorizontalAlign` fallback cleanly.)
4. **Step 4 — Migrate habit-pause four-strip band (`ui/app-window.slint`)**:
   - Add nominated journey test `habit_pause_on_anchor_host_preserves_inside_clicks_and_dismisses_on_all_four_outside_bands` in `tests/journeys/habit_surface_journeys.rs` first (verifying baseline behavior before swap).
   - Replace `app-window.slint:1241-1291` with `habits-pause-host := AnchoredOverlayHost { placement: OverlayPlacement.on-anchor; ... }` per §2.3.
   - Re-run `habit_surface_journeys`, `habit_family_journeys`, and `today-habits` goldens.
5. **Step 5 — Update structural inventories (`widget_policy_inventory.rs`, `focus_coverage.rs`)**:
   - Update `widget_policy_inventory.rs:46,93` (`app-window.slint` `TouchArea {` `7 → 2`, updating prose doc comment).
   - Update `focus_coverage.rs:125-128,1737` (retire `"TouchArea:AppWindow::menu-backdrop"`, add `"TouchArea:DismissStrip::dismissal"`, update `menu_has_no_pointer_only_controls` expected backdrop to `"TouchArea:AnchoredOverlayHost::dismissal"`).
   - Run `structural` and `focus_coverage` suites.

---

## 6. Structural Inventory & `scripts/mutation-accepted.txt` Deltas

| Inventory / Baseline | Delta | Verified Reason |
|---|---|---|
| `tests/inventory/widget_policy_inventory.rs` | `("app-window.slint", "TouchArea {", 7)` → **`2`** (on `bc28285e`; **`1`** after PR `#1795` lands). `visible:` stays **`18`**. | Retires 4 habit-pause strips (`:1241,:1253,:1266,:1279`) + 1 `menu-backdrop` (`:1797`). Remaining on `bc28285e`: `:1730` board-color swatch + `:2212` `focus-overlay-backdrop` (retired by PR `#1795`). `ui/widgets/` is exempt by rule. |
| `tests/journeys/focus_coverage.rs` | Remove `"TouchArea:AppWindow::menu-backdrop"` (`:126`); add `"TouchArea:DismissStrip::dismissal"` to `EXEMPT`; update `:1737` to `&["TouchArea:AnchoredOverlayHost::dismissal"]`. | `menu-backdrop` becomes `AnchoredOverlayHost::dismissal`; `on-anchor` strips carry `DismissStrip::dismissal` (matching `::dismissal` filter at `:1167`). |
| `tests/inventory/view_mount_inventory.rs` | **None** | Root `ActionMenu` still forwards all 4 callbacks; `is-flyout: true` site and its two exemptions (`:179-190`) are unchanged; `AnchoredOverlayHost` lives in `ui/widgets/`. |
| `tests/inventory/seam_inventory.rs` | **None** | All Rust callbacks (`menu_dismiss_requested`, `habits_pause_*`) are untouched. |
| `tests/inventory/modal_dismiss_reachability.rs` | **None** | `ModalSurface::Menu` preset reachability is unchanged; `HabitPause` is not a `FlowTag` or `ModalSurface` (Escape intercept at `sync.rs:695` unchanged); all exemption ledgers stay `&[]`. |
| `tests/inventory/severing_census.rs` | **None** | Scans `ui/views/` (+ out-of-boundary probes); no view root `max-width` changes. |
| `tests/inventory/ui_purity_inventory.rs` | **None** | Zero changes to `src/**/*.rs`. |
| `scripts/mutation-accepted.txt` | **None** (0 line shifts) | Verified via `cut -d: -f1`: only `src/presentation.rs` and `src/view_state.rs` in `taskboard-ui-slint` appear in `mutation-accepted.txt`, and no Rust source file under `src/` is touched. |

---

## 7. Risks & Mitigations

1. **`ActionMenu.height` inside `AnchoredOverlayHost`'s `panel-col := VerticalLayout`** (UNVERIFIED until compile/test):
   - *Risk*: `ActionMenu` binds `height: min(self.preferred-height, self.available-height)` (`action-menu.slint:108`), and `AnchoredOverlayHost.panel` binds `height: panel-col.preferred-height`. If Slint 1.18.1 treats `panel-col.preferred-height` differently from standalone `ActionMenu.height` when overflowing (`819×480`), menu height could drift or fail `the_menu_panel_bottom_border_stays_above_the_status_bar`.
   - *Mitigation*: Test `usability_components::the_menu_panel_bottom_border_stays_above_the_status_bar` and all three `action-menu-1.0-{600,1000,1500}` goldens immediately in Step 3. If needed, add an optional `in property <length> panel-max-height: Theme.layout-severing-max-width;` (or clamp `panel.height: min(panel-col.preferred-height, root.panel-max-height)`) so the host itself caps height cleanly.
2. **`anchor-x` reading `self.panel-width` binding-cycle risk** (UNVERIFIED until compile):
   - *Risk*: Although mathematically acyclic (`panel-width` does not depend on `anchor-x`), Slint's compiler could flag `self.panel-width` inside a property binding on the same component instance.
   - *Mitigation*: Verified immediately in Step 3; if Slint flags it, introduce `export enum OverlayHorizontalAlign { start, end, center }` (`default: start`) on `AnchoredOverlay` / `AnchoredOverlayHost`, which computes alignment inside `AnchoredOverlay` with zero self-reference.
3. **`MenuPanelFacts` clobbered to `(0, 0)`**:
   - *Risk*: Without `host-managed-facts: true`, `ActionMenu::mirror-facts()` overwrites `MenuPanelFacts.{x,y}` with host-local `(0, 0)`, breaking the submenu flyout position and menu journeys.
   - *Mitigation*: Built into Step 3 (`host-managed-facts: true` on the hosted root `ActionMenu`, `menu-host` mirrors `panel-{x,y,width,height}` into `MenuPanelFacts`, standalone `is-flyout: true` and `menu_shell_probe.slint` keep default `false`).
4. **Token lint (`scripts/check_slint_tokens.py`) on `0px`**:
   - *Risk*: Writing `max(0px, root.anchor-y)` or `anchor-width: 0px` without a `Theme.` token in the same expression fails rule 3 (`LAYOUT_BINDING` + `PX_LITERAL`).
   - *Mitigation*: Use bare `0` (`max(0, root.anchor-y)`, `anchor-width: 0`) everywhere there is no `Theme.` reference, and run `python3 scripts/check_slint_tokens.py` in Step 2 and Step 5.
5. **Merge ordering with open PR `#1795` (`FocusOverlay` onto `ModalDialogHost`)**:
   - *Risk*: Both branches edit `widget_policy_inventory.rs:46,93` (`app-window.slint` `TouchArea {` count) and `focus_coverage.rs` (`EXEMPT`).
   - *Mitigation*: Keep the diff minimal and localized. On `bc28285e`, `TouchArea {` drops `7 → 2`; if `#1795` lands first, rebase updates `2 → 1` cleanly (leaving only `:1730` board-color swatch). Close `#1406` (`Closes #1406`) once `#1795` is merged (or use `Refs #1406` until `#1795` lands).
6. **Subtle behavioral alignments (recorded transparently)**:
   - Right-click outside the habit-pause editor now dismisses via `DismissStrip` (aligning with every other `AnchoredOverlayHost` consumer).
   - Extreme bottom-edge context-menu right-clicks within `space-2` of `status.y` clamp at `space-2` (8px) instead of `space-1` (4px). Neither affects any existing test or golden.

---

## 8. Exact Verification Gates

### Stage 2 (Subagent — per `AGENTS.md` §7/§10, NO coverage trio inside a subagent)

```sh
python3 scripts/check_slint_tokens.py --self-test
python3 scripts/check_slint_tokens.py
scripts/mutation-accepted-check.sh --self-test
scripts/memory-gate.sh cargo fmt --all -- --check
scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
scripts/run-quality-gates.sh cargo nextest run --workspace
scripts/memory-gate.sh cargo test --doc --workspace
scripts/memory-gate.sh cargo deny check
```

Specifically confirm:
- `probe_composition` (`widget_framework_probe`, `menu_shell_probe`, `overlay_migration_probe`) all green.
- `structural` (`widget_policy_inventory`, `view_mount_inventory`, `seam_inventory`, `modal_dismiss_reachability`, `severing_census`, `ui_purity_inventory`) all green.
- `journey_suites` (`focus_coverage`, `golden_visuals`, `core_session_and_menu_journeys`, `habit_surface_journeys`, `habit_family_journeys`, `usability_components`, `reminders_menus_and_palette_journeys`) all green with **zero golden PNG diffs** (`git status` shows no modified `tests/goldens/*.png`).

### Dispatcher (Post-Stage-3 / Pre-Merge)

- Full quality gates including the coverage trio via `scripts/run-quality-gates.sh` (`cargo llvm-cov nextest …` + `scripts/coverage-quarantine-profraw.sh` + `cargo llvm-cov report` + `rm -rf …/llvm-cov-target`).
- Confirm PR `#1795` merge order so `#1406` closes only when all three shape decisions and all four `#1350` backdrops are landed on `main`.
