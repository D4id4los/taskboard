// SPDX-License-Identifier: MIT OR Apache-2.0
//! The live settings snapshot ([`SettingsSnapshot`], GUI review round
//! 5 chunk 5): the typed, validated projection of every editable
//! General / Reminders / Sync-Timing / Display setting that the state
//! engine owns and every consuming actor re-reads per iteration.
//!
//! The snapshot is a **value, not a patch**: the app lane assembles the
//! full snapshot from the freshly proven config file after every
//! per-field commit and sends it whole through
//! `StateCommand::UpdateSettings`; the engine replaces its copy
//! wholesale. No partial-update variant exists.
//!
//! Minting discipline (the house A1 pattern): the constrained scalars
//! are private-field newtypes with a fallible constructor at the trust
//! boundary — the app lane mints from a `validate()`-proven config, so
//! an invalid value is unrepresentable by the time it reaches the
//! engine, which therefore never re-validates. The serde lane is the
//! documented exception: `Deserialize` re-mints *leniently* (an
//! out-of-range integer decodes to the type's default), because the
//! serialized-state readers (snapshot tests, future embedders) are not
//! a trust boundary — the command path is, and there minting is
//! fallible and refusing is the contract.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::days::DayCalendar;
use crate::focus::FocusTiming;
use crate::reminders::{ReminderDefaults, ReminderOffset};

/// The `[sync] poll_interval_secs` default: the sync lane keeps its
/// 30 s cadence — the deadline-driven reminder chunk (round-5 chunk 6)
/// split the reminder lane off this shared default. Also
/// [`TickSecs`]'s serde-leniency target (zero decodes to it) — the
/// leniency is type-level, so both lanes share the fallback; the
/// reminder lane's *snapshot* default is minted explicitly below.
const DEFAULT_SECS: u64 = 30;
/// The `[reminders] tick_secs` default (round-5 chunk 6, D2): the tick
/// is the fallback sweep, never the firing mechanism — 1 s keeps the
/// worst-case firing lag at one second on a quiet deadline query.
const DEFAULT_TICK_SECS: u64 = 1;
/// The `[sync] backoff_initial_secs` default.
const DEFAULT_BACKOFF_INITIAL_SECS: u64 = 5;
/// The `[sync] backoff_max_secs` default.
const DEFAULT_BACKOFF_MAX_SECS: u64 = 300;
/// The `[ui] due_soon_days` default (one day).
const DEFAULT_DUE_SOON_DAYS: u32 = 1;
/// The `[ui] due_soon_days` garbage-input ceiling (ten years of days)
/// — the config layer's `InvalidDueSoonDays` rule, mirrored.
const DUE_SOON_DAYS_MAX: u32 = 3652;
/// The `[ui] upcoming_days` default (seven days).
const DEFAULT_UPCOMING_DAYS: u32 = 7;
/// The `[ui] upcoming_days` garbage-input ceiling (ten years of days)
/// — the same typo ceiling as [`DUE_SOON_DAYS_MAX`].
const UPCOMING_DAYS_MAX: u32 = 3652;
/// The `[ui] review_window_*_days` floor (one day).
const REVIEW_WINDOW_DAYS_MIN: u32 = 1;
/// The `[ui] review_window_*_days` ceiling (one year of days).
const REVIEW_WINDOW_DAYS_MAX: u32 = 365;
/// The `[ui] review_window_short_days` default (seven days).
const DEFAULT_REVIEW_WINDOW_SHORT_DAYS: u32 = 7;
/// The `[ui] review_window_long_days` default (thirty days).
const DEFAULT_REVIEW_WINDOW_LONG_DAYS: u32 = 30;
/// The `[reminders] snooze_postpone_mins` default (one hour).
const DEFAULT_SNOOZE_POSTPONE_MINS: u32 = 60;
/// The `[reminders] snooze_postpone_mins` ceiling (one week of
/// minutes).
const SNOOZE_POSTPONE_MINS_MAX: u32 = 10080;
/// The `[reminders] snooze_spans_mins` default ladder (one hour, four
/// hours, one day, three days).
const DEFAULT_SNOOZE_SPANS_MINS: [u32; 4] = [60, 240, 1440, 4320];
/// The `[reminders] snooze_spans_mins` entry-count ceiling (the
/// flyout's six-slot ladder).
const SNOOZE_SPANS_MAX_LEN: usize = 6;
/// The `[reminders] snooze_spans_mins` per-entry ceiling (thirty days
/// of minutes).
const SNOOZE_SPANS_ENTRY_MAX: u32 = 43200;
/// The `[reminders] alarm_window_snooze_mins` default (ten minutes).
const DEFAULT_ALARM_WINDOW_SNOOZE_MINS: u32 = 10;
/// The `[reminders] alarm_window_snooze_mins` ceiling (one day of
/// minutes).
const ALARM_WINDOW_SNOOZE_MINS_MAX: u32 = 1440;
/// The `[ui] timer_preset_mins` default ladder (one, five, ten,
/// twenty-five minutes, one hour — the D33 pinned ladder).
const DEFAULT_TIMER_PRESET_MINS: [u32; 5] = [1, 5, 10, 25, 60];
/// The `[ui] timer_preset_mins` entry-count ceiling (the setter's
/// six-slot segmented control).
const TIMER_PRESETS_MAX_LEN: usize = 6;
/// The `[ui] timer_preset_mins` per-entry ceiling (one day of
/// minutes).
const TIMER_PRESETS_ENTRY_MAX: u32 = 1440;

/// A whole-second cadence value (≥ 1): the `[reminders] tick_secs` /
/// `[sync] poll_interval_secs` / `[sync] backoff_*_secs` validation
/// kind (the config's `InvalidDuration` arm), minted once here.
///
/// Hand-rolled A1 newtype: private field, fallible [`TickSecs::new`]
/// rejecting zero. The serde decode is **lenient by documented
/// choice** (zero decodes to [`TickSecs::default`]) — see the module
/// docs for why the serialized lane is not the trust boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u64", into = "u64")]
pub struct TickSecs(u64);

/// The cadence mint rejected zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("cadence seconds must be at least 1")]
pub struct InvalidTickSecs;

impl TickSecs {
    /// The mint: `secs` must be at least 1.
    ///
    /// # Errors
    ///
    /// [`InvalidTickSecs`] when `secs` is 0.
    pub const fn new(secs: u64) -> Result<Self, InvalidTickSecs> {
        if secs == 0 {
            Err(InvalidTickSecs)
        } else {
            Ok(Self(secs))
        }
    }

    /// The seconds (≥ 1 always).
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The cadence as a `std` duration (the timer arms' input shape).
    #[must_use]
    pub const fn duration(self) -> Duration {
        Duration::from_secs(self.0)
    }
}

impl Default for TickSecs {
    /// The sync lane's cadence default (30 s) and the serde leniency
    /// target (the shared type cannot split the lanes' leniency; the
    /// reminder lane's snapshot default is minted explicitly).
    fn default() -> Self {
        Self(DEFAULT_SECS)
    }
}

/// The lenient serde re-mint: zero decodes to the default (the
/// serialized lane is not the trust boundary — module docs). The
/// `TryFrom` shape is serde's `try_from` contract, hence the lint
/// grant over `From`.
#[allow(clippy::infallible_try_from)]
impl TryFrom<u64> for TickSecs {
    type Error = std::convert::Infallible;

    fn try_from(secs: u64) -> Result<Self, Self::Error> {
        Ok(Self::new(secs).unwrap_or_default())
    }
}

impl From<TickSecs> for u64 {
    fn from(secs: TickSecs) -> Self {
        secs.0
    }
}

/// The `[ui] due_soon_days` horizon (0 ≤ days ≤ 3652): zero is legal
/// (no "soon" set beyond today), ten years of days is the typo
/// ceiling — the config's `InvalidDueSoonDays` rule, minted once here.
///
/// Hand-rolled A1 newtype; the serde decode is lenient (an over-ceiling
/// value decodes to [`DueSoonDays::default`]) — module docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct DueSoonDays(u32);

/// The horizon mint exceeded the ten-year ceiling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("due-soon horizon must be at most 3652 days")]
pub struct InvalidDueSoonDays;

impl DueSoonDays {
    /// The mint: `days` must be at most 3652 (zero is legal).
    ///
    /// # Errors
    ///
    /// [`InvalidDueSoonDays`] when `days` exceeds the ceiling.
    pub const fn new(days: u32) -> Result<Self, InvalidDueSoonDays> {
        if days > DUE_SOON_DAYS_MAX {
            Err(InvalidDueSoonDays)
        } else {
            Ok(Self(days))
        }
    }

    /// The day count (≤ 3652 always).
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// The horizon as a chrono delta (the UI's due-soon derivation
    /// input shape).
    #[must_use]
    pub fn horizon(self) -> chrono::TimeDelta {
        chrono::TimeDelta::days(i64::from(self.0))
    }
}

impl Default for DueSoonDays {
    /// One day.
    fn default() -> Self {
        Self(DEFAULT_DUE_SOON_DAYS)
    }
}

/// The lenient serde re-mint: an over-ceiling value decodes to the
/// default (module docs; the `TryFrom` shape is serde's contract).
#[allow(clippy::infallible_try_from)]
impl TryFrom<u32> for DueSoonDays {
    type Error = std::convert::Infallible;

