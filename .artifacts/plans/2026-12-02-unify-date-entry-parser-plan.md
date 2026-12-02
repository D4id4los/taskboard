# [Plan] Unify the Date-Entry Grammar in `taskboard-domain` (issue #1010)

- **Date**: 2026-12-02 (stage-1 planning agent)
- **Kind**: chunk plan (three-stage dispatch) — TDD-first, no implementation in stage 1.
- **Branch**: `refactor/domain-unify-date-entry-parser` (worktree `../taskboard-WT-refactor-domain-unify-date-entry-parser`, based on `origin/main` @ `17917838`).
- **Issue**: `#1010` (`backlog: unify the date-entry grammar across the CLI --due parser and the GUI due_edit module`).
- **Origin**: `.artifacts/plans/2026-11-18-cli-verb-grammar-hygiene-plan.md` §1 F7 / D-4 / §6; 2026-11-30 triage note on `#1010`.
- **Scope**: pure internal code-deduplication refactor — **zero behavior change, zero UX change, zero schema or wire-format change, zero `--help` drift**. No UX journey plan is required (no new or altered user-visible verb, badge, view, or setting). Existing UX-plan test binding `due_edit.rs::empty_means_clear` (`.artifacts/plans/2026-11-14-task-editing-ux-plan.md` W-4) and `commands/mod.rs::us1_s3_cli_bare_date_matches_the_gui_instant` are preserved in place.
- **Standing laws**:
  - `taskboard-domain` stays pure Rust + `chrono` + `thiserror`, `#![forbid(unsafe_code)]`, `// SPDX-License-Identifier: MIT OR Apache-2.0`, zero IO/async/UI dependencies.
  - Type-driven house A1 pattern (`docs/coding_guidelines.org` §2.1): enum-with-data + `thiserror` error + documented deliberate leniency boundary in **one** place.
  - One behavior, one test, lowest layer (`AGENTS.md` §5); typed outcomes only (no message-text assertions); no weakened tests.
  - Sub-agent discipline (`docs/agent_dispatch.org`): never run `cargo llvm-cov`; every `cargo` call routes through `scripts/memory-gate.sh <cmd>` (or `scripts/run-quality-gates.sh` for workspace nextest); never push, open a PR, or pass `--no-verify`.

---

## 1. Verified Facts & Exact Behavioral Comparison (`origin/main` @ `17917838`)

Inspecting both parsers line-by-line reveals an important nuance that the 2026-11-18 F7 shorthand glossed over: **the CLI `--due`/`--scheduled` parser and the GUI `due_edit` parser are NOT identical grammars today — they are two distinct surface dialects that share the bare calendar-date (`YYYY-MM-DD`) grammar, the D-4 non-padded-field leniency boundary, and the N-4/#893 bare-date stamping law (`DayCalendar::day_last_instant`)**.

### 1.1 Side-by-side matrix (exact current behavior to preserve verbatim)

