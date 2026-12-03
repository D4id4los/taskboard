# [Plan] M1a — Today Upcoming Section (#1697), Promoted Time Settings + Alarm Snooze (#1698), and Collapsible Today Sections (#1699)

- **Date**: 2026-12-03
- **Branch**: `feat/ui-m1a-today-upcoming-collapsible-and-alarm-snooze`
- **Base**: `origin/main` (`40a02404`)
- **UX Journey Plan**: `.artifacts/plans/2026-12-03-m1a-today-upcoming-collapsible-and-alarm-snooze-ux-plan.md`
- **Issues**: `#1697` (ruling 33a), `#1698` (ruling 34a + alarm snooze), `#1699` (ruling 35a)

---

## 1. Architecture & Invariants Summary

- **SQLite / Wire Format Impact**: **None.** No SQLite schema migration is needed. New roaming settings extend `ROAMING_SETTING_NAMES` / `RoamingSettingValue` in `crates/taskboard-domain/src/settings.rs` and `SettingsSnapshot` (which uses `#[serde(default)]` for backward-compatible decoding). Today section collapse state is per-session display state held in `ViewState` / adapter (zero persistence/wire change).
- **Type-Driven Policy (AGENTS.md §2)**: All new settings follow the house A1 `DueSoonDays` pattern (`crates/taskboard-domain/src/settings.rs:125-190`): hand-rolled private-field newtypes, fallible `new(...)` minting constructor with explicit ceiling, lenient `TryFrom` serde decoding to `Default`, and `ROAMING_SETTING_NAMES` registration.
- **§5 Mount Law (`docs/coding_guidelines.org`)**: Both empty sections and collapsed sections MUST be `if`-mounted (`if (!sec.collapsed):`), never `visible: false`, so collapsed bodies contribute zero height and zero layout gap.
- **`scripts/mutation-accepted.txt` Line-Shift Audit**: **Zero line shifts.**
  - `crates/taskboard-ui-slint/src/presentation.rs:34-36`: replace the 3-line stale `DUE_SOON_HORIZON` comment with a 3-line corrected comment (net delta = 0).
  - `crates/taskboard-ui-slint/src/presentation.rs:3242-3255`: update `alarm_command` in-place to accept `snooze: TimeDelta` (or keep `alarm_command` calling `alarm_command_with_snooze` added after line 8970 — preserving exact line count at 3215–3269, net delta = 0).
  - Any new helpers in `presentation.rs` MUST be placed **after line 8970** (below all `scripts/mutation-accepted.txt` entries).
  - `crates/taskboard-ui-slint/src/view_state.rs`: all edits occur at line 2498+ (well below the single accepted entry at line 1912, net delta = 0).

---

## 2. Detailed TDD Implementation Steps

### Phase A — Domain Settings & Today Upcoming Query (`taskboard-domain`, `taskboard-sync-files`, `taskboard-app`)

#### A1. Typed Settings Newtypes (`crates/taskboard-domain/src/settings.rs`)
Add the following A1 newtypes modeled on `DueSoonDays` (`settings.rs:125-190`), with `#[serde(default)]` fields on `SettingsSnapshot` and variants in `ROAMING_SETTING_NAMES` / `RoamingSettingValue` (`settings.rs:326-375`):
1. `UpcomingDays(u32)` — default `7`, range `0..=3652` (`InvalidUpcomingDays`). `0` disables the Upcoming section. Method `horizon(self) -> TimeDelta`.
2. `ReviewWindowDays(u32)` — range `1..=365` (`InvalidReviewWindowDays`). Two fields on `SettingsSnapshot`: `review_window_short_days` (default `7`) and `review_window_long_days` (default `30`).
3. `SnoozeMinutes(u32)` — default `60`, range `1..=10080` (`InvalidSnoozeMinutes`). Field: `snooze_postpone_mins`. Method `delta(self) -> TimeDelta`.
4. `SnoozeSpans(Vec<u32>)` — default `vec![60, 240, 1440, 4320]`, 1..=6 entries each `1..=43200` (`InvalidSnoozeSpans`). Field: `snooze_spans_mins`. Method `deltas(&self) -> Vec<TimeDelta>`.
5. `AlarmSnoozeMinutes(u32)` — default `10`, range `1..=1440` (`InvalidAlarmSnoozeMinutes`). Field: `alarm_window_snooze_mins`. Method `delta(self) -> TimeDelta`.
6. `TimerPresets(Vec<u32>)` — default `vec![1, 5, 10, 25, 60]`, 1..=6 entries each `1..=1440` (`InvalidTimerPresets`). Field: `timer_preset_mins`.

