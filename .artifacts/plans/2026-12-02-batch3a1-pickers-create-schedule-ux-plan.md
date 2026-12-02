# [Plan] UX Journey Plan — Batch 3a-1: target-board pickers, remote board create confirm & start-today verb

<!--
How to use: copy of `.artifacts/templates/ux-journey-plan.md` (guidance
preserved per the template's law).

A UX journey plan is written BEFORE the dispatch plan that chunks the
feature (the dispatch plan's Origin must cite this file). It plans the
user-visible capability: stories, journeys, flows, and the wiring
contract. No implementation decisions beyond the command contract.
Full law: docs/ux_planning.org; trigger rule: AGENTS.md §7.

Sections 2, 4, 6, 7 use fixed table headers AND fixed level-2 heading
titles — scripts/ux-coverage.sh parses them. Do not rename columns or
section headings. Step IDs are greppable tokens; tests embed them in
snake_case (US-51/S1 -> us51_s1). Cells avoid `|`.
-->

- **Date**: 2026-12-02
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for Batch 3a-1 (operator-accepted design rulings 18a, 19a,
  20a, 23a covering issues #813, #1314, #820, #1448). No implementation
  decisions beyond the command contract.
- **Origin**: Operator-accepted Design Batch 3a-1 (2026-12-02 rulings
  18a/#813, 19a/#1314, 20a/#820, 23a/#1448); paired Stage-2 plan at
  `.artifacts/plans/2026-12-02-batch3a1-pickers-create-schedule-plan.md`
- **Status**: ACCEPTED — operator rulings 18a, 19a, 20a, 23a accepted
  verbatim 2026-12-02; Stage 2 may implement directly from this plan
- **Surfaces touched**: `crates/taskboard-ui-slint/ui/compositions/capture-overlay.slint`,
  `crates/taskboard-ui-slint/ui/compositions/habits.slint`,
  `crates/taskboard-ui-slint/ui/views/today-view.slint`,
  `crates/taskboard-ui-slint/ui/views/settings-view.slint`,
  `crates/taskboard-ui-slint/ui/widgets/dropdown.slint`,
  `crates/taskboard-ui-slint/ui/app-window.slint`,
  `crates/taskboard-ui-slint/src/actions.rs`,
  `crates/taskboard-ui-slint/src/menu.rs`,
  `crates/taskboard-ui-slint/src/router.rs`,
  `crates/taskboard-ui-slint/src/presentation.rs`,
  `crates/taskboard-ui-slint/src/view_state.rs`,
  `crates/taskboard-ui-slint/src/keyscope.rs`,
  `crates/taskboard-ui-slint/src/adapter/`
- **Platform scope**: desktop (kiosk parity per story below: capture
  overlay, habit creation, Settings connection edits, and task quick
  verbs remain desktop-only or kiosk-gated per existing laws)
- **Test-root**: crates/taskboard-ui-slint/tests

## 1. Scope & goals

Four operator-accepted UX improvements landing together as Batch 3a-1:

1. **Capture funnel target-board picker (#813, ruling 18a):** Desktop
   users can route quick-captured tasks directly to any live board (as
   well as the default `Inbox (global)`) via an inline target `Dropdown`
   inside `CaptureOverlay`. Zero extra keystrokes for the default Inbox
   path (`Return` commits directly into Inbox); `Tab` reaches the target
   picker; the chosen target stays sticky within an open capture session
   for rapid-fire braindumps and resets to `Inbox (global)` when the
   overlay closes; the hint caption updates dynamically to echo the
   active target. Reuses existing `StateCommand::CaptureTask { title,
   board }` (zero domain or CLI changes).
2. **Habit create target-board picker on Today (#1314, ruling 19a):** On
   multi-board desktops (`live_boards.len() > 1`), Today's inline habit
   create form (`HabitsSection`) displays a compact target-board
   `Dropdown` on a second row, pre-selected to the first live board
   (preserving the D-4 default law) and re-validated against live boards
   at commit. Shares the live-board picker projection helper with #813.
   On single-board desktops, the extra row does not mount.
3. **Settings remote-board create affordance clarity (#820, ruling
   20a):** Formally rules the two board-create grammars deliberately
   distinct (Board = compose a blank local board by typed name;
   Settings = mirror & bind an already-named remote board) and replaces
   the immediate `"Create local board"` click on unbound remote rows
   with an honest `"Create & bind local copy"` label plus a
   Disconnect-style 1-step confirm strip (`Confirm create` / `Cancel`)
   previewing the mirrored remote board's name.
4. **Start-only `ActionId::TaskStartToday` quick verb (#1448, ruling
   23a):** Adds a single menu-only (NOT in the 4-icon quick bar)
   `ActionId::TaskStartToday` (`"Start today"`, `TASK_CONTEXTS`, single
   and multi-select) that stamps `TaskChanges { scheduled:
   Some(Some(today_first)), ..Default::default() }` and leaves any
   existing `duedate` untouched. Also updates the stale pre-#1428
   descriptions on `TaskScheduleToday` and `TaskScheduleTomorrow`.

Non-goals, each with a home:

- **Reassigning an existing habit's owning board in the habit editor** —
  separate medium feature; homed on **#1766**.
- **CLI `--board` capture parity or domain `CaptureTask` schema
  changes** — `StateCommand::CaptureTask { title, board }` and CLI
  capture already exist; zero domain/CLI delta in ruling 18a (recorded
  on **#813**).
- **Unifying Settings remote-board mirror creation to a typed-name
  compose field** — explicitly ruled against by operator ruling 20a
  (distinct grammars; recorded on **#820** and ruling R-3 below).
- **Dedicated keymap chords or quick-bar icon for `TaskStartToday`** —
  explicitly ruled menu-only (not in the 4-icon quick bar) by operator
  ruling 23a to avoid crowding the 4-icon bar and chord space (recorded
  on **#1448** and ruling R-5 below).
- **Start-only tomorrow variant (`TaskStartTomorrow`)** — not requested
  in ruling 23a; users set arbitrary start dates via `TaskScheduledEdit`
  (recorded on **#1448**).

## 2. Capability × surface matrix

<!-- Rows: every verb on every entity this feature touches — CREATE VERBS
ENUMERATED BY DEFAULT. Cells: D display, E edit, C create, X remove +
story ID. "—" = deliberately absent; every "—" on a core verb needs a
ruling below. Platform-qualify where kiosk differs: "E (desktop)".
Header row is a parser contract — do not rename or reorder columns. -->

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| task.capture_to_board | — | — | — | — | — | C (desktop) US-51 | — |
| habit.create_on_board | — | — | C (desktop) US-52 | — | — | — | — |
| board.create_local_from_remote | — | — | — | — | C (desktop) US-53 | — | — |
| task.start_today | E (desktop) US-54 | E (desktop) US-54 | E (desktop) US-54 | — | — | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | `task.capture_to_board` lives only on the Capture modal (invocable from any desktop view via `CaptureQuick`), absent on kiosk and unchanged on CLI | Quick capture is a single global modal overlay reachable from every desktop surface; kiosk is passive-display (capture refused). `StateCommand::CaptureTask { title, board }` already supports board targeting on CLI with zero delta (ruling 18a) | #813 |
| R-2 | `habit.create_on_board` lives on Today only (desktop), and the board picker mounts only when `live_boards.len() > 1`; habit board reassignment on edit stays absent here | Today is the app's habits surface; single-board desktops need zero extra picker chrome and stay on the D-4 first-live-board default; kiosk never mounts the create form. Moving an existing habit between boards is separate scope (ruling 19a) | #1314, #1766 |
| R-3 | Two deliberately distinct board-create grammars: Board composes a blank local board by typed name; Settings mirrors & binds an already-named remote board behind a 1-step confirm strip | Composing a new local board requires naming it, whereas mirroring an existing remote board already has an authoritative remote title and binds immediately — a 1-step Disconnect-style confirm strip provides preview and recovery without an artificial text field (ruling 20a) | #820 |
| R-4 | `task.start_today` is absent from Review, Settings, Capture, CLI, and kiosk; StackDetail inherits it via `TASK_CONTEXTS` | Review, Settings, and Capture do not host task context menus; kiosk is passive-display; CLI already sets `--scheduled` directly. `TASK_CONTEXTS` covers Board, Today, StackDetail, and TaskDetail consistently with `TaskScheduleToday` (ruling 23a) | #1448 |
| R-5 | `ActionId::TaskStartToday` is menu-only: excluded from the 4-icon quick bar and without dedicated preset chords (keyboard-first law §2.7 rare-verb exception) | Ruling 23a keeps the quick bar at 4 uncluttered icons (Schedule today, Schedule tomorrow, Unschedule, Track); the start-only variant is a secondary scheduling nuance reachable via keyboard through `AppMenu` / `RowMenuRequested` + menu walk (satisfying `docs/ux_planning.org` §2.7 focus/menu reachability) | #1448 |

## 3. User stories

### US-51 — Route quick-captured tasks to Inbox or any live board (#813, ruling 18a)

- **Story**: As a desktop user opening quick capture, I want to keep
  pressing `Return` for zero-extra-keystroke Inbox capture while having
  an inline target-board picker reachable via `Tab` or click that stays
  sticky for the open session, so that I can braindump directly into a
  specific project board without triaging later.
- **Platforms**: desktop (kiosk keeps capture inert)
- **Entry points**: `ActionId::CaptureQuick` (from any desktop view) →
  `CaptureOverlay` target `Dropdown` (`Tab` or pointer click) →
  `capture-target-picked(int)` + `capture-accepted()`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given `CaptureOverlay` opens over a workspace with live
    boards, When the user types a title and presses `Return` without
    touching the picker, Then `StateCommand::CaptureTask { title, board:
    None }` dispatches and the target indicator reports Inbox — verified
    by journey test.
  - AC-2: Given `CaptureOverlay` is open, When the user reaches the
    target `Dropdown` (`Tab` or click) and picks live board B, Then the
    flyout mounts above `ModalDialogHost`, the typed draft survives
    focus moving off the title field, the target indicator flips off
    Inbox to board B, and subsequent `Return` commits dispatch
    `StateCommand::CaptureTask { title, board: Some(B) }` repeatedly
    within the same open session — verified by journey test.
  - AC-3: Given the target dropdown is open inside `CaptureOverlay`,
    When the user presses `Escape` or clicks outside the flyout, Then
    only the dropdown closes while `CaptureOverlay` stays open; When
    `CaptureOverlay` closes (`Escape` or scrim click) and reopens, Then
    the target resets to `Inbox (global)` (`None`) — verified by journey
    test.
  - AC-4: Given a selected target board is deleted or archived while
    `CaptureOverlay` is open, When the next pass or commit runs, Then
    the target re-validates against `live_boards(&state)` and falls back
    cleanly to `Inbox (global)` (`None`) — verified by journey test and
    pure projection unit test.

### US-52 — Choose the target board when creating a habit on Today (#1314, ruling 19a)

- **Story**: As a desktop user with multiple live boards creating a
  habit from the board-free Today view, I want a compact target-board
  picker inside the inline habit create form pre-selected to the first
  live board, so that new habits land on the intended board without
  switching views.
- **Platforms**: desktop (kiosk keeps habit create unmountable)
- **Entry points**: Today view → `HabitsSection` `+` button
  (`habits-create-asked`) or `ActionId::HabitCreate` → inline create
  form row 2 `Dropdown` (`habits-create-board-picked(int)`) →
  `habits-create-confirmed`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a workspace with 1 live board, When the habit create form
    opens on Today, Then the board picker row is not mounted and
    committing dispatches `StateCommand::CreateHabit` targeting that
    sole live board (D-4 law) — verified by journey test.
  - AC-2: Given a workspace with 2+ live boards `[A, B]`, When the habit
    create form opens on Today, Then the board picker mounts
    pre-selected to `A` (index 0, D-4 law); picking `B` and committing
    dispatches `StateCommand::CreateHabit { board: B, .. }` and resets
    the picker to default on next open — verified by journey test.
  - AC-3: Given board `B` is picked and then deleted or archived before
    commit, When commit runs, Then the commit seam re-validates against
    fresh `live_boards(&state)` and never creates a habit on a dead or
    archived board (disarming silently if zero live boards remain;
    falling back/refreshing cleanly if another live board exists);
    pressing `Escape` while the dropdown is open closes only the
    dropdown, and a second `Escape` disarms the create form — verified
    by journey test.

### US-53 — Confirm before creating and binding a local copy of a remote board (#820, ruling 20a)

- **Story**: As a desktop user configuring a Nextcloud Deck connection
  in Settings, I want the unbound remote board action to clearly state
  `"Create & bind local copy"` and open a 1-step confirmation strip
  naming the remote board before creating and binding, so that I never
  accidentally spawn a bound local board from a single stray click.
- **Platforms**: desktop (Settings connection mutations are desktop-only)
- **Entry points**: Settings view → unbound remote board row →
  `"Create & bind local copy"` (`settings-create-clicked(int)`) → armed
  confirm strip (`settings-remove-confirmed(int)` /
  `settings-remove-cancelled()`)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an unbound remote board row in Settings, When the user
    clicks `"Create & bind local copy"`, Then the row becomes the single
    armed item (`item.armed == true`) and zero `UiRequest`s are
    dispatched — verified by journey test.
  - AC-2: Given the unbound remote board row is armed, When the user
    clicks `"Confirm create"`, Then the armed flag clears and exactly
    one `UiRequest::CreateLocalBoard { connector, remote, reply }`
    dispatches; once the reply and state update settle, the row renders
    bound — verified by journey test.
  - AC-3: Given the unbound remote board row is armed, When the user
    clicks `"Cancel"`, arms another item, leaves Settings, or triggers a
    stale/bound/busy index, Then the strip disarms cleanly with zero
    requests dispatched — verified by journey test.

### US-54 — Stamp today's start date without overwriting due date (#1448, ruling 23a)

- **Story**: As a desktop user triaging tasks that already have future
  deadlines, I want a menu-only `"Start today"` quick verb on single and
  multi-selected tasks that stamps only the scheduled start instant to
  today's window start while leaving any existing due date untouched, so
  that I can pull tasks into Today without clobbering their deadlines.
- **Platforms**: desktop (kiosk keeps task mutation menus gated)
- **Entry points**: Task context menu (single and multi-select) and Main
  menu → Task group page → `"Start today"` (`ActionId::TaskStartToday`)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a focused task with an existing future `duedate` (on
    Board, Today, StackDetail, or TaskDetail), When
    `ActionId::TaskStartToday` is invoked from the task context menu or
    main menu, Then `StateCommand::UpdateTask` dispatches with
    `TaskChanges { scheduled: Some(Some(today_first)), duedate: None,
    ..Default::default() }`, preserving the existing due date — verified
    by journey test and router unit test.
  - AC-2: Given multiple tasks selected on Board, When the multi-select
    context menu opens, Then `ActionId::TaskStartToday` appears in
    `TASK_CONTEXT_MULTI` ahead of destructive `ActionId::TaskDelete`
    (BF-W-N2) and invoking it dispatches one start-only `UpdateTask` per
    member in anchor order leaving every member's `duedate` untouched —
    verified by journey test.
  - AC-3: Given any single or multi-select task context menu, Then the
    4-icon quick bar excludes `ActionId::TaskStartToday` (4 icons
    unchanged); invoking `TaskStartToday` without a focused task yields
    `DispatchOutcome::NoTarget`; and `TaskScheduleToday` /
    `TaskScheduleTomorrow` registry entries accurately describe the
    #1428 start+due pair-write — verified by journey test, menu unit
    test, and `registry.snap`.

## 4. Journey specs

### US-51 — Capture funnel target-board picker

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-51/S1 | `CaptureOverlay` inside `ModalDialogHost` (`capture-field` focused, target `Dropdown` at index 0) | Opens capture (`CaptureQuick`), types title, presses `Return` | `StateCommand::CaptureTask` | Buffer clears, capture stays open in Insert mode, target indicator reads Inbox (`target-is-inbox == true`), thought lands in global Inbox with zero extra keystrokes | Empty/whitespace buffer closes capture without dispatching; `Escape` discards draft and closes |
| US-51/S2 | `CaptureOverlay` target `Dropdown` (`DropdownConsumer.capture-target`, `dropdown-host` above `ModalDialogHost`) | Presses `Tab` (or clicks dropdown), opens flyout, picks live board B | — (UI-local target selection, no engine command yet) | `capture-field` focus-loss does NOT close capture; `dropdown-host` paints and hit-tests above `ModalDialogHost`; `capture-target-picked(idx)` updates sticky target to board B, flips `target-is-inbox == false`, updates hint caption dynamically, preserves typed buffer | `Escape` or outside click while flyout is open closes only the dropdown (capture stays open, draft intact); stale out-of-range index is absorbed |
| US-51/S3 | `CaptureOverlay` `capture-field` with sticky board B selected | Types thought 1 + `Return`, types thought 2 + `Return`; optionally switches picker back to index 0 (`Inbox (global)`) | `StateCommand::CaptureTask` | Both commits dispatch `CaptureTask { title, board: Some(B) }` with target staying sticky across commits; picking index 0 restores `board: None` and `target-is-inbox == true` | Empty `Return` closes capture without committing; scrim outside-click commits non-empty draft to the active target and closes |
| US-51/S4 | `CaptureOverlay` dismissal & live-board re-validation | Presses `Escape` (or selected board B is deleted/archived while open, then commits or reopens) | — (close dispatches nothing; fallback commit dispatches `StateCommand::CaptureTask`) | `Escape` closes any open capture dropdown first, then closes capture and resets sticky target to `None` so next open defaults to `Inbox (global)`; deleted/archived board B re-validates against `live_boards(&state)` and falls back to `Inbox (global)` (`None`) | Foreign flow replacement (`settle_flow`) also closes capture and clears sticky target |

### US-52 — Habit create target-board picker on Today

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-52/S1 | Today view `HabitsSection` inline create form (1 live board) | Opens create form (`habits-create-asked`), enters title/quota, commits (`habits-create-confirmed`) | `StateCommand::CreateHabit` | Board picker row does NOT mount (`create-board-picker-visible == false`); commit targets sole live board (D-4 law) and closes form | Blank title or invalid quota returns `false` keeping form open and typed text intact; zero live boards disarms silently |
| US-52/S2 | Today view `HabitsSection` inline create form row 2 `Dropdown` (`DropdownConsumer.habit-create-board`, 2+ live boards) | Opens create form, opens board dropdown, picks board B (`habits-create-board-picked`), enters title, commits | `StateCommand::CreateHabit` | Picker mounts pre-selected to first live board (index 0, D-4); picking B updates label and selection; commit dispatches `CreateHabit { board: B, .. }`, closes form, and resets board pick to default for next open | Invalid quota/blank title keeps form and selected board B intact for correction; stale dropdown index absorbed |
| US-52/S3 | Today view `HabitsSection` create form escape & stale-board re-validation | Presses `Escape` with dropdown open, then `Escape` again (or selected board B vanishes before commit) | — (disarm/refusal dispatches nothing) | First `Escape` closes only the dropdown (`dropdown_ladder_declines` ahead of `habit_create_dismisses`); second `Escape` or Cancel disarms form and clears board pick; if board B vanishes before commit, re-validation resets to live board (or disarms if zero live boards) without emitting a command for a dead board; kiosk never mounts create | Both narrow and wide two-column Today layouts forward the picker identically |

### US-53 — Settings unbound remote-board create confirm strip

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-53/S1 | `SettingsView` unbound remote board row `"Create & bind local copy"` button | Clicks `"Create & bind local copy"` (`settings-create-clicked(index)`) | — (arming step; zero requests) | Row becomes the single armed item (`item.armed == true`); inline confirm strip mounts naming the remote board with `Confirm create` and `Cancel` buttons; zero requests sent | Clicking on a bound row, stale index, or while `SettingsModel.busy` is absorbed without arming or dispatching |
| US-53/S2 | `SettingsView` armed create-and-bind confirm strip `"Confirm create"` button | Clicks `"Confirm create"` (`settings-remove-confirmed(index)`) | `UiRequest::CreateLocalBoard` | Armed flag clears before send; exactly one `UiRequest::CreateLocalBoard { connector, remote, reply }` dispatches; busy dot pulses until reply settles and row renders bound | Typed `Err` reply surfaces via Settings status lane and clears busy gate; stale confirm index disarms silently with zero requests |
| US-53/S3 | `SettingsView` armed create-and-bind confirm strip `"Cancel"` button / displacement | Clicks `"Cancel"` (`settings-remove-cancelled`), arms another row, or leaves Settings | — (disarm only; zero requests) | Armed strip unmounts immediately with zero requests dispatched; arming another Settings item displaces the create strip cleanly (one armed subject surface-wide) | Leaving Settings view clears `armed_item` automatically so no stale strip survives re-entry |

### US-54 — Start-only `TaskStartToday` quick verb

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-54/S1 | Task context menu / Main menu Task group row `"Start today"` (`ActionId::TaskStartToday`) | Opens menu on a focused task (carrying an existing due date), invokes `"Start today"` | `StateCommand::UpdateTask` | Dispatches sparse `TaskChanges { scheduled: Some(Some(today_first)), duedate: None, ..Default::default() }`; task's start becomes today's window start while existing `duedate` stays untouched; menu closes | Closing menu with `Escape` or outside click dispatches nothing; `AppUndo` reverses the update cleanly |
| US-54/S2 | Multi-selection task context menu (`TASK_CONTEXT_MULTI`) row `"Start today"` | Selects 2+ tasks on Board, opens context menu on a member, invokes `"Start today"` | `StateCommand::UpdateTask` | `ActionId::TaskStartToday` renders ahead of destructive `ActionId::TaskDelete` (BF-W-N2); dispatches one start-only `UpdateTask` per member in anchor order leaving each member's `duedate` untouched | `Escape` or outside click closes menu with zero commands and preserves selection |
| US-54/S3 | Quick bar boundary, unfocused refusal & registry accuracy | Inspects single/multi quick bar, invokes `TaskStartToday` unfocused, checks registry metadata | — (boundary / `NoTarget` refusal) | 4-icon quick bar excludes `TaskStartToday` (4 icons unchanged); unfocused dispatch returns `DispatchOutcome::NoTarget` with zero commands; `TaskScheduleToday`/`TaskScheduleTomorrow` descriptions accurately describe the #1428 start+due pair-write | Kiosk keeps task mutation verbs gated; no preset chord collides because `TaskStartToday` is menu-only (R-5) |

## 5. Interaction flows

```mermaid
stateDiagram-v2
    [*] --> OpenInbox: CaptureQuick (target = None)
    OpenInbox --> OpenInbox: Return non-empty (CaptureTask board=None)
    OpenInbox --> DropdownOpen: Tab/click target Dropdown
    OpenBoard --> DropdownOpen: Tab/click target Dropdown
    DropdownOpen --> OpenInbox: Pick row 0 / Escape (was Inbox)
    DropdownOpen --> OpenBoard: Pick board B / Escape (was B)
    OpenBoard --> OpenBoard: Return non-empty (CaptureTask board=Some(B))
    OpenBoard --> OpenInbox: Board B deleted/archived (re-validated)
    OpenInbox --> [*]: Escape / empty Return / scrim click
    OpenBoard --> [*]: Escape / empty Return / scrim click (commits to B)
```

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> ArmedFirstBoard: habits-create-asked (live_boards >= 1, picker mounted iff > 1)
    ArmedFirstBoard --> BoardDropdownOpen: Click/Return board Dropdown (> 1 live boards)
    BoardDropdownOpen --> ArmedPickedBoard: Pick board B
    BoardDropdownOpen --> ArmedFirstBoard: Escape / outside click
    ArmedPickedBoard --> ArmedFirstBoard: Board B vanished (re-validated)
    ArmedFirstBoard --> Closed: Valid commit (CreateHabit D-4) / Escape / Cancel
    ArmedPickedBoard --> Closed: Valid commit (CreateHabit board=B) / Escape / Cancel
```

```mermaid
stateDiagram-v2
    [*] --> UnboundIdle: Remote row (!bound)
    UnboundIdle --> CreateArmed: settings-create-clicked (0 requests)
    CreateArmed --> UnboundIdle: Cancel / arm other / leave Settings (0 requests)
    CreateArmed --> PendingCreate: settings-remove-confirmed (UiRequest::CreateLocalBoard)
    PendingCreate --> Bound: Reply Ok + state bound
    PendingCreate --> UnboundIdle: Reply Err (typed status notice)
```

```mermaid
flowchart TD
    single[Single task context menu / Main menu Task group] -->|US-54/S1 ActionId::TaskStartToday| router[ActionRouter::dispatch]
    multi[Multi-select context menu TASK_CONTEXT_MULTI] -->|US-54/S2 ActionId::TaskStartToday| sel[Adapter::route_selection_verb]
    router --> cmd1[StateCommand::UpdateTask scheduled=Some(today_first) duedate=None]
    sel --> cmdN[Per-member UpdateTask scheduled=Some(today_first) duedate=None]
```

## 6. Wiring inventory

<!-- One row per NEW or CHANGED affordance. Row addressing: ItemAddr
kind for list rows (the UI is id-less; callbacks + action ids + command
variants are the contract, not element ids). A row with — in Commands
must say why in Journey steps (pure navigation/display). Test column:
file::name embedding the step-ID token.
Callback cells are spelled exactly as the slint callback (kebab-case,
no type annotation unless the cell carries a token) (#1282).
Header row is a parser contract — do not rename or reorder columns. -->

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | crates/taskboard-ui-slint/ui/compositions/capture-overlay.slint | Dropdown (consumer `capture-target`) | capture-target-picked | crates/taskboard-ui-slint/src/adapter/seams/board.rs on_capture_target_picked | — | — | Index into `capture_targets` (0 = Inbox `None`, 1.. = `live_boards(&state)`) | US-51/S2, US-51/S4 (pure UI target selection; commit rides W-2) | crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us51_s2_capture_picker_selects_live_board_and_preserves_draft; crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us51_s4_capture_escape_and_vanished_board_reset_to_inbox |
| W-2 | crates/taskboard-ui-slint/ui/compositions/capture-overlay.slint | TextField (capture-field) + ModalDialogHost accept | capture-accepted | crates/taskboard-ui-slint/src/adapter/seams/board.rs on_capture_accepted | ActionId::CaptureQuick | StateCommand::CaptureTask | Active `capture_target: Option<BoardId>` re-validated against `live_boards(&state)` | US-51/S1, US-51/S3 | crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us51_s1_capture_default_commits_to_inbox_with_zero_extra_keystrokes; crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us51_s3_capture_target_stays_sticky_across_commits_and_returns_to_inbox |
| W-3 | crates/taskboard-ui-slint/ui/compositions/habits.slint | Dropdown (consumer `habit-create-board`) | habits-create-board-picked | crates/taskboard-ui-slint/src/adapter/seams/habit.rs on_habits_create_board_picked | — | — | Index into `live_boards(&state)` (`tables.habit_create_boards`) | US-52/S2, US-52/S3 (pure UI target selection; commit rides W-4) | crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us52_s2_habit_create_multi_board_picker_commits_to_picked_board; crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us52_s3_habit_create_escape_and_vanished_board_revalidate |
| W-4 | crates/taskboard-ui-slint/ui/compositions/habits.slint | Inline create form commit controls | habits-create-confirmed | crates/taskboard-ui-slint/src/adapter/seams/habit.rs on_habits_create_confirmed | ActionId::HabitCreateCommit | StateCommand::CreateHabit | `habit_create_board` re-validated against `live_boards(&state)` (default first live board, D-4) | US-52/S1, US-52/S2 | crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us52_s1_habit_create_single_board_hides_picker_and_uses_d4_default; crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us52_s2_habit_create_multi_board_picker_commits_to_picked_board |
| W-5 | crates/taskboard-ui-slint/ui/views/settings-view.slint | TextButton ("Create & bind local copy") on unbound remote row | settings-create-clicked | crates/taskboard-ui-slint/src/adapter/settings.rs on_settings_create_clicked | — | — | `ItemAddr::Remote { connector, remote, bound: None }` | US-53/S1 (arms the 1-step confirm strip; zero requests until W-6) | crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us53_s1_settings_create_local_copy_arms_strip_without_dispatching |
| W-6 | crates/taskboard-ui-slint/ui/views/settings-view.slint | Armed confirm strip TextButton ("Confirm create") | settings-remove-confirmed | crates/taskboard-ui-slint/src/adapter/settings.rs on_settings_remove_confirmed | — | UiRequest::CreateLocalBoard | Armed `ItemAddr::Remote { connector, remote, bound: None }` | US-53/S2 | crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us53_s2_settings_create_confirm_dispatches_create_local_board |
| W-7 | crates/taskboard-ui-slint/ui/views/settings-view.slint | Armed confirm strip TextButton ("Cancel") | settings-remove-cancelled | crates/taskboard-ui-slint/src/adapter/settings.rs on_settings_remove_cancelled | — | — | Clears surface-wide `settings.armed_item` | US-53/S3 (disarms confirm strip with zero requests) | crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us53_s3_settings_create_cancel_and_displacement_disarm_cleanly |
| W-8 | crates/taskboard-ui-slint/ui/compositions/action-menu.slint | ActionMenu row ("Start today") — single & multi-select | — (menu-routed via existing menu-entry-invoked / menu-submenu-entry-invoked) | crates/taskboard-ui-slint/src/adapter/sync.rs route_selection_verb + router.rs ActionRouter::dispatch | ActionId::TaskStartToday | StateCommand::UpdateTask | Focused task (`DispatchCtx.focused_task`) or `selection_anchor_order(&state)` | US-54/S1, US-54/S2, US-54/S3 | crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us54_s1_task_start_today_stamps_start_and_preserves_duedate; crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us54_s2_task_start_today_multi_select_preserves_duedates; crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs::us54_s3_task_start_today_stays_out_of_quick_bar_and_refuses_unfocused |

## 7. Command-contract delta

<!-- Every new/changed StateCommand, UiRequest, ActionId the journeys
imply — enumerated here BEFORE engine chunks are planned. This section
is the derivation hinge: engine work items exist because a journey step
dispatches them. Header row is a parser contract — do not rename or
reorder columns. -->

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| ActionId | TaskStartToday | id `"task.start-today"`, label `"Start today"`, `TASK_CONTEXTS`, `Category::Task`, `MenuGroup::Task`, `menu_rank: 106`; dispatches `StateCommand::UpdateTask { id, changes: TaskChanges { scheduled: Some(Some(today_first)), ..Default::default() } }` (single + multi-select; menu-only, excluded from quick bar) | US-54/S1, US-54/S2, US-54/S3 |
| StateCommand | CaptureTask | Existing `{ title: String, board: Option<BoardId> }` — UI now supplies `Some(board_id)` when a live board is picked, `None` for Inbox (zero domain schema change) | US-51/S1, US-51/S3 |
| StateCommand | CreateHabit | Existing `{ board: BoardId, title: String, target: HabitTarget }` — UI now supplies the picked live board (defaulting to first live board, D-4; zero domain schema change) | US-52/S1, US-52/S2 |
| UiRequest | CreateLocalBoard | Existing `{ connector: String, remote: RemoteBoardId, reply }` — now gated behind the 1-step confirm strip (`settings-remove-confirmed` for armed `ItemAddr::Remote { bound: None }`; zero request schema change) | US-53/S2 |

## 8. Verification plan

- **Journey tests** (step-ID-named, in
  `crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs`,
  registered in `tests/journey_suites.rs`):
  - `us51_s1_capture_default_commits_to_inbox_with_zero_extra_keystrokes`
  - `us51_s2_capture_picker_selects_live_board_and_preserves_draft`
  - `us51_s3_capture_target_stays_sticky_across_commits_and_returns_to_inbox`
  - `us51_s4_capture_escape_and_vanished_board_reset_to_inbox`
  - `us52_s1_habit_create_single_board_hides_picker_and_uses_d4_default`
  - `us52_s2_habit_create_multi_board_picker_commits_to_picked_board`
  - `us52_s3_habit_create_escape_and_vanished_board_revalidate`
  - `us53_s1_settings_create_local_copy_arms_strip_without_dispatching`
  - `us53_s2_settings_create_confirm_dispatches_create_local_board`
  - `us53_s3_settings_create_cancel_and_displacement_disarm_cleanly`
  - `us54_s1_task_start_today_stamps_start_and_preserves_duedate`
  - `us54_s2_task_start_today_multi_select_preserves_duedates`
  - `us54_s3_task_start_today_stays_out_of_quick_bar_and_refuses_unfocused`
- **Seam & router tests**:
  - `router.rs`: `TaskStartToday` emits `UpdateTask { scheduled: Some(Some(today_first)), duedate: None, .. }` and `NoTarget` when unfocused or missing day window.
  - `menu.rs`: `TaskStartToday` present in `TASK_CURATED_CORE`, `TASK_CONTEXT`, `TASK_CONTEXT_MULTI` (before `TaskDelete`), and `MenuGroup::Task`, and absent from `task_quick_bar` and `multi_quick_bar`.
  - `view_state.rs`: `commit_capture_to(Some(board))` emits `CaptureTask { board: Some(board) }` and preserves `Flow::Capture`.
  - `files_roster_and_sync_journeys.rs`: updated `create_local_board_routes_and_the_row_renders_bound` exercising the 1-step arm → confirm sequence.
  - `focus_restore_and_board_interaction_journeys.rs`: updated `us4_s3_multi_menu_withholds_single_target_rows` asserting `["task.complete", "task.start-today", "task.delete"]`.
- **Fold/presentation tests** (enum/flag/id assertions, never label text):
  - `presentation.rs`: `target_board_options` unit tests covering `include_inbox = true/false`, canonical `live_boards` order, archived/deleted exclusion, active selection resolution, and vanished-board fallback.
- **Structural inventories & snapshots**:
  - `seam_inventory.rs` (`capture_target_picked`, `habits_create_board_picked`), `view_mount_inventory.rs` (both `HabitsBlock` mounts + `CaptureOverlay`), `repeater_refresh_guard.rs`, `widget_policy_inventory.rs`, `modal_dismiss_reachability.rs`, `keymap_snapshots.rs` (`registry.snap` updated; `resolved_preset_keymaps.snap` unchanged), and golden visual checks (`capture-overlay-*`, `settings-*`, `action-menu-*`).
- **Kiosk gates**:
  - Capture quick-overlay, habit create form (`habits-create-mountable == false`), Settings connection edits, and task mutation menus stay disabled/unmountable on kiosk.
- **Manual** (stage-3 walkthrough protocol):
  - Visual polish and readability of `CaptureOverlay`'s target dropdown flyout above the modal scrim, Today's compact 2-row habit create form at both single- and two-column widths, Settings' armed create confirm strip at 600/1000/1500 widths, and Task menu row ordering.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-02-batch3a1-pickers-create-schedule-ux-plan.md --gate` exits 0
- [ ] Every P1 story (US-51..US-54) completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings (R-1–R-5); `docs/ux-surface-census.org` updated
- [ ] Non-goals remain homed on existing backlog issues (#813, #1314, #1766, #820, #1448)
