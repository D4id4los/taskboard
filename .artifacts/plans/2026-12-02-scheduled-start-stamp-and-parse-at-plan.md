# [Plan] Bare Start/Scheduled Date Stamping (`#1764`) & Unified Alarm `--at` Grammar (`#1761`)

- **Date**: 2026-12-02 (stage-1 planning agent)
- **Kind**: chunk plan (three-stage dispatch) — TDD-first, no implementation in stage 1.
- **Branch**: `fix/date-scheduled-start-and-parse-at` (worktree `../taskboard-WT-fix-date-scheduled-start-and-parse-at`, based on `origin/main` @ `7f2ecfbe`).
- **Issues**:
  - **`#1764`** (`bug`, `p2`, `ui`, `dx`, `effort:low`, `scope:existing`): bare start/scheduled dates (`YYYY-MM-DD`) stamp day-window end (`day_last_instant`) instead of day-window start (`day_first_instant`).
  - **`#1761`** (`backlog`, `refactoring`, `p3`, `effort:low`, `scope:existing`): unify the host-local alarm `--at` grammar across `crates/taskboard-app/src/cli.rs::parse_at_flag` (fixing its double `chrono::Local::now()` read) and `crates/taskboard-ui-slint/src/presentation.rs::parse_at_instant` behind `taskboard_domain::date_entry`.
- **Origin / UX posture**:
  - Builds directly on merged PR `#1762` (`#1010`, `.artifacts/plans/2026-12-02-unify-date-entry-parser-plan.md`).
  - `#1764` is a bug fix aligning bare `scheduled` date entry with the already-accepted UX contract in `.artifacts/plans/2026-11-25-sound-today-colour-journeys-schedule-colour-ux-plan.md` (D-1: `scheduled` = `day_first_instant`, `duedate` = `day_last_instant`). `#1761` is an internal deduplication refactor with zero behavior change. No new UX journey plan is required.
  - Existing UX-plan test bindings preserved in place: `due_edit.rs::empty_means_clear` (`2026-11-14-task-editing-ux-plan.md` W-4) and `commands/mod.rs::us1_s3_cli_bare_date_matches_the_gui_instant` (`2026-11-16-task-detail-editor-ux-plan.md` W-2, updated to assert `day_first_instant` for `--scheduled` and `day_last_instant` for `--due`).
- **Standing laws**:
  - `taskboard-domain` stays pure Rust + `chrono` + `thiserror`, `#![forbid(unsafe_code)]`, `// SPDX-License-Identifier: MIT OR Apache-2.0`, zero IO/async/UI dependencies.
  - Type-driven house A1 pattern (`docs/coding_guidelines.org` §2.1): make the bare-date edge an explicit enum (`BareDateStamp`) so no caller can default to the wrong day boundary.
  - Single-read clock capture (`docs/coding_guidelines.org` §2.2) on CLI `parse_at_flag`.
  - One behavior, one test, lowest layer (`AGENTS.md` §5); typed outcomes only (no message-text assertions); no weakened tests.
  - Sub-agent discipline (`docs/agent_dispatch.org`): never run `cargo llvm-cov`; every `cargo` call routes through `scripts/memory-gate.sh <cmd>` (mutants `--list` through `scripts/mutants-gate.sh`); never push, open a PR, or pass `--no-verify`.

---

## 1. Verified Facts on `origin/main` @ `7f2ecfbe`

### 1.1 Issue `#1764` — All bare-date `scheduled` vs `duedate` sites