    fn try_from(days: u32) -> Result<Self, Self::Error> {
        Ok(Self::new(days).unwrap_or_default())
    }
}

impl From<DueSoonDays> for u32 {
    fn from(days: DueSoonDays) -> Self {
        days.0
    }
}

/// The `[ui] upcoming_days` horizon (0 ≤ days ≤ 3652): zero is legal
/// (the Today view's Upcoming section is disabled), ten years of days
/// is the typo ceiling — the same rule shape as [`DueSoonDays`],
/// minted once here (#1697).
///
/// Hand-rolled A1 newtype; the serde decode is lenient (an over-ceiling
/// value decodes to [`UpcomingDays::default`]) — module docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct UpcomingDays(u32);

/// The horizon mint exceeded the ten-year ceiling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("upcoming horizon must be at most 3652 days")]
pub struct InvalidUpcomingDays;

impl UpcomingDays {
    /// The mint: `days` must be at most 3652 (zero is legal).
    ///
    /// # Errors
    ///
    /// [`InvalidUpcomingDays`] when `days` exceeds the ceiling.
    pub const fn new(days: u32) -> Result<Self, InvalidUpcomingDays> {
        if days > UPCOMING_DAYS_MAX {
            Err(InvalidUpcomingDays)
        } else {
            Ok(Self(days))
        }
    }

    /// The day count (≤ 3652 always).
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// The horizon as a chrono delta (the today-upcoming fold's input
    /// shape). Zero disables the section at the fold, not here.
    #[must_use]
    pub fn horizon(self) -> chrono::TimeDelta {
        chrono::TimeDelta::days(i64::from(self.0))
    }
}

impl Default for UpcomingDays {
    /// Seven days.
    fn default() -> Self {
        Self(DEFAULT_UPCOMING_DAYS)
    }
}

/// The lenient serde re-mint: an over-ceiling value decodes to the
/// default (module docs; the `TryFrom` shape is serde's contract).
#[allow(clippy::infallible_try_from)]
impl TryFrom<u32> for UpcomingDays {
    type Error = std::convert::Infallible;

    fn try_from(days: u32) -> Result<Self, Self::Error> {
        Ok(Self::new(days).unwrap_or_default())
    }
}

impl From<UpcomingDays> for u32 {
    fn from(days: UpcomingDays) -> Self {
        days.0
    }
}

/// One `[ui] review_window_*_days` window length (1 ≤ days ≤ 365):
/// the Review surface's two aggregate windows are one day at the
/// floor (a zero-day window is not a window) and one year at the
/// ceiling (the typo bound) — minted once here (#1698).
///
/// Hand-rolled A1 newtype; the serde decode is lenient (an
/// out-of-range value decodes to [`ReviewWindowDays::default`] — the
/// short window's seven days; the long window's thirty rides the
/// snapshot's own field default, the [`TickSecs`] split-lane
/// precedent) — module docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct ReviewWindowDays(u32);

/// The window mint fell outside `1..=365`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("review window must be 1 to 365 days")]
pub struct InvalidReviewWindowDays;

impl ReviewWindowDays {
    /// The mint: `days` must be in `1..=365`.
    ///
    /// # Errors
    ///
    /// [`InvalidReviewWindowDays`] when `days` is zero or over the
    /// ceiling.
    pub const fn new(days: u32) -> Result<Self, InvalidReviewWindowDays> {
        if days < REVIEW_WINDOW_DAYS_MIN || days > REVIEW_WINDOW_DAYS_MAX {
            Err(InvalidReviewWindowDays)
        } else {
            Ok(Self(days))
        }
    }

    /// The day count (`1..=365` always).
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl Default for ReviewWindowDays {
    /// The short window's seven days (the serde leniency target; the
    /// long window's thirty is minted at the snapshot's default).
    fn default() -> Self {
        Self(DEFAULT_REVIEW_WINDOW_SHORT_DAYS)
    }
}

/// The lenient serde re-mint: an out-of-range value decodes to the
/// default (module docs; the `TryFrom` shape is serde's contract).
#[allow(clippy::infallible_try_from)]
impl TryFrom<u32> for ReviewWindowDays {
    type Error = std::convert::Infallible;

    fn try_from(days: u32) -> Result<Self, Self::Error> {
        Ok(Self::new(days).unwrap_or_default())
    }
}

impl From<ReviewWindowDays> for u32 {
    fn from(days: ReviewWindowDays) -> Self {
        days.0
    }
}

/// The `[reminders] snooze_postpone_mins` span (1 ≤ mins ≤ 10080):
/// how far the keyboard snooze verb pushes one occurrence — one
/// minute at the floor, one week at the ceiling — minted once here
/// (#1698).
///
/// Hand-rolled A1 newtype; the serde decode is lenient (an
/// out-of-range value decodes to [`SnoozeMinutes::default`]) — module
/// docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct SnoozeMinutes(u32);

/// The postpone mint fell outside `1..=10080`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("snooze postpone must be 1 to 10080 minutes")]
pub struct InvalidSnoozeMinutes;

impl SnoozeMinutes {
    /// The mint: `mins` must be in `1..=10080`.
    ///
    /// # Errors
    ///
    /// [`InvalidSnoozeMinutes`] when `mins` is zero or over the
    /// ceiling.
    pub const fn new(mins: u32) -> Result<Self, InvalidSnoozeMinutes> {
        if mins == 0 || mins > SNOOZE_POSTPONE_MINS_MAX {
            Err(InvalidSnoozeMinutes)
        } else {
            Ok(Self(mins))
        }
    }

    /// The minute count (`1..=10080` always).
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// The postpone as a chrono delta (the snooze command's input
    /// shape).
    #[must_use]
    pub fn delta(self) -> chrono::TimeDelta {
        chrono::TimeDelta::minutes(i64::from(self.0))
    }
}

impl Default for SnoozeMinutes {
    /// One hour.
    fn default() -> Self {
        Self(DEFAULT_SNOOZE_POSTPONE_MINS)
    }
}

/// The lenient serde re-mint: an out-of-range value decodes to the
/// default (module docs; the `TryFrom` shape is serde's contract).
#[allow(clippy::infallible_try_from)]
impl TryFrom<u32> for SnoozeMinutes {
    type Error = std::convert::Infallible;

    fn try_from(mins: u32) -> Result<Self, Self::Error> {
        Ok(Self::new(mins).unwrap_or_default())
    }
}

impl From<SnoozeMinutes> for u32 {
    fn from(mins: SnoozeMinutes) -> Self {
        mins.0
    }
}

/// The `[reminders] snooze_spans_mins` ladder (1..=6 entries, each
/// `1..=43200`): the snooze choice flyout's span set, in the user's
/// own order — the presentation renders it verbatim (#1698). Stored
/// in minutes so the wire form stays a plain integer list.
///
/// Hand-rolled A1 newtype; the serde decode is lenient (an empty,
/// oversized, or out-of-range list decodes to
/// [`SnoozeSpans::default`]) — module docs. Not `Copy` (it carries a
/// `Vec`), unlike the scalar settings above.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<u32>", into = "Vec<u32>")]
pub struct SnoozeSpans(Vec<u32>);

/// The span-list mint was empty, over six entries, or carried an
/// out-of-range entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("snooze spans must be 1 to 6 entries of 1 to 43200 minutes")]
pub struct InvalidSnoozeSpans;

impl SnoozeSpans {
    /// The mint: 1..=6 entries, each in `1..=43200`, in the given
    /// order (the ladder's order is the user's intent — never
    /// re-sorted here).
    ///
    /// # Errors
    ///
    /// [`InvalidSnoozeSpans`] when the list is empty, over six
    /// entries, or any entry is zero or over the per-entry ceiling.
    pub fn new(mins: Vec<u32>) -> Result<Self, InvalidSnoozeSpans> {
        if mins.is_empty()
            || mins.len() > SNOOZE_SPANS_MAX_LEN
            || mins.iter().any(|m| *m == 0 || *m > SNOOZE_SPANS_ENTRY_MAX)
        {
            Err(InvalidSnoozeSpans)
        } else {
            Ok(Self(mins))
        }
    }

    /// The minute list (minted always).
    #[must_use]
    pub fn get(&self) -> &[u32] {
        &self.0
    }

    /// The ladder as chrono deltas, in the same order (the flyout's
    /// `snooze_span`-shaped input).
    #[must_use]
    pub fn deltas(&self) -> Vec<chrono::TimeDelta> {
        self.0
            .iter()
            .map(|m| chrono::TimeDelta::minutes(i64::from(*m)))
            .collect()
    }
}

impl Default for SnoozeSpans {
    /// One hour, four hours, one day, three days (the retired
    /// presentation constant's ladder).
    fn default() -> Self {
        Self(DEFAULT_SNOOZE_SPANS_MINS.to_vec())
    }
}

/// The lenient serde re-mint: any invalid list decodes to the default
/// (module docs; the `TryFrom` shape is serde's contract).
#[allow(clippy::infallible_try_from)]
impl TryFrom<Vec<u32>> for SnoozeSpans {
    type Error = std::convert::Infallible;

    fn try_from(mins: Vec<u32>) -> Result<Self, Self::Error> {
        Ok(Self::new(mins).unwrap_or_default())
    }
}

impl From<SnoozeSpans> for Vec<u32> {
    fn from(mins: SnoozeSpans) -> Self {
        mins.0
    }
}

/// The `[reminders] alarm_window_snooze_mins` span (1 ≤ mins ≤ 1440):
/// how far the alarm window's Snooze verb pushes one fired occurrence
/// — one minute at the floor, one day at the ceiling — minted once
/// here (#1698).
///
/// Hand-rolled A1 newtype; the serde decode is lenient (an
/// out-of-range value decodes to [`AlarmSnoozeMinutes::default`]) —
/// module docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct AlarmSnoozeMinutes(u32);

/// The alarm-window mint fell outside `1..=1440`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("alarm window snooze must be 1 to 1440 minutes")]
pub struct InvalidAlarmSnoozeMinutes;

impl AlarmSnoozeMinutes {
    /// The mint: `mins` must be in `1..=1440`.
    ///
    /// # Errors
    ///
    /// [`InvalidAlarmSnoozeMinutes`] when `mins` is zero or over the
    /// ceiling.
    pub const fn new(mins: u32) -> Result<Self, InvalidAlarmSnoozeMinutes> {
        if mins == 0 || mins > ALARM_WINDOW_SNOOZE_MINS_MAX {
            Err(InvalidAlarmSnoozeMinutes)
        } else {
            Ok(Self(mins))
        }
    }

