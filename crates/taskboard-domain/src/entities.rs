// SPDX-License-Identifier: MIT OR Apache-2.0
//! Canonical entities: [`Board`], [`Stack`], [`Task`], [`Label`].
//!
//! Conflict model: each editable field of an entity carries a
//! `DateTime<Utc>` write clock (per-field last-writer-wins). Local edits
//! stamp the touched fields only; adopting a remote version stamps every
//! field with the remote entity-level `lastModified`. Position
//! (`stack` + `order`) shares one clock — a move is a single user intent.
//! Tombstones are `deleted: bool` plus the `deleted` field clock.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::ids::{
    BoardId, LabelId, RemoteBoardBinding, RemoteCardRef, RemoteLabelId, RemoteLabelRef,
    RemoteStackId, RemoteStackRef, StackId, TaskId,
};
use crate::recur::RecurRule;

/// Lenient color value: construction passes anything through and `Display`
/// round-trips. Validation is the sync adapter's job (`DeckColor`); the
/// domain only needs the value to survive storage and echo adoption.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Color(String);

impl Color {
    /// Wraps any wire string (lenient by design).
    #[must_use]
    pub fn new(raw: impl Into<String>) -> Self {
        Self(raw.into())
    }

    /// The raw string form.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A colour value failed the six-hex mint (the tag-color UX plan US-1,
/// #839): the user-input trust boundary's typed refusal.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("expected exactly six hex digits (no '#')")]
pub struct InvalidColor;

impl Color {
    /// Mints a colour from user input at a trust boundary: exactly six
    /// ASCII hex digits, any case, normalized to lowercase. The
    /// user-input minting constructor (the A1 pattern,
    /// `docs/coding_guidelines.org` §2.1) — the CLI's `parse_color`
    /// grammar promoted to the domain so the GUI commits through the
    /// same fn (one behavior, one implementation). The lenient
    /// [`Color::new`] stays for wire/storage echoes (sync adoption of
    /// remote content); parse at input, never re-validate after.
    ///
    /// # Errors
    /// [`InvalidColor`] unless `raw` is exactly six ASCII hex digits.
    pub fn parse(raw: &str) -> Result<Self, InvalidColor> {
        let lower = raw.to_lowercase();
        if lower.len() == 6 && lower.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok(Self(lower));
        }
        Err(InvalidColor)
    }
}

/// Estimated effort in whole seconds; `None` on a [`Task`] = unestimated.
/// Unsigned by construction (negative effort is unrepresentable); the
/// storage codec rejects values beyond `i64::MAX` at its boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Effort(u64);

impl Effort {
    /// Wraps a whole-seconds value.
    #[must_use]
    pub const fn new(seconds: u64) -> Self {
        Self(seconds)
    }

    /// Whole seconds.
    #[must_use]
    pub const fn seconds(self) -> u64 {
        self.0
    }

    /// Parses the canonical text form: `<n><s|m|h>` components
    /// concatenated, or a string of bare digits = minutes (`30`, `1h30m`,
    /// `45s` are valid; `1h30` — a unit-less component after a
    /// unit-carrying one — is not). No signs, floats, whitespace, or
    /// empty input; overflow at any step is `None` (never a saturation —
    /// a wrapped estimate would be a lie).
    #[must_use]
    pub fn parse_text_form(raw: &str) -> Option<Self> {
        if raw.is_empty() {
            return None;
        }
        let mut rest = raw;
        let mut total: u64 = 0;
        let mut used_unit = false;
        while !rest.is_empty() {
            let digits_end = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            let (digits, tail) = rest.split_at(digits_end);
            if digits.is_empty() {
                return None;
            }
            let value: u64 = digits.parse().ok()?;
            match tail.as_bytes().first() {
                // Bare digits: minutes, only when no unit has been seen
                // anywhere (`1h30` is unambiguously invalid).
                None => {
                    if used_unit {
                        return None;
                    }
                    total = total.checked_add(value.checked_mul(60)?)?;
                    rest = "";
                }
                Some(b's') => {
                    total = total.checked_add(value)?;
                    used_unit = true;
                    rest = &tail[1..];
                }
                Some(b'm') => {
                    total = total.checked_add(value.checked_mul(60)?)?;
                    used_unit = true;
                    rest = &tail[1..];
                }
                Some(b'h') => {
                    total = total.checked_add(value.checked_mul(3600)?)?;
                    used_unit = true;
                    rest = &tail[1..];
                }
                Some(_) => return None,
            }
        }
        Some(Self(total))
    }

    /// The canonical text form: descending `h`/`m`/`s`, zero components
    /// omitted, all-zero renders `0s`.
    #[must_use]
    pub fn text_form(self) -> String {
        let hours = self.0 / 3600;
        let minutes = (self.0 % 3600) / 60;
        let seconds = self.0 % 60;
        let mut out = String::new();
        if hours > 0 {
            let _ = write!(out, "{hours}h");
        }
        if minutes > 0 {
            let _ = write!(out, "{minutes}m");
        }
        if seconds > 0 {
            let _ = write!(out, "{seconds}s");
        }
        if out.is_empty() {
            return "0s".to_owned();
        }
        out
    }
}

/// The two level enums' shared text vocabulary: index = declaration
/// (severity) order. One vocabulary for CLI parse, CLI render, JSON
/// row, and UI labels; the enums stay distinct types (no shared trait).
const LEVEL_TEXT_FORMS: [&str; 5] = ["very-low", "low", "normal", "high", "very-high"];

/// The vocabulary index of a canonical level name.
fn parse_level_text_form(raw: &str) -> Option<usize> {
    LEVEL_TEXT_FORMS.iter().position(|form| *form == raw)
}