| Layer / File | Site | Current behavior for bare `YYYY-MM-DD` | Required behavior |
|---|---|---|---|
| `crates/taskboard-domain/src/days.rs:220-275` | `DayCalendar` | Has `day_last_instant(&self, date)` (`:262`), but **no `day_first_instant(&self, date)` method** (only free fn `days::day_first_instant` at `:142`). `day_end` doc (`:248`) lumps due/scheduled onto `day_last_instant`. | Add symmetric `DayCalendar::day_first_instant(&self, date)` delegating to `day_first_instant(date, self.day_start_time, self.offset)`; update `day_end` doc. |
| `crates/taskboard-domain/src/date_entry.rs:158,232` | `DateEntry::resolve_stamp`, `DueSpec::resolve_stamp` | Both hardcode `day.day_last_instant(date)` with no boundary parameter. | Take `bare: BareDateStamp` (`DayStart` → `day.day_first_instant(date)`, `DayEnd` → `day.day_last_instant(date)`). |
| `crates/taskboard-app/src/commands/mod.rs:2114-2115` | `task_changes` | Both `due` and `scheduled` call `spec.resolve_stamp(day)` (`day_last_instant`). | `due` → `BareDateStamp::DayEnd`; `scheduled` → `BareDateStamp::DayStart`. |
| `crates/taskboard-app/src/cli.rs:628-633, 2143-2152` | `parse_due` rustdoc & `TaskEditFlags::{due, scheduled}` `--help` | `--due` help still says stale `(midnight UTC)`; `--scheduled` says "the `--due` vocabulary"; `parse_due` doc cites `day_last_instant` only. | Update `--due` help ("end of that local day window"), `--scheduled` help ("start of that local day window"), and `parse_due` rustdoc. Verified zero `--help` snapshot/text tests break. |
| `crates/taskboard-ui-slint/src/due_edit.rs:125-131` | `parse_stamp` | Hardcodes `DateEntry::resolve_stamp(now, day)` (`day_last_instant`). | Take `bare: BareDateStamp`, delegate to `DateEntry::parse(text)?.resolve_stamp(now, day, bare)`. |
| `crates/taskboard-ui-slint/src/adapter/seams/due.rs:96-106` | `on_task_date_accepted` | Calls `due_edit::parse_stamp(&text, Utc::now(), &a.calendar())` identically for `DateField::Due` and `DateField::Scheduled`. | Dispatch via `Flow::EditDate { field, .. }` → `bare_stamp_for_field(field)` (`Due => DayEnd`, `Scheduled => DayStart`). |
| `crates/taskboard-ui-slint/src/adapter/seams/due.rs:272-320` | `on_task_date_day_clicked` | **Also buggy (`:306`)!** Date-only picker (`picker_time.is_none()`) unconditionally stamps `a.calendar().day_last_instant(date)` for both `Due` and `Scheduled` (the exact operator-reported picker-click symptom!). | Dispatch via `Flow::EditDate { field, .. }` → `bare_stamp_for_field(field).stamp(&a.calendar(), date)` when `picker_time.is_none()`; timed picks stay `picker.commit_instant(&chrono::Local)`. |
| `crates/taskboard-ui-slint/src/adapter/seams/due.rs:563-599` | `settle_date_editor` | **Also buggy (`:588`)!** Click-away / focus-loss settle calls `due_edit::parse_stamp(&text, now, &a.calendar())` (`day_last_instant`) for both `Due` and `Scheduled`. | Dispatch via `Flow::EditDate { field, .. }` → `bare_stamp_for_field(field)`. |
| `crates/taskboard-ui-slint/src/adapter/walk.rs:326-358` | `WalkIntent::CarryDateCommit` | **Sibling bug found in Stage 1 (`:327`)!** Calls `due_edit::parse(&text, self.day_ctx().now, &calendar.offset)` (local `00:00`, ignoring `day_start_time`), while `CarryTomorrow` (`:295-305`) uses `next.start()` (`day_first_instant`). Under `day_start = 05:00`, carrying to `2030-03-01` lands inside `2030-02-28`'s window (`00:00`). | Switch `:327` to `due_edit::parse_stamp(&text, self.day_ctx().now, &calendar, BareDateStamp::DayStart)`. Preserves default `day_start = 00:00` tests (`day_first_instant == 00:00`) and fixes custom `day_start_time`. |

