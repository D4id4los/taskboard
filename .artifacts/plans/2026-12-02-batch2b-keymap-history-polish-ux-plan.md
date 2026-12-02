# [Plan] UX Journey Plan — Batch 2b Keymap & History Polish

- **Date**: 2026-12-02
- **Kind**: UX journey plan — user stories, journeys, flows, wiring contract for Batch 2b keymap and history polish (`#1638`, `#1711`, `#1712`, `#1724`, plus structural note for `#1360`). No implementation decisions beyond the command contract.
- **Origin**: Operator-accepted Design Batch 2b (2026-12-02 rulings 13a, 14a, 15a, 16a, 17a)
- **Status**: ACCEPTED — dispatch may chunk from it
- **Surfaces touched**: Today (`ui/views/today-view.slint`), AppWindow overlays (`ui/app-window.slint`), TrackEntriesPanel (`ui/compositions/track-entries.slint`), TaskDetail / Habit editor (`ui/views/task-view.slint`, `ui/widgets/toggle-strip.slint`), Action menus & quick-bar hints (`src/keymap/mod.rs`, `src/keymap/presets.rs`), AlarmWindow (`ui/alarm-window.slint`, `src/alarms.rs`)
- **Platform scope**: desktop (kiosk inert on editing/history overlays, per story below)

## 1. Scope & goals

What the user can now do that they couldn't:
1. **Subject-aware history on Today (`#1711`, closes `#1638`)**: Pressing `Ctrl+Shift+i` (`HabitHistory`) while the Today walk cursor is on a task row opens the task's `TrackEntries` overlay directly over Today (via `ModalDialogHost`) and closes back to Today symmetrically with `HabitHistory`, without navigating away to `TaskDetail`.
2. **Habit editor section anchors (`#1712`)**: Invoking `HabitScheduleEdit` (`Ctrl+Alt+d`) or `HabitReminderEdit` (`Ctrl+Alt+e`) opens the habit editor with keyboard focus placed in and the `Flickable` (`page`) scrolled to the Schedule or Reminder section respectively, while `HabitEdit` (`Return`) lands on the Title field (fixing the live `Snooze`-steals-focus bug caused by accidental `autofocus: true` on non-title `TextField`s).
3. **Shadow-aware keymap hints (`#1724`)**: Menus and quick-bar hints never advertise a binding shadowed by a higher-precedence context (or trapped by a strict prefix); Standard and Emacs drop their dead `Alt+Left` `NavFocusBoard` rows so hints surface `Alt+1` (Standard) and `Ctrl+x Ctrl+b` (Emacs), while Vi keeps its unshadowed `Alt+Left`.
4. **AlarmWindow single-source-of-truth keyboard ladder (`#1360`)**: Purely structural unification — `AlarmWindow` delegates keystrokes through `intercept-key` into `Keymap::resolve(&[ContextId::AlarmWindow], &[stroke])`, preserving 100% identical default UX while making `taskboard.toml` user overrides for alarm verbs work.

Non-goals:
- Adding a new `ActionId` for Today task history (ruled 13a/14a: reuse `HabitHistory` → `TaskTrackEntries` subject-aware flip, mirroring `HabitMoveUp`/`HabitMoveDown`).
- Changing Vi's `Alt+Left` `NavFocusBoard` binding (ruled 16a: unshadowed in Vi, stays).

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| task.track_entries | — | D, E | D, E (desktop) US-1 | — | — | — | — |
| habit.edit_section_anchor | — | E (desktop) US-2 | E (desktop) US-2 | — | — | — | — |
| keymap.hint_projection | D US-3 | D US-3 | D US-3 | D US-3 | D US-3 | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | `task.track_entries` absent on Board, Review, Settings, Capture, CLI | Track entries overlay is subject-affine to an active task on TaskDetail or Today; Board/Review/Settings/Capture/CLI do not host the time-entries modal | `#1711` |
| R-2 | `habit.edit_section_anchor` absent on Board, Review, Settings, Capture, CLI | Habit editor is opened from Today (or TaskDetail habit edit surface) and is inert on kiosk | `#1712` |
| R-3 | `keymap.hint_projection` absent on Capture and CLI | Capture is a single-field text modal without action-menu hints; CLI has no Slint keymap hint projection | `#1724` |

## 3. User stories

### US-1 — Subject-aware task history on Today

- **Story**: As a desktop user reviewing my Today list, I want `Ctrl+Shift+i` on a focused task row to open its time-tracking entries overlay directly over Today so that I can inspect or edit entries without losing my place on Today.
- **Platforms**: desktop (kiosk refuses with no overlay mount)
- **Entry points**: `ActionId::HabitHistory` (`Ctrl+Shift+i` on Today over a `RowSubject::Task`), `ActionId::TaskTrackEntries`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given Today view with walk cursor on a task row (desktop), When `Ctrl+Shift+i` is pressed, Then `Flow::TrackEntries { task }` opens over Today with that task's entries populated — verified by journey test.
  - AC-2: Given `TrackEntries` open over Today, When `Escape` or dismiss is triggered, Then the overlay closes cleanly back to Today with focus preserved — verified by journey test.
  - AC-3: Given Today view on kiosk, When `Ctrl+Shift+i` is pressed on a task row, Then no overlay opens — verified by journey test.