/// The canonical level name at a declaration-order index.
const fn level_text_form(index: usize) -> &'static str {
    LEVEL_TEXT_FORMS[index]
}

/// The two level enums' shared *serde* vocabulary: the derived
/// `#[serde(rename_all = "snake_case")]` unit names, indexed by the
/// same declaration (severity) order as [`LEVEL_TEXT_FORMS`]. This is
/// the vocabulary the storage TEXT columns and the appdata sidecar
/// JSON carry — deliberately distinct from the hyphenated display
/// form (which stays the CLI/UI vocabulary). The
/// `serde_name`-alignment tests below prove the table against the
/// actual derive.
const LEVEL_SERDE_NAMES: [&str; 5] = ["very_low", "low", "normal", "high", "very_high"];

/// The serde unit name at a declaration-order index.
const fn level_serde_name(index: usize) -> &'static str {
    LEVEL_SERDE_NAMES[index]
}

/// The vocabulary index of a serde unit name.
fn parse_level_serde_name(raw: &str) -> Option<usize> {
    LEVEL_SERDE_NAMES.iter().position(|name| *name == raw)
}

/// The `serde_name`/`parse_serde_name` pair, spelled once and stamped
/// onto both level enums — the pair is textually identical modulo the
/// receiver type, and a macro is the one way to own it once.
macro_rules! serde_name_pair {
    ($level:ident) => {
        impl $level {
            /// The derived serde unit name (`"very_low"` …
            /// `"very_high"`) — the vocabulary the storage TEXT column
            /// and the appdata sidecar JSON carry (see the private
            /// `LEVEL_SERDE_NAMES` table); distinct from
            /// [`text_form`](Self::text_form) (the hyphenated display
            /// form).
            #[must_use]
            pub const fn serde_name(self) -> &'static str {
                level_serde_name(self as usize)
            }

            /// Parses a [`serde_name`](Self::serde_name) back; `None`
            /// on an unknown name.
            #[must_use]
            pub fn parse_serde_name(raw: &str) -> Option<Self> {
                parse_level_serde_name(raw).map(|index| Self::LEVELS[index])
            }
        }
    };
}

/// Importance level for later decision support; `None` on a [`Task`] =
/// unset (a task outside the matrix must not read as "Normal").
/// Declaration order = severity order: the derived `Ord` is the sorting
/// contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Importance {
    VeryLow,
    Low,
    Normal,
    High,
    VeryHigh,
}

impl Importance {
    /// Declaration order, mirroring the shared level vocabulary's index.
    const LEVELS: [Self; 5] = [
        Self::VeryLow,
        Self::Low,
        Self::Normal,
        Self::High,
        Self::VeryHigh,
    ];

    /// Parses the canonical hyphenated text form (`"very-low"` …
    /// `"very-high"`).
    #[must_use]
    pub fn parse_text_form(raw: &str) -> Option<Self> {
        parse_level_text_form(raw).map(|index| Self::LEVELS[index])
    }

    /// The canonical hyphenated text form (the serde name with `-` for
    /// `_`).
    #[must_use]
    pub const fn text_form(self) -> &'static str {
        level_text_form(self as usize)
    }
}
serde_name_pair!(Importance);

/// Urgency level for later decision support; `None` on a [`Task`] =
/// unset. A distinct type from [`Importance`] on purpose:
/// cross-assignment is a type error and the matrix view grows them
/// independently. Declaration order = severity order (derived `Ord`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Urgency {
    VeryLow,
    Low,
    Normal,
    High,
    VeryHigh,
}

impl Urgency {
    /// Declaration order, mirroring the shared level vocabulary's index.
    const LEVELS: [Self; 5] = [
        Self::VeryLow,
        Self::Low,
        Self::Normal,
        Self::High,
        Self::VeryHigh,
    ];

    /// Parses the canonical hyphenated text form (`"very-low"` …
    /// `"very-high"`).
    #[must_use]
    pub fn parse_text_form(raw: &str) -> Option<Self> {
        parse_level_text_form(raw).map(|index| Self::LEVELS[index])
    }

    /// The canonical hyphenated text form (the serde name with `-` for
    /// `_`).
    #[must_use]
    pub const fn text_form(self) -> &'static str {
        level_text_form(self as usize)
    }
}
serde_name_pair!(Urgency);

/// Which sync lane the Deck connector carries a task field on (#244).
/// The lane is *the connector's* mapping, not an intrinsic property of
/// the field — the local data model stays one construct.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldFamily {
    /// Carried on the Deck card itself (entity-stamp LWW).
    Native,
    /// Carried on the app-data sidecar document (embedded-clock fold).
    AppData,
}

/// Deck's UI blue — the one default board color, for every board
/// created without an explicit color (the app-global Inbox creation,
/// the app-side create default). Presentation-lenient data: parsed at
/// the display edge, never validated domain-side.
pub const DEFAULT_BOARD_COLOR: &str = "0082c9";

/// The mergeable task-field manifest: the single source the lockstep
/// assertions pin every structure against (#244). One row per
/// [`TaskClocks`] slot; `.1` names the [`Task`] members the clock guards
/// (composites name both); `.2` is the Deck connector's lane.
pub const TASK_FIELDS: &[(&str, &[&str], FieldFamily)] = &[
    ("title", &["title"], FieldFamily::Native),
    ("description", &["description"], FieldFamily::Native),
    ("duedate", &["duedate"], FieldFamily::Native),
    ("done", &["done"], FieldFamily::Native),
    ("position", &["stack", "order"], FieldFamily::Native),
    ("archived", &["archived"], FieldFamily::Native),
    ("deleted", &["deleted"], FieldFamily::Native),
    ("scheduled", &["scheduled"], FieldFamily::Native),
    ("effort", &["effort"], FieldFamily::AppData),
    ("importance", &["importance"], FieldFamily::AppData),
    ("urgency", &["urgency"], FieldFamily::AppData),
    ("recur", &["recur"], FieldFamily::AppData),
    ("kind", &["kind"], FieldFamily::AppData),
];