**Verified unchanged GUI `due_edit` preview/sync helpers**:
- `due_edit::echo` (`due_edit.rs:137`), `due_edit::field_validity` (`:585`), `due_edit::format_entry` (`:154`), `due_edit::sync_buffer_picker` (`:623`), and `DuePickerState` (`:359`) were all inspected.
- While typing/picking a bare date `"2026-12-02"`, `echo` calls `due_edit::parse` (local midnight → `"sets 2026-12-02"`, intentionally date-only for both `Due` and `Scheduled`, pinned in `due_edit.rs:719,725`), `field_validity` validates the shared grammar, and `sync_buffer_picker` keeps `picker.time() == None` (`--:--`).
- Once committed with `day_start = 05:00`, `Scheduled` stores `2026-12-02 05:00` local (`day_first_instant`), so `presentation::scheduled_phrase`, `format_entry` on reopen (`"2026-12-02 05:00"`, or `"2026-12-02"` when `day_start = 00:00`), and `DuePickerState::open` (`cursor = 2026-12-02`, `time = Some(05:00)`) all display and reopen on the exact target day and start instant (instead of next-day `04:59`).
- Explicit time entries (`YYYY-MM-DD HH:MM`), quick-list/stepper timed picks (`on_task_date_time_accepted`, `on_task_date_day_clicked` with `picker_time.is_some()`), relative offsets (`+N<m|h|d|w>`), and clear (`""` / `"none"`) remain completely unchanged on both `Due` and `Scheduled`.

### 1.2 Existing tests that pinned the old buggy `scheduled` = `day_last_instant` behavior

Three existing tests across two files explicitly pinned the old buggy behavior and MUST be updated in Stage 2:
1. **`crates/taskboard-app/src/commands/mod.rs:3448-3465`** (`set_tests::us1_s3_cli_bare_date_matches_the_gui_instant`): line 3464 asserts `changes.scheduled == Some(Some(day.day_last_instant(date)))`. Update to assert `changes.duedate == Some(Some(day.day_last_instant(date)))` and `changes.scheduled == Some(Some(day.day_first_instant(date)))` (and `first != last`). Keep exact function name for UX plan W-2.
2. **`crates/taskboard-ui-slint/tests/journeys/task_editors_and_today_journeys.rs:144-188`** (`the_scheduled_editor_reaches_the_boundary_with_parity`): line 170 asserts `scheduled: Some(Some(window_end_utc(2030, 4, 1)))` on typed Return. Update to `window_start_utc(2030, 4, 1)`.
3. **`crates/taskboard-ui-slint/tests/journeys/task_editors_and_today_journeys.rs:260-366`** (`click_away_commits_parseable_and_discards_junk`): line 361 asserts `scheduled: Some(Some(window_end_utc(2030, 3, 1)))` on click-away focus-loss settle. Update to `window_start_utc(2030, 3, 1)`.

(Plus signature-update test call sites in `crates/taskboard-domain/src/date_entry.rs` and `crates/taskboard-ui-slint/src/due_edit.rs`, which previously only had a single `resolve_stamp` / `parse_stamp` mode and will now assert both `DayEnd` and `DayStart`.)

### 1.3 Issue `#1761` — Exact behavioral comparison of `parse_at_flag` vs `parse_at_instant`