### US-2 — Habit editor section anchor & focus hygiene

- **Story**: As a desktop user editing a habit, I want `Ctrl+Alt+d` (`HabitScheduleEdit`) and `Ctrl+Alt+e` (`HabitReminderEdit`) to open the habit editor focused on and scrolled to the Schedule or Reminder section (and `HabitEdit` focused on Title, never `Snooze`) so that I can edit the target section immediately.
- **Platforms**: desktop (kiosk inert)
- **Entry points**: `ActionId::HabitEdit` (`Return`), `ActionId::HabitScheduleEdit` (`Ctrl+Alt+d`), `ActionId::HabitReminderEdit` (`Ctrl+Alt+e`)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given Today view with a habit focused, When `HabitEdit` opens the editor, Then focus lands on the Title field (never `Snooze`) — verified by journey test.
  - AC-2: Given Today view with a habit focused, When `HabitScheduleEdit` (`Ctrl+Alt+d`) is invoked, Then the editor opens with focus in the Schedule section (`weekday-strip` for PerWeek, `Anchor day of month` for PerMonth, `Quota period` / `Anchor time` fallback for PerDay) and `page` scrolled to reveal it — verified by journey test.
  - AC-3: Given Today view with a habit focused, When `HabitReminderEdit` (`Ctrl+Alt+e`) is invoked, Then the editor opens with focus in the Reminder section (`mode-strip` or `Offset days`) and `page` scrolled to reveal it — verified by journey test.
  - AC-4: Given kiosk mode, When `HabitScheduleEdit` or `HabitReminderEdit` is invoked, Then the editor does not open — verified by journey test.

### US-3 — Shadow-aware keymap hints & dead `Alt+Left` cleanup

- **Story**: As a keyboard user inspecting menus or quick-bar hints, I want every advertised shortcut to actually resolve to that action in the active context chain so that I am never shown a dead/shadowed chord.
- **Platforms**: both
- **Entry points**: `Keymap::first_binding_display` (menus, quick-bar hints, detail back hint)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a preset or user override where a lower-context binding is shadowed by a higher-context binding (or trapped by a strict prefix), When `first_binding_display` is queried, Then it skips the shadowed candidate and returns the first resolvable binding (or `None`) — verified by journey/unit test.
  - AC-2: Given Standard or Emacs preset, When `NavFocusBoard` hint is queried in a view chain, Then `Alt+1` (Standard) or `Ctrl+x Ctrl+b` (Emacs) is advertised (never dead `Alt+Left`), while Vi retains `Alt+Left` — verified by journey/snapshot test.

## 4. Journey specs

### US-1 — Subject-aware task history on Today

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Today view, task row focused | Press `Ctrl+Shift+i` | ActionId::HabitHistory | Adapter flips `HabitHistory` to `TaskTrackEntries` for `RowSubject::Task(task)` and mounts `TrackEntriesPanel` over Today via `ModalDialogHost` with the task's entries | On kiosk or with no subject, refuses without mounting; `Escape` dismisses |
| US-1/S2 | Today view, `TrackEntriesPanel` modal | Press `Escape` or click dismiss | ActionId::TaskTrackEntryDismiss | Closes `TrackEntriesPanel` and returns to Today with walk focus restored | Clicking outside scrim also dismisses |

### US-2 — Habit editor section anchor & focus hygiene

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Today view, habit row focused | Press `Return` (`HabitEdit`) | ActionId::HabitEdit | Opens habit editor with `HabitEditAnchor::Default`; Title `TextField` receives focus (never `Snooze`) | `Escape` cancels and returns to Today; kiosk is inert |
| US-2/S2 | Today view, habit row focused | Press `Ctrl+Alt+d` (`HabitScheduleEdit`) | ActionId::HabitScheduleEdit | Opens habit editor with `HabitEditAnchor::Schedule`; focuses Schedule control and scrolls `page` `Flickable` | `Escape` cancels and returns to Today; kiosk is inert |
| US-2/S3 | Today view, habit row focused | Press `Ctrl+Alt+e` (`HabitReminderEdit`) | ActionId::HabitReminderEdit | Opens habit editor with `HabitEditAnchor::Reminder`; focuses Reminder control and scrolls `page` `Flickable` | `Escape` cancels and returns to Today; kiosk is inert |

### US-3 — Shadow-aware keymap hints & dead `Alt+Left` cleanup

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Any view menu / quick-bar | Open menu or inspect hint | — display only | `Keymap::first_binding_display` filters out shadowed / prefix-trapped candidates; `NavFocusBoard` shows `Alt+1` (Standard) / `Ctrl+x Ctrl+b` (Emacs) / `Alt+Left` (Vi) | Unbound or fully shadowed actions display no hint (`None`) |

## 5. Interaction flows

```mermaid
flowchart LR
    TodayTask[Today: Task row focused] -->|US-1/S1 Ctrl+Shift+i| Flip[HabitHistory -> TaskTrackEntries]
    Flip --> Modal[ModalDialogHost: TrackEntriesPanel over Today]
    Modal -->|US-1/S2 Escape / dismiss| TodayTask
```