| Dimension | CLI `parse_due` (`crates/taskboard-app/src/cli.rs:658–670`) | GUI `due_edit::parse` (`crates/taskboard-ui-slint/src/due_edit.rs:120–149`) | GUI `due_edit::parse_stamp` (`crates/taskboard-ui-slint/src/due_edit.rs:203–217`) |
|---|---|---|---|
| **Callers** | `TaskEditFlags::due` (`cli.rs:2177`), `TaskEditFlags::scheduled` (`cli.rs:2181`); consumed by `commands/mod.rs::task_changes` (`:2114–2123`) | `due_edit::{echo, field_validity, sync_buffer_picker}`, `adapter/walk.rs:327`, `presentation.rs:2110,2235` (recur Until bound) | `adapter/seams/due.rs:100,588` (due/scheduled commit) |
| **Whitespace trimming** | **Does NOT trim** `raw` (`" none "` and `" 2026-10-24 "` refuse) | Calls `text.trim()` before matching (`" 2030-02-28 "`, `"  2030-01-31 14:30  "`, `" +2d "` accept) | Same as `parse` (`text.trim()`) |
| **Clear token** | Literal `"none"` (case-sensitive, exact) → `Ok(DueSpec::Clear)`. Empty `""` **refuses** (pinned in `parse_due_rejects_garbage_as_a_usage_error`) | Empty / whitespace-only (`trimmed.is_empty()`) → `Ok(None)`. Literal `"none"` **refuses** | Same as `parse` |
| **Bare date `YYYY-MM-DD`** | `NaiveDate::parse_from_str(raw, "%Y-%m-%d")` → `Ok(DueSpec::Date(date))`; minted at execution seam (`task_changes`) via `day.day_last_instant(date)` | `NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")` → `resolve_local(date at 00:00:00, tz)` (DST gap/overlap refuses) | Same bare date → `Some(day.day_last_instant(date))` (identical instant to CLI execution seam). Currently re-parses `text.trim().parse::<NaiveDate>()` a second time! |
| **Non-padded date leniency (D-4, #873)** | Accepted (`"2030-1-3"`, `"2030-01-3"`, `"2030-1-03"` → canonical `NaiveDate(2030-01-03)`); partial prefix `"2030-01-"` refuses | Identical (same chrono `%Y-%m-%d`) | Identical (`NaiveDate::FromStr` matches `%Y-%m-%d`) |
| **Local `YYYY-MM-DD HH:MM`** | **Refuses** (`"2026-10-24 14:30"` fails both RFC-3339 and `%Y-%m-%d`) | **Accepts**: single ASCII space (`split_once(' ')` + `!time_part.starts_with(' ')`), `%Y-%m-%d` + `%H:%M`, resolved via `resolve_local(..., tz)`. Note: chrono `%H:%M` accepts non-padded H/M (`"9:5"` → `09:05`), while out-of-range (`24:00`, `12:60`), double space, tab, seconds (`14:30:15`), and DST gaps/overlaps refuse | Same as `parse` over `&day.offset` (= `day.instant(date, time)`) |
| **RFC-3339 with explicit offset** | **Accepts** via `DateTime::parse_from_rfc3339(raw)` normalized to UTC → `Ok(DueSpec::Set(dt))` (accepts `Z` or `±HH:MM`, `T`/`t`/space per RFC 3339; offset-less timestamps refuse) | **Refuses** (`"2026-10-24T09:00:00Z"` → `Err(DueParseError)`) | **Refuses** |
| **Relative `+N<unit>` (`m\|h\|d\|w`)** | **Refuses** (no `now` at pure clap `value_parser` seam) | **Accepts** (`+` + 1+ ASCII digits + `m\|h\|d\|w` → `now.checked_add_signed(delta)`; overflow and time suffix `+2d 14:30` refuse) | Same as `parse` (duration semantics kept per task-detail-editor plan D-4) |
| **Leap years & invalid dates** | Chrono `NaiveDate` (`2028-02-29` ok; `2030-02-29`, `2030-13-01`, `2030-04-31` err) | Identical | Identical |
| **Error type & ergonomics** | `Result<DueSpec, String>` (`"expected RFC-3339 (2026-10-24T09:00:00Z), YYYY-MM-DD, or 'none'"`, clap exit 2) | `Result<Option<DateTime<Utc>>, DueParseError>` (unit struct, no wording) | Same as `parse` |

### 1.2 Additional verified observations
- **Redundant re-parsing in `due_edit.rs`**:
  1. `parse_stamp` (`due_edit.rs:208–216`) calls `parse(text, now, &day.offset)?` and then re-parses `text.trim().parse::<chrono::NaiveDate>()` solely to detect whether the input matched the bare-date branch.
  2. `sync_buffer_picker` (`due_edit.rs:724–743`, `SyncSource::Buffer`) calls `parse(buffer, now, tz)` and then re-splits `buffer.trim().split_once(' ')` and re-parses `NaiveTime::parse_from_str(time_part, "%H:%M")` solely to detect whether the input carried an explicit `HH:MM` part.
  Both disappear cleanly once `taskboard-domain` exposes a typed `DateEntry` AST!
- **Mutation baseline (`scripts/mutation-accepted.txt`)**: verified **zero** entries in `cli.rs`, `commands/mod.rs`, `due_edit.rs`, `taskboard-domain/src/lib.rs`, `time.rs`, or `days.rs`. Zero line-number drift.
- **`taskboard-domain/src/time.rs` boundary**: `time.rs` is explicitly the `#987` chrono→jiff retarget seam ("the seam grows only when a site migrates to it"). The unified grammar belongs in its own focused module `crates/taskboard-domain/src/date_entry.rs`, not stuffed into `time.rs` or `days.rs`.
- **Stale rustdoc noted (non-CLI-help)**: `cli.rs:647` (`fn parse_due` private doc) still mentions `(midnight UTC)` even though `DueSpec::Date` (`cli.rs:634–641`) mints `day.day_last_instant(date)`. Leave `TaskEditFlags::{due, scheduled}` clap `--help` comments untouched to keep `--help` byte-identical; update only internal/private rustdocs.

---

## 2. Recorded Design Decisions

### D-1 — Single pure domain home: `crates/taskboard-domain/src/date_entry.rs`
Create `crates/taskboard-domain/src/date_entry.rs` (`// SPDX-License-Identifier: MIT OR Apache-2.0`, `#![forbid(unsafe_code)]` inherited from `lib.rs`) and re-export its public items from `crates/taskboard-domain/src/lib.rs`:

```rust
/// Typed refusal for date-entry parsing and local-zone resolution
/// (r2 D25 / r4 D28): carries no user-facing wording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("invalid date entry")]
pub struct DateEntryError;

/// The single owner of the bare `YYYY-MM-DD` grammar and the D-4
/// deliberate non-padded-field leniency boundary (#873 / #1010).
/// Does NOT trim whitespace.
pub fn parse_calendar_date(raw: &str) -> Result<NaiveDate, DateEntryError> {
    NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| DateEntryError)
}

/// The single local→UTC conversion (r4 D28): `.single()` or refusal —
/// DST spring-forward gaps and fall-back overlaps return `Err(DateEntryError)`.
pub fn resolve_local(
    naive: NaiveDateTime,
    tz: &impl chrono::TimeZone,
) -> Result<DateTime<Utc>, DateEntryError> {
    tz.from_local_datetime(&naive)
        .single()
        .map(|local| local.with_timezone(&Utc))
        .ok_or(DateEntryError)
}
```

On top of `parse_calendar_date` and `resolve_local`, `date_entry.rs` owns **both** surface ASTs so both fronts share one bare-date parser, one D-4 leniency boundary, one error type, and one bare-date stamping composition (`DayCalendar::day_last_instant`), while preserving their exact surface dialects verbatim:

1. **Interactive entry AST — `DateEntry` (GUI `due_edit` front, r2 D25)**:
   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum DateEntry {
       /// Empty or whitespace-only input: clear.
       Clear,
       /// Bare `YYYY-MM-DD` (D-4 non-padded leniency via `parse_calendar_date`).
       Date(NaiveDate),
       /// Single-space `YYYY-MM-DD HH:MM` (local wall-clock).
       DateTime(NaiveDate, NaiveTime),
       /// Relative `+N<m|h|d|w>` duration offset.
       Relative(TimeDelta),
   }
   ```
   - `DateEntry::parse(text: &str) -> Result<Self, DateEntryError>`: trims `text`; empty → `Clear`; `split_once(' ')` with `!time_part.starts_with(' ')` + `parse_calendar_date(date_part)` + `NaiveTime::parse_from_str(time_part, "%H:%M")` → `DateTime`; `parse_calendar_date(trimmed)` → `Date`; `parse_relative_delta(trimmed)` → `Relative`; else `Err(DateEntryError)`.
   - `DateEntry::resolve(self, now: DateTime<Utc>, tz: &impl chrono::TimeZone) -> Result<Option<DateTime<Utc>>, DateEntryError>`:
     - `Clear` → `Ok(None)`
     - `Date(date)` → `Ok(Some(resolve_local(date.and_time(NaiveTime::MIN), tz)?))`
     - `DateTime(date, time)` → `Ok(Some(resolve_local(NaiveDateTime::new(date, time), tz)?))`
     - `Relative(delta)` → `now.checked_add_signed(delta).map(Some).ok_or(DateEntryError)`
   - `DateEntry::resolve_stamp(self, now: DateTime<Utc>, day: &DayCalendar) -> Result<Option<DateTime<Utc>>, DateEntryError>`:
     - `Date(date)` → `Ok(Some(day.day_last_instant(date)))`
     - `other` → `other.resolve(now, &day.offset)`
   - **Mutation-clean `parse_relative_delta`**:
     ```rust
     fn parse_relative_delta(text: &str) -> Option<TimeDelta> {
         let body = text.strip_prefix('+')?;
         let digits = body.bytes().take_while(u8::is_ascii_digit).count();
         let (value, unit) = body.split_at(digits);
         let value = value.parse::<i64>().ok()?;
         match unit {
             "m" => TimeDelta::try_minutes(value),
             "h" => TimeDelta::try_hours(value),
             "d" => TimeDelta::try_days(value),
             "w" => TimeDelta::try_weeks(value),
             _ => None,
         }
     }
     ```
     Note why this is cleaner than the old `if digits == 0 || digits == body.len()` guard: when `digits == 0`, `value` is `""` so `"".parse::<i64>()` returns `Err`; when `digits == body.len()`, `unit` is `""` so `_ => None`; and because every byte of `value` passed `u8::is_ascii_digit`, `value` contains no sign and splits strictly on an ASCII UTF-8 boundary. Zero redundant branches means zero equivalent surviving mutants under `cargo mutants`.

2. **CLI due-flag AST — `DueSpec` (CLI `--due` / `--scheduled` front)**:
   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum DueSpec {
       /// Explicit-offset RFC-3339 instant normalized to UTC.
       Set(DateTime<Utc>),
       /// Bare `YYYY-MM-DD` (D-4 non-padded leniency via `parse_calendar_date`),
       /// minted via `DayCalendar::day_last_instant` at execution.
       Date(NaiveDate),
       /// Literal `"none"` (clear).
       Clear,
   }
   ```
   - `DueSpec::parse(raw: &str) -> Result<Self, DateEntryError>`:
     - `raw == "none"` → `Ok(Self::Clear)`
     - `DateTime::parse_from_rfc3339(raw)` → `Ok(Self::Set(dt.with_timezone(&Utc)))`
     - `parse_calendar_date(raw)` → `Ok(Self::Date(date))`
     - else → `Err(DateEntryError)`
   - `DueSpec::resolve_stamp(self, day: &DayCalendar) -> Option<DateTime<Utc>>`:
     - `Self::Set(dt)` → `Some(dt)`
     - `Self::Date(date)` → `Some(day.day_last_instant(date))`
     - `Self::Clear` → `None`

### D-2 — Ownership of the D-4 non-padded-field leniency boundary
`taskboard_domain::date_entry::parse_calendar_date` is the **single owner** of the D-4 deliberate leniency boundary (`docs/coding_guidelines.org` §2.1). Both `DateEntry::parse` and `DueSpec::parse` delegate every `YYYY-MM-DD` parse to it and cite its doc rather than repeating independent chrono calls. Note that `DateEntry::parse` also documents chrono `%H:%M`'s non-padded hour/minute acceptance on the time component (already present in `due_edit.rs`, now explicit).

### D-3 — Thin, source-compatible front adapters
- **`crates/taskboard-app/src/cli.rs`**:
  - `pub use taskboard_domain::date_entry::DueSpec;` (zero breakage for `taskboard_app::cli::DueSpec` callers including `commands/mod.rs` and `tests/core/repl.rs:1077`; `Copy` is strictly additive).
  - `fn parse_due(raw: &str) -> Result<DueSpec, String>` mirrors the `parse_color` precedent (`cli.rs:538`): calls `DueSpec::parse(raw)` and maps `DateEntryError` to the exact existing clap error string `"expected RFC-3339 (2026-10-24T09:00:00Z), YYYY-MM-DD, or 'none'".to_owned()`.
- **`crates/taskboard-app/src/commands/mod.rs`**:
  - `task_changes` (`:2114–2123`) replaces the two duplicated 3-arm matches with `due.map(|spec| spec.resolve_stamp(day))` and `scheduled.map(|spec| spec.resolve_stamp(day))`.
- **`crates/taskboard-ui-slint/src/due_edit.rs`**:
  - `pub use taskboard_domain::date_entry::DateEntryError as DueParseError;` (re-exporting the unit struct preserves both type and pattern/value namespaces for all existing callers in `due_edit.rs`, `presentation.rs:2114`, and `adapter/seams/due.rs:102`).
  - `pub(crate) use taskboard_domain::date_entry::resolve_local;` (preserves `presentation.rs:2580` and `DuePickerState::commit_instant`).
  - `parse(text, now, tz)` delegates to `DateEntry::parse(text)?.resolve(now, tz)`.
  - `parse_stamp(text, now, day)` delegates to `DateEntry::parse(text)?.resolve_stamp(now, day)` (eliminating the redundant `NaiveDate::FromStr` re-parse).
  - `sync_buffer_picker` (`SyncSource::Buffer`) uses `DateEntry::parse(buffer)` directly (eliminating the redundant `split_once(' ')` + `NaiveTime::parse_from_str` re-parse).
  - Drop now-unused `NaiveDateTime` import from `due_edit.rs` so `clippy -D warnings` is clean.
  - All UI/widget helpers (`DatePickerKey`, `DuePickerState`, `echo`, `format_entry`, `parse_time_lenient`, `step_minutes`, `quarter_slots`, `quick_list_matches`, `filter_digits`, `format_time_hm`, `minutes_of_day`, `time_of_minutes`, `nearest_slot`, `time_field_valid`, `cell_kind`, `field_validity`, `SyncSource`, `sync_buffer_picker`, syntax hints) stay in `due_edit.rs`.

### D-4 — Out-of-scope boundaries (not touched in this PR)
- Other CLI date parsers (`parse_until_flag`, `parse_date_flag`, `parse_span_stamp`, `parse_at_flag`) and GUI date parsers (`export_dialog.rs`, `adapter/seams/{tracking,recur,habit}.rs`, `presentation.rs::{parse_track_form, parse_at_instant}`) are outside `#1010`'s scope. The duplicated alarm grammar (`cli.rs::parse_at_flag` vs `presentation.rs::parse_at_instant`, including `parse_at_flag`'s double `chrono::Local::now()` read) is filed as a separate `backlog:` issue (§6).
- Expanding either front's accepted dialect (e.g. accepting `YYYY-MM-DD HH:MM` or `+2d` in CLI `--due`, or RFC-3339 in GUI `due_edit`) would be a user-visible behavior change and is explicitly excluded from `#1010`.