    /// The minute count (`1..=1440` always).
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// The postpone as a chrono delta (the alarm command's input
    /// shape).
    #[must_use]
    pub fn delta(self) -> chrono::TimeDelta {
        chrono::TimeDelta::minutes(i64::from(self.0))
    }
}

impl Default for AlarmSnoozeMinutes {
    /// Ten minutes (the retired presentation constant's span).
    fn default() -> Self {
        Self(DEFAULT_ALARM_WINDOW_SNOOZE_MINS)
    }
}

/// The lenient serde re-mint: an out-of-range value decodes to the
/// default (module docs; the `TryFrom` shape is serde's contract).
#[allow(clippy::infallible_try_from)]
impl TryFrom<u32> for AlarmSnoozeMinutes {
    type Error = std::convert::Infallible;

    fn try_from(mins: u32) -> Result<Self, Self::Error> {
        Ok(Self::new(mins).unwrap_or_default())
    }
}

impl From<AlarmSnoozeMinutes> for u32 {
    fn from(mins: AlarmSnoozeMinutes) -> Self {
        mins.0
    }
}

/// The `[ui] timer_preset_mins` ladder (1..=6 entries, each
/// `1..=1440`): the timer setter's quick-preset buttons, in the
/// user's own order — the setter renders it verbatim (#1698). Stored
/// in minutes so the wire form stays a plain integer list.
///
/// Hand-rolled A1 newtype; the serde decode is lenient (an empty,
/// oversized, or out-of-range list decodes to
/// [`TimerPresets::default`]) — module docs. Not `Copy` (it carries a
/// `Vec`), unlike the scalar settings above.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<u32>", into = "Vec<u32>")]
pub struct TimerPresets(Vec<u32>);

/// The preset-list mint was empty, over six entries, or carried an
/// out-of-range entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("timer presets must be 1 to 6 entries of 1 to 1440 minutes")]
pub struct InvalidTimerPresets;

impl TimerPresets {
    /// The mint: 1..=6 entries, each in `1..=1440`, in the given
    /// order (the ladder's order is the user's intent — never
    /// re-sorted here).
    ///
    /// # Errors
    ///
    /// [`InvalidTimerPresets`] when the list is empty, over six
    /// entries, or any entry is zero or over the per-entry ceiling.
    pub fn new(mins: Vec<u32>) -> Result<Self, InvalidTimerPresets> {
        if mins.is_empty()
            || mins.len() > TIMER_PRESETS_MAX_LEN
            || mins.iter().any(|m| *m == 0 || *m > TIMER_PRESETS_ENTRY_MAX)
        {
            Err(InvalidTimerPresets)
        } else {
            Ok(Self(mins))
        }
    }

    /// The minute list (minted always).
    #[must_use]
    pub fn get(&self) -> &[u32] {
        &self.0
    }
}

impl Default for TimerPresets {
    /// One, five, ten, twenty-five minutes, one hour (the D33 pinned
    /// ladder).
    fn default() -> Self {
        Self(DEFAULT_TIMER_PRESET_MINS.to_vec())
    }
}

/// The lenient serde re-mint: any invalid list decodes to the default
/// (module docs; the `TryFrom` shape is serde's contract).
#[allow(clippy::infallible_try_from)]
impl TryFrom<Vec<u32>> for TimerPresets {
    type Error = std::convert::Infallible;

    fn try_from(mins: Vec<u32>) -> Result<Self, Self::Error> {
        Ok(Self::new(mins).unwrap_or_default())
    }
}

impl From<TimerPresets> for Vec<u32> {
    fn from(mins: TimerPresets) -> Self {
        mins.0
    }
}

/// The `[reminders] sink` choice, mirrored into the domain so the
/// snapshot carries it typed (the app's `SinkChoice` and the UI lane's
/// `ReminderSink` map onto it at their boundaries).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReminderSinkChoice {
    /// Resolve by run mode at boot.
    #[default]
    Auto,
    /// The log trail.
    Log,
    /// Desktop toasts.
    Desktop,
}

/// The live settings projection the engine owns (module docs).
///
/// The type carries **no cross-field invariant**: `backoff_initial_secs
/// ≤ backoff_max_secs` is enforced where it lives today — the config's
/// `validate()` ladder and the overlay's prove gate refuse an ordering
/// violation before any mint. `focus` is `None` while the `[focus]`
/// section is disabled (the `focus_config()` precedent); the
/// `focus_enabled` flag is carried separately so the consumers can
/// distinguish the runtime's parked posture from the timing data —
/// every knob in this snapshot applies live (the boot arcs consult
/// the published snapshot per event; ruling 66a, #1768).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
// One bool per independent config knob (the UI lane's
// `SettingsSnapshot` precedent): grouping them would invent couplings
// the config does not have.
#[allow(clippy::struct_excessive_bools)]
pub struct SettingsSnapshot {
    /// `[preferences] day_start_time`, already typed.
    pub day_start_time: chrono::NaiveTime,
    /// `[reminders] enabled`.
    pub reminders_enabled: bool,
    /// `[reminders] tick_secs`.
    pub tick_secs: TickSecs,
    /// `[reminders] default_before` in the domain's sign convention
    /// (≤ 0, "added to duedate").
    pub reminder_before: ReminderOffset,
    /// `[reminders] sink`.
    pub reminder_sink: ReminderSinkChoice,
    /// `[sync] poll_interval_secs`.
    pub poll_interval_secs: TickSecs,
    /// `[sync] backoff_initial_secs`.
    pub backoff_initial_secs: TickSecs,
    /// `[sync] backoff_max_secs`.
    pub backoff_max_secs: TickSecs,
    /// `[files_sync] poll_secs` — this actor's override over
    /// `[sync] poll_interval_secs` (the boot mint's `unwrap_or` rule,
    /// carried live so boot and live reads share one cadence rule:
    /// `files_sync_poll_secs.unwrap_or(poll_interval_secs)`). `None`
    /// means "no override — fall back to the `[sync]` cadence".
    pub files_sync_poll_secs: Option<TickSecs>,
    /// `[ui] due_soon_days`.
    pub due_soon_days: DueSoonDays,
    /// `[ui] upcoming_days` (#1697).
    pub upcoming_days: UpcomingDays,
    /// `[ui] review_window_short_days` (#1698).
    pub review_window_short_days: ReviewWindowDays,
    /// `[ui] review_window_long_days` (#1698).
    pub review_window_long_days: ReviewWindowDays,
    /// `[reminders] snooze_postpone_mins` (#1698).
    pub snooze_postpone_mins: SnoozeMinutes,
    /// `[reminders] snooze_spans_mins` (#1698).
    pub snooze_spans_mins: SnoozeSpans,
    /// `[reminders] alarm_window_snooze_mins` (#1698).
    pub alarm_window_snooze_mins: AlarmSnoozeMinutes,
    /// `[ui] timer_preset_mins` (#1698).
    pub timer_preset_mins: TimerPresets,
    /// `[focus] enabled`.
    pub focus_enabled: bool,
    /// The minted `[focus]` timings; `None` while the section is off.
    #[serde(with = "focus_timing_serde")]
    pub focus: Option<FocusTiming>,
    /// `[focus] chain`.
    pub focus_chain: bool,
    /// `[focus] notify`.
    pub focus_notify: bool,
    /// The per-key roaming merge posture over the roam set (the #701
    /// consumption fold), total over [`ROAMING_SETTING_NAMES`] when a
    /// merge pass minted the snapshot. Empty on a config-only mint —
    /// the serde lane skips it so that wire form stays byte-stable
    /// with the pre-merge shape; the snapshot is memory-only (never
    /// persisted), so the map rides the wholesale `UpdateSettings`
    /// apply like every other field.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub roaming_postures: std::collections::BTreeMap<String, RoamingPosture>,
}

impl Default for SettingsSnapshot {
    /// The test-policy snapshot (the retired `ReminderEngineConfig::
    /// disabled()` precedent): reminders **off** so a fixture-built
    /// engine performs zero timer work, every cadence at its production
    /// default, midnight day start, focus off. The production boot
    /// never uses it — the app mints from the validated config.
    fn default() -> Self {
        Self {
            day_start_time: chrono::NaiveTime::MIN,
            reminders_enabled: false,
            // The reminder lane's own default (1 s), minted explicitly —
            // `TickSecs::default` is the sync lane's 30 s.
            tick_secs: TickSecs(DEFAULT_TICK_SECS),
            reminder_before: ReminderOffset::at_due(),
            reminder_sink: ReminderSinkChoice::Auto,
            poll_interval_secs: TickSecs::default(),
            backoff_initial_secs: TickSecs(DEFAULT_BACKOFF_INITIAL_SECS),
            backoff_max_secs: TickSecs(DEFAULT_BACKOFF_MAX_SECS),
            files_sync_poll_secs: None,
            due_soon_days: DueSoonDays::default(),
            upcoming_days: UpcomingDays::default(),
            review_window_short_days: ReviewWindowDays::default(),
            review_window_long_days: ReviewWindowDays::new(DEFAULT_REVIEW_WINDOW_LONG_DAYS)
                .expect("the long window default is in range"),
            snooze_postpone_mins: SnoozeMinutes::default(),
            snooze_spans_mins: SnoozeSpans::default(),
            alarm_window_snooze_mins: AlarmSnoozeMinutes::default(),
            timer_preset_mins: TimerPresets::default(),
            focus_enabled: false,
            focus: None,
            focus_chain: false,
            focus_notify: false,
            roaming_postures: std::collections::BTreeMap::new(),
        }
    }
}

impl SettingsSnapshot {
    /// The implicit-reminder defaults the planner and the firing
    /// evaluator take.
    #[must_use]
    pub const fn reminder_defaults(&self) -> ReminderDefaults {
        ReminderDefaults {
            default_before: self.reminder_before,
        }
    }

