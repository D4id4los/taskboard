// SPDX-License-Identifier: MIT OR Apache-2.0

//! Unified date-entry grammar for both fronts (issues #1010, #1761, #1764).
//!
//! Three surface dialects share one bare-calendar-date parser
//! ([`parse_calendar_date`]), one local→UTC conversion
//! ([`resolve_local`]), one typed refusal ([`DateEntryError`]), and one
//! explicit bare-date boundary law ([`BareDateStamp`]:
//! [`DayCalendar::day_first_instant`] for start / scheduled dates,
//! [`DayCalendar::day_last_instant`] for due dates):
//!
//! - [`DateEntry`] — the interactive GUI `due_edit` dialect (r2 D25):
//!   trims surrounding whitespace; empty means [`DateEntry::Clear`];
//!   bare `YYYY-MM-DD` ([`DateEntry::Date`]); single-space
//!   `YYYY-MM-DD HH:MM` ([`DateEntry::DateTime`]); relative
//!   `+N<m|h|d|w>` ([`DateEntry::Relative`]).
//! - [`DueSpec`] — the CLI `--due` / `--scheduled` flag dialect:
//!   does not trim whitespace; literal `"none"` means
//!   [`DueSpec::Clear`]; RFC-3339 with an explicit offset normalized to
//!   UTC ([`DueSpec::Set`]); bare `YYYY-MM-DD` ([`DueSpec::Date`]).
//! - [`AtSpec`] — the host-local alarm `--at` / `"at <t>"` dialect
//!   shared by CLI `timers add --at` and GUI `parse_timer_when` /
//!   `parse_rule_when` (#1761): does not trim whitespace; RFC-3339 with
//!   an explicit offset ([`AtSpec::Instant`]); bare `YYYY-MM-DD`
//!   host-local midnight ([`AtSpec::Date`]); `HH:MM[:SS]` today
//!   host-local rolling to tomorrow when `<= now` ([`AtSpec::Time`]).
//!
//! All three dialects route every bare `YYYY-MM-DD` parse through
//! [`parse_calendar_date`] so the D-4 deliberate non-padded-field
//! leniency boundary (`docs/coding_guidelines.org` §2.1, #873) has a
//! single owner.

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Utc};

use crate::days::DayCalendar;

/// Typed refusal for date-entry parsing and local-zone resolution
/// (r2 D25 / r4 D28): carries no user-facing wording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("invalid date entry")]
pub struct DateEntryError;

/// Parses a bare `YYYY-MM-DD` calendar date without trimming whitespace.
///
/// This is the **single owner** of the D-4 deliberate leniency boundary
/// (cli-verb-grammar-hygiene plan / #873 / #1010): chrono's `%Y-%m-%d`
/// parser accepts non-padded month/day fields (`"2030-1-3"`,
/// `"2030-01-3"`, `"2030-1-03"`) and canonicalizes them to the same
/// [`NaiveDate`] as `"2030-01-03"`. Non-padded input is neither refused
/// nor echoed verbatim; every formatter renders padded by construction.
///
/// # Errors
///
/// Returns [`DateEntryError`] when `raw` is not a valid calendar date
/// (including leading/trailing whitespace, trailing time components, or
/// impossible dates such as `2030-02-29`).
pub fn parse_calendar_date(raw: &str) -> Result<NaiveDate, DateEntryError> {
    NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| DateEntryError)
}

/// The single local→UTC conversion (r4 D28): a local wall-clock
/// resolves through the injected zone; the spring-forward gap (`None`)
/// and the fall-back overlap (`Ambiguous`) refuse — `.single()` or
/// nothing.
///
/// # Errors
///
/// Returns [`DateEntryError`] when `naive` falls in a DST gap or
/// overlap in `tz`.
pub fn resolve_local(
    naive: NaiveDateTime,
    tz: &impl chrono::TimeZone,
) -> Result<DateTime<Utc>, DateEntryError> {
    tz.from_local_datetime(&naive)
        .single()
        .map(|local| local.with_timezone(&Utc))
        .ok_or(DateEntryError)
}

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
    /// Stamps a bare `date` onto the chosen boundary of `day`.
    #[must_use]
    pub fn stamp(self, day: &DayCalendar, date: NaiveDate) -> DateTime<Utc> {
        match self {
            Self::DayStart => day.day_first_instant(date),
            Self::DayEnd => day.day_last_instant(date),
        }
    }
}

/// Interactive date-entry AST (GUI `due_edit` front, r2 D25).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateEntry {
    /// Empty or whitespace-only input: clear.
    Clear,
    /// Bare `YYYY-MM-DD` (D-4 non-padded leniency via
    /// [`parse_calendar_date`]).
    Date(NaiveDate),
    /// Single-space `YYYY-MM-DD HH:MM` (local wall-clock).
    DateTime(NaiveDate, NaiveTime),
    /// Relative `+N<m|h|d|w>` duration offset.
    Relative(TimeDelta),
}

