# Keymap Consistency Wave 1 UX Journey Plan — keymap re-keyings and verb-family unification

- **Date**: 2026-11-30
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the keymap-consistency wave 1 re-keyings (issues
  #1625–#1638). No implementation decisions beyond the command
  contract; the stroke-level decisions live in the design report
  (`.artifacts/reports/2026-11-30-keymap-consistency-wave1-design-report.md`).
- **Origin**: the 2026-11-29 keybinding-consistency audit report
  (findings F1–F13), the operator rulings of 2026-11-29 (#1626 retire
  the dedicated start bindings; #1638 history is one verb —
  subject-aware dispatch), and the design report's decision list
  D-1…D-10.
- **Status**: **ACCEPTED 2026-11-30** — the operator accepted all
  proposed bindings ("Yes, I accept all the proposed bindings.";
  D-1…D-10 as recommended in the design report, the `Ctrl+Alt`
  secondary-opener family ratified). Dispatch may proceed per the
  dispatch plan (READY). Gate self-check at acceptance:
  `checks 70, FOUND 28, MISSING 42, AMBIGUOUS 0, INVENTORY-MISS 0`
  — the 42 MISSING are the per-plan journey tests that land with the
  implementing chunks (naming law, stage-2 timing); nothing
  AMBIGUOUS, nothing INVENTORY-MISS.
  — AMENDED 2026-11-30 (chunk 2 implementation): the §6 `Test` column
  now nominates EVERY step's test for the chunk-2 rows (US-33, US-34,
  US-37, US-38, US-39; semicolon-separated, full-path per nomination —
  the #1684 class fixed at the source for this chunk rather than via
  retro `bound-test:` lines) and nominates the chunk-3 tests for
  US-36/S2–S3. Post-chunk-2 gate:
  `checks 70, FOUND 57, MISSING 7, AMBIGUOUS 0, BOUND 6,
  INVENTORY-MISS 0` — the 7 MISSING are exactly the chunk-3 rows
  (US-36/S1–S3 and the four US-36 capability cites: the quit,
  undo-branches and review-open chords regain reachability with
  chunk 3's D-5 re-keys; the tests cannot exist green before it).
  — AMENDED 2026-12-01 (chunk 3 implementation): landed US-36/S1–S3
  journeys (`us36_s1_quit_chord_reachable_from_today`,
  `us36_s2_undo_branches_chord_reachable_from_task_detail`,
  `us36_s3_review_open_chord_reachable_from_task_detail`) and cleaned up
  W-6's pending parenthetical notes. Post-chunk-3 gate:
  `checks: 70, FOUND: 64, MISSING: 0, AMBIGUOUS: 0, BOUND: 6,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 0).
- **Surfaces touched**: keymap presets (all three), the in-app
  action tooltips/hints (rendered from the keymap snapshots), the
  Today/Board/TaskDetail keyboard grammars. No view, widget, or
  composition changes.
- **Platform scope**: desktop (the keymap presets are desktop
  grammar; kiosk gating unchanged — the kiosk's visible-disabled and
  refusal postures are untouched by re-keyings).

## 1. Scope & goals

What the user can do that they couldn't (or do without traps):

- **Tracking is one toggle** (`US-33`): "start/stop tracking this
  thing" is one chord per preset over any focused task or habit row;
  the dedicated start/stop chords retire (operator ruling 2026-11-29,
  #1626); vi `O` stops misfiring into track-stop and returns to
  stack-create (#1625).
- **History is one verb** (`US-34`): show-me-this-thing's-history is
  one chord (`Ctrl+Shift+i`, all presets) over task and habit
  subjects alike (operator ruling 2026-11-29, #1638).
- **Pause/resume no longer flips meaning one view away** (`US-35`):
  `Ctrl+Shift+y` = pause, `Ctrl+Shift+w` = resume for habit and
  series rows alike (#1629).
- **Quit, undo-branches and review-open regain their chords** from
  Today/TaskDetail (#1627, `US-36`); habit-log moves off the
  double-booked `Ctrl+Shift+l` (#1630, `US-36`).
- **Delete reaches the task detail** (#1631, `US-37`), and the
  Today delete chord becomes subject-aware: over a habit row it arms
  the habit remove confirm (#1632, `US-37`).
- **The habit editor's schedule and reminder rows gain openers**
  (#1632, `US-38`), and **the inbox view jump gains a chord**
  (#1636, `US-39`), as do **the planner's verticals** (#1635,
  `US-42`).
- **emacs mechanical repairs** (#1628/#1633/#1634, `US-43`): the
  documented mute chord works from Board again; reopen and two
  C-c second strokes stop contradicting themselves across contexts.

Non-goals (each with a home):

- No unified history *surface* — the heatmap dialog and entries
  overlay stay separate projections; unification, if ever wanted, is
  a future UX round (home: #1638 — the alternates question is
  resolved by the 2026-11-30 acceptance, existing spellings stay as
  D-2 alternates; a unified surface would need a fresh backlog
  issue).
- No new chord spaces beyond the `Ctrl+Alt` secondary-opener family
  (D-9); no retro-re-keying of endorsed divergences (audit §5) —
  home: the audit's §5 record.
- No staged-commit-family chords (#1395) and no panel-only-verb
  chords (#1396) — postures stand (home: those issues).
- Notification-surface `t` (track start in the letter grammar) is
  out of scope of the #1626 ruling (home: #1626 comment).

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| tracking.toggle (task+habit) | E (US-33) | E (US-33) | E (US-33) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| history.view (task+habit) | — (R-1) | E (US-34) | E (US-34) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| series.pause_resume | — (R-1) | E (US-35) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| habit.quota_edit | — (R-1) | — (R-1) | E (US-36) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| habit.log | — (R-1) | — (R-1) | E (US-36) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| task.effort_clear | — (R-1) | E (US-36) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| task.series_edit | — (R-1) | E (US-36) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| task.delete | E (unchanged) | E (US-37) | E (US-37) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| habit.remove | — (R-1) | — (R-1) | E (US-37) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| habit.schedule_edit | — (R-1) | — (R-1) | E (US-38) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| habit.reminder_edit | — (R-1) | — (R-1) | E (US-38) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| view.inbox | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| planner.walk_vertical | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| board.create | E (US-43) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| task.reopen | E (US-43) | E (unchanged) | E (unchanged) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| task.due_edit | — (R-1) | E (US-43) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |

`view.inbox` and `planner.walk_vertical` are Global/planner-context
verbs — they have no per-view cells in this matrix (the verb is the
surface switch itself); the wiring rows carry their contexts.

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | Every verb's Review/Settings/Capture cells are — | The wave re-keys existing GUI verbs in their own contexts; none of these surfaces carries the touched verbs today and none gains one | docs/ux-surface-census.org (keymap rows unchanged) |
| R-2 | Every verb's CLI cell is — | The keymap presets bind GUI surfaces only; the CLI has its own argument grammar and no chord surface | docs/ux-surface-census.org CLI rows; backlog #1318 pattern |
| R-3 | view.inbox gains no per-view cells | It is a view-jump verb (Global chord) — its "surface" is the inbox view it opens; entering it is the verb | this plan US-39 |
| R-4 | planner.walk_vertical gains no per-view cells | The verticals are PlanNextDay-context rows; the planner surface is opened by the existing ViewPlanNextDay chord (unchanged) | this plan US-42 |

## 3. User stories

Journey-test decade band: **33–41** (the sampled law: bands 1–15,
17–19, 21–23 and 27–32 are taken in the journeys tree — 16 is taken
by `taskboard-app/tests/reminder_sound_journeys.rs`; 33–43 verified
unused workspace-wide; 40–41 are taken by labels_palette_journeys).

### US-33 — tracking is one toggle

- **Story**: As a keyboard user I want one chord to start/stop
  tracking the focused task or habit so that the tracking verb does
  not change per row kind or misfire into other verbs.
- **Platforms**: desktop
- **Entry points**: keyboard `ActionId::TaskTrackToggle` /
  `ActionId::HabitTrackToggle` (subject-aware dispatch at the shared
  chord: standard `Ctrl+F9`, emacs `C-c i`, vi `c`); the existing
  card play/pause control and context-menu row (unchanged).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a focused habit row When the toggle chord is pressed
    Then the habit's tracking state flips (typed one-shot subject
    route) — verified by seam test
    (`habit_tracking_journeys.rs::us39_s1_play_control_routes_habit_track_toggle`
    re-pinned; the chord resolution pinned by
    `keymap/mod.rs::every_preset_resolves_the_habit_keyboard_rows_in_the_today_chain`).
  - AC-2: Given a focused task row When the toggle chord is pressed
    Then start-if-idle/stop-if-running routes over the resolved
    target — verified by
    `detail_shortcuts_journeys.rs::us4_s2_smart_toggle_routes_both_halves_over_the_target`
    (re-pinned).
  - AC-3: Given the vi preset at Board/StackDetail When `O` is
    pressed Then stack-create arms (not track-stop) — verified by
    `keymap/mod.rs::every_preset_resolves_the_board_verbs_in_the_view_chain`
    + the snapshot regeneration.

### US-34 — history is one verb

- **Story**: As a keyboard user I want one chord to open the focused
  thing's history so that I do not learn two verbs for one mental
  action.
- **Platforms**: desktop (the heatmap dialog stays desktop-only per
  its R-3; the entries overlay unchanged)
- **Entry points**: `Ctrl+Shift+i` in both contexts (habit subject →
  `ActionId::HabitHistory`, task subject → `ActionId::TaskTrackEntries`);
  the preserved alternates (`F12` / `C-c e` / `E`) and the menu rows
  (unchanged).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a habit row When `Ctrl+Shift+i` is pressed Then the
    history dialog mounts — verified by
    `habit_family_journeys.rs::us7_s1_history_dialog_mounts_from_the_menu`
    (route re-pinned; chord pinned by the keymap contract suite).
  - AC-2: Given TaskDetail When `Ctrl+Shift+i` is pressed Then the
    entries overlay opens — verified by the contract suite's detail
    pin (`keymap/mod.rs::every_preset_binds_the_detail_shortcut_ids`,
    re-pinned to the new row).

### US-35 — pause/resume uniform

- **Story**: As a keyboard user I want pause and resume to mean the
  same chords on habit and series rows so that the family does not
  flip opposite verbs one view apart.
- **Platforms**: desktop
- **Entry points**: `Ctrl+Shift+y` pause / `Ctrl+Shift+w` resume at
  TaskDetail (series) and Today (habit) — `ActionId::SeriesPause` /
  `SeriesResume` / `HabitPause` / `HabitResume`.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a recurring task's detail When the pause chord is
    pressed Then the series pauses; the same chord over a habit row
    resumes nothing and pause is the habit row's own pause verb —
    verified by
    `keymap/mod.rs::the_series_and_kind_toggle_rows_resolve_in_the_detail_chains`
    (re-pinned to the new spellings).

### US-36 — the shadowed Global verbs regain their chords; habit-log moves

- **Story**: As a Today/TaskDetail keyboard user I want quit,
  undo-branches, review-open and habit-log on their documented chords
  so that the app-level verbs work from every view.
- **Platforms**: desktop
- **Entry points**: `Ctrl+Shift+q` (AppExit, from Today again),
  `Ctrl+Shift+e` (AppUndoBranches, from TaskDetail again),
  `Ctrl+Shift+r` (ReviewOpen, from TaskDetail again), `Ctrl+Alt+l`
  (HabitLog), `Ctrl+Alt+q` (HabitQuotaEdit), `Ctrl+Shift+x`
  (TaskEffortClear), `Ctrl+Alt+r` (SeriesEdit) — all standard-preset.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the standard preset When each re-keyed chord is
    pressed in its context Then the named action resolves and the
    shadowed Global verbs resolve from their views — verified by
    `keymap/mod.rs::every_preset_covers_the_core_verbs` +
    `keymap_snapshots.rs::resolved_preset_keymaps_are_documented`
    (snapshot diff = the wave's binding record).

### US-37 — delete everywhere it is offered; remove joins the family

- **Story**: As a keyboard user I want the delete chord to work at
  the task detail and, at Today, to arm the right staged removal for
  the focused row kind.
- **Platforms**: desktop
- **Entry points**: `Delete` (standard TaskDetail), `Ctrl+d` (emacs
  TaskDetail), `D` (vi TaskDetail) → `ActionId::TaskDelete`; the
  Today delete chord (`Delete` / `Ctrl+d` / `d d`) subject-aware —
  habit subject → `ActionId::HabitRemove` arm.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given TaskDetail When the preset's delete chord is pressed
    Then the staged delete flow arms — verified by
    `keymap/mod.rs::every_preset_binds_the_detail_shortcut_ids`
    (re-pinned) and the snapshot regeneration.
  - AC-2: Given a focused habit row at Today When the delete chord is
    pressed Then the staged habit-remove confirm arms (not the task
    delete) — verified by a seam test on the subject-aware dispatch
    (the confirm strip's Escape disarms — escape path below).

### US-38 — habit editor openers

- **Story**: As a keyboard user I want chords that open the habit
  editor anchored at the schedule and reminder rows so that the
  seven-verb family's openers are all keyboard-reachable.
- **Platforms**: desktop
- **Entry points**: `Ctrl+Alt+d` (HabitScheduleEdit), `Ctrl+Alt+e`
  (HabitReminderEdit), Today context, all presets.
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given a focused habit row When each opener chord is pressed
    Then the editor mounts anchored at the named row — verified by
    the keymap contract suite's habit-rows pin (re-pinned) + the
    editor seam (unchanged).

### US-39 — the inbox view jump

- **Story**: As a keyboard user I want a chord to jump to the inbox
  view so that the go-to cluster is symmetric with the Today jump.
- **Platforms**: desktop
- **Entry points**: `Ctrl+Shift+v` (standard, vi Global), `C-c v`
  (emacs Global) → `ActionId::ViewInbox`.
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given any view When the inbox chord is pressed Then the
    inbox view opens (the existing `OpenInbox` route, unchanged) —
    verified by the contract suite + snapshot regeneration.

### US-42 — planner verticals

- **Story**: As a keyboard user I want all four directions to walk
  the planner so that its directional grammar is complete.
- **Platforms**: desktop
- **Entry points**: `Up`/`Down` (standard PlanNextDay), `C-n`/`C-p`
  (emacs PlanNextDay) → `ActionId::NavFocusUp/Down` (the K4 cursor
  walk, already interpreted).
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given the planner When the vertical chord is pressed Then
    the K4 cursor steps (the existing `walk_plan_cursor` reading,
    interpret.rs:1960-1967, unchanged) — verified by the contract
    suite + the existing planner walk journeys (unchanged).

### US-43 — emacs mechanical repairs

- **Story**: As an emacs-preset user I want the documented mute,
  reopen and editor chords to mean the same thing from every context
  so that the C-c namespace stops contradicting itself.
- **Platforms**: desktop
- **Entry points**: `C-c Ctrl+b` (ReminderMute, from Board again),
  `C-c N` (BoardCreate), `Ctrl+Space` (TaskReopen, all contexts),
  `C-c Ctrl+D` (TaskDueEdit), `C-c Ctrl+R` (SeriesEdit).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an armed reminder banner and the Board view When the
    mute chord is pressed Then the mute dispatches (not board-create)
    — verified by `keymap/mod.rs::every_preset_resolves_the_board_lifecycle_verbs_in_the_board_chain`
    (re-pinned) + snapshots.

## 4. Journey specs

### US-33 — tracking is one toggle

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-33/S1 | Today list, focused habit row | press the preset's toggle chord (standard `Ctrl+F9`) | ActionId::HabitTrackToggle via the subject-aware dispatch | the habit's entry opens or closes; the card control reflects the state | press again — the toggle is its own undo; a typed no-target refuses silently |
| US-33/S2 | Today/Board/TaskDetail/StackDetail, focused task row | the same chord | ActionId::TaskTrackToggle over the resolved target | start-if-idle or stop-if-running; the tracking chip updates | press again toggles back; Escape cancels a move flow, never the entry |
| US-33/S3 | vi preset, Board or StackDetail | press `O` | ActionId::StackCreate | the new-stack flow opens (the #1625 misfire is gone) | Escape dismisses the flow |

### US-34 — history is one verb

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-34/S1 | Today list, focused habit row | `Ctrl+Shift+i` | ActionId::HabitHistory | the heatmap + statistics dialog mounts | Escape or the dialog's close dismisses; no state mutated |
| US-34/S2 | TaskDetail | `Ctrl+Shift+i` | ActionId::TaskTrackEntries | the entries overlay opens | Escape dismisses (the overlay's ladder row, unchanged); the preserved `F12`/`C-c e`/`E` alternates keep working |
| US-34/S3 | TaskDetail, emacs preset | `Ctrl+Shift+i` | ActionId::TaskTrackEntries | same overlay | same Escape; `C-c e` alternate retained |

### US-35 — pause/resume uniform

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-35/S1 | TaskDetail, recurring task | `Ctrl+Shift+y` then `Ctrl+Shift+w` | ActionId::SeriesPause then ActionId::SeriesResume | the series pauses, then resumes; the detail row reflects the state | resume restores; the row menu carries the same verbs |
| US-35/S2 | Today, focused habit row | `Ctrl+Shift+y` | ActionId::HabitPause | the habit pauses (chord unchanged — the habit side does not move) | `Ctrl+Shift+w` resumes |

### US-36 — shadowed Global verbs regain their chords

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-36/S1 | Today (standard preset) | `Ctrl+Shift+q` | ActionId::AppExit | the app exit flow starts (previously the quota popover opened) | the exit confirmation path cancels (unchanged) |
| US-36/S2 | TaskDetail (standard) | `Ctrl+Shift+e` | ActionId::AppUndoBranches | the undo-branches picker mounts | Escape dismisses the picker |
| US-36/S3 | TaskDetail (standard) | `Ctrl+Shift+r` | ActionId::ReviewOpen | the review walk opens | Escape backs out (the walk's ladder row) |
| US-36/S4 | Today, focused habit row (all presets) | `Ctrl+Alt+l` | ActionId::HabitLog | the log dialog opens (mnemonic unchanged, chord moved) | Escape or cancel dismisses; the menu row still logs |

### US-37 — delete everywhere; remove joins the family

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-37/S1 | TaskDetail (all presets) | the preset's delete chord (`Delete` / `Ctrl+d` / `D`) | ActionId::TaskDelete | the staged consequence-first confirm arms | Escape disarms; the staged confirm's cancel refuses typed |
| US-37/S2 | Today, focused habit row | the Today delete chord (`Delete` / `Ctrl+d` / `d d`) | ActionId::HabitRemove (subject-aware arm) | the habit remove confirm arms inside the row menu grammar | Escape disarms; the task delete on a task subject is unchanged |

### US-38 — habit editor openers

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-38/S1 | Today, focused habit row | `Ctrl+Alt+d` | ActionId::HabitScheduleEdit | the editor mounts anchored at the weekday picker | Escape closes the editor without changes (the shared HabitEdit editor semantics) |
| US-38/S2 | Today, focused habit row | `Ctrl+Alt+e` | ActionId::HabitReminderEdit | the editor mounts anchored at the reminder section | same Escape |

### US-39 — the inbox view jump

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-39/S1 | any view (standard/vi) | `Ctrl+Shift+v` | ActionId::ViewInbox | the inbox view opens (the existing OpenInbox route) | the view cycle (`Ctrl+PageUp/Down`) or the Today chord returns |
| US-39/S2 | any view (emacs) | `C-c v` | ActionId::ViewInbox | same | same |

### US-42 — planner verticals

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-42/S1 | PlanNextDay (standard) | `Up` / `Down` | ActionId::NavFocusUp / NavFocusDown | the K4 cursor steps over the focused pane's rows (the existing interpretation) | `Left`/`Right` switch panes; Escape closes the planner |
| US-42/S2 | PlanNextDay (emacs) | `C-n` / `C-p` | ActionId::NavFocusDown / NavFocusUp | same | same |

### US-43 — emacs mechanical repairs

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-43/S1 | Board, armed reminder banner (emacs) | `C-c Ctrl+b` | ActionId::ReminderMute | the banner mutes (previously board-create opened) | the mute is undoable through the banner's own grammar |
| US-43/S2 | Board (emacs) | `C-c N` | ActionId::BoardCreate | the new-board flow opens | Escape dismisses |
| US-43/S3 | Board (emacs) | `Ctrl+Space` | ActionId::TaskReopen | the completed focused task reopens | the complete verb (`C-c Ctrl+t`) re-toggles |
| US-43/S4 | TaskDetail (emacs) | `C-c Ctrl+D` | ActionId::TaskDueEdit | the due editor opens | Escape dismisses; the picker's ladder unchanged |

## 5. Interaction flows

The wave adds no new multi-surface journeys and no overlays: every
journey above rides an existing single-surface flow (the editor
machines, the staged-delete confirm, the picker, the walk) — their
state diagrams are those flows' existing plans, unchanged. The one
structural delta is dispatch-level and drawn here:

```mermaid
flowchart TD
    K[shared chord pressed] --> S{focused row kind}
    S -- habit --> HT[ActionId::HabitTrackToggle / HabitHistory / HabitRemove]
    S -- task --> TT[ActionId::TaskTrackToggle / TaskTrackEntries / TaskDelete]
    HT --> HX[existing habit flows]
    TT --> TX[existing task flows]
```

(the subject-aware dispatch spine shared by US-33, US-34, US-37 —
one grammar, three verbs; the same shape as the landed
HabitEdit/TaskEdit Return row.)

## 6. Wiring inventory

All rows are keymap-table or adapter-dispatch changes: **no new
slint callbacks, no new widgets** — the verbs, callbacks, seams and
routes exist; marked-empty cells (`—`) are deliberate per the
gate's absence rule and explained in Journey steps.

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap rows (standard/emacs/vi) | — | adapter/seams/habit.rs::install_habit_seams | ActionId::HabitTrackToggle | — | the focused row kind (walk cursor) | US-33/S1 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us33_s1_habit_toggle_chord_routes_the_subject_toggle|
| W-2 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap rows: retire TaskTrackStart/TaskTrackStop ×12 presets-contexts | — | adapter/seams/tracking.rs (routes unchanged; rows removed) | ActionId::TaskTrackToggle | — | the four card contexts | US-33/S2 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us33_s2_task_toggle_chord_routes_both_halves|
| W-3 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap row vi `O` reverts to StackCreate | — | adapter/seams/stack_width.rs | ActionId::StackCreate | — | Board + StackDetail chains | US-33/S3 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us33_s3_vi_O_returns_to_stack_create|
| W-4 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap rows: TaskTrackEntries + `Ctrl+Shift+i` (TaskDetail, all presets) | — | adapter/interpret.rs (HabitHistoryOpen / entries overlay routes unchanged) | ActionId::TaskTrackEntries | — | TaskDetail context | US-34/S2 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us34_s1_habit_history_chord_mounts_the_heatmap; crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us34_s2_history_chord_opens_the_entries_overlay; crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us34_s3_emacs_history_chord_and_alternate |
| W-5 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap rows: SeriesPause/Resume re-key ×6 | — | adapter/interpret.rs::route | ActionId::SeriesPause | — | TaskDetail context, all presets | US-35/S1 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us35_s1_series_pause_resume_new_spellings|
| W-6 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap rows: HabitQuotaEdit, HabitLog, TaskEffortClear, SeriesEdit re-keys (D-5/D-6) | — | adapter/seams/habit.rs::install_habit_seams | ActionId::HabitQuotaEdit | — | Today / TaskDetail contexts | US-36/S1, US-36/S2, US-36/S3 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us36_s1_quit_chord_reachable_from_today; crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us36_s2_undo_branches_chord_reachable_from_task_detail; crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us36_s3_review_open_chord_reachable_from_task_detail |
| W-7 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap rows: TaskDetail delete rows ×3 presets | — | adapter/interpret.rs::route | ActionId::TaskDelete | — | TaskDetail context | US-37/S1 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us37_s1_detail_delete_rows_resolve|
| W-8 | crates/taskboard-ui-slint/src/adapter (dispatch) | subject-aware delete at Today | — | adapter/seams/habit.rs::install_habit_seams | ActionId::HabitRemove | — | the focused row kind at Today | US-37/S2 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us37_s2_today_delete_is_subject_aware; crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us37_s2_task_delete_stays_byte_identical_at_today |
| W-9 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap rows: HabitScheduleEdit/HabitReminderEdit Today rows ×3 presets | — | adapter/seams/habit.rs::install_habit_seams | ActionId::HabitScheduleEdit | — | Today context | US-38/S1 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us38_s1_schedule_opener_chord_resolves; crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us38_s2_reminder_opener_chord_resolves |
| W-10 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap rows: ViewInbox Global rows (standard/vi `Ctrl+Shift+v`, emacs `C-c v`) | — | adapter/seams/toolbar.rs (ViewInbox route, unchanged) | ActionId::ViewInbox | — | Global context | US-39/S1 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us39_s1_inbox_chord_opens_inbox; crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us39_s2_emacs_inbox_chord_opens_inbox |
| W-11 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap rows: planner verticals (standard `Up`/`Down`, emacs `C-n`/`C-p`) | — | adapter/interpret.rs (walk_plan_cursor, unchanged) | ActionId::NavFocusDown | — | PlanNextDay context | US-42/S1 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us42_s1_planner_verticals_step_the_cursor|
| W-12 | crates/taskboard-ui-slint/src/keymap/presets.rs | keymap rows: emacs BoardCreate/TaskReopen/TaskDueEdit/SeriesEdit re-keys | — | adapter/seams/board.rs | ActionId::BoardCreate | — | Board / TaskDetail contexts | US-43/S2 | crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us43_s2_board_create_moves_to_c_c_N|

Rows W-1…W-12 carry `—` in Commands because every dispatch lands on
an existing adapter route whose command payloads are unchanged by
this wave (the rows change *which stroke* resolves the ActionId, or
*which ActionId* a shared stroke mints — never the commands); the
route-level evidence is each row's Adapter seam cell.

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | — none | wave 1 adds no new StateCommand, UiRequest or ActionId; the subject-aware dispatches route existing ids | US-33, US-34, US-37 |

No rows: the delta is empty by design — every journey dispatches an
existing `ActionId` over an existing route. The contract-level
change is in the *keymap table* (the rows this wave re-keys) and is
pinned by the existing contract suite re-pinned per the design
report's test list.

## 8. Verification plan

- **Per-step evidence bindings (amendment 2026-11-30, chunk-1
  implementation)**: the §6 Test column nominates one test per wiring
  row; the remaining chunk-1 steps bind their step-ID-nominated
  evidence with `bound-test:` lines (the #920/#768 mechanism — the
  tests exist in the nominated file; the lines make the gate's
  step-resolution exact):

    bound-test: US-35/S2 -> crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us35_s2_habit_pause_chord_unchanged_at_today
    bound-test: US-36/S4 -> crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us36_s4_habit_log_chord_moves_to_ctrl_alt_l
    bound-test: US-42/S2 -> crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us42_s2_emacs_home_row_verticals_walk_the_planner
    bound-test: US-43/S1 -> crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us43_s1_mute_chord_reachable_from_board
    bound-test: US-43/S3 -> crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us43_s3_reopen_chord_unified_at_board
    bound-test: US-43/S4 -> crates/taskboard-ui-slint/tests/journeys/keymap_consistency_wave1_journeys.rs::us43_s4_due_edit_shifted_twin_spelling


- **Journey tests** (step-ID-nominated): the §6 Test column
  nominates the existing tests that verify each step's behavior
  (they are re-pinned, never weakened — AGENTS §5). New stroke-level
  coverage is delivered by the keymap contract suite's re-pins and
  the regenerated snapshots, not by duplicating journey tests
  (one-behavior-one-test: the resolved-binding behavior is the
  contract suite's layer).
- **Seam tests**: `the_emacs_toggle_and_start_strokes_stay_distinct`
  re-pinned to the retirement shape; `the_tracker_pair_resolves_on_board_and_stack_detail_in_every_preset`
  re-pinned to the toggle-only shape.
- **Fold/presentation tests**: none needed — no model/enum changes.
- **Kiosk gates**: unchanged (no surface delta; the history dialog's
  kiosk refusal stays).
- **Manual**: the before/after tables in the design report are the
  changelog source; the operator may want a hands-on pass over the
  emacs preset after merge (walkthrough protocol covers it at stage
  3 for every chunk touching a user-visible stroke).

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
  homed
- [ ] All matrix absences carry rulings; census rows for the touched
  keymap entries updated (docs/ux-surface-census.org)
- [ ] Non-goals filed as backlog issues