    /// The day calendar for one device: the live day-start time paired
    /// with the boot-fixed UTC offset (the `resolve_day_start`
    /// convention — the offset is device-boot state, never a setting).
    #[must_use]
    pub const fn day_calendar(&self, offset: chrono::FixedOffset) -> DayCalendar {
        DayCalendar {
            day_start_time: self.day_start_time,
            offset,
        }
    }

    /// The focus timing a running runtime honors: `Some` only while
    /// the mode is enabled *and* the timings are minted — a live
    /// disable parks the runtime even though the timings still exist.
    #[must_use]
    pub fn live_focus(&self) -> Option<FocusTiming> {
        if self.focus_enabled { self.focus } else { None }
    }
}

/// The `settings` wire section's roaming subset (DR-9 D-BF3): the
/// user-preference settings that sync across devices, classified
/// against the D5 notes — a roamer is **user intent** (identical on a
/// kiosk and a desktop); machine facts (cadence tuning, notification
/// capability, display hardware, paths, secrets) stay device-local.
/// The classification is pinned as data by
/// `roaming_setting_names_is_exactly_the_classified_list` — adding a
/// roamer means extending this list (the pin fails first); a machine-
/// or secret-adjacent key can never enter silently.
pub const ROAMING_SETTING_NAMES: &[&str] = &[
    "day_start_time",
    "reminders_enabled",
    "reminder_before",
    "due_soon_days",
    "upcoming_days",
    "review_window_short_days",
    "review_window_long_days",
    "snooze_postpone_mins",
    "snooze_spans_mins",
    "alarm_window_snooze_mins",
    "timer_preset_mins",
    "focus_enabled",
    "focus_timing",
    "focus_chain",
    "focus_notify",
];

/// The typed value of one roaming setting (the variants above, each
/// carrying its validated domain type). The serde lane rides each
/// value's own serde; a decode that fails a mint fails the row (the
/// wire codec's fail-closed `BadBody`, never a silent default) —
/// except the lenient-serde settings (`DueSoonDays`, the #1698
/// family, `FocusTiming`), whose *documented* lenient serde this lane
/// deliberately reuses. Not `Copy`: the two ladder settings carry a
/// `Vec` (`SnoozeSpans`, `TimerPresets`), so the enum moves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoamingSettingValue {
    /// `[preferences] day_start_time`.
    DayStartTime(chrono::NaiveTime),
    /// `[reminders] enabled`.
    RemindersEnabled(bool),
    /// `[reminders] default_before` (the domain sign convention).
    ReminderBefore(ReminderOffset),
    /// `[ui] due_soon_days`.
    DueSoonDays(DueSoonDays),
    /// `[ui] upcoming_days` (#1697).
    UpcomingDays(UpcomingDays),
    /// `[ui] review_window_short_days` (#1698).
    ReviewWindowShortDays(ReviewWindowDays),
    /// `[ui] review_window_long_days` (#1698).
    ReviewWindowLongDays(ReviewWindowDays),
    /// `[reminders] snooze_postpone_mins` (#1698).
    SnoozePostponeMins(SnoozeMinutes),
    /// `[reminders] snooze_spans_mins` (#1698).
    SnoozeSpansMins(SnoozeSpans),
    /// `[reminders] alarm_window_snooze_mins` (#1698).
    AlarmWindowSnoozeMins(AlarmSnoozeMinutes),
    /// `[ui] timer_preset_mins` (#1698).
    TimerPresetMins(TimerPresets),
    /// `[focus] enabled`.
    FocusEnabled(bool),
    /// `[focus]` timings (`None` while disabled/unminted — the
    /// snapshot's own serde lane).
    FocusTiming(Option<FocusTiming>),
    /// `[focus] chain`.
    FocusChain(bool),
    /// `[focus] notify`.
    FocusNotify(bool),
}

impl RoamingSettingValue {
    /// The stable wire/storage key of this setting — one arm per
    /// variant, and the strings are exactly
    /// [`ROAMING_SETTING_NAMES`] (the data pin holds them together).
    #[must_use]
    pub const fn key_name(&self) -> &'static str {
        match self {
            Self::DayStartTime(_) => "day_start_time",
            Self::RemindersEnabled(_) => "reminders_enabled",
            Self::ReminderBefore(_) => "reminder_before",
            Self::DueSoonDays(_) => "due_soon_days",
            Self::UpcomingDays(_) => "upcoming_days",
            Self::ReviewWindowShortDays(_) => "review_window_short_days",
            Self::ReviewWindowLongDays(_) => "review_window_long_days",
            Self::SnoozePostponeMins(_) => "snooze_postpone_mins",
            Self::SnoozeSpansMins(_) => "snooze_spans_mins",
            Self::AlarmWindowSnoozeMins(_) => "alarm_window_snooze_mins",
            Self::TimerPresetMins(_) => "timer_preset_mins",
            Self::FocusEnabled(_) => "focus_enabled",
            Self::FocusTiming(_) => "focus_timing",
            Self::FocusChain(_) => "focus_chain",
            Self::FocusNotify(_) => "focus_notify",
        }
    }

    /// Mints a value from its key name and its serde body. The fallible
    /// constructor at the settings-section trust boundary: an unknown
    /// name (a future build's roamer) or a shape that fails the value's
    /// own decode is `None` — the wire codec rejects the row, never
    /// invents a default.
    #[must_use]
    pub fn decode(name: &str, body: &serde_json::Value) -> Option<Self> {
        if !ROAMING_SETTING_NAMES.contains(&name) {
            return None;
        }
        // The enum is externally tagged: the variant (and so the key
        // name it mints) rides the body — the name argument only gates
        // the roam-set membership, never a second mapping to keep in
        // sync.
        serde_json::from_value::<Self>(body.clone()).ok()
    }
}

/// One roaming row: the typed value and its per-key write clock (the
/// section recipe — every row is clocked, LWW per key). Not `Copy`
/// (the value enum carries the `Vec` ladders).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoamingSettingRow {
    /// The setting's value.
    pub value: RoamingSettingValue,
    /// The row's write clock (the wire row's `clock`).
    pub clock: chrono::DateTime<chrono::Utc>,
}

/// The roaming settings home: rows keyed by
/// [`RoamingSettingValue::key_name`]. Persisted like any synced home
/// (one row per key); the *snapshot* (`SettingsSnapshot`) stays the
/// app lane's wholesale value — consumption wiring is future work.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoamingSettings(pub std::collections::BTreeMap<String, RoamingSettingRow>);

/// What one [`import_settings`] pass did (the [`crate::reflection::
/// ReflectionImport`] shape): the persistence batch (every action is
/// `UpsertRoamingSetting`) and the per-row verdict counts.
#[derive(Debug, Default, PartialEq)]
pub struct SettingsImport {
    /// `UpsertRoamingSetting` per applied row, in input order.
    pub actions: Vec<crate::persistence::PersistenceAction>,
    /// Rows that changed the home.
    pub applied: usize,
    /// Rows the clock guard declined (older than local) or that were
    /// identical to the local row already (the idempotence skip).
    pub skipped_stale: usize,
}

/// Folds imported settings rows into the roaming home — the
/// [`crate::reflection::import_reflections`] shape verbatim: per key
/// the clock guard is `>=` (ties go to the imported row — the fold
/// winner adoption argument, unchanged), and an identical row is the
/// idempotence skip. Pure over `state` otherwise; reads no clock.
pub fn import_settings(
    state: &mut RoamingSettings,
    rows: &[crate::messages::ImportedSetting],
) -> SettingsImport {
    let mut report = SettingsImport::default();
    for row in rows {
        let name = row.value.key_name().to_owned();
        let adopt = match state.0.get(&name) {
            None => true,
            Some(local) => row.clock >= local.clock && row.value != local.value,
        };
        if adopt {
            let setting = RoamingSettingRow {
                value: row.value.clone(),
                clock: row.clock,
            };
            report
                .actions
                .push(crate::persistence::PersistenceAction::UpsertRoamingSetting(
                    name.clone(),
                    setting.clone(),
                ));
            state.0.insert(name, setting);
            report.applied += 1;
        } else {
            report.skipped_stale += 1;
        }
    }
    report
}

/// The per-key roaming merge posture (the #701 consumption fold's
/// typed outcome, US-4): an enum end to end — the UI folds it into a
/// badge, never label text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoamingPosture {
    /// No roaming row for the key: the config layer runs, unchanged
    /// (explicitly set or defaulted — the config layer owns the key
    /// either way).
    LocalOnly,
    /// No explicit config-layer value and a roaming row exists: the
    /// roaming value fills the key (the fleet-fill path, US-1).
    RoamingOnly,
    /// An explicit config-layer value AND a roaming row: the config
    /// value runs (device-authoritative — the freshly stamped local
    /// publish is by construction the newest write, so a local edit
    /// made the home match; `differs` stays false until a fleet edit
    /// lands). `differs` is the config/roaming divergence the
    /// divergence UI surfaces; *Adopt* takes the fleet value by
    /// dropping the local override (US-3/US-4/US-5).
    BothPresent {
        /// `true` when the fleet row's value differs from the running
        /// config value.
        differs: bool,
    },
}