/// What a task exists *for*: [`TaskKind::Standard`] is the completable
/// default; [`TaskKind::Tracker`] marks a task that exists to be tracked
/// (issue #492) — never "done" (the engine rejects the verb), with
/// tracking fully live. Deliberately an enum, not a bool: the DR-5 §7
/// reservation names *kind*s (plural, forward-extensible) and a second
/// task-side bool would fork the fold/wire/storage plumbing per flag —
/// the `TimeEntryKind` ruling verbatim.
///
/// # A1 note
///
/// A closed two-arm enum carries no invariant to guard — no fallible
/// mint, no newtype. The leniency is explicit and at the edges: an
/// unknown CLI text is a boundary parse rejection ([`TaskKind::
/// parse_text_form`]), an unknown wire value demotes the field to
/// unmodeled (the appdata codec), and an unknown storage text is
/// `Corrupted` (local rows are trusted-written). Merge may adopt a
/// remote `done` on a tracker task — that is data truth on a path that
/// plans no commands (deliberate cross-version leniency, D-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum TaskKind {
    /// An ordinary, completable card — the default and the
    /// overwhelming case.
    #[default]
    Standard,
    /// A tracked, never-completed card. The marker is data plus one
    /// engine gate (the `SetTaskDone` rejection); every other verb —
    /// edit, move, archive, delete, track, remind — is unchanged.
    Tracker,
}

impl TaskKind {
    /// Parses the serde unit name (`"standard"` / `"tracker"`) — the
    /// same text the storage column and the wire value store. The clap
    /// value-parser seam delegates here; an unknown kind is a boundary
    /// parse rejection, never a domain error variant.
    #[must_use]
    pub fn parse_text_form(raw: &str) -> Option<Self> {
        match raw {
            "standard" => Some(Self::Standard),
            "tracker" => Some(Self::Tracker),
            _ => None,
        }
    }

    /// The canonical text form (the serde unit name).
    #[must_use]
    pub const fn text_form(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Tracker => "tracker",
        }
    }
}

/// Per-field write timestamps of a [`Task`] (decision: per-field LWW).
///
/// Local edits touch only the edited fields; remote adoption stamps every
/// clock with the remote `lastModified`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskClocks {
    /// Write time of `title`.
    pub title: DateTime<Utc>,
    /// Write time of `description`.
    pub description: DateTime<Utc>,
    /// Write time of `duedate`.
    pub duedate: DateTime<Utc>,
    /// Write time of `scheduled`.
    pub scheduled: DateTime<Utc>,
    /// Write time of `done`.
    pub done: DateTime<Utc>,
    /// Write time of the composite position (`stack` + `order`).
    pub position: DateTime<Utc>,
    /// Write time of `effort`.
    pub effort: DateTime<Utc>,
    /// Write time of `importance`.
    pub importance: DateTime<Utc>,
    /// Write time of `urgency`.
    pub urgency: DateTime<Utc>,
    /// Write time of `recur`.
    pub recur: DateTime<Utc>,
    /// Write time of `kind` (the tracker task kind, issue #492).
    /// Default-off decode: old serialized payloads (state snapshots,
    /// journal pre-images) carry no `kind` clock and decode as "never
    /// locally written" — bit-identical to a freshly migrated storage
    /// row's epoch column default.
    #[serde(default = "kind_clock_default")]
    pub kind: DateTime<Utc>,
    /// Write time of `archived`.
    pub archived: DateTime<Utc>,
    /// Write time of the tombstone (`deleted`).
    pub deleted: DateTime<Utc>,
}

/// The decode default for a pre-kind payload's `kind` clock.
fn kind_clock_default() -> DateTime<Utc> {
    BoardClocks::epoch()
}

impl TaskClocks {
    /// The uniform write stamp: every field written at `at` — the stamp
    /// a freshly created local row carries (planner create/restore
    /// paths) and the stamp remote adoption writes (every clock set to
    /// the remote `lastModified`).
    #[must_use]
    pub fn stamped(at: DateTime<Utc>) -> Self {
        Self {
            title: at,
            description: at,
            duedate: at,
            scheduled: at,
            done: at,
            position: at,
            effort: at,
            importance: at,
            urgency: at,
            recur: at,
            kind: at,
            archived: at,
            deleted: at,
        }
    }
}

/// Per-field write timestamps of a [`Stack`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackClocks {
    /// Write time of `title`.
    pub title: DateTime<Utc>,
    /// Write time of `order`.
    pub order: DateTime<Utc>,
    /// Write time of the tombstone (`deleted`).
    pub deleted: DateTime<Utc>,
}

/// Per-field write timestamps of a [`Label`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelClocks {
    /// Write time of `title`.
    pub title: DateTime<Utc>,
    /// Write time of `color`.
    pub color: DateTime<Utc>,
    /// Write time of the tombstone (`deleted`).
    pub deleted: DateTime<Utc>,
}