- **TDD tests (`crates/taskboard-domain/src/settings.rs` + `crates/taskboard-state/tests/suite/settings.rs`)**:
  - Mint boundary unit tests & `proptest` properties for each newtype.
  - Update `roaming_setting_names_is_exactly_the_classified_list` and `taskboard-sync-files/src/settings.rs` round-trip tests.

#### A2. Config, Overlay, and CLI Wiring (`crates/taskboard-app`)
Following the exact `due_soon_days` pattern across:
- `crates/taskboard-app/src/config.rs`: add fields under `UiConfig` (`upcoming_days`, `review_window_short_days`, `review_window_long_days`, `timer_preset_mins`) and `RemindersConfig` (`snooze_postpone_mins`, `snooze_spans_mins`, `alarm_window_snooze_mins`), validation errors, and `SettingsSnapshot` conversion.
- `crates/taskboard-app/src/settings_overlay.rs`: add `set_upcoming_days`, `set_review_window_short_days`, `set_review_window_long_days`, `set_snooze_postpone_mins`, `set_snooze_spans_mins`, `set_alarm_window_snooze_mins`, `set_timer_preset_mins`.
- `crates/taskboard-app/src/commands/config.rs` & `output.rs`: register CLI `ConfigKey` variants (`ui.upcoming_days`, `ui.review_window_short_days`, `ui.review_window_long_days`, `ui.timer_preset_mins`, `reminders.snooze_postpone_mins`, `reminders.snooze_spans_mins`, `reminders.alarm_window_snooze_mins`).
- `crates/taskboard-app/src/ui.rs` & `ui_requests.rs`: mirror into `SettingsSnapshot` / `UiRequest::Set*` handlers and live-settings registry.
- **TDD tests**: `config.rs` round-trip & validation tests, `settings_overlay.rs` write/read tests, `tests/services/ui_live_settings.rs` live-update test.

#### A3. Domain Upcoming Section Query (`crates/taskboard-domain/src/days.rs`)
- Extend `TodaySections` (`days.rs:304-317`) with `pub upcoming: Vec<TaskId>`.
- Add `pub fn today_sections_with_horizon(tasks: &BTreeMap<TaskId, Task>, now: Timestamp, window: (Timestamp, Timestamp), upcoming_horizon: TimeDelta) -> TodaySections`:
  - Existing `today_sections(tasks, now, window)` delegates with `TimeDelta::zero()` (preserves all existing callers & unit tests without churn).
  - Precedence (first-match, disjoint):
    1. **Overdue** (`duedate < now`)
    2. **Scheduled** (`scheduled ∈ [start, end)`)
    3. **Due today** (`duedate ∈ [now, end)`)
    4. **Upcoming** (when `upcoming_horizon > 0`): live ∧ open ∧ (`scheduled ∈ [end, horizon_end)` ∨ `duedate ∈ [end, horizon_end)`), where `horizon_end = end.checked_add_signed(upcoming_horizon).unwrap_or(DateTime::MAX_UTC)`. Ordered by `(min_effective_upcoming_ts, task.order, task.id)`.
    5. **Done** (`done ∈ [start, end)`).
- **TDD tests (`days.rs`)**: half-open boundary `[end, horizon_end)`, zero horizon yields empty `upcoming`, first-match precedence (task scheduled today and due tomorrow lands in Scheduled, not Upcoming), ordering by earliest upcoming timestamp then `(order, id)`.

---

### Phase B — Presentation, ViewState, and Router (`taskboard-ui-slint`)