```mermaid
flowchart LR
    TodayHabit[Today: Habit row focused] -->|US-2/S1 Return| Def[HabitEdit Default -> Title]
    TodayHabit -->|US-2/S2 Ctrl+Alt+d| Sched[HabitEdit Schedule -> Schedule control + scroll]
    TodayHabit -->|US-2/S3 Ctrl+Alt+e| Rem[HabitEdit Reminder -> Reminder control + scroll]
    Def -->|Escape| TodayHabit
    Sched -->|Escape| TodayHabit
    Rem -->|Escape| TodayHabit
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/app-window.slint | ModalDialogHost / TrackEntriesPanel | — | sync.rs (Today subject-aware flip) | ActionId::HabitHistory | — | RowSubject::Task | US-1/S1 | batch2b_keymap_history_polish_journeys.rs::us1_s1_today_task_history_opens |
| W-2 | ui/app-window.slint | ModalDialogHost / TrackEntriesPanel | — | tracking.rs (dismiss seam) | ActionId::TaskTrackEntryDismiss | — | RowSubject::Task | US-1/S2 | batch2b_keymap_history_polish_journeys.rs::us1_s2_today_task_history_dismisses |
| W-3 | ui/views/task-view.slint | Habit editor (`page` Flickable, Title `TextField`) | — | interpret.rs (`UiEffect::HabitEdit(Default)`) | ActionId::HabitEdit | — | RowSubject::Habit | US-2/S1 | batch2b_keymap_history_polish_journeys.rs::us2_s1_habit_edit_focuses_title |
| W-4 | ui/views/task-view.slint | Habit editor (`page` Flickable, Schedule section) | — | interpret.rs (`UiEffect::HabitEdit(Schedule)`) | ActionId::HabitScheduleEdit | — | RowSubject::Habit | US-2/S2 | batch2b_keymap_history_polish_journeys.rs::us2_s2_habit_schedule_edit_focuses_and_scrolls |
| W-5 | ui/views/task-view.slint | Habit editor (`page` Flickable, Reminder section) | — | interpret.rs (`UiEffect::HabitEdit(Reminder)`) | ActionId::HabitReminderEdit | — | RowSubject::Habit | US-2/S3 | batch2b_keymap_history_polish_journeys.rs::us2_s3_habit_reminder_edit_focuses_and_scrolls |
| W-6 | src/keymap/mod.rs | Keymap hint projection | — | Keymap::first_binding_display | ActionId::NavFocusBoard | — | — | US-3/S1 | batch2b_keymap_history_polish_journeys.rs::us3_s1_shadow_aware_hints_and_nav_focus_board |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| ActionId | HabitHistory | Existing; flips to `TaskTrackEntries` on `Today && !kiosk` when `walk_subject()` is `RowSubject::Task(task)` | US-1 |
| ActionId | HabitScheduleEdit | Existing; routes `UiEffect::HabitEdit(HabitEditAnchor::Schedule)` | US-2 |
| ActionId | HabitReminderEdit | Existing; routes `UiEffect::HabitEdit(HabitEditAnchor::Reminder)` | US-2 |
| ActionId | NavFocusBoard | Existing; drops dead `Alt+Left` in Standard & Emacs presets | US-3 |

## 8. Verification plan

- **Journey tests** (step-ID-named, in `crates/taskboard-ui-slint/tests/journeys/batch2b_keymap_history_polish_journeys.rs`):
  - `us1_s1_today_task_history_opens_and_us1_s2_dismisses` (plus kiosk refusal)
  - `us2_s1_s2_s3_habit_editor_anchor_focus_and_scroll` (Default, Schedule across PerWeek/PerMonth/PerDay, Reminder, plus kiosk inertness)
  - `us3_s1_shadow_aware_hints_and_nav_focus_board` (shadowed candidate filtering, prefix-trap filtering, Standard/Emacs/Vi `NavFocusBoard` hints)
- **Seam / unit tests**:
  - `AlarmWindow` `intercept-key` keymap dispatch test covering default keys (`Up`/`Down`/`d`/`s`/`c`/`Escape`) and a custom `taskboard.toml` override (`#1360`).
  - `Keymap::first_binding_display` unit tests for shadowed exact-match and strict-prefix-trapped bindings (`#1724`).
- **Inventory & snapshot tests**:
  - `resolved_preset_keymaps.snap` refreshed for Standard & Emacs `NavFocusBoard` (`#1724`).
  - `chain_oracle`, `modal_dismiss_reachability`, `repeater_refresh_guard`, `seam_inventory`, `alarm_window_structural` all green.
- **Kiosk gates**:
  - Today `Ctrl+Shift+i` on task row refuses on kiosk; `HabitScheduleEdit` / `HabitReminderEdit` inert on kiosk.
- **Manual**:
  - Stage 3 visual walkthrough of `TrackEntriesPanel` over Today and Habit editor section scroll.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-02-batch2b-keymap-history-polish-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings
- [ ] Non-goals filed as backlog issues (none new required)