/// The remote card's native-lane field values as last observed (ADR 0004's
/// remote baseline, #128): the diff reference `merge_task` gates adoption
/// against. Remote vocabulary, raw unresolved ids — resolution is
/// per-cycle through the `RemoteIndex`; a stored local resolution would go
/// stale when boards re-bind. Plain data, no invariants (deliberately not
/// a trust-boundary newtype). Not covered: the sidecar lane
/// (`effort`/`importance`/`urgency`/`recur` — their document fold never
/// reads this record) and `deleted` (cards are presence-based, R3/R5).
/// Decode-lenient: unknown future fields are ignored on read, so a newer
/// writer's record never bricks an older reader's load.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteTaskBaseline {
    /// Card title as last observed.
    pub title: String,
    /// Card description as last observed.
    pub description: String,
    /// Due date as last observed.
    pub duedate: Option<DateTime<Utc>>,
    /// Scheduled start as last observed (recorded even while
    /// `!native_scheduled` — the record is what the server showed, not
    /// what we kept; the lane gate is the merge's own predicate).
    pub scheduled: Option<DateTime<Utc>>,
    /// Completion timestamp as last observed.
    pub done: Option<DateTime<Utc>>,
    /// The composite position's remote half (R8: position is one field;
    /// the diff compares both halves as a unit).
    pub stack: RemoteStackId,
    /// Sort order within the remote stack.
    pub order: i64,
    /// Attached remote labels (`BTreeSet` for a deterministic, byte-stable
    /// JSON encoding).
    pub labels: std::collections::BTreeSet<RemoteLabelId>,
    /// Archived flag as last observed.
    pub archived: bool,
}

impl RemoteTaskBaseline {
    /// The one minting point: an observation copied verbatim from the
    /// remote view. Pure data — no clocks, no ids, no IO.
    #[must_use]
    pub fn of(remote: &crate::remote::RemoteTask) -> Self {
        Self {
            title: remote.title.clone(),
            description: remote.description.clone(),
            duedate: remote.duedate,
            scheduled: remote.scheduled,
            done: remote.done,
            stack: remote.stack,
            order: remote.order,
            labels: remote.labels.clone(),
            archived: remote.archived,
        }
    }

    /// The stored TEXT form: the domain serde JSON of the record (the
    /// `Option` wrapper is not stored — NULL is the never-observed
    /// state at the column level, the fallback trigger).
    #[must_use]
    pub fn text_form(&self) -> String {
        // Never fires for this plain-data shape; kept for byte-identity
        // with the codec this pair replaces.
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Parses the stored TEXT form back; `None` on any JSON that does
    /// not decode as a record (strict decode by design — the
    /// repository reports `Corrupted`; a NULL column is handled at the
    /// caller as the fallback trigger).
    #[must_use]
    pub fn parse_text_form(raw: &str) -> Option<Self> {
        serde_json::from_str(raw).ok()
    }
}

/// Per-field write timestamps of a [`Board`] (per-field LWW, ADR 0004).
///
/// Local verbs stamp only their touched field; remote adoption stamps
/// every clock with the remote `lastModified`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardClocks {
    /// Write time of `title`.
    pub title: DateTime<Utc>,
    /// Write time of `color`.
    pub color: DateTime<Utc>,
    /// Write time of `archived`.
    pub archived: DateTime<Utc>,
    /// Write time of the tombstone (`deleted`).
    pub deleted: DateTime<Utc>,
}

impl BoardClocks {
    /// The epoch clock: "never locally written" — every remote stamp
    /// wins, so pre-clock rows keep the remote-wins behavior bit-for-bit.
    #[must_use]
    pub fn epoch() -> DateTime<Utc> {
        use chrono::TimeZone as _;
        chrono::Utc.timestamp_opt(-62_135_596_800, 0).unwrap()
    }
}

/// The author of each field write, slot-for-slot against
/// [`TaskClocks`] (D-BF1's parallel sibling — never packed into the
/// clocks). `None` = authored off-device by an authorless lane (Deck
/// adoption), pre-F1 data, or an identity-less context; the fold's
/// `None < Some` author leg keeps those rows honest. `#[serde(default)]`
/// on every field: old state snapshots and journal pre-images decode
/// authorless.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TaskAuthors {
    /// Author of `title`.
    #[serde(default)]
    pub title: Option<crate::ids::AuthorId>,
    /// Author of `description`.
    #[serde(default)]
    pub description: Option<crate::ids::AuthorId>,
    /// Author of `duedate`.
    #[serde(default)]
    pub duedate: Option<crate::ids::AuthorId>,
    /// Author of `scheduled`.
    #[serde(default)]
    pub scheduled: Option<crate::ids::AuthorId>,
    /// Author of `done`.
    #[serde(default)]
    pub done: Option<crate::ids::AuthorId>,
    /// Author of the composite position (`stack` + `order`).
    #[serde(default)]
    pub position: Option<crate::ids::AuthorId>,
    /// Author of `effort`.
    #[serde(default)]
    pub effort: Option<crate::ids::AuthorId>,
    /// Author of `importance`.
    #[serde(default)]
    pub importance: Option<crate::ids::AuthorId>,
    /// Author of `urgency`.
    #[serde(default)]
    pub urgency: Option<crate::ids::AuthorId>,
    /// Author of `recur`.
    #[serde(default)]
    pub recur: Option<crate::ids::AuthorId>,
    /// Author of `kind`. Default-off decode, mirroring `TaskClocks::kind`:
    /// a pre-kind payload's absent author pairs with its default clock.
    #[serde(default)]
    pub kind: Option<crate::ids::AuthorId>,
    /// Author of `archived`.
    #[serde(default)]
    pub archived: Option<crate::ids::AuthorId>,
    /// Author of the tombstone (`deleted`).
    #[serde(default)]
    pub deleted: Option<crate::ids::AuthorId>,
}

