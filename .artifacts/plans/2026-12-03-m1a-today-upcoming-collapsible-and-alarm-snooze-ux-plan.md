# UX Journey Plan Template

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

# [Plan] UX Journey Plan — M1a: Today Upcoming Section, Collapsible Sections, and Promoted Time Settings (+ Alarm Snooze)

- **Date**: 2026-12-03
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for Medium Batch M1a (`#1697`, `#1698` + `ALARM_WINDOW_SNOOZE`,
  `#1699`). No implementation decisions beyond the command contract.
- **Origin**: Operator rulings 33a (`#1697`), 34a + alarm snooze
  (`#1698`), and 35a (`#1699`), originating from
  `.artifacts/reports/2026-11-30-gui-observations-triage-report.md`
  (§4.9, §4.10, §4.11).
- **Status**: ACCEPTED — dispatch may chunk from it
- **Surfaces touched**: `crates/taskboard-ui-slint/ui/views/today-view.slint`,
  `crates/taskboard-ui-slint/ui/widgets/section-header.slint`,
  `crates/taskboard-ui-slint/ui/compositions/habits.slint`,
  `crates/taskboard-ui-slint/ui/compositions/timers.slint`,
  `crates/taskboard-ui-slint/ui/compositions/timer-setter.slint`,
  `crates/taskboard-ui-slint/ui/views/settings-view.slint`,
  `crates/taskboard-ui-slint/ui/alarm-window.slint`,
  `crates/taskboard-app/src/commands/config.rs`
- **Platform scope**: both (desktop full interaction; kiosk read-only
  display for Upcoming, disclosure disabled/expanded on kiosk, Settings
  desktop-only)

## 1. Scope & goals

This batch delivers three tightly related user-visible capabilities:

1. **Upcoming section on Today (`#1697`, ruling 33a)**: Users see
   near-term scheduled and due tasks (beyond today's window, up to
   `[ui] upcoming_days`, default 7 days) in a dedicated **Upcoming**
   section on the Today view (between *Due today* and *Done*). Setting
   `upcoming_days = 0` disables the section. Empty Upcoming unmounts
   cleanly per the §5 mount law.
2. **Promoted UI/reminder time settings (`#1698`, ruling 34a + alarm
   snooze)**: Users can configure six previously hardcoded presentation
   time constants in Settings (and via CLI `taskboard config set`):
   - `[ui] upcoming_days` (default `7`, `0..=3652`)
   - `[ui] review_window_short_days` / `[ui] review_window_long_days`
     (defaults `7` / `30`, `1..=365`)
   - `[reminders] snooze_postpone_mins` (default `60`, `1..=10080`)
   - `[reminders] snooze_spans_mins` (default `60, 240, 1440, 4320`,
     1–6 positive entries, each `1..=43200`)
   - `[reminders] alarm_window_snooze_mins` (default `10`, `1..=1440`)
     — honored by the alarm window's Snooze button and keyboard verb
   - `[ui] timer_preset_mins` (default `1, 5, 10, 25, 60`, 1–6 positive
     entries, each `1..=1440`)
3. **Collapsible Today sections (`#1699`, ruling 35a)**: Users can
   collapse and expand Today sections (*Overdue*, *Scheduled*, *Due
   today*, *Upcoming*, *Done*, *Habits*, *Timers*) by clicking the
   `SectionHeader` row (or activating it via keyboard). Collapsed
   sections keep their header + count badge visible, `if`-unmount their
   body per §5, and are skipped by the Today keyboard focus walk.
   Collapse state is per-session display state (zero SQLite/wire
   change). On kiosk, sections are non-collapsible and stay expanded.

**Non-goals (with homes):**
- `delivery_prune_age()` (90d) stays a domain constant (`#201`).
- Per-habit snooze spans stay deferred (`#959`).
- Persistent/re-orderable Today layout stays deferred (`#1444`).
- Per-run alarm window snooze duration picker stays out of scope
  (the alarm window uses the configured `alarm_window_snooze_mins`).