---

## 3. Exact Files Stage 2 Will Touch

1. `crates/taskboard-domain/src/date_entry.rs` (**new**) — pure domain module + unit & proptest suite.
2. `crates/taskboard-domain/src/lib.rs` — add `pub mod date_entry;`, module-map doc entry, and `pub use date_entry::{DateEntry, DateEntryError, DueSpec, parse_calendar_date, resolve_local};`.
3. `crates/taskboard-app/src/cli.rs` — re-export `DueSpec`, delegate `parse_due` to `DueSpec::parse`, update private `parse_due` rustdoc.
4. `crates/taskboard-app/src/commands/mod.rs` — simplify `task_changes` `duedate`/`scheduled` arms to `spec.resolve_stamp(day)`.
5. `crates/taskboard-ui-slint/src/due_edit.rs` — re-export `DueParseError` & `resolve_local`, delegate `parse` / `parse_stamp` / `sync_buffer_picker` to `DateEntry`, move pure grammar corpus to `taskboard-domain`, keep UX-cited `empty_means_clear`, wrapper mutation-kill pins, and all UI/picker/sync tests.

No other crates, `.slint` files, storage migrations, wire codecs, or `scripts/mutation-accepted.txt` entries are touched.

---

## 4. Test Matrix & Mutation Hygiene (Stage 2)