/// Writes one roam-set value onto the snapshot fields it owns — the
/// one mapping between the wire variant set and the snapshot's field
/// set (the bijection test pins the two vocabularies together; the
/// merge is the only writer of this mapping).
fn apply_roaming_value(snapshot: &mut SettingsSnapshot, value: &RoamingSettingValue) {
    match value {
        RoamingSettingValue::DayStartTime(time) => snapshot.day_start_time = *time,
        RoamingSettingValue::RemindersEnabled(enabled) => snapshot.reminders_enabled = *enabled,
        RoamingSettingValue::ReminderBefore(before) => snapshot.reminder_before = *before,
        RoamingSettingValue::DueSoonDays(days) => snapshot.due_soon_days = *days,
        RoamingSettingValue::UpcomingDays(days) => snapshot.upcoming_days = *days,
        RoamingSettingValue::ReviewWindowShortDays(days) => {
            snapshot.review_window_short_days = *days;
        }
        RoamingSettingValue::ReviewWindowLongDays(days) => snapshot.review_window_long_days = *days,
        RoamingSettingValue::SnoozePostponeMins(mins) => snapshot.snooze_postpone_mins = *mins,
        RoamingSettingValue::SnoozeSpansMins(spans) => snapshot.snooze_spans_mins = spans.clone(),
        RoamingSettingValue::AlarmWindowSnoozeMins(mins) => {
            snapshot.alarm_window_snooze_mins = *mins;
        }
        RoamingSettingValue::TimerPresetMins(presets) => {
            snapshot.timer_preset_mins = presets.clone();
        }
        RoamingSettingValue::FocusEnabled(enabled) => snapshot.focus_enabled = *enabled,
        RoamingSettingValue::FocusTiming(timing) => snapshot.focus = *timing,
        RoamingSettingValue::FocusChain(chain) => snapshot.focus_chain = *chain,
        RoamingSettingValue::FocusNotify(notify) => snapshot.focus_notify = *notify,
    }
}

/// Folds the roaming home over the config-minted base snapshot (the
/// #701 merge, US-1/US-2/US-3): per roam-set key the explicit
/// toml-layer value is device-authoritative (it runs whether or not a
/// row exists), an unset key fills from the home, and an env-locked
/// key keeps the base value above the merge (the env layer still
/// overrides the effective run; the posture folds beneath it, US-3
/// AC-2). Pure: no clock, no I/O, no async. The postures ride the
/// returned snapshot's `roaming_postures` map, total over
/// [`ROAMING_SETTING_NAMES`].
///
/// The caller supplies the inputs at its own trust boundary: the
/// explicit map holds only values that minted through the typed enum
/// (a row or file value that failed its mint never enters — the fold
/// never invents a value, US-1 AC-2), and `env_locked` carries roam-set
/// key names derived from the config layer's env-override diff.
#[must_use]
pub fn merge_roaming_settings(
    base: &SettingsSnapshot,
    explicit: &std::collections::BTreeMap<String, RoamingSettingValue>,
    home: &RoamingSettings,
    env_locked: &std::collections::BTreeSet<String>,
) -> SettingsSnapshot {
    let mut merged = base.clone();
    merged.roaming_postures.clear();
    for name in ROAMING_SETTING_NAMES {
        let row = home.0.get(*name);
        let set = explicit.get(*name);
        let posture = match (set, row) {
            (Some(value), Some(row)) => RoamingPosture::BothPresent {
                differs: *value != row.value,
            },
            (Some(_) | None, None) => RoamingPosture::LocalOnly,
            (None, Some(_)) => RoamingPosture::RoamingOnly,
        };
        merged.roaming_postures.insert((*name).to_owned(), posture);
        // The effective value: env wins above the merge; the explicit
        // value is device-authoritative; an unset key fills from the
        // home; otherwise the base (config-minted) value stands.
        if env_locked.contains(*name) {
            continue;
        }
        match (set, row) {
            (Some(value), _) => apply_roaming_value(&mut merged, value),
            (None, Some(row)) => apply_roaming_value(&mut merged, &row.value),
            (None, None) => {}
        }
    }
    merged
}

/// The `Option<FocusTiming>` serde lane: the four validated numbers as
/// a plain struct on the wire (the same [`crate::focus::
/// FocusTimingWire`] grammar the strict lane rides); a decode that
/// fails the [`FocusTiming::try_new`] mint is lenient (→ `None`, the
/// disabled shape) — module docs.
mod focus_timing_serde {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::focus::{FocusTiming, FocusTimingWire};

    // serde's `with` passes `&Option<T>`; the ref_option lint's
    // `Option<&T>` shape is not available at this boundary.
    #[allow(clippy::ref_option)]
    pub(super) fn serialize<S: Serializer>(
        timing: &Option<FocusTiming>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        timing
            .as_ref()
            .map(FocusTimingWire::of)
            .serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<FocusTiming>, D::Error> {
        let wire = Option::<FocusTimingWire>::deserialize(deserializer)?;
        Ok(wire.and_then(|w| {
            FocusTiming::try_new(
                chrono::TimeDelta::seconds(w.work_secs),
                chrono::TimeDelta::seconds(w.respite_secs),
                chrono::TimeDelta::seconds(w.long_break_secs),
                w.long_break_every,
            )
            .ok()
        }))
    }
}

#[test]
fn probe_decode() {
    let v = RoamingSettingValue::DayStartTime(chrono::NaiveTime::from_hms_opt(5, 30, 0).unwrap());
    let raw = serde_json::to_value(v).unwrap();
    eprintln!("raw = {raw}");
    eprintln!(
        "decode = {:?}",
        crate::settings::RoamingSettingValue::decode("day_start_time", &raw)
    );
    let direct: Result<RoamingSettingValue, _> = serde_json::from_value(raw.clone());
    eprintln!("direct = {direct:?}");
    let time: Result<chrono::NaiveTime, _> = serde_json::from_value(raw["DayStartTime"].clone());
    eprintln!("time = {time:?}");
}

#[cfg(test)]
mod roaming_tests {
    use super::*;
    use crate::messages::ImportedSetting;
    use crate::persistence::{PersistenceAction, apply_actions};

    fn ts(secs: i64) -> chrono::DateTime<chrono::Utc> {
        use chrono::TimeZone;
        chrono::Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn imported(value: RoamingSettingValue, clock_secs: i64) -> ImportedSetting {
        ImportedSetting {
            value,
            clock: ts(clock_secs),
        }
    }

    /// THE PIN (dispatch hard rule): the roam-set is data — the exact
    /// classified list, name by name. The negative legs name the
    /// notorious machine/secret families so their absence is asserted,
    /// never implied by the count.
    #[test]
    fn roaming_setting_names_is_exactly_the_classified_list() {
        assert_eq!(
            ROAMING_SETTING_NAMES,
            &[
                "day_start_time",
                "reminders_enabled",
                "reminder_before",
                "due_soon_days",
                "upcoming_days",
                "review_window_short_days",
                "review_window_long_days",
                "snooze_postpone_mins",
                "snooze_spans_mins",
                "alarm_window_snooze_mins",
                "timer_preset_mins",
                "focus_enabled",
                "focus_timing",
                "focus_chain",
                "focus_notify",
            ]
        );
        // Machine cadence / capability / hardware / secret families:
        // none of these may ever enter the roam-set (each roams only
        // by consciously extending the list — this pin fails first).
        for banned in [
            "tick_secs",
            "poll_interval_secs",
            "backoff_initial_secs",
            "backoff_max_secs",
            "reminder_sink",
            "scale",
            "window_geometry",
            "stack_widths",
            "data_dir",
            "db_path",
            "server_url",
            "account",
            "password",
            "token",
            "secret",
            "keyring",
            "locale",
        ] {
            assert!(
                !ROAMING_SETTING_NAMES.contains(&banned),
                "{banned} must never roam"
            );
        }
    }

    /// Every variant names a key in the pinned list, and every pinned
    /// name is some variant's key — the list and the enum cannot drift.
    #[test]
    fn key_names_and_the_pinned_list_are_a_bijection() {
        let samples = [
            RoamingSettingValue::DayStartTime(chrono::NaiveTime::from_hms_opt(5, 0, 0).unwrap()),
            RoamingSettingValue::RemindersEnabled(true),
            RoamingSettingValue::ReminderBefore(ReminderOffset::at_due()),
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(2).unwrap()),
            RoamingSettingValue::UpcomingDays(UpcomingDays::new(14).unwrap()),
            RoamingSettingValue::ReviewWindowShortDays(ReviewWindowDays::new(7).unwrap()),
            RoamingSettingValue::ReviewWindowLongDays(ReviewWindowDays::new(30).unwrap()),
            RoamingSettingValue::SnoozePostponeMins(SnoozeMinutes::new(60).unwrap()),
            RoamingSettingValue::SnoozeSpansMins(SnoozeSpans::new(vec![60, 1440]).unwrap()),
            RoamingSettingValue::AlarmWindowSnoozeMins(AlarmSnoozeMinutes::new(10).unwrap()),
            RoamingSettingValue::TimerPresetMins(TimerPresets::new(vec![1, 5, 10]).unwrap()),
            RoamingSettingValue::FocusEnabled(true),
            RoamingSettingValue::FocusTiming(None),
            RoamingSettingValue::FocusChain(true),
            RoamingSettingValue::FocusNotify(true),
        ];
        let mut names: Vec<&str> = samples.iter().map(RoamingSettingValue::key_name).collect();
        names.sort_unstable();
        let mut pinned = ROAMING_SETTING_NAMES.to_vec();
        pinned.sort_unstable();
        assert_eq!(names, pinned);
    }

    /// A future build's unknown key fails the mint: `None`, never a
    /// default (the codec rejects the row; the wire relays it).
    #[test]
    fn an_unknown_key_fails_the_mint() {
        assert_eq!(
            RoamingSettingValue::decode("focus_ambient", &serde_json::json!(true)),
            None
        );
    }

    /// A value that fails its own mint fails the decode (fail-closed).
    #[test]
    fn an_unmintable_value_fails_the_decode() {
        assert_eq!(
            RoamingSettingValue::decode("day_start_time", &serde_json::json!("not-a-time")),
            None
        );
    }

