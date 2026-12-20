// SPDX-License-Identifier: AGPL-3.0-only

//! The presentation helpers (design §4.3): pure display-domain
//! mapping over domain types — no slint types, nothing generated, no
//! IO, no mutation (the extraction seam: a second Rust consumer lifts
//! this module into its own crate unchanged; a non-Rust UI reuses the
//! *domain* over IPC and re-implements the mapping natively — the
//! concepts port, the module does not). One scoped exception (chunk L4,
//! #1415): [`ChipInk::color`] wraps the pure ink decision in a
//! `slint::Color` — the decision core itself (`chip_ink`) stays
//! slint-free.
//!
//! Domain truth is never reinvented: due classification is
//! set-membership over the domain's own `overdue_tasks`/`due_soon`
//! outputs, and stack display order reads the domain's persisted
//! `Stack.order` field (the domain defines the concept and the write
//! commands; only the reading helper lives here — D10).

use std::collections::BTreeSet;
use std::fmt::Write as _;

use chrono::{
    DateTime, Datelike as _, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, TimeZone, Utc,
};
use taskboard_domain::{
    AdhocAlarmId, AppState, Board, BoardId, Effort, ReminderRef, SidecarHealth, Stack, StackId,
    SyncPhase, Task, TaskId, TimeEntryId, TimeEntryKind,
    focus::FocusTiming,
    focus::focus_break_is_long,
    order::{live_boards, stacks_in_board},
    tracking::TimeEntry,
};

/// The due-soon window's DEFAULT fallback (design §4): the zero-config
/// floor for the live `[ui] due_soon_days` horizon (#1698) — the live
/// paths read the published setting; this constant is the fallback.
pub const DUE_SOON_HORIZON: TimeDelta = TimeDelta::hours(24);

/// The OS-delivery health snapshot (round-3 D31, chunk 7): the
/// delivery seam's observed attempt/outcome tally, app-owned and
/// pushed to the UI over a `tokio::sync::watch` — defined here
/// (presentation-side) so the app actor and the dumb UI share one
/// ui-safe shape with no app→domain detour. Wall-clock telemetry,
/// never engine state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeliveryHealth {
    pub last_attempt: Option<DateTime<Utc>>,
    pub last_success: Option<DateTime<Utc>>,
    pub last_failure: Option<DateTime<Utc>>,
    pub consecutive_failures: u32,
}

impl DeliveryHealth {
    /// The chip's visibility rule: degraded iff the last attempt
    /// failed (a later success clears it — litmus-safe: strictly
    /// better delivery can only clear the surface).
    #[must_use]
    pub fn degraded(&self) -> bool {
        matches!(self.last_failure, Some(f) if self.last_success.is_none_or(|s| f > s))
    }
}

/// The degraded chip's sentence (never asserted in tests — only the
/// visibility edge is): states the failure and names the in-app
/// surface as the fallback, the same honest ceiling as the boot
/// diagnosis.
pub const DELIVERY_CHIP_TEXT: &str = "desktop toast delivery failing — reminders surface in-app";

/// The delivery chip's pure mapping (the `settings_status` totality
/// discipline): `Some` (visible) iff the health is degraded, `None`
/// (absent) while healthy — and never timer-cleared: the chip clears
/// when the next attempt succeeds, a state of the world, not a
/// message.
#[must_use]
pub fn delivery_chip(health: &DeliveryHealth) -> Option<String> {
    health.degraded().then(|| DELIVERY_CHIP_TEXT.to_owned())
}

/// The files-sync chip's state (DR-8 chunk 4, D-FH5): the plain
/// ui-safe payload the app-side pump produces from the transport
/// crate's typed findings — the UI never names the IO crate. No ages
/// on the chip (the derivation stays clock-free and the UI test
/// surface deterministic; the CLI line is the "N min ago" consumer).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilesSyncChip {
    pub state: FilesSyncChipState,
    /// The per-board states map (US-8, D-8): the adoption phase per
    /// moved board, keyed by the files identity (the board's own
    /// domain uuid). Boards absent from the map render the
    /// bound/settled truth (no phase).
    pub board_states: std::collections::BTreeMap<uuid::Uuid, FilesBoardState>,
}

/// The chip's precedence ladder rung (D-FH5): Forked > Diverged >
/// Parked > `CycleFailed` > `Ok`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilesSyncChipState {
    #[default]
    Ok,
    CycleFailed,
    Parked,
    Diverged,
    Forked,
}

/// The chip's caption (presentation text, never asserted — only the
/// visibility and state edges are).
#[must_use]
pub fn files_sync_chip_caption(state: FilesSyncChipState) -> &'static str {
    match state {
        FilesSyncChipState::Ok => "files-sync running",
        FilesSyncChipState::CycleFailed => "files-sync cycle failing",
        FilesSyncChipState::Parked => "files-sync: peer data held aside",
        FilesSyncChipState::Diverged => "files-sync: devices diverged",
        FilesSyncChipState::Forked => "files-sync forked — writes stopped",
    }
}

/// The chip's tone vocabulary (the files-sync-status UX plan US-1,
/// D-1): the existing neutral/warning/danger semantics, no new
/// `Tone` variants (the origin plan's non-goals).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipTone {
    /// A healthy status: the info colour, no alarm semantics.
    Neutral,
    /// A warning the operator should look at.
    Warning,
    /// Data flow halted: the alarm styling.
    Danger,
}

/// The chip's costume fold output: the tone plus whether the `!`
/// badge mounts. Pure over the state; consumed by the model mapping
/// and the presentation tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChipPresentation {
    pub tone: ChipTone,
    pub flagged: bool,
}

/// The chip's honest-costume fold (US-1, D-1): the healthy `Ok` state
/// renders neutral without the badge — a warning badge means
/// something again; the warning states keep the warning costume;
/// `Forked` keeps danger.
#[must_use]
pub fn files_sync_chip_presentation(state: FilesSyncChipState) -> ChipPresentation {
    match state {
        FilesSyncChipState::Ok => ChipPresentation {
            tone: ChipTone::Neutral,
            flagged: false,
        },
        FilesSyncChipState::CycleFailed
        | FilesSyncChipState::Parked
        | FilesSyncChipState::Diverged => ChipPresentation {
            tone: ChipTone::Warning,
            flagged: true,
        },
        FilesSyncChipState::Forked => ChipPresentation {
            tone: ChipTone::Danger,
            flagged: true,
        },
    }
}

/// The publish ceremony's per-row phase vocabulary (the
/// files-sync-status UX plan US-5, D-6): the addressed card renders
/// the phase while the ceremony rides the pending lane; the terminal
/// truth (Done/Failed) surfaces through the existing outcome lane
/// (the typed-error fold), the badge clearing with the reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishPhase {
    Publishing,
    /// The adoption nudge's budget window (the publish choreography's
    /// 60-second sibling — the files assign step).
    Adopting,
    Done,
    Failed,
}

/// The addressed card's phase fold (US-5, D-6): the pending lane's
/// publish kinds map onto the card-local phase; anything else is no
/// phase (`None`).
#[must_use]
pub fn publish_card_phase(pending: Option<(bool, bool)>) -> Option<PublishPhase> {
    match pending {
        Some((publishing, _)) if publishing => Some(PublishPhase::Publishing),
        Some((_, adopting)) if adopting => Some(PublishPhase::Adopting),
        _ => None,
    }
}

/// The publish picker's flyout site (the files-sync-status UX plan
/// US-9, D-10): the site grammar's letter — the picker anchors beside
/// the Deck card's remote rows' pickers (site 1; site 0 is the
/// remote rows' own). The single home of the anchor fact; the slint
/// mount consumes it, the tests pin it.
pub const PUBLISH_PICKER_SITE: i32 = 1;

/// The per-board files lane's vocabulary (the files-sync-status UX
/// plan US-2 AC-3, D-3): the Syncing/Idle vocabulary gains the
/// stalled truth — no state claims Syncing against a rising pending
/// count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FilesBoardLane {
    #[default]
    Idle,
    Syncing,
    /// A cycle cannot push while ops stay attributed: the stalled
    /// truth (warning rung — the chip is lane-level, the row
    /// board-level).
    Stalled,
    Failed,
}

/// The per-board adoption phase (US-8, D-8): 1:1 over the files
/// crate's typed findings, folded by the app-side pump.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FilesBoardAdoption {
    /// Not part of a move: the bound/settled truth.
    #[default]
    None,
    Adopting,
    Adopted,
    Refused,
}

/// One board's files-lane facts (D-8): the lane's stalled truth plus
/// the adoption phase.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FilesBoardState {
    pub lane: FilesBoardLane,
    pub adoption: FilesBoardAdoption,
}

/// The stalled-truth fold (US-2 AC-3, D-3): pure over typed facts —
/// `pending_ops > 0 ∧ last_cycle failed → Stalled`; a busy phase
/// with nothing pending is `Syncing`; a failed cycle with nothing
/// pending is `Failed`; else `Idle`. The law: a state may never
/// claim Syncing against a rising count.
#[must_use]
pub fn files_board_lane(
    pending_ops: u32,
    phase_busy: bool,
    last_cycle_failed: bool,
) -> FilesBoardLane {
    if pending_ops > 0 && last_cycle_failed {
        FilesBoardLane::Stalled
    } else if pending_ops > 0 && phase_busy {
        FilesBoardLane::Syncing
    } else if last_cycle_failed {
        FilesBoardLane::Failed
    } else {
        FilesBoardLane::Idle
    }
}

/// The adoption fold (US-8 AC-1, D-8): typed over ui-safe facts
/// (exactly one finding arm holds).
#[must_use]
pub fn files_board_adoption(adopting: bool, adopted: bool, refused: bool) -> FilesBoardAdoption {
    if adopting {
        FilesBoardAdoption::Adopting
    } else if adopted {
        FilesBoardAdoption::Adopted
    } else if refused {
        FilesBoardAdoption::Refused
    } else {
        FilesBoardAdoption::None
    }
}

/// The Files row's per-key env-lock bits (the files-sync-status UX
/// plan US-4, D-5): the pinned set named per key — `files_sync.enabled`
/// and `files_sync.anchor` fold separately from the snapshot's
/// env-override set (source of record; the r5 typed-refusal posture
/// composes unchanged).
#[must_use]
pub fn files_enabled_pinned(env_overridden: &std::collections::BTreeSet<String>) -> bool {
    env_overridden.contains("files_sync.enabled")
}

/// The anchor key's pin bit; see [`files_enabled_pinned`].
#[must_use]
pub fn files_anchor_pinned(env_overridden: &std::collections::BTreeSet<String>) -> bool {
    env_overridden.contains("files_sync.anchor")
}

/// The due classification vocabulary (slint-free; `models` maps it
/// 1:1 onto the generated enum for markup conditionals).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueKind {
    None,
    Done,
    Later,
    Soon,
    Overdue,
}

/// The domain classification outputs, computed once per refresh and
/// keyed for membership asks (no predicate duplication anywhere).
#[derive(Debug, Clone, Default)]
pub struct DueSets {
    pub overdue: BTreeSet<TaskId>,
    pub soon: BTreeSet<TaskId>,
}

/// Computes [`DueSets`] for `now` by calling the domain functions
/// collection-side — the overdue/due-soon semantics exist only there.
/// The horizon is the handed-over typed value (round-3 D14/#230: the
/// `[ui] due_soon_days` knob; the const stays the default).
#[must_use]
pub fn due_sets(state: &AppState, now: DateTime<Utc>, horizon: TimeDelta) -> DueSets {
    DueSets {
        overdue: task_id_keys(taskboard_domain::overdue_tasks(&state.tasks, now)),
        soon: task_id_keys(taskboard_domain::due_soon(&state.tasks, now, horizon)),
    }
}

fn task_id_keys<'a>(tasks: impl IntoIterator<Item = &'a Task>) -> BTreeSet<TaskId> {
    tasks.into_iter().map(|t| t.id).collect()
}

/// Classifies one task against the sets: done → `Done`; no duedate →
/// `None`; then set membership — no reimplementation of the domain
/// predicates.
#[must_use]
pub fn due_kind(task: &Task, sets: &DueSets) -> DueKind {
    if task.done.is_some() {
        DueKind::Done
    } else if task.duedate.is_none() {
        DueKind::None
    } else if sets.overdue.contains(&task.id) {
        DueKind::Overdue
    } else if sets.soon.contains(&task.id) {
        DueKind::Soon
    } else {
        DueKind::Later
    }
}

/// The typed numeric bucketing behind due phrases (string assembly is
/// trivial glue over the bucket — tests assert buckets, not text).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurationBucket {
    Now,
    Minutes(u32),
    Hours(u32),
    Days(u32),
}

/// Buckets a (non-negative) duration. Negative inputs clamp to
/// [`DurationBucket::Now`]; extreme magnitudes saturate their unit's
/// `u32` — total on arbitrary input.
#[must_use]
pub fn duration_bucket(delta: TimeDelta) -> DurationBucket {
    let seconds = delta.num_seconds().max(0);
    if seconds < 60 {
        return DurationBucket::Now;
    }
    let minutes = seconds / 60;
    if minutes < 60 {
        return DurationBucket::Minutes(u32::try_from(minutes).unwrap_or(u32::MAX));
    }
    let hours = minutes / 60;
    if hours < 24 {
        return DurationBucket::Hours(u32::try_from(hours).unwrap_or(u32::MAX));
    }
    DurationBucket::Days(u32::try_from(hours / 24).unwrap_or(u32::MAX))
}

/// The direction of a scheduled start relative to now — the only place
/// the sign comparison for `scheduled_phrase` lives (issue #458: the
/// direction is a typed value, the wording consumes it). Deliberate
/// leniency at the mint: `of(TimeDelta::zero())` yields `Future`, but
/// zero never reaches the mint — the `Now` bucket arm renders first
/// and never consults the direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Future,
    Past,
}

impl Direction {
    /// Total: the sign of the delta; zero's `Future` is unreachable
    /// past the `Now` arm (see the type doc).
    fn of(delta: TimeDelta) -> Self {
        if delta < TimeDelta::zero() {
            Self::Past
        } else {
            Self::Future
        }
    }
}

/// The ` · HH:MM` time suffix (round 3 D9/F15, r4 D28): empty for an
/// absent or midnight instant — a midnight instant renders exactly
/// the date-only shape it always did — else the **local** wall-clock
/// time over the injected zone (the display tells the truth about
/// when the task is due; a UTC 23:30 renders `01:30` next-day in a
/// +02:00 zone). One place: both date phrases compose it; the
/// tint/direction language is untouched.
#[must_use]
pub fn at_time_suffix(instant: Option<DateTime<Utc>>, tz: &impl chrono::TimeZone) -> String {
    match instant {
        Some(instant) => {
            let local = tz.from_utc_datetime(&instant.naive_utc());
            if local.time() == NaiveTime::MIN {
                String::new()
            } else {
                format!(" \u{b7} {}", local.time().format("%H:%M"))
            }
        }
        None => String::new(),
    }
}

/// The display phrase for a due classification (mono role), assembled
/// from the bucket with the direction taken from the sign of
/// `duedate - now`.
#[must_use]
pub fn due_phrase(
    kind: DueKind,
    duedate: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
    tz: &impl chrono::TimeZone,
) -> String {
    let Some(duedate) = duedate else {
        return String::new();
    };
    let suffix = at_time_suffix(Some(duedate), tz);
    let delta = duedate - now;
    let bucket = duration_bucket(delta.abs());
    let quantity = match bucket {
        DurationBucket::Now => return format!("now{suffix}"),
        DurationBucket::Minutes(n) => format!("{n}m"),
        DurationBucket::Hours(n) => format!("{n}h"),
        DurationBucket::Days(n) => format!("{n}d"),
    };
    let word = match kind {
        DueKind::Overdue | DueKind::Done => "overdue",
        _ => "due",
    };
    if delta < TimeDelta::zero() {
        format!("{quantity} {word}{suffix}")
    } else {
        format!("in {quantity}{suffix}")
    }
}

/// The display phrase for a scheduled start (mono role): empty when the
/// field is absent (the `due_phrase` convention); otherwise
/// self-describing — unlike due, no tone carries the direction, so the
/// words do (`starts now` / `starts in {q}` / `started {q} ago`). The
/// bucketing edges are `duration_bucket`'s tested contract.
#[must_use]
pub fn scheduled_phrase(
    scheduled: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
    tz: &impl chrono::TimeZone,
) -> String {
    let Some(scheduled) = scheduled else {
        return String::new();
    };
    let suffix = at_time_suffix(Some(scheduled), tz);
    let delta = scheduled - now;
    let bucket = duration_bucket(delta.abs());
    // The `Now` arm never consults the direction (the zero delta never
    // reaches `Direction::of`'s comparison semantically — its unused
    // `Future` value is discarded with the arm's wildcard).
    let direction = Direction::of(delta);
    match (direction, bucket) {
        (_, DurationBucket::Now) => format!("starts now{suffix}"),
        (Direction::Future, DurationBucket::Minutes(n)) => format!("starts in {n}m{suffix}"),
        (Direction::Future, DurationBucket::Hours(n)) => format!("starts in {n}h{suffix}"),
        (Direction::Future, DurationBucket::Days(n)) => format!("starts in {n}d{suffix}"),
        (Direction::Past, DurationBucket::Minutes(n)) => format!("started {n}m ago{suffix}"),
        (Direction::Past, DurationBucket::Hours(n)) => format!("started {n}h ago{suffix}"),
        (Direction::Past, DurationBucket::Days(n)) => format!("started {n}d ago{suffix}"),
    }
}

/// The display phrase for an estimated effort: empty when absent, else
/// the domain's canonical text form — the UI wraps the domain formatter,
/// never re-implements the grammar.
#[must_use]
pub fn effort_phrase(effort: Option<Effort>) -> String {
    effort.map_or(String::new(), Effort::text_form)
}

/// The placed box's time-of-day phrase (#622, D-8): the scheduled
/// instant's fixed-offset local reading, `HH:mm`. Pure — the instant
/// and the calendar are data.
#[must_use]
pub fn plan_box_time_phrase(
    instant: Option<chrono::DateTime<Utc>>,
    calendar: taskboard_domain::DayCalendar,
) -> String {
    instant.map_or(String::new(), |instant| {
        instant
            .with_timezone(&calendar.offset)
            .format("%H:%M")
            .to_string()
    })
}

/// The anchor-card test (DDF-5, the presentation-side half): an exact
/// byte-equal title match — no trim, no case-fold, no normalization (a
/// trailing space is a visible near-miss, and must stay visible).
/// Never enters the domain crate; resolution keeps resolving the anchor.
#[must_use]
pub fn is_anchor_task(task: &Task) -> bool {
    task.title == taskboard_domain::ANCHOR_CARD_TITLE
}

/// The sync phase as the UI badge vocabulary (slint-free).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncPhaseUi {
    Idle,
    Syncing,
    Offline,
    Failed,
}

/// The sync badge model (D11): phase + pending depth; recency text is
/// markup-side trivia over `last_success`, not part of the badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncBadge {
    pub phase: SyncPhaseUi,
    pub pending: u32,
    /// The selected board's derived sidecar health (the loud fence's
    /// subject); `Healthy` (the default) renders nothing.
    pub sidecar: SidecarHealth,
}

/// Maps the *selected* board's sync row onto the badge (design §3.2,
/// option (a)): `Some(board)` reads that board's row — the derivation
/// materializes a default row per known board, so a bound-but-never-
/// synced board reads `Idle`/0; `None` (no boards at all) reads the
/// default. The aggregate fold is not a UI display read (the app-side
/// daemon `status` keeps it).
#[must_use]
pub fn sync_badge_for_board(
    sync: &taskboard_domain::SyncStates,
    board: Option<BoardId>,
) -> SyncBadge {
    let status = board.and_then(|b| sync.get(b)).cloned().unwrap_or_default();
    let phase = match status.phase {
        SyncPhase::Idle => SyncPhaseUi::Idle,
        SyncPhase::Syncing => SyncPhaseUi::Syncing,
        SyncPhase::Offline => SyncPhaseUi::Offline,
        SyncPhase::Failed { .. } => SyncPhaseUi::Failed,
    };
    SyncBadge {
        phase,
        pending: status.pending_ops,
        sidecar: status.sidecar,
    }
}

/// The board consent captions' typed recovery facts (wave-1 US-3,
/// OD-4, #357/#980). The armed delete/archive strips used to claim the
/// verbs were not undoable; the wave-1 reclassification made that
/// false copy, so the captions state what is true: the verb is
/// undoable within the undo history's retention window, and (for the
/// delete) the remote Deck board is never restored — an already-pushed
/// delete comes back as a local, unbound board (OD-1). The tests
/// assert this fold's typed fields, never the caption text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecoveryFacts {
    /// The verb is undoable (within the journal's retention window).
    pub undoable: bool,
    /// The verb's remote side comes back with the undo. Only the
    /// delete has a remote-destruction leg today; the fact stays
    /// structurally present so one shape serves both strips.
    pub remote_restored: bool,
}

/// The armed board-delete strip's facts (OD-1/OD-4).
#[must_use]
pub fn board_delete_recovery_facts() -> RecoveryFacts {
    RecoveryFacts {
        undoable: true,
        remote_restored: false,
    }
}

/// The armed board-archive strip's facts (OD-4).
#[must_use]
pub fn board_archive_recovery_facts() -> RecoveryFacts {
    RecoveryFacts {
        undoable: true,
        remote_restored: false,
    }
}

/// The armed board-delete strip's caption (the OD-4 phrase table):
/// the cascade, the undoability fact, and the remote non-restoration
/// fact. Render output — the typed [`RecoveryFacts`] are the contract.
#[must_use]
pub fn board_delete_caption(facts: &RecoveryFacts) -> String {
    let undo_line = if facts.undoable {
        "A confirmed delete is undoable within the undo history's retention window; a delete the server already received restores the board locally and unbound."
    } else {
        "This cannot be undone."
    };
    format!("Deletes this board and all its stacks, tasks, and labels. {undo_line}")
}

/// The armed board-delete redo strip's caption (#1659): binds the
/// armed subject's title into the caption so a redo armed while
/// viewing a different board names the board it will delete instead of
/// saying "this board". Render output — the typed [`RecoveryFacts`]
/// and the pinned target id are the contract.
#[must_use]
pub fn board_delete_redo_caption(facts: &RecoveryFacts, board_title: &str) -> String {
    let base = board_delete_caption(facts);
    let rest = base.strip_prefix("Deletes this board").unwrap_or(&base);
    format!("Deletes board \"{board_title}\"{rest}")
}

/// The sidecar warning caption (D-S2's loud fence): empty for healthy
/// (absent evidence is the ruled silence); an unreadable reason renders
/// the "update this app" warning class with the typed reason tag. The
/// wording is presentation-edge text — the `status` CLI's precedent.
#[must_use]
pub fn sidecar_caption(health: SidecarHealth) -> String {
    match health {
        SidecarHealth::Healthy => String::new(),
        SidecarHealth::MovedToFiles { .. } => {
            "board moved to files by another device — enable files sync here".to_owned()
        }
        SidecarHealth::Unreadable(taskboard_domain::AppDataUnreadable::FormatTooNew { format }) => {
            format!("board data unreadable (format {format} is too new) — update this app")
        }
        SidecarHealth::Unreadable(reason) => {
            let tag = match reason {
                taskboard_domain::AppDataUnreadable::Transport => "transport",
                taskboard_domain::AppDataUnreadable::AccessDenied => "access-denied",
                taskboard_domain::AppDataUnreadable::ServerFault => "server-fault",
                taskboard_domain::AppDataUnreadable::Decode => "decode",
                taskboard_domain::AppDataUnreadable::ForeignBoard => "foreign-board",
                taskboard_domain::AppDataUnreadable::FormatTooNew { .. } => unreachable!(),
            };
            format!("board data unreadable ({tag}) — update this app")
        }
    }
}

/// A banner snooze/mute target (D4/D12): the task plus the concrete
/// `ReminderRef`/occurrence pair the commands carry. For a task with
/// explicit rules this is the first rule's `occurrence_of` output;
/// rule-less tasks use the implicit default with the duedate anchor
/// (occurrence is opaque link data by engine contract — the *nag*
/// effect of these links lands with the reminders toast plan).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReminderTarget {
    pub anchor: taskboard_domain::ReminderAnchor,
    pub reminder: ReminderRef,
    pub occurrence: DateTime<Utc>,
}

/// The rule-list add affordance's preset offsets (chunk 6, D12):
/// presentation const data — the labels are derived through
/// `ReminderOffset::text_form`, never hand-written strings.
/// The shared fixed swatch palette (UX R-3 D-5, #789; generalized
/// for the boards' picker, UX R-4 D-1, #791): Deck's UI default
/// green first (the CLI's `DEFAULT_LABEL_COLOR` twin — the label
/// create form's default), then the small fixed set. Six lowercase
/// hex bodies — the CLI's `parse_color` vocabulary; the GUI never
/// feeds the lenient domain `Color` free text (the chunk-3 D-5 /
/// chunk-4 D-6 letter). One vocabulary for every swatch surface
/// (labels and boards); each consumer maps it to its own default.
/// The multi-tone palette (journey plan
/// `2026-11-25-sound-today-colour-journeys-schedule-colour-ux-plan.md`
/// D-5, #1439): the nine base hues — the original six verbatim (the
/// rendered defaults keep their values), then the three new bases
/// (orange, brown, turquoise). Brown is the low-lightness orange
/// ladder's base (its own hue ≈ 30°); the tone ladders derive from
/// these through [`derived_swatches`] — the const stays the *base*
/// vocabulary, the rendered palette is the derived 27.
pub const SWATCHES: [&str; 9] = [
    "31cc7c", "3a70d6", "e05a4e", "edbf45", "9d68d9", "8f8f8f", "e0823c", "8a5730", "2abfb2",
];

/// One tone step per ladder edge (the same plan's D-5): lightness
/// stepped ±15% in HSL, clamped to the unit band; saturation held at
/// the base's — grey (s = 0) therefore varies lightness only, by
/// construction rather than special case.
const TONE_STEP: f64 = 0.15;

/// The swatch palette's tone-ladder derivation (the same plan's
/// D-5/D-6, US-29): nine bases × three tones (base, one darker, one
/// lighter — lightness monotone within each ladder, hue held), in
/// ladder-major order (`[base0-dark, base0, base0-light, base1-dark,
/// …]`), six lowercase hex bodies each. Pure and total: every base in
/// [`SWATCHES`] is a valid 6-hex body, so every derived tone is too
/// (the swatch row and the board strip consume the identical list —
/// one palette source, two consumers).
///
/// # Panics
///
/// Never in practice: the parse's `expect` guards const base bodies
/// that are valid by construction.
#[must_use]
pub fn derived_swatches() -> Vec<String> {
    SWATCHES.iter().flat_map(|base| tone_ladder(base)).collect()
}

/// One base's three-tone ladder, ascending lightness (`[darker,
/// base, lighter]`, each edge stepped [`TONE_STEP`], clamped).
///
/// # Panics
///
/// Never in practice: the parse's `expect` guards a const-valid base.
#[must_use]
pub fn tone_ladder(base: &str) -> [String; 3] {
    let (h, s, l) = hex_to_hsl(base).expect("a palette base is a valid 6-hex body");
    let tone = |lightness: f64| hsl_to_hex(h, s, lightness.clamp(0.0, 1.0));
    [tone(l - TONE_STEP), tone(l), tone(l + TONE_STEP)]
}

/// A 6-hex body → `(hue_degrees, saturation, lightness)` (HSL, the
/// tone ladders' derivation space). Total over the *minted* domain:
/// the caller's value must be a valid 6-hex body (the `swatch_hex`
/// mint's shape); anything else returns `None`. Achromatic inputs
/// (`max == min`) carry saturation 0 and hue 0 — the degenerate hue
/// every conversion convention shares.
#[must_use]
// The colour-space sector arithmetic's canonical spelling (r/g/b,
// h/s/l, h/s/v) — the single-char names are the domain's own
// vocabulary, not obscurity; the float comparisons are the exact
// channel-equality tests the conversions' own degenerate-axis rules
// need (achromatism), and the casts quantize onto the byte grid. The
// clippy allowances are deliberate.
#[allow(
    clippy::many_single_char_names,
    clippy::float_cmp,
    clippy::manual_midpoint,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn hex_to_hsl(hex: &str) -> Option<(f64, f64, f64)> {
    let (r, g, b) = hex_channels(hex)?;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if max == min {
        return Some((0.0, 0.0, l));
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = hue_degrees(r, g, b, max, d);
    Some((h, s, l))
}

/// `(hue_degrees, saturation, lightness)` → a 6-hex lowercase body
/// (the mint's shape). Total: out-of-band inputs are clamped; hue
/// wraps modulo 360.
#[must_use]
// The colour-space sector arithmetic's canonical spelling (r/g/b,
// h/s/l, h/s/v) — the single-char names are the domain's own
// vocabulary, not obscurity; the float comparisons are the exact
// channel-equality tests the conversions' own degenerate-axis rules
// need (achromatism), and the casts quantize onto the byte grid. The
// clippy allowances are deliberate.
#[allow(
    clippy::many_single_char_names,
    clippy::float_cmp,
    clippy::manual_midpoint,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn hsl_to_hex(h: f64, s: f64, l: f64) -> String {
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    if s == 0.0 {
        let v = channel_u8(l);
        return format!("{v:02x}{v:02x}{v:02x}");
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue = h.rem_euclid(360.0) / 360.0;
    let channel = |t: f64| {
        let mut t = t;
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    let r = channel(hue + 1.0 / 3.0);
    let g = channel(hue);
    let b = channel(hue - 1.0 / 3.0);
    format!(
        "{:02x}{:02x}{:02x}",
        channel_u8(r),
        channel_u8(g),
        channel_u8(b)
    )
}

/// A 6-hex body → `(hue_degrees, saturation, value)` (HSV, the
/// colour picker's internal space — the SV square is native to HSV,
/// journey plan D-4). Total over the minted domain (`None` off it).
/// Achromatic inputs carry saturation 0 and hue 0.
#[must_use]
// The colour-space sector arithmetic's canonical spelling (r/g/b,
// h/s/l, h/s/v) — the single-char names are the domain's own
// vocabulary, not obscurity; the float comparisons are the exact
// channel-equality tests the conversions' own degenerate-axis rules
// need (achromatism), and the casts quantize onto the byte grid. The
// clippy allowances are deliberate.
#[allow(
    clippy::many_single_char_names,
    clippy::float_cmp,
    clippy::manual_midpoint,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn hex_to_hsv(hex: &str) -> Option<(f64, f64, f64)> {
    let (r, g, b) = hex_channels(hex)?;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else {
        hue_degrees(r, g, b, max, d)
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    Some((h, s, max))
}

/// `(hue_degrees, saturation, value)` → a 6-hex lowercase body. The
/// picker's draft-write direction (D-3): the projection quantizes to
/// the byte grid — and the quantization is the round-trip law's
/// identity on the minted domain (hex → HSV → hex is the identity;
/// the proptest pins it). Total: inputs are clamped, hue wraps.
#[must_use]
// The colour-space sector arithmetic's canonical spelling (r/g/b,
// h/s/l, h/s/v) — the single-char names are the domain's own
// vocabulary, not obscurity; the float comparisons are the exact
// channel-equality tests the conversions' own degenerate-axis rules
// need (achromatism), and the casts quantize onto the byte grid. The
// clippy allowances are deliberate.
#[allow(
    clippy::many_single_char_names,
    clippy::float_cmp,
    clippy::manual_midpoint,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn hsv_to_hex(h: f64, s: f64, v: f64) -> String {
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let hue = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (hue % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match hue as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    format!(
        "{:02x}{:02x}{:02x}",
        channel_u8(r + m),
        channel_u8(g + m),
        channel_u8(b + m)
    )
}

/// The two hex→(h,s,*) conversions' shared front: the six channels as
/// unit floats (None off the minted 6-hex shape).
fn hex_channels(hex: &str) -> Option<(f64, f64, f64)> {
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let digit = |d: u8| f64::from((d as char).to_digit(16).expect("hexdigit gated above"));
    let bytes = hex.as_bytes();
    let pair = |i: usize| (digit(bytes[i]) * 16.0 + digit(bytes[i + 1])) / 255.0;
    Some((pair(0), pair(2), pair(4)))
}

/// The hue's sector arithmetic, shared by the hex→(h,s,*) space
/// conversions (`max != min` and `d = max − min` pre-established).
#[allow(clippy::many_single_char_names, clippy::float_cmp)] // the colour-space vocabulary
fn hue_degrees(r: f64, g: f64, b: f64, max: f64, d: f64) -> f64 {
    let (h, offset) = if max == r {
        ((g - b) / d, 0.0)
    } else if max == g {
        ((b - r) / d, 2.0)
    } else {
        ((r - g) / d, 4.0)
    };
    (h * 60.0 + offset * 60.0).rem_euclid(360.0)
}

/// One unit float → the nearest byte (the quantization grid; ties
/// resolve upward — the `+0.5` floor, exact for the conversion
/// outputs' 1e-13-scale error band).
#[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
fn channel_u8(t: f64) -> u8 {
    (t.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u8
}

/// The readable label-chip text ink for a minted 6-hex colour body
/// (journey plan US-29 AC-4): a thin fallible layer over the shared
/// decision core [`chip_ink`] — the fill's luminance against L★
/// ([`CHIP_INK_THRESHOLD`]) decides the arm, so every minted colour —
/// every palette tone included — gets a ≥4.5:1 chip text (the
/// proptest pins the floor; the token test additionally pins the
/// palette's ≥3:1 non-text class). `None` off the minted domain: the
/// caller maps it to the transparent-chip fallback (the theme's
/// secondary ink — no minted background renders, so no tone contrast
/// exists to threshold).
///
/// Wrapper decision (stage-3 collapse ruling, chunk C3b × round-8 L4
/// / #1501): the chip-ink consumer census found exactly one
/// production site — the task-card chip model (`models.rs`) — and its
/// inputs genuinely include lenient not-a-colour wire echoes, so the
/// fallible shape survives as this thin Option layer over the core
/// (which stays lenient-internal for direct callers): `None` names
/// the surface actually underneath instead of thresholding a fill
/// that never renders.
#[must_use]
pub fn chip_text_on(hex: &str) -> Option<&'static str> {
    hex_channels(hex)?;
    Some(chip_ink(hex).body())
}

/// WCAG 2.x relative luminance over 8-bit sRGB channels — the single
/// production definition of the formula in this repo (chunk L4, #1415:
/// hoisted from `token_tests.rs`, which now consumes it, keeping
/// `scripts/layout_review.py`'s "single definition" pointer true).
/// The Rust side indexes the six-hex body's slices at 0/2/4 (R, G, B —
/// two hex digits per channel).
pub(crate) fn relative_luminance(hex: &str) -> f64 {
    let channel = |i: usize| -> f64 {
        let c = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).expect("validated hex")) / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4)
}

/// WCAG 2.x contrast ratio, ≥ 1.0 (single production definition; see
/// [`relative_luminance`]). Currently a test-suite consumer only (the
/// token pins and the chip-ink contrast pins), hence `#[cfg(test)]` —
/// the definition stays next to the luminance core it divides.
// Ungated for runtime label surface-contrast check (#1445).
pub(crate) fn contrast_ratio(a: &str, b: &str) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// The chip-ink decision threshold: L★ = sqrt(0.05 × 1.05) − 0.05
/// ≈ 0.17913 — the unique relative luminance at which black and white
/// inks give *equal* contrast (4.58:1 each), so the two-way rule
/// clears WCAG 2.2 SC 1.4.3's 4.5:1 (normal text; the badge role is
/// 11 px, so the large-text relaxation never applies) for **any**
/// opaque fill — a guarantee, not a heuristic (the minimax property is
/// pinned by the proptest below). Recorded as its exact value because
/// `f64::sqrt` is not const-stable; the known-answer test pins it
/// against the closed-form expression.
///
/// Composition boundary (stage-3 collapse ruling, chunk C3b × round-8
/// L4 / #1501): this is the SAME decision core both PRs carried — one
/// rule, one threshold, one ink pair; whichever landed second
/// collapsed onto it (this tree, post-rebase). The fallible wrapper
/// ([`chip_text_on`]) survives as a thin Option layer over this core
/// because its consumer's inputs genuinely include lenient
/// not-a-colour wire echoes; earlier draft inks (a `1f232b`
/// near-black scored best-of-pair) were retired: their crossover
/// floor was ≈3.97:1, strictly weaker than this core's provable
/// ≥4.5:1.
pub(crate) const CHIP_INK_THRESHOLD: f64 = 0.179_128_784_747_792_04;

/// The text ink a label chip draws over a fill, decided so the
/// WCAG 2.2 SC 1.4.3 contrast floor holds for any opaque fill
/// (issue #1415). Two variants by construction — there is no third
/// ink, so no illegal state to carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipInk {
    /// White ink (`#ffffff`) — the fill is darker than [`CHIP_INK_THRESHOLD`].
    Light,
    /// Black ink (`#000000`) — the fill is at/above [`CHIP_INK_THRESHOLD`].
    Dark,
}

impl ChipInk {
    /// The ink as its six-hex body (the [`SWATCHES`] vocabulary's own
    /// form; consumed by the contrast pins).
    #[must_use]
    pub const fn body(self) -> &'static str {
        match self {
            ChipInk::Light => "ffffff",
            ChipInk::Dark => "000000",
        }
    }

    /// The ink as a slint colour. The one slint-typed accessor on this
    /// module's chip-ink rule (the decision core [`chip_ink`] stays
    /// pure); a second Rust consumer lifts the core unchanged and
    /// re-derives this arm.
    #[must_use]
    pub fn color(self) -> slint::Color {
        match self {
            ChipInk::Light => slint::Color::from_rgb_u8(0xff, 0xff, 0xff),
            ChipInk::Dark => slint::Color::from_rgb_u8(0x00, 0x00, 0x00),
        }
    }
}

/// The chip-ink rule (chunk L4, #1415): `L(fill) ≥ L★` → dark ink,
/// `L(fill) < L★` → white. `fill_body` is a six-hex body in the
/// [`SWATCHES`] vocabulary. *Documented leniency*: a lenient domain
/// `Color` body that is not six-hex never reaches the chip fill
/// (`swatch_hex` renders it transparent on the light card surface), so
/// such a body minting [`ChipInk::Dark`] is the safe arm for the
/// surface actually underneath — not validate-and-forget, the fallible
/// shape lives one layer down in the swatch hygiene.
#[must_use]
pub fn chip_ink(fill_body: &str) -> ChipInk {
    let valid = fill_body.len() == 6 && fill_body.bytes().all(|b| b.is_ascii_hexdigit());
    if !valid {
        return ChipInk::Dark;
    }
    if relative_luminance(fill_body) >= CHIP_INK_THRESHOLD {
        ChipInk::Dark
    } else {
        ChipInk::Light
    }
}

/// The card chips' cap (tag-color UX plan D-9, US-3): the decoration
/// row's width budget at the narrow breakpoint; beyond it the chips
/// collapse into the typed overflow count.
pub const LABEL_CHIP_CAP: usize = 3;

pub const RULE_PRESETS: &[chrono::TimeDelta] = &[
    chrono::TimeDelta::try_minutes(5).expect("5m fits"),
    chrono::TimeDelta::try_minutes(30).expect("30m fits"),
    chrono::TimeDelta::try_hours(1).expect("1h fits"),
    chrono::TimeDelta::try_hours(24).expect("24h fits"),
];

/// The preset buttons' labels, derived from [`RULE_PRESETS`] through the
/// domain's canonical text form (`"5m"`, `"30m"`, `"1h"`, `"24h"`).
///
/// # Panics
///
/// Only via `expect` on the offset construction: the preset magnitudes
/// are const negative durations by construction.
#[must_use]
pub fn rule_preset_labels() -> Vec<String> {
    RULE_PRESETS
        .iter()
        .map(|dur| {
            taskboard_domain::ReminderOffset::before(-*dur)
                .expect("preset magnitudes negate into the offset domain")
                .text_form()
        })
        .collect()
}

/// The rule-list's derived-fact hint (chunk 6, D12): while any explicit
/// rule exists, the implicit default never fires (`due_firings`'s
/// rules-replace-default derivation). Empty for a rule-less task. The
/// muted variant (r4 D31a — F25's other ranked cause: mute silences
/// every rule, and the section says so instead of looking stale).
#[must_use]
pub fn rule_list_hint(rule_count: usize, muted: bool) -> String {
    if rule_count == 0 {
        String::new()
    } else if muted {
        "Reminders on this task are muted: none of these rules fire. Un-mute below.".to_owned()
    } else {
        "Explicit rules replace the task's default reminder: only these rules fire.".to_owned()
    }
}

/// One countdown's d/h/m/s decomposition (r4 D30): the structural
/// remaining-time shape shared by rule rows and chunk 9's timer rows —
/// segments, never label text (the no-text-assertions rule; tests pin
/// segment counts and round-trips by re-summing the seconds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CountdownParts {
    /// Whole days remaining.
    pub days: u64,
    /// Hours remaining after the days.
    pub hours: u64,
    /// Minutes remaining after the hours.
    pub minutes: u64,
    /// Seconds remaining after the minutes.
    pub seconds: u64,
}

impl CountdownParts {
    /// The total remaining seconds — the structural round-trip.
    #[must_use]
    pub fn total_seconds(self) -> i64 {
        (self.days * 86_400 + self.hours * 3_600 + self.minutes * 60 + self.seconds)
            .try_into()
            .unwrap_or(i64::MAX)
    }
}

/// Decomposes `effective − now` into d/h/m/s, clamping at zero (the
/// `countdown_phrase` clamp precedent: a fired-undelivered transient is
/// total, never a panic or a negative).
#[must_use]
pub fn countdown_parts(effective: DateTime<Utc>, now: DateTime<Utc>) -> CountdownParts {
    let remaining = (effective - now).num_seconds().max(0);
    let days = u64::try_from(remaining / 86_400).unwrap_or_default();
    let hours = u64::try_from((remaining % 86_400) / 3_600).unwrap_or_default();
    let minutes = u64::try_from((remaining % 3_600) / 60).unwrap_or_default();
    let seconds = u64::try_from(remaining % 60).unwrap_or_default();
    CountdownParts {
        days,
        hours,
        minutes,
        seconds,
    }
}

/// The countdown's fixed text shape: `in {d}d {h}h {m}m {s}s` — zero
/// segments kept (the F23 spec shows the full d/h/m/s ladder). The
/// renderer of [`countdown_parts`]; structure is pinned via the parts.
#[must_use]
pub fn countdown_text(effective: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let parts = countdown_parts(effective, now);
    format!(
        "in {}d {}h {}m {}s",
        parts.days, parts.hours, parts.minutes, parts.seconds
    )
}

/// The fire instant's local, ISO-ordered `YYYY-MM-DD HH:MM:SS` form
/// (the F23 spec: colon-separated per ISO 8601) — the shared fixed-time
/// renderer for rule rows and chunk 9's timer rows. `tz` is the
/// injected seam (the parse-side twin).
#[must_use]
pub fn iso_local_fire_time(effective: DateTime<Utc>, tz: &impl chrono::TimeZone) -> String {
    let local = tz.from_utc_datetime(&effective.naive_utc());
    // The naive-local datetime formats without an Offset bound (the
    // `at_time_suffix` precedent).
    local.naive_local().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// The mouse setter's quick-preset durations (r4 D33, F13): the pinned
/// 1m/5m/10m/25m/1h ladder, in minutes — the setter's preset order is
/// the array order.
pub const TIMER_PRESETS_MIN: [u32; 5] = [1, 5, 10, 25, 60];

/// A preset's grammar text (r4 D-T4): `"in {m}m"`, hours form at 60 —
/// both re-parsed by the one timer grammar verbatim.
#[must_use]
pub fn preset_when_text(minutes: u32) -> String {
    if minutes == 60 {
        "in 1h".to_owned()
    } else {
        format!("in {minutes}m")
    }
}

/// The custom row's composed fire instant (r4 D-T4): `(today + offset)
/// .and_time(H:M:0)` resolved host-local through `tz` with the
/// `.single()` fold — a DST-gap pick is `None`, never a guessed
/// instant. Pure; the setter's commit composes grammar text from it.
#[must_use]
pub fn compose_timer_instant(
    minutes_of_day: u32,
    day_offset_days: u32,
    now: DateTime<Utc>,
    tz: &impl chrono::TimeZone,
) -> Option<DateTime<Utc>> {
    let today = now.with_timezone(tz).date_naive();
    let date = today + chrono::TimeDelta::try_days(i64::from(day_offset_days))?;
    let time = chrono::NaiveTime::from_hms_opt(minutes_of_day / 60, minutes_of_day % 60, 0)?;
    tz.from_local_datetime(&date.and_time(time))
        .single()
        .map(|local| local.with_timezone(&Utc))
}

/// The custom row's composed grammar text (r4 D-T4): `at <RFC-3339
/// with the local offset>` — re-parsed by [`parse_timer_when`]'s
/// RFC-3339 arm back to the exact instant (the one-parser contract;
/// no roll — an explicit day choice is honored).
#[must_use]
pub fn compose_timer_at(
    minutes_of_day: u32,
    day_offset_days: u32,
    now: DateTime<Utc>,
    tz: &impl chrono::TimeZone,
) -> Option<String> {
    compose_timer_instant(minutes_of_day, day_offset_days, now, tz)
        .map(|instant| format!("at {}", instant.with_timezone(tz).to_rfc3339()))
}

/// One rule row's presentation texts (r4 D30): the kind-specific
/// primary line plus the secondary detail line, and the derived armed
/// bit (`task.duedate.is_none() && kind.is_due_offset()` at push time —
/// derived in the projection, never stored, so no state desync is
/// possible).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleRowTexts {
    /// The primary line: the authored offset text, the live countdown,
    /// or the explicit needs-a-due-date copy.
    pub primary: String,
    /// The secondary line: the effective fire instant (armed offset
    /// rows) or the fixed local fire time (At rows); empty otherwise.
    pub detail: String,
    /// The needs-a-due-date state: an unarmed `DueOffset` row presents
    /// the jump affordance.
    pub armed: bool,
}

/// The needs-a-due-date row copy (r4 D30 — F25's communication half:
/// the cause of "never fires" made visible).
pub const RULE_ROW_UNARMED: &str = "needs a due date — not armed";

/// The rule's armed bit (J3 US-6 D-3, round 9 chunk 12): `At` rules
/// are always armed; a `DueOffset` rule arms exactly when its
/// effective fire instant resolves off the subject's due date. One
/// derivation, two readers — the row projection and the rule
/// cursor's Activate resolution (`adapter.rs::activate_rule_cursor`)
/// — so the keyboard verb and the rendered affordance can never
/// disagree.
#[must_use]
pub fn rule_armed(rule: &taskboard_domain::ReminderRule, duedate: Option<DateTime<Utc>>) -> bool {
    match &rule.kind {
        taskboard_domain::ReminderKind::At(_) => true,
        taskboard_domain::ReminderKind::DueOffset(offset) => duedate
            .and_then(|d| d.checked_add_signed(offset.as_duration()))
            .is_some(),
    }
}

/// The projection for one rule row (r4 D30): see [`RuleRowTexts`].
#[must_use]
pub fn rule_row_texts(
    rule: &taskboard_domain::ReminderRule,
    duedate: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
    tz: &impl chrono::TimeZone,
) -> RuleRowTexts {
    match &rule.kind {
        taskboard_domain::ReminderKind::At(at) => {
            let effective = at.as_datetime();
            RuleRowTexts {
                primary: countdown_text(effective, now),
                detail: format!("@ {}", iso_local_fire_time(effective, tz)),
                armed: true,
            }
        }
        taskboard_domain::ReminderKind::DueOffset(offset) => {
            // Unarmed: no due date (or degenerate arithmetic) — the
            // explicit state, not silently stale. The armed bit reads
            // `rule_armed` — one derivation, both readers.
            let effective = duedate.and_then(|d| d.checked_add_signed(offset.as_duration()));
            RuleRowTexts {
                primary: if effective.is_some() {
                    offset.text_form()
                } else {
                    RULE_ROW_UNARMED.to_owned()
                },
                detail: effective.map_or(String::new(), |e| {
                    format!("fires {}", iso_local_fire_time(e, tz))
                }),
                armed: rule_armed(rule, duedate),
            }
        }
    }
}

/// The rule row's created stamp (round-3 D13/F29): the UTC calendar
/// date, short form — created is bookkeeping metadata; the rfc3339
/// `T`/offset noise was the finding, and date precision sits below
/// the at-most-second ceiling. `now` is unused today (the short form
/// needs no anchor) but keeps the phrase helpers' shape.
#[must_use]
pub fn rule_created_phrase(created_at: DateTime<Utc>, _now: DateTime<Utc>) -> String {
    created_at.format("%Y-%m-%d").to_string()
}

/// One overdue-banner row (D12): the task truth plus its snooze
/// target. Visibility never consults mute/snooze/deliveries — board
/// truth, not nagging policy. The round-6 reflection fields (D-6.2)
/// ride along: `muted` reports the task's mute state and
/// `snoozed_until` the active journaled snooze link for the row's own
/// `(reminder, occurrence)` — the state change a snooze/mute click
/// produces, visible on the row that owns the buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BannerRow {
    pub task: TaskId,
    pub kind: DueKind,
    pub target: ReminderTarget,
    /// The task sits in `state.reminders.muted`.
    pub muted: bool,
    /// The active snooze link for `(target.reminder, target.occurrence)`
    /// rescheduling into the future; an expired link is `None` (the
    /// occurrence has effectively re-fired).
    pub snoozed_until: Option<DateTime<Utc>>,
}

/// The snoozed row's meta phrase (round 6, D-6.2): the reschedule
/// target in local wall-clock time. Display text only — never a test
/// oracle (the clock discipline's wall-clock rule).
#[must_use]
pub fn snoozed_phrase(until: DateTime<Utc>, tz: &impl TimeZone) -> String {
    // The time's own formatter — the `at_time_suffix` shape (the
    // offset never renders, so no `Display` bound on it).
    let local = tz.from_utc_datetime(&until.naive_utc());
    format!("snoozed until {}", local.time().format("%H:%M"))
}

/// The banner rows for `now`: `overdue_tasks` order (canonical), one
/// row per task, each with a well-formed target (D12).
#[must_use]
pub fn banner_rows(state: &AppState, now: DateTime<Utc>) -> Vec<BannerRow> {
    taskboard_domain::overdue_tasks(&state.tasks, now)
        .into_iter()
        // The anchor card is never a banner row (DDF-5: the exact-title
        // filter is presentation-layer; `banner_overflow` follows).
        .filter(|task| !is_anchor_task(task))
        .map(|task| {
            let (reminder, occurrence) = snooze_target(state, task);
            let key = taskboard_domain::ReminderSnoozeKey {
                reminder,
                occurrence,
            };
            BannerRow {
                task: task.id,
                kind: DueKind::Overdue,
                target: ReminderTarget {
                    anchor: taskboard_domain::ReminderAnchor::Task(task.id),
                    reminder,
                    occurrence,
                },
                muted: state.reminders.muted.contains(&task.id),
                snoozed_until: state
                    .reminders
                    .snoozes
                    .get(&key)
                    .filter(|&&to| to > now)
                    .copied(),
            }
        })
        .collect()
}

/// The snooze target for one overdue task (D12): first explicit rule
/// (rule-id order, the map's canonical order) with `occurrence_of`;
/// rule-less (or a rule whose occurrence arithmetic is degenerate) →
/// `ReminderRef::Default(task)` with the duedate anchor.
fn snooze_target(state: &AppState, task: &Task) -> (ReminderRef, DateTime<Utc>) {
    let rule = state.reminders.rules.values().find(|r| r.task == task.id);
    let occurrence = rule.and_then(|r| taskboard_domain::occurrence_of(r, task.duedate));
    if let (Some(rule), Some(occurrence)) = (rule, occurrence) {
        return (ReminderRef::Rule(rule.id), occurrence);
    }
    let anchor = task
        .duedate
        .unwrap_or_else(taskboard_domain::BoardClocks::epoch);
    (ReminderRef::Default(task.id), anchor)
}

/// One in-app notification row (R3 chunk C, design D-10): the fired
/// occurrence's command targets its buttons dispatch. `task` is `None`
/// for an alarm row (no Done/Mute button exists for an anchor-less
/// alarm; Dismiss and Snooze carry the ref + occurrence themselves).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationRow {
    /// The watched task (the Done/Mute buttons' target); `None` marks
    /// an adhoc-alarm row.
    pub task: Option<TaskId>,
    /// The reminder ref both the dismiss and snooze commands carry.
    pub reminder: ReminderRef,
    /// The effective occurrence that fired.
    pub occurrence: DateTime<Utc>,
    /// The title snapshot the domain view assembled (task title or
    /// alarm label) — carried, never re-derived.
    pub title: String,
}

/// The in-app notification rows for `now` (design D-6): the domain's
/// own `active_notifications` — set-membership over fired-∧-not-
/// dismissed, never reinvented here — in its canonical
/// `(occurrence, reminder)` order. The anchor card is filtered (the
/// banner's DDF-5 precedent: the anchor is never a reminder surface).
/// Desktop-only surface: the kiosk's mount gate sits model-side.
#[must_use]
pub fn notification_rows(
    state: &AppState,
    defaults: &taskboard_domain::ReminderDefaults,
    day: taskboard_domain::DayCalendar,
    now: DateTime<Utc>,
) -> Vec<NotificationRow> {
    taskboard_domain::active_notifications(
        &state.tasks,
        &state.tracking,
        &state.habits,
        day,
        &state.reminders,
        defaults,
        now,
    )
    .into_iter()
    .filter(|note| match note.anchor {
        taskboard_domain::ReminderAnchor::Task(task) => {
            state.tasks.get(&task).is_none_or(|t| !is_anchor_task(t))
        }
        // A break row has no card to filter (D-18): always shown, like
        // an alarm row — and a tracker nudge row too (no card exists).
        taskboard_domain::ReminderAnchor::Alarm(_)
        | taskboard_domain::ReminderAnchor::Break(_)
        | taskboard_domain::ReminderAnchor::Tracker(_) => true,
    })
    .map(|note| NotificationRow {
        task: match note.anchor {
            taskboard_domain::ReminderAnchor::Task(task) => Some(task),
            // No Done/Mute target; Dismiss/Snooze carry the ref and
            // occurrence themselves (the alarm-row precedent).
            taskboard_domain::ReminderAnchor::Alarm(_)
            | taskboard_domain::ReminderAnchor::Break(_)
            | taskboard_domain::ReminderAnchor::Tracker(_) => None,
        },
        reminder: note.reminder,
        occurrence: note.occurrence,
        title: note.title,
    })
    .collect()
}

/// The notification row's context phrase (mono role): elapsed since the
/// fired occurrence, bucketed by [`duration_bucket`] — the due phrase's
/// tested contract, past-direction ("fired now" / "fired {q} ago").
#[must_use]
pub fn notification_phrase(occurrence: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let bucket = duration_bucket(now - occurrence);
    match bucket {
        DurationBucket::Now => "fired now".to_owned(),
        DurationBucket::Minutes(n) => format!("fired {n}m ago"),
        DurationBucket::Hours(n) => format!("fired {n}h ago"),
        DurationBucket::Days(n) => format!("fired {n}d ago"),
    }
}

/// The status-bar notice's expiry horizon (#130): a presentation
/// constant — the resurrect line is transient, never blocking (the
/// kiosk/daemon rule); expiry rides the cadence tick's wall clock.
pub const RESURRECT_NOTICE_HORIZON: chrono::TimeDelta =
    chrono::TimeDelta::try_seconds(10).expect("non-zero constant");

/// The dispatch-outcome notice's visibility horizon (T-41/T-43,
/// #824/#826): the resurrect notice's transient class — a non-blocking
/// line wherever the status bar renders.
pub const OUTCOME_NOTICE_HORIZON: chrono::TimeDelta =
    chrono::TimeDelta::try_seconds(6).expect("non-zero constant");

/// The blank-reflection-record no-op's phrase (T-47, #830): the
/// typed fact (nothing was recorded). Tests assert the notice arms,
/// never this sentence.
#[must_use]
pub fn blank_record_notice_phrase() -> String {
    "Nothing recorded.".to_owned()
}

/// The overlay-over-live-flow announcement's phrase (T-31, #814):
/// the typed fact (a live flow was replaced). Tests assert the
/// notice arms, never this sentence.
#[must_use]
pub fn flow_replacement_notice_phrase() -> String {
    "The open flow was replaced.".to_owned()
}

/// The habit-log acknowledgement's phrase (T-41, #824): the typed
/// surplus fact — the logged count delta (+1 by the domain's design,
/// never a no-op). Tests assert the notice arms, never this sentence.
#[must_use]
pub fn habit_log_notice_phrase() -> String {
    "Habit logged \u{2014} +1.".to_owned()
}

/// The habit skip acknowledgement's phrase (HF1, US-1/S2): the typed
/// fact — the current window is marked, the streak survives. Tests
/// assert the notice arms, never this sentence.
#[must_use]
pub fn habit_skip_notice_phrase() -> String {
    "Habit window skipped \u{2014} the streak survives.".to_owned()
}

/// The habit pause draft's typed refusal phrase (HF1, US-2/S2
/// escape): a through-date before today would cover nothing and read
/// as a stale badge — the engine's `InvalidPauseSpan` /
/// `PauseStartInThePast` laws, gated at the draft seams (the
/// quota-validity posture: the draft is refused client-side AND the
/// planner still validates). Tests assert the notice arms, never this
/// sentence.
#[must_use]
pub fn habit_pause_invalid_phrase() -> String {
    "The pause date is before today \u{2014} nothing would be covered.".to_owned()
}

/// The created-timer acknowledgement's phrase (T-43, #826): the typed
/// fact (the label plus the created occurrence's target instant) —
/// the acknowledgement lands with the next render's row as its
/// recognition anchor. Tests assert the notice arms, never this
/// sentence.
#[must_use]
pub fn adhoc_alarm_notice_phrase(label: &str, when: &taskboard_domain::AdhocWhen) -> String {
    match when {
        taskboard_domain::AdhocWhen::At(at) => format!(
            "Timer set: {label} \u{2014} fires {}.",
            iso_local_fire_time(*at, &chrono::Local)
        ),
        taskboard_domain::AdhocWhen::In(delta) => format!(
            "Timer set: {label} \u{2014} fires {}.",
            countdown_text(chrono::Utc::now() + *delta, chrono::Utc::now())
        ),
    }
}

/// The notice's visibility decision (#130): visible while the expiry
/// instant is still ahead of `now` — the pure half of the cadence tick's
/// clear.
#[must_use]
pub fn notice_visible(now: DateTime<Utc>, until: Option<DateTime<Utc>>) -> bool {
    until.is_some_and(|until| until > now)
}

/// The resurrect notice's passive status line (#130). Pure; asserted
/// non-empty and deterministic — never asserted on its copy (AGENTS §5).
#[must_use]
pub fn resurrect_notice_phrase(title: &str) -> String {
    format!("\"{title}\" was deleted remotely while it had unsynced work \u{2014} re-created")
}

/// The `ConfigReload` lane's typed presentation (the small-gated
/// journeys plan US-4/R-3): the read-only Settings lane renders one of
/// these states — the fold is the lane's whole logic, and no command
/// exists on the lane by construction (R-3: the UI never triggers or
/// mutates a reload).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConfigReloadPresentation {
    /// No outcome has landed this session (the lane renders nothing).
    #[default]
    Quiet,
    /// `ConfigReloadOutcome::Applied` — the external edit proved
    /// bootable and took effect.
    Applied,
    /// A refusal (`RefusedDecode`/`RefusedValidate`) — the engine kept
    /// the last-known-good snapshot; this is the kiosk operator's "why
    /// did my edit not take effect" answer.
    KeptLastKnownGood,
}

/// The fold: [`ConfigReloadOutcome`] → the lane's presentation state.
/// The quiet class covers the outcomes the lane deliberately does not
/// surface (the no-op, the transient skip, the watcher-off posture,
/// the next-start lane) — the plan's rows name exactly applied and
/// kept-last-known-good (US-4/S1–S2).
#[must_use]
pub fn fold_config_reload(
    outcome: &taskboard_domain::ConfigReloadOutcome,
) -> ConfigReloadPresentation {
    match outcome {
        taskboard_domain::ConfigReloadOutcome::Applied => ConfigReloadPresentation::Applied,
        taskboard_domain::ConfigReloadOutcome::RefusedDecode
        | taskboard_domain::ConfigReloadOutcome::RefusedValidate => {
            ConfigReloadPresentation::KeptLastKnownGood
        }
        taskboard_domain::ConfigReloadOutcome::Unchanged
        | taskboard_domain::ConfigReloadOutcome::SkippedTransient
        | taskboard_domain::ConfigReloadOutcome::EngineGone
        | taskboard_domain::ConfigReloadOutcome::WatcherDisabled => ConfigReloadPresentation::Quiet,
    }
}

/// The tracking chip's parts (DR-5/4, D-T17): the newest-open entry's
/// subject across BOTH families (task or habit — #1379, Batch 2a
/// ruling 11a), its title SNAPSHOT (survives rename and deletion — the
/// D-T2 history ruling; a habit chip reads the entry's
/// `habit_title` snapshot), and its start. `now` is data; nothing ticks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackingChip {
    pub subject: RowSubject,
    pub title: String,
    pub start: DateTime<Utc>,
}

/// The status chip's pure decision (DR-5/4, D-T16/D-T17): `None`
/// (hidden) while no open entry exists in either family; else the
/// newest open entry across tasks (`tracking.newest_open`) and habits
/// (`habits.newest_open_time_entry`), the same `(start, id)` max as
/// the domain readers — chip and badge share this one derivation so
/// they can never disagree under the transient double-open ruling.
#[must_use]
pub fn tracking_chip(state: &AppState) -> Option<TrackingChip> {
    use taskboard_domain::habit_time::HabitTimeLog as _;
    let task_entry = state.tracking.newest_open();
    let habit_entry = state.habits.newest_open_time_entry();
    match (task_entry, habit_entry) {
        (None, None) => None,
        (Some(entry), None) => Some(TrackingChip {
            subject: RowSubject::Task(entry.task),
            title: entry.task_title.clone(),
            start: entry.start,
        }),
        (None, Some(entry)) => Some(TrackingChip {
            subject: RowSubject::Habit(entry.habit),
            title: entry.habit_title.clone(),
            start: entry.start,
        }),
        (Some(t), Some(h)) => {
            if (h.start, h.id.as_uuid()) > (t.start, t.id.as_uuid()) {
                Some(TrackingChip {
                    subject: RowSubject::Habit(h.habit),
                    title: h.habit_title.clone(),
                    start: h.start,
                })
            } else {
                Some(TrackingChip {
                    subject: RowSubject::Task(t.task),
                    title: t.task_title.clone(),
                    start: t.start,
                })
            }
        }
    }
}

/// The UI-layer row subject (round-9 O-2, H2 D1): which entity a
/// card/menu/verb addresses. Never a domain type — habits stay a
/// sibling entity (the research §3.2 law); this is the presentation
/// grammar's union only. A1 rung: plain enum over already-minted
/// typed ids — no new minting, no derive crates (policy §2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowSubject {
    /// A task row (every existing surface).
    Task(TaskId),
    /// A habit row (the habit context menu's subject).
    Habit(taskboard_domain::HabitId),
}

/// The task context menu's per-subject facts (UX-R8 chunk-5 D-4,
/// US-2): derived from the loaded state at open — the state/kind
/// inputs the withheld-vs-greyed verdicts read. `has_armed_timer`
/// derives `false` by construction: the domain's alarms are
/// standalone (`AdhocAlarm` anchors no task), so no task-anchored
/// timer exists and the `TimerCancel` row withholds on every task
/// menu (the C-4 law — the row routed `NoTarget` from this menu
/// anyway).
#[must_use]
pub fn task_menu_subject(
    state: &AppState,
    subject: Option<RowSubject>,
) -> crate::menu::TaskMenuSubject {
    let task = subject.and_then(|subject| match subject {
        RowSubject::Task(task) => Some(task),
        RowSubject::Habit(_) => None,
    });
    let tracked_here = tracking_open_task(state).is_some_and(|open| Some(open) == task);
    crate::menu::TaskMenuSubject {
        tracked_here,
        tracking_elsewhere: tracking_open_task(state).is_some() && !tracked_here,
        has_reminder_rules: task.is_some_and(|subject| {
            state
                .reminders
                .rules
                .values()
                .any(|rule| rule.task == subject)
        }),
        is_series: task
            .and_then(|id| state.tasks.get(&id))
            .is_some_and(|task| task.recur.is_some()),
        // The habit kind rides the union's `Habit` arm (the O-2
        // widening, H2 D1): the `is_habit: false` hardcode (the
        // 2026-11-13 recorded deviation) is retired — a task subject
        // derives `false` exactly as before, a habit subject derives
        // `true` and the habit Convert family renders through the
        // existing submenu machinery. No domain `TaskKind` exists
        // for this (the O-2 law).
        is_habit: matches!(subject, Some(RowSubject::Habit(_))),
        is_tracker: task
            .and_then(|id| state.tasks.get(&id))
            .is_some_and(|task| task.kind == taskboard_domain::entities::TaskKind::Tracker),
        has_armed_timer: false,
        scheduled: task
            .and_then(|id| state.tasks.get(&id))
            .is_some_and(|task| task.scheduled.is_some()),
    }
}

/// The time chip's phrase (HAB-11, H2 D2): `HH:MM`, the first-class
/// mono chip — the row meta-string's `"@" + chip` composition
/// retires with this derivation.
#[must_use]
pub fn habit_time_phrase(chip: chrono::NaiveTime) -> String {
    chip.format("%H:%M").to_string()
}

/// The anchor-day chip's phrase (chunk 4's field, H2 D2 — display
/// only, the O-1 option-b law): the weekday's short name for a
/// `PerWeek` habit, the bare day-of-month for a `PerMonth` habit.
#[must_use]
pub fn habit_day_phrase(day: taskboard_domain::AnchorDay) -> String {
    match day {
        taskboard_domain::AnchorDay::Weekday(weekday) => weekday.to_string(),
        taskboard_domain::AnchorDay::MonthDay(day) => day.get().to_string(),
    }
}

/// The weekday strip's short visible labels (M2c stage-3 operator
/// ruling, 2026-12-14): `Mon..Sun` in the canonical index order, one
/// per `RecurEditorModel::weekdays_short` slot. The names derive from
/// chrono's `Weekday` `Display` — the crate's weekday-name source
/// (the `habit_day_phrase` precedent), not a hard-coded list — so a
/// future localized name source changes exactly this function.
#[must_use]
pub fn weekday_short_names() -> [String; 7] {
    [
        chrono::Weekday::Mon,
        chrono::Weekday::Tue,
        chrono::Weekday::Wed,
        chrono::Weekday::Thu,
        chrono::Weekday::Fri,
        chrono::Weekday::Sat,
        chrono::Weekday::Sun,
    ]
    .map(|weekday| weekday.to_string())
}

/// The habit card's scheduled-slot phrase (H2 D2): the time chip,
/// the day chip joining it when the field is set — one mono slot,
/// empty string = absent (the due-phrase pattern). HF4 (US-5/S3, R-6):
/// an off-schedule week/month day marks the slot instead of the
/// anchor chips — the row's off-day state is display data the card
/// shows verbatim; daily rows (and set-free rows) are unchanged.
#[must_use]
pub fn habit_scheduled_phrase(
    chip: Option<chrono::NaiveTime>,
    day: Option<taskboard_domain::AnchorDay>,
    off_schedule: bool,
) -> String {
    if off_schedule {
        return String::from("off today");
    }
    match (chip, day) {
        (None, None) => String::new(),
        (Some(time), None) => habit_time_phrase(time),
        (None, Some(day)) => habit_day_phrase(day),
        (Some(time), Some(day)) => format!("{} {}", habit_time_phrase(time), habit_day_phrase(day)),
    }
}

/// The shared open-entry task (the card badge's visibility input):
/// one derivation with [`tracking_chip`].
#[must_use]
pub fn tracking_open_task(state: &AppState) -> Option<TaskId> {
    tracking_chip(state).and_then(|chip| match chip.subject {
        RowSubject::Task(task) => Some(task),
        RowSubject::Habit(_) => None,
    })
}

/// The open entry's elapsed phrase (D-T17): minute buckets, past
/// direction, over [`duration_bucket`] — `0m` for the sub-minute
/// `Now` bucket (an honest zero, not a countdown-style "now").
#[must_use]
pub fn open_elapsed_phrase(start: DateTime<Utc>, now: DateTime<Utc>) -> String {
    match duration_bucket(now - start) {
        DurationBucket::Now => "0m".to_owned(),
        DurationBucket::Minutes(n) => format!("{n}m"),
        DurationBucket::Hours(n) => format!("{n}h"),
        DurationBucket::Days(n) => format!("{n}d"),
    }
}

// -- the concentration overlay (#496): pure derivations ---------------

/// The switcher row: the task and its live title. The id is the
/// dispatch datum (`track_target`); the title is the card's live
/// title (the switcher targets *now*, unlike the chip's snapshot).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusSwitcherRow {
    pub task: TaskId,
    pub title: String,
}

/// The switcher pool's bound (#496, D-F10): nine rows — the palette's
/// row-cap idiom; a focus target is picked, not scrolled.
pub const FOCUS_SWITCHER_CAP: usize = 9;

/// The overlay's switcher pool: live, not-done tasks in board reading
/// order (board-id ascending → stack `order`/id → task `order`/id —
/// the deterministic walk; not the today window's pool, a focus
/// target may not be scheduled today), bounded to
/// [`FOCUS_SWITCHER_CAP`]. Pure over the published state.
#[must_use]
pub fn focus_switcher_rows(state: &AppState) -> Vec<FocusSwitcherRow> {
    let mut rows = Vec::new();
    'boards: for board in live_boards(state) {
        let mut stacks: Vec<&Stack> = state
            .stacks
            .values()
            .filter(|s| s.board == board.id && !s.deleted && !s.archived)
            .collect();
        stacks.sort_by_key(|s| (s.order, s.id));
        for stack in stacks {
            for task in state.tasks_in_stack(stack.id) {
                if task.done.is_none() {
                    rows.push(FocusSwitcherRow {
                        task: task.id,
                        title: task.title.clone(),
                    });
                    if rows.len() == FOCUS_SWITCHER_CAP {
                        break 'boards;
                    }
                }
            }
        }
    }
    rows
}

/// Which phase the open entry puts the session in (#496, D-F1): the
/// kind discriminator over [`AppState::newest_open`]-shaped picks —
/// the session IS the open entry; no runtime truth exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusPhase {
    /// Nothing open: the runtime is parked, the next focus is the
    /// user's act.
    Idle,
    /// A `Work` entry is open: the focus block runs.
    Focus,
    /// A `Respite` entry is open: the break runs.
    Break,
}

impl FocusPhase {
    /// The stable slint-enum mapping (the `View` precedent: Rust
    /// decides, slint displays).
    #[must_use]
    pub const fn from_entry(entry: Option<&TimeEntry>) -> Self {
        match entry {
            Some(e) => match e.kind {
                TimeEntryKind::Work => Self::Focus,
                TimeEntryKind::Respite => Self::Break,
            },
            None => Self::Idle,
        }
    }
}

/// The countdown's remaining-phrase: `mm:ss`, floor-clamped at zero
/// (a skew-produced negative remaining is a presentation `00:00`,
/// never a negative lie — the D-T17 clamp's countdown direction).
#[must_use]
pub fn focus_remaining_phrase(deadline: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let total_secs = (deadline - now).max(TimeDelta::zero()).num_seconds();
    format!("{:02}:{:02}", total_secs / 60, total_secs % 60)
}

/// The overlay's one-frame derivation (D-F11): phase, remaining time,
/// and the current task's title snapshot — all from the published
/// state, the injected timings, and the render-time `now` the push
/// pass carries. Pure; the slint tree computes nothing (the
/// dumb-client line).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusOverlay {
    pub phase: FocusPhase,
    /// Whether the open break is the cycle's long break (issue #600).
    /// Inference-only: the walk over published entry history cannot
    /// see the runtime's owned long-break decision, so after an
    /// externally-aborted long break this flag (and the countdown
    /// with it) can disagree with the runtime until the next boundary
    /// — recorded leniency (R-1); always `false` while a focus block
    /// runs or the mode is idle.
    pub long_break: bool,
    /// The countdown text: `mm:ss` to the phase deadline while a
    /// phase runs, empty while idle.
    pub remaining_text: String,
    /// The open entry's title snapshot (empty while idle).
    pub task_title: String,
}

/// See [`FocusOverlay`]. `open` is the caller's newest-open pick. The
/// deadline is derived through the same domain walk the runtime uses
/// (issue #600, D-FF11): an open break at the cadence arms the long
/// length, everything else keeps the landed lengths.
#[must_use]
pub fn focus_overlay(state: &AppState, timing: &FocusTiming, now: DateTime<Utc>) -> FocusOverlay {
    let open = state.tracking.newest_open();
    let phase = FocusPhase::from_entry(open);
    match open {
        Some(entry) => {
            let long_break = match entry.kind {
                TimeEntryKind::Work => false,
                TimeEntryKind::Respite => {
                    focus_break_is_long(&state.tracking.entries, entry, timing, None)
                }
            };
            let block = match entry.kind {
                TimeEntryKind::Work => timing.work(),
                TimeEntryKind::Respite => {
                    if long_break {
                        timing.long_break()
                    } else {
                        timing.respite()
                    }
                }
            };
            let deadline = entry.start + block;
            FocusOverlay {
                phase,
                long_break,
                remaining_text: focus_remaining_phrase(deadline, now),
                task_title: entry.task_title.clone(),
            }
        }
        None => FocusOverlay {
            phase,
            long_break: false,
            remaining_text: String::new(),
            task_title: String::new(),
        },
    }
}

/// The kiosk gate (D-T16): the gate empties the ACTION, never the
/// display — the appliance shows what is being worked on, with no
/// tracking commands (tracking is a desktop/REPL surface).
#[must_use]
pub const fn tracking_chip_action_visible(kiosk: bool) -> bool {
    !kiosk
}

/// The card badge's visibility (D-T16): the card's task holds the
/// shared open-entry pick.
#[must_use]
pub fn tracking_badge_visible(open_task: Option<TaskId>, card_task: TaskId) -> bool {
    open_task == Some(card_task)
}

/// The pause badge's typed posture (the time-storage round's C4-4,
/// D22): the span's position against `now` — the badge vocabulary's
/// single input. UI-local presentation type (the [`RecurBadge`]
/// precedent); the domain's containment law is the one authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseBadgePosture {
    /// Nothing stands: an unpaused row, a lapsed span (`now >=
    /// until`), or a legacy date-only row — the badge (when the
    /// paused bit renders one) carries NO since half.
    None,
    /// The span contains `now` (the containment read) — the active
    /// posture; the badge's since half renders this instant's local
    /// date (ruled Q2-A).
    Active {
        /// The span's start instant (the "since" half).
        since: DateTime<Utc>,
    },
    /// `now < span.from` — the scheduled posture: the commitment
    /// renders before it fires (R-8) while nothing is excused yet
    /// (the containment read; no sweep).
    Scheduled {
        /// The span's start instant (the "pauses-from" half).
        from: DateTime<Utc>,
    },
}

/// The span-generic posture read (the time-storage round's C4-4): the
/// D18 containment predicate's posture projection — the habit rows
/// and the recur chip share this ONE read (`habit.rs:628`'s law: the
/// half-open span contains `t`).
#[must_use]
pub fn pause_span_posture(
    span: Option<&taskboard_domain::habit::PauseSpan>,
    now: DateTime<Utc>,
) -> PauseBadgePosture {
    let Some(span) = span else {
        return PauseBadgePosture::None;
    };
    if span.from <= now && now < span.until {
        PauseBadgePosture::Active { since: span.from }
    } else if now < span.from {
        PauseBadgePosture::Scheduled { from: span.from }
    } else {
        PauseBadgePosture::None
    }
}

/// The habit row's posture (the time-storage round's C4-4): the
/// span-bearing rows read the landed containment predicate through
/// [`pause_span_posture`]; a legacy date-only row (span `None`,
/// through-date present — every pre-span row) answers
/// [`PauseBadgePosture::None`] — the badge's vocabulary is span-shaped
/// and the legacy badge rides today's date law verbatim (a legacy row
/// must NOT grow a fabricated since half).
#[must_use]
pub fn pause_badge_posture(
    habit: &taskboard_domain::Habit,
    now: DateTime<Utc>,
) -> PauseBadgePosture {
    pause_span_posture(habit.pause_span.as_ref(), now)
}

/// The pause badge's phrase vocabulary (the time-storage round's
/// C4-4; ruled Q2-A/R-8): the posture's verb over the derived
/// through-date. One home — the habit badge and the recur chip glue
/// it, never re-spell. Total on every input (the UX plan's escape
/// column); the wording is judged at the stage-3 walkthrough, never
/// asserted.
#[must_use]
pub fn pause_badge_phrase(
    posture: &PauseBadgePosture,
    through: Option<chrono::NaiveDate>,
    tz: &impl TimeZone,
) -> String {
    // The None posture is the LEGACY row's vocabulary (the time-
    // storage round's C4-4): today's byte-identical chrome — "paused
    // through {d}" with no separator (the "·" glue belongs to the
    // since/scheduled halves' ruled wording only).
    if *posture == PauseBadgePosture::None {
        return through.map_or_else(|| "paused".to_owned(), |d| format!("paused through {d}"));
    }
    let through_half = through.map_or_else(String::new, |d| format!(" \u{b7} through {d}"));
    match posture {
        PauseBadgePosture::Active { since } => format!(
            "paused since {}{through_half}",
            tz.from_utc_datetime(&since.naive_utc()).date_naive()
        ),
        PauseBadgePosture::Scheduled { from } => format!(
            "pauses {}{through_half}",
            tz.from_utc_datetime(&from.naive_utc()).date_naive()
        ),
        PauseBadgePosture::None => unreachable!("handled above"),
    }
}

/// The STARTS field's staged outcome (the C4-3 parse's typed result):
/// today's default or the staged date. `None` from
/// [`parse_pause_start_text`] is the typed refusal's input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseStartStaging {
    /// The field stayed empty: today's default (the `None` draft).
    Today,
    /// The field parses: this start stages.
    Staged(chrono::NaiveDate),
}

/// The STARTS mirror's commit-time parse (the time-storage round's
/// C4-3): strict `%Y-%m-%d`, an empty field plans today, an
/// unparseable start answers `None` (the typed refusal's input). One
/// home — both pause-commit seams call it; the refusal handling (the
/// notice, the held-open editor) is the seam's.
#[must_use]
pub fn parse_pause_start_text(text: &str) -> Option<PauseStartStaging> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        Some(PauseStartStaging::Today)
    } else {
        chrono::NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
            .ok()
            .map(PauseStartStaging::Staged)
    }
}

/// The pause-start draft gate's decision (the time-storage round's
/// C4-3 + the engine's D-e5 unchanged-start exception, `validate_pause`'s
/// `stored_from_matches` law — the picker's gate must agree with the
/// engine it preempts): today and the future stage freely; a past date
/// is legal ONLY as the stored span's own from-date (the aged-start
/// extension — the seeded field of a standing pause), any other past
/// date backdates and refuses.
#[must_use]
pub fn pause_start_draft_legal(
    staged: Option<chrono::NaiveDate>,
    stored_from_date: Option<chrono::NaiveDate>,
    today: chrono::NaiveDate,
) -> bool {
    match staged {
        None => true,
        Some(start) if start >= today => true,
        Some(start) => stored_from_date == Some(start),
    }
}

/// The pause THROUGH-date draft gate's decision (#1973 — the habit
/// twin's US-2/S2 posture, mirrored onto the series picker): today and
/// the future are legal, any past through-date refuses. The gate
/// mirrors the engine's span law at the draft: for every start the
/// START gate lets through (`from >= today`), a `through < today`
/// mints `until <= from` — the engine's `InvalidPauseSpan` — into a
/// fire-and-forget command lane where that refusal is never seen.
/// Equality is legal on both sides (a through-date of today still
/// covers today). The strictness is unconditional — no stored-span
/// argument exists: a standing pause's aged start with a typed
/// through-date between the stored from and today would carry a
/// positive span (the engine would accept it), yet it covers nothing
/// forward and reads as a stale badge — the picker's refusal of it is
/// the habit twin's landed posture, and the engine stays the
/// authority across a rollover and for the CLI (whose pause verbs
/// have no such gate).
#[must_use]
pub fn pause_through_draft_legal(through: chrono::NaiveDate, today: chrono::NaiveDate) -> bool {
    through >= today
}

/// The recurring badge's typed parts (DR-6/4, D-S7): the domain's
/// next-occurrence law, displayed. `next: None` renders the
/// pattern-only badge (the series' last head — the `Until` bound
/// excludes the next member); `stale` is the overdue-recurring display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecurBadge {
    /// The next advertised member; `None` past the `Until` bound.
    pub next: Option<chrono::NaiveDate>,
    /// The head's reference date is before today's window-date.
    pub stale: bool,
    /// The pattern, the label glue's input.
    pub pattern: taskboard_domain::RecurPattern,
    /// The pause field's truth (issue #506): while `today <=
    /// paused_until` the covered members do not exist, so the label
    /// renders the paused chip instead of a next-member phrase.
    pub paused_until: Option<chrono::NaiveDate>,
    /// The rule's stored pause span (the time-storage round's C4-4):
    /// the chip's gate re-keys from the date comparison to the span's
    /// containment; `None` keeps the legacy date law verbatim.
    pub pause_span: Option<taskboard_domain::habit::PauseSpan>,
}

/// The recurring badge's pure decision (D-S7): `None` (hidden) unless
/// the task carries a rule **and** is open — done heads are closed
/// occurrences (the successor carries the series forward and gets its
/// own badge). The body is the domain's `next_occurrence` + the rule
/// echo — no UI-held recurrence state; derived per frame from the
/// published state. `Count` is never surfaced here (engine-evaluated
/// history; the badge shows schedule truth, not quota state).
#[must_use]
pub fn recur_badge(
    task: &Task,
    day: taskboard_domain::days::DayCalendar,
    now: DateTime<Utc>,
) -> Option<RecurBadge> {
    let rule = task.recur.as_ref()?;
    if !task.is_open() {
        return None;
    }
    let next = taskboard_domain::next_occurrence(rule, task, day, now);
    Some(RecurBadge {
        next: next.date,
        stale: next.stale,
        pattern: rule.pattern.clone(),
        paused_until: rule.paused_until,
        pause_span: rule.pause_span.as_deref().cloned(),
    })
}

/// The recur editor's seeding law (round-7 D-7.1, plan D-D1): a
/// ruled task's draft mirrors its rule; a rule-less task's draft
/// derives its bare-flag defaults from the **anchor** — the weekly
/// pre-check is the anchor's weekday and the monthly pre-fill the
/// anchor's day number (never "today": the anchor chain
/// `scheduled → duedate → window-today` is the caller's input here,
/// so a mid-window render and a rule's own anchor agree by
/// construction). Every field the rule does not express keeps the
/// family default (`RecurEditorState::fresh`).
#[must_use]
pub(crate) fn seed_recur_editor(
    rule: Option<&taskboard_domain::RecurRule>,
    anchor: chrono::NaiveDate,
) -> crate::level_state::RecurEditorState {
    use crate::level_state::{MonthlyMode, RecurBoundKind, RecurEditorState, RecurPatternKind};
    use taskboard_domain::{MonthlyAnchor, RecurBound, RecurPattern};

    let mut draft = RecurEditorState::fresh();
    let Some(rule) = rule else {
        // The anchor-seeded defaults: the assembly law's bare-flag
        // derivations made visible before the first mint.
        let slot = usize::try_from(anchor.weekday().num_days_from_monday())
            .expect("a weekday index is a small usize");
        draft.weekdays = [false; 7];
        draft.weekdays[slot] = true;
        draft.monthly_day = anchor.day().to_string();
        return draft;
    };
    match &rule.pattern {
        RecurPattern::Daily { every } => {
            draft.pattern = RecurPatternKind::Daily;
            draft.every_days = every.get().to_string();
        }
        RecurPattern::Weekly { interval, on } => {
            draft.pattern = RecurPatternKind::Weekly;
            draft.weekly_interval = interval.get().to_string();
            for (slot, checked) in draft.weekdays.iter_mut().enumerate() {
                *checked = on.contains(weekday_of_slot(slot));
            }
        }
        RecurPattern::Monthly { on } => {
            draft.pattern = RecurPatternKind::Monthly;
            match on {
                MonthlyAnchor::OnDay(day) => {
                    draft.monthly_mode = MonthlyMode::OnDay;
                    draft.monthly_day = day.get().to_string();
                }
                MonthlyAnchor::NthWeekday(nth, weekday) => {
                    draft.monthly_mode = MonthlyMode::NthWeekday;
                    draft.monthly_nth = nth.text_form();
                    draft.monthly_nth_weekday = *weekday;
                }
            }
        }
    }
    match rule.bound {
        RecurBound::None => draft.bound = RecurBoundKind::Never,
        RecurBound::Until(until) => {
            draft.bound = RecurBoundKind::Until;
            draft.until_text = until.to_string();
        }
        RecurBound::Count(count) => {
            draft.bound = RecurBoundKind::Count;
            draft.count = count.get().to_string();
        }
    }
    draft
}

/// Which draft field failed the mint (round-7 D-7.1, plan D-D3): the
/// hint row's typed payload — tests assert the pair, never hint text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DraftField {
    EveryDays,
    WeeklyInterval,
    Weekdays,
    MonthlyDay,
    MonthlyNth,
    Until,
    Count,
}

/// The invalid's flavour: the recur mints' typed errors, plus the
/// Until field's own (the date grammar's errors are `DueParseError`,
/// not `InvalidRecur` — the union keeps the hint honest).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DraftInvalid {
    Recur(taskboard_domain::InvalidRecur),
    BadDate,
}

/// The draft's parse funnel (plan D-D3): every field re-mints from
/// the raw text — the buffer is the single truth, nothing minted is
/// cached. The first invalid field in declaration order (pattern
/// fields per the active arm, then the bound's) names the refusal;
/// `Ok` carries the collapsed draft for
/// [`taskboard_domain::assemble_rule`].
pub(crate) fn parse_recur_draft(
    draft: &crate::level_state::RecurEditorState,
    now: DateTime<Utc>,
    day: taskboard_domain::days::DayCalendar,
) -> Result<
    (taskboard_domain::DraftPattern, taskboard_domain::DraftBound),
    Option<(DraftField, DraftInvalid)>,
> {
    use crate::level_state::{MonthlyMode, RecurBoundKind, RecurPatternKind};
    use taskboard_domain::{DraftBound, DraftPattern, InvalidRecur};

    let recur_err = |field: DraftField, e: InvalidRecur| Some((field, DraftInvalid::Recur(e)));
    let pattern = match draft.pattern {
        RecurPatternKind::Daily => DraftPattern::Daily {
            every: taskboard_domain::EveryDays::parse_text_form(draft.every_days.trim())
                .map_err(|e| recur_err(DraftField::EveryDays, e))?,
        },
        RecurPatternKind::Weekly => DraftPattern::Weekly {
            interval: taskboard_domain::EveryWeeks::parse_text_form(draft.weekly_interval.trim())
                .map_err(|e| recur_err(DraftField::WeeklyInterval, e))?,
            on: {
                let checked = draft
                    .weekdays
                    .iter()
                    .enumerate()
                    .filter(|(_, checked)| **checked)
                    .map(|(slot, _)| weekday_of_slot(slot));
                Some(
                    taskboard_domain::WeekdaySet::new(checked)
                        .map_err(|e| recur_err(DraftField::Weekdays, e))?,
                )
            },
        },
        RecurPatternKind::Monthly => DraftPattern::Monthly {
            on: Some(match draft.monthly_mode {
                MonthlyMode::OnDay => taskboard_domain::MonthlyAnchor::OnDay(
                    taskboard_domain::DayOfMonth::parse_text_form(draft.monthly_day.trim())
                        .map_err(|e| recur_err(DraftField::MonthlyDay, e))?,
                ),
                MonthlyMode::NthWeekday => taskboard_domain::MonthlyAnchor::NthWeekday(
                    taskboard_domain::NthWeek::parse_text_form(draft.monthly_nth.trim())
                        .map_err(|e| recur_err(DraftField::MonthlyNth, e))?,
                    draft.monthly_nth_weekday,
                ),
            }),
        },
    };
    let bound = match draft.bound {
        RecurBoundKind::Never => DraftBound::None,
        RecurBoundKind::Until => {
            match crate::due_edit::parse(draft.until_text.trim(), now, &day.offset) {
                // Empty (no entry) refuses like junk: Until must name a
                // date (plan D-D3's table).
                Ok(Some(instant)) => DraftBound::Until(day.calendar_date(instant)),
                Ok(None) | Err(crate::due_edit::DueParseError) => {
                    return Err(Some((DraftField::Until, DraftInvalid::BadDate)));
                }
            }
        }
        RecurBoundKind::Count => DraftBound::Count(
            taskboard_domain::OccurrenceCount::parse_text_form(draft.count.trim())
                .map_err(|e| recur_err(DraftField::Count, e))?,
        ),
    };
    Ok((pattern, bound))
}

/// The hint row's validity fold: `Ok(())` when the whole draft mints;
/// the first invalid `(field, invalid)` pair otherwise (never hint
/// text — the strings live at the render seam).
pub(crate) fn recur_field_validity(
    draft: &crate::level_state::RecurEditorState,
    now: DateTime<Utc>,
    day: taskboard_domain::days::DayCalendar,
) -> Result<(), Option<(DraftField, DraftInvalid)>> {
    parse_recur_draft(draft, now, day).map(|_| ())
}

/// The editor's echo/commit assembly (plan D-C1): the draft minted
/// through the shared domain law — the same function the CLI verb
/// uses, so GUI and CLI cannot drift. `head` must be open (the
/// assembly precondition; the opener and the commit seam re-check).
pub(crate) fn assemble_recur_draft(
    draft: &crate::level_state::RecurEditorState,
    head: &Task,
    day: taskboard_domain::days::DayCalendar,
    now: DateTime<Utc>,
) -> Result<taskboard_domain::RecurRule, Option<(DraftField, DraftInvalid)>> {
    let (pattern, bound) = parse_recur_draft(draft, now, day)?;
    Ok(taskboard_domain::assemble_rule(
        head, pattern, bound, day, now,
    ))
}

/// The task-detail affordances' mount flag (round-7 D-7.1, plan
/// D-A1): both the add and the edit affordance ride it — kiosk
/// renders rows, never actions (D-T16); a done subject hides them
/// (the assembly precondition made visible: the CLI's `TaskDone`
/// refusal, structural at the mount).
#[must_use]
pub fn series_edit_visible(task: &Task) -> bool {
    task.is_open()
}

/// The recur row's action ENABLEMENT (UX R-1 D-2, remediated 2026-11-15
/// — the T-7 visible-gating grammar, #790): the pause/edit/convert
/// affordances render disabled on kiosk (the display half — pattern
/// echo + paused chip — stays), never unmounted; the pause-confirm
/// strip stays unmountable from a disabled trigger. The old mount-gate
/// posture (`!kiosk && is_open`) is superseded.
#[must_use]
pub const fn series_edit_enabled(kiosk: bool) -> bool {
    !kiosk
}

/// One field's validity flavour for the pushed marks (plan D-D3's
/// "invalid while active" column): an inactive field is neutral; an
/// active one parses its own parser independently — a field's mark
/// never depends on another's error. Slint-free — the adapter maps to
/// the widget enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldFlavour {
    Neutral,
    Valid,
    Invalid,
}

/// The per-field flavours in [`DraftField`] declaration order
/// (`EveryDays`, `WeeklyInterval`, `Weekdays`, `MonthlyDay`, `MonthlyNth`,
/// Until, Count).
pub(crate) fn recur_field_flavours(
    draft: &crate::level_state::RecurEditorState,
    now: DateTime<Utc>,
    day: taskboard_domain::days::DayCalendar,
) -> [FieldFlavour; 7] {
    use crate::level_state::{MonthlyMode, RecurBoundKind, RecurPatternKind};

    let flavour = |parsed: bool| {
        if parsed {
            FieldFlavour::Valid
        } else {
            FieldFlavour::Invalid
        }
    };
    [
        match draft.pattern {
            RecurPatternKind::Daily => flavour(
                taskboard_domain::EveryDays::parse_text_form(draft.every_days.trim()).is_ok(),
            ),
            _ => FieldFlavour::Neutral,
        },
        match draft.pattern {
            RecurPatternKind::Weekly => flavour(
                taskboard_domain::EveryWeeks::parse_text_form(draft.weekly_interval.trim()).is_ok(),
            ),
            _ => FieldFlavour::Neutral,
        },
        match draft.pattern {
            RecurPatternKind::Weekly => flavour(draft.weekdays.iter().any(|checked| *checked)),
            _ => FieldFlavour::Neutral,
        },
        match (draft.pattern, draft.monthly_mode) {
            (RecurPatternKind::Monthly, MonthlyMode::OnDay) => flavour(
                taskboard_domain::DayOfMonth::parse_text_form(draft.monthly_day.trim()).is_ok(),
            ),
            _ => FieldFlavour::Neutral,
        },
        match (draft.pattern, draft.monthly_mode) {
            (RecurPatternKind::Monthly, MonthlyMode::NthWeekday) => flavour(
                taskboard_domain::NthWeek::parse_text_form(draft.monthly_nth.trim()).is_ok(),
            ),
            _ => FieldFlavour::Neutral,
        },
        match draft.bound {
            RecurBoundKind::Until => flavour(matches!(
                crate::due_edit::parse(draft.until_text.trim(), now, &day.offset),
                Ok(Some(_))
            )),
            _ => FieldFlavour::Neutral,
        },
        match draft.bound {
            RecurBoundKind::Count => flavour(
                taskboard_domain::OccurrenceCount::parse_text_form(draft.count.trim()).is_ok(),
            ),
            _ => FieldFlavour::Neutral,
        },
    ]
}

/// The invalid-field hint's copy (UX text — never asserted): names the
/// field and the typed refusal.
pub(crate) fn recur_field_hint(field: DraftField, invalid: &DraftInvalid) -> String {
    let name = match field {
        DraftField::EveryDays => "the day interval",
        DraftField::WeeklyInterval => "the week interval",
        DraftField::Weekdays => "the weekdays",
        DraftField::MonthlyDay => "the day of month",
        DraftField::MonthlyNth => "the Nth weekday position",
        DraftField::Until => "the until date",
        DraftField::Count => "the occurrence count",
    };
    match invalid {
        DraftInvalid::BadDate => {
            format!("{name} needs a date: 2026-12-31 or +Nd (days).")
        }
        DraftInvalid::Recur(e) => format!("{name}: {e}"),
    }
}

/// The weekday at `weekdays` slot `index` (the Mon..Sun canonical
/// order — `WeekdaySet`'s storage convention).
pub(crate) fn weekday_of_slot(index: usize) -> chrono::Weekday {
    use chrono::Weekday;
    match index {
        0 => Weekday::Mon,
        1 => Weekday::Tue,
        2 => Weekday::Wed,
        3 => Weekday::Thu,
        4 => Weekday::Fri,
        5 => Weekday::Sat,
        _ => Weekday::Sun,
    }
}

/// The chip's standing gate (the time-storage round's C4-4): a
/// span-bearing rule stands while `now < span.until` (active
/// containment or the scheduled posture — a lapsed span is inert); a
/// legacy date-only rule keeps today's `today <= paused_until`
/// comparison verbatim (the fallback law).
#[must_use]
pub fn recur_pause_standing(
    badge: &RecurBadge,
    now: DateTime<Utc>,
    today: chrono::NaiveDate,
) -> bool {
    match badge.pause_span.as_ref() {
        Some(span) => now < span.until,
        None => badge.paused_until.is_some_and(|pause| today <= pause),
    }
}

/// The badge's label glue: the pattern's canonical text form plus a
/// day-granularity next phrase over the [`duration_bucket`] day bucket
/// of `next - today` (never a wall-clock delta — day granularity keeps
/// the label diff-stable within a window, so mid-day re-pushes write
/// identical labels). A past roll target clamps to `Now` ("today" —
/// the stale tone carries the overdue-recurring display);
/// `next: None` renders the pattern-only badge. The string is UX copy:
/// tests assert non-empty and deterministic, never the wording.
/// The paused chip (issue #506 + the time-storage round's C4-4): a
/// standing pause re-keys to the span — the active posture renders
/// the ruled since half (Q2-A), a scheduled span its own commitment
/// (R-8), a legacy date-only pause today's phrase with no since half.
#[must_use]
pub fn recur_badge_label(
    badge: &RecurBadge,
    today: chrono::NaiveDate,
    now: DateTime<Utc>,
    tz: &impl TimeZone,
) -> String {
    let pattern = badge.pattern.text_form();
    if let Some(span) = badge.pause_span.as_ref() {
        if now < span.until {
            let posture = pause_span_posture(Some(span), now);
            return format!(
                "{pattern} \u{b7} {}",
                pause_badge_phrase(&posture, badge.paused_until, tz)
            );
        }
    } else if let Some(pause) = badge.paused_until.filter(|pause| today <= *pause) {
        return format!("{pattern} \u{b7} paused through {pause}");
    }
    let phrase = badge.next.map(|next| {
        match duration_bucket(next.signed_duration_since(today)) {
            // A past roll target clamps into `Now` (the stale tone
            // carries the overdue display); the sub-day buckets cannot
            // arise (both sides are midnight dates) but share the arm.
            DurationBucket::Now | DurationBucket::Minutes(_) | DurationBucket::Hours(_) => {
                "today".to_owned()
            }
            DurationBucket::Days(1) => "tomorrow".to_owned(),
            DurationBucket::Days(n) => format!("in {n}d"),
        }
    });
    match phrase {
        Some(phrase) => format!("{} \u{b7} {phrase}", badge.pattern.text_form()),
        None => badge.pattern.text_form(),
    }
}

/// The task-detail button's verb (D-T16): `Stop` when the subject
/// holds the open entry, `Start` otherwise. No done-gate — the
/// engine's R-8 ruling ("a completed task is trackable") owns it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackDetail {
    Start,
    Stop,
}

/// The detail button's pure decision: `None` with no subject, else the
/// verb over the shared open-entry pick.
#[must_use]
pub fn detail_tracking_verb(state: &AppState, subject: Option<TaskId>) -> Option<TrackDetail> {
    let subject = subject?;
    let holding = tracking_open_task(state) == Some(subject);
    Some(if holding {
        TrackDetail::Stop
    } else {
        TrackDetail::Start
    })
}

/// The task-view summary row's numeric reduction (r4 D17): the task's
/// total tracked time at **second precision** — the parts ARE the
/// precision contract, so the phrase glue needs no text pins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TrackedTotal {
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
}

/// The task's tracked-time total (r4 D17): Σ over the engine's
/// `TimeEntry`s for `subject`, each [`taskboard_domain::TimeEntry::duration`]
/// as of `now` — a **closed** entry contributes its span, an **open**
/// one its elapsed-to-now (the running timer's accrual; D17's "incl.
/// a running entry's elapsed"). `duration`'s zero-clamp keeps inverted
/// skew spans out; `now` is data, nothing ticks. Pure, no UI types.
#[must_use]
pub fn tracked_total(state: &AppState, subject: TaskId, now: DateTime<Utc>) -> TrackedTotal {
    let total_seconds: i64 = state
        .tracking
        .entries
        .values()
        // The D-11 ruling (DR-5): respite counts against the work
        // streak, never toward it — the summary is Work-only (the
        // `work_in_window` semantics at lifetime scope).
        .filter(|entry| {
            entry.task == subject && entry.kind == taskboard_domain::TimeEntryKind::Work
        })
        .map(|entry| entry.duration(now).num_seconds())
        .sum();
    let total_seconds = u64::try_from(total_seconds.max(0)).unwrap_or(u64::MAX);
    TrackedTotal {
        hours: u32::try_from(total_seconds / 3600).unwrap_or(u32::MAX),
        minutes: u32::try_from((total_seconds % 3600) / 60).unwrap_or(u32::MAX),
        seconds: u32::try_from(total_seconds % 60).unwrap_or(u32::MAX),
    }
}

/// The summary's glue (r4 D17): zero-leading segments drop (hours,
/// then minutes); seconds always render — "1h 23m 45s", "2m 5s", and
/// the all-zero canonical "0s". Deterministic and diff-stable within
/// a second; UX copy — tests assert structure, never wording.
#[must_use]
pub fn tracked_total_phrase(total: &TrackedTotal) -> String {
    let mut segments = Vec::new();
    if total.hours > 0 {
        segments.push(format!("{}h", total.hours));
    }
    if total.hours > 0 || total.minutes > 0 {
        segments.push(format!("{}m", total.minutes));
    }
    segments.push(format!("{}s", total.seconds));
    segments.join(" ")
}

// ---- The tracking surfaces (r4 chunk 10, D35–D37) -----------------------

/// The running row's end-cell copy constant (D-TS3): an open entry has
/// no end to render — the cell names the state. UX copy; tests assert
/// structural facts, never this wording.
pub const TRACK_RUNNING_END: &str = "running";

/// The midnight-crossing end's mark (D-TS3): rendered after the end
/// time when the end's local date differs from the start's.
pub const TRACK_END_PLUS_DAY: &str = "+1d";

/// The entries form's date hint (D-TS4's field decorations; the times
/// reuse [`crate::due_edit::TIME_SYNTAX_HINT`]).
pub const TRACK_DATE_HINT: &str = "YYYY-MM-DD";

/// One entries-overlay row (D-TS3): the display parts plus the entry
/// id (the row model in the markup mirrors these; the id travels only
/// through the `IdTables` index seam, never the markup).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackEntryRow {
    /// The entry (row-activate → edit; delete arms against it).
    pub id: TimeEntryId,
    /// The start's local `YYYY-MM-DD`.
    pub date: String,
    /// The start's local `HH:MM`.
    pub start: String,
    /// The end's local `HH:MM`; the running constant while open.
    pub end: String,
    /// The end's local date differs from the start's (the `+1d` mark
    /// predicate; never set while running).
    pub end_other_day: bool,
    /// The row's spent phrase — [`TimeEntry::duration`] at `now` through
    /// [`tracked_total_phrase`] (F16's seconds-finest precision, one
    /// phrase vocabulary).
    pub spent: String,
    /// `end.is_none()` — the running mark bit (the status dot).
    pub running: bool,
    /// `end.is_some()` — the closed-row reopen affordance bit (the
    /// time-storage round's C4-2): exactly the population the engine's
    /// reopen accepts, derived from the row's stored state — never a
    /// callback, a projection push only (the dumb-client law).
    pub reopenable: bool,
}

/// The subject's entry rows in display order (D-TS3): **newest-first**,
/// `(start, id)` descending — the UI's convention (the chip's open
/// list, notifications), recorded here, not inherited from the CLI's
/// file-format order. Every entry of the subject renders (respite rows
/// included — history renders honestly); the overlay's header total is
/// the caller's [`tracked_total`] verbatim (Work-only — reconciliation
/// by construction).
#[must_use]
pub fn track_entry_rows(
    state: &AppState,
    subject: TaskId,
    now: DateTime<Utc>,
    tz: &impl TimeZone,
) -> Vec<TrackEntryRow> {
    let mut rows: Vec<(&TimeEntry, TrackEntryRow)> = state
        .tracking
        .entries
        .values()
        .filter(|entry| entry.task == subject)
        .map(|entry| {
            let start_local = tz.from_utc_datetime(&entry.start.naive_utc());
            let row = TrackEntryRow {
                id: entry.id,
                date: start_local.date_naive().format("%Y-%m-%d").to_string(),
                start: start_local.time().format("%H:%M").to_string(),
                end: match entry.end {
                    None => TRACK_RUNNING_END.to_owned(),
                    Some(end) => tz
                        .from_utc_datetime(&end.naive_utc())
                        .time()
                        .format("%H:%M")
                        .to_string(),
                },
                end_other_day: match entry.end {
                    None => false,
                    Some(end) => {
                        tz.from_utc_datetime(&end.naive_utc()).date_naive()
                            != start_local.date_naive()
                    }
                },
                spent: tracked_total_phrase(&part_total(entry.duration(now))),
                running: entry.is_open(),
                reopenable: !entry.is_open(),
            };
            (entry, row)
        })
        .collect();
    rows.sort_by_key(|(entry, _)| std::cmp::Reverse((entry.start, entry.id)));
    rows.into_iter().map(|(_, row)| row).collect()
}

/// `TrackedTotal` over a raw duration (the row phrase's glue — the
/// same second-finest parts [`tracked_total`] assembles, sourced from
/// a duration instead of the state).
#[must_use]
pub fn part_total(duration: TimeDelta) -> TrackedTotal {
    let seconds = u64::try_from(duration.num_seconds().max(0)).unwrap_or(u64::MAX);
    TrackedTotal {
        hours: u32::try_from(seconds / 3600).unwrap_or(u32::MAX),
        minutes: u32::try_from((seconds % 3600) / 60).unwrap_or(u32::MAX),
        seconds: u32::try_from(seconds % 60).unwrap_or(u32::MAX),
    }
}

/// Which form field a rejection lands on (D-TS4's mapping table). The
/// pair's rejection (`end <= start`) lands on the **end** field — the
/// later boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackField {
    Date,
    Start,
    End,
}

/// The form's parsed draft (D-TS4): the committed instants, local
/// wall-clocks resolved to store-UTC through the injected zone. An
/// `end: None` rides only an **edit** commit (the mask's keep-open);
/// an **add** commit always carries a closed span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackEntryDraft {
    pub start: DateTime<Utc>,
    /// `None` = the end field stayed empty (edit only: `end: None` in
    /// the adjust mask — the entry stays open, well-defined).
    pub end: Option<DateTime<Utc>>,
}

/// The form's live parse (D-TS4's validity table): per-field tri-state
/// validity (the due editor's shape), the field a pair rejection
/// landed on, and the commit-ready draft (`None` = commit refused).
/// Total on arbitrary input; DST gap/overlap wall-clocks refuse (the
/// due editor's `.single()` rule — a guessed instant is worse than a
/// re-aimed one).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrackFormParse {
    pub date_valid: Option<bool>,
    pub start_valid: Option<bool>,
    pub end_valid: Option<bool>,
    /// The live rejection's field (the pair's rejection lands on
    /// [`TrackField::End`]); `None` = nothing rejected.
    pub rejected_by: Option<TrackField>,
    /// `Some` = the commit seam may fill `track_entry_draft`.
    pub draft: Option<TrackEntryDraft>,
}

/// Parses the tracking form (D-TS4). `allow_open_end` selects the
/// add/edit posture: `false` (add) demands a parsed end for a draft
/// (a `LogTime` span is always closed — an empty end leaves the draft
/// `None`, the field neutral until typed); `true` (edit) maps an
/// empty end onto `draft.end: None` (the mask's keep-open). The date
/// resolves empty to `today` (local). Local→UTC goes through the one
/// `resolve_local` seam (the due editor's zone rule).
#[allow(clippy::too_many_arguments)] // three fields + posture + zone; the table's inputs
#[must_use]
pub fn parse_track_form(
    date_text: &str,
    start_text: &str,
    end_text: &str,
    allow_open_end: bool,
    today: NaiveDate,
    tz: &impl TimeZone,
) -> TrackFormParse {
    let mut out = TrackFormParse::default();
    let date = date_text.trim();
    let date = if date.is_empty() {
        today
    } else if let Ok(parsed) = NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        parsed
    } else {
        out.date_valid = Some(false);
        out.rejected_by = Some(TrackField::Date);
        return out;
    };
    let resolve = |time_text: &str| -> Result<Option<DateTime<Utc>>, ()> {
        let text = time_text.trim();
        if text.is_empty() || text == "--:--" {
            return Ok(None);
        }
        match crate::due_edit::parse_time_lenient(text) {
            // A DST-refused wall-clock is a typed refusal (never a
            // guessed instant, never a neutral) — the same
            // `.single()` rule as the due editor's zone seam.
            None => Err(()),
            Some(time) => crate::due_edit::resolve_local(NaiveDateTime::new(date, time), tz)
                .map(Some)
                .map_err(|_| ()),
        }
    };
    let (start_instant, end_instant) = match (resolve(start_text), resolve(end_text)) {
        (Ok(start), Ok(end)) => (start, end),
        // An unparseable or DST-refused wall-clock is a typed entry
        // rejection — it maps to its field, the honest refusal.
        (Err(()), _) => {
            out.start_valid = Some(false);
            out.rejected_by = Some(TrackField::Start);
            return out;
        }
        (_, Err(())) => {
            out.end_valid = Some(false);
            out.rejected_by = Some(TrackField::End);
            return out;
        }
    };
    out.start_valid = start_instant.map(|_| true);
    out.end_valid = end_instant.map(|_| true);
    let Some(start) = start_instant else {
        // The seeded neutral: nothing typed yet, no draft.
        return out;
    };
    if let Some(end) = end_instant {
        // The pair's rejection lands on the later boundary; commit
        // refused.
        if end <= start {
            out.end_valid = Some(false);
            out.rejected_by = Some(TrackField::End);
            return out;
        }
        out.draft = Some(TrackEntryDraft {
            start,
            end: Some(end),
        });
    } else if allow_open_end {
        // Edit + empty end: the keep-open mask is well-defined.
        out.draft = Some(TrackEntryDraft { start, end: None });
    }
    // Add + empty end: draft stays `None` (a `LogTime` span is always
    // closed); the field reads neutral until typed.
    out
}

/// The #490 today section's per-task rows (D-TS7): Work-only per-task
/// sums over the day window (`work_in_window` — the aggregator
/// deviation recorded in the plan §5: the CLI's `track status` and the
/// summary row already define "tracked" work-only; a GUI day total
/// disagreeing with `track status` for the same window would be a bug
/// class). Canonical task order = the state map's key order (the
/// `BTreeMap`'s deterministic order — the same convention the state's
/// serialization contract names). Live tasks only — the today-section
/// pattern's `is_live` filter (a tombstoned task's surviving history
/// must not render a row, let alone an openable one). Tasks without
/// tracked work are absent — an empty day yields the empty vec (the
/// collapse's input).
#[must_use]
pub fn tracked_today_rows(
    state: &AppState,
    window: (DateTime<Utc>, DateTime<Utc>),
    now: DateTime<Utc>,
) -> Vec<(TaskId, TimeDelta)> {
    state
        .tasks
        .values()
        .filter(|task| task.is_live())
        .map(|task| {
            let total = taskboard_domain::tracking::work_in_window(
                state
                    .tracking
                    .entries
                    .values()
                    .filter(|entry| entry.task == task.id),
                window,
                now,
            );
            (task.id, total)
        })
        .filter(|(_, total)| *total > TimeDelta::zero())
        .collect()
}

/// One active timer row (D-I7): the alarm plus its walked effective
/// occurrence, carried so the push pass derives the countdown phrase
/// once per refresh. The insistence rung rides verbatim — the row
/// model projects the badge bit, the projection never defaults
/// (r4 D34 remainder #5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerRow {
    /// The alarm the cancel affordance dispatches against.
    pub alarm: taskboard_domain::AdhocAlarmId,
    /// The label snapshot, carried verbatim.
    pub label: String,
    /// The effective occurrence (snooze walk included).
    pub effective: DateTime<Utc>,
    /// The alarm's insistence rung (the escalation ladder's datum).
    pub insistence: taskboard_domain::Insistence,
}

/// One break-rule roster row (T-14, #797): the rule plus its display
/// projections, carried so the push pass derives the threshold phrase
/// once per refresh. The insistence rung rides verbatim (the
/// `TimerRow` convention — the projection never defaults).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreakRuleRow {
    /// The rule the remove affordance dispatches against.
    pub rule: taskboard_domain::BreakRuleId,
    /// The label snapshot, carried verbatim.
    pub label: String,
    /// The accumulated-work threshold (the display phrase derives
    /// from the mint's canonical text form).
    pub threshold: taskboard_domain::WorkThreshold,
    /// The rule's insistence rung (the escalation ladder's datum).
    pub insistence: taskboard_domain::Insistence,
    /// The board the rule roams with — the roster row names it (the
    /// synced `break-rules` section, #588).
    pub board: taskboard_domain::BoardId,
    /// The roaming board's title, resolved at derivation (an unknown
    /// board degrades to an empty name — the row still renders).
    pub board_title: String,
}

/// The break-rule roster rows for one board (T-14, #797): the
/// board's live rules in the CLI `breaks list` canonical
/// `(threshold, id)` order — one derivation, no second list to
/// drift. The `board` parameter scopes the BOARD-bound surfaces'
/// reads; the Today surface passes `None` since round-6 A1 D-3
/// (2026-11-24, #1301) — the today view is board-free, so its roster
/// aggregates over the LIVE boards (`live_boards`, #1343 — the same
/// law the habits fold pins: an archived/deleted board contributes
/// nothing to the board-free roster). The create form's dispatch
/// targets `first_live_board` (#1335).
#[must_use]
pub fn break_rule_rows(
    state: &AppState,
    board: Option<taskboard_domain::BoardId>,
) -> Vec<BreakRuleRow> {
    let live: std::collections::HashSet<taskboard_domain::BoardId> =
        live_boards(state).into_iter().map(|b| b.id).collect();
    let mut rows: Vec<BreakRuleRow> = state
        .reminders
        .break_rules
        .values()
        .filter(|rule| match board {
            Some(b) => rule.board == b,
            // The board-free aggregate: live boards only (#1343).
            None => live.contains(&rule.board),
        })
        .map(|rule| BreakRuleRow {
            rule: rule.id,
            label: rule.label.clone(),
            threshold: rule.threshold,
            insistence: rule.insistence,
            board: rule.board,
            board_title: state
                .boards
                .get(&rule.board)
                .map(|b| b.title.clone())
                .unwrap_or_default(),
        })
        .collect();
    rows.sort_by_key(|row| (row.threshold, row.rule));
    rows
}

/// The status-bar chip's parts (D-I6): visibility and nearest-fire
/// selection are the pure decision; the push assembles the display
/// text. `effective` may be past (an awaiting alarm is a live timer
/// whose occurrence already fired — the chip still names it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerChip {
    pub alarm: taskboard_domain::AdhocAlarmId,
    pub label: String,
    pub effective: DateTime<Utc>,
}

/// The per-row button visibility table for the notification surface
/// (D-P11): the anchor-aware repair as reviewed data, not markup
/// drift. Dismiss/Snooze are universal; task anchors add Done + Mute
/// (task-shaped) + Start Task (DR-5/4, D-T16 — the tracking verb is
/// task-shaped too); alarm anchors add Cancel (the timer's off-switch).
/// (The six-bool shape is the deliberate table — clippy's
/// state-machine suggestion would obscure the reviewed row.)
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AwaitingButtons {
    pub dismiss: bool,
    pub done: bool,
    pub snooze: bool,
    pub mute: bool,
    pub cancel: bool,
    pub track_start: bool,
}

/// The active timer rows for `now` (D-I7, D-P17): one row per live
/// alarm still counting down — walked effective occurrence future —
/// plus the tick-boundary transient (effective past but not yet
/// delivered; its countdown clamps to `"now"`). Awaiting rows
/// (delivered ∧ ¬dismissed at the effective) are the notification
/// surface's, never duplicated here. Canonical `(effective, id)`
/// order; the walk is the domain's `alarm_occurrence`, never
/// re-derived.
#[must_use]
pub fn timer_rows(state: &AppState, now: DateTime<Utc>) -> Vec<TimerRow> {
    let mut rows: Vec<TimerRow> = state
        .reminders
        .alarms
        .values()
        .filter_map(|alarm| {
            let effective = taskboard_domain::alarm_occurrence(&state.reminders, alarm.id)?;
            let counting = effective > now
                || !state
                    .reminders
                    .is_delivered(&ReminderRef::Adhoc(alarm.id), &effective);
            counting.then(|| TimerRow {
                alarm: alarm.id,
                label: alarm.label.clone(),
                effective,
                insistence: alarm.insistence,
            })
        })
        .collect();
    rows.sort_by_key(|row| (row.effective, row.alarm));
    rows
}

/// The awaiting (fired ∧ ¬dismissed) alarm-anchored row count (D-I7):
/// the notification surface's own rows filtered to Adhoc refs — one
/// derivation, no second list to drift.
#[must_use]
pub fn awaiting_alarm_count(
    state: &AppState,
    defaults: &taskboard_domain::ReminderDefaults,
    day: taskboard_domain::DayCalendar,
    now: DateTime<Utc>,
) -> usize {
    notification_rows(state, defaults, day, now)
        .iter()
        .filter(|row| matches!(row.reminder, ReminderRef::Adhoc(_)))
        .count()
}

/// The status-bar chip's pure decision (D-P5): `None` (hidden) while
/// no live alarm exists; else the nearest row by `(effective, id)`
/// over ALL live alarms — awaiting included, the surface owns its row.
#[must_use]
pub fn timer_chip(state: &AppState) -> Option<TimerChip> {
    let mut nearest: Option<(DateTime<Utc>, taskboard_domain::AdhocAlarmId)> = None;
    for alarm in state.reminders.alarms.values() {
        let Some(effective) = taskboard_domain::alarm_occurrence(&state.reminders, alarm.id) else {
            continue;
        };
        let key = (effective, alarm.id);
        if nearest.is_none_or(|best| key < best) {
            nearest = Some(key);
        }
    }
    nearest.map(|(effective, id)| {
        let alarm = &state.reminders.alarms[&id];
        TimerChip {
            alarm: id,
            label: alarm.label.clone(),
            effective,
        }
    })
}

/// The timers form's timing grammar (D-P7/D-P8): the D-R9 CLI ruling
/// mirrored as a pure, tz-injected parse. Prefix-dispatched on the
/// first whitespace token: `"in <dur>"` rides the domain's
/// [`taskboard_domain::ReminderOffset::parse_text_form`] (a `≤ 0`
/// magnitude is `None` — the domain's `InvalidAdhocWhen` rejected at
/// the seam); `"at <t>"` mirrors the CLI's `parse_at_flag` (RFC-3339
/// any-offset; `YYYY-MM-DD` host-local midnight; `HH:MM[:SS]` today
/// host-local, rolled to tomorrow when already past — `now` is data,
/// `tz` the injected seam; a DST-unresolvable local time is `None`).
/// Anything else — empty, missing prefix, unknown form — is `None`.
#[must_use]
pub fn parse_timer_when(
    raw: &str,
    now: DateTime<Utc>,
    tz: &impl chrono::TimeZone,
) -> Option<taskboard_domain::AdhocWhen> {
    let (prefix, rest) = raw.split_once(char::is_whitespace)?;
    match prefix {
        "in" => {
            let offset = taskboard_domain::ReminderOffset::parse_text_form(rest.trim())?;
            let duration = -offset.as_duration();
            (duration > TimeDelta::zero()).then_some(taskboard_domain::AdhocWhen::In(duration))
        }
        "at" => parse_at_instant(rest, now, tz).map(taskboard_domain::AdhocWhen::At),
        _ => None,
    }
}

/// The shared at-instant parser (r4 D30/D6, #1761): delegates to
/// [`taskboard_domain::date_entry::AtSpec`] after trimming whitespace
/// from the `"at <t>"` tail, shared by [`parse_timer_when`] and
/// [`parse_rule_when`]. RFC-3339 any-offset; `YYYY-MM-DD` host-local
/// midnight; `HH:MM[:SS]` today host-local, rolled to tomorrow when
/// `<= now` — `now` is data, `tz` the injected seam; a DST-unresolvable
/// local time is `None`.
#[must_use]
pub fn parse_at_instant(
    rest: &str,
    now: DateTime<Utc>,
    tz: &impl chrono::TimeZone,
) -> Option<DateTime<Utc>> {
    taskboard_domain::date_entry::AtSpec::parse(rest.trim())
        .ok()?
        .resolve(now, tz)
        .ok()
}

/// The parsed rule-add timing input (r4 D30/D6): either the legacy
/// due-anchored offset (bare `"10m"` — the parity anchor) or the at/in
/// shape (`"in 10m"` / `"at 17:00"`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RuleWhen {
    /// Fire this far before the task's due date.
    DueOffset(taskboard_domain::ReminderOffset),
    /// The at/in input — carried as domain `AdhocWhen` verbatim so the
    /// planner is the only instant-stamping site (`In` needs no clock
    /// read anywhere in the UI).
    At(taskboard_domain::AdhocWhen),
}

/// The rule-add field's grammar (r4 decision 2): prefix-dispatched on
/// the first whitespace token like [`parse_timer_when`] — `"in <dur>"`
/// rides the domain's offset parser (`≤ 0` magnitude is `None`, the
/// same seam refusal), `"at <t>"` rides the shared
/// [`parse_at_instant`]; **anything else** is the bare-offset fallback
/// through [`taskboard_domain::ReminderOffset::parse_text_form`] (bare
/// `"10m"` stays due-anchored — the parity rule). Empty is `None`.
///
/// The exactly-one contract: one at-instant parser
/// ([`parse_at_instant`]), one in/bare duration grammar (the domain's
/// `parse_text_form`), one prefix dispatcher per consumer grammar
/// ([`parse_timer_when`] for timers, this for rules — they differ in
/// the bare fallback, which is the feature).
#[must_use]
pub fn parse_rule_when(
    raw: &str,
    now: DateTime<Utc>,
    tz: &impl chrono::TimeZone,
) -> Option<RuleWhen> {
    let trimmed = raw.trim();
    if let Some((prefix, rest)) = trimmed.split_once(char::is_whitespace) {
        match prefix {
            "in" => {
                let offset = taskboard_domain::ReminderOffset::parse_text_form(rest.trim())?;
                let duration = -offset.as_duration();
                return (duration > TimeDelta::zero())
                    .then_some(RuleWhen::At(taskboard_domain::AdhocWhen::In(duration)));
            }
            "at" => {
                return parse_at_instant(rest, now, tz)
                    .map(|instant| RuleWhen::At(taskboard_domain::AdhocWhen::At(instant)));
            }
            // A prefixed-but-unknown form ("soon 10m") falls through to
            // the bare fallback below, which rejects it — one miss
            // shape, no second grammar.
            _ => {}
        }
    }
    taskboard_domain::ReminderOffset::parse_text_form(trimmed).map(RuleWhen::DueOffset)
}

/// The tracker badge's visibility predicate (issue #492): the
/// kind-marked card carries the badge — the kiosk-visible name of the
/// kind. Pure derivation of the domain datum; the Slint file owns the
/// glyph only.
#[must_use]
pub fn tracker_badge_visible(task: &taskboard_domain::entities::Task) -> bool {
    task.kind == taskboard_domain::entities::TaskKind::Tracker
}

/// The custom-offset field's syntax hint (r4 D27): the copy constant.
pub const OFFSET_SYNTAX_HINT: &str = "45m, 3h, 2d, 1w";

/// The timers `when` field's syntax hint (r4 D27).
pub const TIMER_SYNTAX_HINT: &str = "in 10m · at 09:30 · at 2030-04-01";

/// The disabled-menu-invocation notice's visibility horizon (T-19,
/// #802): the resurrect notice's transient class — a non-blocking
/// line wherever the status bar renders.
pub const MENU_NOTICE_HORIZON: chrono::TimeDelta =
    chrono::TimeDelta::try_seconds(6).expect("non-zero constant");

/// The invoked-disabled-row notice's phrase (T-19, #802): the typed
/// fact (the row is disabled) plus the row's own registry description
/// — the why-text, composed presentation-side. Tests assert the typed
/// fact routes and the notice arms, never this sentence.
#[must_use]
pub fn disabled_menu_notice_phrase(description: &str) -> String {
    format!("That action is unavailable right now — {description}")
}

/// The menu-invoked arm's typed refusal phrase (cross-surface
/// friction plan D-3, #832): the disabled-row notice's shape over a
/// `NoTarget` dispatch — the status-notice lane names the miss, the
/// phrase is never asserted (AGENTS §5).
#[must_use]
pub fn no_target_notice_phrase(description: &str) -> String {
    format!("Nothing is selected for that — {description}")
}

/// The curated health flags in declaration order (T-15, #798): the
/// flag chips' fixed row source — the delta never carries the parked
/// extra names (the write paths never park; the domain's posture).
pub const HEALTH_FLAGS: &[taskboard_domain::HealthFlag] = &[
    taskboard_domain::HealthFlag::Migraine,
    taskboard_domain::HealthFlag::MinorHeadache,
    taskboard_domain::HealthFlag::MediumHeadache,
    taskboard_domain::HealthFlag::ColdOrFlu,
    taskboard_domain::HealthFlag::Allergies,
    taskboard_domain::HealthFlag::Cramps,
    taskboard_domain::HealthFlag::PoorSleep,
    taskboard_domain::HealthFlag::Overwhelmed,
    taskboard_domain::HealthFlag::GoodDay,
];

/// The break-rule threshold field's syntax hint (T-14, #797): the
/// `WorkThreshold` mint's text grammar — the CLI `--after` flag's
/// phrasing.
pub const BREAK_THRESHOLD_HINT: &str = "30s · 90m · 1h30m · 2d";

/// The rule-add field's three-form syntax hint (r4 D30/D6): bare stays
/// due-anchored (the parity anchor), the at/in prefixes mint the
/// absolute kind.
pub const RULE_WHEN_SYNTAX_HINT: &str = "45m · in 2h · at 17:00";

/// The rule-add field's tri-state validity probe (r4 D30/D6) over
/// [`parse_rule_when`] — the same injected-tz seam and refusal
/// discipline as [`timer_when_validity`]. Empty is neutral.
#[must_use]
pub fn rule_when_validity(
    text: &str,
    now: DateTime<Utc>,
    tz: &impl chrono::TimeZone,
) -> Option<bool> {
    if text.trim().is_empty() {
        return None;
    }
    Some(parse_rule_when(text, now, tz).is_some())
}

/// The custom-offset field's tri-state validity probe (r4 D27): the
/// predicate *calls* the authoritative domain parser — no second
/// grammar. Empty is neutral (`None`).
#[must_use]
pub fn offset_validity(text: &str) -> Option<bool> {
    if text.trim().is_empty() {
        return None;
    }
    Some(taskboard_domain::ReminderOffset::parse_text_form(text).is_some())
}

/// The timers `when` field's tri-state validity probe (r4 D27) over
/// [`parse_timer_when`] — the same injected-tz seam, the same refusal
/// discipline. Empty is neutral.
#[must_use]
pub fn timer_when_validity(
    text: &str,
    now: DateTime<Utc>,
    tz: &impl chrono::TimeZone,
) -> Option<bool> {
    if text.trim().is_empty() {
        return None;
    }
    Some(parse_timer_when(text, now, tz).is_some())
}

/// The anchor-aware per-row button table (D-P11): the notification
/// surface's total visibility decision. See [`AwaitingButtons`].
#[must_use]
pub const fn awaiting_row_buttons(anchor: taskboard_domain::ReminderAnchor) -> AwaitingButtons {
    match anchor {
        taskboard_domain::ReminderAnchor::Task(_) => AwaitingButtons {
            dismiss: true,
            done: true,
            snooze: true,
            mute: true,
            cancel: false,
            track_start: true,
        },
        taskboard_domain::ReminderAnchor::Alarm(_) => AwaitingButtons {
            dismiss: true,
            done: false,
            snooze: true,
            mute: false,
            cancel: true,
            track_start: false,
        },
        // A break row behaves like an alarm row for affordances: no
        // task target, so no Done/Mute/Start; the insistence ladder
        // applies as-is.
        // Break and tracker rows behave like an alarm row for
        // affordances: no task target, so no Done/Mute/Start; the
        // ladder never applies to a tracker nudge (Normal pinned, #504
        // D-6).
        taskboard_domain::ReminderAnchor::Break(_)
        | taskboard_domain::ReminderAnchor::Tracker(_) => AwaitingButtons {
            dismiss: true,
            done: false,
            snooze: true,
            mute: false,
            cancel: false,
            track_start: false,
        },
    }
}

/// The archived, non-deleted boards in canonical order (UX R-1 D-1,
/// issue #785): the archived-boards roster's row source — the bar's
/// trailing indicator mounts exactly when this is non-empty. Same
/// canonical order as `live_boards`; a board cannot be in both.
#[must_use]
pub fn archived_boards(state: &AppState) -> Vec<&Board> {
    state
        .boards
        .values()
        .filter(|b| b.archived && !b.deleted)
        .collect()
}

/// The global inbox's open tasks (chunk 10 D9; the one inbox reading
/// — the toolbar chip counts it, the review walk's Inbox stage lists
/// it): live, open, anchor-filtered tasks whose stack belongs to the
/// global Inbox board, in stack order then canonical `(order, id)`.
/// Empty when no Inbox board exists (an empty inbox is triage-done).
#[must_use]
pub fn inbox_tasks(state: &AppState) -> Vec<TaskId> {
    let Some(inbox) = state.inbox_board() else {
        return Vec::new();
    };
    let mut tasks: Vec<(i64, StackId, i64, TaskId)> = state
        .tasks
        .values()
        .filter(|task| task.is_live() && task.is_open() && !is_anchor_task(task))
        .filter_map(|task| {
            let stack = state.stacks.get(&task.stack)?;
            (stack.board == inbox).then_some((stack.order, stack.id, task.order, task.id))
        })
        .collect();
    tasks.sort();
    tasks.into_iter().map(|(_, _, _, id)| id).collect()
}

/// The global inbox's open count: `inbox_tasks`' length — one inbox,
/// one number, the `due_sets` template.
#[must_use]
pub fn inbox_count(state: &AppState) -> usize {
    inbox_tasks(state).len()
}

/// The today row's context line (chunk 10 D7, D-V3): the stack title
/// always; the `"<board> › <stack>"` board badge only on a multi-board
/// desktop — and suppressed entirely on kiosk (no badges). A
/// deterministic state-derived decision, made once.
#[must_use]
pub fn today_row_context(state: &AppState, task: &Task, kiosk: bool, multi_board: bool) -> String {
    let Some(stack) = state.stacks.get(&task.stack) else {
        return String::new();
    };
    if kiosk || !multi_board {
        stack.title.clone()
    } else {
        state.boards.get(&stack.board).map_or_else(
            || stack.title.clone(),
            |board| format!("{} \u{203a} {}", board.title, stack.title),
        )
    }
}

/// The move-flow hint (chunk 10 D6, D-V5's literal vocabulary): the
/// target stack's `"<board> › <stack>"` — always both parts, uniform,
/// no conditional abbreviation. Empty on a dangling stack (data
/// degradation, not an error).
#[must_use]
pub fn move_hint(state: &AppState, target: StackId) -> String {
    state
        .stacks
        .get(&target)
        .and_then(|stack| state.boards.get(&stack.board).map(|board| (stack, board)))
        .map_or_else(String::new, |(stack, board)| {
            format!("{} \u{203a} {}", board.title, stack.title)
        })
}

/// The single live, non-archived board — the view-state seed rule's
/// pick ([`ViewState`](crate::view_state::ViewState)'s `board` when
/// `None`): the first of [`live_boards`]. Its only remaining role;
/// selection lives in the view state.
#[must_use]
pub fn live_board(state: &AppState) -> Option<&Board> {
    live_boards(state).into_iter().next()
}

// -- the alarm window (DR-3/4, D-I9.2) -------------------------------

/// The alarm window's snooze postpone DEFAULT (the retired fixed
/// constant): the zero-config fallback the live
/// `settings.alarm_window_snooze_mins` mirrors — the alarm verbs
/// route the configured value through
/// [`alarm_command_with_snooze`]; per-run pickers stay a non-goal.
pub const ALARM_WINDOW_SNOOZE: TimeDelta = TimeDelta::try_minutes(10).expect("non-zero constant");

/// One awaiting alarm-insistent occurrence, the alarm window's row:
/// identity for the button commands plus the carried title snapshot.
/// Deliberately not [`NotificationRow`] — the anchor-card filter and
/// affordance table differ; each surface keeps one derivation over the
/// same domain function, nothing second-evaluates.
/// The alarm window's three verbs (T-22, #805): the buttons and the
/// keyboard route share this constructor — click ≡ key is structural
/// equality of the routed command, by construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlarmVerb {
    /// Dismiss the fired occurrence.
    Dismiss,
    /// Snooze it by the window's fixed postpone.
    Snooze,
    /// Cancel the adhoc alarm.
    Cancel,
}

/// The timer verbs' exact engine command over one awaiting row
/// (D-I8's reuse ruling — the commands exist; only the modality
/// grew): the DEFAULT-snooze delegate; the adapter routes the
/// configured `alarm_window_snooze_mins` through it directly (#1698).
/// `None` for a task-anchored row — the timer verbs are the
/// alarm-anchored row's alone (Decision 26.5's R-1 twin; the guard
/// lives in the one constructor, so click ≡ key by construction).
#[must_use]
pub fn alarm_command(row: &AlarmRow, verb: AlarmVerb) -> Option<taskboard_domain::StateCommand> {
    alarm_command_with_snooze(row, verb, ALARM_WINDOW_SNOOZE)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlarmRow {
    /// The adhoc alarm (the Cancel command's target); `None` marks a
    /// task-anchored row — a rule firing has no alarm. Exactly one
    /// of `alarm`/`task` is `Some` by fold construction (the
    /// anchor's split); the pair is the row-kind discriminator.
    pub alarm: Option<AdhocAlarmId>,
    /// The watched task (the Done/Mute commands' target); `None`
    /// marks an alarm-anchored row (the `NotificationRow` precedent
    /// — an anchor-less alarm has no task-shaped verb).
    pub task: Option<TaskId>,
    /// The reminder ref the dismiss and snooze commands carry.
    pub reminder: ReminderRef,
    /// The effective occurrence that fired.
    pub occurrence: DateTime<Utc>,
    /// The title snapshot the domain view assembled (the alarm label
    /// or the task title) — carried, never re-derived.
    pub title: String,
}

/// The alarm window's rows for `now` (D-I9.2): the domain's own
/// `active_notifications` filtered one step to the alarm-insistent
/// payloads — the escalation driver's awaiting set,
/// presentation-shaped. Canonical `(occurrence, reminder)` order.
/// The anchor splits into the row's option-carrying ids: an
/// alarm-anchored payload rides its alarm (the timer verbs), a
/// task-anchored payload its task (Done / Mute — Decision 26.5,
/// #1893: the ladder is anchor-blind, so the window lists the rule
/// firings it already escalates).
#[must_use]
pub fn alarm_window_rows(
    state: &AppState,
    defaults: &taskboard_domain::ReminderDefaults,
    day: taskboard_domain::DayCalendar,
    now: DateTime<Utc>,
) -> Vec<AlarmRow> {
    taskboard_domain::active_notifications(
        &state.tasks,
        &state.tracking,
        &state.habits,
        day,
        &state.reminders,
        defaults,
        now,
    )
    .into_iter()
    .filter_map(|note| {
        if note.insistence != taskboard_domain::Insistence::Alarm {
            return None;
        }
        // Decision 26.5 (#1893): the anchor FILTER LEG is gone — an
        // explicit rule may carry `Insistence::Alarm`
        // (`notifications_for` reads `rule.insistence`), and its
        // task-anchored payload is escalated without ever being
        // listed (the defect this closes). Break and tracker anchors
        // cannot reach here (their rungs are pinned `Normal`, #504
        // D-6) — unreachable past the insistence filter, kept total
        // by the match.
        let (alarm, task) = match note.anchor {
            taskboard_domain::ReminderAnchor::Task(task) => (None, Some(task)),
            taskboard_domain::ReminderAnchor::Alarm(alarm) => (Some(alarm), None),
            taskboard_domain::ReminderAnchor::Break(_)
            | taskboard_domain::ReminderAnchor::Tracker(_) => return None,
        };
        Some(AlarmRow {
            alarm,
            task,
            reminder: note.reminder,
            occurrence: note.occurrence,
            title: note.title,
        })
    })
    .collect()
}

/// The review aggregate's window phrases (#214, D-8): estimated and
/// actual totals, the signed gap phrase, and the comparison counts.
/// Phrases are second-granular like the task view's
/// [`tracked_total_phrase`] (r4 D17's precision contract). `empty`
/// collapses the values when the window holds no comparable tasks
/// (D-9 tier 2) — the section skeleton stays, the values don't.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReviewWindow {
    pub estimated: String,
    pub actual: String,
    pub gap: String,
    pub compared: String,
    pub empty: bool,
}

// -- the review walk's phrase vocabulary (DR-7 chunk 3, plan D-W7) -----
//
// The walk's and the surfacing card's copy lives here, in pure phrase
// fns over data (the dumb-client line: slint computes nothing). The
// ruled strings (DR-7 D-J9, C1–C8/C10/C11 approved verbatim) are the
// phrase fns' own units' to assert — no other test may assert walk
// text (AGENTS §5). The vocabulary guard unit pins the P9 rule: no
// verdict language in any walk/card phrase.

/// One today-view surfacing card (DR-7 D-J10): at most one — the
/// title, the effort-transparent body, the click affordance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewCardRow {
    pub title: String,
    pub body: String,
    pub action: String,
}

/// The card's title (C1): the cadence noun, not an instruction.
#[must_use]
pub fn review_card_title(cadence: taskboard_domain::ReviewCadence) -> String {
    let noun = match cadence {
        taskboard_domain::ReviewCadence::Day => "Day",
        taskboard_domain::ReviewCadence::Week => "Week",
        taskboard_domain::ReviewCadence::Month => "Month",
    };
    format!("{noun} review")
}

/// The count as a spelled word (the ruled text for 4); mechanical —
/// zero..=twelve spelled, "many" beyond (no ruled text exists there).
fn count_word(count: usize) -> &'static str {
    const WORDS: [&str; 13] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    WORDS.get(count).unwrap_or(&"many")
}

/// The card's body (C2, as amended to four prompts): effort-transparent,
/// no obligation language. Both the effort estimate and the prompt
/// count derive from the template data; for the ruled four-prompt day
/// template this reproduces the approved C2 text verbatim.
#[must_use]
pub fn review_card_body(
    cadence: taskboard_domain::ReviewCadence,
    day: chrono::NaiveDate,
) -> String {
    let template = taskboard_domain::DEFAULT_TEMPLATES
        .iter()
        .find(|template| template.cadence == cadence)
        .unwrap_or(&taskboard_domain::DEFAULT_TEMPLATES[0]);
    let prompts = template.prompts.len();
    let minutes = prompts.div_ceil(2);
    format!(
        "A review for {} is open — about {} minutes, {} prompts.",
        review_day_phrase(day),
        count_word(minutes),
        count_word(prompts)
    )
}

/// The card's click affordance (C3).
#[must_use]
pub fn review_card_action(day: chrono::NaiveDate) -> String {
    format!("Review {}", review_day_phrase(day))
}

/// The house day phrase for review surfaces: the ISO date
/// (`date_naive()` convention — the review ledger's date-column form).
/// No second formatter exists to reuse — this is the one (the
/// today/planner headers carry no date).
#[must_use]
pub fn review_day_phrase(day: chrono::NaiveDate) -> String {
    day.to_string()
}

/// The walk's header (C4): `Review — {date}` for the day cadence,
/// `Review — week of {date}` for the week, `Review — {month year}` for
/// the month (the offset-local reading).
#[must_use]
pub fn walk_header(
    cadence: taskboard_domain::ReviewCadence,
    reference: chrono::NaiveDate,
) -> String {
    match cadence {
        taskboard_domain::ReviewCadence::Day => {
            format!("Review — {}", review_day_phrase(reference))
        }
        taskboard_domain::ReviewCadence::Week => {
            format!("Review — week of {}", review_day_phrase(reference))
        }
        taskboard_domain::ReviewCadence::Month => format!(
            "Review — {} {}",
            reference.format("%B").to_string().to_lowercase(),
            reference.year()
        ),
    }
}

/// The progress strip's stage headers (C5/C7/C10; J4 D-9): the
/// guided journey's stage nouns and the template's own name for the
/// prompts stage.
#[must_use]
pub fn walk_stage_header(
    stage: crate::view_state::WalkStage,
    template: &taskboard_domain::ReflectionTemplate,
) -> String {
    match stage {
        crate::view_state::WalkStage::Entry => "Start".to_owned(),
        crate::view_state::WalkStage::Inbox => "Inbox".to_owned(),
        crate::view_state::WalkStage::CarryForward => "Carry forward".to_owned(),
        crate::view_state::WalkStage::Planner => "Plan tomorrow".to_owned(),
        crate::view_state::WalkStage::Prompts => template.name.to_owned(),
        crate::view_state::WalkStage::Complete => "Done".to_owned(),
    }
}

/// The skipped/empty stage's b-line (C5b/C7b; D-9 extends the notes to
/// the machine's new stages); stages without a note render none.
#[must_use]
pub const fn walk_stage_empty_line(stage: crate::view_state::WalkStage) -> &'static str {
    match stage {
        crate::view_state::WalkStage::Inbox => "The inbox is empty.",
        crate::view_state::WalkStage::CarryForward => "Nothing to carry forward.",
        crate::view_state::WalkStage::Entry
        | crate::view_state::WalkStage::Planner
        | crate::view_state::WalkStage::Prompts
        | crate::view_state::WalkStage::Complete => "",
    }
}

/// The Entry stage's intro sentence (J4 D-1: the guidance the operator
/// asked for).
#[must_use]
pub const fn walk_entry_intro() -> &'static str {
    "A short pass over today: triage the inbox, carry forward what is left, then reflect."
}

/// The stage position phrase (J4 D-9): "Step N of M" over the machine
/// stages; the planner counts only when visited (the tally's
/// `planner` flag is the visit marker).
#[must_use]
pub fn walk_stage_position(stage: crate::view_state::WalkStage, planner_visited: bool) -> String {
    use crate::view_state::WalkStage;
    let mut order = vec![WalkStage::Entry, WalkStage::Inbox, WalkStage::CarryForward];
    if planner_visited {
        order.push(WalkStage::Planner);
    }
    order.push(WalkStage::Prompts);
    order.push(WalkStage::Complete);
    let total = order.len();
    let position = order
        .iter()
        .position(|candidate| *candidate == stage)
        .unwrap_or(0)
        + 1;
    format!("Step {position} of {total}")
}

/// The completion summary's line models (D-8): one row per tally
/// counter, derived here (the tree computes nothing). `recorded`
/// phrases honestly — "no" is a fine outcome (P12, guilt-free).
#[must_use]
pub fn walk_summary_lines(tally: crate::view_state::WalkTally) -> Vec<String> {
    vec![
        format!("Filed from inbox: {}", tally.filed),
        format!("Moved to tomorrow: {}", tally.moved),
        format!("Left as is: {}", tally.left),
        format!(
            "Reflection recorded: {}",
            if tally.recorded { "yes" } else { "no" }
        ),
    ]
}

/// The Inbox row verbs (C6).
#[must_use]
pub const fn walk_inbox_actions() -> (&'static str, &'static str) {
    ("File to…", "Keep in inbox")
}

/// The Carry forward row verbs (C8).
#[must_use]
pub const fn walk_carry_actions() -> (&'static str, &'static str, &'static str) {
    ("Move to tomorrow", "Pick a date…", "Leave as is")
}

/// The Prompts commit verbs (C11): equal-prominence exits (P12).
#[must_use]
pub const fn walk_commit_actions() -> (&'static str, &'static str) {
    ("Record", "Finish without recording")
}

/// The walk's dialog-row labels (J4 D-5): Prev / Next / the planner
/// choice / the completion exit.
#[must_use]
pub const fn walk_prev_label() -> &'static str {
    "Back"
}

#[must_use]
pub const fn walk_next_label() -> &'static str {
    "Next"
}

#[must_use]
pub const fn walk_plan_label() -> &'static str {
    "Plan tomorrow"
}

#[must_use]
pub const fn walk_complete_label() -> &'static str {
    "Done"
}

/// The File-to picker's candidate stacks (plan D-W4): every live
/// non-inbox stack in board/stack order — board canonical order, each
/// board's stacks in order. The walk never offers the inbox itself
/// (filing to the inbox is a no-op).
#[must_use]
pub fn walk_file_candidates(state: &AppState) -> Vec<StackId> {
    let inbox = state.inbox_board();
    let mut candidates: Vec<StackId> = Vec::new();
    for board in live_boards(state) {
        for stack in stacks_in_board(state, board.id) {
            if Some(stack.board) != inbox {
                candidates.push(stack.id);
            }
        }
    }
    candidates
}

/// The walk's inbox rows (plan D-W4): the one shared inbox reading —
/// the same ids the toolbar chip counts, in the same order.
#[must_use]
pub fn walk_inbox_rows(state: &AppState) -> Vec<TaskId> {
    inbox_tasks(state)
}

/// The walk's carry-forward rows (plan D-W4): for the Day cadence the
/// today sections read **verbatim** as the ordered, de-duplicated
/// union `overdue ++ scheduled ++ due_today` (first occurrence wins —
/// VF-9: no parallel classification); for Week/Month the domain's
/// `window_misses` over the window (the structural arm, unreachable
/// from the v0.2 day-only openers, unit-covered).
#[must_use]
pub fn walk_carry_rows(
    tasks: &std::collections::BTreeMap<TaskId, Task>,
    cadence: taskboard_domain::ReviewCadence,
    window: taskboard_domain::ReviewWindow,
    now: DateTime<Utc>,
) -> Vec<TaskId> {
    match cadence {
        taskboard_domain::ReviewCadence::Day => {
            let sections = taskboard_domain::days::today_sections(tasks, now, window.bounds());
            let mut rows: Vec<TaskId> = Vec::with_capacity(
                sections.overdue.len() + sections.scheduled.len() + sections.due_today.len(),
            );
            for id in sections
                .overdue
                .into_iter()
                .chain(sections.scheduled)
                .chain(sections.due_today)
            {
                if !rows.contains(&id) {
                    rows.push(id);
                }
            }
            rows
        }
        taskboard_domain::ReviewCadence::Week | taskboard_domain::ReviewCadence::Month => {
            taskboard_domain::window_misses(tasks, now, window.bounds())
        }
    }
}

/// Second-granular duration glue over the [`TrackedTotal`] parts —
/// the review surface's precision contract rides the same reduction.
#[must_use]
pub fn review_seconds_phrase(seconds: u64) -> String {
    let total = TrackedTotal {
        hours: u32::try_from(seconds / 3600).unwrap_or(u32::MAX),
        minutes: u32::try_from((seconds % 3600) / 60).unwrap_or(u32::MAX),
        seconds: u32::try_from(seconds % 60).unwrap_or(u32::MAX),
    };
    tracked_total_phrase(&total)
}

/// The gap's direction rendering (D-8): structural — the three sign
/// classes are three distinct non-empty forms; the wording is UX copy.
#[must_use]
pub fn review_gap_phrase(gap_seconds: i64) -> String {
    match gap_seconds.cmp(&0) {
        std::cmp::Ordering::Greater => {
            format!(
                "over by {}",
                review_seconds_phrase(gap_seconds.unsigned_abs())
            )
        }
        std::cmp::Ordering::Less => {
            format!(
                "under by {}",
                review_seconds_phrase(gap_seconds.unsigned_abs())
            )
        }
        std::cmp::Ordering::Equal => "on target".to_owned(),
    }
}

/// One window's aggregate phrases from the domain fold. The gap counts
/// only compared rows; the skips keep the denominator honest ("N of M
/// compared" plus the named skips when nonzero — D-5).
#[must_use]
pub fn review_window(aggregate: &taskboard_domain::CalibrationAggregate) -> ReviewWindow {
    let total = aggregate.compared + aggregate.skipped_unestimated + aggregate.skipped_untracked;
    let mut compared = format!("{} of {total} compared", aggregate.compared);
    if aggregate.skipped_unestimated > 0 || aggregate.skipped_untracked > 0 {
        let _ = write!(
            compared,
            ", {} unestimated, {} untracked",
            aggregate.skipped_unestimated, aggregate.skipped_untracked
        );
    }
    let empty = aggregate.compared == 0;
    ReviewWindow {
        estimated: review_seconds_phrase(aggregate.estimated_seconds),
        actual: review_seconds_phrase(aggregate.actual_seconds),
        gap: review_gap_phrase(aggregate.gap_seconds),
        compared,
        empty,
    }
}

/// Phrases for one Review tracking section (#623 slice A, D-S7): the
/// Work total, the Respite total, and the Work-block reading (count +
/// duration in one phrase), each through [`review_seconds_phrase`]
/// (the second-granular precision contract). A window with no tracked
/// time of either kind collapses all three phrases to `""` — the view
/// renders the dashes structurally (D-9 tier 2). A zero block count
/// inside a non-empty section is an observed fact and stays phrased;
/// the dash is reserved for the collapsed section.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrackingSectionPhrases {
    pub work: String,
    pub respite: String,
    pub blocks: String,
    pub empty: bool,
}

/// Derives one tracking section's phrases from the domain folds.
#[must_use]
pub fn review_tracking_section(
    split: &taskboard_domain::WindowSplit,
    blocks: &taskboard_domain::WorkBlockReading,
) -> TrackingSectionPhrases {
    if split.is_empty() {
        return TrackingSectionPhrases {
            empty: true,
            ..TrackingSectionPhrases::default()
        };
    }
    let duration = |delta: chrono::TimeDelta| {
        review_seconds_phrase(delta.num_seconds().max(0).cast_unsigned())
    };
    TrackingSectionPhrases {
        work: duration(split.work),
        respite: duration(split.respite),
        blocks: format!("{} · {}", blocks.blocks, duration(blocks.total)),
        empty: false,
    }
}

/// One day-bar's pushed fractions (the pure half of D-S4): Work and
/// Respite heights as fractions of the strip's maximum day total. The
/// push pass maps this onto the view's `StatBarModel` — the pure layer
/// stays free of generated types.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ReviewBar {
    pub work: f32,
    pub respite: f32,
}

/// The strip's bar fractions (D-S4's normalization): per day,
/// `work = work_seconds / strip_max` and `respite = respite_seconds /
/// strip_max`, where `strip_max` is the greatest day total (work +
/// respite) on the strip; an all-zero strip stays all zeros (never
/// NaN); every fraction is finite and ≤ 1.0. The strip shows *shape* —
/// absolute magnitudes live in the section's stat cells.
#[must_use]
pub fn review_bar_fractions(series: &[taskboard_domain::DayTotal]) -> Vec<ReviewBar> {
    #[allow(clippy::cast_precision_loss)] // a bar-height ratio at f32 granularity
    let seconds = |delta: chrono::TimeDelta| delta.num_seconds().max(0) as f32;
    let strip_max = series
        .iter()
        .map(|day| seconds(day.split.work) + seconds(day.split.respite))
        .fold(0.0_f32, f32::max);
    if strip_max <= 0.0 {
        return vec![ReviewBar::default(); series.len()];
    }
    series
        .iter()
        .map(|day| ReviewBar {
            work: (seconds(day.split.work) / strip_max).min(1.0),
            respite: (seconds(day.split.respite) / strip_max).min(1.0),
        })
        .collect()
}

/// Phrases for one Review reflection section (#623 slice B, D-B4):
/// the Mood and Energy means, the flag-occurrence total, and the
/// counts-only per-flag line. Counts and phrases only — no inference,
/// no advice (the X9 fence). A window with no live entries collapses
/// every phrase to `""` (D-9 tier 2 — the view renders the dashes
/// structurally); inside a standing section an unanswered rating is
/// the dash (never a zero) while a zero flag total is an observed fact
/// and stays phrased.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReflectionSectionPhrases {
    pub mood: String,
    pub energy: String,
    pub flags: String,
    /// The joined per-flag counts; `""` when no flag occurred — a
    /// missing line is the honest "no flags", not a collapsed section.
    pub per_flag: String,
    pub empty: bool,
}

/// Derives one reflection section's phrases from the domain fold.
#[must_use]
pub fn review_reflection_section(
    ratings: &taskboard_domain::WindowRatings,
) -> ReflectionSectionPhrases {
    if ratings.entries == 0 {
        return ReflectionSectionPhrases {
            empty: true,
            ..ReflectionSectionPhrases::default()
        };
    }
    let mean = |fold: &taskboard_domain::RatingMean| {
        fold.mean()
            .map_or_else(String::new, |value| format!("{value:.1} / 5"))
    };
    let per_flag = reflection_flag_counts(&ratings.flags)
        .into_iter()
        .map(|(name, count)| format!("{name} ×{count}"))
        .collect::<Vec<_>>()
        .join(" · ");
    ReflectionSectionPhrases {
        mood: mean(&ratings.mood),
        energy: mean(&ratings.energy),
        flags: ratings.flags.total().to_string(),
        per_flag,
        empty: false,
    }
}

/// The per-flag counts line's typed order (D-B4): curated ∪ extra
/// occurrences, count descending then name ascending — curated names
/// by their kebab form, parked names verbatim.
#[must_use]
pub fn reflection_flag_counts(flags: &taskboard_domain::FlagOccurrences) -> Vec<(String, usize)> {
    let mut rows: Vec<(String, usize)> = flags
        .curated
        .iter()
        .map(|(flag, count)| (flag.text_form().to_owned(), *count))
        .chain(
            flags
                .extra
                .iter()
                .map(|(name, count)| (name.clone(), *count)),
        )
        .collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    rows
}

/// One day-bar's pushed rating fractions (the pure half of D-B6): the
/// Mood and Energy means as fractions of the strip's stacked scale.
/// The push pass maps Mood → `base`, Energy → `stack` on the strip.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ReflectionBar {
    pub mood: f32,
    pub energy: f32,
}

/// The two stacked five-point fields' combined scale: a 5/5 pair fills
/// the plot exactly, so the stack never overflows it.
const STACKED_RATING_SCALE: f32 = 10.0;

/// The reflection strip's bar fractions (D-B6): **fixed-scale**
/// normalization, no strip-max rescaling (ratings own a natural scale;
/// normalizing by the strip's maximum would hide the absolute level,
/// which for ratings IS the reading). The strip *stacks* the two
/// segments, so the fixed scale is the stacked pair's
/// ([`STACKED_RATING_SCALE`]): `mean / 10` per field — a mean of 5 is
/// half the plot, and the pair's top edge reads `(mood + energy) / 10`.
/// An unrated bucket is `0.0` (the baseline tick); every fraction is
/// finite, the pair sums to ≤ 1.0, and the length equals the series'.
#[must_use]
pub fn review_rating_fractions(series: &[taskboard_domain::DayRatings]) -> Vec<ReflectionBar> {
    let fraction = |fold: &taskboard_domain::RatingMean| {
        fold.mean().map_or(0.0_f32, |mean| {
            (mean / STACKED_RATING_SCALE).clamp(0.0, 1.0)
        })
    };
    series
        .iter()
        .map(|day| ReflectionBar {
            mood: fraction(&day.ratings.mood),
            energy: fraction(&day.ratings.energy),
        })
        .collect()
}

/// The open/closed predicate: open iff the awaiting set is not empty.
#[must_use]
pub fn alarm_window_open(rows: &[AlarmRow]) -> bool {
    !rows.is_empty()
}

/// The attention edge: request when the set GAINED an occurrence (a
/// row identity absent from the previous pass). Identity is the
/// `(reminder, occurrence)` pair — the ladder memory's key.
#[must_use]
pub fn attention_due(rows: &[AlarmRow], previous: &[AlarmRow]) -> bool {
    rows.iter().any(|row| {
        !previous
            .iter()
            .any(|prev| prev.reminder == row.reminder && prev.occurrence == row.occurrence)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use taskboard_domain::{
        BoardClocks, Effort, ReminderOffset, ReminderRule, SidecarHealth, StackId, TaskClocks,
    };

    /// Local fixture clocks (the domain's `test_support` is
    /// feature-gated; these tests need only epoch stamps).
    pub(super) fn epoch() -> DateTime<Utc> {
        taskboard_domain::BoardClocks::epoch()
    }

    #[test]
    fn the_delivery_chip_maps_degraded_health_to_visible() {
        let mut health = DeliveryHealth::default();
        // Healthy (never attempted): the chip is absent.
        assert!(delivery_chip(&health).is_none());
        // A failure after no success: degraded, visible, non-empty.
        health.last_attempt = Some(epoch());
        health.last_failure = Some(epoch());
        let chip = delivery_chip(&health).expect("degraded health shows the chip");
        assert_ne!(chip, "");
        // A later success clears it — strictly better delivery can
        // only clear the surface (the litmus rule).
        health.last_success = Some(epoch() + TimeDelta::seconds(1));
        assert!(delivery_chip(&health).is_none());
        // A failure NEWER than the last success degrades again.
        health.last_failure = Some(epoch() + TimeDelta::seconds(2));
        assert!(delivery_chip(&health).is_some());
    }

    fn task_clocks() -> TaskClocks {
        TaskClocks {
            title: epoch(),
            description: epoch(),
            duedate: epoch(),
            scheduled: epoch(),
            done: epoch(),
            position: epoch(),
            effort: epoch(),
            importance: epoch(),
            urgency: epoch(),
            recur: epoch(),
            kind: epoch(),

            archived: epoch(),
            deleted: epoch(),
        }
    }

    pub(super) fn task(id: TaskId, stack: StackId, order: i64) -> Task {
        Task {
            id,
            remote: None,
            label_memberships: std::collections::BTreeMap::new(),
            title: format!("task-{order}"),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack,
            order,
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,

            archived: false,
            deleted: false,
            clocks: task_clocks(),
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        }
    }

    fn stack(id: StackId, board: BoardId, order: i64) -> Stack {
        Stack {
            id,
            remote: None,
            board,
            title: format!("stack-{order}"),
            order,
            archived: false,
            deleted: false,
            clocks: taskboard_domain::StackClocks {
                title: epoch(),
                order: epoch(),
                deleted: epoch(),
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: None,
        }
    }

    fn board(id: BoardId) -> Board {
        Board {
            id,
            remote: None,
            title: "board".to_owned(),
            color: taskboard_domain::Color::new(""),
            archived: false,
            deleted: false,
            clocks: BoardClocks {
                title: epoch(),
                color: epoch(),
                archived: epoch(),
                deleted: epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        }
    }

    #[test]
    fn due_kind_follows_the_sets() {
        let now = Utc::now();
        let state = AppState::default();
        let sets = due_sets(&state, now, DUE_SOON_HORIZON);
        let mut overdue = task(
            TaskId::from_uuid(uuid::Uuid::now_v7()),
            StackId::from_uuid(uuid::Uuid::now_v7()),
            0,
        );
        overdue.duedate = Some(now - TimeDelta::hours(2));
        let mut done = task(TaskId::from_uuid(uuid::Uuid::now_v7()), overdue.stack, 1);
        done.done = Some(now);
        done.duedate = Some(now - TimeDelta::hours(5));

        let mut sets = sets;
        sets.overdue.insert(overdue.id);
        assert_eq!(due_kind(&overdue, &sets), DueKind::Overdue);
        assert_eq!(due_kind(&done, &sets), DueKind::Done, "done wins over sets");
        let undated = task(TaskId::from_uuid(uuid::Uuid::now_v7()), overdue.stack, 2);
        assert_eq!(due_kind(&undated, &sets), DueKind::None);
        let mut future = task(TaskId::from_uuid(uuid::Uuid::now_v7()), overdue.stack, 3);
        future.duedate = Some(now + TimeDelta::hours(72));
        assert_eq!(due_kind(&future, &sets), DueKind::Later);
    }

    #[test]
    fn duration_bucket_edges() {
        assert_eq!(duration_bucket(TimeDelta::seconds(59)), DurationBucket::Now);
        assert_eq!(
            duration_bucket(TimeDelta::seconds(60)),
            DurationBucket::Minutes(1)
        );
        assert_eq!(
            duration_bucket(TimeDelta::minutes(59)),
            DurationBucket::Minutes(59)
        );
        assert_eq!(
            duration_bucket(TimeDelta::minutes(60)),
            DurationBucket::Hours(1)
        );
        assert_eq!(
            duration_bucket(TimeDelta::hours(23)),
            DurationBucket::Hours(23)
        );
        assert_eq!(
            duration_bucket(TimeDelta::hours(24)),
            DurationBucket::Days(1)
        );
        assert_eq!(
            duration_bucket(-TimeDelta::hours(24)),
            DurationBucket::Now,
            "negative clamps"
        );
    }

    #[test]
    fn due_phrase_renders_when_dated_and_stays_empty_when_not() {
        // Structural facts only (AGENTS §5): the phrase assembly is
        // glue over `duration_bucket`, whose edges the tests above own
        // — no label-text assertions here.
        let now = Utc::now();
        assert!(
            due_phrase(DueKind::None, None, now, &Utc).is_empty(),
            "undated"
        );
        assert!(
            !due_phrase(DueKind::Later, Some(now + TimeDelta::hours(3)), now, &Utc).is_empty(),
            "dated future"
        );
        assert!(
            !due_phrase(DueKind::Overdue, Some(now - TimeDelta::hours(3)), now, &Utc).is_empty(),
            "dated past"
        );
    }

    #[test]
    fn sync_badge_follows_the_named_board() {
        // Two stored rows (Syncing on board 1, Offline on board 2,
        // Failed on board 3) plus derived pending ops attributed to
        // board 1 only: the badge reads the *named* board's row —
        // phase and pending both — not a fold.
        let b1 = BoardId::from_uuid(uuid::Uuid::from_u128(1));
        let b2 = BoardId::from_uuid(uuid::Uuid::from_u128(2));
        let b3 = BoardId::from_uuid(uuid::Uuid::from_u128(3));
        let mut states = taskboard_domain::SyncStates::new();
        states.set_stored(b1, SyncPhase::Syncing, None);
        states.set_stored(b2, SyncPhase::Offline, None);
        states.set_stored(
            b3,
            SyncPhase::Failed {
                last_error: taskboard_domain::SyncErrorKind::Network,
            },
            None,
        );
        let mut state = AppState::default();
        let stack_id = StackId::from_uuid(uuid::Uuid::from_u128(2));
        let task_id = TaskId::from_uuid(uuid::Uuid::from_u128(3));
        state.boards.insert(b1, board(b1));
        state.boards.insert(b2, board(b2));
        state.boards.insert(b3, board(b3));
        state.stacks.insert(stack_id, stack(stack_id, b1, 0));
        state.tasks.insert(task_id, task(task_id, stack_id, 0));
        let ops: Vec<taskboard_domain::PendingOp> = (0..2)
            .map(|i| taskboard_domain::PendingOp {
                op_id: taskboard_domain::OpId(uuid::Uuid::from_u128(10 + i)),
                op: taskboard_domain::LocalOp::UpdateTask(task_id),
                queued_at: chrono::Utc::now(),
            })
            .collect();
        taskboard_domain::derive_sync_states(
            &state.boards,
            &state.stacks,
            &state.tasks,
            &state.labels,
            &ops,
            &mut states,
        );
        assert_eq!(
            sync_badge_for_board(&states, Some(b1)),
            SyncBadge {
                phase: SyncPhaseUi::Syncing,
                pending: 2,
                sidecar: SidecarHealth::Healthy
            }
        );
        assert_eq!(
            sync_badge_for_board(&states, Some(b2)),
            SyncBadge {
                phase: SyncPhaseUi::Offline,
                pending: 0,
                sidecar: SidecarHealth::Healthy
            }
        );
        assert_eq!(
            sync_badge_for_board(&states, Some(b3)),
            SyncBadge {
                phase: SyncPhaseUi::Failed,
                pending: 0,
                sidecar: SidecarHealth::Healthy
            }
        );
        let default = SyncBadge {
            phase: SyncPhaseUi::Idle,
            pending: 0,
            sidecar: SidecarHealth::Healthy,
        };
        assert_eq!(sync_badge_for_board(&states, None), default, "no boards");
        let unknown = BoardId::from_uuid(uuid::Uuid::from_u128(0xFEED));
        assert_eq!(
            sync_badge_for_board(&states, Some(unknown)),
            default,
            "an unknown board reads the default row"
        );
    }

    #[test]
    fn live_board_finds_the_single_live_board() {
        let b1 = BoardId::from_uuid(uuid::Uuid::now_v7());
        let b2 = BoardId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        assert_eq!(live_board(&state), None);
        state.boards.insert(b1, board(b1));
        assert_eq!(live_board(&state).map(|b| b.id), Some(b1));
        let mut dead = board(b1);
        dead.deleted = true;
        state.boards.insert(b1, dead);
        state.boards.insert(b2, board(b2));
        let mut archived = board(b2);
        archived.archived = true;
        state.boards.insert(b2, archived);
        assert_eq!(live_board(&state), None, "deleted/archived boards skipped");
    }

    #[test]
    fn banner_rows_cover_rule_and_ruleless_targets() {
        let now = Utc::now();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let ruled = TaskId::from_uuid(uuid::Uuid::now_v7());
        let ruleless = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();

        let mut t1 = task(ruled, stack, 0);
        t1.duedate = Some(now - TimeDelta::hours(1));
        let rule = ReminderRule {
            insistence: taskboard_domain::Insistence::Normal,
            id: taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::now_v7()),
            task: ruled,
            kind: taskboard_domain::ReminderKind::DueOffset(
                ReminderOffset::before(TimeDelta::minutes(-30)).expect("valid offset"),
            ),
            created_at: now,
            updated_at: now,
            by: None,
        };
        state.reminders.rules.insert(rule.id, rule);
        let mut t2 = task(ruleless, stack, 1);
        t2.duedate = Some(now - TimeDelta::hours(2));
        state.tasks.insert(ruled, t1);
        state.tasks.insert(ruleless, t2);

        let rows = banner_rows(&state, now);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].task, ruled, "canonical (order, id) order");
        assert_eq!(
            rows[0].target.reminder,
            ReminderRef::Rule(state.reminders.rules.values().next().expect("rule row").id)
        );
        assert_eq!(
            rows[0].target.occurrence,
            now - TimeDelta::hours(1) - TimeDelta::minutes(30)
        );
        assert_eq!(rows[1].target.reminder, ReminderRef::Default(ruleless));
        assert_eq!(rows[1].target.occurrence, now - TimeDelta::hours(2));

        // Banner truth ignores mute: a muted task still renders.
        state.reminders.muted.insert(ruleless);
        assert_eq!(banner_rows(&state, now).len(), 2);

        // Done tasks drop out.
        let mut t1 = state.tasks.get(&ruled).expect("task").clone();
        t1.done = Some(now);
        state.tasks.insert(ruled, t1);
        let rows = banner_rows(&state, now);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].task, ruleless);
    }

    /// Chunk-7 anchor pins (D14): alarm rows never surface — a banner
    /// target is always Task-anchored even when the state carries
    /// alarms (the #352 no-UI ruling), and a state with alarms but no
    /// overdue tasks renders zero banner rows.
    #[test]
    fn banner_targets_stay_task_anchored_when_alarms_exist() {
        use taskboard_domain::{AdhocAlarm, AdhocAlarmId, ReminderAnchor};
        let now = Utc::now();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        state.reminders.alarms.insert(
            AdhocAlarmId::from_uuid(uuid::Uuid::now_v7()),
            AdhocAlarm {
                insistence: taskboard_domain::Insistence::Normal,
                id: AdhocAlarmId::from_uuid(uuid::Uuid::now_v7()),
                label: "steep the tea".into(),
                fire_at: now - TimeDelta::hours(1), // overdue as an alarm
                created_at: now,
            },
        );
        assert!(
            banner_rows(&state, now).is_empty(),
            "alarms are not banner rows"
        );

        // With an overdue task too: every target is Task-anchored.
        let task_id = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut t = task(task_id, stack, 0);
        t.duedate = Some(now - TimeDelta::hours(2));
        state.tasks.insert(task_id, t);
        let rows = banner_rows(&state, now);
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].target.anchor,
            ReminderAnchor::Task(task_id),
            "banner targets carry Task anchors only"
        );
    }

    /// D-6.2 (round 6): the banner rows carry the task's mute state
    /// truth — a muted overdue task still renders (board truth), but
    /// its row reports `muted` so the surface can describe itself.
    #[test]
    fn banner_rows_reflect_muted_tasks() {
        let now = Utc::now();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let id = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mut t = task(id, stack, 0);
        t.duedate = Some(now - TimeDelta::hours(2));
        state.tasks.insert(id, t);

        assert!(
            !banner_rows(&state, now)[0].muted,
            "an unmuted overdue task's row is not muted"
        );

        state.reminders.muted.insert(id);
        let rows = banner_rows(&state, now);
        assert_eq!(rows.len(), 1, "mute never removes the row (board truth)");
        assert!(rows[0].muted, "the muted task's row reports muted");
    }

    /// D-6.2 (round 6): an active journaled snooze link for the row's
    /// `(reminder, occurrence)` surfaces as `snoozed_until`; a link in
    /// the past does not (the occurrence has effectively re-fired).
    #[test]
    fn banner_rows_reflect_active_snooze_links() {
        use taskboard_domain::{PersistenceAction, ReminderSnooze, persistence::apply_actions};
        let now = Utc::now();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let id = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mut t = task(id, stack, 0);
        t.duedate = Some(now - TimeDelta::hours(2));
        state.tasks.insert(id, t);

        let rescheduled_to = now + TimeDelta::hours(1);
        let mut persisted = taskboard_domain::PersistedState {
            tasks: state.tasks.clone(),
            ..Default::default()
        };
        apply_actions(
            &mut persisted,
            &[PersistenceAction::RecordReminderSnooze(ReminderSnooze {
                reminder: ReminderRef::Default(id),
                occurrence: now - TimeDelta::hours(2),
                rescheduled_to,
            })],
        );
        let state = AppState::from(persisted);

        let rows = banner_rows(&state, now);
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].snoozed_until,
            Some(rescheduled_to),
            "the active snooze link surfaces on its row"
        );
        assert!(!rows[0].muted);

        // A settled (past) link is not a snooze any more.
        let mut persisted = taskboard_domain::PersistedState {
            tasks: state.tasks.clone(),
            ..Default::default()
        };
        apply_actions(
            &mut persisted,
            &[PersistenceAction::RecordReminderSnooze(ReminderSnooze {
                reminder: ReminderRef::Default(id),
                occurrence: now - TimeDelta::hours(2),
                rescheduled_to: now - TimeDelta::seconds(1),
            })],
        );
        let state = AppState::from(persisted);
        assert_eq!(
            banner_rows(&state, now)[0].snoozed_until,
            None,
            "an expired snooze link renders as not snoozed"
        );
    }

    /// D-6.2 (round 6): the snoozed phrase renders a wall-clock time
    /// in the given timezone — structural non-emptiness only (AGENTS
    /// §5: no text assertions); the clock discipline puts wall-clock
    /// text in display strings, never in oracles.
    #[test]
    fn snoozed_phrase_renders_nonempty_in_local_time() {
        let until = Utc::now() + TimeDelta::hours(1);
        assert_ne!(snoozed_phrase(until, &Utc), "");
    }

    #[test]
    fn tracker_rows_render_taskless_with_the_habit_title() {
        use taskboard_domain::ReminderDelivery;
        use taskboard_domain::habit::{Habit, HabitClocks, HabitTarget, NonZeroCount};
        // Late-evening fixed instant: the day's anchor reading (09:00,
        // midnight day start) is already behind it — deterministic, no
        // wall-clock coupling.
        let now = chrono::TimeZone::timestamp_opt(&Utc, 1_700_000_000, 0)
            .single()
            .expect("valid ts");
        let habit_id = taskboard_domain::HabitId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        state.habits.habits.insert(
            habit_id,
            Habit {
                id: habit_id,
                board: taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7()),
                title: "stretch".into(),
                description: String::new(),
                target: HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
                order: 0,
                anchor_time: Some(chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap()),
                anchor_day: None,
                scheduled_days: None,
                reminder: None,
                clocks: HabitClocks::all(now),
                continued_from: None,
                deleted: false,
                by: None,

                paused_until: None,
                pause_span: None,
            },
        );
        // The delivered key is the window's anchor reading (the same
        // derivation the evaluator mints), not an arbitrary stamp.
        let occurrence = calendar().instant(
            calendar().today(now),
            chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
        );
        state.reminders.deliveries.insert(ReminderDelivery {
            reminder: ReminderRef::Tracker(habit_id),
            occurrence,
            delivered_at: occurrence,
        });
        let rows = notification_rows(&state, &defaults(), calendar(), now);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].task, None, "a tracker row has no Done/Mute target");
        assert_eq!(rows[0].title, "stretch", "the title snapshot is carried");
        assert_eq!(rows[0].reminder, ReminderRef::Tracker(habit_id));
        assert_eq!(rows[0].occurrence, occurrence);
        // The affordance table: dismiss + snooze, never Done/Mute/Start.
        let buttons = awaiting_row_buttons(taskboard_domain::ReminderAnchor::Tracker(habit_id));
        assert!(buttons.dismiss && buttons.snooze);
        assert!(!buttons.done && !buttons.mute && !buttons.track_start);
    }

    #[test]
    fn notification_rows_follow_the_domain_view_and_filter_the_anchor() {
        use taskboard_domain::ReminderDelivery;
        let now = Utc::now();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let ruled = TaskId::from_uuid(uuid::Uuid::now_v7());
        let rule_id = taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mut t = task(ruled, stack, 0);
        t.duedate = Some(now - TimeDelta::hours(1));
        state.tasks.insert(ruled, t);
        state.reminders.rules.insert(
            rule_id,
            taskboard_domain::ReminderRule {
                insistence: taskboard_domain::Insistence::Normal,
                id: rule_id,
                task: ruled,
                kind: taskboard_domain::ReminderKind::DueOffset(ReminderOffset::at_due()),
                created_at: now,
                updated_at: now,
                by: None,
            },
        );
        // No delivery yet: not active (the surface is fired ∧ not
        // dismissed — the domain view's contract, not a UI rule).
        assert_eq!(
            notification_rows(&state, &defaults(), calendar(), now),
            [] as [NotificationRow; 0]
        );

        let occurrence = now - TimeDelta::hours(1);
        state.reminders.deliveries.insert(ReminderDelivery {
            reminder: ReminderRef::Rule(rule_id),
            occurrence,
            delivered_at: now,
        });
        let rows = notification_rows(&state, &defaults(), calendar(), now);
        assert_eq!(
            rows,
            vec![NotificationRow {
                task: Some(ruled),
                reminder: ReminderRef::Rule(rule_id),
                occurrence,
                title: state
                    .tasks
                    .get(&ruled)
                    .map(|t| t.title.clone())
                    .unwrap_or_default(),
            }]
        );

        // Dismissed: gone from the surface, permanently.
        state
            .reminders
            .dismissals
            .insert(taskboard_domain::ReminderDismissal {
                reminder: ReminderRef::Rule(rule_id),
                occurrence,
                dismissed_at: now,
            });
        assert_eq!(
            notification_rows(&state, &defaults(), calendar(), now),
            [] as [NotificationRow; 0]
        );
    }

    /// A break row is shown, carries no task target (no Done/Mute
    /// buttons), and its title is the domain-assembled rule-label
    /// snapshot (D-18 — carried, never re-derived).
    #[test]
    fn notification_rows_render_a_break_row_without_a_task_target() {
        use taskboard_domain::{
            BreakRule, BreakRuleId, Insistence, ReminderDelivery, WorkThreshold,
        };
        let now = Utc::now();
        let mut state = AppState::default();
        let rule = BreakRule {
            id: BreakRuleId::from_uuid(uuid::Uuid::now_v7()),
            board: taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7()),
            label: "time for a break".to_owned(),
            threshold: WorkThreshold::try_new(TimeDelta::try_minutes(90).unwrap())
                .expect("positive threshold"),
            insistence: Insistence::Alarm,
            created_at: now,
            by: None,
        };
        let reminder = ReminderRef::Break(rule.id);
        // The crossing instant: the span opened 200m ago, the first
        // 90m mark was touched 110m ago — that instant is the
        // occurrence (D-8), so the delivery receipt keys on it.
        let occurrence = now - TimeDelta::minutes(110);
        state.reminders.break_rules.insert(rule.id, rule);
        // 90m of unbroken tracked work in the history — the crossing is
        // derived from the entries at read time.
        let entry_id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
        state.tracking.entries.insert(
            entry_id,
            taskboard_domain::TimeEntry {
                id: entry_id,
                task: TaskId::from_uuid(uuid::Uuid::now_v7()),
                task_title: "work".to_owned(),
                start: now - TimeDelta::minutes(200),
                end: Some(now - TimeDelta::minutes(20)),
                created_at: now - TimeDelta::minutes(200),
                updated_at: now - TimeDelta::minutes(20),
                kind: taskboard_domain::TimeEntryKind::Work,
                by: None,
                start_stamp: None,
                end_stamp: None,
            },
        );
        state.reminders.deliveries.insert(ReminderDelivery {
            reminder,
            occurrence,
            delivered_at: now,
        });
        let rows = notification_rows(&state, &defaults(), calendar(), now);
        assert_eq!(rows.len(), 1, "a break row is shown (no card to filter)");
        assert_eq!(rows[0].task, None, "no Done/Mute target");
        assert_eq!(rows[0].title, "time for a break", "the label snapshot");
        assert_eq!(rows[0].reminder, reminder);
        assert_eq!(rows[0].occurrence, occurrence);
        // Dismissed: gone, the house law.
        state
            .reminders
            .dismissals
            .insert(taskboard_domain::ReminderDismissal {
                reminder,
                occurrence,
                dismissed_at: now,
            });
        assert_eq!(
            notification_rows(&state, &defaults(), calendar(), now),
            [] as [NotificationRow; 0]
        );
    }

    /// The anchor card never renders as a notification row (DDF-5, the
    /// banner precedent).
    #[test]
    fn notification_rows_exclude_the_anchor() {
        use taskboard_domain::ReminderDelivery;
        let now = Utc::now();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let anchor = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mut t = task(anchor, stack, 0);
        t.title = taskboard_domain::ANCHOR_CARD_TITLE.to_owned();
        t.duedate = Some(now - TimeDelta::hours(1));
        state.tasks.insert(anchor, t);
        state.reminders.deliveries.insert(ReminderDelivery {
            reminder: ReminderRef::Default(anchor),
            occurrence: now - TimeDelta::hours(1),
            delivered_at: now,
        });
        assert_eq!(
            notification_rows(&state, &defaults(), calendar(), now),
            [] as [NotificationRow; 0]
        );
    }

    // -- The timers surface (DR-3/3, D-I6–D-I8) -------------------------

    pub(super) fn alarm(
        id: taskboard_domain::AdhocAlarmId,
        label: &str,
        fire_at: DateTime<Utc>,
    ) -> taskboard_domain::AdhocAlarm {
        taskboard_domain::AdhocAlarm {
            insistence: taskboard_domain::Insistence::Normal,
            id,
            label: label.to_owned(),
            fire_at,
            created_at: fire_at - TimeDelta::hours(1),
        }
    }

    fn break_rule(
        id: taskboard_domain::BreakRuleId,
        board: taskboard_domain::BoardId,
        label: &str,
        threshold: chrono::TimeDelta,
    ) -> taskboard_domain::BreakRule {
        taskboard_domain::BreakRule {
            id,
            board,
            label: label.to_owned(),
            threshold: taskboard_domain::WorkThreshold::try_new(threshold)
                .expect("the test threshold is strictly positive"),
            insistence: taskboard_domain::Insistence::Normal,
            created_at: DateTime::<Utc>::UNIX_EPOCH + TimeDelta::hours(1),
            by: None,
        }
    }

    fn deliver_alarm(state: &mut AppState, id: taskboard_domain::AdhocAlarmId, at: DateTime<Utc>) {
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Adhoc(id),
                occurrence: at,
                delivered_at: at,
            });
    }

    /// A structurally DST-refusing zone (the constructed
    /// ambiguity): every local datetime folds to `None` — the
    /// `.single()` discipline's worst case, deterministic without a
    /// tz database.
    #[derive(Clone)]
    struct RefusingZone;

    impl chrono::TimeZone for RefusingZone {
        type Offset = chrono::FixedOffset;
        fn offset_from_utc_datetime(&self, _utc: &chrono::NaiveDateTime) -> Self::Offset {
            chrono::FixedOffset::east_opt(0).expect("zero")
        }
        fn offset_from_utc_date(&self, _date: &chrono::NaiveDate) -> Self::Offset {
            chrono::FixedOffset::east_opt(0).expect("zero")
        }
        fn from_offset(_offset: &Self::Offset) -> Self {
            RefusingZone
        }
        fn offset_from_local_datetime(
            &self,
            _local: &chrono::NaiveDateTime,
        ) -> chrono::LocalResult<Self::Offset> {
            chrono::LocalResult::None
        }
        fn offset_from_local_date(
            &self,
            _date: &chrono::NaiveDate,
        ) -> chrono::LocalResult<Self::Offset> {
            chrono::LocalResult::None
        }
    }

    #[test]
    fn preset_when_text_speaks_the_pinned_grammar() {
        for minutes in TIMER_PRESETS_MIN {
            let text = preset_when_text(minutes);
            assert!(
                text.starts_with("in "),
                "the preset rides the in-grammar ({minutes}m)"
            );
            assert!(
                taskboard_domain::ReminderOffset::parse_text_form(&text["in ".len()..]).is_some(),
                "the preset re-parses through the domain grammar ({minutes}m)"
            );
        }
        assert_eq!(preset_when_text(60), "in 1h", "the hour form at 60");
        assert_eq!(preset_when_text(25), "in 25m");
        assert_eq!(
            TIMER_PRESETS_MIN,
            [1, 5, 10, 25, 60],
            "the D33-pinned ladder"
        );
    }

    #[test]
    fn compose_timer_at_round_trips_through_the_one_parser() {
        let now = Utc
            .with_ymd_and_hms(2030, 4, 1, 10, 0, 0)
            .single()
            .expect("now");
        // Today's remaining pick resolves to today's instant.
        let today_text = compose_timer_at(9 * 60 + 30, 0, now, &Utc).expect("composes");
        let today_when = parse_timer_when(&today_text, now, &Utc);
        assert_eq!(
            today_when,
            Some(taskboard_domain::AdhocWhen::At(
                Utc.with_ymd_and_hms(2030, 4, 1, 9, 30, 0)
                    .single()
                    .expect("t")
            )),
            "today pick composes the exact instant ({today_text})"
        );
        // Tomorrow's pick is +1 day's instant — an explicit day is
        // honored, no roll.
        let tomorrow_text = compose_timer_at(9 * 60 + 30, 1, now, &Utc).expect("composes");
        assert_eq!(
            parse_timer_when(&tomorrow_text, now, &Utc),
            Some(taskboard_domain::AdhocWhen::At(
                Utc.with_ymd_and_hms(2030, 4, 2, 9, 30, 0)
                    .single()
                    .expect("t")
            )),
            "tomorrow pick composes the +1-day instant"
        );
        // A past-today pick is still Some — an explicit choice is
        // honored (the At semantics fire next tick).
        assert!(
            compose_timer_at(8 * 60, 0, now, &Utc).is_some(),
            "a past-today pick composes — no silent day flip"
        );
    }

    #[test]
    fn compose_timer_at_folds_a_dst_gap_to_none() {
        let now = Utc
            .with_ymd_and_hms(2030, 4, 1, 10, 0, 0)
            .single()
            .expect("now");
        assert_eq!(
            compose_timer_at(9 * 60 + 30, 0, now, &RefusingZone),
            None,
            "the unresolvable local pick folds to None — never a guessed instant"
        );
    }

    #[test]
    fn timer_rows_carry_the_insistence_rung_verbatim() {
        let now = Utc::now();
        let normal_id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let alarm_id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mut escalation = alarm(alarm_id, "wake", now + TimeDelta::minutes(5));
        escalation.insistence = taskboard_domain::Insistence::Alarm;
        state.reminders.alarms.insert(
            normal_id,
            alarm(normal_id, "tea", now + TimeDelta::minutes(3)),
        );
        state.reminders.alarms.insert(alarm_id, escalation);
        let rows = timer_rows(&state, now);
        assert_eq!(
            rows.iter()
                .map(|row| (row.insistence, row.alarm))
                .collect::<Vec<_>>(),
            vec![
                (taskboard_domain::Insistence::Normal, normal_id),
                (taskboard_domain::Insistence::Alarm, alarm_id),
            ],
            "the rung rides the projection verbatim — no defaulting"
        );
    }

    // -- The break-rule roster (T-14, #797) -----------------------------

    /// The roster projects the board's rules in the CLI list's
    /// canonical `(threshold, id)` order, carries the rung and the
    /// roaming board's title verbatim, and filters to the scope board
    /// (`None` = every board).
    /// The break-rule fixtures' board row (the projection's shape; a
    /// mutable variant for the archive flips).
    fn insert_test_board(
        id: taskboard_domain::BoardId,
        title: &str,
        archived: bool,
        state: &mut AppState,
    ) {
        state.boards.insert(
            id,
            taskboard_domain::Board {
                id,
                remote: None,
                title: title.to_owned(),
                color: taskboard_domain::Color::new(""),
                archived,
                deleted: false,
                clocks: taskboard_domain::BoardClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    color: taskboard_domain::BoardClocks::epoch(),
                    archived: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
    }

    #[test]
    fn break_rule_rows_order_canonically_and_project_the_row_facts() {
        let mut state = AppState::default();
        let board_a = taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7());
        let board_b = taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7());
        insert_test_board(board_a, "home", false, &mut state);
        insert_test_board(board_b, "archived-home", true, &mut state);
        let slow = taskboard_domain::BreakRuleId::from_uuid(uuid::Uuid::now_v7());
        let fast = taskboard_domain::BreakRuleId::from_uuid(uuid::Uuid::now_v7());
        let foreign = taskboard_domain::BreakRuleId::from_uuid(uuid::Uuid::now_v7());
        // Insertion order deliberately opposed to the canonical order.
        state.reminders.break_rules.insert(
            slow,
            break_rule(slow, board_a, "long stretch", TimeDelta::minutes(90)),
        );
        let mut fast_rule = break_rule(fast, board_a, "quick pause", TimeDelta::minutes(5));
        fast_rule.insistence = taskboard_domain::Insistence::Alarm;
        state.reminders.break_rules.insert(fast, fast_rule);
        state.reminders.break_rules.insert(
            foreign,
            break_rule(foreign, board_b, "elsewhere", TimeDelta::minutes(1)),
        );

        let scoped = break_rule_rows(&state, Some(board_a));
        assert_eq!(
            scoped.iter().map(|row| row.rule).collect::<Vec<_>>(),
            vec![fast, slow],
            "the canonical (threshold, id) order, scoped to the board"
        );
        assert_eq!(
            scoped
                .iter()
                .map(|row| row.board_title.as_str())
                .collect::<Vec<_>>(),
            vec!["home", "home"],
            "the roaming board's title resolves at derivation"
        );
        assert_eq!(
            scoped.iter().map(|row| row.insistence).collect::<Vec<_>>(),
            vec![
                taskboard_domain::Insistence::Alarm,
                taskboard_domain::Insistence::Normal,
            ],
            "the rung rides the projection verbatim — no defaulting"
        );
        assert_eq!(
            scoped
                .iter()
                .map(|row| row.threshold.text_form())
                .collect::<Vec<_>>(),
            vec!["5m", "1h30m"],
            "the threshold phrase is the mint's canonical text form"
        );
        // The board-free aggregate rides `live_boards` (#1343 — the
        // habits fold's law): the archived board's rule contributes
        // nothing; unarchiving it brings the rule back.
        assert_eq!(
            break_rule_rows(&state, None).len(),
            2,
            "the board-free roster aggregates over the LIVE boards only"
        );
        let board_b_row = state.boards.get_mut(&board_b).expect("the board row");
        board_b_row.archived = false;
        assert_eq!(
            break_rule_rows(&state, None).len(),
            3,
            "unarchiving the board returns its rule to the aggregate"
        );
    }

    /// The #1343 pin mirrored on the habits-fold law: archiving the
    /// board holding a break rule removes the rule from the board-free
    /// Today roster (it stays on the board-scoped read — that scope
    /// names the board explicitly).
    #[test]
    fn an_archived_board_exits_the_board_free_break_rule_roster() {
        let mut state = AppState::default();
        let board = taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7());
        state.boards.insert(
            board,
            taskboard_domain::Board {
                id: board,
                remote: None,
                title: "home".to_owned(),
                color: taskboard_domain::Color::new(""),
                archived: false,
                deleted: false,
                clocks: taskboard_domain::BoardClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    color: taskboard_domain::BoardClocks::epoch(),
                    archived: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
        let rule_id = taskboard_domain::BreakRuleId::from_uuid(uuid::Uuid::now_v7());
        state.reminders.break_rules.insert(
            rule_id,
            break_rule(rule_id, board, "stretch", TimeDelta::minutes(30)),
        );
        assert_eq!(break_rule_rows(&state, None).len(), 1);
        state.boards.get_mut(&board).expect("the board").archived = true;
        assert!(
            break_rule_rows(&state, None).is_empty(),
            "the archived board's rule leaves the board-free roster"
        );
    }

    #[test]
    fn timer_rows_order_by_the_walked_occurrence_and_id() {
        let now = Utc::now();
        let early = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let late = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        // `early` fires sooner by base `fire_at` but a snooze chain
        // walks it past `late`'s — the *walked* occurrence orders.
        state
            .reminders
            .alarms
            .insert(early, alarm(early, "early", now + TimeDelta::hours(1)));
        state
            .reminders
            .alarms
            .insert(late, alarm(late, "late", now + TimeDelta::hours(2)));
        state.reminders.snoozes.insert(
            taskboard_domain::ReminderSnoozeKey {
                reminder: ReminderRef::Adhoc(early),
                occurrence: now + TimeDelta::hours(1),
            },
            now + TimeDelta::hours(3),
        );
        let rows = timer_rows(&state, now);
        assert_eq!(
            rows.iter().map(|r| r.alarm).collect::<Vec<_>>(),
            vec![late, early],
            "the snoozed alarm's walked occurrence orders it last"
        );

        // A tie on the walked occurrence breaks by id.
        let a = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let b = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        let mut state = AppState::default();
        state
            .reminders
            .alarms
            .insert(a, alarm(a, "a", now + TimeDelta::minutes(5)));
        state
            .reminders
            .alarms
            .insert(b, alarm(b, "b", now + TimeDelta::minutes(5)));
        let rows = timer_rows(&state, now);
        assert_eq!(
            rows.iter().map(|r| r.alarm).collect::<Vec<_>>(),
            vec![lo, hi]
        );
    }

    #[test]
    fn timer_rows_split_fired_from_awaiting_by_derivation() {
        let now = Utc::now();
        let id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        state
            .reminders
            .alarms
            .insert(id, alarm(id, "tea", now - TimeDelta::minutes(1)));
        // The fired-but-undelivered tick-boundary transient stays a row
        // (totality, D-P17); the label is carried verbatim.
        let rows = timer_rows(&state, now);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].alarm, id);
        assert_eq!(rows[0].label, "tea");

        // Delivered (awaiting): the row belongs to the notification
        // surface, never duplicated in the timers section.
        deliver_alarm(&mut state, id, now - TimeDelta::minutes(1));
        assert_eq!(timer_rows(&state, now), [] as [TimerRow; 0]);
    }

    #[test]
    fn awaiting_alarm_count_follows_the_fire_snooze_refire_script() {
        let now = Utc::now();
        let id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let base = now - TimeDelta::minutes(5);
        let mut state = AppState::default();
        state.reminders.alarms.insert(id, alarm(id, "tea", base));

        // Not yet delivered: not awaiting.
        assert_eq!(
            awaiting_alarm_count(&state, &defaults(), calendar(), now),
            0
        );

        // Fired + delivered: one awaiting row.
        deliver_alarm(&mut state, id, base);
        assert_eq!(
            awaiting_alarm_count(&state, &defaults(), calendar(), now),
            1
        );

        // Snoozed to a future target: the delivery keys the old
        // occurrence, the effective walked — the row leaves by
        // derivation.
        state.reminders.snoozes.insert(
            taskboard_domain::ReminderSnoozeKey {
                reminder: ReminderRef::Adhoc(id),
                occurrence: base,
            },
            now + TimeDelta::minutes(10),
        );
        assert_eq!(
            awaiting_alarm_count(&state, &defaults(), calendar(), now),
            0
        );

        // Delivered at the new target: awaiting again at that target.
        deliver_alarm(&mut state, id, now + TimeDelta::minutes(10));
        let later = now + TimeDelta::minutes(11);
        assert_eq!(
            awaiting_alarm_count(&state, &defaults(), calendar(), later),
            1
        );

        // Dismissed at the effective: gone for good.
        state
            .reminders
            .dismissals
            .insert(taskboard_domain::ReminderDismissal {
                reminder: ReminderRef::Adhoc(id),
                occurrence: now + TimeDelta::minutes(10),
                dismissed_at: later,
            });
        assert_eq!(
            awaiting_alarm_count(&state, &defaults(), calendar(), later),
            0
        );
    }

    #[test]
    fn awaiting_alarm_counts_task_rows_never() {
        let now = Utc::now();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let ruled = TaskId::from_uuid(uuid::Uuid::now_v7());
        let rule_id = taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mut t = task(ruled, stack, 0);
        t.duedate = Some(now - TimeDelta::hours(1));
        state.tasks.insert(ruled, t);
        state.reminders.rules.insert(
            rule_id,
            taskboard_domain::ReminderRule {
                insistence: taskboard_domain::Insistence::Normal,
                id: rule_id,
                task: ruled,
                kind: taskboard_domain::ReminderKind::DueOffset(ReminderOffset::at_due()),
                created_at: now,
                updated_at: now,
                by: None,
            },
        );
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Rule(rule_id),
                occurrence: now - TimeDelta::hours(1),
                delivered_at: now,
            });
        assert_eq!(
            notification_rows(&state, &defaults(), calendar(), now).len(),
            1,
            "the task row renders on the surface"
        );
        assert_eq!(
            awaiting_alarm_count(&state, &defaults(), calendar(), now),
            0,
            "task-anchored rows never count as awaiting alarms"
        );
    }

    #[test]
    fn timer_chip_hides_while_empty_and_names_the_nearest() {
        let now = Utc::now();
        let state = AppState::default();
        assert_eq!(timer_chip(&state), None, "no live alarm, no chip");

        let near = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let far = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        state
            .reminders
            .alarms
            .insert(far, alarm(far, "far", now + TimeDelta::hours(2)));
        state
            .reminders
            .alarms
            .insert(near, alarm(near, "near", now + TimeDelta::minutes(2)));
        assert_eq!(
            timer_chip(&state),
            Some(TimerChip {
                alarm: near,
                label: "near".to_owned(),
                effective: now + TimeDelta::minutes(2),
            })
        );

        // An awaiting-only map still yields a chip (the chip says
        // "now"; the surface owns the row).
        state.reminders.alarms.clear();
        let fired = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        state
            .reminders
            .alarms
            .insert(fired, alarm(fired, "fired", now - TimeDelta::minutes(1)));
        assert_eq!(
            timer_chip(&state),
            Some(TimerChip {
                alarm: fired,
                label: "fired".to_owned(),
                effective: now - TimeDelta::minutes(1),
            })
        );
    }

    /// A closed-or-open time entry fixture (DR-5/4): planner-shaped —
    /// stamps from the same instant, never inverted.
    fn entry(
        id: taskboard_domain::TimeEntryId,
        task: TaskId,
        title: &str,
        start: DateTime<Utc>,
        end: Option<DateTime<Utc>>,
    ) -> taskboard_domain::TimeEntry {
        taskboard_domain::TimeEntry {
            id,
            task,
            task_title: title.to_owned(),
            start,
            end,
            created_at: start,
            updated_at: end.unwrap_or(start),
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    /// DR-5/4 — the chip's pick: hidden while the tracking map holds
    /// only closed rows, naming the `newest_open` entry (with the
    /// domain's id tie-break) otherwise, carrying the title snapshot.
    #[test]
    fn tracking_chip_picks_the_newest_open_entry() {
        let now = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        let state = AppState::default();
        assert_eq!(tracking_chip(&state), None, "no entries, no chip");

        let task = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        // A closed row never chips.
        let closed = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
        state.tracking.entries.insert(
            closed,
            entry(closed, task, "closed", now - TimeDelta::hours(2), Some(now)),
        );
        assert_eq!(tracking_chip(&state), None, "closed-only, no chip");

        let early = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
        let late = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
        let tie_low = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::from_u128(1));
        let tie_high = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::from_u128(2));
        state.tracking.entries.insert(
            early,
            entry(early, task, "early", now - TimeDelta::minutes(30), None),
        );
        state.tracking.entries.insert(
            late,
            entry(late, task, "late", now - TimeDelta::minutes(5), None),
        );
        assert_eq!(
            tracking_chip(&state),
            Some(TrackingChip {
                subject: RowSubject::Task(task),
                title: "late".to_owned(),
                start: now - TimeDelta::minutes(5),
            }),
            "the most-recently-started open entry"
        );

        // The same-start tie-break: the greater entry id wins, and the
        // chip and the shared open-task pick agree.
        state.tracking.entries.remove(&late);
        state.tracking.entries.insert(
            tie_low,
            entry(tie_low, task, "tie-low", now - TimeDelta::minutes(5), None),
        );
        state.tracking.entries.insert(
            tie_high,
            entry(
                tie_high,
                task,
                "tie-high",
                now - TimeDelta::minutes(5),
                None,
            ),
        );
        assert_eq!(
            tracking_open_task(&state),
            Some(task),
            "one shared derivation for chip and badge"
        );
        assert_eq!(
            tracking_chip(&state).map(|chip| chip.title),
            Some("tie-high".to_owned()),
            "the id tie-break mirrors the domain's newest_open"
        );
    }

    /// DR-5/4 — the elapsed phrase's minute buckets (D-T17): the
    /// sub-minute bucket renders the honest zero, the edges follow
    /// `duration_bucket`'s tested contract, and a skew-produced
    /// inverted span clamps to the zero.
    #[test]
    fn open_elapsed_phrase_buckets_the_past_direction() {
        let now = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        assert_eq!(open_elapsed_phrase(now, now), "0m");
        assert_eq!(open_elapsed_phrase(now - TimeDelta::seconds(59), now), "0m");
        assert_eq!(
            open_elapsed_phrase(now - TimeDelta::minutes(12), now),
            "12m"
        );
        assert_eq!(open_elapsed_phrase(now - TimeDelta::minutes(60), now), "1h");
        assert_eq!(open_elapsed_phrase(now - TimeDelta::hours(25), now), "1d");
        assert_eq!(
            open_elapsed_phrase(now + TimeDelta::minutes(5), now),
            "0m",
            "an inverted span contributes nothing"
        );
    }

    /// DR-5/4 — the kiosk gate (D-T16): the gate empties the ACTION;
    /// the display decision is not this function's.
    #[test]
    fn the_kiosk_gate_empties_the_action_only() {
        assert!(tracking_chip_action_visible(false));
        assert!(!tracking_chip_action_visible(true));
    }

    /// DR-5/4 — the badge's visibility: exactly the open entry's card.
    #[test]
    fn the_tracking_badge_visible_only_on_the_open_entrys_card() {
        let tracked = TaskId::from_uuid(uuid::Uuid::now_v7());
        let other = TaskId::from_uuid(uuid::Uuid::now_v7());
        assert!(tracking_badge_visible(Some(tracked), tracked));
        assert!(!tracking_badge_visible(Some(tracked), other));
        assert!(
            !tracking_badge_visible(None, tracked),
            "nothing open, no badge"
        );
    }

    /// DR-5/4 — the detail verb: Stop while the subject holds the
    /// open entry, Start otherwise — including a completed subject
    /// (R-8 is the engine's ruling, not a UI gate), and `None` with
    /// no subject.
    #[test]
    fn detail_tracking_verb_follows_the_shared_pick_without_a_done_gate() {
        let now = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        let tracked = TaskId::from_uuid(uuid::Uuid::now_v7());
        let other = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let open = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
        state.tracking.entries.insert(
            open,
            entry(open, tracked, "tracked", now - TimeDelta::minutes(5), None),
        );

        assert_eq!(detail_tracking_verb(&state, None), None);
        assert_eq!(
            detail_tracking_verb(&state, Some(tracked)),
            Some(TrackDetail::Stop)
        );
        // The verb reads only the open-entry pick — a subject without
        // one (fresh or completed alike) is Start; R-8's done-gate is
        // the engine's ruling, never a UI gate.
        assert_eq!(
            detail_tracking_verb(&state, Some(other)),
            Some(TrackDetail::Start)
        );
    }

    /// r4 D17 — the summary reduction sums only the subject's entries;
    /// another task's history is excluded.
    #[test]
    fn tracked_total_applies_the_work_filter() {
        // The D-11 ruling (DR-5): respite counts against the work
        // streak, never toward effort — the detail view's total is
        // Work-only, matching `work_in_window`'s semantics.
        let now = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        let subject = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mint = |kind| {
            let id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
            (
                id,
                taskboard_domain::TimeEntry {
                    kind,
                    ..entry(id, subject, "t", now - TimeDelta::minutes(30), Some(now))
                },
            )
        };
        let (work_id, work) = mint(taskboard_domain::tracking::TimeEntryKind::Work);
        state.tracking.entries.insert(work_id, work);
        let (respite_id, respite) = mint(taskboard_domain::tracking::TimeEntryKind::Respite);
        state.tracking.entries.insert(respite_id, respite);

        assert_eq!(
            tracked_total(&state, subject, now),
            TrackedTotal {
                hours: 0,
                minutes: 30,
                seconds: 0,
            },
            "the respite entry never inflates the total"
        );
    }

    #[test]
    fn tracked_total_sums_only_the_subjects_entries() {
        let now = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        let subject = TaskId::from_uuid(uuid::Uuid::now_v7());
        let other = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mint = |task: TaskId, start: DateTime<Utc>, end: Option<DateTime<Utc>>| {
            let id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
            (id, entry(id, task, "t", start, end))
        };
        let (id, e) = mint(
            subject,
            now - TimeDelta::minutes(30),
            Some(now - TimeDelta::minutes(10)),
        );
        state.tracking.entries.insert(id, e);
        let (id, e) = mint(other, now - TimeDelta::hours(5), Some(now));
        state.tracking.entries.insert(id, e);

        assert_eq!(
            tracked_total(&state, subject, now),
            TrackedTotal {
                hours: 0,
                minutes: 20,
                seconds: 0,
            },
            "the other task's 5h entry is excluded"
        );
    }

    /// r4 D17 — an open entry's elapsed-to-now lands in the parts
    /// (the running timer's accrual).
    #[test]
    fn tracked_total_includes_an_open_entrys_elapsed() {
        let start = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        let now = start + TimeDelta::seconds(90);
        let subject = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
        state
            .tracking
            .entries
            .insert(id, entry(id, subject, "t", start, None));

        assert_eq!(
            tracked_total(&state, subject, now),
            TrackedTotal {
                hours: 0,
                minutes: 1,
                seconds: 30,
            },
        );
    }

    /// r4 D17 — a degenerate/inverted span contributes zero (the
    /// domain clamp, pinned through the helper); the total is never
    /// negative.
    #[test]
    fn tracked_total_never_goes_negative_on_a_degenerate_span() {
        let now = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        let subject = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
        // Inverted: start after the claimed end.
        state.tracking.entries.insert(
            id,
            entry(id, subject, "t", now, Some(now - TimeDelta::hours(1))),
        );

        assert_eq!(
            tracked_total(&state, subject, now),
            TrackedTotal::default(),
            "the clamp pins the span at zero"
        );
    }

    /// r4 D17 — no entries at all is the honest zero.
    #[test]
    fn tracked_total_without_entries_is_the_zero() {
        let now = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        let subject = TaskId::from_uuid(uuid::Uuid::now_v7());
        let state = AppState::default();
        assert_eq!(tracked_total(&state, subject, now), TrackedTotal::default());
    }

    /// r4 D17 — the second-precision contract, numerically exact:
    /// seconds survive the minute rounding.
    #[test]
    fn tracked_total_reduces_with_second_precision() {
        let now = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        let subject = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mint = |start: DateTime<Utc>, end: Option<DateTime<Utc>>| {
            let id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
            (id, entry(id, subject, "t", start, end))
        };
        // 3661 s = 1h 1m 1s.
        let (id, e) = mint(now - TimeDelta::seconds(3661), Some(now));
        state.tracking.entries.insert(id, e);
        assert_eq!(
            tracked_total(&state, subject, now),
            TrackedTotal {
                hours: 1,
                minutes: 1,
                seconds: 1,
            },
        );

        // 59 s stays seconds; 90 s → 1m 30s.
        let mut state = AppState::default();
        let (id, e) = mint(now - TimeDelta::seconds(59), Some(now));
        state.tracking.entries.insert(id, e);
        let (id, e) = mint(
            now - TimeDelta::seconds(90),
            Some(now - TimeDelta::seconds(59)),
        );
        state.tracking.entries.insert(id, e);
        assert_eq!(
            tracked_total(&state, subject, now),
            TrackedTotal {
                hours: 0,
                minutes: 1,
                seconds: 30,
            },
        );
    }

    /// r4 D17 — the phrase glue: structural only (the numeric parts
    /// carry the precision contract). Deterministic, non-empty for
    /// every triple, the zero rendering distinct from 1 s, and the
    /// segment count grows as parts enter.
    #[test]
    fn tracked_total_phrase_glue_is_deterministic_and_zero_canonical() {
        let zero = TrackedTotal::default();
        let one_second = TrackedTotal {
            hours: 0,
            minutes: 0,
            seconds: 1,
        };
        assert_eq!(tracked_total_phrase(&zero), tracked_total_phrase(&zero));
        assert_ne!(
            tracked_total_phrase(&zero),
            tracked_total_phrase(&one_second),
            "the canonical zero is distinct from one second"
        );
        for total in [
            zero,
            one_second,
            TrackedTotal {
                hours: 0,
                minutes: 2,
                seconds: 5,
            },
            TrackedTotal {
                hours: 1,
                minutes: 23,
                seconds: 45,
            },
        ] {
            let phrase = tracked_total_phrase(&total);
            assert_ne!(phrase, "", "every part triple renders non-empty");
            assert_eq!(
                tracked_total_phrase(&total),
                phrase,
                "the glue is deterministic"
            );
            assert!(
                phrase.ends_with('s'),
                "seconds always render (structural tail)"
            );
        }
        // Segment count grows as parts enter (structural, not textual).
        let segments = |phrase: &str| phrase.split(' ').count();
        assert_eq!(
            segments(&tracked_total_phrase(&one_second)),
            1,
            "sub-minute renders one segment"
        );
        assert_eq!(
            segments(&tracked_total_phrase(&TrackedTotal {
                hours: 0,
                minutes: 2,
                seconds: 5,
            })),
            2,
            "a minute enters a segment"
        );
        assert_eq!(
            segments(&tracked_total_phrase(&TrackedTotal {
                hours: 1,
                minutes: 23,
                seconds: 45,
            })),
            3,
            "an hour enters a segment"
        );
    }

    /// DR-5/4 — the anchor table grows `track_start`: task rows only;
    /// an Adhoc row never renders Start Task.
    #[test]
    fn awaiting_row_buttons_offer_track_start_on_task_anchors_only() {
        let task = TaskId::from_uuid(uuid::Uuid::now_v7());
        let alarm = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let task_row = awaiting_row_buttons(taskboard_domain::ReminderAnchor::Task(task));
        assert!(task_row.track_start);
        let alarm_row = awaiting_row_buttons(taskboard_domain::ReminderAnchor::Alarm(alarm));
        assert!(!alarm_row.track_start);
    }

    #[test]
    fn offset_validity_follows_the_domain_parser() {
        // (r4 D27) Tri-state: empty neutral, the domain grammar's
        // forms valid, junk invalid — the predicate calls the
        // authoritative parser.
        assert_eq!(offset_validity(""), None);
        assert_eq!(offset_validity("   "), None);
        assert_eq!(offset_validity("45m"), Some(true));
        assert_eq!(offset_validity("3h"), Some(true));
        assert_eq!(offset_validity("2d"), Some(true));
        // The domain grammar's units are s | m | h | d — weeks are
        // not the offset grammar (the due relative arm's `+1w` is a
        // different grammar; recorded so the hints stay honest).
        assert_eq!(offset_validity("1w"), Some(false));
        assert_eq!(offset_validity("30s"), Some(true));
        assert_eq!(offset_validity("soon"), Some(false));
        assert_eq!(offset_validity("45x"), Some(false));
    }

    #[test]
    fn rule_list_hint_names_the_muted_state() {
        // Rule-less: empty regardless of mute (nothing to hint).
        assert_eq!(rule_list_hint(0, false), "");
        assert_eq!(rule_list_hint(0, true), "");
        // Armed rules: the derived-fact hint.
        assert_ne!(rule_list_hint(2, false), "");
        // Muted: the indicator is the hint (F25's ranked cause made
        // visible — no silent staleness).
        assert_ne!(rule_list_hint(2, true), "");
        assert_ne!(rule_list_hint(2, true), rule_list_hint(2, false));
    }

    #[test]
    fn countdown_parts_decompose_clamp_and_roundtrip() {
        use super::countdown_parts;
        let now = Utc.with_ymd_and_hms(2026, 11, 3, 9, 0, 0).unwrap();
        let effective = Utc.with_ymd_and_hms(2026, 11, 5, 11, 3, 41).unwrap();
        let parts = countdown_parts(effective, now);
        // 2d 2h 3m 41s.
        assert_eq!(
            (parts.days, parts.hours, parts.minutes, parts.seconds),
            (2, 2, 3, 41),
            "the d/h/m/s decomposition"
        );
        assert_eq!(
            parts.total_seconds(),
            (effective - now).num_seconds(),
            "round-trip"
        );
        // The fired-undelivered transient clamps at zero.
        let past = countdown_parts(now - TimeDelta::hours(3), now);
        assert_eq!(
            (past.days, past.hours, past.minutes, past.seconds),
            (0, 0, 0, 0)
        );
        // Segment counts stay below each unit's ceiling by construction.
        let parts2 = countdown_parts(now + TimeDelta::seconds(59), now);
        assert_eq!(
            (parts2.days, parts2.hours, parts2.minutes, parts2.seconds),
            (0, 0, 0, 59)
        );
    }

    #[test]
    fn iso_local_fire_time_roundtrips_in_the_injected_tz() {
        use super::iso_local_fire_time;
        let instant = Utc.with_ymd_and_hms(2026, 11, 2, 9, 30, 0).unwrap();
        // A fixed offset: the local wall form re-parses to the same
        // instant (structural round-trip, not a label pin).
        let tz = chrono::FixedOffset::east_opt(2 * 3_600).unwrap();
        let text = iso_local_fire_time(instant, &tz);
        let parsed =
            chrono::NaiveDateTime::parse_from_str(&text, "%Y-%m-%d %H:%M:%S").expect("parses");
        let back = tz.from_local_datetime(&parsed).single().expect("resolves");
        assert_eq!(
            back.with_timezone(&Utc),
            instant,
            "the local form round-trips"
        );
        // The +02 wall clock is two hours ahead of UTC.
        assert_eq!(text, "2026-11-02 11:30:00");
    }

    #[test]
    fn rule_row_texts_project_per_kind_and_derive_armed() {
        use super::{RULE_ROW_UNARMED, countdown_text, iso_local_fire_time, rule_row_texts};
        let now = Utc.with_ymd_and_hms(2026, 11, 3, 9, 0, 0).unwrap();
        let tz = chrono::FixedOffset::east_opt(0).unwrap();
        let effective = Utc.with_ymd_and_hms(2026, 11, 3, 11, 3, 41).unwrap();
        let task_id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(2));
        // An At row: the countdown + the fixed local fire time, always
        // armed (no due date involved).
        let at_rule = taskboard_domain::ReminderRule {
            insistence: taskboard_domain::Insistence::Normal,
            id: taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(1)),
            task: task_id,
            kind: taskboard_domain::ReminderKind::At(
                taskboard_domain::AtInstant::whole_second(effective).unwrap(),
            ),
            created_at: now,
            updated_at: now,
            by: None,
        };
        let texts = rule_row_texts(&at_rule, None, now, &tz);
        assert!(texts.armed, "an At row is armed regardless of due date");
        assert_eq!(texts.primary, countdown_text(effective, now));
        assert_eq!(
            texts.detail,
            format!("@ {}", iso_local_fire_time(effective, &tz))
        );
        // An unarmed DueOffset row: the explicit state, never silent —
        // and armed = false derives from the missing due date.
        let offset_rule = taskboard_domain::ReminderRule {
            id: taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(3)),
            kind: taskboard_domain::ReminderKind::DueOffset(
                taskboard_domain::ReminderOffset::before(TimeDelta::try_minutes(-10).unwrap())
                    .unwrap(),
            ),
            ..at_rule.clone()
        };
        let texts = rule_row_texts(&offset_rule, None, now, &tz);
        assert!(!texts.armed, "a due-less offset row is not armed");
        assert_eq!(texts.primary, RULE_ROW_UNARMED);
        assert_eq!(texts.detail, "");
        // The same rule with a due date: armed — the authored offset
        // plus the effective fire instant.
        let duedate = Utc.with_ymd_and_hms(2026, 11, 3, 10, 0, 0).unwrap();
        let texts = rule_row_texts(&offset_rule, Some(duedate), now, &tz);
        assert!(texts.armed);
        assert_eq!(
            texts.primary,
            taskboard_domain::ReminderOffset::before(TimeDelta::try_minutes(-10).unwrap())
                .unwrap()
                .text_form()
        );
        assert_eq!(
            texts.detail,
            format!(
                "fires {}",
                iso_local_fire_time(
                    duedate
                        .checked_add_signed(TimeDelta::try_minutes(-10).unwrap())
                        .unwrap(),
                    &tz
                )
            )
        );
    }

    #[test]
    fn parse_rule_when_dispatches_the_three_forms() {
        use super::{RuleWhen, parse_rule_when};
        let now = Utc.with_ymd_and_hms(2026, 11, 3, 9, 0, 0).unwrap();
        let tz = chrono::FixedOffset::east_opt(0).unwrap();
        // Bare: the due-anchored parity anchor.
        assert_eq!(
            parse_rule_when("10m", now, &tz),
            Some(RuleWhen::DueOffset(
                taskboard_domain::ReminderOffset::before(TimeDelta::try_minutes(-10).unwrap())
                    .unwrap()
            ))
        );
        // in/at: the absolute kind, carried as AdhocWhen verbatim.
        assert_eq!(
            parse_rule_when("in 2h", now, &tz),
            Some(RuleWhen::At(taskboard_domain::AdhocWhen::In(
                TimeDelta::try_hours(2).unwrap()
            )))
        );
        assert_eq!(
            parse_rule_when("at 2030-04-01T05:00:00Z", now, &tz),
            Some(RuleWhen::At(taskboard_domain::AdhocWhen::At(
                Utc.with_ymd_and_hms(2030, 4, 1, 5, 0, 0).unwrap()
            )))
        );
        // The `at HH:MM` form resolves in the injected tz (the
        // structural instant, not a label).
        match parse_rule_when("at 17:00", now, &tz) {
            Some(RuleWhen::At(taskboard_domain::AdhocWhen::At(instant))) => {
                assert_eq!(
                    instant,
                    Utc.with_ymd_and_hms(2026, 11, 3, 17, 0, 0).unwrap()
                );
            }
            other => panic!("expected At(At), got {other:?}"),
        }
        // The miss classes: non-positive in-magnitude, unknown prefix,
        // bare garbage, empty.
        assert_eq!(parse_rule_when("in -10m", now, &tz), None);
        assert_eq!(parse_rule_when("in", now, &tz), None);
        assert_eq!(parse_rule_when("soon 10m", now, &tz), None);
        assert_eq!(parse_rule_when("soon", now, &tz), None);
        assert_eq!(parse_rule_when("", now, &tz), None);
    }

    #[test]
    fn rule_when_validity_follows_the_rule_grammar() {
        use super::rule_when_validity;
        let now = Utc.with_ymd_and_hms(2026, 11, 3, 9, 0, 0).unwrap();
        let tz = chrono::FixedOffset::east_opt(0).unwrap();
        assert_eq!(rule_when_validity("", now, &tz), None);
        assert_eq!(rule_when_validity("   ", now, &tz), None);
        assert_eq!(rule_when_validity("45m", now, &tz), Some(true));
        assert_eq!(rule_when_validity("in 2h", now, &tz), Some(true));
        assert_eq!(rule_when_validity("at 17:00", now, &tz), Some(true));
        assert_eq!(rule_when_validity("soon", now, &tz), Some(false));
        assert_eq!(rule_when_validity("in", now, &tz), Some(false));
    }

    #[test]
    fn timer_when_validity_follows_the_timer_grammar() {
        // (r4 D27) The injected-tz probe over parse_timer_when's own
        // refusal discipline.
        let now = Utc.with_ymd_and_hms(2030, 1, 31, 12, 0, 0).unwrap();
        assert_eq!(timer_when_validity("", now, &Utc), None);
        assert_eq!(timer_when_validity("   ", now, &Utc), None);
        assert_eq!(timer_when_validity("in 10m", now, &Utc), Some(true));
        assert_eq!(timer_when_validity("at 13:30", now, &Utc), Some(true));
        assert_eq!(timer_when_validity("at 2030-02-01", now, &Utc), Some(true));
        assert_eq!(timer_when_validity("soon", now, &Utc), Some(false));
        assert_eq!(timer_when_validity("in", now, &Utc), Some(false));
        assert_eq!(timer_when_validity("at 25:00", now, &Utc), Some(false));
    }

    #[test]
    fn parse_timer_when_accepts_the_in_and_at_forms() {
        let now = Utc.with_ymd_and_hms(2026, 10, 27, 10, 0, 0).unwrap();
        let tz = chrono::FixedOffset::east_opt(2 * 3600).unwrap();

        assert_eq!(
            parse_timer_when("in 3m", now, &tz),
            Some(taskboard_domain::AdhocWhen::In(TimeDelta::minutes(3)))
        );
        assert_eq!(
            parse_timer_when("in 1h30m", now, &tz),
            Some(taskboard_domain::AdhocWhen::In(
                TimeDelta::hours(1) + TimeDelta::minutes(30)
            ))
        );
        // RFC-3339 any-offset parses to the exact instant.
        assert_eq!(
            parse_timer_when("at 2026-10-28T05:00:00Z", now, &tz),
            Some(taskboard_domain::AdhocWhen::At(
                Utc.with_ymd_and_hms(2026, 10, 28, 5, 0, 0).unwrap()
            ))
        );
        // Bare date: host-local midnight (00:00+02:00 → 22:00Z the
        // day before).
        assert_eq!(
            parse_timer_when("at 2026-10-28", now, &tz),
            Some(taskboard_domain::AdhocWhen::At(
                Utc.with_ymd_and_hms(2026, 10, 27, 22, 0, 0).unwrap()
            ))
        );
    }

    #[test]
    fn parse_timer_when_rolls_a_past_bare_time_to_tomorrow() {
        let evening = Utc.with_ymd_and_hms(2026, 10, 27, 20, 0, 0).unwrap();
        let morning = Utc.with_ymd_and_hms(2026, 10, 27, 6, 0, 0).unwrap();
        let tz = chrono::FixedOffset::east_opt(2 * 3600).unwrap();

        // 09:30 local with now 22:00 local ⇒ tomorrow 09:30.
        assert_eq!(
            parse_timer_when("at 09:30", evening, &tz),
            Some(taskboard_domain::AdhocWhen::At(
                Utc.with_ymd_and_hms(2026, 10, 28, 7, 30, 0).unwrap()
            ))
        );
        // now 08:00 local ⇒ today 09:30.
        assert_eq!(
            parse_timer_when("at 09:30", morning, &tz),
            Some(taskboard_domain::AdhocWhen::At(
                Utc.with_ymd_and_hms(2026, 10, 27, 7, 30, 0).unwrap()
            ))
        );
        // The seconds form parses; a time exactly now rolls (≤ now).
        assert_eq!(
            parse_timer_when("at 22:00:00", evening, &tz),
            Some(taskboard_domain::AdhocWhen::At(
                Utc.with_ymd_and_hms(2026, 10, 28, 20, 0, 0).unwrap()
            ))
        );
    }

    #[test]
    fn parse_habit_quota_mints_through_the_structural_zero_refusal() {
        // (round-7 D-7.2) Empty is the field's default: it commits as
        // 1 — never a refusal.
        assert_eq!(
            parse_habit_quota(""),
            Ok(taskboard_domain::NonZeroCount::new(1).unwrap())
        );
        assert_eq!(
            parse_habit_quota(" 3 "),
            Ok(taskboard_domain::NonZeroCount::new(3).unwrap())
        );
        // Zero is refused by the mint (the structural refusal), never
        // a string comparison.
        assert_eq!(parse_habit_quota("0"), Err(QuotaParseError::Zero));
        assert_eq!(parse_habit_quota("junk"), Err(QuotaParseError::NotANumber));
        assert_eq!(parse_habit_quota("-1"), Err(QuotaParseError::NotANumber));
        assert_eq!(
            parse_habit_quota("4294967296"),
            Err(QuotaParseError::OutOfRange)
        );
    }

    #[test]
    fn habit_quota_validity_is_total_and_hints_every_refusal() {
        // (round-7 D-7.2) The untouched field is the silent default.
        assert_eq!(habit_quota_validity(""), (QuotaValidity::Neutral, ""));
        assert_eq!(habit_quota_validity("2"), (QuotaValidity::Valid, ""));
        for raw in ["0", "junk", "99999999999999"] {
            let (validity, hint) = habit_quota_validity(raw);
            assert_eq!(validity, QuotaValidity::Invalid);
            // Every refusal carries a hint (a structural fact — the
            // tests never assert hint text).
            assert_ne!(hint, "");
        }
        // The hint mapping is total over the error enum.
        for error in [
            QuotaParseError::NotANumber,
            QuotaParseError::OutOfRange,
            QuotaParseError::Zero,
        ] {
            assert_ne!(habit_quota_error_hint(error), "");
        }
    }

    #[test]
    fn parse_timer_when_rejects_every_malformed_class() {
        let now = Utc.with_ymd_and_hms(2026, 10, 27, 10, 0, 0).unwrap();
        let tz = chrono::FixedOffset::east_opt(0).unwrap();
        for raw in [
            "",
            "in",
            "in 0s",
            "in -3m",
            "in 3x",
            "3m",
            "at",
            "at not-a-time",
            "at 25:00",
            "soon 3m",
        ] {
            assert_eq!(
                parse_timer_when(raw, now, &tz),
                None,
                "{raw:?} must not parse"
            );
        }
    }

    proptest! {
        /// The `in` form's positivity property (D-P8): whatever the
        /// magnitude text, the parse is `None` or a strictly positive
        /// `In` — the domain's `InvalidAdhocWhen` never crosses the
        /// seam.
        #[test]
        fn the_in_form_never_mints_a_nonpositive_duration(
            components in proptest::collection::vec(
                (1u64..1_000, proptest::sample::select(vec!["s", "m", "h", "d"])),
                1..4,
            ),
        ) {
            let now = Utc.with_ymd_and_hms(2026, 10, 27, 10, 0, 0).unwrap();
            let tz = chrono::FixedOffset::east_opt(0).unwrap();
            let mut magnitude = String::new();
            for (n, unit) in &components {
                magnitude.push_str(&n.to_string());
                magnitude.push_str(unit);
            }
            match parse_timer_when(&format!("in {magnitude}"), now, &tz) {
                None => {}
                Some(taskboard_domain::AdhocWhen::In(d)) => assert!(d > TimeDelta::zero()),
                Some(other) => panic!("the in form minted {other:?}"),
            }
        }
    }

    #[test]
    fn awaiting_row_buttons_follow_the_anchor_table() {
        let task_anchor =
            taskboard_domain::ReminderAnchor::Task(TaskId::from_uuid(uuid::Uuid::now_v7()));
        let alarm_anchor = taskboard_domain::ReminderAnchor::Alarm(
            taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7()),
        );
        // Task rows keep all five task-shaped affordances, no cancel.
        assert_eq!(
            awaiting_row_buttons(task_anchor),
            AwaitingButtons {
                dismiss: true,
                done: true,
                snooze: true,
                mute: true,
                cancel: false,
                track_start: true,
            }
        );
        // Alarm rows: Dismiss / Snooze / Cancel — no Mark Done (no
        // task), no Mute (mute is task-shaped), no Start Task.
        assert_eq!(
            awaiting_row_buttons(alarm_anchor),
            AwaitingButtons {
                dismiss: true,
                done: false,
                snooze: true,
                mute: false,
                cancel: true,
                track_start: false,
            }
        );
    }

    #[test]
    fn notification_phrase_buckets_the_elapsed_time() {
        let now = Utc::now();
        assert_eq!(notification_phrase(now, now), "fired now");
        // Structural facts only (AGENTS §5): past-direction at every
        // bucket, monotone wording, never a future tense.
        let past = notification_phrase(now - TimeDelta::hours(2), now);
        assert!(past.starts_with("fired ") && past.ends_with(" ago"));
        assert_ne!(past, notification_phrase(now - TimeDelta::hours(3), now));
    }

    #[test]
    fn alarm_window_rows_follow_the_domain_view_filtered_to_alarm() {
        let now = Utc::now();
        let id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mut tea = alarm(id, "tea", now - TimeDelta::minutes(1));
        tea.insistence = taskboard_domain::Insistence::Alarm;
        state.reminders.alarms.insert(id, tea);
        // A normal-insistence alarm alongside: filtered out.
        let normal = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        state
            .reminders
            .alarms
            .insert(normal, alarm(normal, "quiet", now - TimeDelta::minutes(1)));
        // Both delivered (awaiting).
        deliver_alarm(&mut state, id, now - TimeDelta::minutes(1));
        deliver_alarm(&mut state, normal, now - TimeDelta::minutes(1));

        let rows = alarm_window_rows(&state, &defaults(), calendar(), now);
        assert_eq!(rows.len(), 1, "only the alarm-insistent row survives");
        assert_eq!(rows[0].alarm, Some(id));
        assert_eq!(rows[0].task, None, "an alarm row carries no task target");
        assert_eq!(rows[0].title, "tea");
        assert_eq!(
            rows[0].reminder,
            ReminderRef::Adhoc(id),
            "the commands carry the reminder ref"
        );
        assert!(alarm_window_open(&rows));

        // A dismissed alarm leaves the set.
        state
            .reminders
            .dismissals
            .insert(taskboard_domain::ReminderDismissal {
                reminder: ReminderRef::Adhoc(id),
                occurrence: now - TimeDelta::minutes(1),
                dismissed_at: now,
            });
        let rows = alarm_window_rows(&state, &defaults(), calendar(), now);
        assert_eq!(rows.len(), 0, "dismissed is gone for good");
        assert!(!alarm_window_open(&rows));
    }

    #[test]
    fn attention_is_the_gained_edge() {
        let a = AlarmRow {
            alarm: Some(taskboard_domain::AdhocAlarmId::from_uuid(
                uuid::Uuid::now_v7(),
            )),
            task: None,
            reminder: ReminderRef::Default(TaskId::from_uuid(uuid::Uuid::now_v7())),
            occurrence: Utc::now(),
            title: "a".into(),
        };
        let mut b = a.clone();
        b.alarm = Some(taskboard_domain::AdhocAlarmId::from_uuid(
            uuid::Uuid::now_v7(),
        ));
        b.occurrence = Utc::now();

        let a_slice = std::slice::from_ref(&a);
        assert!(attention_due(a_slice, &[]), "empty -> non-empty gains");
        assert!(!attention_due(a_slice, a_slice), "same set: no edge");
        assert!(attention_due(&[a.clone(), b], a_slice), "b is new");
        assert!(
            !attention_due(&[], a_slice),
            "drained: the window closes, no attention"
        );
    }

    /// The Decision 26.5 fixture: an Alarm-insistent explicit rule on
    /// an open task (delivered — the awaiting task payload), a
    /// Normal-insistence rule on a second task (the insistence-leg
    /// control, never listed), and the Alarm-rung tea alarm (the
    /// alarm-anchored twin). Returns the ids the assertions name.
    fn alarm_insistent_rule_state() -> (
        AppState,
        TaskId,
        taskboard_domain::ReminderRuleId,
        chrono::DateTime<Utc>,
        taskboard_domain::AdhocAlarmId,
        chrono::DateTime<Utc>,
    ) {
        let now = Utc::now();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let watched = TaskId::from_uuid(uuid::Uuid::now_v7());
        let rule_id = taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::now_v7());
        let occurrence = now - TimeDelta::hours(1);
        let mut state = AppState::default();
        let mut t = task(watched, stack, 0);
        t.duedate = Some(occurrence);
        state.tasks.insert(watched, t);
        state.reminders.rules.insert(
            rule_id,
            taskboard_domain::ReminderRule {
                insistence: taskboard_domain::Insistence::Alarm,
                id: rule_id,
                task: watched,
                kind: taskboard_domain::ReminderKind::DueOffset(ReminderOffset::at_due()),
                created_at: now,
                updated_at: now,
                by: None,
            },
        );
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Rule(rule_id),
                occurrence,
                delivered_at: occurrence,
            });
        // A Normal-insistence rule on a second task: never listed
        // (the insistence leg stays).
        let quiet = TaskId::from_uuid(uuid::Uuid::now_v7());
        let quiet_rule = taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::now_v7());
        let quiet_occurrence = now - TimeDelta::minutes(50);
        let mut quiet_task = task(quiet, stack, 1);
        quiet_task.duedate = Some(quiet_occurrence);
        state.tasks.insert(quiet, quiet_task);
        state.reminders.rules.insert(
            quiet_rule,
            taskboard_domain::ReminderRule {
                insistence: taskboard_domain::Insistence::Normal,
                id: quiet_rule,
                task: quiet,
                kind: taskboard_domain::ReminderKind::DueOffset(ReminderOffset::at_due()),
                created_at: now,
                updated_at: now,
                by: None,
            },
        );
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Rule(quiet_rule),
                occurrence: quiet_occurrence,
                delivered_at: quiet_occurrence,
            });
        // The alarm-anchored twin alongside (the tea alarm).
        let tea = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut tea_alarm = alarm(tea, "tea", now - TimeDelta::minutes(30));
        tea_alarm.insistence = taskboard_domain::Insistence::Alarm;
        state.reminders.alarms.insert(tea, tea_alarm);
        deliver_alarm(&mut state, tea, now - TimeDelta::minutes(30));
        (state, watched, rule_id, occurrence, tea, now)
    }

    #[test]
    fn us1_s1_rows_list_task_anchored_alarm_insistent_payloads() {
        // Decision 26.5 (#1893): an explicit rule with
        // `insistence: alarm` fires a task-anchored payload the
        // anchor-blind escalation ladder arms; the window's fold —
        // its management surface — lists it with the Done/Mute
        // target carried.
        let (state, watched, rule_id, occurrence, tea, now) = alarm_insistent_rule_state();

        // Canonical (occurrence, reminder) order, mixed kinds
        // interleaved: the task rule fired an hour ago — first.
        let rows = alarm_window_rows(&state, &defaults(), calendar(), now);
        assert_eq!(
            rows.len(),
            2,
            "the alarm-insistent pair lists; the Normal rule never"
        );
        assert_eq!(
            rows[0].task,
            Some(watched),
            "the task-anchored row carries the Done/Mute target"
        );
        assert_eq!(rows[0].alarm, None, "a rule firing has no alarm target");
        assert_eq!(rows[0].reminder, ReminderRef::Rule(rule_id));
        assert_eq!(
            rows[0].occurrence, occurrence,
            "the canonical order keeps the older firing first"
        );
        assert_eq!(
            rows[1].alarm,
            Some(tea),
            "the alarm-anchored twin keeps its Cancel target"
        );
        assert_eq!(
            rows[1].task, None,
            "R-1: the timer row carries no task target"
        );
        assert!(alarm_window_open(&rows));

        // The constructors are kind-total: the new verbs refuse the
        // timer row, the timer verbs refuse the task row (R-1's two
        // halves, click ≡ key by construction).
        let done = alarm_row_done_command(&rows[0]).expect("Done routes on the task row");
        assert_eq!(
            done,
            taskboard_domain::StateCommand::SetTaskDone {
                id: watched,
                done: true
            }
        );
        let mute = alarm_row_mute_command(&rows[0]).expect("Mute routes on the task row");
        assert_eq!(
            mute,
            taskboard_domain::StateCommand::SetTaskRemindersMuted {
                task: watched,
                muted: true
            }
        );
        assert_eq!(alarm_row_done_command(&rows[1]), None, "R-1: no Done");
        assert_eq!(alarm_row_mute_command(&rows[1]), None, "R-1: no Mute");
        assert_eq!(
            alarm_command(&rows[0], AlarmVerb::Dismiss),
            None,
            "no timer verb on a task row"
        );
        assert_eq!(alarm_command(&rows[0], AlarmVerb::Snooze), None);
        assert_eq!(alarm_command(&rows[0], AlarmVerb::Cancel), None);
        assert!(alarm_command(&rows[1], AlarmVerb::Dismiss).is_some());
        assert!(alarm_command(&rows[1], AlarmVerb::Snooze).is_some());
        assert!(alarm_command(&rows[1], AlarmVerb::Cancel).is_some());

        // The rows leave the awaiting set under the domain's own
        // gates (the engine's SetTaskDone / SetTaskRemindersMuted
        // effects): completion via the remindable open gate,
        let mut done_state = state.clone();
        done_state
            .tasks
            .get_mut(&watched)
            .expect("the watched task")
            .done = Some(now);
        let rows = alarm_window_rows(&done_state, &defaults(), calendar(), now);
        assert_eq!(rows.len(), 1, "the completed firing drops");
        assert_eq!(rows[0].alarm, Some(tea));
        // mute via the muted set (task-shaped; the timer row stays).
        let mut muted_state = state.clone();
        muted_state.reminders.muted.insert(watched);
        let rows = alarm_window_rows(&muted_state, &defaults(), calendar(), now);
        assert_eq!(rows.len(), 1, "the muted firing drops");
        assert_eq!(rows[0].alarm, Some(tea));
    }

    fn defaults() -> taskboard_domain::ReminderDefaults {
        taskboard_domain::ReminderDefaults::default()
    }

    fn calendar() -> taskboard_domain::DayCalendar {
        taskboard_domain::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("zero is a valid offset"),
        }
    }

    #[test]
    fn scheduled_phrase_is_empty_when_absent_and_directional_when_set() {
        // Structural facts only (AGENTS §5), the `due_phrase` precedent:
        // the words are presentation wording, the direction is the
        // behavior — pinned as future ≠ past at the same bucket.
        let now = chrono::TimeZone::timestamp_opt(&Utc, 1_700_000_000, 0)
            .single()
            .expect("ts");
        assert_eq!(scheduled_phrase(None, now, &Utc), "");
        assert!(
            !scheduled_phrase(Some(now), now, &Utc).is_empty(),
            "the boundary bucket renders"
        );
        let future = scheduled_phrase(Some(now + TimeDelta::hours(2)), now, &Utc);
        let past = scheduled_phrase(Some(now - TimeDelta::hours(2)), now, &Utc);
        assert_ne!(future, "", "the future phrase renders");
        assert_ne!(past, "", "the past phrase renders");
        assert_ne!(future, past, "the direction is carried at one bucket");
    }

    #[test]
    fn direction_partition_is_typed() {
        // Issue #458: the direction is a typed value; the sign
        // comparison is pinned per bucket class with matches!-class
        // assertions — no text anywhere (AGENTS §5).
        for delta in [
            TimeDelta::try_minutes(2).unwrap(),
            TimeDelta::try_hours(2).unwrap(),
            TimeDelta::try_days(2).unwrap(),
        ] {
            assert!(
                matches!(Direction::of(delta), Direction::Future),
                "a later start is Future"
            );
            assert!(
                matches!(Direction::of(-delta), Direction::Past),
                "an earlier start is Past"
            );
        }
    }

    #[test]
    fn effort_phrase_wraps_the_domain_text_form() {
        assert_eq!(effort_phrase(None), "");
        assert_eq!(
            effort_phrase(Some(Effort::new(5400))),
            Effort::new(5400).text_form()
        );
        assert_eq!(effort_phrase(Some(Effort::new(0))), "0s");
    }

    #[test]
    fn due_sets_honours_the_handed_over_horizon() {
        use chrono::TimeZone;
        let now = Utc.with_ymd_and_hms(2030, 1, 31, 12, 0, 0).unwrap();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let id = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut t = task(id, stack, 0);
        // One hour past the default horizon: not soon under it, soon
        // under a week — the knob moves the boundary (round-3 D14).
        t.duedate = Some(now + DUE_SOON_HORIZON + TimeDelta::hours(1));
        let mut state = AppState::default();
        state.tasks.insert(id, t);
        let default_sets = due_sets(&state, now, DUE_SOON_HORIZON);
        assert!(!default_sets.soon.contains(&id));
        let week = due_sets(&state, now, TimeDelta::try_days(7).unwrap());
        assert!(week.soon.contains(&id));
        // 0 days: nothing is due soon.
        let zero = due_sets(&state, now, TimeDelta::zero());
        assert!(zero.soon.is_empty());
    }

    #[test]
    fn rule_created_phrase_is_the_short_utc_calendar_date() {
        // Structural facts only (AGENTS §5): no `T`, no offset sign,
        // bounded length — the humanized stamp, not an rfc3339 dump.
        use chrono::TimeZone;
        let now = Utc.with_ymd_and_hms(2030, 1, 31, 12, 0, 0).unwrap();
        let created = Utc.with_ymd_and_hms(2029, 12, 1, 9, 30, 15).unwrap();
        let phrase = rule_created_phrase(created, now);
        assert!(phrase.len() <= 10);
        assert!(!phrase.contains('T'));
        assert!(!phrase.contains('+'));
    }

    #[test]
    fn at_time_suffix_is_empty_for_absent_and_midnight() {
        use chrono::TimeZone;
        assert_eq!(at_time_suffix(None, &Utc), "");
        let midnight = Utc.with_ymd_and_hms(2030, 1, 31, 0, 0, 0).unwrap();
        assert_eq!(at_time_suffix(Some(midnight), &Utc), "");
    }

    #[test]
    fn at_time_suffix_renders_the_local_wall_clock() {
        // (r4 D28 §7 pin 5) 23:30Z in a +02:00 zone renders 01:30
        // next-day — the date rolls; midnight local renders empty.
        let tz = chrono::FixedOffset::east_opt(2 * 3600).unwrap();
        let late = Utc.with_ymd_and_hms(2030, 7, 1, 23, 30, 0).unwrap();
        assert_eq!(at_time_suffix(Some(late), &tz), " \u{b7} 01:30");
        let local_midnight = Utc.with_ymd_and_hms(2030, 7, 1, 22, 0, 0).unwrap();
        assert_eq!(at_time_suffix(Some(local_midnight), &tz), "");
    }

    #[test]
    fn at_time_suffix_carries_the_utc_clock_and_both_phrases_compose_it() {
        use chrono::TimeZone;
        let now = Utc.with_ymd_and_hms(2030, 1, 31, 12, 0, 0).unwrap();
        let timed = Utc.with_ymd_and_hms(2030, 2, 2, 14, 30, 0).unwrap();
        assert_eq!(at_time_suffix(Some(timed), &Utc), " \u{b7} 14:30");
        // Midnight instants render exactly the date-only shape.
        let midnight = Utc.with_ymd_and_hms(2030, 2, 2, 0, 0, 0).unwrap();
        let timed_phrase = due_phrase(DueKind::Later, Some(timed), now, &Utc);
        let midnight_phrase = due_phrase(DueKind::Later, Some(midnight), now, &Utc);
        assert!(timed_phrase.ends_with(" \u{b7} 14:30"));
        assert_eq!(midnight_phrase.find('\u{b7}'), None);
        let sched_timed = scheduled_phrase(Some(timed), now, &Utc);
        let sched_midnight = scheduled_phrase(Some(midnight), now, &Utc);
        assert!(sched_timed.ends_with(" \u{b7} 14:30"));
        assert_eq!(sched_midnight.find('\u{b7}'), None);
    }

    #[test]
    fn is_anchor_task_matches_the_exact_title_only() {
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let mut anchor = task(TaskId::from_uuid(uuid::Uuid::now_v7()), stack, 0);
        anchor.title = taskboard_domain::ANCHOR_CARD_TITLE.to_owned();
        assert!(is_anchor_task(&anchor));
        for near_miss in [
            "[taskboard] app-data ",
            " [taskboard] app-data",
            "[taskboard] app-data.",
            "[TASKBOARD] APP-DATA",
        ] {
            let mut t = task(TaskId::from_uuid(uuid::Uuid::now_v7()), stack, 1);
            t.title = near_miss.to_owned();
            assert!(!is_anchor_task(&t), "{near_miss:?} is a visible near-miss");
        }
    }

    #[test]
    fn banner_rows_exclude_the_anchor() {
        let now = chrono::TimeZone::timestamp_opt(&Utc, 1_700_000_000, 0)
            .single()
            .expect("ts");
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mut overdue = task(TaskId::from_uuid(uuid::Uuid::now_v7()), stack, 0);
        overdue.duedate = Some(now - TimeDelta::hours(2));
        state.tasks.insert(overdue.id, overdue);
        let mut anchor = task(TaskId::from_uuid(uuid::Uuid::now_v7()), stack, 1);
        anchor.title = taskboard_domain::ANCHOR_CARD_TITLE.to_owned();
        anchor.duedate = Some(now - TimeDelta::hours(3));
        let anchor_id = anchor.id;
        state.tasks.insert(anchor_id, anchor);
        let rows = banner_rows(&state, now);
        assert_eq!(rows.len(), 1, "the anchor is filtered from the banner");
        assert!(!rows.iter().any(|r| r.task == anchor_id));
    }

    #[test]
    fn sidecar_caption_is_silent_when_healthy_and_typed_when_not() {
        assert_eq!(sidecar_caption(SidecarHealth::Healthy), "");
        let too_new = sidecar_caption(SidecarHealth::Unreadable(
            taskboard_domain::AppDataUnreadable::FormatTooNew { format: 2 },
        ));
        assert!(too_new.contains('2'), "the too-new format rides along");
        for reason in [
            taskboard_domain::AppDataUnreadable::Transport,
            taskboard_domain::AppDataUnreadable::AccessDenied,
            taskboard_domain::AppDataUnreadable::ServerFault,
            taskboard_domain::AppDataUnreadable::Decode,
            taskboard_domain::AppDataUnreadable::ForeignBoard,
        ] {
            assert_ne!(sidecar_caption(SidecarHealth::Unreadable(reason)), "");
        }
    }

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(256))]

        /// `due_sets` membership pinned against independently computed
        /// predicates in the test (production keeps one implementation):
        /// overdue ⇔ `duedate < now` (strict), soon ⇔ `(now, now+24h]`.
        #[test]
        fn due_sets_match_the_domain_predicates(
            offset_secs in -172_800i64..=172_800,
            done in prop::bool::ANY,
        ) {
            let now = Utc::now();
            let stack = StackId::from_uuid(uuid::Uuid::now_v7());
            let id = TaskId::from_uuid(uuid::Uuid::now_v7());
            let mut t = task(id, stack, 0);
            t.duedate = Some(now + TimeDelta::seconds(offset_secs));
            if done {
                t.done = Some(now);
            }
            let mut state = AppState::default();
            state.tasks.insert(id, t.clone());

            let sets = due_sets(&state, now, DUE_SOON_HORIZON);
            let horizon = now + DUE_SOON_HORIZON;
            let overdue = !done && t.duedate.is_some_and(|d| d < now);
            let soon = !done && t.duedate.is_some_and(|d| d > now && d <= horizon);
            prop_assert_eq!(sets.overdue.contains(&id), overdue);
            prop_assert_eq!(sets.soon.contains(&id), soon);
            prop_assert!(!(sets.overdue.contains(&id) && sets.soon.contains(&id)));
        }

        /// `duration_bucket` is monotone and saturates without panic.
        #[test]
        fn duration_bucket_is_monotone(a in -10_000_000i64..=10_000_000, b in -10_000_000i64..=10_000_000) {
            let rank = |b: &DurationBucket| match *b {
                DurationBucket::Now => 0,
                DurationBucket::Minutes(n) => u64::from(n),
                DurationBucket::Hours(n) => u64::from(n) * 60,
                DurationBucket::Days(n) => u64::from(n) * 1440,
            };
            let (low, high) = if a <= b { (a, b) } else { (b, a) };
            prop_assert!(rank(&duration_bucket(TimeDelta::seconds(low)))
                <= rank(&duration_bucket(TimeDelta::seconds(high))));
        }

        /// `banner_rows` over generated states: live+open+overdue only,
        /// canonical order, targets well-formed.
        #[test]
        fn banner_rows_are_canonical_and_well_formed(
            offsets in prop::collection::vec(-48i64..48, 0..8),
            rules in prop::collection::vec(prop::bool::ANY, 0..8),
        ) {
            let now = Utc::now();
            let stack = StackId::from_uuid(uuid::Uuid::now_v7());
            let mut state = AppState::default();
            let rule_this = rules.first().copied().unwrap_or(false);
            for (i, offset) in offsets.iter().enumerate() {
                let id = TaskId::from_uuid(uuid::Uuid::now_v7());
                let mut t = task(id, stack, i64::try_from(i).unwrap_or(i64::MAX));
                t.duedate = Some(now + TimeDelta::hours(*offset));
                if *offset >= 0 {
                    t.done = Some(now); // only overdue tasks belong
                }
                state.tasks.insert(id, t);
                if rule_this {
                    let rule = ReminderRule {
                        insistence: taskboard_domain::Insistence::Normal,
                        id: taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::now_v7()),
                        task: id,
                        kind: taskboard_domain::ReminderKind::DueOffset(
                            ReminderOffset::before(TimeDelta::minutes(-15))
                                .expect("valid offset"),
                        ),
                        created_at: now,
                        updated_at: now,
                    by: None,
                    };
                    state.reminders.rules.insert(rule.id, rule);
                }
            }
            let rows = banner_rows(&state, now);
            let expected: Vec<TaskId> = taskboard_domain::overdue_tasks(&state.tasks, now)
                .into_iter()
                .map(|t| t.id)
                .collect();
            let got: Vec<TaskId> = rows.iter().map(|r| r.task).collect();
            prop_assert_eq!(got, expected);
            for row in &rows {
                prop_assert_eq!(row.kind, DueKind::Overdue);
                // Banner rows are task-only by contract: an alarm-anchored
                // target is unconstructible through `banner_rows`.
                let taskboard_domain::ReminderAnchor::Task(anchor_task) = row.target.anchor else {
                    panic!("banner rows never carry alarm anchors");
                };
                prop_assert_eq!(anchor_task, row.task);
                match row.target.reminder {
                    ReminderRef::Rule(_) => {
                        prop_assert!(state.reminders.rules.values().any(|r| r.task == row.task));
                    }
                    ReminderRef::Default(task) => prop_assert_eq!(task, row.task),
                    ReminderRef::Adhoc(_) | ReminderRef::Break(_)
                    | ReminderRef::Tracker(_) => {
                        panic!("banner rows never carry alarm, break, or tracker refs");
                    }
                }
            }
        }
    }

    // -- the quota popover's typed seed (D3a W-8, #1196) -----------

    /// US-5/S1: the seed is the quota itself in the draft domain; a
    /// quota above it seeds the documented clamp — never the silent
    /// floor of 1 (the opener invents no data).
    #[test]
    fn the_quota_seed_is_typed_clamped_never_floored() {
        assert_eq!(quota_seed(3), 3);
        assert_eq!(quota_seed(u32::MAX), i32::MAX);
        assert_eq!(quota_seed(i32::MAX as u32), i32::MAX);
        assert_ne!(quota_seed(u32::MAX), 1, "no silent fallback exists");
    }

    // -- the review walk's phrase vocabulary (DR-7 chunk 3, D-W7) --
    // The phrase fns OWN their strings: these are the only tests in
    // the tree allowed to assert walk/card text.

    fn walk_calendar() -> taskboard_domain::DayCalendar {
        taskboard_domain::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("utc"),
        }
    }

    fn walk_day() -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(2026, 11, 5).expect("date")
    }

    #[test]
    fn the_review_card_phrases_carry_the_ruled_strings() {
        let day = walk_day();
        assert_eq!(
            review_card_title(taskboard_domain::ReviewCadence::Day),
            "Day review"
        );
        assert_eq!(
            review_card_body(taskboard_domain::ReviewCadence::Day, day),
            "A review for 2026-11-05 is open — about two minutes, four prompts.",
            "C2 as amended (four prompts; the effort estimate derives from the prompt count)"
        );
        assert_eq!(review_card_action(day), "Review 2026-11-05");
    }

    #[test]
    fn the_walk_header_phrases_carry_the_ruled_strings_per_cadence() {
        let day = walk_day();
        assert_eq!(
            walk_header(taskboard_domain::ReviewCadence::Day, day),
            "Review — 2026-11-05"
        );
        assert_eq!(
            walk_header(taskboard_domain::ReviewCadence::Week, day),
            "Review — week of 2026-11-05"
        );
        assert_eq!(
            walk_header(taskboard_domain::ReviewCadence::Month, day),
            "Review — november 2026"
        );
    }

    #[test]
    fn the_walk_stage_and_action_phrases_carry_the_ruled_strings() {
        let day = &taskboard_domain::DEFAULT_TEMPLATES[0];
        let week = &taskboard_domain::DEFAULT_TEMPLATES[1];

        assert_eq!(
            walk_stage_header(crate::view_state::WalkStage::Inbox, day),
            "Inbox"
        );
        assert_eq!(
            walk_stage_header(crate::view_state::WalkStage::CarryForward, day),
            "Carry forward"
        );
        assert_eq!(
            walk_stage_header(crate::view_state::WalkStage::Prompts, week),
            week.name
        );
        assert_eq!(
            walk_stage_empty_line(crate::view_state::WalkStage::Inbox),
            "The inbox is empty."
        );
        assert_eq!(
            walk_stage_empty_line(crate::view_state::WalkStage::CarryForward),
            "Nothing to carry forward."
        );
        assert_eq!(
            walk_stage_empty_line(crate::view_state::WalkStage::Prompts),
            ""
        );
        let (file, keep) = walk_inbox_actions();
        assert_eq!((file, keep), ("File to…", "Keep in inbox"));
        let (tomorrow, pick, leave) = walk_carry_actions();
        assert_eq!(
            (tomorrow, pick, leave),
            ("Move to tomorrow", "Pick a date…", "Leave as is")
        );
        let (record, finish) = walk_commit_actions();
        assert_eq!((record, finish), ("Record", "Finish without recording"));
    }

    /// The P9 vocabulary guard (a floor on the copy, not a label
    /// test): no walk or card phrase ever carries verdict language —
    /// "missed", "failed", or "overdue". If the code got strictly
    /// better copy this still passes.
    #[test]
    fn the_walk_vocabulary_never_carries_verdict_language() {
        let day = walk_day();
        let day_template = &taskboard_domain::DEFAULT_TEMPLATES[0];
        let stages = [
            crate::view_state::WalkStage::Inbox,
            crate::view_state::WalkStage::CarryForward,
            crate::view_state::WalkStage::Prompts,
        ];
        for cadence in [
            taskboard_domain::ReviewCadence::Day,
            taskboard_domain::ReviewCadence::Week,
            taskboard_domain::ReviewCadence::Month,
        ] {
            let phrases = vec![
                review_card_title(cadence),
                review_card_body(cadence, day),
                review_card_action(day),
                walk_header(cadence, day),
            ];
            for phrase in phrases {
                let lower = phrase.to_lowercase();
                for verdict in ["missed", "failed", "overdue"] {
                    assert!(
                        !lower.contains(verdict),
                        "verdict language {verdict:?} leaked into {phrase:?}"
                    );
                }
            }
        }
        for stage in stages {
            for phrase in [
                walk_stage_header(stage, day_template).clone(),
                walk_stage_empty_line(stage).to_owned(),
            ] {
                let lower = phrase.to_lowercase();
                for verdict in ["missed", "failed", "overdue"] {
                    assert!(
                        !lower.contains(verdict),
                        "verdict language {verdict:?} leaked into {phrase:?}"
                    );
                }
            }
        }
        let actions = [
            walk_inbox_actions().0.to_owned(),
            walk_inbox_actions().1.to_owned(),
            walk_carry_actions().0.to_owned(),
            walk_carry_actions().1.to_owned(),
            walk_carry_actions().2.to_owned(),
            walk_commit_actions().0.to_owned(),
            walk_commit_actions().1.to_owned(),
        ];
        for phrase in actions {
            let lower = phrase.to_lowercase();
            for verdict in ["missed", "failed", "overdue"] {
                assert!(!lower.contains(verdict), "verdict language in {phrase:?}");
            }
        }
    }

    // -- the carry-forward rows (plan D-W4): the verbatim union pin --

    fn walk_task(
        raw: u128,
        scheduled: Option<DateTime<Utc>>,
        duedate: Option<DateTime<Utc>>,
        order: i64,
    ) -> Task {
        let mut t = task(
            TaskId::from_uuid(uuid::Uuid::from_u128(raw)),
            StackId::from_uuid(uuid::Uuid::from_u128(1)),
            order,
        );
        t.scheduled = scheduled;
        t.duedate = duedate;
        t
    }

    #[test]
    fn the_day_carry_rows_are_the_sections_union_deduplicated_in_order() {
        let start = epoch();
        let now = start + TimeDelta::hours(1);
        let end = start + TimeDelta::hours(24);
        let cal = walk_calendar();
        let window = taskboard_domain::review_window(
            taskboard_domain::ReviewCadence::Day,
            cal.today(now),
            cal,
        );
        // Task 3 carries both anchors: classified overdue (first
        // match), so the union lists it once.
        let tasks = std::collections::BTreeMap::from([
            (
                TaskId::from_uuid(uuid::Uuid::from_u128(1)),
                walk_task(1, None, Some(start + TimeDelta::hours(5)), 0),
            ),
            (
                TaskId::from_uuid(uuid::Uuid::from_u128(2)),
                walk_task(2, Some(start + TimeDelta::hours(3)), None, 0),
            ),
            (
                TaskId::from_uuid(uuid::Uuid::from_u128(3)),
                walk_task(
                    3,
                    Some(start + TimeDelta::hours(2)),
                    Some(start + TimeDelta::hours(6)),
                    0,
                ),
            ),
            (
                TaskId::from_uuid(uuid::Uuid::from_u128(4)),
                walk_task(4, Some(start + TimeDelta::hours(12)), None, 0),
            ),
        ]);
        let sections = taskboard_domain::days::today_sections(&tasks, now, (start, end));
        let mut expected: Vec<TaskId> = Vec::new();
        for id in sections
            .overdue
            .iter()
            .chain(&sections.scheduled)
            .chain(&sections.due_today)
        {
            if !expected.contains(id) {
                expected.push(*id);
            }
        }
        assert_eq!(
            walk_carry_rows(&tasks, taskboard_domain::ReviewCadence::Day, window, now),
            expected,
            "first occurrence wins, section order preserved"
        );
    }

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(64))]

        /// The equality pin (plan §3 step 4): for any generated task
        /// set, the Day cadence's carry rows are exactly the
        /// de-duplicated `today_sections` union — no second
        /// classification exists (VF-9).
        #[test]
        fn day_carry_rows_equal_the_sections_union_over_generated_states(
            anchors in proptest::collection::vec(
                (
                    -2_i64..=30 * 3600,
                    -2_i64..=30 * 3600,
                    -100_i64..=100,
                    proptest::bool::ANY,
                    proptest::bool::ANY,
                    proptest::arbitrary::any::<u128>(),
                ),
                0..15,
            ),
        ) {
            let start = epoch();
            let now = start + TimeDelta::hours(3);
            let cal = walk_calendar();
            let window = taskboard_domain::review_window(
                taskboard_domain::ReviewCadence::Day,
                cal.today(now),
                cal,
            );
            let tasks: std::collections::BTreeMap<TaskId, Task> = anchors
                .iter()
                .map(|&(sched, due, order, with_sched, with_due, raw)| {
                    let t = walk_task(
                        raw,
                        with_sched.then(|| start + TimeDelta::seconds(sched)),
                        with_due.then(|| start + TimeDelta::seconds(due)),
                        order,
                    );
                    (t.id, t)
                })
                .collect();
            let sections = taskboard_domain::days::today_sections(
                &tasks,
                now,
                window.bounds(),
            );
            let mut expected: Vec<TaskId> = Vec::new();
            for id in sections
                .overdue
                .iter()
                .chain(&sections.scheduled)
                .chain(&sections.due_today)
            {
                if !expected.contains(id) {
                    expected.push(*id);
                }
            }
            prop_assert_eq!(
                walk_carry_rows(
                    &tasks,
                    taskboard_domain::ReviewCadence::Day,
                    window,
                    now
                ),
                expected
            );
            // The structural Week/Month arm reads the domain's
            // window_misses over the same window.
            prop_assert_eq!(
                walk_carry_rows(
                    &tasks,
                    taskboard_domain::ReviewCadence::Week,
                    window,
                    now
                ),
                taskboard_domain::window_misses(&tasks, now, window.bounds())
            );
        }
    }
}

/// A connector row's live status (round-1 D8): the down-override wins;
/// otherwise the bound boards' phases fold with the badge ordering
/// (`Syncing > Failed > Offline > Idle`, the `sync_badge_for_board`
/// precedent); no bound boards → `Idle` ("attached, nothing to do").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectorStatus {
    Idle,
    Syncing,
    Offline,
    Failed,
    /// The `ConnectorLost` episode override (the liveness map, D8).
    Down,
}

/// The fold. Pure over the state snapshot plus the override flag —
/// unit-pinned (T4).
#[must_use]
pub fn connector_row_status(
    state: &AppState,
    connector: &taskboard_domain::ConnectorId,
    down: bool,
) -> ConnectorStatus {
    if down {
        return ConnectorStatus::Down;
    }
    let mut worst = ConnectorStatus::Idle;
    for board in state.bound_boards_of(connector) {
        let Some(status) = state.sync.get(board) else {
            continue;
        };
        let phase = match status.phase {
            SyncPhase::Syncing => ConnectorStatus::Syncing,
            SyncPhase::Failed { .. } => ConnectorStatus::Failed,
            SyncPhase::Offline => ConnectorStatus::Offline,
            SyncPhase::Idle => ConnectorStatus::Idle,
        };
        if phase_rank(phase) > phase_rank(worst) {
            worst = phase;
        }
    }
    worst
}

/// The row-status tone vocabulary (r4 D39): the `RowDot` colour
/// language as a plain enum — `success`/`accent`/`warning`/`danger`/
/// `neutral` — so the dropdown reads like the dots it replaces
/// without this module ever naming a slint type (the extraction
/// seam's rule). The adapter maps it onto the widget's tone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTone {
    Neutral,
    Success,
    Accent,
    Warning,
    Danger,
}

/// The status→tone fold (r4 D39, `RowDot`'s exact language):
/// `Idle→Success, Syncing→Accent, Offline→Warning, Failed/Down→Danger`.
#[must_use]
pub fn status_tone(status: ConnectorStatus) -> StatusTone {
    match status {
        ConnectorStatus::Idle => StatusTone::Success,
        ConnectorStatus::Syncing => StatusTone::Accent,
        ConnectorStatus::Offline => StatusTone::Warning,
        ConnectorStatus::Failed | ConnectorStatus::Down => StatusTone::Danger,
    }
}

/// The board projection (r4 D39 §2.3): the ui-side twin of the app
/// reply's board half (`current_connections`'s board arm) — the live
/// boards (`!deleted && !archived`) in state order, the binding's
/// connector name carried across. `push_settings` re-derives the
/// selector's options from this EVERY pass, so the list can no longer
/// go stale by construction (finding F29's ghost list). Pure over the
/// snapshot; no slint types (`BoardInfo` is the hand-written requests
/// shape).
#[must_use]
pub fn boards_of(state: &AppState) -> Vec<crate::requests::BoardInfo> {
    state
        .boards
        .values()
        .filter(|board| !board.deleted && !board.archived)
        .map(|board| crate::requests::BoardInfo {
            id: board.id.as_uuid(),
            name: board.title.clone(),
            bound_connector: board
                .remote
                .as_ref()
                .map(|binding| binding.connector.to_string()),
            bound_channel: board
                .remote
                .as_ref()
                .map(|binding| bound_channel_of(&binding.board)),
        })
        .collect()
}

/// The structural channel tag (round-7 D-7.3, W-1; D-BF4): the
/// binding's remote id payload type IS the channel — a Deck payload
/// reads `Deck`, a files payload reads `Files`; the binding's
/// connector name is never consulted (a files binding's connector is
/// the synthetic `files-sync` identity, so a name match is impossible
/// by construction and forbidden by law).
#[must_use]
pub fn bound_channel_of(
    binding: &taskboard_domain::RemoteBoardId,
) -> crate::requests::BoardChannel {
    if binding.as_files().is_some() {
        crate::requests::BoardChannel::Files
    } else {
        crate::requests::BoardChannel::Deck
    }
}

/// The files-board roster's badge taxonomy (round-7 D-7.3, W-2;
/// channel-relative, design-fixed): within an account card, "this
/// Connection" is that card's files lane — live only while the card
/// is the resolved anchor and `[files_sync] enabled` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilesBoardBadge {
    /// Bound through this card's live files lane.
    ThisConnection,
    /// No binding at all.
    LocalOnly,
    /// Bound through anything else — a files lane that is not this
    /// card's, or any Deck connector (D-7.3: even the same account's
    /// Deck connector reads "other Connection"; R-5 stands).
    OtherConnection,
}

/// The roster row's one action (round-7 D-7.3, W-3/D6): which verb
/// the row's button dispatches. The label is Rust-side copy
/// ([`files_board_action_label`]); the UI never derives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilesBoardAction {
    /// Unbind the files binding (`StopBoardFilesSync`).
    Stop,
    /// Deck → this card's files lane (`MoveBoardToFiles`, reused
    /// verbatim).
    Switch,
    /// Local-only → this card's files lane (`PublishBoardToFiles`).
    Publish,
    /// Deck-bound under ANOTHER Deck account's card → this card's
    /// connection (`MoveBoardToDeck`, the files-sync-status plan
    /// US-10, D-11): the rebind row action (R-3: the roster row, never
    /// a connector-level affordance). Enabled without the files lane
    /// — a Deck-to-Deck move needs no `[files_sync]` truth.
    Rebind,
}

/// The action's affordance label, pinned to the journey tables'
/// names (the copy's single home; judged at review, never asserted
/// elsewhere).
#[must_use]
pub const fn files_board_action_label(action: FilesBoardAction) -> &'static str {
    match action {
        FilesBoardAction::Stop => "Stop Sync",
        FilesBoardAction::Switch => "Switch to Sync via this Connection",
        FilesBoardAction::Publish => "Sync via this Connection",
        FilesBoardAction::Rebind => "Move to this Connection",
    }
}

/// The badge's verbatim label (the UX plan §1's fixed wording; the
/// copy's single pinning site).
#[must_use]
pub const fn files_board_badge_label(badge: FilesBoardBadge) -> &'static str {
    match badge {
        FilesBoardBadge::ThisConnection => "Synced via this Connection",
        FilesBoardBadge::LocalOnly => "No Sync · Local Only",
        FilesBoardBadge::OtherConnection => "Synced via other Connection",
    }
}

/// The badge's tone onto the row badge's vocabulary (success /
/// neutral / info per the UX plan §1's tone ruling; no new `Tone`
/// variants). Pinned exhaustively.
#[must_use]
pub const fn files_board_badge_tone(badge: FilesBoardBadge) -> crate::SettingsBadgeTone {
    match badge {
        FilesBoardBadge::ThisConnection => crate::SettingsBadgeTone::Success,
        FilesBoardBadge::LocalOnly => crate::SettingsBadgeTone::Neutral,
        FilesBoardBadge::OtherConnection => crate::SettingsBadgeTone::Info,
    }
}

/// One roster row (round-7 D-7.3, W-2/D3): the fold's output the
/// adapter pushes as a `ConnectionItem { kind: files-board }` — the
/// badge's text/tone and the action's label/enabled are composed
/// Rust-side (the UI stays dumb). `title` and `action_enabled` ride
/// the row because the adapter is the fold's only consumer and the
/// D6 enabled rule (`files_on ∧ !archived`) must have exactly one
/// home (this fold).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilesBoardRow {
    pub board: BoardId,
    pub title: String,
    pub badge: FilesBoardBadge,
    pub channel: Option<crate::requests::BoardChannel>,
    pub archived: bool,
    pub action: Option<FilesBoardAction>,
    pub action_enabled: bool,
    /// The undo-window Restore affordance's mount (the files-sync-status
    /// plan US-6, D-7): the engine's shared read proves the retirement
    /// fact (the binding is gone — the window's candidate set); the
    /// ceremony's own undo leg is the typed gate, refusing
    /// `NothingToUndo` outside the window. Archived boards withhold.
    pub restore_offerable: bool,
}

/// The per-account roster fold (round-7 D-7.3, W-2/D3): every live
/// board once, channel-tagged structurally (D-BF4), sorted
/// `ThisConnection` → `LocalOnly` → `OtherConnection`, `(title, id)`
/// inside a group — determinism over the engine map's iteration
/// order. Archived boards stay in their channel group, flagged
/// (US-1 AC-2: visibility of archived boards is the roster's job);
/// only deleted boards are out. `files_on` is the card's lane fact
/// (enabled ∧ this card holds the resolved anchor); the D6 enabled
/// rule is `files_on ∧ !archived`. `card_connector` is the card's
/// representative connector (the adapter's files-anchor walk — its
/// first Nextcloud connector): a Deck-bound board whose binding
/// already rides it reads `ThisConnection`; a Deck-bound board riding
/// another connector reads `OtherConnection` with the honest state
/// made actionable — the rebind row (`Move to this Connection`,
/// the files-sync-status plan US-10, D-11; R-3: the roster row, never
/// a connector-level affordance). The rebind row needs no files lane
/// (a Deck-to-Deck move is connection-plane work), so its enabled
/// rule is `!archived` alone. Pure over the state; kiosk-safe
/// by construction.
#[must_use]
pub fn files_board_roster(
    state: &AppState,
    files_on: bool,
    card_connector: &str,
) -> Vec<FilesBoardRow> {
    let mut rows: Vec<FilesBoardRow> = state
        .boards
        .values()
        .filter(|board| !board.deleted)
        .map(|board| {
            let bound = board.remote.as_ref().map(|binding| {
                (
                    bound_channel_of(&binding.board),
                    binding.connector.as_str() == card_connector,
                )
            });
            let channel = bound.map(|(channel, _)| channel);
            let deck_own = matches!(bound, Some((crate::requests::BoardChannel::Deck, true)));
            let badge = match channel {
                None => FilesBoardBadge::LocalOnly,
                Some(crate::requests::BoardChannel::Deck) => {
                    if deck_own {
                        FilesBoardBadge::ThisConnection
                    } else {
                        FilesBoardBadge::OtherConnection
                    }
                }
                Some(crate::requests::BoardChannel::Files) => {
                    if files_on {
                        FilesBoardBadge::ThisConnection
                    } else {
                        FilesBoardBadge::OtherConnection
                    }
                }
            };
            let action = match channel {
                None => FilesBoardAction::Publish,
                // The board's own card: the Deck→Files switch stands;
                // a foreign card: the binding's honest state becomes
                // the rebind row (US-10, D-11).
                Some(crate::requests::BoardChannel::Deck) => {
                    if deck_own {
                        FilesBoardAction::Switch
                    } else {
                        FilesBoardAction::Rebind
                    }
                }
                Some(crate::requests::BoardChannel::Files) => FilesBoardAction::Stop,
            };
            let action_enabled = if action == FilesBoardAction::Rebind {
                !board.archived
            } else {
                files_on && !board.archived
            };
            FilesBoardRow {
                board: board.id,
                title: board.title.clone(),
                badge,
                channel,
                archived: board.archived,
                action: Some(action),
                action_enabled,
                restore_offerable: channel.is_none() && !board.archived,
            }
        })
        .collect();
    let rank = |badge: FilesBoardBadge| match badge {
        FilesBoardBadge::ThisConnection => 0,
        FilesBoardBadge::LocalOnly => 1,
        FilesBoardBadge::OtherConnection => 2,
    };
    rows.sort_by(|a, b| {
        rank(a.badge)
            .cmp(&rank(b.badge))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.board.cmp(&b.board))
    });
    rows
}

/// One account card (round-5 chunk 8, D-8.2): the connectors sharing
/// one exact `(server_url, username)` identity, in config order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountCard {
    pub server_url: String,
    pub username: String,
    /// The card's connector names, config order (one Deck row each).
    pub connectors: Vec<String>,
}

/// The grouping fold (D-8.2): connectors → account cards keyed by
/// exact string equality of `(server_url, username)` — no URL
/// normalization (the credential store keys on the exact pair, so a
/// folded variant would silently merge two keyring entries). Cards
/// order by first appearance; connectors keep config order.
#[must_use]
pub fn account_cards(rows: &[crate::requests::ConnectorInfo]) -> Vec<AccountCard> {
    let mut cards: Vec<AccountCard> = Vec::new();
    for row in rows {
        match cards
            .iter_mut()
            .find(|card| card.server_url == row.server_url && card.username == row.username)
        {
            Some(card) => card.connectors.push(row.name.clone()),
            None => cards.push(AccountCard {
                server_url: row.server_url.clone(),
                username: row.username.clone(),
                connectors: vec![row.name.clone()],
            }),
        }
    }
    cards
}

/// The card's folded status dot: the worst of its connectors'
/// [`connector_row_status`] folds (the badge ordering).
#[must_use]
pub fn account_status(
    state: &AppState,
    card: &AccountCard,
    down: impl Fn(&str) -> bool,
) -> ConnectorStatus {
    card.connectors
        .iter()
        .map(|name| {
            connector_row_status(
                state,
                &taskboard_domain::ConnectorId::from(name.clone()),
                down(name),
            )
        })
        .max_by_key(|status| phase_rank(*status))
        .unwrap_or(ConnectorStatus::Idle)
}

#[cfg(test)]
mod account_card_tests {
    use super::*;
    use crate::requests::ConnectorInfo;

    fn row(name: &str, server: &str, user: &str) -> ConnectorInfo {
        ConnectorInfo {
            name: name.into(),
            server_url: server.into(),
            username: user.into(),
            backend: crate::requests::ConnectorBackend::Nextcloud,
        }
    }

    #[test]
    fn connectors_group_by_exact_identity_in_first_appearance_order() {
        let cards = account_cards(&[
            row("b", "https://y.example", "bob"),
            row("a", "https://x.example", "alice"),
            row("a2", "https://x.example", "alice"),
            row("slash", "https://x.example/", "alice"),
            row("c", "https://x.example", "carol"),
        ]);
        let shape: Vec<(&str, &str, Vec<&str>)> = cards
            .iter()
            .map(|c| {
                (
                    c.server_url.as_str(),
                    c.username.as_str(),
                    c.connectors.iter().map(String::as_str).collect(),
                )
            })
            .collect();
        assert_eq!(
            shape,
            vec![
                ("https://y.example", "bob", vec!["b"]),
                ("https://x.example", "alice", vec!["a", "a2"]),
                ("https://x.example/", "alice", vec!["slash"]),
                ("https://x.example", "carol", vec!["c"]),
            ]
        );
        assert_eq!(account_cards(&[]), Vec::new());
    }

    #[test]
    fn the_card_status_is_the_worst_of_its_connectors() {
        let card = AccountCard {
            server_url: "https://x.example".into(),
            username: "alice".into(),
            connectors: vec!["a".into(), "b".into()],
        };
        let state = AppState::default();
        assert_eq!(
            account_status(&state, &card, |_| false),
            ConnectorStatus::Idle
        );
        assert_eq!(
            account_status(&state, &card, |name| name == "b"),
            ConnectorStatus::Down
        );
    }
}

/// The badge ordering: `Syncing > Failed > Offline > Idle`.
fn phase_rank(phase: ConnectorStatus) -> u8 {
    match phase {
        ConnectorStatus::Idle => 0,
        ConnectorStatus::Offline => 1,
        ConnectorStatus::Failed => 2,
        ConnectorStatus::Syncing => 3,
        ConnectorStatus::Down => 4,
    }
}

#[cfg(test)]
mod connector_status_tests {
    use super::*;
    use taskboard_domain::{Board, BoardClocks, BoardId, ConnectorId, RemoteBoardBinding};

    fn bound_state(connector: &str, board: BoardId, phase: SyncPhase) -> AppState {
        let mut state = AppState::default();
        let epoch = BoardClocks::epoch();
        state.boards.insert(
            board,
            Board {
                id: board,
                remote: Some(RemoteBoardBinding {
                    board: taskboard_domain::RemoteBoardId::deck(1),
                    connector: ConnectorId::from(connector),
                }),
                title: "b".into(),
                color: taskboard_domain::Color::new(""),
                archived: false,
                deleted: false,
                clocks: BoardClocks {
                    title: epoch,
                    color: epoch,
                    archived: epoch,
                    deleted: epoch,
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
        set_stored(&mut state, board, phase);
        state
    }

    fn set_stored(state: &mut AppState, board: BoardId, phase: SyncPhase) {
        let mut states = taskboard_domain::SyncStates::new();
        states.set_stored(board, phase, None);
        state.sync = states;
    }

    /// The status→tone fold is `RowDot`'s language (r4 D39): typed
    /// equality, no text, no pixels.
    #[test]
    fn the_status_tone_fold_is_the_rowdot_language() {
        assert_eq!(status_tone(ConnectorStatus::Idle), StatusTone::Success);
        assert_eq!(status_tone(ConnectorStatus::Syncing), StatusTone::Accent);
        assert_eq!(status_tone(ConnectorStatus::Offline), StatusTone::Warning);
        assert_eq!(status_tone(ConnectorStatus::Failed), StatusTone::Danger);
        assert_eq!(status_tone(ConnectorStatus::Down), StatusTone::Danger);
    }

    /// The board projection (r4 D39 §2.3): live boards only, the
    /// binding's connector name carried across, tombstones and
    /// archived boards excluded — by construction, every pass.
    #[test]
    fn boards_of_projects_the_live_boards_with_their_bindings() {
        let mut state = AppState::default();
        let live = BoardId::from_uuid(uuid::Uuid::now_v7());
        let dead = BoardId::from_uuid(uuid::Uuid::now_v7());
        let archived = BoardId::from_uuid(uuid::Uuid::now_v7());
        let mut make =
            |id: BoardId, title: &str, connector: Option<&str>, archived: bool, deleted: bool| {
                let epoch = BoardClocks::epoch();
                state.boards.insert(
                    id,
                    Board {
                        id,
                        remote: connector.map(|c| RemoteBoardBinding {
                            board: taskboard_domain::RemoteBoardId::deck(1),
                            connector: ConnectorId::from(c),
                        }),
                        title: title.into(),
                        color: taskboard_domain::Color::new(""),
                        archived,
                        deleted,
                        clocks: BoardClocks {
                            title: epoch,
                            color: epoch,
                            archived: epoch,
                            deleted: epoch,
                        },
                        authors: taskboard_domain::entities::BoardAuthors::default(),
                        remote_seen: None,
                    },
                );
            };
        make(live, "home", Some("work"), false, false);
        make(dead, "gone", None, false, true);
        make(archived, "shelved", None, true, false);

        let boards = boards_of(&state);
        assert_eq!(boards.len(), 1, "the tombstone and the archive are out");
        assert_eq!(boards[0].id, live.as_uuid());
        assert_eq!(boards[0].name, "home");
        assert_eq!(
            boards[0].bound_connector.as_deref(),
            Some("work"),
            "the binding's connector round-trips"
        );
    }

    /// The surviving `BoardInfo` constructors carry the binding's
    /// channel structurally (round-7 D-7.3, W-1/D4): deck-typed →
    /// `Deck`, files-typed → `Files`, unbound → `None`; the connector
    /// name is never consulted (D-BF4).
    #[test]
    fn board_info_constructors_carry_bound_channel() {
        let mut state = AppState::default();
        let deck = BoardId::from_uuid(uuid::Uuid::now_v7());
        let files = BoardId::from_uuid(uuid::Uuid::now_v7());
        let unbound = BoardId::from_uuid(uuid::Uuid::now_v7());
        let mut make =
            |id: BoardId, title: &str, remote: Option<taskboard_domain::RemoteBoardId>| {
                let epoch = BoardClocks::epoch();
                state.boards.insert(
                    id,
                    Board {
                        id,
                        remote: remote.map(|board| RemoteBoardBinding {
                            board,
                            connector: ConnectorId::from("work"),
                        }),
                        title: title.into(),
                        color: taskboard_domain::Color::new(""),
                        archived: false,
                        deleted: false,
                        clocks: BoardClocks {
                            title: epoch,
                            color: epoch,
                            archived: epoch,
                            deleted: epoch,
                        },
                        authors: taskboard_domain::entities::BoardAuthors::default(),
                        remote_seen: None,
                    },
                );
            };
        make(deck, "deck", Some(taskboard_domain::RemoteBoardId::deck(1)));
        make(
            files,
            "files",
            Some(taskboard_domain::RemoteBoardId::files(uuid::Uuid::now_v7())),
        );
        make(unbound, "loose", None);

        let by_name = |name: &str| {
            boards_of(&state)
                .into_iter()
                .find(|board| board.name == name)
                .expect("the live board is in the projection")
        };
        assert_eq!(
            by_name("deck").bound_channel,
            Some(crate::requests::BoardChannel::Deck),
        );
        assert_eq!(
            by_name("files").bound_channel,
            Some(crate::requests::BoardChannel::Files),
        );
        assert_eq!(by_name("loose").bound_channel, None);
    }

    /// The inbox count (chunk 10 D9): the global Inbox board's live,
    /// open, anchor-filtered tasks; zero with no inbox; archived
    /// boards and tombstoned/done tasks never count.
    #[test]
    #[allow(clippy::too_many_lines)] // the fixture is the length; the assertions are three
    fn inbox_counts_the_global_inbox_only() {
        let mut state = AppState::default();
        assert_eq!(inbox_count(&state), 0, "no inbox, no count");
        let board = BoardId::from_uuid(uuid::Uuid::now_v7());
        let other = BoardId::from_uuid(uuid::Uuid::now_v7());
        state.boards.insert(
            board,
            Board {
                id: board,
                remote: None,
                title: "Inbox".into(),
                color: taskboard_domain::Color::new(""),
                archived: false,
                deleted: false,
                clocks: BoardClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    color: taskboard_domain::BoardClocks::epoch(),
                    archived: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
        state.boards.insert(
            other,
            Board {
                id: other,
                remote: None,
                title: "beta".into(),
                color: taskboard_domain::Color::new(""),
                archived: false,
                deleted: false,
                clocks: BoardClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    color: taskboard_domain::BoardClocks::epoch(),
                    archived: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
        let inbox_stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let other_stack = StackId::from_uuid(uuid::Uuid::now_v7());
        state.stacks.insert(
            inbox_stack,
            Stack {
                id: inbox_stack,
                remote: None,
                board,
                title: "Inbox".into(),
                order: 0,
                archived: false,
                deleted: false,
                clocks: taskboard_domain::StackClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    order: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::StackAuthors::default(),
                remote_seen: None,
            },
        );
        state.stacks.insert(
            other_stack,
            Stack {
                id: other_stack,
                remote: None,
                board: other,
                title: "todo".into(),
                order: 0,
                archived: false,
                deleted: false,
                clocks: taskboard_domain::StackClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    order: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::StackAuthors::default(),
                remote_seen: None,
            },
        );
        let mk = |stack: StackId, title: &str, done: bool, deleted: bool| {
            let mut t = Task {
                id: TaskId::from_uuid(uuid::Uuid::now_v7()),
                remote: None,
                label_memberships: std::collections::BTreeMap::new(),
                title: title.to_owned(),
                description: String::new(),
                duedate: None,
                scheduled: None,
                done: None,
                stack,
                order: 0,
                effort: None,
                importance: None,
                urgency: None,
                recur: None,
                kind: taskboard_domain::entities::TaskKind::Standard,

                archived: false,
                deleted,
                clocks: taskboard_domain::TaskClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    description: taskboard_domain::BoardClocks::epoch(),
                    duedate: taskboard_domain::BoardClocks::epoch(),
                    scheduled: taskboard_domain::BoardClocks::epoch(),
                    done: taskboard_domain::BoardClocks::epoch(),
                    position: taskboard_domain::BoardClocks::epoch(),
                    effort: taskboard_domain::BoardClocks::epoch(),
                    importance: taskboard_domain::BoardClocks::epoch(),
                    urgency: taskboard_domain::BoardClocks::epoch(),
                    recur: taskboard_domain::BoardClocks::epoch(),
                    kind: taskboard_domain::BoardClocks::epoch(),

                    archived: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::TaskAuthors::default(),
                remote_seen: None,
                remote_baseline: None,
            };
            if done {
                t.done = Some(taskboard_domain::BoardClocks::epoch());
            }
            t
        };
        // "one" sits later in the stack than "two": the reading
        // orders by canonical `(order, id)`, never by insertion.
        // "one" sits later in the stack than "two": the reading
        // orders by canonical `(order, id)`, never by insertion. The
        // rows are keyed by their own ids (the one reading lists
        // `task.id`, the map's key here).
        let mut one = mk(inbox_stack, "one", false, false);
        one.order = 5;
        let one_id = one.id;
        state.tasks.insert(one_id, one);
        let two = mk(inbox_stack, "two", false, false);
        let two_id = two.id;
        state.tasks.insert(two_id, two);
        let done_id = TaskId::from_uuid(uuid::Uuid::now_v7());
        state
            .tasks
            .insert(done_id, mk(inbox_stack, "done", true, false));
        let dead_id = TaskId::from_uuid(uuid::Uuid::now_v7());
        state
            .tasks
            .insert(dead_id, mk(inbox_stack, "dead", false, true));
        let anchor_id = TaskId::from_uuid(uuid::Uuid::now_v7());
        state.tasks.insert(
            anchor_id,
            mk(
                inbox_stack,
                taskboard_domain::ANCHOR_CARD_TITLE,
                false,
                false,
            ),
        );
        state.tasks.insert(
            TaskId::from_uuid(uuid::Uuid::now_v7()),
            mk(other_stack, "elsewhere", false, false),
        );
        assert_eq!(
            inbox_count(&state),
            2,
            "live ∧ open ∧ inbox-stacked ∧ not anchor"
        );
        assert_eq!(
            inbox_tasks(&state),
            vec![two_id, one_id],
            "the one reading lists the same set in canonical stack order"
        );
    }

    /// The move-flow hint (chunk 10 D6): `"<board> › <stack>"` for a
    /// live target; empty on a dangling stack (degradation, not an
    /// error).
    #[test]
    fn move_hint_names_both_parts_and_degrades_empty() {
        let mut state = AppState::default();
        let board = BoardId::from_uuid(uuid::Uuid::now_v7());
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        state.boards.insert(
            board,
            Board {
                id: board,
                remote: None,
                title: "personal".into(),
                color: taskboard_domain::Color::new(""),
                archived: false,
                deleted: false,
                clocks: BoardClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    color: taskboard_domain::BoardClocks::epoch(),
                    archived: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
        state.stacks.insert(
            stack,
            Stack {
                id: stack,
                remote: None,
                board,
                title: "todo".into(),
                order: 0,
                archived: false,
                deleted: false,
                clocks: taskboard_domain::StackClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    order: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::StackAuthors::default(),
                remote_seen: None,
            },
        );
        assert_eq!(move_hint(&state, stack), "personal \u{203a} todo");
        let dangling = StackId::from_uuid(uuid::Uuid::now_v7());
        assert_eq!(move_hint(&state, dangling), "");
    }

    /// T4 — the down-override wins; the phases fold with the badge
    /// ordering; empty bindings → Idle.
    #[test]
    fn the_row_status_folds_bound_phases_and_the_down_override_wins() {
        let board = BoardId::from_uuid(uuid::Uuid::now_v7());
        let connector = ConnectorId::from("nextcloud");

        // No boards at all: attached, nothing to do.
        let empty = AppState::default();
        assert_eq!(
            connector_row_status(&empty, &connector, false),
            ConnectorStatus::Idle
        );

        // The down override wins over any fold.
        let mut state = bound_state("nextcloud", board, SyncPhase::Syncing);
        assert_eq!(
            connector_row_status(&state, &connector, false),
            ConnectorStatus::Syncing
        );
        assert_eq!(
            connector_row_status(&state, &connector, true),
            ConnectorStatus::Down
        );

        // The ordering: Failed beats Offline; Syncing beats Failed.
        set_stored(&mut state, board, SyncPhase::Offline);
        assert_eq!(
            connector_row_status(&state, &connector, false),
            ConnectorStatus::Offline
        );
        set_stored(
            &mut state,
            board,
            SyncPhase::Failed {
                last_error: taskboard_domain::SyncErrorKind::Network,
            },
        );
        assert_eq!(
            connector_row_status(&state, &connector, false),
            ConnectorStatus::Failed
        );
    }
    #[test]
    fn the_notice_expires_past_its_horizon() {
        let now = Utc::now();
        assert!(notice_visible(
            now,
            Some(now + chrono::TimeDelta::seconds(1))
        ));
        assert!(!notice_visible(now, Some(now)));
        assert!(!notice_visible(
            now,
            Some(now - chrono::TimeDelta::seconds(1))
        ));
        assert!(!notice_visible(now, None), "no notice is never visible");
    }

    #[test]
    fn the_resurrect_phrase_is_nonempty_and_deterministic() {
        let once = resurrect_notice_phrase("held work");
        assert!(!once.is_empty() && once.contains("held work"));
        assert_eq!(once, resurrect_notice_phrase("held work"));
    }
}

// ---- the recurring badge (DR-6/4, T13) ----------------------------------

#[cfg(test)]
mod files_board_roster_tests {
    use super::*;
    use crate::requests::BoardChannel;
    use taskboard_domain::{Board, BoardClocks, BoardId, ConnectorId, RemoteBoardBinding};

    /// One board inserted into the synthetic state (the
    /// `connector_status_tests` fixture shape).
    fn make(
        state: &mut AppState,
        id: BoardId,
        title: &str,
        remote: Option<taskboard_domain::RemoteBoardId>,
        connector: &str,
        archived: bool,
    ) {
        let epoch = BoardClocks::epoch();
        state.boards.insert(
            id,
            Board {
                id,
                remote: remote.map(|board| RemoteBoardBinding {
                    board,
                    connector: ConnectorId::from(connector),
                }),
                title: title.into(),
                color: taskboard_domain::Color::new(""),
                archived,
                deleted: false,
                clocks: BoardClocks {
                    title: epoch,
                    color: epoch,
                    archived: epoch,
                    deleted: epoch,
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
    }

    /// The synthetic anchor-card matrix (US-1/S2–S3): a files-bound
    /// board, a deck-bound board, two unbound boards whose map order
    /// differs from title order (the sort proof), and an archived
    /// files-bound board. The files binding rides a Deck-card-shaped
    /// connector name — the badge must not key on it (D-BF4).
    fn roster_state() -> (AppState, BoardId, BoardId, BoardId, BoardId, BoardId) {
        let files = BoardId::from_uuid(uuid::Uuid::now_v7());
        let deck = BoardId::from_uuid(uuid::Uuid::now_v7());
        let zeta = BoardId::from_uuid(uuid::Uuid::now_v7());
        let alpha = BoardId::from_uuid(uuid::Uuid::now_v7());
        let archived = BoardId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        make(
            &mut state,
            files,
            "files board",
            Some(taskboard_domain::RemoteBoardId::files(uuid::Uuid::now_v7())),
            "work",
            false,
        );
        make(
            &mut state,
            deck,
            "deck board",
            Some(taskboard_domain::RemoteBoardId::deck(1)),
            "work",
            false,
        );
        make(&mut state, zeta, "zeta", None, "", false);
        make(&mut state, alpha, "alpha", None, "", false);
        make(
            &mut state,
            archived,
            "shelved",
            Some(taskboard_domain::RemoteBoardId::files(uuid::Uuid::now_v7())),
            "files-sync",
            true,
        );
        (state, files, deck, zeta, alpha, archived)
    }

    /// US-1/S2 — the badge per binding channel (anchor card, lane on),
    /// the per-account sort `ThisConnection` → `LocalOnly` →
    /// `OtherConnection`, `(title, id)` inside a group, and the
    /// archived board staying in its channel group, flagged (US-1
    /// AC-2).
    #[test]
    fn us1_s2_badge_tone_and_sort_fold() {
        let (state, files, deck, zeta, alpha, _archived) = roster_state();
        let rows = files_board_roster(&state, true, "work");
        let title_of = |board: BoardId| {
            state
                .boards
                .get(&board)
                .map(|board| board.title.as_str())
                .expect("fixture board")
        };
        assert_eq!(
            rows.iter()
                .map(|row| title_of(row.board))
                .collect::<Vec<_>>(),
            vec!["deck board", "files board", "shelved", "alpha", "zeta"],
            "ThisConnection (the deck board rides the card's own connector — US-10 AC-3's home truth), then LocalOnly by (title), then OtherConnection — archived stays flagged in its channel group"
        );
        let by_title = |name: &str| {
            rows.iter()
                .find(|row| title_of(row.board) == name)
                .expect("row renders")
        };
        assert_eq!(
            by_title("files board").badge,
            FilesBoardBadge::ThisConnection
        );
        assert_eq!(
            by_title("deck board").badge,
            FilesBoardBadge::ThisConnection
        );
        assert_eq!(by_title("alpha").badge, FilesBoardBadge::LocalOnly);
        assert_eq!(by_title("files board").channel, Some(BoardChannel::Files));
        assert_eq!(by_title("deck board").channel, Some(BoardChannel::Deck));
        assert_eq!(by_title("alpha").channel, None);
        assert!(
            by_title("shelved").archived,
            "the archived board is flagged"
        );
        assert!(!by_title("files board").archived);
        // The lane off re-reads the same bindings: Files-bound reads
        // OtherConnection, LocalOnly unchanged.
        let rows_off = files_board_roster(&state, false, "work");
        let by_title_off = |name: &str| {
            rows_off
                .iter()
                .find(|row| {
                    state
                        .boards
                        .get(&row.board)
                        .map(|board| board.title.as_str() == name)
                        .expect("fixture board")
                })
                .expect("row renders")
        };
        assert_eq!(
            by_title_off("files board").badge,
            FilesBoardBadge::OtherConnection,
        );
        assert_eq!(by_title_off("alpha").badge, FilesBoardBadge::LocalOnly);
        // The deck fold is lane-independent: the home-connector truth
        // holds with the lane off too.
        assert_eq!(
            by_title_off("deck board").badge,
            FilesBoardBadge::ThisConnection
        );
        assert_eq!(by_title("files board").board, files);
        assert_eq!(by_title("deck board").board, deck);
        assert_eq!(by_title("alpha").board, alpha);
        assert_eq!(by_title("zeta").board, zeta);
    }

    /// US-10 AC-3 — the badges re-derive after the move: a Deck-bound
    /// board riding another connector reads `OtherConnection` with
    /// the rebind row (`Move to this Connection`) enabled without the
    /// files lane (archived alone withholds); after the binding
    /// re-targets the card's connector, the same fold reads
    /// `ThisConnection` with the switch action restored.
    #[test]
    fn us10_ac3_badges_re_derive_after_the_move() {
        let (state, _files, deck, _zeta, _alpha, _archived) = roster_state();
        // Foreign card ("other-deck"): the honest other-connection
        // state becomes actionable.
        let foreign = files_board_roster(&state, false, "other-deck");
        let row = foreign
            .iter()
            .find(|row| row.board == deck)
            .expect("the deck row renders");
        assert_eq!(row.badge, FilesBoardBadge::OtherConnection);
        assert_eq!(row.action, Some(FilesBoardAction::Rebind));
        assert!(row.action_enabled, "the rebind needs no files lane");
        // The move: the binding re-targets the card's connector (the
        // engine verb's atomic re-target, remote preserved) — the fold
        // re-derives on the next pass.
        let binding = state
            .boards
            .get(&deck)
            .and_then(|board| board.remote.as_ref())
            .expect("deck-bound fixture");
        let mut moved = state.clone();
        moved.boards.get_mut(&deck).unwrap().remote = Some(taskboard_domain::RemoteBoardBinding {
            connector: taskboard_domain::ConnectorId::from("other-deck"),
            board: binding.board,
        });
        let after = files_board_roster(&moved, false, "other-deck");
        let row = after
            .iter()
            .find(|row| row.board == deck)
            .expect("the deck row renders");
        assert_eq!(row.badge, FilesBoardBadge::ThisConnection);
        assert_eq!(row.action, Some(FilesBoardAction::Switch));
        assert!(
            !row.action_enabled,
            "the switch keeps the D6 rule (files_on ∧ !archived)"
        );
        // The archived foreign row withholds the rebind affordance's
        // activation (the honest disabled posture).
        let mut dead = state.clone();
        dead.boards.get_mut(&deck).unwrap().archived = true;
        let archived_row = files_board_roster(&dead, false, "other-deck")
            .into_iter()
            .find(|row| row.board == deck)
            .expect("archived decks stay visible");
        assert_eq!(archived_row.action, Some(FilesBoardAction::Rebind));
        assert!(!archived_row.action_enabled);
    }

    /// US-1/S2 — the badge label map pinned exhaustively to the UX
    /// plan §1's verbatim wording (the copy's single pinning site).
    #[test]
    fn us1_s2_verbatim_badge_labels_pinned() {
        assert_eq!(
            files_board_badge_label(FilesBoardBadge::ThisConnection),
            "Synced via this Connection",
        );
        assert_eq!(
            files_board_badge_label(FilesBoardBadge::LocalOnly),
            "No Sync · Local Only",
        );
        assert_eq!(
            files_board_badge_label(FilesBoardBadge::OtherConnection),
            "Synced via other Connection",
        );
    }

    /// US-1/S2 — the badge tone map onto the row badge's vocabulary,
    /// pinned exhaustively (success / neutral / info per the UX plan
    /// §1's tone ruling).
    #[test]
    fn us1_s2_badge_tone_map_is_exhaustive() {
        assert_eq!(
            files_board_badge_tone(FilesBoardBadge::ThisConnection),
            crate::SettingsBadgeTone::Success,
        );
        assert_eq!(
            files_board_badge_tone(FilesBoardBadge::LocalOnly),
            crate::SettingsBadgeTone::Neutral,
        );
        assert_eq!(
            files_board_badge_tone(FilesBoardBadge::OtherConnection),
            crate::SettingsBadgeTone::Info,
        );
    }

    /// US-1/S3 — the action label + enabled posture per channel
    /// (D6's table): Publish / Switch / Stop per channel; enabled =
    /// `files_on` ∧ !archived everywhere, so the non-anchor card and
    /// the archived row carry the honest disabled affordance, badge
    /// true to channel.
    #[test]
    fn us1_s3_action_label_and_enabled_postures() {
        let (state, .., archived) = roster_state();
        // Anchor card, lane on: every action enabled but the
        // archived row's.
        for row in files_board_roster(&state, true, "work") {
            let expected = row.board != archived;
            assert_eq!(row.action_enabled, expected, "row {:?}", row.board);
        }
        let by_channel = |channel: Option<BoardChannel>| {
            files_board_roster(&state, true, "work")
                .into_iter()
                .find(|row| row.channel == channel)
                .expect("a row of the channel renders")
        };
        assert_eq!(by_channel(None).action, Some(FilesBoardAction::Publish));
        assert_eq!(
            by_channel(Some(BoardChannel::Deck)).action,
            Some(FilesBoardAction::Switch)
        );
        assert_eq!(
            by_channel(Some(BoardChannel::Files)).action,
            Some(FilesBoardAction::Stop)
        );
        // Lane off: same labels, everything disabled (R-3's honest
        // posture — the action that would apply, unavailable).
        for row in files_board_roster(&state, false, "work") {
            assert!(!row.action_enabled, "lane off disables {:?}", row.board);
            assert!(row.action.is_some(), "the label still renders");
        }
    }

    /// US-1/S3 — the action label map pinned exhaustively to the
    /// journey tables' affordance names (the copy's single pinning
    /// site).
    #[test]
    fn us1_s3_action_labels_pinned() {
        assert_eq!(
            files_board_action_label(FilesBoardAction::Stop),
            "Stop Sync"
        );
        assert_eq!(
            files_board_action_label(FilesBoardAction::Switch),
            "Switch to Sync via this Connection",
        );
        assert_eq!(
            files_board_action_label(FilesBoardAction::Publish),
            "Sync via this Connection",
        );
        assert_eq!(
            files_board_action_label(FilesBoardAction::Rebind),
            "Move to this Connection",
        );
    }
}

#[cfg(test)]
mod recur_badge_tests {
    use super::*;
    use taskboard_domain::{
        DayCalendar, RecurBound, RecurPattern as Pattern, RecurRule, SeriesId, TaskClocks,
    };

    /// A local open head (the `tests::task` fixture is private to the
    /// sibling module; this needs only the badge-relevant fields).
    fn task() -> Task {
        Task {
            id: TaskId::from_uuid(uuid::Uuid::from_u128(1)),
            remote: None,
            label_memberships: std::collections::BTreeMap::new(),
            title: "badge head".into(),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack: StackId::from_uuid(uuid::Uuid::from_u128(2)),
            order: 0,
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: TaskClocks {
                title: taskboard_domain::BoardClocks::epoch(),
                description: taskboard_domain::BoardClocks::epoch(),
                duedate: taskboard_domain::BoardClocks::epoch(),
                scheduled: taskboard_domain::BoardClocks::epoch(),
                done: taskboard_domain::BoardClocks::epoch(),
                position: taskboard_domain::BoardClocks::epoch(),
                effort: taskboard_domain::BoardClocks::epoch(),
                importance: taskboard_domain::BoardClocks::epoch(),
                urgency: taskboard_domain::BoardClocks::epoch(),
                recur: taskboard_domain::BoardClocks::epoch(),
                kind: taskboard_domain::BoardClocks::epoch(),
                archived: taskboard_domain::BoardClocks::epoch(),
                deleted: taskboard_domain::BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        }
    }

    fn calendar() -> DayCalendar {
        DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("zero is a valid offset"),
        }
    }

    fn date(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    /// The epoch instant of `d`'s UTC midnight.
    fn midnight(d: chrono::NaiveDate) -> DateTime<Utc> {
        chrono::Utc
            .timestamp_opt((d - date(1970, 1, 1)).num_days() * 86_400, 0)
            .unwrap()
    }

    fn rule(
        pattern: taskboard_domain::RecurPattern,
        anchor: chrono::NaiveDate,
        bound: RecurBound,
    ) -> RecurRule {
        RecurRule {
            series: SeriesId::from_uuid(uuid::Uuid::from_u128(1)),
            anchor,
            pattern,
            bound,
            continued_from: None,
            paused_until: None,
            pause_span: None,
        }
    }

    #[test]
    fn the_paused_badge_names_the_pause_and_clears_with_it() {
        let day = calendar();
        let today = date(2026, 10, 21);
        let now = midnight(today);
        let mut t = task();
        let mut paused = rule(
            Pattern::Daily {
                every: taskboard_domain::EveryDays::new(1).unwrap(),
            },
            date(2026, 10, 1),
            RecurBound::None,
        );
        paused.paused_until = Some(date(2026, 10, 25));
        t.recur = Some(paused.clone());
        // Inside the pause: the chip names the truth, not a next
        // member (the covered members do not exist).
        let badge = recur_badge(&t, day, now).expect("open + rule shows");
        assert_eq!(badge.paused_until, Some(date(2026, 10, 25)));
        let label = recur_badge_label(&badge, today, now, &chrono::Utc);
        assert_ne!(label, String::new(), "the paused chip is never empty");
        // Structural determinism: same read, same phrase (no
        // wall-clock drift within a window).
        assert_eq!(recur_badge_label(&badge, today, now, &chrono::Utc), label);
        // An expired pause is inert (the domain law): the chip is
        // gone and the next-member phrase is back.
        let expired_label = recur_badge_label(&badge, date(2026, 10, 26), now, &chrono::Utc);
        assert_ne!(expired_label, label);
        assert_ne!(expired_label, String::new());
        // A pause past the Until bound: the badge renders the
        // pattern-only shape (schedule truth).
        paused.bound = RecurBound::Until(date(2026, 10, 20));
        t.recur = Some(paused);
        let badge = recur_badge(&t, day, now).expect("open + rule shows");
        assert_eq!(badge.next, None);
    }

    /// The span pause's gate (the time-storage round's C4-4, the
    /// span-bearing badge): a span standing at `now` renders the pause
    /// phrase, a lapsed one the pattern class — the branch's
    /// structural distinction and the half-open ceiling, never the
    /// wording (AGENTS §5). The legacy date badge's gate is the
    /// `the_paused_badge_names_the_pause_and_clears_with_it` pin; the
    /// span gate is this one.
    #[test]
    fn the_span_pause_phrase_keys_on_the_half_open_gate() {
        let today = date(2026, 10, 21);
        let span = taskboard_domain::habit::PauseSpan {
            from: midnight(date(2026, 10, 20)),
            until: midnight(date(2026, 10, 25)),
        };
        let badge = RecurBadge {
            next: None,
            stale: false,
            pattern: Pattern::Daily {
                every: taskboard_domain::EveryDays::new(1).unwrap(),
            },
            paused_until: None,
            pause_span: Some(span),
        };
        // Strictly inside the span: the pause branch renders.
        let inside = recur_badge_label(&badge, today, midnight(date(2026, 10, 22)), &chrono::Utc);
        assert!(!inside.is_empty(), "the standing span renders a label");
        // Past the until instant: the lapsed (pattern) class.
        let lapsed = recur_badge_label(&badge, today, midnight(date(2026, 10, 26)), &chrono::Utc);
        assert_ne!(
            inside, lapsed,
            "the standing and lapsed renderings are distinct classes"
        );
        // The ceiling instant itself (`now == span.until`) is the
        // lapsed class: the gate is half-open, and the day-granularity
        // label does not re-key at the boundary instant.
        let at_ceiling =
            recur_badge_label(&badge, today, midnight(date(2026, 10, 25)), &chrono::Utc);
        assert_eq!(
            at_ceiling, lapsed,
            "the ceiling instant renders the lapsed class"
        );
    }

    /// The posture's typed boundary (the time-storage round's C4-4):
    /// containment at `now` picks Active, the pre-start flank
    /// Scheduled, the post-end flank None — the D18 predicate's three
    /// regions, asserted as the enum (never label text).
    #[test]
    fn an_empty_span_is_inert_at_its_own_instant() {
        // PauseSpan is an invariant-free pair (habit.rs's type law): a
        // degenerate empty span (from == until) contains nothing, and
        // its own start instant is neither Active (the half-open
        // containment never fires at equality against an empty span)
        // nor Scheduled (the scheduled flank is strictly BEFORE the
        // start) — the inert None.
        let instant = midnight(date(2026, 10, 21));
        let empty = taskboard_domain::habit::PauseSpan {
            from: instant,
            until: instant,
        };
        assert_eq!(
            pause_span_posture(Some(&empty), instant),
            PauseBadgePosture::None,
            "an empty span at its own instant is neither active nor scheduled"
        );
    }

    /// The posture's typed boundary (the time-storage round's C4-4):
    /// containment at `now` picks Active, the pre-start flank
    /// Scheduled, the post-end flank None — the D18 predicate's three
    /// regions, asserted as the enum (never label text).
    #[test]
    fn pause_span_posture_picks_the_region_by_containment() {
        let day = calendar();
        let today = date(2026, 10, 21);
        let now = midnight(today);
        let span = |from: chrono::NaiveDate, through: chrono::NaiveDate| {
            taskboard_domain::habit::PauseSpan {
                from: day.day_first_instant(from),
                until: day
                    .day_first_instant(through.succ_opt().expect("the day after the through-date")),
            }
        };
        // Before the start: the scheduled posture (nothing excused).
        assert_eq!(
            pause_span_posture(Some(&span(date(2026, 10, 25), date(2026, 10, 27))), now),
            PauseBadgePosture::Scheduled {
                from: day.day_first_instant(date(2026, 10, 25))
            }
        );
        // Containing now: the active posture carrying the span's
        // start instant (the since half's source — the SPAN's from,
        // never the through-date).
        assert_eq!(
            pause_span_posture(Some(&span(date(2026, 10, 20), date(2026, 10, 27))), now),
            PauseBadgePosture::Active {
                since: day.day_first_instant(date(2026, 10, 20))
            }
        );
        // Past the end: inert.
        assert_eq!(
            pause_span_posture(Some(&span(date(2026, 10, 10), date(2026, 10, 20))), now),
            PauseBadgePosture::None
        );
        // No span at all: None (the legacy rows' posture).
        assert_eq!(pause_span_posture(None, now), PauseBadgePosture::None);
    }

    /// The habit row's posture (the time-storage round's C4-4): a
    /// legacy date-only pause (span `None`, through-date present)
    /// answers None — a legacy row must NOT grow a fabricated since
    /// half.
    #[test]
    fn pause_badge_posture_answers_none_for_a_legacy_date_row() {
        let mut habit = fixture_habit();
        habit.paused_until = Some(date(2026, 10, 25));
        assert_eq!(
            pause_badge_posture(&habit, midnight(date(2026, 10, 21))),
            PauseBadgePosture::None
        );
        // A span-bearing row answers by containment.
        let day = calendar();
        habit.pause_span = Some(taskboard_domain::habit::PauseSpan {
            from: day.day_first_instant(date(2026, 10, 25)),
            until: day.day_first_instant(date(2026, 10, 28)),
        });
        assert_eq!(
            pause_badge_posture(&habit, midnight(date(2026, 10, 21))),
            PauseBadgePosture::Scheduled {
                from: day.day_first_instant(date(2026, 10, 25))
            }
        );
    }

    /// The `habit_rows` paused bit's containment re-key (the
    /// time-storage round's C4-4, D18 reader 10): a scheduled span
    /// excuses nothing (the bit stays down while the posture arms), an
    /// active span renders the bit, a legacy date-only row keeps the
    /// date law.
    #[test]
    fn habit_rows_rekey_the_paused_bit_to_containment() {
        let day = calendar();
        let now = midnight(date(2026, 10, 21));
        let span = |from: chrono::NaiveDate, through: chrono::NaiveDate| {
            taskboard_domain::habit::PauseSpan {
                from: day.day_first_instant(from),
                until: day
                    .day_first_instant(through.succ_opt().expect("the day after the through-date")),
            }
        };
        let mut state = taskboard_domain::AppState::default();
        let board = taskboard_domain::BoardId::from(uuid::Uuid::from_u128(7));
        state.boards.insert(
            board,
            taskboard_domain::Board {
                id: board,
                remote: None,
                title: "board".into(),
                color: taskboard_domain::Color::new("#4ea784"),
                archived: false,
                deleted: false,
                clocks: taskboard_domain::BoardClocks {
                    title: now,
                    color: now,
                    archived: now,
                    deleted: now,
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
        let mut habit = fixture_habit();
        habit.board = board;
        // Scheduled: the bit stays down, the posture arms.
        habit.pause_span = Some(span(date(2026, 10, 25), date(2026, 10, 27)));
        habit.paused_until = Some(date(2026, 10, 27));
        let id = habit.id;
        state.habits.habits.insert(id, habit.clone());
        let rows = habit_rows(&state, board, now, day);
        assert_eq!(rows.len(), 1);
        assert!(
            !rows[0].paused,
            "a scheduled pause excuses nothing yet (containment)"
        );
        assert_eq!(
            rows[0].pause_posture,
            PauseBadgePosture::Scheduled {
                from: day.day_first_instant(date(2026, 10, 25))
            }
        );
        // Active: the bit rides containment.
        habit.pause_span = Some(span(date(2026, 10, 20), date(2026, 10, 27)));
        state.habits.habits.insert(id, habit.clone());
        let rows = habit_rows(&state, board, now, day);
        assert!(rows[0].paused, "the containing span renders the bit");
        assert!(matches!(
            rows[0].pause_posture,
            PauseBadgePosture::Active { .. }
        ));
        // Legacy date-only: the date law verbatim, no posture.
        habit.pause_span = None;
        habit.paused_until = Some(date(2026, 10, 25));
        state.habits.habits.insert(id, habit);
        let rows = habit_rows(&state, board, now, day);
        assert!(rows[0].paused, "the legacy date law renders the bit");
        assert_eq!(rows[0].pause_posture, PauseBadgePosture::None);
    }

    /// The badge phrase's structural shape (the time-storage round's
    /// C4-4): each posture renders a non-empty phrase and a lapsed
    /// legacy row renders today's no-since form — the wording itself
    /// is judged at the stage-3 walkthrough, never asserted.
    #[test]
    fn pause_badge_phrase_is_total_over_the_postures() {
        let day = calendar();
        let through = Some(date(2026, 10, 27));
        let scheduled = PauseBadgePosture::Scheduled {
            from: day.day_first_instant(date(2026, 10, 25)),
        };
        let active = PauseBadgePosture::Active {
            since: day.day_first_instant(date(2026, 10, 20)),
        };
        for phrase in [
            pause_badge_phrase(&PauseBadgePosture::None, through, &chrono::Utc),
            pause_badge_phrase(&active, through, &chrono::Utc),
            pause_badge_phrase(&scheduled, through, &chrono::Utc),
            pause_badge_phrase(&PauseBadgePosture::None, None, &chrono::Utc),
        ] {
            assert!(!phrase.is_empty(), "the phrase vocabulary is total");
        }
    }

    /// The recur chip's standing gate (the time-storage round's
    /// C4-4): a span stands while `now < until` (either bearing
    /// posture), a legacy date-only rule keeps the date comparison,
    /// a lapsed span is inert.
    #[test]
    fn recur_pause_standing_keys_on_the_span() {
        let day = calendar();
        let now = midnight(date(2026, 10, 21));
        let badge = |pause_span: Option<taskboard_domain::habit::PauseSpan>,
                     paused_until: Option<chrono::NaiveDate>| RecurBadge {
            next: None,
            stale: false,
            pattern: Pattern::Daily {
                every: taskboard_domain::EveryDays::new(1).unwrap(),
            },
            paused_until,
            pause_span,
        };
        let span = taskboard_domain::habit::PauseSpan {
            from: day.day_first_instant(date(2026, 10, 25)),
            until: day.day_first_instant(date(2026, 10, 28)),
        };
        assert!(
            recur_pause_standing(&badge(Some(span.clone()), None), now, date(2026, 10, 21)),
            "the scheduled span stands"
        );
        let active = taskboard_domain::habit::PauseSpan {
            from: day.day_first_instant(date(2026, 10, 20)),
            until: day.day_first_instant(date(2026, 10, 28)),
        };
        assert!(
            recur_pause_standing(&badge(Some(active), None), now, date(2026, 10, 21)),
            "the containing span stands"
        );
        let lapsed = taskboard_domain::habit::PauseSpan {
            from: day.day_first_instant(date(2026, 10, 10)),
            until: day.day_first_instant(date(2026, 10, 20)),
        };
        assert!(
            !recur_pause_standing(&badge(Some(lapsed), None), now, date(2026, 10, 21)),
            "a lapsed span is inert"
        );
        assert!(
            recur_pause_standing(
                &badge(None, Some(date(2026, 10, 25))),
                now,
                date(2026, 10, 21)
            ),
            "the legacy date law stands"
        );
        assert!(
            !recur_pause_standing(
                &badge(None, Some(date(2026, 10, 20))),
                now,
                date(2026, 10, 21)
            ),
            "an expired legacy pause is inert"
        );
        // The ceiling instant itself is inert: `now == span.until`
        // stands for nothing (the half-open span's law).
        let ceiling = taskboard_domain::habit::PauseSpan {
            from: day.day_first_instant(date(2026, 10, 18)),
            until: now,
        };
        assert!(
            !recur_pause_standing(&badge(Some(ceiling), None), now, date(2026, 10, 21)),
            "a span standing exactly at its own until-instant is inert"
        );
    }

    /// The badge tests' habit fixture (the repair test's shape): one
    /// live daily habit on a detached board.
    fn fixture_habit() -> taskboard_domain::habit::Habit {
        use taskboard_domain::habit::{HabitClocks, HabitTarget};
        taskboard_domain::habit::Habit {
            id: taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(11)),
            board: taskboard_domain::BoardId::from(uuid::Uuid::from_u128(12)),
            title: "badge".into(),
            description: String::new(),
            target: HabitTarget::PerDay(taskboard_domain::NonZeroCount::new(1).unwrap()),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: HabitClocks::all(midnight(date(2026, 10, 1))),
            continued_from: None,
            deleted: false,
            by: None,
            paused_until: None,
            pause_span: None,
        }
    }

    #[test]
    fn the_repair_target_answers_grace_and_quota_exactly() {
        use taskboard_domain::NonZeroCount;
        use taskboard_domain::habit::{Habit, HabitClocks, HabitTarget};
        let day = calendar();
        let today = date(2026, 10, 21);
        let now = midnight(today);
        let mut h = Habit {
            id: taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(1)),
            board: taskboard_domain::BoardId::from(uuid::Uuid::from_u128(2)),
            title: "repair".into(),
            description: String::new(),
            target: HabitTarget::PerDay(NonZeroCount::new(2).unwrap()),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: HabitClocks::all(chrono::Utc.timestamp_opt(100, 0).unwrap()),
            continued_from: None,
            deleted: false,
            by: None,

            paused_until: None,
            pause_span: None,
        };
        let mut counts = std::collections::BTreeMap::new();
        // Under quota, in grace: the make-up points at yesterday's
        // window with its count plus one.
        let target = habit_repair_target(&h, &counts, now, day).expect("under quota, in grace");
        assert_eq!(
            target.0.as_date(),
            taskboard_domain::habit::period_before(taskboard_domain::PeriodKind::Day, today)
        );
        assert_eq!(target.1, 1);
        // At quota: no repair (surplus logs are the +1's own business).
        counts.insert(target.0, 2);
        assert_eq!(habit_repair_target(&h, &counts, now, day), None);
        // Under quota but past the overflow grace: no repair. For a
        // daily habit the grace covers the whole day (the D-C8
        // arithmetic), so the out-of-grace leg rides a weekly habit
        // on its third day.
        h.target = HabitTarget::PerWeek(NonZeroCount::new(2).unwrap());
        let week = DayCalendar {
            day_start_time: chrono::NaiveTime::from_hms_opt(5, 0, 0).unwrap(),
            offset: chrono::FixedOffset::east_opt(0).expect("zero is a valid offset"),
        };
        let wednesday = chrono::NaiveDate::from_ymd_opt(2026, 10, 21).unwrap();
        let late = chrono::Utc
            .timestamp_opt(
                (wednesday - chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap()).num_days()
                    * 86_400
                    + 6 * 3_600,
                0,
            )
            .unwrap();
        let empty = std::collections::BTreeMap::new();
        assert_eq!(habit_repair_target(&h, &empty, late, week), None);
    }

    #[test]
    fn the_conversion_defaults_name_the_presets() {
        use taskboard_domain::recur::{EveryDays, EveryWeeks, MonthlyAnchor, RecurPattern};
        // Series → habit: the pre-selected chip is 1 per period.
        for pattern in [
            RecurPattern::Daily {
                every: EveryDays::new(3).unwrap(),
            },
            RecurPattern::Weekly {
                interval: EveryWeeks::new(2).unwrap(),
                on: taskboard_domain::WeekdaySet::new([chrono::Weekday::Mon]).expect("one weekday"),
            },
            RecurPattern::Monthly {
                on: MonthlyAnchor::OnDay(taskboard_domain::DayOfMonth::new(15).unwrap()),
            },
        ] {
            let target = convert_target_default(&pattern);
            assert_eq!(target.quota().get(), 1);
        }
        // Habit → series: the quota carries into the interval; the
        // anchors stay at the default.
        let per_day =
            taskboard_domain::HabitTarget::PerDay(taskboard_domain::NonZeroCount::new(3).unwrap());
        let pattern = convert_pattern_default(per_day);
        assert!(matches!(
            pattern,
            RecurPattern::Daily { every } if every.get() == 3
        ));
        let per_week = taskboard_domain::habit::HabitTarget::PerWeek(
            taskboard_domain::NonZeroCount::new(2).unwrap(),
        );
        assert!(matches!(
            convert_pattern_default(per_week),
            RecurPattern::Weekly { interval, .. } if interval.get() == 1
        ));
    }

    #[test]
    fn visibility_follows_rule_and_openness() {
        let day = calendar();
        let now = midnight(date(2026, 10, 21));
        let mut t = task();
        // No rule → None.
        assert_eq!(recur_badge(&t, day, now), None);
        // A rule on an open head → Some.
        t.recur = Some(rule(
            Pattern::Daily {
                every: taskboard_domain::EveryDays::new(1).unwrap(),
            },
            date(2026, 10, 1),
            RecurBound::None,
        ));
        let badge = recur_badge(&t, day, now).expect("open + rule shows");
        assert!(!badge.stale);
        assert_eq!(badge.next, Some(date(2026, 10, 22)));
        // A done head shows none (the successor carries the series).
        t.done = Some(now);
        assert_eq!(recur_badge(&t, day, now), None);
    }

    #[test]
    fn the_stale_head_badges_the_roll_target_with_the_overdue_decision() {
        let day = calendar();
        let now = midnight(date(2026, 10, 21));
        let mut t = task();
        t.scheduled = Some(midnight(date(2026, 10, 19)));
        t.recur = Some(rule(
            Pattern::Daily {
                every: taskboard_domain::EveryDays::new(1).unwrap(),
            },
            date(2026, 10, 1),
            RecurBound::None,
        ));
        let badge = recur_badge(&t, day, now).expect("stale head shows");
        assert!(badge.stale);
        assert_eq!(badge.next, Some(date(2026, 10, 21)));
        // The dateless sibling is never stale.
        let mut dateless = task();
        dateless.recur = Some(rule(
            Pattern::Daily {
                every: taskboard_domain::EveryDays::new(1).unwrap(),
            },
            date(2026, 10, 1),
            RecurBound::None,
        ));
        let badge = recur_badge(&dateless, day, now).expect("dateless shows");
        assert!(!badge.stale);
    }

    #[test]
    fn an_exhausted_until_bound_renders_the_pattern_only_badge() {
        let day = calendar();
        let now = midnight(date(2026, 10, 21));
        let mut t = task();
        t.recur = Some(rule(
            Pattern::Weekly {
                interval: taskboard_domain::EveryWeeks::new(1).unwrap(),
                on: taskboard_domain::WeekdaySet::new([chrono::Weekday::Mon]).unwrap(),
            },
            date(2026, 10, 5),
            RecurBound::Until(date(2026, 10, 19)),
        ));
        let badge = recur_badge(&t, day, now).expect("exhausted head still shows");
        assert_eq!(badge.next, None);
        // The pattern-only label is non-empty and deterministic.
        let label = recur_badge_label(&badge, date(2026, 10, 21), now, &chrono::Utc);
        assert!(!label.is_empty(), "the pattern-only label renders");
        assert_eq!(
            label,
            recur_badge_label(&badge, date(2026, 10, 21), now, &chrono::Utc)
        );
    }

    #[test]
    fn the_label_is_day_stable_within_a_window_and_deterministic() {
        let day = calendar();
        let mut t = task();
        t.recur = Some(rule(
            Pattern::Monthly {
                on: taskboard_domain::MonthlyAnchor::OnDay(
                    taskboard_domain::DayOfMonth::new(15).unwrap(),
                ),
            },
            date(2026, 10, 15),
            RecurBound::Count(taskboard_domain::OccurrenceCount::new(3).unwrap()),
        ));
        // Two `now`s inside one window (the 21st): identical labels —
        // day granularity keeps re-pushes diff-stable.
        let morning = midnight(date(2026, 10, 21));
        let evening = morning + chrono::TimeDelta::try_hours(20).unwrap();
        let a = recur_badge(&t, day, morning).expect("badge");
        let b = recur_badge(&t, day, evening).expect("badge");
        assert_eq!(a, b, "same window, same badge");
        let label_a = recur_badge_label(&a, day.today(morning), morning, &chrono::Utc);
        assert!(!label_a.is_empty(), "the label renders");
        assert_eq!(
            label_a,
            recur_badge_label(&b, day.today(evening), evening, &chrono::Utc)
        );
        // The day bucket arithmetic the phrase rides: the next member
        // (Nov 15) sits 25 days out from the 21st.
        assert_eq!(
            duration_bucket(
                chrono::TimeDelta::try_days(
                    a.next
                        .expect("next")
                        .signed_duration_since(date(2026, 10, 21))
                        .num_days()
                )
                .expect("25d"),
            ),
            DurationBucket::Days(25)
        );
    }
}

// ---- The habits section (DR-6/6, §4.6) --------------------------------------

/// One today-view tracker row (the row source the section model and
/// the id table build from): the same shape the CLI's list projection
/// speaks — count/quota/streak derive from the domain functions, the
/// chip is presentation-only, `met` restyles but never disables.
// clippy::struct_excessive_bools: the four flags are the design —
// each a *typed posture bit* (repair mount, its invert side, the met
// restyle, HF4's off-schedule mark), never a boolean-parameter knot;
// the row is built once per refresh from domain facts.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // the typed state bits ARE the row's shape
pub struct HabitRow {
    /// The habit's id (the id table's entry).
    pub habit: taskboard_domain::HabitId,
    /// Display title.
    pub title: String,
    /// The quota phrase (`3/day`).
    pub target_phrase: String,
    /// The current window's stored count.
    pub count: u32,
    /// The quota (≥ 1).
    pub quota: u32,
    /// The streak (the conversion seam unioned in).
    pub streak: u32,
    /// The display chip; in no ordering path anywhere (D-C13).
    pub chip: Option<chrono::NaiveTime>,
    /// The optional display/nudge anchor day (chunk 4's field, H2 D2
    /// — display only, the O-1 option-b law): the day chip joins the
    /// time chip in the card's scheduled slot.
    pub anchor_day: Option<taskboard_domain::AnchorDay>,
    /// The make-up affordance's mount flag (issue #506, plan D-7):
    /// `habit_repair_target` answered `Some` — the button mounts (in
    /// the edit cluster's gate), the dispatch carries the tuple.
    pub repair: bool,
    /// The repair's invertibility bit (#1555, the #1519 chunk-5 D-6
    /// rewrite): trivially true whenever the affordance mounts —
    /// under the event grammar every repair dispatches an
    /// `AdjustHabitLog` whose journal entry carries a
    /// `PreImage::HabitEventWindow` snapshot, so the inverse always
    /// exists. The legacy mirror-row heuristic is deleted with the
    /// mirror (#1542). Meaningless when `repair` is false (no
    /// affordance renders).
    pub repair_undoable: bool,
    /// The typed planned-skip bit (HF1, W-2): the current canonical
    /// window derives skipped (the mark grammar, Ruling B) — the row
    /// renders the typed skip chip instead of the miss posture
    /// (display only).
    pub skip: bool,
    /// The paused bit (HF1, W-4; re-keyed by the time-storage round's
    /// C4-4): a span-bearing row reads the landed containment
    /// predicate (`habit_is_paused_at` — a *scheduled* pause excuses
    /// nothing yet); a legacy date-only row keeps the date law
    /// (`today <= paused_until`, the fallback at `habit.rs`). The row
    /// renders the paused badge with the through-date (display only).
    pub paused: bool,
    /// The pause badge's typed posture (the time-storage round's
    /// C4-4): the span's position against `now` — [`PauseBadgePosture`]
    /// — the badge's since/scheduled vocabulary's input. A legacy
    /// date-only row answers [`PauseBadgePosture::None`] (today's
    /// posture, no since half).
    pub pause_posture: PauseBadgePosture,
    /// The running bit (journey plan 2026-11-24 W-4/D-7, #1305): this
    /// habit's open time entry exists — the card fold reports
    /// `RunningHere` and the elapsed chip mounts (display derives at
    /// read, never cached).
    pub running_here: bool,
    /// The open entry's elapsed phrase (W-5): `open_elapsed_phrase`
    /// over the open entry's start (empty while not running).
    pub elapsed_phrase: String,
    /// The inclusive pause-through date (the badge's meta text;
    /// `None` while unpaused).
    pub paused_until: Option<chrono::NaiveDate>,
    /// The restyle flag.
    pub met: bool,
    /// HF4 (US-5/S3, R-6): the today row's off-schedule bit — `true`
    /// exactly when the habit's effective day set exists and *today*
    /// is not one of its scheduled days (a week/month window's
    /// non-scheduled day: no due posture, no nudge). Daily habits and
    /// day-set-free habits render `false` (byte-identical rows).
    pub off_schedule: bool,
}

/// The board's **live** habits in stored manual `(order, id)` order
/// (D-C13 — the negative `anchor_time` property extends to this
/// layer). One ordering derivation for every consumer that must agree
/// with the rendered section — the today view's habit rows, the
/// today walk's domain (`view_state::today_rows`), and the reorder
/// mint's board-scoped order — so the walk's landing, the section
/// model, and the slot arithmetic key the same sequence.
#[must_use]
pub(crate) fn live_habits_in_order(
    state: &taskboard_domain::AppState,
    board: taskboard_domain::BoardId,
) -> Vec<&taskboard_domain::Habit> {
    let mut live: Vec<&taskboard_domain::Habit> = state
        .habits
        .habits
        .values()
        .filter(|h| h.is_live() && h.board == board)
        .collect();
    live.sort_by_key(|h| (h.order, h.id));
    live
}

/// One board's habit rows (pure): the board's **live** habits in
/// stored manual `(order, id)` order, the count read from the current
/// window's row, the streak the domain walk unioned through the
/// conversion seam. Re-recorded 2026-11-24 (round-6 A1 D-2, #1301):
/// this is the board-scoped INNER reader — the Today view's row
/// source is [`today_habit_rows`], which folds it over the live
/// boards; the board view (if any surface scopes again) and the
/// reorder mint's arithmetic keep this reader. The rows derive from
/// the event grammar (the #1519 chunk-5 re-key): counts, streak and
/// skip posture all read the derived window views.
#[must_use]
pub fn habit_rows(
    state: &taskboard_domain::AppState,
    board: taskboard_domain::BoardId,
    now: DateTime<Utc>,
    day: taskboard_domain::DayCalendar,
) -> Vec<HabitRow> {
    let today = day.today(now);
    let live = live_habits_in_order(state, board);
    live.iter()
        .map(|habit| {
            let window = taskboard_domain::WindowStart::of_period(habit.target.kind(), today);
            let (counts, posture) = taskboard_domain::habit_event::derived_window_views(
                habit,
                state.habits.events.values(),
                day,
            );
            let count = counts.get(&window).copied().unwrap_or(0);
            let quota = habit.target.quota().get();
            let repair_target = habit_repair_target(habit, &counts, now, day);
            let open_habit_entry = state
                .habits
                .time_log
                .values()
                .find(|entry| entry.habit == habit.id && entry.end.is_none());
            HabitRow {
                habit: habit.id,
                title: habit.title.clone(),
                target_phrase: habit_target_phrase(habit.target),
                count,
                quota,
                streak: taskboard_domain::habit_streak_unioned(
                    habit,
                    &counts,
                    &posture,
                    &state.tasks,
                    now,
                    day,
                ),
                chip: habit.anchor_time,
                anchor_day: habit.anchor_day,
                repair: repair_target.is_some(),
                // The repair is always invertible under the event
                // grammar (#1555, plan D-6): every repair's journal
                // entry snapshots `PreImage::HabitEventWindow`, so the
                // mount flag IS the invertibility fact.
                repair_undoable: repair_target.is_some(),
                met: count >= quota,
                skip: posture.get(&window).is_some_and(|skip| *skip),
                // The containment re-key (the time-storage round's
                // C4-4, D18 reader 10): a span-bearing row reads the
                // landed predicate; a legacy date-only row keeps the
                // date law (the fallback at habit.rs).
                paused: taskboard_domain::habit_is_paused_at(habit, now)
                    || (habit.pause_span.is_none()
                        && habit.paused_until.is_some_and(|until| until >= today)),
                paused_until: habit.paused_until,
                pause_posture: pause_badge_posture(habit, now),

                // HF4's display bit (US-5/S3): the domain's membership
                // rule read once, here — the row shows the off-day
                // state for week/month habits with a set; everything
                // else is today's posture.
                off_schedule: habit
                    .effective_scheduled_days()
                    .is_some_and(|set| !set.contains(today.weekday())),
                // W-4/D-7 (#1305): the open entry IS the running timer —
                // the fold reads the map, nothing ticks. One scan feeds
                // both halves (the running bit and the elapsed phrase).
                running_here: open_habit_entry.is_some(),
                elapsed_phrase: open_habit_entry
                    .map_or_else(String::new, |entry| open_elapsed_phrase(entry.start, now)),
            }
        })
        .collect()
}

/// The quota phrase (`3/day`, `1/week`, `12/month`).
#[must_use]
pub fn habit_target_phrase(target: taskboard_domain::HabitTarget) -> String {
    use taskboard_domain::PeriodKind;
    let unit = match target.kind() {
        PeriodKind::Day => "day",
        PeriodKind::Week => "week",
        PeriodKind::Month => "month",
    };
    format!("{}/{}", target.quota().get(), unit)
}

/// The make-up affordance's target (issue #506, plan D-7): `Some`
/// while the previous window is under quota **and** still within its
/// 24 h overflow grace (the D-C8 arithmetic, read-side only — the
/// same constants [`taskboard_domain::habit::log_window`] composes;
/// the domain function is called, never edited). The tuple is the
/// exact `AdjustHabitLog` payload the button dispatches: the previous
/// window and its count plus one — what you click is what increments,
/// no re-derivation at dispatch. The attribution decision itself
/// stays the domain's.
#[must_use]
pub fn habit_repair_target(
    habit: &taskboard_domain::habit::Habit,
    counts: &std::collections::BTreeMap<taskboard_domain::WindowStart, u32>,
    now: DateTime<Utc>,
    day: taskboard_domain::days::DayCalendar,
) -> Option<(taskboard_domain::WindowStart, u32)> {
    let kind = habit.target.kind();
    let quota = habit.target.quota().get();
    let natural = taskboard_domain::WindowStart::of_period(kind, day.today(now));
    let prev_date = taskboard_domain::habit::period_before(kind, natural.as_date());
    let grace_end =
        taskboard_domain::habit::period_end(kind, prev_date, day) + TimeDelta::hours(24);
    if now >= grace_end {
        return None;
    }
    let prev = taskboard_domain::WindowStart::of_period(kind, prev_date);
    let count = counts.get(&prev).copied().unwrap_or(0);
    (count < quota).then_some((prev, count + 1))
}

/// The create form's quota field outcome (round-7 D-7.2): the typed
/// parse errors the field can produce. Zero is its own variant — the
/// structural mint refusal made visible — and an out-of-`u32` figure
/// is distinct from junk so the hint can name the boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuotaParseError {
    /// The text is not an unsigned integer.
    NotANumber,
    /// The number parses but exceeds the count's storage range.
    OutOfRange,
    /// The number is zero — `NonZeroCount` has no zero.
    Zero,
}

/// The quota field's per-keystroke parse (round-7 D-7.2, the
/// `parse_timer_when` twin at the create form's trust boundary):
/// whitespace-trimmed unsigned text through the
/// [`taskboard_domain::NonZeroCount`] mint
/// — the zero refusal is structural, never a string check. Empty text
/// is the field's default: it commits as 1.
///
/// # Errors
///
/// [`QuotaParseError`] for junk, an out-of-range figure, or zero —
/// the mint's own refusal surfaced.
pub fn parse_habit_quota(text: &str) -> Result<taskboard_domain::NonZeroCount, QuotaParseError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return taskboard_domain::NonZeroCount::new(1).map_err(|_| QuotaParseError::Zero);
    }
    let parsed: u64 = trimmed.parse().map_err(|_| QuotaParseError::NotANumber)?;
    let count = u32::try_from(parsed).map_err(|_| QuotaParseError::OutOfRange)?;
    taskboard_domain::NonZeroCount::new(count).map_err(|_| QuotaParseError::Zero)
}

/// The create form's quota field flavours (the timer-when validity's
/// twin): neutral is the untouched field, valid commits, invalid
/// carries a hint. The adapter maps this onto the Slint
/// `FieldValidity` enum — presentation stays slint-free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuotaValidity {
    Neutral,
    Valid,
    Invalid,
}

/// The quota field's syntax hint (the `TIMER_SYNTAX_HINT` twin): one
/// honest sentence per refusal, keyed by the typed parse outcome.
#[must_use]
pub fn habit_quota_error_hint(error: QuotaParseError) -> &'static str {
    match error {
        QuotaParseError::NotANumber => "Whole number of completions (e.g. 3).",
        QuotaParseError::OutOfRange => "Too large — pick a smaller quota.",
        QuotaParseError::Zero => "The quota counts at least 1.",
    }
}

/// The quota field's per-keystroke validity fold (the
/// `timer_when_validity` twin): total over any text — empty is the
/// untouched default, a minted quota is valid, every parse miss is
/// invalid with its refusal's hint. The adapter maps the pair onto
/// the Slint `FieldValidity` + hint properties.
#[must_use]
pub fn habit_quota_validity(text: &str) -> (QuotaValidity, &'static str) {
    if text.trim().is_empty() {
        return (QuotaValidity::Neutral, "");
    }
    match parse_habit_quota(text) {
        Ok(_) => (QuotaValidity::Valid, ""),
        Err(error) => (QuotaValidity::Invalid, habit_quota_error_hint(error)),
    }
}

/// The conversion flow's default quota (issue #506, plan D-2): the
/// series pattern's pre-selected chip — `Daily(n) → PerDay(1)`,
/// `Weekly{..} → PerWeek(1)`, `Monthly{..} → PerMonth(1)`. A starting
/// point, never silent: the confirm strip names the mapping.
#[must_use]
/// # Panics
///
/// Only via the constant mint's `expect` (`1` is in the mint's
/// domain by construction) — never an input condition.
pub fn convert_target_default(
    pattern: &taskboard_domain::recur::RecurPattern,
) -> taskboard_domain::habit::HabitTarget {
    use taskboard_domain::habit::HabitTarget;
    use taskboard_domain::recur::RecurPattern as P;
    let one = taskboard_domain::NonZeroCount::new(1).expect("1 is in the mint's domain");
    match pattern {
        P::Daily { .. } => HabitTarget::PerDay(one),
        P::Weekly { .. } => HabitTarget::PerWeek(one),
        P::Monthly { .. } => HabitTarget::PerMonth(one),
    }
}

/// The reverse default (issue #506, plan D-2): the quota's series
/// mapping — `PerDay(n) → Daily(n)`, `PerWeek(n) → Weekly on
/// Monday`, `PerMonth(n) → Monthly on the 1st`. The quota has no
/// series analog (a member is a completion, not a quota) — the
/// weekday/on-day anchors stay at the default, editable later through
/// the repeat surface.
#[must_use]
/// # Panics
///
/// Only via the constant/default mints' `expect`s (`1` and a
/// quota-carried count are in the mints' domains by construction) —
/// never an input condition.
pub fn convert_pattern_default(
    target: taskboard_domain::habit::HabitTarget,
) -> taskboard_domain::recur::RecurPattern {
    use taskboard_domain::recur::{
        DayOfMonth, EveryDays, EveryWeeks, MonthlyAnchor, RecurPattern, WeekdaySet,
    };
    match target {
        taskboard_domain::HabitTarget::PerDay(n) => RecurPattern::Daily {
            every: EveryDays::new(u16::try_from(n.get()).unwrap_or(u16::MAX))
                .expect("the quota carried a minted count"),
        },
        taskboard_domain::habit::HabitTarget::PerWeek(_) => RecurPattern::Weekly {
            interval: EveryWeeks::new(1).expect("1 is in the mint's domain"),
            on: WeekdaySet::new([chrono::Weekday::Mon]).expect("one weekday is a set"),
        },
        taskboard_domain::habit::HabitTarget::PerMonth(_) => RecurPattern::Monthly {
            on: MonthlyAnchor::OnDay(DayOfMonth::new(1).expect("1 is in the mint's domain")),
        },
    }
}

/// The row's progress phrase ("water 5/8"): a presentation-side
/// derivation from the stored `count`/`quota` — never a state column.
#[must_use]
pub fn habit_progress_phrase(row: &HabitRow) -> String {
    format!("{}/{}", row.count, row.quota)
}

/// The quota popover's typed seed (D3a W-8, #1196): the stored quota
/// travels to the popover draft intact. The draft property's `i32`
/// domain is the only narrower type on the path — a quota above it
/// clamps at the domain max, and THAT is the documented clamp: the
/// seed never falls back to a floor of 1 (the opener invents no
/// data). The commit side re-mints through `NonZeroCount` unchanged.
#[must_use]
pub fn quota_seed(quota: u32) -> i32 {
    i32::try_from(quota).unwrap_or(i32::MAX)
}

/// The kiosk gate (D-P13, remediated 2026-11-15 per UX R-1 D-2 — the
/// T-7 visible-gating grammar, #790): the flag is the row actions'
/// ENABLEMENT, never a mount gate — the +1/reorder/repair/convert/
/// create affordances render disabled on the appliance (the greyed
/// control reads "exists, not for this device"), never unmounted. The
/// derivation is the same `!kiosk`; the honest name is the fix.
#[must_use]
pub const fn habit_editing_enabled(kiosk: bool) -> bool {
    !kiosk
}

/// The reorder pair's mint (#1198 chunk A1 D1 — one arithmetic, one
/// home): **target gap indices** into the section's live `(order,
/// id)` row source, never absolute orders — a dense list has no free
/// integer to mint into, so the engine resolves the move
/// (`StateCommand::HabitReorder`). Up steps to the row above's gap
/// (`position - 1`); down crosses the lower neighbour
/// (`position + 2` — `position + 1` is the mover's own bottom edge,
/// the engine's in-place no-op). `None` at either end is the typed
/// `NoTarget` refusal's input (the boundary posture, not an engine
/// error). Menu open, keyboard walk, and drop gap all converge here.
pub type HabitMoveSlots = (
    Option<(taskboard_domain::HabitId, usize)>,
    Option<(taskboard_domain::HabitId, usize)>,
);
#[must_use]
pub fn habit_move_slots(
    state: &taskboard_domain::AppState,
    habit: taskboard_domain::HabitId,
) -> HabitMoveSlots {
    let Some(row) = state.habits.habits.get(&habit) else {
        return (None, None); // stale: no board, no position
    };
    let rows = live_habits_in_order(state, row.board);
    let position = rows.iter().position(|h| h.id == habit);
    let up = position
        .and_then(|p| p.checked_sub(1))
        .map(|target| (habit, target));
    let down = position.and_then(|p| {
        let target = p + 2;
        (target <= rows.len()).then_some((habit, target))
    });
    (up, down)
}

/// The today view's habit rows (pure; #1301, round-6 A1 D-2,
/// 2026-11-24): the **aggregate over all live boards** — each board's
/// [`habit_rows`] in canonical board order (the board bar's order,
/// `live_boards`), stored `(order, id)` within a board. The board-free
/// law: the Today view has no viewed board, so what renders is the
/// whole live fold; an archived or deleted board's habits never
/// appear (`live_boards`'s filter), and zero live boards contribute
/// no rows (the section collapses per the D7 empty-collapse law).
/// The reorder mint stays board-scoped (`habit_move_slots` reads
/// [`live_habits_in_order`] of the habit's own board).
#[must_use]
pub fn today_habit_rows(
    state: &taskboard_domain::AppState,
    now: DateTime<Utc>,
    day: taskboard_domain::DayCalendar,
) -> Vec<HabitRow> {
    let mut rows = Vec::new();
    for board in live_boards(state) {
        rows.extend(habit_rows(state, board.id, now, day));
    }
    rows
}

/// The focused-subject key translation (chunk 8 D3): at the dispatch
/// entry, a task-row verb resolved under a habit-focused walk maps to
/// its habit twin — the preset tables stay the single source of stroke
/// truth (one stroke, one binding per context; duplicating the task
/// strokes for habit ids would fork the grammar). Deliberately
/// unmapped: `TaskEdit` (H4's reserved editing verbs — the stroke
/// falls through to the typed `NoTarget` refusal rather than a dead
/// row) and `TaskDelete` (no habit delete verb until H4). Every other
/// id, and every dispatch under a task-focused or focusless walk, is
/// the identity — pointer paths are untouched by construction.
#[must_use]
pub fn translate_for_subject(
    id: crate::actions::ActionId,
    subject: Option<RowSubject>,
) -> crate::actions::ActionId {
    match (id, subject) {
        (crate::actions::ActionId::TaskComplete, Some(RowSubject::Habit(_))) => {
            crate::actions::ActionId::HabitLog
        }
        (id, _) => id,
    }
}

// ---- The habit history view (HF3, W-8/W-10; US-7/US-9, #957/#963) ----

/// One canonical window's typed state (US-7 AC-1): the month grid's
/// cells color by THIS enum — never text bits (round law (a)). The
/// classification reads the landed HF1/HF4 producers verbatim: the
/// typed skip mark and `paused_until` (the streak walk's transparent
/// arms), and `preschedule_window` (R-6's weekly/monthly pre-due
/// posture) — the same arms the domain's adherence walk consults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HabitWindowState {
    /// The window's count reached the quota.
    Met,
    /// Under quota, grace still open (the walk's transparent
    /// pending window).
    Pending,
    /// A typed planned skip (HF1): the window derives skipped (the
    /// mark grammar's newest-mark law), under quota.
    Skipped,
    /// Covered by a pause-through span (HF1): transparent whatever
    /// the row says (the walk's first arm).
    Paused,
    /// Before the window's first scheduled day (HF4, R-6:
    /// weekly/monthly day sets only — never a daily class).
    PreSchedule,
    /// Under quota, grace closed — the only miss posture.
    Missed,
    /// Analytically inert (D-H12): a former-kind row never renders
    /// as a miss.
    Inert,
}

/// One grid cell: the canonical window, its typed state, and the
/// count column (US-9's per-period total).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HabitWindowCell {
    /// The canonical period-start of the window.
    pub window: chrono::NaiveDate,
    /// The typed state the cell colors by.
    pub state: HabitWindowState,
    /// The window's stored count.
    pub count: u32,
}

/// One visible month of the history grid (pure projection over the
/// derived window views — W-8's no-command reason per US-7/S2–S4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HabitHistoryMonth {
    /// The visible month's anchor (its 1st).
    pub month: chrono::NaiveDate,
    /// One cell per canonical window of the visible month, in
    /// chronological order.
    pub cells: Vec<HabitWindowCell>,
    /// The pager clamps at the log's edges: `true` while an earlier
    /// current-kind window exists (US-7 AC-4).
    pub can_page_back: bool,
    /// `true` while the visible month is before the current month.
    pub can_page_forward: bool,
}

/// The typed statistics model (W-10, US-9/S1): the domain fns'
/// values, carried verbatim — the empty state rides the domain's
/// typed `AdherenceRatio::is_empty`, never a 0 % posture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HabitStatistics {
    /// Met / scheduled windows (the ratio's own typed empty state).
    pub adherence: taskboard_domain::AdherenceRatio,
    /// The best historical run.
    pub best_streak: u32,
    /// Per-window counts (the grid's count column source).
    pub totals: std::collections::BTreeMap<taskboard_domain::WindowStart, u32>,
}

/// The habit's typed statistics over the domain horizon (W-10's
/// projection seam: pure, total, no commands).
#[must_use]
pub fn habit_statistics(
    habit: &taskboard_domain::habit::Habit,
    counts: &std::collections::BTreeMap<taskboard_domain::WindowStart, u32>,
    posture: &std::collections::BTreeMap<taskboard_domain::WindowStart, bool>,
    now: chrono::DateTime<chrono::Utc>,
    day: taskboard_domain::DayCalendar,
) -> HabitStatistics {
    HabitStatistics {
        adherence: taskboard_domain::habit::adherence(habit, counts, posture, now, day),
        best_streak: taskboard_domain::habit::best_streak(habit, counts, posture, now, day),
        totals: taskboard_domain::habit::per_period_totals(counts),
    }
}

/// The visible month's grid (US-7 AC-1/AC-4): one cell per canonical
/// window of `month`'s calendar month, classified by the walk's
/// semantics (met / pending / missed; D-H12 rows never render as
/// misses). Pager bounds clamp at the log's current-kind horizon and
/// the current month — no wrap (US-7/S3).
///
/// # Panics
///
/// Panics only if chrono cannot represent the month's day count — a
/// programming error, not an input condition.
#[must_use]
pub fn habit_history_month(
    habit: &taskboard_domain::habit::Habit,
    counts: &std::collections::BTreeMap<taskboard_domain::WindowStart, u32>,
    posture: &std::collections::BTreeMap<taskboard_domain::WindowStart, bool>,
    month: chrono::NaiveDate,
    now: chrono::DateTime<chrono::Utc>,
    day: taskboard_domain::DayCalendar,
) -> HabitHistoryMonth {
    use chrono::Days;
    let kind = habit.target.kind();
    let quota = habit.target.quota().get();
    let grace = chrono::TimeDelta::try_hours(24).expect("24 h is representable");
    let month_floor =
        taskboard_domain::habit::period_start(taskboard_domain::PeriodKind::Month, month);
    let month_ceil =
        taskboard_domain::habit::period_after(taskboard_domain::PeriodKind::Month, month_floor);
    // The canonical windows of the current kind whose start falls
    // inside the visible calendar month.
    let mut windows = Vec::new();
    match kind {
        taskboard_domain::PeriodKind::Day => {
            let mut cursor = month_floor;
            while cursor < month_ceil {
                windows.push(cursor);
                cursor = cursor
                    .checked_add_days(Days::new(1))
                    .expect("in-month day step");
            }
        }
        taskboard_domain::PeriodKind::Week => {
            // ISO Mondays inside the month: step from the month's
            // first week's Monday.
            let mut cursor = taskboard_domain::habit::period_start(
                taskboard_domain::PeriodKind::Week,
                month_floor,
            );
            while cursor < month_ceil {
                if cursor >= month_floor {
                    windows.push(cursor);
                }
                cursor = cursor.checked_add_days(Days::new(7)).expect("week step");
            }
        }
        taskboard_domain::PeriodKind::Month => {
            windows.push(month_floor);
        }
    }
    let cells = windows
        .iter()
        .map(|window| {
            let window_start = taskboard_domain::WindowStart::of_period(kind, *window);
            let count = counts.get(&window_start).copied().unwrap_or(0);
            let state = if habit.paused_until.is_some_and(|until| {
                taskboard_domain::habit::pause_covers_window(kind, *window, until)
            }) {
                // Pause coverage first — the walk's composing arm.
                HabitWindowState::Paused
            } else if count >= quota {
                HabitWindowState::Met
            } else if posture.get(&window_start).is_some_and(|skip| *skip) {
                HabitWindowState::Skipped
            } else if taskboard_domain::habit::preschedule_window(
                habit,
                taskboard_domain::WindowStart::of_period(kind, *window),
                day.today(now),
            ) {
                HabitWindowState::PreSchedule
            } else {
                let grace_end = taskboard_domain::habit::period_end(kind, *window, day) + grace;
                if now >= grace_end {
                    HabitWindowState::Missed
                } else {
                    HabitWindowState::Pending
                }
            };
            HabitWindowCell {
                window: *window,
                state,
                count,
            }
        })
        .collect();
    // The pager's clamp edges: the earliest current-kind canonical
    // row's month (below it there is no data — the horizon's floor)
    // and the current month.
    let earliest = counts.keys().map(|window| window.as_date()).min();
    let current_month =
        taskboard_domain::habit::period_start(taskboard_domain::PeriodKind::Month, day.today(now));
    let can_page_back = earliest.is_some_and(|earliest| {
        taskboard_domain::habit::period_start(taskboard_domain::PeriodKind::Month, earliest)
            < month_floor
    });
    let can_page_forward = month_floor < current_month;
    HabitHistoryMonth {
        month: month_floor,
        cells,
        can_page_back,
        can_page_forward,
    }
}

/// One per-day grid cell (US-8, #1144): the calendar day and its
/// overlay count (`0` = no overlay fact — the cell renders empty, no
/// invention).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HabitDayCell {
    /// The calendar day.
    pub day: chrono::NaiveDate,
    /// The day's overlay count (`0` = no fact).
    pub count: u32,
}

/// The week/month habit's per-day grid projection (US-8, #1144, W-11;
/// the #1519 chunk-5 heatmap re-key, plan D-2): one cell per calendar
/// day of the visible month, fed by the derived per-day counts
/// ([`taskboard_domain::habit_event::derive_day_counts`] over the
/// habit's events — the device-local day-overlay twin is deleted).
/// Pure display data: this projection never feeds a stats read. A day
/// with no derived completion renders `count: 0` — the empty cell, no
/// invention.
///
/// # Panics
///
/// Panics only if chrono cannot step a day inside the visible month —
/// a programming error, not an input condition.
#[must_use]
pub fn habit_history_day_cells(
    day_counts: &std::collections::BTreeMap<chrono::NaiveDate, u32>,
    month: chrono::NaiveDate,
) -> Vec<HabitDayCell> {
    let month_floor =
        taskboard_domain::habit::period_start(taskboard_domain::PeriodKind::Month, month);
    let month_ceil =
        taskboard_domain::habit::period_after(taskboard_domain::PeriodKind::Month, month_floor);
    let mut cells = Vec::new();
    let mut cursor = month_floor;
    while cursor < month_ceil {
        // The heatmap derives from the synced event log (the #1519
        // chunk-5 re-key, plan D-2): the per-day counts come from
        // `derive_day_counts` over the habit's events — the
        // device-local day-overlay twin is deleted.
        let count = day_counts.get(&cursor).copied().unwrap_or(0);
        cells.push(HabitDayCell { day: cursor, count });
        cursor = cursor
            .checked_add_days(chrono::Days::new(1))
            .expect("in-month day step");
    }
    cells
}

/// The month header ("November 2026"): the grid's address label.
/// The caller freezes the clock feeding `month` (committed-artifact
/// law) — this is a pure month-date formatter, never a wall-clock
/// read.
#[must_use]
pub fn habit_month_label(month: chrono::NaiveDate) -> String {
    use chrono::Datelike as _;
    let name = match month.month() {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        _ => "December",
    };
    format!("{name} {}", month.year())
}

/// The nudge preview's day phrase (#1035, W-13, US-9): names the
/// derived day. The blank-time posture (#1212) renders the day alone —
/// the projection never invents a clock time.
#[must_use]
pub fn habit_nudge_anchor_phrase(day: chrono::NaiveDate) -> String {
    format!("on {}", day.format("%a %Y-%m-%d"))
}

/// The pager's month flip: `delta` −1/+1 steps of calendar months,
/// clamped to chrono's representable range (the ends hold).
///
/// # Panics
///
/// Panics only if chrono cannot represent the month arithmetic — a
/// programming error, not an input condition.
#[must_use]
pub fn habit_month_flipped(month: chrono::NaiveDate, delta: i32) -> chrono::NaiveDate {
    use chrono::Months;
    if delta < 0 {
        month
            .checked_sub_months(Months::new(u32::try_from(-delta).expect("bounded")))
            .expect("representable month")
    } else {
        month
            .checked_add_months(Months::new(u32::try_from(delta).expect("bounded")))
            .expect("representable month")
    }
}

/// The timer verbs' exact engine command over one awaiting row, the
/// CONFIGURED-snooze form (#1698): [`alarm_command`]'s body with the
/// postpone an argument — the adapter routes the live
/// `settings.alarm_window_snooze_mins` through this constructor so a
/// committed setting is visible at the next alarm verb (click ≡ key:
/// both route through it, structural equality preserved). `None` for
/// a task-anchored row: the timer verbs are the alarm-anchored row's
/// alone (Decision 26.5's R-1 twin) — the guard lives in this one
/// constructor, so the buttons and the keyboard ladder degrade
/// together.
#[must_use]
pub fn alarm_command_with_snooze(
    row: &AlarmRow,
    verb: AlarmVerb,
    snooze: TimeDelta,
) -> Option<taskboard_domain::StateCommand> {
    let alarm = row.alarm?;
    Some(match verb {
        AlarmVerb::Dismiss => taskboard_domain::StateCommand::DismissReminder {
            reminder: row.reminder,
            occurrence: row.occurrence,
        },
        AlarmVerb::Snooze => taskboard_domain::StateCommand::SnoozeReminder {
            reminder: row.reminder,
            occurrence: row.occurrence,
            postpone: snooze,
        },
        AlarmVerb::Cancel => taskboard_domain::StateCommand::CancelAdhocAlarm { alarm },
    })
}

/// The task-anchored row's Done verb's exact engine command
/// (Decision 26.5, #1893): the D-P11 toast-row Done seam — the
/// completion payload (`done: true`, never a toggle). `None` for an
/// alarm-anchored row (R-1: no Done/Mute on the timer rows; the
/// guard lives in the one constructor, so click ≡ key by
/// construction).
#[must_use]
pub fn alarm_row_done_command(row: &AlarmRow) -> Option<taskboard_domain::StateCommand> {
    let task = row.task?;
    Some(taskboard_domain::StateCommand::SetTaskDone {
        id: task,
        done: true,
    })
}

/// The task-anchored row's Mute verb (Decision 26.5, #1893): the
/// domain's mute command, `muted: true` — mute-only, the window
/// offers no unmute (the UX journey plan's US-1/S3 escape note).
/// `None` for an alarm-anchored row (R-1).
#[must_use]
pub fn alarm_row_mute_command(row: &AlarmRow) -> Option<taskboard_domain::StateCommand> {
    let task = row.task?;
    Some(taskboard_domain::StateCommand::SetTaskRemindersMuted { task, muted: true })
}

/// The snooze flyout's span label (#1698): the configured ladder's
/// minutes spoken in the coarsest exact unit — days at whole days,
/// hours at whole hours, minutes otherwise. Text-producing (class a):
/// the journeys assert presence and order, never the sentence.
#[must_use]
pub fn snooze_span_phrase(mins: u32) -> String {
    if mins >= 1440 && mins.is_multiple_of(1440) {
        let days = mins / 1440;
        format!("Snooze {days} day{}", if days == 1 { "" } else { "s" })
    } else if mins >= 60 && mins.is_multiple_of(60) {
        let hours = mins / 60;
        format!("Snooze {hours} hour{}", if hours == 1 { "" } else { "s" })
    } else {
        format!("Snooze {mins} minute{}", if mins == 1 { "" } else { "s" })
    }
}

/// The timer setter's quick-preset label (#1698): the configured
/// ladder's minutes spoken in the coarsest exact unit — hours at
/// whole hours, minutes otherwise (the D33 ladder's own grammar).
/// Text-producing (class a): the journeys assert presence and the
/// re-parse, never the label.
#[must_use]
pub fn timer_preset_phrase(mins: u32) -> String {
    if mins >= 60 && mins.is_multiple_of(60) {
        let hours = mins / 60;
        format!("{hours}h")
    } else {
        format!("{mins}m")
    }
}

/// The undo branch picker's engine-derived window caption (#812, Batch 2a
/// ruling 10a): empty when the full journal line fits inside the shown
/// window (`total <= shown`), or a caption naming the shown slice out of
/// the engine-derived total (`total > shown`) so Slint never hardcodes the
/// `UNDO_RECENT_WINDOW` bound.
#[must_use]
pub fn undo_picker_window_caption(shown: usize, total: usize) -> String {
    if total > shown {
        format!("Showing last {shown} of {total}")
    } else {
        String::new()
    }
}

/// Non-blocking WCAG SC 1.4.11 surface-contrast check (#1445): returns
/// `true` when `hex` is a valid 6-hex-digit colour whose contrast ratio
/// against `surface_hex` (the active theme's `Theme.surface-raised`) is
/// below 3.0:1. Invalid hex strings return `false` (validity is reported
/// separately).
#[must_use]
pub(crate) fn label_surface_contrast_low(hex: &str, surface_hex: &str) -> bool {
    let trimmed = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    let surface = surface_hex
        .trim()
        .strip_prefix('#')
        .unwrap_or(surface_hex.trim());
    if trimmed.len() != 6
        || !trimmed.bytes().all(|b| b.is_ascii_hexdigit())
        || surface.len() != 6
        || !surface.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return false;
    }
    contrast_ratio(trimmed, surface) < 3.0
}

/// The toolbar tracking pill's platform gate (M2b ruling 41b, D-1): a
/// desktop affordance — the kiosk appliance keeps the status-bar chip
/// (the D-T16 display-only posture, R-1). The breakpoint gate is the
/// slint side's compact binding (the inbox chip's `compact` gate
/// shape); the entry-presence fact rides the [`tracking_chip`]
/// `Option` the models pass already computes.
#[must_use]
pub const fn tracking_pill_visible(kiosk: bool) -> bool {
    !kiosk
}

/// The tracked-card highlight's fact (M2b ruling 41b, D-4): the card's
/// task holds THE open entry — [`tracking_badge_visible`]'s exact
/// predicate family, one derivation with [`tracking_chip`] (the chip,
/// the pill, the badge, and the highlight can never disagree).
#[must_use]
pub fn tracked_card(state: &AppState, task: TaskId) -> bool {
    tracking_open_task(state) == Some(task)
}

/// The Labels submenu's per-row input (M2b D-6/D-7): the anchor
/// subject's board's live labels in canonical id order, each with its
/// tri-state check fold over the subject list. Minted by
/// [`label_menu_rows`]; `crate::menu::labels_submenu_page` consumes it.
#[must_use]
pub fn label_menu_rows(state: &AppState, subjects: &[TaskId]) -> Vec<crate::menu::LabelRowInput> {
    // The roster's board (D-6): the ANCHOR member's — under a
    // multi-selection the first subject is the anchor (the
    // selection-anchor order the adapter passes); a single-subject
    // page carries the one member. Board-surface selection is
    // single-board by scoping; a hypothetical cross-board member
    // reads `false` on foreign rows (the recorded leniency).
    let Some(anchor) = subjects.first() else {
        return Vec::new();
    };
    let Some(task) = state.tasks.get(anchor) else {
        return Vec::new();
    };
    let Some(stack) = state.stacks.get(&task.stack) else {
        return Vec::new();
    };
    let board = stack.board;
    let members: Vec<&taskboard_domain::Task> = subjects
        .iter()
        .filter_map(|subject| state.tasks.get(subject))
        .collect();
    state
        .labels
        .values()
        .filter(|label| label.board == board && !label.deleted)
        .map(|label| {
            let holds = members
                .iter()
                .filter(|member| member.live_labels().contains(&label.id))
                .count();
            let check = if holds == 0 {
                crate::menu::LabelCheck::Unchecked
            } else if holds == members.len() {
                crate::menu::LabelCheck::Checked
            } else {
                crate::menu::LabelCheck::Mixed
            };
            crate::menu::LabelRowInput {
                id: label.id,
                title: label.title.clone(),
                color: label.color.clone(),
                check,
                // The platform verdict is the adapter's posture, not a
                // state fact — the projection's caller fills it (the
                // menu vocabulary stays kiosk-free; D-12's seam law).
                commandable: true,
            }
        })
        .collect()
}

/// Activity-oriented main display heading per Day Review walk stage
/// (#1433, ruling 21a): promotes the current stage's activity into the
/// overlay's primary display header while `walk_header` stays as
/// secondary date/cadence context.
#[must_use]
pub fn walk_stage_title(
    stage: crate::view_state::WalkStage,
    cadence: taskboard_domain::ReviewCadence,
    template: &taskboard_domain::ReflectionTemplate,
) -> String {
    use crate::view_state::WalkStage;
    match stage {
        WalkStage::Entry => "Start your day review".to_owned(),
        WalkStage::Inbox => "Triage your inbox".to_owned(),
        WalkStage::CarryForward => "Carry forward unfinished work".to_owned(),
        WalkStage::Planner => "Plan tomorrow".to_owned(),
        WalkStage::Prompts => match cadence {
            taskboard_domain::ReviewCadence::Day => "Reflect on your day".to_owned(),
            taskboard_domain::ReviewCadence::Week | taskboard_domain::ReviewCadence::Month => {
                template.name.to_owned()
            }
        },
        WalkStage::Complete => "Day review complete".to_owned(),
    }
}

#[cfg(test)]
mod tracking_pill_and_labels_rows_tests {
    use super::*;

    fn id(raw: u128) -> TaskId {
        TaskId::from_uuid(uuid::Uuid::from_u128(raw))
    }

    fn label_id(raw: u128) -> taskboard_domain::LabelId {
        taskboard_domain::LabelId::from_uuid(uuid::Uuid::from_u128(raw))
    }

    fn epoch() -> DateTime<Utc> {
        taskboard_domain::BoardClocks::epoch()
    }

    fn label(raw: u128, board: BoardId, title: &str, deleted: bool) -> taskboard_domain::Label {
        taskboard_domain::Label {
            id: label_id(raw),
            remote: None,
            board,
            title: title.to_owned(),
            color: taskboard_domain::Color::new("31cc7c"),
            deleted,
            clocks: taskboard_domain::LabelClocks {
                title: epoch(),
                color: epoch(),
                deleted: epoch(),
            },
            authors: taskboard_domain::entities::LabelAuthors::default(),
            remote_seen: None,
        }
    }

    fn clocks_fixture() -> taskboard_domain::TaskClocks {
        let stamp = epoch();
        taskboard_domain::TaskClocks {
            title: stamp,
            description: stamp,
            duedate: stamp,
            scheduled: stamp,
            done: stamp,
            position: stamp,
            effort: stamp,
            importance: stamp,
            urgency: stamp,
            recur: stamp,
            kind: stamp,
            archived: stamp,
            deleted: stamp,
        }
    }

    fn task_with_labels(raw: u128, stack: StackId, memberships: &[u128]) -> taskboard_domain::Task {
        let mut task = taskboard_domain::Task {
            id: id(raw),
            remote: None,
            label_memberships: std::collections::BTreeMap::new(),
            title: format!("task-{raw}"),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack,
            order: 0,
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: clocks_fixture(),
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        };
        for membership in memberships {
            task.label_memberships.insert(
                label_id(*membership),
                taskboard_domain::entities::MembershipState::Added { at: epoch() },
            );
        }
        task
    }

    /// The two-board fixture: board 10 (stack 11) carries live labels
    /// 21/22/23 and the tombstone 24; board 20 (stack 12) carries the
    /// foreign label 25. t1 holds 21+23, t2 holds 21+22 — the tri-state
    /// fold's every cell over `[t1, t2]`.
    fn fixture() -> AppState {
        let mut state = AppState::default();
        let board_a = BoardId::from_uuid(uuid::Uuid::from_u128(10));
        let board_b = BoardId::from_uuid(uuid::Uuid::from_u128(20));
        let stack_a = StackId::from_uuid(uuid::Uuid::from_u128(11));
        let stack_b = StackId::from_uuid(uuid::Uuid::from_u128(12));
        let board = |raw: u128| taskboard_domain::Board {
            id: BoardId::from_uuid(uuid::Uuid::from_u128(raw)),
            remote: None,
            title: "board".to_owned(),
            color: taskboard_domain::Color::new(""),
            archived: false,
            deleted: false,
            clocks: taskboard_domain::BoardClocks {
                title: epoch(),
                color: epoch(),
                archived: epoch(),
                deleted: epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        };
        state.boards.insert(board_a, board(10));
        state.boards.insert(board_b, board(20));
        let stack = |raw: u128, board: BoardId| taskboard_domain::Stack {
            id: StackId::from_uuid(uuid::Uuid::from_u128(raw)),
            remote: None,
            board,
            title: "stack".to_owned(),
            order: 0,
            archived: false,
            deleted: false,
            clocks: taskboard_domain::StackClocks {
                title: epoch(),
                order: epoch(),
                deleted: epoch(),
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: None,
        };
        state.stacks.insert(stack_a, stack(11, board_a));
        state.stacks.insert(stack_b, stack(12, board_b));
        for (raw, board, title, deleted) in [
            (21, board_a, "green", false),
            (22, board_a, "red", false),
            (23, board_a, "blue", false),
            (24, board_a, "gone", true),
            (25, board_b, "foreign", false),
            (26, board_a, "idle", false),
        ] {
            let row = label(raw, board, title, deleted);
            state.labels.insert(row.id, row);
        }
        state
            .tasks
            .insert(id(1), task_with_labels(1, stack_a, &[21, 23]));
        state
            .tasks
            .insert(id(2), task_with_labels(2, stack_a, &[21, 22]));
        state
    }

    #[test]
    fn the_pill_gate_is_desktop_only() {
        assert!(tracking_pill_visible(false));
        assert!(!tracking_pill_visible(true));
    }

    #[test]
    fn the_tracked_card_reads_the_open_entry_subject() {
        let mut state = fixture();
        let now = Utc::now();
        let entry = taskboard_domain::TimeEntry {
            id: taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7()),
            task: id(1),
            task_title: "task-1".to_owned(),
            start: now - TimeDelta::minutes(12),
            end: None,
            created_at: now,
            updated_at: now,
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        };
        state.tracking.entries.insert(entry.id, entry);
        assert!(tracked_card(&state, id(1)));
        assert!(!tracked_card(&state, id(2)));
    }

    #[test]
    fn the_roster_is_the_anchor_boards_live_labels_in_id_order() {
        let state = fixture();
        let rows = label_menu_rows(&state, &[id(1)]);
        // The tombstone (24) and the foreign-board label (25) drop;
        // the surviving roster is canonical id order.
        let ids: Vec<_> = rows.iter().map(|row| row.id).collect();
        assert_eq!(
            ids,
            vec![label_id(21), label_id(22), label_id(23), label_id(26)]
        );
    }

    #[test]
    fn the_single_subject_page_never_folds_mixed() {
        let state = fixture();
        for row in label_menu_rows(&state, &[id(1)]) {
            assert_ne!(
                row.check,
                crate::menu::LabelCheck::Mixed,
                "a single-subject page folds binary states only"
            );
        }
    }

    #[test]
    fn the_two_member_fold_covers_all_none_and_some() {
        let state = fixture();
        let rows = label_menu_rows(&state, &[id(1), id(2)]);
        let check_of = |raw: u128| {
            rows.iter()
                .find(|row| row.id == label_id(raw))
                .expect("the roster row")
                .check
        };
        // 21: both members hold it → Checked.
        assert_eq!(check_of(21), crate::menu::LabelCheck::Checked);
        // 22: only t2 → Mixed (some).
        assert_eq!(check_of(22), crate::menu::LabelCheck::Mixed);
        // 23: only t1 → Mixed (some).
        assert_eq!(check_of(23), crate::menu::LabelCheck::Mixed);
        // 26: neither member holds it → Unchecked (none).
        assert_eq!(check_of(26), crate::menu::LabelCheck::Unchecked);
    }

    #[test]
    fn an_empty_subject_list_mints_an_empty_page() {
        let state = fixture();
        assert_eq!(
            label_menu_rows(&state, &[]),
            [] as [crate::menu::LabelRowInput; 0]
        );
    }

    #[test]
    fn a_dead_anchor_mints_an_empty_page() {
        let state = fixture();
        let ghost = id(99);
        assert_eq!(
            label_menu_rows(&state, &[ghost]),
            [] as [crate::menu::LabelRowInput; 0]
        );
    }
}

/// Durable post-review feedback check (#1434, ruling 22a): returns
/// `Some(latest_closed)` iff a live `ReviewCadence::Day` entry exists
/// for `calendar.today(now)`'s predecessor day. Mirrors `review_due`'s
/// single latest-closed-day window and label-match discipline.
#[must_use]
pub fn review_done_day(
    reflection: &taskboard_domain::ReflectionState,
    calendar: taskboard_domain::DayCalendar,
    now: DateTime<Utc>,
) -> Option<chrono::NaiveDate> {
    let latest_closed = calendar.today(now).pred_opt()?;
    reflection
        .live_entries()
        .any(|entry| {
            entry.cadence == taskboard_domain::ReviewCadence::Day
                && calendar.calendar_date(entry.at) == latest_closed
        })
        .then_some(latest_closed)
}

/// The durable post-review card's title (#1434, ruling 22a).
#[must_use]
pub const fn review_done_title() -> &'static str {
    "Day review: done ✓"
}

/// The durable post-review card's body phrase (#1434, ruling 22a).
#[must_use]
pub fn review_done_body(day: chrono::NaiveDate) -> String {
    format!("{} reviewed.", review_day_phrase(day))
}

/// Maps a rating text draft onto the `RatingScale` widget's `0..=5`
/// value (`0` = unrated, `1..=5` = valid `Rating`; #1765, ruling Q40a).
#[must_use]
pub fn rating_draft_value(draft: &str) -> i32 {
    draft
        .parse::<u8>()
        .ok()
        .and_then(|n| taskboard_domain::reflection::Rating::try_new(n).ok())
        .map_or(0, |rating| i32::from(rating.get()))
}

/// The resolved audio posture (ruling 37a, #1322) — the
/// `DeliveryHealth` lane's twin: a state-of-the-world snapshot the app
/// publishes on a `tokio::sync::watch`, the UI drains per cadence
/// tick. `Default` is `Enabled` (the `DeliveryHealth` default's "no
/// news" twin — an absent lane renders no chrome; the
/// golden-stability pin).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AudioPosture {
    /// The chime arc is live and the gate allows chimes.
    #[default]
    Enabled,
    /// The gate refuses chimes, with its typed reason.
    Gated {
        /// Why the gate refused (frontend posture or sink choice).
        reason: AudioGateReason,
    },
    /// The gate allows chimes but the device open failed — visual-only
    /// until a demand-driven retry (or a Test chime) succeeds.
    Degraded,
}

/// Why the audio gate refused (#1322): the muted-environment
/// contract's typed reason pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioGateReason {
    /// Kiosk/headless posture — silence is the designed state.
    Frontend,
    /// The live sink choice resolves away from desktop toasts.
    SinkChoice,
}

/// The degraded chip's sentence (never asserted in tests — only the
/// visibility edges are; class-a text producer).
pub const AUDIO_CHIP_DEGRADED_TEXT: &str =
    "audio device unavailable — chimes silent until a test chime succeeds";

/// The gated-by-sink chip's sentence (never asserted in tests —
/// class-a text producer; the `StatusPanel` and the Settings caption
/// render the typed posture through their own folds).
pub const AUDIO_CHIP_GATED_TEXT: &str = "audio gated by the sink choice — chimes stay silent";

/// The status-bar chip's fold (#1322, US-61/S1): `Some` (visible) iff
/// the posture is user-actionably bad on THIS surface — never on
/// `Enabled`, never on kiosk (`Gated { Frontend }` there is the muted
/// contract, R-3 — and no kiosk cell can ever show chrome for it).
#[must_use]
pub fn audio_posture_chip(posture: AudioPosture, kiosk: bool) -> Option<String> {
    if kiosk {
        return None;
    }
    match posture {
        AudioPosture::Enabled
        | AudioPosture::Gated {
            reason: AudioGateReason::Frontend,
        } => None,
        AudioPosture::Gated {
            reason: AudioGateReason::SinkChoice,
        } => Some(AUDIO_CHIP_GATED_TEXT.to_owned()),
        AudioPosture::Degraded => Some(AUDIO_CHIP_DEGRADED_TEXT.to_owned()),
    }
}

/// The Settings caption row's visibility fold (US-61/S2): visible iff
/// not `Enabled` — the healthy default renders the section exactly as
/// today.
#[must_use]
pub fn audio_posture_gated(posture: AudioPosture) -> bool {
    posture != AudioPosture::Enabled
}

/// The Test chime button's enabled fold (US-62/AC-2): `Enabled` and
/// `Degraded` play (degraded is the retry trigger), `Gated` has
/// nothing to test.
#[must_use]
pub fn audio_test_chime_enabled(posture: AudioPosture) -> bool {
    matches!(posture, AudioPosture::Enabled | AudioPosture::Degraded)
}

/// The Settings caption row's sentence (US-61/S2, #1322): names the
/// typed posture — degraded names the recovery trigger, the gated
/// reasons name their cause. Never asserted in tests (class-a text
/// producer); the visibility edge is [`audio_posture_gated`]'s
/// contract.
#[must_use]
pub fn audio_posture_note(posture: AudioPosture) -> &'static str {
    match posture {
        AudioPosture::Enabled => "",
        AudioPosture::Degraded => "audio device unavailable — a test chime retries the open",
        AudioPosture::Gated {
            reason: AudioGateReason::Frontend,
        } => "audio is silent under this frontend's muted posture",
        AudioPosture::Gated {
            reason: AudioGateReason::SinkChoice,
        } => "audio is gated by the notifier sink choice",
    }
}

/// Label for the global Inbox entry in the capture target-board picker (#813).
pub const CAPTURE_INBOX_LABEL: &str = "Inbox (global)";

/// One option in a live-board target picker (#813 capture funnel, #1314
/// Today habit create).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetBoardOption {
    pub board: Option<BoardId>,
    pub label: String,
    pub selected: bool,
}

/// Projects the ordered target-board options for a live-board picker
/// (#813 capture funnel with `include_inbox = true`; #1314 Today habit
/// create with `include_inbox = false`). Returns `(options, selected_index,
/// active_field_label)`.
///
/// Re-validates `selected` against `live_boards(state)`: if `selected` is
/// absent, archived, or deleted, falls back to index 0 (`Inbox (global)`
/// when `include_inbox` is true; the first live board per D-4 otherwise).
#[must_use]
pub fn target_board_options(
    state: &AppState,
    selected: Option<BoardId>,
    include_inbox: bool,
) -> (Vec<TargetBoardOption>, usize, String) {
    let live = taskboard_domain::order::live_boards(state);
    let mut options = Vec::with_capacity(live.len() + usize::from(include_inbox));
    if include_inbox {
        options.push(TargetBoardOption {
            board: None,
            label: CAPTURE_INBOX_LABEL.to_owned(),
            selected: false,
        });
    }
    for board in live {
        options.push(TargetBoardOption {
            board: Some(board.id),
            label: board.title.clone(),
            selected: false,
        });
    }
    if options.is_empty() {
        return (options, 0, String::new());
    }
    let selected_index = selected
        .and_then(|id| options.iter().position(|opt| opt.board == Some(id)))
        .unwrap_or(0);
    options[selected_index].selected = true;
    let active_label = options[selected_index].label.clone();
    (options, selected_index, active_label)
}

/// The habit edit form's closed Board field's current-board status
/// (Decision 26.1, #1968 — the field names the current board WITH its
/// status; Decision 49, #2026 — the deleted tombstone's status is
/// ruled too): the row composes the ONE status suffix from this fact.
/// Deleted outranks Archived (a tombstone keeps its stale `archived`
/// bit — `DeleteBoard` clones the row — and a deleted board is
/// deleted, not archived); a live staged pick displaying names the
/// field instead, so the status is `Live` while one shows (a suffix
/// never attaches to a live staged board's title); an id absent from
/// state is `Missing` (the empty-label posture — a suffix can never
/// attach to nothing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrentBoardStatus {
    /// The field names a live board (the current one, or a staged
    /// live pick) — no status suffix.
    Live,
    /// The current board row is archived — " (archived)".
    Archived,
    /// The current board row is a deleted tombstone — " (deleted)"
    /// (outranks the tombstone's stale archived bit).
    Deleted,
    /// The current id is absent from state — the empty-label
    /// posture, no suffix.
    Missing,
}

/// The habit edit form's target-board row projection (#1766, W-3a):
/// the option list, the selected row, the field text, the current
/// board's status fact, and the offer bit in one pure fold over
/// `live_boards(state)`. Deliberately NOT a
/// `target_board_options` reuse: that function's contract falls
/// `selected` back to index 0 when it is not among the live options
/// (the #813/#1314 D-4 law) — exactly wrong here, where an archived
/// or missing current board must leave NO row selected (US-3/S2) and
/// an index-0 fallback would silently highlight a wrong board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HabitEditBoardProjection {
    /// Live boards only, `live_boards` order (R-4; the operator
    /// 2026-12-13 ruling — dead options are never offered, the save
    /// gate's revalidation is the stale-pick law, and the engine's
    /// typed refusal is the backstop for races the UI cannot see).
    pub options: Vec<TargetBoardOption>,
    /// `Some(i)` when a live option is the selection — the staged pick
    /// if one is staged (its liveness decides: a pick whose board died
    /// since staging selects nothing), else the habit's live current
    /// board. `None` = no live option matches (archived/missing
    /// current board, or a staged pick that died): no row is selected,
    /// the label still names the current board.
    pub selected: Option<usize>,
    /// The field text: the staged pick's title if staged-and-live,
    /// else the current board's title read from `AppState.boards`
    /// INCLUDING archived and deleted-tombstone rows (R-4/US-3/S2),
    /// else `""` (the current id absent from state — no invented
    /// name).
    pub label: String,
    /// The field text's status fact: which status suffix (if any) the
    /// row composes onto the label — see [`CurrentBoardStatus`] for
    /// the composition contract (Decision 26.1, #1968; Decision 49,
    /// #2026 added the deleted arm).
    pub current_board_status: CurrentBoardStatus,
    /// The dropdown is offered when at least one ACTIVE board exists
    /// that the habit is NOT in (Decision 26.1, #1968 — ONE rule, no
    /// extra exception): a habit on a live board offers when another
    /// live board exists (the old `options.len() > 1` law's exact
    /// preserve), and a habit on an archived, deleted, or missing
    /// board offers when ANY live board exists (the rescue arm). The
    /// adapter ANDs its kiosk bit in (the twin's `picker_visible` law,
    /// `refresh.rs::push_habit_create_board`).
    pub picker_offered: bool,
}

/// Projects the habit edit form's Board row (#1766, W-3a) from the
/// stored state, the habit's current board, and the draft's staged
/// pick. Pure: no adapter, window, or model types cross the boundary —
/// the adapter pushes the shape onto the row (W-3b).
#[must_use]
pub fn habit_edit_board_projection(
    state: &AppState,
    current: Option<BoardId>,
    staged: Option<BoardId>,
) -> HabitEditBoardProjection {
    let live = taskboard_domain::order::live_boards(state);
    let mut options: Vec<TargetBoardOption> = live
        .iter()
        .map(|board| TargetBoardOption {
            board: Some(board.id),
            label: board.title.clone(),
            selected: false,
        })
        .collect();
    // The selection resolves through the staged pick first: a staged
    // pick that is still live selects its row; one that died since
    // staging selects NOTHING (no current-board fallback — the pick
    // can never render as selected; the adapter's reset is W-3b's).
    let selected = match staged {
        Some(picked) => options.iter().position(|opt| opt.board == Some(picked)),
        None => current.and_then(|id| options.iter().position(|opt| opt.board == Some(id))),
    };
    if let Some(index) = selected {
        options[index].selected = true;
    }
    // The label mirrors the shape contract: staged-and-live names the
    // staged title, else the current board names itself from full
    // state (archived rows included), else nothing is invented.
    let label = match (staged, selected) {
        (Some(_), Some(index)) => options[index].label.clone(),
        _ => current
            .and_then(|id| state.boards.get(&id))
            .map_or(String::new(), |board| board.title.clone()),
    };
    // Decision 26.1 (#1968), ONE rule: offer the move when at least
    // one ACTIVE board exists that the habit is not in. For a live
    // current board exactly one option equals it, so this preserves
    // the old `options.len() > 1` law arm-for-arm; for an archived,
    // deleted, or missing current board ANY live board offers (the
    // rescue arm), and zero live boards offer nothing (R-1).
    let picker_offered = options.iter().any(|opt| opt.board != current);
    // The status: the field names the habit's current board unless a
    // live staged pick replaced it (the staged-first selection arm —
    // a staged pick that died resolves to no selection, so the field
    // re-derives to the current board's display and the status with
    // it). Deleted outranks the tombstone's stale archived bit
    // (Decision 49, #2026).
    let staged_live_displayed = matches!((staged, selected), (Some(_), Some(_)));
    let current_board_status = if staged_live_displayed {
        CurrentBoardStatus::Live
    } else {
        match current.and_then(|id| state.boards.get(&id)) {
            None => CurrentBoardStatus::Missing,
            Some(board) if board.deleted => CurrentBoardStatus::Deleted,
            Some(board) if board.archived => CurrentBoardStatus::Archived,
            Some(_) => CurrentBoardStatus::Live,
        }
    };
    HabitEditBoardProjection {
        options,
        selected,
        label,
        current_board_status,
        picker_offered,
    }
}

#[cfg(test)]
mod habit_history_tests {
    use super::*;
    use chrono::TimeZone;

    /// The C1 test fixture shape: the habit plus its EVENT map (the
    /// re-keyed fixtures seed completions; the views derive through
    /// the domain derivation at the call sites).
    fn daily_habit(
        raw: u128,
        quota: u32,
    ) -> (
        taskboard_domain::habit::Habit,
        std::collections::BTreeMap<
            taskboard_domain::habit_event::HabitEventId,
            taskboard_domain::habit_event::HabitEvent,
        >,
        taskboard_domain::DayCalendar,
    ) {
        let habit = taskboard_domain::Habit {
            id: taskboard_domain::HabitId::from_uuid(uuid::Uuid::from_u128(raw)),
            board: taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(900)),
            title: "water".to_owned(),
            description: String::new(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(quota).expect("nonzero"),
            ),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            paused_until: None,
            scheduled_days: None,
            reminder: None,
            clocks: taskboard_domain::HabitClocks::all(
                chrono::Utc
                    .with_ymd_and_hms(2026, 10, 1, 0, 0, 0)
                    .single()
                    .expect("stamp"),
            ),
            continued_from: None,
            deleted: false,
            by: None,
            pause_span: None,
        };
        (
            habit,
            std::collections::BTreeMap::new(),
            taskboard_domain::DayCalendar {
                day_start_time: chrono::NaiveTime::MIN,
                offset: chrono::FixedOffset::east_opt(0).expect("zero offset"),
            },
        )
    }

    /// Seeds `count` completions at noon of `window` (the event-grammar
    /// fixture shape; the day calendar is UTC-midnight so noon lands in
    /// that date's window).
    fn put(
        events: &mut std::collections::BTreeMap<
            taskboard_domain::habit_event::HabitEventId,
            taskboard_domain::habit_event::HabitEvent,
        >,
        habit: &taskboard_domain::habit::Habit,
        window: chrono::NaiveDate,
        count: u32,
    ) {
        use chrono::{Datelike, TimeZone};
        let at = chrono::Utc
            .with_ymd_and_hms(window.year(), window.month(), window.day(), 12, 0, 0)
            .single()
            .expect("noon");
        for i in 0..count {
            let id = taskboard_domain::habit_event::HabitEventId::from(uuid::Uuid::from_u128(
                u128::try_from(window.num_days_from_ce()).unwrap_or(0) * 8 + u128::from(i),
            ));
            let event = taskboard_domain::habit_event::HabitEvent {
                id,
                habit: habit.id,
                kind: taskboard_domain::habit_event::HabitEventKind::Completion,
                at,
                by: None,
                deleted: None,
            };
            events.insert(event.id, event);
        }
    }

    fn views(
        habit: &taskboard_domain::habit::Habit,
        events: &std::collections::BTreeMap<
            taskboard_domain::habit_event::HabitEventId,
            taskboard_domain::habit_event::HabitEvent,
        >,
        day: taskboard_domain::DayCalendar,
    ) -> (
        std::collections::BTreeMap<taskboard_domain::WindowStart, u32>,
        std::collections::BTreeMap<taskboard_domain::WindowStart, bool>,
    ) {
        taskboard_domain::habit_event::derived_window_views(habit, events.values(), day)
    }

    // US-7/S2 (AC-1): the grid enumerates the visible month's
    // canonical windows and classifies them typed — met, pending
    // (grace open), missed (grace closed, under quota).
    #[test]
    fn us7_s2_history_grid_renders_the_typed_window_states() {
        let (habit, mut log, day) = daily_habit(1, 2);
        // now: noon UTC Nov 20 2026 — grace closed for everything
        // before Nov 19.
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 11, 20, 12, 0, 0)
            .single()
            .expect("now");
        put(
            &mut log,
            &habit,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 5).expect("d"),
            2,
        );
        put(
            &mut log,
            &habit,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 10).expect("d"),
            1,
        );
        put(
            &mut log,
            &habit,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 20).expect("d"),
            0,
        );
        let (counts, posture) = views(&habit, &log, day);
        let month = habit_history_month(
            &habit,
            &counts,
            &posture,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 1).expect("month"),
            now,
            day,
        );
        assert_eq!(month.cells.len(), 30, "November's thirty daily windows");
        let met = month
            .cells
            .iter()
            .find(|c| c.window.day() == 5)
            .expect("cell");
        assert_eq!(met.state, HabitWindowState::Met);
        assert_eq!(met.count, 2);
        let missed = month
            .cells
            .iter()
            .find(|c| c.window.day() == 10)
            .expect("cell");
        assert_eq!(missed.state, HabitWindowState::Missed);
        let pending = month
            .cells
            .iter()
            .find(|c| c.window.day() == 20)
            .expect("cell");
        assert_eq!(pending.state, HabitWindowState::Pending);
        // D-H12: the former-kind rows elsewhere never surface here.
        assert!(
            month
                .cells
                .iter()
                .all(|c| c.state != HabitWindowState::Inert),
            "the grid enumerates current-kind windows; inert is the fold's class"
        );
    }

    // US-7/S3 (AC-4): the pager clamps at the log's edges — back is
    // gated by the earliest row's month, forward by the current
    // month; no wrap.
    #[test]
    fn us7_s3_pager_clamps_at_the_edges() {
        let (habit, mut log, day) = daily_habit(2, 1);
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 11, 20, 12, 0, 0)
            .single()
            .expect("now");
        put(
            &mut log,
            &habit,
            chrono::NaiveDate::from_ymd_opt(2026, 10, 5).expect("d"),
            1,
        );
        let (counts, posture) = views(&habit, &log, day);
        let october = habit_history_month(
            &habit,
            &counts,
            &posture,
            chrono::NaiveDate::from_ymd_opt(2026, 10, 15).expect("month"),
            now,
            day,
        );
        assert!(
            !october.can_page_back,
            "the earliest row's month clamps back"
        );
        assert!(october.can_page_forward);
        let november = habit_history_month(
            &habit,
            &counts,
            &posture,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 1).expect("month"),
            now,
            day,
        );
        assert!(november.can_page_back);
        assert!(
            !november.can_page_forward,
            "the current month clamps forward"
        );
        // The flip helper is pure month arithmetic, clamped in range.
        assert_eq!(
            habit_month_flipped(chrono::NaiveDate::from_ymd_opt(2026, 11, 1).expect("m"), -1),
            chrono::NaiveDate::from_ymd_opt(2026, 10, 1).expect("m")
        );
    }

    // US-9/S1 (AC-1/AC-3): the statistics section renders the domain
    // fns' typed values — the empty history carries the typed empty
    // state, never a 0 %.
    #[test]
    fn us9_s1_statistics_render_the_typed_values() {
        let (habit, mut log, day) = daily_habit(3, 1);
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 11, 20, 12, 0, 0)
            .single()
            .expect("now");
        let (counts, posture) = views(&habit, &log, day);
        let empty = habit_statistics(&habit, &counts, &posture, now, day);
        assert!(
            empty.adherence.is_empty() && empty.adherence.ratio().is_none(),
            "the typed empty state, never 0 % of nothing"
        );
        assert_eq!(empty.best_streak, 0);
        put(
            &mut log,
            &habit,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 5).expect("d"),
            1,
        );
        put(
            &mut log,
            &habit,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 6).expect("d"),
            0,
        );
        let (counts, posture) = views(&habit, &log, day);
        let stats = habit_statistics(&habit, &counts, &posture, now, day);
        assert_eq!(stats.adherence.met(), 1);
        // Scheduled = elapsed windows Nov 5..18 (the walk's 24 h
        // overflow grace keeps Nov 19 pending at this `now`): the met
        // Nov 5 plus the thirteen missed empty windows — an unmet
        // unlogged day IS a miss (the walk's own law), never silent.
        assert_eq!(stats.adherence.scheduled(), 14);
        assert_eq!(stats.best_streak, 1);
        assert_eq!(
            stats
                .totals
                .get(&taskboard_domain::WindowStart::from_stored(
                    chrono::NaiveDate::from_ymd_opt(2026, 11, 5).expect("d")
                ))
                .copied(),
            Some(1)
        );
    }

    /// `us4_s1_day_cells_derive_from_events` (W-2, US-4/S1, plan D-2):
    /// the day grid attributes the habit's events at their STORED
    /// instants — two legacy-window-shaped events minted with the
    /// chunk-3 deterministic id recipe land on their own calendar
    /// days, and an eventless day renders empty (no invention).
    #[test]
    fn us4_s1_day_cells_derive_from_events() {
        use taskboard_domain::habit_event::{
            HabitEvent, HabitEventKind, derive_day_counts, legacy_habit_event_id,
        };
        let (mut habit, mut events, day) = daily_habit(6, 1);
        habit.target = taskboard_domain::HabitTarget::PerWeek(
            taskboard_domain::NonZeroCount::new(1).expect("nonzero"),
        );
        let month = chrono::NaiveDate::from_ymd_opt(2026, 11, 1).expect("month");
        for raw_day in [3_u32, 5] {
            let date = chrono::NaiveDate::from_ymd_opt(2026, 11, raw_day).expect("date");
            let at = chrono::Utc
                .with_ymd_and_hms(2026, 11, raw_day, 12, 0, 0)
                .single()
                .expect("noon");
            let id = legacy_habit_event_id(habit.id, date, at, Some(0));
            let event = HabitEvent {
                id,
                habit: habit.id,
                kind: HabitEventKind::Completion,
                at,
                by: None,
                deleted: None,
            };
            events.insert(id, event);
        }
        let day_counts = derive_day_counts(&habit, events.values(), day);
        let cells = habit_history_day_cells(&day_counts, month);
        let cell = |raw_day: u32| {
            cells
                .iter()
                .find(|cell| cell.day.day() == raw_day)
                .expect("in-month cell")
        };
        assert_eq!(cell(3).count, 1, "the event stamps at its stored instant");
        assert_eq!(cell(5).count, 1);
        assert_eq!(cell(4).count, 0, "an eventless day renders empty");
    }

    /// The US-3/S1 presentation leg (#1341, plan D-2): undoing a
    /// Week-kind log tombstones the minted event id and the day grid
    /// re-derives EMPTY — the legacy day-overlay twin could leave a
    /// phantom cell; the derived map cannot disagree with the events.
    #[test]
    fn us3_s1_week_undo_day_cell_gone() {
        use taskboard_domain::habit_event::{
            HabitEvent, HabitEventKind, HabitEventTombstone, derive_day_counts,
        };
        let (mut habit, mut events, day) = daily_habit(7, 1);
        habit.target = taskboard_domain::HabitTarget::PerWeek(
            taskboard_domain::NonZeroCount::new(1).expect("nonzero"),
        );
        let month = chrono::NaiveDate::from_ymd_opt(2026, 11, 1).expect("month");
        let at = chrono::Utc
            .with_ymd_and_hms(2026, 11, 3, 12, 0, 0)
            .single()
            .expect("noon");
        let id = taskboard_domain::habit_event::legacy_habit_event_id(
            habit.id,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 3).expect("date"),
            at,
            Some(0),
        );
        let mut event = HabitEvent {
            id,
            habit: habit.id,
            kind: HabitEventKind::Completion,
            at,
            by: None,
            deleted: None,
        };
        events.insert(id, event);
        let before =
            habit_history_day_cells(&derive_day_counts(&habit, events.values(), day), month);
        assert_eq!(
            before
                .iter()
                .find(|cell| cell.day.day() == 3)
                .expect("cell")
                .count,
            1
        );
        // The undo leg: the event tombstoned, the grid re-derives.
        event.deleted = Some(HabitEventTombstone {
            at: chrono::Utc
                .with_ymd_and_hms(2026, 11, 6, 12, 0, 0)
                .single()
                .expect("noon"),
            by: None,
        });
        events.insert(id, event);
        let after =
            habit_history_day_cells(&derive_day_counts(&habit, events.values(), day), month);
        assert_eq!(
            after
                .iter()
                .find(|cell| cell.day.day() == 3)
                .expect("cell")
                .count,
            0,
            "the phantom day cell is gone by construction"
        );
    }

    // The committed-artifact clock law: the month label derives from
    // the anchor month alone (the caller freezes the clock) —
    // structural fact asserted, text judged at walkthrough.
    #[test]
    fn the_month_label_addresses_the_visible_month() {
        let label = habit_month_label(chrono::NaiveDate::from_ymd_opt(2026, 11, 1).expect("m"));
        assert_eq!(label.len(), "November 2026".len());
        assert!(label.ends_with('6'), "the label names the year");
    }
}

#[cfg(test)]
mod translate_for_subject_tests {
    use super::*;
    use crate::actions::ActionId;
    use taskboard_domain::{HabitId, TaskId};

    fn habit_subject() -> RowSubject {
        RowSubject::Habit(HabitId::from_uuid(uuid::Uuid::nil()))
    }

    fn task_subject() -> RowSubject {
        RowSubject::Task(TaskId::from_uuid(uuid::Uuid::nil()))
    }

    #[test]
    fn us3_s2_complete_translates_to_the_habit_log_under_a_habit_focus() {
        assert_eq!(
            translate_for_subject(ActionId::TaskComplete, Some(habit_subject())),
            ActionId::HabitLog
        );
    }

    #[test]
    fn the_h4_reserved_edit_stroke_is_deliberately_untranslated() {
        assert_eq!(
            translate_for_subject(ActionId::TaskEdit, Some(habit_subject())),
            ActionId::TaskEdit
        );
    }

    #[test]
    fn delete_is_untranslated_until_h4_mints_the_habit_verb() {
        assert_eq!(
            translate_for_subject(ActionId::TaskDelete, Some(habit_subject())),
            ActionId::TaskDelete
        );
    }

    #[test]
    fn habit_verbs_are_the_identity_under_a_habit_focus() {
        for id in [
            ActionId::HabitLog,
            ActionId::HabitUndoLog,
            ActionId::HabitMoveUp,
            ActionId::HabitMoveDown,
            ActionId::HabitConvertArm,
        ] {
            assert_eq!(translate_for_subject(id, Some(habit_subject())), id);
        }
    }

    #[test]
    fn a_task_focus_is_the_identity_for_every_row_verb() {
        for id in [
            ActionId::TaskComplete,
            ActionId::TaskEdit,
            ActionId::HabitLog,
        ] {
            assert_eq!(translate_for_subject(id, Some(task_subject())), id);
        }
    }

    #[test]
    fn a_focusless_dispatch_is_the_identity() {
        for id in [ActionId::TaskComplete, ActionId::TaskEdit] {
            assert_eq!(translate_for_subject(id, None), id);
        }
    }
}

#[cfg(test)]
mod habit_section_tests {
    use super::*;
    use taskboard_domain::{AppState, Habit, HabitClocks, HabitTarget, NonZeroCount};

    fn ts(secs: i64) -> DateTime<Utc> {
        chrono::Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn day() -> taskboard_domain::DayCalendar {
        taskboard_domain::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        }
    }

    fn task_clocks() -> taskboard_domain::entities::TaskClocks {
        taskboard_domain::entities::TaskClocks {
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
        }
    }

    fn habit(raw: u128, board: u128, order: i64, chip: Option<chrono::NaiveTime>) -> Habit {
        Habit {
            id: taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(raw)),
            board: taskboard_domain::BoardId::from(uuid::Uuid::from_u128(board)),
            title: format!("habit {raw}"),
            description: String::new(),
            target: HabitTarget::PerDay(NonZeroCount::new(3).unwrap()),
            order,
            anchor_time: chip,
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

    /// T-18: stored `(order, id)` order; the `anchor_time` perturbation
    /// negative property at the presentation layer; the kiosk gate
    /// empties the actions, not the rows.
    #[test]
    fn habit_rows_render_stored_order_and_kiosk_gates_the_actions_only() {
        let board = taskboard_domain::BoardId::from(uuid::Uuid::from_u128(2));
        let mut state = AppState::default();
        let a = habit(1, 2, 5, None);
        let mut b = habit(
            2,
            2,
            9,
            Some(chrono::NaiveTime::from_hms_opt(7, 0, 0).unwrap()),
        );
        b.title = "b".into();
        let foreign = habit(3, 3, 0, None);
        for h in [b, foreign, a.clone()] {
            state.habits.habits.insert(h.id, h);
        }
        let now = ts(1_700_000_000);
        let rows = habit_rows(&state, board, now, day());
        assert_eq!(
            rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(),
            vec!["habit 1", "b"],
            "stored (order, id) ascending; the foreign board never renders"
        );
        // The negative pin: perturbing anchor_time leaves the row order
        // and every rendered field but the chip unchanged.
        let mut perturbed = state.clone();
        let mut chiped = a.clone();
        chiped.anchor_time = Some(chrono::NaiveTime::from_hms_opt(23, 59, 0).unwrap());
        perturbed.habits.habits.insert(chiped.id, chiped);
        let chip_rows = habit_rows(&perturbed, board, now, day());
        for (x, y) in rows.iter().zip(chip_rows.iter()) {
            assert_eq!(x.title, y.title);
            assert_eq!(x.count, y.count);
            assert_eq!(x.streak, y.streak);
            assert_eq!(x.met, y.met);
        }
        assert!(chip_rows[0].chip.is_some());
        // The count derives from the domain row read (0 — nothing logged).
        assert_eq!(rows[0].count, 0);
        assert!(!rows[0].met);
        // The kiosk gate disables the actions, never the rows
        // (remediated posture: disabled affordance, not absence).
        assert!(habit_editing_enabled(false));
        assert!(!habit_editing_enabled(true));
        assert_eq!(habit_rows(&state, board, now, day()).len(), 2);
    }

    /// T-23 (#806) — the repair's typed undo side: the row model's
    /// `repair_undoable` bit carries the `AdjustHabitLog` invert
    /// condition verbatim — the target window holding a log row is
    /// #1555 (the #1519 chunk-5 D-6 rewrite): the repair bit derives
    /// from the event grammar — every repair's `AdjustHabitLog`
    /// journals a `PreImage::HabitEventWindow` snapshot, so a mounted
    /// repair is ALWAYS invertible. The legacy mirror-row heuristic
    /// (row present ⇒ invertible) is deleted with the mirror (#1542);
    /// the old test pinned that deleted fence and is replaced, not
    /// re-named as debt.
    #[test]
    fn the_mounted_repair_is_always_invertible_under_the_event_grammar() {
        let board = taskboard_domain::BoardId::from(uuid::Uuid::from_u128(2));
        let now = ts(1_700_000_000);
        let day_ctx = day();
        // Inside yesterday's overflow grace (the repair arm's window):
        // `now` early in today's day window keeps yesterday in grace.
        let grace_now = day_ctx.instant(day_ctx.today(now), chrono::NaiveTime::MIN);
        // A daily habit, quota 3, an EMPTY history: the repair mounts
        // against the empty previous window and is invertible — the
        // snapshot rides the journal entry, not a stored row.
        let mut state = AppState::default();
        let a = habit(1, 2, 0, None);
        state.habits.habits.insert(a.id, a.clone());
        let rows = habit_rows(&state, board, grace_now, day_ctx);
        let row = rows.iter().find(|r| r.habit == a.id).expect("the row");
        assert!(row.repair, "yesterday under quota mounts the repair");
        assert!(
            row.repair_undoable,
            "a mounted repair is always the exact-invert side"
        );
    }

    /// D-6 T1 (UX R-1 D-2, #790): the renamed successor of the
    /// `habit_editing_visible` pin — the typed flag reads enabled on
    /// desktop, disabled on kiosk (the disabled affordance posture,
    /// never the hidden one).
    #[test]
    fn habit_editing_flag_disables_not_hides_on_kiosk() {
        assert!(habit_editing_enabled(false));
        assert!(!habit_editing_enabled(true));
    }

    /// H2 A2/D1: the widened `task_menu_subject` — a `RowSubject::Habit`
    /// subject derives `is_habit: true` with every task fact false
    /// (the hardcode's deletion is behavior-covered), and a
    /// `RowSubject::Task` subject derives exactly the old facts.
    #[test]
    fn us2_s1_the_row_subject_union_derives_the_menu_facts() {
        let mut state = AppState::default();
        let h = habit(1, 2, 0, None);
        let task = taskboard_domain::TaskId::from(uuid::Uuid::from_u128(9));
        let stack = taskboard_domain::StackId::from(uuid::Uuid::from_u128(8));
        let series = taskboard_domain::entities::Task {
            id: task,
            remote: None,
            title: "series".into(),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack,
            order: 0,
            label_memberships: std::collections::BTreeMap::new(),
            effort: None,
            importance: None,
            urgency: None,
            recur: Some(taskboard_domain::recur::RecurRule {
                series: taskboard_domain::SeriesId::from_uuid(uuid::Uuid::from_u128(7)),
                anchor: chrono::NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
                pattern: taskboard_domain::recur::RecurPattern::Daily {
                    every: taskboard_domain::EveryDays::new(1).unwrap(),
                },
                bound: taskboard_domain::recur::RecurBound::None,
                continued_from: None,
                paused_until: None,
                pause_span: None,
            }),
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: task_clocks(),
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        };
        state.habits.habits.insert(h.id, h.clone());
        state.tasks.insert(series.id, series);
        let habit_facts = task_menu_subject(&state, Some(RowSubject::Habit(h.id)));
        assert!(habit_facts.is_habit, "the habit arm derives is_habit");
        assert!(!habit_facts.is_series);
        assert!(!habit_facts.is_tracker);
        assert!(!habit_facts.scheduled);
        assert!(!habit_facts.has_reminder_rules);
        assert!(!habit_facts.tracked_here);
        // The task arm derives the old facts verbatim — the widening
        // is behavior-identical for tasks (the B6 blast-radius pin's
        // pure half).
        let task_facts = task_menu_subject(&state, Some(RowSubject::Task(task)));
        assert!(!task_facts.is_habit);
        assert!(task_facts.is_series, "the series fact survives the union");
    }

    /// H2 D2 (HAB-11 + chunk 4's field): the chip phrases — `HH:MM`
    /// for the time, the short weekday / day-of-month for the anchor
    /// day, the joined form when both set, empty when neither.
    #[test]
    fn the_habit_chip_phrases_compose_the_scheduled_slot() {
        let time = chrono::NaiveTime::from_hms_opt(7, 5, 0).unwrap();
        assert_eq!(habit_time_phrase(time), "07:05");
        assert_eq!(
            habit_day_phrase(taskboard_domain::AnchorDay::Weekday(chrono::Weekday::Wed)),
            "Wed"
        );
        assert_eq!(
            habit_day_phrase(taskboard_domain::AnchorDay::MonthDay(
                taskboard_domain::MonthDay::new(21).expect("fits"),
            )),
            "21"
        );
        assert_eq!(habit_scheduled_phrase(Some(time), None, false), "07:05");
        assert_eq!(
            habit_scheduled_phrase(Some(time), None, true),
            "off today",
            "the off-day mark replaces the chip slot (US-5/S3)"
        );
        assert_eq!(
            habit_scheduled_phrase(
                None,
                Some(taskboard_domain::AnchorDay::Weekday(chrono::Weekday::Mon)),
                false,
            ),
            "Mon"
        );
        assert_eq!(
            habit_scheduled_phrase(
                Some(time),
                Some(taskboard_domain::AnchorDay::Weekday(chrono::Weekday::Wed)),
                false,
            ),
            "07:05 Wed"
        );
        assert_eq!(habit_scheduled_phrase(None, None, false), "");
    }

    /// T-18 (continued): count/quota/streak/met derive from the domain
    /// functions — a logged window moves the count and `met`.
    #[test]
    fn habit_rows_derive_progress_from_the_domain_row() {
        use taskboard_domain::habit_event::{HabitEvent, HabitEventId, HabitEventKind};
        let board = taskboard_domain::BoardId::from(uuid::Uuid::from_u128(2));
        let mut state = AppState::default();
        let a = habit(1, 2, 0, None);
        let today = day().today(ts(1_700_000_000));
        state.habits.habits.insert(a.id, a.clone());
        // The event-grammar fixture: three same-window completions
        // mint distinct events; the row derives count/streak from them.
        let at = taskboard_domain::days::window_start(today, day().day_start_time, day().offset)
            + chrono::TimeDelta::try_hours(9).expect("9 h");
        for i in 0..3_u128 {
            let event = HabitEvent {
                id: HabitEventId::from(uuid::Uuid::from_u128(0xA000 + i)),
                habit: a.id,
                kind: HabitEventKind::Completion,
                at,
                by: None,
                deleted: None,
            };
            state.habits.events.insert(event.id, event);
        }
        let rows = habit_rows(&state, board, ts(1_700_000_000), day());
        assert_eq!(rows[0].count, 3);
        assert_eq!(rows[0].quota, 3);
        assert!(rows[0].met);
        assert_eq!(rows[0].streak, 1, "today is met: the walk counts it");
        assert_eq!(habit_progress_phrase(&rows[0]), "3/3");
    }

    /// `us5_s3_row_shows_the_off_schedule_state` (W-6's display half,
    /// US-5/S3): a weekly habit with a set renders the off-day bit on
    /// the set's non-scheduled days (and clears it on scheduled ones);
    /// a daily habit and a set-free weekly stay `false` — today's
    /// posture, byte-identical rows.
    #[test]
    fn us5_s3_row_shows_the_off_schedule_state() {
        let board = taskboard_domain::BoardId::from(uuid::Uuid::from_u128(2));
        let mut state = AppState::default();
        let mut weekly = habit(1, 2, 0, None);
        weekly.target = HabitTarget::PerWeek(NonZeroCount::new(1).unwrap());
        weekly.scheduled_days = Some(
            taskboard_domain::habit::WeekdaySet::new([
                chrono::Weekday::Mon,
                chrono::Weekday::Wed,
                chrono::Weekday::Fri,
            ])
            .expect("three days"),
        );
        state.habits.habits.insert(weekly.id, weekly.clone());
        // 2026-11-18 is a Wednesday; 2026-11-19 a Thursday.
        let wednesday = chrono::NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
        let thursday = chrono::NaiveDate::from_ymd_opt(2026, 11, 19).unwrap();
        let midnight =
            |date: chrono::NaiveDate| date.and_hms_opt(12, 0, 0).expect("noon").and_utc();
        let rows = habit_rows(&state, board, midnight(wednesday), day());
        assert!(
            !rows[0].off_schedule,
            "Wednesday is scheduled: no off-day bit"
        );
        let rows = habit_rows(&state, board, midnight(thursday), day());
        assert!(rows[0].off_schedule, "Thursday is off: the off-day bit");
        // A set-free weekly habit: today's posture.
        let mut plain = habit(2, 2, 1, None);
        plain.target = HabitTarget::PerWeek(NonZeroCount::new(1).unwrap());
        state.habits.habits.insert(plain.id, plain.clone());
        let rows = habit_rows(&state, board, midnight(thursday), day());
        assert_eq!(rows.len(), 2);
        assert!(!rows[1].off_schedule, "no day set: today's posture");
        // A daily habit (even carrying the inert legacy field) never
        // shows the bit — R-6's daily half.
        let mut daily = habit(3, 2, 2, None);
        daily.scheduled_days = Some(taskboard_domain::habit::WeekdaySet::all());
        state.habits.habits.insert(daily.id, daily.clone());
        let rows = habit_rows(&state, board, midnight(thursday), day());
        assert!(!rows[2].off_schedule, "PerDay is inert (R-6)");
    }

    /// The reorder pair's mint over a dense list (#1198): the slots
    /// are target indices — up is the gap above, down crosses the
    /// lower neighbour; the ends refuse (`None`, the typed `NoTarget`
    /// posture). Red pre-fix: the mint produced floor-midpoint
    /// absolute orders, which no-op or collide on a dense list.
    #[test]
    fn habit_move_slots_mint_target_indices() {
        let (mut state, board) = dense_habit_section(3); // orders 0,1,2
        let ids: Vec<_> = {
            let mut rows: Vec<_> = state
                .habits
                .habits
                .values()
                .map(|h| (h.order, h.id))
                .collect();
            rows.sort();
            rows.into_iter().map(|(_, id)| id).collect()
        };
        // Middle row: up is the head gap, down crosses the tail row.
        assert_eq!(
            habit_move_slots(&state, ids[1]),
            (Some((ids[1], 0)), Some((ids[1], 3)))
        );
        // Top row: up refuses.
        assert_eq!(habit_move_slots(&state, ids[0]).0, None);
        // Bottom row: down refuses.
        assert_eq!(habit_move_slots(&state, ids[2]).1, None);
        let _ = board;
        state.habits.habits.clear();
    }

    /// A5 (round-6 A1 D-2; armor): the reorder mint resolves against
    /// the habit's OWN board's row source, never the concatenated
    /// aggregate — the floor-midpoint arithmetic stays board-scoped.
    #[test]
    fn habit_move_slots_resolves_within_the_habits_own_board() {
        let (mut state, board) = dense_habit_section(3); // orders 0,1,2
        // A second board whose habit's order would collide with the
        // subject board's rows if the mint aggregated.
        let other = taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7());
        let foreign = taskboard_domain::HabitId::from_uuid(uuid::Uuid::now_v7());
        let foreign_habit = taskboard_domain::Habit {
            id: foreign,
            board: other,
            title: "foreign".into(),
            description: String::new(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(1).unwrap(),
            ),
            order: 1,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: taskboard_domain::HabitClocks::all(DateTime::<Utc>::UNIX_EPOCH),
            continued_from: None,
            deleted: false,
            by: None,
            paused_until: None,
            pause_span: None,
        };
        state.habits.habits.insert(foreign, foreign_habit);
        let ids: Vec<_> = {
            let mut rows: Vec<_> = state
                .habits
                .habits
                .values()
                .filter(|h| h.board == board)
                .map(|h| (h.order, h.id))
                .collect();
            rows.sort();
            rows.into_iter().map(|(_, id)| id).collect()
        };
        // The middle row of the subject board still slots against the
        // board's own 3-row source (up 0, down 3) — the foreign
        // row is invisible to the arithmetic.
        assert_eq!(
            habit_move_slots(&state, ids[1]),
            (Some((ids[1], 0)), Some((ids[1], 3)))
        );
        state.habits.habits.clear();
    }

    /// A dense section fixture: `count` live habits, orders 0..count,
    /// on the fixture board.
    fn dense_habit_section(
        count: usize,
    ) -> (taskboard_domain::AppState, taskboard_domain::BoardId) {
        let mut state = taskboard_domain::AppState::default();
        let board = taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7());
        for k in 0..count {
            let habit = taskboard_domain::Habit {
                id: taskboard_domain::HabitId::from_uuid(uuid::Uuid::now_v7()),
                board,
                title: format!("habit {k}"),
                description: String::new(),
                target: taskboard_domain::HabitTarget::PerDay(
                    taskboard_domain::NonZeroCount::new(1).unwrap(),
                ),
                order: i64::try_from(k).unwrap(),
                anchor_time: None,
                anchor_day: None,
                scheduled_days: None,
                reminder: None,
                clocks: taskboard_domain::HabitClocks::all(DateTime::<Utc>::UNIX_EPOCH),
                continued_from: None,
                deleted: false,
                by: None,
                paused_until: None,
                pause_span: None,
            };
            state.habits.habits.insert(habit.id, habit);
        }
        (state, board)
    }

    // -- the concentration overlay (#496): pure derivations ------------

    use taskboard_domain::{ids::TaskId, tracking::TimeEntry};

    fn overlay_entry(
        kind: taskboard_domain::tracking::TimeEntryKind,
        start: DateTime<Utc>,
    ) -> TimeEntry {
        TimeEntry {
            id: taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7()),
            task: TaskId::from_uuid(uuid::Uuid::now_v7()),
            task_title: "the subject".into(),
            start,
            end: None,
            created_at: start,
            updated_at: start,
            kind,
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    fn overlay_state(
        kind: taskboard_domain::tracking::TimeEntryKind,
        start: DateTime<Utc>,
    ) -> AppState {
        let entry = overlay_entry(kind, start);
        AppState {
            tracking: taskboard_domain::TrackingState {
                entries: [(entry.id, entry)].into_iter().collect(),
            },
            ..AppState::default()
        }
    }

    fn overlay_timing() -> FocusTiming {
        FocusTiming::try_new(
            TimeDelta::minutes(25),
            TimeDelta::minutes(5),
            TimeDelta::minutes(15),
            4,
        )
        .expect("positive timings")
    }

    const OVERLAY_T0: DateTime<Utc> =
        chrono::DateTime::<Utc>::from_timestamp(1_792_000_000, 0).expect("valid instant");

    #[test]
    fn focus_overlay_derives_phase_and_remaining() {
        let timing = overlay_timing();

        // Idle: nothing open.
        let overlay = focus_overlay(&AppState::default(), &timing, OVERLAY_T0);
        assert_eq!(overlay.phase, FocusPhase::Idle);
        assert_eq!(overlay.remaining_text, "");
        assert_eq!(overlay.task_title, "");

        // Focus: the work block's remaining time, boundary buckets.
        let state = overlay_state(taskboard_domain::tracking::TimeEntryKind::Work, OVERLAY_T0);
        let overlay = focus_overlay(&state, &timing, OVERLAY_T0 + TimeDelta::seconds(1));
        assert_eq!(overlay.phase, FocusPhase::Focus);
        assert_eq!(overlay.remaining_text, "24:59");
        assert_eq!(overlay.task_title, "the subject");
        let overlay = focus_overlay(&state, &timing, OVERLAY_T0);
        assert_eq!(overlay.remaining_text, "25:00", "the full block at t0");
        // Past the deadline: floor-clamped, never negative.
        let overlay = focus_overlay(&state, &timing, OVERLAY_T0 + TimeDelta::hours(2));
        assert_eq!(overlay.remaining_text, "00:00");

        // Break: the respite block arms its own length.
        let state = overlay_state(
            taskboard_domain::tracking::TimeEntryKind::Respite,
            OVERLAY_T0,
        );
        let overlay = focus_overlay(&state, &timing, OVERLAY_T0 + TimeDelta::seconds(1));
        assert_eq!(overlay.phase, FocusPhase::Break);
        assert_eq!(overlay.remaining_text, "04:59");
    }

    /// A walk-seeded state: `rows` are (kind, start, end) minutes
    /// relative to `OVERLAY_T0` (end `None` = open), plus the given
    /// open entry.
    fn overlay_state_seeded(
        rows: &[(taskboard_domain::tracking::TimeEntryKind, i64, Option<i64>)],
        open_kind: taskboard_domain::tracking::TimeEntryKind,
        open_start_min: i64,
    ) -> AppState {
        use taskboard_domain::ids::{TaskId, TimeEntryId};
        let mut entries = std::collections::BTreeMap::new();
        for (kind, start, end) in rows {
            let e = TimeEntry {
                id: TimeEntryId::from_uuid(uuid::Uuid::now_v7()),
                task: TaskId::from_uuid(uuid::Uuid::now_v7()),
                task_title: "the subject".into(),
                start: OVERLAY_T0 + TimeDelta::minutes(*start),
                end: end.map(|mins| OVERLAY_T0 + TimeDelta::minutes(mins)),
                created_at: OVERLAY_T0,
                updated_at: OVERLAY_T0,
                kind: *kind,
                by: None,
                start_stamp: None,
                end_stamp: None,
            };
            entries.insert(e.id, e);
        }
        let mut open = TimeEntry {
            id: TimeEntryId::from_uuid(uuid::Uuid::now_v7()),
            task: TaskId::from_uuid(uuid::Uuid::now_v7()),
            task_title: "the subject".into(),
            start: OVERLAY_T0 + TimeDelta::minutes(open_start_min),
            end: None,
            created_at: OVERLAY_T0,
            updated_at: OVERLAY_T0,
            kind: open_kind,
            by: None,
            start_stamp: None,
            end_stamp: None,
        };
        open.created_at = open.start;
        open.updated_at = open.start;
        entries.insert(open.id, open.clone());
        AppState {
            tracking: taskboard_domain::TrackingState { entries },
            ..AppState::default()
        }
    }

    #[test]
    fn focus_overlay_flags_the_long_break_and_derives_its_deadline() {
        let timing = overlay_timing(); // 25 / 5 / 15 / every 4

        // Cold break: position 0 ⇒ short, unchanged.
        let state =
            overlay_state_seeded(&[], taskboard_domain::tracking::TimeEntryKind::Respite, 0);
        let overlay = focus_overlay(&state, &timing, OVERLAY_T0 + TimeDelta::seconds(1));
        assert!(!overlay.long_break);
        assert_eq!(
            overlay.remaining_text, "04:59",
            "the cold break keeps the short length"
        );

        // Three closed works (short breaks between) put the open
        // break at cadence position 4 ⇒ long: remaining counts to
        // start + 15m, and the structural flag carries it.
        let rows = [
            (
                taskboard_domain::tracking::TimeEntryKind::Work,
                0i64,
                Some(25i64),
            ),
            (
                taskboard_domain::tracking::TimeEntryKind::Respite,
                25,
                Some(30),
            ),
            (
                taskboard_domain::tracking::TimeEntryKind::Work,
                30,
                Some(55),
            ),
            (
                taskboard_domain::tracking::TimeEntryKind::Respite,
                55,
                Some(60),
            ),
            (
                taskboard_domain::tracking::TimeEntryKind::Work,
                60,
                Some(85),
            ),
            (
                taskboard_domain::tracking::TimeEntryKind::Respite,
                85,
                Some(90),
            ),
            (
                taskboard_domain::tracking::TimeEntryKind::Work,
                90,
                Some(115),
            ),
        ];
        let state = overlay_state_seeded(
            &rows,
            taskboard_domain::tracking::TimeEntryKind::Respite,
            115,
        );
        let overlay = focus_overlay(
            &state,
            &timing,
            OVERLAY_T0 + TimeDelta::minutes(115) + TimeDelta::seconds(1),
        );
        assert!(
            overlay.long_break,
            "position 4: the break is structurally long"
        );
        assert_eq!(overlay.phase, FocusPhase::Break);
        assert_eq!(
            overlay.remaining_text, "14:59",
            "the long break counts to start + long_break, not respite"
        );

        // The same history under an open WORK entry: the flag stays
        // false and the work length holds (the walk never touches the
        // focus path's deadline).
        let state =
            overlay_state_seeded(&rows, taskboard_domain::tracking::TimeEntryKind::Work, 115);
        let overlay = focus_overlay(
            &state,
            &timing,
            OVERLAY_T0 + TimeDelta::minutes(115) + TimeDelta::seconds(1),
        );
        assert!(!overlay.long_break);
        assert_eq!(overlay.remaining_text, "24:59");
    }

    #[allow(clippy::too_many_lines)] // the task fixture dominates the count
    #[test]
    fn focus_switcher_rows_are_live_not_done_in_board_order_bounded() {
        let timing = overlay_timing();
        let _ = timing;
        let mut state = AppState::default();
        let board_a = taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7());
        let stack = taskboard_domain::StackId::from_uuid(uuid::Uuid::now_v7());
        let now = taskboard_domain::BoardClocks::epoch();
        state.boards.insert(
            board_a,
            taskboard_domain::Board {
                id: board_a,
                remote: None,
                title: "a".into(),
                color: taskboard_domain::Color::new(""),
                archived: false,
                deleted: false,
                clocks: taskboard_domain::BoardClocks {
                    title: now,
                    color: now,
                    archived: now,
                    deleted: now,
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
        state.stacks.insert(
            stack,
            taskboard_domain::Stack {
                id: stack,
                remote: None,
                board: board_a,
                title: "s".into(),
                order: 1,
                archived: false,
                deleted: false,
                clocks: taskboard_domain::StackClocks {
                    title: now,
                    order: now,
                    deleted: now,
                },
                authors: taskboard_domain::entities::StackAuthors::default(),
                remote_seen: None,
            },
        );
        let mk = |title: &str, order: i64, done: bool| {
            let mut task = taskboard_domain::entities::Task {
                id: TaskId::from_uuid(uuid::Uuid::now_v7()),
                remote: None,
                title: title.into(),
                description: String::new(),
                duedate: None,
                scheduled: None,
                done: None,
                stack,
                order,
                label_memberships: std::collections::BTreeMap::new(),
                effort: None,
                importance: None,
                urgency: None,
                recur: None,
                kind: taskboard_domain::entities::TaskKind::Standard,
                archived: false,
                deleted: false,
                clocks: taskboard_domain::entities::TaskClocks {
                    title: now,
                    description: now,
                    duedate: now,
                    scheduled: now,
                    done: now,
                    position: now,
                    effort: now,
                    importance: now,
                    urgency: now,
                    recur: now,
                    kind: now,
                    archived: now,
                    deleted: now,
                },
                authors: taskboard_domain::entities::TaskAuthors::default(),
                remote_seen: None,
                remote_baseline: None,
            };
            if done {
                task.done = Some(OVERLAY_T0);
            }
            task
        };
        let done = mk("done", 1, true);
        let done_id = done.id;
        state.tasks.insert(done_id, done);
        let second = mk("second", 2, false);
        let second_id = second.id;
        state.tasks.insert(second_id, second);
        let first = mk("first", 1, false);
        let first_id = first.id;
        state.tasks.insert(first_id, first);

        let rows = focus_switcher_rows(&state);
        assert_eq!(
            rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(),
            ["first", "second"],
            "reading order (order asc, id tie-break), done filtered"
        );
        assert_eq!(rows[0].task, first_id);

        // The bound: an 11-row pool caps at nine.
        for i in 0..9 {
            let t = mk(&format!("filler-{i}"), 10 + i, false);
            state.tasks.insert(t.id, t);
        }
        let rows = focus_switcher_rows(&state);
        assert_eq!(rows.len(), FOCUS_SWITCHER_CAP);

        // The empty pool: no live not-done tasks anywhere.
        let empty = focus_switcher_rows(&AppState::default());
        assert_eq!(empty, [] as [FocusSwitcherRow; 0]);
    }
}

// ---- The tracking surfaces' pure layer (r4 chunk 10, slice 1) ----------

#[cfg(test)]
mod track_surfaces_tests {
    use super::*;
    use chrono::{FixedOffset, LocalResult, Timelike};
    use taskboard_domain::TaskClocks;
    use taskboard_domain::tracking::TimeEntry;

    fn tz() -> FixedOffset {
        FixedOffset::east_opt(2 * 3600).expect("fixed +02:00")
    }

    fn ts(secs: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn entry(raw: u128, task: TaskId, start: i64, end: Option<i64>) -> TimeEntry {
        TimeEntry {
            id: taskboard_domain::TimeEntryId::from(uuid::Uuid::from_u128(raw)),
            task,
            task_title: "t".into(),
            start: ts(start),
            end: end.map(ts),
            created_at: ts(0),
            updated_at: ts(0),
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    fn respite(raw: u128, task: TaskId, start: i64, end: Option<i64>) -> TimeEntry {
        TimeEntry {
            kind: taskboard_domain::tracking::TimeEntryKind::Respite,
            ..entry(raw, task, start, end)
        }
    }

    #[test]
    fn entry_rows_render_newest_first_with_the_running_and_plus_day_marks() {
        let zone = tz();
        let task = TaskId::from(uuid::Uuid::from_u128(7));
        let mut state = AppState::default();
        // 10:00–11:00 local (+02:00) on the 8th; end rolls past local
        // midnight? No — a same-day span first, then a crossing one.
        let same_day = entry(1, task, 1_000, Some(1_900));
        // 23:30 local to 00:30 local next day (21:30Z → 22:30Z the
        // next day).
        let day = zone
            .with_ymd_and_hms(2026, 11, 8, 23, 30, 0)
            .single()
            .expect("resolvable wall-clock");
        let end = day + TimeDelta::hours(1);
        let crossing = TimeEntry {
            start: day.with_timezone(&Utc),
            end: Some(end.with_timezone(&Utc)),
            ..entry(2, task, 0, Some(0))
        };
        let running = entry(3, task, 5_000, None);
        for row in [&same_day, &crossing, &running] {
            state.tracking.entries.insert(row.id, row.clone());
        }
        // A respite row renders honestly (history is history)…
        let respite_row = respite(4, task, 2_000, Some(2_400));
        let respite_id = respite_row.id;
        state.tracking.entries.insert(respite_id, respite_row);
        // …and another task's row never renders here.
        let stranger = entry(
            5,
            TaskId::from(uuid::Uuid::from_u128(9)),
            9_000,
            Some(9_100),
        );
        state.tracking.entries.insert(stranger.id, stranger);

        let now = ts(6_000);
        let rows = track_entry_rows(&state, task, now, &zone);
        assert_eq!(rows.len(), 4, "all of the subject's rows, kinds included");
        // Newest-first by (start, id): crossing (2026) > running
        // (5000) > respite (2000) > same_day (1970).
        assert_eq!(rows[0].id, crossing.id);
        assert!(
            rows[0].end_other_day,
            "the crossing span carries the mark bit"
        );
        assert_eq!(rows[0].date, "2026-11-08");
        assert_eq!(rows[0].start, "23:30");
        assert_eq!(rows[0].end, "00:30");
        assert_eq!(rows[1].id, running.id);
        assert!(rows[1].running);
        assert_eq!(
            rows[1].end, TRACK_RUNNING_END,
            "the open end names its state"
        );
        assert_eq!(
            rows[1].spent, "16m 40s",
            "the phrase vocabulary is the summary row's"
        );
        assert_eq!(rows[2].id, respite_id, "a respite row is still history");
        assert_eq!(rows[3].id, same_day.id);
        assert!(!rows[3].end_other_day);
    }

    #[test]
    fn the_form_parse_maps_each_rejection_to_its_field() {
        let zone = tz();
        let today = NaiveDate::from_ymd_opt(2026, 11, 8).expect("today");
        // Unparseable start → start invalid, no draft.
        let got = parse_track_form("2026-11-08", "9:5", "10:00", false, today, &zone);
        assert_eq!(got.start_valid, Some(false));
        assert_eq!(got.rejected_by, Some(TrackField::Start));
        assert_eq!(got.draft, None);
        // Unparseable end → end invalid.
        let got = parse_track_form("", "09:00", "nope", false, today, &zone);
        assert_eq!(got.end_valid, Some(false));
        assert_eq!(got.rejected_by, Some(TrackField::End));
        assert_eq!(got.date_valid, None, "empty date stays neutral (today)");
        // Unparseable date → date invalid, named.
        let got = parse_track_form("2026-13-40", "09:00", "10:00", false, today, &zone);
        assert_eq!(got.rejected_by, Some(TrackField::Date));
        // The pair rejection lands on the END field; commit refused.
        let got = parse_track_form("", "10:00", "09:59", false, today, &zone);
        assert_eq!(got.start_valid, Some(true));
        assert_eq!(got.end_valid, Some(false));
        assert_eq!(got.rejected_by, Some(TrackField::End));
        assert_eq!(got.draft, None);
        // The empty span is the same typed rejection.
        let got = parse_track_form("", "10:00", "10:00", false, today, &zone);
        assert_eq!(got.rejected_by, Some(TrackField::End));
        // Seeded neutral: both times empty — no draft, no rejection.
        let got = parse_track_form("", "--:--", "", false, today, &zone);
        assert_eq!(
            got,
            TrackFormParse {
                date_valid: None,
                start_valid: None,
                end_valid: None,
                rejected_by: None,
                draft: None,
            }
        );
    }

    #[test]
    fn the_draft_resolves_local_to_store_utc_and_carries_the_mask_shape() {
        let zone = tz();
        let today = NaiveDate::from_ymd_opt(2026, 11, 8).expect("today");
        // Add: empty date resolves today; a typed end makes a closed
        // span at exact UTC instants (+02:00 → minus two hours).
        let got = parse_track_form("", "10:00", "11:30", false, today, &zone);
        let draft = got.draft.expect("the add commit is draft-ready");
        assert_eq!(
            draft.start,
            zone.with_ymd_and_hms(2026, 11, 8, 10, 0, 0)
                .single()
                .unwrap()
                .with_timezone(&Utc)
        );
        assert_eq!(
            draft.end,
            Some(
                zone.with_ymd_and_hms(2026, 11, 8, 11, 30, 0)
                    .single()
                    .unwrap()
                    .with_timezone(&Utc)
            )
        );
        // Add with the end left empty: no draft (a LogTime span is
        // always closed), the field neutral.
        let got = parse_track_form("", "10:00", "", false, today, &zone);
        assert_eq!(got.draft, None);
        assert_eq!(got.end_valid, None);
        assert_eq!(got.start_valid, Some(true));
        // Edit with the end empty: the keep-open mask is draft-ready.
        let got = parse_track_form("", "10:00", "", true, today, &zone);
        let draft = got.draft.expect("the edit commit is draft-ready");
        assert_eq!(draft.end, None, "the mask's end is None (keep open)");
        // The lenient digit forms ride the same parser.
        let got = parse_track_form("", "930", "0945", false, today, &zone);
        let draft = got.draft.expect("lenient forms parse");
        assert_eq!(
            draft.start,
            zone.with_ymd_and_hms(2026, 11, 8, 9, 30, 0)
                .single()
                .unwrap()
                .with_timezone(&Utc)
        );
        assert_eq!(
            draft.end,
            Some(
                zone.with_ymd_and_hms(2026, 11, 8, 9, 45, 0)
                    .single()
                    .unwrap()
                    .with_timezone(&Utc)
            )
        );
    }

    /// A zone with a hard-coded spring-forward gap: `02:00–03:00`
    /// local on 2026-03-29 does not exist — the resolution refuses.
    #[derive(Clone, Copy)]
    struct GapZone(FixedOffset);
    impl TimeZone for GapZone {
        type Offset = FixedOffset;
        fn from_offset(offset: &Self::Offset) -> Self {
            GapZone(*offset)
        }
        fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> Self::Offset {
            self.0.offset_from_utc_datetime(utc)
        }
        fn offset_from_utc_date(&self, utc: &chrono::NaiveDate) -> Self::Offset {
            self.0.offset_from_utc_date(utc)
        }
        fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> LocalResult<Self::Offset> {
            let gap_day = NaiveDate::from_ymd_opt(2026, 3, 29).expect("gap day");
            if local.date() == gap_day && local.time().hour() == 2 {
                LocalResult::None
            } else {
                LocalResult::Single(self.0)
            }
        }
        fn offset_from_local_date(&self, _local: &chrono::NaiveDate) -> LocalResult<Self::Offset> {
            LocalResult::Single(self.0)
        }
    }

    #[test]
    fn a_dst_gap_wall_clock_is_a_typed_field_refusal() {
        let zone = GapZone(tz());
        let today = NaiveDate::from_ymd_opt(2026, 3, 29).expect("today");
        // 02:30 local does not exist on the gap day: the start field
        // takes the typed rejection (never a guessed instant).
        let got = parse_track_form("", "02:30", "04:00", false, today, &zone);
        assert_eq!(got.start_valid, Some(false));
        assert_eq!(got.rejected_by, Some(TrackField::Start));
        assert_eq!(got.draft, None);
        // The same wall-clock on a normal day resolves.
        let normal = NaiveDate::from_ymd_opt(2026, 6, 1).expect("normal");
        let got = parse_track_form("", "02:30", "04:00", false, normal, &zone);
        assert!(got.draft.is_some(), "a resolvable wall-clock drafts");
    }

    #[test]
    #[allow(clippy::too_many_lines)] // one fixture over four rulings
    fn tracked_today_rows_are_work_only_in_canonical_order_and_clip_to_the_window() {
        let task_a = TaskId::from(uuid::Uuid::from_u128(1));
        let task_b = TaskId::from(uuid::Uuid::from_u128(2));
        let task_c = TaskId::from(uuid::Uuid::from_u128(3));
        let mut state = AppState::default();
        // Canonical (map key) order: insert c, a, b — the output must
        // still read a, b, c.
        for id in [task_c, task_a, task_b] {
            let task = Task {
                id,
                remote: None,
                label_memberships: std::collections::BTreeMap::new(),
                title: "t".into(),
                description: String::new(),
                duedate: None,
                scheduled: None,
                done: None,
                stack: StackId::from(uuid::Uuid::from_u128(50)),
                order: 0,
                effort: None,
                importance: None,
                urgency: None,
                recur: None,
                kind: taskboard_domain::entities::TaskKind::Standard,
                archived: false,
                deleted: false,
                clocks: TaskClocks {
                    title: ts(0),
                    description: ts(0),
                    duedate: ts(0),
                    scheduled: ts(0),
                    done: ts(0),
                    position: ts(0),
                    effort: ts(0),
                    importance: ts(0),
                    urgency: ts(0),
                    recur: ts(0),
                    kind: ts(0),
                    archived: ts(0),
                    deleted: ts(0),
                },
                authors: taskboard_domain::entities::TaskAuthors::default(),
                remote_seen: None,
                remote_baseline: None,
            };
            state.tasks.insert(id, task);
        }
        // Window 08:00Z–16:00Z. task_a: a spanning entry 07:00–09:00
        // contributes its in-window hour only.
        state.tracking.entries.insert(
            entry(1, task_a, 7 * 3600, Some(9 * 3600)).id,
            entry(1, task_a, 7 * 3600, Some(9 * 3600)),
        );
        // task_b: work + respite — the respite contributes zero.
        let work = entry(2, task_b, 10 * 3600, Some(11 * 3600));
        state.tracking.entries.insert(work.id, work);
        let respite_row = respite(3, task_b, 12 * 3600, Some(15 * 3600));
        state.tracking.entries.insert(respite_row.id, respite_row);
        // An open entry accrues clamped at `now` (inside the window).
        let running = entry(4, task_c, 14 * 3600, None);
        state.tracking.entries.insert(running.id, running);
        // A tombstoned task's surviving history renders no row (the
        // today-section pattern's is_live filter — history outlives
        // the task, the today view does not).
        let task_d = TaskId::from(uuid::Uuid::from_u128(4));
        let tombstone = Task {
            id: task_d,
            remote: None,
            label_memberships: std::collections::BTreeMap::new(),
            title: "gone".into(),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack: StackId::from(uuid::Uuid::from_u128(50)),
            order: 0,
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: true,
            clocks: TaskClocks {
                title: ts(0),
                description: ts(0),
                duedate: ts(0),
                scheduled: ts(0),
                done: ts(0),
                position: ts(0),
                effort: ts(0),
                importance: ts(0),
                urgency: ts(0),
                recur: ts(0),
                kind: ts(0),
                archived: ts(0),
                deleted: ts(0),
            },
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        };
        state.tasks.insert(task_d, tombstone);
        let gone_work = entry(5, task_d, 9 * 3600, Some(10 * 3600));
        state.tracking.entries.insert(gone_work.id, gone_work);

        let window = (ts(8 * 3600), ts(16 * 3600));
        let now = ts(15 * 3600);
        let rows = tracked_today_rows(&state, window, now);
        assert_eq!(
            rows.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            [task_a, task_b, task_c],
            "canonical order, workless and tombstoned tasks absent"
        );
        assert_eq!(rows[0].1, TimeDelta::hours(1), "the spanning entry clips");
        assert_eq!(rows[1].1, TimeDelta::hours(1), "respite never counts");
        assert_eq!(rows[2].1, TimeDelta::hours(1), "open accrual clamps at now");
        // An empty day is the empty vec (the collapse's input). (An
        // open entry genuinely accrues into any later window — the
        // domain oracle's own semantics; the collapse pin is a state
        // without entries.)
        let empty = tracked_today_rows(
            &AppState::default(),
            (ts(90 * 3600), ts(98 * 3600)),
            ts(95 * 3600),
        );
        assert_eq!(empty, [] as [(TaskId, TimeDelta); 0]);
    }

    use proptest::prelude::*;

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(32))]

        /// Reconciliation by construction (D-TS3): the overlay's rows
        /// sum (Work entries at lifetime scope) to exactly the summary
        /// row's total — one reduction, never a parallel one.
        #[test]
        fn overlay_row_sum_reconciles_with_the_summary_total(
            starts in proptest::collection::vec(0_i64..500_000, 0..6),
            spans in proptest::collection::vec(1_i64..20_000, 0..6),
            open in proptest::collection::vec(any::<bool>(), 0..6),
            now_secs in 500_000_i64..600_000,
        ) {
            let task = TaskId::from(uuid::Uuid::from_u128(42));
            let mut state = AppState::default();
            for (i, ((start, span), is_open)) in
                starts.iter().zip(&spans).zip(&open).enumerate()
            {
                let entry = TimeEntry {
                    start: ts(*start),
                    end: if *is_open { None } else { Some(ts(start + span)) },
                    ..entry(i as u128 + 1, task, *start, None)
                };
                state.tracking.entries.insert(entry.id, entry);
            }
            let now = ts(now_secs);
            let overlay = track_entry_rows(&state, task, now, &tz())
                .into_iter()
                .map(|row| row.spent)
                .collect::<Vec<_>>();
            let total = tracked_total(&state, task, now);
            // Structural reconciliation: the header total re-derives
            // from the same durations the rows phrase.
            let sum: i64 = state
                .tracking
                .entries
                .values()
                .filter(|entry| {
                    entry.task == task
                        && entry.kind == taskboard_domain::tracking::TimeEntryKind::Work
                })
                .map(|entry| entry.duration(now).num_seconds())
                .sum();
            let phrase = tracked_total_phrase(&total);
            prop_assert_eq!(
                i64::from(total.hours) * 3600
                    + i64::from(total.minutes) * 60
                    + i64::from(total.seconds),
                sum
            );
            prop_assert_eq!(
                overlay.len(),
                state.tracking.entries.values().filter(|e| e.task == task).count()
            );
            prop_assert!(phrase.split(' ').all(|seg| seg.ends_with('h')
                || seg.ends_with('m')
                || seg.ends_with('s')));
        }
    }
}

#[cfg(test)]
mod review_tracking_tests {
    use super::*;
    use taskboard_domain::{DayTotal, WindowRatings, WindowSplit, WorkBlockReading};

    fn secs(n: i64) -> chrono::TimeDelta {
        chrono::TimeDelta::try_seconds(n).unwrap()
    }

    fn day(work: i64, respite: i64) -> DayTotal {
        DayTotal {
            date: chrono::NaiveDate::from_ymd_opt(2026, 11, 5).unwrap(),
            split: WindowSplit {
                work: secs(work),
                respite: secs(respite),
            },
        }
    }

    fn reading(blocks: usize, total: i64) -> WorkBlockReading {
        WorkBlockReading {
            blocks,
            total: secs(total),
        }
    }

    // P-1: the phrases + the collapse flag. Empty → all phrases empty
    // + the flag set; non-empty → phrases observed, distinct inputs
    // give distinct forms (structure, never text matching).
    #[test]
    fn review_tracking_section_phrases_and_collapse_flag() {
        let empty = WindowSplit {
            work: chrono::TimeDelta::zero(),
            respite: chrono::TimeDelta::zero(),
        };
        let collapsed = review_tracking_section(&empty, &reading(0, 0));
        assert!(collapsed.empty);
        assert_eq!(collapsed.work, "");
        assert_eq!(collapsed.respite, "");
        assert_eq!(collapsed.blocks, "");

        let split = WindowSplit {
            work: secs(3_600),
            respite: secs(600),
        };
        let populated = review_tracking_section(&split, &reading(2, 7_200));
        assert!(!populated.empty);
        assert_ne!(populated.work, "");
        assert_ne!(populated.respite, "");
        assert_ne!(populated.blocks, "");
        // Distinct inputs, distinct forms (the phrases carry the
        // magnitudes, unlike the fractions).
        let longer = review_tracking_section(
            &WindowSplit {
                work: secs(7_200),
                respite: secs(600),
            },
            &reading(2, 7_200),
        );
        assert_ne!(populated.work, longer.work);
        // A zero count is an observed fact, phrased — the dash is
        // reserved for the collapsed section.
        let unblocked = review_tracking_section(&split, &reading(0, 0));
        assert_ne!(unblocked.blocks, "");
        assert_ne!(unblocked.blocks, populated.blocks);
    }

    // P-2: the fractions normalize to the strip maximum — the max
    // day's segment sum ≈ 1.0, other days scaled, all-zero → all
    // zeros (never NaN), lengths preserved, nothing above 1.0.
    #[test]
    fn review_bar_fractions_normalize_to_the_strip_maximum() {
        let series = [day(3_600, 0), day(7_200, 600), day(0, 0)];
        let bars = review_bar_fractions(&series);
        assert_eq!(bars.len(), series.len());
        let max_sum = bars[1].work + bars[1].respite;
        assert!(
            (max_sum - 1.0_f32).abs() < 1e-6,
            "the max day fills the strip"
        );
        assert!(bars[0].work > 0.0 && bars[0].respite == 0.0);
        assert!(
            bars[0].work < bars[1].work,
            "smaller days scale down proportionally"
        );
        assert!(
            bars.iter().all(|bar| bar.work <= 1.0 && bar.respite <= 1.0),
            "fractions clamp at 1.0"
        );
        assert!(
            bars.iter()
                .all(|bar| bar.work.is_finite() && bar.respite.is_finite()),
            "never NaN"
        );

        // The all-zero strip: all zeros, never NaN.
        let zeros = review_bar_fractions(&[day(0, 0), day(0, 0)]);
        assert!(
            zeros
                .iter()
                .all(|bar| bar.work == 0.0 && bar.respite == 0.0)
        );

        assert_eq!(review_bar_fractions(&[]), Vec::<ReviewBar>::new());
    }

    // ---- #623 slice B: the reflection phrases + fractions ----------------

    fn ratings(entries: usize, mood: (u32, usize), energy: (u32, usize)) -> WindowRatings {
        WindowRatings {
            entries,
            mood: taskboard_domain::RatingMean {
                total: mood.0,
                count: mood.1,
            },
            energy: taskboard_domain::RatingMean {
                total: energy.0,
                count: energy.1,
            },
            flags: taskboard_domain::FlagOccurrences::default(),
        }
    }

    // 10: the section collapses only on zero entries; entries without
    // ratings dash the rating cells while the flags fact still speaks.
    #[test]
    fn review_reflection_section_phrases_collapse_only_on_zero_entries() {
        let collapsed = review_reflection_section(&ratings(0, (0, 0), (0, 0)));
        assert!(collapsed.empty);
        assert_eq!(collapsed.mood, "");
        assert_eq!(collapsed.energy, "");
        assert_eq!(collapsed.flags, "");
        assert_eq!(collapsed.per_flag, "");

        let unrated = review_reflection_section(&ratings(2, (0, 0), (0, 0)));
        assert!(!unrated.empty, "entries exist: the skeleton stands");
        assert_eq!(unrated.mood, "", "unanswered is the dash");
        assert_eq!(unrated.energy, "");
        assert_ne!(unrated.flags, "", "zero occurrences is an observed fact");
        assert_eq!(unrated.per_flag, "", "no flags → no counts line");

        let rated = review_reflection_section(&ratings(2, (7, 2), (4, 1)));
        assert_ne!(rated.mood, "");
        assert_ne!(rated.energy, "");
        assert_ne!(rated.mood, rated.energy, "distinct means, distinct forms");
        let mut with_flags = ratings(2, (7, 2), (4, 1));
        with_flags
            .flags
            .curated
            .insert(taskboard_domain::HealthFlag::Cramps, 2);
        let flagged = review_reflection_section(&with_flags);
        assert_ne!(flagged.per_flag, "");
        assert_ne!(flagged.flags, unrated.flags, "the total moved");
    }

    // 11: the counts line's deterministic double sort — count desc,
    // then name asc, extra names verbatim among the curated.
    #[test]
    fn the_per_flag_line_sorts_count_desc_then_name_asc() {
        let mut flags = taskboard_domain::FlagOccurrences::default();
        flags
            .curated
            .insert(taskboard_domain::HealthFlag::PoorSleep, 2);
        flags
            .curated
            .insert(taskboard_domain::HealthFlag::Allergies, 2);
        flags
            .curated
            .insert(taskboard_domain::HealthFlag::GoodDay, 3);
        flags.extra.insert("solar-flare".to_owned(), 2);
        let counts = reflection_flag_counts(&flags);
        assert_eq!(
            counts,
            vec![
                ("good-day".to_owned(), 3),
                ("allergies".to_owned(), 2),
                ("poor-sleep".to_owned(), 2),
                ("solar-flare".to_owned(), 2),
            ]
        );
        assert_eq!(
            reflection_flag_counts(&taskboard_domain::FlagOccurrences::default()),
            Vec::<(String, usize)>::new()
        );
    }

    fn rated_day(mood: (u32, usize), energy: (u32, usize)) -> taskboard_domain::DayRatings {
        taskboard_domain::DayRatings {
            date: chrono::NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
            ratings: ratings(1, mood, energy),
        }
    }

    // 12: fixed-scale normalization over the stacked pair — mean 4 →
    // 0.4, a 5/5 pair fills the plot, unrated → 0.0, the pair never
    // exceeds 1.0, never NaN, no strip-max rescaling.
    #[test]
    fn review_rating_fractions_normalize_by_the_stacked_rating_scale() {
        let series = [
            rated_day((4, 1), (0, 0)),
            rated_day((5, 1), (10, 2)),
            rated_day((0, 0), (0, 0)),
        ];
        let bars = review_rating_fractions(&series);
        assert_eq!(bars.len(), series.len());
        assert!(
            (bars[0].mood - 0.4_f32).abs() < 1e-6,
            "mean 4 of the pair's 10"
        );
        assert_eq!(bars[0].energy, 0.0, "unrated is the baseline tick");
        assert!(
            (bars[1].mood + bars[1].energy - 1.0_f32).abs() < 1e-6,
            "a 5/5 pair fills the plot exactly"
        );
        assert!(bars[2].mood == 0.0 && bars[2].energy == 0.0);
        // No strip-max rescaling: a lone mean-2 day stays at 0.2.
        let lone = review_rating_fractions(&[rated_day((2, 1), (0, 0))]);
        assert!((lone[0].mood - 0.2_f32).abs() < 1e-6);
        assert!(bars.iter().all(|bar| bar.mood + bar.energy <= 1.0 + 1e-6
            && bar.mood.is_finite()
            && bar.energy.is_finite()));
        assert_eq!(review_rating_fractions(&[]), Vec::<ReflectionBar>::new());
    }
}

#[cfg(test)]
mod recur_editor_seeding_tests {
    use super::seed_recur_editor;
    use crate::level_state::{MonthlyMode, RecurBoundKind, RecurEditorState, RecurPatternKind};
    use chrono::{Datelike as _, NaiveDate, Weekday};
    use taskboard_domain::{
        DayOfMonth, EveryDays, EveryWeeks, InvalidRecur, MonthlyAnchor, NthWeek, OccurrenceCount,
        RecurBound, RecurPattern, RecurRule, SeriesId,
    };

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn every_days(n: u16) -> Result<EveryDays, InvalidRecur> {
        EveryDays::new(n)
    }

    fn rule(pattern: RecurPattern, bound: RecurBound) -> RecurRule {
        RecurRule {
            series: SeriesId::from_uuid(uuid::Uuid::from_u128(1)),
            anchor: date(2026, 1, 1),
            pattern,
            bound,
            continued_from: None,
            paused_until: None,
            pause_span: None,
        }
    }

    fn fresh() -> RecurEditorState {
        RecurEditorState::fresh()
    }

    #[test]
    fn a_daily_rule_mirrors_its_interval_and_keeps_the_other_defaults() {
        let seeded = seed_recur_editor(
            Some(&rule(
                RecurPattern::Daily {
                    every: every_days(3).unwrap(),
                },
                RecurBound::None,
            )),
            date(2026, 10, 21),
        );
        assert_eq!(seeded.pattern, RecurPatternKind::Daily);
        assert_eq!(seeded.every_days, "3");
        assert_eq!(seeded.bound, RecurBoundKind::Never);
        // Unexpressed fields keep the family default.
        assert_eq!(seeded.weekly_interval, fresh().weekly_interval);
        assert_eq!(seeded.weekdays, fresh().weekdays);
        assert_eq!(seeded.monthly_day, fresh().monthly_day);
    }

    #[test]
    fn a_weekly_rule_checks_exactly_its_weekdays() {
        let seeded = seed_recur_editor(
            Some(&rule(
                RecurPattern::Weekly {
                    interval: EveryWeeks::new(2).unwrap(),
                    on: taskboard_domain::WeekdaySet::new([Weekday::Tue, Weekday::Fri]).unwrap(),
                },
                RecurBound::None,
            )),
            date(2026, 10, 21),
        );
        assert_eq!(seeded.pattern, RecurPatternKind::Weekly);
        assert_eq!(seeded.weekly_interval, "2");
        let want = [
            false, // Mon
            true,  // Tue
            false, // Wed
            false, // Thu
            true,  // Fri
            false, // Sat
            false, // Sun
        ];
        assert_eq!(seeded.weekdays, want);
    }

    #[test]
    fn a_monthly_rule_mirrors_whichever_anchor_arm_it_carries() {
        let on_day = seed_recur_editor(
            Some(&rule(
                RecurPattern::Monthly {
                    on: MonthlyAnchor::OnDay(DayOfMonth::new(15).unwrap()),
                },
                RecurBound::None,
            )),
            date(2026, 10, 21),
        );
        assert_eq!(on_day.pattern, RecurPatternKind::Monthly);
        assert_eq!(on_day.monthly_mode, MonthlyMode::OnDay);
        assert_eq!(on_day.monthly_day, "15");

        let nth = seed_recur_editor(
            Some(&rule(
                RecurPattern::Monthly {
                    on: MonthlyAnchor::NthWeekday(NthWeek::new(2).unwrap(), Weekday::Mon),
                },
                RecurBound::None,
            )),
            date(2026, 10, 21),
        );
        assert_eq!(nth.monthly_mode, MonthlyMode::NthWeekday);
        assert_eq!(nth.monthly_nth, "2nd");
        assert_eq!(nth.monthly_nth_weekday, Weekday::Mon);
        // The OnDay field keeps its default under the NthWeekday arm.
        assert_eq!(nth.monthly_day, fresh().monthly_day);
    }

    #[test]
    fn the_bound_arms_mirror_their_fields() {
        let until = seed_recur_editor(
            Some(&rule(
                RecurPattern::Daily {
                    every: every_days(1).unwrap(),
                },
                RecurBound::Until(date(2026, 12, 31)),
            )),
            date(2026, 10, 21),
        );
        assert_eq!(until.bound, RecurBoundKind::Until);
        assert_eq!(until.until_text, "2026-12-31");

        let count = seed_recur_editor(
            Some(&rule(
                RecurPattern::Daily {
                    every: every_days(1).unwrap(),
                },
                RecurBound::Count(OccurrenceCount::new(10).unwrap()),
            )),
            date(2026, 10, 21),
        );
        assert_eq!(count.bound, RecurBoundKind::Count);
        assert_eq!(count.count, "10");
    }

    /// The rule-less seeding derives from the ANCHOR, never "today"
    /// (the review's explicit check): the weekly pre-check is the
    /// anchor's weekday slot alone, the monthly pre-fill the anchor's
    /// day number — the function's purity in `(rule, anchor)` is the
    /// structural guarantee; this test pins the derivation itself.
    #[test]
    fn a_ruleless_task_seeds_its_bare_defaults_from_the_anchor() {
        // 2026-10-21 is a Wednesday.
        let anchor = date(2026, 10, 21);
        let seeded = seed_recur_editor(None, anchor);
        assert_eq!(
            seeded.pattern,
            RecurPatternKind::Daily,
            "the least-assumption start"
        );
        assert_eq!(seeded.every_days, "1");
        assert_eq!(seeded.bound, RecurBoundKind::Never);
        let want = [
            false, // Mon
            false, // Tue
            true,  // Wed — the anchor's weekday, the only pre-check
            false, // Thu
            false, // Fri
            false, // Sat
            false, // Sun
        ];
        assert_eq!(seeded.weekdays, want);
        assert_eq!(seeded.monthly_day, anchor.day().to_string());
        // A different anchor weekday pre-checks a different slot —
        // the derivation is anchor-relative, not a constant.
        let friday = seed_recur_editor(None, date(2026, 10, 23));
        assert!(friday.weekdays[4] && friday.weekdays.iter().filter(|c| **c).count() == 1);
    }
}

#[cfg(test)]
mod recur_editor_validity_tests {
    use super::{
        DraftField, DraftInvalid, assemble_recur_draft, recur_field_validity, series_edit_enabled,
        series_edit_visible,
    };
    use crate::level_state::{MonthlyMode, RecurBoundKind, RecurEditorState, RecurPatternKind};
    use chrono::{DateTime, NaiveDate, Utc};
    use taskboard_domain::{
        DayOfMonth, MonthlyAnchor, RecurBound, RecurPattern, Task, TaskClocks, TaskId,
    };

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn now() -> DateTime<Utc> {
        use chrono::TimeZone as _;
        chrono::Utc.timestamp_opt(1_795_608_000, 0).unwrap() // 2026-11-25T12:00Z
    }

    fn calendar() -> taskboard_domain::days::DayCalendar {
        taskboard_domain::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        }
    }

    /// An open head scheduled Monday 2026-11-23 (two days before the
    /// injected now), no rule.
    fn head() -> Task {
        use chrono::TimeZone as _;
        let ts = chrono::Utc.timestamp_opt(0, 0).unwrap();
        Task {
            id: TaskId::from_uuid(uuid::Uuid::from_u128(1)),
            remote: None,
            title: "head".into(),
            description: String::new(),
            duedate: None,
            scheduled: Some(
                chrono::Utc.timestamp_opt(1_795_392_000, 0).unwrap(), // 2026-11-23T00:00Z
            ),
            done: None,
            stack: taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(2)),
            order: 0,
            label_memberships: std::collections::BTreeMap::default(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: TaskClocks {
                title: ts,
                description: ts,
                duedate: ts,
                scheduled: ts,
                done: ts,
                position: ts,
                effort: ts,
                importance: ts,
                urgency: ts,
                recur: ts,
                kind: ts,
                archived: ts,
                deleted: ts,
            },
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        }
    }

    fn weekly_checked(mut draft: RecurEditorState) -> RecurEditorState {
        draft.pattern = RecurPatternKind::Weekly;
        draft.weekdays = [true, false, false, false, false, false, false];
        draft
    }

    fn invalid(draft: &RecurEditorState) -> Option<(DraftField, DraftInvalid)> {
        recur_field_validity(draft, now(), calendar()).unwrap_err()
    }

    #[test]
    fn the_fresh_draft_is_valid() {
        // The family default is a valid daily-1 draft: the opener
        // never mounts an invalid editor.
        assert_eq!(
            recur_field_validity(&RecurEditorState::fresh(), now(), calendar()),
            Ok(())
        );
    }

    #[test]
    fn every_days_field_maps_the_typed_mint_errors() {
        let mut draft = RecurEditorState::fresh();
        draft.every_days = "0".to_owned();
        assert_eq!(
            invalid(&draft),
            Some((
                DraftField::EveryDays,
                DraftInvalid::Recur(taskboard_domain::InvalidRecur::ZeroInterval)
            ))
        );
        draft.every_days = "abc".to_owned();
        assert!(matches!(
            invalid(&draft),
            Some((
                DraftField::EveryDays,
                DraftInvalid::Recur(taskboard_domain::InvalidRecur::BadNumber { .. })
            ))
        ));
    }

    #[test]
    fn weekly_interval_and_empty_weekday_set_map_their_fields() {
        let mut draft = weekly_checked(RecurEditorState::fresh());
        draft.weekly_interval = "0".to_owned();
        assert_eq!(
            invalid(&draft),
            Some((
                DraftField::WeeklyInterval,
                DraftInvalid::Recur(taskboard_domain::InvalidRecur::ZeroInterval)
            ))
        );
        // An empty weekday set is its own field's refusal.
        draft.weekly_interval = "2".to_owned();
        draft.weekdays = [false; 7];
        assert_eq!(
            invalid(&draft),
            Some((
                DraftField::Weekdays,
                DraftInvalid::Recur(taskboard_domain::InvalidRecur::EmptyWeekdaySet)
            ))
        );
    }

    #[test]
    fn monthly_fields_map_per_the_active_mode() {
        let mut draft = RecurEditorState::fresh();
        draft.pattern = RecurPatternKind::Monthly;
        draft.monthly_day = "32".to_owned();
        assert!(matches!(
            invalid(&draft),
            Some((
                DraftField::MonthlyDay,
                DraftInvalid::Recur(taskboard_domain::InvalidRecur::DayOutOfRange { got: 32 })
            ))
        ));
        draft.monthly_mode = MonthlyMode::NthWeekday;
        draft.monthly_nth = "6th".to_owned();
        assert!(matches!(
            invalid(&draft),
            Some((
                DraftField::MonthlyNth,
                DraftInvalid::Recur(taskboard_domain::InvalidRecur::WeekOutOfRange { got: 6 })
            ))
        ));
        // The nth-weekday dropdown is always valid — no field refuses.
        draft.monthly_nth = "2nd".to_owned();
        assert_eq!(recur_field_validity(&draft, now(), calendar()), Ok(()));
    }

    #[test]
    fn until_uses_the_due_grammar_and_refuses_empty_like_junk() {
        let mut draft = RecurEditorState::fresh();
        draft.bound = RecurBoundKind::Until;
        // The due grammar's shorthand resolves relative to the
        // injected now (+5d from 2026-11-25 → 2026-11-30).
        draft.until_text = "+5d".to_owned();
        assert_eq!(recur_field_validity(&draft, now(), calendar()), Ok(()));
        // Absolute dates parse too.
        draft.until_text = "2026-12-31".to_owned();
        assert_eq!(recur_field_validity(&draft, now(), calendar()), Ok(()));
        for bad in ["", "not a date", "2026-13-40"] {
            draft.until_text = bad.to_owned();
            assert_eq!(
                invalid(&draft),
                Some((DraftField::Until, DraftInvalid::BadDate)),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn count_field_maps_the_typed_mint_errors() {
        let mut draft = RecurEditorState::fresh();
        draft.bound = RecurBoundKind::Count;
        draft.count = "0".to_owned();
        assert_eq!(
            invalid(&draft),
            Some((
                DraftField::Count,
                DraftInvalid::Recur(taskboard_domain::InvalidRecur::ZeroInterval)
            ))
        );
        draft.count = "10".to_owned();
        assert_eq!(recur_field_validity(&draft, now(), calendar()), Ok(()));
    }

    /// The trust boundary's one law: the commit assembly mints through
    /// the domain fn — the same law the CLI verb rides — and the
    /// validity fold is exactly its error half (never a second parser).
    #[test]
    fn the_assembly_mints_through_the_domain_law_and_carries_the_head() {
        let mut draft = weekly_checked(RecurEditorState::fresh());
        draft.weekly_interval = "2".to_owned();
        draft.bound = RecurBoundKind::Count;
        draft.count = "5".to_owned();
        let rule = assemble_recur_draft(&draft, &head(), calendar(), now())
            .expect("a valid weekly draft mints");
        let RecurPattern::Weekly { interval, on } = &rule.pattern else {
            panic!("weekly");
        };
        assert_eq!(interval.get(), 2);
        assert!(on.contains(chrono::Weekday::Mon) && on.len() == 1);
        assert!(matches!(rule.bound, RecurBound::Count(n) if n.get() == 5));
        // The anchor is the head's reference date (scheduled Monday
        // 2026-11-23: now-2d lands before, the schedule chain reads
        // the scheduled date).
        assert_eq!(rule.anchor, date(2026, 11, 23));
        // The invalid half is the fold's pair verbatim.
        draft.weekdays = [false; 7];
        let err = assemble_recur_draft(&draft, &head(), calendar(), now()).unwrap_err();
        assert_eq!(
            err,
            Some((
                DraftField::Weekdays,
                DraftInvalid::Recur(taskboard_domain::InvalidRecur::EmptyWeekdaySet)
            ))
        );
    }

    /// D-S4 through the editor's own funnel: re-assembling over a
    /// ruled head carries the series and the habit seam, and the
    /// re-set preserves the pause (consciously updated with US-4,
    /// task-detail-editor UX plan D-9 — the accepted resolution of
    /// backlog #759; the pre-fix pin held the clearing semantic).
    #[test]
    fn editing_a_ruled_head_carries_series_identity() {
        let series = taskboard_domain::SeriesId::from_uuid(uuid::Uuid::from_u128(42));
        let continued = taskboard_domain::HabitId::from_uuid(uuid::Uuid::from_u128(7));
        let mut ruled = head();
        ruled.recur = Some(taskboard_domain::RecurRule {
            series,
            anchor: date(2026, 9, 1),
            pattern: RecurPattern::Monthly {
                on: MonthlyAnchor::OnDay(DayOfMonth::new(1).unwrap()),
            },
            bound: RecurBound::None,
            continued_from: Some(continued),
            paused_until: Some(date(2026, 12, 24)),
            pause_span: None,
        });
        let rule =
            assemble_recur_draft(&RecurEditorState::fresh(), &ruled, calendar(), now()).unwrap();
        assert_eq!(rule.series, series);
        assert_eq!(rule.continued_from, Some(continued));
        assert_eq!(rule.paused_until, Some(date(2026, 12, 24)));
    }

    #[test]
    fn the_affordance_mounts_for_open_subjects_and_disables_on_kiosk() {
        let mut task = head();
        // The remediated posture (UX R-1 D-2, #790): the recur row
        // renders on kiosk with its actions disabled — the mount gate
        // is the done-subject precondition only.
        assert!(series_edit_visible(&task));
        assert!(!series_edit_enabled(true), "kiosk greys the actions");
        assert!(series_edit_enabled(false));
        task.done = Some(now());
        assert!(
            !series_edit_visible(&task),
            "the done subject's precondition is structural"
        );
    }
}

#[cfg(test)]
mod files_sync_chip_fold_tests {
    use super::*;
    use std::collections::BTreeSet;

    /// US-9 AC-1 — the picker anchors at its card per the site
    /// grammar (the anchor site fact, typed as the constant).
    #[test]
    fn us9_ac1_the_picker_anchors_at_the_card() {
        assert_eq!(PUBLISH_PICKER_SITE, 1);
    }

    /// US-2 AC-3 — the stalled truth: pending ops with a failed cycle
    /// render Stalled, never Syncing against a rising count (the
    /// law's typed pin).
    #[test]
    fn us2_ac3_stalled_renders_the_stalled_truth() {
        assert_eq!(
            files_board_lane(8, true, true),
            FilesBoardLane::Stalled,
            "a rising count may never read Syncing"
        );
        assert_eq!(files_board_lane(8, false, true), FilesBoardLane::Stalled);
        assert_eq!(
            files_board_lane(8, true, false),
            FilesBoardLane::Syncing,
            "pending ops with a running cycle is honest syncing"
        );
        assert_eq!(
            files_board_lane(0, true, false),
            FilesBoardLane::Idle,
            "nothing pending is settled, whatever the phase flag"
        );
        assert_eq!(files_board_lane(0, false, true), FilesBoardLane::Failed);
        assert_eq!(files_board_lane(0, false, false), FilesBoardLane::Idle);
    }

    /// US-8 AC-1 — the adoption phase fold per state (typed).
    #[test]
    fn us8_ac1_the_row_carries_the_adoption_phase() {
        assert_eq!(
            files_board_adoption(true, false, false),
            FilesBoardAdoption::Adopting
        );
        assert_eq!(
            files_board_adoption(false, true, false),
            FilesBoardAdoption::Adopted
        );
        assert_eq!(
            files_board_adoption(false, false, true),
            FilesBoardAdoption::Refused
        );
        assert_eq!(
            files_board_adoption(false, false, false),
            FilesBoardAdoption::None,
            "a settled board renders the bound truth"
        );
    }

    /// US-6 AC-2 — the Restore affordance withholds outside the
    /// window's candidate set (bound or archived boards never mount
    /// it; unbound live boards do — the ceremony's undo leg is the
    /// typed gate on a raced stage).
    #[test]
    fn us6_ac2_outside_the_window_no_restore_mounts() {
        use taskboard_domain::{Board, BoardClocks, BoardId, Color, RemoteBoardBinding};
        let board_row = |title: &str, bound: bool, archived: bool| Board {
            id: BoardId::from_uuid(uuid::Uuid::new_v4()),
            remote: bound.then(|| RemoteBoardBinding {
                board: taskboard_domain::RemoteBoardId::deck(1),
                connector: taskboard_domain::ConnectorId::from("work"),
            }),
            title: title.to_owned(),
            color: Color::new(""),
            archived,
            deleted: false,
            clocks: BoardClocks {
                title: BoardClocks::epoch(),
                color: BoardClocks::epoch(),
                archived: BoardClocks::epoch(),
                deleted: BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        };
        let mut state = AppState::default();
        let deck_row = board_row("deck rider", true, false);
        state.boards.insert(deck_row.id, deck_row);
        let loose = board_row("loose", false, false);
        state.boards.insert(loose.id, loose);
        let archived = board_row("archived", false, true);
        state.boards.insert(archived.id, archived);
        let rows = files_board_roster(&state, true, "work");
        let offer = |title: &str| {
            rows.iter()
                .find(|row| row.title == title)
                .map(|row| row.restore_offerable)
        };
        assert_eq!(offer("deck rider"), Some(false), "bound boards withhold");
        assert_eq!(offer("archived"), Some(false), "archived boards withhold");
        assert_eq!(
            offer("loose"),
            Some(true),
            "the window's candidate set mounts"
        );
    }

    /// US-5 AC-1 — the addressed card's phase fold (typed): the
    /// publish kinds map onto the ceremony phases, anything else is
    /// no phase.
    #[test]
    fn us5_ac1_the_card_renders_the_ceremony_phase() {
        assert_eq!(
            publish_card_phase(Some((true, false))),
            Some(PublishPhase::Publishing)
        );
        assert_eq!(
            publish_card_phase(Some((false, true))),
            Some(PublishPhase::Adopting)
        );
        assert_eq!(publish_card_phase(Some((false, false))), None);
        assert_eq!(publish_card_phase(None), None);
    }

    fn pinned(keys: &[&str]) -> BTreeSet<String> {
        keys.iter().map(|key| (*key).to_owned()).collect()
    }

    /// US-4 AC-1 — the per-key fold names exactly the pinned key set,
    /// typed over the four combinations (never text).
    #[test]
    fn us4_ac1_the_caption_names_the_pinned_key_set() {
        assert!(!files_enabled_pinned(&pinned(&[])));
        assert!(!files_anchor_pinned(&pinned(&[])));
        assert!(files_enabled_pinned(&pinned(&["files_sync.enabled"])));
        assert!(!files_anchor_pinned(&pinned(&["files_sync.enabled"])));
        assert!(!files_enabled_pinned(&pinned(&["files_sync.anchor"])));
        assert!(files_anchor_pinned(&pinned(&["files_sync.anchor"])));
        assert!(files_enabled_pinned(&pinned(&[
            "files_sync.enabled",
            "files_sync.anchor",
        ])));
        assert!(files_anchor_pinned(&pinned(&[
            "files_sync.enabled",
            "files_sync.anchor",
        ])));
        // A foreign key pins nothing.
        assert!(!files_enabled_pinned(&pinned(&["poll_interval"])));
        assert!(!files_anchor_pinned(&pinned(&["poll_interval"])));
    }

    // -- the files-sync chip's honest-costume fold (the files-sync
    // status UX plan US-1, D-1) -----------------------------------

    /// US-1 AC-1 — the healthy state renders neutral without the
    /// badge: no warning semantics, no `!` flag (typed fold).
    #[test]
    fn us1_ac1_ok_state_renders_neutral_without_the_badge() {
        let folded = files_sync_chip_presentation(FilesSyncChipState::Ok);
        assert_eq!(folded.tone, ChipTone::Neutral);
        assert!(!folded.flagged);
    }

    /// US-1 AC-2 — the warning states hold the warning costume and
    /// the badge; `Forked` holds danger (the five-state fold).
    #[test]
    fn us1_ac2_warning_states_hold_the_costume() {
        for state in [
            FilesSyncChipState::CycleFailed,
            FilesSyncChipState::Parked,
            FilesSyncChipState::Diverged,
        ] {
            let folded = files_sync_chip_presentation(state);
            assert_eq!(folded.tone, ChipTone::Warning);
            assert!(folded.flagged);
        }
        let forked = files_sync_chip_presentation(FilesSyncChipState::Forked);
        assert_eq!(forked.tone, ChipTone::Danger);
        assert!(forked.flagged);
    }

    // ---- the colour grammar's conversions + derived palette
    // ---- (journey plan `2026-11-25-sound-today-colour-journeys-
    // ---- schedule-colour-ux-plan.md` D-3/D-5, US-28/US-29) -------

    use proptest::prelude::*;

    // US-28 AC-4's law: hex → HSV → hex is the identity on the
    // minted 6-hex domain (the projection's quantization is exact on
    // the byte grid the mint owns).
    proptest! {
        #[test]
        fn hex_hsv_hex_is_the_identity_on_the_minted_domain(
            a in 0u8..=255, b in 0u8..=255, c in 0u8..=255,
        ) {
            let hex = format!("{a:02x}{b:02x}{c:02x}");
            let (h, sat, val) =
                hex_to_hsv(&hex).expect("a minted body projects");
            prop_assert_eq!(hsv_to_hex(h, sat, val), hex);
        }
    }

    // The projection total over any three floats: out-of-band hue /
    // sat / val clamp and wrap into the minted shape (never panics,
    // always 6 lowercase hex digits).
    proptest! {
        #[test]
        fn hsv_projection_is_total_and_minted(
            h in -1000.0f64..1000.0, sat in -2.0f64..3.0, val in -2.0f64..3.0,
        ) {
            let hex = hsv_to_hex(h, sat, val);
            prop_assert_eq!(hex.len(), 6);
            prop_assert!(hex.bytes().all(|b| b.is_ascii_hexdigit()));
            prop_assert!(hex.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()));
        }
    }

    // US-29 AC-2's law: every tone ladder shares its base's hue (the
    // chromatic half — an achromatic body carries the degenerate hue
    // by convention, D-5's grey arm) and its lightness is monotone
    // (dark ≤ base ≤ light) — sampled over all nine const bases plus
    // an arbitrary minted body.
    proptest! {
        #[test]
        fn tone_ladders_hold_the_base_hue_monotone_lightness(
            a in 0u8..=255, b in 0u8..=255, c in 0u8..=255,
        ) {
            let body = format!("{a:02x}{b:02x}{c:02x}");
            for base in SWATCHES.iter().copied().chain(std::iter::once(body.as_str())) {
                let ladder = tone_ladder(base);
                let (bh, base_sat, _bl) = hex_to_hsl(base).expect("minted base");
                let lightnesses: Vec<f64> = ladder
                    .iter()
                    .map(|tone| hex_to_hsl(tone).expect("a derived tone mints").2)
                    .collect();
                // The hue is held only while it exists: an achromatic
                // base or tone (saturation 0) carries the degenerate
                // hue 0 by convention, not the base's (D-5's grey arm).
                let hue_held = |tone: &str| {
                    let (h, tone_sat, tone_l) = hex_to_hsl(tone).expect("derived tone");
                    // The dark edge of a very dark ladder quantizes
                    // onto the byte grid's near-black floor, where no
                    // hue survives quantization (the law's domain is
                    // the chromatic tones, not the black pole).
                    // The byte grid's hue uncertainty envelope: the
                    // sector angle is computed from channel
                    // differences that rounding moves by whole
                    // counts, so the held-window is the ±20°
                    // envelope's chromatic interior — meaningfully
                    // saturated tones, away from the black/white
                    // poles (where no hue survives quantization at
                    // all; the law's teeth — grey's lightness-only
                    // ladder, monotone lightness — hold regardless).
                    let min_sat = tone_sat.min(base_sat);
                    if min_sat < 0.25 || tone_l < 0.05 || tone_l > 0.95 {
                        return true;
                    }
                    let delta = (h - bh).abs();
                    delta.min(360.0 - delta) <= 20.0
                };
                for tone in &ladder {
                    prop_assert!(hue_held(tone), "hue held for {base}: {tone}");
                }
                prop_assert!(lightnesses[0] <= lightnesses[1]);
                prop_assert!(lightnesses[1] <= lightnesses[2]);
            }
        }
    }

    /// The palette's shape law (US-29 AC-1's data oracle): 9 bases ×
    /// 3 tones, ladder-major, every tone a minted lowercase body; the
    /// six original bases survive verbatim inside the grid (the
    /// rendered defaults keep their values).
    #[test]
    fn derived_swatches_shape_is_nine_bases_by_three_tones() {
        let derived = derived_swatches();
        assert_eq!(derived.len(), SWATCHES.len() * 3);
        for (i, base) in SWATCHES.iter().enumerate() {
            assert_eq!(
                &derived[i * 3 + 1],
                base,
                "the base is its ladder's middle tone"
            );
            for tone in &derived[i * 3..i * 3 + 3] {
                assert_eq!(tone.len(), 6);
                assert!(tone.bytes().all(
                    |b| b.is_ascii_hexdigit() && (b.is_ascii_lowercase() || b.is_ascii_digit())
                ));
            }
        }
    }

    /// US-29 AC-4's token law: every palette tone carries a chip text
    /// ink of at least the non-text class (3:1) — the fixed palette's
    /// contrast treatment over the derived grid (#1415's failure mode).
    #[test]
    fn every_palette_tone_carries_a_readable_chip_ink() {
        for tone in derived_swatches() {
            let ink = chip_text_on(&tone).expect("a minted tone picks an ink");
            let ratio = contrast_ratio(&tone, ink);
            assert!(ratio >= 3.0, "tone {tone} vs ink {ink} is {ratio:.2}:1");
        }
    }

    // The ink choice's floor law: for ANY minted colour the chosen
    // ink carries at least the L★ minimax crossover (4.58:1 for the
    // black/white pair, ≥ 4.5:1 asserted — quality floor, not a
    // ceiling).
    proptest! {
        #[test]
        fn chip_ink_floor_holds_on_every_minted_colour(
            a in 0u8..=255, b in 0u8..=255, c in 0u8..=255,
        ) {
            let hex = format!("{a:02x}{b:02x}{c:02x}");
            let ink = chip_text_on(&hex).expect("minted colour");
            let ratio = contrast_ratio(&hex, ink);
            prop_assert!(ratio >= 4.5, "{hex} vs {ink} is {ratio:.2}:1");
        }
    }

    /// The ink pair is total over the minted domain and `None` off it
    /// (the lenient colour's transparent-chip posture); the anchors
    /// pin the extremes' ink sides (white → dark ink, black → light).
    #[test]
    fn chip_text_on_is_total_on_minted_none_off() {
        assert_eq!(chip_text_on("ffffff"), Some(ChipInk::Dark.body()));
        assert_eq!(chip_text_on("000000"), Some(ChipInk::Light.body()));
        assert!(chip_text_on("#fff").is_none());
        assert!(chip_text_on("zzzzzz").is_none());
        assert!(chip_text_on("31cc7").is_none());
    }
}

// The chip-ink rule's pins (chunk L4, #1415) — unit tests live at the
// rule's own layer; the model-output pin rides `models.rs` (the one
// producer site), the render site is the `chips-row` RoleText.
#[cfg(test)]
mod chip_ink_tests {
    use super::tests::{alarm, epoch, task};
    use super::*;
    use proptest::prelude::*;

    /// The threshold const equals the closed-form L★ = sqrt(0.05 ×
    /// 1.05) − 0.05 (the const carries the exact value because
    /// `f64::sqrt` is not const-stable — this is the pin that keeps
    /// the transcription honest).
    #[test]
    fn l4_the_threshold_const_is_the_closed_form_lstar() {
        let l_star = (0.05_f64 * 1.05).sqrt() - 0.05;
        assert_eq!(CHIP_INK_THRESHOLD, l_star);
    }

    /// Constructed cases both ways: the palette's darkest fill takes
    /// white ink and clears the floor through it; the brightest takes
    /// black. (Typed outcomes — no floats in the assertions.)
    #[test]
    fn l4_constructed_fills_decide_both_ways() {
        assert_eq!(chip_ink("3a70d6"), ChipInk::Light);
        assert!(contrast_ratio("3a70d6", ChipInk::Light.body()) >= 4.5);
        assert_eq!(chip_ink("edbf45"), ChipInk::Dark);
        assert!(contrast_ratio("edbf45", ChipInk::Dark.body()) >= 4.5);
    }

    /// Boundary both ways: two constructed fills straddling L★ — the
    /// below arm picks white, the above arm picks black. The luminance
    /// straddle is asserted structurally (the fills' measured
    /// luminances sit either side of the const), not by float luck.
    #[test]
    fn l4_boundary_fills_around_lstar_decide_both_ways() {
        let below = "757575";
        let above = "767676";
        assert!(relative_luminance(below) < CHIP_INK_THRESHOLD);
        assert!(relative_luminance(above) >= CHIP_INK_THRESHOLD);
        assert_eq!(chip_ink(below), ChipInk::Light);
        assert_eq!(chip_ink(above), ChipInk::Dark);
    }

    /// Minimax over the palette: every swatch's chosen ink beats the
    /// rejected arm and clears the SC 1.4.3 floor through the chosen
    /// arm (the floor is the guarantee — never widened, never a
    /// ceiling).
    #[test]
    fn l4_every_swatch_takes_the_better_ink_and_clears_the_floor() {
        for swatch in SWATCHES {
            let ink = chip_ink(swatch);
            let chosen = contrast_ratio(swatch, ink.body());
            let rejected = match ink {
                ChipInk::Light => contrast_ratio(swatch, "000000"),
                ChipInk::Dark => contrast_ratio(swatch, "ffffff"),
            };
            assert!(
                chosen >= rejected,
                "fill {swatch}: chosen arm is the better one"
            );
            assert!(chosen >= 4.5, "fill {swatch}: the SC 1.4.3 floor holds");
        }
    }

    /// The documented leniency arm: a non-hex body never reaches the
    /// chip fill (`swatch_hex` renders it transparent on the light
    /// card surface), and minting the dark arm is the safe posture
    /// there — typed outcome, no panic.
    #[test]
    fn l4_a_lenient_body_mints_the_safe_dark_arm() {
        assert_eq!(chip_ink("fff nope"), ChipInk::Dark);
        assert_eq!(chip_ink(""), ChipInk::Dark);
        assert_eq!(chip_ink("31cc7"), ChipInk::Dark);
    }

    // The guarantee (the rule's licence): for **any** opaque fill, the
    // chosen ink clears WCAG 2.2 SC 1.4.3's 4.5:1, the chosen arm is
    // never worse than the rejected one, and `max(black, white)` clears
    // the floor too — the rule exploits the minimax property, it does
    // not merely assume it.
    proptest! {
        #[test]
        fn l4_any_opaque_fill_clears_the_sc_143_floor(
            r in any::<u8>(),
            g in any::<u8>(),
            b in any::<u8>(),
        ) {
            let body = format!("{r:02x}{g:02x}{b:02x}");
            let ink = chip_ink(&body);
            let chosen = contrast_ratio(&body, ink.body());
            prop_assert!(chosen >= 4.5, "fill {body}: floor holds through the chosen arm");
            let rejected = match ink {
                ChipInk::Light => contrast_ratio(&body, "000000"),
                ChipInk::Dark => contrast_ratio(&body, "ffffff"),
            };
            prop_assert!(chosen >= rejected, "fill {body}: chosen arm is the better one");
            let best = contrast_ratio(&body, "ffffff").max(contrast_ratio(&body, "000000"));
            prop_assert!(best >= 4.5, "fill {body}: max(black, white) clears the floor");
        }
    }

    // -- Mutation-survivor kills (#1600) --------------------------------

    /// A minimal live habit for the row/history projections (local —
    /// the habit-section tests' fixture is module-private).
    fn habit_for_rows(raw: u128, board: u128, order: i64) -> taskboard_domain::habit::Habit {
        taskboard_domain::habit::Habit {
            id: taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(raw)),
            board: taskboard_domain::BoardId::from(uuid::Uuid::from_u128(board)),
            title: format!("habit {raw}"),
            description: String::new(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(3).expect("3"),
            ),
            order,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: taskboard_domain::HabitClocks::all(epoch()),
            continued_from: None,
            deleted: false,
            by: None,
            paused_until: None,
            pause_span: None,
        }
    }

    /// `Direction::of` is the sign of the delta — and the zero delta
    /// is a `Future` (the `Now` arm downstream never lets it through,
    /// but the sign function itself must not claim a zero delta is
    /// past).
    #[test]
    fn direction_of_is_the_delta_sign_with_zero_as_future() {
        assert_eq!(Direction::of(TimeDelta::seconds(-1)), Direction::Past);
        assert_eq!(Direction::of(TimeDelta::zero()), Direction::Future);
        assert_eq!(Direction::of(TimeDelta::seconds(1)), Direction::Future);
    }

    /// The WCAG luminance of the channel extremes pins the per-byte
    /// division (a `%`-style channel mangling sends white far outside
    /// `[0, 1]`), and a dark grey pins the linear branch's division
    /// (`c / 12.92` — the `1/255` channel must land at ~3.0e-4, not
    /// anywhere near its unscaled value).
    #[test]
    fn relative_luminance_pins_the_channel_extremes_and_the_linear_branch() {
        assert_eq!(relative_luminance("000000"), 0.0);
        assert!((relative_luminance("ffffff") - 1.0).abs() < 1e-9);
        let dark = relative_luminance("010101");
        assert!(
            (dark - 1.0 / 255.0 / 12.92).abs() < 1e-6,
            "the linear branch divides by 12.92: got {dark}"
        );
    }

    /// The snooze link's liveness boundary: a link rescheduled to
    /// exactly `now` has already expired (the `to > now` strictness);
    /// one second later it is live.
    #[test]
    fn banner_rows_snooze_link_expires_at_the_boundary_instant() {
        use taskboard_domain::{PersistenceAction, ReminderSnooze, persistence::apply_actions};
        let now = Utc::now();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let id = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        let mut t = task(id, stack, 0);
        t.duedate = Some(now - TimeDelta::hours(2));
        state.tasks.insert(id, t);

        let snoozed = |rescheduled_to: DateTime<Utc>| {
            let mut persisted = taskboard_domain::PersistedState {
                tasks: state.tasks.clone(),
                ..Default::default()
            };
            apply_actions(
                &mut persisted,
                &[PersistenceAction::RecordReminderSnooze(ReminderSnooze {
                    reminder: ReminderRef::Default(id),
                    occurrence: now - TimeDelta::hours(2),
                    rescheduled_to,
                })],
            );
            AppState::from(persisted)
        };

        assert_eq!(
            banner_rows(&snoozed(now), now)[0].snoozed_until,
            None,
            "a link ending exactly now is no longer a snooze"
        );
        assert_eq!(
            banner_rows(&snoozed(now + TimeDelta::seconds(1)), now)[0].snoozed_until,
            Some(now + TimeDelta::seconds(1)),
            "a link ending after now is a snooze"
        );
    }

    /// The weekday slot mapping is the Mon..Sun canonical order over
    /// all seven slots (the Wednesday/Thursday/Saturday middle arms
    /// are the easy drift points).
    #[test]
    fn weekday_of_slot_covers_the_canonical_week() {
        use chrono::Weekday;
        assert_eq!(weekday_of_slot(0), Weekday::Mon);
        assert_eq!(weekday_of_slot(1), Weekday::Tue);
        assert_eq!(weekday_of_slot(2), Weekday::Wed);
        assert_eq!(weekday_of_slot(3), Weekday::Thu);
        assert_eq!(weekday_of_slot(4), Weekday::Fri);
        assert_eq!(weekday_of_slot(5), Weekday::Sat);
        assert_eq!(weekday_of_slot(6), Weekday::Sun);
    }

    /// The chips' short visible labels ride the same canonical slot
    /// order the strip's slot index speaks (the M2c stage-3
    /// amendment): slot `i`'s pushed label names exactly the weekday
    /// `weekday_of_slot(i)` toggles — a Sunday-first encoding or any
    /// off-by-one would mislabel every chip against its own mask bit.
    #[test]
    fn weekday_short_names_follow_the_canonical_slot_order() {
        for slot in 0..7 {
            assert_eq!(
                weekday_short_names()[slot],
                weekday_of_slot(slot).to_string(),
                "slot {slot}'s short label names its own weekday"
            );
        }
    }

    /// A fully-valid recur draft whose active arm is `(pattern,
    /// monthly_mode, bound)` (the flavours tests' shared buffer).
    fn recur_draft(
        pattern: crate::level_state::RecurPatternKind,
        monthly_mode: crate::level_state::MonthlyMode,
        bound: crate::level_state::RecurBoundKind,
    ) -> crate::level_state::RecurEditorState {
        use crate::level_state::{RecurBoundKind, RecurEditorState, RecurPatternKind};
        let _ = (RecurPatternKind::Daily, RecurBoundKind::Count);
        RecurEditorState {
            every_days: "3".to_owned(),
            weekly_interval: "2".to_owned(),
            weekdays: [false, true, false, false, false, false, false],
            pattern,
            monthly_mode,
            monthly_day: "15".to_owned(),
            monthly_nth: "2nd".to_owned(),
            monthly_nth_weekday: chrono::Weekday::Mon,
            bound,
            until_text: "2026-12-31".to_owned(),
            count: "10".to_owned(),
            detach_armed: false,
            anchor: crate::level_state::FocusAnchor::None,
        }
    }

    fn flavours_day() -> taskboard_domain::days::DayCalendar {
        taskboard_domain::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("utc offset"),
        }
    }

    /// Each recurrence field's flavour is live exactly under its own
    /// pattern/bound arm: a valid value under its arm validates.
    #[test]
    fn recur_field_flavours_validate_under_their_own_arm() {
        use crate::level_state::{MonthlyMode, RecurBoundKind, RecurPatternKind};
        let now = Utc::now();
        let day = flavours_day();

        let weekly = recur_field_flavours(
            &recur_draft(
                RecurPatternKind::Weekly,
                MonthlyMode::OnDay,
                RecurBoundKind::Count,
            ),
            now,
            day,
        );
        assert_eq!(
            weekly[1],
            FieldFlavour::Valid,
            "weekly interval under Weekly"
        );
        assert_eq!(weekly[2], FieldFlavour::Valid, "weekday set under Weekly");

        let daily = recur_field_flavours(
            &recur_draft(
                RecurPatternKind::Daily,
                MonthlyMode::OnDay,
                RecurBoundKind::Count,
            ),
            now,
            day,
        );
        assert_eq!(daily[1], FieldFlavour::Neutral, "foreign arm stays neutral");
        assert_eq!(daily[2], FieldFlavour::Neutral);

        let on_day = recur_field_flavours(
            &recur_draft(
                RecurPatternKind::Monthly,
                MonthlyMode::OnDay,
                RecurBoundKind::Count,
            ),
            now,
            day,
        );
        assert_eq!(on_day[3], FieldFlavour::Valid, "day of month under OnDay");
        assert_eq!(
            on_day[4],
            FieldFlavour::Neutral,
            "NthWeekday field under OnDay"
        );

        let nth = recur_field_flavours(
            &recur_draft(
                RecurPatternKind::Monthly,
                MonthlyMode::NthWeekday,
                RecurBoundKind::Count,
            ),
            now,
            day,
        );
        assert_eq!(nth[4], FieldFlavour::Valid, "Nth position under NthWeekday");
        assert_eq!(
            nth[3],
            FieldFlavour::Neutral,
            "day-of-month field under NthWeekday"
        );

        let until = recur_field_flavours(
            &recur_draft(
                RecurPatternKind::Daily,
                MonthlyMode::OnDay,
                RecurBoundKind::Until,
            ),
            now,
            day,
        );
        assert_eq!(until[5], FieldFlavour::Valid, "a parseable until date");

        let count = recur_field_flavours(
            &recur_draft(
                RecurPatternKind::Daily,
                MonthlyMode::OnDay,
                RecurBoundKind::Count,
            ),
            now,
            day,
        );
        assert_eq!(
            count[6],
            FieldFlavour::Valid,
            "a parseable occurrence count"
        );

        // The invalid spelling under its own arm invalidates (the
        // Valid/Invalid discrimination, not just live-vs-neutral).
        let mut bad = recur_draft(
            RecurPatternKind::Daily,
            MonthlyMode::OnDay,
            RecurBoundKind::Count,
        );
        bad.every_days = "0".to_owned();
        let bad = recur_field_flavours(&bad, now, day);
        assert_eq!(
            bad[0],
            FieldFlavour::Invalid,
            "zero day interval is invalid"
        );
    }

    /// The tick-boundary law: a delivered alarm whose effective is
    /// exactly `now` has just fired — no countdown row (its awaiting
    /// row belongs to the notification surface); a *future* alarm
    /// keeps its row even once a delivery receipt exists (it has not
    /// fired yet — a receipt never mutes an unfired occurrence).
    #[test]
    fn timer_rows_boundary_belongs_to_the_awaiting_surface() {
        let now = Utc::now();
        let now_id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let future_id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        state
            .reminders
            .alarms
            .insert(now_id, alarm(now_id, "now-ish", now));
        state.reminders.alarms.insert(
            future_id,
            alarm(future_id, "later", now + TimeDelta::hours(1)),
        );
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Adhoc(now_id),
                occurrence: now,
                delivered_at: now,
            });
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Adhoc(future_id),
                occurrence: now + TimeDelta::hours(1),
                delivered_at: now,
            });

        let rows = timer_rows(&state, now);
        assert_eq!(
            rows.iter().map(|row| row.alarm).collect::<Vec<_>>(),
            vec![future_id],
            "the boundary instant leaves the countdown surface; the future alarm stays"
        );
    }

    /// The chip is the nearest row by `(effective, id)` — an earlier
    /// effective wins even when its id sorts after every rival.
    #[test]
    fn timer_chip_prefers_the_earliest_effective_over_the_id_order() {
        let now = Utc::now();
        // `first` gets the smaller (earlier-created) id, so the
        // id-ordered iteration visits it first; its effective is later.
        let first = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let second = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        state
            .reminders
            .alarms
            .insert(first, alarm(first, "later", now + TimeDelta::hours(2)));
        state
            .reminders
            .alarms
            .insert(second, alarm(second, "sooner", now + TimeDelta::hours(1)));

        assert_eq!(
            timer_chip(&state).map(|chip| chip.alarm),
            Some(second),
            "the earliest effective wins, not the first id visited"
        );
    }

    /// A zero relative offset is not a schedule time: `in 0m` refuses
    /// (the duration must be strictly future), while any positive
    /// offset parses.
    #[test]
    fn parse_rule_when_refuses_a_zero_duration() {
        let now = Utc::now();
        let tz = chrono::FixedOffset::east_opt(0).expect("utc offset");
        assert_eq!(parse_rule_when("in 0m", now, &tz), None);
        assert!(parse_rule_when("in 5m", now, &tz).is_some());
    }

    /// The menu subject's tracking lens: the currently tracked task
    /// reports `tracked_here` and no `tracking_elsewhere`; any other
    /// task reports the twin exactly inverted.
    #[test]
    fn task_menu_subject_splits_the_tracking_lens_by_subject() {
        let now = Utc::now();
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        let tracked = TaskId::from_uuid(uuid::Uuid::now_v7());
        let other = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        state.tasks.insert(tracked, task(tracked, stack, 0));
        state.tasks.insert(other, task(other, stack, 1));
        let entry_id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
        state.tracking.entries.insert(
            entry_id,
            taskboard_domain::TimeEntry {
                id: entry_id,
                task: tracked,
                task_title: "tracked".to_owned(),
                start: now - TimeDelta::minutes(5),
                end: None,
                created_at: now - TimeDelta::minutes(5),
                updated_at: now,
                kind: taskboard_domain::TimeEntryKind::Work,
                by: None,
                start_stamp: None,
                end_stamp: None,
            },
        );

        // The rules lens keys on the rule's own task: `tracked` has
        // none (a rule exists, but for the other task); `other` has
        // one.
        let rule_id = taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::now_v7());
        state.reminders.rules.insert(
            rule_id,
            taskboard_domain::ReminderRule {
                id: rule_id,
                task: other,
                kind: taskboard_domain::ReminderKind::DueOffset(
                    taskboard_domain::ReminderOffset::at_due(),
                ),
                insistence: taskboard_domain::Insistence::Normal,
                created_at: now,
                updated_at: now,
                by: None,
            },
        );

        let here = task_menu_subject(&state, Some(RowSubject::Task(tracked)));
        assert!(here.tracked_here);
        assert!(!here.tracking_elsewhere);
        assert!(
            !here.has_reminder_rules,
            "a rule for another task is not this task's rule"
        );

        let elsewhere = task_menu_subject(&state, Some(RowSubject::Task(other)));
        assert!(!elsewhere.tracked_here);
        assert!(elsewhere.tracking_elsewhere);
        assert!(elsewhere.has_reminder_rules, "the rule's own task sees it");
    }

    /// The running-timer lens is per habit: another habit's open
    /// entry never lights this habit's row; only the habit's own
    /// open entry does (a closed own entry is not a running timer).
    #[test]
    fn habit_rows_running_timer_keys_on_the_own_habit() {
        let now = Utc::now();
        let board_raw = 0x900_u128;
        let h1_raw = 0x1001_u128;
        let h2_raw = 0x1002_u128;
        let mut state = AppState::default();
        state.habits.habits.insert(
            taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(h1_raw)),
            habit_for_rows(h1_raw, board_raw, 0),
        );
        state.habits.habits.insert(
            taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(h2_raw)),
            habit_for_rows(h2_raw, board_raw, 1),
        );
        let day = taskboard_domain::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("utc offset"),
        };
        let entry = |raw: u128, habit_raw: u128, end: Option<DateTime<Utc>>| {
            taskboard_domain::habit_time::HabitTimeEntry {
                id: taskboard_domain::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(raw)),
                habit: taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(habit_raw)),
                habit_title: "habit".to_owned(),
                start: now - TimeDelta::minutes(10),
                end,
                created_at: now - TimeDelta::minutes(10),
                updated_at: now,
                by: None,
                start_stamp: None,
                end_stamp: None,
            }
        };
        // h2 runs (open entry); h1's only entry is closed.
        state.habits.time_log.insert(
            taskboard_domain::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(0x2001)),
            entry(0x2001, h2_raw, None),
        );
        state.habits.time_log.insert(
            taskboard_domain::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(0x2002)),
            entry(0x2002, h1_raw, Some(now - TimeDelta::minutes(1))),
        );

        let rows = habit_rows(
            &state,
            taskboard_domain::BoardId::from(uuid::Uuid::from_u128(board_raw)),
            now,
            day,
        );
        let by_habit: std::collections::BTreeMap<_, _> = rows
            .iter()
            .map(|row| (row.habit, (row.running_here, row.count)))
            .collect();
        let h1 = taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(h1_raw));
        let h2 = taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(h2_raw));
        assert_eq!(
            by_habit[&h1],
            (false, 0),
            "a closed entry never runs the timer; a foreign open entry is not this habit's"
        );
        assert!(by_habit[&h2].0, "the own open entry runs the timer");
    }

    /// The month history's week windows are the ISO Mondays that fall
    /// *inside* the visible month: the pre-month Monday of a
    /// non-Monday-starting month drops, the next month's Monday (the
    /// month ceiling) is never stepped into, and a Monday-starting
    /// month keeps its day-1 window.
    #[test]
    fn habit_history_month_week_windows_stay_inside_the_month() {
        let day = taskboard_domain::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("utc offset"),
        };
        let now = Utc.with_ymd_and_hms(2026, 7, 1, 12, 0, 0).unwrap();
        let weekly_habit = |raw: u128| {
            let mut h = habit_for_rows(raw, 0x900, 0);
            h.target = taskboard_domain::HabitTarget::PerWeek(
                taskboard_domain::NonZeroCount::new(3).expect("3 is non-zero"),
            );
            h
        };
        let counts = std::collections::BTreeMap::new();
        let posture = std::collections::BTreeMap::new();

        // May 2026 starts on a Friday: the Apr 27 week (before the
        // month) drops, and June 1 — the month ceiling — is never
        // stepped into.
        let may = habit_history_month(
            &weekly_habit(0x3001),
            &counts,
            &posture,
            chrono::NaiveDate::from_ymd_opt(2026, 5, 15).expect("may date"),
            now,
            day,
        );
        let may_starts: Vec<_> = may.cells.iter().map(|cell| cell.window).collect();
        assert_eq!(
            may_starts,
            vec![
                chrono::NaiveDate::from_ymd_opt(2026, 5, 4).expect("mon"),
                chrono::NaiveDate::from_ymd_opt(2026, 5, 11).expect("mon"),
                chrono::NaiveDate::from_ymd_opt(2026, 5, 18).expect("mon"),
                chrono::NaiveDate::from_ymd_opt(2026, 5, 25).expect("mon"),
            ],
            "the pre-month Monday drops; June 1 (the ceiling) is never included"
        );

        // June 2026 starts on a Monday: day 1 is itself a window.
        let june = habit_history_month(
            &weekly_habit(0x3002),
            &counts,
            &posture,
            chrono::NaiveDate::from_ymd_opt(2026, 6, 15).expect("june date"),
            now,
            day,
        );
        assert_eq!(
            june.cells[0].window,
            chrono::NaiveDate::from_ymd_opt(2026, 6, 1).expect("june 1"),
            "a month starting on Monday opens with its own day-1 window"
        );
    }

    #[test]
    fn tracking_chip_unions_open_task_and_habit_entries() {
        // #1379 (Batch 2a ruling 11a): tracking_chip compares newest open
        // entries across both task and habit families.
        let now = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        let task = TaskId::from_uuid(uuid::Uuid::from_u128(101));
        let habit = taskboard_domain::HabitId::from(uuid::Uuid::from_u128(202));
        let h_id = taskboard_domain::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(303));
        let t_id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::from_u128(404));

        // Habit-only open -> shows habit title snapshot, tracking_open_task is None.
        let mut state = AppState::default();
        state.habits.time_log.insert(
            h_id,
            taskboard_domain::habit_time::HabitTimeEntry {
                id: h_id,
                habit,
                habit_title: "Daily Stretch".to_owned(),
                start: now - TimeDelta::minutes(10),
                end: None,
                created_at: now - TimeDelta::minutes(10),
                updated_at: now - TimeDelta::minutes(10),
                by: None,
                start_stamp: None,
                end_stamp: None,
            },
        );
        assert_eq!(
            tracking_chip(&state),
            Some(TrackingChip {
                subject: RowSubject::Habit(habit),
                title: "Daily Stretch".to_owned(),
                start: now - TimeDelta::minutes(10),
            })
        );
        assert_eq!(tracking_open_task(&state), None);

        // Newer task open -> task wins.
        state.tracking.entries.insert(
            t_id,
            taskboard_domain::TimeEntry {
                id: t_id,
                task,
                task_title: "Write report".to_owned(),
                start: now - TimeDelta::minutes(2),
                end: None,
                created_at: now - TimeDelta::minutes(2),
                updated_at: now - TimeDelta::minutes(2),
                kind: taskboard_domain::tracking::TimeEntryKind::Work,
                by: None,
                start_stamp: None,
                end_stamp: None,
            },
        );
        assert_eq!(
            tracking_chip(&state),
            Some(TrackingChip {
                subject: RowSubject::Task(task),
                title: "Write report".to_owned(),
                start: now - TimeDelta::minutes(2),
            })
        );
        assert_eq!(tracking_open_task(&state), Some(task));

        // Newer habit open -> habit wins.
        let newer_habit_entry =
            taskboard_domain::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(505));
        state.habits.time_log.insert(
            newer_habit_entry,
            taskboard_domain::habit_time::HabitTimeEntry {
                id: newer_habit_entry,
                habit,
                habit_title: "Evening Walk".to_owned(),
                start: now - TimeDelta::minutes(1),
                end: None,
                created_at: now - TimeDelta::minutes(1),
                updated_at: now - TimeDelta::minutes(1),
                by: None,
                start_stamp: None,
                end_stamp: None,
            },
        );
        assert_eq!(
            tracking_chip(&state),
            Some(TrackingChip {
                subject: RowSubject::Habit(habit),
                title: "Evening Walk".to_owned(),
                start: now - TimeDelta::minutes(1),
            })
        );
        assert_eq!(tracking_open_task(&state), None);
    }

    #[test]
    fn tracking_chip_resolves_an_identical_rank_to_the_task_entry() {
        // The chip's newest-open duel is STRICT: the habit family wins
        // only on a strictly greater `(start, id)` rank — an identical
        // rank lands on the task entry (the else leg), keeping the
        // fold total and deterministic across the families.
        let now = Utc.with_ymd_and_hms(2026, 10, 28, 10, 0, 0).unwrap();
        let start = now - TimeDelta::minutes(5);
        let task = TaskId::from_uuid(uuid::Uuid::from_u128(101));
        let habit = taskboard_domain::HabitId::from(uuid::Uuid::from_u128(202));
        let shared_raw = 404_u128;
        let t_id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::from_u128(shared_raw));
        let h_id = taskboard_domain::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(shared_raw));
        let mut state = AppState::default();
        state.habits.time_log.insert(
            h_id,
            taskboard_domain::habit_time::HabitTimeEntry {
                id: h_id,
                habit,
                habit_title: "Daily Stretch".to_owned(),
                start,
                end: None,
                created_at: start,
                updated_at: start,
                by: None,
                start_stamp: None,
                end_stamp: None,
            },
        );
        state.tracking.entries.insert(
            t_id,
            taskboard_domain::TimeEntry {
                id: t_id,
                task,
                task_title: "Write report".to_owned(),
                start,
                end: None,
                created_at: start,
                updated_at: start,
                kind: taskboard_domain::tracking::TimeEntryKind::Work,
                by: None,
                start_stamp: None,
                end_stamp: None,
            },
        );
        assert_eq!(
            tracking_chip(&state),
            Some(TrackingChip {
                subject: RowSubject::Task(task),
                title: "Write report".to_owned(),
                start,
            }),
            "an identical (start, id) rank is the task entry's win"
        );
    }

    #[test]
    fn label_surface_contrast_low_flags_below_three_to_one() {
        let dark_surface = "262a35";
        assert!(
            label_surface_contrast_low("2a2e39", dark_surface),
            "near-surface dark colour must trigger low-contrast warning on dark theme"
        );
        assert!(
            label_surface_contrast_low("#262a35", dark_surface),
            "exact surface colour with leading # must trigger low-contrast warning"
        );
        assert!(
            !label_surface_contrast_low("31cc7c", dark_surface),
            "high-contrast green must not trigger low-contrast warning on dark theme"
        );
        assert!(
            !label_surface_contrast_low("not-hex", dark_surface),
            "invalid hex must not trigger low-contrast warning"
        );
        assert!(
            !label_surface_contrast_low("31cc7c", "zzzzzz"),
            "an invalid 6-char surface must not trigger the warning either — the check reports false, never a parse failure"
        );

        let light_surface = "eef0f2";
        assert!(
            label_surface_contrast_low("f5f5f5", light_surface),
            "near-white colour must trigger low-contrast warning on light theme"
        );
        assert!(
            !label_surface_contrast_low("262a35", light_surface),
            "dark slate colour must not trigger low-contrast warning on light theme"
        );
    }

    #[test]
    fn walk_stage_title_is_distinct_and_non_empty_for_every_stage() {
        use crate::view_state::WalkStage;
        let day_template = &taskboard_domain::DEFAULT_TEMPLATES[0];
        let week_template = &taskboard_domain::DEFAULT_TEMPLATES[1];
        let stages = [
            WalkStage::Entry,
            WalkStage::Inbox,
            WalkStage::CarryForward,
            WalkStage::Planner,
            WalkStage::Prompts,
            WalkStage::Complete,
        ];
        let titles: Vec<String> = stages
            .into_iter()
            .map(|stage| {
                walk_stage_title(stage, taskboard_domain::ReviewCadence::Day, day_template)
            })
            .collect();
        for title in &titles {
            assert!(
                !title.is_empty(),
                "every walk stage carries a display title"
            );
        }
        let unique: std::collections::BTreeSet<&str> = titles.iter().map(String::as_str).collect();
        assert_eq!(
            unique.len(),
            stages.len(),
            "every walk stage title must be distinct"
        );
        assert_eq!(
            walk_stage_title(
                WalkStage::Prompts,
                taskboard_domain::ReviewCadence::Week,
                week_template,
            ),
            week_template.name,
            "non-day prompts stage falls back to template name"
        );
    }

    #[test]
    fn review_done_day_matches_only_live_day_entry_for_latest_closed() {
        use chrono::TimeZone as _;
        let calendar = taskboard_domain::DayCalendar {
            day_start_time: chrono::NaiveTime::from_hms_opt(0, 0, 0).expect("midnight"),
            offset: chrono::FixedOffset::east_opt(0).expect("utc"),
        };
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 12, 3, 12, 0, 0)
            .single()
            .expect("instant");
        let yesterday = chrono::NaiveDate::from_ymd_opt(2026, 12, 2).expect("date");
        let older = chrono::NaiveDate::from_ymd_opt(2026, 12, 1).expect("date");
        let mk = |id: u128,
                  cadence: taskboard_domain::ReviewCadence,
                  day: chrono::NaiveDate,
                  deleted: bool| taskboard_domain::ReflectionEntry {
            id: taskboard_domain::ReflectionId::from_uuid(uuid::Uuid::from_u128(id)),
            cadence,
            // Journaled at the fixture day's first instant: the derived
            // day label equals `day` (zero drift with the old stored
            // label; the day-distinct cases stay day-distinct).
            at: calendar.day_first_instant(day),
            text: "ok".to_owned(),
            attributes: taskboard_domain::ReflectionAttributes::default(),
            created_at: now,
            updated_at: now,
            deleted,
        };

        let mut state = taskboard_domain::ReflectionState::default();
        assert_eq!(review_done_day(&state, calendar, now), None);

        // Wrong cadence on yesterday: ignored.
        let week_row = mk(1, taskboard_domain::ReviewCadence::Week, yesterday, false);
        state.entries.insert(week_row.id, week_row);
        assert_eq!(review_done_day(&state, calendar, now), None);

        // Earlier day: ignored.
        let older_row = mk(2, taskboard_domain::ReviewCadence::Day, older, false);
        state.entries.insert(older_row.id, older_row);
        assert_eq!(review_done_day(&state, calendar, now), None);

        // Tombstoned yesterday: ignored.
        let deleted_row = mk(3, taskboard_domain::ReviewCadence::Day, yesterday, true);
        state.entries.insert(deleted_row.id, deleted_row);
        assert_eq!(review_done_day(&state, calendar, now), None);

        // Live Day entry for yesterday: matches.
        let live_row = mk(4, taskboard_domain::ReviewCadence::Day, yesterday, false);
        state.entries.insert(live_row.id, live_row);
        assert_eq!(review_done_day(&state, calendar, now), Some(yesterday));
        assert_ne!(review_done_title(), "");
        assert!(review_done_body(yesterday).contains(&review_day_phrase(yesterday)));
    }

    #[test]
    fn the_configured_alarm_snooze_routes_the_typed_postpone() {
        let row = AlarmRow {
            alarm: Some(AdhocAlarmId::from_uuid(uuid::Uuid::now_v7())),
            task: None,
            reminder: ReminderRef::Default(TaskId::from_uuid(uuid::Uuid::now_v7())),
            occurrence: Utc
                .with_ymd_and_hms(2030, 4, 1, 10, 0, 0)
                .single()
                .expect("t"),
            title: "tea".to_owned(),
        };
        // The configured form (#1698): the postpone rides the argument,
        // the other verbs stay byte-identical shapes.
        let configured = chrono::TimeDelta::try_minutes(15).unwrap();
        match alarm_command_with_snooze(&row, AlarmVerb::Snooze, configured) {
            Some(taskboard_domain::StateCommand::SnoozeReminder { postpone, .. }) => {
                assert_eq!(postpone, configured);
            }
            other => panic!("the snooze verb routes SnoozeReminder, got {other:?}"),
        }
        // The default spelling delegates at the constant — the two
        // constructors agree when the setting equals the default.
        assert_eq!(
            alarm_command(&row, AlarmVerb::Snooze),
            alarm_command_with_snooze(&row, AlarmVerb::Snooze, ALARM_WINDOW_SNOOZE)
        );
        match alarm_command_with_snooze(&row, AlarmVerb::Dismiss, configured) {
            Some(taskboard_domain::StateCommand::DismissReminder { .. }) => {}
            other => panic!("the dismiss verb is unchanged, got {other:?}"),
        }
        match alarm_command_with_snooze(&row, AlarmVerb::Cancel, configured) {
            Some(taskboard_domain::StateCommand::CancelAdhocAlarm { .. }) => {}
            other => panic!("the cancel verb is unchanged, got {other:?}"),
        }
    }

    /// The #1698 phrase helpers: structural presence and distinction
    /// only (text-producing, class a — exact label words are never
    /// asserted per AGENTS §5).
    #[test]
    fn the_ladder_phrase_helpers_produce_non_empty_distinct_labels() {
        // 1500 (25 h) rides along: a span of whole hours that is NOT
        // whole days must speak its own hour bucket — day-bucketing it
        // would collide with 1440's label (the coarsest EXACT unit law).
        let snooze_samples = [1_u32, 30, 45, 60, 90, 120, 1440, 1500, 2880, 4320];
        let snooze_labels: std::collections::BTreeSet<String> = snooze_samples
            .iter()
            .map(|&mins| {
                let label = snooze_span_phrase(mins);
                assert!(!label.is_empty(), "{mins} produces a non-empty label");
                label
            })
            .collect();
        assert_eq!(
            snooze_labels.len(),
            snooze_samples.len(),
            "distinct minute, hour, and day spans render distinct labels"
        );

        let preset_samples = [1_u32, 5, 10, 25, 60, 90, 120];
        let preset_labels: std::collections::BTreeSet<String> = preset_samples
            .iter()
            .map(|&mins| {
                let label = timer_preset_phrase(mins);
                assert!(!label.is_empty(), "{mins} produces a non-empty preset");
                label
            })
            .collect();
        assert_eq!(
            preset_labels.len(),
            preset_samples.len(),
            "distinct minute and hour presets render distinct labels"
        );
    }

    #[test]
    fn rating_draft_value_maps_valid_ratings_and_treats_other_inputs_as_unrated() {
        for n in 1..=5 {
            assert_eq!(rating_draft_value(&n.to_string()), n);
        }
        for invalid in ["", "0", "6", "9", "-1", "abc", " 3 "] {
            assert_eq!(rating_draft_value(invalid), 0);
        }
    }
}

#[cfg(test)]
mod target_board_options_tests {
    use super::*;
    use taskboard_domain::Board;

    /// The picker tests' board shape: raw uuid ints order canonically,
    /// so `live_boards` order is the raw order. Shared with the habit
    /// edit projection's tests (the sibling mod imports it — one
    /// fixture mint, the Sonar new-code dedupe).
    pub(super) fn board(raw: u128, title: &str, archived: bool, deleted: bool) -> Board {
        let epoch = chrono::DateTime::UNIX_EPOCH;
        Board {
            id: BoardId::from_uuid(uuid::Uuid::from_u128(raw)),
            remote: None,
            title: title.to_owned(),
            color: taskboard_domain::Color::new(""),
            archived,
            deleted,
            clocks: taskboard_domain::BoardClocks {
                title: epoch,
                color: epoch,
                archived: epoch,
                deleted: epoch,
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        }
    }

    #[test]
    fn target_board_options_includes_inbox_and_excludes_archived_or_deleted() {
        let mut state = AppState::default();
        let live_a = board(1, "Alpha", false, false);
        let live_b = board(2, "Beta", false, false);
        let archived = board(3, "Archived", true, false);
        let deleted = board(4, "Deleted", false, true);
        let id_a = live_a.id;
        let id_b = live_b.id;
        let id_arch = archived.id;
        for b in [live_b, live_a, archived, deleted] {
            state.boards.insert(b.id, b);
        }

        let (opts, idx, _) = target_board_options(&state, None, true);
        assert_eq!(idx, 0);
        let ids: Vec<Option<BoardId>> = opts.iter().map(|o| o.board).collect();
        assert_eq!(ids, vec![None, Some(id_a), Some(id_b)]);
        assert!(opts[0].selected);
        assert!(!opts[1].selected);

        let (opts_b, pos_b, _) = target_board_options(&state, Some(id_b), true);
        assert_eq!(pos_b, 2);
        assert!(opts_b[2].selected);

        // Archived board falls back to Inbox (index 0).
        let (opts_fallback, fallback_index, _) = target_board_options(&state, Some(id_arch), true);
        assert_eq!(fallback_index, 0);
        assert!(opts_fallback[0].selected);
    }

    #[test]
    fn target_board_options_without_inbox_defaults_to_first_live_board_and_handles_empty() {
        let empty = AppState::default();
        let (opts_empty, idx_empty, label_empty) = target_board_options(&empty, None, false);
        assert_eq!(opts_empty, Vec::new());
        assert_eq!(idx_empty, 0);
        assert_eq!(label_empty, "");

        let mut state = AppState::default();
        let live_a = board(1, "Alpha", false, false);
        let live_b = board(2, "Beta", false, false);
        let id_a = live_a.id;
        let id_b = live_b.id;
        state.boards.insert(id_b, live_b);
        state.boards.insert(id_a, live_a);

        let (opts, idx, _) = target_board_options(&state, None, false);
        assert_eq!(idx, 0);
        assert_eq!(opts.len(), 2);
        assert_eq!(opts[0].board, Some(id_a));
        assert!(opts[0].selected);

        let (opts_b, pos_b, _) = target_board_options(&state, Some(id_b), false);
        assert_eq!(pos_b, 1);
        assert_eq!(opts_b[1].board, Some(id_b));
        assert!(opts_b[1].selected);
    }
}

#[cfg(test)]
mod habit_edit_board_projection_tests {
    use super::target_board_options_tests::board;
    use super::*;
    use taskboard_domain::Board;

    fn seeded(boards: &[Board]) -> AppState {
        let mut state = AppState::default();
        for b in boards {
            state.boards.insert(b.id, b.clone());
        }
        state
    }

    /// R-4's typed half: the option list carries exactly the live ids
    /// in `live_boards` order — archived and deleted boards are never
    /// offered (the engine-refusal-vs-hide decision's test half; the
    /// save gate's reconciliation, not a visible dead row, owns a
    /// board dying mid-edit).
    #[test]
    fn habit_edit_board_projection_lists_live_boards_only() {
        let live_a = board(1, "Alpha", false, false);
        let live_b = board(2, "Beta", false, false);
        let archived = board(3, "Archived", true, false);
        let deleted = board(4, "Deleted", false, true);
        let state = seeded(&[live_b, live_a, archived, deleted]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(1));

        let p = habit_edit_board_projection(&state, Some(current), None);
        let ids: Vec<Option<BoardId>> = p.options.iter().map(|o| o.board).collect();
        assert_eq!(
            ids,
            vec![
                Some(current),
                Some(BoardId::from_uuid(uuid::Uuid::from_u128(2)))
            ],
            "live_boards order; the archived and deleted rows are absent"
        );
        assert_eq!(p.selected, Some(0), "the live current board selects");
        assert!(p.options[0].selected);
        assert!(!p.options[1].selected);
        assert!(p.picker_offered);
        // The label as DATA: the fixture board's own title field (the
        // deterministic mapping; journeys never assert it).
        assert_eq!(p.label, "Alpha");
    }

    /// A staged live pick wins the selection over the habit's current
    /// board and names the field (W-3a's staged-pick law).
    #[test]
    fn habit_edit_board_projection_selects_the_staged_pick() {
        let a = board(1, "Alpha", false, false);
        let b = board(2, "Beta", false, false);
        let state = seeded(&[a, b]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(1));
        let staged = BoardId::from_uuid(uuid::Uuid::from_u128(2));

        let p = habit_edit_board_projection(&state, Some(current), Some(staged));
        assert_eq!(p.selected, Some(1));
        assert!(p.options[1].selected);
        assert!(!p.options[0].selected);
        assert_eq!(p.label, "Beta", "the staged pick's title names the field");
    }

    /// Without a staged pick the live current board selects (the
    /// editor-opens-showing-the-habit-as-it-is law).
    #[test]
    fn habit_edit_board_projection_selects_the_live_current_board() {
        let a = board(1, "Alpha", false, false);
        let b = board(2, "Beta", false, false);
        let state = seeded(&[a, b]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(1));

        let p = habit_edit_board_projection(&state, Some(current), None);
        assert_eq!(p.selected, Some(0));
        assert!(p.options[0].selected);
        assert_eq!(p.label, "Alpha");
    }

    /// US-3/S2's exact posture: the current board is archived on a
    /// multi-board desktop — the live two offer, NO row is selected
    /// (an index-0 fallback here would highlight a wrong board), and
    /// the field still names the archived board (read from state
    /// including archived rows, R-4).
    #[test]
    fn habit_edit_board_projection_labels_archived_current_without_selection() {
        let a = board(1, "Alpha", false, false);
        let b = board(2, "Beta", false, false);
        let archived_current = board(3, "Archived", true, false);
        let state = seeded(&[a, b, archived_current]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(3));

        let p = habit_edit_board_projection(&state, Some(current), None);
        assert_eq!(p.options.len(), 2, "the live two only");
        assert_eq!(p.selected, None, "no live option matches — no row selected");
        assert!(p.options.iter().all(|o| !o.selected));
        assert_eq!(
            p.label, "Archived",
            "the archived current board names the field (data)"
        );
        assert!(p.picker_offered);
    }

    /// US-3/S1's posture half: one live board offers no dropdown —
    /// the adapter ANDs its kiosk bit in; the pure projection's half
    /// is the live-count gate.
    #[test]
    fn habit_edit_board_projection_single_board_never_offers_the_picker() {
        let a = board(1, "Alpha", false, false);
        let state = seeded(&[a]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(1));

        let p = habit_edit_board_projection(&state, Some(current), None);
        assert!(!p.picker_offered);
        assert_eq!(p.options.len(), 1);
        assert_eq!(p.selected, Some(0));
        assert_eq!(p.label, "Alpha");
    }

    /// The deleted-current edge: no staged pick and the current id
    /// absent from state — no selection, no invented name (the label
    /// is the typed empty string).
    #[test]
    fn habit_edit_board_projection_missing_current_board_renders_empty_label() {
        let a = board(1, "Alpha", false, false);
        let b = board(2, "Beta", false, false);
        let state = seeded(&[a, b]);
        let missing = BoardId::from_uuid(uuid::Uuid::from_u128(9));

        let p = habit_edit_board_projection(&state, Some(missing), None);
        assert_eq!(p.selected, None);
        assert_eq!(p.label, "");
        assert_eq!(
            p.current_board_status,
            CurrentBoardStatus::Missing,
            "the absent id's typed posture — no suffix attaches to the empty label"
        );
    }

    /// The projection's stale-pick half: a staged board archived
    /// since staging yields NO selection — the dead pick never
    /// renders as selected, and the label falls back to the current
    /// board's name (the draft reset half is the adapter's, journeyed
    /// in `us1_s5`).
    #[test]
    fn habit_edit_board_projection_stale_staged_pick_renders_unselected() {
        let a = board(1, "Alpha", false, false);
        let b_archived = board(2, "Beta", true, false);
        let state = seeded(&[a, b_archived]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(1));
        let staged = BoardId::from_uuid(uuid::Uuid::from_u128(2));

        let p = habit_edit_board_projection(&state, Some(current), Some(staged));
        assert_eq!(
            p.selected, None,
            "the dead staged pick selects nothing — no current-board fallback while staged"
        );
        assert!(p.options.iter().all(|o| !o.selected));
        assert_eq!(p.options.len(), 1, "only the live current board offers");
        assert_eq!(
            p.label, "Alpha",
            "the label re-derives to the current board"
        );
    }

    /// `us1_s1` (W-2's fold row, Decision 26.1 #1968): the ruled offer
    /// rule's rescue arm — an archived current board and exactly ONE
    /// live alternative offers the picker (the old
    /// `options.len() > 1` law refused this exact state).
    #[test]
    fn us1_s1_picker_offered_for_single_live_alternative() {
        let live = board(1, "Alpha", false, false);
        let archived_current = board(3, "Home renos", true, false);
        let state = seeded(&[live, archived_current]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(3));

        let p = habit_edit_board_projection(&state, Some(current), None);
        assert!(
            p.picker_offered,
            "one live board the habit is not in offers the move"
        );
        assert_eq!(p.options.len(), 1);
        assert_eq!(p.selected, None);
    }

    /// `us1_s2` (W-3, R-2): the rescue posture's open list — exactly
    /// the live alternative(s) in canonical order; the archived
    /// current board and any other dead row are never options.
    #[test]
    fn us1_s2_open_list_active_boards_only() {
        let live = board(1, "Alpha", false, false);
        let other_archived = board(2, "Beta", true, false);
        let archived_current = board(3, "Home renos", true, false);
        let state = seeded(&[live, other_archived, archived_current]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(3));

        let p = habit_edit_board_projection(&state, Some(current), None);
        let ids: Vec<Option<BoardId>> = p.options.iter().map(|o| o.board).collect();
        assert_eq!(
            ids,
            vec![Some(BoardId::from_uuid(uuid::Uuid::from_u128(1)))],
            "only the live board lists; the archived rows (current included) do not"
        );
        assert!(p.picker_offered);
        assert_eq!(p.selected, None, "no live option matches — no row selected");
    }

    /// `us1_s1` (W-7, R-1): the ruling's own boundary — a habit on the
    /// sole ACTIVE board is in every active board, so none is an
    /// alternative: the picker stays hidden (the read-only row; dead
    /// boards are not alternatives either).
    #[test]
    fn us1_s1_hides_picker_when_no_alternative_exists() {
        let only = board(1, "Alpha", false, false);
        let archived_other = board(2, "Beta", true, false);
        let state = seeded(&[only, archived_other]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(1));

        let p = habit_edit_board_projection(&state, Some(current), None);
        assert!(
            !p.picker_offered,
            "the sole active board is the habit's own — no alternative, no picker"
        );
        assert_eq!(p.selected, Some(0));
        assert_eq!(
            p.current_board_status,
            CurrentBoardStatus::Live,
            "a live current board carries no status suffix"
        );
    }

    /// `us2_s1` (W-5): the archived-current closed field — the label
    /// stays the board title as DATA and the typed flag rides the
    /// projection; the row composes the " (archived)" status suffix
    /// from it (never asserted by text).
    #[test]
    fn us2_s1_archived_current_board_flag() {
        let live = board(1, "Alpha", false, false);
        let archived_current = board(3, "Home renos", true, false);
        let state = seeded(&[live, archived_current]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(3));

        let p = habit_edit_board_projection(&state, Some(current), None);
        assert_eq!(
            p.current_board_status,
            CurrentBoardStatus::Archived,
            "the archived current board carries the archived status"
        );
        assert_eq!(p.label, "Home renos", "the label stays the title (data)");
    }

    /// `us2_s2` (W-6): the live-current twin — bare title data, no
    /// status flag (the existing pins' ruled twin).
    #[test]
    fn us2_s2_live_current_board_no_flag() {
        let a = board(1, "Alpha", false, false);
        let b = board(2, "Beta", false, false);
        let state = seeded(&[a, b]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(1));

        let p = habit_edit_board_projection(&state, Some(current), None);
        assert_eq!(p.current_board_status, CurrentBoardStatus::Live);
        assert_eq!(p.label, "Alpha");
        assert_eq!(p.selected, Some(0));
    }

    /// The composition gate: a staged LIVE pick names the field, so
    /// the archived-current flag clears — the suffix never attaches to
    /// a live staged board's title.
    #[test]
    fn habit_edit_board_projection_staged_live_pick_clears_the_archived_flag() {
        let live_b = board(2, "Beta", false, false);
        let archived_current = board(3, "Home renos", true, false);
        let state = seeded(&[live_b, archived_current]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(3));
        let staged = BoardId::from_uuid(uuid::Uuid::from_u128(2));

        let p = habit_edit_board_projection(&state, Some(current), Some(staged));
        assert_eq!(p.selected, Some(0), "the staged live pick selects");
        assert_eq!(p.label, "Beta", "the staged pick names the field");
        assert_eq!(
            p.current_board_status,
            CurrentBoardStatus::Live,
            "no status suffix on a live staged pick"
        );
    }

    /// `us2_s1` (W-5 family, Decision 49, #2026): the DELETED-current
    /// closed field — the tombstone names itself as DATA and the typed
    /// status is `Deleted`; the row composes the " (deleted)" suffix
    /// from it (never asserted by text). Replaces the retired
    /// `..._currently_pins_bare_title` tolerance: the ruled copy is no
    /// longer bare.
    #[test]
    fn us2_s1_deleted_current_board_status() {
        let live = board(1, "Alpha", false, false);
        let deleted_current = board(3, "Gone", false, true);
        let state = seeded(&[live, deleted_current]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(3));

        let p = habit_edit_board_projection(&state, Some(current), None);
        assert!(p.picker_offered, "the live board is an alternative");
        assert_eq!(
            p.current_board_status,
            CurrentBoardStatus::Deleted,
            "the deleted current board carries the deleted status"
        );
        assert_eq!(
            p.label, "Gone",
            "the label stays the tombstone's title (data)"
        );
        assert_eq!(p.selected, None);
    }

    /// Decision 49's precedence arm: `DeleteBoard` tombstones by clone
    /// and keeps the `archived` bit, so an archived-then-deleted board
    /// carries both — the DELETED status wins (the board is deleted,
    /// not merely archived; the old bool composed " (archived)" here).
    #[test]
    fn us2_s1_deleted_status_precedence_over_archived() {
        let live = board(1, "Alpha", false, false);
        let deleted_archived_current = board(3, "Gone", true, true);
        let state = seeded(&[live, deleted_archived_current]);
        let current = BoardId::from_uuid(uuid::Uuid::from_u128(3));

        let p = habit_edit_board_projection(&state, Some(current), None);
        assert_eq!(
            p.current_board_status,
            CurrentBoardStatus::Deleted,
            "deleted wins over the tombstone's stale archived bit"
        );
    }
}

#[cfg(test)]
mod audio_posture_tests {
    use super::*;

    /// The golden-stability pin: the watch lane's seed is `Enabled`, so
    /// a session whose lane never publishes renders no chrome (the
    /// `DeliveryHealth` default's "no news" twin).
    #[test]
    fn the_audio_posture_default_is_enabled() {
        assert_eq!(AudioPosture::default(), AudioPosture::Enabled);
        assert!(!audio_posture_gated(AudioPosture::default()));
        assert!(audio_test_chime_enabled(AudioPosture::default()));
        assert_eq!(audio_posture_chip(AudioPosture::default(), false), None);
    }

    /// The chip fold's every posture × surface cell: the healthy
    /// default and the muted-contract gating hide the chip; the
    /// sink-choice gating and the degrade show it on desktop and never
    /// on kiosk (R-3). Structural `Option` edges only — the sentences
    /// are never asserted (AGENTS §5).
    #[test]
    fn the_audio_chip_fold_hides_healthy_and_kiosk_gated() {
        let cells = [
            (AudioPosture::Enabled, false, None),
            (AudioPosture::Enabled, true, None),
            (
                AudioPosture::Gated {
                    reason: AudioGateReason::Frontend,
                },
                false,
                None,
            ),
            (
                AudioPosture::Gated {
                    reason: AudioGateReason::Frontend,
                },
                true,
                None,
            ),
            (
                AudioPosture::Gated {
                    reason: AudioGateReason::SinkChoice,
                },
                false,
                Some(AUDIO_CHIP_GATED_TEXT.to_owned()),
            ),
            (
                AudioPosture::Gated {
                    reason: AudioGateReason::SinkChoice,
                },
                true,
                None,
            ),
            (
                AudioPosture::Degraded,
                false,
                Some(AUDIO_CHIP_DEGRADED_TEXT.to_owned()),
            ),
            (AudioPosture::Degraded, true, None),
        ];
        for (posture, kiosk, expected) in cells {
            assert_eq!(
                audio_posture_chip(posture, kiosk),
                expected,
                "chip cell posture={posture:?} kiosk={kiosk}"
            );
        }
    }

    /// The Settings caption fold: visible iff not `Enabled` (the
    /// degraded and both gated reasons explain themselves; the healthy
    /// default is silent chrome).
    #[test]
    fn the_settings_caption_follows_the_posture() {
        assert!(!audio_posture_gated(AudioPosture::Enabled));
        assert!(audio_posture_gated(AudioPosture::Degraded));
        assert!(audio_posture_gated(AudioPosture::Gated {
            reason: AudioGateReason::Frontend
        }));
        assert!(audio_posture_gated(AudioPosture::Gated {
            reason: AudioGateReason::SinkChoice
        }));
    }

    /// The healthy default is silent chrome (the module law above): the
    /// Enabled posture renders NO note — any caption under Enabled
    /// would fabricate a warning the posture does not carry. Presence
    /// and absence only; the sentences are never asserted (AGENTS §5).
    #[test]
    fn the_enabled_posture_renders_no_caption_note() {
        assert!(
            audio_posture_note(AudioPosture::Enabled).is_empty(),
            "the Enabled posture renders no note (the ruled silence)"
        );
    }

    /// The Test chime button's enabled gate: `Enabled`/`Degraded` play
    /// (degraded is the retry trigger), `Gated` has nothing to test.
    #[test]
    fn the_test_chime_gate_follows_the_posture() {
        assert!(audio_test_chime_enabled(AudioPosture::Enabled));
        assert!(audio_test_chime_enabled(AudioPosture::Degraded));
        assert!(!audio_test_chime_enabled(AudioPosture::Gated {
            reason: AudioGateReason::Frontend
        }));
        assert!(!audio_test_chime_enabled(AudioPosture::Gated {
            reason: AudioGateReason::SinkChoice
        }));
    }
}

#[cfg(test)]
mod board_delete_redo_caption_tests {
    use super::*;

    /// The #1659 wire law: the armed redo strip's caption BINDS the
    /// armed subject's title — a redo armed while viewing a different
    /// board names the board it will delete, so two different titles
    /// render two different captions (input sensitivity only; the
    /// wording is never asserted, AGENTS §5).
    #[test]
    fn the_redo_caption_binds_the_armed_boards_title() {
        let facts = board_delete_recovery_facts();
        let alpha = board_delete_redo_caption(&facts, "alpha");
        let beta = board_delete_redo_caption(&facts, "beta");
        assert!(!alpha.is_empty() && !beta.is_empty());
        assert_ne!(
            alpha, beta,
            "the caption names the armed board — distinct titles, distinct captions"
        );
        // The facts fold rides the base caption verbatim: the redo
        // caption is the base with the subject bound in, not a new
        // phrase table.
        assert_eq!(
            board_delete_redo_caption(&facts, "alpha"),
            alpha,
            "the caption is deterministic in its inputs"
        );
    }
}

#[cfg(test)]
mod pause_start_gate_tests {
    use super::pause_start_draft_legal;

    /// The gate's decision table (the time-storage round's C4-3 plus
    /// the engine's D-e5 unchanged-start exception — the
    /// `validate_pause` law's picker-side mirror): today and the
    /// future stage freely, a past date is legal only as the stored
    /// span's own from-date (the aged-start extension), and any other
    /// past date backdates and refuses.
    #[test]
    fn the_start_gate_keeps_the_unchanged_aged_start_legal() {
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 16).expect("valid date");
        let aged = today - chrono::Duration::days(3);
        let other_past = today - chrono::Duration::days(9);
        let future = today + chrono::Duration::days(7);
        // An empty field plans today (the ruled default — always legal).
        assert!(pause_start_draft_legal(None, None, today));
        // Today and the future stage freely (no stored span needed).
        assert!(pause_start_draft_legal(Some(today), None, today));
        assert!(pause_start_draft_legal(Some(future), None, today));
        // The aged-start extension: a past date equal to the stored
        // span's from-date is the engine's own legal edit.
        assert!(pause_start_draft_legal(Some(aged), Some(aged), today));
        // A different past date backdates — refused with or without a
        // stored span.
        assert!(!pause_start_draft_legal(
            Some(other_past),
            Some(aged),
            today
        ));
        assert!(!pause_start_draft_legal(Some(other_past), None, today));
        // A past date on a span-less row: nothing makes it legal.
        assert!(!pause_start_draft_legal(Some(aged), None, today));
    }
}

#[cfg(test)]
mod pause_through_gate_tests {
    use super::pause_through_draft_legal;

    /// The through gate's decision table (#1973 — the habit twin's
    /// US-2/S2 posture, mirrored onto the series picker): today and
    /// the future are legal, any past through-date refuses. The
    /// strictness is unconditional — the predicate takes no stored
    /// span argument, so a stored span's presence or absence cannot
    /// legalize a past through-date (the aged-start divergence is the
    /// documented deliberate posture, not a hole).
    #[test]
    fn the_through_gate_refuses_any_past_date() {
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 20).expect("valid date");
        let past = today - chrono::Duration::days(1);
        let future = today + chrono::Duration::days(9);
        // Equality is legal: a through-date of today still covers
        // today (the engine gets a positive span on both sides).
        assert!(pause_through_draft_legal(today, today));
        // The future stages freely.
        assert!(pause_through_draft_legal(future, today));
        // Any past date refuses — yesterday, with no exceptions.
        assert!(!pause_through_draft_legal(past, today));
    }
}
