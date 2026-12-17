// SPDX-License-Identifier: MIT OR Apache-2.0

//! Day boundaries: the user-configurable "today" window.

use std::collections::BTreeMap;

use chrono::{DateTime, Days, FixedOffset, NaiveDateTime, Offset, TimeDelta, Utc};

use crate::entities::Task;
use crate::ids::TaskId;
use crate::time::{LocalDate, LocalTime, Timestamp};

/// The instant whose offset-local reading is `date` at
/// `day_start_time` — the start instant of that local date's day
/// window. Pure, total, deterministic; [`day_window`] is built on it.
/// A night-owl `05:00` start makes this the reading that puts 03:00
/// local into *yesterday's* window.
#[must_use]
pub fn window_start(date: LocalDate, day_start_time: LocalTime, offset: FixedOffset) -> Timestamp {
    offset_local_to_utc(date.and_time(day_start_time), offset)
}

/// The 24h window `[start, start + 24h)` containing `now`, where
/// `start` is the most recent instant whose wall-clock time-of-day in
/// the fixed UTC offset `offset` equals `day_start_time` (#345's
/// contract; D-F6).
///
/// Pure, total, deterministic: time *and* offset are data — the
/// crate's clock rule ([`crate::clock`]: nothing reads the
/// environment) applies to the offset too, so local-timezone and
/// tz-database lookups never appear here. The consumer passes its
/// *current* fixed offset; on a DST transition day the boundary's
/// wall-clock label may wobble ≤1h from the tz-database answer —
/// accepted by ruling (the instants stay unambiguous; a fixed offset
/// has no transitions, so the instant math is gap-free by
/// construction).
///
/// # Consumers contract (D-F6)
///
/// App bootstrap parses `[preferences] day_start_time` once (typed
/// config validation) and resolves the device's fixed offset from
/// the OS timezone at derivation time; consumers (UI today view, CLI
/// markers, later engine features via bootstrap injection) receive
/// `(day_start_time, offset)` explicitly and call this function.
/// Nothing reads figment mid-flight; nothing mutates
/// [`crate::AppState`] for it.
///
/// Total for every representable `now` at least one day inside
/// chrono's date range (the `Days` arithmetic saturates only at
/// [`chrono::NaiveDate`]'s extremes).
#[must_use]
pub fn day_window(
    now: Timestamp,
    day_start_time: LocalTime,
    offset: FixedOffset,
) -> (Timestamp, Timestamp) {
    let local_date = now.with_timezone(&offset).date_naive();
    let candidate = window_start(local_date, day_start_time, offset);
    let start_date = if candidate > now {
        local_date - Days::new(1)
    } else {
        local_date
    };
    let start = window_start(start_date, day_start_time, offset);
    let end = window_start(start_date + Days::new(1), day_start_time, offset);
    (start, end)
}

/// The instant that ends `date`'s local day window: the opening
/// instant of `date + 1`'s window. The N-4 stamping law's mint (the
/// task-detail-editor UX plan US-1) — a date-only due/scheduled entry
/// means "that whole day counts", so the named date's stamp is its
/// window end, never 00:00. Pure, total, deterministic; with the
/// default `"00:00"` start this is the named date's next local
/// midnight — one millisecond after the note's literal
/// `23:59:59.999`, identical classification at every whole-second
/// comparison. The caveat (`#893`): at *exact-instant* precision the
/// window end itself is excluded by half-open membership —
/// [`today_sections`]'s `[now, end)` reads a bare-day stamp minted at
/// this instant as outside the day. Exact-instant membership
/// consumers (and every stamp mint) use [`last_covered_instant`] /
/// [`DayCalendar::day_last_instant`] instead; `day_window_end` stays
/// the pure window-end fact. A `"03:00"` start wanders the stamp into
/// the early morning of `date + 1` — exactly the night-owl day-end
/// derivation (the plan's recorded day-end decision: derived from
/// `day_start_time` + 24h, never a second knob).
///
/// Composition only: `window_start` of the next calendar date — the
/// same `+ Days::new(1)` arithmetic [`day_window`]'s `end` already
/// performs, no new date math. Total for every representable date at
/// least one day inside chrono's date range (the `Days` arithmetic
/// saturates only at [`chrono::NaiveDate`]'s extremes — the same
/// domain-of-validity sentence [`day_window`] carries). Nothing reads
/// the environment: time and offset are data (the crate's clock rule).
#[must_use]
pub fn day_window_end(
    date: LocalDate,
    day_start_time: LocalTime,
    offset: FixedOffset,
) -> Timestamp {
    window_start(date + Days::new(1), day_start_time, offset)
}

/// The largest instant still *inside* the half-open window that
/// `window_end` closes: `window_end − 1ms` (the stamping
/// ms-resolution convention — the literal `23:59:59.999` the
/// [`day_window_end`] doc speaks of). The `#893` unification: a
/// bare-day stamp minted at the raw window end collides with the very
/// `[start, end)` membership convention the window defines — a task
/// re-committed to today's window end is excluded from today the
/// instant it is written. Every bare-day mint site (the router's
/// re-commit verbs via the adapter, the due editor's `parse_stamp`,
/// the month-grid picker, the CLI `tasks edit` twins) derives its
/// stamp through this helper — one derivation, domain-owned; no site
/// re-derives `end − ε` locally (the #884 rule).
///
/// Pure, total: one millisecond is always representable, and the
/// result stays within the named date's window for every calendar the
/// [`day_window_end`] domain covers.
///
/// # Panics
///
/// Never in practice: the subtraction's `expect` guards a
/// `TimeDelta::try_milliseconds(1)` that cannot fail (1 fits every
/// representable bound).
#[must_use]
pub fn last_covered_instant(window_end: Timestamp) -> Timestamp {
    window_end - chrono::TimeDelta::try_milliseconds(1).expect("one millisecond is representable")
}

/// The first instant *covered by* `date`'s local day window: the
/// window's opening instant — [`window_start`] under the
/// `day_start_time`-aware calendar (the schedule quick verbs' start
/// mint, journey plan `2026-11-25-sound-today-colour-journeys-
/// schedule-colour-ux-plan.md` D-1: "the target day's first minute"
/// = the window start, so a `05:30` night-owl start stamps 05:30
/// local, never 00:00). A named alias at the verb site — the pure
/// fact is [`window_start`]; this spelling documents the pair with
/// [`day_last_instant`]. Pure, total, deterministic; time and offset
/// are data (the crate's clock rule).
#[must_use]
pub fn day_first_instant(
    date: LocalDate,
    day_start_time: LocalTime,
    offset: FixedOffset,
) -> Timestamp {
    window_start(date, day_start_time, offset)
}

/// The last instant *covered by* `date`'s local day window: the N-4
/// law's stamp shape — [`last_covered_instant`] over
/// [`day_window_end`] (the schedule quick verbs' due mint, the same
/// journey plan's D-1/D-2: today and tomorrow commit the *same
/// shapes*, the raw exclusive window end is retired). Pure, total,
/// deterministic; the same domain of validity [`day_window_end`]
/// carries.
#[must_use]
pub fn day_last_instant(
    date: LocalDate,
    day_start_time: LocalTime,
    offset: FixedOffset,
) -> Timestamp {
    last_covered_instant(day_window_end(date, day_start_time, offset))
}

/// The half-open window covering the last `days` local day-windows
/// *including the one `now` falls in*: `start` is the opening instant
/// of local date `today − (days−1)`, `end` the opening instant of
/// `today + 1`. Composed from [`window_start`] per day (DST-safe by
/// the fixed-offset rule — no new date arithmetic), so the review
/// surfaces' "last 7/30 days" reads calendar days, never
/// `now − 168h`. Pure — `now` and the calendar are data.
#[must_use]
pub fn trailing_days_window(
    now: Timestamp,
    day_start_time: LocalTime,
    offset: FixedOffset,
    days: std::num::NonZeroU32,
) -> (Timestamp, Timestamp) {
    let (today_start, _) = day_window(now, day_start_time, offset);
    let today_date = today_start.with_timezone(&offset).date_naive();
    let start = window_start(
        today_date - Days::new(u64::from(days.get() - 1)),
        day_start_time,
        offset,
    );
    let end = window_start(today_date + Days::new(1), day_start_time, offset);
    (start, end)
}

/// The injected day-boundary vocabulary: `(day_start_time, offset)` as
/// one `Copy` value the planners and ticks receive explicitly (the D-F6
/// consumer contract, "later engine features via bootstrap injection").
/// No A1 mint — any `(NaiveTime, FixedOffset)` pair is well-formed, so
/// there is no invariant to guard; the type exists to make the day
/// convention a visible parameter instead of ambient state.
///
/// Three pure methods, total by the fixed-offset rule (no transitions,
/// so every conversion is exact):
///
/// - [`today`](DayCalendar::today) — the **window-date** of `now`, the
///   date whose [`day_window`] contains it (the night-owl rule: 03:00
///   with a 05:00 start is still yesterday). This is "today" wherever a
///   decision needs the current local day.
/// - [`calendar_date`](DayCalendar::calendar_date) — the plain
///   offset-calendar date an instant literally sits on. Field
///   *references* (a recurring head's scheduled/duedate day) use this
///   flavor so the spawn is drift-free from generation to generation.
/// - [`instant`](DayCalendar::instant) — offset-local `(date,
///   time-of-day)` → UTC, the write direction for a moved date field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayCalendar {
    /// The local time a day window opens at (`[preferences]
    /// day_start_time`).
    pub day_start_time: LocalTime,
    /// The device's fixed UTC offset, resolved once at boot.
    pub offset: FixedOffset,
}