### 4.1 Lowest-layer corpus in `crates/taskboard-domain/src/date_entry.rs`
1. **`parse_calendar_date` matrix**:
   - Padded (`"2030-01-03"`, `"2026-10-24"`, leap `"2028-02-29"`).
   - Non-padded D-4 leniency (`"2030-01-3"`, `"2030-1-03"`, `"2030-1-3"`, `"2030-01-03"` all → `NaiveDate(2030-01-03)`).
   - Refusals: `"2030-01-"`, `"2030-02-29"` (non-leap), `"2030-13-01"`, `"2030-00-01"`, `"2030-01-00"`, `"2030-04-31"`, `""`, `" 2030-01-03 "` (no trim), `"2030-01-03 14:30"`, `"2030-01-03T00:00:00Z"`, `"soon"`.
2. **`DateEntry::parse` / `resolve` / `resolve_stamp` matrix**:
   - Clear: `""`, `"   "` → `DateEntry::Clear` → `Ok(None)` in both `resolve` and `resolve_stamp`.
   - Trimming: `" 2030-02-28 "`, `"  2030-01-31 14:30  "`, `" +2d "` match trimmed forms.
   - Bare date: `"2030-02-28"` and `"2030-1-3"` → `DateEntry::Date`; `resolve` hits local midnight; `resolve_stamp` hits `day.day_last_instant(date)` (asserting `!= midnight` and `!= raw day_window_end` with a non-zero offset + night-owl `03:00` start).
   - Local date+time: `"2030-01-31 14:30"` → `DateEntry::DateTime`; `resolve` in UTC & `+02:00`; `resolve_stamp` hits `day.instant(date, time)`. Refusal edges: `"2030-01-31 24:00"`, `"2030-01-31 12:60"`, `"2030-01-31  14:30"` (double space), `"2030-01-31\t14:30"` (tab), `"2030-01-3114:30"`, `"+2d 14:30"`, `"2030-01-31 14:30:15"`.
   - Relative: `"+0m"`, `"+2m"`, `"+3h"`, `"+2d"`, `"+2w"` → `now + delta` in both `resolve` and `resolve_stamp`; overflow refuses (`"+99999999999999999999w"`, `"+10000000000d"`); junk refuses (`"+"`, `"+d"`, `"+123"`, `"+-2d"`, `"+2x"`, `"2d"`, `"-2d"`); agreement pin with `ReminderOffset::parse_text_form("45m")`.
   - Dialect exclusion pins: `"none"` and `"2026-10-24T09:00:00Z"` refuse in `DateEntry::parse`.
   - DST zone pins (`DstTz` fixture, winter `+01:00` / summer `+02:00`): spring-forward gap (`"2030-03-10 02:30"`) refuses; fall-back overlap (`"2030-11-03 02:30"`) refuses; non-edge times before/after transition hit season offsets; bare date resolves at local midnight in `DstTz`.