| Dimension | CLI `parse_at_flag` (`crates/taskboard-app/src/cli.rs:944-975`) | GUI `parse_at_instant` (`crates/taskboard-ui-slint/src/presentation.rs:2885-2915`) | Unified `AtSpec` (`taskboard_domain::date_entry`) |
|---|---|---|---|
| **Whitespace** | Does NOT trim `raw`. | Calls `rest.trim()` before matching (strips spaces after `"at"`). | `AtSpec::parse(raw)` does NOT trim; CLI passes `raw` verbatim, GUI passes `rest.trim()`. |
| **Arm 1: RFC-3339** | `DateTime::parse_from_rfc3339` → UTC. | Identical. | `AtSpec::Instant(DateTime<Utc>)`; `resolve` returns verbatim. |
| **Arm 2: `YYYY-MM-DD`** | `NaiveDate::parse_from_str(..., "%Y-%m-%d")` → `Local` midnight `.single()`. | Identical over injected `tz`. | `AtSpec::Date(NaiveDate)` via `parse_calendar_date` (single D-4 leniency owner); `resolve` uses `resolve_local(date.and_time(NaiveTime::MIN), tz)`. |
| **Arm 3: `HH:MM[:SS]`** | `%H:%M` then `%H:%M:%S` → today local; rolls to tomorrow when `<= now`. **BUG**: reads `chrono::Local::now()` twice (`:960`, `:965`). | Identical over injected `(now, tz)`, single `now` read, rolls when `instant <= now`. | `AtSpec::Time(NaiveTime)`; `resolve(now, tz)` derives `today = now.with_timezone(tz).date_naive()`, resolves `today`, rolls to `today.succ_opt()?` when `instant <= now`. CLI captures `let now = Utc::now();` **once** (`docs/coding_guidelines.org` §2.2). |
| **Refusal / errors** | Syntax miss → `"expected RFC-3339 ..., YYYY-MM-DD, or HH:MM[:SS]"`; DST miss → `"that local midnight ..."` / `"that local time ..."`. | `Option<DateTime<Utc>>` (`None` on syntax or DST miss). | `AtSpec::parse` returns `Result<AtSpec, DateEntryError>`; `AtSpec::resolve` returns `Result<DateTime<Utc>, DateEntryError>`. CLI preserves exact syntax vs Date/Time DST strings; GUI returns `AtSpec::parse(rest.trim()).ok()?.resolve(now, tz).ok()`. |

### 1.4 Exact `scripts/mutation-accepted.txt` impact for `presentation.rs`

Verified directly against `crates/taskboard-ui-slint/src/presentation.rs` and `scripts/mutation-accepted.txt` on `origin/main` @ `7f2ecfbe`:
- **All other touched files (`days.rs`, `date_entry.rs`, `lib.rs`, `cli.rs`, `commands/mod.rs`, `due_edit.rs`, `adapter/seams/due.rs`, `adapter/walk.rs`)**: **0** entries in `scripts/mutation-accepted.txt`.
- **`crates/taskboard-ui-slint/src/presentation.rs`**: **74** total entries in `scripts/mutation-accepted.txt`:
  - **30 entries above `parse_at_instant`** (lines `110..=2836`, ending with `timer_chip` at `2836:42`) → **0 line shift**.
  - **0 entries inside `parse_at_instant`** (doc + fn occupy lines `2878..=2915`, 38 lines).
  - **44 entries below `parse_at_instant`** (lines `2998..=8887`, starting with `disabled_menu_notice_phrase` at `2998:5` and ending with `habit_month_flipped` at `8887:14`, including `review_card_body` 3364, `walk_*` 3450–3527, `review_window` 3630–3632, `connector_row_status` 6633, `habit_target_phrase` 8319, `habit_quota_error_hint` 8408, `habit_month_label` 8853–8863, `habit_nudge_anchor_phrase` 8874, `habit_month_flipped` 8887).
- **Why zero shift is NOT achievable cleanly without padding — and the `#1718` resolution**:
  - Replacing `parse_at_instant`'s 26-line body (`:2890-2915`) with its 5-line delegation to `AtSpec` shortens lines `2878..=2915` by **−21 lines** (keeping a 6-line doc comment) or **−23/−24 lines** (shorter doc comment). Padding 21+ dummy lines into `presentation.rs` would be artificial dead noise.
  - Furthermore, `presentation.rs` has `#[cfg(test)] mod tests` at lines `3848..~6500` **between** `review_window` (`3632`) and `connector_row_status` (`6633`). Keeping all existing `parse_timer_when_*` and `parse_rule_when_*` tests in `presentation.rs` untouched (they already test prefix dispatch and kill every wrapper mutant on `parse_at_instant`) guarantees **one single uniform line delta** across all 44 entries `> 2915`.
  - Follow the established **`#1718` (`commit 26edb44b`) convention**: update all 44 shifted `presentation.rs` entries in `scripts/mutation-accepted.txt` in the **same commit** as the `presentation.rs` edit (zero drift at every commit!), and verify all 74 `presentation.rs` entries 100% byte-exact via `scripts/mutants-gate.sh -p taskboard-ui-slint --file crates/taskboard-ui-slint/src/presentation.rs --list` + `scripts/mutation-accepted-check.sh --self-test`.