impl DayCalendar {
    /// The window-date of `now`: the plain calendar date of the instant
    /// that opens `now`'s day window.
    #[must_use]
    pub fn today(&self, now: Timestamp) -> LocalDate {
        let (start, _) = day_window(now, self.day_start_time, self.offset);
        self.calendar_date(start)
    }

    /// The plain offset-calendar date of an instant (no window
    /// step-back).
    #[must_use]
    pub fn calendar_date(&self, t: Timestamp) -> LocalDate {
        t.with_timezone(&self.offset).date_naive()
    }

    /// Offset-local `(date, time-of-day)` → UTC. Total: a fixed offset
    /// has no transitions, so no reading is ambiguous or missing.
    #[must_use]
    pub fn instant(&self, date: LocalDate, time_of_day: LocalTime) -> Timestamp {
        offset_local_to_utc(date.and_time(time_of_day), self.offset)
    }

    /// The instant that opens `date`'s local day window —
    /// [`day_first_instant`] over this calendar. The bare-day stamping
    /// mint's start face (`#1428`, `#1764`): bare start / scheduled
    /// entries stamp here so a night-owl `day_start_time` opens the
    /// named day at its own start rather than `00:00` or the window's
    /// closing minute.
    #[must_use]
    pub fn day_first_instant(&self, date: LocalDate) -> Timestamp {
        day_first_instant(date, self.day_start_time, self.offset)
    }

    /// The instant that ends `date`'s local day window —
    /// [`day_window_end`] over this calendar (the window face; the GUI
    /// adapter's `calendar()` and the CLI's `resolved_day_calendar()`
    /// both hold a `DayCalendar`). Windows a day: membership against
    /// it is `[instant, day_end)`. For the *stamping* face, use
    /// [`DayCalendar::day_first_instant`] for a bare start / scheduled
    /// entry and [`DayCalendar::day_last_instant`] for a bare due entry:
    /// the raw window end itself is excluded by that very membership.
    #[must_use]
    pub fn day_end(&self, date: LocalDate) -> Timestamp {
        day_window_end(date, self.day_start_time, self.offset)
    }

    /// The last instant still *covered by* `date`'s local day window —
    /// [`last_covered_instant`] over [`DayCalendar::day_end`]. The
    /// bare-day stamping mint's consumer face (`#893`): a stamp minted
    /// here survives the exact-instant `[now, day_end)` membership of
    /// [`today_sections`] where the raw window end does not — a task
    /// re-committed to its own today stays in Today.
    #[must_use]
    pub fn day_last_instant(&self, date: LocalDate) -> Timestamp {
        last_covered_instant(self.day_end(date))
    }

    /// The next day-window boundary after `now`: the opening instant of
    /// the window following `now`'s — the instant the window-date rolls
    /// (the deadline-driven reminder loop's floor candidate, since the
    /// tracker pass's window and quota gate roll exactly there). Always
    /// strictly after `now`.
    #[must_use]
    pub fn next_boundary(&self, now: Timestamp) -> Timestamp {
        day_window(now, self.day_start_time, self.offset).1
    }
}

/// Back-converts an offset-local wall-clock reading to its instant:
/// `utc = local − offset`, exact for every representable reading
/// because a fixed offset has no transitions, so no reading is
/// ambiguous or missing.
fn offset_local_to_utc(local: NaiveDateTime, offset: FixedOffset) -> Timestamp {
    DateTime::from_naive_utc_and_offset(local - offset.fix(), Utc)
}

/// The five "today" sections of one day window, disjoint by
/// construction (#346, D-V1): each live task lands in at most one.
///
/// Ids only — the caller reads entities from its own map; no derived
/// "today" bit is ever stored anywhere (every "today" question routes
/// through [`day_window`] + [`today_sections`] at read time).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TodaySections {
    /// Live ∧ open ∧ `duedate < now` — [`crate::reminders::overdue_tasks`]
    /// reused verbatim, canonical `(order, id)` order.
    pub overdue: Vec<TaskId>,
    /// Live ∧ open ∧ `scheduled ∈ [start, end)`, ordered
    /// `(scheduled, order, id)`.
    pub scheduled: Vec<TaskId>,
    /// Live ∧ open ∧ `duedate ∈ [now, end)`, ordered `(order, id)`.
    /// Lower bound `now`: a duedate in `[start, now)` is already
    /// Overdue (first-match precedence).
    pub due_today: Vec<TaskId>,
    /// Live ∧ open ∧ (`scheduled` or `duedate`) in the upcoming
    /// horizon `[end, end + horizon)` beyond the day window, ordered
    /// by the earliest upcoming timestamp then `(order, id)`
    /// (#1697). Empty when the horizon is zero — the section is
    /// disabled, not merely unpopulated.
    pub upcoming: Vec<TaskId>,
    /// Live ∧ `done ∈ [start, end)`, ordered `(done, id)` ascending.
    pub done_today: Vec<TaskId>,
}

/// Classifies every live task of `tasks` into the four time sections
/// of the day `window` (the `(start, end)` pair [`day_window`]
/// returns), as of `now` — the zero-horizon spelling, the historical
/// shape every pre-#1697 caller keeps.
#[must_use]
pub fn today_sections(
    tasks: &BTreeMap<TaskId, Task>,
    now: Timestamp,
    window: (Timestamp, Timestamp),
) -> TodaySections {
    today_sections_with_horizon(tasks, now, window, TimeDelta::zero())
}

/// Classifies every live task of `tasks` into the five sections of the
/// day `window` (the `(start, end)` pair [`day_window`] returns), as of
/// `now`, with an upcoming horizon beyond the window (#1697). Pure,
/// total, deterministic; board-agnostic by construction (the
/// cross-board desktop is a caller property).
///
/// First-match classification, in display order — the predicates make
/// the sections disjoint:
///
/// 1. **Overdue** — live ∧ open ∧ `duedate < now`.
/// 2. **Scheduled** — live ∧ open ∧ `scheduled ∈ [start, end)`.
/// 3. **Due-today** — live ∧ open ∧ `duedate ∈ [now, end)`.
/// 4. **Upcoming** (only when `upcoming_horizon > 0`) — live ∧ open ∧
///    (`scheduled ∈ [end, horizon_end)` ∨ `duedate ∈ [end,
///    horizon_end)`), where `horizon_end = end + upcoming_horizon`.
///    Ordered by the earliest upcoming timestamp (scheduled preferred
///    on ties within one task), then canonical `(order, id)`.
/// 5. **Done** — live ∧ `done ∈ [start, end)`.
///
/// A task placed in an earlier section is never re-tested for a later
/// one (a task both scheduled and due today lands in Scheduled only; a
/// task scheduled today and due tomorrow lands in Scheduled, never
/// Upcoming; a completed scheduled task moves to Done — completing it
/// closes the open-gate of the earlier sections). Time-passage does not
/// unplace an open task: an open 09:00-scheduled task stays in
/// Scheduled at 15:00.
#[must_use]
pub fn today_sections_with_horizon(
    tasks: &BTreeMap<TaskId, Task>,
    now: Timestamp,
    window: (Timestamp, Timestamp),
    upcoming_horizon: TimeDelta,
) -> TodaySections {
    let (start, end) = window;
    let mut sections = TodaySections {
        // The one section the reminders crate already owns: same live ∧
        // open ∧ `duedate < now` predicate, same `(order, id)` order.
        overdue: crate::reminders::overdue_tasks(tasks, now)
            .into_iter()
            .map(|t| t.id)
            .collect(),
        ..TodaySections::default()
    };
    let mut scheduled: Vec<(Timestamp, i64, TaskId)> = Vec::new();
    let mut due_today: Vec<(i64, TaskId)> = Vec::new();
    let mut upcoming: Vec<(Timestamp, i64, TaskId)> = Vec::new();
    let mut done_today: Vec<(Timestamp, TaskId)> = Vec::new();
    // The horizon is off at zero (and below — a negative delta admits
    // nothing through the half-open band): the section stays empty.
    let horizon_on = upcoming_horizon > TimeDelta::zero();
    let horizon_end = end
        .checked_add_signed(upcoming_horizon)
        .unwrap_or(Timestamp::MAX_UTC);
    for task in tasks.values() {
        if !task.is_live() || sections.overdue.contains(&task.id) {
            continue;
        }
        if task.is_open() {
            if task.scheduled.is_some_and(|s| s >= start && s < end) {
                scheduled.push((task.scheduled.unwrap_or(now), task.order, task.id));
                continue;
            }
            if task.duedate.is_some_and(|d| d >= now && d < end) {
                due_today.push((task.order, task.id));
                continue;
            }
            if horizon_on {
                // The earliest upcoming stamp decides the order key —
                // a task both scheduled and due in the horizon sorts
                // by its scheduled instant (the sooner commitment).
                let candidate = [
                    task.scheduled.filter(|s| *s >= end && *s < horizon_end),
                    task.duedate.filter(|d| *d >= end && *d < horizon_end),
                ]
                .into_iter()
                .flatten()
                .min();
                if let Some(earliest) = candidate {
                    upcoming.push((earliest, task.order, task.id));
                    continue;
                }
            }
        }
        if task.done.is_some_and(|d| d >= start && d < end) {
            done_today.push((task.done.unwrap_or(now), task.id));
        }
    }
    scheduled.sort();
    sections.scheduled = scheduled.into_iter().map(|(_, _, id)| id).collect();
    due_today.sort();
    sections.due_today = due_today.into_iter().map(|(_, id)| id).collect();
    upcoming.sort();
    sections.upcoming = upcoming.into_iter().map(|(_, _, id)| id).collect();
    done_today.sort();
    sections.done_today = done_today.into_iter().map(|(_, id)| id).collect();
    sections
}