3. **`DueSpec::parse` / `resolve_stamp` matrix**:
   - `"none"` → `DueSpec::Clear` → `resolve_stamp` = `None`.
   - RFC-3339 `"2026-10-24T09:00:00Z"` and `"2026-10-24T11:00:00+02:00"` → identical `DueSpec::Set(2026-10-24T09:00:00Z)` → `resolve_stamp` = `Some(dt)`.
   - Bare dates padded (`"2026-10-24"`) and non-padded D-4 (`"2026-10-3"`, `"2026-2-03"`, `"2026-2-3"`) → `DueSpec::Date(canonical)` → `resolve_stamp` = `Some(day.day_last_instant(canonical))`.
   - Refusal edges (preserving CLI dialect): `""`, `"   "`, `" none "`, `"NONE"`, `" 2026-10-24 "`, `" 2026-10-24T09:00:00Z "`, `"2026-10-24T09:00:00"` (no offset), `"2026-10-24 14:30"` (GUI-only), `"+2d"` (GUI-only), `"tomorrow"`, `"2026-13-40"`, `"2026-02-29"`, `"2026-10-"`.
4. **Cross-dialect parity pin**:
   - Padded & non-padded bare dates parse to the identical `NaiveDate` and stamp to the identical `Some(day.day_last_instant(date))` through both `DueSpec` and `DateEntry`.