#### B1. Stale Comment Fix & Alarm Window Snooze (`crates/taskboard-ui-slint/src/presentation.rs`, `router.rs`, `models.rs`)
- `presentation.rs:34-36`: update the 3-line comment on `DUE_SOON_HORIZON` (exact 3 lines, 0 shift) noting it is the default fallback for `[ui] due_soon_days`.
- `presentation.rs:3242`: keep `alarm_command(row, verb)` delegating to `alarm_command_with_snooze(row, verb, ALARM_WINDOW_SNOOZE)` (defined after line 8970!) so existing callers/tests compile unchanged while the adapter calls `alarm_command_with_snooze(row, verb, self.alarm_window_snooze)`.
- `router.rs:15-37`: add `snooze_span_from(spans: &[TimeDelta], postpone: TimeDelta, index: usize) -> TimeDelta` so the adapter passes the live configured spans & postpone from `SettingsSnapshot`.
- `models.rs:1810`: thread `[short_days, long_days]` from `SettingsSnapshot` into the review window projection instead of hardcoded `REVIEW_WINDOW_DAYS`.

#### B2. Today Upcoming & Collapse State (`crates/taskboard-ui-slint/src/view_state.rs`, `models.rs`, `adapter/`)
- Add `TodaySectionKey` enum (`Overdue`, `Scheduled`, `DueToday`, `Upcoming`, `Done`, `Habits`, `Timers`) and `collapsed_today_sections: BTreeSet<TodaySectionKey>` on `ViewState` (all expanded by default; per-session display state).
- Add `ViewState::toggle_today_section(&mut self, key: TodaySectionKey, state: &AppState, kiosk: bool, day: &DayCtx)` (no-op when `kiosk == true`; if the currently focused `TodayRow` was inside the newly collapsed section, retarget focus to the nearest remaining visible row or clear focus).
- Update `ViewState::today_domain` (`view_state.rs:2503-2527`) to:
  - Call `today_sections_with_horizon(&state.tasks, day.now, day.window, day.upcoming_horizon)`.
  - Chain `overdue`, `scheduled`, `due_today`, `upcoming`, `done_today`, **skipping** any section in `self.collapsed_today_sections` (unless `kiosk`).
- Update `ViewState::today_rows` (`view_state.rs:2540-2565`) to skip `Habits` when `TodaySectionKey::Habits` is collapsed and skip `BreakRule` rows when `TodaySectionKey::Timers` is collapsed (unless `kiosk`).
- Update `TodaySectionModel` (`models.rs:3819-3822` + Slint struct) to carry 5 task sections (`Overdue | Scheduled | Due today | Upcoming | Done`) and `collapsed: bool` + `section_key: int`.

---

### Phase C — Slint Widgets & Views (`crates/taskboard-ui-slint/ui/`)

#### C1. `SectionHeader` Disclosure Affordance (`ui/widgets/section-header.slint`)
- Add properties & callback:
  - `in property <bool> collapsible: false;`
  - `in property <bool> collapsed: false;`
  - `callback toggled();`
  - `out property <bool> chevron-shown-out: chevron-icon.visible;`
- Render leading chevron `Icon` (`kind: root.collapsed ? IconKind.chevron-up : IconKind.chevron-down; visible: root.collapsible;`).
- Wrap the title + chevron + count region in a clickable `TouchArea` (enabled when `root.collapsible`) with `AccessibleRole.button`, `accessible-expanded: !root.collapsed`, and `accessible-action-default => { if (root.collapsible) { root.toggled(); } }`.
- Keep trailing `@children` outside the toggle `TouchArea` so trailing action buttons (e.g. timer add button) remain independently clickable.

#### C2. `TodayView` Adoption & Structural Inventory (`ui/views/today-view.slint`)
- **`TodayClipFacts`** (`today-view.slint:73-96`): extend `e0..e3` / `h0..h3` to `e0..e4` / `h0..h4` for the 5 task sections (`0=Overdue, 1=Scheduled, 2=DueToday, 3=Upcoming, 4=Done`).
- **`FocusScrollHint` slots**:
  - Task sections: `0..=4`
  - `HabitsBlock`: slot `5` (was `4` at `today-view.slint:393`)
  - `TimersBlock`: slot `6` (was `5` at `today-view.slint:377`)
  - Update adapter `focus_scroll` emission to match slots `0..=6`.