---

## 2. Recorded Design Decisions

### D-1 — Explicit bare-date edge type `BareDateStamp` (`taskboard-domain`)
Add to `crates/taskboard-domain/src/date_entry.rs` (and re-export from `taskboard-domain/src/lib.rs` and `due_edit.rs`):
```rust
/// Which boundary of a local day window a bare `YYYY-MM-DD` entry
/// stamps (issues #893, #1428, #1764).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BareDateStamp {
    /// Opening instant of the day window (`day.day_first_instant(date)`):
    /// used for start / scheduled dates (`--scheduled`, `DateField::Scheduled`,
    /// review-walk carry date).
    DayStart,
    /// Last covered instant of the day window (`day.day_last_instant(date)`):
    /// used for due / deadline dates (`--due`, `DateField::Due`).
    DayEnd,
}

impl BareDateStamp {
    #[must_use]
    pub fn stamp(self, day: &DayCalendar, date: NaiveDate) -> DateTime<Utc> {
        match self {
            Self::DayStart => day.day_first_instant(date),
            Self::DayEnd => day.day_last_instant(date),
        }
    }
}
```
And add `DayCalendar::day_first_instant(&self, date: LocalDate) -> Timestamp` in `crates/taskboard-domain/src/days.rs`:
```rust
#[must_use]
pub fn day_first_instant(&self, date: LocalDate) -> Timestamp {
    day_first_instant(date, self.day_start_time, self.offset)
}
```
Update both stamping methods to require `bare: BareDateStamp`:
- `DateEntry::resolve_stamp(self, now: DateTime<Utc>, day: &DayCalendar, bare: BareDateStamp) -> Result<Option<DateTime<Utc>>, DateEntryError>`
- `DueSpec::resolve_stamp(self, day: &DayCalendar, bare: BareDateStamp) -> Option<DateTime<Utc>>`
- `due_edit::parse_stamp(text: &str, now: DateTime<Utc>, day: &DayCalendar, bare: BareDateStamp) -> Result<Option<DateTime<Utc>>, DueParseError>`

Making `BareDateStamp` mandatory at the type level eliminates the class of bug where a new or shared call site silently inherits `day_last_instant`.

### D-2 — GUI single mapping helper (`adapter/seams/due.rs`) + Review Walk alignment (`adapter/walk.rs`)
In `crates/taskboard-ui-slint/src/adapter/seams/due.rs`:
```rust
fn bare_stamp_for_field(field: crate::view_state::DateField) -> taskboard_domain::BareDateStamp {
    match field {
        crate::view_state::DateField::Due => taskboard_domain::BareDateStamp::DayEnd,
        crate::view_state::DateField::Scheduled => taskboard_domain::BareDateStamp::DayStart,
    }
}
```
Wire all three commit funnels (`on_task_date_accepted`, `on_task_date_day_clicked`, `settle_date_editor`) through `Flow::EditDate { field, .. }` and `bare_stamp_for_field(field)`. In `crates/taskboard-ui-slint/src/adapter/walk.rs:327` (`CarryDateCommit`), switch `due_edit::parse` to `due_edit::parse_stamp(&text, self.day_ctx().now, &calendar, taskboard_domain::BareDateStamp::DayStart)`.

