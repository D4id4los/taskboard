// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reminder model: due-anchored rules, occurrence-keyed delivery proofs,
//! synced dismissals, snooze chains, and mute — pure data plus the pure
//! evaluator that turns them into firings and the derived notification
//! surface. Five families feed it: task rules, the implicit default,
//! adhoc alarms, break rules, and habit-tracker nudges (#504).
//!
//! Time is always a parameter (the `clock.rs` contract): nothing here
//! reads a clock, generates ids, or touches IO. The suppression guard is
//! the `(reminder, occurrence)` pair, so moving a due date or snoozing
//! re-arms a reminder by construction; explicit rules replace the task's
//! implicit default reminder (derived, nothing stored).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::days::DayCalendar;
use crate::entities::Task;
use crate::habit::{Habit, HabitState, WindowStart};
use crate::ids::{AdhocAlarmId, BreakRuleId, HabitId, ReminderRuleId, TaskId};
use crate::tracking::{TrackingState, WorkThreshold, break_crossing};

/// A due-anchored offset that can only be "at or before" the due date:
/// the inner `chrono::TimeDelta` is ≤ 0 and whole-second by
/// construction — [`before`] is the only non-zero construction path.
/// Whole-second matters because every persistence lane (the sqlite
/// `offset_seconds` column, the sidecar document's integer field, the
/// text form) stores whole seconds; a sub-second offset would diverge
/// from its persisted form on reload and re-fire a delivered
/// occurrence.
///
/// [`before`]: ReminderOffset::before
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ReminderOffset(chrono::TimeDelta);

impl ReminderOffset {
    /// The only construction path for a non-zero offset: `dur` must not
    /// be positive ("after due" nagging is the repeat-policy question,
    /// not an offset sign) and must be a whole number of seconds — the
    /// sub-second component would be truncated by every persistence
    /// lane. The positive check runs first: a positive sub-second input
    /// answers [`InvalidReminderOffset::AfterDue`].
    ///
    /// # Errors
    ///
    /// [`InvalidReminderOffset::AfterDue`] when `dur` is after the due
    /// date; [`InvalidReminderOffset::NotWholeSecond`] when `dur`
    /// carries a sub-second component.
    pub fn before(dur: chrono::TimeDelta) -> Result<Self, InvalidReminderOffset> {
        if dur > chrono::TimeDelta::zero() {
            Err(InvalidReminderOffset::AfterDue)
        } else if dur.subsec_nanos() != 0 {
            Err(InvalidReminderOffset::NotWholeSecond)
        } else {
            Ok(Self(dur))
        }
    }

    /// Zero offset: fire exactly at the due date.
    #[must_use]
    pub fn at_due() -> Self {
        Self::default()
    }

    /// The wrapped duration (≤ 0 always).
    #[must_use]
    pub fn as_duration(self) -> chrono::TimeDelta {
        self.0
    }

    /// The canonical text form: the before-magnitude rendered as
    /// `<h>h<m>m<s>s`, zero components omitted, `"0s"` for zero
    /// (`"10m"`, `"1h30m"`, `"48h"` for two days). One definition site
    /// shared by the list rows, the receipts, and the UI rule list; the
    /// [`parse_text_form`](Self::parse_text_form) inverse round-trips it.
    ///
    /// The form is defined on whole seconds, which the type guarantees:
    /// every offset is whole-second by construction, so the rendering
    /// never discards information.
    #[must_use]
    pub fn text_form(self) -> String {
        use std::fmt::Write as _;
        // The offset is non-positive by construction; the text form
        // renders the before-magnitude.
        let secs = self.0.num_seconds().abs();
        let (h, m, s) = (secs / 3_600, (secs % 3_600) / 60, secs % 60);
        let mut out = String::new();
        if h > 0 {
            let _ = write!(out, "{h}h");
        }
        if m > 0 {
            let _ = write!(out, "{m}m");
        }
        if s > 0 || out.is_empty() {
            let _ = write!(out, "{s}s");
        }
        out
    }

    /// Parses the offset text form — the one grammar of
    /// `[reminders] default_before` and the CLI `--before` flag: a
    /// non-empty sequence of `<unsigned-int><unit>` components, unit ∈
    /// `s | m | h | d`, no sign, no spaces; the total must fit a
    /// `TimeDelta`. The before-magnitude is negated into the offset's
    /// sign domain (`"10m"` → −600 s, `"0s"` → [`at_due`](Self::at_due));
    /// canonical forms are content, not input echoes (`"2d"` parses to
    /// the same offset [`text_form`](Self::text_form) renders `"48h"`).
    #[must_use]
    pub fn parse_text_form(raw: &str) -> Option<Self> {
        if raw.is_empty() {
            return None;
        }
        let bytes = raw.as_bytes();
        let mut total: i64 = 0;
        let mut i = 0;
        while i < bytes.len() {
            let digits_start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i == digits_start {
                return None; // a component without its number
            }
            let value = i64::try_from(raw[digits_start..i].parse::<u64>().ok()?).ok()?;
            let unit_secs = match bytes.get(i)? {
                b's' => 1,
                b'm' => 60,
                b'h' => 3_600,
                b'd' => 86_400,
                _ => return None,
            };
            i += 1;
            total = total.checked_add(value.checked_mul(unit_secs)?)?;
        }
        Self::before(chrono::TimeDelta::try_seconds(-total)?).ok()
    }
}

/// Positive offsets and sub-second offsets are not constructible; both
/// rejections happen at the [`before`](ReminderOffset::before) mint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum InvalidReminderOffset {
    /// The proposed offset lies after the due date.
    #[error("reminder offset must not be after the due date")]
    AfterDue,
    /// The proposed offset carries a sub-second component. Offsets are
    /// whole-second so the storage column, the text form, and the synced
    /// document field can never diverge from the evaluated value (a
    /// reload would recompute a different occurrence and re-fire a
    /// delivered reminder).
    #[error("reminder offset must be a whole number of seconds")]
    NotWholeSecond,
}

impl Serialize for ReminderOffset {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // The same `(seconds, nanoseconds)` tuple the derived chrono
        // impl produced — the wire shape is unchanged.
        <(i64, i32) as Serialize>::serialize(
            &(self.0.num_seconds(), self.0.subsec_nanos()),
            serializer,
        )
    }
}

impl<'de> Deserialize<'de> for ReminderOffset {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (secs, nanos) = <(i64, i32) as Deserialize>::deserialize(deserializer)?;
        let nanos = u32::try_from(nanos)
            .map_err(|_| serde::de::Error::custom("invalid reminder offset"))?;
        let dur = chrono::TimeDelta::new(secs, nanos)
            .ok_or_else(|| serde::de::Error::custom("TimeDelta out of bounds"))?;
        // The mint is the integrity check: positive or sub-second data
        // is corruption, not a clamped value (the storage codec's
        // standing precedent, applied to the serde lane).
        Self::before(dur).map_err(|_| serde::de::Error::custom("invalid reminder offset"))
    }
}

/// An absolute rule fire instant, whole-second by construction —
/// [`whole_second`] is the only construction path. The discipline is
/// [`ReminderOffset`]'s rationale verbatim: every persistence lane (the
/// sqlite `at_epoch_seconds` column, the document wire) stores whole
/// seconds; a sub-second instant would diverge from its persisted form
/// on reload and re-fire a delivered occurrence.
///
/// Deliberate leniency, documented at the type: past instants are legal
/// data (an `At` rule whose instant already passed fires on the next
/// tick — the `AdhocWhen::At` precedent). No range guard: every
/// `DateTime<Utc>` fits the i64-seconds column.
///
/// [`whole_second`]: AtInstant::whole_second
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AtInstant(DateTime<Utc>);

impl AtInstant {
    /// The only construction path: `dt` must carry no sub-second
    /// component — the sub-second part would be truncated by every
    /// persistence lane (the [`ReminderOffset`] rationale verbatim).
    ///
    /// # Errors
    ///
    /// [`InvalidAtInstant::SubSecond`] when `dt` carries a sub-second
    /// component.
    pub fn whole_second(dt: DateTime<Utc>) -> Result<Self, InvalidAtInstant> {
        if dt.timestamp_subsec_nanos() != 0 {
            Err(InvalidAtInstant::SubSecond)
        } else {
            Ok(Self(dt))
        }
    }

    /// The wrapped instant.
    #[must_use]
    pub const fn as_datetime(self) -> DateTime<Utc> {
        self.0
    }

    /// The canonical text form: the ISO-ordered UTC
    /// `YYYY-MM-DD HH:MM:SS` shape, used by receipts and list rows.
    /// Local-time rendering is the presentation layer's job (tz is a
    /// caller concern); this form is the unambiguous record.
    #[must_use]
    pub fn text_form(self) -> String {
        self.0.format("%Y-%m-%d %H:%M:%S").to_string()
    }
}

/// Sub-second instants are not constructible; the rejection happens at
/// the [`whole_second`](AtInstant::whole_second) mint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum InvalidAtInstant {
    /// The proposed instant carries a sub-second component. Instants
    /// are whole-second so the storage column and the synced document
    /// field can never diverge from the evaluated value (a reload would
    /// recompute a different occurrence and re-fire a delivered
    /// reminder).
    #[error("reminder instant must be a whole number of seconds")]
    SubSecond,
}

impl Serialize for AtInstant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // A one-tuple of epoch seconds — the wire shape pinned against
        // chrono default drift (the `ReminderOffset` custom-tuple
        // precedent).
        <(i64,) as Serialize>::serialize(&(self.0.timestamp(),), serializer)
    }
}

impl<'de> Deserialize<'de> for AtInstant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (secs,) = <(i64,) as Deserialize>::deserialize(deserializer)?;
        let dt = chrono::DateTime::from_timestamp(secs, 0)
            .ok_or_else(|| serde::de::Error::custom("instant out of range"))?;
        // The mint is the integrity check (the offset's serde-lane
        // precedent): the decode re-mints, never a validate-and-forget.
        Self::whole_second(dt).map_err(|_| serde::de::Error::custom("invalid reminder instant"))
    }
}

/// How a rule decides its fire instant: the due-anchored offset
/// (today's shape — an armed rule needs the watched task's due date) or
/// an absolute instant (no due date involved at all — F25's
/// undated-task class). Enum-with-data over the rule row: the
/// clock/insistence fields stay on [`ReminderRule`], uniform across
/// kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReminderKind {
    /// Fire this far before the task's due date.
    DueOffset(ReminderOffset),
    /// Fire at this absolute instant — the due date is ignored.
    At(AtInstant),
}

impl ReminderKind {
    /// Whether this kind is the due-anchored shape. Presentation-side
    /// derived states (the "needs a due date" row) ask this instead of
    /// matching — one definition of the armed/needs-due split.
    #[must_use]
    pub const fn is_due_offset(self) -> bool {
        matches!(self, Self::DueOffset(_))
    }

    /// The stored TEXT form's kind discriminant: the derived serde
    /// unit name (`"due_offset"` / `"at"`). The arm's *data* rides a
    /// separate column (0020 splits discriminant from data), so this
    /// is discriminant-only — a lossless pair would misrepresent the
    /// stored form.
    #[must_use]
    pub const fn discriminant_text_form(self) -> &'static str {
        match self {
            Self::DueOffset(_) => "due_offset",
            Self::At(_) => "at",
        }
    }

    /// Parses [`discriminant_text_form`](Self::discriminant_text_form)
    /// back: `Some(true)` = the `at` arm, `Some(false)` = the
    /// due-offset arm, `None` = unknown text (a corrupt local row is a
    /// corrupted database, never a clamped value). The arm's data is
    /// supplied separately, so the discriminant alone is the answer.
    #[must_use]
    pub fn parse_discriminant_text_form(raw: &str) -> Option<bool> {
        match raw {
            "due_offset" => Some(false),
            "at" => Some(true),
            _ => None,
        }
    }
}

/// Which reminder a firing/delivery/snooze refers to: an explicit rule,
/// a task's implicit default (no stored row — its identity is the task),
/// or a standalone adhoc alarm (device-local; the label lives on the
/// alarm row).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ReminderRef {
    /// An explicit rule.
    Rule(ReminderRuleId),
    /// The task's implicit default reminder.
    Default(TaskId),
    /// A standalone adhoc alarm.
    Adhoc(AdhocAlarmId),
    /// A break rule (roaming, #588; the label lives on the rule row).
    Break(BreakRuleId),
    /// A habit tracker's daily nudge (#504; the "rule" is the habit
    /// row's `anchor_time`, which roams with the synced habits family —
    /// the ref itself carries only the habit identity).
    Tracker(HabitId),
}

impl ReminderRef {
    /// The text form shared by the storage codec and the snooze-map key
    /// encoding (`"rule:<uuid>"` / `"default:<task-uuid>"` /
    /// `"alarm:<uuid>"`).
    #[must_use]
    pub fn text_form(self) -> String {
        match self {
            Self::Rule(id) => format!("rule:{}", id.as_uuid()),
            Self::Default(task) => format!("default:{}", task.as_uuid()),
            Self::Adhoc(id) => format!("alarm:{}", id.as_uuid()),
            Self::Break(id) => format!("break:{}", id.as_uuid()),
            Self::Tracker(id) => format!("tracker:{}", id.as_uuid()),
        }
    }

    /// Parses [`text_form`](ReminderRef::text_form) back. One definition
    /// site for the text encoding: the snooze-map key serde and the
    /// storage codec both delegate here.
    #[must_use]
    pub fn parse_text_form(raw: &str) -> Option<Self> {
        if let Some(id) = raw.strip_prefix("rule:") {
            return Some(Self::Rule(ReminderRuleId::from(
                uuid::Uuid::parse_str(id).ok()?,
            )));
        }
        if let Some(id) = raw.strip_prefix("alarm:") {
            return Some(Self::Adhoc(AdhocAlarmId::from(
                uuid::Uuid::parse_str(id).ok()?,
            )));
        }
        if let Some(id) = raw.strip_prefix("break:") {
            return Some(Self::Break(BreakRuleId::from(
                uuid::Uuid::parse_str(id).ok()?,
            )));
        }
        if let Some(id) = raw.strip_prefix("tracker:") {
            return Some(Self::Tracker(HabitId::from(
                uuid::Uuid::parse_str(id).ok()?,
            )));
        }
        let task = raw.strip_prefix("default:")?;
        Some(Self::Default(TaskId::from(
            uuid::Uuid::parse_str(task).ok()?,
        )))
    }
}

/// How loudly a reminder insists when it fires — per-reminder flavour
/// data stamped at creation. Naming: deliberately not `Urgency`, which
/// is an existing synced task field ([`crate::entities::Urgency`]); the
/// design round records the rename (D-I2). The evaluator never reads
/// this — it decides *when*, never *how loud*; the escalation driver is
/// the behavioral consumer.
///
/// Ordering: declaration order is the ladder's severity-ascending order
/// (`Normal` first, `Alarm` second — the `entities::LEVELS`
/// discipline), so derived [`Ord`] reads "higher = more insistent". No
/// canonical order sorts by this: a future insistent-first surface sort
/// states `Reverse(insistence)` explicitly at its sort site.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
#[serde(rename_all = "kebab-case")]
pub enum Insistence {
    /// One passive toast + the in-app row (today's whole behavior).
    #[default]
    Normal,
    /// The wake-up rung: the alarm window, re-toasts, and the sound
    /// ramp live in the escalation chunk; this type only carries the
    /// datum.
    Alarm,
}

impl Insistence {
    /// Parses the canonical text form (`"normal"` / `"alarm"`) — the
    /// single-word serde name, so serde and the text form coincide.
    #[must_use]
    pub fn parse_text_form(raw: &str) -> Option<Self> {
        match raw {
            "normal" => Some(Self::Normal),
            "alarm" => Some(Self::Alarm),
            _ => None,
        }
    }

    /// The canonical text form (the serde name).
    #[must_use]
    pub const fn text_form(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Alarm => "alarm",
        }
    }
}

/// A reminder rule anchored on a task's due date — or, in the `At`
/// kind, on an absolute instant. N rules per task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderRule {
    /// Local identity.
    pub id: ReminderRuleId,
    /// The watched task.
    pub task: TaskId,
    /// How the rule decides its fire instant: a due-anchored offset (≤ 0
    /// by construction via [`ReminderOffset`], armed when the task
    /// carries a due date) or an absolute instant (due-date
    /// independent). Uniform clock/insistence fields stay above — the
    /// kind carries only the firing-shape data.
    pub kind: ReminderKind,
    /// How loudly this rule insists. Stamped at creation, immutable per
    /// row (no rule-edit verbs exist; a different level re-creates the
    /// rule).
    pub insistence: Insistence,
    /// Write time. Per-field write clocks are added additively when a
    /// connector demands rule sync; v1 needs only the creation stamp.
    pub created_at: DateTime<Utc>,
    /// The rule's embedded LWW write clock (D-S9): consumed by the
    /// sidecar document lane — every rule mutation stamps it, creation
    /// stamps it equal to `created_at`; no rule-edit verbs exist yet
    /// (removals delete, they never stamp a survivor).
    pub updated_at: DateTime<Utc>,
    /// The row's author (F1's `by` leg, the stored duel rank): the
    /// document's `by` when adopted, the device identity when created
    /// locally, `None` for rows that predate the slot (never privileged —
    /// the `None < Some` leg keeps them honest). Documented leniency:
    /// `None` here means "author unknown", not "authored by nobody".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<crate::ids::AuthorId>,
}

/// The [`CreateAdhocAlarm`](crate::messages::StateCommand::CreateAdhocAlarm)
/// timing input: absolute-vs-duration is a CLI concern, never a domain
/// concern — the planner stamps `In`. Serde is externally tagged (the
/// `StateCommand` default).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum AdhocWhen {
    /// Fire at this absolute instant (a past instant is legal data: it
    /// fires on the next tick).
    At(DateTime<Utc>),
    /// Fire `now + dur`, stamped by the engine's injected clock (the
    /// `SnoozeReminder` stamp precedent). `dur ≤ 0` is a typed
    /// rejection.
    In(chrono::TimeDelta),
}

/// A standalone alarm: fires once at its absolute `fire_at` instant
/// (plus whatever snooze-chain movement follows), then dies by
/// settlement — the post-batch prune removes it once its effective
/// occurrence is delivered **and** dismissed (the R3 settle: between
/// fire and dismiss the row and its delivery are the live in-app
/// surface, snoozable and command-resolvable). Cancel is the
/// off-switch; there is no mute (mute is task-shaped) and no
/// done/archived state (map membership is liveness).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdhocAlarm {
    /// Local identity.
    pub id: AdhocAlarmId,
    /// The notification title (no task to snapshot a title from).
    pub label: String,
    /// The absolute fire instant.
    pub fire_at: DateTime<Utc>,
    /// How loudly this alarm insists (stamped at creation; Cancel
    /// remains the off-switch regardless of level).
    pub insistence: Insistence,
    /// Creation stamp.
    pub created_at: DateTime<Utc>,
}

/// A break reminder rule: fires when accumulated tracked **work** since
/// the last respite-marked entry reaches its [`WorkThreshold`] (issue
/// #495). The `AdhocAlarm` shape with a duration trigger instead of an
/// instant. **Roaming** (#588, D-2): board-scoped rows — the rule rides
/// the board its creator bound it to and roams via the synced
/// board-level `break-rules` section; break *evaluation* stays global
/// over all tracked entries, the board scopes roaming, never firing.
/// No rule-edit verbs exist anywhere: a different threshold re-creates
/// the rule (a new UUID, a fresh clock), so the write clock **is** the
/// creation stamp and there is no `updated_at` (D-5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreakRule {
    /// Local identity.
    pub id: BreakRuleId,
    /// The board the rule roams with (the habits device, D-2): no board
    /// rides the wire — the fold stamps the locally-bound board.
    pub board: crate::ids::BoardId,
    /// The notification title (snapshot source — no task to snapshot a
    /// title from).
    pub label: String,
    /// The accumulated-work threshold. The mint guards it positive;
    /// a zero threshold would fire immediately and permanently.
    pub threshold: WorkThreshold,
    /// How loudly this rule insists. Fire-time snapshot datum for the
    /// payload — the evaluator never reads it (the when-only contract).
    pub insistence: Insistence,
    /// Creation stamp — also the row's LWW write clock on the wire
    /// (v1's only verbs are create and delete, so `clock == created`
    /// for every row this version writes; D-5).
    pub created_at: DateTime<Utc>,
    /// The row's author (F1's `by` leg, the stored duel rank): the
    /// document's `by` when adopted, the device identity when created
    /// locally, `None` for rows that predate the slot (never privileged —
    /// the `None < Some` leg keeps them honest). Documented leniency:
    /// `None` here means "author unknown", not "authored by nobody".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<crate::ids::AuthorId>,
}

/// Proof that an occurrence was notified — the per-device at-most-once
/// guard for the OS toast. Keyed by `(reminder, occurrence)`, NOT by rule
/// alone: moving the due date or snoozing creates a new occurrence and
/// re-arms. Additive, set-union-mergeable by construction. Stays out of
/// the sync document entirely (R3: fire receipts are per-device facts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ReminderDelivery {
    /// Which reminder fired.
    pub reminder: ReminderRef,
    /// The fire instant this delivery settled.
    pub occurrence: DateTime<Utc>,
    /// When the engine recorded it (stamped at fire time).
    pub delivered_at: DateTime<Utc>,
}

/// A user dismissal of a fired occurrence — the fleet-wide "stop showing
/// this" fact (the R3 two-fact split: the delivery receipt stays local,
/// the dismissal is the synced surface). Keyed by `(reminder,
/// occurrence)` like [`ReminderDelivery`]; a dismissal is permanent for
/// its occurrence (there is no un-dismiss), so the set is additive and
/// tombstone-free by construction.
///
/// The state-side type is representable for **all** [`ReminderRef`]
/// kinds: local dismissal of default-reminder and adhoc-alarm
/// notifications must clear them in-app, and their occurrences are
/// per-device facts (they never roam). Only `Rule`- and `Break`-ref
/// rows ever serialize into the synced `dismissals` document section —
/// `Rule`-ref rows into the per-card entries (the wire type carries a
/// bare `ReminderRuleId`, the fail-closed mint, design D-4), `Break`-ref
/// rows into the reserved board-level `break` entry (#588 D-9), and the
/// section's emission filters enforce the split; nothing in this crate
/// ever serializes a `Default`/`Adhoc` row to the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ReminderDismissal {
    /// Which reminder's notification was dismissed.
    pub reminder: ReminderRef,
    /// The occurrence the dismissal settles.
    pub occurrence: DateTime<Utc>,
    /// When the user dismissed (stamped at the dismiss command) — the
    /// row's LWW write clock for the document lane.
    pub dismissed_at: DateTime<Utc>,
}

/// A "show me again later": the occurrence is *rescheduled*, not
/// suppressed — the evaluator walks the chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderSnooze {
    /// Which reminder was snoozed.
    pub reminder: ReminderRef,
    /// The occurrence being snoozed.
    pub occurrence: DateTime<Utc>,
    /// When it fires again (`now + postpone`, stamped by the engine).
    pub rescheduled_to: DateTime<Utc>,
}

/// Snooze-chain map key: `(reminder, occurrence)`. Serializes as a
/// single string (`"<reminder text form>|<rfc3339 occurrence>"`) because
/// JSON map keys must be strings — the `ValidatorKey` precedent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReminderSnoozeKey {
    /// Which reminder the link belongs to.
    pub reminder: ReminderRef,
    /// The occurrence the link reschedules.
    pub occurrence: DateTime<Utc>,
}

impl Serialize for ReminderSnoozeKey {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&format!(
            "{}|{}",
            self.reminder.text_form(),
            self.occurrence.to_rfc3339()
        ))
    }
}

impl<'de> Deserialize<'de> for ReminderSnoozeKey {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        let (reminder, occurrence) = raw
            .split_once('|')
            .ok_or_else(|| serde::de::Error::custom("invalid snooze key"))?;
        let reminder = ReminderRef::parse_text_form(reminder)
            .ok_or_else(|| serde::de::Error::custom("invalid snooze key reminder form"))?;
        let occurrence = DateTime::parse_from_rfc3339(occurrence)
            .map_err(|_| serde::de::Error::custom("invalid snooze key occurrence"))?
            .with_timezone(&Utc);
        Ok(Self {
            reminder,
            occurrence,
        })
    }
}

/// Per-device defaults for the implicit reminder. Injected config data,
/// never persisted in [`ReminderState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ReminderDefaults {
    /// Offset before due for the implicit default reminder (≤ 0).
    pub default_before: ReminderOffset,
}

/// One due firing: exactly the triple that becomes a
/// [`ReminderDelivery`] row plus a notification payload downstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ReminderFiring {
    /// Which reminder fires.
    pub reminder: ReminderRef,
    /// What the firing is anchored on (the watched task, or the alarm).
    pub anchor: ReminderAnchor,
    /// The effective occurrence being fired.
    pub occurrence: DateTime<Utc>,
}

/// What a firing/notification is anchored on: the task a reminder
/// watches, or the alarm that owns its label. Alarms carry the typed
/// anchor so consumers match without re-matching the ref.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ReminderAnchor {
    /// A task-anchored reminder (explicit rule or implicit default).
    Task(TaskId),
    /// A standalone alarm (the label lives on the [`AdhocAlarm`] row).
    Alarm(AdhocAlarmId),
    /// A break rule (the label lives on the [`BreakRule`] row).
    Break(BreakRuleId),
    /// A habit tracker's nudge (the label lives on the [`Habit`] row).
    Tracker(HabitId),
}

/// Persisted reminder facts carried in `AppState`/`PersistedState`.
/// Field order is the snapshot order: rules, deliveries, dismissals,
/// snoozes, muted, alarms. Delivered-ness, dismissed-ness, and
/// snoozed-ness are plain set/map membership checks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderState {
    /// Explicit rules by id.
    pub rules: BTreeMap<ReminderRuleId, ReminderRule>,
    /// Delivery proofs (≤ 1 row per `(reminder, occurrence)` — enforced
    /// by [`apply_actions`](crate::persistence::apply_actions), pinned by
    /// property).
    pub deliveries: BTreeSet<ReminderDelivery>,
    /// User dismissals (≤ 1 row per `(reminder, occurrence)` — the same
    /// first-write-wins discipline as `deliveries`). Superset of the
    /// synced lane by construction: Rule-ref and Break-ref rows roam
    /// (#588), Default/Adhoc rows stay device-local.
    pub dismissals: BTreeSet<ReminderDismissal>,
    /// Snooze chain links: `(reminder, occurrence) → rescheduled`
    /// instant. Chains compose (a snooze target is itself snoozable).
    pub snoozes: BTreeMap<ReminderSnoozeKey, DateTime<Utc>>,
    /// Tasks muted out of firings entirely. The overdue *banner* ignores
    /// this set — mute means "stop nagging", not "hide reality".
    pub muted: BTreeSet<TaskId>,
    /// Standalone alarms by id. Map membership is liveness: a removed
    /// row cannot fire, and no done/tombstone state exists.
    pub alarms: BTreeMap<AdhocAlarmId, AdhocAlarm>,
    /// Break rules by id (roaming rows, board-scoped; the same
    /// liveness law).
    pub break_rules: BTreeMap<BreakRuleId, BreakRule>,
}

impl ReminderState {
    /// Delivery lookup on the `(reminder, occurrence)` key. A linear scan
    /// is deliberate: the ≤1-row-per-key invariant makes any hit a
    /// prefix hit, and kiosk-scale sets don't warrant a range dance.
    #[must_use]
    pub fn is_delivered(&self, reminder: &ReminderRef, occurrence: &DateTime<Utc>) -> bool {
        self.deliveries
            .iter()
            .any(|d| &d.reminder == reminder && &d.occurrence == occurrence)
    }

    /// Dismissal lookup on the `(reminder, occurrence)` key — the
    /// [`is_delivered`](Self::is_delivered) sibling, same linear-scan
    /// rationale.
    #[must_use]
    pub fn is_dismissed(&self, reminder: &ReminderRef, occurrence: &DateTime<Utc>) -> bool {
        self.dismissals
            .iter()
            .any(|d| &d.reminder == reminder && &d.occurrence == occurrence)
    }

    /// Effective occurrence of this reminder: the base occurrence, or
    /// wherever the snooze chain has moved it (see [`effective_occurrence`]).
    #[must_use]
    pub fn effective_occurrence(
        &self,
        reminder: &ReminderRef,
        tasks: &BTreeMap<TaskId, Task>,
        defaults: &ReminderDefaults,
    ) -> Option<DateTime<Utc>> {
        effective_occurrence(reminder, self, tasks, defaults)
    }
}

/// Outbound reminder notification: the payload a sink delivers. Title is
/// a snapshot at fire time (the task may be edited later; an alarm's
/// label is its own row). Pure data — the engine's notifier *channel*
/// lives in the actor crates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notification {
    /// Which reminder fired — correlates a later dismiss/snooze reply
    /// with this payload (both carry the ref + occurrence).
    pub reminder: ReminderRef,
    /// What the notification is anchored on (the watched task, or the
    /// alarm that owns the label).
    pub anchor: ReminderAnchor,
    /// Title snapshot at fire time.
    pub title: String,
    /// Insistence snapshot at fire time — copied from the firing's rule
    /// or alarm row (the `title` precedent: the payload is
    /// self-describing for sinks). The implicit default reminder has no
    /// row and is always [`Insistence::Normal`].
    pub insistence: Insistence,
    /// The effective occurrence that fired.
    pub occurrence: DateTime<Utc>,
}