5. **Proptests**:
   - `iso_dates_round_trip_in_both_dialects` (±10 years, padded & non-padded, both `DueSpec` and `DateEntry` match `day.day_last_instant`).
   - `relative_is_now_plus_n` (`0..1_000_000`, units `m|h|d|w`).
   - `arbitrary_input_never_panics` (`".*"` across `parse_calendar_date`, `DateEntry::parse` + `resolve` + `resolve_stamp` over UTC calendar, `DueSpec::parse` + `resolve_stamp` over UTC calendar).

### 4.2 Wrapper & UX pins retained in outer crates
- **`crates/taskboard-app/src/cli.rs`**: keep existing `parse_due_accepts_rfc3339_bare_date_and_none`, `parse_due_rejects_garbage_as_a_usage_error`, and `Cli::try_parse_from` edit-flag tests untouched.
- **`crates/taskboard-app/src/commands/mod.rs`**: keep `the_field_flags_map_onto_their_changeset_slots` and `us1_s3_cli_bare_date_matches_the_gui_instant` untouched.
- **`crates/taskboard-ui-slint/src/due_edit.rs`**:
  - Keep `empty_means_clear` verbatim (referenced by `.artifacts/plans/2026-11-14-task-editing-ux-plan.md` W-4!).
  - Keep compact wrapper pins for `parse` and `parse_stamp` (verifying `Ok(None)`, `Ok(Some(expected))` for bare date & explicit time, and `Err(DueParseError)`) so `ui-pure` mutation testing kills every replacement mutant on both wrapper functions.
  - Keep all picker / echo / format / sync / time-combobox / DST-commit tests untouched (updating the recorded D-4 comment at the end of `sync_directions_follow_the_pinned_rules` to cite `taskboard_domain::date_entry`).