impl DateEntry {
    /// Parses one interactive date entry.
    ///
    /// Trims surrounding whitespace before matching. Delegates the date
    /// component to [`parse_calendar_date`] (D-4 non-padded leniency).
    /// On the `YYYY-MM-DD HH:MM` arm, exactly one ASCII space separates
    /// the parts and chrono's `%H:%M` accepts non-padded hour/minute
    /// fields while refusing out-of-range values, seconds, or trailing
    /// junk.
    ///
    /// # Errors
    ///
    /// Returns [`DateEntryError`] when `text` matches none of the
    /// interactive grammar forms.
    pub fn parse(text: &str) -> Result<Self, DateEntryError> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Ok(Self::Clear);
        }
        if let Some((date_part, time_part)) = trimmed.split_once(' ') {
            if !time_part.starts_with(' ')
                && let Ok(date) = parse_calendar_date(date_part)
                && let Ok(time) = NaiveTime::parse_from_str(time_part, "%H:%M")
            {
                return Ok(Self::DateTime(date, time));
            }
            return Err(DateEntryError);
        }
        if let Ok(date) = parse_calendar_date(trimmed) {
            return Ok(Self::Date(date));
        }
        if let Some(delta) = parse_relative_delta(trimmed) {
            return Ok(Self::Relative(delta));
        }
        Err(DateEntryError)
    }

    /// Resolves this entry against `now` in the injected local zone
    /// (r4 D28): `Clear` → `Ok(None)`, bare `Date` → local midnight,
    /// `DateTime` → local wall-clock, `Relative` → `now + delta`.
    ///
    /// # Errors
    ///
    /// Returns [`DateEntryError`] on a DST gap/overlap or timestamp
    /// overflow.
    pub fn resolve(
        self,
        now: DateTime<Utc>,
        tz: &impl chrono::TimeZone,
    ) -> Result<Option<DateTime<Utc>>, DateEntryError> {
        match self {
            Self::Clear => Ok(None),
            Self::Date(date) => Ok(Some(resolve_local(date.and_time(NaiveTime::MIN), tz)?)),
            Self::DateTime(date, time) => {
                Ok(Some(resolve_local(NaiveDateTime::new(date, time), tz)?))
            }
            Self::Relative(delta) => now
                .checked_add_signed(delta)
                .map(Some)
                .ok_or(DateEntryError),
        }
    }

    /// Resolves this entry under the N-4/#893/#1764 stamping law: a
    /// bare [`DateEntry::Date`] stamps at the caller-selected boundary
    /// ([`BareDateStamp::DayStart`] for start/scheduled,
    /// [`BareDateStamp::DayEnd`] for due); all other variants delegate
    /// to [`Self::resolve`] over `&day.offset`.
    ///
    /// # Errors
    ///
    /// Returns [`DateEntryError`] on timestamp overflow (or a zone
    /// resolution failure).
    pub fn resolve_stamp(
        self,
        now: DateTime<Utc>,
        day: &DayCalendar,
        bare: BareDateStamp,
    ) -> Result<Option<DateTime<Utc>>, DateEntryError> {
        match self {
            Self::Date(date) => Ok(Some(bare.stamp(day, date))),
            other => other.resolve(now, &day.offset),
        }
    }
}

/// The relative arm: `+N<unit>`, unit ∈ `m | h | d | w` — one
/// component, ASCII digits then one unit letter (mirroring
/// [`crate::ReminderOffset::parse_text_form`], plus weeks).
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

/// CLI `--due` / `--scheduled` flag AST: set (RFC-3339 with an explicit
/// offset, normalized to UTC), a bare `YYYY-MM-DD` (minted at the
/// execution seam via [`DueSpec::resolve_stamp`]), or clear (`"none"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueSpec {
    /// Set the instant (an explicit-offset RFC-3339 timestamp,
    /// normalized to UTC).
    Set(DateTime<Utc>),
    /// A bare `YYYY-MM-DD` date (D-4 non-padded leniency via
    /// [`parse_calendar_date`]), minted at execution via
    /// [`BareDateStamp::stamp`] — the identical instant the GUI
    /// funnel's [`DateEntry::resolve_stamp`] produces (one law, two
    /// fronts).
    Date(NaiveDate),
    /// Clear the field (`"none"`).
    Clear,
}

impl DueSpec {
    /// Parses a CLI `--due` / `--scheduled` flag value without trimming
    /// whitespace.
    ///
    /// Accepts literal `"none"`, RFC-3339 with an explicit offset
    /// (normalized to UTC), or a bare `YYYY-MM-DD` via
    /// [`parse_calendar_date`] (D-4 non-padded leniency).
    ///
    /// # Errors
    ///
    /// Returns [`DateEntryError`] for any other input (including empty
    /// strings, surrounding whitespace, offset-less timestamps, or
    /// GUI-only forms such as `YYYY-MM-DD HH:MM` or `+2d`).
    pub fn parse(raw: &str) -> Result<Self, DateEntryError> {
        if raw == "none" {
            return Ok(Self::Clear);
        }
        if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
            return Ok(Self::Set(dt.with_timezone(&Utc)));
        }
        parse_calendar_date(raw).map(Self::Date)
    }

    /// Resolves this CLI flag under the N-4/#893/#1764 stamping law:
    /// `Set(dt)` → `Some(dt)`, `Date(date)` →
    /// `Some(bare.stamp(day, date))`, `Clear` → `None`.
    #[must_use]
    pub fn resolve_stamp(self, day: &DayCalendar, bare: BareDateStamp) -> Option<DateTime<Utc>> {
        match self {
            Self::Set(dt) => Some(dt),
            Self::Date(date) => Some(bare.stamp(day, date)),
            Self::Clear => None,
        }
    }
}