/// The engine→notifier channel payload (R3, design D-10): the fire and
/// withdraw directions share the notifier channel as a two-variant
/// enum. `Fire` is the v1 toast (unchanged semantics); `Withdraw` is
/// the best-effort OS-toast withdrawal a landing dismissal asks for —
/// best-effort by contract: a sink that cannot withdraw no-ops, and a
/// failed withdrawal is never an error surface (the in-app notification
/// is the universal source of truth; closing a toast natively is not a
/// dismissal).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotifierMessage {
    /// Render one reminder notification.
    Fire(Notification),
    /// A dismissal landed (a local `DismissReminder`, the Mark Done
    /// planner's rows, or a folded synced fact): withdraw the toast for
    /// the occurrence.
    Withdraw {
        /// Which reminder's notification to withdraw.
        reminder: ReminderRef,
        /// The occurrence whose toast should go.
        occurrence: DateTime<Utc>,
    },
}

/// Pure payload assembly: one [`Notification`] per firing, with the
/// title snapshot from the task map (task anchors) or the alarm row's
/// label (alarm anchors). A firing whose anchor cannot resolve — a task
/// missing from the map, an alarm missing from the alarms map — is
/// skipped (total on arbitrary input; unreachable through the engine's
/// sequential tick, which evaluates and assembles in one message).
#[must_use]
pub fn notifications_for(
    firings: &[ReminderFiring],
    tasks: &BTreeMap<TaskId, Task>,
    habits: &HabitState,
    reminders: &ReminderState,
) -> Vec<Notification> {
    firings
        .iter()
        .filter_map(|firing| match firing.anchor {
            ReminderAnchor::Task(task_id) => tasks.get(&task_id).map(|task| Notification {
                reminder: firing.reminder,
                anchor: firing.anchor,
                title: task.title.clone(),
                insistence: match firing.reminder {
                    // The rule row was just read by the evaluator in the
                    // same tick, so through the engine this `get` always
                    // hits; a hand-constructed firing with a missing row
                    // degrades to `Normal` rather than dropping a
                    // notification the evaluator deemed due (total on
                    // arbitrary input).
                    ReminderRef::Rule(rule_id) => reminders
                        .rules
                        .get(&rule_id)
                        .map(|rule| rule.insistence)
                        .unwrap_or_default(),
                    // The implicit default has no row: it is always
                    // `Normal` (design D-I3). (`Default`/`Adhoc`/`Break`
                    // refs here are unreachable by anchor construction —
                    // an adhoc firing anchors on `ReminderAnchor::Alarm`,
                    // a break firing on `ReminderAnchor::Break` — and
                    // stay `Normal` for totality.)
                    ReminderRef::Default(_)
                    | ReminderRef::Adhoc(_)
                    | ReminderRef::Break(_)
                    | ReminderRef::Tracker(_) => Insistence::Normal,
                },
                occurrence: firing.occurrence,
            }),
            ReminderAnchor::Alarm(alarm_id) => {
                reminders.alarms.get(&alarm_id).map(|alarm| Notification {
                    reminder: firing.reminder,
                    anchor: firing.anchor,
                    title: alarm.label.clone(),
                    insistence: alarm.insistence,
                    occurrence: firing.occurrence,
                })
            }
            ReminderAnchor::Break(rule_id) => {
                // The label and the insistence are both fire-time
                // snapshots from the rule row; a missing row skips the
                // payload (the documented totality rule).
                reminders
                    .break_rules
                    .get(&rule_id)
                    .map(|rule| Notification {
                        reminder: firing.reminder,
                        anchor: firing.anchor,
                        title: rule.label.clone(),
                        insistence: rule.insistence,
                        occurrence: firing.occurrence,
                    })
            }
            ReminderAnchor::Tracker(habit_id) => {
                // The title is a fire-time snapshot from the habit row;
                // the insistence is pinned `Normal` (plan D-6 — a habit
                // nudge has no insistence datum, and the ladder applies
                // generically the day one exists). A missing or
                // tombstoned row skips the payload (the documented
                // totality rule).
                habits
                    .habits
                    .get(&habit_id)
                    .filter(|habit| habit.is_live())
                    .map(|habit| Notification {
                        reminder: firing.reminder,
                        anchor: firing.anchor,
                        title: habit.title.clone(),
                        insistence: Insistence::Normal,
                        occurrence: firing.occurrence,
                    })
            }
        })
        .collect()
}

/// Prunes snooze links whose source AND target occurrences are both
/// dismissed (the R3 settle): such a link can never influence
/// evaluation again — both endpoints are dead in both readers (no fire,
/// `due_firings`; no row, `active_notifications`). The compaction
/// primitive shared by
/// [`apply_actions`](crate::persistence::apply_actions)' post-batch pass
/// and the test-support state normalizer; one definition site.
///
/// Delivered-ness is deliberately not a criterion: a merely-delivered
/// occurrence is the live in-app surface under R3, not a dead one, and
/// pruning its links would let the chain walk revert to an earlier node
/// and resurrect a dismissed notification (the regression trace).
/// Target-only pruning would be observable: a snoozed-but-unsettled
/// source would re-arm the moment its target settles. Both-endpoints
/// pruning is unconditionally unobservable (property-pinned, both
/// readers).
pub fn compact_snooze_chains(reminders: &mut ReminderState) {
    let keep: Vec<ReminderSnoozeKey> = reminders
        .snoozes
        .iter()
        .filter(|(key, target)| {
            !(reminders.is_dismissed(&key.reminder, &key.occurrence)
                && reminders.is_dismissed(&key.reminder, target))
        })
        .map(|(key, _)| *key)
        .collect();
    reminders.snoozes.retain(|key, _| keep.contains(key));
}

/// Removes an alarm row and prunes its `Adhoc`-ref deliveries,
/// dismissals, and snooze links with it — the `DeleteReminderRule`
/// cascade shape, one definition site shared by the
/// [`DeleteAdhocAlarm`](crate::persistence::PersistenceAction::DeleteAdhocAlarm)
/// arm and [`prune_settled_alarms`] (nothing can re-fire from a pruned
/// map row).
pub(crate) fn remove_alarm(reminders: &mut ReminderState, id: AdhocAlarmId) {
    reminders.alarms.remove(&id);
    let reminder = ReminderRef::Adhoc(id);
    reminders.deliveries.retain(|d| d.reminder != reminder);
    reminders.dismissals.retain(|d| d.reminder != reminder);
    reminders.snoozes.retain(|key, _| key.reminder != reminder);
}

/// Prunes a habit's `Tracker`-ref deliveries, dismissals, and snooze
/// links (#504) — the [`remove_break_rule`] receipt-prune shape, minus
/// the row removal: the habit row is a tombstone, never a map delete
/// (history outlives the tracker; a resurrected row re-arms honestly).
/// One definition site, shared by the
/// [`UpsertHabit`](crate::persistence::PersistenceAction::UpsertHabit)
/// tombstone cascade.
pub(crate) fn remove_habit_nudge(reminders: &mut ReminderState, id: HabitId) {
    let reminder = ReminderRef::Tracker(id);
    reminders.deliveries.retain(|d| d.reminder != reminder);
    reminders.dismissals.retain(|d| d.reminder != reminder);
    reminders.snoozes.retain(|key, _| key.reminder != reminder);
}

/// Removes a break rule row and prunes its `Break`-ref deliveries,
/// dismissals, and snooze links with it — the [`remove_alarm`] shape,
/// one definition site shared by the
/// [`DeleteBreakRule`](crate::persistence::PersistenceAction::DeleteBreakRule)
/// arm and the planner cascade.
pub(crate) fn remove_break_rule(reminders: &mut ReminderState, id: BreakRuleId) {
    reminders.break_rules.remove(&id);
    let reminder = ReminderRef::Break(id);
    reminders.deliveries.retain(|d| d.reminder != reminder);
    reminders.dismissals.retain(|d| d.reminder != reminder);
    reminders.snoozes.retain(|key, _| key.reminder != reminder);
}

/// Prunes alarms whose effective occurrence is delivered **and**
/// dismissed: such an alarm is settled (the R3 two-fact split — the
/// delivery receipt alone is the per-device toast guard, not the
/// settle) and dead in both readers. Between fire and dismiss the row
/// and its delivery live: `active_notifications`' alarm arm is
/// reachable and `SnoozeReminder`/`CancelAdhocAlarm` on a fired alarm
/// resolve. The [`compact_snooze_chains`] sibling — the caller orders
/// it AFTER compaction so a just-settled chain reverts to its base
/// before the check reads it (the composition: both endpoints dismissed
/// → link compacts → effective reverts → base delivered ∧ dismissed →
/// alarm prunes). Pruning an alarm removes its deliveries, dismissals,
/// and snooze links with it. Unobservable in [`due_firings`] and
/// [`active_notifications`] (property-pinned).
pub fn prune_settled_alarms(reminders: &mut ReminderState) {
    let settled: Vec<AdhocAlarmId> = reminders
        .alarms
        .keys()
        .copied()
        .filter(|&id| {
            alarm_occurrence(reminders, id).is_some_and(|eff| {
                let reminder = ReminderRef::Adhoc(id);
                reminders.is_delivered(&reminder, &eff) && reminders.is_dismissed(&reminder, &eff)
            })
        })
        .collect();
    for id in settled {
        remove_alarm(reminders, id);
    }
}

/// Age horizon for the delivery-proof sweep ([`stale_deliveries`]): an
/// occurrence older than this is prunable once no reader consults its
/// row. One definition site, deliberately not a config knob — issue
/// #201 gates tuning on deployment table-size evidence that does not
/// exist yet; a fixed literal cannot fail, so there is no fallible
/// ceremony beyond the representability assert.
/// # Panics
/// Never: 90 days is within the representable range of `TimeDelta`
/// (checked construction; the `expect` documents the invariant).
#[must_use]
pub fn delivery_prune_age() -> chrono::TimeDelta {
    chrono::TimeDelta::try_days(90).expect("90 days is representable")
}

/// Delivery rows the evaluator can no longer consult whose occurrence is
/// older than `horizon` — the engine's prune emission set (issue #201:
/// a long-lived live task with a moving due date accumulates one row per
/// re-arm forever; this sweep bounds the set). A row `(r, O)` is
/// returned iff
///
/// - **age**: `O < now − horizon` — measured on the occurrence against a
///   live cutoff, not on the row's birth: on-time fires have birth-age
///   ≈ 0, so a birth-age rule would never prune the rows this sweep
///   exists for, and
/// - **unconsulted**: no reader output changes if the row vanishes.
///   Both [`due_firings`] and [`active_notifications`] consult a
///   delivery row only at `(reminder, current effective occurrence)`
///   behind the eligibility gates — so unconsulted is exactly: the
///   anchor fails its gates (missing/dead task, done, undated, muted;
///   missing alarm row) **or** the current effective occurrence differs
///   from `O`. A consulted row is never returned: the live occurrence's
///   receipt survives unconditionally (the at-most-once guard).
///
/// Pure in `(state, now)` — the caller owns the clock read. With state
/// fixed the returned set only grows as `now` advances (the age test
/// only widens), which the engine's re-sweep-every-tick failure
/// discipline rests on.
#[must_use]
#[allow(clippy::too_many_arguments)] // the pass-shaped parameter list, like the engine seams
pub fn stale_deliveries(
    tasks: &BTreeMap<TaskId, Task>,
    tracking: &TrackingState,
    habits: &HabitState,
    day: DayCalendar,
    reminders: &ReminderState,
    defaults: &ReminderDefaults,
    now: DateTime<Utc>,
    horizon: chrono::TimeDelta,
) -> BTreeSet<ReminderDelivery> {
    let unconsulted = |delivery: &ReminderDelivery| match delivery.reminder {
        ReminderRef::Adhoc(id) => {
            alarm_occurrence(reminders, id).is_none_or(|eff| eff != delivery.occurrence)
        }
        ReminderRef::Rule(id) => {
            let Some(rule) = reminders.rules.get(&id) else {
                return true; // a row-less ref is consulted by nobody
            };
            match rule.kind {
                // The due pass consults a delivery row at the current
                // effective occurrence behind the remindability gates —
                // the `Default` arm's gate parity exactly.
                ReminderKind::DueOffset(_) => {
                    unconsulted_task(delivery, Some(rule.task), tasks, reminders, defaults)
                }
                // An `At` rule's row is consulted behind the At pass's
                // own gate: live + open + unmuted (no due date involved
                // — `is_remindable` here would wrongly age out an
                // undated task's row while the receipt still guards the
                // toast).
                ReminderKind::At(_) => {
                    !at_rule_eligible(rule.task, tasks, &reminders.muted)
                        || at_rule_occurrence(reminders, id) != Some(delivery.occurrence)
                }
            }
        }
        ReminderRef::Default(task_id) => {
            unconsulted_task(delivery, Some(task_id), tasks, reminders, defaults)
        }
        // The break pass consults a delivery row at the snooze-walked
        // crossing (the same `(reminder, effective)` shape): a missing
        // rule row or a moved crossing ⇒ the row is unconsulted — the
        // `Adhoc` arm's gate parity exactly.
        ReminderRef::Break(id) => break_effective_occurrence(id, tracking, reminders, now)
            .is_none_or(|eff| eff != delivery.occurrence),
        // The tracker pass consults a delivery row at the snooze-walked
        // anchor reading (the same `(reminder, effective)` shape): a
        // missing habit row, a dead gate (tombstoned habit, cleared
        // anchor, quota met at the current window), or a moved reading
        // ⇒ the row is unconsulted — the `Break` arm's gate parity.
        ReminderRef::Tracker(id) => {
            let Some(habit) = habits.habits.get(&id) else {
                return true; // a row-less ref is consulted by nobody
            };
            if !tracker_eligible(habit, habits, day, now) {
                return true;
            }
            tracker_effective_occurrence(habit, day, reminders, now)
                .is_none_or(|eff| eff != delivery.occurrence)
        }
    };
    let Some(cutoff) = now.checked_sub_signed(horizon) else {
        // The cutoff underflows the representable range: nothing can be
        // older than it.
        return BTreeSet::new();
    };
    reminders
        .deliveries
        .iter()
        .filter(|d| d.occurrence < cutoff)
        .filter(|d| unconsulted(d))
        .copied()
        .collect()
}

/// The task-anchor half of the unconsulted test: the anchor must still
/// resolve to a live, open, due-dated, unmuted task whose current
/// effective occurrence is the row's occurrence (the [`due_firings`]
/// gate parity). Any miss ⇒ the row is unconsulted.
fn unconsulted_task(
    delivery: &ReminderDelivery,
    task_id: Option<TaskId>,
    tasks: &BTreeMap<TaskId, Task>,
    reminders: &ReminderState,
    defaults: &ReminderDefaults,
) -> bool {
    let Some(task_id) = task_id else {
        return true;
    };
    let Some(task) = tasks.get(&task_id) else {
        return true;
    };
    if !is_remindable(task) || reminders.muted.contains(&task_id) {
        return true;
    }
    reminders.effective_occurrence(&delivery.reminder, tasks, defaults) != Some(delivery.occurrence)
}

/// The instant an explicit rule fires at, given the task's current due
/// date. `None` ⇔ a due-anchored rule without a due date, a missing
/// task, or a fire instant outside the representable range (the
/// evaluator is total on arbitrary input). `At` rules ignore the due
/// date entirely — their occurrence is pure in the instant.
/// Pure in `(kind, duedate)`.
#[must_use]
pub fn occurrence_of(rule: &ReminderRule, duedate: Option<DateTime<Utc>>) -> Option<DateTime<Utc>> {
    match rule.kind {
        ReminderKind::DueOffset(offset) => {
            duedate.and_then(|d| d.checked_add_signed(offset.as_duration()))
        }
        ReminderKind::At(at) => Some(at.as_datetime()),
    }
}

/// Effective occurrence of one `At`-kinded rule: its absolute base
/// instant, or wherever the snooze chain has moved it — the
/// [`alarm_occurrence`] reading over rule rows. `None` ⇔ the row is
/// missing or the rule is `DueOffset`-kinded (whose occurrence needs
/// the task's due date — the [`effective_occurrence`] reading).
#[must_use]
pub fn at_rule_occurrence(reminders: &ReminderState, id: ReminderRuleId) -> Option<DateTime<Utc>> {
    let rule = reminders.rules.get(&id)?;
    match rule.kind {
        ReminderKind::At(at) => Some(walk_chain(
            at.as_datetime(),
            ReminderRef::Rule(id),
            &reminders.snoozes,
        )),
        ReminderKind::DueOffset(_) => None,
    }
}

/// Whether dismissing `occurrence` settles the `At`-kinded rule `id`:
/// the rule is `At`-kinded and the dismissed occurrence equals the
/// rule's current effective (snooze-walked) occurrence. The settle
/// condition the [`DismissReminder`](crate::messages::StateCommand::DismissReminder)
/// planner arm consults — a stale/base occurrence dismissal does NOT
/// settle (the snooze walk decides); a `DueOffset` rule never settles
/// by dismissal (it persists by design, re-arming with due changes).
#[must_use]
pub fn dismissal_settles_at_rule(
    reminders: &ReminderState,
    id: ReminderRuleId,
    occurrence: DateTime<Utc>,
) -> bool {
    at_rule_occurrence(reminders, id) == Some(occurrence)
}

/// Prunes `At`-kinded rules whose effective occurrence is delivered
/// **and** dismissed — the settled dismissal's post-batch backstop (the
/// [`prune_settled_alarms`] shape; the caller orders it AFTER compaction
/// and the alarms prune). Covers the shapes the planner-side settle
/// cannot have ordered: a synced-in dismissal folded by a batch,
/// degraded/offline corners. It removes **only the rule row**,
/// deliberately NOT the receipts: the receipts keep the pruned shape
/// re-fire-proof under any later document re-adoption
/// (`delivered ∧ dismissed` blocks the evaluator forever) and the
/// leftovers age out through the existing sweeps. `DueOffset` rules are
/// never in the pruned set (persist by design).
pub fn prune_settled_at_rules(reminders: &mut ReminderState) {
    let settled: Vec<ReminderRuleId> = reminders
        .rules
        .keys()
        .copied()
        .filter(|&id| {
            at_rule_occurrence(reminders, id).is_some_and(|eff| {
                let reminder = ReminderRef::Rule(id);
                reminders.is_delivered(&reminder, &eff) && reminders.is_dismissed(&reminder, &eff)
            })
        })
        .collect();
    for id in settled {
        reminders.rules.remove(&id);
    }
}

/// Effective occurrence of any reminder (explicit or default): the base
/// occurrence, or wherever the snooze chain has moved it. The chain walk
/// is cycle-bounded (a `visited` set): on a cyclic link chain —
/// unsanctionable data that no sanctioned write can produce — the walk
/// stops at the last node before the repeat, keeping the evaluator total
/// on arbitrary input.
#[must_use]
pub fn effective_occurrence(
    reminder: &ReminderRef,
    reminders: &ReminderState,
    tasks: &BTreeMap<TaskId, Task>,
    defaults: &ReminderDefaults,
) -> Option<DateTime<Utc>> {
    let base = base_occurrence(reminder, reminders, tasks, defaults)?;
    Some(walk_chain(base, *reminder, &reminders.snoozes))
}

/// The snooze-chain walk shared by every occurrence reader: follows
/// `(reminder, occurrence) → target` links from `base`, cycle-bounded
/// (a `visited` set — on a cyclic link chain, unsanctionable data no
/// sanctioned write can produce, the walk stops at the last node before
/// the repeat, keeping the reader total on arbitrary input). Pure
/// motion out of `effective_occurrence`.
fn walk_chain(
    base: DateTime<Utc>,
    reminder: ReminderRef,
    snoozes: &BTreeMap<ReminderSnoozeKey, DateTime<Utc>>,
) -> DateTime<Utc> {
    let mut effective = base;
    let mut visited = BTreeSet::new();
    visited.insert(base);
    while let Some(&target) = snoozes.get(&ReminderSnoozeKey {
        reminder,
        occurrence: effective,
    }) {
        if !visited.insert(target) {
            break;
        }
        effective = target;
    }
    effective
}

/// Effective occurrence of one adhoc alarm: its absolute `fire_at` base,
/// or wherever the snooze chain has moved it. The alarms-side reading
/// used by the settlement prune, the CLI list rows, and
/// [`notifications_for`]'s label lookup — no `tasks`/`defaults` context,
/// unlike [`effective_occurrence`]. `None` ⇔ the alarm row is missing.
#[must_use]
pub fn alarm_occurrence(reminders: &ReminderState, id: AdhocAlarmId) -> Option<DateTime<Utc>> {
    let base = reminders.alarms.get(&id)?.fire_at;
    Some(walk_chain(base, ReminderRef::Adhoc(id), &reminders.snoozes))
}

fn base_occurrence(
    reminder: &ReminderRef,
    reminders: &ReminderState,
    tasks: &BTreeMap<TaskId, Task>,
    defaults: &ReminderDefaults,
) -> Option<DateTime<Utc>> {
    match *reminder {
        ReminderRef::Rule(id) => {
            let rule = reminders.rules.get(&id)?;
            occurrence_of(rule, tasks.get(&rule.task)?.duedate)
        }
        ReminderRef::Default(task) => {
            let duedate = tasks.get(&task)?.duedate?;
            duedate.checked_add_signed(defaults.default_before.as_duration())
        }
        // Absolute: no arithmetic, so `None` is only the missing row.
        ReminderRef::Adhoc(id) => Some(reminders.alarms.get(&id)?.fire_at),
        // A break firing's occurrence derives from the tracking history
        // (`break_crossing`), a tracker nudge's from the habit row's
        // anchor inside the device's day window (`tracker_anchor_
        // occurrence`) — neither comes from reminder rows, so the
        // task/alarm passes here never produce these refs: the
        // totality `None` for hand-constructed refs (the dedicated
        // readers own them).
        ReminderRef::Break(_) | ReminderRef::Tracker(_) => None,
    }
}

/// The break pass's effective occurrence: the threshold-crossing
/// instant (derived from the tracking history at `now`), or wherever
/// the snooze chain has moved it. `None` ⇔ no crossing below the
/// threshold or the rule row is missing.
fn break_effective_occurrence(
    rule_id: BreakRuleId,
    tracking: &TrackingState,
    reminders: &ReminderState,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let rule = reminders.break_rules.get(&rule_id)?;
    let crossing = crate::tracking::break_crossing(tracking.entries.values(), rule.threshold, now)?;
    Some(walk_chain(
        crossing,
        ReminderRef::Break(rule_id),
        &reminders.snoozes,
    ))
}

/// The `At` pass's eligibility gate, shared by both readers
/// ([`at_rule_firings`] and [`stale_deliveries`]' consult test — one
/// definition of At eligibility, the break pass's discipline): the
/// rule's task must be live, open, and unmuted. **The due-date
/// requirement is deliberately dropped** — that is F25's root cause —
/// but live/open still gate (an `At` reminder on a done task is noise)
/// and mute still applies (mute is task-shaped: "stop nagging").
fn at_rule_eligible(
    task_id: TaskId,
    tasks: &BTreeMap<TaskId, Task>,
    muted: &BTreeSet<TaskId>,
) -> bool {
    tasks
        .get(&task_id)
        .is_some_and(|task| task.is_live() && task.is_open())
        && !muted.contains(&task_id)
}

/// The `At` firings: one per `At`-kinded rule whose effective
/// occurrence (the absolute instant, snooze-walked) satisfies the gate
/// — `delivered: false` for due eligibility, `true` for the active
/// surface. One definition of At firing, both readers. Independent of
/// `is_remindable`'s duedate requirement (the F25 fix); sorted by the
/// caller's `(occurrence, reminder)` sort.
fn at_rule_firings(
    tasks: &BTreeMap<TaskId, Task>,
    reminders: &ReminderState,
    now: DateTime<Utc>,
    delivered: bool,
) -> Vec<ReminderFiring> {
    let mut firings = Vec::new();
    for rule in reminders.rules.values() {
        let ReminderKind::At(_) = rule.kind else {
            continue;
        };
        let reminder = ReminderRef::Rule(rule.id);
        if let Some(effective) = at_rule_occurrence(reminders, rule.id)
            && at_rule_eligible(rule.task, tasks, &reminders.muted)
            && effective <= now
            && reminders.is_delivered(&reminder, &effective) == delivered
            && !reminders.is_dismissed(&reminder, &effective)
        {
            firings.push(ReminderFiring {
                reminder,
                anchor: ReminderAnchor::Task(rule.task),
                occurrence: effective,
            });
        }
    }
    firings
}

/// The break firings: one per break rule whose effective occurrence
/// (the stable threshold-crossing instant, snooze-walked) satisfies the
/// gate — `delivered: false` for due eligibility, `true` for the active
/// surface. One definition of break eligibility, both readers. Sorted
/// by `(occurrence, reminder)`.
fn break_firings(
    tracking: &TrackingState,
    reminders: &ReminderState,
    now: DateTime<Utc>,
    delivered: bool,
) -> Vec<ReminderFiring> {
    let mut firings = Vec::new();
    for &id in reminders.break_rules.keys() {
        let reminder = ReminderRef::Break(id);
        if let Some(effective) = break_effective_occurrence(id, tracking, reminders, now)
            && effective <= now
            && reminders.is_delivered(&reminder, &effective) == delivered
            && !reminders.is_dismissed(&reminder, &effective)
        {
            firings.push(ReminderFiring {
                reminder,
                anchor: ReminderAnchor::Break(id),
                occurrence: effective,
            });
        }
    }
    firings
}

/// The tracker nudge's effective occurrence: the anchor reading inside
/// the current day window (`tracker_anchor_occurrence`), gated by the
/// HF4 arm law (R-6/R-8) and snooze-walked like every family.
///
/// The gate lives in [`crate::habit::tracker_arm`]: with a
/// scheduled-day set the nudge is armed **only on the scheduled days**
/// (US-5 AC-2 — each armed day reads its own day-anchored occurrence,
/// quota-gated as today; pre-schedule days are by construction not
/// scheduled); without a set the O-1 anchor-day gate holds
/// byte-identically. An override re-derives the armed day from its
/// base ([`NudgeBase::NudgeDay`] default / [`NudgeBase::PeriodStart`])
/// shifted by its offset, and supplies the fallback time-of-day when
/// the habit carries no `anchor_time` (US-6 AC-4). The gate decides
/// WHEN only (`tracker_eligible` stays the quota gate; the snooze walk
/// reads the map after the gate). Nudges stay disarmed while paused —
/// the HF1 wiring landed (the `paused_until` gate inside
/// `tracker_eligible`).
///
/// `None` ⇔ the habit row is missing or tombstoned, or today is not
/// an armed day (`tracker_arm`'s `None` legs: no anchor and no
/// override, or the day gate closed) — the reader is total on
/// arbitrary input.
fn tracker_effective_occurrence(
    habit: &Habit,
    day: DayCalendar,
    reminders: &ReminderState,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    if !habit.is_live() {
        return None;
    }
    // HF4 (R-6/R-8): the whole WHEN decision is the domain's pure
    // `tracker_arm` — the day-set membership gate (each scheduled day,
    // no other), the override's base/offset, and the time-of-day
    // fallback (`anchor_time` else the override's own `time`). With no
    // day set and no override it is byte-identical to the pre-HF4
    // gate (`today ≥ nudge_day` at the `anchor_time`); a habit with
    // neither anchor nor override never arms (`tracker_arm` → `None`).
    // The quota gate stays here (WHETHER); the snooze walk reads the
    // map after the gate.
    let arm_time = crate::habit::tracker_arm(
        habit,
        crate::habit::WindowStart::of_period(habit.target.kind(), day.today(now)),
        day.today(now),
    )?;
    let base = crate::habit::tracker_anchor_occurrence(arm_time, day.today(now), day);
    Some(walk_chain(
        base,
        ReminderRef::Tracker(habit.id),
        &reminders.snoozes,
    ))
}

/// The tracker pass's eligibility gate, shared by both readers
/// ([`tracker_firings`] and [`stale_deliveries`]' consult test — one
/// definition of tracker eligibility): the habit is live, anchored, and
/// its *current period's* quota is unmet. The gate decides WHEN only —
/// it reads the log the way `break_crossing` reads entries, never
/// insistence. Mute does not apply (the muted set is task-shaped; the
/// tracker's off-switch is clearing the anchor).
fn tracker_eligible(
    habit: &Habit,
    habits: &HabitState,
    day: DayCalendar,
    now: DateTime<Utc>,
) -> bool {
    if !habit.is_live() || habit.anchor_time.is_none() {
        return false;
    }
    let today = day.today(now);
    // The pause disarms the nudge while it stands (HF1, 2026-11-21;
    // the containment rewrite, D-e7): a pause whose span contains the
    // reading instant arms no tracker nudge (`habit_is_paused_at`,
    // the one-question predicate). A *scheduled* pause keeps nudges
    // armed until its start instant — containment at `now` is a pure
    // read, no sweep. Date-only legacy rows (span `None`) keep the
    // old date law verbatim (`until >= today`) — the D6-compat
    // fallback (D-e6.4). A lapsed pause re-arms honestly either way
    // (no stored arm/disarm state).
    let paused_now = crate::habit::habit_is_paused_at(habit, now)
        || (habit.pause_span.is_none() && habit.paused_until.is_some_and(|until| until >= today));
    if paused_now {
        return false;
    }
    let window = WindowStart::of_period(habit.target.kind(), today);
    // The chunk-5 re-key (#1519): the quota gate reads the derived
    // count of the current canonical window, never the stored mirror.
    let count = crate::habit_event::derive_window_counts(habit, habits.events.values(), day)
        .get(&window)
        .copied()
        .unwrap_or(0);
    count < habit.target.quota().get()
}