## 2. Capability × surface matrix

<!-- Rows: every verb on every entity this feature touches — CREATE VERBS
ENUMERATED BY DEFAULT. Cells: D display, E edit, C create, X remove +
story ID. "—" = deliberately absent; every "—" on a core verb needs a
ruling below. Platform-qualify where kiosk differs: "E (desktop)".
Header row is a parser contract — do not rename or reorder columns. -->

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| today.upcoming.view | — | — | D (US-1) | — | — | — | — |
| today.section.toggle_collapse | — | — | E (desktop) (US-3) | — | — | — | — |
| setting.upcoming_days.edit | — | — | D (US-1) | — | E (desktop) (US-2) | — | E (US-2) |
| setting.review_windows.edit | — | — | — | D (US-2) | E (desktop) (US-2) | — | E (US-2) |
| setting.snooze_postpone.edit | — | — | D (US-2) | — | E (desktop) (US-2) | — | E (US-2) |
| setting.snooze_spans.edit | — | — | D (US-2) | — | E (desktop) (US-2) | — | E (US-2) |
| setting.alarm_window_snooze.edit | — | — | — | — | E (desktop) (US-2) | — | E (US-2) |
| setting.timer_presets.edit | — | — | D (US-2) | — | E (desktop) (US-2) | — | E (US-2) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | `today.upcoming.view` absent outside Today | Upcoming is a Today-view horizon section; Board already shows all cards and PlanNextDay covers tomorrow specifically. | `#1697` |
| R-2 | `today.section.toggle_collapse` absent on kiosk | Kiosk is a passive display; all non-empty sections stay expanded so unattended screens never hide tasks. | `#1699` |
| R-3 | Settings editing absent on kiosk / non-Settings views | Settings view is desktop-only by existing platform posture; CLI `config set` provides headless editing. | `#1698` |
| R-4 | `delivery_prune_age` not promoted | Explicitly gated on deployment table-size evidence. | `#201` |
| R-5 | Per-habit snooze spans not promoted | Deferred to per-habit reminder configuration. | `#959` |

## 3. User stories

### US-1 — View Upcoming tasks on Today

- **Story**: As a desktop or kiosk user I want near-term scheduled and
  due tasks (within `[ui] upcoming_days`) to appear in an **Upcoming**
  section on the Today view so that tomorrow's and this week's work is
  visible without leaving Today.
- **Platforms**: both
- **Entry points**: Today view (`ViewId::Today`), Settings `[ui]
  upcoming_days`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a live open task scheduled or due in `[today_end,
    today_end + upcoming_days)` (and not already in Overdue, Scheduled,
    or Due today) When Today renders Then the task appears in the
    Upcoming section ordered by earliest upcoming timestamp then
    `(order, id)` — verified by domain unit test + journey test.
  - AC-2: Given `upcoming_days == 0` or no tasks in the upcoming window
    When Today renders Then the Upcoming section is unmounted (zero
    height) — verified by journey test + gating mount probe.
  - AC-3: Given Upcoming has rows When the user walks Today with `j`/`k`
    Then focus visits Upcoming rows in display order between Due today
    and Done — verified by journey test.
  - AC-4: Given kiosk mode with multiple boards When Today renders Then
    Upcoming filters to the focused board's tasks — verified by
    fold/presentation test.

### US-2 — Configure promoted time constants in Settings (including Alarm Window Snooze)

- **Story**: As a desktop user I want to tune the Upcoming horizon,
  Review window pair, reminder snooze postpone and flyout spans, alarm
  window snooze duration, and timer quick-preset ladder in Settings so
  that the app matches my cadence without rebuilding.