/// The window *after* the one containing `now`: `[today's end,
/// today's end + 24h)`, composed through [`window_start`] per day
/// (the [`trailing_days_window`] precedent — DST-safe by the
/// fixed-offset rule, no `+24h` delta on a possibly-wobbling label).
/// Pure, total, deterministic.
#[must_use]
pub fn next_day_window(
    now: Timestamp,
    day_start_time: LocalTime,
    offset: FixedOffset,
) -> (Timestamp, Timestamp) {
    let (today_start, today_end) = day_window(now, day_start_time, offset);
    let today_date = today_start.with_timezone(&offset).date_naive();
    let end = window_start(today_date + Days::new(2), day_start_time, offset);
    (today_end, end)
}

/// The four sets of the plan-next-day surface (#622): [`today_sections`]
/// evaluated **as of tomorrow's opening** (the semantic heart — an open
/// task due later *today* is carried, a candidate to re-commit; the
/// window rule decides, not the calendar date), plus one complement
/// pass. Ids only, the [`TodaySections`] discipline; the four sets
/// partition every live open task; tombstoned and done tasks appear
/// nowhere. Pure, total, deterministic.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanNextDaySections {
    /// The scheduled section of tomorrow's window verbatim, ordered
    /// `(scheduled, order, id)` — the day's boxes.
    pub placed_scheduled: Vec<TaskId>,
    /// The due section of tomorrow's window verbatim, ordered
    /// `(order, id)` — must finish tomorrow, already committed by the
    /// due field.
    pub placed_due: Vec<TaskId>,
    /// The overdue-at-open section verbatim — live ∧ open ∧
    /// `duedate < next_start`: yesterday's misses, visibly pickable.
    pub carried: Vec<TaskId>,
    /// Live ∧ open ∧ not placed (`placed_scheduled`/`placed_due`) —
    /// the pickable pool in `(order, id)` order. The carried misses
    /// are a subset: they are picks too, marked by their own overdue
    /// decoration (the partition contract: `carried ⊆ candidates`).
    pub candidates: Vec<TaskId>,
}