- **`TodaySectionBlock`** (`today-view.slint:211-265`):
  - Replace inline `HorizontalLayout` with `SectionHeader { title: sec.label; count: sec.count; collapsible: !root.kiosk; collapsed: sec.collapsed; toggled => { root.section-toggled(sindex); } }`.
  - Gate `row-viewport-clip` with `if (!sec.collapsed):` per §5 mount law!
- **`HabitsSection` & `TimersSection`**: pass `collapsible: !kiosk`, `collapsed`, `toggled` to their `SectionHeader` and `if (!collapsed):` gate their bodies.

#### C3. `SettingsView`, `TimerSetter`, and `AlarmWindow`
- `ui/views/settings-view.slint`: add fields for `upcoming-days`, `review-window-short`, `review-window-long`, `snooze-postpone`, `snooze-spans`, `alarm-window-snooze`, and `timer-presets` following the `due-soon-days` `TextField` + validity + echo + env-locked pattern (`settings-view.slint:298-303, 1916-1925`).
- `ui/compositions/timer-setter.slint`: bind quick-preset buttons to `in property <[TimerPresetItem]> presets` pushed from `SettingsSnapshot.timer_preset_mins` (defaulting to `1m/5m/10m/25m/1h`).
- `ui/alarm-window.slint`: Snooze button & key route through `alarm_command_with_snooze` using `settings.alarm_window_snooze_mins`.

---

## 3. Probe, Journey, and Golden PNG Impact

- **Slint Probes**:
  - `tests/small_widget_probe.slint`: add `SectionHeader` disclosure anatomy check (`collapsible: true`, `collapsed` true/false chevron visibility).
  - `tests/gating_mount_probe.slint`: verify collapsed Today section body unmounts (`if`-gated, zero height).
- **New Journey Tests** (`crates/taskboard-ui-slint/tests/journeys/`):
  - `today_upcoming_and_collapsible_journeys.rs`: `us1_s1_s2_upcoming_section_renders_and_walks`, `us3_s1_s2_today_section_collapses_and_walk_skips`, plus kiosk non-collapsible gate.
  - `settings_time_constants_journeys.rs`: `us2_s1` through `us2_s5` (including invalid-input rejection and Escape revert).
- **Expected Golden PNG Re-baselines** (due to `SectionHeader` adoption + chevron on desktop Today and new fields on Settings):
  - Today desktop goldens: `today-0.5-*.png`, `today-1.5-1000.png`, `today-2.0-1000.png`, `today-3.0-*.png`, `today-habits-1.0-1000.png`, `today-light-1.0-1000.png`, `today-two-column-1.0-1600.png`, `today-two-column-light-1.0-1600.png`.
  - Settings goldens: `settings-1.0-600.png`, `settings-1.0-1000.png`, `settings-1.0-1500.png`, `settings-light-1.0-1000.png`.
  - Expected **unchanged**: `today-empty-1.0-1000.png`, `kiosk-today-0.5-1000.png`, `today-habits-kiosk-0.5-1000.png` (kiosk has `collapsible: false`, no chevron), `alarm-window-*.png`.
  - **Implementation findings (stage 2, 2026-12-03 — the measured drift
    set)**: the disclosure chevron renders on EVERY desktop section
    header (task sections, Habits, Timers — the adoption's letter), and
    the today view sits behind every translucent overlay capture
    (action-menu, capture/focus overlays, review-walk, search-palette,
    notification), so those goldens inherit the header's chevron-scale
    change (~850 px each at scale 1.0 — one icon's anti-aliasing). The
    measured set is 34 files: the today desktop family, the settings
    family, and that overlay family; `today-habits-kiosk-0.5` and
    `alarm-window-*` stayed identical, `today-empty` drifted only by
    `today-empty` drifted only by the Timers header's chevron (855 px),
    and `kiosk-today-0.5-1000` carries a 14-px diff — verified in Stage 3
    at pixel level (`y=136..=140`, `x=35..=36` vs `x=513..=514`): adopting
    the shared `SectionHeader` (which includes a trailing spacer) moved
    the `Overdue` count digit `1` from the center of the window next to
    the `Overdue` label, matching `Timers 0` directly above it (a genuine
    visual fix, not a layout regression; the kiosk laws themselves — no
    chevron, non-collapsible, board filter — are typed-verified by
    `us3_s4_kiosk_stays_expanded_and_non_collapsible`).