    /// The accept face of the same gate: a name on the roam set decodes
    /// the body's own tagged shape; a name off it is a typed rejection
    /// even when the body itself would decode (the name gates roam-set
    /// membership, never a second mapping — and the body alone must not
    /// invent a row).
    #[test]
    fn a_roam_set_name_decodes_its_body_an_off_roam_set_name_is_rejected() {
        let value =
            RoamingSettingValue::DayStartTime(chrono::NaiveTime::from_hms_opt(5, 30, 0).unwrap());
        let raw = serde_json::to_value(value).unwrap();
        assert_eq!(
            RoamingSettingValue::decode("day_start_time", &raw),
            Some(RoamingSettingValue::DayStartTime(
                chrono::NaiveTime::from_hms_opt(5, 30, 0).unwrap()
            )),
            "a roam-set name decodes its own tagged body"
        );
        assert_eq!(
            RoamingSettingValue::decode("not_a_setting", &raw),
            None,
            "an off-roam-set name is rejected even with a decodable body"
        );
    }

    #[test]
    fn a_fresh_row_inserts_and_emits_its_action() {
        let mut home = RoamingSettings::default();
        let row = imported(RoamingSettingValue::RemindersEnabled(true), 1_800_000_000);
        let report = import_settings(&mut home, std::slice::from_ref(&row));
        assert_eq!(report.applied, 1);
        assert_eq!(report.skipped_stale, 0);
        assert_eq!(
            home.0["reminders_enabled"].value,
            RoamingSettingValue::RemindersEnabled(true)
        );
        assert_eq!(report.actions.len(), 1);
        let PersistenceAction::UpsertRoamingSetting(name, setting) = &report.actions[0] else {
            panic!("the import emits the upsert action");
        };
        assert_eq!(name, "reminders_enabled");
        assert_eq!(setting.value, RoamingSettingValue::RemindersEnabled(true));
        assert_eq!(setting.clock, row.clock);
    }

    /// The clock guard is `>=` — ties go to the imported row (the
    /// fold-winner adoption rule); an older row is skipped.
    #[test]
    fn newer_and_tied_rows_adopt_older_rows_skip() {
        let mut home = RoamingSettings::default();
        let first = imported(RoamingSettingValue::FocusEnabled(false), 1_000);
        let newer = imported(RoamingSettingValue::FocusEnabled(true), 2_000);
        let older = imported(RoamingSettingValue::FocusEnabled(false), 500);
        let tied_other = imported(RoamingSettingValue::FocusNotify(true), 2_000);
        let report = import_settings(&mut home, &[first, newer, older, tied_other]);
        assert_eq!(report.applied, 3);
        assert_eq!(report.skipped_stale, 1);
        assert_eq!(
            home.0["focus_enabled"].value,
            RoamingSettingValue::FocusEnabled(true)
        );
        assert_eq!(home.0["focus_enabled"].clock, ts(2_000));
        assert!(home.0.contains_key("focus_notify"));
    }

    /// An identical row (same value, same clock) is the idempotence
    /// skip: a replayed report is a full no-op.
    #[test]
    fn an_identical_row_is_the_idempotence_skip() {
        let mut home = RoamingSettings::default();
        let row = imported(
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(3).unwrap()),
            42,
        );
        import_settings(&mut home, std::slice::from_ref(&row));
        let report = import_settings(&mut home, &[row]);
        assert_eq!(report.applied, 0);
        assert_eq!(report.skipped_stale, 1);
        assert_eq!(report.actions, Vec::new());
    }

    /// The actions replay to exactly the folded home (the
    /// actions-mirror-state law, through `apply_actions` itself).
    #[test]
    fn the_emitted_batch_replays_to_the_folded_home() {
        let mut home = RoamingSettings::default();
        let rows = [
            imported(RoamingSettingValue::RemindersEnabled(true), 10),
            imported(RoamingSettingValue::FocusChain(true), 20),
        ];
        let folded = import_settings(&mut home, &rows);
        let mut state = crate::persistence::PersistedState::default();
        apply_actions(&mut state, &folded.actions);
        assert_eq!(state.roaming, home);
    }