- **Platforms**: desktop
- **Entry points**: Settings view (`ViewId::Settings`), CLI
  `taskboard config set <key> <value>`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given valid input in any of the new Settings fields When the
    user commits Then `UiRequest::Set*` persists the typed value to the
    config overlay, updates `SettingsSnapshot`, and live-refreshes the
    consuming surface (Today Upcoming, Review windows, snooze verb /
    flyout, Alarm window snooze command, TimerSetter presets) — verified
    by journey tests + seam tests.
  - AC-2: Given out-of-range or malformed input in any Settings field
    When the user commits Then the field shows invalid state and no
    command is dispatched — verified by journey tests + truth-table
    tests.
  - AC-3: Given an awaiting alarm in the alarm window When the user
    clicks Snooze or presses the snooze key Then `SnoozeReminder`
    carries `postpone == settings.alarm_window_snooze_mins` — verified
    by seam test + journey test.

### US-3 — Collapse and expand Today sections

- **Story**: As a desktop user I want to collapse and expand individual
  sections on the Today view via their section header so that I can
  focus on the sections that matter right now without losing sight of
  item counts.
- **Platforms**: desktop (kiosk stays expanded and non-collapsible)
- **Entry points**: Clicking `SectionHeader` on Today task sections,
  Habits, or Timers; keyboard activation on a focused header
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an expanded Today section with rows When the user clicks
    its `SectionHeader` Then the section collapses: its body unmounts
    (`if`-gated per §5), its chevron flips to collapsed, and its header
    + count badge remain visible — verified by journey test + gating
    mount probe.
  - AC-2: Given a collapsed Today section When the user clicks its
    `SectionHeader` again Then the section expands and its rows remount
    — verified by journey test.
  - AC-3: Given a collapsed Today section When the user walks Today with
    `j`/`k` Then the walk skips the collapsed section's rows and lands
    on the next visible section's row — verified by journey test.
  - AC-4: Given kiosk mode When Today renders Then `SectionHeader`
    disclosure is disabled/absent and all non-empty sections remain
    expanded — verified by kiosk gate test.

## 4. Journey specs

### US-1 — View Upcoming tasks on Today

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Today view (`TodayView`) | Open Today with a tomorrow-scheduled task and `upcoming_days = 7` | — display only | Upcoming section mounts between Due today and Done showing the task row and count | If `upcoming_days = 0` or no upcoming tasks exist, section unmounts cleanly |
| US-1/S2 | Today view (`TodayView`) | Press `j` / `k` to walk across Due today → Upcoming → Done | `ActionId::NavNextItem` / `ActionId::NavPrevItem` | Focus enters Upcoming rows in order and advances to Done | If Upcoming is empty, walk skips directly to Done |

### US-2 — Configure promoted time constants in Settings (including Alarm Window Snooze)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Settings view (`SettingsView` — Upcoming days field) | Enter `14` and commit | `UiRequest::SetUpcomingDays(14)` | Persists `[ui] upcoming_days = 14`; Today Upcoming horizon updates live | Invalid/over-ceiling input (>3652) marks field invalid; Escape reverts echo |
| US-2/S2 | Settings view (`SettingsView` — Review windows fields) | Enter `14` / `60` and commit | `UiRequest::SetReviewWindowShortDays(14)` / `UiRequest::SetReviewWindowLongDays(60)` | Persists review window pair; Review strips re-derive live | Zero or >365 marks field invalid; Escape reverts echo |
| US-2/S3 | Settings view (`SettingsView` — Snooze postpone & spans fields) | Enter `30` (postpone) and `30, 120, 1440` (spans) and commit | `UiRequest::SetSnoozePostponeMins(30)` / `UiRequest::SetSnoozeSpansMins(vec![30, 120, 1440])` | Persists snooze settings; keyboard snooze verb and flyout ladder update live | Empty/zero/over-ceiling marks field invalid; Escape reverts echo |
| US-2/S4 | Settings view (`SettingsView` — Alarm window snooze field) + Alarm window (`AlarmWindow`) | Set alarm snooze to `15`, then click Snooze in AlarmWindow | `UiRequest::SetAlarmWindowSnoozeMins(15)` then `StateCommand::SnoozeReminder { postpone: 15m }` | Alarm window dispatches `SnoozeReminder` with 15-minute postpone | Invalid input (>1440 or 0) marks field invalid; Escape reverts echo |
| US-2/S5 | Settings view (`SettingsView` — Timer presets field) + `TimerSetter` | Enter `2, 5, 15, 30` and commit, then open TimerSetter | `UiRequest::SetTimerPresetMins(vec![2, 5, 15, 30])` | TimerSetter renders the updated preset buttons and quick-fills on click | Empty/zero/over-ceiling marks field invalid; Escape reverts echo |

