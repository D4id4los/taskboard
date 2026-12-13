# [Plan] UX Journey Plan — Action-Menu Left/Right + Space Navigation (`#1789`)

<!--
How to use: copy this file to
`.artifacts/plans/YYYY-MM-DD-<topic>-ux-plan.md`, and fill every
`<...>` placeholder. This guidance comment STAYS in the copy — it
instructs future readers; only the `<...>` placeholders go unfilled.

A UX journey plan is written BEFORE the dispatch plan that chunks the
feature (the dispatch plan's Origin must cite this file). It plans the
user-visible capability: stories, journeys, flows, and the wiring
contract. No implementation decisions beyond the command contract.
Full law: docs/ux_planning.org; trigger rule: AGENTS.md §7.

Sections 2, 4, 6, 7 use fixed table headers AND fixed level-2 heading
titles — scripts/ux-coverage.sh parses them. Do not rename columns or
section headings. Step IDs are greppable tokens; tests embed them in
snake_case (US-1/S2 -> us1_s2). Cells avoid `|`.
-->

- **Date**: 2026-12-14
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for action-menu Left/Right submenu navigation and Space
  label toggling (`#1789`). No implementation decisions beyond the
  command contract.
- **Origin**: Operator ruling 2026-12-13 on `#1789` (design accepted —
  ready for UX journey plan + implementation), following the deferral
  recorded in
  `.artifacts/plans/2026-12-03-m2b-tracking-pill-and-labels-submenu-ux-plan.md`
  §1 non-goals.
- **Status**: ACCEPTED — dispatch may chunk from it
- **Surfaces touched**: `crates/taskboard-ui-slint/ui/compositions/action-menu.slint`
  (markup unchanged; zero visual/chrome delta — no HTML mockup sheet
  needed per 2026-12-13 operator ruling). Keyboard grammar delta scoped
  strictly to `ContextId::Menu` in `actions.rs`, `keymap/presets.rs`,
  `router.rs`, `shell.rs`, and `adapter/effects.rs`.
- **Platform scope**: both (Left/Right submenu navigation applies
  wherever `ActionMenu` mounts on desktop and kiosk; `Space` label
  toggle is desktop-only and refuses on kiosk, matching the M2b
  `Labels ▸` kiosk posture)

## 1. Scope & goals

Today `ActionMenu` supports vertical cursor movement (`MenuNext` /
`MenuPrevious`), row activation (`Return` via `MenuInvoke`), and
level-aware dismissal (`Escape` / Emacs `Ctrl+g` via `MenuDismiss`).
Users expecting standard hierarchical-menu arrow ergonomics cannot open
a submenu parent row with `Right`, step back a level with `Left`
without risking closing the entire menu, or toggle a focused `Labels ▸`
checklist row with `Space`.

With this change, the user can:

1. **Open any submenu parent row with `Right`** (plus preset-idiomatic
   twins `l` in Vi and `Ctrl+f` in Emacs) in both the hamburger menu
   (e.g., `Task ▸`, `View ▸`, `Board ▸`) and card/row context menus
   (e.g., `Labels ▸`, `Reminders ▸`, `Schedule ▸`, `Time ▸`,
   `Priorities ▸`) via `ActionId::MenuSubmenuOpen` (`menu.submenu-open`).
2. **Step back from any open submenu to the root page with `Left`**
   (plus `h` in Vi and `Ctrl+b` in Emacs) via `ActionId::MenuLevelBack`
   (`menu.level-back`), restoring the root cursor onto the parent row.
3. **Press `Left` at the root page safely as a strict no-op** — the
   menu stays open and only `Escape` (and Emacs `Ctrl+g`) closes it,
   preventing accidental dismissal during rapid arrow navigation.
4. **Press `Right` on any non-parent row safely as a strict no-op** —
   regular leaf rows (including destructive rows like `Delete task`)
   and `Labels ▸` toggle rows never activate or toggle on `Right`.
5. **Toggle a focused `Labels ▸` row in place with `Space`** in all
   three presets via `ActionId::MenuToggle` (`menu.toggle`), dispatching
   live `AssignLabel` / `UnassignLabel` commands while keeping the menu
   open (identical to `Return` on the `Labels ▸` page, including kiosk
   refusal), while `Space` on any non-toggle menu row (parent rows and
   regular leaf rows) is a strict no-op.

**Non-goals** (each with a home):

- Visual/chrome/layout changes or an HTML mockup sheet — zero pixel
  delta (operator ruling 2026-12-13 on `#1789`).
- Intercepting `Left`/`Right`/`Space` in `Palette` (`#348`),
  `FocusMode` (`#496`), or `UndoPicker` (`#353`) — the three new
  actions bind strictly in `ContextId::Menu` so text-field cursor
  editing and typing spaces in Palette/FocusMode are never affected
  (this plan; structural isolation verified in US-5/S2).
- Physical Slint focus grabs on menu rows — the cursor-only grammar law
  stands (`#870`, closed 2026-12-04).
- A CLI twin — menu navigation is pure interactive presentation state
  with no persisted effect; the CLI already exposes all underlying
  verbs directly (`#807` / ruling R-1 below).

## 2. Capability × surface matrix

<!-- Rows: every verb on every entity this feature touches — CREATE VERBS
ENUMERATED BY DEFAULT. Cells: D display, E edit, C create, X remove +
story ID. "—" = deliberately absent; every "—" on a core verb needs a
ruling below. Platform-qualify where kiosk differs: "E (desktop)".
Header row is a parser contract — do not rename or reorder columns. -->

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| menu.submenu_open | E (both) US-1, US-3 | E (both) US-1, US-3 | E (both) US-1, US-3 | E (both) US-1 | E (both) US-1 | — (R-2) | — (R-1) |
| menu.level_back | E (both) US-2 | E (both) US-2 | E (both) US-2 | E (both) US-2 | E (both) US-2 | — (R-2) | — (R-1) |
| menu.label_toggle_space | E (desktop; kiosk refused) US-4, US-5 | — (R-3) | E (desktop; kiosk refused) US-4, US-5 | — (R-3) | — (R-3) | — (R-2) | — (R-1) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | No CLI surface for menu arrow/space navigation | Pure interactive menu cursor navigation with no persisted effect; CLI already exposes all task, board, and label verbs directly. | `#1789` (structural) |
| R-2 | All three capabilities absent while Capture overlay holds | Capture covers the chrome band and masks the key chain; no action menu mounts under it (Escape dismisses Capture). | this plan (structural, modal law) |
| R-3 | `menu.label_toggle_space` absent on TaskDetail, Review, Settings | Inherits M2b R-5: the in-menu `Labels ▸` submenu only mounts on card/row context menus in Board and Today; TaskDetail uses the Labels overlay (`LabelManage`) and Review/Settings carry no task context menus. | `#1104`, `#1789` |
| R-4 | `menu.label_toggle_space` refused on kiosk | Inherits M2b kiosk posture: label rows render greyed on kiosk and `toggle_menu_label` refuses typed with zero commands dispatched. | `#1104`, `#1789` |
| R-5 | New menu actions never bind `Palette` or `FocusMode` | Both overlays host text inputs where `Left`, `Right`, `Space`, `h`, `l`, `Ctrl+b`, and `Ctrl+f` must stay free for cursor movement and text entry. | `#1789`, `#348`, `#496` |

## 3. User stories

<!-- Connextra: As a <role> I want <capability> so that <benefit>.
Job-story form allowed for situation-triggered behavior: When
<situation> I want to <motivation> so I can <outcome>. Entry points list
EVERY way the journey starts. P1 = must ship in the first slice. -->

### US-1 — Open a submenu parent row with Right (and preset twins)

- **Story**: As a keyboard user browsing an open action menu (hamburger
  or card context), I want to press `Right` (or `l` in Vi, `Ctrl+f` in
  Emacs) on a submenu parent row so that its child page opens without
  reaching for `Return`.
- **Platforms**: both
- **Entry points**: `ActionId::MenuSubmenuOpen` (`Right` in Standard,
  Emacs, Vi; `l` in Vi; `Ctrl+f` in Emacs) while `ContextId::Menu` is
  active.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the hamburger menu is open with the cursor on a group
    parent row (`submenu == true`), When the user presses `Right`, Then
    that group's submenu page mounts, `menu_active_group` equals the
    parent row's index, `menu_root_selected_index` records the parent
    row, `menu_selected_index` resets to `0`, and zero `StateCommand`s
    dispatch — verified by journey test `us1_s1`.
  - AC-2: Given a card context menu is open with the cursor on a task
    family parent row (such as `Labels ▸` or `Reminders ▸`), When the
    user presses `Right` (Standard), `l` or `Right` (Vi), or `Ctrl+f`
    or `Right` (Emacs), Then the submenu page opens identically to
    `Return` and zero `StateCommand`s dispatch — verified by journey
    test `us1_s2`.

### US-2 — Step back from a submenu with Left (and preset twins), no-op at root

- **Story**: As a keyboard user inside an open submenu, I want to press
  `Left` (or `h` in Vi, `Ctrl+b` in Emacs) to return to the root page
  with my cursor restored on the parent row, and I want pressing `Left`
  at the root page to do nothing so I never accidentally close the menu.
- **Platforms**: both
- **Entry points**: `ActionId::MenuLevelBack` (`Left` in Standard,
  Emacs, Vi; `h` in Vi; `Ctrl+b` in Emacs) while `ContextId::Menu` is
  active.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a submenu (hamburger group or card-context family) is
    open and the submenu cursor has moved, When the user presses `Left`
    (Standard), `h` or `Left` (Vi), or `Ctrl+b` or `Left` (Emacs), Then
    the menu returns to the root page (`menu_active_group == -1`),
    `menu_open` stays `true`, `menu_selected_index` restores to the
    parent row's index, and zero `StateCommand`s dispatch — verified by
    journey test `us2_s1`.
  - AC-2: Given the menu is open at the root page (`menu_active_group ==
    -1`), When the user presses `Left` (or `h` in Vi, `Ctrl+b` in
    Emacs), Then `menu_open` stays `true`, `menu_selected_index` is
    unchanged, and zero `StateCommand`s dispatch; pressing `Escape` (or
    `Ctrl+g` in Emacs) still closes the menu — verified by journey test
    `us2_s2`.

### US-3 — Right on non-parent rows is a strict no-op

- **Story**: When I am exploring an open menu with arrow keys, I want
  `Right` on any non-parent row (regular leaf rows and `Labels ▸`
  toggle rows) to do nothing so arrow browsing never triggers a
  destructive action or an unintended toggle.
- **Platforms**: both
- **Entry points**: `ActionId::MenuSubmenuOpen` (`Right` / `l` /
  `Ctrl+f`) while `ContextId::Menu` is active on a non-parent row.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the menu is open at the root page with the cursor on a
    regular leaf row (including a destructive row such as
    `task.delete`), When the user presses `Right`, Then `menu_open`
    stays `true`, `menu_active_group` stays `-1`, the cursor is
    unchanged, and zero `StateCommand`s dispatch — verified by journey
    test `us3_s1`.
  - AC-2: Given a submenu (`Labels ▸` toggle page or a regular family
    submenu like `Reminders ▸`) is open with the cursor on any row,
    When the user presses `Right`, Then `menu_open` stays `true`, the
    submenu stays open, check states are unchanged, and zero
    `StateCommand`s dispatch — verified by journey test `us3_s2`.

### US-4 — Space toggles focused Labels submenu rows in place and no-ops elsewhere

- **Story**: As a desktop user tagging a task from the card context
  menu's `Labels ▸` submenu, I want `Space` to toggle the focused label
  in place without closing the menu, while doing nothing on non-toggle
  menu rows.
- **Platforms**: desktop (kiosk refusal covered in US-5)
- **Entry points**: `ActionId::MenuToggle` (`Space` in Standard, Emacs,
  Vi) while `ContextId::Menu` is active.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the `Labels ▸` submenu is open on desktop with the
    cursor on a label row, When the user presses `Space` (in Standard,
    Emacs, or Vi), Then the exact `StateCommand::AssignLabel` or
    `StateCommand::UnassignLabel` dispatches immediately, `menu_open`
    stays `true`, `menu_active_group` stays on `Labels`, and after the
    engine round-trip the row's `check_state` flips in place — verified
    by journey test `us4_s1`.
  - AC-2: Given the menu is open on a non-toggle row (a root parent
    row, a root leaf row, or a leaf inside a non-Labels submenu), When
    the user presses `Space`, Then `menu_open` stays `true`, the active
    page and cursor are unchanged, and zero `StateCommand`s dispatch —
    verified by journey test `us4_s2`.

### US-5 — Kiosk refusal and Palette/FocusMode modal isolation

- **Story**: As a kiosk operator or a desktop user typing inside Search
  Palette or Focus Mode, I want `Space` on a kiosk label row to refuse
  safely with zero mutations, and I want `Left`/`Right`/`Space` inside
  Search Palette and Focus Mode to never be intercepted by the new
  menu-only actions.
- **Platforms**: both
- **Entry points**: `ActionId::MenuToggle` in kiosk mode on `Labels ▸`;
  raw `Left` / `Right` / `Space` / `h` / `l` / `Ctrl+b` / `Ctrl+f`
  while `ContextId::Palette` or `ContextId::FocusMode` is active.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given kiosk mode with the card context menu's `Labels ▸`
    submenu open (label rows rendered disabled), When the user presses
    `Space`, Then zero `StateCommand`s dispatch and the menu stays open
    — verified by journey test `us5_s1`.
  - AC-2: Given Search Palette or Focus Mode is open in any preset,
    When `Left`, `Right`, `Space`, `h`, `l`, `Ctrl+b`, or `Ctrl+f` is
    resolved against the active chain or injected as a raw stroke, Then
    none of `MenuSubmenuOpen`, `MenuLevelBack`, or `MenuToggle` fires
    and the overlay stays open with zero commands — verified by journey
    test `us5_s2` and keymap unit tests.

## 4. Journey specs

<!-- One table per story, under a `### US-<n>` subsection. Every row
needs an escape/failure path — a step without one is a plan defect.
Step IDs are greppable tokens; tests embed them in snake_case
(us1_s2_…). Header row is a parser contract — do not rename or reorder
columns. -->

### US-1 — Open a submenu parent row with Right (and preset twins)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | `ActionMenu` (hamburger root page, cursor on a group parent row) | Press `Right` | `ActionId::MenuSubmenuOpen` | Calls `activate_submenu`; submenu page mounts, `menu_active_group >= 0`, `menu_root_selected_index` saves parent index, `menu_selected_index` resets to `0`, zero `StateCommand`s | Press `Left` (returns to root) or `Escape` (steps back then closes); if menu is closed or row is out of bounds, no-op |
| US-1/S2 | `ActionMenu` (card context root page, cursor on `Labels ▸` or `Reminders ▸` parent row) | Press `Right` (Standard/Emacs/Vi), `l` (Vi), or `Ctrl+f` (Emacs) | `ActionId::MenuSubmenuOpen` | Calls `activate_submenu`; task-family submenu mounts (`menu_submenu_entries` populated, `menu_label_ids` populated for `Labels`), `menu_selected_index == 0`, zero `StateCommand`s | Press `Left` / `h` / `Ctrl+b` (returns to root) or `Escape` / `Ctrl+g` (steps back then closes); if subject died mid-open, refresh auto-closes menu |

### US-2 — Step back from a submenu with Left (and preset twins), no-op at root

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | `ActionMenu` (open submenu page, hamburger group or card-context family) | Press `Left` (Standard/Emacs/Vi), `h` (Vi), or `Ctrl+b` (Emacs) | `ActionId::MenuLevelBack` | Steps back one level to root page: `active_group`/`task_group` cleared (`menu_active_group == -1`), `menu_entries` restored from `root_entries`, `menu_label_ids` cleared, `menu_selected_index` restored to `root_selected`, `menu_open` stays `true`, zero `StateCommand`s | Press `Escape` / `Ctrl+g` to close from root; if already at root, falls into US-2/S2 no-op |
| US-2/S2 | `ActionMenu` (root page, `menu_active_group == -1`) | Press `Left` (or Vi `h`, Emacs `Ctrl+b`), then press `Escape` (or Emacs `Ctrl+g`) | `ActionId::MenuLevelBack` then `ActionId::MenuDismiss` | `MenuLevelBack` is a strict no-op (`menu_open == true`, cursor unchanged, zero commands); subsequent `MenuDismiss` closes the menu cleanly | Backdrop click or `AppMenu` toggle also closes the menu from root |

### US-3 — Right on non-parent rows is a strict no-op

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | `ActionMenu` (root page, cursor on a regular leaf row including `task.delete`) | Press `Right` (or Vi `l`, Emacs `Ctrl+f`) | `ActionId::MenuSubmenuOpen` | Strict no-op: `entry.submenu` is `None`, so nothing activates, no disabled notice arms, `menu_open` stays `true`, cursor unchanged, zero `StateCommand`s | Press `Return` when invocation is actually intended, or `Escape` to close |
| US-3/S2 | `ActionMenu` (open `Labels ▸` submenu or regular family submenu, cursor on a leaf/toggle row) | Press `Right` (or Vi `l`, Emacs `Ctrl+f`) | `ActionId::MenuSubmenuOpen` | Strict no-op: submenu rows carry `submenu: None`, so nothing toggles or invokes, check states unchanged, `menu_open` stays `true`, zero `StateCommand`s | Press `Space` / `Return` to toggle a label, `Left` to step back, or `Escape` to unwind |

### US-4 — Space toggles focused Labels submenu rows in place and no-ops elsewhere

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | `ActionMenu` (desktop card context menu, `Labels ▸` submenu open, cursor on a label row) | Press `Space` (Standard, Emacs, or Vi) | `ActionId::MenuToggle`, `StateCommand::AssignLabel`, `StateCommand::UnassignLabel` | Calls `toggle_menu_label`: dispatches `AssignLabel` (unchecked/mixed) or `UnassignLabel` (checked-by-all) per subject, keeps menu and `Labels ▸` page open; engine round-trip re-projects updated `check_state` in place | Channel-full drop logs warning and leaves state unchanged for retry; `Left` steps back to root; `Escape` unwinds; `AppUndo` reverts toggle after close |
| US-4/S2 | `ActionMenu` (root parent row, root leaf row, or non-Labels submenu leaf row) | Press `Space` | `ActionId::MenuToggle` | Strict no-op: `task_group != Some(Labels)`, so nothing activates or dispatches, `menu_open` stays `true`, page and cursor unchanged, zero `StateCommand`s | Press `Return` (or `Right` on a parent) when activation is intended, or `Escape` to close |

### US-5 — Kiosk refusal and Palette/FocusMode modal isolation

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-5/S1 | `ActionMenu` (kiosk mode, card context `Labels ▸` submenu open, label rows greyed) | Press `Space` | `ActionId::MenuToggle` | `toggle_menu_label` returns early on `self.kiosk`: zero `StateCommand`s dispatched, `menu_open` stays `true`, check states unchanged | Press `Left` to return to root or `Escape` to close menu |
| US-5/S2 | `SearchPalette` (`ContextId::Palette`) and `FocusModeOverlay` (`ContextId::FocusMode`) | Press `Left`, `Right`, `Space` (plus Vi `h`/`l`, Emacs `Ctrl+b`/`Ctrl+f`) | — display only (not bound to new menu actions) | `ContextId::Menu` bindings do not appear in `Palette` or `FocusMode` chains: none of `MenuSubmenuOpen`, `MenuLevelBack`, or `MenuToggle` fires; overlays remain open with zero commands | Press `Escape` (or Emacs `Ctrl+g` / `FocusModeToggle`) to close the overlay |

## 5. Interaction flows

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> RootPage : AppMenu / RowMenu / pointer right-click

    RootPage --> SubmenuPage : Right / l / Ctrl+f / Return on parent row (US-1/S1, US-1/S2)
    RootPage --> LabelsPage : Right / l / Ctrl+f / Return on Labels parent (US-1/S2)
    RootPage --> RootPage : Left / h / Ctrl+b [no-op] (US-2/S2)
    RootPage --> RootPage : Right / l / Ctrl+f on leaf [no-op] (US-3/S1)
    RootPage --> RootPage : Space on any root row [no-op] (US-4/S2)
    RootPage --> Closed : Escape / Ctrl+g / Return on leaf / backdrop click

    SubmenuPage --> RootPage : Left / h / Ctrl+b / Escape / Ctrl+g [restores root_selected] (US-2/S1)
    SubmenuPage --> SubmenuPage : Right / l / Ctrl+f [no-op] (US-3/S2)
    SubmenuPage --> SubmenuPage : Space [no-op] (US-4/S2)
    SubmenuPage --> Closed : Return on leaf / backdrop click

    LabelsPage --> LabelsPage : Space / Return on desktop [AssignLabel / UnassignLabel in place] (US-4/S1)
    LabelsPage --> LabelsPage : Space / Return on kiosk [typed refusal, zero commands] (US-5/S1)
    LabelsPage --> LabelsPage : Right / l / Ctrl+f [no-op] (US-3/S2)
    LabelsPage --> RootPage : Left / h / Ctrl+b / Escape / Ctrl+g [restores root_selected] (US-2/S1)
    LabelsPage --> Closed : backdrop click
```

## 6. Wiring inventory

<!-- One row per NEW or CHANGED affordance. Row addressing: ItemAddr
kind for list rows (the UI is id-less; callbacks + action ids + command
variants are the contract, not element ids). A row with — in Commands
must say why in Journey steps (pure navigation/display). Test column:
file::name embedding the step-ID token. A step whose evidence test is
differently named binds the plan-invented name to the existing test
with a `test-alias: <nom-name> -> <file>.rs::<existing-fn>` line in
§8 (#1285) — a dead alias target is a gate failure, never a pass.
Callback cells are spelled exactly as the slint callback (kebab-case,
no type annotation unless the cell carries a token) (#1282); the
gate's snake/kebab separator tolerance is a safety net, not the
contract.
Resolution contract (#1847 — two accepted plans needed the same stage-2
corrections on 2026-12-07, from four independent implementations): a Test cell containing `/` is resolved from
the WORKSPACE ROOT, so spell the file side
`crates/<crate>/tests/journeys/<file>.rs::<fn>`, never the
crate-relative `tests/journeys/…`. A Callback cell names the
WINDOW-level callback the adapter mounts and the seam inventory lists
(e.g. `board-color-hue-picked`), not the widget-internal gesture
callback (e.g. `hue-picked`) — put the widget-level name in the Widget
column. Before a plan is offered for acceptance, run
`scripts/ux-coverage.sh <plan> --gate --root <project-root>` and record
the exit code without a pipe (`cmd; echo exit=$?` — `cmd | tail`
reports tail's exit).
Header row is a parser contract — do not rename or reorder columns. -->

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `crates/taskboard-ui-slint/ui/compositions/action-menu.slint` | `ActionMenu` (key-root capture -> `ContextId::Menu`) | — (keyboard action via existing `intercept-key` doorway) | `adapter/effects.rs::UiEffect::MenuSubmenuOpen` -> `activate_submenu` | `ActionId::MenuSubmenuOpen` | — (pure menu navigation, opens parent rows only, strict no-op on leaf/toggle rows) | `shell.selected_entry()` -> `menu_entries[index].submenu` | US-1/S1, US-1/S2, US-3/S1, US-3/S2 | `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs::us1_s1_right_opens_hamburger_submenu`; `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs::us1_s2_right_and_preset_twins_open_card_context_submenus`; `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs::us3_s1_right_on_root_leaf_is_strict_noop`; `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs::us3_s2_right_on_labels_toggle_and_submenu_leaf_is_strict_noop` |
| W-2 | `crates/taskboard-ui-slint/ui/compositions/action-menu.slint` | `ActionMenu` (key-root capture -> `ContextId::Menu`) | — (keyboard action via existing `intercept-key` doorway) | `adapter/effects.rs::UiEffect::MenuLevelBack` -> `step_menu_level_back` | `ActionId::MenuLevelBack` | — (pure menu navigation, steps back submenu only, strict no-op at root) | `shell.menu.root_selected` restore onto `root_entries` | US-2/S1, US-2/S2 | `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs::us2_s1_left_and_preset_twins_step_back_and_restore_cursor`; `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs::us2_s2_left_at_root_is_noop_and_escape_still_closes` |
| W-3 | `crates/taskboard-ui-slint/ui/compositions/action-menu.slint` | `ActionMenu` (`Labels ▸` submenu toggle rows via `ContextId::Menu`) | — (keyboard action via existing `intercept-key` doorway) | `adapter/effects.rs::UiEffect::MenuToggleSelected` -> `toggle_menu_label` | `ActionId::MenuToggle` | `StateCommand::AssignLabel`; `StateCommand::UnassignLabel` | `shell.selected_entry()` -> `menu_label_ids[index]` | US-4/S1 | `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs::us4_s1_space_toggles_label_in_place_across_presets` |
| W-4 | `crates/taskboard-ui-slint/ui/compositions/action-menu.slint` | `ActionMenu` (non-toggle rows, kiosk posture, and `Palette`/`FocusMode` isolation) | — (keyboard action via existing `intercept-key` doorway) | `adapter/effects.rs::UiEffect::MenuToggleSelected` guard + `ContextId::Menu`-only binding scope | `ActionId::MenuToggle` | — (strict no-op on non-toggle rows, typed kiosk refusal, and modal chain isolation) | `shell.menu.task_group` + `kiosk` + `scope_stack` | US-4/S2, US-5/S1, US-5/S2 | `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs::us4_s2_space_on_non_toggle_menu_rows_is_noop`; `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs::us5_s1_kiosk_space_on_label_toggle_dispatches_nothing`; `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs::us5_s2_palette_and_focus_mode_do_not_intercept_menu_arrows_or_space` |

## 7. Command-contract delta

<!-- Every new/changed StateCommand, UiRequest, ActionId the journeys
imply — enumerated here BEFORE engine chunks are planned. This section
is the derivation hinge: engine work items exist because a journey step
dispatches them. Header row is a parser contract — do not rename or
reorder columns. -->

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| ActionId | MenuSubmenuOpen | `menu.submenu-open` — `contexts: &[ContextId::Menu]`, `category: Category::Menu`, `menu_group: None`; routes `UiEffect::MenuSubmenuOpen`; bound to `Right` (all presets), `l` (Vi), `Ctrl+f` (Emacs) | US-1, US-3, US-5 |
| ActionId | MenuLevelBack | `menu.level-back` — `contexts: &[ContextId::Menu]`, `category: Category::Menu`, `menu_group: None`; routes `UiEffect::MenuLevelBack`; bound to `Left` (all presets), `h` (Vi), `Ctrl+b` (Emacs) | US-2, US-5 |
| ActionId | MenuToggle | `menu.toggle` — `contexts: &[ContextId::Menu]`, `category: Category::Menu`, `menu_group: None`; routes `UiEffect::MenuToggleSelected`; bound to `Space` (all presets) | US-4, US-5 |

No new `StateCommand` or `UiRequest` variants are introduced; `US-4/S1`
reuses the existing `StateCommand::AssignLabel` and
`StateCommand::UnassignLabel` commands through `toggle_menu_label`.

## 8. Verification plan

<!-- Journey-test root defaults to crates/taskboard-ui-slint/tests/; a
plan nominating another crate adds a `Test-root: <path>` line to its
front-matter block above. -->

- **Journey tests** (step-ID-named, in `crates/taskboard-ui-slint/tests/journeys/action_menu_arrow_nav_journeys.rs`, registered in `tests/journey_suites.rs`):
  - `us1_s1_right_opens_hamburger_submenu`
  - `us1_s2_right_and_preset_twins_open_card_context_submenus`
  - `us2_s1_left_and_preset_twins_step_back_and_restore_cursor`
  - `us2_s2_left_at_root_is_noop_and_escape_still_closes`
  - `us3_s1_right_on_root_leaf_is_strict_noop`
  - `us3_s2_right_on_labels_toggle_and_submenu_leaf_is_strict_noop`
  - `us4_s1_space_toggles_label_in_place_across_presets`
  - `us4_s2_space_on_non_toggle_menu_rows_is_noop`
  - `us5_s1_kiosk_space_on_label_toggle_dispatches_nothing`
  - `us5_s2_palette_and_focus_mode_do_not_intercept_menu_arrows_or_space`
- **Seam / unit tests** (lowest-layer assertions):
  - `actions.rs` registry completeness (`ALL`, `REGISTRY`, unique dotted ids, descriptions, non-reserved enabled).
  - `keymap/mod.rs` core-verb parity (`every_preset_covers_the_core_verbs`), conflict/prefix-shadow checks, `chain_oracle`, plus `every_preset_binds_menu_arrow_nav_and_keeps_palette_focus_isolated`.
  - `router.rs` `ui_internal_actions_yield_effects` asserting `MenuSubmenuOpen`, `MenuLevelBack`, `MenuToggle` -> `UiEffect::{MenuSubmenuOpen, MenuLevelBack, MenuToggleSelected}`.
  - `shell.rs` unit tests for `MenuLevelBack` submenu step-down + `root_selected` restoration vs root no-op.
  - `flow_table_tests.rs` exhaustive `UiEffect` matrix + `DismissClass::Survive` partition.
  - `tests/inventory/keymap_snapshots.rs` regenerated and hand-reviewed (`registry.snap`, `resolved_preset_keymaps.snap`).
- **Fold/presentation tests**: typed enum/flag assertions (`menu_open`, `menu_active_group`, `menu_selected_index`, `menu_root_selected_index`, `check_state`, `entry.submenu`, `StateCommand::AssignLabel` / `UnassignLabel`), never label text.
- **Kiosk gates**: `us5_s1_kiosk_space_on_label_toggle_dispatches_nothing` asserts disabled `Labels ▸` rows dispatch zero commands on `Space` while keeping the menu open.
- **Manual**: Stage-3 walkthrough confirms smooth arrow browsing in both hamburger and card context menus across Standard, Vi, and Emacs presets, zero accidental root dismissal on `Left`, and responsive in-place `Space` toggling in `Labels ▸`.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-action-menu-arrow-nav-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; `docs/ux-surface-census.org` updated
- [ ] Non-goals filed as backlog issues (or homed to existing issues)
