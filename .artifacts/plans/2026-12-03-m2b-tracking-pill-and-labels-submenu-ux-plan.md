# [Plan] UX Journey Plan — Batch M2b: Toolbar Tracking Pill + In-menu Labels Submenu (`#1707`, `#1104`, `#938`)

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

- **Date**: 2026-12-03
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for Medium Batch M2b (toolbar tracking pill with
  click-to-jump + tracked-card highlight; in-menu `Labels ▸` submenu
  with tri-state multi-select and a trailing `Manage labels…` entry).
  No implementation decisions beyond the command contract.
- **Origin**: Operator rulings 41b (`#1707`, 2026-12-02 Design Batch)
  and 43a (`#1104` + `#938`, 2026-12-02 Design Batch — the ruling
  resolves `#938`'s Q4a deferral into this design round), extending
  `.artifacts/plans/2026-11-22-misc-gated-journeys-ux-plan.md` §US-26
  (the dropdown spelling's state machine — this plan is the in-menu
  variant's journey delta the `#1104` triage called for) and the
  `#1707` triage's design-round requirement.
- **Status**: ACCEPTED — dispatch may chunk from it
- **Surfaces touched**: `crates/taskboard-ui-slint/ui/compositions/toolbar.slint`,
  `crates/taskboard-ui-slint/ui/compositions/status-bar.slint`
  (relocation binding only), `crates/taskboard-ui-slint/ui/app-window.slint`,
  `crates/taskboard-ui-slint/ui/widgets/task-card.slint`,
  `crates/taskboard-ui-slint/ui/widgets/menu-row.slint`,
  `crates/taskboard-ui-slint/ui/compositions/action-menu.slint`
- **Platform scope**: both (the pill and the labels submenu are
  desktop-only affordances; the tracked-card highlight renders on
  kiosk too — display is not an edit verb)

## 1. Scope & goals

This batch closes two discoverability gaps:

1. **Toolbar tracking pill (`#1707`, ruling 41b)**: while a task or
   habit time entry is open, the toolbar row (between the inbox chip
   and the command-menu button) shows a pill — subject title +
   minute-bucketed elapsed, the same one-derivation payload the
   status-bar chip reads — with **click-to-jump**: clicking the pill
   body focuses the tracked task on its board (or lands on Today ▸
   Habits with the habit row focused), and a trailing stop affordance
   closes the entry. At the regular/expansive breakpoints the pill
   **replaces** the status-bar chip as the desktop tracking indicator
   (relocate, not duplicate); compact and kiosk keep the status-bar
   chip unchanged.
2. **Tracked-card highlight (`#1707`, ruling 41b)**: the currently
   tracked task's card carries a visual accent **distinct from** the
   focus/selection ring and the hover lift, so the operator can see
   at a glance which card owns the open entry.
3. **In-menu `Labels ▸` submenu (`#1104` + `#938`, ruling 43a)**: the
   task context menu (single-subject and multi-selection spellings)
   gains a `Labels ▸` parent row opening a submenu of the subject
   board's live labels — each row a colour swatch + label title +
   **tri-state check mark** (assigned on all subjects / on none / on
   some) — where toggling dispatches immediately, the menu stays
   open, and a **trailing `Manage labels…` entry** opens the labels
   overlay (assignment-toggles mount over a single subject,
   roster-only mount over a selection). This is the card-context
   roster access `#938` asked for; the submenu's Manage entry
   supersedes `#938`'s standalone-row idea.

**Non-goals** (each with a home):

- Left/Right arrow submenu navigation inside `ActionMenu` — the menu
  grammar keeps Up/Down walk, Return invoke/toggle, Escape step-back;
  arrow navigation needs keymap preset rows (the keymap-wave
  discipline). Home: `#1789`.
- The task-detail labels picker's dropdown spelling (§US-26's
  surface) — the in-menu submenu is this batch's multi-toggle
  surface; the detail view keeps its overlay (chips + `LabelManage`).
  Home: `#1104` (the dropdown spelling stays linked until ruled; the
  in-menu variant satisfies the multi-toggle demand).
- A kiosk toolbar pill — the appliance keeps the status-bar chip
  (display-only posture, no interactive jump target). Home: `#1707`
  (the ruling's kiosk posture question).
- A habit-row tracked accent — the habit row's running state is
  already the elapsed chip (D-TU3). Home: `#1707` (recorded ruling;
  no new surface).
- A batched whole-set label commit (`TaskChanges` labels field) —
  toggles dispatch live per label; the engine's OR-set idempotence
  and per-toggle undo granularity carry the semantics (recorded
  decision, no new issue).
- A wrap/grid layout for many labels — the submenu page inherits the
  ActionMenu Flickable's scroll + cap (the #1184 curation law); no
  new widget.

## 2. Capability × surface matrix

<!-- Rows: every verb on every entity this feature touches — CREATE VERBS
ENUMERATED BY DEFAULT. Cells: D display, E edit, C create, X remove +
story ID. "—" = deliberately absent; every "—" on a core verb needs a
ruling below. Platform-qualify where kiosk differs: "E (desktop)".
Header row is a parser contract — do not rename or reorder columns. -->

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| tracking.pill_jump | E (desktop) US-1, US-2 | E (desktop) US-1, US-2 | E (desktop) US-1, US-2 | E (desktop) US-1 | E (desktop) US-1 | — (R-6) | — (R-3) |
| tracking.pill_stop | E (desktop) US-3 | E (desktop) US-3 | E (desktop) US-3 | E (desktop) US-3 | E (desktop) US-3 | — (R-6) | U (existing `track stop`) |
| task.tracked_highlight | D (both) US-4 | — (R-5) | D (both) US-4 | — (R-5) | — (R-5) | — (R-6) | — (R-3) |
| task.label_toggle_menu | E (desktop; kiosk greyed) US-5, US-6 | — (R-5) | E (desktop) US-5, US-6 | — (R-5) | — (R-5) | — (R-6) | U (existing label verbs) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | `tracking.pill_jump`/`pill_stop` absent on kiosk | The appliance is non-interactive; the status-bar chip remains its tracking display (the D-T16 kiosk posture stands). | `#1707` |
| R-2 | `tracking.pill_jump`/`pill_stop` absent at the compact breakpoint | The status-bar chip is the narrow-view answer (it survives every breakpoint); no duplicate indicator. | `#1707` |
| R-3 | No CLI surface for the pill, the highlight, or the in-menu submenu | Chrome and menu presentation; the CLI keeps its existing `track start/stop` and label verbs. | this plan (structural) |
| R-4 | Habit rows carry no tracked accent | A habit's running state is already the elapsed chip on the row (D-TU3); a second indicator would duplicate one row's fact. | `#1707` |
| R-5 | No card accent or Labels submenu on TaskDetail/Review/Settings | The highlight addresses card surfaces (board cards + today rows); the detail view's label surface is the overlay (chips + `LabelManage`), and Review/Settings carry no task cards or task context menus. | `#1104`, `#1707` |
| R-6 | All four capabilities absent while Capture holds | The capture overlay covers the chrome band and masks the chain; no chrome affordance dispatches under it. | this plan (structural, the modal law) |

## 3. User stories

### US-1 — Toolbar pill shows the tracked task and jumps to it

- **Story**: As a desktop user with a running task timer, I want a
  pill in the toolbar naming the tracked task and its elapsed time,
  and clicking it to take me to that task's card on its board with
  the row focused and scrolled into view, so that I can find my way
  back to what I am working on without hunting boards.
- **Platforms**: desktop (regular/expansive breakpoints; compact and
  kiosk keep the status-bar chip)
- **Entry points**: the toolbar tracking pill (`tracking-pill-clicked`
  → `ActionId::NavShowTracked`, slug `nav.show-tracked`); no preset
  chord (the palette-only posture — the id is first class for config
  overrides, never a menu row)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an open task entry, When the desktop renders at a
    regular/expansive width, Then the pill is visible with the entry's
    title snapshot + minute-bucketed elapsed, and the status-bar chip
    is hidden (relocate, not duplicate) — verified by journey test.
  - AC-2: Given the same state at the compact breakpoint or on kiosk,
    Then the pill is absent and the status-bar chip shows exactly as
    today — verified by journey test.
  - AC-3: Given the pill visible, When the user clicks it, Then the
    board view mounts with the tracked task selected/focused and the
    focus-scroll hint seeks its column/row — verified by journey test.

### US-2 — Toolbar pill jump for a tracked habit lands on Today ▸ Habits

- **Story**: As a desktop user with a running habit timer, I want the
  pill to name the habit and clicking it to land on the Today view
  with that habit's row focused, so that habits get the same
  find-my-way-back jump tasks have.
- **Platforms**: desktop
- **Entry points**: the toolbar tracking pill (same
  `ActionId::NavShowTracked` route; the adapter resolves the subject
  family and picks the landing)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an open habit entry (newest open across both
    families wins — the `tracking_chip` law), When the user clicks
    the pill, Then the Today view mounts with that habit row the walk
    landing (emphasis ring) and the focus-scroll hint seeks the
    habits section — verified by journey test.

### US-3 — Toolbar pill stop affordance closes the entry

- **Story**: As a desktop user, I want a stop control on the pill so
  that I can stop tracking without switching views, exactly as the
  status-bar chip's stop works today.
- **Platforms**: desktop (the pill's stop replaces the chip's stop at
  regular/expansive; compact/kiosk keep the chip's stop)
- **Entry points**: the pill's trailing stop control
  (`tracking-pill-stop-clicked`, aliasing the existing
  `tracking-chip-stop-clicked` seam — one StopTracking route, no
  parallel path)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the pill visible, When the user clicks the stop
    control, Then `StateCommand::StopTracking` dispatches (closing
    every open entry — the Batch 2a global-stop law), and the pill
    (or chip) disappears on the next pass — verified by journey test.

### US-4 — The tracked task's card carries a distinct highlight

- **Story**: As a user (desktop or kiosk), I want the card of the
  currently tracked task visibly marked with an accent that is
  clearly NOT the selection/focus ring, so that I can tell "this card
  has the open timer" apart from "this card is selected".
- **Platforms**: both (display is not an edit verb — renders on kiosk)
- **Entry points**: none (display-only; derived per pass over the
  open entry's subject — no UI-held state)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an open task entry, When the task's card renders on
    the board or Today, Then the card carries the tracked accent
    (a left-edge accent bar in the sync-active info-family tone)
    simultaneously distinguishable from the selection/anchor ring,
    the emphasis ring, and the hover lift — verified by journey test
    (typed flag) plus golden comparison (pixels).
  - AC-2: Given the entry closes (stop, log, or tombstone), When the
    next pass renders, Then the accent is gone — verified by journey
    test.

### US-5 — Labels submenu on a single task's context menu

- **Story**: As a desktop user, I want a `Labels ▸` entry on a task
  card's context menu that opens the board's labels as swatch + name
  rows with check marks showing each label's assignment on the task,
  and clicking a row toggles it in place without closing the menu, so
  that I can set several labels in one interaction.
- **Platforms**: desktop (kiosk renders the rows greyed — the
  greyed-affordance law — and refuses the dispatch)
- **Entry points**: the task card context menu's `Labels ▸` parent
  row (board cards, stack-detail cards, today rows); keyboard parity:
  Up/Down to the parent, Return opens, Up/Down + Return toggles in
  place, Escape steps back
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the subject's board carries live labels, When the
    menu opens, Then the `Labels ▸` parent renders (after the other
    families, before the destructive pin) and activating it shows one
    row per live label in canonical order, each with its colour
    swatch, title, and check state (checked = assigned on the task,
    unchecked = not; the mixed state never renders on a
    single-subject menu) — verified by journey test.
  - AC-2: Given the submenu page open, When the user clicks a row
    (or presses Return on it), Then exactly one
    `StateCommand::AssignLabel` or `StateCommand::UnassignLabel`
    dispatches for that label and the menu STAYS open; after the
    engine applies, the row's check state flips in place — verified
    by journey test.
  - AC-3: Given the subject's board carries no live labels, Then the
    `Labels ▸` parent is withheld entirely (the empty-page cascade) —
    verified by journey test.
  - AC-4: Given kiosk, Then the label rows render greyed and a
    toggle attempt dispatches nothing — verified by journey test.

### US-6 — Labels submenu under a multi-selection is tri-state

- **Story**: As a desktop user with several tasks selected, I want
  the same `Labels ▸` submenu where each label's check state is
  tri-state over the selection — checked when every member has it,
  unchecked when none, and a mixed mark when some do — and toggling
  applies to the whole selection, so that I can label a batch of
  tasks at once.
- **Platforms**: desktop (kiosk greyed as US-5)
- **Entry points**: the multi-selection context menu's `Labels ▸`
  parent row (a selection-member right-click)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a selection whose members disagree on a label, When
    the submenu page renders, Then that label's row shows the mixed
    mark; uniform rows show checked/unchecked — verified by journey
    test.
  - AC-2: Given a checked row under a selection, When the user
    toggles it, Then `StateCommand::UnassignLabel` dispatches for
    every member (one command per member); given an unchecked or
    mixed row, `StateCommand::AssignLabel` dispatches for every
    member (the fill-first convention: mixed resolves to assigned-
    everywhere, and a second toggle then clears everywhere) — the
    menu stays open — verified by journey test.

### US-7 — Trailing `Manage labels…` opens the labels overlay

- **Story**: As a desktop user at a card context menu, I want a
  trailing `Manage labels…` entry inside the Labels submenu so that
  the roster (create/rename/colour/delete) is reachable from the card
  without visiting the board menu or the detail view — the `#938`
  ask.
- **Platforms**: desktop (kiosk greys the entry; the overlay opener
  refuses on kiosk — the existing `LabelsOpen` gate)
- **Entry points**: the `Manage labels…` row (last row of the Labels
  submenu page); routes the existing `ActionId::LabelManage`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a single-subject task menu, When the user activates
    `Manage labels…`, Then the menu closes and the labels overlay
    mounts over the subject task (assignment-toggles posture) —
    verified by journey test.
  - AC-2: Given a multi-selection menu, When the user activates
    `Manage labels…`, Then the labels overlay mounts roster-only over
    the selection's board (no subject task) — verified by journey
    test.
  - AC-3: Given kiosk, Then the `Manage labels…` row renders greyed
    and activating it dispatches nothing — verified by journey test.

## 4. Journey specs

### US-1 — Toolbar pill shows the tracked task and jumps to it

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | `toolbar.slint` tracking pill (desktop, regular/expansive) | Open the app with an open task entry | — display only | Pill renders title snapshot + minute-bucketed elapsed; the status-bar chip is hidden while the pill shows; re-renders on the wall-minute repaint | Entry closes → pill unmounts and the chip (compact/kiosk) or nothing (desktop idle) shows; deleted task keeps the title snapshot until the entry closes (the D-T2 snapshot law) |
| US-1/S2 | Toolbar pill body | Click the pill | `ActionId::NavShowTracked` | Board view mounts with the tracked task focused/selected; the focus-scroll hint seeks the card's column/row; already-on-target clicks re-focus and re-seek (idempotent) | Stale/dead subject at dispatch → typed no-op (the `show_task` stale rule); kiosk dispatch → typed refusal (unreachable affordance) |
| US-1/S3 | Compact width or kiosk | Render with an open entry | — display only | Pill absent; status-bar chip + stop show byte-identically to today | None (display fact) |

### US-2 — Toolbar pill jump for a tracked habit lands on Today ▸ Habits

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Toolbar pill body (habit subject) | Click the pill while the newest open entry is a habit's | `ActionId::NavShowTracked` | Today view mounts with the habit row as the walk landing (emphasis ring) and the focus-scroll hint seeks the habits page slot; a focused task cursor clears (the exclusivity law) | Stale habit → typed no-op; a task entry outlives the habit entry → the pill flips to the task subject and US-1/S2's landing applies |

### US-3 — Toolbar pill stop affordance closes the entry

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Toolbar pill trailing stop control | Click stop | `StateCommand::StopTracking` (via the existing chip-stop route) | Every open entry closes (the Batch 2a global-stop law); the pill unmounts; the tracked-card accent clears on the next pass | Command channel saturated → the drop is logged and the pill stays (the typed backstop; retry is the recovery) |

### US-4 — The tracked task's card carries a distinct highlight

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | `task-card.slint` left-edge accent (board cards + today rows) | Start tracking a visible task | `StateCommand::StartTracking` (existing verb) | The tracked card renders the accent bar while selected/hovered/anchored states may coexist — accent ≠ ring ≠ hover at every combination | None (display fact); the accent clears when the entry closes (US-3/S1) or the card dies |

### US-5 — Labels submenu on a single task's context menu

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-5/S1 | Task card context menu `Labels ▸` parent | Right-click a card, activate `Labels ▸` | — display only (submenu mount) | The submenu page mounts: one row per live board label (canonical order), swatch + title + check state; Up/Down walk, Return opens the parent | A label deleted under the open menu → the page re-derives and the row drops; no live labels at open → the parent is withheld |
| US-5/S2 | Labels submenu label row | Click a row (or Return on it) | `StateCommand::AssignLabel` or `StateCommand::UnassignLabel` (one, per the row's state) | The menu stays open; after the engine applies, the row's check state flips in place; every toggle is its own undo step | Kiosk: rows greyed, dispatch refused typed; command channel saturated → logged drop, menu stays, state unchanged |
| US-5/S3 | Labels submenu page | Press Escape | — navigation | The page steps back to the task menu root (cursor restored on the parent row); second Escape closes the menu | None (the existing MenuBack ladder) |
| US-5/S4 | Labels submenu label rows (kiosk) | Render the page on kiosk; attempt a toggle | — display only; a dispatch attempt routes nothing | Rows render greyed (the greyed-affordance law); a toggle attempt dispatches zero commands | None (the typed refusal is terminal — the overlay class's kiosk posture) |

### US-6 — Labels submenu under a multi-selection is tri-state

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-6/S1 | Multi-selection context menu `Labels ▸` parent | Shift/ctrl-select tasks, right-click a member, activate `Labels ▸` | — display only (submenu mount) | Tri-state rows over the members: checked (all), unchecked (none), mixed (some) with the mixed mark; roster from the anchor member's board | The selection disarms (members vanish) → the menu closes (the #927 reconciliation law) before any toggle |
| US-6/S2 | Labels submenu label row (mixed or unchecked) | Toggle the row | `StateCommand::AssignLabel` × members | Every member gains the label (fill-first); the row flips to checked after the engine applies; the menu stays open | Kiosk refusal as US-5/S2; a member dying mid-round-trip → its command is the engine's typed no-op |
| US-6/S3 | Labels submenu label row (checked) | Toggle the row | `StateCommand::UnassignLabel` × members | Every member loses the label; the row flips to unchecked; the menu stays open | As US-6/S2 |

### US-7 — Trailing `Manage labels…` opens the labels overlay

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-7/S1 | Labels submenu `Manage labels…` row (single subject) | Activate the row | `ActionId::LabelManage` | The menu closes; the labels overlay mounts over the subject task (assignment toggles) — the landed `LabelsOpen` arm | Kiosk: row greyed, dispatch refused (the existing kiosk gate) |
| US-7/S2 | Labels submenu `Manage labels…` row (multi-selection) | Activate the row | `ActionId::LabelManage` | The menu closes; the labels overlay mounts roster-only over the selection's board (no subject) — the landed board-mount arm | No live board at dispatch → typed inert (the arm's refusal) |

## 5. Interaction flows

```mermaid
flowchart LR
    subgraph Pill["Toolbar tracking pill (desktop, regular/expansive)"]
        Body["Pill body: title · elapsed"] -->|US-1/S2 task| Board["Board: tracked card focused + seeked"]
        Body -->|US-2/S1 habit| Today["Today: habit row landing + seek"]
        Stop["Pill stop control"] -->|US-3/S1| Stopped["Entry closed: pill + accent clear"]
    end
    Chip["Status-bar chip (compact + kiosk, unchanged)"]
    Pill -.relocates.-> Chip
    Card["Tracked card accent (any breakpoint, both platforms)"]
```

```mermaid
flowchart TD
    RC["Card context menu (task subject)"] -->|US-5/S1| L["Labels page"]
    MC["Multi-selection menu"] -->|US-6/S1| L
    L -->|US-5/S2 toggle| T["Assign/Unassign in place; menu stays open"]
    L -->|US-6/S2-S3 tri-state toggle| T
    T --> L2["Page re-derives: check state flips"]
    L -->|US-7/S1-S2| M["Manage labels… → overlay (task or roster mount)"]
    L -->|US-5/S3 Escape| RC2["Back to menu root"]
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `crates/taskboard-ui-slint/ui/compositions/toolbar.slint` | `ActionChip` (pill body) | `tracking-pill-clicked` | `on_tracking_pill_clicked` | `ActionId::NavShowTracked` | — | — | US-1/S2 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us1_s2_pill_click_jumps_to_tracked_task` |
| W-2 | `crates/taskboard-ui-slint/ui/compositions/toolbar.slint` | stop `TouchArea` (IconKind.stop); the toolbar's `tracking-pill-stop-clicked` aliases this callback at the host — one StopTracking route, no new seam | `tracking-chip-stop-clicked` | re-uses `on_tracking_chip_stop_clicked` | — | `StateCommand::StopTracking` | — | US-3/S1 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us3_s1_pill_stop_closes_entry` |
| W-3 | `crates/taskboard-ui-slint/ui/app-window.slint` + `crates/taskboard-ui-slint/ui/compositions/status-bar.slint` | StatusBar forwarding (chip hidden while the pill shows) | — | — | — | — | — | US-1/S1, US-1/S3 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us1_s1_pill_visible_desktop_chip_hidden_compact_kiosk` |
| W-4 | `crates/taskboard-ui-slint/ui/widgets/task-card.slint` | tracked accent (left-edge bar) | — | — | — | — | — | US-4/S1 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us4_s1_tracked_card_accent_distinct_from_ring` |
| W-5 | `crates/taskboard-ui-slint/src/menu.rs` (projection) + `crates/taskboard-ui-slint/ui/compositions/action-menu.slint` (rows) | `Labels ▸` parent row + tri-state label rows (`MenuRow` swatch/mixed) | `menu-entry-invoked` | `activate_submenu` labels page | — | — | parent = the task page's family index | US-5/S1 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us5_s1_labels_parent_opens_tri_state_page` |
| W-6 | `crates/taskboard-ui-slint/src/adapter/` (toggle arm + refresh pass) | label row toggle | `menu-entry-invoked` | `invoke_entry` labels arm + the `#1008` re-projection seam's labels adoption (the compact spelling `menu-submenu-entry-invoked` funnels the same `invoke_entry`) | — | `StateCommand::AssignLabel` ; `StateCommand::UnassignLabel` | label row = the adapter's `menu_label_ids` index (mounted while the page is open) | US-5/S2, US-6/S2, US-6/S3 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us5_s2_toggle_dispatches_and_flips_in_place` |
| W-7 | `crates/taskboard-ui-slint/ui/compositions/action-menu.slint` | `Manage labels…` trailing row | `menu-entry-invoked` | `invoke_entry` → `route_menu_action` | `ActionId::LabelManage` | — | the labels page's last index | US-7/S1, US-7/S2 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us7_s1_manage_row_routes_overlay_per_subject` |
| W-8 | `crates/taskboard-ui-slint/src/view_state.rs` (habit landing intent) | — | — | internal (`ShowTracked` interpret arm) | `ActionId::NavShowTracked` | — | — | US-2/S1 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us2_s1_pill_click_habit_lands_today_habits_row` |
| W-9 | `crates/taskboard-ui-slint/src/menu.rs` (kiosk verdicts) | label rows + Manage row (kiosk greyed) | — | the labels page builder's kiosk posture | — | — | — | US-5/S4 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us5_s4_kiosk_rows_greyed_and_inert` |
| W-10 | `crates/taskboard-ui-slint/src/presentation.rs` (tri-state fold) | tri-state rows over a selection | — | — | — | — | — | US-6/S1 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us6_s1_multi_tri_state_rows` |
| W-11 | `crates/taskboard-ui-slint/ui/compositions/action-menu.slint` (kiosk grey) | `Manage labels…` row (kiosk) | — | the existing `LabelsOpen` kiosk gate | — | — | — | US-7/S3 | `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs::us7_s3_kiosk_manage_row_greyed_and_inert` |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| ActionId | `NavShowTracked` (slug `nav.show-tracked`) | No payload — the adapter resolves the newest open entry's subject via the shared `tracking_chip` derivation (chip, pill, badge, and jump can never disagree) | US-1/S2, US-2/S1 |
| UiEffect | `ShowTracked` | No payload; the interpret arm splits task (board jump) vs habit (Today landing) | US-1/S2, US-2/S1 |
| StateCommand | (none — unchanged) | `AssignLabel`/`UnassignLabel` (existing) carry the toggles; `StopTracking` (existing) carries the pill stop; zero SQLite change, zero files-sync wire change, zero new engine commands | US-3, US-5, US-6 |

## 8. Verification plan

- **Journey tests** (step-ID-named, in
  `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs`):
  - `us1_s1_pill_visible_desktop_chip_hidden_compact_kiosk`
  - `us1_s2_pill_click_jumps_to_tracked_task`
  - `us2_s1_pill_click_habit_lands_today_habits_row`
  - `us3_s1_pill_stop_closes_entry`
  - `us4_s1_tracked_card_accent_distinct_from_ring`
  - `us5_s1_labels_parent_opens_tri_state_page`
  - `us5_s2_toggle_dispatches_and_flips_in_place`
  - `us5_s4_kiosk_rows_greyed_and_inert`
  - `us6_s1_multi_tri_state_rows`
  - `us6_s2_s3_multi_toggle_fills_or_clears_all_members`
  - `us7_s1_manage_row_routes_overlay_per_subject`
  - `us7_s3_kiosk_manage_row_greyed_and_inert`
  - Multi-step bindings (US-1/S3, US-5/S3, US-6/S1, US-6/S2, US-6/S3,
    US-7/S2 ride the paired tests above; the US-6/S2–S3 bindings
    disambiguate the bare step tokens against the shared journeys
    corpus):
    bound-test: US-1/S3 -> m2b_tracking_pill_and_labels_journeys.rs::us1_s1_pill_visible_desktop_chip_hidden_compact_kiosk
    bound-test: US-5/S3 -> m2b_tracking_pill_and_labels_journeys.rs::us5_s1_labels_parent_opens_tri_state_page
    bound-test: US-6/S1 -> m2b_tracking_pill_and_labels_journeys.rs::us6_s1_multi_tri_state_rows
    bound-test: US-6/S2 -> m2b_tracking_pill_and_labels_journeys.rs::us6_s2_s3_multi_toggle_fills_or_clears_all_members
    bound-test: US-6/S3 -> m2b_tracking_pill_and_labels_journeys.rs::us6_s2_s3_multi_toggle_fills_or_clears_all_members
    bound-test: US-7/S2 -> m2b_tracking_pill_and_labels_journeys.rs::us7_s1_manage_row_routes_overlay_per_subject
- **Seam tests**: `on_tracking_pill_clicked` joins `seam_inventory.rs`;
  the existing `on_tracking_chip_stop_clicked`,
  `on_menu_entry_invoked`, `on_menu_submenu_entry_invoked` seams keep
  their names (the pill stop re-uses the chip-stop route).
- **Fold/presentation tests** (typed, never label text):
  - `presentation.rs::tracking_pill_visible` (desktop yes, compact/kiosk no, no entry no)
  - `presentation.rs::label_menu_rows` tri-state fold (all / none / some members; single subject never mixed; tombstoned labels dropped; foreign-board labels dropped)
  - `menu.rs::labels_submenu_page` shape (canonical order, trailing Manage row, kiosk greyed verdicts, empty-roster cascade)
  - `models.rs` push tests (`tracking-pill-visible`, the card model's `tracked` fact)
- **Kiosk gates**: `us1_s1_*` (pill absent, chip unchanged),
  `us5_s4_kiosk_rows_greyed_and_inert` (rows greyed, dispatch
  refused), `us7_s3_kiosk_manage_row_greyed_and_inert`; the card
  accent renders on kiosk (display-only, asserted in `us4_s1_*`).
- **Manual**: accent-vs-ring-vs-hover distinctness at light + dark
  (the stage-3 walkthrough covers it); pill placement feel between the
  inbox chip and the menu button; mixed-mark legibility; golden
  review of the refreshed toolbar-bearing corpus.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-m2b-tracking-pill-and-labels-submenu-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
      (`docs/ux-surface-census.org`: the toolbar pill rows, the
      tracked-highlight cells, the `task.label_toggle_menu` row)
- [ ] Non-goals filed as backlog issues