### US-3 — Collapse and expand Today sections

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Today view (`SectionHeader` on a task/habits/timers section) | Click section header to collapse | `today-section-toggled(section_key)` (adapter display state) | Section body unmounts (`if`-gated), chevron flips to collapsed, count badge stays visible | Clicking again expands the section immediately; kiosk disables toggle |
| US-3/S2 | Today view (`TodayView`) | Press `j` / `k` while a section is collapsed | `ActionId::NavNextItem` / `ActionId::NavPrevItem` | Walk skips collapsed section rows and lands on next visible row | If all sections are collapsed, focus clears cleanly without panic |

## 5. Interaction flows

```mermaid
flowchart LR
    S[SettingsView] -->|US-2/S1 SetUpcomingDays| T[TodayView Upcoming]
    S -->|US-2/S4 SetAlarmWindowSnoozeMins| A[AlarmWindow Snooze]
    S -->|US-2/S5 SetTimerPresetMins| TS[TimerSetter Presets]
    T -->|US-1/S2 j/k walk| T
    T -->|US-3/S1 click SectionHeader| C[Section Collapsed]
    C -->|US-3/S1 click SectionHeader| T
    C -->|US-3/S2 j/k skips| T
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
Header row is a parser contract — do not rename or reorder columns. -->

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `crates/taskboard-ui-slint/ui/views/today-view.slint` | `TodaySectionBlock` | `row-activated` | `adapter/today.rs` | `ActionId::NavNextItem` | — (display/walk) | `TodayRow::Task` | US-1/S1, US-1/S2 | `today_upcoming_and_collapsible_journeys.rs::us1_s1_upcoming_section_renders_between_due_and_done`, `today_upcoming_and_collapsible_journeys.rs::us1_s2_upcoming_rows_walk_in_display_order` |
| W-2 | `crates/taskboard-ui-slint/ui/widgets/section-header.slint` | `SectionHeader` | `toggled` | `adapter/today.rs` | — | — (adapter display state) | `TodaySectionKey` | US-3/S1, US-3/S2 | `today_upcoming_and_collapsible_journeys.rs::us3_s1_today_section_collapses_and_reexpands`, `today_upcoming_and_collapsible_journeys.rs::us3_s2_the_walk_skips_the_collapsed_section` |
| W-3 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | `TextField` (Upcoming days) | `general-committed` | `adapter/settings_vm.rs` | — | `UiRequest::SetUpcomingDays` | — | US-2/S1 | `settings_time_constants_journeys.rs::us2_s1_upcoming_days_setting_updates_today` |
| W-4 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | `TextField` (Review windows) | `general-committed` | `adapter/settings_vm.rs` | — | `UiRequest::SetReviewWindowShortDays`; `UiRequest::SetReviewWindowLongDays` | — | US-2/S2 | `settings_time_constants_journeys.rs::us2_s2_review_windows_setting_updates_review` |
| W-5 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | `TextField` (Snooze postpone & spans) | `general-committed` | `adapter/settings_vm.rs` | — | `UiRequest::SetSnoozePostponeMins`; `UiRequest::SetSnoozeSpansMins` | — | US-2/S3 | `settings_time_constants_journeys.rs::us2_s3_snooze_settings_update_verb_and_flyout` |
| W-6 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | `TextField` (Alarm window snooze) | `general-committed` | `adapter/settings_vm.rs` | — | `UiRequest::SetAlarmWindowSnoozeMins`; `StateCommand::SnoozeReminder` | — | US-2/S4 | `settings_time_constants_journeys.rs::us2_s4_alarm_window_snooze_setting_honored` |
| W-7 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | `TextField` (Timer presets) | `general-committed` | `adapter/settings_vm.rs` | — | `UiRequest::SetTimerPresetMins` | — | US-2/S5 | `settings_time_constants_journeys.rs::us2_s5_timer_presets_setting_updates_setter` |

## 7. Command-contract delta

<!-- Every new/changed StateCommand, UiRequest, ActionId the journeys
imply — enumerated here BEFORE engine chunks are planned. This section
is the derivation hinge: engine work items exist because a journey step
dispatches them. Header row is a parser contract — do not rename or
reorder columns. -->

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| UiRequest | `SetUpcomingDays` | `u32` (`0..=3652`) | US-1, US-2 |
| UiRequest | `SetReviewWindowShortDays` | `u32` (`1..=365`) | US-2 |
| UiRequest | `SetReviewWindowLongDays` | `u32` (`1..=365`) | US-2 |
| UiRequest | `SetSnoozePostponeMins` | `u32` (`1..=10080`) | US-2 |
| UiRequest | `SetSnoozeSpansMins` | `Vec<u32>` (1..=6 items, each `1..=43200`) | US-2 |
| UiRequest | `SetAlarmWindowSnoozeMins` | `u32` (`1..=1440`) | US-2 |
| UiRequest | `SetTimerPresetMins` | `Vec<u32>` (1..=6 items, each `1..=1440`) | US-2 |

## 8. Verification plan

- **Journey tests** (step-ID-named):
  - `today_upcoming_and_collapsible_journeys.rs::us1_s1_upcoming_section_renders_between_due_and_done`
  - `today_upcoming_and_collapsible_journeys.rs::us1_s2_upcoming_rows_walk_in_display_order`
  - `today_upcoming_and_collapsible_journeys.rs::us3_s1_today_section_collapses_and_reexpands`
  - `today_upcoming_and_collapsible_journeys.rs::us3_s2_the_walk_skips_the_collapsed_section`
  - `settings_time_constants_journeys.rs::us2_s1_upcoming_days_setting_updates_today`
  - `settings_time_constants_journeys.rs::us2_s2_review_windows_setting_updates_review`
  - `settings_time_constants_journeys.rs::us2_s3_snooze_settings_update_verb_and_flyout`
  - `settings_time_constants_journeys.rs::us2_s4_alarm_window_snooze_setting_honored`
  - `settings_time_constants_journeys.rs::us2_s5_timer_presets_setting_updates_setter`
- **Seam tests**: exact `UiRequest::Set*` and `StateCommand::SnoozeReminder`
  payload assertions (including `alarm_command` with configured
  `alarm_window_snooze_mins`).
- **Fold/presentation tests**: `days::today_sections_with_horizon`
  window/precedence/ordering tests, `settings.rs` proptests + lenient
  serde round-trip tests, `view_state.rs` `today_rows` walk-skip tests,
  `small_widget_probe.slint` (`SectionHeader` disclosure anatomy),
  `gating_mount_probe.slint` (§5 `if`-mount verification for collapsed
  sections).
- **Kiosk gates**: `SectionHeader` `collapsible: false` on kiosk;
  Upcoming filters to focused board on kiosk.
- **Manual**: Stage 3 walkthrough verifying visual chevron alignment,
  two-column Today layout with Upcoming + collapsed sections, Settings
  field layout, and golden PNG diffs.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-m1a-today-upcoming-collapsible-and-alarm-snooze-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
  homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues (already homed: `#201`, `#959`,
  `#1444`)