    /// The publish-side LWW laws (US-7/S3, the landed fold in the
    /// publish vocabulary): a concurrent fleet edit with a later clock
    /// wins the key everywhere, the older write is skipped stale, and
    /// a tie goes to the imported row — so convergence is
    /// order-independent no matter which device folds first. The
    /// landed LWW laws, unchanged (the accepted plan pins them); this
    /// test is the regression pin beside the merge fold this chunk
    /// adds.
    #[test]
    fn us7_s3_concurrent_fleet_edit_fresher_clock_wins_stale_skipped() {
        let mut home = RoamingSettings::default();
        // The device's last local publish established the key.
        let local = imported(
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(3).unwrap()),
            1_000,
        );
        assert_eq!(import_settings(&mut home, &[local]).applied, 1);
        // A concurrent fleet edit with a later clock wins.
        let fleet = imported(
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(9).unwrap()),
            2_000,
        );
        let report = import_settings(&mut home, std::slice::from_ref(&fleet));
        assert_eq!(report.applied, 1, "the fresher fleet edit wins");
        assert_eq!(
            home.0["due_soon_days"],
            RoamingSettingRow {
                value: RoamingSettingValue::DueSoonDays(DueSoonDays::new(9).unwrap()),
                clock: ts(2_000),
            }
        );
        // The same key's older local write, replayed from the other
        // direction, is the stale skip.
        let stale = imported(
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(3).unwrap()),
            1_000,
        );
        let report = import_settings(&mut home, std::slice::from_ref(&stale));
        assert_eq!(report.applied, 0, "the older write is skipped stale");
        assert_eq!(report.skipped_stale, 1);
        assert_eq!(
            home.0["due_soon_days"].clock,
            ts(2_000),
            "the newer clock stands"
        );
        // An equal-clock different value ties to the import (the fold
        // winner adoption rule, unchanged).
        let tied = imported(
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(6).unwrap()),
            2_000,
        );
        let report = import_settings(&mut home, std::slice::from_ref(&tied));
        assert_eq!(report.applied, 1, "the tie goes to the imported row");
        assert_eq!(
            home.0["due_soon_days"].value,
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(6).unwrap())
        );
    }

    /// The merge fold's truth table (US-1's shape at the fold layer):
    /// an explicit toml-layer value is device-authoritative (it runs
    /// with or without a row), an unset key fills from the home
    /// (roaming-only), a key with neither keeps its base value
    /// (local-only), and every posture is the typed enum.
    #[test]
    fn merge_fold_fills_unset_keys_and_folds_postures() {
        let base = SettingsSnapshot::default();
        let explicit: std::collections::BTreeMap<String, RoamingSettingValue> = [(
            "due_soon_days".to_owned(),
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(4).unwrap()),
        )]
        .into();
        let mut home = RoamingSettings::default();
        home.0.insert(
            "due_soon_days".to_owned(),
            RoamingSettingRow {
                value: RoamingSettingValue::DueSoonDays(DueSoonDays::new(7).unwrap()),
                clock: ts(1_000),
            },
        );
        home.0.insert(
            "day_start_time".to_owned(),
            RoamingSettingRow {
                value: RoamingSettingValue::DayStartTime(
                    chrono::NaiveTime::from_hms_opt(5, 30, 0).unwrap(),
                ),
                clock: ts(1_000),
            },
        );
        let locked = std::collections::BTreeSet::new();
        let merged = merge_roaming_settings(&base, &explicit, &home, &locked);
        // Both present: the config value runs (device-authoritative,
        // US-3's story); the divergence is the badge's fact.
        assert_eq!(
            merged.due_soon_days,
            DueSoonDays::new(4).unwrap(),
            "the explicit toml value wins"
        );
        assert_eq!(
            merged.roaming_postures["due_soon_days"],
            RoamingPosture::BothPresent { differs: true }
        );
        // Roaming only: the fleet value fills the unset key.
        assert_eq!(
            merged.day_start_time,
            chrono::NaiveTime::from_hms_opt(5, 30, 0).unwrap(),
            "the roaming row fills the unset key"
        );
        assert_eq!(
            merged.roaming_postures["day_start_time"],
            RoamingPosture::RoamingOnly
        );
        // Neither: the base value stands, local-only.
        assert_eq!(
            merged.reminders_enabled, base.reminders_enabled,
            "the base value stands with no explicit value and no row"
        );
        assert_eq!(
            merged.roaming_postures["reminders_enabled"],
            RoamingPosture::LocalOnly
        );
    }

    /// The posture map is total over the roam set — the US-4/S1
    /// escape's structural pin: a fold gap is a fold-test failure,
    /// never a silent quiet-class render.
    #[test]
    fn merge_postures_are_total_over_the_roam_set() {
        let base = SettingsSnapshot::default();
        let merged = merge_roaming_settings(
            &base,
            &std::collections::BTreeMap::new(),
            &RoamingSettings::default(),
            &std::collections::BTreeSet::new(),
        );
        for name in ROAMING_SETTING_NAMES {
            assert!(
                merged.roaming_postures.contains_key(*name),
                "{name} folds a posture"
            );
        }
    }

    /// The value serde round-trips through the enum's own lane.
    #[test]
    fn values_roundtrip_through_serde() {
        let timing = crate::focus::FocusTiming::try_new(
            chrono::TimeDelta::minutes(25),
            chrono::TimeDelta::minutes(5),
            chrono::TimeDelta::minutes(15),
            4,
        )
        .unwrap();
        let samples = [
            RoamingSettingValue::DayStartTime(chrono::NaiveTime::from_hms_opt(5, 30, 0).unwrap()),
            RoamingSettingValue::ReminderBefore(
                ReminderOffset::before(chrono::TimeDelta::minutes(-10)).unwrap(),
            ),
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(2).unwrap()),
            RoamingSettingValue::UpcomingDays(UpcomingDays::new(0).unwrap()),
            RoamingSettingValue::ReviewWindowShortDays(ReviewWindowDays::new(1).unwrap()),
            RoamingSettingValue::ReviewWindowLongDays(ReviewWindowDays::new(365).unwrap()),
            RoamingSettingValue::SnoozePostponeMins(SnoozeMinutes::new(30).unwrap()),
            RoamingSettingValue::SnoozeSpansMins(SnoozeSpans::new(vec![30, 120, 1440]).unwrap()),
            RoamingSettingValue::AlarmWindowSnoozeMins(AlarmSnoozeMinutes::new(15).unwrap()),
            RoamingSettingValue::TimerPresetMins(TimerPresets::new(vec![2, 5, 15, 30]).unwrap()),
            RoamingSettingValue::FocusTiming(Some(timing)),
            RoamingSettingValue::FocusTiming(None),
        ];
        for sample in &samples {
            let raw = serde_json::to_value(sample).unwrap();
            let back: RoamingSettingValue = serde_json::from_value(raw).unwrap();
            assert_eq!(&back, sample);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn timing() -> FocusTiming {
        FocusTiming::try_new(
            chrono::TimeDelta::minutes(25),
            chrono::TimeDelta::minutes(5),
            chrono::TimeDelta::minutes(15),
            4,
        )
        .expect("valid timing")
    }

    #[test]
    fn tick_secs_rejects_zero_and_accepts_one() {
        assert_eq!(TickSecs::new(0), Err(InvalidTickSecs));
        assert_eq!(TickSecs::new(1).map(TickSecs::get), Ok(1));
        assert_eq!(
            TickSecs::new(7).map(TickSecs::duration),
            Ok(Duration::from_secs(7))
        );
    }

    #[test]
    fn due_soon_days_accepts_zero_and_the_ceiling_rejects_above() {
        assert_eq!(DueSoonDays::new(0).map(DueSoonDays::get), Ok(0));
        assert_eq!(DueSoonDays::new(3652).map(DueSoonDays::get), Ok(3652));
        assert_eq!(DueSoonDays::new(3653), Err(InvalidDueSoonDays));
        assert_eq!(
            DueSoonDays::new(2).map(DueSoonDays::horizon),
            Ok(chrono::TimeDelta::days(2))
        );
    }

    /// The #1697/#1698 family's mint boundaries: every scalar lands on
    /// its documented `1..=`/`0..=` window and refuses one step past
    /// it; the deltas mint the matching chrono spans.
    #[test]
    fn the_time_constants_mints_are_exactly_their_documented_windows() {
        // UpcomingDays: zero legal (the section off), ten years max.
        assert_eq!(UpcomingDays::new(0).map(UpcomingDays::get), Ok(0));
        assert_eq!(UpcomingDays::new(3652).map(UpcomingDays::get), Ok(3652));
        assert_eq!(UpcomingDays::new(3653), Err(InvalidUpcomingDays));
        assert_eq!(
            UpcomingDays::new(14).map(UpcomingDays::horizon),
            Ok(chrono::TimeDelta::days(14))
        );
        // ReviewWindowDays: 1..=365, no zero.
        assert_eq!(ReviewWindowDays::new(1).map(ReviewWindowDays::get), Ok(1));
        assert_eq!(
            ReviewWindowDays::new(365).map(ReviewWindowDays::get),
            Ok(365)
        );
        assert_eq!(ReviewWindowDays::new(0), Err(InvalidReviewWindowDays));
        assert_eq!(ReviewWindowDays::new(366), Err(InvalidReviewWindowDays));
        // SnoozeMinutes: 1..=10080.
        assert_eq!(SnoozeMinutes::new(1).map(SnoozeMinutes::get), Ok(1));
        assert_eq!(SnoozeMinutes::new(10080).map(SnoozeMinutes::get), Ok(10080));
        assert_eq!(SnoozeMinutes::new(0), Err(InvalidSnoozeMinutes));
        assert_eq!(SnoozeMinutes::new(10081), Err(InvalidSnoozeMinutes));
        assert_eq!(
            SnoozeMinutes::new(30).map(SnoozeMinutes::delta),
            Ok(chrono::TimeDelta::minutes(30))
        );
        // AlarmSnoozeMinutes: 1..=1440.
        assert_eq!(
            AlarmSnoozeMinutes::new(1).map(AlarmSnoozeMinutes::get),
            Ok(1)
        );
        assert_eq!(
            AlarmSnoozeMinutes::new(1440).map(AlarmSnoozeMinutes::get),
            Ok(1440)
        );
        assert_eq!(AlarmSnoozeMinutes::new(0), Err(InvalidAlarmSnoozeMinutes));
        assert_eq!(
            AlarmSnoozeMinutes::new(1441),
            Err(InvalidAlarmSnoozeMinutes)
        );
        assert_eq!(
            AlarmSnoozeMinutes::new(15).map(AlarmSnoozeMinutes::delta),
            Ok(chrono::TimeDelta::minutes(15))
        );
    }

    /// The ladder mints: entry-count and per-entry windows, order
    /// preserved (the flyout's ladder is the user's), and the delta
    /// projection maps one-to-one.
    #[test]
    fn the_ladder_mints_are_exactly_their_documented_windows() {
        // SnoozeSpans: 1..=6 entries, each 1..=43200, order preserved.
        assert_eq!(
            SnoozeSpans::new(vec![30, 120, 1440]).map(|spans| spans.get().to_vec()),
            Ok(vec![30, 120, 1440]),
            "the ladder's order is the user's"
        );
        assert_eq!(SnoozeSpans::new(vec![]), Err(InvalidSnoozeSpans));
        assert_eq!(SnoozeSpans::new(vec![0]), Err(InvalidSnoozeSpans));
        assert_eq!(SnoozeSpans::new(vec![43201]), Err(InvalidSnoozeSpans));
        assert_eq!(
            SnoozeSpans::new(vec![1, 2, 3, 4, 5, 6, 7]),
            Err(InvalidSnoozeSpans)
        );
        assert_eq!(
            SnoozeSpans::new(vec![43200]).map(|spans| spans.get().to_vec()),
            Ok(vec![43200])
        );
        assert_eq!(
            SnoozeSpans::new(vec![60, 240]).map(|spans| spans.deltas()),
            Ok(vec![
                chrono::TimeDelta::minutes(60),
                chrono::TimeDelta::minutes(240)
            ])
        );
        // TimerPresets: 1..=6 entries, each 1..=1440, order preserved.
        assert_eq!(
            TimerPresets::new(vec![2, 5, 15, 30]).map(|p| p.get().to_vec()),
            Ok(vec![2, 5, 15, 30])
        );
        assert_eq!(TimerPresets::new(vec![]), Err(InvalidTimerPresets));
        assert_eq!(TimerPresets::new(vec![0]), Err(InvalidTimerPresets));
        assert_eq!(TimerPresets::new(vec![1441]), Err(InvalidTimerPresets));
        assert_eq!(
            TimerPresets::new(vec![1, 2, 3, 4, 5, 6, 7]),
            Err(InvalidTimerPresets)
        );
    }

    /// The defaults: the retired presentation constants' ladders are
    /// the zero-config look (the D33 pinned timer ladder verbatim).
    #[test]
    fn the_time_constants_default_to_the_retired_presentation_values() {
        let snapshot = SettingsSnapshot::default();
        assert_eq!(snapshot.upcoming_days.get(), 7);
        assert_eq!(snapshot.review_window_short_days.get(), 7);
        assert_eq!(snapshot.review_window_long_days.get(), 30);
        assert_eq!(snapshot.snooze_postpone_mins.get(), 60);
        assert_eq!(snapshot.snooze_spans_mins.get(), &[60, 240, 1440, 4320]);
        assert_eq!(snapshot.alarm_window_snooze_mins.get(), 10);
        assert_eq!(snapshot.timer_preset_mins.get(), &[1, 5, 10, 25, 60]);
    }

    #[test]
    fn the_serde_lane_remints_leniently_to_the_defaults() {
        let tick: TickSecs = serde_json::from_str("0").expect("lenient");
        assert_eq!(tick, TickSecs::default());
        let days: DueSoonDays = serde_json::from_str("99999").expect("lenient");
        assert_eq!(days, DueSoonDays::default());
        // The #1697/#1698 family: every out-of-range shape lands on the
        // type's default (the documented leniency — the serialized
        // lane is not the trust boundary).
        let upcoming: UpcomingDays = serde_json::from_str("99999").expect("lenient");
        assert_eq!(upcoming, UpcomingDays::default());
        let window: ReviewWindowDays = serde_json::from_str("0").expect("lenient");
        assert_eq!(window, ReviewWindowDays::default());
        let postpone: SnoozeMinutes = serde_json::from_str("0").expect("lenient");
        assert_eq!(postpone, SnoozeMinutes::default());
        let spans: SnoozeSpans = serde_json::from_str("[0, 60]").expect("lenient");
        assert_eq!(spans, SnoozeSpans::default());
        let empty_spans: SnoozeSpans = serde_json::from_str("[]").expect("lenient");
        assert_eq!(empty_spans, SnoozeSpans::default());
        let alarm_snooze: AlarmSnoozeMinutes = serde_json::from_str("99999").expect("lenient");
        assert_eq!(alarm_snooze, AlarmSnoozeMinutes::default());
        let presets: TimerPresets = serde_json::from_str("[1, 0]").expect("lenient");
        assert_eq!(presets, TimerPresets::default());
        // A missing field decodes to the field default (the
        // `#[serde(default)]` reader contract).
        let snapshot: SettingsSnapshot = serde_json::from_str("{}").expect("lenient");
        assert_eq!(snapshot, SettingsSnapshot::default());
    }

    #[test]
    fn a_full_snapshot_round_trips_through_serde() {
        let snapshot = SettingsSnapshot {
            day_start_time: chrono::NaiveTime::from_hms_opt(5, 0, 0).unwrap(),
            reminders_enabled: true,
            tick_secs: TickSecs::new(2).unwrap(),
            reminder_before: ReminderOffset::before(chrono::TimeDelta::minutes(-10)).unwrap(),
            reminder_sink: ReminderSinkChoice::Desktop,
            poll_interval_secs: TickSecs::new(11).unwrap(),
            backoff_initial_secs: TickSecs::new(3).unwrap(),
            backoff_max_secs: TickSecs::new(9).unwrap(),
            files_sync_poll_secs: Some(TickSecs::new(5).unwrap()),
            due_soon_days: DueSoonDays::new(3).unwrap(),
            upcoming_days: UpcomingDays::new(14).unwrap(),
            review_window_short_days: ReviewWindowDays::new(7).unwrap(),
            review_window_long_days: ReviewWindowDays::new(60).unwrap(),
            snooze_postpone_mins: SnoozeMinutes::new(30).unwrap(),
            snooze_spans_mins: SnoozeSpans::new(vec![30, 120, 1440]).unwrap(),
            alarm_window_snooze_mins: AlarmSnoozeMinutes::new(15).unwrap(),
            timer_preset_mins: TimerPresets::new(vec![2, 5, 15, 30]).unwrap(),
            focus_enabled: true,
            focus: Some(timing()),
            focus_chain: true,
            focus_notify: true,
            roaming_postures: [(
                "day_start_time".to_owned(),
                RoamingPosture::BothPresent { differs: true },
            )]
            .into(),
        };
        let json = serde_json::to_string(&snapshot).expect("serializes");
        let back: SettingsSnapshot = serde_json::from_str(&json).expect("deserializes");
        assert_eq!(back, snapshot);
    }

    #[test]
    fn an_unmintable_focus_timing_decodes_to_the_disabled_shape() {
        let json = r#"{"focus":{"work_secs":0,"respite_secs":300,"long_break_secs":900,"long_break_every":4}}"#;
        let snapshot: SettingsSnapshot = serde_json::from_str(json).expect("lenient");
        assert_eq!(snapshot.focus, None);
    }

    #[test]
    fn live_focus_is_none_while_disabled_even_with_timings() {
        let mut snapshot = SettingsSnapshot {
            focus: Some(timing()),
            ..SettingsSnapshot::default()
        };
        assert_eq!(snapshot.live_focus(), None);
        snapshot.focus_enabled = true;
        assert_eq!(snapshot.live_focus(), Some(timing()));
    }

    #[test]
    fn the_derived_views_carry_the_snapshot_fields() {
        let before = ReminderOffset::before(chrono::TimeDelta::minutes(-5)).unwrap();
        let snapshot = SettingsSnapshot {
            day_start_time: chrono::NaiveTime::from_hms_opt(4, 30, 0).unwrap(),
            reminder_before: before,
            ..SettingsSnapshot::default()
        };
        assert_eq!(snapshot.reminder_defaults().default_before, before);
        let offset = chrono::FixedOffset::east_opt(3600).unwrap();
        let day = snapshot.day_calendar(offset);
        assert_eq!(day.day_start_time, snapshot.day_start_time);
        assert_eq!(day.offset, offset);
    }

    proptest! {
        /// Random `u64` → mint: exactly zero is refused, everything
        /// else round-trips through `get`.
        #[test]
        fn tick_secs_mint_is_exactly_the_nonzero_predicate(n in any::<u64>()) {
            if let Ok(secs) = TickSecs::new(n) {
                prop_assert_eq!(secs.get(), n);
            } else {
                prop_assert_eq!(n, 0);
            }
        }

        /// Random `u32` → mint: the ceiling is the only refusal.
        #[test]
        fn due_soon_days_mint_is_exactly_the_ceiling_predicate(n in any::<u32>()) {
            if let Ok(days) = DueSoonDays::new(n) {
                prop_assert_eq!(days.get(), n);
            } else {
                prop_assert!(n > DUE_SOON_DAYS_MAX);
            }
        }

        /// Random `u32` → mint: the ceiling is the only refusal
        /// (zero passes — the section-off value).
        #[test]
        fn upcoming_days_mint_is_exactly_the_ceiling_predicate(n in any::<u32>()) {
            if let Ok(days) = UpcomingDays::new(n) {
                prop_assert_eq!(days.get(), n);
            } else {
                prop_assert!(n > UPCOMING_DAYS_MAX);
            }
        }

        /// Random `u32` → mint: exactly the `1..=365` window.
        #[test]
        fn review_window_days_mint_is_exactly_the_range_predicate(n in any::<u32>()) {
            if let Ok(days) = ReviewWindowDays::new(n) {
                prop_assert!((1..=365).contains(&days.get()));
            } else {
                prop_assert!(n == 0 || n > REVIEW_WINDOW_DAYS_MAX);
            }
        }

        /// Random `u32` → mint: exactly the `1..=10080` window.
        #[test]
        fn snooze_minutes_mint_is_exactly_the_range_predicate(n in any::<u32>()) {
            if let Ok(mins) = SnoozeMinutes::new(n) {
                prop_assert_eq!(mins.get(), n);
            } else {
                prop_assert!(n == 0 || n > SNOOZE_POSTPONE_MINS_MAX);
            }
        }

        /// Random `u32` → mint: exactly the `1..=1440` window.
        #[test]
        fn alarm_snooze_minutes_mint_is_exactly_the_range_predicate(n in any::<u32>()) {
            if let Ok(mins) = AlarmSnoozeMinutes::new(n) {
                prop_assert_eq!(mins.get(), n);
            } else {
                prop_assert!(n == 0 || n > ALARM_WINDOW_SNOOZE_MINS_MAX);
            }
        }

        /// The serde lane never fails and lands on a minted value.
        #[test]
        fn tick_secs_serde_always_lands_on_a_minted_value(n in any::<u64>()) {
            let decoded: TickSecs = serde_json::from_str(&n.to_string()).expect("lenient");
            prop_assert!(decoded.get() >= 1);
            if n >= 1 {
                prop_assert_eq!(decoded.get(), n);
            }
        }

        /// Any integer decodes leniently onto a minted scalar: in-range
        /// inputs round-trip, the rest land on the default.
        #[test]
        fn upcoming_days_serde_always_lands_on_a_minted_value(n in any::<u32>()) {
            let decoded: UpcomingDays = serde_json::from_str(&n.to_string()).expect("lenient");
            prop_assert!(decoded.get() <= UPCOMING_DAYS_MAX);
            if n <= UPCOMING_DAYS_MAX {
                prop_assert_eq!(decoded.get(), n);
            } else {
                prop_assert_eq!(decoded, UpcomingDays::default());
            }
        }

        #[test]
        fn snooze_minutes_serde_always_lands_on_a_minted_value(n in any::<u32>()) {
            let decoded: SnoozeMinutes = serde_json::from_str(&n.to_string()).expect("lenient");
            prop_assert!((1..=SNOOZE_POSTPONE_MINS_MAX).contains(&decoded.get()));
            if (1..=SNOOZE_POSTPONE_MINS_MAX).contains(&n) {
                prop_assert_eq!(decoded.get(), n);
            } else {
                prop_assert_eq!(decoded, SnoozeMinutes::default());
            }
        }

        /// Random minute lists → mint: exactly the shape predicate
        /// (1..=6 entries, each 1..=43200); accepted lists keep their
        /// order verbatim.
        #[test]
        fn snooze_spans_mint_is_exactly_the_shape_predicate(
            mins in proptest::collection::vec(any::<u32>(), 0..=9),
        ) {
            if let Ok(spans) = SnoozeSpans::new(mins.clone()) {
                prop_assert!((1..=SNOOZE_SPANS_MAX_LEN).contains(&spans.get().len()));
                prop_assert_eq!(spans.get(), mins.as_slice());
                prop_assert!(mins.iter().all(|m| (1..=SNOOZE_SPANS_ENTRY_MAX).contains(m)));
            } else {
                prop_assert!(
                    mins.is_empty()
                        || mins.len() > SNOOZE_SPANS_MAX_LEN
                        || mins.iter().any(|m| *m == 0 || *m > SNOOZE_SPANS_ENTRY_MAX)
                );
            }
        }

        #[test]
        fn timer_presets_mint_is_exactly_the_shape_predicate(
            mins in proptest::collection::vec(any::<u32>(), 0..=9),
        ) {
            if let Ok(presets) = TimerPresets::new(mins.clone()) {
                prop_assert!((1..=TIMER_PRESETS_MAX_LEN).contains(&presets.get().len()));
                prop_assert_eq!(presets.get(), mins.as_slice());
                prop_assert!(mins.iter().all(|m| (1..=TIMER_PRESETS_ENTRY_MAX).contains(m)));
            } else {
                prop_assert!(
                    mins.is_empty()
                        || mins.len() > TIMER_PRESETS_MAX_LEN
                        || mins.iter().any(|m| *m == 0 || *m > TIMER_PRESETS_ENTRY_MAX)
                );
            }
        }

        /// The ladder serde lane never fails and lands on a minted
        /// ladder: a valid list round-trips, an invalid one lands on
        /// the default.
        #[test]
        fn snooze_spans_serde_always_lands_on_a_minted_value(
            mins in proptest::collection::vec(any::<u32>(), 0..=9),
        ) {
            let json = serde_json::to_string(&mins).expect("a u32 list serializes");
            let decoded: SnoozeSpans = serde_json::from_str(&json).expect("lenient");
            prop_assert!((1..=SNOOZE_SPANS_MAX_LEN).contains(&decoded.get().len()));
            if SnoozeSpans::new(mins.clone()).is_ok() {
                prop_assert_eq!(decoded.get(), mins.as_slice());
            } else {
                prop_assert_eq!(decoded, SnoozeSpans::default());
            }
        }
    }
}