/// Derives the plan-next-day sections of `tasks` for the window after
/// the one containing `now` (see [`next_day_window`]). The read routes
/// through [`today_sections`] unchanged — no parallel projection.
#[must_use]
pub fn plan_next_day(
    tasks: &BTreeMap<TaskId, Task>,
    now: Timestamp,
    day_start_time: LocalTime,
    offset: FixedOffset,
) -> PlanNextDaySections {
    let window = next_day_window(now, day_start_time, offset);
    let next_start = window.0;
    let today = today_sections(tasks, next_start, window);
    let mut sections = PlanNextDaySections {
        placed_scheduled: today.scheduled,
        placed_due: today.due_today,
        carried: today.overdue,
        candidates: Vec::new(),
    };
    let mut candidates: Vec<(i64, TaskId)> = tasks
        .values()
        .filter(|t| {
            t.is_live()
                && t.is_open()
                && !sections.placed_scheduled.contains(&t.id)
                && !sections.placed_due.contains(&t.id)
        })
        .map(|t| (t.order, t.id))
        .collect();
    candidates.sort();
    sections.candidates = candidates.into_iter().map(|(_, id)| id).collect();
    sections
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{proptest_config, timestamp_strategy};
    use chrono::{NaiveTime, TimeZone};
    use proptest::prelude::*;

    fn date(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn time(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn offset_hours(h: i32) -> FixedOffset {
        FixedOffset::east_opt(h * 3600).unwrap()
    }

    fn utc(secs: i64) -> Timestamp {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    /// D7a: a midnight start at `+02:00` — the window opens at that
    /// day's local midnight, an earlier UTC instant than a naive UTC
    /// reading of `now`'s date suggests. Hand-computed: local
    /// 2026-06-15 14:00 +02:00 = 12:00 UTC; the day's local midnight
    /// is 2026-06-14 22:00 UTC.
    #[test]
    fn midnight_start_opens_at_the_local_midnight() {
        let now = utc(1_781_524_800); // 2026-06-15 12:00:00 UTC
        let (start, end) = day_window(now, time(0, 0), offset_hours(2));
        assert_eq!(start, utc(1_781_474_400)); // 2026-06-14 22:00:00 UTC
        assert_eq!(end, utc(1_781_560_800)); // 2026-06-15 22:00:00 UTC
    }

    /// D7b: night-owl `"05:00"`, local 03:00 — the window opened
    /// *yesterday* at 05:00 local (the step-back rule).
    #[test]
    fn night_owl_start_rolls_back_to_yesterday() {
        // Local 2026-06-15 03:00 +02:00 = 01:00 UTC. Yesterday 05:00
        // local = 2026-06-14 03:00 UTC; end = 2026-06-15 03:00 UTC.
        let now = utc(1_781_485_200);
        let (start, end) = day_window(now, time(5, 0), offset_hours(2));
        assert_eq!(start, utc(1_781_406_000));
        assert_eq!(end, utc(1_781_492_400));
    }

    /// D7c: `now` exactly at the boundary — the new window opens at
    /// `now` (the equality branch takes the candidate).
    #[test]
    fn now_exactly_at_the_boundary_opens_the_new_window() {
        // Local 2026-06-15 05:00 +02:00 = 03:00 UTC = the boundary.
        let now = utc(1_781_492_400);
        let (start, end) = day_window(now, time(5, 0), offset_hours(2));
        assert_eq!(start, now);
        assert_eq!(end, utc(1_781_578_800)); // +24h
    }

    /// D7d: `"00:00"` at `+00:00` is `[local midnight, +24h)` in UTC.
    #[test]
    fn utc_midnight_start_is_the_plain_day() {
        let now = utc(1_781_524_800);
        let (start, end) = day_window(now, time(0, 0), offset_hours(0));
        assert_eq!(start, utc(1_781_481_600)); // 2026-06-15 00:00 UTC
        assert_eq!(end, utc(1_781_568_000)); // 2026-06-16 00:00 UTC
    }

    // `window_start` pins (the §4.5 vocabulary the attribution builds on).
    #[test]
    fn window_start_is_the_local_reading_instant() {
        // Local 2026-06-15 00:00 at +02:00 = 2026-06-14 22:00 UTC.
        let ws = window_start(date(2026, 6, 15), time(0, 0), offset_hours(2));
        assert_eq!(ws, utc(1_781_474_400));
        // A 05:00 start on the same date.
        let owl = window_start(date(2026, 6, 15), time(5, 0), offset_hours(2));
        assert_eq!(owl, utc(1_781_492_400));
    }

    #[test]
    fn day_window_is_built_on_window_start() {
        let now = utc(1_781_485_200);
        let (start, _) = day_window(now, time(5, 0), offset_hours(2));
        let local_date = now.with_timezone(&offset_hours(2)).date_naive();
        let start_date = if start == window_start(local_date, time(5, 0), offset_hours(2)) {
            local_date
        } else {
            local_date - Days::new(1)
        };
        assert_eq!(start, window_start(start_date, time(5, 0), offset_hours(2)));
    }

    // ---- trailing_days_window (D-4) --------------------------------------

    fn trailing(now: Timestamp, days: u32) -> (Timestamp, Timestamp) {
        super::trailing_days_window(
            now,
            time(0, 0),
            offset_hours(0),
            std::num::NonZeroU32::new(days).expect("non-zero"),
        )
    }

    #[test]
    fn a_one_day_trailing_window_is_the_day_window() {
        let now = utc(1_781_524_800);
        assert_eq!(
            trailing(now, 1),
            day_window(now, time(0, 0), offset_hours(0))
        );
    }

    #[test]
    fn the_trailing_window_covers_exactly_days_local_days_including_nows() {
        let now = utc(1_781_524_800); // 2026-06-15 12:00 UTC
        let (start, end) = trailing(now, 7);
        // The day containing `now` is the window's last day.
        assert_eq!(end, day_window(now, time(0, 0), offset_hours(0)).1);
        assert_eq!(
            start,
            day_window(now, time(0, 0), offset_hours(0)).0
                - chrono::TimeDelta::try_days(6).unwrap()
        );
        assert!(start <= now && now < end, "now's own day is included");
        // Six days earlier still lands inside; seven days before does not.
        let day = chrono::TimeDelta::try_days(1).unwrap();
        assert!(start <= now - day * 6);
        assert!(now - day * 7 < start);
    }

    #[test]
    fn the_trailing_window_honors_day_start_time_and_offset() {
        // Night-owl 05:00 at +02:00 (the days.rs D7b fixture's now).
        let now = utc(1_781_485_200);
        let calendar = (time(5, 0), offset_hours(2));
        let (start, end) = super::trailing_days_window(
            now,
            calendar.0,
            calendar.1,
            std::num::NonZeroU32::new(3).unwrap(),
        );
        let (today_start, today_end) = day_window(now, calendar.0, calendar.1);
        assert_eq!(end, today_end);
        assert_eq!(start, today_start - chrono::TimeDelta::try_days(2).unwrap());
    }

    #[test]
    fn dst_boundary_spans_produce_the_composed_bounds() {
        // A fixed offset has no transitions, so the bounds stay the
        // plain `window_start` composition across the known UTC↔DST
        // boundary instants (the same fixtures the day_window props
        // use) — 30 days of them included.
        for now in crate::test_support::dst_boundary_instants() {
            let days = std::num::NonZeroU32::new(30).unwrap();
            let (start, end) = super::trailing_days_window(now, time(0, 0), offset_hours(1), days);
            let (today_start, today_end) = day_window(now, time(0, 0), offset_hours(1));
            assert_eq!(end, today_end);
            assert_eq!(
                start,
                today_start - chrono::TimeDelta::try_days(29).unwrap()
            );
        }
    }

    fn day_start_time_strategy() -> impl Strategy<Value = NaiveTime> {
        (0_u32..=86_399).prop_map(|s| NaiveTime::from_num_seconds_from_midnight_opt(s, 0).unwrap())
    }

    fn offset_strategy() -> impl Strategy<Value = FixedOffset> {
        (-86_399_i32..=86_399).prop_map(|s| FixedOffset::east_opt(s).unwrap())
    }

    // ---- day_window_end (the N-4 stamping law, task-detail-editor
    // ---- UX plan US-1/D-2) ------------------------------------------

    /// Dates two years either side of 2026 — far from chrono's
    /// saturation extremes, so the `+1 day` composition stays total.
    fn date_strategy() -> impl Strategy<Value = LocalDate> {
        (-800_i64..=800).prop_map(|days| {
            chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
                .unwrap()
                .checked_add_signed(chrono::TimeDelta::try_days(days).unwrap())
                .unwrap()
        })
    }

    /// D-2 unit 1: a `"00:00"` start at a fixed offset — `day_window_end(D)`
    /// is D+1's local midnight. Hand-computed: local 2026-06-16 00:00
    /// +02:00 = 2026-06-15 22:00 UTC.
    #[test]
    fn default_start_stamps_next_local_midnight() {
        let end = day_window_end(date(2026, 6, 15), time(0, 0), offset_hours(2));
        assert_eq!(end, utc(1_781_560_800)); // 2026-06-15 22:00:00 UTC
    }

    /// D-2 unit 2: a night-owl `"03:00"` start, bare date 2026-11-16 —
    /// the instant is 2026-11-17 03:00 local (the "wander into the
    /// early morning" case, N-4's letter). Hand-computed: local
    /// 2026-11-17 03:00 +02:00 = 2026-11-17 01:00 UTC.
    #[test]
    fn night_owl_start_stamps_next_morning() {
        let end = day_window_end(date(2026, 11, 16), time(3, 0), offset_hours(2));
        assert_eq!(end, utc(1_794_877_200)); // 2026-11-17 01:00:00 UTC
        let local = end.with_timezone(&offset_hours(2));
        assert_eq!(
            (local.date_naive(), local.time()),
            (date(2026, 11, 17), time(3, 0))
        );
    }

    /// The consumer face: `DayCalendar::day_end` is `day_window_end`
    /// over the calendar's own pair.
    #[test]
    fn day_end_is_the_free_function_over_the_calendar() {
        let calendar = DayCalendar {
            day_start_time: time(3, 0),
            offset: offset_hours(2),
        };
        assert_eq!(
            calendar.day_end(date(2026, 11, 16)),
            day_window_end(date(2026, 11, 16), time(3, 0), offset_hours(2))
        );
    }

    // ---- day_first_instant / day_last_instant (the schedule quick
    // ---- verbs' pair mints, journey plan D-1/D-2) ------------------

    /// D-1 unit 1 (the default arm): `day_first_instant(D)` is D's
    /// local midnight under a `00:00` start — hand-computed local
    /// 2026-06-15 00:00 +02:00 = 2026-06-14 22:00 UTC.
    #[test]
    fn day_first_instant_is_the_window_start_under_default_start() {
        let first = day_first_instant(date(2026, 6, 15), time(0, 0), offset_hours(2));
        assert_eq!(first, utc(1_781_474_400)); // 2026-06-14 22:00:00 UTC
        assert_eq!(
            first,
            window_start(date(2026, 6, 15), time(0, 0), offset_hours(2)),
            "the named alias composes the window-start fact verbatim"
        );
    }

    /// D-1 unit 2 (the night-owl arm, AC-3's oracle): a `05:30` start
    /// puts the first covered instant at 05:30 local on the named
    /// date — the setting is honoured, never 00:00.
    #[test]
    fn day_first_instant_honours_the_day_start_time() {
        let first = day_first_instant(date(2026, 11, 16), time(5, 30), offset_hours(2));
        let local = first.with_timezone(&offset_hours(2));
        assert_eq!(
            (local.date_naive(), local.time()),
            (date(2026, 11, 16), time(5, 30))
        );
    }

    /// D-2 unit (the pair's shape law): for every sampled
    /// `day_start_time`, `day_first_instant(D) <= day_last_instant(D)`
    /// and both sit inside `[window_start(D), window_end(D))` — the
    /// window-membership contract the pair-write stamps are judged by
    /// (US-27 AC-1/2/3's oracle; deterministic sweep over the hour
    /// band, no wall clock).
    #[test]
    fn day_pair_instants_stay_inside_the_day_window() {
        for hour in [0u32, 3, 5, 12, 22] {
            for minute in [0u32, 30] {
                let start_time = time(hour, minute);
                let start = day_first_instant(date(2026, 11, 16), start_time, offset_hours(2));
                let last = day_last_instant(date(2026, 11, 16), start_time, offset_hours(2));
                let end = day_window_end(date(2026, 11, 16), start_time, offset_hours(2));
                assert!(start <= last, "first must not exceed last at {start_time}");
                assert!(start < end, "first is the window's opening instant");
                assert!(
                    last < end,
                    "the last covered instant stays below the exclusive end"
                );
            }
        }
    }

    /// D-2 unit (the calendar face): the free pair matches the
    /// `DayCalendar` methods over the same calendar — one derivation,
    /// no second spelling.
    #[test]
    fn day_pair_matches_the_calendar_methods() {
        let calendar = DayCalendar {
            day_start_time: time(5, 30),
            offset: offset_hours(2),
        };
        let d = date(2026, 11, 16);
        assert_eq!(
            day_first_instant(d, time(5, 30), offset_hours(2)),
            calendar.instant(d, time(5, 30))
        );
        assert_eq!(
            day_last_instant(d, time(5, 30), offset_hours(2)),
            calendar.day_last_instant(d)
        );
    }

    // ---- last_covered_instant (the #893 unification, the stamping
    // ---- mint's covered face) ---------------------------------------

    /// #893 unit 1 (the N-4 default arm): with the default `00:00`
    /// start the last covered instant is the literal `23:59:59.999`
    /// local — one millisecond before the window end, still inside the
    /// named date.
    #[test]
    fn default_start_stamps_the_literal_last_millisecond() {
        let calendar = DayCalendar {
            day_start_time: time(0, 0),
            offset: offset_hours(2),
        };
        let stamp = calendar.day_last_instant(date(2026, 6, 15));
        let local = stamp.with_timezone(&offset_hours(2));
        assert_eq!(
            (local.date_naive(), local.time()),
            (
                date(2026, 6, 15),
                NaiveTime::from_hms_nano_opt(23, 59, 59, 999_000_000).unwrap()
            ),
            "the literal 23:59:59.999: one ms before the excluded end"
        );
    }

    /// #893 unit 2 (the night-owl arm): with a `03:00` start the last
    /// covered instant is `02:59:59.999` of `date + 1`'s early morning
    /// — one millisecond before the window end, and still inside the
    /// named date's window (the wandering-stamp note resolves: the
    /// mint stays inside the window it names).
    #[test]
    fn night_owl_start_stamps_just_before_the_window_end() {
        let calendar = DayCalendar {
            day_start_time: time(3, 0),
            offset: offset_hours(2),
        };
        let stamp = calendar.day_last_instant(date(2026, 11, 16));
        let end = day_window_end(date(2026, 11, 16), time(3, 0), offset_hours(2));
        assert_eq!(stamp, end - chrono::TimeDelta::try_milliseconds(1).unwrap());
        let local = stamp.with_timezone(&offset_hours(2));
        assert_eq!(
            (local.date_naive(), local.time()),
            (
                date(2026, 11, 17),
                NaiveTime::from_hms_nano_opt(2, 59, 59, 999_000_000).unwrap()
            ),
            "one ms before the window end, still inside the named window"
        );
    }

    /// The consumer face: `DayCalendar::day_first_instant` delegates to
    /// the free [`day_first_instant`] over the calendar's own pair.
    #[test]
    fn day_first_instant_is_the_free_function_over_the_calendar() {
        let calendar = DayCalendar {
            day_start_time: time(5, 30),
            offset: offset_hours(2),
        };
        let d = date(2026, 11, 16);
        assert_eq!(
            calendar.day_first_instant(d),
            day_first_instant(d, time(5, 30), offset_hours(2))
        );
    }

    /// The composition pin (the `day_end_is_the_free_function_over_`
    /// twin): `day_last_instant` is `last_covered_instant` over
    /// `day_end`.
    #[test]
    fn day_last_instant_is_the_free_function_over_day_end() {
        let calendar = DayCalendar {
            day_start_time: time(3, 0),
            offset: offset_hours(2),
        };
        assert_eq!(
            calendar.day_last_instant(date(2026, 11, 16)),
            last_covered_instant(calendar.day_end(date(2026, 11, 16)))
        );
    }

    proptest! {
        #![proptest_config(proptest_config(256))]

        /// D-2 prop 1 (the origin AC-1 round-trip law): for any `now`
        /// inside `date`'s window, `day_window(now, ..).1 ==
        /// day_window_end(date, ..)` — the law is the window end,
        /// pinned by construction-independent comparison (both sides
        /// re-derived through the public API).
        #[test]
        fn day_end_equals_the_window_end_of_the_named_date(
            date in date_strategy(),
            day_start_time in day_start_time_strategy(),
            offset in offset_strategy(),
        ) {
            let now = window_start(date, day_start_time, offset);
            let (_, end) = day_window(now, day_start_time, offset);
            prop_assert_eq!(day_window_end(date, day_start_time, offset), end);
        }

        /// D-2 prop 2 (the overdue-classification flip): the whole
        /// configured day counts — every instant of the named day is
        /// strictly before the stamp.
        #[test]
        fn day_end_is_strictly_after_every_instant_of_the_named_day(
            date in date_strategy(),
            day_start_time in day_start_time_strategy(),
            offset in offset_strategy(),
            seconds_into_day in 0_i64..86_400,
        ) {
            let now = window_start(date, day_start_time, offset)
                + chrono::TimeDelta::try_seconds(seconds_into_day).unwrap();
            prop_assert!(day_window_end(date, day_start_time, offset) > now);
        }

        /// D-2 prop 3 (the fixed-offset corollary): the stamp is
        /// exactly 24h after the named date's window start (the
        /// `window_is_exactly_24_hours` twin).
        #[test]
        fn day_end_is_exactly_24h_after_the_window_start(
            date in date_strategy(),
            day_start_time in day_start_time_strategy(),
            offset in offset_strategy(),
        ) {
            prop_assert_eq!(
                day_window_end(date, day_start_time, offset)
                    - window_start(date, day_start_time, offset),
                chrono::TimeDelta::try_hours(24).unwrap()
            );
        }

        /// #893 prop 1 (the membership-survival law): the last covered
        /// instant of a day's window is inside `[start, end)` — the
        /// exact fact the raw `day_window_end` mint violated (the end
        /// is excluded by its own half-open convention).
        #[test]
        fn last_covered_instant_is_inside_its_own_window(
            date in date_strategy(),
            day_start_time in day_start_time_strategy(),
            offset in offset_strategy(),
        ) {
            let start = window_start(date, day_start_time, offset);
            let end = day_window_end(date, day_start_time, offset);
            let stamp = last_covered_instant(end);
            prop_assert!(start <= stamp && stamp < end);
        }

        #[test]
        fn window_contains_now(
            now in timestamp_strategy(),
            day_start_time in day_start_time_strategy(),
            offset in offset_strategy(),
        ) {
            let (start, end) = day_window(now, day_start_time, offset);
            prop_assert!(start <= now && now < end);
        }

        #[test]
        fn window_is_exactly_24_hours(
            now in timestamp_strategy(),
            day_start_time in day_start_time_strategy(),
            offset in offset_strategy(),
        ) {
            let (start, end) = day_window(now, day_start_time, offset);
            prop_assert_eq!(end - start, chrono::TimeDelta::try_hours(24).unwrap());
        }

        #[test]
        fn stepping_now_across_the_boundary_flips_the_window(
            now in timestamp_strategy(),
            day_start_time in day_start_time_strategy(),
            offset in offset_strategy(),
        ) {
            // Independently construct today's offset-local boundary
            // instant `B` and sample both flanks of the flip.
            let local_date = now.with_timezone(&offset).date_naive();
            let boundary = offset
                .from_local_datetime(&local_date.and_time(day_start_time))
                .single()
                .unwrap();
            let boundary_utc: Timestamp = boundary.into();
            let (start_at, _) = day_window(boundary_utc, day_start_time, offset);
            prop_assert_eq!(start_at, boundary_utc, "at B the new window opens");

            let one_sec = chrono::TimeDelta::try_seconds(1).unwrap();
            let day = chrono::TimeDelta::try_hours(24).unwrap();
            let (start_before, _) =
                day_window((boundary - one_sec).into(), day_start_time, offset);
            prop_assert_eq!(start_before, boundary_utc - day, "before B yesterday's window");
            let (start_after, _) =
                day_window((boundary + one_sec).into(), day_start_time, offset);
            prop_assert_eq!(start_after, boundary_utc, "after B the new window");
        }

        #[test]
        fn one_day_later_the_window_advances_one_day(
            now in timestamp_strategy(),
            day_start_time in day_start_time_strategy(),
            offset in offset_strategy(),
        ) {
            let day = chrono::TimeDelta::try_hours(24).unwrap();
            let (start, end) = day_window(now, day_start_time, offset);
            let (start_later, end_later) =
                day_window(now + day, day_start_time, offset);
            prop_assert_eq!(start_later, start + day);
            prop_assert_eq!(end_later, end + day);
        }
    }
}

#[cfg(test)]
mod today_tests {
    use super::*;
    use crate::entities::TaskClocks;
    use crate::test_support::{self, proptest_config};
    use chrono::{TimeDelta, TimeZone};
    use proptest::prelude::*;

    fn day() -> TimeDelta {
        TimeDelta::try_hours(24).unwrap()
    }

    fn stamp(secs: i64) -> Timestamp {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn task(
        raw: u128,
        order: i64,
        duedate: Option<Timestamp>,
        scheduled: Option<Timestamp>,
        done: Option<Timestamp>,
    ) -> Task {
        Task {
            id: TaskId::from(uuid::Uuid::from_u128(raw)),
            remote: None,
            title: format!("task {raw}"),
            description: String::new(),
            duedate,
            scheduled,
            done,
            stack: crate::ids::StackId::from(uuid::Uuid::from_u128(1)),
            order,
            label_memberships: BTreeMap::default(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: crate::entities::TaskKind::Standard,

            archived: false,
            deleted: false,
            clocks: TaskClocks {
                title: stamp(100),
                description: stamp(100),
                duedate: stamp(100),
                scheduled: stamp(100),
                done: stamp(100),
                position: stamp(100),
                effort: stamp(100),
                importance: stamp(100),
                urgency: stamp(100),
                recur: stamp(100),
                kind: stamp(100),

                archived: stamp(100),
                deleted: stamp(100),
            },
            authors: crate::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        }
    }

    fn map(tasks: Vec<Task>) -> BTreeMap<TaskId, Task> {
        tasks.into_iter().map(|t| (t.id, t)).collect()
    }

    /// #893 unit 3 (the classification face): a task due exactly at
    /// the last covered instant classifies due-today under the exact
    /// [`today_sections`] predicate — the stamp the re-commit verbs
    /// now mint keeps the task in Today; the raw window-end mint
    /// dropped it out.
    #[test]
    fn a_task_due_at_the_last_covered_instant_classifies_due_today() {
        let now = stamp(1_781_485_200); // 2026-06-15 01:20 UTC
        let window = day_window(now, LocalTime::MIN, FixedOffset::east_opt(0).unwrap());
        let covered = last_covered_instant(window.1);
        let id = TaskId::from(uuid::Uuid::from_u128(7));
        let tasks = map(vec![task(7, 0, Some(covered), None, None)]);
        let sections = today_sections(&tasks, now, window);
        assert_eq!(sections.due_today, vec![id]);
        assert_eq!(sections.overdue, [] as [TaskId; 0]);
    }

    /// The section windows are half-open on exact stamps: a scheduled
    /// or done stamp at the window start lands in its section, one at
    /// the window end (or before the start) does not. Kills the
    /// boundary comparators and the conjunction shape of both
    /// section arms.
    #[test]
    fn today_sections_window_bounds_are_half_open() {
        let start = stamp(1_781_485_200); // 2026-06-15 01:20 UTC
        let end = start + day();
        let now = start + TimeDelta::try_hours(1).unwrap();
        let (in_start, at_end, before) = (
            TaskId::from(uuid::Uuid::from_u128(1)),
            TaskId::from(uuid::Uuid::from_u128(2)),
            TaskId::from(uuid::Uuid::from_u128(3)),
        );
        let tasks = map(vec![
            task(1, 0, None, Some(start), None),
            task(2, 1, None, Some(end), None),
            task(3, 2, None, Some(start - day()), None),
        ]);
        let sections = today_sections(&tasks, now, (start, end));
        assert_eq!(sections.scheduled, vec![in_start]);
        assert!(!sections.scheduled.contains(&at_end));
        assert!(!sections.scheduled.contains(&before));
        // The done arm: same half-open shape on its own stamps.
        let (done_in, done_at_end) = (
            TaskId::from(uuid::Uuid::from_u128(4)),
            TaskId::from(uuid::Uuid::from_u128(5)),
        );
        let tasks = map(vec![
            task(4, 0, None, None, Some(start)),
            task(5, 1, None, None, Some(end)),
        ]);
        let sections = today_sections(&tasks, now, (start, end));
        assert_eq!(sections.done_today, vec![done_in]);
        assert!(!sections.done_today.contains(&done_at_end));
    }

    /// `(start, now, end)`: a 24h window with `now` inside it.
    fn span_strategy() -> impl Strategy<Value = (Timestamp, Timestamp, Timestamp)> {
        (31_536_000_i64..=4_096_000_000_i64, 0_i64..=86_399).prop_map(|(start, now_off)| {
            let start = stamp(start);
            let now = start + TimeDelta::try_seconds(now_off).unwrap();
            (start, now, start + day())
        })
    }

    /// A live task whose three time stamps wander ±1 day around the
    /// window (the partition property needs timestamps on both flanks).
    fn stamped_task_strategy(start: Timestamp, end: Timestamp) -> impl Strategy<Value = Task> {
        let lo = (start - day()).timestamp();
        let hi = (end + day()).timestamp();
        (
            test_support::task_strategy(),
            prop::option::of(lo..=hi),
            prop::option::of(lo..=hi),
            prop::option::of(lo..=hi),
        )
            .prop_map(|(mut t, duedate, scheduled, done)| {
                t.deleted = false;
                t.duedate = duedate.map(stamp);
                t.scheduled = scheduled.map(stamp);
                t.done = done.map(stamp);
                t
            })
    }

    /// `(start, now, end)` plus live tasks whose stamps wander ±1 day
    /// around that same window (ids shaped by a raw index, so the map
    /// has no collisions).
    /// The span-with-tuples tuple the generated fixtures consume.
    type SpanWithTasks = (Timestamp, Timestamp, Timestamp, Vec<(u128, Task)>);

    fn span_with_tasks_strategy() -> impl Strategy<Value = SpanWithTasks> {
        span_strategy().prop_flat_map(|(start, now, end)| {
            (
                Just(start),
                Just(now),
                Just(end),
                prop::collection::vec((0_u128..16, stamped_task_strategy(start, end)), 0..12),
            )
        })
    }

    fn sections_of(
        tasks: &BTreeMap<TaskId, Task>,
        now: Timestamp,
        start: Timestamp,
        end: Timestamp,
    ) -> TodaySections {
        today_sections(tasks, now, (start, end))
    }

    // P1 — partition: every live task appears in at most one section;
    // tombstoned tasks appear in none.
    proptest! {
        #![proptest_config(proptest_config(256))]

        #[test]
        fn every_live_task_lands_in_at_most_one_section(
            (start, now, end, tasks) in span_with_tasks_strategy(),
        ) {
            // Distinct ids: raw index shapes the id, the strategy shapes
            // the stamps.
            let tasks: Vec<Task> = tasks
                .into_iter()
                .map(|(raw, mut t)| {
                    t.id = TaskId::from(uuid::Uuid::from_u128(raw));
                    t
                })
                .collect();
            let tasks = map(tasks);
            let s = sections_of(&tasks, now, start, end);
            let mut all: Vec<TaskId> = s.overdue.iter().chain(&s.scheduled).chain(&s.due_today).chain(&s.done_today).copied().collect();
            all.sort();
            let distinct = all.len();
            all.dedup();
            prop_assert_eq!(all.len(), distinct, "sections are pairwise disjoint");
            for id in &all {
                prop_assert!(tasks[id].is_live(), "only live tasks are classified");
            }
            for t in tasks.values().filter(|t| !t.is_live()) {
                prop_assert!(!all.contains(&t.id), "tombstones appear nowhere");
            }
        }

        // P2 — first-match: scheduled ∧ due-today lands in Scheduled only.
        #[test]
        fn scheduled_and_due_lands_in_scheduled_only((start, now, end) in span_strategy()) {
            let tasks = map(vec![task(
                1,
                0,
                Some(end - TimeDelta::try_seconds(1).unwrap()),
                Some(start),
                None,
            )]);
            let s = sections_of(&tasks, now, start, end);
            prop_assert_eq!(s.scheduled, vec![tasks[&TaskId::from(uuid::Uuid::from_u128(1))].id]);
            prop_assert_eq!(s.overdue, [] as [TaskId; 0]);
            prop_assert_eq!(s.due_today, [] as [TaskId; 0]);
            prop_assert!(s.done_today.is_empty());
        }

        // P3 — done-move: completing a scheduled task moves it from
        // Scheduled to Done.
        #[test]
        fn completing_a_scheduled_task_moves_it_to_done((start, now, end) in span_strategy()) {
            let id = TaskId::from(uuid::Uuid::from_u128(7));
            let open = map(vec![task(7, 0, None, Some(start), None)]);
            let s = sections_of(&open, now, start, end);
            prop_assert_eq!(s.scheduled, vec![id]);
            let done_at = start + TimeDelta::try_hours(2).unwrap();
            let closed = map(vec![task(7, 0, None, Some(start), Some(done_at))]);
            let s = sections_of(&closed, now, start, end);
            prop_assert_eq!(s.done_today, vec![id]);
            prop_assert!(s.scheduled.is_empty(), "the open gate closed");
        }

        // P5 — the four orderings.
        #[test]
        fn sections_are_canonically_sorted(
            (start, now, end, tasks) in span_with_tasks_strategy(),
        ) {
            let tasks: Vec<Task> = tasks
                .into_iter()
                .map(|(raw, mut t)| {
                    t.id = TaskId::from(uuid::Uuid::from_u128(raw));
                    t
                })
                .collect();
            let tasks = map(tasks);
            let s = sections_of(&tasks, now, start, end);
            let key = |id: &TaskId| {
                let t = &tasks[id];
                (t.order, *id)
            };
            for pair in s.overdue.windows(2) {
                prop_assert!(key(&pair[0]) < key(&pair[1]), "overdue: (order, id)");
            }
            for pair in s.due_today.windows(2) {
                prop_assert!(key(&pair[0]) < key(&pair[1]), "due-today: (order, id)");
            }
            for pair in s.scheduled.windows(2) {
                let a = &tasks[&pair[0]];
                let b = &tasks[&pair[1]];
                prop_assert!(
                    (a.scheduled.unwrap(), a.order, a.id) < (b.scheduled.unwrap(), b.order, b.id),
                    "scheduled: (scheduled, order, id)"
                );
            }
            for pair in s.done_today.windows(2) {
                let a = &tasks[&pair[0]];
                let b = &tasks[&pair[1]];
                prop_assert!(
                    (a.done.unwrap(), a.id) < (b.done.unwrap(), b.id),
                    "done: (done, id)"
                );
            }
        }

        // P6 — totality/determinism: equal inputs, equal outputs.
        #[test]
        fn equal_inputs_give_equal_outputs(
            (start, now, end, tasks) in span_with_tasks_strategy(),
        ) {
            let tasks: Vec<Task> = tasks
                .into_iter()
                .map(|(raw, mut t)| {
                    t.id = TaskId::from(uuid::Uuid::from_u128(raw));
                    t
                })
                .collect();
            let tasks = map(tasks);
            prop_assert_eq!(
                sections_of(&tasks, now, start, end),
                sections_of(&tasks, now, start, end)
            );
        }
    }

    // P4 — the window-boundary edges, pinned as units (seconds
    // resolution makes ±1 s exact).
    #[test]
    fn due_one_second_before_now_is_overdue() {
        let start = stamp(1_781_481_600);
        let now = start + TimeDelta::try_hours(12).unwrap();
        let end = start + day();
        let tasks = map(vec![task(
            1,
            0,
            Some(now - TimeDelta::try_seconds(1).unwrap()),
            None,
            None,
        )]);
        let s = today_sections(&tasks, now, (start, end));
        assert_eq!(s.overdue.len(), 1);
        assert_eq!(s.due_today, [] as [TaskId; 0]);
    }

    #[test]
    fn due_exactly_at_now_is_due_today_not_overdue() {
        let start = stamp(1_781_481_600);
        let now = start + TimeDelta::try_hours(12).unwrap();
        let end = start + day();
        let tasks = map(vec![task(1, 0, Some(now), None, None)]);
        let s = today_sections(&tasks, now, (start, end));
        assert!(s.overdue.is_empty(), "`d < now` is the overdue predicate");
        assert_eq!(s.due_today.len(), 1);
    }

    #[test]
    fn due_exactly_at_end_is_in_neither_section() {
        let start = stamp(1_781_481_600);
        let now = start + TimeDelta::try_hours(12).unwrap();
        let end = start + day();
        let tasks = map(vec![task(1, 0, Some(end), None, None)]);
        let s = today_sections(&tasks, now, (start, end));
        assert_eq!(s.overdue, [] as [TaskId; 0]);
        assert!(s.due_today.is_empty(), "the window is half-open");
    }

    #[test]
    fn done_before_the_window_appears_nowhere() {
        let start = stamp(1_781_481_600);
        let now = start + TimeDelta::try_hours(12).unwrap();
        let end = start + day();
        let tasks = map(vec![task(
            1,
            0,
            None,
            None,
            Some(start - TimeDelta::try_seconds(1).unwrap()),
        )]);
        let s = today_sections(&tasks, now, (start, end));
        assert_eq!(s, TodaySections::default());
    }

    #[test]
    fn a_tombstoned_task_appears_nowhere_even_when_due() {
        let start = stamp(1_781_481_600);
        let now = start + TimeDelta::try_hours(12).unwrap();
        let end = start + day();
        let mut t = task(1, 0, Some(now), None, None);
        t.deleted = true;
        let tasks = map(vec![t]);
        assert_eq!(
            today_sections(&tasks, now, (start, end)),
            TodaySections::default()
        );
    }

    #[test]
    fn time_passage_does_not_unplace_an_open_scheduled_task() {
        // The "done or not" reading: an open 09:00-scheduled task is
        // still in Scheduled at 15:00 — its slot having passed is not
        // a section change.
        let start = stamp(1_781_481_600);
        let end = start + day();
        let scheduled_at = start + TimeDelta::try_hours(9).unwrap();
        let now = start + TimeDelta::try_hours(15).unwrap();
        let tasks = map(vec![task(1, 0, None, Some(scheduled_at), None)]);
        let s = today_sections(&tasks, now, (start, end));
        assert_eq!(s.scheduled.len(), 1);
        assert_eq!(s.due_today, [] as [TaskId; 0]);
    }

    // The overdue section is `overdue_tasks` reused verbatim: an
    // equality pin over a generated state (same predicate, same order).
    proptest! {
        #![proptest_config(proptest_config(256))]

        #[test]
        fn the_overdue_section_is_overdue_tasks_verbatim(
            (start, now, end, tasks) in span_with_tasks_strategy(),
        ) {
            let tasks: Vec<Task> = tasks
                .into_iter()
                .map(|(raw, mut t)| {
                    t.id = TaskId::from(uuid::Uuid::from_u128(raw));
                    t
                })
                .collect();
            let tasks = map(tasks);
            let s = sections_of(&tasks, now, start, end);
            let expected: Vec<TaskId> = crate::reminders::overdue_tasks(&tasks, now)
                .into_iter()
                .map(|t| t.id)
                .collect();
            prop_assert_eq!(s.overdue, expected);
        }
    }

    // ---- the upcoming horizon (#1697) --------------------------------

    /// The horizon band is half-open `[end, horizon_end)`: a scheduled
    /// stamp exactly at `end` (today's window end) lands in Upcoming;
    /// one exactly at `horizon_end` lands nowhere; one inside the day
    /// window stays in Scheduled (first-match).
    #[test]
    fn upcoming_band_is_half_open_on_the_window_edges() {
        let start = stamp(1_781_481_600);
        let end = start + day();
        let now = start + TimeDelta::try_hours(12).unwrap();
        let horizon = day();
        let horizon_end = end + horizon;
        let (at_end, at_horizon_end, in_window) = (
            TaskId::from(uuid::Uuid::from_u128(1)),
            TaskId::from(uuid::Uuid::from_u128(2)),
            TaskId::from(uuid::Uuid::from_u128(3)),
        );
        let tasks = map(vec![
            task(1, 0, None, Some(end), None),
            task(2, 1, None, Some(horizon_end), None),
            task(
                3,
                2,
                None,
                Some(end - TimeDelta::try_seconds(1).unwrap()),
                None,
            ),
        ]);
        let s = today_sections_with_horizon(&tasks, now, (start, end), horizon);
        assert_eq!(s.upcoming, vec![at_end], "`end` is the band's open edge");
        assert!(
            !s.upcoming.contains(&at_horizon_end),
            "`horizon_end` is excluded — the band is half-open"
        );
        assert_eq!(s.scheduled, vec![in_window], "first-match: in-window wins");
    }

    /// The duedate leg of the half-open band: a duedate exactly at
    /// `horizon_end` lands nowhere (the band excludes its ceiling) and
    /// one strictly inside the band lands in Upcoming — the scheduled
    /// leg's twin over the `[end, horizon_end)` duedate filter.
    #[test]
    fn a_duedate_at_the_horizon_ceiling_is_not_upcoming() {
        let start = stamp(1_781_481_600);
        let end = start + day();
        let now = start + TimeDelta::try_hours(12).unwrap();
        let horizon = day();
        let horizon_end = end + horizon;
        let (inside, at_ceiling) = (
            TaskId::from(uuid::Uuid::from_u128(1)),
            TaskId::from(uuid::Uuid::from_u128(2)),
        );
        let tasks = map(vec![
            task(
                1,
                0,
                Some(end + TimeDelta::try_hours(2).unwrap()),
                None,
                None,
            ),
            task(2, 1, Some(horizon_end), None, None),
        ]);
        let s = today_sections_with_horizon(&tasks, now, (start, end), horizon);
        assert_eq!(s.upcoming, vec![inside], "inside the band is upcoming");
        assert!(
            !s.upcoming.contains(&at_ceiling),
            "the band's ceiling instant is excluded"
        );
    }

    /// Zero horizon disables the section (empty, not merely
    /// unpopulated) and the fold equals the historical zero-horizon
    /// spelling verbatim.
    #[test]
    fn zero_horizon_yields_an_empty_upcoming_and_equals_the_zero_spelling() {
        let start = stamp(1_781_481_600);
        let end = start + day();
        let now = start + TimeDelta::try_hours(12).unwrap();
        let tasks = map(vec![
            task(
                1,
                0,
                Some(end + TimeDelta::try_hours(2).unwrap()),
                None,
                None,
            ),
            task(
                2,
                1,
                None,
                Some(end + TimeDelta::try_hours(3).unwrap()),
                None,
            ),
        ]);
        let s = today_sections_with_horizon(&tasks, now, (start, end), TimeDelta::zero());
        assert!(
            s.upcoming.is_empty(),
            "zero horizon is the section-off value"
        );
        assert_eq!(s, today_sections(&tasks, now, (start, end)));
    }

    /// First-match precedence: a task scheduled *today* and due
    /// tomorrow lands in Scheduled, never Upcoming; an overdue task
    /// (past duedate) scheduled tomorrow lands in Overdue only.
    #[test]
    fn earlier_sections_win_over_the_upcoming_band() {
        let start = stamp(1_781_481_600);
        let end = start + day();
        let now = start + TimeDelta::try_hours(12).unwrap();
        let horizon = day();
        let (scheduled_today, overdue) = (
            TaskId::from(uuid::Uuid::from_u128(1)),
            TaskId::from(uuid::Uuid::from_u128(2)),
        );
        let tasks = map(vec![
            task(1, 0, Some(end + day()), Some(now), None),
            task(
                2,
                1,
                Some(now - TimeDelta::try_seconds(1).unwrap()),
                Some(end + TimeDelta::try_hours(2).unwrap()),
                None,
            ),
        ]);
        let s = today_sections_with_horizon(&tasks, now, (start, end), horizon);
        assert_eq!(s.scheduled, vec![scheduled_today]);
        assert_eq!(s.overdue, vec![overdue]);
        assert!(
            s.upcoming.is_empty(),
            "a task placed earlier is never re-tested for Upcoming"
        );
    }

    /// A completed task never lands in Upcoming (the open-gate) and a
    /// done stamp in the window keeps its Done placement.
    #[test]
    fn the_done_gate_closes_the_upcoming_band() {
        let start = stamp(1_781_481_600);
        let end = start + day();
        let now = start + TimeDelta::try_hours(12).unwrap();
        let done_at = start + TimeDelta::try_hours(9).unwrap();
        let tasks = map(vec![task(
            1,
            0,
            Some(end + TimeDelta::try_hours(2).unwrap()),
            None,
            Some(done_at),
        )]);
        let s = today_sections_with_horizon(&tasks, now, (start, end), day());
        assert_eq!(s.done_today.len(), 1);
        assert!(s.upcoming.is_empty(), "done tasks are not upcoming");
    }

    /// The upcoming order: earliest upcoming timestamp (scheduled
    /// preferred within one task) then canonical `(order, id)`.
    #[test]
    fn upcoming_is_ordered_by_earliest_stamp_then_order_then_id() {
        let start = stamp(1_781_481_600);
        let end = start + day();
        let now = start + TimeDelta::try_hours(12).unwrap();
        let horizon = day();
        let t_plus = |hours: i64| end + TimeDelta::try_hours(hours).unwrap();
        // task 1: due +3h. task 2: due +3h too, higher order → after 1.
        // task 3: scheduled +1h (earliest stamp wins despite order 5).
        // task 4: both scheduled +2h and due +6h — the +2h stamp keys.
        let tasks = map(vec![
            task(1, 3, Some(t_plus(3)), None, None),
            task(2, 1, Some(t_plus(3)), None, None),
            task(3, 5, None, Some(t_plus(1)), None),
            task(4, 0, Some(t_plus(6)), Some(t_plus(2)), None),
        ]);
        let s = today_sections_with_horizon(&tasks, now, (start, end), horizon);
        assert_eq!(
            s.upcoming,
            vec![
                TaskId::from(uuid::Uuid::from_u128(3)),
                TaskId::from(uuid::Uuid::from_u128(4)),
                TaskId::from(uuid::Uuid::from_u128(2)),
                TaskId::from(uuid::Uuid::from_u128(1)),
            ],
            "earliest stamp, then (order, id) on ties"
        );
    }
}

#[cfg(test)]
mod plan_tests {
    use super::*;
    use crate::entities::TaskClocks;
    use crate::test_support::{self, proptest_config};
    use chrono::{NaiveTime, TimeDelta, TimeZone};
    use proptest::prelude::*;

    fn day() -> TimeDelta {
        TimeDelta::try_hours(24).unwrap()
    }

    fn time(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn offset_hours(h: i32) -> FixedOffset {
        FixedOffset::east_opt(h * 3600).unwrap()
    }

    fn stamp(secs: i64) -> Timestamp {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn task(
        raw: u128,
        order: i64,
        duedate: Option<Timestamp>,
        scheduled: Option<Timestamp>,
        done: Option<Timestamp>,
    ) -> Task {
        Task {
            id: TaskId::from(uuid::Uuid::from_u128(raw)),
            remote: None,
            title: format!("task {raw}"),
            description: String::new(),
            duedate,
            scheduled,
            done,
            stack: crate::ids::StackId::from(uuid::Uuid::from_u128(1)),
            order,
            label_memberships: BTreeMap::default(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: crate::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: TaskClocks {
                title: stamp(100),
                description: stamp(100),
                duedate: stamp(100),
                scheduled: stamp(100),
                done: stamp(100),
                position: stamp(100),
                effort: stamp(100),
                importance: stamp(100),
                urgency: stamp(100),
                recur: stamp(100),
                kind: stamp(100),
                archived: stamp(100),
                deleted: stamp(100),
            },
            authors: crate::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        }
    }

    fn map(tasks: Vec<Task>) -> BTreeMap<TaskId, Task> {
        tasks.into_iter().map(|t| (t.id, t)).collect()
    }

    fn id(raw: u128) -> TaskId {
        TaskId::from(uuid::Uuid::from_u128(raw))
    }

    // Fixture: `now` inside today's window; today's window is
    // [T0, T0+24h), tomorrow's is [T0+24h, T0+48h). Midnight start at
    // UTC so hand-computation stays trivial.
    const NOW: i64 = 1_781_524_800; // 2026-06-15 12:00:00 UTC
    const T0: i64 = 1_781_481_600; // 2026-06-15 00:00:00 UTC
    const T1: i64 = 1_781_568_000; // 2026-06-16 00:00:00 UTC
    const T2: i64 = 1_781_654_400; // 2026-06-17 00:00:00 UTC

    // 1 — the consecutive-window pin: today's `.1` == next `.0`, and
    // the next window spans 24h.
    #[test]
    fn next_day_window_is_todays_window_advanced() {
        let now = stamp(NOW);
        let (start, end) = next_day_window(now, time(0, 0), offset_hours(0));
        assert_eq!(start, stamp(T1));
        assert_eq!(end, stamp(T2));
        let (_, today_end) = day_window(now, time(0, 0), offset_hours(0));
        assert_eq!(start, today_end);
        assert_eq!(end - start, day());
    }

    // 2 — the composition is stable across the boundary instant: both
    // flanks of today's opening give the same next-day window.
    #[test]
    fn next_day_window_is_stable_across_todays_boundary() {
        let today_start = stamp(T0);
        let inside = today_start + TimeDelta::try_hours(12).unwrap();
        assert_eq!(
            next_day_window(today_start, time(0, 0), offset_hours(0)),
            next_day_window(inside, time(0, 0), offset_hours(0))
        );
    }

    // 3 — night-owl + offset honored: with a 05:00 start at +02:00,
    // local 2026-06-15 03:00 (01:00 UTC) is still *today*; tomorrow's
    // window opens at local 2026-06-16 05:00 = 2026-06-16 03:00 UTC.
    #[test]
    fn night_owl_start_rolls_tomorrow_forward() {
        let now = stamp(1_781_485_200); // local 2026-06-15 03:00 +02:00
        let (start, end) = next_day_window(now, time(5, 0), offset_hours(2));
        assert_eq!(start, stamp(1_781_492_400)); // local 2026-06-15 05:00
        assert_eq!(end, stamp(1_781_578_800)); // +24h
        assert_eq!(end - start, day());
    }

    // 4 — DST boundary instants: composed bounds across every fixture.
    #[test]
    fn dst_boundary_spans_produce_the_composed_bounds() {
        for now in crate::test_support::dst_boundary_instants() {
            let (start, end) = next_day_window(now, time(0, 0), offset_hours(1));
            let (_, today_end) = day_window(now, time(0, 0), offset_hours(1));
            assert_eq!(start, today_end);
            assert_eq!(end - start, day());
        }
    }

    // 5 — placement: scheduled-in-window lands in placed_scheduled,
    // due-in-window lands in placed_due.
    #[test]
    fn tasks_in_tomorrows_window_land_in_their_sections() {
        let now = stamp(NOW);
        let tasks = map(vec![
            task(1, 0, None, Some(stamp(T1 + 3_600)), None),
            task(2, 1, Some(stamp(T1 + 7_200)), None, None),
        ]);
        let s = plan_next_day(&tasks, now, time(0, 0), offset_hours(0));
        assert_eq!(s.placed_scheduled, vec![id(1)]);
        assert_eq!(s.placed_due, vec![id(2)]);
    }

    // 6 — the as-of-open pin: a task due later *today* is carried, not
    // placed.
    #[test]
    fn a_task_due_later_today_is_carried_not_placed() {
        let now = stamp(NOW);
        let tasks = map(vec![task(1, 0, Some(stamp(T0 + 20 * 3_600)), None, None)]);
        let s = plan_next_day(&tasks, now, time(0, 0), offset_hours(0));
        assert_eq!(s.carried, vec![id(1)]);
        assert_eq!(s.placed_due, [] as [TaskId; 0]);
    }

    // 7 — the night-owl edge pin: during tomorrow eve's ritual
    // (local 06-15 21:00) a task due tomorrow 03:00 local sits before
    // tomorrow's 05:00 opening — carried, not placed_due.
    #[test]
    fn due_before_tomorrows_opening_is_carried() {
        let now = stamp(1_781_550_000); // 06-15 19:00 UTC = 21:00 +02:00
        let tasks = map(vec![task(
            1,
            0,
            Some(stamp(1_781_571_600)), // 06-16 01:00 UTC = 03:00 +02:00
            None,
            None,
        )]);
        let s = plan_next_day(&tasks, now, time(5, 0), offset_hours(2));
        assert_eq!(s.carried, vec![id(1)]);
        assert_eq!(s.placed_due, [] as [TaskId; 0]);
    }

    // 8 — carried == open ∧ duedate < next_start: a due date exactly
    // at next_start is placed_due (the half-open boundary).
    #[test]
    fn due_exactly_at_tomorrows_opening_is_placed_not_carried() {
        let now = stamp(NOW);
        let tasks = map(vec![task(1, 0, Some(stamp(T1)), None, None)]);
        let s = plan_next_day(&tasks, now, time(0, 0), offset_hours(0));
        assert_eq!(s.carried, [] as [TaskId; 0]);
        assert_eq!(s.placed_due, vec![id(1)]);
    }

    // 9 — partition: every live open task covered exactly once;
    // done and tombstoned tasks appear nowhere.
    #[test]
    fn the_sections_partition_every_live_open_task() {
        let now = stamp(NOW);
        let mut tombstoned = task(7, 6, Some(stamp(T1 + 3_600)), None, None);
        tombstoned.deleted = true;
        let tasks = map(vec![
            task(1, 3, None, Some(stamp(T1 + 3_600)), None), // placed_scheduled
            task(2, 2, Some(stamp(T1 + 7_200)), None, None), // placed_due
            task(3, 1, Some(stamp(T0 + 3_600)), None, None), // carried
            task(4, 0, None, None, None),                    // candidate
            task(5, 4, None, Some(stamp(T0 + 3_600)), None), // scheduled today: candidate
            task(6, 5, None, None, Some(stamp(T0 + 3_600))), // done today: nowhere
            tombstoned,                                      // tombstone: nowhere
        ]);
        let s = plan_next_day(&tasks, now, time(0, 0), offset_hours(0));
        let mut all: Vec<TaskId> = s
            .placed_scheduled
            .iter()
            .chain(&s.placed_due)
            .chain(&s.candidates)
            .copied()
            .collect();
        all.sort();
        assert_eq!(all, vec![id(1), id(2), id(3), id(4), id(5)]);
        for task_id in &all {
            assert!(tasks[task_id].is_open());
        }
        assert!(s.carried.iter().all(|c| s.candidates.contains(c)));
    }

    // 10 — the section orderings: `(scheduled, order, id)` /
    // `(order, id)`.
    #[test]
    fn sections_are_canonically_sorted() {
        let now = stamp(NOW);
        let tasks = map(vec![
            task(1, 2, None, Some(stamp(T1 + 3_600)), None),
            task(2, 1, None, Some(stamp(T1 + 3_600)), None), // same instant: order decides
            task(3, 0, None, Some(stamp(T1 + 7_200)), None),
            task(4, 5, Some(stamp(T1 + 9_600)), None, None),
            task(5, 4, Some(stamp(T1 + 9_600)), None, None),
            task(6, 0, None, None, None),
            task(7, 1, Some(stamp(T0 + 3_600)), None, None),
            task(8, 2, Some(stamp(T0 + 7_200)), None, None),
        ]);
        let s = plan_next_day(&tasks, now, time(0, 0), offset_hours(0));
        assert_eq!(s.placed_scheduled, vec![id(2), id(1), id(3)]);
        assert_eq!(s.placed_due, vec![id(5), id(4)]);
        assert_eq!(s.carried, vec![id(7), id(8)]);
        // The pool includes the carried misses (the partition rule).
        assert_eq!(s.candidates, vec![id(6), id(7), id(8)]);
    }

    fn day_start_time_strategy() -> impl Strategy<Value = NaiveTime> {
        (0_u32..=86_399).prop_map(|s| NaiveTime::from_num_seconds_from_midnight_opt(s, 0).unwrap())
    }

    fn offset_strategy() -> impl Strategy<Value = FixedOffset> {
        (-86_399_i32..=86_399).prop_map(|s| FixedOffset::east_opt(s).unwrap())
    }

    proptest! {
        #![proptest_config(proptest_config(256))]

        // 11 — the next window is today's end + 24h; equal inputs,
        // equal outputs.
        #[test]
        fn next_day_window_is_24h_and_deterministic(
            now in test_support::timestamp_strategy(),
            day_start_time in day_start_time_strategy(),
            offset in offset_strategy(),
        ) {
            let (start, end) = next_day_window(now, day_start_time, offset);
            let (_, today_end) = day_window(now, day_start_time, offset);
            prop_assert_eq!(start, today_end);
            prop_assert_eq!(end - start, day());
            prop_assert_eq!(next_day_window(now, day_start_time, offset), (start, end));
        }

        // 12 — the partition + ordering props over generated tasks.
        #[test]
        fn sections_partition_and_sort_generated_tasks(
            now in test_support::timestamp_strategy(),
        ) {
            let day_start = time(0, 0);
            let offset = offset_hours(0);
            let (t0, _) = day_window(now, day_start, offset);
            let t0 = t0.timestamp();
            let lo = t0 - 86_400;
            let mut raw: u128 = 0;
            let mut tasks = Vec::new();
            for i in 0..10 {
                raw += 1;
                let mut t = task(raw, i, None, None, None);
                t.duedate = if i % 3 == 0 { Some(stamp(lo + i * 3_600)) } else { None };
                t.scheduled = if i % 3 == 1 { Some(stamp(lo + i * 3_600)) } else { None };
                if i == 9 {
                    t.done = Some(stamp(t0));
                }
                tasks.push(t);
            }
            let tasks = map(tasks);
            let s = plan_next_day(&tasks, now, day_start, offset);
            let mut all: Vec<TaskId> = s
                .placed_scheduled
                .iter()
                .chain(&s.placed_due)
                .chain(&s.candidates)
                .copied()
                .collect();
            let distinct = all.len();
            all.sort();
            all.dedup();
            prop_assert_eq!(all.len(), distinct, "sets are pairwise disjoint");
            prop_assert!(s.carried.iter().all(|c| s.candidates.contains(c)));
            for pair in s.placed_scheduled.windows(2) {
                let a = &tasks[&pair[0]];
                let b = &tasks[&pair[1]];
                prop_assert!(
                    (a.scheduled.unwrap(), a.order, a.id) < (b.scheduled.unwrap(), b.order, b.id)
                );
            }
            let key = |id: &TaskId| (tasks[id].order, *id);
            for pair in s.placed_due.windows(2) {
                prop_assert!(key(&pair[0]) < key(&pair[1]));
            }
            for pair in s.candidates.windows(2) {
                prop_assert!(key(&pair[0]) < key(&pair[1]));
            }
        }
    }
}