---

## 5. Stage-2 Execution & Gate Plan

1. Commit 1 (`feat(domain): add unified pure date_entry grammar module (#1010)` or `refactor(domain): ...`): create `crates/taskboard-domain/src/date_entry.rs` + wire `crates/taskboard-domain/src/lib.rs` with the complete TDD unit + proptest suite. Gate: `scripts/memory-gate.sh cargo nextest run -p taskboard-domain`.
2. Commit 2 (`refactor(app): route CLI parse_due through taskboard_domain::date_entry (#1010)`): wire `crates/taskboard-app/src/cli.rs` and `crates/taskboard-app/src/commands/mod.rs`. Gate: `scripts/memory-gate.sh cargo nextest run -p taskboard-app`.
3. Commit 3 (`refactor(ui): route due_edit parser through taskboard_domain::date_entry (#1010)`): wire `crates/taskboard-ui-slint/src/due_edit.rs`, move pure grammar corpus out (keeping `empty_means_clear`, wrapper mutation-kill pins, and all UI/picker tests). Gate: `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint` + confirm `due_edit.rs::empty_means_clear` stays present for `.artifacts/plans/2026-11-14-task-editing-ux-plan.md` W-4 (informational `scripts/ux-coverage.sh` check; do not pass `--gate` on that pre-existing retro plan).
4. Final Stage-2 gates (no `cargo llvm-cov`):
   - Pre-commit hooks clean on every commit (`fmt` + `clippy -D warnings`).
   - `scripts/memory-gate.sh cargo test --doc -p taskboard-domain -p taskboard-app -p taskboard-ui-slint`
   - `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe; defer per `docs/agent_dispatch.org` if contended).

---

## 6. Out-of-Scope Findings & Backlog Issues

- **Out-of-scope duplication discovered during Stage 1 (`#1761`)**: `crates/taskboard-app/src/cli.rs:974` (`parse_at_flag`) and `crates/taskboard-ui-slint/src/presentation.rs:2885` (`parse_at_instant`) implement the same host-local wake-up alarm grammar (`RFC-3339 | YYYY-MM-DD | HH:MM[:SS]` with tomorrow rollover), and `parse_at_flag` reads `chrono::Local::now()` twice (lines 990 and 995, violating single-read clock capture per `docs/coding_guidelines.org` §2.2). Filed as `#1761`.
- **Other bare `YYYY-MM-DD` callers**: `cli.rs::{parse_until_flag, parse_date_flag, parse_span_stamp}` and `taskboard-ui-slint`'s `export_dialog.rs`, `adapter/seams/{tracking,recur,habit}.rs`, and `presentation.rs::parse_track_form` can optionally adopt `taskboard_domain::date_entry::parse_calendar_date` in a follow-on cleanup if desired, without coupling them to `#1010`.