/// The author of each field write, slot-for-slot against
/// [`StackClocks`] (D-BF1's parallel sibling).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct StackAuthors {
    /// Author of `title`.
    #[serde(default)]
    pub title: Option<crate::ids::AuthorId>,
    /// Author of `order`.
    #[serde(default)]
    pub order: Option<crate::ids::AuthorId>,
    /// Author of the tombstone (`deleted`).
    #[serde(default)]
    pub deleted: Option<crate::ids::AuthorId>,
}

/// The author of each field write, slot-for-slot against
/// [`LabelClocks`] (D-BF1's parallel sibling).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LabelAuthors {
    /// Author of `title`.
    #[serde(default)]
    pub title: Option<crate::ids::AuthorId>,
    /// Author of `color`.
    #[serde(default)]
    pub color: Option<crate::ids::AuthorId>,
    /// Author of the tombstone (`deleted`).
    #[serde(default)]
    pub deleted: Option<crate::ids::AuthorId>,
}

/// The author of each field write, slot-for-slot against
/// [`BoardClocks`] (D-BF1's parallel sibling).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BoardAuthors {
    /// Author of `title`.
    #[serde(default)]
    pub title: Option<crate::ids::AuthorId>,
    /// Author of `color`.
    #[serde(default)]
    pub color: Option<crate::ids::AuthorId>,
    /// Author of `archived`.
    #[serde(default)]
    pub archived: Option<crate::ids::AuthorId>,
    /// Author of the tombstone (`deleted`).
    #[serde(default)]
    pub deleted: Option<crate::ids::AuthorId>,
}

/// The paired-write rule (F1, D-BF1): a clock and its author move
/// together — no production path advances a clock without advancing
/// (or deliberately clearing) its author slot. Plain assignment, no
/// validation; the helper exists so the pair cannot drift (T-INV-1
/// enforces the same invariant over planned sequences).
pub fn stamp(
    clock: &mut DateTime<Utc>,
    author_slot: &mut Option<crate::ids::AuthorId>,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) {
    *clock = now;
    *author_slot = author;
}

/// Per-membership OR-set state of one `(task, label)` assignment (ADR
/// 0004's labels amendment, #129). `Removed` is the membership's
/// tombstone: it persists — forgetting a removal lets a stale remote
/// re-add flap (the classic OR-set requirement).
///
/// A1 note: a hand-rolled exhaustive enum, not a `(state, clock)` pair —
/// every representable value is well-formed (any `DateTime<Utc>` is a
/// legal stamp; stamps are cross-machine wall-clock data by design, ADR
/// 0004), so there is no invariant for a fallible minting constructor to
/// guard and no clock is read inside the type. The only trust boundary
/// is the storage codec, whose unknown-state decode maps to
/// `RepositoryError::Corrupted`. `Copy` keeps the small map value-shaped
/// in merge code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MembershipState {
    /// The assignment is live since `at`.
    Added { at: DateTime<Utc> },
    /// The assignment was removed at `at` (remembered, never deleted
    /// while either entity lives).
    Removed { at: DateTime<Utc> },
}

impl MembershipState {
    /// The membership's write clock (either variant's stamp).
    #[must_use]
    pub const fn at(self) -> DateTime<Utc> {
        match self {
            Self::Added { at } | Self::Removed { at } => at,
        }
    }
}

/// A board. Title, color, and the archived flag are locally editable
/// (`boards rename`/`color`/`archive`/`unarchive`); deletion is the
/// `boards delete` tombstone ceremony.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    /// Local identity.
    pub id: BoardId,
    /// Remote binding: the remote board *and* the connector that owns it
    /// (config-minted tag, DF-3); `None` until bound to a Deck board.
    pub remote: Option<RemoteBoardBinding>,
    /// Board title.
    pub title: String,
    /// Board color (lenient).
    pub color: Color,
    /// Archived flag.
    pub archived: bool,
    /// Tombstone flag (boards have real remote delete timestamps).
    pub deleted: bool,
    /// Per-field write clocks.
    pub clocks: BoardClocks,
    /// Per-field authors (D-BF1), slot-for-slot against `clocks`.
    #[serde(default)]
    pub authors: BoardAuthors,
    /// Remote `lastModified` at last adoption; `None` = never synced.
    pub remote_seen: Option<DateTime<Utc>>,
}

/// A column within a board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stack {
    /// Local identity.
    pub id: StackId,
    /// Remote binding; `None` until the pending create is pushed.
    pub remote: Option<RemoteStackRef>,
    /// Owning board (local id).
    pub board: BoardId,
    /// Stack title.
    pub title: String,
    /// Sort position within the board.
    pub order: i64,
    /// Archived flag.
    pub archived: bool,
    /// Tombstone flag.
    pub deleted: bool,
    /// Per-field write clocks.
    pub clocks: StackClocks,
    /// Per-field authors (D-BF1), slot-for-slot against `clocks`.
    #[serde(default)]
    pub authors: StackAuthors,
    /// Remote `lastModified` at last adoption; `None` = never synced.
    pub remote_seen: Option<DateTime<Utc>>,
}