/// Host-local alarm `--at` / `"at <t>"` AST shared by the CLI
/// (`timers add --at`) and the GUI (`parse_timer_when` /
/// `parse_rule_when`, issue #1761).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtSpec {
    /// Explicit-offset RFC-3339 timestamp, normalized to UTC.
    Instant(DateTime<Utc>),
    /// Bare `YYYY-MM-DD` via [`parse_calendar_date`] (host-local
    /// midnight).
    Date(NaiveDate),
    /// Wall-clock `HH:MM` or `HH:MM:SS` (today host-local, rolling to
    /// tomorrow when `<= now`).
    Time(NaiveTime),
}

impl AtSpec {
    /// Parses a host-local alarm `--at` value without trimming
    /// whitespace.
    ///
    /// Accepts, in order:
    /// 1. RFC-3339 with an explicit offset (normalized to UTC),
    /// 2. bare `YYYY-MM-DD` via [`parse_calendar_date`] (D-4 non-padded
    ///    leniency),
    /// 3. wall-clock `HH:MM` or `HH:MM:SS`.
    ///
    /// # Errors
    ///
    /// Returns [`DateEntryError`] when `raw` matches none of the three
    /// alarm forms (including surrounding whitespace).
    pub fn parse(raw: &str) -> Result<Self, DateEntryError> {
        if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
            return Ok(Self::Instant(dt.with_timezone(&Utc)));
        }
        if let Ok(date) = parse_calendar_date(raw) {
            return Ok(Self::Date(date));
        }
        NaiveTime::parse_from_str(raw, "%H:%M")
            .or_else(|_| NaiveTime::parse_from_str(raw, "%H:%M:%S"))
            .map(Self::Time)
            .map_err(|_| DateEntryError)
    }

    /// Resolves this alarm spec against `now` in the injected local
    /// zone `tz`:
    /// - [`AtSpec::Instant`] returns verbatim;
    /// - [`AtSpec::Date`] resolves local midnight via [`resolve_local`];
    /// - [`AtSpec::Time`] resolves `today` (in `tz`) at that wall clock
    ///   and rolls to `today.succ_opt()` whenever the resolved instant
    ///   is `<= now`.
    ///
    /// # Errors
    ///
    /// Returns [`DateEntryError`] on a DST gap/overlap (on `today` or
    /// the rolled `tomorrow`) or calendar date overflow.
    pub fn resolve(
        self,
        now: DateTime<Utc>,
        tz: &impl chrono::TimeZone,
    ) -> Result<DateTime<Utc>, DateEntryError> {
        match self {
            Self::Instant(dt) => Ok(dt),
            Self::Date(date) => resolve_local(date.and_time(NaiveTime::MIN), tz),
            Self::Time(time) => {
                let today = now.with_timezone(tz).date_naive();
                let instant = resolve_local(today.and_time(time), tz)?;
                if instant <= now {
                    let tomorrow = today.succ_opt().ok_or(DateEntryError)?;
                    resolve_local(tomorrow.and_time(time), tz)
                } else {
                    Ok(instant)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{FixedOffset, LocalResult, TimeZone};
    use proptest::prelude::*;

    use crate::ReminderOffset;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2030, 1, 31, 12, 34, 56).unwrap()
    }

    fn calendar(offset_hours: i32) -> DayCalendar {
        DayCalendar {
            day_start_time: NaiveTime::from_hms_opt(3, 0, 0).unwrap(),
            offset: FixedOffset::east_opt(offset_hours * 3600).unwrap(),
        }
    }

    /// Deterministic DST-like test zone:
    /// - winter (`+01:00`) before 2030-03-10 02:00 local and after
    ///   2030-11-03 03:00 local,
    /// - spring-forward gap on 2030-03-10 `[02:00, 03:00)`,
    /// - summer (`+02:00`) between them,
    /// - fall-back overlap on 2030-11-03 `[02:00, 03:00)`.
    #[derive(Debug, Clone, Copy)]
    struct DstTz;

    impl DstTz {
        fn winter() -> FixedOffset {
            FixedOffset::east_opt(3600).unwrap()
        }

        fn summer() -> FixedOffset {
            FixedOffset::east_opt(7200).unwrap()
        }
    }

    impl TimeZone for DstTz {
        type Offset = FixedOffset;

        fn from_offset(offset: &Self::Offset) -> Self {
            let _ = offset;
            Self
        }

        fn offset_from_local_date(&self, local: &NaiveDate) -> LocalResult<Self::Offset> {
            self.offset_from_local_datetime(&local.and_time(NaiveTime::MIN))
        }

        fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> LocalResult<Self::Offset> {
            let gap_start = NaiveDate::from_ymd_opt(2030, 3, 10)
                .unwrap()
                .and_hms_opt(2, 0, 0)
                .unwrap();
            let gap_end = NaiveDate::from_ymd_opt(2030, 3, 10)
                .unwrap()
                .and_hms_opt(3, 0, 0)
                .unwrap();
            let fold_start = NaiveDate::from_ymd_opt(2030, 11, 3)
                .unwrap()
                .and_hms_opt(2, 0, 0)
                .unwrap();
            let fold_end = NaiveDate::from_ymd_opt(2030, 11, 3)
                .unwrap()
                .and_hms_opt(3, 0, 0)
                .unwrap();

            if *local >= gap_start && *local < gap_end {
                LocalResult::None
            } else if *local >= fold_start && *local < fold_end {
                LocalResult::Ambiguous(Self::summer(), Self::winter())
            } else if *local >= gap_end && *local < fold_start {
                LocalResult::Single(Self::summer())
            } else {
                LocalResult::Single(Self::winter())
            }
        }

        fn offset_from_utc_date(&self, utc: &NaiveDate) -> Self::Offset {
            self.offset_from_utc_datetime(&utc.and_time(NaiveTime::MIN))
        }

        fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> Self::Offset {
            let spring_utc = NaiveDate::from_ymd_opt(2030, 3, 10)
                .unwrap()
                .and_hms_opt(1, 0, 0)
                .unwrap();
            let fall_utc = NaiveDate::from_ymd_opt(2030, 11, 3)
                .unwrap()
                .and_hms_opt(1, 0, 0)
                .unwrap();
            if *utc >= spring_utc && *utc < fall_utc {
                Self::summer()
            } else {
                Self::winter()
            }
        }
    }

    // ---- parse_calendar_date --------------------------------------------

    #[test]
    fn parse_calendar_date_accepts_padded_non_padded_and_leap_dates() {
        assert_eq!(
            parse_calendar_date("2026-10-24"),
            Ok(NaiveDate::from_ymd_opt(2026, 10, 24).unwrap())
        );
        assert_eq!(
            parse_calendar_date("2028-02-29"),
            Ok(NaiveDate::from_ymd_opt(2028, 2, 29).unwrap())
        );
        let canonical = NaiveDate::from_ymd_opt(2030, 1, 3).unwrap();
        for text in ["2030-01-03", "2030-01-3", "2030-1-03", "2030-1-3"] {
            assert_eq!(parse_calendar_date(text), Ok(canonical), "{text}");
        }
    }

    #[test]
    fn parse_calendar_date_refuses_invalid_and_untrimmed_inputs() {
        for bad in [
            "2030-01-",
            "2030-02-29",
            "2030-13-01",
            "2030-00-01",
            "2030-01-00",
            "2030-04-31",
            "",
            " 2030-01-03 ",
            "2030-01-03 14:30",
            "2030-01-03T00:00:00Z",
            "soon",
        ] {
            assert_eq!(parse_calendar_date(bad), Err(DateEntryError), "{bad}");
        }
    }

    // ---- DateEntry ------------------------------------------------------

    #[test]
    fn date_entry_clear_and_trimming() {
        let day = calendar(2);
        for empty in ["", "   ", "\t\n"] {
            let entry = DateEntry::parse(empty).expect(empty);
            assert_eq!(entry, DateEntry::Clear);
            assert_eq!(entry.resolve(now(), &Utc), Ok(None));
            assert_eq!(
                entry.resolve_stamp(now(), &day, BareDateStamp::DayStart),
                Ok(None)
            );
            assert_eq!(
                entry.resolve_stamp(now(), &day, BareDateStamp::DayEnd),
                Ok(None)
            );
        }

        assert_eq!(
            DateEntry::parse(" 2030-02-28 "),
            DateEntry::parse("2030-02-28")
        );
        assert_eq!(
            DateEntry::parse("  2030-01-31 14:30  "),
            DateEntry::parse("2030-01-31 14:30")
        );
        assert_eq!(DateEntry::parse(" +2d "), DateEntry::parse("+2d"));
    }

    #[test]
    fn date_entry_bare_date_resolve_vs_resolve_stamp() {
        let day = DayCalendar {
            day_start_time: NaiveTime::from_hms_opt(5, 0, 0).unwrap(),
            offset: FixedOffset::east_opt(2 * 3600).unwrap(),
        };
        let date = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap();
        let entry = DateEntry::parse("2026-12-02").expect("bare date");
        assert_eq!(entry, DateEntry::Date(date));

        // `resolve` hits local midnight in the injected zone.
        assert_eq!(
            entry.resolve(now(), &Utc),
            Ok(Some(Utc.with_ymd_and_hms(2026, 12, 2, 0, 0, 0).unwrap()))
        );
        assert_eq!(
            entry.resolve(now(), &day.offset),
            Ok(Some(Utc.with_ymd_and_hms(2026, 12, 1, 22, 0, 0).unwrap()))
        );

        // `resolve_stamp` with `DayStart` hits `day.day_first_instant(date)`
        // (2026-12-02 05:00 +02:00 = 2026-12-02 03:00:00Z).
        let start_stamp = entry
            .resolve_stamp(now(), &day, BareDateStamp::DayStart)
            .expect("start stamp");
        assert_eq!(start_stamp, Some(day.day_first_instant(date)));
        assert_eq!(
            start_stamp,
            Some(Utc.with_ymd_and_hms(2026, 12, 2, 3, 0, 0).unwrap())
        );

        // `resolve_stamp` with `DayEnd` hits `day.day_last_instant(date)`
        // (2026-12-03 04:59:59.999 +02:00 = 2026-12-03 02:59:59.999Z) —
        // neither midnight nor raw `day_window_end`.
        let end_stamp = entry
            .resolve_stamp(now(), &day, BareDateStamp::DayEnd)
            .expect("end stamp");
        assert_eq!(end_stamp, Some(day.day_last_instant(date)));
        assert_eq!(
            end_stamp,
            Some(
                Utc.with_ymd_and_hms(2026, 12, 3, 2, 59, 59).unwrap()
                    + TimeDelta::milliseconds(999)
            )
        );
        assert_ne!(start_stamp, end_stamp);
        assert_ne!(
            end_stamp,
            Some(Utc.with_ymd_and_hms(2026, 12, 2, 0, 0, 0).unwrap())
        );
        assert_ne!(
            end_stamp,
            Some(crate::days::day_window_end(
                date,
                day.day_start_time,
                day.offset
            ))
        );

        // Non-padded bare date produces the identical AST and stamps.
        let non_padded = DateEntry::parse("2030-1-3").expect("non-padded");
        let canonical = NaiveDate::from_ymd_opt(2030, 1, 3).unwrap();
        assert_eq!(non_padded, DateEntry::Date(canonical));
        assert_eq!(
            non_padded.resolve_stamp(now(), &day, BareDateStamp::DayStart),
            Ok(Some(day.day_first_instant(canonical)))
        );
        assert_eq!(
            non_padded.resolve_stamp(now(), &day, BareDateStamp::DayEnd),
            Ok(Some(day.day_last_instant(canonical)))
        );
    }

    #[test]
    fn date_entry_local_date_time_and_refusal_edges() {
        let day = calendar(2);
        let entry = DateEntry::parse("2030-01-31 14:30").expect("date+time");
        assert_eq!(
            entry,
            DateEntry::DateTime(
                NaiveDate::from_ymd_opt(2030, 1, 31).unwrap(),
                NaiveTime::from_hms_opt(14, 30, 0).unwrap(),
            )
        );
        assert_eq!(
            entry.resolve(now(), &Utc),
            Ok(Some(Utc.with_ymd_and_hms(2030, 1, 31, 14, 30, 0).unwrap()))
        );
        assert_eq!(
            entry.resolve(now(), &day.offset),
            Ok(Some(Utc.with_ymd_and_hms(2030, 1, 31, 12, 30, 0).unwrap()))
        );
        let expected = Ok(Some(day.instant(
            NaiveDate::from_ymd_opt(2030, 1, 31).unwrap(),
            NaiveTime::from_hms_opt(14, 30, 0).unwrap(),
        )));
        assert_eq!(
            entry.resolve_stamp(now(), &day, BareDateStamp::DayStart),
            expected
        );
        assert_eq!(
            entry.resolve_stamp(now(), &day, BareDateStamp::DayEnd),
            expected
        );

        for bad in [
            "2030-01-31 24:00",
            "2030-01-31 12:60",
            "2030-01-31  14:30",
            "2030-01-31\t14:30",
            "2030-01-3114:30",
            "+2d 14:30",
            "2030-01-31 14:30:15",
        ] {
            assert_eq!(DateEntry::parse(bad), Err(DateEntryError), "{bad}");
        }
    }

    #[test]
    fn date_entry_relative_units_overflow_and_agreement_with_reminder_offset() {
        let day = calendar(2);
        for (text, delta) in [
            ("+0m", TimeDelta::zero()),
            ("+2m", TimeDelta::try_minutes(2).unwrap()),
            ("+3h", TimeDelta::try_hours(3).unwrap()),
            ("+2d", TimeDelta::try_days(2).unwrap()),
            ("+2w", TimeDelta::try_weeks(2).unwrap()),
        ] {
            let entry = DateEntry::parse(text).expect(text);
            assert_eq!(entry, DateEntry::Relative(delta), "{text}");
            assert_eq!(
                entry.resolve(now(), &Utc),
                Ok(Some(now() + delta)),
                "{text}"
            );
            assert_eq!(
                entry.resolve_stamp(now(), &day, BareDateStamp::DayStart),
                Ok(Some(now() + delta)),
                "{text}"
            );
            assert_eq!(
                entry.resolve_stamp(now(), &day, BareDateStamp::DayEnd),
                Ok(Some(now() + delta)),
                "{text}"
            );
        }

        // Overflow refuses (either at parse or at resolve).
        assert_eq!(
            DateEntry::parse("+99999999999999999999w"),
            Err(DateEntryError)
        );
        let huge = DateEntry::parse("+10000000000d");
        assert!(
            huge.and_then(|e| e.resolve(now(), &Utc)).is_err(),
            "huge relative offset must refuse"
        );

        for junk in ["+", "+d", "+123", "+-2d", "+2x", "2d", "-2d"] {
            assert_eq!(DateEntry::parse(junk), Err(DateEntryError), "{junk}");
        }

        // Agreement pin with `ReminderOffset::parse_text_form`.
        let reminder = ReminderOffset::parse_text_form("45m").expect("45m");
        assert_eq!(
            DateEntry::parse("+45m"),
            Ok(DateEntry::Relative(TimeDelta::try_minutes(45).unwrap()))
        );
        assert_eq!(
            reminder,
            ReminderOffset::before(-TimeDelta::try_minutes(45).unwrap()).unwrap()
        );
    }

    #[test]
    fn date_entry_excludes_cli_only_tokens() {
        assert_eq!(DateEntry::parse("none"), Err(DateEntryError));
        assert_eq!(
            DateEntry::parse("2026-10-24T09:00:00Z"),
            Err(DateEntryError)
        );
    }

    #[test]
    fn date_entry_dst_gap_overlap_and_seasonal_offsets() {
        // Spring-forward gap refuses.
        assert_eq!(
            DateEntry::parse("2030-03-10 02:30")
                .unwrap()
                .resolve(now(), &DstTz),
            Err(DateEntryError)
        );
        // Fall-back overlap refuses.
        assert_eq!(
            DateEntry::parse("2030-11-03 02:30")
                .unwrap()
                .resolve(now(), &DstTz),
            Err(DateEntryError)
        );
        // Before spring transition: winter +01:00.
        assert_eq!(
            DateEntry::parse("2030-03-10 01:30")
                .unwrap()
                .resolve(now(), &DstTz),
            Ok(Some(Utc.with_ymd_and_hms(2030, 3, 10, 0, 30, 0).unwrap()))
        );
        // After spring transition: summer +02:00.
        assert_eq!(
            DateEntry::parse("2030-03-10 03:30")
                .unwrap()
                .resolve(now(), &DstTz),
            Ok(Some(Utc.with_ymd_and_hms(2030, 3, 10, 1, 30, 0).unwrap()))
        );
        // Bare date resolves at local midnight in `DstTz` (summer +02:00).
        assert_eq!(
            DateEntry::parse("2030-07-01")
                .unwrap()
                .resolve(now(), &DstTz),
            Ok(Some(Utc.with_ymd_and_hms(2030, 6, 30, 22, 0, 0).unwrap()))
        );
    }

    // ---- DueSpec --------------------------------------------------------

    #[test]
    fn due_spec_accepts_none_rfc3339_and_bare_dates() {
        let day = DayCalendar {
            day_start_time: NaiveTime::from_hms_opt(5, 0, 0).unwrap(),
            offset: FixedOffset::east_opt(2 * 3600).unwrap(),
        };

        let clear = DueSpec::parse("none").expect("none");
        assert_eq!(clear, DueSpec::Clear);
        assert_eq!(clear.resolve_stamp(&day, BareDateStamp::DayStart), None);
        assert_eq!(clear.resolve_stamp(&day, BareDateStamp::DayEnd), None);

        let utc_instant = Utc.with_ymd_and_hms(2026, 10, 24, 9, 0, 0).unwrap();
        let z = DueSpec::parse("2026-10-24T09:00:00Z").expect("Z");
        let plus2 = DueSpec::parse("2026-10-24T11:00:00+02:00").expect("+02:00");
        assert_eq!(z, DueSpec::Set(utc_instant));
        assert_eq!(plus2, DueSpec::Set(utc_instant));
        assert_eq!(
            z.resolve_stamp(&day, BareDateStamp::DayStart),
            Some(utc_instant)
        );
        assert_eq!(
            z.resolve_stamp(&day, BareDateStamp::DayEnd),
            Some(utc_instant)
        );

        let dec2 = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap();
        let padded = DueSpec::parse("2026-12-02").expect("padded");
        assert_eq!(padded, DueSpec::Date(dec2));
        let start_stamp = padded.resolve_stamp(&day, BareDateStamp::DayStart);
        let end_stamp = padded.resolve_stamp(&day, BareDateStamp::DayEnd);
        assert_eq!(start_stamp, Some(day.day_first_instant(dec2)));
        assert_eq!(end_stamp, Some(day.day_last_instant(dec2)));
        assert_ne!(start_stamp, end_stamp);

        let feb3 = NaiveDate::from_ymd_opt(2026, 2, 3).unwrap();
        for text in ["2026-02-03", "2026-02-3", "2026-2-03", "2026-2-3"] {
            let parsed = DueSpec::parse(text).expect(text);
            assert_eq!(parsed, DueSpec::Date(feb3), "{text}");
            assert_eq!(
                parsed.resolve_stamp(&day, BareDateStamp::DayStart),
                Some(day.day_first_instant(feb3)),
                "{text}"
            );
            assert_eq!(
                parsed.resolve_stamp(&day, BareDateStamp::DayEnd),
                Some(day.day_last_instant(feb3)),
                "{text}"
            );
        }
    }

    #[test]
    fn due_spec_refuses_untrimmed_offsetless_and_gui_only_inputs() {
        for bad in [
            "",
            "   ",
            " none ",
            "NONE",
            " 2026-10-24 ",
            " 2026-10-24T09:00:00Z ",
            "2026-10-24T09:00:00",
            "2026-10-24 14:30",
            "+2d",
            "tomorrow",
            "2026-13-40",
            "2026-02-29",
            "2026-10-",
        ] {
            assert_eq!(DueSpec::parse(bad), Err(DateEntryError), "{bad}");
        }
    }

    // ---- AtSpec ---------------------------------------------------------

    #[test]
    fn at_spec_accepts_rfc3339_dates_and_wall_clock_times() {
        let plus2 = FixedOffset::east_opt(2 * 3600).unwrap();

        // Arm 1: RFC-3339 normalized to UTC; resolve returns verbatim regardless of now/tz.
        let utc_instant = Utc.with_ymd_and_hms(2026, 10, 24, 9, 0, 0).unwrap();
        let z = AtSpec::parse("2026-10-24T09:00:00Z").expect("Z");
        let off = AtSpec::parse("2026-10-24T11:00:00+02:00").expect("+02:00");
        assert_eq!(z, AtSpec::Instant(utc_instant));
        assert_eq!(off, AtSpec::Instant(utc_instant));
        assert_eq!(z.resolve(now(), &Utc), Ok(utc_instant));
        assert_eq!(z.resolve(now(), &plus2), Ok(utc_instant));
        assert_eq!(z.resolve(now(), &DstTz), Ok(utc_instant));

        // Arm 2: bare date (padded + D-4 non-padded) resolves to local midnight.
        let jan3 = NaiveDate::from_ymd_opt(2030, 1, 3).unwrap();
        for text in ["2030-01-03", "2030-1-3", "2030-01-3", "2030-1-03"] {
            let parsed = AtSpec::parse(text).expect(text);
            assert_eq!(parsed, AtSpec::Date(jan3), "{text}");
            assert_eq!(
                parsed.resolve(now(), &Utc),
                Ok(Utc.with_ymd_and_hms(2030, 1, 3, 0, 0, 0).unwrap()),
                "{text} Utc"
            );
            assert_eq!(
                parsed.resolve(now(), &plus2),
                Ok(Utc.with_ymd_and_hms(2030, 1, 2, 22, 0, 0).unwrap()),
                "{text} +02:00"
            );
            assert_eq!(
                parsed.resolve(now(), &DstTz),
                Ok(Utc.with_ymd_and_hms(2030, 1, 2, 23, 0, 0).unwrap()),
                "{text} DstTz winter"
            );
        }
        // Summer date in DstTz (+02:00).
        assert_eq!(
            AtSpec::parse("2030-07-01").unwrap().resolve(now(), &DstTz),
            Ok(Utc.with_ymd_and_hms(2030, 6, 30, 22, 0, 0).unwrap())
        );

        // Arm 3: HH:MM and HH:MM:SS — strictly future stays today, strictly past
        // and exact boundary (`instant == now`) roll to tomorrow.
        let ref_now = Utc.with_ymd_and_hms(2030, 1, 31, 10, 0, 0).unwrap(); // 12:00 +02:00
        let future = AtSpec::parse("15:30").expect("future HH:MM");
        assert_eq!(
            future,
            AtSpec::Time(NaiveTime::from_hms_opt(15, 30, 0).unwrap())
        );
        assert_eq!(
            future.resolve(ref_now, &plus2),
            Ok(Utc.with_ymd_and_hms(2030, 1, 31, 13, 30, 0).unwrap())
        );

        let past = AtSpec::parse("09:30").expect("past HH:MM");
        assert_eq!(
            past.resolve(ref_now, &plus2),
            Ok(Utc.with_ymd_and_hms(2030, 2, 1, 7, 30, 0).unwrap())
        );

        // Exact boundary (`instant == now`) MUST roll to tomorrow (kills `<=` → `<`).
        let exact = AtSpec::parse("12:00:00").expect("exact HH:MM:SS");
        assert_eq!(
            exact,
            AtSpec::Time(NaiveTime::from_hms_opt(12, 0, 0).unwrap())
        );
        assert_eq!(
            exact.resolve(ref_now, &plus2),
            Ok(Utc.with_ymd_and_hms(2030, 2, 1, 10, 0, 0).unwrap())
        );

        // Seconds strictly future stay today.
        let plus_one_sec = AtSpec::parse("12:00:01").expect("HH:MM:SS");
        assert_eq!(
            plus_one_sec.resolve(ref_now, &plus2),
            Ok(Utc.with_ymd_and_hms(2030, 1, 31, 10, 0, 1).unwrap())
        );
    }

    #[test]
    fn at_spec_refuses_untrimmed_and_malformed_inputs() {
        for bad in [
            " 09:30 ",
            " 2030-01-03 ",
            " 2026-10-24T09:00:00Z ",
            "",
            "   ",
            "soon",
            "25:00",
            "12:60",
            "2030-02-29",
            "2026-10-24T09:00:00",
            "2030-01-03 14:30",
        ] {
            assert_eq!(AtSpec::parse(bad), Err(DateEntryError), "{bad}");
        }
    }

    #[test]
    fn at_spec_dst_refusals_and_max_date_rollover() {
        let gap_time = AtSpec::parse("02:30").unwrap();

        // Gap on `today` (2030-03-10 00:30 local = 2030-03-09 23:30 UTC).
        let spring_morning = Utc.with_ymd_and_hms(2030, 3, 9, 23, 30, 0).unwrap();
        assert_eq!(
            gap_time.resolve(spring_morning, &DstTz),
            Err(DateEntryError)
        );

        // Overlap on `today` (2030-11-03 00:30 local = 2030-11-02 22:30 UTC).
        let fall_morning = Utc.with_ymd_and_hms(2030, 11, 2, 22, 30, 0).unwrap();
        assert_eq!(gap_time.resolve(fall_morning, &DstTz), Err(DateEntryError));

        // Gap on rolled `tomorrow` (2030-03-09 10:00 local = 09:00 UTC → 02:30 already past → rolls to 2030-03-10 02:30 gap).
        let eve_spring = Utc.with_ymd_and_hms(2030, 3, 9, 9, 0, 0).unwrap();
        assert_eq!(gap_time.resolve(eve_spring, &DstTz), Err(DateEntryError));

        // Overlap on rolled `tomorrow` (2030-11-02 10:00 local = 08:00 UTC → 02:30 already past → rolls to 2030-11-03 02:30 overlap).
        let eve_fall = Utc.with_ymd_and_hms(2030, 11, 2, 8, 0, 0).unwrap();
        assert_eq!(gap_time.resolve(eve_fall, &DstTz), Err(DateEntryError));

        // `NaiveDate::MAX` rollover refuses without panicking.
        let max_noon = DateTime::<Utc>::from_naive_utc_and_offset(
            NaiveDate::MAX.and_hms_opt(12, 0, 0).unwrap(),
            Utc,
        );
        assert_eq!(
            AtSpec::parse("09:00").unwrap().resolve(max_noon, &Utc),
            Err(DateEntryError)
        );
    }

    // ---- Cross-dialect parity -------------------------------------------

    #[test]
    fn bare_dates_agree_across_cli_and_gui_dialects() {
        let day = calendar(2);
        for text in [
            "2030-01-03",
            "2030-01-3",
            "2030-1-03",
            "2030-1-3",
            "2028-02-29",
        ] {
            let expected_date = parse_calendar_date(text).expect(text);
            let cli = DueSpec::parse(text).expect(text);
            let gui = DateEntry::parse(text).expect(text);
            assert_eq!(cli, DueSpec::Date(expected_date), "{text}");
            assert_eq!(gui, DateEntry::Date(expected_date), "{text}");
            for bare in [BareDateStamp::DayStart, BareDateStamp::DayEnd] {
                assert_eq!(
                    cli.resolve_stamp(&day, bare),
                    gui.resolve_stamp(now(), &day, bare).expect(text),
                    "{text} ({bare:?})"
                );
            }
        }
    }

    // ---- Proptests ------------------------------------------------------

    proptest! {
        #[test]
        fn iso_dates_round_trip_in_both_dialects(
            days_from_epoch in -3_650i64..=3_650i64,
            pad_month in any::<bool>(),
            pad_day in any::<bool>(),
        ) {
            let base = NaiveDate::from_ymd_opt(2030, 1, 1).unwrap();
            let date = base + TimeDelta::try_days(days_from_epoch).unwrap();
            let month = if pad_month {
                format!("{:02}", chrono::Datelike::month(&date))
            } else {
                format!("{}", chrono::Datelike::month(&date))
            };
            let day_str = if pad_day {
                format!("{:02}", chrono::Datelike::day(&date))
            } else {
                format!("{}", chrono::Datelike::day(&date))
            };
            let text = format!("{:04}-{month}-{day_str}", chrono::Datelike::year(&date));
            let day_cal = calendar(2);

            let cli = DueSpec::parse(&text).unwrap();
            let gui = DateEntry::parse(&text).unwrap();
            prop_assert_eq!(cli, DueSpec::Date(date));
            prop_assert_eq!(gui, DateEntry::Date(date));
            prop_assert_eq!(
                cli.resolve_stamp(&day_cal, BareDateStamp::DayStart),
                Some(day_cal.day_first_instant(date))
            );
            prop_assert_eq!(
                gui.resolve_stamp(now(), &day_cal, BareDateStamp::DayStart).unwrap(),
                Some(day_cal.day_first_instant(date))
            );
            prop_assert_eq!(
                cli.resolve_stamp(&day_cal, BareDateStamp::DayEnd),
                Some(day_cal.day_last_instant(date))
            );
            prop_assert_eq!(
                gui.resolve_stamp(now(), &day_cal, BareDateStamp::DayEnd).unwrap(),
                Some(day_cal.day_last_instant(date))
            );
        }

        #[test]
        fn relative_is_now_plus_n(
            n in 0i64..1_000_000i64,
            unit_idx in 0usize..4usize,
        ) {
            let (unit, delta) = match unit_idx {
                0 => ("m", TimeDelta::try_minutes(n).unwrap()),
                1 => ("h", TimeDelta::try_hours(n).unwrap()),
                2 => ("d", TimeDelta::try_days(n).unwrap()),
                _ => ("w", TimeDelta::try_weeks(n).unwrap()),
            };
            let text = format!("+{n}{unit}");
            let entry = DateEntry::parse(&text).unwrap();
            prop_assert_eq!(entry, DateEntry::Relative(delta));
            prop_assert_eq!(entry.resolve(now(), &Utc).unwrap(), Some(now() + delta));
        }

        #[test]
        fn at_spec_time_resolves_strictly_after_now(
            hour in 0u32..24u32,
            min in 0u32..60u32,
            sec in 0u32..60u32,
            offset_hours in -12i32..=12i32,
        ) {
            let text = format!("{hour:02}:{min:02}:{sec:02}");
            let tz = FixedOffset::east_opt(offset_hours * 3600).unwrap();
            let spec = AtSpec::parse(&text).unwrap();
            let resolved = spec.resolve(now(), &tz).unwrap();
            prop_assert!(resolved > now());
            let local = resolved.with_timezone(&tz);
            prop_assert_eq!(local.time(), NaiveTime::from_hms_opt(hour, min, sec).unwrap());
            prop_assert!(resolved - now() <= TimeDelta::try_days(1).unwrap());
        }

        #[test]
        fn arbitrary_input_never_panics(input in ".*") {
            let utc_cal = calendar(0);
            let _ = parse_calendar_date(&input);
            if let Ok(entry) = DateEntry::parse(&input) {
                let _ = entry.resolve(now(), &Utc);
                let _ = entry.resolve_stamp(now(), &utc_cal, BareDateStamp::DayStart);
                let _ = entry.resolve_stamp(now(), &utc_cal, BareDateStamp::DayEnd);
            }
            if let Ok(spec) = DueSpec::parse(&input) {
                let _ = spec.resolve_stamp(&utc_cal, BareDateStamp::DayStart);
                let _ = spec.resolve_stamp(&utc_cal, BareDateStamp::DayEnd);
            }
            if let Ok(at) = AtSpec::parse(&input) {
                let _ = at.resolve(now(), &Utc);
            }
        }
    }
}