### D-3 — Pure alarm `--at` AST `AtSpec` (`taskboard-domain::date_entry`)
Add to `crates/taskboard-domain/src/date_entry.rs` (and re-export from `lib.rs`):
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtSpec {
    /// Explicit-offset RFC-3339 timestamp, normalized to UTC.
    Instant(DateTime<Utc>),
    /// Bare `YYYY-MM-DD` via `parse_calendar_date` (host-local midnight).
    Date(NaiveDate),
    /// Wall-clock `HH:MM` or `HH:MM:SS` (today host-local, rolling to
    /// tomorrow when `<= now`).
    Time(NaiveTime),
}
```
- `AtSpec::parse(raw: &str) -> Result<Self, DateEntryError>` (no trimming; RFC-3339 → `parse_calendar_date` → `%H:%M` or `%H:%M:%S`).
- `AtSpec::resolve(self, now: DateTime<Utc>, tz: &impl chrono::TimeZone) -> Result<DateTime<Utc>, DateEntryError>`:
  - `Instant(dt)` → `Ok(dt)`
  - `Date(date)` → `resolve_local(date.and_time(NaiveTime::MIN), tz)`
  - `Time(time)` → `today = now.with_timezone(tz).date_naive()`; `instant = resolve_local(today.and_time(time), tz)?`; if `instant <= now`, `resolve_local(today.succ_opt().ok_or(DateEntryError)?.and_time(time), tz)` else `Ok(instant)`.
- **CLI (`cli.rs::parse_at_flag`)**: parses `AtSpec::parse(raw)` (mapping `Err` to the exact existing syntax usage string), captures `let now = chrono::Utc::now();` **once**, and resolves via `spec.resolve(now, &chrono::Local)` (mapping `Date` vs `Time` DST refusals to the exact existing DST usage strings).
- **GUI (`presentation.rs::parse_at_instant`)**: delegates to `taskboard_domain::date_entry::AtSpec::parse(rest.trim()).ok()?.resolve(now, tz).ok()`.

---

## 3. Exact File Touch List (Stage 2)

1. `crates/taskboard-domain/src/days.rs` — add `DayCalendar::day_first_instant`, update `day_end` doc, add unit test parity pin.
2. `crates/taskboard-domain/src/date_entry.rs` — add `BareDateStamp`, parameterize `DateEntry::resolve_stamp` & `DueSpec::resolve_stamp`, add `AtSpec`, extend unit/DST/proptest suites.
3. `crates/taskboard-domain/src/lib.rs` — re-export `AtSpec` and `BareDateStamp`.
4. `crates/taskboard-app/src/cli.rs` — update `--due`/`--scheduled` `--help` & `parse_due` rustdocs; delegate `parse_at_flag` to `AtSpec` with single `Utc::now()` capture + unit test.
5. `crates/taskboard-app/src/commands/mod.rs` — `task_changes`: `due` → `DayEnd`, `scheduled` → `DayStart`; update `task_changes` rustdoc and `us1_s3_cli_bare_date_matches_the_gui_instant`.
6. `crates/taskboard-ui-slint/src/due_edit.rs` — re-export `BareDateStamp`, pass `BareDateStamp` through `parse_stamp`, update `parse_stamp` doc and wrapper test (keep `empty_means_clear` verbatim).
7. `crates/taskboard-ui-slint/src/adapter/seams/due.rs` — add `bare_stamp_for_field`, wire `on_task_date_accepted`, `on_task_date_day_clicked`, and `settle_date_editor`.
8. `crates/taskboard-ui-slint/src/adapter/walk.rs` — wire `WalkIntent::CarryDateCommit` to `due_edit::parse_stamp(..., BareDateStamp::DayStart)`.
9. `crates/taskboard-ui-slint/tests/journeys/journeys_support.rs` — add `window_start_utc` helper alongside `window_end_utc`.
10. `crates/taskboard-ui-slint/tests/journeys/task_editors_and_today_journeys.rs` — update `the_scheduled_editor_reaches_the_boundary_with_parity` (`:170`) and `click_away_commits_parseable_and_discards_junk` (`:361`) to `window_start_utc`, and add custom `day_start = 05:00` + `+02:00` regression journey covering all three `DateField::Scheduled` paths vs `DateField::Due` and explicit time.
11. `crates/taskboard-ui-slint/src/presentation.rs` — delegate `parse_at_instant` (`:2878-2915`) to `AtSpec` (zero edits below line 2915).
12. `scripts/mutation-accepted.txt` — refresh the 44 shifted `presentation.rs` entries `> 2915` in the exact commit that edits `presentation.rs` (30 entries `< 2878` untouched), verified byte-exact against `cargo mutants --list`.

---

## 4. Test Matrix & Mutation Hygiene (Stage 2)

### 4.1 `taskboard-domain` (`days.rs` & `date_entry.rs`)
- `days.rs`: pin `calendar.day_first_instant(d) == day_first_instant(d, time(5, 30), offset_hours(2))`.
- `BareDateStamp` + `DateEntry::resolve_stamp` + `DueSpec::resolve_stamp`:
  - Custom `day_start_time = 05:00`, offset `+02:00`, date `2026-12-02`:
    - `DayStart` → `2026-12-02 03:00:00Z` (`2026-12-02 05:00 +02:00`),
    - `DayEnd` → `2026-12-03 02:59:59.999Z` (`2026-12-03 04:59:59.999 +02:00`),
    - assert `DayStart != DayEnd`.
  - Non-bare variants (`Clear`, `DateTime`, `Relative`, `DueSpec::Set`) produce identical results under `DayStart` and `DayEnd`.
  - Cross-dialect parity pin & `iso_dates_round_trip_in_both_dialects` proptest assert both `DayStart` and `DayEnd`.
- `AtSpec`:
  - RFC-3339 (`Z` and `+02:00`) → identical `AtSpec::Instant(utc)` → `resolve` returns verbatim regardless of `now`/`tz`.
  - Bare date padded & D-4 non-padded (`"2030-01-03"`, `"2030-1-3"`) → `AtSpec::Date` → local midnight in `Utc`, `+02:00`, and `DstTz`.
  - `HH:MM` and `HH:MM:SS`: strictly future (`instant > now` stays today), strictly past (`instant < now` rolls to tomorrow), exact boundary (`instant == now` rolls to tomorrow — kills `<=` → `<` mutant!).
  - Untrimmed (`" 09:30 "`, `" 2030-01-03 "`, `" 2026-10-24T09:00:00Z "`) and malformed (`""`, `"   "`, `"soon"`, `"25:00"`, `"12:60"`, `"2030-02-29"`, `"2026-10-24T09:00:00"`, `"2030-01-03 14:30"`) inputs refuse.
  - DST pins (`DstTz`): gap & overlap refuse on `today`, gap & overlap refuse on rolled `tomorrow`, `NaiveDate::MAX` rollover refuses without panicking.
  - Proptests: extend `arbitrary_input_never_panics` with `AtSpec::parse` + `resolve`; add `at_spec_time_resolves_strictly_after_now`.

### 4.2 `taskboard-app` (`cli.rs`, `commands/mod.rs`)
- `commands/mod.rs::set_tests::us1_s3_cli_bare_date_matches_the_gui_instant`: assert `changes.duedate == Some(Some(day.day_last_instant(date)))`, `changes.scheduled == Some(Some(day.day_first_instant(date)))`, and `first != last` under night-owl `day_start_time`.
- `cli.rs`: add `parse_at_flag_maps_domain_spec_onto_usage_errors` (RFC-3339, bare date, `HH:MM`, `HH:MM:SS`, untrimmed whitespace refused, garbage refused); existing `tests/cli/cli_timers.rs::{t2_at_grammars, t6_clap_rules}` stay green untouched.

### 4.3 `taskboard-ui-slint` (`due_edit.rs`, `presentation.rs`, journeys)
- `due_edit.rs`: keep `empty_means_clear` verbatim (UX plan W-4); update `parse_stamp_delegates_to_domain_date_entry` to assert both `BareDateStamp::DayEnd` and `BareDateStamp::DayStart` (kills every wrapper mutant in `ui-pure`).
- `task_editors_and_today_journeys.rs`:
  - Update `the_scheduled_editor_reaches_the_boundary_with_parity` (`:170`) and `click_away_commits_parseable_and_discards_junk` (`:361`) to `window_start_utc`.
  - Add regression journey with `state.settings.day_start_time = 05:00`, `UiSettings { boot_offset: +02:00, clock: Some(fixture::PINNED_NOW), .. }` covering:
    1. `DateField::Scheduled` typed Return (`"2026-12-02"`) → `day_first_instant(2026-12-02, 05:00, +02:00)` (`2026-12-02 05:00 +02:00`),
    2. `DateField::Scheduled` date-only picker day click (`on_task_date_day_clicked`, `picker_time == None`) → `day_first_instant(...)`,
    3. `DateField::Scheduled` click-away / focus-loss settle (`on_date_editor_focus_lost`) → `day_first_instant(...)`,
    4. `DateField::Due` typed Return & date-only day click (`"2026-12-02"`) → `day_last_instant(2026-12-02, 05:00, +02:00)` (`2026-12-03 04:59:59.999 +02:00`),
    5. `DateField::Scheduled` explicit time (`"2026-12-02 09:30"`) → `day.instant(2026-12-02, 09:30)` verbatim.
- `presentation.rs`: keep all existing `parse_timer_when_*` and `parse_rule_when_*` tests untouched (zero extra line shift; kills every wrapper mutant on `parse_at_instant`).

---

## 5. Stage-2 Atomic Commit Sequence & Gates

Every commit compiles and passes tests standalone (`AGENTS.md` §8):

1. **Commit 1 — `fix(date): stamp bare start/scheduled dates with day_first_instant (#1764)`**
   - Files: `days.rs`, `date_entry.rs`, `lib.rs`, `cli.rs` (docs/`--help`), `commands/mod.rs`, `due_edit.rs`, `adapter/seams/due.rs`, `adapter/walk.rs`, `journeys_support.rs`, `task_editors_and_today_journeys.rs`.
   - Gate: `scripts/memory-gate.sh cargo nextest run -p taskboard-domain -p taskboard-app -p taskboard-ui-slint`.
2. **Commit 2 — `refactor(domain): add AtSpec alarm parser to date_entry (#1761)`**
   - Files: `crates/taskboard-domain/src/date_entry.rs`, `crates/taskboard-domain/src/lib.rs`.
   - Gate: `scripts/memory-gate.sh cargo nextest run -p taskboard-domain`.
3. **Commit 3 — `refactor(app): route CLI parse_at_flag through AtSpec with single clock read (#1761)`**
   - Files: `crates/taskboard-app/src/cli.rs`.
   - Gate: `scripts/memory-gate.sh cargo nextest run -p taskboard-app`.
4. **Commit 4 — `refactor(ui): route presentation::parse_at_instant through AtSpec and refresh accepted mutants (#1761)`**
   - Files: `crates/taskboard-ui-slint/src/presentation.rs`, `scripts/mutation-accepted.txt`.
   - Gates:
     - `scripts/mutants-gate.sh -p taskboard-ui-slint --file crates/taskboard-ui-slint/src/presentation.rs --list` — verify every one of the 74 `presentation.rs` entries in `scripts/mutation-accepted.txt` matches a listed mutant byte-for-byte!
     - `scripts/mutation-accepted-check.sh --self-test`
     - `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint`
5. **Final Stage-2 gates (never run `cargo llvm-cov`)**:
   - Pre-commit hooks clean on every commit (`fmt` + `clippy -D warnings`).
   - `scripts/memory-gate.sh cargo test --doc -p taskboard-domain -p taskboard-app -p taskboard-ui-slint`
   - `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe; defer per `docs/agent_dispatch.org` if contended).