/// A task card — the central entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    /// Local identity.
    pub id: TaskId,
    /// Remote binding; `None` until the pending create is pushed.
    pub remote: Option<RemoteCardRef>,
    /// Task title.
    pub title: String,
    /// Task description (Markdown, as Deck stores it).
    pub description: String,
    /// Due date; `None` = none.
    pub duedate: Option<DateTime<Utc>>,
    /// Scheduled start; `None` = unscheduled. The "when do I intend to
    /// begin" half of the deadline split (`duedate` is "when it must be
    /// finished").
    pub scheduled: Option<DateTime<Utc>>,
    /// Completion timestamp; `None` = open.
    pub done: Option<DateTime<Utc>>,
    /// Owning stack — half of the composite position field.
    pub stack: StackId,
    /// Sort order within the stack — half of the composite position field.
    pub order: i64,
    /// Label memberships (the OR-set map, #129): every label the task
    /// has ever referenced, `Added` = live, `Removed` = remembered
    /// tombstone. The live set is [`Task::live_labels`].
    pub label_memberships: BTreeMap<LabelId, MembershipState>,
    /// Estimated effort; `None` = unestimated.
    pub effort: Option<Effort>,
    /// Importance; `None` = unset.
    pub importance: Option<Importance>,
    /// Urgency; `None` = unset.
    pub urgency: Option<Urgency>,
    /// The recurring-series rule; `None` = a plain, non-recurring task.
    pub recur: Option<RecurRule>,
    /// What the task exists *for* (issue #492). Default-off: old
    /// serialized tasks (snapshots, journal payloads) decode
    /// [`TaskKind::Standard`].
    #[serde(default)]
    pub kind: TaskKind,
    /// Archived flag.
    pub archived: bool,
    /// Tombstone flag; `clocks.deleted` is the tombstone's write time.
    pub deleted: bool,
    /// Per-field write clocks.
    pub clocks: TaskClocks,
    /// Per-field authors (D-BF1), slot-for-slot against `clocks`.
    #[serde(default)]
    pub authors: TaskAuthors,
    /// Remote `lastModified` at last adoption; `None` = never synced.
    /// Fast-path guard for the pull rules (unchanged remote ⇒ keep local).
    pub remote_seen: Option<DateTime<Utc>>,
    /// The remote card's field values as last observed (the changed-field
    /// diff reference, ADR 0004 / #128); `None` = no observation yet
    /// (local creates, pre-migration rows) ⇒ the merge falls back to the
    /// blanket rule for that cycle. Refreshed at every remote adoption
    /// point, cleared with the binding; local verbs never touch it.
    pub remote_baseline: Option<RemoteTaskBaseline>,
}

impl Task {
    /// `true` while the task is not tombstoned.
    #[must_use]
    pub const fn is_live(&self) -> bool {
        !self.deleted
    }

    /// `true` while the task is not completed.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.done.is_none()
    }

    /// The live label set (the `Added` memberships' ids) — the read
    /// shape every former `task.labels` reader keeps.
    #[must_use]
    pub fn live_labels(&self) -> std::collections::BTreeSet<LabelId> {
        self.label_memberships
            .iter()
            .filter(|(_, s)| matches!(s, MembershipState::Added { .. }))
            .map(|(id, _)| *id)
            .collect()
    }
}