/// The tracker firings: one per live, anchored habit whose current
/// period's quota is unmet and whose effective occurrence (the stable
/// anchor reading inside the current day window, snooze-walked)
/// satisfies the gate — `delivered: false` for due eligibility, `true`
/// for the active surface. One definition of tracker eligibility, both
/// readers. Sorted by `(occurrence, reminder)` at the composed callers.
fn tracker_firings(
    habits: &HabitState,
    reminders: &ReminderState,
    day: DayCalendar,
    now: DateTime<Utc>,
    delivered: bool,
) -> Vec<ReminderFiring> {
    let mut firings = Vec::new();
    for habit in habits.habits.values() {
        let reminder = ReminderRef::Tracker(habit.id);
        if let Some(effective) = tracker_effective_occurrence(habit, day, reminders, now)
            && tracker_eligible(habit, habits, day, now)
            && effective <= now
            && reminders.is_delivered(&reminder, &effective) == delivered
            && !reminders.is_dismissed(&reminder, &effective)
        {
            firings.push(ReminderFiring {
                reminder,
                anchor: ReminderAnchor::Tracker(habit.id),
                occurrence: effective,
            });
        }
    }
    firings
}

/// Everything that must fire at `now`: explicit rules plus implicit
/// defaults, occurrence-keyed, snooze- and mute-aware — plus the
/// standalone alarms (eligibility = alarms-map membership; mute does
/// not apply to alarms, cancel is their off-switch), the break rules
/// (eligibility = the threshold crossing, D-9's third pass), and the
/// tracker nudges (eligibility = the anchored quota gate, #504's
/// fourth pass). Sorted by `(occurrence, reminder)` — a total order, so
/// output is fully deterministic.
///
/// Task-side eligibility: the task must be live and open with a due date
/// and not muted; a task's explicit rules (in rule-id order) replace its
/// implicit default. A reminder fires iff its effective occurrence is ≤
/// `now` and neither delivered nor dismissed (the local receipt guards
/// the OS toast on this device; a dismissal — local or synced-in —
/// suppresses the occurrence everywhere, R3).
/// The task-side `(task, reminder)` candidate pairs every evaluator
/// pass consults ([`due_firings`], [`active_notifications`],
/// [`next_due_instant`]): the implicit default when the task holds no
/// explicit rules, else one pair per rule (explicit replaces default —
/// derived, nothing stored). Eligibility: remindable (live, open,
/// due-anchored) and unmuted.
fn task_side_candidates(
    tasks: &BTreeMap<TaskId, Task>,
    reminders: &ReminderState,
) -> Vec<(TaskId, ReminderRef)> {
    let mut pairs = Vec::new();
    for task in tasks.values() {
        if !is_remindable(task) || reminders.muted.contains(&task.id) {
            continue;
        }
        let rules: Vec<&ReminderRule> = reminders
            .rules
            .values()
            .filter(|rule| rule.task == task.id)
            .collect();
        let candidates: Vec<ReminderRef> = if rules.is_empty() {
            vec![ReminderRef::Default(task.id)]
        } else {
            rules.iter().map(|r| ReminderRef::Rule(r.id)).collect()
        };
        pairs.extend(candidates.into_iter().map(|reminder| (task.id, reminder)));
    }
    pairs
}

#[must_use]
pub fn due_firings(
    tasks: &BTreeMap<TaskId, Task>,
    tracking: &TrackingState,
    habits: &HabitState,
    day: DayCalendar,
    reminders: &ReminderState,
    defaults: &ReminderDefaults,
    now: DateTime<Utc>,
) -> Vec<ReminderFiring> {
    let mut firings = Vec::new();
    for (task_id, reminder) in task_side_candidates(tasks, reminders) {
        if let Some(effective) = reminders.effective_occurrence(&reminder, tasks, defaults)
            && effective <= now
            && !reminders.is_delivered(&reminder, &effective)
            && !reminders.is_dismissed(&reminder, &effective)
        {
            firings.push(ReminderFiring {
                reminder,
                anchor: ReminderAnchor::Task(task_id),
                occurrence: effective,
            });
        }
    }
    // The alarms pass: map membership is liveness, no mute check (the
    // muted set is task-shaped; cancel removes the row).
    for &id in reminders.alarms.keys() {
        if let Some(effective) = alarm_occurrence(reminders, id)
            && effective <= now
            && !reminders.is_delivered(&ReminderRef::Adhoc(id), &effective)
            && !reminders.is_dismissed(&ReminderRef::Adhoc(id), &effective)
        {
            firings.push(ReminderFiring {
                reminder: ReminderRef::Adhoc(id),
                anchor: ReminderAnchor::Alarm(id),
                occurrence: effective,
            });
        }
    }
    // The break pass (D-9): the same eligibility shape over the
    // tracking history. The `At` pass beside it (F25): the same
    // eligibility shape over the absolute-instant rules — due-date
    // independent, live/open/muted gated. The tracker pass (#504): the
    // same eligibility shape over the anchored-habit quota gate. Every
    // concatenation preserves the total order via the sort below.
    firings.extend(break_firings(tracking, reminders, now, false));
    firings.extend(at_rule_firings(tasks, reminders, now, false));
    firings.extend(tracker_firings(habits, reminders, day, now, false));
    firings.sort_by_key(|f| (f.occurrence, f.reminder));
    firings
}

/// The earliest instant `t ≥ now` at which [`due_firings`] can become
/// non-empty — `Some(now)` when firings are already due (the engine's
/// wake-at-boot path), `None` when no candidate exists (the engine then
/// rides its tick cadence alone). The deadline-driven firing loop's
/// pure query: the engine sleeps until `min(next_due_instant, now +
/// tick)` instead of the raw tick.
///
/// The exact mirror of [`due_firings`]' eligibility, family for family:
/// every candidate pair `(reminder, effective occurrence)` the firing
/// evaluation could consult is collected under the same gates, keeping
/// only occurrences strictly in the future that are neither delivered
/// nor dismissed (receipts are keyed by the effective occurrence and
/// change only via engine writes, so the predicate is stable between
/// wakes). Two now-dependent shapes get explicit treatment:
///
/// - **Break rules**: the threshold-crossing instant is read at a
///   horizon beyond every span edge plus a full threshold of accrual —
///   the unclipped accrual curve's true first touch — because an open
///   work entry keeps accruing past `now` and a mid-window crossing the
///   at-`now` read cannot see would otherwise be woken late. The
///   evaluator agrees with this reading at every later instant (its
///   per-`now` clipping is a prefix of the same curve).
/// - **Tracker nudges**: the anchor is read inside the current day
///   window at `now`; the next day-boundary instant joins the
///   candidate set whenever a live anchored habit exists, because the
///   window/quota gate rolls at the boundary and a nudge can become due
///   exactly there without any occurrence crossing.
///
/// The property suite ties this query to [`due_firings`] on the same
/// generator (never-late, prompt-at-now, tightness-with-the-day-
/// exception); the engine additionally keeps its tick as the
/// correctness net — the deadline is a latency optimization, never
/// load-bearing.
#[must_use]
pub fn next_due_instant(
    tasks: &BTreeMap<TaskId, Task>,
    tracking: &TrackingState,
    habits: &HabitState,
    day: DayCalendar,
    reminders: &ReminderState,
    defaults: &ReminderDefaults,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    if !due_firings(tasks, tracking, habits, day, reminders, defaults, now).is_empty() {
        return Some(now);
    }
    let mut best: Option<DateTime<Utc>> = None;
    let mut consider = |candidate: DateTime<Utc>| {
        if candidate > now && best.is_none_or(|earliest| candidate < earliest) {
            best = Some(candidate);
        }
    };
    // Task side: the implicit default, or the task's explicit rules in
    // the evaluator's candidates shape (explicit replaces default).
    for (_, reminder) in task_side_candidates(tasks, reminders) {
        if let Some(effective) = reminders.effective_occurrence(&reminder, tasks, defaults)
            && !reminders.is_delivered(&reminder, &effective)
            && !reminders.is_dismissed(&reminder, &effective)
        {
            consider(effective);
        }
    }
    // The `At` pass: absolute-instant rules, due-date independent,
    // live/open/unmuted gated exactly like [`at_rule_firings`].
    for rule in reminders.rules.values() {
        if !matches!(rule.kind, ReminderKind::At(_))
            || !at_rule_eligible(rule.task, tasks, &reminders.muted)
        {
            continue;
        }
        let reminder = ReminderRef::Rule(rule.id);
        if let Some(effective) = at_rule_occurrence(reminders, rule.id)
            && !reminders.is_delivered(&reminder, &effective)
            && !reminders.is_dismissed(&reminder, &effective)
        {
            consider(effective);
        }
    }
    // The alarms pass: map membership is eligibility, no mute check.
    for &id in reminders.alarms.keys() {
        let reminder = ReminderRef::Adhoc(id);
        if let Some(effective) = alarm_occurrence(reminders, id)
            && !reminders.is_delivered(&reminder, &effective)
            && !reminders.is_dismissed(&reminder, &effective)
        {
            consider(effective);
        }
    }
    // The break pass: the unclipped curve's first touch (see the doc
    // comment for why the at-`now` read is not enough).
    for rule in reminders.break_rules.values() {
        if let Some(crossing) = break_crossing_at_horizon(tracking, rule, now) {
            let reminder = ReminderRef::Break(rule.id);
            let effective = walk_chain(crossing, reminder, &reminders.snoozes);
            if !reminders.is_delivered(&reminder, &effective)
                && !reminders.is_dismissed(&reminder, &effective)
            {
                consider(effective);
            }
        }
    }
    // The tracker pass: the anchor inside the current day window, gated
    // on the current period's quota (the same gate both readers use).
    for habit in habits.habits.values() {
        if tracker_eligible(habit, habits, day, now)
            && let Some(effective) = tracker_effective_occurrence(habit, day, reminders, now)
        {
            let reminder = ReminderRef::Tracker(habit.id);
            if !reminders.is_delivered(&reminder, &effective)
                && !reminders.is_dismissed(&reminder, &effective)
            {
                consider(effective);
            }
        }
    }
    // The day-boundary floor: only an anchored live habit makes the
    // boundary a real candidate (the window/quota roll is the only
    // family that can become due there without a crossing); an
    // all-quiet state returns `None` and the engine rides its tick.
    if habits
        .habits
        .values()
        .any(|habit| habit.is_live() && crate::habit::tracker_arm_time(habit).is_some())
    {
        consider(day.next_boundary(now));
    }
    best
}

/// The unclipped accrual curve's first threshold touch for one break
/// rule: [`break_crossing`] evaluated at a horizon beyond every span
/// edge plus a full threshold of accrual. A work span that is open (or
/// future-dated) keeps accruing past `now`, so the at-`now` clipping
/// can miss a touch that lands strictly in the future; the horizon
/// read sees the whole future the evaluator's per-instant clipping
/// would ever reveal, and the evaluator at any `t ≥ touch` reproduces
/// the same instant (its curve is a prefix of the unclipped one).
/// `None` ⇔ the curve never touches the threshold, or the horizon
/// arithmetic saturates (a span edge beyond chrono's range — the same
/// totality posture as the evaluator's checked occurrence arithmetic).
fn break_crossing_at_horizon(
    tracking: &TrackingState,
    rule: &BreakRule,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let mut latest_edge = now;
    for entry in tracking.entries.values() {
        if let Some(end) = entry.end {
            latest_edge = latest_edge.max(end);
        }
        latest_edge = latest_edge.max(entry.start);
    }
    let day = chrono::TimeDelta::try_days(1)?;
    let horizon = latest_edge
        .checked_add_signed(rule.threshold.as_duration())
        .and_then(|edge| edge.checked_add_signed(day))?;
    break_crossing(tracking.entries.values(), rule.threshold, horizon)
}

/// The in-app notification surface (R3, design D-6): one
/// [`Notification`] per occurrence this device **fired** (a delivery
/// receipt exists for `(reminder, effective occurrence)`) that is **not
/// dismissed** — derived at read time, never stored, so nothing can
/// drift. The pure view the dumb presentation client reads (exactly like
/// [`overdue_tasks`]) and the Mark Done planner consults for the
/// currently-active occurrences its dismissal rows must cover (one
/// definition, two consumers).
///
/// Eligibility mirrors [`due_firings`]: the anchor must still resolve
/// (a live, open, due-anchored task; or a live alarm row) and mute hides
/// a task's notifications while it holds (mute = stop nagging; the
/// receipts survive, so un-muting restores the surface). A dismissed
/// occurrence never returns — there is no un-dismiss. Sorted by
/// `(occurrence, reminder)` — the house deterministic order.
#[must_use]
pub fn active_notifications(
    tasks: &BTreeMap<TaskId, Task>,
    tracking: &TrackingState,
    habits: &HabitState,
    day: DayCalendar,
    reminders: &ReminderState,
    defaults: &ReminderDefaults,
    now: DateTime<Utc>,
) -> Vec<Notification> {
    let mut firings = Vec::new();
    for (task_id, reminder) in task_side_candidates(tasks, reminders) {
        if let Some(effective) = reminders.effective_occurrence(&reminder, tasks, defaults)
            && effective <= now
            && reminders.is_delivered(&reminder, &effective)
            && !reminders.is_dismissed(&reminder, &effective)
        {
            firings.push(ReminderFiring {
                reminder,
                anchor: ReminderAnchor::Task(task_id),
                occurrence: effective,
            });
        }
    }
    for &id in reminders.alarms.keys() {
        if let Some(effective) = alarm_occurrence(reminders, id)
            && effective <= now
            && reminders.is_delivered(&ReminderRef::Adhoc(id), &effective)
            && !reminders.is_dismissed(&ReminderRef::Adhoc(id), &effective)
        {
            firings.push(ReminderFiring {
                reminder: ReminderRef::Adhoc(id),
                anchor: ReminderAnchor::Alarm(id),
                occurrence: effective,
            });
        }
    }
    // The break pass: delivered ∧ ¬dismissed occurrences stay on the
    // surface (the same gate as every other family). The `At` pass
    // beside it, same gate. The tracker pass (#504), same gate.
    firings.extend(break_firings(tracking, reminders, now, true));
    firings.extend(at_rule_firings(tasks, reminders, now, true));
    firings.extend(tracker_firings(habits, reminders, day, now, true));
    firings.sort_by_key(|f| (f.occurrence, f.reminder));
    notifications_for(&firings, tasks, habits, reminders)
}

/// Kiosk banner: live, open tasks with due date < `now`, in canonical
/// order (`(order, id)` — the `AppState::live_tasks` comparator).
/// Ignores rules, deliveries, snoozes, and mute — board truth, not
/// nagging policy.
#[must_use]
pub fn overdue_tasks(tasks: &BTreeMap<TaskId, Task>, now: DateTime<Utc>) -> Vec<&Task> {
    filter_sorted(tasks, |t| {
        t.is_live() && t.is_open() && t.duedate.is_some_and(|d| d < now)
    })
}

/// Desktop "due soon" strip: same eligibility, due date in
/// `(now, now + horizon]`. A horizon beyond the representable range is
/// saturated to it (the strip degrades to "everything ahead", never a
/// panic — chunk 3 feeds this from user config).
#[must_use]
pub fn due_soon(
    tasks: &BTreeMap<TaskId, Task>,
    now: DateTime<Utc>,
    horizon: chrono::TimeDelta,
) -> Vec<&Task> {
    let limit = now
        .checked_add_signed(horizon)
        .unwrap_or(DateTime::<Utc>::MAX_UTC);
    filter_sorted(tasks, |t| {
        t.is_live() && t.is_open() && t.duedate.is_some_and(|d| d > now && d <= limit)
    })
}

/// The firing/banner eligibility filter: not tombstoned, not completed,
/// has a due date. Mute is a firings-only concern and lives in
/// [`due_firings`].
fn is_remindable(task: &Task) -> bool {
    task.is_live() && task.is_open() && task.duedate.is_some()
}

/// What one [`import_deliveries`] pass did (the
/// [`crate::reflection::ReflectionImport`] shape): the persistence
/// batch (every action is `RecordReminderDelivery` — the import
/// persists through the same action the fire path uses, no new action
/// kind) and the per-row verdict counts.
#[derive(Debug, Default, PartialEq)]
pub struct DeliveryImport {
    /// `RecordReminderDelivery` per applied row, in input order.
    pub actions: Vec<crate::persistence::PersistenceAction>,
    /// Rows that changed the home.
    pub applied: usize,
    /// Proofs whose `(reminder, occurrence)` key the home already
    /// settled — a re-delivered proof is a no-op (the set-union
    /// idempotence).
    pub skipped_duplicate: usize,
}

/// Folds imported delivery proofs into the reminder home (DR-9 D-BF3).
/// **Set-union on the `(reminder, occurrence)` key**: a proof is
/// adopted iff no local row settles that occurrence yet — first write
/// wins, exactly the `RecordReminderDelivery` apply guard, so
/// replaying the emitted actions lands the same home (the
/// actions-mirror-state law). A re-delivered proof is a no-op and an
/// out-of-order report converges: membership, not recency — the
/// `delivered_at` leg is per-device fact detail, never a rank.
/// Emission scope: only `Rule`- and `Break`-ref proofs ever arrive
/// (the wire filter mirrors the dismissals split law); the fold
/// accepts whatever the report carries. Pure otherwise; reads no
/// clock.
pub fn import_deliveries(state: &mut ReminderState, proofs: &[ReminderDelivery]) -> DeliveryImport {
    let mut report = DeliveryImport::default();
    for proof in proofs {
        if state.is_delivered(&proof.reminder, &proof.occurrence) {
            report.skipped_duplicate += 1;
            continue;
        }
        state.deliveries.insert(*proof);
        report
            .actions
            .push(crate::persistence::PersistenceAction::RecordReminderDelivery(*proof));
        report.applied += 1;
    }
    report
}

/// Shared banner/strip filter + the canonical `(order, id)` sort. Pinned
/// by property to `AppState::live_tasks`' comparator.
fn filter_sorted(tasks: &BTreeMap<TaskId, Task>, keep: impl Fn(&Task) -> bool) -> Vec<&Task> {
    let mut picked: Vec<&Task> = tasks.values().filter(|t| keep(t)).collect();
    picked.sort_by_key(|t| (t.order, t.id));
    picked
}

#[cfg(test)]
mod import_deliveries_tests {
    use super::*;
    use crate::persistence::apply_actions;
    use chrono::TimeZone;