/// A label defined on a board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Label {
    /// Local identity.
    pub id: LabelId,
    /// Remote binding; `None` until the pending create is pushed.
    pub remote: Option<RemoteLabelRef>,
    /// Owning board (local id).
    pub board: BoardId,
    /// Label title.
    pub title: String,
    /// Label color (lenient).
    pub color: Color,
    /// Tombstone flag.
    pub deleted: bool,
    /// Per-field write clocks.
    pub clocks: LabelClocks,
    /// Per-field authors (D-BF1), slot-for-slot against `clocks`.
    #[serde(default)]
    pub authors: LabelAuthors,
    /// Remote `lastModified` at last adoption; `None` = never synced.
    pub remote_seen: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{RemoteLabelId, RemoteStackId};
    use crate::test_support;
    use proptest::prelude::*;
    use std::collections::BTreeSet;

    // The `Color::parse` corpus (the tag-color UX plan US-1/D-1): the
    // CLI's six-hex grammar verbatim — the contract moved here with
    // the grammar (the CLI's corpus tests were deleted, not
    // duplicated — one behavior, one test, lowest layer).
    #[test]
    fn color_parse_accepts_six_hex_digits_and_normalizes_case() {
        for (raw, normalized) in [
            ("31CC7C", "31cc7c"),
            ("AbCdEf", "abcdef"),
            ("31cc7c", "31cc7c"),
        ] {
            assert_eq!(Color::parse(raw), Ok(Color::new(normalized)), "{raw}");
        }
        assert_eq!(Color::parse("31CC7C").unwrap().as_str(), "31cc7c");
    }

    #[test]
    fn color_parse_rejects_everything_else() {
        for bad in ["#fff", "fff", "ffffff0", "zzzzzz", "31cc7", ""] {
            assert_eq!(
                Color::parse(bad),
                Err(InvalidColor),
                "{bad} must be rejected"
            );
        }
    }

    #[test]
    fn color_new_stays_lenient_while_parse_is_the_input_gate() {
        // The two constructors' contract split: the lenient `new`
        // accepts anything (wire/storage echoes), the user-input mint
        // refuses what parse refuses.
        let lenient = Color::new("#fff nope");
        assert_eq!(lenient.as_str(), "#fff nope");
        assert_eq!(Color::parse("#fff nope"), Err(InvalidColor));
    }

    #[test]
    fn remote_baseline_text_form_is_the_serde_json_and_round_trips() {
        let mut labels = BTreeSet::new();
        labels.insert(RemoteLabelId::deck(6));
        labels.insert(RemoteLabelId::deck(1));
        let baseline = RemoteTaskBaseline {
            title: "card".to_owned(),
            description: "desc".to_owned(),
            duedate: Some(
                DateTime::parse_from_rfc3339("2026-01-02T03:04:05Z")
                    .unwrap()
                    .with_timezone(&Utc),
            ),
            scheduled: None,
            done: None,
            stack: RemoteStackId::deck(7),
            order: 3,
            labels,
            archived: false,
        };
        // The exact stored bytes the sqlite codec has always written.
        assert_eq!(
            baseline.text_form(),
            "{\"title\":\"card\",\"description\":\"desc\",\"duedate\":\"2026-01-02T03:04:05Z\",\"scheduled\":null,\"done\":null,\"stack\":7,\"order\":3,\"labels\":[1,6],\"archived\":false}"
        );
        assert_eq!(
            RemoteTaskBaseline::parse_text_form(&baseline.text_form()),
            Some(baseline)
        );
        assert_eq!(RemoteTaskBaseline::parse_text_form("not json"), None);
        assert_eq!(RemoteTaskBaseline::parse_text_form(""), None);
    }

    #[test]
    fn task_kind_text_form_roundtrips_both_kinds_and_rejects_unknown() {
        // The wire round-trip (parse ⟷ text_form), not the display
        // string: each variant renders the text its parse accepts, an
        // unknown text is a boundary rejection.
        for kind in [TaskKind::Standard, TaskKind::Tracker] {
            assert_eq!(
                TaskKind::parse_text_form(kind.text_form()),
                Some(kind),
                "{kind:?} must round-trip"
            );
        }
        assert_eq!(TaskKind::parse_text_form("Standard"), None);
        assert_eq!(TaskKind::parse_text_form(""), None);
        // The two variants render distinct texts (the discriminant is
        // lossless).
        assert_ne!(
            TaskKind::Standard.text_form(),
            TaskKind::Tracker.text_form()
        );
    }

    #[test]
    fn stamp_moves_clock_and_author_together() {
        let editor = crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(42));
        let now = DateTime::parse_from_rfc3339("2026-11-29T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut clock = now - chrono::TimeDelta::try_hours(1).unwrap();
        let mut author: Option<crate::ids::AuthorId> = None;
        stamp(&mut clock, &mut author, now, Some(editor));
        assert_eq!(clock, now);
        assert_eq!(author, Some(editor));
        // Clearing path: the pair moves together to `None`.
        let later = now + chrono::TimeDelta::try_hours(1).unwrap();
        stamp(&mut clock, &mut author, later, None);
        assert_eq!(clock, later);
        assert_eq!(author, None);
    }

    #[test]
    fn epoch_clock_roundtrips_through_rfc3339() {
        let text = BoardClocks::epoch().to_rfc3339();
        let back: DateTime<Utc> = text.parse().expect("parse");
        assert_eq!(
            back,
            BoardClocks::epoch(),
            "storage decode must accept the epoch"
        );
    }

    #[test]
    fn stamped_sets_every_field_to_the_instant() {
        let at = DateTime::parse_from_rfc3339("2026-03-04T05:06:07Z")
            .unwrap()
            .with_timezone(&Utc);
        let clocks = TaskClocks::stamped(at);
        assert_eq!(clocks.title, at);
        assert_eq!(clocks.description, at);
        assert_eq!(clocks.duedate, at);
        assert_eq!(clocks.scheduled, at);
        assert_eq!(clocks.done, at);
        assert_eq!(clocks.position, at);
        assert_eq!(clocks.effort, at);
        assert_eq!(clocks.importance, at);
        assert_eq!(clocks.urgency, at);
        assert_eq!(clocks.recur, at);
        assert_eq!(clocks.kind, at);
        assert_eq!(clocks.archived, at);
        assert_eq!(clocks.deleted, at);
    }

    #[test]
    fn effort_roundtrips_through_serde_as_a_bare_integer() {
        let effort = Effort::new(900);
        let json = serde_json::to_value(effort).unwrap();
        assert_eq!(json, serde_json::json!(900), "transparent integer encoding");
        let back: Effort = serde_json::from_value(json).unwrap();
        assert_eq!(back, effort);
        assert_eq!(back.seconds(), 900);
    }

    #[test]
    fn level_enums_serialize_their_serde_unit_names() {
        let importance_cases = [
            (Importance::VeryLow, "very_low"),
            (Importance::Low, "low"),
            (Importance::Normal, "normal"),
            (Importance::High, "high"),
            (Importance::VeryHigh, "very_high"),
        ];
        let urgency_cases = [
            (Urgency::VeryLow, "very_low"),
            (Urgency::Low, "low"),
            (Urgency::Normal, "normal"),
            (Urgency::High, "high"),
            (Urgency::VeryHigh, "very_high"),
        ];
        for (level, name) in importance_cases {
            let json = serde_json::to_value(level).unwrap();
            assert_eq!(json, serde_json::json!(name));
            assert_eq!(serde_json::from_value::<Importance>(json).unwrap(), level);
        }
        for (level, name) in urgency_cases {
            let json = serde_json::to_value(level).unwrap();
            assert_eq!(json, serde_json::json!(name));
            assert_eq!(serde_json::from_value::<Urgency>(json).unwrap(), level);
        }
    }

    #[test]
    fn level_serde_name_pair_is_aligned_with_the_derive() {
        for level in [
            Importance::VeryLow,
            Importance::Low,
            Importance::Normal,
            Importance::High,
            Importance::VeryHigh,
        ] {
            // The pair tracks the actual derive, not a parallel table.
            assert_eq!(
                serde_json::to_value(level).unwrap(),
                serde_json::json!(level.serde_name())
            );
            assert_eq!(
                Importance::parse_serde_name(level.serde_name()),
                Some(level)
            );
        }
        for level in [
            Urgency::VeryLow,
            Urgency::Low,
            Urgency::Normal,
            Urgency::High,
            Urgency::VeryHigh,
        ] {
            assert_eq!(
                serde_json::to_value(level).unwrap(),
                serde_json::json!(level.serde_name())
            );
            assert_eq!(Urgency::parse_serde_name(level.serde_name()), Some(level));
        }
        assert_eq!(Importance::parse_serde_name("very-low"), None);
        assert_eq!(Importance::parse_serde_name(""), None);
        assert_eq!(Urgency::parse_serde_name("very-low"), None);
    }

    #[test]
    fn sorted_all_variants_equals_declaration_order() {
        let importance = [
            Importance::VeryLow,
            Importance::Low,
            Importance::Normal,
            Importance::High,
            Importance::VeryHigh,
        ];
        let urgency = [
            Urgency::VeryLow,
            Urgency::Low,
            Urgency::Normal,
            Urgency::High,
            Urgency::VeryHigh,
        ];
        let mut sorted = importance;
        sorted.sort();
        assert_eq!(sorted, importance, "derived Ord = declaration order");
        let mut sorted = urgency;
        sorted.sort();
        assert_eq!(sorted, urgency, "derived Ord = declaration order");
    }

    #[test]
    fn effort_parse_grammar_table() {
        let cases = [
            ("30", 30 * 60),  // bare digits are minutes
            ("45s", 45),      // seconds
            ("2h", 2 * 3600), // hours
            ("1h30m", 5400),  // components compose
            ("1h30m15s", 5415),
            ("0", 0),
            ("0s", 0),
        ];
        for (raw, seconds) in cases {
            assert_eq!(
                Effort::parse_text_form(raw),
                Some(Effort::new(seconds)),
                "{raw} must parse"
            );
        }
        for bad in [
            "1h30",                          // unit-less after a unit-carrying component
            "-30m",                          // no signs
            "1.5h",                          // no floats
            "1 h30m",                        // no whitespace
            "h30m",                          // no unit-less leading component
            "10min",                         // units are exactly s|m|h
            "",                              // no empty input
            "none",                          // the clear sentinel is the CLI wrapper's, not ours
            "9999999999999999999999999999h", // component overflow
        ] {
            assert_eq!(Effort::parse_text_form(bad), None, "{bad} must be rejected");
        }
    }

    #[test]
    fn effort_total_overflow_is_none() {
        // A total that overflows u64 while accumulating valid components:
        // the max whole hours plus enough seconds to pass the ceiling.
        let hours = u64::MAX / 3600;
        let room = u64::MAX - hours * 3600;
        let raw = format!("{hours}h{}s", 3600 - room);
        assert_eq!(Effort::parse_text_form(&raw), None);
        // ...while the same hours alone is representable.
        assert_eq!(
            Effort::parse_text_form(&format!("{hours}h")),
            Some(Effort::new(hours * 3600)),
        );
    }

    #[test]
    fn effort_text_form_canonical_table() {
        let cases = [
            (5400u64, "1h30m"),
            (3600, "1h"),
            (59, "59s"),
            (60, "1m"),
            (0, "0s"),
            (30 * 60, "30m"),
        ];
        for (seconds, form) in cases {
            assert_eq!(Effort::new(seconds).text_form(), form, "{seconds}s");
        }
    }

    #[test]
    fn effort_levels_reject_none_text_form() {
        // The `none` clear sentinel never enters the domain grammar, for
        // effort or the levels.
        assert_eq!(Effort::parse_text_form("none"), None);
        assert_eq!(Importance::parse_text_form("none"), None);
        assert_eq!(Urgency::parse_text_form("none"), None);
    }

    #[test]
    fn level_text_forms_roundtrip_all_values() {
        let importance = [
            (Importance::VeryLow, "very-low"),
            (Importance::Low, "low"),
            (Importance::Normal, "normal"),
            (Importance::High, "high"),
            (Importance::VeryHigh, "very-high"),
        ];
        for (level, form) in importance {
            assert_eq!(level.text_form(), form);
            assert_eq!(Importance::parse_text_form(form), Some(level));
        }
        let urgency = [
            (Urgency::VeryLow, "very-low"),
            (Urgency::Low, "low"),
            (Urgency::Normal, "normal"),
            (Urgency::High, "high"),
            (Urgency::VeryHigh, "very-high"),
        ];
        for (level, form) in urgency {
            assert_eq!(level.text_form(), form);
            assert_eq!(Urgency::parse_text_form(form), Some(level));
        }
        for bad in ["very_low", "medium", "NONE", ""] {
            assert_eq!(Importance::parse_text_form(bad), None, "{bad}");
            assert_eq!(Urgency::parse_text_form(bad), None, "{bad}");
        }
        // The types are distinct on purpose: a cross parse is `None` by
        // construction, but the spellings are one shared vocabulary.
        assert_eq!(
            Importance::parse_text_form(Urgency::High.text_form()),
            Some(Importance::High),
        );
    }

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(256))]

        #[test]
        fn entities_roundtrip_through_serde(task in test_support::task_strategy()) {
            let json = serde_json::to_string(&task).unwrap();
            let back: Task = serde_json::from_str(&json).unwrap();
            prop_assert_eq!(back, task);
        }

        #[test]
        fn color_roundtrips(raw in ".{0,64}") {
            let color = Color::new(raw.clone());
            prop_assert_eq!(color.as_str(), raw.as_str());
            prop_assert_eq!(color.to_string(), raw);
        }

        #[test]
        fn task_helpers_match_flags(task in test_support::task_strategy()) {
            prop_assert_eq!(task.is_live(), !task.deleted);
            prop_assert_eq!(task.is_open(), task.done.is_none());
        }

        #[test]
        fn effort_parse_is_the_inverse_of_text_form(
            seconds in 0u64..=(u64::MAX - 4000),
        ) {
            let effort = Effort::new(seconds);
            let form = effort.text_form();
            prop_assert_eq!(
                Effort::parse_text_form(&form),
                Some(effort),
                "parse(text_form(e)) == Some(e)"
            );
        }
    }
}