    fn ts(secs: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn proof(occurrence: i64, delivered_at: i64) -> ReminderDelivery {
        ReminderDelivery {
            reminder: ReminderRef::Rule(ReminderRuleId::from(uuid::Uuid::from_u128(0x2f_1a))),
            occurrence: ts(occurrence),
            delivered_at: ts(delivered_at),
        }
    }

    /// A fresh occurrence adopts and emits the existing set-union
    /// action — the import persists through the fire path's action, no
    /// new action kind.
    #[test]
    fn a_fresh_proof_adopts_and_emits_record_delivery() {
        let mut home = ReminderState::default();
        let report = import_deliveries(&mut home, &[proof(1_000, 2_000)]);
        assert_eq!(report.applied, 1);
        assert_eq!(report.skipped_duplicate, 0);
        assert!(home.is_delivered(&proof(1_000, 2_000).reminder, &ts(1_000)));
        assert_eq!(report.actions.len(), 1);
        assert_eq!(
            report.actions[0],
            crate::persistence::PersistenceAction::RecordReminderDelivery(proof(1_000, 2_000))
        );
    }

    /// THE PIN: a re-delivered proof is a no-op — the second report's
    /// row (and any replay) never re-applies, never re-stamps.
    #[test]
    fn a_redelivered_proof_is_a_no_op() {
        let mut home = ReminderState::default();
        import_deliveries(&mut home, &[proof(1_000, 2_000)]);
        let replay = import_deliveries(&mut home, &[proof(1_000, 2_000)]);
        let from_other_device = import_deliveries(&mut home, &[proof(1_000, 9_999)]);
        assert_eq!(replay.applied, 0);
        assert_eq!(replay.skipped_duplicate, 1);
        assert_eq!(from_other_device.applied, 0);
        assert_eq!(home.deliveries.len(), 1);
    }

    /// THE PIN: an out-of-order report converges — whichever report
    /// arrives first settles the occurrence; the other is the
    /// duplicate skip. Membership, not recency.
    #[test]
    fn an_out_of_order_report_converges() {
        let early = proof(1_000, 2_000);
        let late = proof(1_000, 5_000);
        let mut forward = ReminderState::default();
        let forward_report = import_deliveries(&mut forward, &[early, late]);
        let mut backward = ReminderState::default();
        let backward_report = import_deliveries(&mut backward, &[late, early]);
        assert_eq!(forward_report.applied, 1);
        assert_eq!(backward_report.applied, 1);
        assert!(forward.is_delivered(&early.reminder, &ts(1_000)));
        assert!(backward.is_delivered(&early.reminder, &ts(1_000)));
        assert_eq!(forward.deliveries.len(), 1);
        assert_eq!(backward.deliveries.len(), 1);
    }

    /// Distinct occurrences are independent rows (the occurrence key,
    /// not the rule alone).
    #[test]
    fn distinct_occurrences_union_independently() {
        let mut home = ReminderState::default();
        let report = import_deliveries(&mut home, &[proof(1_000, 2_000), proof(3_000, 4_000)]);
        assert_eq!(report.applied, 2);
        assert_eq!(home.deliveries.len(), 2);
    }

    /// The emitted batch replays to exactly the folded home through
    /// `apply_actions` (the actions-mirror-state law).
    #[test]
    fn the_emitted_batch_replays_to_the_folded_home() {
        let mut home = ReminderState::default();
        let report = import_deliveries(&mut home, &[proof(1_000, 2_000), proof(3_000, 4_000)]);
        let mut state = crate::persistence::PersistedState::default();
        apply_actions(&mut state, &report.actions);
        assert_eq!(state.reminders.deliveries, home.deliveries);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support;
    use chrono::TimeZone;
    use proptest::prelude::*;

    fn ts(secs: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn day() -> crate::days::DayCalendar {
        crate::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        }
    }

    fn ref_of(raw: u128) -> ReminderRef {
        ReminderRef::Rule(ReminderRuleId::from(uuid::Uuid::from_u128(raw)))
    }

    #[test]
    fn reminder_kind_discriminant_pair_pins_the_stored_tags() {
        let due_offset = ReminderKind::DueOffset(
            ReminderOffset::before(chrono::TimeDelta::try_minutes(-10).unwrap()).unwrap(),
        );
        let at = ReminderKind::At(AtInstant::whole_second(ts(100)).unwrap());
        assert_eq!(due_offset.discriminant_text_form(), "due_offset");
        assert_eq!(at.discriminant_text_form(), "at");
        assert_eq!(
            ReminderKind::parse_discriminant_text_form("due_offset"),
            Some(false)
        );
        assert_eq!(ReminderKind::parse_discriminant_text_form("at"), Some(true));
        assert_eq!(ReminderKind::parse_discriminant_text_form(""), None);
        assert_eq!(ReminderKind::parse_discriminant_text_form("At"), None);
    }

    // ---- Evaluation (P1-P4, P7, P8) -----------------------------------

    fn live_task(raw: u128, duedate: Option<DateTime<Utc>>, order: i64) -> Task {
        Task {
            id: TaskId::from(uuid::Uuid::from_u128(raw)),
            remote: None,
            title: format!("task {raw}"),
            description: String::new(),
            duedate,
            scheduled: None,
            done: None,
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
            clocks: crate::entities::TaskClocks {
                title: ts(100),
                description: ts(100),
                duedate: ts(100),
                scheduled: ts(100),
                done: ts(100),
                position: ts(100),
                effort: ts(100),
                importance: ts(100),
                urgency: ts(100),
                recur: ts(100),
                kind: ts(100),

                archived: ts(100),
                deleted: ts(100),
            },
            authors: crate::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        }
    }

    /// The evaluation-proptest input: referentially-consistent
    /// `(tasks, reminders)` plus injected defaults and `now`.
    fn eval_input() -> impl proptest::strategy::Strategy<
        Value = (
            std::collections::BTreeMap<TaskId, Task>,
            ReminderState,
            ReminderDefaults,
            DateTime<Utc>,
        ),
    > {
        (
            test_support::app_state_strategy(),
            test_support::reminder_offset_strategy(),
            test_support::timestamp_strategy(),
        )
            .prop_map(|(app, offset, now)| {
                let reminders = app.reminders.clone();
                (
                    app.tasks.clone(),
                    reminders,
                    ReminderDefaults {
                        default_before: offset,
                    },
                    now,
                )
            })
    }

    /// Independent re-derivation of the eligible set: does not call
    /// `effective_occurrence` or `due_firings` — walks base occurrence
    /// and the snooze chain by hand.
    fn expected_firings(
        tasks: &std::collections::BTreeMap<TaskId, Task>,
        reminders: &ReminderState,
        defaults: &ReminderDefaults,
        now: DateTime<Utc>,
    ) -> Vec<(DateTime<Utc>, ReminderRef)> {
        let mut expected = Vec::new();
        for task in tasks.values() {
            if !(task.is_live() && task.is_open() && task.duedate.is_some()) {
                continue;
            }
            if reminders.muted.contains(&task.id) {
                continue;
            }
            let mut rule_refs: Vec<ReminderRef> = reminders
                .rules
                .values()
                .filter(|r| r.task == task.id)
                .map(|r| ReminderRef::Rule(r.id))
                .collect();
            if rule_refs.is_empty() {
                rule_refs.push(ReminderRef::Default(task.id));
            }
            for reminder in rule_refs {
                let base = match reminder {
                    ReminderRef::Rule(id) => {
                        let Some(rule) = reminders.rules.get(&id) else {
                            continue;
                        };
                        let Some(duedate) = tasks.get(&rule.task).and_then(|t| t.duedate) else {
                            continue;
                        };
                        duedate + offset_of(rule)
                    }
                    ReminderRef::Default(task_id) => {
                        let Some(duedate) = tasks.get(&task_id).and_then(|t| t.duedate) else {
                            continue;
                        };
                        duedate + defaults.default_before.as_duration()
                    }
                    ReminderRef::Adhoc(_) | ReminderRef::Break(_) | ReminderRef::Tracker(_) => {
                        continue;
                    }
                };
                // Hand-rolled snooze walk (stops at first repeat).
                let mut effective = base;
                let mut seen = BTreeSet::from([base]);
                while let Some(&target) = reminders.snoozes.get(&ReminderSnoozeKey {
                    reminder,
                    occurrence: effective,
                }) {
                    if !seen.insert(target) {
                        break;
                    }
                    effective = target;
                }
                if effective <= now
                    && !reminders.is_delivered(&reminder, &effective)
                    && !reminders.is_dismissed(&reminder, &effective)
                {
                    expected.push((effective, reminder));
                }
            }
        }
        // The alarms loop: absolute base, same walk, same gate; mute
        // does not apply.
        for (&id, alarm) in &reminders.alarms {
            let reminder = ReminderRef::Adhoc(id);
            let mut effective = alarm.fire_at;
            let mut seen = BTreeSet::from([alarm.fire_at]);
            while let Some(&target) = reminders.snoozes.get(&ReminderSnoozeKey {
                reminder,
                occurrence: effective,
            }) {
                if !seen.insert(target) {
                    break;
                }
                effective = target;
            }
            if effective <= now
                && !reminders.is_delivered(&reminder, &effective)
                && !reminders.is_dismissed(&reminder, &effective)
            {
                expected.push((effective, reminder));
            }
        }
        expected.sort();
        expected
    }

    /// Independent re-derivation of the active-notification surface: does
    /// not call `effective_occurrence` or `active_notifications` — walks
    /// base occurrence and the snooze chain by hand, gates on
    /// delivered ∧ ¬dismissed, resolves titles from the task/alarm rows,
    /// and skips missing anchors (the `notifications_for` contract).
    #[allow(clippy::too_many_lines)] // the independent re-derivation is the point
    fn expected_active(
        tasks: &std::collections::BTreeMap<TaskId, Task>,
        reminders: &ReminderState,
        defaults: &ReminderDefaults,
        now: DateTime<Utc>,
    ) -> Vec<Notification> {
        let mut expected = Vec::new();
        let mut active: Vec<(DateTime<Utc>, ReminderRef, ReminderAnchor)> = Vec::new();
        for task in tasks.values() {
            if !(task.is_live() && task.is_open() && task.duedate.is_some()) {
                continue;
            }
            if reminders.muted.contains(&task.id) {
                continue;
            }
            let mut rule_refs: Vec<ReminderRef> = reminders
                .rules
                .values()
                .filter(|r| r.task == task.id)
                .map(|r| ReminderRef::Rule(r.id))
                .collect();
            if rule_refs.is_empty() {
                rule_refs.push(ReminderRef::Default(task.id));
            }
            for reminder in rule_refs {
                let base = match reminder {
                    ReminderRef::Rule(id) => {
                        let Some(rule) = reminders.rules.get(&id) else {
                            continue;
                        };
                        let Some(duedate) = tasks.get(&rule.task).and_then(|t| t.duedate) else {
                            continue;
                        };
                        duedate + offset_of(rule)
                    }
                    ReminderRef::Default(task_id) => {
                        let Some(duedate) = tasks.get(&task_id).and_then(|t| t.duedate) else {
                            continue;
                        };
                        duedate + defaults.default_before.as_duration()
                    }
                    ReminderRef::Adhoc(_) | ReminderRef::Break(_) | ReminderRef::Tracker(_) => {
                        continue;
                    }
                };
                let mut effective = base;
                let mut seen = BTreeSet::from([base]);
                while let Some(&target) = reminders.snoozes.get(&ReminderSnoozeKey {
                    reminder,
                    occurrence: effective,
                }) {
                    if !seen.insert(target) {
                        break;
                    }
                    effective = target;
                }
                if effective <= now
                    && reminders.is_delivered(&reminder, &effective)
                    && !reminders.is_dismissed(&reminder, &effective)
                {
                    active.push((effective, reminder, ReminderAnchor::Task(task.id)));
                }
            }
        }
        for (&id, alarm) in &reminders.alarms {
            let reminder = ReminderRef::Adhoc(id);
            let mut effective = alarm.fire_at;
            let mut seen = BTreeSet::from([alarm.fire_at]);
            while let Some(&target) = reminders.snoozes.get(&ReminderSnoozeKey {
                reminder,
                occurrence: effective,
            }) {
                if !seen.insert(target) {
                    break;
                }
                effective = target;
            }
            if effective <= now
                && reminders.is_delivered(&reminder, &effective)
                && !reminders.is_dismissed(&reminder, &effective)
            {
                active.push((effective, reminder, ReminderAnchor::Alarm(id)));
            }
        }
        active.sort();
        for (occurrence, reminder, anchor) in active {
            let title = match anchor {
                ReminderAnchor::Task(task_id) => {
                    let Some(task) = tasks.get(&task_id) else {
                        continue;
                    };
                    task.title.clone()
                }
                ReminderAnchor::Alarm(alarm_id) => {
                    let Some(alarm) = reminders.alarms.get(&alarm_id) else {
                        continue;
                    };
                    alarm.label.clone()
                }
                // The proptest fixture mints no break rules or anchored
                // habits; a hand-built Break/Tracker anchor has no title
                // source here.
                ReminderAnchor::Break(_) | ReminderAnchor::Tracker(_) => continue,
            };
            expected.push(Notification {
                insistence: Insistence::Normal,
                reminder,
                anchor,
                title,
                occurrence,
            });
        }
        expected
    }

    // ---- Offset text form ---------------------------------------------

    fn offset_before(secs: i64) -> ReminderOffset {
        ReminderOffset::before(chrono::TimeDelta::try_seconds(-secs).expect("valid offset"))
            .expect("negative duration is a legal offset")
    }

    #[test]
    fn text_form_renders_the_canonical_forms() {
        assert_eq!(ReminderOffset::at_due().text_form(), "0s");
        assert_eq!(offset_before(600).text_form(), "10m");
        assert_eq!(offset_before(5_400).text_form(), "1h30m");
        // Canonical forms are content, not input echoes: two days
        // renders as 48 hours.
        assert_eq!(offset_before(2 * 86_400).text_form(), "48h");
    }

    #[test]
    fn parse_text_form_accepts_the_grammar_and_canonicalizes() {
        assert_eq!(
            ReminderOffset::parse_text_form("0s"),
            Some(ReminderOffset::at_due())
        );
        assert_eq!(
            ReminderOffset::parse_text_form("10m"),
            Some(offset_before(600))
        );
        assert_eq!(
            ReminderOffset::parse_text_form("1h30m"),
            Some(offset_before(5_400))
        );
        assert_eq!(
            ReminderOffset::parse_text_form("2d"),
            Some(offset_before(2 * 86_400))
        );
        assert_eq!(
            ReminderOffset::parse_text_form("90s"),
            Some(offset_before(90))
        );
    }

    #[test]
    fn parse_text_form_rejects_garbage_and_overflow() {
        for raw in [
            "",
            "5min",
            "10 m",
            "m",
            "10",
            "-10m",
            "+10m",
            "10x",
            "9223372036854775807d9223372036854775807s",
        ] {
            assert!(
                ReminderOffset::parse_text_form(raw).is_none(),
                "{raw} must be rejected"
            );
        }
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        #[test]
        fn p1_settled_firings_never_refire(
            (tasks, reminders, defaults, now) in eval_input(),
        ) {
            let f1 = due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now);
            for f in &f1 {
                prop_assert!(!reminders.is_delivered(&f.reminder, &f.occurrence));
            }
            let mut settled = reminders.clone();
            for f in &f1 {
                settled.deliveries.insert(ReminderDelivery {
                    reminder: f.reminder,
                    occurrence: f.occurrence,
                    delivered_at: now,
                });
            }
            let f2 = due_firings(&tasks, &TrackingState::default(), &HabitState::default(), day(), &settled, &defaults, now);
            prop_assert!(f2.is_empty(), "settled firings must not re-fire at the same now");
        }

        #[test]
        fn p2_due_firings_equal_the_independently_derived_set(
            (tasks, reminders, defaults, now) in eval_input(),
        ) {
            let got: Vec<(DateTime<Utc>, ReminderRef)> = due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now)
                .into_iter()
                .map(|f| (f.occurrence, f.reminder))
                .collect();
            prop_assert_eq!(expected_firings(&tasks, &reminders, &defaults, now), got);
        }

        #[test]
        fn p3_occurrence_is_monotone_in_the_duedate(
            rule in test_support::reminder_rule_strategy(),
            d1 in test_support::timestamp_strategy(),
            d2 in test_support::timestamp_strategy(),
        ) {
            let (early, late) = if d1 <= d2 { (d1, d2) } else { (d2, d1) };
            prop_assert!(occurrence_of(&rule, Some(early)) <= occurrence_of(&rule, Some(late)));
            prop_assert_eq!(
                occurrence_of(&rule, Some(early)),
                Some(early + offset_of(&rule))
            );
            prop_assert_eq!(occurrence_of(&rule, None), None);
        }

        #[test]
        fn p4_overdue_equals_the_canonically_sorted_eligible_set(
            (tasks, reminders, defaults, now) in eval_input(),
        ) {
            let _ = reminders;
            let _ = defaults;
            let mut expected: Vec<TaskId> = tasks
                .values()
                .filter(|t| t.is_live() && t.is_open() && t.duedate.is_some_and(|d| d < now))
                .map(|t| t.id)
                .collect();
            expected.sort_by_key(|id| (tasks[id].order, *id));
            let got = overdue_tasks(&tasks, now);
            prop_assert_eq!(got.iter().map(|t| t.id).collect::<Vec<_>>(), expected);
        }

        #[test]
        fn p7_snoozed_occurrence_is_suppressed_until_its_target(
            offset in test_support::reminder_offset_strategy(),
            now in test_support::timestamp_strategy(),
            postpone_secs in 1_i64..=3_600,
            probe_secs in 0_i64..3_600,
            which in 0_u8..3,
        ) {
            let postpone = chrono::TimeDelta::try_seconds(postpone_secs).unwrap();
            // The alarm arm needs no task anchor (alarms are
            // task-independent): no duedate, so no default competes.
            let task = live_task(1, (which != 2).then_some(now), 0);
            let tasks = BTreeMap::from([(task.id, task.clone())]);
            let defaults = ReminderDefaults { default_before: offset };
            let mut reminders = ReminderState::default();
            let reminder = match which {
                0 => {
                    let rule = ReminderRule {
                        insistence: Insistence::Normal,
                        id: ReminderRuleId::from(uuid::Uuid::from_u128(10)),
                        task: task.id,
                        kind: ReminderKind::DueOffset(offset),
                        created_at: now,
                        updated_at: now,
                    by: None,
                    };
                    let r = ReminderRef::Rule(rule.id);
                    let rule_id = rule.id;
        reminders.rules.insert(rule_id, rule);
                    r
                }
                1 => ReminderRef::Default(task.id),
                _ => {
                    let alarm = AdhocAlarm {
                        insistence: Insistence::Normal,
                        id: AdhocAlarmId::from(uuid::Uuid::from_u128(10)),
                        label: "p7".into(),
                        fire_at: now,
                        created_at: now,
                    };
                    let r = ReminderRef::Adhoc(alarm.id);
                    reminders.alarms.insert(alarm.id, alarm);
                    r
                }
            };
            let base = reminders.effective_occurrence(&reminder, &tasks, &defaults).unwrap();
            prop_assert!(base <= now);
            reminders
                .snoozes
                .insert(ReminderSnoozeKey { reminder, occurrence: base }, now + postpone);

            // Any instant before the target: suppressed.
            let probe = now + chrono::TimeDelta::try_seconds(probe_secs).unwrap().min(postpone - chrono::TimeDelta::try_seconds(1).unwrap());
            let during = due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, probe);
            prop_assert!(during.is_empty(), "snoozed reminder must not fire before its target");

            // At the target: fires (undelivered), then settles forever.
            let at_target = due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now + postpone);
            prop_assert_eq!(
                at_target.iter().map(|f| f.reminder).collect::<Vec<_>>(),
                vec![reminder]
            );
            reminders.deliveries.insert(ReminderDelivery {
                reminder,
                occurrence: now + postpone,
                delivered_at: now + postpone,
            });
            prop_assert_eq!(due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now + postpone), Vec::new());
            prop_assert_eq!(due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now + postpone * 2), Vec::new());
        }

        #[test]
        fn p8_muted_tasks_never_fire_but_stay_in_the_banner(
            (tasks, mut reminders, defaults, now) in eval_input(),
        ) {
            let overdue: Vec<TaskId> = tasks
                .values()
                .filter(|t| t.is_live() && t.is_open() && t.duedate.is_some_and(|d| d < now))
                .map(|t| t.id)
                .collect();
            // Alarm firings are observed before the mute: muting every
            // task must not silence any of them.
            let alarm_firings: Vec<ReminderRef> =
                due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now)
                    .into_iter()
                    .filter(|f| matches!(f.anchor, ReminderAnchor::Alarm(_)))
                    .map(|f| f.reminder)
                    .collect();
            reminders.muted = overdue.iter().copied().collect();
            let firings = due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now);
            let fired_tasks: Vec<TaskId> =
                firings.iter().filter_map(|f| match f.anchor {
                    ReminderAnchor::Task(t) => Some(t),
                    ReminderAnchor::Alarm(_) | ReminderAnchor::Break(_)
                    | ReminderAnchor::Tracker(_) => None,
                }).collect();
            prop_assert!(fired_tasks.iter().all(|t| !reminders.muted.contains(t)));
            let fired_alarms: Vec<ReminderRef> = firings
                .into_iter()
                .filter(|f| matches!(f.anchor, ReminderAnchor::Alarm(_)))
                .map(|f| f.reminder)
                .collect();
            prop_assert_eq!(
                fired_alarms, alarm_firings,
                "muting every task does not silence any alarm",
            );
            // Banner truth ignores mute entirely.
            let banner: BTreeSet<TaskId> =
                overdue_tasks(&tasks, now).into_iter().map(|t| t.id).collect();
            prop_assert_eq!(banner, overdue.into_iter().collect::<BTreeSet<_>>());
        }

        #[test]
        fn p9_text_form_roundtrips_grammar_magnitudes(
            secs in 0_i64..=400 * 86_400,
        ) {
            let offset = ReminderOffset::before(
                chrono::TimeDelta::try_seconds(-secs).unwrap(),
            )
            .unwrap();
            prop_assert_eq!(ReminderOffset::parse_text_form(&offset.text_form()), Some(offset));
        }
    }

    #[test]
    fn due_soon_window_is_half_open_at_both_edges() {
        let now = ts(10_000);
        let horizon = chrono::TimeDelta::try_minutes(5).unwrap();
        let task =
            |raw: u128, duedate: Option<DateTime<Utc>>, order: i64| live_task(raw, duedate, order);
        let tasks = BTreeMap::from([
            (uuid::Uuid::from_u128(1), task(1, Some(now), 0)), // at now: below window
            (
                uuid::Uuid::from_u128(2),
                task(2, Some(now + horizon), 1), // at horizon: inside
            ),
            (
                uuid::Uuid::from_u128(3),
                task(
                    3,
                    Some(now + horizon + chrono::TimeDelta::try_seconds(1).unwrap()),
                    2,
                ), // past horizon
            ),
            (
                uuid::Uuid::from_u128(4),
                task(4, Some(now + chrono::TimeDelta::try_seconds(1).unwrap()), 3), // just above now: inside
            ),
        ]);
        let tasks: BTreeMap<TaskId, Task> = tasks.into_values().map(|t| (t.id, t)).collect();
        let soon: Vec<TaskId> = due_soon(&tasks, now, horizon)
            .into_iter()
            .map(|t| t.id)
            .collect();
        let in_window: Vec<TaskId> = vec![
            TaskId::from(uuid::Uuid::from_u128(2)),
            TaskId::from(uuid::Uuid::from_u128(4)),
        ];
        assert_eq!(soon, in_window);
        // Completed and tombstoned tasks never appear.
        let mut closed = live_task(9, Some(now + chrono::TimeDelta::try_minutes(1).unwrap()), 4);
        closed.done = Some(now);
        let mut tomb = live_task(8, Some(now + chrono::TimeDelta::try_minutes(1).unwrap()), 5);
        tomb.deleted = true;
        let tasks: BTreeMap<TaskId, Task> = BTreeMap::from([(closed.id, closed), (tomb.id, tomb)]);
        assert_eq!(due_soon(&tasks, now, horizon), Vec::<&Task>::new());
        assert_eq!(overdue_tasks(&tasks, now), Vec::<&Task>::new());
    }

    #[test]
    fn occurrence_arithmetic_stays_total_at_the_representable_edge() {
        let rule = ReminderRule {
            insistence: Insistence::Normal,
            id: ReminderRuleId::from(uuid::Uuid::from_u128(1)),
            task: TaskId::from(uuid::Uuid::from_u128(2)),
            kind: ReminderKind::DueOffset(
                ReminderOffset::before(chrono::TimeDelta::try_days(-30).unwrap()).unwrap(),
            ),
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        };
        // A fire instant below chrono's representable floor suppresses
        // the reminder instead of panicking the evaluator.
        assert_eq!(occurrence_of(&rule, Some(DateTime::<Utc>::MIN_UTC)), None);
    }

    #[test]
    fn due_soon_saturates_an_unrepresentable_horizon() {
        let now = ts(10_000);
        let task = live_task(1, Some(now + chrono::TimeDelta::try_seconds(1).unwrap()), 0);
        let tasks = BTreeMap::from([(task.id, task)]);
        let soon: Vec<TaskId> = due_soon(&tasks, now, chrono::TimeDelta::MAX)
            .into_iter()
            .map(|t| t.id)
            .collect();
        assert_eq!(soon, vec![TaskId::from(uuid::Uuid::from_u128(1))]);
    }

    #[test]
    fn due_firings_are_sorted_by_occurrence_then_reminder() {
        let now = ts(20_000);
        let task_a = live_task(1, Some(ts(1_000)), 5);
        let task_b = live_task(2, Some(ts(2_000)), 1);
        let tasks = BTreeMap::from([(task_a.id, task_a.clone()), (task_b.id, task_b.clone())]);
        let mut reminders = ReminderState::default();
        // task_a (later order) fires earlier: output must not follow task order.
        let rule_a = ReminderRule {
            insistence: Insistence::Normal,
            id: ReminderRuleId::from(uuid::Uuid::from_u128(10)),
            task: task_a.id,
            kind: crate::reminders::ReminderKind::DueOffset(ReminderOffset::at_due()),
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        };
        let rule_b = ReminderRule {
            insistence: Insistence::Normal,
            id: ReminderRuleId::from(uuid::Uuid::from_u128(11)),
            task: task_b.id,
            kind: crate::reminders::ReminderKind::DueOffset(ReminderOffset::at_due()),
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        };
        reminders.rules.insert(rule_a.id, rule_a);
        reminders.rules.insert(rule_b.id, rule_b);
        let firings = due_firings(
            &tasks,
            &crate::tracking::TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            now,
        );
        let occurrences: Vec<DateTime<Utc>> = firings.iter().map(|f| f.occurrence).collect();
        assert_eq!(
            occurrences,
            vec![ts(1_000), ts(2_000)],
            "sorted by occurrence, not task or rule order"
        );
        for pair in firings.windows(2) {
            assert!(pair[0] < pair[1], "total (occurrence, reminder) order");
        }
    }

    // ---- Stale-delivery sweep (issue #201) -----------------------------

    fn horizon() -> chrono::TimeDelta {
        chrono::TimeDelta::try_days(90).expect("90 days is representable")
    }

    fn offset_of(rule: &ReminderRule) -> chrono::TimeDelta {
        match rule.kind {
            ReminderKind::DueOffset(offset) => offset.as_duration(),
            ReminderKind::At(_) => unreachable!("the generators only build due-offset rules"),
        }
    }

    fn rule_for(id: u128, task_id: TaskId, offset: ReminderOffset) -> ReminderRule {
        ReminderRule {
            insistence: Insistence::Normal,
            id: ReminderRuleId::from(uuid::Uuid::from_u128(id)),
            task: task_id,
            kind: ReminderKind::DueOffset(offset),
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        }
    }

    fn delivery_at(reminder: ReminderRef, occurrence: DateTime<Utc>) -> ReminderDelivery {
        ReminderDelivery {
            reminder,
            occurrence,
            delivered_at: occurrence,
        }
    }

    /// P-A (the loop-guard pin): a stale *on-chain* delivery — task due
    /// far in the past, fired, never dismissed, due date unmoved — is
    /// NOT returned. Its row is the consulted receipt; pruning it would
    /// re-open the fire gate every tick (the §3 loop of the plan).
    #[test]
    fn a_consulted_stale_delivery_is_never_stale() {
        let now = ts(1_000 + 100 * 86_400); // occurrence ~100 days old
        let task = live_task(1, Some(ts(1_000)), 0);
        let rule = rule_for(10, task.id, ReminderOffset::at_due());
        let tasks = BTreeMap::from([(task.id, task)]);
        let mut reminders = ReminderState::default();
        let rule_id = rule.id;
        reminders.rules.insert(rule_id, rule);
        let delivery = delivery_at(ReminderRef::Rule(rule_id), ts(1_000));
        reminders.deliveries.insert(delivery);

        let stale = stale_deliveries(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            now,
            horizon(),
        );
        assert!(!stale.contains(&delivery), "the consulted receipt survives");
    }

    /// P-B: a stale *off-chain* delivery — occurrence beyond the
    /// horizon, due date since moved so the row is no longer the
    /// consulted one — IS returned.
    #[test]
    fn an_unconsulted_stale_delivery_is_stale() {
        let now = ts(100 * 86_400);
        // Due date has moved 100 days forward: the old occurrence is off-chain.
        let task = live_task(1, Some(ts(100 * 86_400)), 0);
        let rule = rule_for(10, task.id, ReminderOffset::at_due());
        let tasks = BTreeMap::from([(task.id, task)]);
        let mut reminders = ReminderState::default();
        let rule_id = rule.id;
        reminders.rules.insert(rule_id, rule);
        let delivery = delivery_at(ReminderRef::Rule(rule_id), ts(1_000));
        reminders.deliveries.insert(delivery);

        let stale = stale_deliveries(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            now,
            horizon(),
        );
        assert!(stale.contains(&delivery), "the off-chain row is prunable");
    }

    /// P-C: a *fresh* off-chain delivery (inside the horizon) is not
    /// returned — the age gate holds even when the row is unconsulted.
    #[test]
    fn a_fresh_unconsulted_delivery_is_not_stale() {
        let now = ts(10 * 86_400);
        let task = live_task(1, Some(ts(20 * 86_400)), 0); // moved forward
        let rule = rule_for(10, task.id, ReminderOffset::at_due());
        let tasks = BTreeMap::from([(task.id, task)]);
        let mut reminders = ReminderState::default();
        let rule_id = rule.id;
        reminders.rules.insert(rule_id, rule);
        let delivery = delivery_at(ReminderRef::Rule(rule_id), ts(1_000));
        reminders.deliveries.insert(delivery);

        let stale = stale_deliveries(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            now,
            horizon(),
        );
        assert!(!stale.contains(&delivery), "inside the horizon");
    }

    /// P-D: a future occurrence's delivery is never returned, whatever
    /// the chain position (the snoozed-forward receipt must survive).
    #[test]
    fn a_future_occurrence_delivery_is_never_stale() {
        let now = ts(100 * 86_400);
        let task = live_task(1, Some(ts(1_000)), 0);
        let rule = rule_for(10, task.id, ReminderOffset::at_due());
        let tasks = BTreeMap::from([(task.id, task)]);
        let mut reminders = ReminderState::default();
        let rule_id = rule.id;
        reminders.rules.insert(rule_id, rule);
        // Snoozed far forward: the effective occurrence is the future
        // instant, the row's occurrence is the past link — the receipt
        // sits at the future node and must survive.
        reminders.snoozes.insert(
            ReminderSnoozeKey {
                reminder: ReminderRef::Rule(rule_id),
                occurrence: ts(1_000),
            },
            ts(365 * 86_400),
        );
        let delivery = delivery_at(ReminderRef::Rule(rule_id), ts(365 * 86_400));
        reminders.deliveries.insert(delivery);

        let stale = stale_deliveries(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            now,
            horizon(),
        );
        assert!(!stale.contains(&delivery), "the future receipt survives");
    }

    /// P-E: a deleted task's `Default`-ref row is returned (the anchor
    /// fails `is_remindable` — the `DeleteTask` residual the sweep ages
    /// out; rules cascade separately).
    #[test]
    fn a_dead_task_residual_default_delivery_is_stale() {
        let now = ts(100 * 86_400);
        let mut task = live_task(1, Some(ts(1_000)), 0);
        task.deleted = true;
        let tasks = BTreeMap::from([(task.id, task)]);
        let reminders = ReminderState::default();
        let delivery = delivery_at(
            ReminderRef::Default(TaskId::from(uuid::Uuid::from_u128(1))),
            ts(1_000),
        );
        let mut reminders = reminders;
        reminders.deliveries.insert(delivery);

        let stale = stale_deliveries(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            now,
            horizon(),
        );
        assert!(stale.contains(&delivery), "the residual row is prunable");
    }

    /// P-F: rows whose anchor row is gone are returned — a delivery
    /// naming a missing rule row, and one naming a missing alarm row
    /// (`effective_occurrence` / `alarm_occurrence` → `None`).
    #[test]
    fn rows_with_a_missing_anchor_row_are_stale() {
        let now = ts(100 * 86_400);
        let tasks = BTreeMap::new();
        let reminders = ReminderState::default();
        let orphan_rule = delivery_at(
            ReminderRef::Rule(ReminderRuleId::from(uuid::Uuid::from_u128(99))),
            ts(1_000),
        );
        let orphan_alarm = delivery_at(
            ReminderRef::Adhoc(crate::ids::AdhocAlarmId::from(uuid::Uuid::from_u128(98))),
            ts(1_000),
        );
        let mut reminders = reminders;
        reminders.deliveries.insert(orphan_rule);
        reminders.deliveries.insert(orphan_alarm);

        let stale = stale_deliveries(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            now,
            horizon(),
        );
        assert!(stale.contains(&orphan_rule), "missing rule row");
        assert!(stale.contains(&orphan_alarm), "missing alarm row");
    }

    proptest! {
    // P-G (unobservability, the property that makes the sweep
    // behavior-preserving by construction): for arbitrary states,
    // removing `stale_deliveries` from the delivery set leaves
    // `due_firings` AND `active_notifications` unchanged.
    #[test]
    fn pruning_the_stale_set_is_unobservable_in_both_readers(
        (tasks, reminders, defaults, now) in eval_input(),
    ) {
        let stale = stale_deliveries(&tasks, &TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now, horizon());
        let mut pruned = reminders.clone();
        for delivery in &stale {
            pruned.deliveries.remove(delivery);
        }
        assert_eq!(
            due_firings(&tasks, &TrackingState::default(), &HabitState::default(), day(), &pruned, &defaults, now),
            due_firings(&tasks, &TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now),
            "due_firings cannot observe the prune"
        );
        assert_eq!(
            active_notifications(&tasks, &TrackingState::default(), &HabitState::default(), day(), &pruned, &defaults, now),
            active_notifications(&tasks, &TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now),
            "active_notifications cannot observe the prune"
        );
    }

    // P-H (monotonicity): with state fixed, advancing `now` never
    // shrinks the returned set — the engine's re-sweep discipline rests
    // on a lost batch being recovered by a later tick.
    #[test]
    fn advancing_now_never_shrinks_the_stale_set(
        (tasks, reminders, defaults, now) in eval_input(),
        delta_secs in 1_i64..86_400,
    ) {
        let Some(later) = now
            .checked_add_signed(chrono::TimeDelta::try_seconds(delta_secs).unwrap())
        else {
            return Ok(());
        };
        let before = stale_deliveries(&tasks, &TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now, horizon());
        let after = stale_deliveries(&tasks, &TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, later, horizon());
        for delivery in &before {
            assert!(
                after.contains(delivery),
                "a row stale at {now} cannot turn fresh by {later}"
            );
        }
    }
    }

    #[test]
    fn offset_guard_accepts_non_positive_and_rejects_positive() {
        assert!(matches!(
            ReminderOffset::before(chrono::TimeDelta::try_seconds(1).unwrap()),
            Err(InvalidReminderOffset::AfterDue)
        ));
        for secs in [0_i64, -1, -300, -2_592_000] {
            let offset = ReminderOffset::before(chrono::TimeDelta::try_seconds(secs).unwrap());
            assert!(offset.is_ok());
            assert_eq!(offset.unwrap().as_duration().num_seconds(), secs);
        }
        assert_eq!(
            ReminderOffset::at_due().as_duration(),
            chrono::TimeDelta::zero()
        );
    }

    /// The double-fire impossibility, pinned at the mint: a sub-second
    /// offset — which every persistence lane would truncate, diverging
    /// the reload-recomputed occurrence — is rejected typed, not
    /// truncated or clamped.
    #[test]
    fn before_rejects_sub_second_durations() {
        assert!(matches!(
            ReminderOffset::before(chrono::TimeDelta::try_milliseconds(-500).unwrap()),
            Err(InvalidReminderOffset::NotWholeSecond)
        ));
        // Whole-second inputs (including zero) stay accepted.
        assert!(ReminderOffset::before(chrono::TimeDelta::zero()).is_ok());
        assert!(
            ReminderOffset::before(chrono::TimeDelta::try_seconds(-90).unwrap()).is_ok(),
            "whole-second negative still mints"
        );
    }

    /// Precedence pin: the positive check dominates, so a positive
    /// sub-second input answers `AfterDue` — same as any other positive
    /// input.
    #[test]
    fn after_due_dominates_the_precedence() {
        assert!(matches!(
            ReminderOffset::before(chrono::TimeDelta::try_milliseconds(500).unwrap()),
            Err(InvalidReminderOffset::AfterDue)
        ));
    }

    /// The text-form grammar only ever produces whole-second offsets:
    /// every accepted form mints a value whose evaluated duration has no
    /// sub-second component (deterministic sweep over the grammar's
    /// units and magnitudes; P9 round-trips the forms).
    #[test]
    fn text_form_and_parse_stay_whole_second() {
        for form in [
            "0s",
            "1s",
            "90s",
            "10m",
            "59m",
            "1h",
            "1h30m",
            "23h59m59s",
            "1d",
            "2d",
            "48h",
            "1d2h3m4s",
        ] {
            let offset = ReminderOffset::parse_text_form(form).unwrap_or_else(|| {
                panic!("grammar accepts {form}");
            });
            assert_eq!(
                offset.as_duration().subsec_nanos(),
                0,
                "{form} parses whole-second"
            );
        }
    }

    /// Serde keeps the derived chrono tuple wire shape
    /// (`(seconds, nanoseconds)`) but mints through `before`: sub-second
    /// or positive tuples are corruption, rejected typed — never
    /// clamped.
    #[test]
    fn serde_roundtrips_whole_second_and_rejects_corruption() {
        for secs in [0_i64, -1, -90, -86_400] {
            let offset = ReminderOffset::before(chrono::TimeDelta::try_seconds(secs).unwrap())
                .expect("whole-second");
            let json = serde_json::to_string(&offset).expect("serializes");
            assert_eq!(json, format!("[{secs},0]"), "unchanged tuple wire shape");
            let back: ReminderOffset = serde_json::from_str(&json).expect("round-trips");
            assert_eq!(back, offset);
        }
        for corrupt in ["[-600,500000000]", "[1,0]", "[0,-500000000]"] {
            let err = serde_json::from_str::<ReminderOffset>(corrupt)
                .expect_err("corrupt tuple rejected");
            assert!(
                err.is_data(),
                "corruption is a data error, not a syntax one: {corrupt}"
            );
        }
    }

    #[test]
    fn is_delivered_keys_on_the_pair_not_delivered_at() {
        let mut state = ReminderState::default();
        let r = ref_of(1);
        state.deliveries.insert(ReminderDelivery {
            reminder: r,
            occurrence: ts(1_000),
            delivered_at: ts(1_001),
        });
        assert!(state.is_delivered(&r, &ts(1_000)));
        assert!(!state.is_delivered(&r, &ts(2_000)), "other occurrence");
        assert!(
            !state.is_delivered(&ref_of(2), &ts(1_000)),
            "other reminder"
        );
        // A replay with a different stamp does not change the pair's
        // delivered-ness (first write wins is decided by the caller).
        let replay = ReminderDelivery {
            reminder: r,
            occurrence: ts(1_000),
            delivered_at: ts(9_999),
        };
        assert_ne!(replay, *state.deliveries.iter().next().unwrap());
    }

    #[test]
    fn is_dismissed_keys_on_the_pair_not_dismissed_at() {
        let mut state = ReminderState::default();
        let r = ref_of(3);
        state.dismissals.insert(ReminderDismissal {
            reminder: r,
            occurrence: ts(1_000),
            dismissed_at: ts(1_001),
        });
        assert!(state.is_dismissed(&r, &ts(1_000)));
        assert!(!state.is_dismissed(&r, &ts(2_000)), "other occurrence");
        assert!(
            !state.is_dismissed(&ref_of(4), &ts(1_000)),
            "other reminder"
        );
    }

    /// The task-pass wrappers over the default (empty) tracking
    /// history — the evaluator's task-pass tests never exercise
    /// tracking.
    fn task_firings(
        tasks: &BTreeMap<TaskId, Task>,
        reminders: &ReminderState,
        defaults: &ReminderDefaults,
        now: DateTime<Utc>,
    ) -> Vec<ReminderFiring> {
        due_firings(
            tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            reminders,
            defaults,
            now,
        )
    }

    fn task_active(
        tasks: &BTreeMap<TaskId, Task>,
        reminders: &ReminderState,
        defaults: &ReminderDefaults,
        now: DateTime<Utc>,
    ) -> Vec<Notification> {
        active_notifications(
            tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            reminders,
            defaults,
            now,
        )
    }

    #[test]

    fn dismissal_suppresses_refire_and_clears_the_active_surface() {
        let now = ts(20_000);
        let task = live_task(1, Some(ts(19_000)), 0);
        let tasks = BTreeMap::from([(task.id, task.clone())]);
        let rule = ReminderRule {
            insistence: Insistence::Normal,
            id: ReminderRuleId::from(uuid::Uuid::from_u128(10)),
            task: task.id,
            kind: crate::reminders::ReminderKind::DueOffset(ReminderOffset::at_due()),
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        };
        let reminder = ReminderRef::Rule(rule.id);
        let mut reminders = ReminderState::default();
        let rule_id = rule.id;
        reminders.rules.insert(rule_id, rule);
        let defaults = ReminderDefaults::default();

        // Fires at the due instant...
        let fired = due_firings(
            &tasks,
            &crate::tracking::TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &defaults,
            now,
        );
        assert_eq!(fired.len(), 1);
        let occurrence = fired[0].occurrence;
        reminders.deliveries.insert(ReminderDelivery {
            reminder,
            occurrence,
            delivered_at: now,
        });
        // ...is quiet afterwards, but active on the surface...
        assert_eq!(task_firings(&tasks, &reminders, &defaults, now), Vec::new());
        let active = active_notifications(
            &tasks,
            &crate::tracking::TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &defaults,
            now,
        );
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].reminder, reminder);
        assert_eq!(active[0].occurrence, occurrence);
        assert_eq!(active[0].title, task.title);
        // ...until the dismissal clears it everywhere: no refire, no
        // surface entry, at `now` or ever after.
        reminders.dismissals.insert(ReminderDismissal {
            reminder,
            occurrence,
            dismissed_at: now,
        });
        assert_eq!(task_firings(&tasks, &reminders, &defaults, now), Vec::new());
        assert_eq!(
            task_firings(
                &tasks,
                &reminders,
                &defaults,
                now + chrono::TimeDelta::try_hours(1).unwrap()
            ),
            Vec::new()
        );
        assert_eq!(task_active(&tasks, &reminders, &defaults, now), Vec::new());
        // The dismissal is permanent for the occurrence only: a new
        // occurrence (the due date moved) re-arms by construction.
        let mut moved = tasks.get(&task.id).unwrap().clone();
        moved.duedate = Some(ts(40_000));
        let tasks = BTreeMap::from([(moved.id, moved)]);
        assert_eq!(
            task_firings(&tasks, &reminders, &defaults, ts(40_000)).len(),
            1,
            "a new occurrence re-arms"
        );
    }

    #[test]
    fn snooze_key_text_form_roundtrips() {
        let key = ReminderSnoozeKey {
            reminder: ref_of(7),
            occurrence: ts(1_234_567),
        };
        let json = serde_json::to_string(&key).unwrap();
        let back: ReminderSnoozeKey = serde_json::from_str(&json).unwrap();
        assert_eq!(back, key);
        let default_key = ReminderSnoozeKey {
            reminder: ReminderRef::Default(TaskId::from(uuid::Uuid::from_u128(9))),
            occurrence: ts(42),
        };
        let back: ReminderSnoozeKey =
            serde_json::from_str(&serde_json::to_string(&default_key).unwrap()).unwrap();
        assert_eq!(back, default_key);
        assert!(serde_json::from_str::<ReminderSnoozeKey>("\"garbage\"").is_err());
    }

    // ---- Notification payload + text-form parsing (chunk 2) ------------

    #[test]
    fn reminder_ref_text_form_roundtrips_and_rejects_garbage() {
        let rule = ref_of(11);
        let default = ReminderRef::Default(TaskId::from(uuid::Uuid::from_u128(12)));
        let alarm = ReminderRef::Adhoc(AdhocAlarmId::from(uuid::Uuid::from_u128(13)));
        for reminder in [rule, default, alarm] {
            assert_eq!(
                ReminderRef::parse_text_form(&reminder.text_form()),
                Some(reminder),
                "parse is the inverse of text_form"
            );
        }
        assert!(alarm.text_form().starts_with("alarm:"));
        for garbage in [
            "",
            "garbage",
            "rule:",
            "default:",
            "alarm:",
            "rule:not-a-uuid",
            "default:not-a-uuid",
            "alarm:not-a-uuid",
            "alarm:1|default:2",
            "rule:1|default:2",
        ] {
            assert_eq!(
                ReminderRef::parse_text_form(garbage),
                None,
                "{garbage:?} must be rejected"
            );
        }
    }

    #[test]
    fn notification_roundtrips_through_serde() {
        let notification = Notification {
            insistence: Insistence::Normal,
            reminder: ref_of(3),
            anchor: ReminderAnchor::Task(TaskId::from(uuid::Uuid::from_u128(4))),
            title: "ship it".into(),
            occurrence: ts(1_000),
        };
        let back: Notification =
            serde_json::from_str(&serde_json::to_string(&notification).unwrap()).unwrap();
        assert_eq!(back, notification);
    }

    #[test]
    fn notifications_for_snapshots_titles_skips_missing_and_labels_alarms() {
        let task = live_task(1, Some(ts(500)), 0);
        let tasks = BTreeMap::from([(task.id, task.clone())]);
        let alarm = crate::reminders::AdhocAlarm {
            insistence: Insistence::Normal,
            id: AdhocAlarmId::from(uuid::Uuid::from_u128(20)),
            label: "steep the tea".into(),
            fire_at: ts(300),
            created_at: ts(100),
        };
        let mut reminders = ReminderState::default();
        reminders.alarms.insert(alarm.id, alarm.clone());
        let stranger = TaskId::from(uuid::Uuid::from_u128(999));
        let stranger_alarm = AdhocAlarmId::from(uuid::Uuid::from_u128(998));
        let firings = vec![
            ReminderFiring {
                reminder: ref_of(10),
                anchor: ReminderAnchor::Task(task.id),
                occurrence: ts(400),
            },
            ReminderFiring {
                reminder: ReminderRef::Default(stranger),
                anchor: ReminderAnchor::Task(stranger),
                occurrence: ts(401),
            },
            ReminderFiring {
                reminder: ReminderRef::Adhoc(alarm.id),
                anchor: ReminderAnchor::Alarm(alarm.id),
                occurrence: ts(402),
            },
            ReminderFiring {
                reminder: ReminderRef::Adhoc(stranger_alarm),
                anchor: ReminderAnchor::Alarm(stranger_alarm),
                occurrence: ts(403),
            },
        ];
        let notes = notifications_for(&firings, &tasks, &HabitState::default(), &reminders);
        assert_eq!(
            notes,
            vec![
                Notification {
                    insistence: Insistence::Normal,
                    reminder: ref_of(10),
                    anchor: ReminderAnchor::Task(task.id),
                    title: task.title.clone(),
                    occurrence: ts(400),
                },
                Notification {
                    insistence: Insistence::Normal,
                    reminder: ReminderRef::Adhoc(alarm.id),
                    anchor: ReminderAnchor::Alarm(alarm.id),
                    title: alarm.label.clone(),
                    occurrence: ts(402),
                },
            ],
            "task payloads carry the task title; alarm payloads the alarm label; \
             missing anchors are skipped"
        );
        assert_eq!(
            notifications_for(&[], &tasks, &HabitState::default(), &reminders),
            Vec::new()
        );
    }

    // ---- Insistence (D-I2/D-I3, chunk DR-3/2) -------------------------

    #[test]
    fn insistence_serde_roundtrips_and_rejects_unknown() {
        for (level, wire) in [
            (Insistence::Normal, "\"normal\""),
            (Insistence::Alarm, "\"alarm\""),
        ] {
            let json = serde_json::to_string(&level).expect("serializable");
            assert_eq!(json, wire);
            let back: Insistence = serde_json::from_str(&json).expect("decodable");
            assert_eq!(back, level);
        }
        assert!(
            serde_json::from_str::<Insistence>("\"critical\"").is_err(),
            "an unknown rung is a typed serde rejection"
        );
    }

    #[test]
    fn insistence_text_form_roundtrips() {
        assert_eq!(
            Insistence::parse_text_form("normal"),
            Some(Insistence::Normal)
        );
        assert_eq!(
            Insistence::parse_text_form("alarm"),
            Some(Insistence::Alarm)
        );
        assert_eq!(Insistence::Normal.text_form(), "normal");
        assert_eq!(Insistence::Alarm.text_form(), "alarm");
        assert_eq!(Insistence::parse_text_form("critical"), None);
        assert_eq!(Insistence::parse_text_form(""), None);
    }

    #[test]
    fn insistence_default_and_order_follow_the_ladder() {
        assert_eq!(Insistence::default(), Insistence::Normal);
        assert!(
            Insistence::Normal < Insistence::Alarm,
            "higher = more insistent"
        );
    }

    #[test]
    fn notifications_for_snapshots_insistence_from_rows_and_defaults() {
        let task = live_task(1, Some(ts(500)), 0);
        let tasks = BTreeMap::from([(task.id, task.clone())]);
        let alarm = AdhocAlarm {
            id: AdhocAlarmId::from(uuid::Uuid::from_u128(20)),
            label: "steep the tea".into(),
            fire_at: ts(300),
            insistence: Insistence::Alarm,
            created_at: ts(100),
        };
        let loud_rule = ReminderRule {
            id: ReminderRuleId::from(uuid::Uuid::from_u128(10)),
            task: task.id,
            kind: ReminderKind::DueOffset(
                ReminderOffset::before(chrono::TimeDelta::minutes(-5)).expect("valid"),
            ),
            insistence: Insistence::Alarm,
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        };
        let mut reminders = ReminderState::default();
        reminders.alarms.insert(alarm.id, alarm.clone());
        reminders.rules.insert(loud_rule.id, loud_rule.clone());
        let ghost_rule = ReminderRuleId::from(uuid::Uuid::from_u128(11));
        let firings = vec![
            // A Rule-ref firing snapshots its rule row's level.
            ReminderFiring {
                reminder: ReminderRef::Rule(loud_rule.id),
                anchor: ReminderAnchor::Task(task.id),
                occurrence: ts(400),
            },
            // An Adhoc firing snapshots the alarm row's level.
            ReminderFiring {
                reminder: ReminderRef::Adhoc(alarm.id),
                anchor: ReminderAnchor::Alarm(alarm.id),
                occurrence: ts(401),
            },
            // The implicit default has no row: always Normal.
            ReminderFiring {
                reminder: ReminderRef::Default(task.id),
                anchor: ReminderAnchor::Task(task.id),
                occurrence: ts(402),
            },
            // A hand-built firing whose rule row is missing degrades to
            // Normal rather than dropping the notification.
            ReminderFiring {
                reminder: ReminderRef::Rule(ghost_rule),
                anchor: ReminderAnchor::Task(task.id),
                occurrence: ts(403),
            },
        ];
        let notes = notifications_for(&firings, &tasks, &HabitState::default(), &reminders);
        let levels: Vec<Insistence> = notes.iter().map(|n| n.insistence).collect();
        assert_eq!(
            levels,
            vec![
                Insistence::Alarm,
                Insistence::Alarm,
                Insistence::Normal,
                Insistence::Normal,
            ],
            "rule/alarm rows snapshot their level; default and missing-row degrade Normal"
        );
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        #[test]
        fn reminder_types_roundtrip_through_serde(
            rule in test_support::reminder_rule_strategy(),
            delivery in test_support::reminder_delivery_strategy(),
            snooze in test_support::reminder_snooze_strategy(),
            offset in test_support::reminder_offset_strategy(),
            alarm in test_support::adhoc_alarm_strategy(),
            firing_occurrence in test_support::timestamp_strategy(),
        ) {
            fn roundtrip<
                T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
            >(
                value: &T,
            ) {
                let back: T =
                    serde_json::from_str(&serde_json::to_string(value).unwrap()).unwrap();
                assert_eq!(back, *value);
            }
            roundtrip(&rule);
            roundtrip(&delivery);
            roundtrip(&crate::reminders::ReminderDismissal {
                reminder: delivery.reminder,
                occurrence: delivery.occurrence,
                dismissed_at: delivery.delivered_at,
            });
            roundtrip(&snooze);
            roundtrip(&offset);
            roundtrip(&alarm);
            roundtrip(&ReminderAnchor::Task(rule.task));
            roundtrip(&ReminderAnchor::Alarm(alarm.id));
            roundtrip(&ReminderDefaults {
                default_before: offset,
            });
            roundtrip(&ReminderFiring {
                reminder: delivery.reminder,
                anchor: ReminderAnchor::Task(rule.task),
                occurrence: firing_occurrence,
            });
            roundtrip(&Notification {
                insistence: Insistence::Normal,
                reminder: delivery.reminder,
                anchor: ReminderAnchor::Alarm(alarm.id),
                title: alarm.label.clone(),
                occurrence: firing_occurrence,
            });
        }

        #[test]
        fn reminder_ref_roundtrips_through_serde(
            rule_raw in any::<u128>(),
            task_raw in any::<u128>(),
            alarm_raw in any::<u128>(),
        ) {
            for reminder in [
                ref_of(rule_raw),
                ReminderRef::Default(TaskId::from(uuid::Uuid::from_u128(task_raw))),
                ReminderRef::Adhoc(AdhocAlarmId::from(uuid::Uuid::from_u128(alarm_raw))),
            ] {
                let back: ReminderRef =
                    serde_json::from_str(&serde_json::to_string(&reminder).unwrap()).unwrap();
                prop_assert_eq!(back, reminder);
            }
        }

        #[test]
        fn reminder_state_roundtrips_through_serde(
            tasks in test_support::task_map_strategy(),
            rows in test_support::reminder_rows_strategy(),
        ) {
            let state = test_support::build_reminders(&tasks, rows);
            let back: ReminderState =
                serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
            prop_assert_eq!(back, state);
        }

        #[test]
        fn notifications_for_matches_the_firings_and_the_task_map(
            tasks in test_support::task_map_strategy(),
            occurrences in prop::collection::vec(test_support::timestamp_strategy(), 1..8),
            any_ref in test_support::reminder_ref_strategy(),
            stranger in test_support::task_id_strategy(),
        ) {
            // The first firing references a task absent from the map (its
            // payload must be skipped); the rest reference a present task
            // and must mirror their firing triple + the map's title.
            let anchor = *tasks.keys().next().unwrap();
            let mut firings = Vec::new();
            firings.push(ReminderFiring {
                reminder: any_ref,
                anchor: ReminderAnchor::Task(stranger),
                occurrence: occurrences[0],
            });
            for occurrence in &occurrences[1..] {
                firings.push(ReminderFiring {
                    reminder: any_ref,
                    anchor: ReminderAnchor::Task(anchor),
                    occurrence: *occurrence,
                });
            }
            let notes = notifications_for(&firings, &tasks, &HabitState::default(), &ReminderState::default());
            prop_assert_eq!(notes.len() + 1, firings.len());
            for (note, firing) in notes.iter().zip(&firings[1..]) {
                prop_assert_eq!(note.reminder, firing.reminder);
                prop_assert_eq!(note.anchor, firing.anchor);
                prop_assert_eq!(note.occurrence, firing.occurrence);
                let ReminderAnchor::Task(task_id) = firing.anchor else {
                    unreachable!("the fixture only builds Task anchors");
                };
                prop_assert_eq!(&note.title, &tasks[&task_id].title);
            }
        }
    }

    // ---- #303 adversarial arithmetic (issue #303, plan §proptests) ----

    fn adversarial_offset_rule(
        rule_raw: u128,
        offset_secs: i64,
        task: TaskId,
        created_at: DateTime<Utc>,
    ) -> ReminderRule {
        let offset =
            ReminderOffset::before(chrono::TimeDelta::try_seconds(offset_secs).unwrap()).unwrap();
        ReminderRule {
            insistence: Insistence::Normal,
            id: ReminderRuleId::from(uuid::Uuid::from_u128(rule_raw)),
            task,
            kind: ReminderKind::DueOffset(offset),
            created_at,
            updated_at: created_at,
            by: None,
        }
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        #[test]
        fn occurrence_of_is_total_and_saturating(
            offset_secs in prop_oneof![
                Just(0_i64),
                (-2_592_000_i64..=-1),
                (chrono::TimeDelta::MIN.num_seconds()..=-2_592_001),
            ],
            due_secs in test_support::adversarial_timestamp_seconds(),
            d1 in test_support::adversarial_timestamp_seconds(),
            d2 in test_support::adversarial_timestamp_seconds(),
        ) {
            let rule =
                adversarial_offset_rule(400, offset_secs, TaskId::from(uuid::Uuid::from_u128(1)), ts(100));
            let due = ts(due_secs);
            // Library oracle: the contract *is* chrono's checked
            // arithmetic — no clamping, `None` ⇔ overflow.
            prop_assert_eq!(
                occurrence_of(&rule, Some(due)),
                due.checked_add_signed(match rule.kind { ReminderKind::DueOffset(off) => off.as_duration(), ReminderKind::At(_) => unreachable!("fixture builds due-offset rules") }),
            );
            // Totality covers `None` dues trivially; monotonicity in the
            // due, `None` sorting below `Some` (the saturation contract).
            let (early, late) = if d1 <= d2 { (d1, d2) } else { (d2, d1) };
            prop_assert!(
                occurrence_of(&rule, Some(ts(early))) <= occurrence_of(&rule, Some(ts(late))),
            );
        }

        #[test]
        fn effective_occurrence_terminates_on_arbitrary_chains(
            due_secs in 1_000_000_i64..=2_000_000,
            links in prop::collection::vec((0_usize..=5, 0_usize..=5), 0..=6),
        ) {
            // Snooze links over a small instant set drawn *with
            // replacement*, so self-links and cycles generate naturally:
            // the cycle bound (the `visited` set) is under test.
            let due = ts(due_secs);
            let task = live_task(1, Some(due), 0);
            let task_id = task.id;
            let tasks = BTreeMap::from([(task.id, task)]);
            let rule = ReminderRule {
                insistence: Insistence::Normal,
                id: ReminderRuleId::from(uuid::Uuid::from_u128(401)),
                task: task_id,
                kind: crate::reminders::ReminderKind::DueOffset(ReminderOffset::at_due()),
                created_at: due,
                updated_at: due,
            by: None,
            };
            let reminder = ReminderRef::Rule(rule.id);
            let instants: Vec<DateTime<Utc>> = (0..=6)
                .map(|i| due + chrono::TimeDelta::try_hours(i).unwrap())
                .collect();
            let mut reminders = ReminderState::default();
            let rule_id = rule.id;
        reminders.rules.insert(rule_id, rule);
            for &(source, target) in &links {
                reminders.snoozes.insert(
                    ReminderSnoozeKey {
                        reminder,
                        occurrence: instants[source],
                    },
                    instants[target],
                );
            }

            let result = reminders.effective_occurrence(&reminder, &tasks, &ReminderDefaults::default());
            prop_assert!(result.is_some(), "total: the walk returns the base at worst");

            // Bounded ≤ len(links)-hop manual walk reaches the same fixed
            // point, and the walked path never repeats a node.
            let mut walked = due;
            let mut visited = BTreeSet::from([due]);
            let mut hops = 0_usize;
            while hops <= links.len() {
                let Some(&next) = reminders.snoozes.get(&ReminderSnoozeKey {
                    reminder,
                    occurrence: walked,
                }) else {
                    break;
                };
                if !visited.insert(next) {
                    break;
                }
                walked = next;
                hops += 1;
            }
            prop_assert_eq!(result, Some(walked));
            prop_assert_eq!(visited.len(), hops + 1, "no node repeats on the path");
        }

        #[test]
        fn due_soon_saturates_the_horizon_never_panics(
            now_secs in test_support::adversarial_timestamp_seconds(),
            horizon in prop_oneof![
                (1_i64..=2_592_000).prop_map(|s| chrono::TimeDelta::try_seconds(s).unwrap()),
                Just(chrono::TimeDelta::try_seconds(i64::MAX / 1000).unwrap()),
                Just(-chrono::TimeDelta::try_seconds(i64::MAX / 1000).unwrap()),
                Just(chrono::TimeDelta::zero()),
            ],
        ) {
            let now = ts(now_secs);
            let edge = DateTime::<Utc>::MAX_UTC - chrono::TimeDelta::try_seconds(1).unwrap();
            let task = live_task(1, Some(edge), 0);
            let task_id = task.id;
            let tasks = BTreeMap::from([(task.id, task)]);

            let got = due_soon(&tasks, now, horizon);
            let limit = now
                .checked_add_signed(horizon)
                .unwrap_or(DateTime::<Utc>::MAX_UTC);
            for t in &got {
                prop_assert!(
                    t.duedate.is_some_and(|d| d > now && d <= limit),
                    "library oracle: the half-open window in `(now, limit]`",
                );
            }
            if horizon == chrono::TimeDelta::try_seconds(i64::MAX / 1000).unwrap() && now < edge {
                prop_assert!(
                    got.iter().any(|t| t.id == task_id),
                    "the max horizon degrades to everything ahead",
                );
            }
        }

        #[test]
        fn due_firings_total_deterministic_ordered_on_adversarial_instants(
            now_secs in test_support::adversarial_timestamp_seconds(),
            dues in prop::collection::vec(test_support::adversarial_timestamp_seconds(), 1..=4),
            offset_secs in prop_oneof![
                Just(0_i64),
                (-2_592_000_i64..=-1),
                (chrono::TimeDelta::MIN.num_seconds()..=-2_592_001),
            ],
        ) {
            let now = ts(now_secs);
            let mut tasks: BTreeMap<TaskId, Task> = BTreeMap::new();
            let mut reminders = ReminderState::default();
            for (i, due_secs) in dues.iter().enumerate() {
                let order = i64::try_from(i).unwrap();
                let task = live_task(u128::try_from(i).unwrap() + 1, Some(ts(*due_secs)), order);
                // Distinct rule ids: the rules map is keyed by id, so a
                // shared id would silently keep only the last task's
                // explicit rule and drop the rest to default reminders.
                let rule = adversarial_offset_rule(
                    u128::try_from(i).unwrap() + 401,
                    offset_secs,
                    task.id,
                    ts(100),
                );
                let rule_id = rule.id;
        reminders.rules.insert(rule_id, rule);
                tasks.insert(task.id, task);
            }
            let defaults = ReminderDefaults::default();

            let a = due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now);
            let b = due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now);
            prop_assert_eq!(&a, &b, "deterministic");
            for pair in a.windows(2) {
                prop_assert!(
                    (pair[0].occurrence, pair[0].reminder) < (pair[1].occurrence, pair[1].reminder),
                    "total (occurrence, reminder) order",
                );
            }
            for firing in &a {
                prop_assert!(firing.occurrence <= now);
                prop_assert!(!reminders.is_delivered(&firing.reminder, &firing.occurrence));
                let ReminderAnchor::Task(task_id) = firing.anchor else {
                    // Alarm firings are covered by the delivered/order
                    // checks above (the fixture mints no alarms).
                    continue;
                };
                let task = &tasks[&task_id];
                prop_assert!(task.is_live() && task.is_open() && task.duedate.is_some());
                prop_assert!(!reminders.muted.contains(&task_id));
            }
        }

        #[test]
        fn reminder_offset_before_rejects_exactly_positive_durations(
            secs in (-(i64::MAX / 1000)..=(i64::MAX / 1000)),
        ) {
            // The full `try_seconds` domain: `before` is `Ok` iff the
            // duration is not positive; the error is exactly AfterDue.
            let dur = chrono::TimeDelta::try_seconds(secs).unwrap();
            match ReminderOffset::before(dur) {
                Ok(offset) => {
                    prop_assert!(dur <= chrono::TimeDelta::zero());
                    prop_assert!(offset.as_duration() <= chrono::TimeDelta::zero());
                    prop_assert_eq!(offset.as_duration(), dur);
                }
                Err(err) => {
                    prop_assert!(matches!(err, InvalidReminderOffset::AfterDue));
                    prop_assert!(dur > chrono::TimeDelta::zero());
                }
            }
        }
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        #[test]
        fn p10_dismissed_occurrences_never_refire(
            (tasks, reminders, defaults, now) in eval_input(),
        ) {
            let f1 = due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now);
            let mut dismissed = reminders.clone();
            for f in &f1 {
                dismissed.dismissals.insert(ReminderDismissal {
                    reminder: f.reminder,
                    occurrence: f.occurrence,
                    dismissed_at: now,
                });
            }
            let f2 = due_firings(&tasks, &TrackingState::default(), &HabitState::default(), day(), &dismissed, &defaults, now);
            prop_assert!(f2.is_empty(), "dismissed firings must not re-fire at the same now");
            // And the surface is empty for exactly those occurrences...
            let active = active_notifications(&tasks, &TrackingState::default(), &HabitState::default(), day(), &dismissed, &defaults, now);
            prop_assert!(
                active
                    .iter()
                    .all(|n| !f1.iter().any(|f| f.reminder == n.reminder && f.occurrence == n.occurrence)),
                "a just-dismissed occurrence must not surface as active",
            );
        }

        #[test]
        fn p11_active_notifications_equal_the_independently_derived_set(
            (tasks, reminders, defaults, now) in eval_input(),
        ) {
            prop_assert_eq!(
                active_notifications(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now),
                expected_active(&tasks, &reminders, &defaults, now),
            );
        }

        #[test]
        fn p12_due_and_active_are_disjoint(
            (tasks, reminders, defaults, now) in eval_input(),
        ) {
            // Due = ¬delivered ∧ ¬dismissed; active = delivered ∧
            // ¬dismissed: no (reminder, occurrence) pair can be both.
            let due: BTreeSet<_> = due_firings(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now)
                .into_iter()
                .map(|f| (f.reminder, f.occurrence))
                .collect();
            let active: BTreeSet<_> = active_notifications(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now)
                .into_iter()
                .map(|n| (n.reminder, n.occurrence))
                .collect();
            prop_assert!(due.is_disjoint(&active));
        }

        #[test]
        fn p13_mark_done_dismissal_rows_cover_the_active_surface(
            (tasks, reminders, defaults, now) in eval_input(),
        ) {
            // The planner's dismissal emission derives from the same view
            // the UI reads (one definition, two consumers): completing a
            // task dismisses exactly the notifications that were active
            // for it — so after the batch, the surface has no entry for
            // the completed task's reminders.
            let Some((&task_id, _)) = tasks.iter().next() else {
                return Ok(());
            };
            let mut done = tasks.clone();
            let mut updated = done[&task_id].clone();
            updated.done = Some(now);
            done.insert(task_id, updated);
            let active_before: BTreeSet<_> = active_notifications(&tasks, &crate::tracking::TrackingState::default(), &HabitState::default(), day(), &reminders, &defaults, now)
                .into_iter()
                .filter(|n| matches!(n.anchor, ReminderAnchor::Task(t) if t == task_id))
                .map(|n| (n.reminder, n.occurrence))
                .collect();
            let mut after = reminders.clone();
            for (reminder, occurrence) in &active_before {
                after.dismissals.insert(ReminderDismissal {
                    reminder: *reminder,
                    occurrence: *occurrence,
                    dismissed_at: now,
                });
            }
            let still_active: BTreeSet<_> =
                active_notifications(&done, &TrackingState::default(), &HabitState::default(), day(), &after, &defaults, now)
                    .into_iter()
                    .filter(|n| matches!(n.anchor, ReminderAnchor::Task(t) if t == task_id))
                    .map(|n| (n.reminder, n.occurrence))
                    .collect();
            prop_assert!(still_active.is_disjoint(&active_before));
        }
    }

    #[test]
    fn dst_boundary_instants_are_ordinary_instants() {
        // Known-answer battery over the 2026 DST transitions: the
        // arithmetic is zone-free, so every battery instant behaves like
        // any other — occurrence is instant-exact and firings fire at the
        // offset instant, never at a wall-clock reading of it.
        let one_hour = chrono::TimeDelta::try_hours(1).unwrap();
        for instant in test_support::dst_boundary_instants() {
            let task = live_task(31, Some(instant), 0);
            let task_id = task.id;
            let tasks = BTreeMap::from([(task.id, task)]);
            let rule = ReminderRule {
                insistence: Insistence::Normal,
                id: ReminderRuleId::from(uuid::Uuid::from_u128(402)),
                task: task_id,
                kind: crate::reminders::ReminderKind::DueOffset(
                    ReminderOffset::before(-one_hour).unwrap(),
                ),
                created_at: instant,
                updated_at: instant,
                by: None,
            };
            assert_eq!(
                occurrence_of(&rule, Some(instant)),
                Some(instant - one_hour),
                "instant-exact at {instant}"
            );
            let mut reminders = ReminderState::default();
            let rule_id = rule.id;
            reminders.rules.insert(rule_id, rule);

            let firings = due_firings(
                &tasks,
                &crate::tracking::TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                &ReminderDefaults::default(),
                instant,
            );
            assert_eq!(firings.len(), 1, "exactly one firing at {instant}");
            assert_eq!(firings[0].occurrence, instant - one_hour);
        }
    }

    // ---- The break-rule family (#495, D-8/D-9) ---------------------------

    use crate::tracking::{TimeEntry, TimeEntryKind, WorkThreshold};

    fn break_rule(
        raw: u128,
        threshold_secs: i64,
        label: &str,
        insistence: Insistence,
    ) -> BreakRule {
        BreakRule {
            id: BreakRuleId::from(uuid::Uuid::from_u128(raw)),
            board: crate::ids::BoardId::from(uuid::Uuid::from_u128(700)),
            label: label.to_owned(),
            threshold: WorkThreshold::try_new(
                chrono::TimeDelta::try_seconds(threshold_secs).unwrap(),
            )
            .expect("positive threshold"),
            insistence,
            created_at: ts(100),
            by: None,
        }
    }

    fn work_entry(raw: u128, start: i64, end: Option<i64>) -> TimeEntry {
        TimeEntry {
            id: crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(raw)),
            task: TaskId::from(uuid::Uuid::from_u128(900)),
            task_title: "task 900".into(),
            start: ts(start),
            end: end.map(ts),
            created_at: ts(100),
            updated_at: ts(100),
            kind: TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    fn respite_entry(raw: u128, start: i64, end: Option<i64>) -> TimeEntry {
        let mut entry = work_entry(raw, start, end);
        entry.kind = TimeEntryKind::Respite;
        entry
    }

    fn tracking_of(entries: &[TimeEntry]) -> TrackingState {
        let mut tracking = TrackingState::default();
        for entry in entries {
            tracking.entries.insert(entry.id, entry.clone());
        }
        tracking
    }

    #[test]
    fn break_ref_text_form_roundtrips() {
        let rule = ReminderRef::Break(BreakRuleId::from(uuid::Uuid::from_u128(42)));
        assert!(rule.text_form().starts_with("break:"));
        assert_eq!(ReminderRef::parse_text_form(&rule.text_form()), Some(rule));
        assert_eq!(ReminderRef::parse_text_form("break:not-a-uuid"), None);
    }

    #[test]
    fn below_threshold_no_firing() {
        let now = ts(10_000);
        let tracking = tracking_of(&[work_entry(1, 5_000, None)]);
        let reminders = ReminderState {
            break_rules: BTreeMap::from([(
                BreakRuleId::from(uuid::Uuid::from_u128(1)),
                break_rule(1, 9_000, "stretch", Insistence::Normal),
            )]),
            ..ReminderState::default()
        };
        // 5_000 accrued, 9_000 demanded: no crossing.
        let defaults = ReminderDefaults::default();
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &tracking,
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                now
            ),
            Vec::new()
        );
        assert_eq!(
            active_notifications(
                &BTreeMap::new(),
                &tracking,
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                now
            ),
            Vec::new()
        );
    }

    #[test]
    fn at_threshold_single_firing_with_crossing_occurrence() {
        // 30m of work from 0; a 25m threshold crosses at 1_500.
        let tracking = tracking_of(&[work_entry(1, 0, Some(1_800))]);
        let reminders = ReminderState {
            break_rules: BTreeMap::from([(
                BreakRuleId::from(uuid::Uuid::from_u128(1)),
                break_rule(1, 1_500, "stretch", Insistence::Normal),
            )]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();
        let firings = due_firings(
            &BTreeMap::new(),
            &tracking,
            &HabitState::default(),
            day(),
            &reminders,
            &defaults,
            ts(2_000),
        );
        assert_eq!(firings.len(), 1);
        assert_eq!(firings[0].occurrence, ts(1_500));
        assert_eq!(
            firings[0].reminder,
            ReminderRef::Break(BreakRuleId::from(uuid::Uuid::from_u128(1)))
        );
        assert!(matches!(firings[0].anchor, ReminderAnchor::Break(_)));
    }

    // The #588 acceptance line: a break dismissal on one device
    // silences the break on another. Two-stage, domain-level, fixed
    // entries + crossing instant (the §8 fixture discipline — no
    // sleeps): device A's flushed document folds into device B's
    // state, and B's break pass no longer lists the occurrence.
    #[test]
    fn cross_device_break_dismissal_silences_the_other_device() {
        use crate::appdata::{DismissalsEntry, break_dismissal_wire_key};
        use crate::merge::fold_break_dismissals;
        let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(700));
        let rule = break_rule(1, 1_500, "stretch", Insistence::Normal);
        let tracking = tracking_of(&[work_entry(1, 0, Some(1_800))]);
        let defaults = ReminderDefaults::default();
        let occurrence = ts(1_500);

        // Device A: the rule exists, the crossing fires, the user
        // dismisses. The flush emits the reserved entry over the
        // shared board's rules.
        let mut a_reminders = ReminderState {
            break_rules: BTreeMap::from([(rule.id, rule.clone())]),
            ..ReminderState::default()
        };
        a_reminders.dismissals.insert(ReminderDismissal {
            reminder: ReminderRef::Break(rule.id),
            occurrence,
            dismissed_at: ts(1_600),
        });
        let entry = crate::appdata::break_dismissals_entry_for(
            &a_reminders.dismissals,
            &a_reminders.break_rules,
            board,
            None,
        );
        assert_eq!(entry.dismissals.len(), 1);
        assert!(
            entry
                .dismissals
                .contains_key(&break_dismissal_wire_key(rule.id, occurrence))
        );

        // Device B: the same board, the same rule (roamed), no
        // dismissal yet — the crossing still lists.
        let mut b_reminders = ReminderState {
            break_rules: BTreeMap::from([(rule.id, rule)]),
            ..ReminderState::default()
        };
        let firings = due_firings(
            &BTreeMap::new(),
            &tracking,
            &HabitState::default(),
            day(),
            &b_reminders,
            &defaults,
            ts(2_000),
        );
        assert!(firings.iter().any(|f| f.occurrence == occurrence));

        // The flush-shaped document lands on B: the reserved entry
        // folds, and the next break pass no longer lists.
        let document_entry = DismissalsEntry {
            dismissals: entry.dismissals.clone(),
            unknown: std::collections::BTreeMap::new(),
        };
        let folded = fold_break_dismissals(&mut b_reminders.dismissals, &document_entry);
        assert_eq!(folded.len(), 1);
        let firings = due_firings(
            &BTreeMap::new(),
            &tracking,
            &HabitState::default(),
            day(),
            &b_reminders,
            &defaults,
            ts(2_000),
        );
        assert!(
            !firings.iter().any(|f| f.occurrence == occurrence),
            "a break dismissal on one device silences the break on another"
        );
    }

    #[test]
    fn second_tick_does_not_refire_the_crossing() {
        // The double-fire guard pin (D-8/R-2): tick 1 delivers the
        // crossing; tick 2 (30 s later, the riding reminder tick) must
        // stay quiet.
        let tracking = tracking_of(&[work_entry(1, 0, Some(3_600))]);
        let rule = break_rule(1, 1_500, "stretch", Insistence::Normal);
        let rule_id = rule.id;
        let mut reminders = ReminderState {
            break_rules: BTreeMap::from([(rule_id, rule)]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();
        let firings = due_firings(
            &BTreeMap::new(),
            &tracking,
            &HabitState::default(),
            day(),
            &reminders,
            &defaults,
            ts(2_000),
        );
        assert_eq!(firings.len(), 1);
        let occurrence = firings[0].occurrence;
        reminders.deliveries.insert(ReminderDelivery {
            reminder: firings[0].reminder,
            occurrence,
            delivered_at: ts(2_000),
        });
        for tick in [ts(2_030), ts(2_060), ts(3_600)] {
            assert_eq!(
                due_firings(
                    &BTreeMap::new(),
                    &tracking,
                    &HabitState::default(),
                    day(),
                    &reminders,
                    &defaults,
                    tick
                ),
                Vec::new(),
                "a delivered crossing never re-fires at {tick}"
            );
        }
        // The active surface carries it until dismissed.
        let active = active_notifications(
            &BTreeMap::new(),
            &tracking,
            &HabitState::default(),
            day(),
            &reminders,
            &defaults,
            ts(2_030),
        );
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].title, "stretch");
    }

    #[test]
    fn respite_reset_then_recross_fires_the_new_occurrence() {
        // 90m work, 5m closed respite, 90m work, a 90m threshold: the
        // respite re-bases the streak (the pre-respite crossing is dead
        // the moment the respite lands — history edits move the base
        // honestly), and the post-respite full-threshold crossing is
        // the new occurrence.
        let tracking = tracking_of(&[
            work_entry(1, 0, Some(5_400)),
            respite_entry(2, 5_400, Some(5_700)),
            work_entry(3, 5_700, Some(11_100)),
        ]);
        let rule = break_rule(1, 5_400, "stretch", Insistence::Normal);
        let rule_id = rule.id;
        let mut reminders = ReminderState {
            break_rules: BTreeMap::from([(rule_id, rule)]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();

        // The pre-respite crossing (ts 5_400) never fires: the respite
        // in history re-based the streak before it could.
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &tracking,
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                ts(5_400)
            ),
            Vec::new()
        );
        // Only 300s past the respite: below the threshold.
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &tracking,
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                ts(6_000)
            ),
            Vec::new()
        );
        // At the post-respite crossing: fires at the new occurrence.
        let firings = due_firings(
            &BTreeMap::new(),
            &tracking,
            &HabitState::default(),
            day(),
            &reminders,
            &defaults,
            ts(11_100),
        );
        assert_eq!(firings.len(), 1);
        assert_eq!(firings[0].occurrence, ts(11_100));
        // Delivered: the tick stays quiet (the re-armed episode is
        // at-most-once per streak, the double-fire guard).
        reminders.deliveries.insert(ReminderDelivery {
            reminder: firings[0].reminder,
            occurrence: firings[0].occurrence,
            delivered_at: ts(11_100),
        });
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &tracking,
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                ts(11_100)
            ),
            Vec::new()
        );
    }

    #[test]
    fn dismissed_crossing_never_refires() {
        let tracking = tracking_of(&[work_entry(1, 0, Some(3_600))]);
        let rule = break_rule(1, 1_500, "stretch", Insistence::Normal);
        let rule_id = rule.id;
        let mut reminders = ReminderState {
            break_rules: BTreeMap::from([(rule_id, rule)]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();
        let reminder = ReminderRef::Break(rule_id);
        reminders.dismissals.insert(ReminderDismissal {
            reminder,
            occurrence: ts(1_500),
            dismissed_at: ts(1_600),
        });
        for tick in [ts(2_000), ts(3_600), ts(99_999)] {
            assert_eq!(
                due_firings(
                    &BTreeMap::new(),
                    &tracking,
                    &HabitState::default(),
                    day(),
                    &reminders,
                    &defaults,
                    tick
                ),
                Vec::new(),
                "the dismissal is permanent for the episode at {tick}"
            );
            assert_eq!(
                active_notifications(
                    &BTreeMap::new(),
                    &tracking,
                    &HabitState::default(),
                    day(),
                    &reminders,
                    &defaults,
                    tick
                ),
                Vec::new()
            );
        }
    }

    #[test]
    fn snoozed_crossing_moves_via_the_chain() {
        let tracking = tracking_of(&[work_entry(1, 0, Some(3_600))]);
        let rule = break_rule(1, 1_500, "stretch", Insistence::Normal);
        let rule_id = rule.id;
        let mut reminders = ReminderState {
            break_rules: BTreeMap::from([(rule_id, rule)]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();
        let reminder = ReminderRef::Break(rule_id);
        reminders.snoozes.insert(
            ReminderSnoozeKey {
                reminder,
                occurrence: ts(1_500),
            },
            ts(3_000),
        );
        // Below the target: suppressed.
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &tracking,
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                ts(2_000)
            ),
            Vec::new()
        );
        // At the target: fires at the moved instant.
        let firings = due_firings(
            &BTreeMap::new(),
            &tracking,
            &HabitState::default(),
            day(),
            &reminders,
            &defaults,
            ts(3_000),
        );
        assert_eq!(firings.len(), 1);
        assert_eq!(firings[0].occurrence, ts(3_000));
    }

    #[test]
    fn two_rules_fire_independently_in_total_order() {
        let tracking = tracking_of(&[work_entry(1, 0, Some(3_600))]);
        let quiet = break_rule(1, 600, "ten minutes", Insistence::Normal);
        let loud = break_rule(2, 1_500, "twenty five", Insistence::Alarm);
        let reminders = ReminderState {
            break_rules: BTreeMap::from([(loud.id, loud), (quiet.id, quiet)]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();
        let firings = due_firings(
            &BTreeMap::new(),
            &tracking,
            &HabitState::default(),
            day(),
            &reminders,
            &defaults,
            ts(2_000),
        );
        assert_eq!(firings.len(), 2);
        assert_eq!(firings[0].occurrence, ts(600));
        assert_eq!(firings[1].occurrence, ts(1_500));
        for pair in firings.windows(2) {
            assert!(
                (pair[0].occurrence, pair[0].reminder) < (pair[1].occurrence, pair[1].reminder)
            );
        }
    }

    #[test]
    fn empty_break_rules_leaves_due_firings_unchanged() {
        // The extension pin: the default state (no break rules) makes
        // the break pass a no-op, so the existing property suite keeps
        // its semantics byte for byte.
        let tracking = tracking_of(&[work_entry(1, 0, Some(3_600))]);
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &tracking,
                &HabitState::default(),
                day(),
                &ReminderState::default(),
                &ReminderDefaults::default(),
                ts(2_000)
            ),
            Vec::new()
        );
        assert_eq!(ReminderState::default().break_rules, BTreeMap::new());
    }

    #[test]
    fn notifications_for_break_anchor_snapshots_label_and_insistence() {
        let rule = break_rule(7, 1_500, "time for a break", Insistence::Alarm);
        let rule_id = rule.id;
        let reminders = ReminderState {
            break_rules: BTreeMap::from([(rule_id, rule)]),
            ..ReminderState::default()
        };
        let ghost = BreakRuleId::from(uuid::Uuid::from_u128(99));
        let firings = vec![
            ReminderFiring {
                reminder: ReminderRef::Break(rule_id),
                anchor: ReminderAnchor::Break(rule_id),
                occurrence: ts(1_500),
            },
            ReminderFiring {
                reminder: ReminderRef::Break(ghost),
                anchor: ReminderAnchor::Break(ghost),
                occurrence: ts(1_600),
            },
        ];
        let notes = notifications_for(
            &firings,
            &BTreeMap::new(),
            &HabitState::default(),
            &reminders,
        );
        assert_eq!(notes.len(), 1, "a missing rule row skips the payload");
        assert_eq!(notes[0].title, "time for a break");
        assert_eq!(notes[0].insistence, Insistence::Alarm);
    }

    // ---- r4 chunk 8: the At/in reminder kind (T1, T4) -------------------

    fn at_rule(raw: u128, task: TaskId, at: DateTime<Utc>) -> ReminderRule {
        ReminderRule {
            insistence: Insistence::Normal,
            id: ReminderRuleId::from(uuid::Uuid::from_u128(raw)),
            task,
            kind: ReminderKind::At(AtInstant::whole_second(at).expect("whole-second")),
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        }
    }

    fn tasks_with(task: &Task) -> BTreeMap<TaskId, Task> {
        BTreeMap::from([(task.id, task.clone())])
    }

    #[test]
    fn at_instant_mints_whole_seconds_and_rejects_sub_seconds() {
        let whole = ts(1_700_000_000);
        let minted = AtInstant::whole_second(whole).expect("whole-second mints");
        assert_eq!(minted.as_datetime(), whole);
        let sub = Utc.timestamp_opt(1_700_000_000, 500_000_000).unwrap();
        assert!(
            matches!(
                AtInstant::whole_second(sub),
                Err(InvalidAtInstant::SubSecond)
            ),
            "a sub-second instant is the typed rejection"
        );
        // Past instants are legal data (fire on the next tick) — the
        // documented leniency.
        let past = ts(0);
        assert!(AtInstant::whole_second(past).is_ok());
    }

    #[test]
    fn at_instant_serde_tuple_roundtrips() {
        let instant = AtInstant::whole_second(ts(1_700_000_000)).expect("whole-second");
        let back: AtInstant =
            serde_json::from_str(&serde_json::to_string(&instant).unwrap()).unwrap();
        assert_eq!(back, instant);
    }

    #[test]
    fn reminder_kind_serde_roundtrips_both_arms() {
        let due = ReminderKind::DueOffset(
            ReminderOffset::before(chrono::TimeDelta::try_minutes(-10).unwrap()).unwrap(),
        );
        let back: ReminderKind =
            serde_json::from_str(&serde_json::to_string(&due).unwrap()).unwrap();
        assert_eq!(back, due);
        let at = ReminderKind::At(AtInstant::whole_second(ts(1_700_000_000)).unwrap());
        let back: ReminderKind =
            serde_json::from_str(&serde_json::to_string(&at).unwrap()).unwrap();
        assert_eq!(back, at);
    }

    #[test]
    fn at_rule_fires_on_an_undated_task_at_its_instant() {
        // F25's regression core: an At rule on a task with no due date
        // fires at instant <= now — no duedate requirement applies.
        let task = live_task(1, None, 0);
        let tasks = tasks_with(&task);
        let instant = ts(1_000);
        let rule = at_rule(10, task.id, instant);
        let reminders = ReminderState {
            rules: BTreeMap::from([(rule.id, rule)]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();
        // Before the instant: quiet.
        assert_eq!(
            due_firings(
                &tasks,
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                ts(999)
            ),
            Vec::new()
        );
        // At the instant: exactly one firing.
        let firings = due_firings(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &defaults,
            instant,
        );
        assert_eq!(firings.len(), 1, "the At rule fires at its instant");
        assert_eq!(
            firings[0].reminder,
            ReminderRef::Rule(ReminderRuleId::from(uuid::Uuid::from_u128(10)))
        );
        assert_eq!(firings[0].occurrence, instant);
    }

    #[test]
    fn at_delivery_is_quiet_on_repeated_evaluation_and_dismissal_is_terminal() {
        let task = live_task(1, None, 0);
        let tasks = tasks_with(&task);
        let instant = ts(1_000);
        let rule = at_rule(10, task.id, instant);
        let id = rule.id;
        let reminder_ref = ReminderRef::Rule(id);
        let mut reminders = ReminderState {
            rules: BTreeMap::from([(id, rule)]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();
        let now_at = |state: &ReminderState, at: DateTime<Utc>| {
            active_notifications(
                &tasks,
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                state,
                &defaults,
                at,
            )
        };
        // Delivered: the evaluator goes quiet (no re-fire), the surface
        // keeps the row until dismissal.
        reminders.deliveries.insert(ReminderDelivery {
            reminder: reminder_ref,
            occurrence: instant,
            delivered_at: instant,
        });
        assert!(
            due_firings(
                &tasks,
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                ts(1_001)
            )
            .is_empty(),
            "a delivered occurrence never re-fires"
        );
        assert_eq!(now_at(&reminders, ts(1_001)).len(), 1, "the row is active");
        // Dismissed: terminal — no surface, no re-fire, ever.
        reminders.dismissals.insert(ReminderDismissal {
            reminder: reminder_ref,
            occurrence: instant,
            dismissed_at: ts(1_002),
        });
        assert!(
            now_at(&reminders, ts(1_003)).is_empty(),
            "dismissed never returns"
        );
        assert_eq!(
            due_firings(
                &tasks,
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                ts(1_003)
            ),
            Vec::new()
        );
    }

    #[test]
    fn at_rule_snooze_moves_the_occurrence_and_settles_at_the_target() {
        let task = live_task(1, None, 0);
        let tasks = tasks_with(&task);
        let instant = ts(1_000);
        let rule = at_rule(10, task.id, instant);
        let id = rule.id;
        let reminder_ref = ReminderRef::Rule(id);
        let mut reminders = ReminderState {
            rules: BTreeMap::from([(id, rule)]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();
        // Snooze the base occurrence to 2_000: quiet at 1_000, firing at
        // 2_000 (the chain walk composes through the At pass).
        reminders.snoozes.insert(
            ReminderSnoozeKey {
                reminder: reminder_ref,
                occurrence: instant,
            },
            ts(2_000),
        );
        assert!(
            due_firings(
                &tasks,
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                ts(1_000)
            )
            .is_empty(),
            "the snoozed base occurrence is quiet"
        );
        let firings = due_firings(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &defaults,
            ts(2_000),
        );
        assert_eq!(firings.len(), 1);
        assert_eq!(firings[0].occurrence, ts(2_000));
        // The settle condition reads the walked occurrence: dismissing
        // the target settles, dismissing the base does not.
        assert!(dismissal_settles_at_rule(&reminders, id, ts(2_000)));
        assert!(!dismissal_settles_at_rule(&reminders, id, instant));
        assert!(
            !dismissal_settles_at_rule(&reminders, id, ts(3_000)),
            "a stranger occurrence never settles"
        );
    }

    #[test]
    fn at_rule_gates_on_live_open_unmuted_but_not_duedate() {
        // Muted: quiet. Done: quiet. Missing task: quiet. The control
        // (live, open, undated) fires — the due-date gate is absent.
        let now = ts(1_000);
        let defaults = ReminderDefaults::default();
        let instant = ts(1_000);
        let mut task = live_task(1, None, 0);
        let rule = at_rule(10, task.id, instant);
        let mut reminders = ReminderState {
            rules: BTreeMap::from([(rule.id, rule)]),
            muted: BTreeSet::from([task.id]),
            ..ReminderState::default()
        };
        let tasks = tasks_with(&task);
        assert!(
            due_firings(
                &tasks,
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                now
            )
            .is_empty(),
            "muted is quiet"
        );
        reminders.muted.clear();
        task.done = Some(ts(500));
        let done_tasks = tasks_with(&task);
        assert!(
            due_firings(
                &done_tasks,
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                now
            )
            .is_empty(),
            "a done task is quiet"
        );
        assert!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                now
            )
            .is_empty(),
            "a missing task is quiet"
        );
        let live_tasks = tasks_with(&live_task(1, None, 0));
        assert_eq!(
            due_firings(
                &live_tasks,
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                &defaults,
                now
            )
            .len(),
            1,
            "the undated control fires"
        );
    }

    #[test]
    fn prune_settled_at_rules_takes_exactly_the_delivered_and_dismissed_rows() {
        let task = live_task(1, None, 0);
        let tasks = tasks_with(&task);
        let settled = at_rule(10, task.id, ts(1_000));
        let settled_ref = ReminderRef::Rule(settled.id);
        let live = at_rule(11, task.id, ts(5_000));
        let live_id = live.id;
        let offset_rule = ReminderRule {
            insistence: Insistence::Normal,
            id: ReminderRuleId::from(uuid::Uuid::from_u128(12)),
            task: task.id,
            kind: ReminderKind::DueOffset(ReminderOffset::at_due()),
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        };
        let mut reminders = ReminderState {
            rules: BTreeMap::from([
                (settled.id, settled),
                (live.id, live),
                (offset_rule.id, offset_rule),
            ]),
            ..ReminderState::default()
        };
        // The settled row: delivered + dismissed at its effective
        // occurrence. The live row: delivered only. The offset row:
        // delivered + dismissed at a base occurrence (must never prune).
        reminders.deliveries.insert(ReminderDelivery {
            reminder: settled_ref,
            occurrence: ts(1_000),
            delivered_at: ts(1_000),
        });
        reminders.dismissals.insert(ReminderDismissal {
            reminder: settled_ref,
            occurrence: ts(1_000),
            dismissed_at: ts(1_100),
        });
        reminders.deliveries.insert(ReminderDelivery {
            reminder: ReminderRef::Rule(live_id),
            occurrence: ts(5_000),
            delivered_at: ts(5_000),
        });
        let delivered_before = reminders.deliveries.clone();
        prune_settled_at_rules(&mut reminders);
        assert_eq!(reminders.rules.len(), 2, "only the settled At rule pruned");
        assert!(
            !reminders
                .rules
                .contains_key(&ReminderRuleId::from(uuid::Uuid::from_u128(10))),
            "the settled At rule is gone"
        );
        assert!(
            reminders.rules.contains_key(&live_id),
            "a live At rule survives"
        );
        assert!(
            reminders
                .rules
                .contains_key(&ReminderRuleId::from(uuid::Uuid::from_u128(12))),
            "a DueOffset rule is never pruned"
        );
        assert_eq!(
            reminders.deliveries, delivered_before,
            "the receipts deliberately survive the prune"
        );
        // Idempotent: a second pass is a no-op.
        prune_settled_at_rules(&mut reminders);
        assert_eq!(reminders.rules.len(), 2);
        let _ = tasks;
    }

    #[test]
    fn stale_delivery_sweep_keeps_a_live_at_rules_receipt() {
        // An At rule on an undated task: the consult test gates on
        // live/open/unmuted (never on duedate), so a *current* delivery
        // is consulted and survives the sweep's unconsulted filter.
        let task = live_task(1, None, 0);
        let tasks = tasks_with(&task);
        let instant = ts(1_000);
        let rule = at_rule(10, task.id, instant);
        let id = rule.id;
        let reminder_ref = ReminderRef::Rule(id);
        let reminders = ReminderState {
            rules: BTreeMap::from([(id, rule)]),
            ..ReminderState::default()
        };
        let current = ReminderDelivery {
            reminder: reminder_ref,
            occurrence: instant,
            delivered_at: instant,
        };
        let moved = ReminderDelivery {
            reminder: reminder_ref,
            occurrence: ts(-8_000_000),
            delivered_at: ts(-8_000_000),
        };
        let reminders = ReminderState {
            deliveries: BTreeSet::from([current, moved]),
            ..reminders
        };
        let swept = stale_deliveries(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            ts(0),
            delivery_prune_age(),
        );
        assert!(
            !swept.contains(&current),
            "the live occurrence's receipt survives"
        );
        assert!(
            swept.contains(&moved),
            "a moved occurrence's row is unconsulted"
        );
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        // The prune property over randomized rule/receipt shapes (§8
        // T4): the pruned set is exactly the delivered∧dismissed `At`
        // rules — never a live `At` rule, never any `DueOffset` rule —
        // and the receipts survive untouched, so the prune is
        // idempotent by the same tokens.
        #[test]
        fn prune_settled_at_rules_takes_exactly_the_settled_at_rows(
            (at_instants, delivered_bits, dismissed_bits, offset_secs, now)
                in (
                    prop::collection::vec(test_support::timestamp_strategy(), 0..6),
                    prop::collection::vec(any::<bool>(), 0..6),
                    prop::collection::vec(any::<bool>(), 0..6),
                    prop::collection::vec(-86_400_i64..=0, 0..6),
                    test_support::timestamp_strategy(),
                ),
        ) {
            let task = live_task(1, None, 0);
            let tasks = tasks_with(&task);
            let mut rules = BTreeMap::new();
            let mut deliveries = BTreeSet::new();
            let mut dismissals = BTreeSet::new();
            // The At rules: the vec lengths agree by zip, receipts per
            // the random bits — delivered/dismissed at the rule's
            // effective (snooze-free) occurrence.
            for ((i, instant), (delivered, dismissed)) in
                at_instants.iter().enumerate().zip(delivered_bits.iter().zip(dismissed_bits.iter()))
            {
                let rule = at_rule(1_000 + i as u128, task.id, *instant);
                let reminder = ReminderRef::Rule(rule.id);
                if *delivered {
                    deliveries.insert(ReminderDelivery {
                        reminder,
                        occurrence: *instant,
                        delivered_at: *instant,
                    });
                }
                if *dismissed {
                    dismissals.insert(ReminderDismissal {
                        reminder,
                        occurrence: *instant,
                        dismissed_at: now,
                    });
                }
                rules.insert(rule.id, rule);
            }
            // The DueOffset controls: armed on the same undated task
            // (unarmed never fires — the strongest never-prune shape).
            for (i, secs) in offset_secs.iter().enumerate() {
                let offset =
                    ReminderOffset::before(chrono::TimeDelta::try_seconds(*secs).unwrap())
                        .unwrap();
                let rule = ReminderRule {
                    insistence: Insistence::Normal,
                    id: ReminderRuleId::from(uuid::Uuid::from_u128(2_000 + i as u128)),
                    task: task.id,
                    kind: ReminderKind::DueOffset(offset),
                    created_at: now,
                    updated_at: now,
                by: None,
                };
                rules.insert(rule.id, rule);
            }
            let mut reminders = ReminderState {
                rules,
                deliveries,
                dismissals,
                ..ReminderState::default()
            };
            let before_rules = reminders.rules.clone();
            let before_deliveries = reminders.deliveries.clone();
            let expected: BTreeSet<_> = before_rules
                .keys()
                .filter(|&&id| {
                    let reminder = ReminderRef::Rule(id);
                    at_rule_occurrence(&reminders, id).is_some_and(|eff| {
                        reminders.is_delivered(&reminder, &eff)
                            && reminders.is_dismissed(&reminder, &eff)
                    })
                })
                .copied()
                .collect();
            prune_settled_at_rules(&mut reminders);
            // The pruned set is exactly the settled shape: every settled
            // At rule is gone, every unsettled row survives.
            for id in before_rules.keys() {
                prop_assert_eq!(
                    reminders.rules.contains_key(id),
                    !expected.contains(id),
                    "a rule survives iff it is not settled"
                );
            }
            // No `DueOffset` rule is ever pruned, and the receipts
            // survive the prune untouched (the re-fire-proof shape).
            prop_assert!(
                before_rules
                    .values()
                    .filter(|r| r.kind.is_due_offset())
                    .all(|r| reminders.rules.contains_key(&r.id)),
                "no DueOffset rule is ever pruned"
            );
            prop_assert_eq!(
                &reminders.deliveries, &before_deliveries,
                "the receipts deliberately survive the prune"
            );
            let _ = &tasks;
            // Idempotence: a second pass over the survivors is a no-op.
            let survivor_count = reminders.rules.len();
            prune_settled_at_rules(&mut reminders);
            prop_assert_eq!(reminders.rules.len(), survivor_count);
        }
    }

    // ---- The tracker nudge family (#504, plan D-1..D-4) ----------------

    use crate::habit::{HabitClocks, HabitTarget, NonZeroCount};

    fn day5() -> crate::days::DayCalendar {
        crate::days::DayCalendar {
            // The common day convention: windows open at 05:00 local.
            day_start_time: chrono::NaiveTime::from_hms_opt(5, 0, 0).expect("05:00"),
            offset: chrono::FixedOffset::east_opt(0).expect("zero offset"),
        }
    }

    fn at(h: u32, m: u32) -> chrono::NaiveTime {
        chrono::NaiveTime::from_hms_opt(h, m, 0).expect("whole-minute time")
    }

    fn ymd(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
    }

    fn stamp(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Utc> {
        day5().instant(ymd(y, m, d), at(h, min))
    }

    fn tracker_habit(
        raw: u128,
        target: HabitTarget,
        anchor: Option<chrono::NaiveTime>,
    ) -> crate::habit::Habit {
        crate::habit::Habit {
            id: crate::ids::HabitId::from(uuid::Uuid::from_u128(raw)),
            board: crate::ids::BoardId::from(uuid::Uuid::from_u128(800)),
            title: format!("habit {raw}"),
            description: String::new(),
            target,
            order: 0,
            anchor_time: anchor,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: HabitClocks::all(ts(100)),
            continued_from: None,
            deleted: false,
            by: None,

            paused_until: None,
            pause_span: None,
        }
    }

    fn habits_of(habits: &[crate::habit::Habit]) -> HabitState {
        let mut state = HabitState::default();
        for habit in habits {
            state.habits.insert(habit.id, habit.clone());
        }
        state
    }

    /// Seeds the habit's derived count for `window_date` (the event
    /// fixture shape; replace semantics — the day's prior completions
    /// are dropped first, so a correction back below quota re-derives).
    fn log_count(
        habits: &mut HabitState,
        habit: &crate::habit::Habit,
        window_date: chrono::NaiveDate,
        count: u32,
    ) {
        use crate::habit_event::{HabitEvent, HabitEventKind};
        let cal = crate::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("zero offset"),
        };
        let stale: Vec<_> = habits
            .events
            .values()
            .filter(|event| event.habit == habit.id && cal.today(event.at) == window_date)
            .map(|event| event.id)
            .collect();
        for id in stale {
            habits.events.remove(&id);
        }
        let at = window_date.and_hms_opt(12, 0, 0).expect("noon").and_utc();
        for ordinal in 0..count {
            let id =
                crate::habit_event::legacy_habit_event_id(habit.id, window_date, at, Some(ordinal));
            let event = HabitEvent {
                id,
                habit: habit.id,
                kind: HabitEventKind::Completion,
                at,
                by: None,
                deleted: None,
            };
            habits.events.insert(id, event);
        }
    }

    fn tracker_ref(raw: u128) -> ReminderRef {
        ReminderRef::Tracker(crate::ids::HabitId::from(uuid::Uuid::from_u128(raw)))
    }

    #[test]
    fn tracker_ref_text_form_roundtrips() {
        let id = tracker_ref(42);
        assert!(id.text_form().starts_with("tracker:"));
        assert_eq!(ReminderRef::parse_text_form(&id.text_form()), Some(id));
        assert_eq!(ReminderRef::parse_text_form("tracker:not-a-uuid"), None);
    }

    const D: (i32, u32, u32) = (2026, 11, 5);

    #[allow(clippy::too_many_lines)] // the journey reads best as one scenario
    #[test]
    fn tracker_nudge_fires_once_at_the_anchor_and_not_again_in_the_window() {
        let habit = tracker_habit(
            1,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let habits = habits_of(std::slice::from_ref(&habit));
        let reminders = ReminderState::default();
        let defaults = ReminderDefaults::default();

        // Before the anchor reading: nothing.
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                stamp(D.0, D.1, D.2, 8, 0)
            ),
            Vec::new()
        );
        // At the anchor reading: exactly one firing, keyed at T*.
        let t_star = stamp(D.0, D.1, D.2, 9, 0);
        let firings = due_firings(
            &BTreeMap::new(),
            &TrackingState::default(),
            &habits,
            day5(),
            &reminders,
            &defaults,
            t_star,
        );
        assert_eq!(firings.len(), 1, "exactly one firing at T*");
        assert_eq!(firings[0].reminder, tracker_ref(1));
        assert!(matches!(firings[0].anchor, ReminderAnchor::Tracker(_)));
        assert_eq!(firings[0].occurrence, t_star);
        // The delivery receipt settles the key the firing minted: the
        // second tick in the same window fires nothing (the double-fire
        // guard — the key is the stable anchor reading, never a tick
        // stamp).
        let mut delivered = reminders.clone();
        delivered.deliveries.insert(ReminderDelivery {
            reminder: tracker_ref(1),
            occurrence: t_star,
            delivered_at: t_star,
        });
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                stamp(D.0, D.1, D.2, 10, 0)
            )
            .len()
                + due_firings(
                    &BTreeMap::new(),
                    &TrackingState::default(),
                    &habits,
                    day5(),
                    &delivered,
                    &defaults,
                    stamp(D.0, D.1, D.2, 10, 0)
                )
                .len(),
            1,
            "without the receipt the nudge re-fires (wrong), with it exactly once"
        );
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &delivered,
                &defaults,
                stamp(D.0, D.1, D.2, 10, 0)
            ),
            Vec::new()
        );
        // The delivered occurrence stays on the surface until dismissed.
        let surface = active_notifications(
            &BTreeMap::new(),
            &TrackingState::default(),
            &habits,
            day5(),
            &delivered,
            &defaults,
            stamp(D.0, D.1, D.2, 10, 0),
        );
        assert_eq!(surface.len(), 1);
        assert_eq!(surface[0].title, "habit 1");
        // The next window derives a fresh key and re-arms by construction.
        let next_day = stamp(2026, 11, 6, 9, 0);
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &delivered,
                &defaults,
                next_day
            )
            .len(),
            1,
            "re-arm on period rollover, no stored arm/disarm state"
        );
    }

    #[test]
    fn tracker_nudge_gate_is_the_current_period_quota() {
        let habit = tracker_habit(
            2,
            HabitTarget::PerWeek(NonZeroCount::new(2).unwrap()),
            Some(at(9, 0)),
        );
        let mut habits = habits_of(std::slice::from_ref(&habit));
        let reminders = ReminderState::default();
        let defaults = ReminderDefaults::default();
        let t_star = stamp(D.0, D.1, D.2, 9, 0);

        // Unmet weekly quota: the daily nudge fires.
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                t_star
            )
            .len(),
            1
        );
        // Met weekly quota: no nudge, and no surface row.
        log_count(&mut habits, &habit, ymd(D.0, D.1, D.2), 2);
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                t_star
            ),
            Vec::new()
        );
        assert_eq!(
            active_notifications(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                t_star
            ),
            Vec::new()
        );
        // A quota-correction back below quota re-opens the gate.
        log_count(&mut habits, &habit, ymd(D.0, D.1, D.2), 1);
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                t_star
            )
            .len(),
            1
        );
    }

    #[test]
    fn weekly_quota_met_this_week_silences_until_the_next_week() {
        let habit = tracker_habit(
            3,
            HabitTarget::PerWeek(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let mut habits = habits_of(std::slice::from_ref(&habit));
        let reminders = ReminderState::default();
        let defaults = ReminderDefaults::default();
        // The week's quota met on Monday (2026-11-02 is a Monday).
        log_count(&mut habits, &habit, ymd(2026, 11, 2), 1);
        // Every morning that week: silent.
        for day in [(3_u32, 4), (4, 5), (5, 6), (6, 7), (7, 8)] {
            let now = stamp(2026, 11, day.0, 10, 0);
            assert_eq!(
                due_firings(
                    &BTreeMap::new(),
                    &TrackingState::default(),
                    &habits,
                    day5(),
                    &reminders,
                    &defaults,
                    now
                ),
                Vec::new(),
                "met weekly quota silences the day"
            );
        }
        // The next week's window (Monday 2026-11-09): fires again.
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                stamp(2026, 11, 9, 10, 0)
            )
            .len(),
            1,
            "the gate reads canonical periods; a new week is a fresh gate"
        );
    }

    #[test]
    fn dismissal_silences_the_window_and_the_next_window_re_fires() {
        let habit = tracker_habit(
            4,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let habits = habits_of(&[habit]);
        let t_star = stamp(D.0, D.1, D.2, 9, 0);
        let reminders = ReminderState {
            deliveries: BTreeSet::from([ReminderDelivery {
                reminder: tracker_ref(4),
                occurrence: t_star,
                delivered_at: t_star,
            }]),
            dismissals: BTreeSet::from([ReminderDismissal {
                reminder: tracker_ref(4),
                occurrence: t_star,
                dismissed_at: t_star,
            }]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                stamp(D.0, D.1, D.2, 10, 0)
            ),
            Vec::new()
        );
        assert_eq!(
            active_notifications(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                stamp(D.0, D.1, D.2, 10, 0)
            ),
            Vec::new(),
            "a dismissed occurrence never returns"
        );
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                stamp(2026, 11, 6, 10, 0)
            )
            .len(),
            1,
            "per-device permanence scopes to the window; the next one re-fires"
        );
    }

    #[test]
    fn snooze_moves_the_nudge_for_both_readers() {
        let habit = tracker_habit(
            5,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let habits = habits_of(&[habit]);
        let t_star = stamp(D.0, D.1, D.2, 9, 0);
        let target = stamp(D.0, D.1, D.2, 10, 30);
        let reminders = ReminderState {
            snoozes: BTreeMap::from([(
                ReminderSnoozeKey {
                    reminder: tracker_ref(5),
                    occurrence: t_star,
                },
                target,
            )]),
            ..ReminderState::default()
        };
        let defaults = ReminderDefaults::default();
        // The chain walk moved the occurrence: silent at the base, due
        // at the target, for both readers.
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                t_star
            ),
            Vec::new()
        );
        let firings = due_firings(
            &BTreeMap::new(),
            &TrackingState::default(),
            &habits,
            day5(),
            &reminders,
            &defaults,
            target,
        );
        assert_eq!(firings.len(), 1);
        assert_eq!(firings[0].occurrence, target);
        // The surface shows the row only once the occurrence is
        // delivered (its predicate is delivered ∧ ¬dismissed).
        assert_eq!(
            active_notifications(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                target,
            ),
            Vec::new()
        );
        let mut delivered = reminders.clone();
        delivered.deliveries.insert(ReminderDelivery {
            reminder: tracker_ref(5),
            occurrence: target,
            delivered_at: target,
        });
        let surface = active_notifications(
            &BTreeMap::new(),
            &TrackingState::default(),
            &habits,
            day5(),
            &delivered,
            &defaults,
            target,
        );
        assert_eq!(surface.len(), 1);
        assert_eq!(surface[0].occurrence, target);
    }

    #[test]
    fn tracker_nudge_totality_dead_unanchored_or_missing_fires_nothing() {
        let defaults = ReminderDefaults::default();
        let now = stamp(D.0, D.1, D.2, 10, 0);
        // Tombstoned habit.
        let mut dead = tracker_habit(
            6,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        dead.deleted = true;
        let habits = habits_of(&[dead.clone()]);
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &ReminderState::default(),
                &defaults,
                now
            ),
            Vec::new()
        );
        // Cleared anchor.
        let unanchored = tracker_habit(6, HabitTarget::PerDay(NonZeroCount::new(1).unwrap()), None);
        let habits = habits_of(&[unanchored]);
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &ReminderState::default(),
                &defaults,
                now
            ),
            Vec::new()
        );
        // Missing row: a hand-constructed ref fires nothing (totality).
        let reminders = ReminderState::default();
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &HabitState::default(),
                day5(),
                &reminders,
                &defaults,
                now
            ),
            Vec::new()
        );
    }

    #[allow(clippy::too_many_lines)] // the three verdicts read best as one scenario
    #[test]
    fn stale_sweep_ages_a_tracker_receipt_once_its_gate_dies() {
        let defaults = ReminderDefaults::default();
        let habit = tracker_habit(
            7,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let mut habits = habits_of(std::slice::from_ref(&habit));
        // A receipt from 91 days ago at that window's anchor reading.
        let old = stamp(2026, 8, 5, 9, 0);
        let reminders = ReminderState {
            deliveries: BTreeSet::from([ReminderDelivery {
                reminder: tracker_ref(7),
                occurrence: old,
                delivered_at: old,
            }]),
            ..ReminderState::default()
        };
        let now = stamp(2026, 11, 5, 10, 0);
        // Anchor intact: the current window's reading differs from the
        // old row → unconsulted, but the alive current-window receipt
        // survives.
        let current = ReminderDelivery {
            reminder: tracker_ref(7),
            occurrence: stamp(D.0, D.1, D.2, 9, 0),
            delivered_at: stamp(D.0, D.1, D.2, 9, 0),
        };
        let mut with_current = reminders.clone();
        with_current.deliveries.insert(current);
        assert!(
            stale_deliveries(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &with_current,
                &defaults,
                now,
                delivery_prune_age()
            )
            .contains(&ReminderDelivery {
                reminder: tracker_ref(7),
                occurrence: old,
                delivered_at: old
            })
        );
        assert!(
            !stale_deliveries(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &with_current,
                &defaults,
                now,
                delivery_prune_age()
            )
            .contains(&current)
        );
        // Anchor cleared: the gate dies; the old row is unconsulted at
        // the gate clause too (not merely by the moved effective).
        habits.habits.get_mut(&habit.id).expect("row").anchor_time = None;
        assert!(
            stale_deliveries(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &with_current,
                &defaults,
                now,
                delivery_prune_age()
            )
            .contains(&ReminderDelivery {
                reminder: tracker_ref(7),
                occurrence: old,
                delivered_at: old
            })
        );
        // Quota met at the current window: the same unconsulted verdict.
        let mut habits = habits_of(std::slice::from_ref(&habit));
        log_count(&mut habits, &habit, ymd(D.0, D.1, D.2), 1);
        assert!(
            stale_deliveries(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &with_current,
                &defaults,
                now,
                delivery_prune_age()
            )
            .contains(&ReminderDelivery {
                reminder: tracker_ref(7),
                occurrence: old,
                delivered_at: old
            })
        );
    }

    #[test]
    fn tracker_payload_snapshots_the_habit_title_and_stays_normal() {
        let habit = tracker_habit(
            8,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let habits = habits_of(&[habit]);
        let t_star = stamp(D.0, D.1, D.2, 9, 0);
        let firing = ReminderFiring {
            reminder: tracker_ref(8),
            anchor: ReminderAnchor::Tracker(habit_by(8, &habits).id),
            occurrence: t_star,
        };
        let notes = notifications_for(
            &[firing],
            &BTreeMap::new(),
            &habits,
            &ReminderState::default(),
        );
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title, "habit 8");
        assert_eq!(notes[0].insistence, Insistence::Normal);
        // A missing row skips the payload (the totality rule)…
        assert_eq!(
            notifications_for(
                &[firing],
                &BTreeMap::new(),
                &HabitState::default(),
                &ReminderState::default()
            ),
            Vec::new()
        );
        // …and so does a tombstoned row.
        let mut dead_habits = habits.clone();
        dead_habits
            .habits
            .get_mut(&habit_by(8, &habits).id)
            .expect("row")
            .deleted = true;
        assert_eq!(
            notifications_for(
                &[firing],
                &BTreeMap::new(),
                &dead_habits,
                &ReminderState::default()
            ),
            Vec::new()
        );
    }

    fn habit_by(raw: u128, habits: &HabitState) -> crate::habit::Habit {
        habits
            .habits
            .get(&crate::ids::HabitId::from(uuid::Uuid::from_u128(raw)))
            .expect("fixture row")
            .clone()
    }

    #[test]
    fn night_owl_anchor_fires_in_the_window_tail_at_the_chosen_time() {
        // day_start 05:00, anchor 03:00: window D's key is D+1 03:00 —
        // the chosen wall-clock time, once per window.
        let habit = tracker_habit(
            9,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(3, 0)),
        );
        let habits = habits_of(&[habit]);
        let reminders = ReminderState::default();
        let defaults = ReminderDefaults::default();
        let t_star = stamp(2026, 11, 6, 3, 0);
        // Window D evening (2026-11-05 20:00): T* not yet reached.
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                &defaults,
                stamp(D.0, D.1, D.2, 20, 0)
            ),
            Vec::new()
        );
        // The tail morning (2026-11-06 03:00): fires, keyed at 03:00.
        let firings = due_firings(
            &BTreeMap::new(),
            &TrackingState::default(),
            &habits,
            day5(),
            &reminders,
            &defaults,
            t_star,
        );
        assert_eq!(firings.len(), 1);
        assert_eq!(firings[0].occurrence, t_star);
    }

    // ---- The deadline query (round-5 chunk 6, D2) ----------------------

    const BASE: i64 = 1_000_000;

    fn tasks_of(tasks: &[Task]) -> BTreeMap<TaskId, Task> {
        tasks.iter().map(|task| (task.id, task.clone())).collect()
    }

    fn next_of(
        tasks: &BTreeMap<TaskId, Task>,
        tracking: &TrackingState,
        habits: &HabitState,
        day: DayCalendar,
        reminders: &ReminderState,
        now: DateTime<Utc>,
    ) -> Option<DateTime<Utc>> {
        next_due_instant(
            tasks,
            tracking,
            habits,
            day,
            reminders,
            &ReminderDefaults::default(),
            now,
        )
    }

    fn next_for_tasks(tasks: &[Task], reminders: &ReminderState) -> Option<DateTime<Utc>> {
        next_of(
            &tasks_of(tasks),
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            reminders,
            ts(BASE),
        )
    }

    #[test]
    fn next_due_instant_pins_now_for_an_already_due_occurrence() {
        let task = live_task(1, Some(ts(BASE - 3_600)), 0);
        assert_eq!(
            next_for_tasks(&[task], &ReminderState::default()),
            Some(ts(BASE))
        );
    }

    #[test]
    fn next_due_instant_is_the_future_occurrence_itself() {
        let task = live_task(1, Some(ts(BASE + 600)), 0);
        assert_eq!(
            next_for_tasks(&[task], &ReminderState::default()),
            Some(ts(BASE + 600))
        );
    }

    #[test]
    fn next_due_instant_follows_the_snooze_chain() {
        let task = live_task(1, Some(ts(BASE)), 0);
        let mut reminders = ReminderState::default();
        reminders.snoozes.insert(
            ReminderSnoozeKey {
                reminder: ReminderRef::Default(task.id),
                occurrence: ts(BASE),
            },
            ts(BASE + 600),
        );
        assert_eq!(next_for_tasks(&[task], &reminders), Some(ts(BASE + 600)));
    }

    #[test]
    fn next_due_instant_skips_delivered_and_dismissed_occurrences() {
        let task = live_task(1, Some(ts(BASE + 600)), 0);
        let reminder = ReminderRef::Default(task.id);
        let mut delivered = ReminderState::default();
        delivered.deliveries.insert(ReminderDelivery {
            reminder,
            occurrence: ts(BASE + 600),
            delivered_at: ts(BASE),
        });
        assert_eq!(
            next_for_tasks(std::slice::from_ref(&task), &delivered),
            None
        );
        let mut dismissed = ReminderState::default();
        dismissed.dismissals.insert(ReminderDismissal {
            reminder,
            occurrence: ts(BASE + 600),
            dismissed_at: ts(BASE),
        });
        assert_eq!(next_for_tasks(&[task], &dismissed), None);
    }

    #[test]
    fn next_due_instant_honors_mute_and_the_open_gate() {
        let task = live_task(1, Some(ts(BASE + 600)), 0);
        let mut muted = ReminderState::default();
        muted.muted.insert(task.id);
        assert_eq!(next_for_tasks(std::slice::from_ref(&task), &muted), None);
        let done = Task {
            done: Some(ts(BASE)),
            ..task
        };
        assert_eq!(next_for_tasks(&[done], &ReminderState::default()), None);
    }

    #[test]
    fn next_due_instant_is_none_on_an_all_quiet_state() {
        assert_eq!(next_for_tasks(&[], &ReminderState::default()), None);
    }

    #[test]
    fn next_due_instant_sees_an_open_entry_crossing_after_now() {
        // 100 s of open work at `now`, a 300 s threshold: the crossing
        // lies 200 s ahead — invisible to an at-`now` crossing read.
        let mut tracking = TrackingState::default();
        let entry = work_entry(7, BASE - 100, None);
        tracking.entries.insert(entry.id, entry);
        let mut reminders = ReminderState::default();
        let rule = break_rule(9, 300, "break", Insistence::Normal);
        reminders.break_rules.insert(rule.id, rule);
        assert_eq!(
            next_of(
                &BTreeMap::new(),
                &tracking,
                &HabitState::default(),
                day(),
                &reminders,
                ts(BASE)
            ),
            Some(ts(BASE + 200))
        );
    }

    #[test]
    fn next_due_instant_wakes_at_an_anchored_nudge_with_an_unmet_quota() {
        let habit = tracker_habit(
            9,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let habits = habits_of(&[habit]);
        assert_eq!(
            next_of(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &ReminderState::default(),
                stamp(D.0, D.1, D.2, 8, 0)
            ),
            Some(stamp(D.0, D.1, D.2, 9, 0))
        );
    }

    #[test]
    fn next_due_instant_wakes_at_the_day_boundary_once_the_quota_is_met() {
        let habit = tracker_habit(
            9,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let mut habits = habits_of(std::slice::from_ref(&habit));
        log_count(&mut habits, &habit, ymd(D.0, D.1, D.2), 1);
        // Met today: no nudge candidate, only the window roll (05:00
        // the next morning under `day5`).
        assert_eq!(
            next_of(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &ReminderState::default(),
                stamp(D.0, D.1, D.2, 8, 0)
            ),
            Some(stamp(D.0, D.1, D.2 + 1, 5, 0))
        );
    }

    /// The deadline-property input: the shared reminder universe
    /// (`app_state_strategy` — tasks, rules, receipts, snoozes, mute,
    /// alarms, tracking entries) extended with the families its row
    /// builder does not mint: `At` rules on generated tasks, break
    /// rules, and anchored habits with logs around `now`'s window, under
    /// a varied day convention.
    #[allow(clippy::type_complexity)] // the evaluator's own parameter list
    fn deadline_input() -> impl Strategy<
        Value = (
            BTreeMap<TaskId, Task>,
            TrackingState,
            HabitState,
            DayCalendar,
            ReminderState,
            ReminderDefaults,
            DateTime<Utc>,
        ),
    > {
        (
            test_support::app_state_strategy(),
            test_support::reminder_offset_strategy(),
            test_support::timestamp_strategy(),
            prop::collection::vec(test_support::timestamp_strategy(), 0..=3),
            prop::collection::vec(1_i64..=7_200, 0..=2),
            prop::collection::vec(test_support::habit_strategies::habit_strategy(), 0..=3),
            prop::collection::vec(0_u32..=3, 9),
            0_usize..3,
            0_usize..4,
        )
            .prop_map(
                |(app, offset, now, at_instants, thresholds, habit_rows, counts, start, zone)| {
                    let day = DayCalendar {
                        day_start_time: [at(0, 0), at(5, 0), at(22, 0)][start],
                        offset: chrono::FixedOffset::east_opt([0, 7_200, -25_200, 19_800][zone])
                            .expect("in-range offset"),
                    };
                    let tasks = app.tasks;
                    let mut reminders = app.reminders;
                    let task_ids: Vec<TaskId> = tasks.keys().copied().collect();
                    for (i, instant) in at_instants.into_iter().enumerate() {
                        let Some(&task) = task_ids.get(i % task_ids.len().max(1)) else {
                            continue;
                        };
                        let id = ReminderRuleId::from(uuid::Uuid::from_u128(0xD0_0000 + i as u128));
                        reminders.rules.insert(
                            id,
                            ReminderRule {
                                insistence: Insistence::Normal,
                                id,
                                task,
                                kind: ReminderKind::At(
                                    AtInstant::whole_second(instant).expect("whole seconds"),
                                ),
                                created_at: ts(100),
                                updated_at: ts(100),
                                by: None,
                            },
                        );
                    }
                    for (i, secs) in thresholds.into_iter().enumerate() {
                        let rule =
                            break_rule(0xE0_0000 + i as u128, secs, "break", Insistence::Normal);
                        reminders.break_rules.insert(rule.id, rule);
                    }
                    let mut habits = HabitState::default();
                    let today = day.today(now);
                    for (h, habit) in habit_rows.into_iter().enumerate() {
                        for (w, date) in [today.pred_opt(), Some(today), today.succ_opt()]
                            .into_iter()
                            .flatten()
                            .enumerate()
                        {
                            log_count(
                                &mut habits,
                                &habit,
                                date,
                                counts[(h * 3 + w) % counts.len()],
                            );
                        }
                        habits.habits.insert(habit.id, habit);
                    }
                    (
                        tasks,
                        app.tracking,
                        habits,
                        day,
                        reminders,
                        ReminderDefaults {
                            default_before: offset,
                        },
                        now,
                    )
                },
            )
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        /// P1 (never late) + P2 (prompt at `now`) + P3 (tight, with the
        /// day-boundary exception): the deadline query and the firing
        /// evaluation never disagree on the same state.
        #[test]
        fn next_due_instant_agrees_with_the_firing_evaluation(
            (tasks, tracking, habits, day, reminders, defaults, now) in deadline_input(),
        ) {
            let firings_at = |t: DateTime<Utc>| {
                due_firings(&tasks, &tracking, &habits, day, &reminders, &defaults, t)
            };
            let next = next_due_instant(&tasks, &tracking, &habits, day, &reminders, &defaults, now);
            if !firings_at(now).is_empty() {
                prop_assert_eq!(next, Some(now), "P2: due firings pin the deadline to now");
                return Ok(());
            }
            let Some(deadline) = next else {
                return Ok(());
            };
            prop_assert!(deadline > now, "a quiet state's deadline lies strictly ahead");
            let span = (deadline - now).num_seconds();
            let mut probes = vec![now];
            for quarter in 1..=3 {
                if let Some(step) = chrono::TimeDelta::try_seconds(span / 4 * quarter) {
                    probes.extend(now.checked_add_signed(step));
                }
            }
            probes.extend(
                deadline
                    .checked_sub_signed(chrono::TimeDelta::try_seconds(1).expect("one second"))
                    .filter(|probe| *probe >= now),
            );
            for probe in probes.into_iter().filter(|probe| *probe < deadline) {
                prop_assert!(
                    firings_at(probe).is_empty(),
                    "P1: a firing became due at {} before the deadline {}",
                    probe,
                    deadline
                );
            }
            prop_assert!(
                deadline == day.next_boundary(now) || !firings_at(deadline).is_empty(),
                "P3: the deadline {} is neither the day boundary nor a due instant",
                deadline
            );
        }
    }

    // ---- The nudge-day gate (H4 D2, O-1's nudge law) -------------------

    use crate::habit::AnchorDay;
    use chrono::Datelike as _;

    fn anchored_habit(
        raw: u128,
        target: HabitTarget,
        anchor: Option<chrono::NaiveTime>,
        anchor_day: Option<AnchorDay>,
    ) -> crate::habit::Habit {
        let mut habit = tracker_habit(raw, target, anchor);
        habit.anchor_day = anchor_day;
        habit
    }

    fn firings_on(habits: &HabitState, now: DateTime<Utc>) -> Vec<ReminderFiring> {
        due_firings(
            &BTreeMap::new(),
            &TrackingState::default(),
            habits,
            day5(),
            &ReminderState::default(),
            &ReminderDefaults::default(),
            now,
        )
    }

    /// Week of 2026-11-02 (Monday) .. 2026-11-08 (Sunday).
    fn week_dates() -> [chrono::NaiveDate; 7] {
        let monday = ymd(2026, 11, 2);
        assert_eq!(
            monday.weekday(),
            chrono::Weekday::Mon,
            "the fixture week starts Monday"
        );
        std::array::from_fn(|i| {
            monday + chrono::Duration::days(i64::try_from(i).expect("index fits"))
        })
    }

    #[test]
    fn tracker_firing_waits_for_the_anchor_day() {
        let wednesday = anchored_habit(
            1,
            HabitTarget::PerWeek(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
            Some(AnchorDay::Weekday(chrono::Weekday::Wed)),
        );
        let habits = habits_of(std::slice::from_ref(&wednesday));
        let week = week_dates();
        // Monday and Tuesday: silent — the nudge has not armed yet.
        for day in &week[..2] {
            for probe in [at(8, 0), at(12, 0), at(23, 0)] {
                let now = day5().instant(*day, probe);
                assert!(
                    firings_on(&habits, now).is_empty(),
                    "no firing before the anchor day at {day} {probe}"
                );
            }
        }
        // Wednesday at the anchor reading: the nudge arms.
        let arm = day5().instant(week[2], at(9, 0));
        let firings = firings_on(&habits, arm);
        assert_eq!(firings.len(), 1);
        assert_eq!(firings[0].reminder, tracker_ref(1));
        assert_eq!(firings[0].occurrence, arm);
        // Armed through the window's end: every later day reads its own
        // day-anchored occurrence (quota-gated as today).
        for day in &week[3..] {
            let probe = day5().instant(*day, at(9, 0));
            let firings = firings_on(&habits, probe);
            assert_eq!(firings.len(), 1, "armed on {day}");
            assert_eq!(firings[0].occurrence, probe);
        }
    }

    /// The law's else-branch: without an anchor day the nudge reads the
    /// period's start as its arm day — for the weekly habit that means
    /// the gate is inert on every day of the window (today ≥ Monday
    /// always), so the per-day re-arm is byte-identical to the
    /// pre-change engine.
    #[test]
    fn tracker_firing_without_a_day_starts_at_the_period_start() {
        let weekly = anchored_habit(
            1,
            HabitTarget::PerWeek(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
            None,
        );
        let habits = habits_of(std::slice::from_ref(&weekly));
        for day in week_dates() {
            let probe = day5().instant(day, at(9, 0));
            let firings = firings_on(&habits, probe);
            assert_eq!(firings.len(), 1, "daily re-arm on {day}");
            assert_eq!(firings[0].occurrence, probe);
        }
        // Monthly: the arm day is the calendar 1st — the gate is inert
        // on every day of the month.
        let monthly = anchored_habit(
            2,
            HabitTarget::PerMonth(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
            None,
        );
        let habits = habits_of(std::slice::from_ref(&monthly));
        for d in [1u32, 15, 28] {
            let probe = day5().instant(ymd(2026, 11, d), at(9, 0));
            let firings = firings_on(&habits, probe);
            assert_eq!(firings.len(), 1, "monthly re-arm on day {d}");
            assert_eq!(firings[0].occurrence, probe);
        }
    }

    #[test]
    fn tracker_firing_month_day_clamps_into_the_window() {
        // 2026 is not a leap year: February has 28 days, so the 31
        // clamps to the 28th (the domain's documented leniency).
        let february = anchored_habit(
            3,
            HabitTarget::PerMonth(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
            Some(AnchorDay::MonthDay(
                crate::habit::MonthDay::new(31).expect("31 is a valid month day"),
            )),
        );
        let habits = habits_of(std::slice::from_ref(&february));
        for d in [10u32, 27] {
            let probe = day5().instant(ymd(2026, 2, d), at(9, 0));
            assert!(
                firings_on(&habits, probe).is_empty(),
                "silent before the clamped arm day on Feb {d}"
            );
        }
        let arm = day5().instant(ymd(2026, 2, 28), at(9, 0));
        let firings = firings_on(&habits, arm);
        assert_eq!(firings.len(), 1);
        assert_eq!(firings[0].occurrence, arm);
    }

    #[test]
    fn tracker_firing_per_day_ignores_the_day_field() {
        // The documented inert leniency: a weekday anchor on a PerDay
        // habit never gates — daily behavior throughout.
        let daily = anchored_habit(
            4,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
            Some(AnchorDay::Weekday(chrono::Weekday::Wed)),
        );
        let habits = habits_of(std::slice::from_ref(&daily));
        let monday = ymd(2026, 11, 2);
        let probe = day5().instant(monday, at(9, 0));
        let firings = firings_on(&habits, probe);
        assert_eq!(firings.len(), 1, "a PerDay habit nudges every day");
        assert_eq!(firings[0].occurrence, probe);
    }

    #[test]
    fn tracker_snooze_chain_composes_with_the_day_gate() {
        let wednesday = anchored_habit(
            5,
            HabitTarget::PerWeek(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
            Some(AnchorDay::Weekday(chrono::Weekday::Wed)),
        );
        let habits = habits_of(std::slice::from_ref(&wednesday));
        let week = week_dates();
        // A snooze stamped on a PRE-gate occurrence must stay inert:
        // the gate runs first, so Tuesday's chain never walks.
        let tuesday_base = day5().instant(week[1], at(9, 0));
        let mut snoozed = ReminderState::default();
        snoozed.snoozes.insert(
            ReminderSnoozeKey {
                reminder: tracker_ref(5),
                occurrence: tuesday_base,
            },
            day5().instant(week[1], at(12, 0)),
        );
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &snoozed,
                &ReminderDefaults::default(),
                day5().instant(week[1], at(12, 0)),
            ),
            Vec::new(),
            "the pre-gate snoozed occurrence never fires"
        );
        // A snooze on the armed Wednesday occurrence moves the firing
        // to the snooze target (the walk reads the map after the gate).
        let wednesday_base = day5().instant(week[2], at(9, 0));
        let target = day5().instant(week[2], at(13, 0));
        snoozed.snoozes.insert(
            ReminderSnoozeKey {
                reminder: tracker_ref(5),
                occurrence: wednesday_base,
            },
            target,
        );
        assert_eq!(
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &snoozed,
                &ReminderDefaults::default(),
                day5().instant(week[2], at(10, 0)),
            ),
            Vec::new()
        );
        let firings = due_firings(
            &BTreeMap::new(),
            &TrackingState::default(),
            &habits,
            day5(),
            &snoozed,
            &ReminderDefaults::default(),
            target,
        );
        assert_eq!(firings.len(), 1);
        assert_eq!(firings[0].occurrence, target);
    }

    // The H4 D2 property: within a window the gate's armed set is a
    // suffix of the window's days — silent strictly before the
    // `nudge_day`, armed from it on (the day-anchored occurrence is
    // the plain engine's), and the arm day never escapes the
    // canonical window (it is `nudge_day`'s own invariant, consumed
    // not re-policed).
    proptest! {
        #![proptest_config(crate::test_support::proptest_config(24))]
        #[test]
        fn tracker_day_gate_armed_set_is_a_window_suffix(
            wd in 0_u32..7,
        ) {
            let weekday = match wd {
                0 => chrono::Weekday::Mon,
                1 => chrono::Weekday::Tue,
                2 => chrono::Weekday::Wed,
                3 => chrono::Weekday::Thu,
                4 => chrono::Weekday::Fri,
                5 => chrono::Weekday::Sat,
                _ => chrono::Weekday::Sun,
            };
            let habit = anchored_habit(
                6,
                HabitTarget::PerWeek(NonZeroCount::new(1).unwrap()),
                Some(at(9, 0)),
                Some(AnchorDay::Weekday(weekday)),
            );
            let habits = habits_of(std::slice::from_ref(&habit));
            let week = week_dates();
            let arm = crate::habit::nudge_day(
                &habit,
                WindowStart::of_period(habit.target.kind(), week[0]),
            );
            prop_assert!(
                arm >= week[0] && arm <= week[6],
                "the arm day never escapes the canonical window"
            );
            for day in &week {
                let probe = day5().instant(*day, at(9, 0));
                let armed = firings_on(&habits, probe).len() == 1;
                let today = day5().today(probe);
                prop_assert_eq!(armed, today >= arm, "arming is the window suffix");
            }
        }
    }
    // ---- HF4: the engine arm over the scheduled-day set / override ----

    /// US-5 AC-2 engine arm (`nudge_arms_on_each_scheduled_day_only_
    /// engine_arm`): a weekly habit with a day set fires on each
    /// scheduled day (quota-gated) and on no other day of the window —
    /// the composed `due_firings` read, not just the pure gate.
    #[test]
    fn nudge_arms_on_each_scheduled_day_only_engine_arm() {
        let mut habit = tracker_habit(
            1,
            HabitTarget::PerWeek(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        habit.scheduled_days = Some(
            crate::habit::WeekdaySet::new([
                chrono::Weekday::Mon,
                chrono::Weekday::Wed,
                chrono::Weekday::Fri,
            ])
            .expect("three days"),
        );
        let habits = habits_of(&[habit]);
        let reminders = ReminderState::default();
        let defaults = ReminderDefaults::default();
        // ISO week Mon 2026-11-16 .. Sun 2026-11-22, day5-style
        // UTC-midnight calendar.
        let d = |dd: u32| stamp(2026, 11, dd, 10, 0);
        let armed = |day: u32| {
            !due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                crate::days::DayCalendar {
                    day_start_time: chrono::NaiveTime::MIN,
                    offset: chrono::FixedOffset::east_opt(0).unwrap(),
                },
                &reminders,
                &defaults,
                d(day),
            )
            .is_empty()
        };
        assert!(armed(16), "Mon: armed");
        assert!(!armed(17), "Tue: silent");
        assert!(armed(18), "Wed: armed again (distinct occurrence)");
        assert!(!armed(19), "Thu: silent");
        assert!(armed(20), "Fri: armed");
        assert!(!armed(21), "Sat: silent");
        assert!(!armed(22), "Sun: silent");
    }

    /// US-5 AC-1 engine arm (`preschedule_window_arms_no_nudge`): a
    /// weekly habit whose scheduled days have not begun arms no nudge —
    /// the pre-schedule window is silent (and the off-days stay silent
    /// forever; the armed day arms).
    #[test]
    fn preschedule_window_arms_no_nudge() {
        let mut habit = tracker_habit(
            1,
            HabitTarget::PerWeek(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        // Only Friday scheduled; the week of Mon 2026-11-16.
        habit.scheduled_days =
            Some(crate::habit::WeekdaySet::new([chrono::Weekday::Fri]).expect("one day"));
        let habits = habits_of(&[habit]);
        let reminders = ReminderState::default();
        let defaults = ReminderDefaults::default();
        let day = crate::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        };
        let read = |y: i32, m: u32, dd: u32, h: u32| {
            due_firings(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day,
                &reminders,
                &defaults,
                stamp(y, m, dd, h, 0),
            )
        };
        // Wednesday 10:00 — before the first scheduled day: silent even
        // after the day's anchor time has passed.
        assert_eq!(read(2026, 11, 18, 10), Vec::new());
        // Friday at the anchor: armed.
        assert_eq!(read(2026, 11, 20, 9).len(), 1);
        // Saturday — past the scheduled day, not itself scheduled:
        // silent (the day-set gate is membership, not "from the arm
        // day on"; US-5 AC-2's "no other day of the window").
        assert_eq!(read(2026, 11, 21, 10), Vec::new());
    }

    /// US-6 AC-2 engine arm: the tracker snooze honors the habit's
    /// chosen unit — a `Days` snooze moves the effective occurrence by
    /// whole days, an `Hours` one by hours (the `ReminderRef::Tracker`
    /// chain walk is unit-agnostic; the habit's grammar selects the
    /// duration the snooze affordance applies).
    #[test]
    fn tracker_snooze_applies_the_habits_chosen_unit() {
        let unit_duration = |snooze: crate::habit::HabitSnooze| snooze.duration();
        assert_eq!(
            unit_duration(crate::habit::HabitSnooze::Hours(2)),
            chrono::TimeDelta::try_hours(2).unwrap()
        );
        assert_eq!(
            unit_duration(crate::habit::HabitSnooze::Days(1)),
            chrono::TimeDelta::try_days(1).unwrap()
        );
        // The chain walk: a snoozed tracker occurrence moves to the
        // snooze target and the walk preserves it.
        let habit = tracker_habit(
            1,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let habits = habits_of(&[habit]);
        let mut reminders = ReminderState::default();
        let base = stamp(2026, 11, 5, 9, 0);
        reminders.snoozes.insert(
            ReminderSnoozeKey {
                reminder: tracker_ref(1),
                occurrence: base,
            },
            base + chrono::TimeDelta::try_days(1).unwrap(),
        );
        let day = day5();
        let got = tracker_effective_occurrence(
            &habits.habits[&crate::ids::HabitId::from(uuid::Uuid::from_u128(1))],
            day,
            &reminders,
            stamp(2026, 11, 5, 9, 30),
        );
        assert_eq!(got, Some(base + chrono::TimeDelta::try_days(1).unwrap()));
    }

    // ---- #1608 survivor pins ------------------------------------------

    #[test]
    fn reminder_kind_is_due_offset_splits_the_arms() {
        let due = ReminderKind::DueOffset(ReminderOffset::at_due());
        let at = ReminderKind::At(AtInstant::whole_second(ts(100)).unwrap());
        assert!(due.is_due_offset());
        assert!(!at.is_due_offset());
    }

    #[test]
    fn remove_break_rule_prunes_only_its_own_rows() {
        let (keep, drop) = (
            break_rule(1, 5_400, "keep", Insistence::Normal),
            break_rule(2, 5_400, "drop", Insistence::Normal),
        );
        let ref_of = |id: u128| ReminderRef::Break(BreakRuleId::from(uuid::Uuid::from_u128(id)));
        let (keep_id, drop_id) = (keep.id, drop.id);
        let mut state = ReminderState {
            break_rules: BTreeMap::from([(keep_id, keep), (drop_id, drop)]),
            ..ReminderState::default()
        };
        for id in [1_u128, 2] {
            let reminder = ref_of(id);
            state.deliveries.insert(ReminderDelivery {
                reminder,
                occurrence: ts(1_000),
                delivered_at: ts(1_001),
            });
            state.dismissals.insert(ReminderDismissal {
                reminder,
                occurrence: ts(1_000),
                dismissed_at: ts(1_002),
            });
            state.snoozes.insert(
                ReminderSnoozeKey {
                    reminder,
                    occurrence: ts(1_000),
                },
                ts(2_000),
            );
        }
        remove_break_rule(&mut state, drop_id);
        assert!(!state.break_rules.contains_key(&drop_id));
        assert!(state.break_rules.contains_key(&keep_id));
        let keep_ref = ref_of(1); // the keep rule's raw

        assert!(state.deliveries.iter().all(|d| d.reminder == keep_ref));
        assert!(state.dismissals.iter().all(|d| d.reminder == keep_ref));
        assert!(state.snoozes.keys().all(|key| key.reminder == keep_ref));
    }

    #[test]
    fn delivery_prune_age_bounds_the_sweep_horizon() {
        // A 89-day-old row is not yet prunable; a 91-day-old row is —
        // the horizon is the documented ~90-day window, asserted
        // structurally through the sweep, never as a constant.
        let task = live_task(1, Some(ts(BASE + 600)), 0);
        let tasks = tasks_with(&task);
        let reminder = ReminderRef::Default(task.id);
        let within = ReminderDelivery {
            reminder,
            occurrence: ts(BASE - 89 * 86_400),
            delivered_at: ts(BASE - 89 * 86_400),
        };
        let beyond = ReminderDelivery {
            reminder,
            occurrence: ts(BASE - 91 * 86_400),
            delivered_at: ts(BASE - 91 * 86_400),
        };
        let reminders = ReminderState {
            deliveries: BTreeSet::from([within, beyond]),
            ..ReminderState::default()
        };
        let swept = stale_deliveries(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            ts(BASE),
            delivery_prune_age(),
        );
        assert!(!swept.contains(&within), "89 days is inside the horizon");
        assert!(swept.contains(&beyond), "91 days is beyond the horizon");
    }

    #[test]
    fn stale_sweep_keeps_an_old_aligned_at_rule_receipt() {
        // An eligible At rule whose (old) occurrence still is the
        // rule's current one: the receipt is consulted and survives.
        let task = live_task(1, None, 0);
        let tasks = tasks_with(&task);
        let instant = ts(BASE - 100 * 86_400); // old enough to pass the age filter
        let rule = at_rule(10, task.id, instant);
        let id = rule.id;
        let aligned = ReminderDelivery {
            reminder: ReminderRef::Rule(id),
            occurrence: instant,
            delivered_at: instant,
        };
        let reminders = ReminderState {
            rules: BTreeMap::from([(id, rule)]),
            deliveries: BTreeSet::from([aligned]),
            ..ReminderState::default()
        };
        let swept = stale_deliveries(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            ts(BASE),
            delivery_prune_age(),
        );
        assert!(
            !swept.contains(&aligned),
            "the aligned receipt is consulted"
        );
    }

    #[test]
    fn stale_sweep_ages_an_ineligible_at_rules_aligned_receipt() {
        // A muted task's At rule is not consulted at all: even its
        // aligned receipt ages out (the gate clause decides, not just
        // the moved occurrence).
        let task = live_task(1, None, 0);
        let tasks = tasks_with(&task);
        let instant = ts(BASE - 100 * 86_400);
        let rule = at_rule(10, task.id, instant);
        let id = rule.id;
        let aligned = ReminderDelivery {
            reminder: ReminderRef::Rule(id),
            occurrence: instant,
            delivered_at: instant,
        };
        let reminders = ReminderState {
            rules: BTreeMap::from([(id, rule)]),
            deliveries: BTreeSet::from([aligned]),
            muted: BTreeSet::from([task.id]),
            ..ReminderState::default()
        };
        let swept = stale_deliveries(
            &tasks,
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            ts(BASE),
            delivery_prune_age(),
        );
        assert!(swept.contains(&aligned), "the ineligible receipt ages out");
    }

    #[test]
    fn stale_sweep_keeps_an_adhoc_alarms_aligned_receipt_and_sweeps_drift() {
        use crate::ids::AdhocAlarmId;
        let fire_at = ts(BASE - 100 * 86_400);
        let alarm = AdhocAlarm {
            id: AdhocAlarmId::from(uuid::Uuid::from_u128(20)),
            label: "alarm".into(),
            fire_at,
            insistence: Insistence::Normal,
            created_at: ts(100),
        };
        let reminder = ReminderRef::Adhoc(alarm.id);
        let aligned = ReminderDelivery {
            reminder,
            occurrence: fire_at,
            delivered_at: fire_at,
        };
        let drifted = ReminderDelivery {
            reminder,
            occurrence: fire_at - chrono::TimeDelta::try_hours(1).unwrap(),
            delivered_at: fire_at - chrono::TimeDelta::try_hours(1).unwrap(),
        };
        let reminders = ReminderState {
            alarms: BTreeMap::from([(alarm.id, alarm)]),
            deliveries: BTreeSet::from([aligned, drifted]),
            ..ReminderState::default()
        };
        let swept = stale_deliveries(
            &BTreeMap::new(),
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            ts(BASE),
            delivery_prune_age(),
        );
        assert!(
            !swept.contains(&aligned),
            "the alarm's current receipt is consulted"
        );
        assert!(swept.contains(&drifted), "a drifted receipt is unconsulted");
    }

    #[test]
    fn tracker_eligible_gates_on_live_anchor_and_pause() {
        let day = day5();
        let now = stamp(2026, 11, 5, 10, 0);
        let anchored = tracker_habit(
            1,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let habits = habits_of(std::slice::from_ref(&anchored));
        assert!(
            tracker_eligible(&anchored, &habits, day, now),
            "live, anchored, quota unmet: eligible"
        );
        // Dead with an anchor still set: ineligible.
        let mut dead = anchored.clone();
        dead.deleted = true;
        let dead_habits = habits_of(std::slice::from_ref(&dead));
        assert!(!tracker_eligible(&dead, &dead_habits, day, now));
        // Live without an anchor: ineligible.
        let mut unanchored = anchored.clone();
        unanchored.anchor_time = None;
        let unanchored_habits = habits_of(std::slice::from_ref(&unanchored));
        assert!(!tracker_eligible(&unanchored, &unanchored_habits, day, now));
        // Paused through today: ineligible; lapsed pause re-arms.
        let mut paused = anchored.clone();
        paused.paused_until = Some(ymd(2026, 11, 5));
        let paused_habits = habits_of(std::slice::from_ref(&paused));
        assert!(!tracker_eligible(&paused, &paused_habits, day, now));
        let mut lapsed = anchored.clone();
        lapsed.paused_until = Some(ymd(2026, 11, 4));
        let lapsed_habits = habits_of(std::slice::from_ref(&lapsed));
        assert!(tracker_eligible(&lapsed, &lapsed_habits, day, now));
    }

    /// The containment rewrite's nudge law (catalogue 21, D-e7): the
    /// gate reads the SPAN's containment at the reading instant — an
    /// active span disarms; a scheduled span keeps nudges FIRING until
    /// the start instant (they disarm the moment the span begins, no
    /// sweep); a date-only legacy row keeps today's date law verbatim
    /// (the D-e6.4 fallback); a lapsed span re-arms.
    #[test]
    fn the_nudge_gate_reads_span_containment_not_the_date_leg() {
        let day = day5();
        let now = stamp(2026, 11, 5, 10, 0);
        let anchored = tracker_habit(
            1,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let ws =
            |d: chrono::NaiveDate| crate::days::window_start(d, day.day_start_time, day.offset);
        // Active: disarmed.
        let mut active = anchored.clone();
        active.pause_span = Some(crate::habit::PauseSpan {
            from: ws(ymd(2026, 11, 4)),
            until: ws(ymd(2026, 11, 6)),
        });
        let habits = habits_of(std::slice::from_ref(&active));
        assert!(
            !tracker_eligible(&active, &habits, day, now),
            "the active span disarms the nudge"
        );
        // Scheduled: the nudge FIRING until the start instant (the
        // stale legacy date leg alone would have disarmed it).
        let mut scheduled = anchored.clone();
        scheduled.pause_span = Some(crate::habit::PauseSpan {
            from: ws(ymd(2026, 11, 7)),
            until: ws(ymd(2026, 11, 14)),
        });
        let habits = habits_of(std::slice::from_ref(&scheduled));
        assert!(
            tracker_eligible(&scheduled, &habits, day, now),
            "a scheduled pause keeps nudges armed until its start"
        );
        // Date-only legacy row (span None): today's date law verbatim —
        // through-today disarms, lapsed re-arms.
        let mut legacy = anchored.clone();
        legacy.paused_until = Some(ymd(2026, 11, 5));
        let habits = habits_of(std::slice::from_ref(&legacy));
        assert!(
            !tracker_eligible(&legacy, &habits, day, now),
            "the span-None fallback keeps the date law"
        );
        let mut legacy_lapsed = anchored.clone();
        legacy_lapsed.paused_until = Some(ymd(2026, 11, 4));
        let habits = habits_of(std::slice::from_ref(&legacy_lapsed));
        assert!(tracker_eligible(&legacy_lapsed, &habits, day, now));
        // A lapsed SPAN (ended before now): re-armed.
        let mut lapsed_span = anchored.clone();
        lapsed_span.pause_span = Some(crate::habit::PauseSpan {
            from: ws(ymd(2026, 11, 3)),
            until: ws(ymd(2026, 11, 4)),
        });
        let habits = habits_of(std::slice::from_ref(&lapsed_span));
        assert!(
            tracker_eligible(&lapsed_span, &habits, day, now),
            "the lapsed span re-arms honestly"
        );
    }

    #[test]
    fn next_due_instant_ignores_a_delivered_at_pass_occurrence() {
        let task = live_task(1, None, 0);
        let tasks = tasks_with(&task);
        let instant = ts(BASE + 600);
        let rule = at_rule(10, task.id, instant);
        let id = rule.id;
        let mut reminders = ReminderState {
            rules: BTreeMap::from([(id, rule)]),
            ..ReminderState::default()
        };
        reminders.deliveries.insert(ReminderDelivery {
            reminder: ReminderRef::Rule(id),
            occurrence: instant,
            delivered_at: ts(BASE),
        });
        assert_eq!(
            next_of(
                &tasks,
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                ts(BASE)
            ),
            None,
            "a delivered, undismissed At occurrence is settled for the deadline"
        );
    }

    #[test]
    fn next_due_instant_ignores_a_delivered_alarm_occurrence() {
        use crate::ids::AdhocAlarmId;
        let instant = ts(BASE + 600);
        let alarm = AdhocAlarm {
            id: AdhocAlarmId::from(uuid::Uuid::from_u128(20)),
            label: "alarm".into(),
            fire_at: instant,
            insistence: Insistence::Normal,
            created_at: ts(100),
        };
        let reminder = ReminderRef::Adhoc(alarm.id);
        let mut reminders = ReminderState {
            alarms: BTreeMap::from([(alarm.id, alarm)]),
            ..ReminderState::default()
        };
        reminders.deliveries.insert(ReminderDelivery {
            reminder,
            occurrence: instant,
            delivered_at: ts(BASE),
        });
        assert_eq!(
            next_of(
                &BTreeMap::new(),
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                ts(BASE)
            ),
            None,
            "a delivered, undismissed alarm occurrence is settled for the deadline"
        );
    }

    // ---- #1608 fix-up survivors ---------------------------------------

    #[test]
    fn stale_sweep_keeps_a_break_rules_aligned_receipt() {
        // The break pass consults a row at the current crossing: a
        // delivery at exactly that crossing is aligned and survives the
        // sweep (the `!=` comparator decides, not the age filter).
        let rule = break_rule(1, 5_400, "break", Insistence::Normal);
        let id = rule.id;
        let start = BASE - 100 * 86_400 - 10_800;
        let entry = work_entry(1, start, Some(start + 7_200));
        let crossing = ts(start + 5_400);
        let aligned = ReminderDelivery {
            reminder: ReminderRef::Break(id),
            occurrence: crossing,
            delivered_at: crossing,
        };
        let reminders = ReminderState {
            break_rules: BTreeMap::from([(id, rule)]),
            deliveries: BTreeSet::from([aligned]),
            ..ReminderState::default()
        };
        let swept = stale_deliveries(
            &BTreeMap::new(),
            &tracking_of(std::slice::from_ref(&entry)),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            ts(BASE),
            delivery_prune_age(),
        );
        assert!(
            !swept.contains(&aligned),
            "the aligned receipt is consulted"
        );
    }

    #[test]
    fn stale_sweep_keeps_a_row_exactly_at_the_horizon_cutoff() {
        // The age filter is strictly-older: a row whose occurrence is
        // exactly `now - horizon` is not yet prunable.
        let at_cutoff = ReminderDelivery {
            reminder: ReminderRef::Rule(crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(
                999,
            ))),
            occurrence: ts(BASE - delivery_prune_age().num_seconds()),
            delivered_at: ts(BASE - delivery_prune_age().num_seconds()),
        };
        let reminders = ReminderState {
            deliveries: BTreeSet::from([at_cutoff]),
            ..ReminderState::default()
        };
        let swept = stale_deliveries(
            &BTreeMap::new(),
            &TrackingState::default(),
            &HabitState::default(),
            day(),
            &reminders,
            &ReminderDefaults::default(),
            ts(BASE),
            delivery_prune_age(),
        );
        assert!(
            !swept.contains(&at_cutoff),
            "a row exactly at the cutoff is still inside the horizon"
        );
    }

    #[test]
    fn next_due_instant_carries_an_undelivered_at_rule_occurrence() {
        // The positive arm of the At pass's gate: an eligible At rule
        // with a future undelivered instant IS the deadline. The gate's
        // discriminant decides which rules the pass consults at all.
        let task = live_task(1, None, 0);
        let tasks = tasks_with(&task);
        let instant = ts(BASE + 600);
        let rule = at_rule(10, task.id, instant);
        let id = rule.id;
        let reminders = ReminderState {
            rules: BTreeMap::from([(id, rule)]),
            ..ReminderState::default()
        };
        assert_eq!(
            next_of(
                &tasks,
                &TrackingState::default(),
                &HabitState::default(),
                day(),
                &reminders,
                ts(BASE)
            ),
            Some(instant),
            "the At rule's future occurrence is the deadline"
        );
    }

    #[test]
    fn next_due_instant_ignores_a_delivered_break_crossing() {
        // The horizon read can see a future crossing; a delivery row
        // settled on that crossing keeps it out of the deadline (the
        // break pass's delivered gate, mirroring the At/alarm arms).
        let rule = break_rule(1, 5_400, "break", Insistence::Normal);
        let id = rule.id;
        // The span must outlast the threshold (2h > 1.5h) so the
        // unclipped curve actually crosses inside the entry.
        let entry = work_entry(1, BASE + 3_600, Some(BASE + 10_800));
        let crossing = ts(BASE + 9_000);
        let mut reminders = ReminderState {
            break_rules: BTreeMap::from([(id, rule)]),
            ..ReminderState::default()
        };
        reminders.deliveries.insert(ReminderDelivery {
            reminder: ReminderRef::Break(id),
            occurrence: crossing,
            delivered_at: ts(BASE),
        });
        assert_eq!(
            next_of(
                &BTreeMap::new(),
                &tracking_of(std::slice::from_ref(&entry)),
                &HabitState::default(),
                day(),
                &reminders,
                ts(BASE)
            ),
            None,
            "a delivered, undismissed break crossing is settled for the deadline"
        );
    }

    #[test]
    fn next_due_instant_ignores_a_delivered_tracker_anchor() {
        // The tracker pass's settled gate: a delivered row at today's
        // anchor keeps the deadline at the day boundary, not at the
        // delivered anchor (the `&&` over delivered+dismissed decides).
        let habit = tracker_habit(
            1,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        let id = habit.id;
        let habits = habits_of(std::slice::from_ref(&habit));
        let anchor = stamp(2026, 11, 5, 9, 0);
        let mut reminders = ReminderState::default();
        reminders.deliveries.insert(ReminderDelivery {
            reminder: ReminderRef::Tracker(id),
            occurrence: anchor,
            delivered_at: stamp(2026, 11, 5, 8, 0),
        });
        assert_eq!(
            next_of(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &reminders,
                stamp(2026, 11, 5, 8, 0)
            ),
            Some(stamp(2026, 11, 6, 5, 0)),
            "the delivered anchor is settled; the deadline rides the day boundary"
        );
    }

    #[test]
    fn next_due_instants_day_floor_needs_a_live_armed_habit() {
        // The boundary floor considers only a live habit with an arm
        // time: a tombstoned habit leaves the state all-quiet.
        let mut dead = tracker_habit(
            1,
            HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
            Some(at(9, 0)),
        );
        dead.deleted = true;
        let habits = habits_of(std::slice::from_ref(&dead));
        assert_eq!(
            next_of(
                &BTreeMap::new(),
                &TrackingState::default(),
                &habits,
                day5(),
                &ReminderState::default(),
                stamp(2026, 11, 5, 10, 0)
            ),
            None,
            "a dead habit's anchor never arms the day-boundary floor"
        );
    }
}
