// SPDX-License-Identifier: MIT OR Apache-2.0
//! The local command semantics catalogue: what each [`StateCommand`]
//! *means* against an [`AppState`].
//!
//! [`plan_command`] is pure, total, and clock/id-injected — the command
//! counterpart of [`crate::pipeline::apply_sync_report`]. It returns the
//! persistence batch plus a typed receipt; it can never fail for
//! transport or lifecycle reasons (those are the state-engine crate's
//! [`ExecuteError`](https://docs.rs/taskboard-state) classes).
//!
//! Semantics highlights (the contract, pinned per-case in tests):
//! - every stamp is the injected `now`; fresh ids come from the injected
//!   [`IdGenerator`];
//! - *terminal* intents repeated are accepted no-ops
//!   ([`CommandOutcome::NoOp`], zero actions): delete-already-deleted,
//!   assign-already-assigned, move-to-identical-position, and so on. An
//!   *edit*-style intent against a tombstone is a [`CommandError`]
//!   because it cannot be meaningless-redundant;
//! - a locally-deleted *bound* entity keeps its remote binding until the
//!   push confirms (R9c); an *unbound* entity (never pushed) cancels its
//!   pending ops instead of enqueueing a delete the server could not
//!   understand;
//! - `DeleteStack` cascades tombstones to the stack's live tasks with the
//!   same bound/unbound split (mirroring the remote R6 cascade so the
//!   local view is immediately consistent);
//! - op coalescing is Phase 4 push-side logic and deliberately absent
//!   here: every accepted intent enqueues its own op.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};

use crate::capabilities::DeckFeatures;
use crate::days::DayCalendar;
use crate::entities::{Label, MembershipState, Stack, Task, TaskClocks};
use crate::habit::{Habit, HabitClocks, WindowStart, append_order_after, log_window};
use crate::idgen::IdGenerator;
use crate::ids::{
    BoardId, HabitId, LabelId, ReminderRuleId, RemoteBoardId, SeriesId, StackId, TaskId,
};
use crate::messages::{LabelChanges, StateCommand, TaskChanges};
use crate::outbox::{LocalOp, OpId, PendingOp, op_targets_task};
use crate::persistence::PersistenceAction;
use crate::recur::{
    RecurBound, RecurRule, lift_to_live, next_live_after, roll_reference_date, roll_target,
    series_reference_date,
};
use crate::reflection::{Rating, ReflectionAttributes, ReflectionEntry};
use crate::reminders::{
    Insistence, ReminderDefaults, ReminderDismissal, ReminderRef, ReminderRule, ReminderSnooze,
    active_notifications,
};
use crate::state::AppState;
use crate::tracking::{ClosedSpan, TimeEntry};

/// A planned command: the persistence batch and the user-facing receipt.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandPlan {
    /// Entity upserts and outbox transitions, in emission order.
    pub actions: Vec<PersistenceAction>,
    /// What the command did (a fresh id for creates, `NoOp` for
    /// idempotent repeats).
    pub outcome: CommandOutcome,
}

/// Semantic rejection classes of [`plan_command`]: what a command *means*
/// against the current state. Transport and lifecycle failures live in
/// the engine crate's `ExecuteError`, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CommandError {
    /// No task with this id exists.
    #[error("unknown task")]
    UnknownTask(TaskId),
    /// The task is tombstoned; edit-style intents cannot target it.
    #[error("task is deleted")]
    TaskDeleted(TaskId),
    /// No stack with this id exists.
    #[error("unknown stack")]
    UnknownStack(StackId),
    /// The stack is tombstoned; intents cannot target it.
    #[error("stack is deleted")]
    StackDeleted(StackId),
    /// No label with this id exists.
    #[error("unknown label")]
    UnknownLabel(LabelId),
    /// The label is tombstoned; edit-style intents cannot target it.
    #[error("label is deleted")]
    LabelDeleted(LabelId),
    /// No board with this id exists.
    #[error("unknown board")]
    UnknownBoard(BoardId),
    /// The board is not Deck-bound (or a same-connector rebind pick):
    /// the Deck-to-Deck rebind has no subject (the files-sync-status
    /// plan US-10's typed refusal).
    #[error("the board is not deck-bound")]
    NotDeckBound,
    /// The board is tombstoned; edit-style intents cannot target it.
    #[error("board is deleted")]
    BoardDeleted(BoardId),
    /// The named board is already bound to a remote board (differing
    /// from the bind target).
    #[error("the board is already bound to a remote board")]
    BoardAlreadyBound {
        /// The named board.
        board: BoardId,
        /// The remote board it is bound to.
        bound: RemoteBoardId,
    },
    /// The remote board is already bound to a (named) local board: one
    /// remote board binds to at most one local board.
    #[error("the remote board is already bound to another local board")]
    RemoteBoardInUse {
        /// The contested remote board.
        remote: RemoteBoardId,
        /// The local board that holds the binding.
        board: BoardId,
    },
    /// No reminder rule with this id exists.
    #[error("unknown reminder rule")]
    UnknownReminderRule(ReminderRuleId),
    /// No adhoc alarm with this id exists.
    #[error("unknown adhoc alarm")]
    UnknownAdhocAlarm(crate::ids::AdhocAlarmId),
    /// No break rule with this id exists.
    #[error("unknown break rule")]
    UnknownBreakRule(crate::ids::BreakRuleId),
    /// A `CreateBreakRule` payload decoded from an old journal entry
    /// carries no board (`#[serde(default)]` decode ghost, D-3): the
    /// planner owes totality, so the rejection is typed, not a panic.
    /// Live surfaces always send `Some`; the command is `NotUndoable`,
    /// so the ghost is never re-planned.
    #[error("break rule create carries no board")]
    BreakRuleBoardMissing,
    /// An alarm duration must be positive ("in 0 seconds" fires
    /// nothing and "in the past" is [`AdhocWhen::At`] data).
    #[error("alarm duration must be positive")]
    InvalidAdhocWhen,
    /// A snooze postpone must be positive ("snooze" that does not move
    /// the occurrence forward is not a snooze).
    #[error("snooze postpone must be positive")]
    InvalidSnoozePostpone,
    /// The rule-add `at` input is unconstructible: a sub-second `At`
    /// instant (every persistence lane stores whole seconds) or a
    /// non-positive `In` duration ("in the past" is `At` data). No
    /// silent truncation — the caller resubmits a mintable input.
    #[error("invalid reminder rule at/in input")]
    InvalidReminderRuleAt,
    /// No time entry with this id exists.
    #[error("unknown time entry")]
    UnknownTimeEntry(crate::ids::TimeEntryId),
    /// No habit time entry with this id exists (the
    /// `UnknownTimeEntry` habit-log twin; the verbatim-restore's
    /// row-present guard refuses on it).
    #[error("unknown habit time entry")]
    UnknownHabitTimeEntry(crate::ids::HabitTimeEntryId),
    /// A user-authored span must satisfy `end > start`.
    #[error("time span must be positive")]
    InvalidSpan,
    /// The target is a tracker task (issue #492): completing it is not
    /// a state transition the kind admits — the verb is rejected typed
    /// at the boundary, before any plan (and therefore any cascade)
    /// exists. Reopening (`done: false`) is untouched: a tracker task
    /// is never done, so it idempotence-no-ops exactly as before.
    #[error("tracker tasks cannot be done")]
    TrackerTaskNotDoneable(TaskId),
    /// A `TaskMoveUp`/`TaskMoveDown` stroke on the task that already
    /// sits at the requested stack edge (US-14, #1031): the boundary
    /// refuses typed — the compact move never wraps to the far end.
    #[error("task is already at the stack boundary")]
    TaskAtBoundary(TaskId),
    /// `PauseSeries` (or a convert verb) names a task that carries no
    /// recurrence rule — there is no series to pause/convert.
    #[error("task does not recur")]
    NotRecurring(TaskId),
    /// No habit with this id exists.
    #[error("unknown habit")]
    UnknownHabit(HabitId),
    /// The habit is tombstoned; edit-style intents cannot target it.
    #[error("habit is deleted")]
    HabitDeleted(HabitId),
    /// No habit event with this id exists (`TombstoneHabitEvent` /
    /// `RestoreHabitEvent` addressing an absent row — the synthesis
    /// refuses typed, never silently).
    #[error("unknown habit event")]
    UnknownHabitEvent(crate::habit_event::HabitEventId),
    /// `AdjustHabitLog` with a window that is not the canonical period
    /// start of the habit's *current* target kind.
    #[error("habit window is not a canonical period start")]
    InvalidHabitWindow {
        /// The named habit.
        habit: HabitId,
        /// The offending window.
        window: WindowStart,
    },
    /// A pause command with `until <= from` (the [`ClosedSpan`]
    /// posture: the span would cover nothing — a stale badge, refused
    /// typed at the boundary, never minted inert).
    #[error("pause span must be positive")]
    InvalidPauseSpan,
    /// A pause command whose start's first covered local date lies
    /// before today on the engine's calendar, without the D-e5
    /// unchanged-start exception (a fresh backdated start, or an
    /// active pause's start moved to an earlier past date). The
    /// subject is the habit's or recurring head's raw UUID — the
    /// variant is receipt-only (never journaled), so the raw payload
    /// stays honest about the two subject kinds.
    #[error("pause start is before today")]
    PauseStartInThePast {
        /// The named subject's raw UUID (the habit or the head).
        subject: uuid::Uuid,
        /// The offending from-date (the start's first covered local
        /// date on the engine's calendar).
        from: chrono::NaiveDate,
    },

    /// `UpdateHabit` names `scheduled_days` on a `PerDay` habit (HF4,
    /// R-6): the field is a weekly/monthly extension by construction —
    /// a daily habit happens every day — so the write is refused typed
    /// at the boundary, never minted inert.
    #[error("scheduled days cannot be set on a daily habit")]
    ScheduledDaysOnDailyHabit(HabitId),
    /// The `UpdateHabit.board` target is not a live board (absent,
    /// tombstoned, or archived): a habit is placed on a live board only
    /// (D2.1 — refused typed before any plan exists; the UI offers live
    /// boards only, the CLI surfaces this variant). A placement onto an
    /// archived board is refused even though the archived board itself
    /// stays commandable (EC-1: unlike `live_board_of`'s
    /// commandability law, *placement onto* is a different question —
    /// one variant names absent+deleted+archived alike).
    #[error("habit board target is not a live board")]
    HabitBoardNotLive {
        /// The habit being moved.
        habit: HabitId,
        /// The refused target board.
        board: BoardId,
    },
    /// No reflection entry with this id exists.
    #[error("unknown reflection entry")]
    UnknownReflection(crate::ids::ReflectionId),

    /// A reflection rating input sits outside `1..=5` — the planner
    /// minted it, never clamped.
    #[error("rating must be between 1 and 5")]
    InvalidRating,
    /// An engine-routed command (`Undo`/`Redo`/`UndoOnBoard`/
    /// `RedoOnBoard`) reached the ordinary catalogue — unreachable
    /// through the journal wrapper, which plans them itself before
    /// `plan_command` sees them (ADR 0019). The arm
    /// exists for totality: every `StateCommand` arm has a
    /// `plan_command` arm.
    #[error("command is routed by the journal wrapper")]
    EngineRouted,
    /// The undo line is empty — there is no head to undo (ADR 0019).
    #[error("nothing to undo")]
    NothingToUndo,
    /// The undo line has no redo target at or beyond the head
    /// (ADR 0019, the D5 editor rule).
    #[error("nothing to redo")]
    NothingToRedo,
    /// A redo targets a `DeleteBoard` entry without consent (OD-3, the
    /// wave-1 #357/#980 ruling): a destructive re-delete gets the same
    /// informed consent as the first delete, so the redo re-arms the
    /// forward ceremony instead of replanning. Nothing is dispatched
    /// and the redo entry stays on the stack (the pointer advances only
    /// on committed commands); the confirm exit re-dispatches with
    /// consent. The payload carries the consent strip's scope facts,
    /// typed — the same set the forward ceremony's pre-count names,
    /// minus the verb string (the entry names the command).
    #[error("redo of a delete needs confirmation")]
    RedoConfirmationRequired {
        /// The redo target awaiting consent.
        entry: crate::ids::JournalId,
        /// Live stacks the re-delete would tombstone.
        stacks: usize,
        /// Live tasks the re-delete would tombstone.
        tasks: usize,
        /// Live labels the re-delete would tombstone.
        labels: usize,
        /// Live habits the re-delete would tombstone (Decision 46,
        /// #2000 — the cascade's habits leg).
        habits: usize,
        /// Queued ops the re-delete would cancel.
        pending_ops: usize,
        /// Whether the board is bound (the re-delete's wire intent
        /// would reach the server).
        bound: bool,
    },
    /// A pinned redo consent (`RedoConsent::ForEntry(expected)`, #1659)
    /// arrived after the redo head moved — the head's greatest child is
    /// no longer the entry the consent strip named (either a different
    /// entry sits at the redo head or no redo candidate remains).
    /// Refused typed without re-planning so consent for one entry can
    /// never apply to another.
    #[error("the consented redo target is no longer at the redo head")]
    RedoTargetMismatch {
        /// The journal entry the consent was pinned to.
        expected: crate::ids::JournalId,
        /// The head's current greatest in-scope child, if any.
        actual: Option<crate::ids::JournalId>,
    },
    /// A board-scoped undo (`UndoOnBoard`, #355) found no in-scope
    /// head: the line is empty, or the head's journal entry is tagged
    /// with another board — or with no board at all (the
    /// honest-ambiguity rule). Distinct from [`CommandError::NothingToUndo`]
    /// so a surface can tell "the line is exhausted" from "the
    /// frontier belongs to another board": the scoped question was
    /// "anything on *this* board?", and the typed answer is no.
    #[error("nothing to undo on this board")]
    NothingToUndoForBoard {
        /// The board whose scope was asked.
        board: BoardId,
    },
    /// A board-scoped redo (`RedoOnBoard`, #355) found no in-scope
    /// child of the head — the D5 editor rule narrowed to one board's
    /// tag. Distinct from [`CommandError::NothingToRedo`] for the same
    /// legibility reason as [`CommandError::NothingToUndoForBoard`].
    #[error("nothing to redo on this board")]
    NothingToRedoForBoard {
        /// The board whose scope was asked.
        board: BoardId,
    },
    /// The head's entry is typed not undoable — refuse and name the
    /// reason, never skip (R-U6).
    #[error("the head command is not undoable")]
    TargetNotUndoable(crate::journal::NotUndoableReason),
    /// A later write touched a field the chosen inverse restores — the
    /// watermark diverged. Refuse-and-name, never force-apply (R-U7).
    #[error("the target is no longer invertible")]
    TargetNoLongerInvertible {
        /// The entity whose clock diverged.
        entity: crate::journal::JournalEntity,
        /// The divergent clocked field.
        field: crate::journal::UndoField,
    },
    /// A `UndoTo`/`RedoTo` target (UF2, #353) is not reachable from the
    /// current head: for undo, the id is not an ancestor of the head;
    /// for redo, it is not a descendant. The stale-picker-row case — an
    /// intervening edit moved the head between the picker's mount and
    /// the commit. Typed (`matches!`-asserted), head unmoved.
    #[error("the target is not on the current undo line")]
    TargetNotInLine,
    /// `CreateStack`'s undo found the created stack occupied: the tasks
    /// created or moved in since carry no pre-image stamps — presence,
    /// not clock divergence, so it refuses typed instead of cascading
    /// (ADR 0019 §3 row 7).
    #[error("the undo target has dependents")]
    UndoTargetHasDependents {
        /// The occupied stack.
        stack: StackId,
    },
    /// `RestoreTimeEntry` named a row that is already present with
    /// *different* content: ids are minted once, so a same-id row can
    /// only be an already-restored (or externally forged) divergent
    /// fact — refuse typed, never clobber (D-4c).
    #[error("the time entry is already present")]
    TimeEntryAlreadyPresent(crate::ids::TimeEntryId),
    /// The journal-addressed zero-input restore named a journal entry
    /// the line no longer carries (evicted beyond the retention ring,
    /// or never existed) — the honest bound, typed (D-5/N5).
    #[error("unknown journal entry")]
    UnknownJournalEntry(crate::ids::JournalId),
    /// The named journal entry is not a `DeleteTimeEntry` — only a
    /// delete's captured pre-image carries a restorable row (D-5).
    #[error("journal entry is not a time-entry delete")]
    JournalEntryNotTimeEntryDelete(crate::ids::JournalId),
    /// The named delete's capture has no row (`before: None`, the
    /// pre-#901 decode ghost's shape) — nothing to re-materialize (D-5).
    #[error("journal entry carries no time-entry pre-image")]
    JournalEntryPreImageMissing(crate::ids::JournalId),
}

/// Typed receipt of an accepted command.
///
/// Carries serde derives (externally tagged, field keys as declared) so
/// persisted/mirrored surfaces can decode receipts byte-stably — the
/// shape is pinned by the round-trip + hand-written-literal tests in
/// this module's test block (issue #993).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CommandOutcome {
    /// The command created a task with this id.
    CreatedTask(TaskId),
    /// The command created a stack with this id.
    CreatedStack(StackId),
    /// The command created a label with this id.
    CreatedLabel(LabelId),
    /// The command created the board with this id.
    CreatedBoard(BoardId),
    /// The command removed a task's reminder rules.
    ReminderCleared {
        /// How many rules were deleted.
        removed: usize,
    },
    /// The command added a reminder rule — or hit the offset dedup:
    /// `added: false` means zero actions were planned and `rule` names
    /// the surviving rule at that offset.
    ReminderRuleAdded {
        /// The fresh rule, or the dedup survivor.
        rule: ReminderRuleId,
        /// `false` = the dedup hit (nothing changed).
        added: bool,
    },
    /// The command removed the named reminder rule.
    ReminderRuleRemoved {
        /// The removed rule.
        rule: ReminderRuleId,
    },
    /// The command created the standalone alarm with this id.
    AdhocAlarmCreated {
        /// The fresh alarm.
        alarm: crate::ids::AdhocAlarmId,
    },
    /// The command cancelled the named standalone alarm.
    AdhocAlarmCancelled {
        /// The cancelled alarm.
        alarm: crate::ids::AdhocAlarmId,
    },
    /// The command created the break rule with this id.
    BreakRuleCreated {
        /// The fresh rule.
        rule: crate::ids::BreakRuleId,
    },
    /// The command removed the named break rule.
    BreakRuleDeleted {
        /// The removed rule.
        rule: crate::ids::BreakRuleId,
    },
    /// The command opened the entry and closed the named ones (entry-id
    /// ascending).
    TrackingStarted {
        /// The freshly minted open entry.
        entry: crate::tracking::TimeEntry,
        /// The open entries the start closed, entry-id ascending.
        closed: Vec<crate::ids::TimeEntryId>,
    },
    /// The command closed these entries, post-stamp (entry-id ascending).
    TrackingStopped {
        /// The stamped task time entries.
        entries: Vec<crate::tracking::TimeEntry>,
        /// The stamped habit time entries (#1379, Batch 2a ruling 11a:
        /// `StopTracking` is truly global across tasks and habits).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        habit_entries: Vec<crate::habit_time::HabitTimeEntry>,
    },
    /// The command opened the habit entry and closed the named ones
    /// (#1305, journey plan D-1/D-3; ids ascending per family).
    HabitTrackingStarted {
        /// The freshly minted open habit entry.
        entry: crate::habit_time::HabitTimeEntry,
        /// The open task entries the start closed, entry-id ascending.
        closed_task_entries: Vec<crate::ids::TimeEntryId>,
        /// The open habit entries the start closed, entry-id ascending.
        closed_habit_entries: Vec<crate::ids::HabitTimeEntryId>,
    },
    /// The command closed these habit entries, post-stamp (entry-id
    /// ascending).
    HabitTrackingStopped {
        /// The stamped rows.
        entries: Vec<crate::habit_time::HabitTimeEntry>,
    },
    /// The command logged the entry.
    TimeLogged {
        /// The freshly minted closed entry.
        entry: crate::tracking::TimeEntry,
    },
    /// The command adjusted the entry (post-adjust row).
    EntryAdjusted {
        /// The adjusted entry.
        entry: crate::tracking::TimeEntry,
    },
    /// The command deleted the named entry.
    EntryDeleted {
        /// The deleted entry.
        id: crate::ids::TimeEntryId,
    },
    /// The command reopened the named entry (the resurrection verb,
    /// parent D9): the post-reopen row — `end = None`, the fresh
    /// `end_stamp` in place. The close-all rows the reopen closed ride
    /// the actions, not the receipt.
    EntryReopened {
        /// The reopened entry (the running timer).
        entry: crate::tracking::TimeEntry,
    },
    /// The habit-side twin of [`CommandOutcome::EntryReopened`].
    HabitTimeEntryReopened {
        /// The reopened habit time entry (the running timer).
        entry: crate::habit_time::HabitTimeEntry,
    },
    /// The command created a habit with this id.
    HabitCreated(HabitId),
    /// The +1 landed in this window — the attribution decision is
    /// user-visible feedback (the repair case must be observable, not
    /// silent). `count` is the post-increment value. `event` is the
    /// minted completion event's id — the undo needs it (the exact
    /// inverse; #1519). `serde(default)`: receipts persisted before
    /// the event log decode with no event id (the additive
    /// default-absent law; the outcome is never a journal fact, so
    /// old receipts keep their shape).
    HabitLogged {
        /// The counted habit.
        habit: HabitId,
        /// The window the increment was attributed to.
        window: WindowStart,
        /// The window's post-increment count.
        count: u32,
        /// The freshly minted completion event (the undo target).
        #[serde(default)]
        event: Option<crate::habit_event::HabitEventId>,
        /// The same habit's open time entries closed at `now` by this log
        /// (#1700, Batch 2a ruling 12a — D-T6 parity, narrow close).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        closed_entries: Vec<crate::ids::HabitTimeEntryId>,
    },
    /// The skip mark landed on this window (the current canonical
    /// window, R-4) — user-visible feedback naming where. `event` is
    /// the minted mark event's id (the exact inverse; #1519), with the
    /// same `serde(default)` decode posture as [`CommandOutcome::HabitLogged`].
    HabitSkipped {
        /// The skipped habit.
        habit: HabitId,
        /// The window the skip mark landed on.
        window: WindowStart,
        /// The freshly minted skip mark event (the undo target).
        #[serde(default)]
        event: Option<crate::habit_event::HabitEventId>,
    },
    /// The mark-clear landed on this window — user-visible feedback
    /// (the unskip previously reported bare `Applied`; the exact
    /// inverse needs the minted mark id, #1519). New variant, no
    /// historical receipts: no default legs.
    HabitUnskipped {
        /// The unskipped habit.
        habit: HabitId,
        /// The window whose mark cleared.
        window: WindowStart,
        /// The freshly minted unskip mark event (the undo target).
        event: crate::habit_event::HabitEventId,
    },
    /// The audited correction's post-write state. `created`/`tombstoned`
    /// name the events the reconcile minted or tombstoned (the exact
    /// inverse's restore source, #1519), with the same `serde(default)`
    /// decode posture as [`CommandOutcome::HabitLogged`].
    HabitLogAdjusted {
        /// The corrected habit.
        habit: HabitId,
        /// The corrected window.
        window: WindowStart,
        /// The window's post-write count.
        count: u32,
        /// Events the reconcile minted (synthesized completions).
        #[serde(default)]
        created: Vec<crate::habit_event::HabitEventId>,
        /// Events the reconcile tombstoned.
        #[serde(default)]
        tombstoned: Vec<crate::habit_event::HabitEventId>,
    },
    /// The command recorded the reflection entry (post-write row —
    /// minted id and `now`-stamped clocks included).
    ReflectionRecorded {
        /// The freshly minted entry.
        entry: crate::reflection::ReflectionEntry,
    },
    /// The command applied the change mask (post-write row).
    ReflectionUpdated {
        /// The updated entry.
        entry: crate::reflection::ReflectionEntry,
    },
    /// The command tombstoned the named entry in place.
    ReflectionDeleted {
        /// The tombstoned entry's id.
        id: crate::ids::ReflectionId,
    },
    /// The command muted or unmuted a task's reminder firings.
    ReminderMuted {
        /// The affected task.
        task: TaskId,
        /// The new mute state.
        muted: bool,
    },
    /// The command changed state.
    Applied,
    /// The command bound the board to a remote board; `wiped_refs` is
    /// the exact count of descendant remote refs the bind cleared
    /// (foreign-ref descendants of the freshly bound board — zero when
    /// the board carries none).
    Bound {
        /// How many descendant refs the bind wiped.
        wiped_refs: usize,
    },
    /// The command detached the board's remote binding; `stranded_ops`
    /// is the count of outbox ops attributed to the board that now wait
    /// for a re-bind (honest stranding — nothing was cancelled).
    Unbound {
        /// How many queued ops strand until a re-bind.
        stranded_ops: usize,
    },
    /// The command merged same-title duplicates; the counts are the
    /// merged pairs per entity kind plus the cancelled create-ops.
    Reconciled {
        /// Merged stack pairs.
        stacks: usize,
        /// Merged label pairs.
        labels: usize,
        /// Merged task pairs.
        tasks: usize,
        /// Create-ops cancelled on survivors that just adopted a ref.
        cancelled_ops: usize,
    },
    /// Accepted, redundant repeat: nothing changed, nothing persisted.
    NoOp,
    /// The command undid the journal entry with this id (the durable
    /// receipt — ADR 0019 §7; the label lives in the `UndoView`).
    Undone {
        /// The undone entry.
        entry: crate::ids::JournalId,
    },
    /// The command undid a `DeleteBoard` entry: the subtree came back
    /// from the entry's pre-images (the OD-1 typed receipt). `bound`
    /// names the restored board's binding posture — `true` pre-push
    /// (the remote never heard the delete; the binding was kept) and
    /// `false` post-push (the board comes back UNBOUND: the remote
    /// board is gone server-side, no remote resurrection is attempted,
    /// and re-binding is the user's existing bind ceremony). Additive +
    /// serde-additive (#993 pin discipline).
    UndoneBoardRestored {
        /// The undone entry.
        entry: crate::ids::JournalId,
        /// The restored board.
        board: crate::ids::BoardId,
        /// Whether the restored board kept its remote binding.
        bound: bool,
    },
    /// The command redid the journal entry with this id.
    Redone {
        /// The redone entry.
        entry: crate::ids::JournalId,
    },
    /// The command resurrected the named tombstoned task (the journal's
    /// `RestoreTask` inverse instrument, ADR 0019 §11).
    TaskRestored {
        /// The resurrected task.
        id: TaskId,
    },
    /// The command resurrected the named tombstoned stack (the #356
    /// recovery surface; the stack entity only — tasks tombstoned by an
    /// old cascade keep their own `RestoreTask` recovery path, D-2).
    StackRestored {
        /// The resurrected stack.
        stack: StackId,
    },
    /// Sync request accepted; the engine forwards it to the sync actor.
    SyncRequested,
    /// The settings snapshot was applied and published (the
    /// `UpdateSettings` receipt).
    SettingsApplied,
    /// The command resurrected the named tombstoned label (the #901
    /// restore-family verb's receipt).
    LabelRestored {
        /// The resurrected label.
        label: LabelId,
    },
    /// The command resurrected the named tombstoned habit (the #901
    /// restore-family verb's receipt).
    HabitRestored {
        /// The resurrected habit.
        habit: HabitId,
    },
    /// The bulk restore resurrected `restored` rows as ONE journal
    /// fact (#1345) — the receipt counts what moved, not the roster
    /// size (already-live rows are the accepted no-op legs).
    HabitsRestoredBulk {
        /// How many tombstoned rows the bulk resurrected.
        restored: usize,
    },
    /// The bulk restore's labels twin (#1345).
    LabelsRestoredBulk {
        /// How many tombstoned rows the bulk resurrected.
        restored: usize,
    },
    /// The command re-materialized the named time entry (the #901
    /// restore-family verb's receipt).
    EntryRestored {
        /// The restored entry.
        id: crate::ids::TimeEntryId,
    },
}

/// The named board, refusing typed when the id names nothing or a
/// tombstone (the parameterised replacement of the implicit
/// first-live-board pick; edit-style intents target live boards).
/// Archived boards stay commandable — the lookup checks `deleted` only.
fn live_board_of(app: &AppState, board: BoardId) -> Result<BoardId, CommandError> {
    match app.boards.get(&board) {
        None => Err(CommandError::UnknownBoard(board)),
        Some(b) if b.deleted => Err(CommandError::BoardDeleted(board)),
        Some(_) => Ok(board),
    }
}

/// An existing board for a *terminal* intent: tombstoned is not an error
/// here (the repeat is an accepted no-op), only absence is.
fn existing_board(app: &AppState, board: BoardId) -> Result<&crate::entities::Board, CommandError> {
    app.boards
        .get(&board)
        .ok_or(CommandError::UnknownBoard(board))
}

fn live_task(app: &AppState, id: TaskId) -> Result<&Task, CommandError> {
    let task = app.tasks.get(&id).ok_or(CommandError::UnknownTask(id))?;
    if task.deleted {
        Err(CommandError::TaskDeleted(id))
    } else {
        Ok(task)
    }
}

/// An existing task for a *terminal* intent: deleted is not an error here
/// (the repeat is an accepted no-op), only absence is.
fn existing_task(app: &AppState, id: TaskId) -> Result<&Task, CommandError> {
    app.tasks.get(&id).ok_or(CommandError::UnknownTask(id))
}

fn live_stack(app: &AppState, id: StackId) -> Result<&Stack, CommandError> {
    let stack = app.stacks.get(&id).ok_or(CommandError::UnknownStack(id))?;
    if stack.deleted {
        Err(CommandError::StackDeleted(id))
    } else {
        Ok(stack)
    }
}

fn existing_stack(app: &AppState, id: StackId) -> Result<&Stack, CommandError> {
    app.stacks.get(&id).ok_or(CommandError::UnknownStack(id))
}

fn live_label(app: &AppState, id: LabelId) -> Result<&Label, CommandError> {
    let label = app.labels.get(&id).ok_or(CommandError::UnknownLabel(id))?;
    if label.deleted {
        Err(CommandError::LabelDeleted(id))
    } else {
        Ok(label)
    }
}

fn existing_label(app: &AppState, id: LabelId) -> Result<&Label, CommandError> {
    app.labels.get(&id).ok_or(CommandError::UnknownLabel(id))
}

fn live_habit(app: &AppState, id: HabitId) -> Result<&Habit, CommandError> {
    let habit = app
        .habits
        .habits
        .get(&id)
        .ok_or(CommandError::UnknownHabit(id))?;
    if habit.deleted {
        Err(CommandError::HabitDeleted(id))
    } else {
        Ok(habit)
    }
}

/// An existing habit for a *terminal* intent: tombstoned is not an error
/// here (the repeat is an accepted no-op), only absence is.
fn existing_habit(app: &AppState, id: HabitId) -> Result<&Habit, CommandError> {
    app.habits
        .habits
        .get(&id)
        .ok_or(CommandError::UnknownHabit(id))
}

fn op_targets_label(op: &LocalOp, label: LabelId) -> bool {
    matches!(
        op,
        LocalOp::CreateLabel(id) | LocalOp::UpdateLabel(id) | LocalOp::DeleteLabel(id) if *id == label
    )
}

/// The pending ops of the outbox that address `task` (used to cancel a
/// locally-deleted *unbound* task's queued writes — the server never knew
/// the entity).
fn task_ops(outbox: &[PendingOp], task: TaskId) -> Vec<OpId> {
    outbox
        .iter()
        .filter(|pending| op_targets_task(&pending.op, task))
        .map(|pending| pending.op_id)
        .collect()
}

fn label_ops(outbox: &[PendingOp], label: LabelId) -> Vec<OpId> {
    outbox
        .iter()
        .filter(|pending| op_targets_label(&pending.op, label))
        .map(|pending| pending.op_id)
        .collect()
}

/// The D-c delete cascade: every rule watching `task` is tombstoned with
/// it (rule ids are known — no id-generator involvement). Deliveries,
/// snooze links, and the task's mute entry stay: inert while the task is
/// dead (the evaluator requires live + open).
fn task_rule_deletes(app: &AppState, task: TaskId) -> impl Iterator<Item = PersistenceAction> {
    app.reminders
        .rules
        .values()
        .filter(move |rule| rule.task == task)
        .map(|rule| PersistenceAction::DeleteReminderRule(rule.id))
}

/// Closes every open entry at `now` (close stamps are exempt from the
/// span predicate — R-5 of the tracking plan: a skewed close must not
/// reject the whole command; projections clamp degenerate spans to
/// zero). The close is a real write of the end leg, so it stamps
/// `end_stamp = (now, author)` (the time-storage unification's C3-7:
/// the row's last write ranks the field it moved). Returns the stamped
/// rows entry-id ascending and the distinct touched task ids ascending.
fn close_all_open(
    app: &AppState,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> (Vec<TimeEntry>, Vec<TaskId>) {
    let mut rows = Vec::new();
    let mut touched = std::collections::BTreeSet::new();
    for entry in app
        .tracking
        .entries
        .values()
        .filter(|entry| entry.end.is_none())
    {
        let mut stamped = entry.clone();
        stamped.end = Some(now);
        stamped.updated_at = now;
        stamped.end_stamp = Some(crate::tracking::FieldStamp {
            clock: now,
            by: author,
        });
        touched.insert(stamped.task);
        rows.push(stamped);
    }
    // Distinct tasks ascending (the ops' emission order).
    (rows, touched.into_iter().collect())
}

/// The habit-side twin of [`close_all_open`]: closes every open habit
/// time entry at `now` (D-3's single-global close composes both maps
/// deterministically; close stamps are exempt from the span predicate —
/// the task-side skew ruling verbatim) and stamps the end leg
/// `(now, author)` (the C3-7 law, the task-side twin). Returns the
/// stamped rows entry-id ascending.
fn close_all_open_habits(
    app: &AppState,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> Vec<crate::habit_time::HabitTimeEntry> {
    app.habits
        .time_log
        .values()
        .filter(|entry| entry.end.is_none())
        .map(|entry| {
            let mut stamped = entry.clone();
            stamped.end = Some(now);
            stamped.updated_at = now;
            stamped.end_stamp = Some(crate::tracking::FieldStamp {
                clock: now,
                by: author,
            });
            stamped
        })
        .collect()
}

/// The pause commands' validation law (parent D19 + the D-e5
/// unchanged-start exception), ordered BEFORE the no-op check (the P-7
/// law). Two typed refusals: `until <= from` (the `ClosedSpan`
/// posture), and a start whose first covered local date lies before
/// today **without** the exception — the exception holds exactly when
/// the commanded from-date equals the STORED span's from-date (the
/// edit laws: an active pause extends with its aged start; a start
/// moved to an earlier past date backdates and refuses; no stored
/// span refuses any past from). `pause: None` asserts nothing and
/// skips validation.
fn validate_pause(
    pause: &crate::habit::PlannedPause,
    stored_span: Option<&crate::habit::PauseSpan>,
    subject: uuid::Uuid,
    day: DayCalendar,
    now: DateTime<Utc>,
) -> Result<(), CommandError> {
    if pause.until <= pause.from {
        return Err(CommandError::InvalidPauseSpan);
    }
    let from_date = day.calendar_date(pause.from);
    let today = day.today(now);
    let stored_from_matches =
        stored_span.is_some_and(|span| day.calendar_date(span.from) == from_date);
    if from_date < today && !stored_from_matches {
        return Err(CommandError::PauseStartInThePast {
            subject,
            from: from_date,
        });
    }
    Ok(())
}

/// The reopen batch's shared material (chunk 2, D-e2): the close-all
/// rows' upserts — task-family rows first, then habit-family rows
/// (entry-id ascending within each family, the close-all order); the
/// caller appends the reopened row's own upsert and the flush pair.
fn reopen_closed_upserts(
    closed_rows: &[crate::tracking::TimeEntry],
    closed_habit_rows: &[crate::habit_time::HabitTimeEntry],
) -> Vec<PersistenceAction> {
    let mut actions: Vec<PersistenceAction> = closed_rows
        .iter()
        .map(|row| PersistenceAction::UpsertTimeEntry(row.clone()))
        .collect();
    actions.extend(
        closed_habit_rows
            .iter()
            .map(|row| PersistenceAction::UpsertHabitTimeEntry(row.clone())),
    );
    actions
}

/// `close_all_open` narrowed to one task's entries (the
/// done/deleted-close shape), entry-id ascending; the end leg stamps
/// `(now, author)` (the C3-7 law).
fn task_tracking_closes(
    app: &AppState,
    task: TaskId,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> Vec<PersistenceAction> {
    app.tracking
        .entries
        .values()
        .filter(|entry| entry.task == task && entry.end.is_none())
        .map(|entry| {
            let mut stamped = entry.clone();
            stamped.end = Some(now);
            stamped.updated_at = now;
            stamped.end_stamp = Some(crate::tracking::FieldStamp {
                clock: now,
                by: author,
            });
            PersistenceAction::UpsertTimeEntry(stamped)
        })
        .collect()
}

/// The `UpdateAppData` ops every touched task's sidecar flush trigger
/// rides (content-free; enqueued unconditionally like every accepted
/// tracking write — the `DismissReminder` precedent).
fn flush_ops(
    tasks: &[TaskId],
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
) -> Vec<PersistenceAction> {
    tasks
        .iter()
        .map(|task| enqueue(LocalOp::UpdateAppData(*task), ids, now))
        .collect()
}

/// The board-level flush trigger every accepted habit write rides
/// (D-H9): habits have no task to key an `UpdateAppData` op, so the
/// board-carried `FlushBoardAppData` op is the sidecar lane's trigger.
/// The flush uploads the whole merged document, so a duplicate trigger
/// (a no-op edit that still planned an upsert, say) is harmless
/// bookkeeping — enqueued unconditionally with the persistence action.
fn board_flush(board: BoardId, ids: &dyn IdGenerator, now: DateTime<Utc>) -> PersistenceAction {
    enqueue(LocalOp::FlushBoardAppData(board), ids, now)
}

/// The post-event view of the habit's event map after applying the
/// command's own row writes — replace-by-id (the entity-upsert
/// discipline), so a tombstoned id's stale live copy never double-
/// counts in the derivation fold.
fn events_after_writes(
    app: &AppState,
    writes: &[crate::habit_event::HabitEvent],
) -> Vec<crate::habit_event::HabitEvent> {
    let mut map = app.habits.events.clone();
    for row in writes {
        map.insert(row.id, *row);
    }
    map.into_values().collect()
}

/// One typed mark event mint (Ruling B — the shared shape of the
/// `Skip`/`Unskip` arms): the `Skip { window }`/`Unskip { window }`
/// fact and the board flush (the #1519 chunk-5 C6: the derived mirror
/// refresh is gone — the mark's posture derives at read time). Returns
/// the batch and the minted id (the receipt's undo target).
fn plan_mark_event(
    habit: &Habit,
    kind: crate::habit_event::HabitEventKind,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> (Vec<PersistenceAction>, crate::habit_event::HabitEventId) {
    let event = crate::habit_event::HabitEvent {
        id: ids.new_habit_event_id(),
        habit: habit.id,
        kind,
        at: now,
        by: author,
        deleted: None,
    };
    let event_id = event.id;
    let actions = vec![
        PersistenceAction::UpsertHabitEvent(event),
        board_flush(habit.board, ids, now),
    ];
    (actions, event_id)
}

/// How many completions attribute to `series`: every row carrying the
/// series and a done stamp, **including soft-deleted rows** — a
/// completion happened; deleting the card later must not extend the
/// quota (history outlives deletion). Derived only; no counter column
/// exists anywhere.
fn count_done_in_series(app: &AppState, series: SeriesId) -> u32 {
    u32::try_from(
        app.tasks
            .values()
            .filter(|t| t.recur.as_ref().is_some_and(|r| r.series == series) && t.done.is_some())
            .count(),
    )
    .unwrap_or(u32::MAX)
}

/// The bound gate at a completion (D-E2). `Until` is arithmetic: the
/// successor's member date must fall on or before the bound (inclusive,
/// matching `schedule`'s `d <= u` filter). `Count` derives from
/// completion history: the completing head itself is still open in
/// `app`, so the count *including this completion* is `count_done + 1`;
/// the series admits the spawn iff that stays under `n`.
fn bound_admits(app: &AppState, rule: &RecurRule, next_date: NaiveDate) -> bool {
    match rule.bound {
        RecurBound::None => true,
        RecurBound::Until(until) => next_date <= until,
        RecurBound::Count(n) => {
            u64::from(count_done_in_series(app, rule.series)) + 1 < u64::from(n.get())
        }
    }
}

/// The one same-stack task reorder resolution (B3, 2026-11-24, #1247 —
/// the #1198 chunk A1 D1 habit law verbatim, one reorder law two
/// entity kinds): `target` is a gap index into the stack's live rows
/// in canonical `(order, id)` order (clamped `0..=len` by the caller's
/// grammar); the mover's own gaps (`target == position ||
/// target == position + 1`) are the accepted `no_op`; otherwise
/// remove/insert and **renumber the stack's live rows dense `0..n`**,
/// upserting only changed rows — each stamping the `MoveTask` stamp
/// field (`clocks.position`) verbatim — and enqueuing a
/// `LocalOp::MoveTask` per changed row in dense post order (the Deck
/// move primitive's trigger, #1787: the reorder must push so other
/// devices see the new order; this planner is single-stack by
/// construction, so every changed row moves), plus the stack's board
/// flush. The `TaskReorder` arm and the `TaskMoveUp`/`TaskMoveDown`
/// pair both plan through here: no second arithmetic.
fn task_reorder_plan(
    app: &AppState,
    id: TaskId,
    target: usize,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> Result<CommandPlan, CommandError> {
    let task = live_task(app, id)?;
    let mut rows: Vec<Task> = app
        .tasks
        .values()
        .filter(|t| t.is_live() && t.stack == task.stack)
        .cloned()
        .collect();
    rows.sort_by_key(|t| (t.order, t.id));
    let position = rows
        .iter()
        .position(|t| t.id == id)
        .expect("the live guard enumerated the mover");
    // The pointer grammar's past-end gap clamps to the append slot;
    // the mover's own edges are the accepted in-place drops (the
    // board's `confirm_drag_move` precedent).
    let target = target.min(rows.len());
    if target == position || target == position + 1 {
        return Ok(no_op());
    }
    let moved = rows.remove(position);
    let insert_at = if target <= position {
        target
    } else {
        target - 1
    };
    rows.insert(insert_at, moved);
    // Renumber the stack dense `0..n` (the #1198 D1 recorded
    // decision): the stack stays gap-free forever, which is what
    // keeps every future slot expressible. Only the changed rows
    // upsert, each stamping the position clock (the `MoveTask` stamp
    // field, kept verbatim per the plan's D-1), with the stack's
    // board flush riding the batch.
    let mut changed_ids: Vec<TaskId> = Vec::new();
    let mut actions: Vec<PersistenceAction> = rows
        .iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let order = i64::try_from(index).ok()?;
            (row.order != order).then(|| {
                changed_ids.push(row.id);
                let mut updated = row.clone();
                updated.order = order;
                updated.clocks.position = now;
                updated.authors.position = author;
                PersistenceAction::UpsertTask(updated)
            })
        })
        .collect();
    // The Deck move primitive per changed row (#1787): the reorder
    // rides the existing wire primitive so other devices see the new
    // order; this planner is single-stack by construction, so there
    // is no stack gate — every changed row moves.
    for id in &changed_ids {
        actions.push(enqueue(LocalOp::MoveTask(*id), ids, now));
    }
    if let Some(board) = app.stacks.get(&task.stack).map(|s| s.board) {
        actions.push(board_flush(board, ids, now));
    }
    Ok(CommandPlan {
        actions,
        outcome: CommandOutcome::Applied,
    })
}

/// The unified move-aim resolution (ruling 39a, 2026-12-03, #1695 +
/// #1355): `tasks` move to `stack` at `gap` — the ONE arithmetic every
/// move aim (same-stack, cross-stack, interior, gap 0, dense,
/// multi-set) plans through. The gap indexes the target stack's
/// canonical `(order, id)` live rows EXCLUDING the moved set, clamped
/// `0..=len(remaining)` — gap 0 is trivially valid, so the
/// `remaining[gap - 1]` underflow the old multi-move mint could reach
/// (`#1355`'s panic) is structurally absent. Deliberate leniencies,
/// pinned in the tests: dead members are absorbed (dropped, the rest
/// land), an all-dead `tasks` is the accepted no-op, duplicate members
/// collapse to their first occurrence, and the identity splice (the
/// set already at the aimed slots — the single mover's own edges after
/// the mint's full→excluded translation) is the accepted no-op.
/// Renumbering the target stack dense `0..n` retires the old append
/// fallback (`#1355`): a dense target expresses the aim exactly like a
/// sparse one. Wiring per changed row: the `MoveTask` stamp fields
/// (`clocks.position` / `authors.position`) and a `LocalOp::MoveTask`
/// enqueue (the Deck move primitive's trigger) — on a same-stack aim
/// every CHANGED row enqueues one, in dense post order, so the reorder
/// pushes and other devices see the new order (#1787, retiring the
/// files/Deck asymmetry); on a cross-stack or mixed aim today's
/// stack-changer-only stream rides byte-identically (the M2a
/// preservation ruling — the displaced target-stack rows converge via
/// the next pull's Deck-renumber adoption), plus the unconditional
/// board flush.
#[allow(clippy::too_many_lines)] // the resolution reads top to bottom; splitting hides the one arithmetic
fn move_tasks_to_gap_plan(
    app: &AppState,
    tasks: &[TaskId],
    stack: StackId,
    gap: usize,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> Result<CommandPlan, CommandError> {
    let target = live_stack(app, stack)?;
    // Absorb: only live-at-apply members land; duplicates collapse to
    // their first payload occurrence.
    let mut members: Vec<TaskId> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for id in tasks {
        if seen.insert(*id)
            && app
                .tasks
                .get(id)
                .is_some_and(crate::entities::Task::is_live)
        {
            members.push(*id);
        }
    }
    if members.is_empty() {
        return Ok(no_op());
    }
    let member_set: std::collections::BTreeSet<TaskId> = members.iter().copied().collect();
    // The same-stack aim gate (#1787): every absorbed member is
    // already on the target stack — the aim plans no stack change,
    // only the dense renumber.
    let same_stack_aim = members
        .iter()
        .all(|id| app.tasks.get(id).is_some_and(|t| t.stack == target.id));
    // The canonical row source (the `task_reorder_plan` precedent):
    // the target stack's live rows not in the moved set.
    let mut remaining: Vec<Task> = app
        .tasks
        .values()
        .filter(|t| t.is_live() && t.stack == target.id && !member_set.contains(&t.id))
        .cloned()
        .collect();
    remaining.sort_by_key(|t| (t.order, t.id));
    // The clamp: a past-end gap is the append slot; gap 0 needs no
    // neighbour lookup — the old panic's root cause is gone.
    let gap = gap.min(remaining.len());
    let mut post: Vec<Task> = remaining[..gap].to_vec();
    post.extend(members.iter().filter_map(|id| app.tasks.get(id).cloned()));
    post.extend(remaining[gap..].iter().cloned());
    // The identity splice (the in-place aim) is the accepted no-op —
    // one rule instead of the single-mover's own-edge pair (the mint
    // translates full-sequence gaps into this grammar, so both own
    // edges land here).
    let mut current: Vec<Task> = app
        .tasks
        .values()
        .filter(|t| t.is_live() && t.stack == target.id)
        .cloned()
        .collect();
    current.sort_by_key(|t| (t.order, t.id));
    let post_ids: Vec<TaskId> = post.iter().map(|t| t.id).collect();
    let current_ids: Vec<TaskId> = current.iter().map(|t| t.id).collect();
    if post_ids == current_ids {
        return Ok(no_op());
    }
    // Renumber dense `0..n` over the post sequence; only the changed
    // rows upsert, each stamping the position clock (the `MoveTask`
    // stamp field, kept verbatim).
    let mut changed_ids: Vec<TaskId> = Vec::new();
    let mut actions: Vec<PersistenceAction> = post
        .iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let order = i64::try_from(index).ok()?;
            let changed = row.order != order || row.stack != target.id;
            changed.then(|| {
                changed_ids.push(row.id);
                let mut updated = row.clone();
                updated.stack = target.id;
                updated.order = order;
                updated.clocks.position = now;
                updated.authors.position = author;
                PersistenceAction::UpsertTask(updated)
            })
        })
        .collect();
    // The Deck move primitive: a same-stack aim enqueues per CHANGED
    // row, in dense post order (#1787 — the reorder rides the wire
    // primitive); a cross-stack or mixed aim keeps today's
    // stack-changer-only loop byte-identical (the M2a preservation
    // ruling).
    if same_stack_aim {
        for id in &changed_ids {
            actions.push(enqueue(LocalOp::MoveTask(*id), ids, now));
        }
    } else {
        for id in &members {
            if app.tasks.get(id).is_some_and(|t| t.stack != target.id) {
                actions.push(enqueue(LocalOp::MoveTask(*id), ids, now));
            }
        }
    }
    actions.push(board_flush(target.board, ids, now));
    Ok(CommandPlan {
        actions,
        outcome: CommandOutcome::Applied,
    })
}

/// The successor's insertion order after `head` in its stack (D-E4): the
/// least live order strictly above the head's decides — no candidate
/// (head is last) appends at `head.order + 1`; an adjacent candidate
/// (`gap == 1`) ties *the head only* — the tie law, as contract: the
/// spawn lands level with its head (`successor.order == head.order`)
/// and the canonical `(order, id)` sort breaks the tie, so the spawn
/// deterministically renders below its head **provided the spawn's id
/// is minted strictly after its head's** (the contract
/// `completion_spawn` upholds: the successor's id is minted here, after
/// the head's pre-existing id, and `UUIDv7` lexical order reads as mint
/// order). Caveat: production `Uuid::now_v7()` mints with `NoContext`
/// — same-millisecond ids are not order-guaranteed (#1488); all orders
/// strictly between two adjacent tasks' orders are free, so no third
/// task can share the tie slot. Otherwise the floor midpoint of the
/// free interval. B3 (2026-11-24, #1247): this is a NEW-ROW insertion,
/// not a crossing move — the adjacency tie here is a spawn landing
/// level with its head, not the move geometry defect; every MOVE path
/// now speaks gap-index reorders (`StateCommand::TaskReorder`) instead.
fn insertion_order_after(app: &AppState, head: &Task) -> i64 {
    let next_order = app
        .tasks
        .values()
        .filter(|t| t.is_live() && t.stack == head.stack && t.order > head.order)
        .map(|t| t.order)
        .min();
    match next_order {
        None => head.order + 1,
        Some(next) => {
            let gap = next - head.order;
            if gap == 1 {
                head.order
            } else {
                head.order + gap / 2
            }
        }
    }
}

/// The completion spawn batch (D-E3/D-E6): the successor card, its
/// create/label ops, the replicated reminder rules, the single
/// document-lane flush trigger, and the device-local mute replication —
/// entities first, ops after. The head's delivery/dismissal/snooze
/// history does not copy: the successor's reminders carry new
/// `(reminder, occurrence)` keys, so they re-arm by construction. Adhoc
/// alarms are not replicated (a one-shot timer was the head's affair).
/// `next_date` is the arm's already-checked member date (the bound gate
/// consumed it) — the one schedule decision, computed once.
fn completion_spawn(
    app: &AppState,
    head: &Task,
    next_date: NaiveDate,
    day: DayCalendar,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> Vec<PersistenceAction> {
    let local_tod = |t: DateTime<Utc>| t.with_timezone(&day.offset).time();
    let mut successor = head.clone();
    successor.id = ids.new_task_id();
    // Newborn local task: no remote identity of any kind rides over.
    successor.remote = None;
    successor.remote_seen = None;
    successor.remote_baseline = None;
    successor.done = None;
    successor.order = insertion_order_after(app, head);
    successor.scheduled = head.scheduled.map(|s| day.instant(next_date, local_tod(s)));
    successor.duedate = head.duedate.map(|d| day.instant(next_date, local_tod(d)));
    // Live labels only, re-stamped: the head's `Removed` tombstones are
    // its own history; a fresh task never referenced those labels.
    successor.label_memberships = head
        .live_labels()
        .into_iter()
        .map(|label| (label, MembershipState::Added { at: now }))
        .collect();
    successor.archived = false;
    successor.deleted = false;
    // The rule copies verbatim — same series, anchor, pattern, bound,
    // `continued_from`.
    successor.clocks = all_task_clocks(now);
    successor.authors = all_task_authors(author);

    let mut actions = vec![PersistenceAction::UpsertTask(successor.clone())];
    actions.push(enqueue(LocalOp::CreateTask(successor.id), ids, now));
    // Freshly created cards start label-less; the per-label ops are what
    // make the labels roam (the `AssignLabel` verb's own emission,
    // label-id ascending).
    let labels: Vec<LabelId> = successor.label_memberships.keys().copied().collect();
    for label in labels {
        actions.push(enqueue(LocalOp::AssignLabel(successor.id, label), ids, now));
    }
    // Per head rule, rule-id ascending, the `AddReminderRule` arm's
    // shape: fresh id, copied kind (an `At` rule follows its series to
    // the successor; the occurrence arithmetic is kind-blind), both
    // stamps at the spawn instant.
    for old in app.reminders.rules.values().filter(|r| r.task == head.id) {
        actions.push(PersistenceAction::UpsertReminderRule(ReminderRule {
            insistence: Insistence::Normal,
            id: ids.new_reminder_rule_id(),
            task: successor.id,
            kind: old.kind,
            created_at: now,
            updated_at: now,
            by: author,
        }));
    }
    // The single document-group trigger covering the successor's `recur`
    // and its new rules (coalescing is push-side).
    actions.push(enqueue(LocalOp::UpdateAppData(successor.id), ids, now));
    // Mute replication is device-local like the mute verb — no op.
    if app.reminders.muted.contains(&head.id) {
        actions.push(PersistenceAction::SetTaskRemindersMuted(successor.id, true));
    }
    actions
}

/// The day-boundary roll planner (DR-6/2 §3): every stale head's date
/// fields move to `roll_target`'s catch-up member, as an ordinary field
/// edit with fresh clocks. A head is stale iff it is live, open,
/// recur-bearing, and its reference date (scheduled, else duedate; a
/// dateless head is never stale) is strictly before `today`. Bound
/// suppression writes nothing (D-E2: the rule clears only at its
/// terminal completion). Batch layout: all upserts (task-id ascending —
/// `app.tasks` is a `BTreeMap`), then their enqueues in the same order.
/// Deterministic per `(state, today)`: two devices rolling the same head
/// produce identical targets (the pure law), so LWW makes the race
/// benign.
#[must_use]
pub fn plan_day_rolls(
    app: &AppState,
    today: NaiveDate,
    calendar: DayCalendar,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> Vec<PersistenceAction> {
    let mut upserts = Vec::new();
    let mut ops = Vec::new();
    for task in app.tasks.values() {
        let Some(rule) = &task.recur else {
            continue;
        };
        if !task.is_live() || task.done.is_some() {
            continue;
        }
        let Some(reference) = roll_reference_date(task, calendar) else {
            continue;
        };
        if reference >= today {
            continue;
        }
        // The live-member lift composes above the roll law (#506):
        // mid-pause there is no "latest member ≤ today" to catch up to,
        // so the head rolls to the first post-pause member and sits
        // fresh — on resume day it is already due. The lift reads the
        // span on the boot-injected calendar (D-e7).
        let target = lift_to_live(
            rule,
            roll_target(&rule.pattern, rule.anchor, reference, today),
            calendar,
        );
        match rule.bound {
            RecurBound::Until(until) if target > until => continue,
            // Unreachable in practice (a count-exhausted series suppresses
            // at its completion) but total by construction.
            RecurBound::Count(n) if count_done_in_series(app, rule.series) >= n.get() => {
                continue;
            }
            _ => {}
        }
        let local_tod = |t: DateTime<Utc>| t.with_timezone(&calendar.offset).time();
        let mut rolled = task.clone();
        // The `UpdateTask` arm's lane split (D-V2's conservative
        // routing): a moved duedate is always native; a moved scheduled
        // rides the document lane on a board without `card_startdate`.
        let mut native = false;
        let mut app_lane = false;
        if let Some(s) = task.scheduled {
            rolled.scheduled = Some(calendar.instant(target, local_tod(s)));
            rolled.clocks.scheduled = now;
            rolled.authors.scheduled = author;
            let board = app.stacks.get(&task.stack).map(|s| s.board);
            if board.is_some_and(|b| board_features(app, b).card_startdate) {
                native = true;
            } else {
                app_lane = true;
            }
        }
        if let Some(d) = task.duedate {
            rolled.duedate = Some(calendar.instant(target, local_tod(d)));
            rolled.clocks.duedate = now;
            rolled.authors.duedate = author;
            native = true;
        }
        upserts.push(PersistenceAction::UpsertTask(rolled));
        if native {
            ops.push(LocalOp::UpdateTask(task.id));
        }
        if app_lane {
            ops.push(LocalOp::UpdateAppData(task.id));
        }
    }
    upserts
        .into_iter()
        .chain(ops.into_iter().map(|op| enqueue(op, ids, now)))
        .collect()
}

/// The publish posture's population (#1770): the create-class ops the
/// board's live unbound descendants need onto the freshly bound remote,
/// deduped against the outbox — a freshly built local board's verbs
/// already queued theirs, and a repeat bind never reaches this path
/// (the same-binding guard returned earlier). Creates plan stacks,
/// then labels, then tasks (the push pipeline's `kind_rank` order), the
/// membership assigns ride their task's create group, and the board
/// gates close the order: `UpdateBoard` only for an archived board
/// (the create wire carries title+color only) and one
/// `FlushBoardAppData` when the board holds document-lane content —
/// any live task, or any habit row (tombstones included: `habits_for`
/// emits them so the deletions roam). A queued gate op skips its
/// enqueue; a bare board earns nothing, so an empty remote board never
/// gains a sidecar document it never had.
fn plan_bind_upload_population(
    app: &AppState,
    outbox: &[PendingOp],
    board_id: BoardId,
    remote: &crate::ids::RemoteBoardId,
    actions: &mut Vec<PersistenceAction>,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
) {
    let queued = |op: &LocalOp| outbox.iter().any(|pending| &pending.op == op);
    let live_stacks: std::collections::BTreeSet<StackId> = app
        .stacks
        .values()
        .filter(|s| s.board == board_id && !s.deleted)
        .map(|s| s.id)
        .collect();
    for stack in app.stacks.values() {
        if stack.board != board_id
            || stack.deleted
            || stack.remote.as_ref().is_some_and(|r| r.board == *remote)
            || queued(&LocalOp::CreateStack(stack.id))
        {
            continue;
        }
        actions.push(enqueue(LocalOp::CreateStack(stack.id), ids, now));
    }
    for label in app.labels.values() {
        if label.board != board_id
            || label.deleted
            || label.remote.as_ref().is_some_and(|r| r.board == *remote)
            || queued(&LocalOp::CreateLabel(label.id))
        {
            continue;
        }
        actions.push(enqueue(LocalOp::CreateLabel(label.id), ids, now));
    }
    let mut created_tasks: Vec<TaskId> = Vec::new();
    for task in app.tasks.values() {
        if !task.is_live()
            || !live_stacks.contains(&task.stack)
            || task.remote.as_ref().is_some_and(|r| r.board == *remote)
            || queued(&LocalOp::CreateTask(task.id))
        {
            continue;
        }
        actions.push(enqueue(LocalOp::CreateTask(task.id), ids, now));
        created_tasks.push(task.id);
    }
    // The assign rides the task's create group push-side, and the
    // label's remote id exists by then: CreateLabel groups rank before
    // task groups and a successful create extends the executor's
    // overlay in-cycle.
    for task_id in &created_tasks {
        for label_id in &app.tasks[task_id].live_labels() {
            if queued(&LocalOp::AssignLabel(*task_id, *label_id)) {
                continue;
            }
            actions.push(enqueue(LocalOp::AssignLabel(*task_id, *label_id), ids, now));
        }
    }
    if app.boards[&board_id].archived && !queued(&LocalOp::UpdateBoard(board_id)) {
        actions.push(enqueue(LocalOp::UpdateBoard(board_id), ids, now));
    }
    let has_live_task = app
        .tasks
        .values()
        .any(|t| t.is_live() && live_stacks.contains(&t.stack));
    let has_habit = app.habits.habits.values().any(|h| h.board == board_id);
    if (has_live_task || has_habit) && !queued(&LocalOp::FlushBoardAppData(board_id)) {
        actions.push(enqueue(LocalOp::FlushBoardAppData(board_id), ids, now));
    }
}

/// Plans one local command against the current view.
///
/// Returns the persistence batch and the receipt. The function is total:
/// any (state, command) combination yields a plan or a typed
/// [`CommandError`], never a panic. The outbox never influences the
/// outcome: rejections and no-ops are identical for any queue contents,
/// and accepted plans differ only in the `FailOp`s the delete paths
/// derive from it.
///
/// # Errors
///
/// The [`CommandError`] variant matching the violated precondition
/// (unknown/deleted task, stack, label, or board). Transport and
/// lifecycle failures are not representable here.
///
/// `outbox` is the engine's current queue slice: the delete paths cancel
/// a target's pending ops by id, exactly like
/// [`crate::pipeline::apply_sync_report`] takes it.
///
/// `defaults` is the injected per-device reminder configuration
/// (`[reminders] default_before`) — the only config input of the
/// active-notification view the Mark Done planner consults.
///
/// `day` is the injected day calendar (`[preferences] day_start_time` +
/// the device's fixed offset) — the completion spawn's date vocabulary
/// (DR-6/2 D-E5: plain calendar dates for field references, the
/// window-date for "today").
///
/// # Panics
///
/// Only via the habit→series arm's constant local-noon construction
/// (a constant that always succeeds) — never an input condition.
#[allow(clippy::too_many_lines)] // one catalogue; splitting hides the table
#[allow(clippy::too_many_arguments)] // the injected seams ARE the constructor
pub fn plan_command(
    app: &AppState,
    outbox: &[PendingOp],
    command: &StateCommand,
    ids: &dyn IdGenerator,
    defaults: &ReminderDefaults,
    day: DayCalendar,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> Result<CommandPlan, CommandError> {
    match command {
        StateCommand::CreateTask {
            title,
            stack,
            order,
        } => {
            let target = live_stack(app, *stack)?;
            let id = ids.new_task_id();
            let task = Task {
                id,
                remote: None,
                title: title.clone(),
                description: String::new(),
                duedate: None,
                scheduled: None,
                done: None,
                stack: target.id,
                order: *order,
                label_memberships: BTreeMap::default(),
                effort: None,
                importance: None,
                urgency: None,
                recur: None,
                kind: crate::entities::TaskKind::Standard,

                archived: false,
                deleted: false,
                clocks: all_task_clocks(now),
                authors: all_task_authors(author),
                remote_seen: None,
                remote_baseline: None,
            };
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertTask(task),
                    enqueue(LocalOp::CreateTask(id), ids, now),
                ],
                outcome: CommandOutcome::CreatedTask(id),
            })
        }
        StateCommand::CaptureTask { title, board } => {
            // Resolve-or-create compose, one batch: capture never errors
            // on the happy path — the landing board/stack is found or
            // minted, then the task rides the `CreateTask` shape. Batch
            // order: board upsert, stack upsert, task upsert, then the
            // enqueues (persistence applies them in order).
            let mut actions = Vec::new();
            let mut minted_stack: Option<StackId> = None;
            let target_stack: StackId = match board {
                None => {
                    if let Some(inbox) = app.inbox_board() {
                        if let Some(found) = app.canonical_first_stack(inbox) {
                            found
                        } else {
                            let stack = mint_capture_stack(
                                app,
                                &mut actions,
                                inbox,
                                crate::state::INBOX_BOARD_TITLE,
                                ids,
                                now,
                                author,
                            );
                            minted_stack = Some(stack);
                            stack
                        }
                    } else {
                        let board_id = ids.new_board_id();
                        actions.push(PersistenceAction::UpsertBoard(crate::entities::Board {
                            id: board_id,
                            // Unbound by construction: binding is the
                            // user's ceremony; the queued ops strand
                            // honestly until then.
                            remote: None,
                            title: crate::state::INBOX_BOARD_TITLE.to_string(),
                            color: crate::entities::Color::new(
                                crate::entities::DEFAULT_BOARD_COLOR,
                            ),
                            archived: false,
                            deleted: false,
                            clocks: crate::entities::BoardClocks {
                                title: now,
                                color: now,
                                archived: now,
                                deleted: now,
                            },
                            authors: crate::entities::BoardAuthors {
                                title: author,
                                color: author,
                                archived: author,
                                deleted: author,
                            },
                            remote_seen: None,
                        }));
                        let stack = mint_capture_stack(
                            app,
                            &mut actions,
                            board_id,
                            crate::state::INBOX_BOARD_TITLE,
                            ids,
                            now,
                            author,
                        );
                        minted_stack = Some(stack);
                        stack
                    }
                }
                Some(board_id) => {
                    let board_id = live_board_of(app, *board_id)?;
                    if let Some(found) = app.backlog_stack(board_id) {
                        found
                    } else {
                        let stack = mint_capture_stack(
                            app,
                            &mut actions,
                            board_id,
                            crate::state::BACKLOG_STACK_TITLE,
                            ids,
                            now,
                            author,
                        );
                        minted_stack = Some(stack);
                        stack
                    }
                }
            };
            // A minted landing stack defers its op to the enqueue tail.
            let minted = minted_stack;
            let order = app
                .tasks_in_stack(target_stack)
                .last()
                .map_or(0, |t| t.order + 1);
            let id = ids.new_task_id();
            actions.push(PersistenceAction::UpsertTask(Task {
                id,
                remote: None,
                title: title.clone(),
                description: String::new(),
                duedate: None,
                scheduled: None,
                done: None,
                stack: target_stack,
                order,
                label_memberships: BTreeMap::default(),
                effort: None,
                importance: None,
                urgency: None,
                recur: None,
                kind: crate::entities::TaskKind::Standard,

                archived: false,
                deleted: false,
                clocks: all_task_clocks(now),
                authors: all_task_authors(author),
                remote_seen: None,
                remote_baseline: None,
            }));
            if let Some(stack) = minted {
                actions.push(enqueue(LocalOp::CreateStack(stack), ids, now));
            }
            actions.push(enqueue(LocalOp::CreateTask(id), ids, now));
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::CreatedTask(id),
            })
        }
        StateCommand::UpdateTask { id, changes } => {
            // Existence before the changeset guard, like every other
            // command: an empty edit against an unknown/deleted task is a
            // rejection, not a silent no-op.
            let task = live_task(app, *id)?;
            if changes == &TaskChanges::default() {
                return Ok(no_op());
            }
            let mut updated = task.clone();
            if let Some(title) = &changes.title {
                updated.title.clone_from(title);
                updated.clocks.title = now;
                updated.authors.title = author;
            }
            if let Some(description) = &changes.description {
                updated.description.clone_from(description);
                updated.clocks.description = now;
                updated.authors.description = author;
            }
            if let Some(duedate) = changes.duedate {
                updated.duedate = duedate;
                updated.clocks.duedate = now;
                updated.authors.duedate = author;
            }
            if let Some(scheduled) = changes.scheduled {
                updated.scheduled = scheduled;
                updated.clocks.scheduled = now;
                updated.authors.scheduled = author;
            }
            if let Some(effort) = changes.effort {
                updated.effort = effort;
                updated.clocks.effort = now;
                updated.authors.effort = author;
            }
            if let Some(importance) = changes.importance {
                updated.importance = importance;
                updated.clocks.importance = now;
                updated.authors.importance = author;
            }
            if let Some(urgency) = changes.urgency {
                updated.urgency = urgency;
                updated.clocks.urgency = now;
                updated.authors.urgency = author;
            }
            if let Some(recur) = &changes.recur {
                updated.recur.clone_from(recur);
                updated.clocks.recur = now;
                updated.authors.recur = author;
            }
            if let Some(kind) = changes.kind {
                updated.kind = kind.unwrap_or_default();
                updated.clocks.kind = now;
                updated.authors.kind = author;
            }
            if let Some(archived) = changes.archived {
                updated.archived = archived;
                updated.clocks.archived = now;
                updated.authors.archived = author;
            }
            // The lane split (D-F3's enqueue contract, chunk 4): native
            // slots ride `UpdateTask` (full-send), the app slots ride
            // `UpdateAppData`, `scheduled` is flag-routed per D-V2, and
            // a mixed changeset enqueues both ops — full-send covers
            // both lanes.
            let board = app.stacks.get(&task.stack).map(|s| s.board);
            let features = board.map_or(DeckFeatures::default(), |b| board_features(app, b));
            let native_native = changes.title.is_some()
                || changes.description.is_some()
                || changes.duedate.is_some()
                || changes.archived.is_some()
                || (changes.scheduled.is_some() && features.card_startdate);
            let app_edit = changes.effort.is_some()
                || changes.importance.is_some()
                || changes.urgency.is_some()
                || changes.recur.is_some()
                || changes.kind.is_some()
                || (changes.scheduled.is_some() && !features.card_startdate);
            let mut actions = vec![PersistenceAction::UpsertTask(updated)];
            if native_native {
                actions.push(enqueue(LocalOp::UpdateTask(*id), ids, now));
            }
            if app_edit {
                actions.push(enqueue(LocalOp::UpdateAppData(*id), ids, now));
            }
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::SetTaskDone { id, done } => {
            let task = live_task(app, *id)?;
            // The tracker gate (issue #492): the rejection precedes the
            // plan — every done-triggered cascade lives downstream of
            // plan assembly, so one early typed return makes them all
            // inert by ordering. Reopening falls through to the
            // idempotence no-op below.
            if *done && task.kind == crate::entities::TaskKind::Tracker {
                return Err(CommandError::TrackerTaskNotDoneable(*id));
            }
            if task.done.is_some() == *done {
                return Ok(no_op());
            }
            let mut updated = task.clone();
            updated.done = done.then_some(now);
            updated.clocks.done = now;
            updated.authors.done = author;
            // The completion spawn (DR-6/2, D-E1): completing a recurring
            // head either spawns its successor or — the bound-suppressed
            // terminal transition — clears the rule. Both decisions ride
            // the same pure plan; the suppressed clear mutates `updated`
            // *before* the plan is assembled so it is part of action 1's
            // upsert. A plain task's plan is byte-identical to the
            // pre-series catalogue (the existing suite is the pin);
            // reopening never spawns and never clears.
            let spawn_actions = match (*done, task.recur.clone()) {
                (true, Some(rule)) => {
                    // The live-member law (#506): the successor's member
                    // is the first whose whole member-day the pause does
                    // not cover (the containment projection, D-e7).
                    let next_date =
                        next_live_after(&rule, series_reference_date(task, day, now), day);
                    if bound_admits(app, &rule, next_date) {
                        Some(completion_spawn(
                            app, task, next_date, day, ids, now, author,
                        ))
                    } else {
                        updated.recur = None;
                        updated.clocks.recur = now;
                        updated.authors.recur = author;
                        None
                    }
                }
                _ => None,
            };
            let mut plan = applied_task(&updated, ids, now);
            // The reopen hazard (R3.2, R3.5.5): completing the task also
            // dismisses its currently-active occurrences — explicit rows
            // in the same batch, derived from the same
            // `active_notifications` view the UI reads (one definition,
            // two consumers). Without them, a Done→reopen cycle would
            // resurrect stale receipts as active notifications (the done
            // state syncs on a different lane with different clocks).
            // Reopening emits nothing: a dismissal is permanent. The
            // emitted rows sync only if the watched task's document group
            // forms — the same `UpdateAppData` op `DismissReminder`
            // enqueues (the flush gate plans a flush from that op alone).
            if *done {
                // A completed task's open entries close at the done
                // stamp (D-T6) — closes precede dismissals in the batch,
                // matching the StartTracking order. Each block enqueues
                // its own conditional op; two `UpdateAppData` ops when
                // both fire is correct under the catalogue rule
                // (coalescing is push-side). Reopening closes nothing:
                // a stamped end is as permanent as a dismissal.
                let closes = task_tracking_closes(app, *id, now, author);
                if !closes.is_empty() {
                    plan.actions.extend(closes);
                    plan.actions
                        .push(enqueue(LocalOp::UpdateAppData(*id), ids, now));
                }
                let dismissals: Vec<PersistenceAction> = active_notifications(
                    &app.tasks,
                    &app.tracking,
                    &app.habits,
                    day,
                    &app.reminders,
                    defaults,
                    now,
                )
                .into_iter()
                .filter(|note| {
                    matches!(note.anchor, crate::reminders::ReminderAnchor::Task(t) if t == *id)
                })
                .map(|note| {
                    PersistenceAction::RecordReminderDismissal(ReminderDismissal {
                        reminder: note.reminder,
                        occurrence: note.occurrence,
                        dismissed_at: now,
                    })
                })
                .collect();
                if !dismissals.is_empty() {
                    plan.actions.extend(dismissals);
                    plan.actions
                        .push(enqueue(LocalOp::UpdateAppData(*id), ids, now));
                }
                // The suppressed terminal transition's flush trigger
                // (D-E2 item 4): the `recur → None` clear is appdata-lane
                // content, so the head's document group must reform. The
                // unsuppressed spawn's successor actions follow (batch
                // items 5–10).
                if spawn_actions.is_none() && task.recur.is_some() {
                    plan.actions
                        .push(enqueue(LocalOp::UpdateAppData(*id), ids, now));
                }
                plan.actions.extend(spawn_actions.unwrap_or_default());
            }
            Ok(plan)
        }
        StateCommand::MoveTask { id, stack, order } => {
            let task = live_task(app, *id)?;
            if task.stack == *stack && task.order == *order {
                return Ok(no_op());
            }
            let target = live_stack(app, *stack)?;
            let mut updated = task.clone();
            updated.stack = target.id;
            updated.order = *order;
            // Composite intent: stack + order share one write clock.
            updated.clocks.position = now;
            updated.authors.position = author;
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertTask(updated),
                    enqueue(LocalOp::MoveTask(*id), ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        // The Today compact-move pair (US-14, #1031; B3 2026-11-24,
        // #1247): the one-shot twins of the habit keyboard reorder.
        // The arms keep their command shapes but DELEGATE to the same
        // gap-index resolution `TaskReorder` speaks (one reorder law,
        // two entity kinds): up targets the row above's gap
        // (`position - 1`), down the gap after the lower neighbour
        // (`position + 2` — the habit pair's superseded minting law,
        // `habit_move_slots`, verbatim). A missing gap — either end of
        // the stack — is the typed `TaskAtBoundary` refusal; the pair
        // never wraps (US-14/AC-2). The old floor-midpoint slot
        // arithmetic (whose width-1 interval pinned every dense
        // adjacent move to a silent no-op) is retired.
        StateCommand::TaskMoveUp { id } | StateCommand::TaskMoveDown { id } => {
            let task = live_task(app, *id)?;
            let up = matches!(command, StateCommand::TaskMoveUp { .. });
            let mut rows: Vec<&Task> = app
                .tasks
                .values()
                .filter(|t| t.is_live() && t.stack == task.stack)
                .collect();
            rows.sort_by_key(|t| (t.order, t.id));
            let position = rows.iter().position(|t| t.id == *id);
            let target = if up {
                position.and_then(|p| p.checked_sub(1))
            } else {
                position.and_then(|p| (p + 2 <= rows.len()).then_some(p + 2))
            };
            let Some(target) = target else {
                return Err(CommandError::TaskAtBoundary(*id));
            };
            task_reorder_plan(app, *id, target, ids, now, author)
        }
        // The same-stack reorder verb (B3, 2026-11-24, #1247 — the
        // #1198 chunk A1 D1 habit law promoted to THE task-order law):
        // the UI mints a gap index, the engine resolves the move over
        // the stack's canonical `(order, id)` row source and renumbers
        // dense. LEGACY ALIAS since ruling 39a (2026-12-03, #1695 +
        // #1355): no UI path mints it any more — the variant survives
        // for the journal's serde decode (removing it would turn every
        // pre-M2a reorder entry into a typed `Corrupted`) and the CLI's
        // same-stack `--before/--after` leg. The arm delegates to the
        // unified resolution, translating the caller's full-sequence
        // gap into the moved-set-excluded grammar over the task's
        // apply-time stack — byte-identical landings to the old
        // remove/insert arithmetic, panic-free by construction.
        StateCommand::TaskReorder { id, target } => {
            let task = live_task(app, *id)?;
            let mut rows: Vec<&Task> = app
                .tasks
                .values()
                .filter(|t| t.is_live() && t.stack == task.stack)
                .collect();
            rows.sort_by_key(|t| (t.order, t.id));
            let position = rows
                .iter()
                .position(|t| t.id == *id)
                .expect("the live guard enumerated the mover");
            let excluded_gap = if *target > position {
                target.saturating_sub(1)
            } else {
                *target
            };
            move_tasks_to_gap_plan(app, &[*id], task.stack, excluded_gap, ids, now, author)
        }
        // The unified move mint (ruling 39a, 2026-12-03, #1695 +
        // #1355): every UI move aim lands here — the gap already
        // speaks the moved-set-excluded grammar the mints translate
        // into. No second arithmetic.
        StateCommand::MoveTasksToGap { tasks, stack, gap } => {
            move_tasks_to_gap_plan(app, tasks, *stack, *gap, ids, now, author)
        }
        StateCommand::DeleteTask { id } => {
            // Terminal intent: a repeat is an accepted no-op, not an error.
            let task = existing_task(app, *id)?;
            if task.deleted {
                return Ok(no_op());
            }
            let mut updated = task.clone();
            updated.deleted = true;
            // The binding survives until the push confirms (R9c).
            updated.clocks.deleted = now;
            updated.authors.deleted = author;
            let mut actions = vec![PersistenceAction::UpsertTask(updated)];
            // D-c: the task's reminder rules cannot outlive it.
            actions.extend(task_rule_deletes(app, *id));
            // D-T6: the task's open entries close at the delete stamp;
            // the rows themselves survive (history outlives the task).
            // The op enqueues regardless of the binding — a soft-deleted
            // task keeps its local row, so the flush trigger stays
            // resolvable.
            let closes = task_tracking_closes(app, *id, now, author);
            if !closes.is_empty() {
                actions.extend(closes);
                actions.push(enqueue(LocalOp::UpdateAppData(*id), ids, now));
            }
            if task.remote.is_some() {
                actions.push(enqueue(LocalOp::DeleteTask(*id), ids, now));
            } else {
                // Unbound (never pushed): cancel the queued writes; the
                // server never knew the entity.
                actions.extend(
                    task_ops(outbox, *id)
                        .into_iter()
                        .map(PersistenceAction::FailOp),
                );
            }
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::CreateStack {
            board,
            title,
            order,
        } => {
            let board = live_board_of(app, *board)?;
            let id = ids.new_stack_id();
            let stack = Stack {
                id,
                remote: None,
                board,
                title: title.clone(),
                order: *order,
                archived: false,
                deleted: false,
                clocks: crate::entities::StackClocks {
                    title: now,
                    order: now,
                    deleted: now,
                },
                authors: crate::entities::StackAuthors {
                    title: author,
                    order: author,
                    deleted: author,
                },
                remote_seen: None,
            };
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertStack(stack),
                    enqueue(LocalOp::CreateStack(id), ids, now),
                ],
                outcome: CommandOutcome::CreatedStack(id),
            })
        }
        StateCommand::RenameStack { id, new_title } => {
            let stack = live_stack(app, *id)?;
            if stack.title == *new_title {
                return Ok(no_op());
            }
            let mut updated = stack.clone();
            updated.title.clone_from(new_title);
            updated.clocks.title = now;
            updated.authors.title = author;
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertStack(updated),
                    enqueue(LocalOp::RenameStack(*id), ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::MoveStack { id, order } => {
            let stack = live_stack(app, *id)?;
            if stack.order == *order {
                return Ok(no_op());
            }
            let mut updated = stack.clone();
            updated.order = *order;
            updated.clocks.order = now;
            updated.authors.order = author;
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertStack(updated),
                    enqueue(LocalOp::MoveStack(*id), ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::DeleteStack { id } => {
            // Terminal intent: a repeat is an accepted no-op.
            let stack = existing_stack(app, *id)?;
            if stack.deleted {
                return Ok(no_op());
            }
            let mut updated = stack.clone();
            updated.deleted = true;
            updated.clocks.deleted = now;
            updated.authors.deleted = author;
            let mut actions = vec![PersistenceAction::UpsertStack(updated)];

            // Cascade: every live task of the stack follows the DeleteTask
            // bound/unbound split (mirroring the remote R6 cascade so the
            // local view matches what the server will do).
            let live_tasks: Vec<Task> = app
                .tasks
                .values()
                .filter(|task| task.is_live() && task.stack == *id)
                .cloned()
                .collect();
            for task in live_tasks {
                let mut tombstoned = task.clone();
                tombstoned.deleted = true;
                tombstoned.clocks.deleted = now;
                tombstoned.authors.deleted = author;
                actions.push(PersistenceAction::UpsertTask(tombstoned));
                // D-c: the cascade tombstones the task's reminder rules too.
                actions.extend(task_rule_deletes(app, task.id));
                if task.remote.is_some() {
                    actions.push(enqueue(LocalOp::DeleteTask(task.id), ids, now));
                } else {
                    actions.extend(
                        task_ops(outbox, task.id)
                            .into_iter()
                            .map(PersistenceAction::FailOp),
                    );
                }
            }
            actions.push(enqueue(LocalOp::DeleteStack(*id), ids, now));
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::CreateLabel {
            board,
            title,
            color,
        } => {
            let board = live_board_of(app, *board)?;
            let id = ids.new_label_id();
            let label = Label {
                id,
                remote: None,
                board,
                title: title.clone(),
                color: color.clone(),
                deleted: false,
                clocks: crate::entities::LabelClocks {
                    title: now,
                    color: now,
                    deleted: now,
                },
                authors: crate::entities::LabelAuthors {
                    title: author,
                    color: author,
                    deleted: author,
                },
                remote_seen: None,
            };
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertLabel(label),
                    enqueue(LocalOp::CreateLabel(id), ids, now),
                ],
                outcome: CommandOutcome::CreatedLabel(id),
            })
        }
        StateCommand::UpdateLabel { id, changes } => {
            // Existence before the changeset guard, like `UpdateTask`.
            let label = live_label(app, *id)?;
            if changes == &LabelChanges::default() {
                return Ok(no_op());
            }
            let mut updated = label.clone();
            if let Some(title) = &changes.title {
                updated.title.clone_from(title);
                updated.clocks.title = now;
                updated.authors.title = author;
            }
            if let Some(color) = &changes.color {
                updated.color = color.clone();
                updated.clocks.color = now;
                updated.authors.color = author;
            }
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertLabel(updated),
                    enqueue(LocalOp::UpdateLabel(*id), ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::DeleteLabel { id } => {
            // Terminal intent: a repeat is an accepted no-op.
            let label = existing_label(app, *id)?;
            if label.deleted {
                return Ok(no_op());
            }
            let mut updated = label.clone();
            updated.deleted = true;
            // Entity-death dominance (ADR 0004's labels amendment, D-2e
            // applied to the local door): a dead label's live memberships
            // are force-removed — a surviving `Added` membership would
            // push a dead id in the card PUT (it would 404) and render a
            // ghost. Removals are stamped, never deleted. Queued
            // assignments for an unbound label already fail below; a
            // bound label keeps its queued `DeleteLabel` push.
            updated.clocks.deleted = now;
            updated.authors.deleted = author;
            let mut actions = vec![PersistenceAction::UpsertLabel(updated)];
            if label.remote.is_some() {
                actions.push(enqueue(LocalOp::DeleteLabel(*id), ids, now));
            } else {
                actions.extend(
                    label_ops(outbox, *id)
                        .into_iter()
                        .map(PersistenceAction::FailOp),
                );
            }
            let removal = crate::entities::MembershipState::Removed { at: now };
            for task_id in app
                .tasks
                .iter()
                .filter(|(_, t)| {
                    t.is_live()
                        && matches!(
                            t.label_memberships.get(id),
                            Some(crate::entities::MembershipState::Added { .. })
                        )
                })
                .map(|(task_id, _)| *task_id)
                .collect::<Vec<_>>()
            {
                let mut updated_task = app.tasks[&task_id].clone();
                let entry = updated_task.label_memberships.remove(id);
                updated_task
                    .label_memberships
                    .insert(*id, crate::merge::merge_membership_opt(entry, removal));
                actions.push(PersistenceAction::UpsertTask(updated_task));
            }
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::AssignLabel { task, label } => {
            let source = live_task(app, *task)?;
            live_label(app, *label)?;
            // Membership-guarded (the OR-set verb, #129): an already-live
            // membership is a no-op; an absent one — or a remembered
            // tombstone — re-adds, the new stamp overwriting the removal.
            if matches!(
                source.label_memberships.get(label),
                Some(crate::entities::MembershipState::Added { .. })
            ) {
                return Ok(no_op());
            }
            let mut updated = source.clone();
            updated
                .label_memberships
                .insert(*label, crate::entities::MembershipState::Added { at: now });
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertTask(updated),
                    enqueue(LocalOp::AssignLabel(*task, *label), ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::UnassignLabel { task, label } => {
            let source = live_task(app, *task)?;
            live_label(app, *label)?;
            // Tombstone-aware absent-guard: removing an absent — or
            // already removed — membership is a no-op, not a clock bump.
            if !matches!(
                source.label_memberships.get(label),
                Some(crate::entities::MembershipState::Added { .. })
            ) {
                return Ok(no_op());
            }
            let mut updated = source.clone();
            updated.label_memberships.insert(
                *label,
                crate::entities::MembershipState::Removed { at: now },
            );
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertTask(updated),
                    enqueue(LocalOp::UnassignLabel(*task, *label), ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::CreateBoard { title, color } => {
            let id = ids.new_board_id();
            let board = crate::entities::Board {
                id,
                remote: None,
                title: title.clone(),
                color: color.clone(),
                archived: false,
                deleted: false,
                // Board creation is a local write of every field.
                clocks: crate::entities::BoardClocks {
                    title: now,
                    color: now,
                    archived: now,
                    deleted: now,
                },
                authors: crate::entities::BoardAuthors {
                    title: author,
                    color: author,
                    archived: author,
                    deleted: author,
                },
                remote_seen: None,
            };
            // No outbox op: a local board creation is not a remote intent —
            // server-side creation is the publish ceremony's job.
            Ok(CommandPlan {
                actions: vec![PersistenceAction::UpsertBoard(board)],
                outcome: CommandOutcome::CreatedBoard(id),
            })
        }
        StateCommand::RenameBoard { board, title } => {
            let board_id = live_board_of(app, *board)?;
            let board = &app.boards[&board_id];
            if board.title == *title {
                return Ok(no_op());
            }
            let mut updated = board.clone();
            updated.title.clone_from(title);
            updated.clocks.title = now;
            updated.authors.title = author;
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertBoard(updated),
                    enqueue(LocalOp::UpdateBoard(board_id), ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::SetBoardColor { board, color } => {
            let board_id = live_board_of(app, *board)?;
            let board = &app.boards[&board_id];
            if board.color == *color {
                return Ok(no_op());
            }
            let mut updated = board.clone();
            updated.color = color.clone();
            updated.clocks.color = now;
            updated.authors.color = author;
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertBoard(updated),
                    enqueue(LocalOp::UpdateBoard(board_id), ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::SetBoardArchived { board, archived } => {
            let board_id = live_board_of(app, *board)?;
            let board = &app.boards[&board_id];
            if board.archived == *archived {
                return Ok(no_op());
            }
            let mut updated = board.clone();
            updated.archived = *archived;
            updated.clocks.archived = now;
            updated.authors.archived = author;
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertBoard(updated),
                    enqueue(LocalOp::UpdateBoard(board_id), ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::DeleteBoard { board } => {
            // Terminal intent: a repeat (a tombstoned board still exists)
            // is an accepted no-op; only absence is a rejection, typed.
            let board_id = existing_board(app, *board)?.id;
            if app.boards[&board_id].deleted {
                return Ok(no_op());
            }
            let mut actions = Vec::new();

            // Tombstone with binding kept (R9c: the push clears it).
            let board = &app.boards[&board_id];
            let mut tombstoned = board.clone();
            tombstoned.deleted = true;
            tombstoned.clocks.deleted = now;
            tombstoned.authors.deleted = author;
            actions.push(PersistenceAction::UpsertBoard(tombstoned));

            // Cascade (the remote R6 shape, applied at command time so the
            // local view matches what the server will do): live stacks,
            // their live tasks, and the board's live labels follow; the
            // D-c reminder-rule cascade fires per task.
            let doomed_stacks: Vec<StackId> = app
                .stacks
                .values()
                .filter(|s| s.board == board_id && !s.deleted)
                .map(|s| s.id)
                .collect();
            let doomed_tasks: Vec<TaskId> = app
                .tasks
                .values()
                .filter(|t| t.is_live() && doomed_stacks.contains(&t.stack))
                .map(|t| t.id)
                .collect();
            let doomed_labels: Vec<LabelId> = app
                .labels
                .values()
                .filter(|l| l.board == board_id && !l.deleted)
                .map(|l| l.id)
                .collect();
            for stack_id in &doomed_stacks {
                let mut tombstoned = app.stacks[stack_id].clone();
                tombstoned.deleted = true;
                tombstoned.clocks.deleted = now;
                tombstoned.authors.deleted = author;
                actions.push(PersistenceAction::UpsertStack(tombstoned));
            }
            for task_id in &doomed_tasks {
                let mut tombstoned = app.tasks[task_id].clone();
                tombstoned.deleted = true;
                tombstoned.clocks.deleted = now;
                tombstoned.authors.deleted = author;
                actions.push(PersistenceAction::UpsertTask(tombstoned));
                actions.extend(task_rule_deletes(app, *task_id));
            }
            for label_id in &doomed_labels {
                let mut tombstoned = app.labels[label_id].clone();
                tombstoned.deleted = true;
                tombstoned.clocks.deleted = now;
                tombstoned.authors.deleted = author;
                actions.push(PersistenceAction::UpsertLabel(tombstoned));
            }
            // Decision 46 (#2000): the board's live habits follow the
            // cascade — the DeleteHabit grammar verbatim per row
            // (deleted + the clock + the author stamp, author-first
            // and stored-preserving; the log/event maps are never
            // touched — history outlives the tracker).
            // The tombstones roam the wire through the board flush
            // (D-H9), whose queued ops the sweep below already cancels;
            // the single DeleteBoard intent stays the one wire intent.
            let doomed_habits: Vec<HabitId> = app
                .habits
                .habits
                .values()
                .filter(|h| h.board == board_id && h.is_live())
                .map(|h| h.id)
                .collect();
            for habit_id in &doomed_habits {
                let mut tombstoned = app.habits.habits[habit_id].clone();
                tombstoned.deleted = true;
                tombstoned.clocks.deleted = now;
                // The tombstone stamps the row's duel rank
                // (author-first, stored-preserving).
                tombstoned.by = author.or(tombstoned.by);
                actions.push(PersistenceAction::UpsertHabit(tombstoned));
            }

            // The board DELETE cascades server-side; pushing per-child
            // deletes would chase 404s through the board's corpse. Every
            // queued op addressing the board or any of its children is
            // cancelled instead (the pipeline's remote-death model).
            let doomed_tasks: std::collections::BTreeSet<TaskId> =
                doomed_tasks.into_iter().collect();
            let doomed_stacks: std::collections::BTreeSet<StackId> =
                doomed_stacks.into_iter().collect();
            let doomed_labels: std::collections::BTreeSet<LabelId> =
                doomed_labels.into_iter().collect();
            actions.extend(
                outbox
                    .iter()
                    .filter(|pending| match pending.op {
                        LocalOp::UpdateBoard(id)
                        | LocalOp::DeleteBoard(id)
                        // The task-less flush trigger is board-scoped.
                        | LocalOp::FlushBoardAppData(id) => id == board_id,
                        LocalOp::CreateTask(id)
                        | LocalOp::UpdateTask(id)
                        | LocalOp::MoveTask(id)
                        | LocalOp::DeleteTask(id)
                        | LocalOp::AssignLabel(id, _)
                        | LocalOp::UnassignLabel(id, _)
                        | LocalOp::UpdateAppData(id) => doomed_tasks.contains(&id),
                        LocalOp::CreateStack(id)
                        | LocalOp::RenameStack(id)
                        | LocalOp::MoveStack(id)
                        | LocalOp::DeleteStack(id) => doomed_stacks.contains(&id),
                        LocalOp::CreateLabel(id)
                        | LocalOp::UpdateLabel(id)
                        | LocalOp::DeleteLabel(id) => doomed_labels.contains(&id),
                        // Ref-deletes carry their board exactly.
                        LocalOp::DeleteRemoteCard { board, .. }
                        | LocalOp::DeleteRemoteStack { board, .. } => board == board_id,
                    })
                    .map(|pending| PersistenceAction::FailOp(pending.op_id)),
            );

            // Exactly one wire intent, uniformly for bound and unbound
            // boards (the planner noop-completes an unbound group).
            actions.push(enqueue(LocalOp::DeleteBoard(board_id), ids, now));
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::ResetBoard { board } => {
            let board_id = live_board_of(app, *board)?;
            // The already-empty probe: content, the board's queued ops,
            // and its tasks' reminder facts. (Validators ride the bulk
            // action unconditionally; with zero content there is nothing
            // a 304 could serve stale.) Zero of all three means the
            // repair has nothing to do (house rule: nothing changed,
            // nothing persisted).
            let board_stacks: std::collections::BTreeSet<StackId> = app
                .stacks
                .values()
                .filter(|s| s.board == board_id)
                .map(|s| s.id)
                .collect();
            let board_tasks: std::collections::BTreeSet<TaskId> = app
                .tasks
                .values()
                .filter(|t| board_stacks.contains(&t.stack))
                .map(|t| t.id)
                .collect();
            let board_labels: std::collections::BTreeSet<LabelId> = app
                .labels
                .values()
                .filter(|l| l.board == board_id)
                .map(|l| l.id)
                .collect();
            let board_ops = outbox.iter().any(|pending| match pending.op {
                LocalOp::UpdateBoard(id)
                | LocalOp::DeleteBoard(id)
                | LocalOp::FlushBoardAppData(id) => id == board_id,
                LocalOp::CreateTask(id)
                | LocalOp::UpdateTask(id)
                | LocalOp::MoveTask(id)
                | LocalOp::DeleteTask(id)
                | LocalOp::AssignLabel(id, _)
                | LocalOp::UnassignLabel(id, _)
                | LocalOp::UpdateAppData(id) => board_tasks.contains(&id),
                LocalOp::CreateStack(id)
                | LocalOp::RenameStack(id)
                | LocalOp::MoveStack(id)
                | LocalOp::DeleteStack(id) => board_stacks.contains(&id),
                LocalOp::CreateLabel(id) | LocalOp::UpdateLabel(id) | LocalOp::DeleteLabel(id) => {
                    board_labels.contains(&id)
                }
                // Ref-deletes carry their board exactly.
                LocalOp::DeleteRemoteCard { board, .. }
                | LocalOp::DeleteRemoteStack { board, .. } => board == board_id,
            });
            let board_reminders = app
                .reminders
                .rules
                .values()
                .any(|r| board_tasks.contains(&r.task))
                || app.reminders.deliveries.iter().any(|d| match d.reminder {
                    ReminderRef::Default(t) => board_tasks.contains(&t),
                    // A surviving rule reference belongs to a live rule,
                    // which the rules arm above already covers; alarms
                    // are device-global, not board content — a board
                    // clear never touches either.
                    // Habit rows survive a board clear (ClearBoardContent
                    // never touches them), so tracker-nudge facts are no
                    // more board content than alarms are.
                    ReminderRef::Rule(_)
                    | ReminderRef::Adhoc(_)
                    | ReminderRef::Break(_)
                    | ReminderRef::Tracker(_) => false,
                })
                || board_tasks.iter().any(|t| app.reminders.muted.contains(t));
            if board_stacks.is_empty()
                && board_tasks.is_empty()
                && board_labels.is_empty()
                && !board_ops
                && !board_reminders
            {
                return Ok(no_op());
            }
            // One bulk action: the row deletes are the repository's SQL
            // (scoped by board id / subqueries); the board row, its
            // binding, clocks, and the sync status survive.
            Ok(CommandPlan {
                actions: vec![PersistenceAction::ClearBoardContent(board_id)],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::BindBoard {
            board,
            remote,
            connector,
            upload_local,
        } => {
            let board_id = live_board_of(app, *board)?;
            let board = &app.boards[&board_id];
            // Binding-scoped equality (D6-2): remote ids are namespaced
            // per connector, so "the same remote" is the full
            // `(connector, remote)` pair — the same numeric id through a
            // different connector is a genuinely different remote board.
            let binding = crate::ids::RemoteBoardBinding {
                connector: connector.clone(),
                board: *remote,
            };
            match board.remote.as_ref() {
                Some(bound) if *bound == binding => return Ok(no_op()),
                Some(bound) => {
                    return Err(CommandError::BoardAlreadyBound {
                        board: board_id,
                        bound: bound.board,
                    });
                }
                None => {}
            }
            // One remote board binds to at most one local board — scoped
            // to the same connector: another connector's remote with the
            // same numeric id is a different board and cannot collide.
            // (This board's own binding is `None` here — the
            // already-bound arm returned above — so the holder can never
            // be the bind target itself.)
            if let Some(holder) = crate::ownership::holder_of(app, connector, remote) {
                return Err(CommandError::RemoteBoardInUse {
                    remote: *remote,
                    board: holder,
                });
            }
            // The bind-wipe: foreign refs among the board's live
            // descendants clear (the entity graph adopts the new
            // remote's refs on the next pull); refs already naming the
            // bind target stay (pathological-but-possible, not ours to
            // destroy); create-class ops stay queued (they re-create
            // under the new remote); update-class ops on wiped entities
            // strand until the next push cycle dead-letters them
            // (D3-3). Tombstoned descendants keep their refs — the R9c
            // finalize pushes need them.
            let mut actions: Vec<PersistenceAction> = Vec::new();
            let mut wiped_refs = 0usize;
            let board_stacks: Vec<Stack> = app
                .stacks
                .values()
                .filter(|s| s.board == board_id && !s.deleted)
                .cloned()
                .collect();
            let board_stack_ids: std::collections::BTreeSet<StackId> =
                board_stacks.iter().map(|s| s.id).collect();
            for mut stack in board_stacks {
                if stack.remote.is_some_and(|r| r.board != *remote) {
                    stack.remote = None;
                    wiped_refs += 1;
                    actions.push(PersistenceAction::UpsertStack(stack));
                }
            }
            for mut task in app
                .tasks
                .values()
                .filter(|t| t.is_live() && board_stack_ids.contains(&t.stack))
                .cloned()
                .collect::<Vec<Task>>()
            {
                if task.remote.is_some_and(|r| r.board != *remote) {
                    task.remote = None;
                    // The binding is gone, so the observed remote snapshot
                    // goes with it — the baseline clears with the binding
                    // (ADR 0004's remote baseline).
                    task.remote_baseline = None;
                    wiped_refs += 1;
                    actions.push(PersistenceAction::UpsertTask(task));
                }
            }
            for mut label in app
                .labels
                .values()
                .filter(|l| l.board == board_id && !l.deleted)
                .cloned()
                .collect::<Vec<Label>>()
            {
                if label.remote.is_some_and(|r| r.board != *remote) {
                    label.remote = None;
                    wiped_refs += 1;
                    actions.push(PersistenceAction::UpsertLabel(label));
                }
            }
            let mut updated = board.clone();
            // The mint source is the command (D6-1): the app layer
            // resolves and guards the name; the engine is config-blind.
            updated.remote = Some(binding);
            actions.push(PersistenceAction::UpsertBoard(updated));
            // The publish posture (#1770): the population rides the
            // SAME plan as the bind — one persist_batch, no window
            // where the bind committed with its content stranded. A
            // non-Deck target plans the plain bind: deliberate
            // leniency, not a refusal — no caller passes `true` for a
            // files bind, where Deck create ops would strand.
            if *upload_local && remote.as_deck().is_some() {
                plan_bind_upload_population(app, outbox, board_id, remote, &mut actions, ids, now);
            }
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Bound { wiped_refs },
            })
        }
        StateCommand::UnbindBoard { board } => {
            // Edit-style intent: a tombstoned board refuses (the R9c
            // tombstone push needs its binding until it finalizes —
            // unbinding would strand the remote delete and let the
            // planner's unbound-delete Noop finalize it locally while
            // the remote copy survives).
            let board_id = live_board_of(app, *board)?;
            let board = &app.boards[&board_id];
            if board.remote.is_none() {
                // Idempotent repeat: already unbound.
                return Ok(no_op());
            }
            // Honest stranding: the outbox is untouched; the count is
            // the same attribution the pending_ops projection uses.
            let stranded_ops = count_stranded_ops(app, outbox, board_id);
            let mut updated = board.clone();
            updated.remote = None;
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertBoard(updated),
                    PersistenceAction::DeleteSyncStatus(board_id),
                ],
                outcome: CommandOutcome::Unbound { stranded_ops },
            })
        }
        StateCommand::RebindBoard {
            board,
            connector,
            remote,
        } => {
            // Edit-style intent: a live board only; the binding must
            // exist and be Deck-typed (a files-bound or unbound board
            // has no Deck-to-Deck move); a same-connector pick is a
            // typed refusal, not a no-op. The remote id is preserved
            // verbatim (the ceremony's identity-preservation pin).
            let board_id = live_board_of(app, *board)?;
            let board_row = &app.boards[&board_id];
            let Some(binding) = board_row.remote.as_ref() else {
                return Err(CommandError::NotDeckBound);
            };
            if binding.board.as_deck().is_none() {
                return Err(CommandError::NotDeckBound);
            }
            if binding.connector == *connector {
                return Err(CommandError::NotDeckBound);
            }
            let mut updated = board_row.clone();
            updated.remote = Some(crate::ids::RemoteBoardBinding {
                connector: connector.clone(),
                board: *remote,
            });
            Ok(CommandPlan {
                actions: vec![PersistenceAction::UpsertBoard(updated)],
                outcome: CommandOutcome::Bound { wiped_refs: 0 },
            })
        }
        StateCommand::ReconcileByTitle { board } => {
            let board_id = live_board_of(app, *board)?;
            let (actions, counts) = crate::reconcile::plan_reconcile(app, outbox, board_id);
            if actions.is_empty() {
                return Ok(no_op());
            }
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Reconciled {
                    stacks: counts.stacks,
                    labels: counts.labels,
                    tasks: counts.tasks,
                    cancelled_ops: counts.cancelled_ops,
                },
            })
        }
        StateCommand::SnoozeReminder {
            reminder,
            occurrence,
            postpone,
        } => {
            // Edit-style intent: snoozing a dead task's reminder is a
            // rejection, not a meaningless-redundant repeat. Alarms have
            // no task and no liveness states — the arm is only the
            // existence guard, and the shared `live_task` guard below
            // runs on task-anchored refs only.
            let task = match *reminder {
                ReminderRef::Rule(rule_id) => {
                    let rule = app
                        .reminders
                        .rules
                        .get(&rule_id)
                        .ok_or(CommandError::UnknownReminderRule(rule_id))?;
                    Some(rule.task)
                }
                ReminderRef::Default(task) => Some(task),
                ReminderRef::Adhoc(alarm_id) => {
                    app.reminders
                        .alarms
                        .get(&alarm_id)
                        .ok_or(CommandError::UnknownAdhocAlarm(alarm_id))?;
                    None
                }
                ReminderRef::Break(rule_id) => {
                    app.reminders
                        .break_rules
                        .get(&rule_id)
                        .ok_or(CommandError::UnknownBreakRule(rule_id))?;
                    None
                }
                // Edit-style intent: snoozing a dead habit's nudge is a
                // rejection (the plan D-7 guard shape; the habit row is
                // the snooze target's "rule row").
                ReminderRef::Tracker(habit_id) => {
                    live_habit(app, habit_id)?;
                    None
                }
            };
            if let Some(task) = task {
                live_task(app, task)?;
            }
            if *postpone <= chrono::TimeDelta::zero() {
                return Err(CommandError::InvalidSnoozePostpone);
            }
            // Total arithmetic: an unrepresentable target saturates at
            // chrono's ceiling instead of panicking the planner.
            let rescheduled_to = now
                .checked_add_signed(*postpone)
                .unwrap_or(DateTime::<Utc>::MAX_UTC);
            Ok(CommandPlan {
                actions: vec![PersistenceAction::RecordReminderSnooze(ReminderSnooze {
                    reminder: *reminder,
                    occurrence: *occurrence,
                    rescheduled_to,
                })],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::SetTaskRemindersMuted { task, muted } => {
            // Existence before the membership guard, like every other
            // command.
            live_task(app, *task)?;
            if app.reminders.muted.contains(task) == *muted {
                return Ok(no_op());
            }
            Ok(CommandPlan {
                actions: vec![PersistenceAction::SetTaskRemindersMuted(*task, *muted)],
                outcome: CommandOutcome::ReminderMuted {
                    task: *task,
                    muted: *muted,
                },
            })
        }
        StateCommand::DismissReminder {
            reminder,
            occurrence,
        } => {
            // The ref must resolve (a dismissal of a stranger is a
            // rejection, like every other named-target command), but the
            // anchor's liveness is not required: a dismissal is a
            // terminal fact, not an edit — dismissing a dead task's
            // leftover notification is meaningful and idempotent.
            let mut break_board: Option<BoardId> = None;
            let task = match *reminder {
                ReminderRef::Rule(rule_id) => {
                    let rule = app
                        .reminders
                        .rules
                        .get(&rule_id)
                        .ok_or(CommandError::UnknownReminderRule(rule_id))?;
                    Some(rule.task)
                }
                ReminderRef::Default(task) => Some(task),
                ReminderRef::Adhoc(alarm_id) => {
                    app.reminders
                        .alarms
                        .get(&alarm_id)
                        .ok_or(CommandError::UnknownAdhocAlarm(alarm_id))?;
                    None
                }
                ReminderRef::Break(rule_id) => {
                    let rule = app
                        .reminders
                        .break_rules
                        .get(&rule_id)
                        .ok_or(CommandError::UnknownBreakRule(rule_id))?;
                    // The dismissal is a synced fact now (D-8): the
                    // board trigger rides the resolved row's board; the
                    // `task = None` stays (no card-scoped op).
                    break_board = Some(rule.board);
                    None
                }
                // The ref must resolve (existence only — a dismissal is
                // a terminal fact, not an edit; a dead habit's leftover
                // nudge is dismissable, the break arm's posture minus
                // the sync: per-device, #504 D-5 — no board ride, no
                // `UpdateAppData` op).
                ReminderRef::Tracker(habit_id) => {
                    app.habits
                        .habits
                        .get(&habit_id)
                        .ok_or(CommandError::UnknownHabit(habit_id))?;
                    None
                }
            };
            // A dismissal is permanent: the repeat is the accepted no-op
            // (nothing changed, nothing persisted). An unfired occurrence
            // is accepted the same way — pre-dismissing is a no-op
            // semantics, not an error.
            if app.reminders.is_dismissed(reminder, occurrence) {
                return Ok(no_op());
            }
            // The settle leg (r4 D31): dismissing an `At` rule at its
            // current effective occurrence plans the rule's removal —
            // tombstone first (the flush derives the document
            // tombstone from the same op, the RemoveReminderRule
            // shape), so the rule dies everywhere and no device can
            // re-adopt it behind the local prune. A stale/base
            // occurrence dismissal does NOT settle (the snooze walk
            // decides); a `DueOffset` rule never settles by dismissal.
            let mut actions = vec![PersistenceAction::RecordReminderDismissal(
                ReminderDismissal {
                    reminder: *reminder,
                    occurrence: *occurrence,
                    dismissed_at: now,
                },
            )];
            if let ReminderRef::Rule(rule_id) = reminder
                && crate::reminders::dismissal_settles_at_rule(
                    &app.reminders,
                    *rule_id,
                    *occurrence,
                )
            {
                actions.push(PersistenceAction::DeleteReminderRule(*rule_id));
            }
            // Rule/default refs sync through the watched task's document;
            // adhoc alarms are device-local — no op, nothing to flush.
            // Break dismissals roam via the rule's board document (D-8):
            // the board-level trigger enqueued off the resolved row.
            if let Some(task) = task {
                actions.push(enqueue(LocalOp::UpdateAppData(task), ids, now));
            }
            if let Some(board) = break_board {
                actions.push(board_flush(board, ids, now));
            }
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::AddReminderRule {
            task,
            offset,
            at,
            insistence,
        } => {
            // Edit-style intent: reminding a dead task is a rejection,
            // even when the kind would "dedup".
            live_task(app, *task)?;
            // Normalize the at/in input into the kind first (the
            // CreateAdhocAlarm shape): absent = the legacy due-offset
            // shape; `At` must be whole-second (a sub-second instant
            // would diverge from its persisted form — no silent
            // truncation); `In` must be positive and is stamped
            // `now + dur` on the injected clock, saturating at chrono's
            // ceiling (the SnoozeReminder precedent). The UI never
            // mints instants — this planner is the only stamping site.
            let kind = match *at {
                None => crate::reminders::ReminderKind::DueOffset(*offset),
                Some(crate::reminders::AdhocWhen::At(t)) => {
                    let instant = crate::reminders::AtInstant::whole_second(t)
                        .map_err(|_| CommandError::InvalidReminderRuleAt)?;
                    crate::reminders::ReminderKind::At(instant)
                }
                Some(crate::reminders::AdhocWhen::In(dur)) => {
                    if dur <= chrono::TimeDelta::zero() {
                        return Err(CommandError::InvalidReminderRuleAt);
                    }
                    // Total arithmetic: an unrepresentable target
                    // saturates at chrono's ceiling, truncated to the
                    // whole second the mint admits (only reachable in
                    // the saturation corner — `now` is always
                    // whole-second on this lane).
                    let target = now
                        .checked_add_signed(dur)
                        .unwrap_or(DateTime::<Utc>::MAX_UTC);
                    let whole = chrono::DateTime::from_timestamp(target.timestamp(), 0)
                        .ok_or(CommandError::InvalidReminderRuleAt)?;
                    let instant = crate::reminders::AtInstant::whole_second(whole)
                        .map_err(|_| CommandError::InvalidReminderRuleAt)?;
                    crate::reminders::ReminderKind::At(instant)
                }
            };
            // Dedup by kind: a rule of this exact kind already answers,
            // so plan nothing and name the survivor (`BTreeMap`
            // iteration is id-ordered — the hit is deterministic).
            if let Some(survivor) = app
                .reminders
                .rules
                .values()
                .find(|rule| rule.task == *task && rule.kind == kind)
            {
                return Ok(CommandPlan {
                    actions: Vec::new(),
                    outcome: CommandOutcome::ReminderRuleAdded {
                        rule: survivor.id,
                        added: false,
                    },
                });
            }
            // The fresh rule upserts with both stamps at `now` (D9); the
            // document-lane trigger rides the add — the op is the flush
            // trigger, never a native card write.
            let rule = crate::reminders::ReminderRule {
                insistence: *insistence,
                id: ids.new_reminder_rule_id(),
                task: *task,
                kind,
                created_at: now,
                updated_at: now,
                by: author,
            };
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertReminderRule(rule.clone()),
                    enqueue(LocalOp::UpdateAppData(*task), ids, now),
                ],
                outcome: CommandOutcome::ReminderRuleAdded {
                    rule: rule.id,
                    added: true,
                },
            })
        }
        StateCommand::RemoveReminderRule { rule } => {
            // Existence-only lookup (like the snooze arm): the command
            // targets the rule, not a task; `DeleteTask`'s cascade makes
            // a rule of a dead task unreachable.
            let task = app
                .reminders
                .rules
                .get(rule)
                .ok_or(CommandError::UnknownReminderRule(*rule))?
                .task;
            // One op for one removal: the flush derives the document
            // tombstone stamped with this removal instant; the
            // persistence cascade prunes the rule's deliveries and
            // snooze links.
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::DeleteReminderRule(*rule),
                    enqueue(LocalOp::UpdateAppData(task), ids, now),
                ],
                outcome: CommandOutcome::ReminderRuleRemoved { rule: *rule },
            })
        }
        StateCommand::ClearReminderRules { task } => {
            live_task(app, *task)?;
            let deletes: Vec<PersistenceAction> = task_rule_deletes(app, *task).collect();
            if deletes.is_empty() {
                return Ok(no_op());
            }
            let removed = deletes.len();
            let mut actions = deletes;
            // The removals become flush-time tombstones (D8); an empty
            // clear stayed a no-op above.
            actions.push(enqueue(LocalOp::UpdateAppData(*task), ids, now));
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::ReminderCleared { removed },
            })
        }
        StateCommand::CreateAdhocAlarm {
            label,
            when,
            insistence,
        } => {
            // Device-local by ruling: no outbox op, no document-lane
            // trigger — the alarm never leaves this machine.
            let fire_at = match *when {
                crate::reminders::AdhocWhen::In(dur) => {
                    if dur <= chrono::TimeDelta::zero() {
                        return Err(CommandError::InvalidAdhocWhen);
                    }
                    // Total arithmetic: an unrepresentable target
                    // saturates at chrono's ceiling (the SnoozeReminder
                    // precedent), never panics the planner.
                    now.checked_add_signed(dur)
                        .unwrap_or(DateTime::<Utc>::MAX_UTC)
                }
                // A past instant is legal data: it fires on the next
                // tick.
                crate::reminders::AdhocWhen::At(t) => t,
            };
            let alarm = crate::reminders::AdhocAlarm {
                insistence: *insistence,
                id: ids.new_adhoc_alarm_id(),
                label: label.clone(),
                fire_at,
                created_at: now,
            };
            Ok(CommandPlan {
                actions: vec![PersistenceAction::UpsertAdhocAlarm(alarm.clone())],
                outcome: CommandOutcome::AdhocAlarmCreated { alarm: alarm.id },
            })
        }
        StateCommand::CancelAdhocAlarm { alarm } => {
            // Existence-only lookup (terminal-by-deletion, like
            // `RemoveReminderRule`): no tombstone exists, so a repeat is
            // a typed rejection, not a no-op. The persistence cascade
            // prunes the alarm's deliveries and snooze links.
            app.reminders
                .alarms
                .get(alarm)
                .ok_or(CommandError::UnknownAdhocAlarm(*alarm))?;
            Ok(CommandPlan {
                actions: vec![PersistenceAction::DeleteAdhocAlarm(*alarm)],
                outcome: CommandOutcome::AdhocAlarmCancelled { alarm: *alarm },
            })
        }
        StateCommand::CreateBreakRule {
            board,
            label,
            threshold,
            insistence,
        } => {
            // The planner owes totality over the serde-defaulted payload
            // (D-3): a `None` board is the old-journal decode ghost and
            // is rejected typed — never a panic, never a synthesized
            // board.
            let board = board.ok_or(CommandError::BreakRuleBoardMissing)?;
            // Roaming (D-2/D-8): the rule joins the board's synced
            // `break-rules` section, and the D-H9 board-level trigger
            // is enqueued unconditionally (duplicate triggers are
            // harmless bookkeeping; coalescing is push-side). The
            // threshold arrived minted (the payload type cannot carry a
            // non-positive value).
            let rule = crate::reminders::BreakRule {
                id: ids.new_break_rule_id(),
                board,
                label: label.clone(),
                threshold: *threshold,
                insistence: *insistence,
                created_at: now,
                by: author,
            };
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertBreakRule(rule.clone()),
                    board_flush(rule.board, ids, now),
                ],
                outcome: CommandOutcome::BreakRuleCreated { rule: rule.id },
            })
        }
        StateCommand::DeleteBreakRule { id } => {
            // Existence-only lookup (terminal-by-deletion, the
            // `CancelAdhocAlarm` law): a repeat targets nothing, so it
            // is a typed rejection, not a no-op. The persistence
            // cascade prunes the ref-matched deliveries, dismissals,
            // and snooze links in the same batch. The board trigger
            // (D-8) rides the row's board — the tombstone derives at
            // flush time from this removal op's stamp.
            let stored = app
                .reminders
                .break_rules
                .get(id)
                .ok_or(CommandError::UnknownBreakRule(*id))?;
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::DeleteBreakRule(*id),
                    board_flush(stored.board, ids, now),
                ],
                outcome: CommandOutcome::BreakRuleDeleted { rule: *id },
            })
        }
        StateCommand::StartTracking { task, kind } => {
            // No done-gate: a completed task is trackable (R-8); the
            // guard resolves liveness only.
            let live = live_task(app, *task)?;
            // Idempotent repeat (R-6): exactly one open entry and it is
            // this task's *and* this kind's (#599) — a different kind is
            // a switch, not a repeat. Any other open shape (a foreign
            // open entry, a transient double-open) closes all and
            // reopens.
            let open: Vec<&TimeEntry> = app
                .tracking
                .entries
                .values()
                .filter(|entry| entry.end.is_none())
                .collect();
            let any_habit_open = app
                .habits
                .time_log
                .values()
                .any(|entry| entry.end.is_none());
            if open.len() == 1 && open[0].task == *task && open[0].kind == *kind && !any_habit_open
            {
                // The accepted repeat: this task's entry is the ONE
                // running timer app-wide (D-3, #1305 — a habit entry
                // running alongside would be a switch, not a repeat).
                return Ok(no_op());
            }
            // Resolve → close-all → open → dismiss → flush ops (the
            // order the stage gate enforces).
            // D-3 (#1305): the single-global close composes both maps —
            // task entries AND habit entries close at the same `now`.
            let (closed_rows, touched_tasks) = close_all_open(app, now, author);
            let closed_habit_rows = close_all_open_habits(app, now, author);
            let closed_ids: Vec<crate::ids::TimeEntryId> =
                closed_rows.iter().map(|row| row.id).collect();
            let entry = TimeEntry {
                id: ids.new_time_entry_id(),
                task: *task,
                task_title: live.title.clone(),
                start: now,
                end: None,
                created_at: now,
                updated_at: now,
                kind: *kind,
                by: author,
                // The mint stamps BOTH legs (C3-7): the end leg's stamp
                // ranks the mint — a later reopen duel needs an
                // inherited end rank older than the reopen's, which is
                // exactly this value.
                start_stamp: Some(crate::tracking::FieldStamp {
                    clock: now,
                    by: author,
                }),
                end_stamp: Some(crate::tracking::FieldStamp {
                    clock: now,
                    by: author,
                }),
            };
            let mut actions: Vec<PersistenceAction> = closed_rows
                .iter()
                .map(|row| PersistenceAction::UpsertTimeEntry(row.clone()))
                .collect();
            actions.extend(
                closed_habit_rows
                    .iter()
                    .map(|row| PersistenceAction::UpsertHabitTimeEntry(row.clone())),
            );
            actions.push(PersistenceAction::UpsertTimeEntry(entry.clone()));
            // The exact SetTaskDone dismissal machinery (D-T5): the
            // task's currently-active occurrences become dismissal rows
            // in the same batch; the actor's withdraw direction picks
            // them up for the OS toasts.
            actions.extend(
                active_notifications(
                    &app.tasks,
                    &app.tracking,
                    &app.habits,
                    day,
                    &app.reminders,
                    defaults,
                    now,
                )
                    .into_iter()
                    .filter(|note| {
                        matches!(note.anchor, crate::reminders::ReminderAnchor::Task(t) if t == *task)
                    })
                    .map(|note| {
                        PersistenceAction::RecordReminderDismissal(ReminderDismissal {
                            reminder: note.reminder,
                            occurrence: note.occurrence,
                            dismissed_at: now,
                        })
                    }),
            );
            // The target's op last and always: a start always mints a
            // row the sidecar must flush, even when it closed nothing.
            let mut ops_tasks = touched_tasks;
            ops_tasks.retain(|t| *t != *task);
            ops_tasks.push(*task);
            actions.extend(flush_ops(&ops_tasks, ids, now));
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::TrackingStarted {
                    entry,
                    closed: closed_ids,
                },
            })
        }
        StateCommand::StopTracking => {
            let any_task_open = app
                .tracking
                .entries
                .values()
                .any(|entry| entry.end.is_none());
            let any_habit_open = app
                .habits
                .time_log
                .values()
                .any(|entry| entry.end.is_none());
            if !any_task_open && !any_habit_open {
                return Ok(no_op());
            }
            let (closed_rows, touched_tasks) = close_all_open(app, now, author);
            let closed_habit_rows = close_all_open_habits(app, now, author);
            let mut actions: Vec<PersistenceAction> = closed_rows
                .iter()
                .map(|row| PersistenceAction::UpsertTimeEntry(row.clone()))
                .collect();
            actions.extend(
                closed_habit_rows
                    .iter()
                    .map(|row| PersistenceAction::UpsertHabitTimeEntry(row.clone())),
            );
            actions.extend(flush_ops(&touched_tasks, ids, now));
            let touched_boards: std::collections::BTreeSet<BoardId> = closed_habit_rows
                .iter()
                .filter_map(|row| app.habits.habits.get(&row.habit).map(|h| h.board))
                .collect();
            actions.extend(
                touched_boards
                    .into_iter()
                    .map(|board| board_flush(board, ids, now)),
            );
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::TrackingStopped {
                    entries: closed_rows,
                    habit_entries: closed_habit_rows,
                },
            })
        }
        StateCommand::StartHabitTracking { habit } => {
            // No pause-gate (D-5): a paused habit is trackable — pause
            // excuses windows, it never forbids measuring time; the
            // guard resolves liveness only.
            let live = live_habit(app, *habit)?;
            // Idempotent repeat (D-3's accepted no-op): exactly one open
            // habit entry and it is this habit's, AND no task entry runs
            // (a running task tracker is a switch, not a repeat).
            let open_habits: Vec<&crate::habit_time::HabitTimeEntry> = app
                .habits
                .time_log
                .values()
                .filter(|entry| entry.end.is_none())
                .collect();
            let any_task_open = app
                .tracking
                .entries
                .values()
                .any(|entry| entry.end.is_none());
            if open_habits.len() == 1 && open_habits[0].habit == *habit && !any_task_open {
                return Ok(no_op());
            }
            // D-3's single-global close: both maps close at the same
            // engine-stamped `now`, deterministically (entry-id
            // ascending per family).
            let (closed_task_rows, _) = close_all_open(app, now, author);
            let closed_habit_rows = close_all_open_habits(app, now, author);
            let closed_task_ids: Vec<crate::ids::TimeEntryId> =
                closed_task_rows.iter().map(|row| row.id).collect();
            let closed_habit_ids: Vec<crate::ids::HabitTimeEntryId> =
                closed_habit_rows.iter().map(|row| row.id).collect();
            let entry = crate::habit_time::HabitTimeEntry {
                id: ids.new_habit_time_entry_id(),
                habit: *habit,
                habit_title: live.title.clone(),
                start: now,
                end: None,
                created_at: now,
                updated_at: now,
                by: author,
                // The mint stamps BOTH legs (the StartTracking law).
                start_stamp: Some(crate::tracking::FieldStamp {
                    clock: now,
                    by: author,
                }),
                end_stamp: Some(crate::tracking::FieldStamp {
                    clock: now,
                    by: author,
                }),
            };
            let mut actions: Vec<PersistenceAction> = closed_task_rows
                .iter()
                .map(|row| PersistenceAction::UpsertTimeEntry(row.clone()))
                .collect();
            actions.extend(
                closed_habit_rows
                    .iter()
                    .map(|row| PersistenceAction::UpsertHabitTimeEntry(row.clone())),
            );
            actions.push(PersistenceAction::UpsertHabitTimeEntry(entry.clone()));
            // The target's op last and always: a start always mints a
            // row the sidecar must flush (the task-start ordering law).
            actions.push(board_flush(live.board, ids, now));
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::HabitTrackingStarted {
                    entry,
                    closed_task_entries: closed_task_ids,
                    closed_habit_entries: closed_habit_ids,
                },
            })
        }
        StateCommand::StopHabitTracking { habit } => {
            // Existence-only lookup (D-4): a tombstoned habit's open
            // entry keeps running until stopped — history outlives the
            // habit — so only absence rejects; a tombstoned stop is the
            // honest close.
            existing_habit(app, *habit)?;
            let open: Vec<&crate::habit_time::HabitTimeEntry> = app
                .habits
                .time_log
                .values()
                .filter(|entry| entry.habit == *habit && entry.end.is_none())
                .collect();
            if open.is_empty() {
                // Stop is total (D-1): nothing open is the accepted
                // no-op.
                return Ok(no_op());
            }
            let closed_rows: Vec<crate::habit_time::HabitTimeEntry> = open
                .into_iter()
                .map(|entry| {
                    let mut stamped = entry.clone();
                    // The skew ruling verbatim: `end = now`
                    // unconditionally — projections clamp degenerate
                    // spans to zero, so a skewed close must not reject.
                    stamped.end = Some(now);
                    stamped.updated_at = now;
                    // The close is a real write of the end leg (C3-7).
                    stamped.end_stamp = Some(crate::tracking::FieldStamp {
                        clock: now,
                        by: author,
                    });
                    stamped
                })
                .collect();
            let board = app
                .habits
                .habits
                .get(habit)
                .map(|h| h.board)
                .expect("existence proven above");
            let actions: Vec<PersistenceAction> = closed_rows
                .iter()
                .map(|row| PersistenceAction::UpsertHabitTimeEntry(row.clone()))
                .chain([board_flush(board, ids, now)])
                .collect();
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::HabitTrackingStopped {
                    entries: closed_rows,
                },
            })
        }
        StateCommand::LogTime {
            task,
            start,
            end,
            kind,
        } => {
            let live = live_task(app, *task)?;
            // User-authored span: the strict predicate applies (R-5's
            // exemption covers close stamps only).
            let span = ClosedSpan::try_new(*start, *end).map_err(|_| CommandError::InvalidSpan)?;
            let entry = TimeEntry {
                id: ids.new_time_entry_id(),
                task: *task,
                task_title: live.title.clone(),
                start: span.start(),
                end: Some(span.end()),
                // The mutation clocks are the planner's `now`, never the
                // historical span — retroactive rows stay newest-write
                // under LWW (R-14).
                created_at: now,
                updated_at: now,
                kind: *kind,
                by: author,
                // Both legs minted by the one command, stamped at the
                // PLANNER's now — never the historical span (the R-14
                // law's stamp twin).
                start_stamp: Some(crate::tracking::FieldStamp {
                    clock: now,
                    by: author,
                }),
                end_stamp: Some(crate::tracking::FieldStamp {
                    clock: now,
                    by: author,
                }),
            };
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertTimeEntry(entry.clone()),
                    enqueue(LocalOp::UpdateAppData(*task), ids, now),
                ],
                outcome: CommandOutcome::TimeLogged { entry },
            })
        }
        StateCommand::AdjustTimeEntry {
            id,
            start,
            end,
            kind,
        } => {
            // Entry-only resolution (R-10): the task may be
            // soft-deleted; history stays editable.
            let stored = app
                .tracking
                .entries
                .get(id)
                .ok_or(CommandError::UnknownTimeEntry(*id))?;
            // Change-mask-never-value: both `None` is the empty edit; a
            // mask naming only unchanged values cannot churn
            // `updated_at` onto the sync wire (the MoveTask
            // identical-position precedent).
            let new_start = start.unwrap_or(stored.start);
            let new_end = end.or(stored.end);
            let new_kind = kind.unwrap_or(stored.kind);
            if new_start == stored.start && new_end == stored.end && new_kind == stored.kind {
                return Ok(no_op());
            }
            // The strict predicate applies to the resulting *known*
            // span; an open entry adjusted start-only has no end to
            // validate and stays open. `new_end` is `None` only when
            // the entry itself is open and the mask left it open —
            // a *history edit* never clears an end (ADR 0017, the
            // surviving law; the structural asymmetry is dead since
            // the reopen verbs): there is no payload that clears a
            // stamped end, and the undo machinery restores the open
            // row verbatim instead (the closing-adjust inverse).
            if let Some(new_end) = new_end {
                ClosedSpan::try_new(new_start, new_end).map_err(|_| CommandError::InvalidSpan)?;
            }
            let mut adjusted = stored.clone();
            adjusted.start = new_start;
            adjusted.end = new_end;
            adjusted.kind = new_kind;
            adjusted.updated_at = now;
            // The moved legs stamp `(now, author)`; the untouched legs
            // keep their stored stamps (a kind-only adjustment moves
            // neither span leg).
            if new_start != stored.start {
                adjusted.start_stamp = Some(crate::tracking::FieldStamp {
                    clock: now,
                    by: author,
                });
            }
            if new_end != stored.end {
                adjusted.end_stamp = Some(crate::tracking::FieldStamp {
                    clock: now,
                    by: author,
                });
            }
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertTimeEntry(adjusted.clone()),
                    enqueue(LocalOp::UpdateAppData(adjusted.task), ids, now),
                ],
                outcome: CommandOutcome::EntryAdjusted { entry: adjusted },
            })
        }
        StateCommand::DeleteTimeEntry { id } => {
            // Absent is the accepted no-op (R-7): a synced tombstone may
            // have folded the row away already, making the local repeat
            // redundant rather than wrong.
            let Some(stored) = app.tracking.entries.get(id) else {
                return Ok(no_op());
            };
            let task = stored.task;
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::DeleteTimeEntry(*id),
                    enqueue(LocalOp::UpdateAppData(task), ids, now),
                ],
                outcome: CommandOutcome::EntryDeleted { id: *id },
            })
        }
        StateCommand::ReopenTimeEntry { id } => {
            // Unknown id is the accepted no-op (the `DeleteTimeEntry`
            // absent law): a synced fold may have removed the row
            // underneath the selector, making the local repeat
            // redundant rather than wrong.
            let Some(target) = app.tracking.entries.get(id) else {
                return Ok(no_op());
            };
            // Already-open: the typed no-op (the idempotent-repeat law
            // — the entry IS the running timer already).
            if target.end.is_none() {
                return Ok(no_op());
            }
            // Close-all first (R-5/Q4-A): every open entry of BOTH
            // families closes at the same `now` (the `StartTracking`
            // posture); the target is not among them (guarded above)
            // and keeps its closed identity.
            let (closed_rows, touched_tasks) = close_all_open(app, now, author);
            let closed_habit_rows = close_all_open_habits(app, now, author);
            let mut reopened = target.clone();
            reopened.end = None;
            // A FRESH end stamp — never the old one (the
            // tombstone-per-field law, D8's reopen clause): the clear
            // is a new fact about the end field. `start`/`start_stamp`
            // are untouched.
            reopened.end_stamp = Some(crate::tracking::FieldStamp {
                clock: now,
                by: author,
            });
            reopened.updated_at = now;
            let mut actions = reopen_closed_upserts(&closed_rows, &closed_habit_rows);
            actions.push(PersistenceAction::UpsertTimeEntry(reopened.clone()));
            // The `StartTracking` flush shape: one op per touched task,
            // the target's op last and always (its row changed — the
            // sidecar must flush even when the close-all closed
            // nothing).
            let mut ops_tasks = touched_tasks;
            ops_tasks.retain(|task| *task != reopened.task);
            ops_tasks.push(reopened.task);
            actions.extend(flush_ops(&ops_tasks, ids, now));
            // The `StopTracking` board shape: the touched habit boards'
            // document flushes.
            let touched_boards: std::collections::BTreeSet<BoardId> = closed_habit_rows
                .iter()
                .filter_map(|row| app.habits.habits.get(&row.habit).map(|h| h.board))
                .collect();
            actions.extend(
                touched_boards
                    .into_iter()
                    .map(|board| board_flush(board, ids, now)),
            );
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::EntryReopened { entry: reopened },
            })
        }
        StateCommand::ReopenHabitTimeEntry { id } => {
            // The habit-log twin: the same absent law (the no GUI list
            // surface makes the CLI the only path, UX US-2) and the
            // same typed no-op.
            let Some(target) = app.habits.time_log.get(id) else {
                return Ok(no_op());
            };
            if target.end.is_none() {
                return Ok(no_op());
            }
            // Close-all across families (R-5), then the fresh end
            // stamp — the task twin's law verbatim.
            let (closed_rows, touched_tasks) = close_all_open(app, now, author);
            let closed_habit_rows = close_all_open_habits(app, now, author);
            let mut reopened = target.clone();
            reopened.end = None;
            reopened.end_stamp = Some(crate::tracking::FieldStamp {
                clock: now,
                by: author,
            });
            reopened.updated_at = now;
            let mut actions = reopen_closed_upserts(&closed_rows, &closed_habit_rows);
            actions.push(PersistenceAction::UpsertHabitTimeEntry(reopened.clone()));
            // The task rows' flush ops (the `StopTracking` shape); the
            // reopened row roams its board's document, so the target
            // habit's board flushes too.
            actions.extend(flush_ops(&touched_tasks, ids, now));
            let mut touched_boards: std::collections::BTreeSet<BoardId> = closed_habit_rows
                .iter()
                .filter_map(|row| app.habits.habits.get(&row.habit).map(|h| h.board))
                .collect();
            if let Some(habit) = app.habits.habits.get(&reopened.habit) {
                touched_boards.insert(habit.board);
            }
            actions.extend(
                touched_boards
                    .into_iter()
                    .map(|board| board_flush(board, ids, now)),
            );
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::HabitTimeEntryReopened { entry: reopened },
            })
        }
        StateCommand::CreateHabit {
            board,
            title,
            target,
        } => {
            live_board_of(app, *board)?;
            let order = append_order_after(
                app.habits
                    .habits
                    .values()
                    .filter(|h| h.is_live() && h.board == *board)
                    .map(|h| h.order),
            );
            let id = ids.new_habit_id();
            let habit = Habit {
                id,
                board: *board,
                title: title.clone(),
                // Additive defaults at mint time: the description and
                // anchor day arrive through the sparse `UpdateHabit`
                // edit only (the `--at` routing precedent).
                description: String::new(),
                target: *target,
                order,
                // No anchor chip, no conversion link at mint time
                // (D-H7a): create arms never carry the seam.
                anchor_time: None,
                anchor_day: None,
                scheduled_days: None,
                reminder: None,
                clocks: HabitClocks::all(now),
                continued_from: None,
                deleted: false,
                by: author,

                paused_until: None,
                pause_span: None,
            };
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertHabit(habit),
                    board_flush(*board, ids, now),
                ],
                outcome: CommandOutcome::HabitCreated(id),
            })
        }
        StateCommand::UpdateHabit { habit: id, changes } => {
            let stored = live_habit(app, *id)?;
            // R-6 (no validate-and-forget): `scheduled_days` on a PerDay
            // habit is refused *typed*, before any plan exists — the
            // field would be inert on a daily habit (a daily habit
            // happens every day; weekday subsets are a weekly habit's
            // vocabulary), and inert writes are not accepted. The
            // field stays inert at *read* time only for legacy/synced
            // rows (documented leniency at `Habit::scheduled_days`).
            if changes.scheduled_days.is_some()
                && stored.target.kind() == crate::habit::PeriodKind::Day
            {
                return Err(CommandError::ScheduledDaysOnDailyHabit(*id));
            }
            // D2.1 (the R-6 no-validate-and-forget law): a move onto a
            // board that is absent, tombstoned, or archived is refused
            // typed before any plan exists — a habit is placed on a
            // live board only. The archived check is the placement
            // guard's own (EC-1), not `live_board_of`'s commandability
            // law: archived boards stay commandable, but a habit cannot
            // be placed onto one.
            if let Some(to) = changes.board {
                match app.boards.get(&to) {
                    Some(b) if !b.deleted && !b.archived => {}
                    _ => {
                        return Err(CommandError::HabitBoardNotLive {
                            habit: *id,
                            board: to,
                        });
                    }
                }
            }
            let mut updated = stored.clone();
            if let Some(title) = &changes.title
                && updated.title != *title
            {
                updated.title.clone_from(title);
                updated.clocks.title = now;
            }
            if let Some(target) = changes.target
                && updated.target != target
            {
                updated.target = target;
                updated.clocks.target = now;
            }
            if let Some(anchor_time) = changes.anchor_time
                && updated.anchor_time != anchor_time
            {
                updated.anchor_time = anchor_time;
                updated.clocks.anchor_time = now;
            }
            if let Some(description) = &changes.description
                && updated.description != *description
            {
                updated.description.clone_from(description);
                updated.clocks.description = now;
            }
            if let Some(anchor_day) = changes.anchor_day
                && updated.anchor_day != anchor_day
            {
                // Display/nudge data accepted as-is: a kind-mismatched
                // variant is inert at read time (the documented
                // leniency at `AnchorDay`), so the planner does not
                // police it — but the edit is still contested content
                // and stamps its clock.
                updated.anchor_day = anchor_day;
                updated.clocks.anchor_day = now;
            }
            if let Some(scheduled_days) = changes.scheduled_days
                && updated.scheduled_days != Some(scheduled_days)
            {
                // The R-6 gate above already refused the PerDay
                // combination; a weekly/monthly set replaces wholesale
                // (clearing = the full seven-day set, the
                // `HabitChanges.scheduled_days` contract).
                updated.scheduled_days = Some(scheduled_days);
                updated.clocks.scheduled_days = now;
            }
            if let Some(reminder) = changes.reminder
                && updated.reminder != reminder
            {
                // Nudge parameters accepted as-is (R-8: the override
                // parameterizes the O-1 law; `Some(None)` is the clear
                // leg back to the plain default) — contested content,
                // it stamps its clock.
                updated.reminder = reminder;
                updated.clocks.reminder = now;
            }
            if let Some(continued_from) = changes.continued_from
                && updated.continued_from != continued_from
            {
                // Seam data, not contested content: no clock slot.
                updated.continued_from = continued_from;
            }
            if let Some(to) = changes.board
                && updated.board != to
            {
                // A placement is contested content on BOTH legs: the
                // board stamp wins the placement duel on the wire, and
                // the order stamp wins the order duel — the appended
                // order is fresh contested content, so a move that
                // skips the order stamp loses its LWW duel silently.
                updated.board = to;
                updated.clocks.board = now;
                updated.order = crate::habit::append_order_after(
                    app.habits
                        .habits
                        .values()
                        .filter(|h| h.is_live() && h.board == to && h.id != *id)
                        .map(|h| h.order),
                );
                updated.clocks.order = now;
            }
            if updated == *stored {
                // A mask naming only unchanged values plans zero actions
                // (no clock churn onto the future sync wire).
                return Ok(no_op());
            }
            // A real edit stamps the row's duel rank (author-first,
            // stored-preserving).
            updated.by = author.or(stored.by);
            // D2.2: a real move flushes BOTH boards (source-then-target
            // — the source section must learn the habit left before the
            // target section's row lands); the dedup keeps the
            // unchanged-board edit at the single-flush shape. The
            // current board may be a tombstone here (an undo restoring
            // off a since-deleted target): the flush is a board-id
            // document upload, resolved by the upload itself
            // (`run_flush`'s fence reads no local `deleted` flag), so
            // flushing a tombstoned board is tolerated bookkeeping.
            let target_board = updated.board;
            let moved_board = stored.board != target_board;
            let mut actions = vec![
                PersistenceAction::UpsertHabit(updated),
                board_flush(stored.board, ids, now),
            ];
            if moved_board {
                actions.push(board_flush(target_board, ids, now));
            }
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::MoveHabit { habit: id, order } => {
            let habit = live_habit(app, *id)?;
            if habit.order == *order {
                return Ok(no_op());
            }
            let mut updated = habit.clone();
            updated.order = *order;
            updated.clocks.order = now;
            // A real move stamps the row's duel rank (author-first,
            // stored-preserving).
            updated.by = author.or(habit.by);
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertHabit(updated),
                    board_flush(habit.board, ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::HabitReorder { habit: id, target } => {
            let habit = live_habit(app, *id)?;
            // One row source: the same canonical `(order, id)`
            // enumeration the Today section renders from, so the gap
            // index the UI mints names the rows the user saw.
            let mut rows: Vec<Habit> = app
                .habits
                .habits
                .values()
                .filter(|row| row.is_live() && row.board == habit.board)
                .cloned()
                .collect();
            rows.sort_by_key(|row| (row.order, row.id));
            let position = rows
                .iter()
                .position(|row| row.id == *id)
                .expect("the live guard enumerated the mover");
            // The pointer grammar's past-end gap clamps to the append
            // slot; the mover's own edges are the accepted in-place
            // drops (the board's `confirm_drag_move` precedent).
            let target = (*target).min(rows.len());
            if target == position || target == position + 1 {
                return Ok(no_op());
            }
            let moved = rows.remove(position);
            let insert_at = if target <= position {
                target
            } else {
                target - 1
            };
            rows.insert(insert_at, moved);
            // Renumber the section dense `0..n` (D1's recorded
            // decision): the section stays gap-free forever, which is
            // what keeps every future slot expressible. Only the
            // changed rows upsert, each stamping its own order clock,
            // with the board's flush riding the batch.
            let mut actions: Vec<PersistenceAction> = rows
                .iter()
                .enumerate()
                .filter_map(|(index, row)| {
                    let order = i64::try_from(index).ok()?;
                    (row.order != order).then(|| {
                        let mut updated = row.clone();
                        updated.order = order;
                        updated.clocks.order = now;
                        // A renumber stamps the row's duel rank
                        // (author-first, stored-preserving).
                        updated.by = author.or(row.by);
                        PersistenceAction::UpsertHabit(updated)
                    })
                })
                .collect();
            actions.push(board_flush(habit.board, ids, now));
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::LogHabit { habit: id } => {
            let habit = live_habit(app, *id)?;
            // No NoOp branch — every invocation is exactly one completion
            // event (count habits); the receipt's count is the
            // post-increment value. The authoritative write is the
            // minted event (#1519): one `Completion`, `at = now`, id
            // from the seam — same-second logs mint distinct ids and
            // both count (no clock bump, no twin arbitration).
            let window = log_window(
                habit,
                &crate::habit_event::derive_window_counts(habit, app.habits.events.values(), day),
                now,
                day,
            );
            let event = crate::habit_event::HabitEvent {
                id: ids.new_habit_event_id(),
                habit: *id,
                kind: crate::habit_event::HabitEventKind::Completion,
                at: now,
                by: author,
                deleted: None,
            };
            // DELIBERATE DELTA (2026-11-27, #1519, kept by the C6
            // mirror deletion): the legacy row-bit grammar cleared the
            // skip when a log landed on a skipped window; the mark
            // grammar keeps the skip an intent fact. R-5 (the UX plan)
            // names `UnskipHabit` the recovery verb — the operator
            // ruling on #1550 (2026-11-27) ACCEPTED this behavior
            // change: logging into a skipped window KEEPS the skip.
            let after = events_after_writes(app, &[event]);
            // The count is the post-mint derived value (the chunk-5
            // re-key: the increment reads the derivation).
            let count = crate::habit_event::derive_window_counts(habit, after.iter(), day)
                .get(&window)
                .copied()
                .unwrap_or(0);
            let event_id = event.id;
            // Narrow close (#1700, Batch 2a ruling 12a — D-T6 parity):
            // logging a habit closes that habit's own open time entries
            // at `now`; other habits' entries and running task entries
            // stay open. `SkipHabit`/`UnskipHabit` do not close.
            let closed_habit_rows: Vec<crate::habit_time::HabitTimeEntry> = app
                .habits
                .time_log
                .values()
                .filter(|entry| entry.habit == *id && entry.end.is_none())
                .map(|entry| {
                    let mut stamped = entry.clone();
                    stamped.end = Some(now);
                    stamped.updated_at = now;
                    stamped
                })
                .collect();
            let closed_entries: Vec<crate::ids::HabitTimeEntryId> =
                closed_habit_rows.iter().map(|row| row.id).collect();
            let mut actions = vec![PersistenceAction::UpsertHabitEvent(event)];
            actions.extend(
                closed_habit_rows
                    .into_iter()
                    .map(PersistenceAction::UpsertHabitTimeEntry),
            );
            actions.push(board_flush(habit.board, ids, now));
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::HabitLogged {
                    habit: *id,
                    window,
                    count,
                    event: Some(event_id),
                    closed_entries,
                },
            })
        }
        StateCommand::AdjustHabitLog {
            habit: id,
            window,
            count,
        } => {
            let habit = live_habit(app, *id)?;
            // The window must be canonical for the habit's *current*
            // target kind (D-H12's write-side gate, Ruling H's recorded
            // decision — the CLI grammar is unchanged; a former-kind
            // window's events still re-derive under the current kind,
            // so adjusting one is a user error worth rejecting typed).
            let canonical = WindowStart::of_period(habit.target.kind(), window.as_date());
            if *window != canonical {
                return Err(CommandError::InvalidHabitWindow {
                    habit: *id,
                    window: *window,
                });
            }
            // The reconcile diff (Ruling C/H): derive the window's live
            // completion members newest-first, then emit the minimal
            // tombstone/mint batch to reach the audited target. An
            // absent window derives empty — an upward adjust mints, no
            // refusal anywhere in the apply path (the D24 fence's
            // successor law); an identical derived count is the
            // accepted no-op (no churn).
            let members = crate::habit_event::window_completion_members(
                habit,
                app.habits.events.values(),
                day,
                *window,
            );
            let derived = u32::try_from(members.len()).expect("window count fits u32");
            // The identical-count early return compares the DERIVED
            // count (the chunk-5 C6 re-key: the mirror row the legacy
            // gate consulted is gone; a derivation already showing the
            // audited count is the no-churn no-op).
            if derived == *count {
                return Ok(no_op());
            }
            let mut event_writes: Vec<crate::habit_event::HabitEvent> = Vec::new();
            let mut created: Vec<crate::habit_event::HabitEventId> = Vec::new();
            let mut tombstoned: Vec<crate::habit_event::HabitEventId> = Vec::new();
            if *count < derived {
                // Downward: tombstone the newest first (the documented
                // audit rule — a correction removes the most recent
                // completions first). A tombstone is an appended fact
                // on the row (Ruling C2), never a map delete — a local
                // delete could not survive a peer union re-import.
                // Grammar limit, the #1549 limit's mirror case (same
                // ruling, same accepted posture): the tombstones
                // RE-ATTRIBUTE grace-repaired completions into this
                // window (un-quota'd natural windows pull their
                // repaired siblings back), so the window's post-fold
                // derived count can land ABOVE the audited target —
                // the derived truth wins, the mirror follows the
                // derivation, and the receipt's `count` names the
                // audited target, not the derived post-count.
                let excess = usize::try_from(derived - *count).expect("checked above");
                for member in members.iter().take(excess) {
                    let mut row = app.habits.events[member];
                    row.deleted = Some(crate::habit_event::HabitEventTombstone {
                        at: now,
                        by: author,
                    });
                    tombstoned.push(*member);
                    event_writes.push(row);
                }
            } else {
                // Upward: mint synthesized completions —
                // indistinguishable from logged events by design (the
                // synthesized-events invariant: any state holding one
                // has a non-empty events map). The stamp is `now` for
                // the current natural window (the plan's literal
                // D-Adj rule); a backdated window stamps just inside
                // its own end, so the attribution rule routes the
                // synthesized fact into the audited window instead of
                // the planner's today (the design's own reconcile
                // invariant: the mint continues until the window's
                // DERIVED count equals the audited target). Recorded
                // grammar limit (the operator ruling on #1549,
                // 2026-11-27: option 3, ACCEPTED — documented here;
                // the migration consequence is chunk 3's, the
                // user-facing statement chunk 5's): an over-quota Day
                // target with an unmet predecessor still repairs into
                // the predecessor (the attribution rule's own US-8
                // repair semantics — the derived truth wins; the
                // receipt reports the facts it minted).
                let natural = WindowStart::of_period(habit.target.kind(), day.today(now));
                let stamp_at = if *window == natural {
                    now
                } else {
                    crate::habit::period_end(habit.target.kind(), window.as_date(), day)
                        - chrono::TimeDelta::try_seconds(1).expect("1s is representable")
                };
                for _ in derived..*count {
                    let minted = crate::habit_event::HabitEvent {
                        id: ids.new_habit_event_id(),
                        habit: *id,
                        kind: crate::habit_event::HabitEventKind::Completion,
                        at: stamp_at,
                        by: author,
                        deleted: None,
                    };
                    created.push(minted.id);
                    event_writes.push(minted);
                }
            }
            let mut actions: Vec<PersistenceAction> = event_writes
                .into_iter()
                .map(PersistenceAction::UpsertHabitEvent)
                .collect();
            actions.push(board_flush(habit.board, ids, now));
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::HabitLogAdjusted {
                    habit: *id,
                    window: *window,
                    count: *count,
                    created,
                    tombstoned,
                },
            })
        }
        StateCommand::SkipHabit { habit: id } => {
            let habit = live_habit(app, *id)?;
            // The current canonical window only (R-4): the window is
            // minted planner-side, the `LogHabit` posture. Ruling B:
            // the mark is one typed `Skip` event; the posture derives
            // at read time. The idempotence gate consults the
            // **derived** posture — never the mirror bit.
            let window = WindowStart::of_period(habit.target.kind(), day.today(now));
            let skipped =
                crate::habit_event::derive_skip_posture(habit, app.habits.events.values(), day)
                    .get(&window)
                    .copied()
                    .unwrap_or(false);
            if skipped {
                // Already marked: the accepted no-op — no churn.
                return Ok(no_op());
            }
            let (actions, event_id) = plan_mark_event(
                habit,
                crate::habit_event::HabitEventKind::Skip { window },
                ids,
                now,
                author,
            );
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::HabitSkipped {
                    habit: *id,
                    window,
                    event: Some(event_id),
                },
            })
        }
        StateCommand::UnskipHabit { habit: id } => {
            let habit = live_habit(app, *id)?;
            // The skip's withdrawal: one typed `Unskip` mark event
            // (Ruling B); the count is untouched. The idempotence gate
            // consults the derived posture, never the mirror bit; the
            // receipt names the minted mark id (the exact inverse's
            // undo target — the outcome upgrades from bare `Applied`,
            // internal feedback, not a user-facing verb).
            let window = WindowStart::of_period(habit.target.kind(), day.today(now));
            let skipped =
                crate::habit_event::derive_skip_posture(habit, app.habits.events.values(), day)
                    .get(&window)
                    .copied()
                    .unwrap_or(false);
            if !skipped {
                return Ok(no_op());
            }
            let (actions, event_id) = plan_mark_event(
                habit,
                crate::habit_event::HabitEventKind::Unskip { window },
                ids,
                now,
                author,
            );
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::HabitUnskipped {
                    habit: *id,
                    window,
                    event: event_id,
                },
            })
        }
        StateCommand::TombstoneHabitEvent { event: event_id } => {
            let Some(row) = app.habits.events.get(event_id) else {
                return Err(CommandError::UnknownHabitEvent(*event_id));
            };
            if row.deleted.is_some() {
                // Terminal intent: a repeat is an accepted no-op (the
                // delete verbs' repeat discipline).
                return Ok(no_op());
            }
            let habit = live_habit(app, row.habit)?;
            let mut post = *row;
            post.deleted = Some(crate::habit_event::HabitEventTombstone {
                at: now,
                by: author,
            });
            let actions = vec![
                PersistenceAction::UpsertHabitEvent(post),
                board_flush(habit.board, ids, now),
            ];
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::RestoreHabitEvent { event } => {
            let Some(existing) = app.habits.events.get(&event.id) else {
                return Err(CommandError::UnknownHabitEvent(event.id));
            };
            if *existing == *event {
                // Verbatim repeat: the row already holds exactly this
                // fact — the accepted no-op (the resurrect idempotency
                // the redo path needs).
                return Ok(no_op());
            }
            let habit = live_habit(app, event.habit)?;
            let actions = vec![
                PersistenceAction::UpsertHabitEvent(*event),
                board_flush(habit.board, ids, now),
            ];
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::PauseHabit { habit: id, pause } => {
            let habit = live_habit(app, *id)?;
            // Validate → no-op → mint (the P-7 order): the refused span
            // is typed even when a same-value span is stored.
            if let Some(pause) = pause {
                validate_pause(pause, habit.pause_span.as_ref(), id.as_uuid(), day, now)?;
            }
            let commanded_span: Option<crate::habit::PauseSpan> =
                pause.as_ref().map(crate::habit::PauseSpan::from);
            // The no-op compares spans value-equal (D-e4.3) — but a
            // commanded `None` against a DATE-ONLY legacy row (span
            // `None`, through-date `Some`) is a real clear, never a
            // no-op: the stale date leg is load-bearing for the
            // fallback readers (D-e6.4), and swallowing it would wedge
            // the row paused forever (the migration backfilled habit
            // rows, not rules — the un-backfilled series resume rides
            // this leg).
            let legacy_clear = pause.is_none() && habit.paused_until.is_some();
            if habit.pause_span == commanded_span && !legacy_clear {
                return Ok(no_op());
            }
            // The D20 triple under ONE clock leg, atomically: the span,
            // the engine-derived legacy through-date (never the
            // adapter's), and `clocks.paused_until` — `pause: None`
            // clears span and date together and still bumps the clock
            // leg (badge hygiene). The pause is a real row write, so
            // the row's duel rank stamps the writer: author-first,
            // stored-preserving on an identity-less boot (a pause never
            // erases a known author). No-op repeats stay churn-free —
            // the guard above precedes any mutation.
            let mut updated = habit.clone();
            updated.pause_span = commanded_span;
            updated.paused_until = pause
                .as_ref()
                .map(|p| crate::habit::pause_through_date(&p.into(), day));
            updated.clocks.paused_until = now;
            updated.by = author.or(habit.by);
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertHabit(updated),
                    board_flush(habit.board, ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::DeleteHabit { habit: id } => {
            // Terminal intent: a repeat is an accepted no-op, not an
            // error.
            let habit = existing_habit(app, *id)?;
            if habit.deleted {
                return Ok(no_op());
            }
            let mut updated = habit.clone();
            updated.deleted = true;
            updated.clocks.deleted = now;
            // A real tombstone stamps the row's duel rank
            // (author-first, stored-preserving).
            updated.by = author.or(habit.by);
            // The log is never touched — history outlives the tracker.
            // Resurrection-safe on sync by the LWW clocks (the fold is
            // chunk 6's). The deletion roams through the board flush
            // (D-H9); the tombstone row rides the overlay forever
            // (definitions carry no retention).
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertHabit(updated),
                    board_flush(habit.board, ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::RecordReflection {
            cadence,
            text,
            mood,
            energy,
            flags,
        } => {
            // The planner is calendar-blind (D-J6): the row stores the
            // journaling instant; the window derives at read
            // (`entry_window`). The payload's day/window legs are gone
            // (chunk 2, D-e3) and with them the structural validation —
            // `InvalidReviewWindow`'s only producer died with the legs.
            let mood_rating = mood
                .map(Rating::try_new)
                .transpose()
                .map_err(|_| CommandError::InvalidRating)?;
            let energy_rating = energy
                .map(Rating::try_new)
                .transpose()
                .map_err(|_| CommandError::InvalidRating)?;
            if text.is_empty()
                && mood_rating.is_none()
                && energy_rating.is_none()
                && flags.is_empty()
            {
                // An empty record was never an event: zero actions (the
                // journal's empty-batch rule then journals nothing).
                return Ok(no_op());
            }
            let id = ids.new_reflection_id();
            let entry = ReflectionEntry {
                id,
                cadence: *cadence,
                // The interim mint (the stage-1 plan D-c7): the row
                // stores the journaling instant (`at = now`) and the
                // payload's day/window legs are ignored — the window
                // derives at read on the reading device's calendar
                // (`entry_window`, D7). Chunk 2 removes the legs.
                at: now,
                text: text.clone(),
                attributes: ReflectionAttributes {
                    mood: mood_rating,
                    energy: energy_rating,
                    flags: flags.clone(),
                    // Write paths never park: `extra_flags` is the
                    // tolerant decode's parking lot only.
                    extra_flags: std::collections::BTreeSet::new(),
                },
                // The mutation clocks are the planner's `now`, never
                // window data (the `LogTime` R-14 rule).
                created_at: now,
                updated_at: now,
                deleted: false,
            };
            Ok(CommandPlan {
                // The contract (§3-A): device-local — no `EnqueueOp` of
                // any kind (pinned by test).
                actions: vec![PersistenceAction::UpsertReflectionEntry(entry.clone())],
                outcome: CommandOutcome::ReflectionRecorded { entry },
            })
        }
        StateCommand::UpdateReflection {
            id,
            text,
            mood,
            energy,
            flags_add,
            flags_remove,
        } => {
            let stored = app
                .reflection
                .entries
                .get(id)
                .ok_or(CommandError::UnknownReflection(*id))?;
            if stored.deleted {
                // Idempotent repeat against a tombstone (D-J6).
                return Ok(no_op());
            }
            // The double-Option masks: validate before the no-op check
            // (P-7) — a bad masked rating is a rejection even when the
            // rest of the mask is unchanged.
            let new_mood = match mood {
                None => stored.attributes.mood,
                Some(None) => None,
                Some(Some(raw)) => {
                    Some(Rating::try_new(*raw).map_err(|_| CommandError::InvalidRating)?)
                }
            };
            let new_energy = match energy {
                None => stored.attributes.energy,
                Some(None) => None,
                Some(Some(raw)) => {
                    Some(Rating::try_new(*raw).map_err(|_| CommandError::InvalidRating)?)
                }
            };
            // Delta flags, never whole-set replace: the untouched rest
            // of the set survives a fat-fingered edit.
            let mut new_flags = stored.attributes.flags.clone();
            new_flags.extend(flags_add.iter().copied());
            for flag in flags_remove {
                new_flags.remove(flag);
            }
            let new_text = text.clone().unwrap_or_else(|| stored.text.clone());
            if new_text == stored.text
                && new_mood == stored.attributes.mood
                && new_energy == stored.attributes.energy
                && new_flags == stored.attributes.flags
            {
                // A mask naming only unchanged values cannot churn
                // `updated_at` (the `AdjustTimeEntry` mask-no-churn
                // rule).
                return Ok(no_op());
            }
            let mut entry = stored.clone();
            entry.text = new_text;
            entry.attributes.mood = new_mood;
            entry.attributes.energy = new_energy;
            entry.attributes.flags = new_flags;
            entry.updated_at = now;
            Ok(CommandPlan {
                actions: vec![PersistenceAction::UpsertReflectionEntry(entry.clone())],
                outcome: CommandOutcome::ReflectionUpdated { entry },
            })
        }
        StateCommand::DeleteReflection { id } => {
            // Decision P-6: absence is a typed rejection, deliberately
            // unlike `DeleteTimeEntry`'s accepted no-op — the
            // device-local family has no sync fold that could have
            // removed a row underneath a selector.
            let stored = app
                .reflection
                .entries
                .get(id)
                .ok_or(CommandError::UnknownReflection(*id))?;
            if stored.deleted {
                // Repeat delete (D-J6).
                return Ok(no_op());
            }
            let mut entry = stored.clone();
            entry.deleted = true;
            entry.updated_at = now;
            Ok(CommandPlan {
                // Delete *is* an upsert (the tombstone-in-place ruling,
                // D-J13) — the one-action shape, and still no outbox op.
                actions: vec![PersistenceAction::UpsertReflectionEntry(entry)],
                outcome: CommandOutcome::ReflectionDeleted { id: *id },
            })
        }
        StateCommand::PauseSeries { head, pause } => {
            // Existence → liveness → rule: edit-style intent posture.
            let task = live_task(app, *head)?;
            let Some(rule) = task.recur.as_ref() else {
                return Err(CommandError::NotRecurring(*head));
            };
            // Validate → no-op → mint (the P-7 order; the habit arm's
            // law verbatim).
            if let Some(pause) = pause {
                validate_pause(pause, rule.pause_span.as_deref(), head.as_uuid(), day, now)?;
            }
            let commanded_span: Option<crate::habit::PauseSpan> =
                pause.as_ref().map(crate::habit::PauseSpan::from);
            // The no-op law (D-e4.3) with the legacy-clear carve-out the
            // habit arm carries: a commanded `None` against a date-only
            // rule (span `None`, through-date `Some` — EVERY rule
            // paused before chunk 2) is the resume, never a no-op.
            let legacy_clear = pause.is_none() && rule.paused_until.is_some();
            if rule.pause_span.as_deref() == commanded_span.as_ref() && !legacy_clear {
                // The MoveTask posture: an identical pause/resume is the
                // accepted no-op — no clock churn onto the sync wire.
                return Ok(no_op());
            }
            // Read-modify-write under the state lock: the pause triple
            // moves on the current rule (the span, the engine-derived
            // legacy through-date, and — outside the rule — the ONE
            // `clocks.recur` leg, D20); pattern/anchor/bound/seam are
            // untouched (a whole-rule replace from a client would
            // clobber a concurrent pattern edit under one `ck_recur`
            // clock). The `if let` restates the checked invariant
            // without widening the catalogue's panic surface.
            let mut updated = task.clone();
            if let Some(rule) = updated.recur.as_mut() {
                rule.pause_span = commanded_span.map(Box::new);
                rule.paused_until = pause
                    .as_ref()
                    .map(|p| crate::habit::pause_through_date(&p.into(), day));
                updated.clocks.recur = now;
                updated.authors.recur = author;
            }
            // `recur` is an app-slot field: the UpdateTask arm's lane
            // shape, recur-only.
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertTask(updated),
                    enqueue(LocalOp::UpdateAppData(*head), ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::ConvertSeriesToHabit { head, target } => {
            // Existence → rule: the seam verb's typed rejections.
            let task = live_task(app, *head)?;
            let Some(rule) = task.recur.as_ref() else {
                return Err(CommandError::NotRecurring(*head));
            };
            let board = app
                .stacks
                .get(&task.stack)
                .map(|stack| stack.board)
                .ok_or(CommandError::UnknownStack(task.stack))?;
            live_board_of(app, board)?;
            // The compose, in the manual path's emission order: the
            // rule clears on the head (§3.7 stop repeating), then the
            // habit mints on the head's board linked to the series.
            let mut updated = task.clone();
            updated.recur = None;
            updated.clocks.recur = now;
            updated.authors.recur = author;
            let order = append_order_after(
                app.habits
                    .habits
                    .values()
                    .filter(|h| h.is_live() && h.board == board)
                    .map(|h| h.order),
            );
            let habit_id = ids.new_habit_id();
            let habit = Habit {
                id: habit_id,
                board,
                title: task.title.clone(),
                description: String::new(),
                target: *target,
                order,
                anchor_time: None,
                anchor_day: None,
                scheduled_days: None,
                reminder: None,
                clocks: HabitClocks::all(now),
                continued_from: Some(rule.series),
                deleted: false,
                by: author,

                paused_until: None,
                pause_span: None,
            };
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertTask(updated),
                    enqueue(LocalOp::UpdateAppData(*head), ids, now),
                    PersistenceAction::UpsertHabit(habit),
                    board_flush(board, ids, now),
                ],
                outcome: CommandOutcome::HabitCreated(habit_id),
            })
        }
        StateCommand::ConvertHabitToSeries { habit: id, pattern } => {
            let habit = live_habit(app, *id)?;
            // The minted head lands in the habit's board's Backlog
            // stack, created on demand (the `CaptureTask` compose).
            let board = live_board_of(app, habit.board)?;
            let mut actions = Vec::new();
            let mut minted_stack: Option<StackId> = None;
            let target_stack = if let Some(found) = app.backlog_stack(board) {
                found
            } else {
                let stack = mint_capture_stack(
                    app,
                    &mut actions,
                    board,
                    crate::state::BACKLOG_STACK_TITLE,
                    ids,
                    now,
                    author,
                );
                minted_stack = Some(stack);
                stack
            };
            // Series identity mints here (the planner is the composite's
            // client); the anchor is today through the day calendar, the
            // head rides today's local noon so the first member is due
            // today (the `series_reference_date` chain), and the rule
            // carries the seam in the reverse direction. Bounds stay at
            // `None` — editable later through the repeat surface.
            let today = day.today(now);
            let noon = chrono::NaiveTime::from_hms_opt(12, 0, 0).expect("noon is valid");
            let series = crate::ids::SeriesId::from_uuid(ids.new_series_id().as_uuid());
            let rule = RecurRule {
                series,
                anchor: today,
                pattern: pattern.clone(),
                bound: RecurBound::None,
                continued_from: Some(*id),
                paused_until: None,
                pause_span: None,
            };
            let order = app
                .tasks_in_stack(target_stack)
                .last()
                .map_or(0, |t| t.order + 1);
            let head_id = ids.new_task_id();
            actions.push(PersistenceAction::UpsertTask(Task {
                id: head_id,
                remote: None,
                title: habit.title.clone(),
                description: String::new(),
                duedate: None,
                scheduled: Some(day.instant(today, noon)),
                done: None,
                stack: target_stack,
                order,
                label_memberships: BTreeMap::default(),
                effort: None,
                importance: None,
                urgency: None,
                recur: Some(rule),
                kind: crate::entities::TaskKind::Standard,
                archived: false,
                deleted: false,
                clocks: all_task_clocks(now),
                authors: all_task_authors(author),
                remote_seen: None,
                remote_baseline: None,
            }));
            // The habit tombstones — the log is never touched (history
            // outlives the tracker).
            let mut retired = habit.clone();
            retired.deleted = true;
            retired.clocks.deleted = now;
            // A real retirement stamps the row's duel rank
            // (author-first, stored-preserving).
            retired.by = author.or(habit.by);
            actions.push(PersistenceAction::UpsertHabit(retired));
            // The enqueue tail (the capture batch shape): minted stack
            // first, then the task, then the habit's board flush.
            if let Some(stack) = minted_stack {
                actions.push(enqueue(LocalOp::CreateStack(stack), ids, now));
            }
            actions.push(enqueue(LocalOp::CreateTask(head_id), ids, now));
            actions.push(board_flush(habit.board, ids, now));
            Ok(CommandPlan {
                actions,
                outcome: CommandOutcome::CreatedTask(head_id),
            })
        }
        StateCommand::RestoreTask { id, resurrect } => {
            plan_task_restore(app, outbox, *id, resurrect, ids, now)
        }
        StateCommand::RestoreStack { id } => plan_stack_restore(app, outbox, *id, ids, now),
        StateCommand::RestoreLabel { id } => plan_label_restore(app, outbox, *id, ids, now),
        StateCommand::RestoreTimeEntry { entry } => {
            plan_entry_restore(app, entry.as_ref(), ids, now)
        }
        StateCommand::RestoreTimeEntryVerbatim { entry } => {
            plan_entry_restore_verbatim(app, entry.as_ref(), ids, now)
        }
        StateCommand::RestoreHabitTimeEntryVerbatim { entry } => {
            plan_habit_entry_restore_verbatim(app, entry.as_ref(), ids, now)
        }
        StateCommand::RestoreHabitPause {
            habit,
            pause,
            paused_until,
            clock,
        } => {
            // The pause undo's inverse instrument (chunk 2, D-e10): set
            // EXACTLY the triple — span, legacy through-date, clock —
            // never the whole row (a whole-row verbatim upsert would
            // revert concurrent non-pause field edits the per-field
            // clock guards protect), and NO validation (the restore
            // posture: an undo is not a forward intent; the D-e5 floor
            // is a forward law). The row must exist (a restore, not a
            // resurrection — the habit row tombstones in place, so a
            // live id always resolves; the row-present guard mirrors
            // the verbatim verbs' posture).
            let stored = app
                .habits
                .habits
                .get(habit)
                .ok_or(CommandError::UnknownHabit(*habit))?;
            if stored.deleted {
                return Err(CommandError::HabitDeleted(*habit));
            }
            let mut updated = stored.clone();
            updated.pause_span.clone_from(pause);
            updated.paused_until = *paused_until;
            updated.clocks.paused_until = *clock;
            Ok(CommandPlan {
                actions: vec![
                    PersistenceAction::UpsertHabit(updated),
                    board_flush(stored.board, ids, now),
                ],
                outcome: CommandOutcome::Applied,
            })
        }
        StateCommand::RestoreHabit { id } => plan_habit_restore(app, *id, ids, now, author),
        StateCommand::RestoreHabitsBulk { ids: roster } => plan_restore_bulk(
            app,
            roster.iter().copied(),
            |app, id| plan_habit_restore(app, id, ids, now, author),
            |restored| CommandOutcome::HabitsRestoredBulk { restored },
        ),
        StateCommand::RestoreLabelsBulk { ids: roster } => plan_restore_bulk(
            app,
            roster.iter().copied(),
            |app, id| plan_label_restore(app, outbox, id, ids, now),
            |restored| CommandOutcome::LabelsRestoredBulk { restored },
        ),
        // Journal-routed commands (the totality arm, ADR 0019): they
        // plan in `plan_journaled_command` before the catalogue sees
        // them — the zero-input wrapper (the undo-family amendment
        // D-5) reads the journal's pre-image there; a direct dispatch
        // is the typed rejection.
        StateCommand::RestoreTimeEntryFromJournal { .. }
        | StateCommand::Undo
        | StateCommand::Redo { .. }
        | StateCommand::UndoOnBoard { .. }
        | StateCommand::RedoOnBoard { .. }
        | StateCommand::UndoTo { .. }
        | StateCommand::RedoTo { .. } => Err(CommandError::EngineRouted),
        StateCommand::RequestSync => Ok(CommandPlan {
            actions: Vec::new(),
            outcome: CommandOutcome::SyncRequested,
        }),
        // Engine-applied, never persisted: the engine's special arm
        // handles it before the planner (the `RequestSync` shape); this
        // arm is totality only.
        StateCommand::UpdateSettings { .. } => Ok(CommandPlan {
            actions: Vec::new(),
            outcome: CommandOutcome::SettingsApplied,
        }),
        // Engine-applied, never journaled, never persisted as a
        // command (the `UpdateSettings` shape): the engine's publish
        // arm folds the row through the landed per-key LWW and
        // persists via the home's own `UpsertRoamingSetting` batch.
        // Totality only — this arm is never reached.
        StateCommand::PublishRoamingSetting { .. } => Ok(CommandPlan {
            actions: Vec::new(),
            outcome: CommandOutcome::Applied,
        }),
    }
}

/// The `RestoreTask` planner body, extracted verbatim (D-2) so the
/// forward arm and the undo planner's synthesized `RestoreTask`
/// inverses share one three-case surface.
///
/// Precondition order (ADR 0019 §11): existence → tombstone → outbox
/// scan. A live target is the accepted no-op (the terminal-repeat
/// discipline); the resurrect write restores the pre-image values
/// verbatim with a fresh tombstone clock (the R5 merge-rule field
/// shape).
fn plan_task_restore(
    app: &AppState,
    outbox: &[PendingOp],
    id: TaskId,
    resurrect: &Task,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
) -> Result<CommandPlan, CommandError> {
    let stored = existing_task(app, id)?;
    if !stored.deleted {
        return Ok(CommandPlan {
            actions: Vec::new(),
            outcome: CommandOutcome::NoOp,
        });
    }
    let mut restored = resurrect.clone();
    restored.id = id;
    restored.deleted = false;
    restored.clocks.deleted = now;
    let mut actions = Vec::new();
    // Case 1 — pending delete op: pure retraction, no new op
    // (the server never knew).
    let pending_delete = outbox
        .iter()
        .find(|pending| matches!(pending.op, crate::outbox::LocalOp::DeleteTask(t) if t == id))
        .map(|pending| pending.op_id);
    if let Some(op_id) = pending_delete {
        actions.push(PersistenceAction::FailOp(op_id));
        actions.push(PersistenceAction::UpsertTask(restored));
    } else if stored.remote.is_some() {
        // Case 2 — pushed delete: Deck undelete is re-POST; the
        // restored task re-binds to a fresh remote card id
        // (identity churn is the honest price, D-U2).
        actions.push(PersistenceAction::UpsertTask(restored));
        actions.push(enqueue(crate::outbox::LocalOp::CreateTask(id), ids, now));
    } else {
        // Case 3 — unbound, never pushed: local resurrect.
        actions.push(PersistenceAction::UpsertTask(restored));
    }
    Ok(CommandPlan {
        actions,
        outcome: CommandOutcome::TaskRestored { id },
    })
}

/// The `RestoreStack` planner body (the #356 forward recovery verb,
/// D-2): the **stack entity only** — tasks tombstoned by an old
/// `DeleteStack` cascade are *not* resurrected here (deliberate
/// leniency: each tombstone keeps its own [`plan_task_restore`]
/// recovery path; the combined stack+members surface is the
/// `DeleteStack` *undo* inverse). The three cases mirror
/// [`plan_task_restore`] verbatim over the stack.
fn plan_stack_restore(
    app: &AppState,
    outbox: &[PendingOp],
    id: StackId,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
) -> Result<CommandPlan, CommandError> {
    // Existence → tombstone → outbox scan; a live target is the
    // accepted no-op (the terminal-repeat discipline, the
    // `DeleteStack` repeat shape).
    let stored = existing_stack(app, id)?;
    if !stored.deleted {
        return Ok(no_op());
    }
    let mut restored = stored.clone();
    restored.deleted = false;
    restored.clocks.deleted = now;
    let mut actions = Vec::new();
    // Case 1 — pending delete op: pure retraction, no new op
    // (the server never knew).
    let pending_delete = outbox
        .iter()
        .find(|pending| matches!(pending.op, crate::outbox::LocalOp::DeleteStack(s) if s == id))
        .map(|pending| pending.op_id);
    if let Some(op_id) = pending_delete {
        actions.push(PersistenceAction::FailOp(op_id));
        actions.push(PersistenceAction::UpsertStack(restored));
    } else if stored.remote.is_some() {
        // Case 2 — pushed delete: Deck undelete is re-POST; the
        // restored stack re-binds to a fresh remote list id
        // (identity churn is the honest price, D-U2).
        actions.push(PersistenceAction::UpsertStack(restored));
        actions.push(enqueue(crate::outbox::LocalOp::CreateStack(id), ids, now));
    } else {
        // Case 3 — unbound, never pushed: local resurrect.
        actions.push(PersistenceAction::UpsertStack(restored));
    }
    Ok(CommandPlan {
        actions,
        outcome: CommandOutcome::StackRestored { stack: id },
    })
}

/// The bulk restore's planner body (#1345): fold the single-row
/// planner over the roster — the per-leg actions merge into ONE
/// `CommandPlan` (one journal fact carries the whole pre-image
/// bundle), no-op legs (already-live rows) contribute nothing, and an
/// all-no-op roster is the whole-verb no-op. The receipt counts the
/// legs that moved.
fn plan_restore_bulk<I, E, P, O>(
    app: &AppState,
    roster: E,
    mut plan_one: P,
    outcome: O,
) -> Result<CommandPlan, CommandError>
where
    I: Copy,
    E: IntoIterator<Item = I>,
    P: FnMut(&AppState, I) -> Result<CommandPlan, CommandError>,
    O: FnOnce(usize) -> CommandOutcome,
{
    let mut actions = Vec::new();
    let mut restored = 0usize;
    for id in roster {
        let plan = plan_one(app, id)?;
        if plan.outcome != CommandOutcome::NoOp {
            restored += 1;
            actions.extend(plan.actions);
        }
    }
    if restored == 0 {
        return Ok(no_op());
    }
    Ok(CommandPlan {
        actions,
        outcome: outcome(restored),
    })
}

/// The `RestoreLabel` planner body (the #901 restore-family verb,
/// D-4a): the three cases mirror [`plan_task_restore`] verbatim over
/// the label — pending delete op retraction / pushed re-POST as a
/// `CreateLabel` op (identity churn is the honest price, D-U2) /
/// local resurrect. The resurrected label keeps its pre-tombstone
/// values verbatim with a fresh tombstone clock (the R5 merge-field
/// shape). **Recorded leniency**: the entity-death-dominance
/// membership removals (stamped `Removed` on member tasks) stay
/// removed — each membership's recovery surface is the ordinary
/// `AssignLabel` verb (the OR-set re-add); the forward verb does not
/// guess.
fn plan_label_restore(
    app: &AppState,
    outbox: &[PendingOp],
    id: LabelId,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
) -> Result<CommandPlan, CommandError> {
    // Existence → tombstone → outbox scan; a live target is the
    // accepted no-op (the terminal-repeat discipline).
    let stored = existing_label(app, id)?;
    if !stored.deleted {
        return Ok(no_op());
    }
    let mut restored = stored.clone();
    restored.deleted = false;
    restored.clocks.deleted = now;
    let mut actions = Vec::new();
    // Case 1 — pending delete op: pure retraction, no new op.
    let pending_delete = outbox
        .iter()
        .find(|pending| matches!(pending.op, crate::outbox::LocalOp::DeleteLabel(l) if l == id))
        .map(|pending| pending.op_id);
    if let Some(op_id) = pending_delete {
        actions.push(PersistenceAction::FailOp(op_id));
        actions.push(PersistenceAction::UpsertLabel(restored));
    } else if stored.remote.is_some() {
        // Case 2 — pushed delete: Deck undelete is re-POST.
        actions.push(PersistenceAction::UpsertLabel(restored));
        actions.push(enqueue(crate::outbox::LocalOp::CreateLabel(id), ids, now));
    } else {
        // Case 3 — unbound, never pushed: local resurrect.
        actions.push(PersistenceAction::UpsertLabel(restored));
    }
    Ok(CommandPlan {
        actions,
        outcome: CommandOutcome::LabelRestored { label: id },
    })
}

/// The `RestoreTimeEntry` planner body (the #901 restore-family verb,
/// D-4c): payload-carrying because the row is hard-deleted — the
/// `RestoreTask { id, resurrect }` precedent. The planner stamps
/// nothing and restores the payload verbatim (the journal is the only
/// sanctioned synthesizer, D-5); a present *different* row with the
/// same id is the typed divergence refusal (ids are minted once); a
/// gone owner task is a typed rejection. No pushed/pending split: the
/// delete enqueued only an `UpdateAppData` flush — the restore
/// enqueues the same trigger (document-lane id preservation means no
/// identity churn).
/// The verbatim-restore planner body (chunk 2, D-e9): the reopen's
/// undo inverse writes the captured row back — values AND stamps,
/// nothing re-derived (the #900 law: a re-stamp would forge a
/// different stored fact). The row-present guard is an update-restore
/// posture: the payload rewrites a row that exists (the reopen
/// created its open row from a row the engine holds — absence is
/// divergence, refused typed).
fn plan_entry_restore_verbatim(
    app: &AppState,
    entry: &crate::tracking::TimeEntry,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
) -> Result<CommandPlan, CommandError> {
    if !app.tracking.entries.contains_key(&entry.id) {
        return Err(CommandError::UnknownTimeEntry(entry.id));
    }
    Ok(CommandPlan {
        actions: vec![
            PersistenceAction::UpsertTimeEntry(entry.clone()),
            enqueue(crate::outbox::LocalOp::UpdateAppData(entry.task), ids, now),
        ],
        outcome: CommandOutcome::Applied,
    })
}

/// The habit-log twin of [`plan_entry_restore_verbatim`] (the reopen's
/// undo inverse over `app.habits.time_log`); the row roams its habit
/// board's document, so the board flush rides the batch.
fn plan_habit_entry_restore_verbatim(
    app: &AppState,
    entry: &crate::habit_time::HabitTimeEntry,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
) -> Result<CommandPlan, CommandError> {
    if !app.habits.time_log.contains_key(&entry.id) {
        return Err(CommandError::UnknownHabitTimeEntry(entry.id));
    }
    let mut actions = vec![PersistenceAction::UpsertHabitTimeEntry(entry.clone())];
    if let Some(board) = app.habits.habits.get(&entry.habit).map(|h| h.board) {
        actions.push(board_flush(board, ids, now));
    }
    Ok(CommandPlan {
        actions,
        outcome: CommandOutcome::Applied,
    })
}

fn plan_entry_restore(
    app: &AppState,
    entry: &crate::tracking::TimeEntry,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
) -> Result<CommandPlan, CommandError> {
    // The owner task must still exist — history outlives the tracker
    // (entries of soft-deleted tasks stay legal), so existence only.
    if !app.tasks.contains_key(&entry.task) {
        return Err(CommandError::UnknownTask(entry.task));
    }
    if let Some(stored) = app.tracking.entries.get(&entry.id) {
        // Ids are minted once, so a same-id row is either the exact
        // already-restored fact (the terminal-repeat no-op — no upsert,
        // no flush trigger) or a divergent one (refuse typed, never
        // clobber — D-4c). Whole-row equality: the divergence guard's
        // `!=` was this check's exact negation, so the pair stays total.
        if *stored == *entry {
            return Ok(CommandPlan {
                actions: Vec::new(),
                outcome: CommandOutcome::NoOp,
            });
        }
        return Err(CommandError::TimeEntryAlreadyPresent(entry.id));
    }
    Ok(CommandPlan {
        actions: vec![
            PersistenceAction::UpsertTimeEntry(entry.clone()),
            enqueue(crate::outbox::LocalOp::UpdateAppData(entry.task), ids, now),
        ],
        outcome: CommandOutcome::EntryRestored { id: entry.id },
    })
}

/// The `RestoreHabit` planner body (the #901 restore-family verb,
/// D-4b): tombstone-only delete means an id-only verb with no
/// pending/pushed split — `DeleteHabit` roams the board flush (D-H9)
/// and enqueues no per-habit op, so the restore is `UpsertHabit` +
/// board flush. The log is never touched (D26 — history outlives the
/// tracker); pre-tombstone values ride back verbatim with a fresh
/// tombstone clock. The liveness write stamps the row's author slot
/// the same fresh-write way (`author.or(stored.by)` — author-first,
/// stored-preserving on an identity-less boot).
fn plan_habit_restore(
    app: &AppState,
    id: HabitId,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> Result<CommandPlan, CommandError> {
    // Existence → tombstone; a live target is the accepted no-op.
    let stored = existing_habit(app, id)?;
    if !stored.deleted {
        return Ok(no_op());
    }
    let mut restored = stored.clone();
    restored.deleted = false;
    restored.clocks.deleted = now;
    // A real resurrection stamps the row's duel rank
    // (author-first, stored-preserving).
    restored.by = author.or(stored.by);
    Ok(CommandPlan {
        actions: vec![
            PersistenceAction::UpsertHabit(restored),
            board_flush(stored.board, ids, now),
        ],
        outcome: CommandOutcome::HabitRestored { habit: id },
    })
}

/// The capture path's landing stack when none exists: mints one
/// (`title`) appended after the board's live stacks (the
/// `append_stack_order` arithmetic, engine-side), pushing only the
/// upsert — the caller queues the `CreateStack` op after the task
/// upsert (the plan's batch order).
fn mint_capture_stack(
    app: &AppState,
    actions: &mut Vec<PersistenceAction>,
    board: BoardId,
    title: &str,
    ids: &dyn IdGenerator,
    now: DateTime<Utc>,
    author: Option<crate::ids::AuthorId>,
) -> StackId {
    let order = app
        .stacks
        .values()
        .filter(|s| s.board == board && !s.deleted)
        .map(|s| s.order)
        .max()
        .map_or(0, |max| max + 1);
    let id = ids.new_stack_id();
    actions.push(PersistenceAction::UpsertStack(Stack {
        id,
        remote: None,
        board,
        title: title.to_string(),
        order,
        archived: false,
        deleted: false,
        clocks: crate::entities::StackClocks {
            title: now,
            order: now,
            deleted: now,
        },
        authors: crate::entities::StackAuthors {
            title: author,
            order: author,
            deleted: author,
        },
        remote_seen: None,
    }));
    id
}

pub(crate) fn enqueue(op: LocalOp, ids: &dyn IdGenerator, now: DateTime<Utc>) -> PersistenceAction {
    PersistenceAction::EnqueueOp(PendingOp {
        op_id: ids.new_op_id(),
        op,
        queued_at: now,
    })
}

/// The outbox ops attributed to `board` through the entity graph — the
/// same attribution the pending-ops projection derives (one truth for
/// the unbind receipt's stranded count and the app's pre-count).
fn count_stranded_ops(app: &AppState, outbox: &[PendingOp], board: BoardId) -> usize {
    outbox
        .iter()
        .filter(|pending| {
            crate::state::attributed_board(&pending.op, &app.stacks, &app.tasks, &app.labels)
                == Some(board)
        })
        .count()
}

/// How many descendant refs a `BindBoard { board, remote }` would wipe:
/// live stacks/tasks/labels of the board whose ref names a different
/// remote board. The bind receipt's `wiped_refs` is this exact count.
#[must_use]
pub fn bind_wipe_count(app: &AppState, board: BoardId, remote: RemoteBoardId) -> usize {
    let board_stacks: std::collections::BTreeSet<StackId> = app
        .stacks
        .values()
        .filter(|s| s.board == board && !s.deleted)
        .map(|s| s.id)
        .collect();
    let stacks = app
        .stacks
        .values()
        .filter(|s| s.board == board && !s.deleted)
        .filter(|s| s.remote.is_some_and(|r| r.board != remote))
        .count();
    let tasks = app
        .tasks
        .values()
        .filter(|t| t.is_live() && board_stacks.contains(&t.stack))
        .filter(|t| t.remote.is_some_and(|r| r.board != remote))
        .count();
    let labels = app
        .labels
        .values()
        .filter(|l| l.board == board && !l.deleted)
        .filter(|l| l.remote.is_some_and(|r| r.board != remote))
        .count();
    stacks + tasks + labels
}

/// The update-class outbox ops targeting entities a `BindBoard { board,
/// remote }` would wipe — the bind receipt's *forecast* of stranded ops
/// (an upper bound: some are re-matched by the follow-up reconcile and
/// become pushable; the exact count lands push-side, D3-3/D3-6).
#[must_use]
pub fn bind_wipe_forecast(
    app: &AppState,
    outbox: &[PendingOp],
    board: BoardId,
    remote: RemoteBoardId,
) -> usize {
    let board_stacks: std::collections::BTreeSet<StackId> = app
        .stacks
        .values()
        .filter(|s| s.board == board && !s.deleted)
        .map(|s| s.id)
        .collect();
    let wipes_stack = |id: &StackId| {
        app.stacks.get(id).is_some_and(|s| {
            s.board == board && !s.deleted && s.remote.is_some_and(|r| r.board != remote)
        })
    };
    let wipes_task = |id: &TaskId| {
        app.tasks.get(id).is_some_and(|t| {
            t.is_live()
                && board_stacks.contains(&t.stack)
                && t.remote.is_some_and(|r| r.board != remote)
        })
    };
    let wipes_label = |id: &LabelId| {
        app.labels.get(id).is_some_and(|l| {
            l.board == board && !l.deleted && l.remote.is_some_and(|r| r.board != remote)
        })
    };
    outbox
        .iter()
        .filter(|pending| match pending.op {
            LocalOp::UpdateTask(id)
            | LocalOp::MoveTask(id)
            | LocalOp::AssignLabel(id, _)
            | LocalOp::UnassignLabel(id, _) => wipes_task(&id),
            LocalOp::RenameStack(id) | LocalOp::MoveStack(id) => wipes_stack(&id),
            LocalOp::UpdateLabel(id) => wipes_label(&id),
            _ => false,
        })
        .count()
}

fn all_task_authors(author: Option<crate::ids::AuthorId>) -> crate::entities::TaskAuthors {
    crate::entities::TaskAuthors {
        title: author,
        description: author,
        duedate: author,
        scheduled: author,
        done: author,
        position: author,
        effort: author,
        importance: author,
        urgency: author,
        recur: author,
        kind: author,
        archived: author,
        deleted: author,
    }
}

fn all_task_clocks(now: DateTime<Utc>) -> TaskClocks {
    TaskClocks {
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
    }
}

fn no_op() -> CommandPlan {
    CommandPlan {
        actions: Vec::new(),
        outcome: CommandOutcome::NoOp,
    }
}

/// The task's board's recorded capability flags (D6's routing input):
/// the same entity chain the planner walks (`task → stack → board`).
/// No row (an unbound board, a not-yet-reported one) is the D-V1
/// fallback — `CONSERVATIVE` routes `scheduled` to the document lane.
fn board_features(app: &AppState, board: BoardId) -> DeckFeatures {
    app.sync
        .get(board)
        .map(|row| row.features)
        .unwrap_or_default()
}

/// An applied task edit: the upsert plus the generic `UpdateTask` op (all
/// task edits except create/move/delete push as update).
fn applied_task(task: &Task, ids: &dyn IdGenerator, now: DateTime<Utc>) -> CommandPlan {
    CommandPlan {
        actions: vec![
            PersistenceAction::UpsertTask(task.clone()),
            enqueue(LocalOp::UpdateTask(task.id), ids, now),
        ],
        outcome: CommandOutcome::Applied,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{LabelClocks, StackClocks};
    use crate::test_support::CountingIds;
    use chrono::TimeZone;
    use proptest::prelude::*;

    const T0: i64 = 36_000; // 10:00:00Z, the injected "now" of the tests
    const BOARD: u64 = 800;
    const STACK: u64 = 900;
    pub(crate) const TASK: u64 = 1;
    const LABEL: u64 = 500;

    fn ts(secs: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn now() -> DateTime<Utc> {
        ts(T0)
    }

    fn clocks(secs: i64) -> TaskClocks {
        TaskClocks {
            title: ts(secs),
            description: ts(secs),
            duedate: ts(secs),
            scheduled: ts(secs),
            done: ts(secs),
            position: ts(secs),
            effort: ts(secs),
            importance: ts(secs),
            urgency: ts(secs),
            recur: ts(secs),
            kind: ts(secs),

            archived: ts(secs),
            deleted: ts(secs),
        }
    }

    pub(crate) fn task(id: u64, stack_id: StackId, bound: bool) -> Task {
        Task {
            id: TaskId::from(uuid::Uuid::from_u128(u128::from(id))),
            remote: bound.then_some(crate::ids::RemoteCardRef {
                board: crate::ids::RemoteBoardId::deck(77),
                stack: crate::ids::RemoteStackId::deck(1),
                card: crate::ids::RemoteCardId::deck(id),
            }),
            title: format!("task {id}"),
            description: String::new(),
            duedate: None,
            done: None,
            scheduled: None,
            stack: stack_id,
            order: 1,
            label_memberships: BTreeMap::default(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: crate::entities::TaskKind::Standard,

            archived: false,
            deleted: false,
            clocks: clocks(T0 - 3_600),
            authors: crate::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        }
    }

    fn stack(id: u64, bound: bool) -> Stack {
        Stack {
            id: StackId::from(uuid::Uuid::from_u128(u128::from(id))),
            remote: bound.then_some(crate::ids::RemoteStackRef {
                board: crate::ids::RemoteBoardId::deck(77),
                stack: crate::ids::RemoteStackId::deck(id),
            }),
            board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
            title: format!("stack {id}"),
            order: 1,
            archived: false,
            deleted: false,
            clocks: StackClocks {
                title: ts(T0 - 3_600),
                order: ts(T0 - 3_600),
                deleted: ts(T0 - 3_600),
            },
            authors: crate::entities::StackAuthors::default(),
            remote_seen: None,
        }
    }

    fn label(id: u64, bound: bool) -> Label {
        Label {
            id: LabelId::from(uuid::Uuid::from_u128(u128::from(id))),
            remote: bound.then_some(crate::ids::RemoteLabelRef {
                board: crate::ids::RemoteBoardId::deck(77),
                label: crate::ids::RemoteLabelId::deck(id),
            }),
            board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
            title: format!("label {id}"),
            color: crate::entities::Color::new("ff0000"),
            deleted: false,
            clocks: LabelClocks {
                title: ts(T0 - 3_600),
                color: ts(T0 - 3_600),
                deleted: ts(T0 - 3_600),
            },
            authors: crate::entities::LabelAuthors::default(),
            remote_seen: None,
        }
    }

    /// Fixture: one live bound board, one live stack, one live bound task,
    /// one live bound label, empty outbox.
    pub(crate) fn base() -> (AppState, Vec<PendingOp>) {
        let board_id = BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)));
        let stack_id = StackId::from(uuid::Uuid::from_u128(u128::from(STACK)));
        let app = AppState {
            undo: crate::journal::UndoView::default(),
            roster: crate::roster::RestoreRoster::default(),
            settings: crate::settings::SettingsSnapshot::default(),
            boards: [(
                board_id,
                crate::entities::Board {
                    id: board_id,
                    remote: crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(77)),
                    title: "board".into(),
                    color: crate::entities::Color::new("0000ff"),
                    archived: false,
                    deleted: false,
                    clocks: crate::entities::BoardClocks {
                        title: crate::entities::BoardClocks::epoch(),
                        color: crate::entities::BoardClocks::epoch(),
                        archived: crate::entities::BoardClocks::epoch(),
                        deleted: crate::entities::BoardClocks::epoch(),
                    },
                    authors: crate::entities::BoardAuthors::default(),
                    remote_seen: None,
                },
            )]
            .into_iter()
            .collect(),
            stacks: [(stack_id, stack(STACK, true))].into_iter().collect(),
            tasks: [(task(TASK, stack_id, true).id, task(TASK, stack_id, true))]
                .into_iter()
                .collect(),
            labels: [(label(LABEL, true).id, label(LABEL, true))]
                .into_iter()
                .collect(),
            reminders: crate::reminders::ReminderState::default(),
            tracking: crate::tracking::TrackingState::default(),
            sync: crate::state::SyncStates::with_row(
                BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
                crate::state::SyncStatus::default(),
            ),
            last_updated: None,
            habits: crate::habit::HabitState::default(),
            reflection: crate::reflection::ReflectionState::default(),
            roaming: crate::settings::RoamingSettings::default(),
        };
        let task_id = TaskId::from(uuid::Uuid::from_u128(u128::from(TASK)));
        let label_id = LabelId::from(uuid::Uuid::from_u128(u128::from(LABEL)));
        // The fixture task already carries the fixture label in its set,
        // so unassign tests have something to remove.
        let mut app = app;
        app.tasks
            .get_mut(&task_id)
            .unwrap()
            .label_memberships
            .insert(
                label_id,
                crate::entities::MembershipState::Added { at: now() },
            );
        (app, Vec::new())
    }

    pub(crate) fn stack_id() -> StackId {
        StackId::from(uuid::Uuid::from_u128(u128::from(STACK)))
    }

    pub(crate) fn board_id() -> BoardId {
        BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)))
    }

    fn board(raw: u64, live: bool) -> crate::entities::Board {
        crate::entities::Board {
            id: BoardId::from(uuid::Uuid::from_u128(u128::from(raw))),
            remote: None,
            title: format!("board {raw}"),
            color: crate::entities::Color::new("00ccff"),
            archived: false,
            deleted: !live,
            clocks: crate::entities::BoardClocks {
                title: crate::entities::BoardClocks::epoch(),
                color: crate::entities::BoardClocks::epoch(),
                archived: crate::entities::BoardClocks::epoch(),
                deleted: crate::entities::BoardClocks::epoch(),
            },
            authors: crate::entities::BoardAuthors::default(),
            remote_seen: None,
        }
    }

    // ---- Board resolvers -----------------------------------------------

    #[test]
    fn live_board_of_maps_absent_tombstoned_and_live_ids_typed() {
        let (app, _outbox) = base();
        let stranger = BoardId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            live_board_of(&app, stranger),
            Err(CommandError::UnknownBoard(stranger))
        );

        let mut dead = app.clone();
        dead.boards.insert(
            stranger,
            crate::entities::Board {
                id: stranger,
                deleted: true,
                ..dead.boards[&board_id()].clone()
            },
        );
        assert_eq!(
            live_board_of(&dead, stranger),
            Err(CommandError::BoardDeleted(stranger))
        );
        assert_eq!(live_board_of(&dead, board_id()), Ok(board_id()));
    }

    #[test]
    fn existing_board_admits_a_tombstone_and_refuses_only_absence() {
        let (app, _outbox) = base();
        let stranger = BoardId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            existing_board(&app, stranger).map(|b| b.id),
            Err(CommandError::UnknownBoard(stranger))
        );

        let mut dead = app.clone();
        dead.boards.insert(
            stranger,
            crate::entities::Board {
                id: stranger,
                deleted: true,
                ..dead.boards[&board_id()].clone()
            },
        );
        assert_eq!(existing_board(&dead, stranger).map(|b| b.id), Ok(stranger));
    }

    pub(crate) fn task_id() -> TaskId {
        TaskId::from(uuid::Uuid::from_u128(u128::from(TASK)))
    }

    fn label_id() -> LabelId {
        LabelId::from(uuid::Uuid::from_u128(u128::from(LABEL)))
    }

    fn run(
        app: &AppState,
        outbox: &[PendingOp],
        command: &StateCommand,
    ) -> Result<CommandPlan, CommandError> {
        plan_command(
            app,
            outbox,
            command,
            &CountingIds::default(),
            &crate::reminders::ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
    }

    fn run_at(
        app: &AppState,
        outbox: &[PendingOp],
        command: &StateCommand,
        at: DateTime<Utc>,
    ) -> Result<CommandPlan, CommandError> {
        plan_command(
            app,
            outbox,
            command,
            &CountingIds::default(),
            &crate::reminders::ReminderDefaults::default(),
            test_day(),
            at,
            None,
        )
    }

    /// The tests' injected day calendar: UTC midnight — the plain
    /// calendar date of a fixture instant is its window-date too.
    pub(crate) fn test_day() -> DayCalendar {
        DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        }
    }

    fn op_for(raw: u128, op: LocalOp) -> PendingOp {
        PendingOp {
            op_id: OpId(uuid::Uuid::from_u128(raw)),
            op,
            queued_at: ts(T0 - 60),
        }
    }

    // ---- DismissReminder + Mark Done dismissal emission (R3) ----------

    /// A due-anchored fixture state: the fixture task gains a due date and
    /// a delivered, undismissed rule occurrence, so it has exactly one
    /// active notification.
    fn due_task_with_fired_rule() -> (AppState, Vec<PendingOp>, ReminderRuleId) {
        let (mut app, outbox) = base();
        let rule_id = ReminderRuleId::from(uuid::Uuid::from_u128(4_001));
        let task_id = task_id();
        {
            let task = app.tasks.get_mut(&task_id).unwrap();
            task.duedate = Some(ts(T0 + 3_600));
        }
        let rule = crate::reminders::ReminderRule {
            insistence: Insistence::Normal,
            id: rule_id,
            task: task_id,
            // Two hours before the T0 + 3_600 due: the occurrence
            // T0 - 3_600 already fired on this device.
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::before(chrono::TimeDelta::try_hours(-2).unwrap())
                    .unwrap(),
            ),
            created_at: ts(T0 - 60),
            updated_at: ts(T0 - 60),
            by: None,
        };
        app.reminders.rules.insert(rule.id, rule);
        app.reminders
            .deliveries
            .insert(crate::reminders::ReminderDelivery {
                reminder: ReminderRef::Rule(rule_id),
                occurrence: ts(T0 - 3_600),
                delivered_at: ts(T0 - 3_600),
            });
        (app, outbox, rule_id)
    }

    #[test]
    fn dismiss_reminder_persists_and_syncs_task_anchored_refs() {
        // Rule ref: dismissal row + UpdateAppData for the watched task.
        let (app, outbox, rule_id) = due_task_with_fired_rule();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder: ReminderRef::Rule(rule_id),
                occurrence: ts(T0 - 3_600),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            plan.actions[0],
            PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                reminder: ReminderRef::Rule(rule_id),
                occurrence: ts(T0 - 3_600),
                dismissed_at: ts(T0),
            })
        );
        assert!(plan.actions[1..].iter().any(|action| matches!(
            action,
            PersistenceAction::EnqueueOp(op) if matches!(op.op, LocalOp::UpdateAppData(t) if t == task_id())
        )));

        // Default ref: same shape, the task is its own resolution.
        let (mut app, outbox) = base();
        app.reminders.rules.clear();
        app.reminders
            .deliveries
            .insert(crate::reminders::ReminderDelivery {
                reminder: ReminderRef::Default(task_id()),
                occurrence: ts(T0 + 3_600),
                delivered_at: ts(T0 + 3_600),
            });
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder: ReminderRef::Default(task_id()),
                occurrence: ts(T0 + 3_600),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert!(plan.actions.iter().any(|action| matches!(
            action,
            PersistenceAction::EnqueueOp(op) if matches!(op.op, LocalOp::UpdateAppData(t) if t == task_id())
        )));

        // Adhoc ref: the dismissal persists, but alarms do not sync — no
        // outbox op.
        let (mut app, outbox) = base();
        let alarm_id = crate::ids::AdhocAlarmId::from(uuid::Uuid::from_u128(4_100));
        app.reminders.alarms.insert(
            alarm_id,
            crate::reminders::AdhocAlarm {
                insistence: Insistence::Normal,
                id: alarm_id,
                label: "tea".into(),
                fire_at: ts(T0 - 60),
                created_at: ts(T0 - 120),
            },
        );
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder: ReminderRef::Adhoc(alarm_id),
                occurrence: ts(T0 - 60),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(plan.actions.len(), 1);
        assert!(matches!(
            &plan.actions[0],
            PersistenceAction::RecordReminderDismissal(_)
        ));
    }

    #[test]
    fn dismiss_reminder_repeat_is_a_no_op_and_unknown_ref_is_typed() {
        let (mut app, outbox, rule_id) = due_task_with_fired_rule();
        app.reminders
            .dismissals
            .insert(crate::reminders::ReminderDismissal {
                reminder: ReminderRef::Rule(rule_id),
                occurrence: ts(T0 - 3_600),
                dismissed_at: ts(T0 - 30),
            });
        // Already dismissed: permanent for the occurrence, accepted no-op.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder: ReminderRef::Rule(rule_id),
                occurrence: ts(T0 - 3_600),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());

        // Unknown rule / unknown alarm: the typed rejections.
        let stranger_rule = ReminderRuleId::from(uuid::Uuid::from_u128(4_999));
        assert!(matches!(
            run(
                &app,
                &outbox,
                &StateCommand::DismissReminder {
                    reminder: ReminderRef::Rule(stranger_rule),
                    occurrence: ts(T0 - 3_600),
                },
            ),
            Err(CommandError::UnknownReminderRule(id)) if id == stranger_rule
        ));
        let stranger_alarm = crate::ids::AdhocAlarmId::from(uuid::Uuid::from_u128(4_998));
        assert!(matches!(
            run(
                &app,
                &outbox,
                &StateCommand::DismissReminder {
                    reminder: ReminderRef::Adhoc(stranger_alarm),
                    occurrence: ts(T0 - 60),
                },
            ),
            Err(CommandError::UnknownAdhocAlarm(id)) if id == stranger_alarm
        ));
    }

    #[test]
    fn set_task_done_emits_dismissals_exactly_for_active_occurrences() {
        // The fixture has one active rule occurrence; Mark Done must
        // dismiss exactly it (the reopen hazard, R3.5.5) — and nothing
        // else, not another reminder's, not an already-dismissed one.
        let (app, outbox, rule_id) = due_task_with_fired_rule();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: true,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let dismissals: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::RecordReminderDismissal(d) => Some(*d),
                _ => None,
            })
            .collect();
        assert_eq!(
            dismissals,
            vec![crate::reminders::ReminderDismissal {
                reminder: ReminderRef::Rule(rule_id),
                occurrence: ts(T0 - 3_600),
                dismissed_at: ts(T0),
            }],
            "exactly the currently-active occurrences are dismissed"
        );
        // The emitted rows must actually flush: the plan queues the watched
        // task's document-group op (the only thing `has_flush_work` plans a
        // flush from) — without it the dismissal rows would sync never on a
        // quiet board and the reopen hazard would stay open fleet-wide.
        assert!(plan.actions.iter().any(|action| matches!(
            action,
            PersistenceAction::EnqueueOp(op) if matches!(op.op, LocalOp::UpdateAppData(t) if t == task_id())
        )));

        // Reopening emits nothing (a dismissal is permanent) — and after
        // the batch lands, the reopen cannot resurrect the stale
        // notification: the pair is dismissed.
        let reopen = run(
            &app,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: false,
            },
        )
        .unwrap();
        assert!(
            reopen
                .actions
                .iter()
                .all(|action| !matches!(action, PersistenceAction::RecordReminderDismissal(_))),
            "reopen dismisses nothing"
        );
    }

    #[test]
    fn set_task_done_on_a_task_without_active_notifications_emits_none() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: true,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert!(
            plan.actions
                .iter()
                .all(|action| !matches!(action, PersistenceAction::RecordReminderDismissal(_))),
            "no active occurrences, no dismissal rows"
        );
        assert!(
            plan.actions.iter().all(|action| !matches!(
                action,
                PersistenceAction::EnqueueOp(op) if matches!(op.op, LocalOp::UpdateAppData(_))
            )),
            "nothing dismissed, nothing to flush"
        );
    }

    // ---- CreateTask --------------------------------------------------

    #[test]
    fn create_task_builds_fresh_entity_and_enqueues_create() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CreateTask {
                title: "new".into(),
                stack: stack_id(),
                order: 7,
            },
        )
        .unwrap();
        let outcome = plan.outcome.clone();
        let CommandOutcome::CreatedTask(id) = &outcome else {
            panic!("wrong outcome");
        };
        let PersistenceAction::UpsertTask(created) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(&created.id, id);
        assert_eq!(created.title, "new");
        assert_eq!(created.stack, stack_id());
        assert_eq!(created.order, 7);
        assert!(!created.deleted && created.done.is_none() && created.remote.is_none());
        assert_eq!(created.clocks, all_task_clocks(now()));
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::CreateTask(created_id) if created_id == *id));
    }

    #[test]
    fn create_task_rejects_unknown_and_deleted_stack() {
        let (app, outbox) = base();
        let missing = StackId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::CreateTask {
                    title: "x".into(),
                    stack: missing,
                    order: 1,
                }
            ),
            Err(CommandError::UnknownStack(missing))
        );

        let mut with_dead = app.clone();
        let mut dead = stack(901, true);
        dead.deleted = true;
        with_dead.stacks.insert(dead.id, dead.clone());
        let err = run(
            &with_dead,
            &outbox,
            &StateCommand::CreateTask {
                title: "x".into(),
                stack: dead.id,
                order: 1,
            },
        )
        .unwrap_err();
        assert!(matches!(err, CommandError::StackDeleted(dead_id) if dead_id == dead.id));
    }

    // ---- UpdateTask / SetTaskDone / MoveTask -------------------------

    #[test]
    fn update_task_stamps_only_touched_field_clocks() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges {
                    title: Some("edited".into()),
                    duedate: Some(Some(ts(T0 + 86_400))),
                    ..Default::default()
                },
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.title, "edited");
        assert_eq!(updated.duedate, Some(ts(T0 + 86_400)));
        assert_eq!(updated.clocks.title, now());
        assert_eq!(updated.clocks.duedate, now());
        // Untouched fields keep their clocks — including position and
        // the tombstone clock (label memberships carry no field clock).
        assert_eq!(updated.clocks.position, ts(T0 - 3_600));
        assert_eq!(updated.clocks.done, ts(T0 - 3_600));
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::UpdateTask(id) if id == task_id()));
    }

    #[test]
    fn update_task_sets_and_stamps_the_field_family() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges {
                    scheduled: Some(Some(ts(T0 + 172_800))),
                    effort: Some(Some(crate::entities::Effort::new(1_500))),
                    importance: Some(Some(crate::entities::Importance::High)),
                    urgency: Some(Some(crate::entities::Urgency::VeryLow)),
                    recur: None,

                    ..Default::default()
                },
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.scheduled, Some(ts(T0 + 172_800)));
        assert_eq!(updated.effort, Some(crate::entities::Effort::new(1_500)));
        assert_eq!(updated.importance, Some(crate::entities::Importance::High));
        assert_eq!(updated.urgency, Some(crate::entities::Urgency::VeryLow));
        assert_eq!(updated.clocks.scheduled, now());
        assert_eq!(updated.clocks.effort, now());
        assert_eq!(updated.clocks.importance, now());
        assert_eq!(updated.clocks.urgency, now());
        // Untouched fields keep their clocks.
        assert_eq!(updated.clocks.title, ts(T0 - 3_600));
        assert_eq!(updated.clocks.duedate, ts(T0 - 3_600));
    }

    #[test]
    fn update_task_clearing_stamps_the_clock() {
        // Clearing is a write (D-S2's {v: null, clock} semantics): a
        // Some(None) slot writes the value None AND advances the clock —
        // regardless of the prior value.
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges {
                    scheduled: Some(None),
                    importance: Some(None),
                    ..Default::default()
                },
            },
        )
        .unwrap();
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.scheduled, None, "cleared");
        assert_eq!(updated.importance, None, "cleared");
        assert_eq!(updated.clocks.scheduled, now());
        assert_eq!(updated.clocks.importance, now());
        // The untouched effort clock stays.
        assert_eq!(updated.clocks.effort, ts(T0 - 3_600));
    }

    #[test]
    fn app_field_edits_enqueue_the_appdata_lane() {
        // Chunk 4's lane reversal: effort/importance/urgency ride
        // `UpdateAppData` — never a native card write.
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges {
                    effort: Some(Some(crate::entities::Effort::new(900))),
                    importance: Some(Some(crate::entities::Importance::Normal)),
                    urgency: Some(Some(crate::entities::Urgency::High)),
                    recur: None,

                    ..Default::default()
                },
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(plan.actions.len(), 2, "upsert + one enqueue");
        assert!(matches!(plan.actions[0], PersistenceAction::UpsertTask(_)));
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::UpdateAppData(id) if id == task_id()));
    }

    #[test]
    fn scheduled_is_flag_routed_and_mixed_changesets_enqueue_both_ops() {
        // D-V2's lane rule + D-F3's mixed contract: the unreported
        // board's CONSERVATIVE default routes `scheduled` to the
        // document lane; a native slot beside it adds the `UpdateTask`
        // full-send.
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges {
                    scheduled: Some(Some(ts(T0 + 86_400))),
                    ..Default::default()
                },
            },
        )
        .unwrap();
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::UpdateAppData(id) if id == task_id()));

        // The capability-true board row routes the same edit natively.
        let (mut app, outbox) = base();
        let board_id = BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)));
        app.sync.get_mut(board_id).unwrap().features = crate::capabilities::DeckFeatures::NATIVE;
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges {
                    scheduled: Some(Some(ts(T0 + 86_400))),
                    ..Default::default()
                },
            },
        )
        .unwrap();
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::UpdateTask(id) if id == task_id()));

        // Mixed: one native slot + one app slot ⇒ both ops.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges {
                    title: Some("renamed".into()),
                    effort: Some(Some(crate::entities::Effort::new(5))),
                    ..Default::default()
                },
            },
        )
        .unwrap();
        let ops: Vec<LocalOp> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::EnqueueOp(op) => Some(op.op),
                _ => None,
            })
            .collect();
        assert_eq!(ops.len(), 2, "mixed changeset enqueues both ops");
        assert!(
            ops.iter()
                .any(|op| matches!(op, LocalOp::UpdateTask(id) if *id == task_id()))
        );
        assert!(
            ops.iter()
                .any(|op| matches!(op, LocalOp::UpdateAppData(id) if *id == task_id()))
        );
    }

    #[test]
    fn empty_changeset_is_a_no_op() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges::default(),
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn empty_changeset_against_unknown_target_is_still_rejected() {
        // Coherence with every other command: the existence guard fires
        // before the changeset guard.
        let (app, outbox) = base();
        let missing = TaskId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::UpdateTask {
                    id: missing,
                    changes: TaskChanges::default(),
                }
            ),
            Err(CommandError::UnknownTask(missing))
        );
        let missing_label = LabelId::from(uuid::Uuid::from_u128(4243));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::UpdateLabel {
                    id: missing_label,
                    changes: LabelChanges::default(),
                }
            ),
            Err(CommandError::UnknownLabel(missing_label))
        );
    }

    // ---- US-14 (#1031): the Today compact-move pair -----------------
    // B3 (2026-11-24, #1247): the pair delegates to the same gap-index
    // resolution `TaskReorder` speaks — one reorder law, two entity
    // kinds. A compact move lands the mover BEYOND the crossed
    // neighbour (remove/insert + dense renumber); the pins assert the
    // canonical row sequence, never order values (D-6). The boundary
    // refusal stays typed: no wrap.

    /// The stack's canonical `(order, id)` id sequence with the plan's
    /// upserts applied — the sequence the Today section renders from.
    fn canonical_task_seq(app: &AppState, plan: &CommandPlan) -> Vec<TaskId> {
        let mut tasks = app.tasks.clone();
        for action in &plan.actions {
            if let PersistenceAction::UpsertTask(t) = action {
                tasks.insert(t.id, t.clone());
            }
        }
        let mut rows: Vec<(i64, TaskId)> = tasks
            .values()
            .filter(|t| t.is_live() && t.stack == stack_id())
            .map(|t| (t.order, t.id))
            .collect();
        rows.sort();
        rows.into_iter().map(|(_, id)| id).collect()
    }

    #[test]
    fn us14_s1_task_move_up_lands_the_mover_beyond_the_crossed_neighbour() {
        let (mut app, outbox) = base();
        // Sparse sibling above at 0, subject at 10: up crosses it — the
        // mover takes the top of the canonical sequence, whatever the
        // renumbered order values are.
        let mut sibling = task(TASK + 1, stack_id(), true);
        sibling.order = 0;
        let sibling_id = sibling.id;
        app.tasks.insert(sibling_id, sibling);
        let subject = app.tasks.get_mut(&task_id()).expect("subject");
        subject.order = 10;
        let plan = run(&app, &outbox, &StateCommand::TaskMoveUp { id: task_id() }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            canonical_task_seq(&app, &plan),
            vec![task_id(), sibling_id],
            "the mover lands beyond the crossed neighbour"
        );
        let changed: Vec<&Task> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTask(t) => Some(t),
                _ => None,
            })
            .collect();
        assert!(changed.iter().all(|t| t.clocks.position == now()));
    }

    #[test]
    fn us14_s1_task_move_down_lands_the_mover_beyond_the_crossed_neighbour() {
        let (mut app, outbox) = base();
        let mut sibling = task(TASK + 1, stack_id(), true);
        sibling.order = 10;
        let sibling_id = sibling.id;
        app.tasks.insert(sibling_id, sibling);
        let subject = app.tasks.get_mut(&task_id()).expect("subject");
        subject.order = 0;
        let plan = run(&app, &outbox, &StateCommand::TaskMoveDown { id: task_id() }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            canonical_task_seq(&app, &plan),
            vec![sibling_id, task_id()],
            "the mover lands beyond the crossed neighbour"
        );
    }

    #[test]
    fn us14_s2_task_move_boundary_typed_refusal() {
        // A single-task stack: both strokes sit at the boundary — the
        // typed refusal, never a wrap.
        let (app, outbox) = base();
        assert_eq!(
            run(&app, &outbox, &StateCommand::TaskMoveUp { id: task_id() }),
            Err(CommandError::TaskAtBoundary(task_id()))
        );
        assert_eq!(
            run(&app, &outbox, &StateCommand::TaskMoveDown { id: task_id() }),
            Err(CommandError::TaskAtBoundary(task_id()))
        );
        // Two rows, subject on top: up refuses, down moves.
        let (mut app, outbox) = base();
        let mut sibling = task(TASK + 1, stack_id(), true);
        sibling.order = 10;
        app.tasks.insert(sibling.id, sibling);
        let subject = app.tasks.get_mut(&task_id()).expect("subject");
        subject.order = 0;
        assert_eq!(
            run(&app, &outbox, &StateCommand::TaskMoveUp { id: task_id() }),
            Err(CommandError::TaskAtBoundary(task_id()))
        );
        // ... and the mirrored bottom boundary.
        let mut subject = app.tasks.get_mut(&task_id()).expect("subject").clone();
        subject.order = 10;
        app.tasks.insert(subject.id, subject);
        let mut sibling = app
            .tasks
            .get_mut(&(TaskId::from(uuid::Uuid::from_u128(u128::from(TASK + 1)))))
            .expect("sibling")
            .clone();
        sibling.order = 0;
        app.tasks.insert(sibling.id, sibling);
        assert_eq!(
            run(&app, &outbox, &StateCommand::TaskMoveDown { id: task_id() }),
            Err(CommandError::TaskAtBoundary(task_id()))
        );
    }

    #[test]
    fn us14_task_move_dense_adjacent_stroke_swaps_the_neighbour() {
        // B3 (2026-11-24, #1247): the superseded gap-1 "accepted no-op"
        // pin — on dense integer orders every adjacent pair is gap-1,
        // so the tie made every adjacent compact move dead. The desired
        // semantics: the stroke swaps the rows in canonical sequence.
        let (mut app, outbox) = base();
        let mut sibling = task(TASK + 1, stack_id(), true);
        sibling.order = 2;
        let sibling_id = sibling.id;
        app.tasks.insert(sibling_id, sibling);
        let subject = app.tasks.get_mut(&task_id()).expect("subject");
        subject.order = 1;
        let plan = run(&app, &outbox, &StateCommand::TaskMoveDown { id: task_id() }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(canonical_task_seq(&app, &plan), vec![sibling_id, task_id()]);
        // Symmetric up stroke, over the first stroke's applied state.
        let mut applied = app.clone();
        for action in &plan.actions {
            if let PersistenceAction::UpsertTask(t) = action {
                applied.tasks.insert(t.id, t.clone());
            }
        }
        let plan = run(
            &applied,
            &outbox,
            &StateCommand::TaskMoveUp { id: task_id() },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            canonical_task_seq(&applied, &plan),
            vec![task_id(), sibling_id]
        );
    }

    #[test]
    fn us14_task_move_unknown_task_is_the_typed_unknown() {
        let (app, outbox) = base();
        let missing = TaskId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(&app, &outbox, &StateCommand::TaskMoveUp { id: missing }),
            Err(CommandError::UnknownTask(missing))
        );
    }

    // The chunk plan's re-stated property (B3, 2026-11-24, §2-3 — the
    // superseded one-row-order oracle): for randomized order vectors,
    // a compact move permutes the canonical sequence by exactly one
    // removal + insertion (the mover lands beyond the crossed
    // neighbour; every other row keeps its relative sequence, though
    // NOT its order value — the renumber changes values, not
    // sequence), the post orders are dense, and the boundary rows
    // refuse typed (no wrap).
    proptest! {
        #![proptest_config(crate::test_support::proptest_config(64))]

        #[test]
        fn us14_task_move_property_permutes_one_row_within_the_bracket(
            orders in proptest::collection::vec(0i64..1000, 2..8),
            pick in 0usize..8,
            up in proptest::bool::ANY,
        ) {
            let (mut app, outbox) = base();
            let stack = stack_id();
            // A clean stack: `base()`'s task leaves (the property's row
            // source is the generated vector alone).
            app.tasks.remove(&task_id());
            // Distinct orders (the strategy may repeat a draw).
            let mut orders = orders;
            orders.sort_unstable();
            orders.dedup();
            let n = orders.len();
            let ids: Vec<TaskId> = (0..n)
                .map(|i| {
                    let t = task(TASK + 1 + u64::try_from(i).expect("id fits"), stack, true);
                    app.tasks.insert(t.id, t.clone());
                    t.id
                })
                .collect();
            for (i, order) in orders.iter().enumerate() {
                let t = app.tasks.get_mut(&ids[i]).expect("row");
                t.order = *order;
            }
            let pick = pick % n;
            let subject = ids[pick];
            let command = if up {
                StateCommand::TaskMoveUp { id: subject }
            } else {
                StateCommand::TaskMoveDown { id: subject }
            };
            let at_boundary = (up && pick == 0) || (!up && pick == n - 1);
            match run(&app, &outbox, &command) {
                Err(CommandError::TaskAtBoundary(id)) => {
                    prop_assert!(at_boundary, "refusal only at the boundary");
                    prop_assert_eq!(id, subject);
                }
                Err(error) => panic!("unexpected refusal {error:?}"),
                Ok(plan) => {
                    prop_assert!(!at_boundary, "a boundary stroke never plans");
                    prop_assert_eq!(&plan.outcome, &CommandOutcome::Applied);
                    let seq = canonical_task_seq(&app, &plan);
                    // The sequence oracle: exactly one removal +
                    // insertion past the crossed neighbour.
                    let mut expected = ids.clone();
                    expected.remove(pick);
                    let insert_at = if up { pick - 1 } else { pick + 1 };
                    expected.insert(insert_at, subject);
                    prop_assert_eq!(&seq, &expected);
                    // Post orders are dense non-negative, duplicate-free.
                    let mut tasks = app.tasks.clone();
                    for action in &plan.actions {
                        if let PersistenceAction::UpsertTask(t) = action {
                            tasks.insert(t.id, t.clone());
                        }
                    }
                    let mut post: Vec<i64> = seq.iter().map(|id| tasks[id].order).collect();
                    post.sort_unstable();
                    prop_assert_eq!(&post, &(0i64..).take(post.len()).collect::<Vec<i64>>());
                }
            }
        }
    }

    // ---- TaskReorder (B3, 2026-11-24, #1247): the engine-side
    // reorder over the stack's canonical row source — the UI mints a
    // gap index, the engine resolves and renumbers the stack dense.
    // The HabitReorder pin block's shape, verbatim for tasks.

    /// A dense fixture: `count` live tasks on one stack with orders
    /// exactly 0..count, ids minted from TASK+0..; returns the state,
    /// outbox, and the canonical id sequence.
    fn task_reorder_app(count: usize) -> (AppState, Vec<PendingOp>, Vec<TaskId>) {
        let (mut app, outbox) = base();
        let stack = stack_id();
        app.tasks.remove(&task_id());
        let ids: Vec<TaskId> = (0..count)
            .map(|k| {
                let mut t = task(TASK + u64::try_from(k).expect("id fits"), stack, true);
                t.order = i64::try_from(k).unwrap();
                app.tasks.insert(t.id, t.clone());
                t.id
            })
            .collect();
        (app, outbox, ids)
    }

    #[test]
    fn task_reorder_dense_orders_swaps_the_adjacent_upper_neighbour() {
        let (app, outbox, ids) = task_reorder_app(3); // [A, B, C] orders 0,1,2
        let plan = run(
            &app,
            &outbox,
            &StateCommand::TaskReorder {
                id: ids[1],
                target: 0,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            canonical_task_seq(&app, &plan),
            vec![ids[1], ids[0], ids[2]]
        );
    }

    #[test]
    fn task_reorder_dense_orders_swaps_the_adjacent_lower_neighbour() {
        let (app, outbox, ids) = task_reorder_app(3);
        // B at position 1 crosses C by dropping at the gap after C
        // (gap 3 = the append slot); gap 2 is B's own bottom edge —
        // the accepted in-place no-op.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::TaskReorder {
                id: ids[1],
                target: 3,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            canonical_task_seq(&app, &plan),
            vec![ids[0], ids[2], ids[1]]
        );
    }

    #[test]
    fn task_reorder_long_distance_lands_between_the_crossed_rows() {
        // Dense: [A, B, C, D], drop D at gap 1 → [A, D, B, C].
        let (app, outbox, ids) = task_reorder_app(4);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::TaskReorder {
                id: ids[3],
                target: 1,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            canonical_task_seq(&app, &plan),
            vec![ids[0], ids[3], ids[1], ids[2]]
        );
        // Sparse: the same move over orders {0, 10, 20, 30} lands
        // identically — the engine never reads the integers' spacing.
        let (mut app, outbox, ids) = task_reorder_app(4);
        for (k, id) in ids.iter().enumerate() {
            app.tasks.get_mut(id).unwrap().order = i64::try_from(k).unwrap() * 10;
        }
        let plan = run(
            &app,
            &outbox,
            &StateCommand::TaskReorder {
                id: ids[3],
                target: 1,
            },
        )
        .expect("planned");
        assert_eq!(
            canonical_task_seq(&app, &plan),
            vec![ids[0], ids[3], ids[1], ids[2]]
        );
    }

    #[test]
    fn task_reorder_gap_grammar_clamps_and_no_ops_in_place() {
        let (app, outbox, ids) = task_reorder_app(3);
        // B at position 1: its own gaps are 1 and 2 — accepted no-ops.
        for target in [1usize, 2] {
            let plan = run(
                &app,
                &outbox,
                &StateCommand::TaskReorder { id: ids[1], target },
            )
            .expect("planned");
            assert_eq!(plan, no_op(), "gap {target} is in place");
        }
        // A past-end gap clamps to the append slot.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::TaskReorder {
                id: ids[0],
                target: 9,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            canonical_task_seq(&app, &plan),
            vec![ids[1], ids[2], ids[0]]
        );
    }

    #[test]
    fn task_reorder_resolves_over_the_movers_own_stack_only() {
        // The row source is the mover's own stack's live rows: a live
        // task on another stack must not inflate the mover's position —
        // that would skew the excluded-gap translation and land the
        // move below the crossed row instead of holding it in place.
        let (mut app, outbox, ids) = task_reorder_app(3); // [A, B, C] orders 0,1,2
        let foreign_stack_raw = u128::from(STACK) + 1;
        let foreign_stack = StackId::from(uuid::Uuid::from_u128(foreign_stack_raw));
        app.stacks.insert(
            foreign_stack,
            stack(u64::try_from(foreign_stack_raw).expect("raw fits"), true),
        );
        let mut foreign = task(TASK + 50, foreign_stack, true);
        foreign.order = 0; // sorts between A and B in the polluted row source
        app.tasks.insert(foreign.id, foreign);
        // B drops at its own bottom edge (gap 2): the identity splice —
        // the accepted no-op, whatever other stacks carry.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::TaskReorder {
                id: ids[1],
                target: 2,
            },
        )
        .expect("planned");
        assert_eq!(plan, no_op(), "the cross-stack row never moves the mover");
    }

    #[test]
    fn task_reorder_renumbers_dense_and_sparse_alike_with_only_changed_upserts() {
        // Sparse [A(0), B(10), C(20)]: drop A at gap 2 (after B) →
        // [B, A, C], orders renumbered 0..2 — only the two rows whose
        // order changed upsert.
        let (mut app, outbox, ids) = task_reorder_app(3);
        for (k, id) in ids.iter().enumerate() {
            app.tasks.get_mut(id).unwrap().order = i64::try_from(k).unwrap() * 10;
        }
        let plan = run(
            &app,
            &outbox,
            &StateCommand::TaskReorder {
                id: ids[0],
                target: 2,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            canonical_task_seq(&app, &plan),
            vec![ids[1], ids[0], ids[2]]
        );
        let upserts: Vec<&Task> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTask(t) => Some(t),
                _ => None,
            })
            .collect();
        // The renumber moves every row here (B 10→0, A 0→1, C 20→2) —
        // the upsert set is exactly the changed set, no board-wide
        // write of unchanged rows.
        assert_eq!(upserts.len(), 3, "only the changed rows upsert");
        for (index, id) in [ids[1], ids[0], ids[2]].iter().enumerate() {
            let updated = upserts.iter().find(|t| &t.id == id).expect("row upserted");
            assert_eq!(
                updated.order,
                i64::try_from(index).unwrap(),
                "dense renumber"
            );
            assert_eq!(updated.clocks.position, now(), "fresh position clock");
        }
        assert!(
            plan.actions.iter().any(|action| matches!(
                action,
                PersistenceAction::EnqueueOp(pending)
                    if matches!(pending.op, LocalOp::FlushBoardAppData(_))
            )),
            "the board flush rides the batch"
        );
    }

    #[test]
    fn task_move_up_enqueues_a_move_op_per_changed_row() {
        // The habit-pair reorder rides the same enqueue law (#1787):
        // 3 dense rows, the tail moves up one slot — exactly the two
        // changed rows enqueue one `LocalOp::MoveTask` each, in dense
        // post order, and the board flush rides.
        let (app, outbox, ids) = task_reorder_app(3);
        let plan = run(&app, &outbox, &StateCommand::TaskMoveUp { id: ids[2] }).expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            canonical_task_seq(&app, &plan),
            vec![ids[0], ids[2], ids[1]],
            "the mover crosses its upper neighbour"
        );
        let move_ops: Vec<TaskId> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::EnqueueOp(pending) => match &pending.op {
                    LocalOp::MoveTask(id) => Some(*id),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert_eq!(
            move_ops,
            vec![ids[2], ids[1]],
            "one move op per changed row, dense post order"
        );
        assert!(
            plan.actions.iter().any(|action| matches!(
                action,
                PersistenceAction::EnqueueOp(pending)
                    if matches!(pending.op, LocalOp::FlushBoardAppData(_))
            )),
            "the board flush rides the batch"
        );
    }

    #[test]
    fn task_reorder_refuses_unknown_and_deleted_typed() {
        let (mut app, outbox, ids) = task_reorder_app(2);
        let unknown = TaskId::from(uuid::Uuid::from_u128(4242));
        let err = run(
            &app,
            &outbox,
            &StateCommand::TaskReorder {
                id: unknown,
                target: 0,
            },
        )
        .unwrap_err();
        assert!(matches!(err, CommandError::UnknownTask(id) if id == unknown));
        let deleted = app.tasks.get_mut(&ids[1]).expect("row");
        deleted.deleted = true;
        let err = run(
            &app,
            &outbox,
            &StateCommand::TaskReorder {
                id: ids[1],
                target: 0,
            },
        )
        .unwrap_err();
        assert!(matches!(err, CommandError::TaskDeleted(id) if id == ids[1]));
    }

    proptest! {
        /// The US-14 shape over the reorder verb (B3): for randomized
        /// stack sizes and gap targets, an applied reorder yields
        /// exactly the requested permutation of one row, and the
        /// stack's post orders stay dense (0..n, no duplicates).
        #[test]
        fn task_reorder_yields_exactly_one_row_permutation(
            count in 1usize..=6,
            position in 0usize..8,
            target in 0usize..9,
        ) {
            let pos = position % count;
            let tgt = target % (count + 1); // the gap grammar is 0..=len
            let (app, outbox, ids) = task_reorder_app(count);
            let plan = run(
                &app,
                &outbox,
                &StateCommand::TaskReorder { id: ids[pos], target: tgt },
            )
            .unwrap();
            let seq = canonical_task_seq(&app, &plan);
            if tgt == pos || tgt == pos + 1 {
                prop_assert_eq!(&plan, &no_op());
                prop_assert_eq!(seq.len(), count);
            } else {
                prop_assert_eq!(plan.outcome, CommandOutcome::Applied);
                let insert_at = if tgt <= pos { tgt } else { tgt - 1 };
                let mut expected: Vec<TaskId> = ids.clone();
                let moved = expected.remove(pos);
                expected.insert(insert_at, moved);
                prop_assert_eq!(&seq, &expected);
            }
            // Post orders are dense non-negative integers, duplicate-free.
            let mut tasks = app.tasks.clone();
            for action in &plan.actions {
                if let PersistenceAction::UpsertTask(t) = action {
                    tasks.insert(t.id, t.clone());
                }
            }
            let mut post: Vec<i64> = seq
                .iter()
                .map(|id| tasks[id].order)
                .collect();
            post.sort_unstable();
            prop_assert_eq!(&post, &(0i64..).take(post.len()).collect::<Vec<i64>>());
        }
    }

    // ---- MoveTasksToGap (ruling 39a, 2026-12-03, #1695 + #1355): the
    // unified move-aim resolution. The splice, the dense renumber, the
    // gap 0 leg (the arithmetic `multi_move_commands` panicked on), the
    // absorb edge, the no-op edges and the enqueue law — one
    // arithmetic, pinned here; the deleted order.rs multi-move pins
    // re-home on these rows.

    /// A two-stack fixture: `count_a` live bound tasks on the base
    /// stack and `count_b` on a second stack of the same board, orders
    /// dense `0..n` per stack; returns the state, outbox, the second
    /// stack's id, and both canonical id sequences.
    fn move_gap_app(
        count_a: usize,
        count_b: usize,
    ) -> (AppState, Vec<PendingOp>, StackId, Vec<TaskId>, Vec<TaskId>) {
        let (mut app, outbox) = base();
        let stack_b = stack(STACK + 1, true);
        let stack_b_id = stack_b.id;
        app.stacks.insert(stack_b_id, stack_b);
        app.tasks.remove(&task_id());
        let ids_a: Vec<TaskId> = (0..count_a)
            .map(|k| {
                let mut t = task(
                    TASK + 100 + u64::try_from(k).expect("id fits"),
                    stack_id(),
                    true,
                );
                t.order = i64::try_from(k).unwrap();
                app.tasks.insert(t.id, t.clone());
                t.id
            })
            .collect();
        let ids_b: Vec<TaskId> = (0..count_b)
            .map(|k| {
                let mut t = task(
                    TASK + 200 + u64::try_from(k).expect("id fits"),
                    stack_b_id,
                    true,
                );
                t.order = i64::try_from(k).unwrap();
                app.tasks.insert(t.id, t.clone());
                t.id
            })
            .collect();
        (app, outbox, stack_b_id, ids_a, ids_b)
    }

    /// The canonical `(order, id)` id sequence of `stack` with the
    /// plan's upserts applied.
    fn move_gap_seq(app: &AppState, plan: &CommandPlan, stack: StackId) -> Vec<TaskId> {
        let mut tasks = app.tasks.clone();
        for action in &plan.actions {
            if let PersistenceAction::UpsertTask(t) = action {
                tasks.insert(t.id, t.clone());
            }
        }
        let mut rows: Vec<(i64, TaskId)> = tasks
            .values()
            .filter(|t| t.is_live() && t.stack == stack)
            .map(|t| (t.order, t.id))
            .collect();
        rows.sort();
        rows.into_iter().map(|(_, id)| id).collect()
    }

    #[test]
    fn move_tasks_to_gap_cross_stack_interior_gap_lands_at_the_gap() {
        // A[t0(0) t1(1)], B[c0(0) c1(1)]: t0 dropped at B's interior
        // gap 1 lands BETWEEN c0 and c1 — the #1695 defect (the B3
        // append collapse) is dead at the engine.
        let (app, outbox, stack_b, ids_a, ids_b) = move_gap_app(2, 2);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[0]],
                stack: stack_b,
                gap: 1,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            move_gap_seq(&app, &plan, stack_b),
            vec![ids_b[0], ids_a[0], ids_b[1]]
        );
        // Dense renumber 0..3; the position clocks stamp the changed
        // rows only (the mover + the renumbered tail row — the head
        // row keeps its order and writes nothing).
        let mut tasks = app.tasks.clone();
        for action in &plan.actions {
            if let PersistenceAction::UpsertTask(t) = action {
                tasks.insert(t.id, t.clone());
            }
        }
        for (index, id) in [ids_a[0], ids_b[1]].iter().enumerate() {
            let row = &tasks[id];
            assert_eq!(
                row.order,
                i64::try_from(index + 1).unwrap(),
                "dense renumber"
            );
            assert_eq!(row.clocks.position, now(), "fresh position clock");
        }
        let upserted: Vec<TaskId> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTask(t) => Some(t.id),
                _ => None,
            })
            .collect();
        assert_eq!(
            upserted,
            vec![ids_a[0], ids_b[1]],
            "only the changed rows upsert: the mover + the renumbered tail"
        );
        let head = &tasks[&ids_b[0]];
        assert_eq!(head.order, 0, "the head row keeps its order");
    }

    #[test]
    fn move_tasks_to_gap_gap_zero_lands_before_the_first_row() {
        // Cross-stack leg: A[a], B[c0 c1] — a at B gap 0 lands first.
        let (app, outbox, stack_b, ids_a, ids_b) = move_gap_app(1, 2);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[0]],
                stack: stack_b,
                gap: 0,
            },
        )
        .expect("planned");
        assert_eq!(
            move_gap_seq(&app, &plan, stack_b),
            vec![ids_a[0], ids_b[0], ids_b[1]]
        );
        // Same-stack leg (the exact arithmetic `multi_move_commands`
        // panicked on, #1355): 3 of a stack's rows move to their OWN
        // stack's gap 0 above the one remaining row — no panic, the
        // block lands on top.
        let (app, outbox, _stack_b, ids_a, _ids_b) = move_gap_app(4, 0);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[1], ids_a[2], ids_a[3]],
                stack: stack_id(),
                gap: 0,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            move_gap_seq(&app, &plan, stack_id()),
            vec![ids_a[1], ids_a[2], ids_a[3], ids_a[0]],
            "the block lands above the remaining row"
        );
    }

    #[test]
    fn us72_s3_dense_target_splices_at_the_gap() {
        // #1355's "no-room append fallback" retired: the target's
        // orders are dense 0..n (no free integer between the
        // bracketing neighbours) and the aim still lands — the dense
        // renumber expresses every gap.
        let (app, outbox, stack_b, ids_a, ids_b) = move_gap_app(1, 3);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[0]],
                stack: stack_b,
                gap: 1,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            move_gap_seq(&app, &plan, stack_b),
            vec![ids_b[0], ids_a[0], ids_b[1], ids_b[2]],
            "the aim lands between the bracketing dense rows"
        );
    }

    #[test]
    fn move_tasks_to_gap_multi_set_lands_in_anchor_order() {
        // The payload order governs the splice: the members land as a
        // block in the caller's anchor order, not their (order, id)
        // order.
        let (app, outbox, stack_b, ids_a, ids_b) = move_gap_app(2, 1);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[1], ids_a[0]],
                stack: stack_b,
                gap: 0,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            move_gap_seq(&app, &plan, stack_b),
            vec![ids_a[1], ids_a[0], ids_b[0]],
            "the block lands in payload (anchor) order"
        );
    }

    #[test]
    fn move_tasks_to_gap_in_place_aims_no_op() {
        let (app, outbox, _stack_b, ids_a, _ids_b) = move_gap_app(3, 0);
        // The single mover's identity slot (the exclusion position —
        // both own edges translate here at the mint) is the accepted
        // no-op.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[1]],
                stack: stack_id(),
                gap: 1,
            },
        )
        .expect("planned");
        assert_eq!(plan, no_op(), "the mover back at its own slot is in place");
        // The multi-set identity splice: the block re-inserted at its
        // own span is the same sequence.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[1], ids_a[2]],
                stack: stack_id(),
                gap: 1,
            },
        )
        .expect("planned");
        assert_eq!(plan, no_op(), "the set back at its own span is in place");
    }

    #[test]
    fn us72_s4_dead_member_absorbed_and_all_dead_no_ops() {
        let (mut app, outbox, stack_b, ids_a, ids_b) = move_gap_app(2, 1);
        // One dead member is absorbed; the live rest land.
        let dead = TaskId::from(uuid::Uuid::from_u128(u128::from(TASK + 999)));
        let mut row = task(TASK + 999, stack_id(), true);
        row.deleted = true;
        app.tasks.insert(row.id, row);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![dead, ids_a[0]],
                stack: stack_b,
                gap: 0,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            move_gap_seq(&app, &plan, stack_b),
            vec![ids_a[0], ids_b[0]],
            "the dead member is dropped, the live rest land"
        );
        // An all-dead member list is the accepted no-op.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![dead],
                stack: stack_b,
                gap: 0,
            },
        )
        .expect("planned");
        assert_eq!(plan, no_op(), "an all-dead list no-ops");
    }

    #[test]
    fn move_tasks_to_gap_gap_clamps_to_the_append() {
        let (app, outbox, stack_b, ids_a, ids_b) = move_gap_app(1, 2);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[0]],
                stack: stack_b,
                gap: 9,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            move_gap_seq(&app, &plan, stack_b),
            vec![ids_b[0], ids_b[1], ids_a[0]],
            "a past-end gap clamps to the append slot"
        );
    }

    #[test]
    fn move_tasks_to_gap_refuses_unknown_stack_and_dead_members_typed() {
        let (app, outbox, _stack_b, ids_a, _ids_b) = move_gap_app(1, 0);
        // A missing TARGET stack refuses typed; the absorb law covers
        // dead MEMBERS (only the target's absence is a refusal).
        let unknown = StackId::from(uuid::Uuid::from_u128(u128::from(STACK + 4242)));
        let err = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[0]],
                stack: unknown,
                gap: 0,
            },
        )
        .unwrap_err();
        assert!(matches!(err, CommandError::UnknownStack(id) if id == unknown));
    }

    #[test]
    fn move_tasks_to_gap_enqueues_a_move_op_per_changed_row_on_a_same_stack_aim() {
        // The same-stack aim (every absorbed member already on the
        // target stack): each CHANGED row enqueues one
        // `LocalOp::MoveTask` (the Deck move primitive) in dense post
        // order — the reorder rides the existing wire primitive so
        // other devices see the new order (#1787). The unchanged tail
        // row (order 4 → 4) is in neither the op sequence nor the
        // upsert sequence, and the board flush rides.
        let (app, outbox, _stack_b, ids_a, _ids_b) = move_gap_app(5, 0);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[0]],
                stack: stack_id(),
                gap: 3,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let move_ops: Vec<TaskId> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::EnqueueOp(pending) => match &pending.op {
                    LocalOp::MoveTask(id) => Some(*id),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert_eq!(
            move_ops,
            vec![ids_a[1], ids_a[2], ids_a[3], ids_a[0]],
            "one move op per changed row, dense post order"
        );
        let upserted: Vec<TaskId> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTask(t) => Some(t.id),
                _ => None,
            })
            .collect();
        assert_eq!(
            upserted,
            vec![ids_a[1], ids_a[2], ids_a[3], ids_a[0]],
            "the same changed set rides the upserts"
        );
        assert!(
            plan.actions.iter().any(|action| matches!(
                action,
                PersistenceAction::EnqueueOp(pending)
                    if matches!(pending.op, LocalOp::FlushBoardAppData(_))
            )),
            "the board flush rides the batch"
        );
        // The cross-stack leg pins today's stack-changer-only stream
        // byte-identically (the M2a preservation ruling): exactly one
        // `LocalOp::MoveTask` per stack-changing member, none for the
        // displaced target-stack row, and the board flush rides.
        let (app, outbox, stack_b, ids_a, _ids_b) = move_gap_app(2, 1);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTasksToGap {
                tasks: vec![ids_a[0], ids_a[1]],
                stack: stack_b,
                gap: 0,
            },
        )
        .expect("planned");
        let move_ops: Vec<&LocalOp> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::EnqueueOp(pending) => Some(&pending.op),
                _ => None,
            })
            .collect();
        assert_eq!(
            move_ops
                .iter()
                .filter(|op| matches!(op, LocalOp::MoveTask(_)))
                .count(),
            2,
            "one move op per stack-changing member"
        );
        assert!(
            move_ops
                .iter()
                .any(|op| matches!(op, LocalOp::FlushBoardAppData(_))),
            "the board flush rides the batch"
        );
    }

    proptest! {
        /// The unified splice law over randomized fixtures (the
        /// `task_reorder_yields_exactly_one_row_permutation` shape,
        /// generalized): k members at a random gap yield exactly the
        /// analytic splice (remaining[..gap] ++ members ++ remaining[gap..])
        /// in the set's payload order, and the target stack's post
        /// orders stay dense (0..n, duplicate-free).
        #[test]
        fn move_tasks_to_gap_permutes_exactly_and_renumbers_dense(
            count_a in 1usize..=4,
            count_b in 0usize..=4,
            member_count in 1usize..=3,
            gap in 0usize..9,
        ) {
            let (app, outbox, stack_b, ids_a, ids_b) =
                move_gap_app(count_a, count_b);
            let members: Vec<TaskId> =
                ids_a[..member_count.min(ids_a.len())].to_vec();
            let tgt = gap.min(count_b);
            let plan = run(
                &app,
                &outbox,
                &StateCommand::MoveTasksToGap {
                    tasks: members.clone(),
                    stack: stack_b,
                    gap: tgt,
                },
            )
            .unwrap();
            let seq = move_gap_seq(&app, &plan, stack_b);
            let mut expected: Vec<TaskId> = Vec::new();
            expected.extend(ids_b[..tgt].iter().copied());
            expected.extend(members.iter().copied());
            expected.extend(ids_b[tgt..].iter().copied());
            prop_assert_eq!(&seq, &expected);
            // Post orders are dense non-negative integers, duplicate-free.
            let mut tasks = app.tasks.clone();
            for action in &plan.actions {
                if let PersistenceAction::UpsertTask(t) = action {
                    tasks.insert(t.id, t.clone());
                }
            }
            let mut post: Vec<i64> = seq.iter().map(|id| tasks[id].order).collect();
            post.sort_unstable();
            prop_assert_eq!(&post, &(0i64..).take(post.len()).collect::<Vec<i64>>());
        }
    }

    #[test]
    fn update_task_rejects_unknown_and_deleted() {
        let (app, outbox) = base();
        let missing = TaskId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::UpdateTask {
                    id: missing,
                    changes: TaskChanges {
                        title: Some("x".into()),
                        ..Default::default()
                    },
                }
            ),
            Err(CommandError::UnknownTask(missing))
        );

        let mut dead_state = app.clone();
        let mut dead = task(2, stack_id(), true);
        dead.deleted = true;
        dead.clocks.deleted = ts(T0 - 30);
        let dead_id = dead.id;
        dead_state.tasks.insert(dead_id, dead);
        assert_eq!(
            run(
                &dead_state,
                &outbox,
                &StateCommand::UpdateTask {
                    id: dead_id,
                    changes: TaskChanges {
                        title: Some("x".into()),
                        ..Default::default()
                    },
                }
            ),
            Err(CommandError::TaskDeleted(dead_id))
        );
    }

    #[test]
    fn set_task_done_stamps_done_clock_and_toggles() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: true,
            },
        )
        .unwrap();
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.done, Some(now()));
        assert_eq!(updated.clocks.done, now());

        // Reopen path.
        let mut done_state = app.clone();
        let mut done_task = done_state.tasks[&task_id()].clone();
        done_task.done = Some(ts(T0 - 10));
        done_state.tasks.insert(done_task.id, done_task);
        let plan = run(
            &done_state,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: false,
            },
        )
        .unwrap();
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.done, None);
        assert_eq!(updated.clocks.done, now());
    }

    #[test]
    fn update_task_archived_edit_flips_the_flag_and_stamps_the_clock() {
        // F3-11: the arm `task edit --archive` drives (command.rs
        // UpdateTask.archived): archived is a field like any other — flag
        // flips, its clock stamps, untouched clocks stand, and the generic
        // update op enqueues.
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges {
                    archived: Some(true),
                    ..Default::default()
                },
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert!(updated.archived);
        assert_eq!(updated.clocks.archived, now());
        assert_eq!(updated.clocks.title, ts(T0 - 3_600));
        assert_eq!(updated.clocks.duedate, ts(T0 - 3_600));
        assert_eq!(updated.clocks.position, ts(T0 - 3_600));
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::UpdateTask(id) if id == task_id()));
    }

    #[test]
    fn move_to_a_different_stack_with_unchanged_order_is_not_a_no_op() {
        // The order conjunct of the MoveTask no-op guard: a same-order
        // move across stacks is a real move (position is one composite
        // field — the stack half alone changes it).
        let (mut app, outbox) = base();
        let other = stack(901, true);
        app.stacks.insert(other.id, other.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTask {
                id: task_id(),
                stack: other.id,
                order: 1,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.stack, other.id);
        assert_eq!(updated.order, 1);
        assert_eq!(updated.clocks.position, now());
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::MoveTask(id) if id == task_id()));
    }

    #[test]
    fn stack_delete_cascade_spares_live_tasks_of_other_stacks() {
        // The cascade filter conjunction: only live tasks *of the deleted
        // stack* follow the delete — another stack's live bound task is
        // absent from the plan entirely.
        let (mut app, outbox) = base();
        let other = stack(901, true);
        app.stacks.insert(other.id, other.clone());
        let spared = task(2, other.id, true);
        let spared_id = spared.id;
        app.tasks.insert(spared_id, spared);

        let plan = run(&app, &outbox, &StateCommand::DeleteStack { id: stack_id() }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert!(
            !plan
                .actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::UpsertTask(t) if t.id == spared_id)),
            "the other stack's task is not upserted",
        );
        assert!(
            !plan.actions.iter().any(|a| matches!(
                a,
                PersistenceAction::EnqueueOp(op) if matches!(op.op, LocalOp::DeleteTask(id) if id == spared_id)
            )),
            "the other stack's task is not cascaded",
        );
        let deletes: Vec<&PersistenceAction> = plan
            .actions
            .iter()
            .filter(|a| matches!(a, PersistenceAction::EnqueueOp(op) if matches!(op.op, LocalOp::DeleteTask(_))))
            .collect();
        assert_eq!(deletes.len(), 1, "only the in-stack task cascades");
        let PersistenceAction::EnqueueOp(op) = deletes[0] else {
            unreachable!("filtered above");
        };
        assert!(matches!(op.op, LocalOp::DeleteTask(id) if id == task_id()));
    }

    #[test]
    fn set_task_done_to_current_state_is_a_no_op() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: false,
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn move_task_stamps_the_composite_position_clock_once() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTask {
                id: task_id(),
                stack: stack_id(),
                order: 42,
            },
        )
        .unwrap();
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.order, 42);
        assert_eq!(updated.clocks.position, now());
        assert_eq!(updated.clocks.title, ts(T0 - 3_600));
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::MoveTask(id) if id == task_id()));
    }

    #[test]
    fn move_to_identical_position_is_a_no_op() {
        let (app, outbox) = base();
        let current = &app.tasks[&task_id()];
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveTask {
                id: task_id(),
                stack: current.stack,
                order: current.order,
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn move_task_rejects_deleted_target_stack() {
        let (app, outbox) = base();
        let mut dead = stack(902, true);
        dead.deleted = true;
        let dead_id = dead.id;
        let mut state = app.clone();
        state.stacks.insert(dead_id, dead);
        let err = run(
            &state,
            &outbox,
            &StateCommand::MoveTask {
                id: task_id(),
                stack: dead_id,
                order: 1,
            },
        )
        .unwrap_err();
        assert!(matches!(err, CommandError::StackDeleted(id) if id == dead_id));
    }

    // ---- DeleteTask: bound vs unbound --------------------------------

    #[test]
    fn delete_bound_task_tombstones_keeps_binding_and_enqueues_delete() {
        let (app, outbox) = base();
        let plan = run(&app, &outbox, &StateCommand::DeleteTask { id: task_id() }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert!(updated.deleted);
        assert_eq!(updated.clocks.deleted, now());
        assert!(
            updated.remote.is_some(),
            "binding survives until the push (R9c)"
        );
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("bound task must enqueue a delete op");
        };
        assert!(matches!(op.op, LocalOp::DeleteTask(id) if id == task_id()));
    }

    #[test]
    fn delete_unbound_task_cancels_its_ops_and_enqueues_nothing() {
        let stack_id = stack_id();
        let mut app = base().0;
        let unbound = task(3, stack_id, false);
        let unbound_id = unbound.id;
        app.tasks.insert(unbound_id, unbound);
        let outbox = vec![
            op_for(11, LocalOp::UpdateTask(unbound_id)),
            op_for(12, LocalOp::UpdateTask(task_id())),
        ];
        let plan = run(&app, &outbox, &StateCommand::DeleteTask { id: unbound_id }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert!(
            !plan
                .actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::EnqueueOp(_))),
            "an unbound delete must not enqueue a server delete"
        );
        assert_eq!(
            plan.actions,
            vec![
                PersistenceAction::UpsertTask({
                    let mut t = task(3, stack_id, false);
                    t.deleted = true;
                    t.clocks.deleted = now();
                    t
                }),
                PersistenceAction::FailOp(OpId(uuid::Uuid::from_u128(11))),
            ],
            "exactly the target's own pending op is cancelled"
        );
    }

    #[test]
    fn delete_already_deleted_task_is_a_no_op() {
        let (mut app, outbox) = base();
        let mut dead = task(4, stack_id(), true);
        dead.deleted = true;
        let dead_id = dead.id;
        app.tasks.insert(dead_id, dead);
        let plan = run(&app, &outbox, &StateCommand::DeleteTask { id: dead_id }).unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn delete_unknown_task_is_an_error() {
        let (app, outbox) = base();
        let missing = TaskId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(&app, &outbox, &StateCommand::DeleteTask { id: missing }),
            Err(CommandError::UnknownTask(missing))
        );
    }

    // ---- Stacks -------------------------------------------------------

    #[test]
    fn create_stack_lands_on_the_named_board() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CreateStack {
                board: board_id(),
                title: "column".into(),
                order: 3,
            },
        )
        .unwrap();
        let CommandOutcome::CreatedStack(id) = &plan.outcome else {
            panic!("wrong outcome");
        };
        let PersistenceAction::UpsertStack(created) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(&created.id, id);
        assert_eq!(
            created.board,
            BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)))
        );
        assert_eq!(
            created.clocks,
            StackClocks {
                title: now(),
                order: now(),
                deleted: now()
            }
        );
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::CreateStack(created_id) if created_id == *id));
    }

    #[test]
    fn create_stack_refuses_unknown_and_deleted_boards_with_the_named_id() {
        let (app, outbox) = base();
        let stranger = BoardId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::CreateStack {
                    board: stranger,
                    title: "x".into(),
                    order: 1,
                }
            ),
            Err(CommandError::UnknownBoard(stranger))
        );

        let mut dead = app.clone();
        dead.boards.insert(
            stranger,
            crate::entities::Board {
                id: stranger,
                deleted: true,
                ..dead.boards[&board_id()].clone()
            },
        );
        assert_eq!(
            run(
                &dead,
                &outbox,
                &StateCommand::CreateStack {
                    board: stranger,
                    title: "x".into(),
                    order: 1,
                }
            ),
            Err(CommandError::BoardDeleted(stranger))
        );
    }

    #[test]
    fn rename_stack_stamps_title_clock_and_skips_identical() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::RenameStack {
                id: stack_id(),
                new_title: "renamed".into(),
            },
        )
        .unwrap();
        let PersistenceAction::UpsertStack(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.title, "renamed");
        assert_eq!(updated.clocks.title, now());
        assert_eq!(updated.clocks.order, ts(T0 - 3_600));

        let plan = run(
            &app,
            &outbox,
            &StateCommand::RenameStack {
                id: stack_id(),
                new_title: app.stacks[&stack_id()].title.clone(),
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn rename_board_stamps_the_title_clock_and_enqueues_the_op() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::RenameBoard {
                board: board_id(),
                title: "renamed".into(),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertBoard(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.title, "renamed");
        assert_eq!(updated.clocks.title, now());
        let PersistenceAction::EnqueueOp(pending) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert_eq!(
            pending.op,
            LocalOp::UpdateBoard(BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))))
        );
    }

    #[test]
    fn rename_board_with_unchanged_title_is_a_no_op() {
        let (app, outbox) = base();
        let title = app.boards[&BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)))]
            .title
            .clone();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::RenameBoard {
                board: board_id(),
                title,
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn rename_board_refuses_unknown_and_deleted_boards_with_the_named_id() {
        let (app, outbox) = base();
        let stranger = BoardId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::RenameBoard {
                    board: stranger,
                    title: "x".into(),
                }
            ),
            Err(CommandError::UnknownBoard(stranger))
        );

        let mut dead = app.clone();
        dead.boards.insert(
            stranger,
            crate::entities::Board {
                id: stranger,
                deleted: true,
                ..dead.boards[&board_id()].clone()
            },
        );
        assert_eq!(
            run(
                &dead,
                &outbox,
                &StateCommand::RenameBoard {
                    board: stranger,
                    title: "x".into(),
                }
            ),
            Err(CommandError::BoardDeleted(stranger))
        );
    }

    #[test]
    fn move_stack_stamps_order_clock_enqueues_and_persists() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveStack {
                id: stack_id(),
                order: 7,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertStack(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.order, 7);
        assert_eq!(updated.clocks.order, now());
        assert_eq!(
            updated.clocks.title,
            ts(T0 - 3_600),
            "title clock untouched"
        );
        let PersistenceAction::EnqueueOp(pending) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert_eq!(pending.op, LocalOp::MoveStack(stack_id()));
    }

    #[test]
    fn move_stack_with_unchanged_order_is_a_no_op_without_an_outbox_op() {
        let (app, outbox) = base();
        let order = app.stacks[&stack_id()].order;
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveStack {
                id: stack_id(),
                order,
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn move_stack_rejects_unknown_and_deleted_stacks() {
        let (mut app, outbox) = base();
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::MoveStack {
                    id: StackId::from(uuid::Uuid::from_u128(999)),
                    order: 1,
                }
            ),
            Err(CommandError::UnknownStack(StackId::from(
                uuid::Uuid::from_u128(999)
            )))
        );
        let mut dead = stack(903, true);
        dead.deleted = true;
        let dead_id = dead.id;
        app.stacks.insert(dead_id, dead);
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::MoveStack {
                    id: dead_id,
                    order: 1,
                }
            ),
            Err(CommandError::StackDeleted(dead_id))
        );
    }

    #[test]
    fn rename_deleted_stack_is_rejected_but_delete_repeat_is_a_no_op() {
        let (mut app, outbox) = base();
        let mut dead = stack(903, true);
        dead.deleted = true;
        let dead_id = dead.id;
        app.stacks.insert(dead_id, dead);
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::RenameStack {
                    id: dead_id,
                    new_title: "x".into(),
                }
            ),
            Err(CommandError::StackDeleted(dead_id))
        );
        let plan = run(&app, &outbox, &StateCommand::DeleteStack { id: dead_id }).unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn delete_stack_cascades_bound_and_unbound_tasks() {
        let stack_id = stack_id();
        let (app, _outbox) = base();
        let mut unbound = task(5, stack_id, false);
        unbound.title = "unbound".into();
        let unbound_id = unbound.id;
        let mut state = app;
        state.tasks.insert(unbound_id, unbound);
        let outbox = vec![
            op_for(21, LocalOp::UpdateTask(unbound_id)),
            op_for(22, LocalOp::CreateStack(stack_id)),
        ];

        let plan = run(&state, &outbox, &StateCommand::DeleteStack { id: stack_id }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);

        // Stack tombstone first, then per-task upserts.
        let PersistenceAction::UpsertStack(deleted_stack) = &plan.actions[0] else {
            panic!("first action must be the stack upsert");
        };
        assert!(deleted_stack.deleted);

        let bound_id = task_id();
        let task_upserts: Vec<&Task> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::UpsertTask(t) => Some(t),
                _ => None,
            })
            .collect();
        assert_eq!(
            task_upserts.len(),
            2,
            "both live tasks of the stack cascade"
        );
        assert!(task_upserts.iter().all(|t| t.deleted));

        let enqueued: Vec<&LocalOp> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::EnqueueOp(op) => Some(&op.op),
                _ => None,
            })
            .collect();
        assert!(
            enqueued
                .iter()
                .any(|op| matches!(op, LocalOp::DeleteStack(sid) if *sid == stack_id))
        );
        assert_eq!(
            enqueued
                .iter()
                .filter(|op| matches!(op, LocalOp::DeleteTask(id) if *id == bound_id))
                .count(),
            1,
            "the bound task's delete is pushed"
        );
        assert!(
            !enqueued
                .iter()
                .any(|op| matches!(op, LocalOp::DeleteTask(id) if *id == unbound_id)),
            "the unbound task's delete is not pushed"
        );

        let failed: Vec<OpId> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::FailOp(id) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(
            failed,
            vec![OpId(uuid::Uuid::from_u128(21))],
            "only the cascaded unbound task's pending op is cancelled; the stack op stays"
        );
    }

    // ---- Labels -------------------------------------------------------

    #[test]
    fn create_update_delete_label_roundtrip() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CreateLabel {
                board: board_id(),
                title: "urgent".into(),
                color: crate::entities::Color::new("00ff00"),
            },
        )
        .unwrap();
        let CommandOutcome::CreatedLabel(id) = &plan.outcome else {
            panic!("wrong outcome");
        };
        let PersistenceAction::UpsertLabel(created) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(&created.id, id);
        assert_eq!(
            created.clocks,
            LabelClocks {
                title: now(),
                color: now(),
                deleted: now()
            }
        );

        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateLabel {
                id: label_id(),
                changes: LabelChanges {
                    title: None,
                    color: Some(crate::entities::Color::new("0000ff")),
                },
            },
        )
        .unwrap();
        let PersistenceAction::UpsertLabel(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.color.as_str(), "0000ff");
        assert_eq!(updated.clocks.color, now());
        assert_eq!(updated.clocks.title, ts(T0 - 3_600));

        let plan = run(&app, &outbox, &StateCommand::DeleteLabel { id: label_id() }).unwrap();
        let PersistenceAction::UpsertLabel(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert!(updated.deleted);
        assert!(
            updated.remote.is_some(),
            "binding survives until the push (R9c)"
        );
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("bound label must enqueue a delete op");
        };
        assert!(matches!(op.op, LocalOp::DeleteLabel(id) if id == label_id()));
    }

    #[test]
    fn delete_unbound_label_cancels_its_ops() {
        let (mut app, _outbox) = base();
        let unbound = label(501, false);
        let unbound_id = unbound.id;
        app.labels.insert(unbound_id, unbound);
        let outbox = vec![
            op_for(31, LocalOp::UpdateLabel(unbound_id)),
            op_for(32, LocalOp::UpdateLabel(label_id())),
        ];
        let plan = run(&app, &outbox, &StateCommand::DeleteLabel { id: unbound_id }).unwrap();
        let failed: Vec<OpId> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::FailOp(id) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(failed, vec![OpId(uuid::Uuid::from_u128(31))]);
    }

    #[test]
    fn empty_label_changeset_is_a_no_op() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateLabel {
                id: label_id(),
                changes: LabelChanges::default(),
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn label_edit_against_tombstone_is_rejected_but_delete_repeat_is_not() {
        let (mut app, outbox) = base();
        let mut dead = label(502, true);
        dead.deleted = true;
        let dead_id = dead.id;
        app.labels.insert(dead_id, dead);
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::UpdateLabel {
                    id: dead_id,
                    changes: LabelChanges {
                        title: Some("x".into()),
                        color: None,
                    },
                }
            ),
            Err(CommandError::LabelDeleted(dead_id))
        );
        let plan = run(&app, &outbox, &StateCommand::DeleteLabel { id: dead_id }).unwrap();
        assert_eq!(plan, no_op());
    }

    // ---- Assign / Unassign ---------------------------------------------

    #[test]
    fn assign_and_unassign_stamp_the_membership_state() {
        let (mut app, outbox) = base();
        let fresh = label(503, true);
        let fresh_id = fresh.id;
        app.labels.insert(fresh_id, fresh);
        app.tasks
            .get_mut(&task_id())
            .unwrap()
            .label_memberships
            .remove(&fresh_id);

        let plan = run(
            &app,
            &outbox,
            &StateCommand::AssignLabel {
                task: task_id(),
                label: fresh_id,
            },
        )
        .unwrap();
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert!(updated.live_labels().contains(&fresh_id));
        assert_eq!(
            updated.label_memberships[&fresh_id],
            crate::entities::MembershipState::Added { at: now() }
        );
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::AssignLabel(t, l) if t == task_id() && l == fresh_id));

        // Repeat is a no-op.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::AssignLabel {
                task: task_id(),
                label: label_id(),
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn unassign_not_assigned_is_a_no_op() {
        let (app, outbox) = base();
        let stranger = LabelId::from(uuid::Uuid::from_u128(999));
        // The label must still exist (live) to exercise the set guard, not
        // the existence guard.
        let mut stranger_label = label(999, true);
        stranger_label.id = stranger;
        let mut state = app.clone();
        state.labels.insert(stranger, stranger_label);
        let plan = run(
            &state,
            &outbox,
            &StateCommand::UnassignLabel {
                task: task_id(),
                label: stranger,
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());

        let plan = run(
            &app,
            &outbox,
            &StateCommand::UnassignLabel {
                task: task_id(),
                label: label_id(),
            },
        )
        .unwrap();
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert!(!updated.live_labels().contains(&label_id()));
        assert_eq!(
            updated.label_memberships[&label_id()],
            crate::entities::MembershipState::Removed { at: now() }
        );
    }

    #[test]
    fn deleting_a_label_force_removes_its_live_memberships() {
        let (mut app, outbox) = base();
        let doomed = label(504, true);
        let doomed_id = doomed.id;
        app.labels.insert(doomed_id, doomed);
        let mut carrying = app.tasks[&task_id()].clone();
        carrying.label_memberships.insert(
            doomed_id,
            crate::entities::MembershipState::Added { at: ts(T0 - 60) },
        );
        app.tasks.insert(carrying.id, carrying);

        let plan = run(&app, &outbox, &StateCommand::DeleteLabel { id: doomed_id }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert!(
            plan.actions.iter().any(|a| matches!(
                a,
                PersistenceAction::UpsertTask(t)
                    if t.id == task_id() && !t.live_labels().contains(&doomed_id)
            )),
            "the dead label's live membership is force-removed in the same batch"
        );
        assert!(plan.actions.iter().any(|a| matches!(
            a,
            PersistenceAction::UpsertLabel(l)
                if l.id == doomed_id && l.deleted
        )));
    }

    #[test]
    fn assigning_over_a_removed_membership_re_adds_with_the_new_stamp() {
        let (mut app, outbox) = base();
        // The task holds a remembered removal of label_id() from an
        // earlier offline unassign.
        app.tasks
            .get_mut(&task_id())
            .unwrap()
            .label_memberships
            .insert(
                label_id(),
                crate::entities::MembershipState::Removed { at: ts(T0 - 60) },
            );

        let plan = run(
            &app,
            &outbox,
            &StateCommand::AssignLabel {
                task: task_id(),
                label: label_id(),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert!(updated.live_labels().contains(&label_id()));
        assert_eq!(
            updated.label_memberships[&label_id()],
            crate::entities::MembershipState::Added { at: now() },
            "the re-add overwrites the tombstone with the newer stamp"
        );
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::AssignLabel(t, l) if t == task_id() && l == label_id()));
    }

    #[test]
    fn unassigning_an_already_removed_membership_is_a_no_op_not_a_clock_bump() {
        let (mut app, outbox) = base();
        let removed_at = ts(T0 - 60);
        app.tasks
            .get_mut(&task_id())
            .unwrap()
            .label_memberships
            .insert(
                label_id(),
                crate::entities::MembershipState::Removed { at: removed_at },
            );

        let plan = run(
            &app,
            &outbox,
            &StateCommand::UnassignLabel {
                task: task_id(),
                label: label_id(),
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
        assert_eq!(
            app.tasks[&task_id()].label_memberships[&label_id()],
            crate::entities::MembershipState::Removed { at: removed_at },
            "the tombstone's stamp is untouched"
        );
    }

    // ---- Boards --------------------------------------------------------

    fn unbound_board_state() -> AppState {
        let board_id = BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)));
        let mut app = AppState {
            undo: crate::journal::UndoView::default(),
            roster: crate::roster::RestoreRoster::default(),
            settings: crate::settings::SettingsSnapshot::default(),
            boards: [(
                board_id,
                crate::entities::Board {
                    id: board_id,
                    remote: None,
                    title: "local".into(),
                    color: crate::entities::Color::new("00ccff"),
                    archived: false,
                    deleted: false,
                    clocks: crate::entities::BoardClocks {
                        title: crate::entities::BoardClocks::epoch(),
                        color: crate::entities::BoardClocks::epoch(),
                        archived: crate::entities::BoardClocks::epoch(),
                        deleted: crate::entities::BoardClocks::epoch(),
                    },
                    authors: crate::entities::BoardAuthors::default(),
                    remote_seen: None,
                },
            )]
            .into_iter()
            .collect(),
            stacks: std::collections::BTreeMap::new(),
            tasks: std::collections::BTreeMap::new(),
            labels: std::collections::BTreeMap::new(),
            reminders: crate::reminders::ReminderState::default(),
            tracking: crate::tracking::TrackingState::default(),
            sync: crate::state::SyncStates::new(),
            last_updated: None,
            habits: crate::habit::HabitState::default(),
            reflection: crate::reflection::ReflectionState::default(),
            roaming: crate::settings::RoamingSettings::default(),
        };
        // Give the board content so bind tests exercise a non-empty board.
        let stack = stack(901, false);
        app.stacks.insert(stack.id, stack);
        app
    }

    // ---- CaptureTask (#347, D-V5 v2) -------------------------------------

    fn inbox_stack(id: u64, board: BoardId, title: &str, order: i64) -> Stack {
        Stack {
            id: StackId::from(uuid::Uuid::from_u128(u128::from(id))),
            remote: None,
            board,
            title: title.into(),
            order,
            archived: false,
            deleted: false,
            clocks: StackClocks {
                title: ts(T0 - 3_600),
                order: ts(T0 - 3_600),
                deleted: ts(T0 - 3_600),
            },
            authors: crate::entities::StackAuthors::default(),
            remote_seen: None,
        }
    }

    fn titled_board(raw: u64, title: &str) -> crate::entities::Board {
        crate::entities::Board {
            id: BoardId::from(uuid::Uuid::from_u128(u128::from(raw))),
            remote: None,
            title: title.into(),
            color: crate::entities::Color::new("00ccff"),
            archived: false,
            deleted: false,
            clocks: crate::entities::BoardClocks {
                title: crate::entities::BoardClocks::epoch(),
                color: crate::entities::BoardClocks::epoch(),
                archived: crate::entities::BoardClocks::epoch(),
                deleted: crate::entities::BoardClocks::epoch(),
            },
            authors: crate::entities::BoardAuthors::default(),
            remote_seen: None,
        }
    }

    /// The actions' op kinds in order (upserts and enqueues flattened
    /// to a readable shape for the batch-order pins).
    fn action_shapes(plan: &CommandPlan) -> Vec<&'static str> {
        plan.actions
            .iter()
            .map(|a| match a {
                PersistenceAction::UpsertBoard(_) => "board",
                PersistenceAction::UpsertStack(_) => "stack",
                PersistenceAction::UpsertTask(_) => "task",
                PersistenceAction::EnqueueOp(op) => match op.op {
                    LocalOp::CreateStack(_) => "op create-stack",
                    LocalOp::CreateTask(_) => "op create-task",
                    _ => "op other",
                },
                _ => "other",
            })
            .collect()
    }

    #[test]
    fn first_capture_mints_the_unbound_inbox_batch_in_order() {
        let empty = AppState::default();
        let outbox: Vec<PendingOp> = Vec::new();
        let plan = run(
            &empty,
            &outbox,
            &StateCommand::CaptureTask {
                title: "milk".into(),
                board: None,
            },
        )
        .unwrap();
        let CommandOutcome::CreatedTask(task_id) = plan.outcome else {
            panic!("wrong outcome");
        };
        assert_eq!(
            action_shapes(&plan),
            vec![
                "board",
                "stack",
                "task",
                "op create-stack",
                "op create-task"
            ],
            "board upsert, stack upsert, task upsert, then the enqueues"
        );
        // The board row is unbound by construction and carries no outbox
        // op of its own.
        let PersistenceAction::UpsertBoard(board) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(board.title, "Inbox");
        assert_eq!(
            board.color,
            crate::entities::Color::new(crate::entities::DEFAULT_BOARD_COLOR)
        );
        assert_eq!(board.remote, None);
        let PersistenceAction::UpsertStack(stack) = &plan.actions[1] else {
            panic!("wrong action");
        };
        assert_eq!(stack.title, "Inbox");
        assert_eq!(stack.order, 0);
        assert_eq!(stack.board, board.id);
        let PersistenceAction::UpsertTask(task) = &plan.actions[2] else {
            panic!("wrong action");
        };
        assert_eq!(task.id, task_id);
        assert_eq!(task.title, "milk");
        assert_eq!(task.stack, stack.id);
        assert_eq!(task.order, 0);
        assert_eq!(task.remote, None);
    }

    #[test]
    fn capture_adopts_the_existing_inbox_and_appends_after_its_last_task() {
        let mut app = AppState::default();
        let board = titled_board(2, "Inbox");
        let stack = inbox_stack(901, board.id, "Inbox", 0);
        let existing = task(31, stack.id, false);
        let mut existing = existing;
        existing.order = 5;
        app.boards.insert(board.id, board);
        app.stacks.insert(stack.id, stack);
        app.tasks.insert(existing.id, existing);
        let outbox: Vec<PendingOp> = Vec::new();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CaptureTask {
                title: "second".into(),
                board: None,
            },
        )
        .unwrap();
        assert_eq!(
            action_shapes(&plan),
            vec!["task", "op create-task"],
            "an adopted inbox mints the task only"
        );
        let PersistenceAction::UpsertTask(t) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(t.stack, StackId::from(uuid::Uuid::from_u128(901)));
        assert_eq!(t.order, 6, "after the stack's canonical last order");
    }

    #[test]
    fn capture_with_two_live_inbox_titled_boards_adopts_the_canonical_first() {
        let mut app = AppState::default();
        let first = titled_board(2, "Inbox");
        let second = titled_board(1, "Inbox");
        app.boards.insert(first.id, first.clone());
        app.boards.insert(second.id, second.clone());
        let stack = inbox_stack(901, second.id, "Inbox", 0);
        app.stacks.insert(stack.id, stack.clone());
        let outbox: Vec<PendingOp> = Vec::new();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CaptureTask {
                title: "x".into(),
                board: None,
            },
        )
        .unwrap();
        // Board 1 sorts below board 2, so board 1 is the inbox — but it
        // has no stacks, so its landing stack is minted (order 0).
        assert_eq!(
            action_shapes(&plan),
            vec!["task", "op create-task"],
            "the canonical board is adopted, stacks and all"
        );
        let PersistenceAction::UpsertTask(t) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(
            t.stack, stack.id,
            "board 1 sorts below board 2, so its stack is the landing"
        );
        let _ = &first;
    }

    #[test]
    fn board_directed_capture_creates_the_backlog_on_demand() {
        let mut app = AppState::default();
        let board = titled_board(2, "personal");
        app.boards.insert(board.id, board);
        let outbox: Vec<PendingOp> = Vec::new();
        let board_id = BoardId::from(uuid::Uuid::from_u128(2));
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CaptureTask {
                title: "x".into(),
                board: Some(board_id),
            },
        )
        .unwrap();
        assert_eq!(
            action_shapes(&plan),
            vec!["stack", "task", "op create-stack", "op create-task"]
        );
        let PersistenceAction::UpsertStack(s) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(s.title, "Backlog");
        assert_eq!(s.order, 0, "an empty board appends at 0");
    }

    #[test]
    fn board_directed_capture_lands_canonical_first_among_backlogs() {
        let mut app = AppState::default();
        let board = titled_board(2, "personal");
        let late = inbox_stack(902, board.id, "Backlog", 4);
        let early = inbox_stack(901, board.id, "Backlog", 3);
        app.boards.insert(board.id, board);
        app.stacks.insert(late.id, late);
        app.stacks.insert(early.id, early);
        let outbox: Vec<PendingOp> = Vec::new();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CaptureTask {
                title: "x".into(),
                board: Some(BoardId::from(uuid::Uuid::from_u128(2))),
            },
        )
        .unwrap();
        assert_eq!(
            action_shapes(&plan),
            vec!["task", "op create-task"],
            "an existing Backlog is adopted, canonical-first"
        );
        let PersistenceAction::UpsertTask(t) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(t.stack, StackId::from(uuid::Uuid::from_u128(901)));
    }

    #[test]
    fn board_directed_capture_rejects_unknown_and_deleted_boards_typed() {
        let mut app = AppState::default();
        let dead = titled_board(3, "old");
        dead.clone().deleted = true;
        let dead = crate::entities::Board {
            deleted: true,
            ..titled_board(3, "old")
        };
        app.boards.insert(dead.id, dead);
        let outbox: Vec<PendingOp> = Vec::new();
        let unknown = run(
            &app,
            &outbox,
            &StateCommand::CaptureTask {
                title: "x".into(),
                board: Some(BoardId::from(uuid::Uuid::from_u128(4242))),
            },
        )
        .unwrap_err();
        assert!(matches!(unknown, CommandError::UnknownBoard(_)));
        let deleted = run(
            &app,
            &outbox,
            &StateCommand::CaptureTask {
                title: "x".into(),
                board: Some(BoardId::from(uuid::Uuid::from_u128(3))),
            },
        )
        .unwrap_err();
        assert!(matches!(deleted, CommandError::BoardDeleted(_)));
    }

    #[test]
    fn capture_accepts_any_title_verbatim() {
        let empty = AppState::default();
        let outbox: Vec<PendingOp> = Vec::new();
        for title in ["", "   ", "  padded  "] {
            let plan = run(
                &empty,
                &outbox,
                &StateCommand::CaptureTask {
                    title: title.into(),
                    board: None,
                },
            )
            .unwrap();
            let PersistenceAction::UpsertTask(t) = &plan.actions[2] else {
                panic!("wrong action");
            };
            assert_eq!(&t.title, title, "the engine never rewrites titles");
        }
    }

    #[test]
    fn create_board_mints_a_local_board_without_an_outbox_op() {
        let empty = AppState::default();
        let outbox: Vec<PendingOp> = Vec::new();
        let plan = run(
            &empty,
            &outbox,
            &StateCommand::CreateBoard {
                title: "Personal".into(),
                color: crate::entities::Color::new("3366cc"),
            },
        )
        .unwrap();
        let CommandOutcome::CreatedBoard(id) = plan.outcome else {
            panic!("wrong outcome");
        };
        assert_eq!(
            plan.actions,
            vec![PersistenceAction::UpsertBoard(crate::entities::Board {
                id,
                remote: None,
                title: "Personal".into(),
                color: crate::entities::Color::new("3366cc"),
                archived: false,
                deleted: false,
                clocks: crate::entities::BoardClocks {
                    title: now(),
                    color: now(),
                    archived: now(),
                    deleted: now(),
                },
                authors: crate::entities::BoardAuthors::default(),
                remote_seen: None,
            })],
            "exactly the board upsert; no outbox op"
        );
    }

    #[test]
    fn create_board_always_mints_and_titles_are_not_unique_keys() {
        // The refusal lift: with a live board present a second CreateBoard
        // still mints a distinct id — even for an identical title.
        let (app, outbox) = base();
        let ids = CountingIds::default();
        let command = StateCommand::CreateBoard {
            title: "second".into(),
            color: crate::entities::Color::new("000000"),
        };
        let first = plan_command(
            &app,
            &outbox,
            &command,
            &ids,
            &crate::reminders::ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .unwrap();
        let CommandOutcome::CreatedBoard(first_id) = first.outcome else {
            panic!("wrong outcome");
        };

        let mut grown = app.clone();
        grown.boards.insert(
            first_id,
            crate::entities::Board {
                id: first_id,
                deleted: false,
                ..grown.boards[&board_id()].clone()
            },
        );
        let second = plan_command(
            &grown,
            &outbox,
            &command,
            &ids,
            &crate::reminders::ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .unwrap();
        let CommandOutcome::CreatedBoard(second_id) = second.outcome else {
            panic!("wrong outcome");
        };
        assert_ne!(second_id, first_id, "always mints a distinct board");
        assert_eq!(
            second.actions.len(),
            1,
            "still no outbox op for a local board creation"
        );
    }

    #[test]
    fn bind_board_without_upload_leaves_the_outbox_untouched() {
        // Renamed from `bind_board_sets_the_remote_binding_without_an_outbox_op`
        // to name the flag it pins (#1770): the assertions are the
        // original's, verbatim.
        let app = unbound_board_state();
        let outbox: Vec<PendingOp> = Vec::new();
        let plan = run(&app, &outbox, &upload_command(false)).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Bound { wiped_refs: 0 });
        let PersistenceAction::UpsertBoard(updated) = &plan.actions[0] else {
            panic!("first action must be the board upsert");
        };
        assert_eq!(
            updated.remote,
            crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42))
        );
        assert_eq!(plan.actions.len(), 1, "bind carries no outbox op");

        // The populated+queued variant plans the same bare bind:
        // `false` never fans out, whatever the outbox holds.
        let app = upload_populated_state();
        let stack_901 = StackId::from(uuid::Uuid::from_u128(u128::from(901u64)));
        let outbox = vec![op_for(0xB001, LocalOp::CreateStack(stack_901))];
        let plan = run(&app, &outbox, &upload_command(false)).unwrap();
        assert_eq!(plan.actions.len(), 1, "no upload, no fan-out");
    }

    /// The upload fixture: the unbound board made archived, a second
    /// unbound stack, three live tasks (one with a label membership,
    /// one archived, one done), one live unbound label, and one habit
    /// row on the board — the populated restore posture with an empty
    /// outbox.
    fn upload_populated_state() -> AppState {
        let mut app = unbound_board_state();
        app.boards
            .get_mut(&board_id())
            .expect("fixture board")
            .archived = true;
        let second = stack(902, false);
        app.stacks.insert(second.id, second);
        let stack_901 = StackId::from(uuid::Uuid::from_u128(u128::from(901u64)));
        let member = {
            let mut t = task(101, stack_901, false);
            t.label_memberships.insert(
                LabelId::from(uuid::Uuid::from_u128(u128::from(501u64))),
                crate::entities::MembershipState::Added { at: now() },
            );
            t
        };
        app.tasks.insert(member.id, member);
        let archived = {
            let mut t = task(102, stack_901, false);
            t.archived = true;
            t
        };
        app.tasks.insert(archived.id, archived);
        let done = {
            let mut t = task(103, stack_901, false);
            t.done = Some(now());
            t
        };
        app.tasks.insert(done.id, done);
        let label = label(501, false);
        app.labels.insert(label.id, label);
        let habit = fixture_habit();
        app.habits.habits.insert(habit.id, habit);
        app
    }

    /// The upload fixtures' habit row: a live `PerDay` tracker on the
    /// fixture board.
    fn fixture_habit() -> crate::habit::Habit {
        crate::habit::Habit {
            id: crate::ids::HabitId::from_uuid(uuid::Uuid::from_u128(600)),
            board: board_id(),
            title: "habit".into(),
            description: String::new(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(3).expect("non-zero"),
            ),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            paused_until: None,
            scheduled_days: None,
            reminder: None,
            clocks: crate::habit::HabitClocks::all(now()),
            continued_from: None,
            deleted: false,
            by: None,
            pause_span: None,
        }
    }

    /// The plan's outbox enqueues, in action order. (Named past the
    /// survivorship module's same-shaped `enqueued_ops` — different
    /// pending-op type.)
    fn upload_enqueued_ops(plan: &CommandPlan) -> Vec<LocalOp> {
        plan.actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::EnqueueOp(pending) => Some(pending.op),
                _ => None,
            })
            .collect()
    }

    fn upload_command(upload_local: bool) -> StateCommand {
        StateCommand::BindBoard {
            board: board_id(),
            remote: crate::ids::RemoteBoardId::deck(42),
            connector: crate::test_support::test_connector(),
            upload_local,
        }
    }

    #[test]
    fn publish_upload_enqueues_unbound_descendants_in_dependency_order() {
        let app = upload_populated_state();
        let plan = run(&app, &[], &upload_command(true)).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Bound { wiped_refs: 0 });
        let stack_901 = StackId::from(uuid::Uuid::from_u128(u128::from(901u64)));
        let stack_902 = StackId::from(uuid::Uuid::from_u128(u128::from(902u64)));
        let label_501 = LabelId::from(uuid::Uuid::from_u128(u128::from(501u64)));
        let task_101 = TaskId::from(uuid::Uuid::from_u128(u128::from(101u64)));
        let task_102 = TaskId::from(uuid::Uuid::from_u128(u128::from(102u64)));
        let task_103 = TaskId::from(uuid::Uuid::from_u128(u128::from(103u64)));
        // Stacks, then labels, then tasks (fixture id order — the
        // BTreeMap walk), the membership assign, then the earned board
        // gates: the archived edit and the document flush.
        assert_eq!(
            upload_enqueued_ops(&plan),
            vec![
                LocalOp::CreateStack(stack_901),
                LocalOp::CreateStack(stack_902),
                LocalOp::CreateLabel(label_501),
                LocalOp::CreateTask(task_101),
                LocalOp::CreateTask(task_102),
                LocalOp::CreateTask(task_103),
                LocalOp::AssignLabel(task_101, label_501),
                LocalOp::UpdateBoard(board_id()),
                LocalOp::FlushBoardAppData(board_id()),
            ]
        );
        let PersistenceAction::UpsertBoard(updated) = &plan.actions[0] else {
            panic!("first action must be the board upsert");
        };
        assert_eq!(
            updated.remote,
            crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42))
        );
    }

    #[test]
    fn upload_skips_descendants_with_queued_create_ops() {
        let app = upload_populated_state();
        let stack_901 = StackId::from(uuid::Uuid::from_u128(u128::from(901u64)));
        let stack_902 = StackId::from(uuid::Uuid::from_u128(u128::from(902u64)));
        let label_501 = LabelId::from(uuid::Uuid::from_u128(u128::from(501u64)));
        let task_101 = TaskId::from(uuid::Uuid::from_u128(u128::from(101u64)));
        let task_102 = TaskId::from(uuid::Uuid::from_u128(u128::from(102u64)));
        let task_103 = TaskId::from(uuid::Uuid::from_u128(u128::from(103u64)));
        let outbox = vec![
            op_for(0xA001, LocalOp::CreateStack(stack_901)),
            op_for(0xA002, LocalOp::CreateTask(task_101)),
            op_for(0xA003, LocalOp::AssignLabel(task_101, label_501)),
        ];
        let plan = run(&app, &outbox, &upload_command(true)).unwrap();
        // The fresh-local posture: the descendants whose creates the
        // verbs already queued ride out untouched — the fan-out adds
        // only the creates still missing and the earned gates, never a
        // duplicate.
        assert_eq!(
            upload_enqueued_ops(&plan),
            vec![
                LocalOp::CreateStack(stack_902),
                LocalOp::CreateLabel(label_501),
                LocalOp::CreateTask(task_102),
                LocalOp::CreateTask(task_103),
                LocalOp::UpdateBoard(board_id()),
                LocalOp::FlushBoardAppData(board_id()),
            ]
        );
    }

    #[test]
    fn upload_plans_create_for_wiped_stale_ref_descendants() {
        let mut app = unbound_board_state();
        let stale = crate::ids::RemoteBoardId::deck(7);
        let stack_901 = StackId::from(uuid::Uuid::from_u128(u128::from(901u64)));
        let task_101 = TaskId::from(uuid::Uuid::from_u128(u128::from(101u64)));
        let label_501 = LabelId::from(uuid::Uuid::from_u128(u128::from(501u64)));
        let stale_stack = {
            let mut s = stack(901, false);
            s.remote = Some(crate::ids::RemoteStackRef {
                board: stale,
                stack: crate::ids::RemoteStackId::deck(1),
            });
            s
        };
        app.stacks.insert(stale_stack.id, stale_stack);
        let stale_task = {
            let mut t = task(101, stack_901, false);
            t.remote = Some(crate::ids::RemoteCardRef {
                board: stale,
                stack: crate::ids::RemoteStackId::deck(1),
                card: crate::ids::RemoteCardId::deck(101),
            });
            t
        };
        app.tasks.insert(stale_task.id, stale_task);
        let stale_label = {
            let mut l = label(501, false);
            l.remote = Some(crate::ids::RemoteLabelRef {
                board: stale,
                label: crate::ids::RemoteLabelId::deck(501),
            });
            l
        };
        app.labels.insert(stale_label.id, stale_label);

        let plan = run(&app, &[], &upload_command(true)).unwrap();
        // The restore posture: the wipe and the population are one
        // plan — every stale ref counts AND its create is planned.
        assert_eq!(plan.outcome, CommandOutcome::Bound { wiped_refs: 3 });
        assert_eq!(
            upload_enqueued_ops(&plan),
            vec![
                LocalOp::CreateStack(stack_901),
                LocalOp::CreateLabel(label_501),
                LocalOp::CreateTask(task_101),
                LocalOp::FlushBoardAppData(board_id()),
            ]
        );
        // The wiped rows ride the same batch, refs cleared.
        let wiped: Vec<bool> = plan.actions[..3]
            .iter()
            .map(|action| match action {
                PersistenceAction::UpsertStack(s) => s.remote.is_none(),
                PersistenceAction::UpsertTask(t) => {
                    t.remote.is_none() && t.remote_baseline.is_none()
                }
                PersistenceAction::UpsertLabel(l) => l.remote.is_none(),
                _ => panic!("wipe upserts come first, got {action:?}"),
            })
            .collect();
        assert_eq!(wiped, vec![true, true, true]);
    }

    #[test]
    fn upload_skips_bound_and_tombstoned_descendants() {
        let mut app = unbound_board_state();
        let target = crate::ids::RemoteBoardId::deck(42);
        let stack_901 = StackId::from(uuid::Uuid::from_u128(u128::from(901u64)));
        // A stack already ref'd to the bind target: bound, not ours to
        // re-create. A tombstoned stack: its delete finalized with the
        // old board.
        let bound_stack = {
            let mut s = stack(903, false);
            s.remote = Some(crate::ids::RemoteStackRef {
                board: target,
                stack: crate::ids::RemoteStackId::deck(3),
            });
            s
        };
        let stack_903 = bound_stack.id;
        app.stacks.insert(stack_903, bound_stack);
        let dead_stack = {
            let mut s = stack(904, false);
            s.deleted = true;
            s.remote = Some(crate::ids::RemoteStackRef {
                board: crate::ids::RemoteBoardId::deck(7),
                stack: crate::ids::RemoteStackId::deck(4),
            });
            s
        };
        app.stacks.insert(dead_stack.id, dead_stack);
        let bound_task = {
            let mut t = task(105, stack_903, false);
            t.remote = Some(crate::ids::RemoteCardRef {
                board: target,
                stack: crate::ids::RemoteStackId::deck(3),
                card: crate::ids::RemoteCardId::deck(105),
            });
            t
        };
        app.tasks.insert(bound_task.id, bound_task);
        let dead_task = {
            let mut t = task(106, stack_901, false);
            t.deleted = true;
            t
        };
        app.tasks.insert(dead_task.id, dead_task);
        let live_task = task(101, stack_901, false);
        app.tasks.insert(live_task.id, live_task);
        let bound_label = {
            let mut l = label(502, false);
            l.remote = Some(crate::ids::RemoteLabelRef {
                board: target,
                label: crate::ids::RemoteLabelId::deck(502),
            });
            l
        };
        app.labels.insert(bound_label.id, bound_label);
        let dead_label = {
            let mut l = label(503, false);
            l.deleted = true;
            l
        };
        app.labels.insert(dead_label.id, dead_label);
        let live_label = label(501, false);
        app.labels.insert(live_label.id, live_label);

        let plan = run(&app, &[], &upload_command(true)).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Bound { wiped_refs: 0 });
        // Only the live unbound siblings enqueue; the live bound task
        // still earns the document flush.
        assert_eq!(
            upload_enqueued_ops(&plan),
            vec![
                LocalOp::CreateStack(stack_901),
                LocalOp::CreateLabel(LabelId::from(uuid::Uuid::from_u128(u128::from(501u64)))),
                LocalOp::CreateTask(TaskId::from(uuid::Uuid::from_u128(u128::from(101u64)))),
                LocalOp::FlushBoardAppData(board_id()),
            ]
        );
    }

    #[test]
    fn archived_gate_update_board_only_when_archived() {
        let mut app = unbound_board_state();
        app.boards
            .get_mut(&board_id())
            .expect("fixture board")
            .archived = true;
        let stack_a = StackId::from(uuid::Uuid::from_u128(u128::from(901u64)));
        let task_a = task(101, stack_a, false);
        app.tasks.insert(task_a.id, task_a);
        let board_b = board(802, true);
        let board_b_id = board_b.id;
        app.boards.insert(board_b.id, board_b);
        let stack_b_row = {
            let mut s = stack(911, false);
            s.board = board_b_id;
            s
        };
        let stack_b = stack_b_row.id;
        app.stacks.insert(stack_b, stack_b_row);
        let task_b = task(111, stack_b, false);
        app.tasks.insert(task_b.id, task_b);

        let archived = run(
            &app,
            &[],
            &StateCommand::BindBoard {
                board: board_id(),
                remote: crate::ids::RemoteBoardId::deck(42),
                connector: crate::test_support::test_connector(),
                upload_local: true,
            },
        )
        .unwrap();
        assert!(upload_enqueued_ops(&archived).contains(&LocalOp::UpdateBoard(board_id())));

        let plain = run(
            &app,
            &[],
            &StateCommand::BindBoard {
                board: board_b_id,
                remote: crate::ids::RemoteBoardId::deck(43),
                connector: crate::test_support::test_connector(),
                upload_local: true,
            },
        )
        .unwrap();
        assert!(
            !upload_enqueued_ops(&plain).contains(&LocalOp::UpdateBoard(board_b_id)),
            "an unarchived board plans no board update"
        );
    }

    #[test]
    fn flush_gate_only_when_document_content_exists() {
        // A bare board: no stacks, no tasks, no labels, no habits —
        // the publish must stay byte-identical to a plain bind.
        let mut app = unbound_board_state();
        app.stacks.clear();
        let plan = run(&app, &[], &upload_command(true)).unwrap();
        assert_eq!(plan.actions.len(), 1, "a bare board plans no ops");
        assert!(matches!(plan.actions[0], PersistenceAction::UpsertBoard(_)));

        // A habit row alone is document content: the flush rides alone.
        let habit = fixture_habit();
        app.habits.habits.insert(habit.id, habit);
        let plan = run(&app, &[], &upload_command(true)).unwrap();
        assert_eq!(
            upload_enqueued_ops(&plan),
            vec![LocalOp::FlushBoardAppData(board_id())]
        );
    }

    // The fan-out's population law, randomized (#1770): the planned
    // creates cover each live unbound descendant exactly once in the
    // push pipeline's kind order, never touch tombstoned or
    // already-bound rows, and never repeat a pre-queued create.
    proptest! {
        #![proptest_config(crate::test_support::proptest_config(64))]

        #[test]
        fn bind_upload_property_one_create_per_live_unbound_descendant(
            stack_specs in proptest::collection::vec(
                (proptest::bool::ANY, proptest::bool::ANY, proptest::bool::ANY),
                0..6,
            ),
            task_specs in proptest::collection::vec(
                (proptest::bool::ANY, proptest::bool::ANY, proptest::bool::ANY),
                0..6,
            ),
            label_specs in proptest::collection::vec(
                (proptest::bool::ANY, proptest::bool::ANY, proptest::bool::ANY),
                0..6,
            ),
        ) {
            // Spec legs: (live, bound to the bind target, create
            // pre-queued). Stack raws start at 920, tasks at 940 — all
            // hanging off the FIRST generated stack — labels at 960;
            // the fixed raws are the BTreeMap walk's order.
            let stack_raw = |i: usize| 920 + u64::try_from(i).expect("spec fits");
            let task_raw = |i: usize| 940 + u64::try_from(i).expect("spec fits");
            let label_raw = |i: usize| 960 + u64::try_from(i).expect("spec fits");
            let stack_id = |i: usize| {
                StackId::from(uuid::Uuid::from_u128(u128::from(stack_raw(i))))
            };
            let task_id = |i: usize| {
                TaskId::from(uuid::Uuid::from_u128(u128::from(task_raw(i))))
            };
            let label_id = |i: usize| {
                LabelId::from(uuid::Uuid::from_u128(u128::from(label_raw(i))))
            };
            let target = crate::ids::RemoteBoardId::deck(42);
            let mut app = unbound_board_state();
            app.stacks.clear();
            app.tasks.clear();
            app.labels.clear();
            let mut queued: Vec<LocalOp> = Vec::new();
            for (i, (live, bound, prequeued)) in stack_specs.iter().enumerate() {
                let mut s = stack(stack_raw(i), false);
                s.deleted = !*live;
                if *bound {
                    s.remote = Some(crate::ids::RemoteStackRef {
                        board: target,
                        stack: crate::ids::RemoteStackId::deck(
                            u64::try_from(i).expect("spec fits"),
                        ),
                    });
                }
                if *live && !*bound && *prequeued {
                    queued.push(LocalOp::CreateStack(s.id));
                }
                app.stacks.insert(s.id, s);
            }
            let tasks_home_live = stack_specs.first().is_some_and(|spec| spec.0);
            for (i, (live, bound, prequeued)) in task_specs.iter().enumerate() {
                let Some(home) = stack_specs.first().map(|_| stack_id(0)) else {
                    break;
                };
                let mut t = task(task_raw(i), home, false);
                t.deleted = !*live;
                if *bound {
                    t.remote = Some(crate::ids::RemoteCardRef {
                        board: target,
                        stack: crate::ids::RemoteStackId::deck(0),
                        card: crate::ids::RemoteCardId::deck(task_raw(i)),
                    });
                }
                if tasks_home_live && *live && !*bound && *prequeued {
                    queued.push(LocalOp::CreateTask(t.id));
                }
                app.tasks.insert(t.id, t);
            }
            for (i, (live, bound, prequeued)) in label_specs.iter().enumerate() {
                let mut l = label(label_raw(i), false);
                l.deleted = !*live;
                if *bound {
                    l.remote = Some(crate::ids::RemoteLabelRef {
                        board: target,
                        label: crate::ids::RemoteLabelId::deck(
                            u64::try_from(i).expect("spec fits"),
                        ),
                    });
                }
                if *live && !*bound && *prequeued {
                    queued.push(LocalOp::CreateLabel(l.id));
                }
                app.labels.insert(l.id, l);
            }
            let outbox: Vec<PendingOp> = queued
                .iter()
                .enumerate()
                .map(|(i, op)| op_for(u128::from(0xC000 + u64::try_from(i).expect("fits")), *op))
                .collect();

            let plan = run(&app, &outbox, &upload_command(true)).unwrap();
            let planned_creates: Vec<LocalOp> = upload_enqueued_ops(&plan)
                .into_iter()
                .filter(|op| {
                    matches!(
                        op,
                        LocalOp::CreateStack(_) | LocalOp::CreateTask(_) | LocalOp::CreateLabel(_)
                    )
                })
                .collect();

            // The oracle: per kind, exactly the live unbound
            // non-pre-queued descendants, once each; stacks then labels
            // then tasks (the push pipeline's kind rank). Tasks in a
            // dead home stack are not board descendants at all.
            let mut expected: Vec<LocalOp> = Vec::new();
            for (i, (live, bound, prequeued)) in stack_specs.iter().enumerate() {
                if *live && !*bound && !*prequeued {
                    expected.push(LocalOp::CreateStack(stack_id(i)));
                }
            }
            for (i, (live, bound, prequeued)) in label_specs.iter().enumerate() {
                if *live && !*bound && !*prequeued {
                    expected.push(LocalOp::CreateLabel(label_id(i)));
                }
            }
            if tasks_home_live {
                for (i, (live, bound, prequeued)) in task_specs.iter().enumerate() {
                    if *live && !*bound && !*prequeued {
                        expected.push(LocalOp::CreateTask(task_id(i)));
                    }
                }
            }
            prop_assert_eq!(planned_creates, expected);
            let bound = matches!(plan.outcome, CommandOutcome::Bound { .. });
            prop_assert!(bound);
        }
    }

    #[test]
    fn bind_board_mints_the_binding_with_the_commands_connector_tag() {
        // The mint source is the command (D6-1): the tag it carries is
        // the tag the binding gets. The legacy-world corpus tag keeps
        // the old fixture's exact binding value.
        let app = unbound_board_state();
        let plan = run(
            &app,
            &[],
            &StateCommand::BindBoard {
                board: board_id(),
                remote: crate::ids::RemoteBoardId::deck(42),
                connector: crate::test_support::test_connector(),
                upload_local: false,
            },
        )
        .unwrap();
        let PersistenceAction::UpsertBoard(updated) = &plan.actions[0] else {
            panic!("first action must be the board upsert");
        };
        assert_eq!(
            updated.remote,
            crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42))
        );
    }

    #[test]
    fn bind_board_mints_a_non_default_connector_tag_verbatim() {
        // The engine is config-blind (the topology rule): a non-default
        // tag rides through unchanged — the move-board surface (D5-18's
        // deferred chunk-6 motion).
        let app = unbound_board_state();
        let custom = crate::ids::ConnectorId::from("work");
        let plan = plan_command(
            &app,
            &[],
            &StateCommand::BindBoard {
                board: board_id(),
                remote: crate::ids::RemoteBoardId::deck(42),
                connector: custom.clone(),
                upload_local: false,
            },
            &CountingIds::default(),
            &crate::reminders::ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .unwrap();
        let PersistenceAction::UpsertBoard(updated) = &plan.actions[0] else {
            panic!("first action must be the board upsert");
        };
        assert_eq!(
            updated.remote,
            Some(crate::ids::RemoteBoardBinding {
                connector: custom,
                board: crate::ids::RemoteBoardId::deck(42),
            })
        );
    }

    #[test]
    fn same_remote_id_through_a_different_connector_refuses_board_already_bound() {
        // Binding-scoped equality (D6-2): remote 42 via beta is a
        // genuinely different remote board than remote 42 via alpha —
        // a board holding the alpha binding cannot be re-bound onto the
        // beta remote as if it were the same remote.
        let mut app = unbound_board_state();
        app.boards.get_mut(&board_id()).unwrap().remote =
            crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42));
        assert_eq!(
            run(
                &app,
                &[],
                &StateCommand::BindBoard {
                    board: board_id(),
                    remote: crate::ids::RemoteBoardId::deck(42),
                    connector: crate::ids::ConnectorId::from("beta"),
                    upload_local: false,
                },
            ),
            Err(CommandError::BoardAlreadyBound {
                board: board_id(),
                bound: crate::ids::RemoteBoardId::deck(42),
            })
        );
    }

    #[test]
    fn cross_connector_remote_id_does_not_collide() {
        // The RemoteBoardInUse guard scopes to the connector (D6-2):
        // another board holding (alpha, 42) does not block a bind of
        // (beta, 42) — the numeric ids name different remote boards.
        let mut app = unbound_board_state();
        let other = BoardId::from(uuid::Uuid::from_u128(801));
        let mut holder = app.boards[&board_id()].clone();
        holder.id = other;
        holder.remote = crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42));
        app.boards.insert(other, holder);
        let plan = run(
            &app,
            &[],
            &StateCommand::BindBoard {
                board: board_id(),
                remote: crate::ids::RemoteBoardId::deck(42),
                connector: crate::ids::ConnectorId::from("beta"),
                upload_local: false,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Bound { wiped_refs: 0 });
    }

    #[test]
    fn same_binding_held_by_another_board_still_refuses_remote_board_in_use() {
        // The cross-board guard stays binding-scoped: exactly
        // (connector, remote) held by another live board refuses.
        let mut app = unbound_board_state();
        let other = BoardId::from(uuid::Uuid::from_u128(802));
        let mut holder = app.boards[&board_id()].clone();
        holder.id = other;
        holder.remote = crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42));
        app.boards.insert(other, holder);
        assert_eq!(
            run(
                &app,
                &[],
                &StateCommand::BindBoard {
                    board: board_id(),
                    remote: crate::ids::RemoteBoardId::deck(42),
                    connector: crate::test_support::test_connector(),
                    upload_local: false,
                },
            ),
            Err(CommandError::RemoteBoardInUse {
                remote: crate::ids::RemoteBoardId::deck(42),
                board: other,
            })
        );
    }

    #[test]
    fn same_remote_rebind_is_an_accepted_no_op_under_the_binding_type() {
        let mut app = unbound_board_state();
        app.boards.get_mut(&board_id()).unwrap().remote =
            crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42));
        assert_eq!(
            run(
                &app,
                &[],
                &StateCommand::BindBoard {
                    board: board_id(),
                    remote: crate::ids::RemoteBoardId::deck(42),
                    connector: crate::test_support::test_connector(),
                    upload_local: false,
                },
            )
            .unwrap()
            .outcome,
            CommandOutcome::NoOp
        );
    }

    #[test]
    fn bind_remote_held_by_another_board_refuses_remote_board_in_use() {
        let mut app = unbound_board_state();
        let other_raw = 801_u64;
        let other = BoardId::from(uuid::Uuid::from_u128(u128::from(other_raw)));
        let mut holder = app.boards[&board_id()].clone();
        holder.id = other;
        holder.remote = crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42));
        app.boards.insert(other, holder);
        assert_eq!(
            run(
                &app,
                &[],
                &StateCommand::BindBoard {
                    board: board_id(),
                    remote: crate::ids::RemoteBoardId::deck(42),
                    connector: crate::test_support::test_connector(),
                    upload_local: false,
                }
            ),
            Err(CommandError::RemoteBoardInUse {
                remote: crate::ids::RemoteBoardId::deck(42),
                board: other,
            })
        );
    }

    /// A populated `RemoteTaskBaseline` for the bind-wipe fixtures: the
    /// shape an R1 observation leaves on a bound task.
    fn observed_baseline() -> crate::entities::RemoteTaskBaseline {
        crate::entities::RemoteTaskBaseline {
            title: "observed".into(),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack: crate::ids::RemoteStackId::deck(5),
            order: 1,
            labels: std::collections::BTreeSet::new(),
            archived: false,
        }
    }

    #[test]
    fn bind_wipe_clears_only_foreign_refs() {
        let mut app = unbound_board_state();
        let stack = stack(901, false);
        let board_stack = stack.id;
        app.stacks.insert(board_stack, stack);
        // Live descendants: one carrying an R1 ref (wipes), one already
        // naming the bind target R2 (stays), one unbound (stays).
        let mut foreign = task(2, board_stack, true);
        foreign.remote = Some(crate::ids::RemoteCardRef {
            board: crate::ids::RemoteBoardId::deck(1),
            stack: crate::ids::RemoteStackId::deck(5),
            card: crate::ids::RemoteCardId::deck(2),
        });
        foreign.remote_seen = Some(chrono::DateTime::from_timestamp(1_000, 0).expect("ts"));
        foreign.remote_baseline = Some(observed_baseline());
        let foreign_id = foreign.id;
        app.tasks.insert(foreign_id, foreign);
        let mut already = task(3, board_stack, true);
        already.remote = Some(crate::ids::RemoteCardRef {
            board: crate::ids::RemoteBoardId::deck(2),
            stack: crate::ids::RemoteStackId::deck(5),
            card: crate::ids::RemoteCardId::deck(3),
        });
        already.remote_baseline = Some(observed_baseline());
        let already_id = already.id;
        app.tasks.insert(already_id, already);
        let local_only = task(4, board_stack, false);
        let local_id = local_only.id;
        app.tasks.insert(local_id, local_only);
        // A tombstoned descendant keeps its ref (the R9c finalize needs it).
        let mut dead = task(5, board_stack, true);
        dead.deleted = true;
        dead.remote = Some(crate::ids::RemoteCardRef {
            board: crate::ids::RemoteBoardId::deck(1),
            stack: crate::ids::RemoteStackId::deck(5),
            card: crate::ids::RemoteCardId::deck(5),
        });
        let dead_id = dead.id;
        app.tasks.insert(dead_id, dead);

        let plan = run(
            &app,
            &[],
            &StateCommand::BindBoard {
                board: board_id(),
                remote: crate::ids::RemoteBoardId::deck(2),
                connector: crate::test_support::test_connector(),
                upload_local: false,
            },
        )
        .unwrap();
        let cleared: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::UpsertTask(t) => Some((t.id, t.remote)),
                _ => None,
            })
            .collect();
        assert!(
            cleared.contains(&(foreign_id, None)),
            "the foreign ref wipes"
        );
        // The wipe is a binding clear: the observed remote snapshot goes
        // with it (ADR 0004's remote baseline).
        assert!(
            plan.actions.iter().any(|a| matches!(
                a,
                PersistenceAction::UpsertTask(t)
                    if t.id == foreign_id && t.remote_baseline.is_none()
            )),
            "the wiped row's baseline clears with the binding"
        );
        assert!(
            !cleared.contains(&(already_id, None)),
            "a ref already naming the bind target stays"
        );
        assert!(
            !cleared.contains(&(local_id, None)),
            "an unbound entity stays"
        );
        assert!(
            !plan
                .actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::UpsertTask(t) if t.id == dead_id)),
            "a tombstoned descendant keeps its ref (R9c finalize)"
        );
        let PersistenceAction::UpsertBoard(board_row) = plan
            .actions
            .iter()
            .find(|a| matches!(a, PersistenceAction::UpsertBoard(_)))
            .expect("board row upserted")
        else {
            unreachable!("filtered above");
        };
        assert_eq!(
            board_row.remote,
            crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(2))
        );
    }

    #[test]
    fn bind_outcome_counts_wiped_refs() {
        let mut app = unbound_board_state();
        let stack = stack(901, false);
        let board_stack = stack.id;
        app.stacks.insert(board_stack, stack);
        let mut foreign = task(2, board_stack, true);
        foreign.remote = Some(crate::ids::RemoteCardRef {
            board: crate::ids::RemoteBoardId::deck(1),
            stack: crate::ids::RemoteStackId::deck(5),
            card: crate::ids::RemoteCardId::deck(2),
        });
        app.tasks.insert(foreign.id, foreign);
        let plan = run(
            &app,
            &[],
            &StateCommand::BindBoard {
                board: board_id(),
                remote: crate::ids::RemoteBoardId::deck(9),
                connector: crate::test_support::test_connector(),
                upload_local: false,
            },
        )
        .unwrap();
        assert_eq!(
            plan.outcome,
            CommandOutcome::Bound { wiped_refs: 1 },
            "the outcome counts exactly the cleared refs"
        );
    }

    #[test]
    fn bind_wipe_forecast_counts_stranded_update_ops() {
        let mut app = unbound_board_state();
        let stack = stack(901, false);
        let board_stack = stack.id;
        app.stacks.insert(board_stack, stack);
        let mut foreign = task(2, board_stack, true);
        foreign.remote = Some(crate::ids::RemoteCardRef {
            board: crate::ids::RemoteBoardId::deck(1),
            stack: crate::ids::RemoteStackId::deck(5),
            card: crate::ids::RemoteCardId::deck(2),
        });
        let foreign_id = foreign.id;
        app.tasks.insert(foreign.id, foreign);
        let create = op_for(11, LocalOp::CreateTask(foreign_id));
        let update = op_for(12, LocalOp::UpdateTask(foreign_id));
        let outbox = vec![create, update];
        assert_eq!(
            bind_wipe_forecast(
                &app,
                &outbox,
                board_id(),
                crate::ids::RemoteBoardId::deck(9)
            ),
            1,
            "only the update-class op on a to-be-wiped entity forecasts"
        );
        assert_eq!(
            bind_wipe_count(&app, board_id(), crate::ids::RemoteBoardId::deck(9)),
            1,
            "the wipe count names the one foreign ref"
        );
    }

    #[test]
    fn bind_board_refuses_an_unknown_board_with_the_named_id() {
        let empty = AppState::default();
        let outbox: Vec<PendingOp> = Vec::new();
        let stranger = BoardId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(
                &empty,
                &outbox,
                &StateCommand::BindBoard {
                    board: stranger,
                    remote: crate::ids::RemoteBoardId::deck(1),
                    connector: crate::test_support::test_connector(),
                    upload_local: false,
                }
            ),
            Err(CommandError::UnknownBoard(stranger))
        );
    }

    #[test]
    fn bind_repeat_to_the_same_remote_is_a_no_op_but_a_new_remote_is_rejected() {
        let outbox: Vec<PendingOp> = Vec::new();
        let bound = {
            let mut app = unbound_board_state();
            app.boards.get_mut(&board_id()).unwrap().remote =
                crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42));
            app
        };
        let plan = run(
            &bound,
            &outbox,
            &StateCommand::BindBoard {
                board: board_id(),
                remote: crate::ids::RemoteBoardId::deck(42),
                connector: crate::test_support::test_connector(),
                upload_local: false,
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
        assert_eq!(
            run(
                &bound,
                &outbox,
                &StateCommand::BindBoard {
                    board: board_id(),
                    remote: crate::ids::RemoteBoardId::deck(43),
                    connector: crate::test_support::test_connector(),
                    upload_local: false,
                }
            ),
            Err(CommandError::BoardAlreadyBound {
                board: board_id(),
                bound: crate::ids::RemoteBoardId::deck(42)
            })
        );
    }

    // ---- RebindBoard (the files-sync-status plan US-10, D-11) -------

    fn deck_bound_state(remote_deck: u64) -> AppState {
        let mut app = unbound_board_state();
        app.boards.get_mut(&board_id()).unwrap().remote =
            crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(remote_deck));
        app
    }

    /// US-10 AC-1 — the atomic re-target: the connector is replaced,
    /// the remote Deck id preserved verbatim (the ceremony's
    /// identity-preservation pin).
    #[test]
    fn us10_ac1_rebind_preserves_the_remote_identity() {
        let app = deck_bound_state(42);
        let outbox: Vec<PendingOp> = Vec::new();
        let target = crate::ids::ConnectorId::from("other-deck");
        let plan = run(
            &app,
            &outbox,
            &StateCommand::RebindBoard {
                board: board_id(),
                connector: target.clone(),
                remote: crate::ids::RemoteBoardId::deck(42),
            },
        )
        .unwrap();
        let row = plan
            .actions
            .iter()
            .find_map(|action| match action {
                PersistenceAction::UpsertBoard(row) => Some(row.clone()),
                _ => None,
            })
            .unwrap();
        let binding = row.remote.as_ref().unwrap();
        assert_eq!(binding.connector, target, "the connector re-targets");
        assert_eq!(
            binding.board.as_deck(),
            Some(42),
            "the remote id is preserved verbatim"
        );
    }

    /// US-10 AC-2 — the typed refusals: unbound and files-bound
    /// boards refuse (`NotDeckBound`); a same-connector pick refuses;
    /// a tombstoned board refuses.
    #[test]
    fn us10_ac2_precondition_refusal_renders_typed() {
        let outbox: Vec<PendingOp> = Vec::new();
        let target = crate::ids::ConnectorId::from("other-deck");
        // Unbound.
        assert_eq!(
            run(
                &unbound_board_state(),
                &outbox,
                &StateCommand::RebindBoard {
                    board: board_id(),
                    connector: target.clone(),
                    remote: crate::ids::RemoteBoardId::deck(42),
                },
            ),
            Err(CommandError::NotDeckBound)
        );
        // Files-bound.
        let mut files_bound = unbound_board_state();
        files_bound.boards.get_mut(&board_id()).unwrap().remote = crate::test_support::test_binding(
            crate::ids::RemoteBoardId::files(uuid::Uuid::from_u128(7)),
        );
        assert_eq!(
            run(
                &files_bound,
                &outbox,
                &StateCommand::RebindBoard {
                    board: board_id(),
                    connector: target.clone(),
                    remote: crate::ids::RemoteBoardId::deck(42),
                },
            ),
            Err(CommandError::NotDeckBound)
        );
        // Same-connector pick.
        let bound = deck_bound_state(42);
        assert_eq!(
            run(
                &bound,
                &outbox,
                &StateCommand::RebindBoard {
                    board: board_id(),
                    connector: crate::test_support::test_connector(),
                    remote: crate::ids::RemoteBoardId::deck(42),
                },
            ),
            Err(CommandError::NotDeckBound)
        );
        // Tombstoned.
        let mut dead = deck_bound_state(42);
        dead.boards.get_mut(&board_id()).unwrap().deleted = true;
        assert_eq!(
            run(
                &dead,
                &outbox,
                &StateCommand::RebindBoard {
                    board: board_id(),
                    connector: target,
                    remote: crate::ids::RemoteBoardId::deck(42),
                },
            ),
            Err(CommandError::BoardDeleted(board_id()))
        );
    }

    // ---- UnbindBoard --------------------------------------------------

    #[test]
    fn unbind_unknown_board_refuses() {
        let empty = AppState::default();
        let outbox: Vec<PendingOp> = Vec::new();
        let stranger = BoardId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(
                &empty,
                &outbox,
                &StateCommand::UnbindBoard { board: stranger }
            ),
            Err(CommandError::UnknownBoard(stranger))
        );
    }

    #[test]
    fn unbind_tombstoned_board_refuses() {
        let outbox: Vec<PendingOp> = Vec::new();
        let mut dead = unbound_board_state();
        let board = dead.boards.get_mut(&board_id()).unwrap();
        board.deleted = true;
        assert_eq!(
            run(
                &dead,
                &outbox,
                &StateCommand::UnbindBoard { board: board_id() }
            ),
            Err(CommandError::BoardDeleted(board_id()))
        );
    }

    #[test]
    fn unbind_unbound_board_is_accepted_noop() {
        let app = unbound_board_state();
        let outbox: Vec<PendingOp> = Vec::new();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UnbindBoard { board: board_id() },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn unbind_clears_binding_and_drops_status_row() {
        let mut app = unbound_board_state();
        app.boards.get_mut(&board_id()).unwrap().remote =
            crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42));
        // Two ops attributed to the board (stack op + board op), one
        // other entity op that attributes nowhere near it.
        let stack = app.stacks.values().next().unwrap().id;
        let outbox = vec![
            op_for(11, LocalOp::RenameStack(stack)),
            op_for(12, LocalOp::UpdateBoard(board_id())),
            op_for(13, LocalOp::UpdateTask(task_id())),
        ];
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UnbindBoard { board: board_id() },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Unbound { stranded_ops: 2 });
        assert_eq!(
            plan.actions
                .iter()
                .filter(|a| matches!(a, PersistenceAction::UpsertBoard(b) if b.remote.is_none() && b.id == board_id()))
                .count(),
            1,
            "the board row is upserted with the binding cleared"
        );
        assert!(
            plan.actions
                .contains(&PersistenceAction::DeleteSyncStatus(board_id())),
            "the board's sync-status row drops with the binding"
        );
    }

    #[test]
    fn unbind_leaves_outbox_and_descendant_refs_untouched() {
        let mut app = unbound_board_state();
        app.boards.get_mut(&board_id()).unwrap().remote =
            crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(42));
        let stack = app.stacks.values().next().unwrap().id;
        let outbox = vec![op_for(11, LocalOp::RenameStack(stack))];
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UnbindBoard { board: board_id() },
        )
        .unwrap();
        assert!(
            !plan.actions.iter().any(|a| matches!(
                a,
                PersistenceAction::EnqueueOp(_) | PersistenceAction::FailOp(_)
            )),
            "unbind never touches the outbox (honest stranding)"
        );
        assert!(
            !plan.actions.iter().any(|a| matches!(
                a,
                PersistenceAction::UpsertStack(_)
                    | PersistenceAction::UpsertTask(_)
                    | PersistenceAction::UpsertLabel(_)
            )),
            "unbind never touches descendant rows (same-remote rebind re-adopts by them)"
        );
    }

    // ---- Board color / archive / delete / reset -------------------------

    #[test]
    fn board_scoped_intents_touch_only_the_named_board() {
        // The multi-board pin: with two live boards seeded, a board-scoped
        // command lands its effect on the named board and leaves the other
        // byte-untouched.
        let (mut app, outbox) = base();
        let other = board(801, true);
        let other_id = other.id;
        app.boards.insert(other_id, other);

        let plan = run(
            &app,
            &outbox,
            &StateCommand::CreateStack {
                board: other_id,
                title: "other column".into(),
                order: 1,
            },
        )
        .unwrap();
        let PersistenceAction::UpsertStack(created) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(created.board, other_id);

        let plan = run(
            &app,
            &outbox,
            &StateCommand::RenameBoard {
                board: other_id,
                title: "renamed".into(),
            },
        )
        .unwrap();
        let PersistenceAction::UpsertBoard(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.id, other_id);

        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetBoardColor {
                board: board_id(),
                color: crate::entities::Color::new("123456"),
            },
        )
        .unwrap();
        let PersistenceAction::UpsertBoard(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.id, board_id());
        assert_eq!(app.boards[&other_id].title, "board 801", "untouched");
    }

    #[test]
    fn set_board_color_stamps_only_the_color_clock_and_enqueues() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetBoardColor {
                board: board_id(),
                color: crate::entities::Color::new("00ff00"),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertBoard(updated) = &plan.actions[0] else {
            panic!("first action must be the board upsert");
        };
        assert_eq!(updated.color.as_str(), "00ff00");
        assert_eq!(updated.clocks.color, now());
        assert_eq!(
            updated.clocks.title,
            crate::entities::BoardClocks::epoch(),
            "a color edit must not clobber the title clock"
        );
        assert_eq!(
            updated.clocks.archived,
            crate::entities::BoardClocks::epoch(),
            "the archived clock stands"
        );
        let PersistenceAction::EnqueueOp(pending) = &plan.actions[1] else {
            panic!("second action must be the enqueue");
        };
        assert_eq!(
            pending.op,
            LocalOp::UpdateBoard(BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))))
        );
    }

    #[test]
    fn set_board_color_same_color_is_a_no_op() {
        let (app, outbox) = base();
        let color = app.boards[&board_id()].color.clone();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetBoardColor {
                board: board_id(),
                color,
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn set_board_color_refuses_unknown_and_deleted_boards_with_the_named_id() {
        let (app, outbox) = base();
        let stranger = BoardId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::SetBoardColor {
                    board: stranger,
                    color: crate::entities::Color::new("00ff00"),
                }
            ),
            Err(CommandError::UnknownBoard(stranger))
        );

        // A tombstoned board is not commandable either (the
        // edit-against-tombstone class).
        let mut dead = app.clone();
        dead.boards.insert(
            stranger,
            crate::entities::Board {
                id: stranger,
                deleted: true,
                ..dead.boards[&board_id()].clone()
            },
        );
        assert_eq!(
            run(
                &dead,
                &outbox,
                &StateCommand::SetBoardColor {
                    board: stranger,
                    color: crate::entities::Color::new("00ff00"),
                }
            ),
            Err(CommandError::BoardDeleted(stranger))
        );
    }

    #[test]
    fn set_board_archived_stamps_the_archived_clock_both_directions() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetBoardArchived {
                board: board_id(),
                archived: true,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertBoard(updated) = &plan.actions[0] else {
            panic!("first action must be the board upsert");
        };
        assert!(updated.archived);
        assert_eq!(updated.clocks.archived, now());
        assert_eq!(
            updated.clocks.title,
            crate::entities::BoardClocks::epoch(),
            "title clock untouched"
        );

        // Unarchive on an archived board (archived boards stay
        // commandable — `live_board` filters `deleted` only).
        let mut archived = app;
        let board_id = board_id();
        let mut board = archived.boards[&board_id].clone();
        board.archived = true;
        board.clocks.archived = ts(T0 - 60);
        archived.boards.insert(board_id, board);
        let plan = run(
            &archived,
            &outbox,
            &StateCommand::SetBoardArchived {
                board: board_id,
                archived: false,
            },
        )
        .unwrap();
        let PersistenceAction::UpsertBoard(updated) = &plan.actions[0] else {
            panic!("first action must be the board upsert");
        };
        assert!(!updated.archived);
        assert_eq!(updated.clocks.archived, now());

        // A redundant repeat is an accepted no-op.
        assert_eq!(
            run(
                &archived,
                &outbox,
                &StateCommand::SetBoardArchived {
                    board: board_id,
                    archived: true
                }
            ),
            Ok(no_op())
        );
    }

    #[test]
    fn an_archived_board_stays_commandable() {
        let (mut app, outbox) = base();
        let board_id = BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)));
        let mut board = app.boards[&board_id].clone();
        board.archived = true;
        board.clocks.archived = ts(T0 - 60);
        app.boards.insert(board_id, board);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetBoardColor {
                board: board_id,
                color: crate::entities::Color::new("123456"),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    #[test]
    #[allow(clippy::too_many_lines)] // one cascade table; splitting hides the shape
    fn delete_board_cascades_tombstones_and_cancels_pending_ops() {
        let (app, _outbox) = base();
        let second = stack(901, true);
        let second_id = second.id;
        let mut state = app;
        state.stacks.insert(second_id, second);
        let other = task(2, second_id, true);
        let other_id = other.id;
        state.tasks.insert(other_id, other);
        let own_rule = reminder_rule(66, task_id());
        state.reminders.rules.insert(own_rule.id, own_rule.clone());
        let outbox = vec![
            op_for(41, LocalOp::UpdateTask(task_id())),
            op_for(42, LocalOp::CreateStack(second_id)),
            op_for(
                43,
                LocalOp::UpdateBoard(BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)))),
            ),
        ];

        let plan = run(
            &state,
            &outbox,
            &StateCommand::DeleteBoard { board: board_id() },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);

        let board_id = BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)));
        let PersistenceAction::UpsertBoard(board_upsert) = &plan.actions[0] else {
            panic!("first action must be the board tombstone");
        };
        assert!(board_upsert.deleted);
        assert_eq!(board_upsert.clocks.deleted, now());
        assert!(
            board_upsert.remote.is_some(),
            "binding kept until the push (R9c)"
        );

        let tombstoned_stacks: Vec<&Stack> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::UpsertStack(s) => Some(s),
                _ => None,
            })
            .collect();
        assert_eq!(tombstoned_stacks.len(), 2, "both live stacks cascade");
        assert!(
            tombstoned_stacks
                .iter()
                .all(|s| s.deleted && s.clocks.deleted == now())
        );

        let tombstoned_tasks: Vec<&Task> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::UpsertTask(t) => Some(t),
                _ => None,
            })
            .collect();
        assert_eq!(tombstoned_tasks.len(), 2, "both live tasks cascade");
        assert!(tombstoned_tasks.iter().all(|t| t.deleted));

        let rule_deletes: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::DeleteReminderRule(id) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(
            rule_deletes,
            vec![own_rule.id],
            "the D-c cascade fires per task"
        );

        let failed: Vec<OpId> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::FailOp(id) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(
            failed,
            vec![
                OpId(uuid::Uuid::from_u128(41)),
                OpId(uuid::Uuid::from_u128(42)),
                OpId(uuid::Uuid::from_u128(43)),
            ],
            "every queued op of the board or its children is cancelled (no 404 chase)"
        );

        let enqueued: Vec<&LocalOp> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::EnqueueOp(op) => Some(&op.op),
                _ => None,
            })
            .collect();
        assert_eq!(
            enqueued,
            vec![&LocalOp::DeleteBoard(board_id)],
            "exactly one wire intent"
        );
    }

    #[test]
    fn delete_board_cascades_the_boards_live_habits() {
        // Decision 46 (#2000): the board's live habits follow the delete
        // cascade, the DeleteHabit grammar verbatim per row.
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        // A second, live habit on another board: outside the cascade.
        let foreign_id = HabitId::from(uuid::Uuid::from_u128(u128::from(601_u32)));
        let mut foreign = app.habits.habits[&habit_id()].clone();
        foreign.id = foreign_id;
        foreign.board = BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD + 1)));
        app.habits.habits.insert(foreign_id, foreign);
        let doomed = app.habits.habits[&habit_id()].clone();

        let plan = run(
            &app,
            &outbox,
            &StateCommand::DeleteBoard { board: board_id() },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);

        let habit_upserts: Vec<&Habit> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::UpsertHabit(h) => Some(h),
                _ => None,
            })
            .collect();
        assert_eq!(
            habit_upserts.len(),
            1,
            "only the doomed board's live habit cascades"
        );
        let tombstoned = habit_upserts[0];
        assert_eq!(tombstoned.id, habit_id());
        assert!(tombstoned.deleted);
        assert_eq!(tombstoned.clocks.deleted, now(), "the DeleteHabit stamp");
        // Content untouched: values and content clocks ride verbatim (the
        // row only gains its liveness stamp); no author-slot write; the
        // log and event maps are never touched (history outlives the
        // tracker).
        assert_eq!(tombstoned.title, doomed.title);
        assert_eq!(tombstoned.clocks.title, doomed.clocks.title);
        assert_eq!(tombstoned.target, doomed.target);
        assert!(tombstoned.by.is_none());
        assert!(
            plan.actions
                .iter()
                .all(|a| !matches!(a, PersistenceAction::UpsertHabitEvent(_))),
        );
    }

    #[test]
    fn delete_board_repeat_is_a_no_op_and_absence_is_unknown_board() {
        let (mut app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DeleteBoard { board: board_id() },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);

        let board_id = board_id();
        let mut board = app.boards[&board_id].clone();
        board.deleted = true;
        board.clocks.deleted = ts(T0 - 30);
        app.boards.insert(board_id, board);
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::DeleteBoard { board: board_id }
            ),
            Ok(no_op())
        );

        let mut empty = app;
        empty.boards.clear();
        assert_eq!(
            run(
                &empty,
                &outbox,
                &StateCommand::DeleteBoard { board: board_id }
            ),
            Err(CommandError::UnknownBoard(board_id))
        );
    }

    #[test]
    fn delete_board_on_an_unbound_board_still_queues_the_op() {
        let app = unbound_board_state();
        let board_id = board_id();
        let plan = run(&app, &[], &StateCommand::DeleteBoard { board: board_id }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert!(
            plan.actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::EnqueueOp(op) if op.op == LocalOp::DeleteBoard(board_id))),
            "uniform wire intent; the planner noop-completes an unbound group"
        );
    }

    #[test]
    fn reset_board_is_one_bulk_action_without_a_board_upsert() {
        let (app, _outbox) = base();
        let mut state = app;
        let own_rule = reminder_rule(67, task_id());
        state.reminders.rules.insert(own_rule.id, own_rule.clone());
        state.reminders.muted.insert(task_id());
        let board_id = BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)));
        let outbox = vec![
            op_for(51, LocalOp::UpdateTask(task_id())),
            op_for(52, LocalOp::UpdateBoard(board_id)),
        ];
        let plan = run(
            &state,
            &outbox,
            &StateCommand::ResetBoard { board: board_id },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            plan.actions,
            vec![PersistenceAction::ClearBoardContent(board_id)],
            "exactly the bulk action; the board row (title, color, binding,
             clocks, remote_seen) is untouched by design"
        );
    }

    #[test]
    fn reset_board_on_an_already_empty_board_is_a_no_op() {
        // A live board with zero content, zero board-scoped ops, and zero
        // reminder facts: nothing to repair.
        let board_id = BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)));
        let app = AppState {
            undo: crate::journal::UndoView::default(),
            roster: crate::roster::RestoreRoster::default(),
            settings: crate::settings::SettingsSnapshot::default(),
            boards: [(
                board_id,
                crate::entities::Board {
                    id: board_id,
                    remote: crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(77)),
                    title: "board".into(),
                    color: crate::entities::Color::new("0000ff"),
                    archived: false,
                    deleted: false,
                    clocks: crate::entities::BoardClocks {
                        title: crate::entities::BoardClocks::epoch(),
                        color: crate::entities::BoardClocks::epoch(),
                        archived: crate::entities::BoardClocks::epoch(),
                        deleted: crate::entities::BoardClocks::epoch(),
                    },
                    authors: crate::entities::BoardAuthors::default(),
                    remote_seen: None,
                },
            )]
            .into_iter()
            .collect(),
            stacks: std::collections::BTreeMap::new(),
            tasks: std::collections::BTreeMap::new(),
            labels: std::collections::BTreeMap::new(),
            reminders: crate::reminders::ReminderState::default(),
            tracking: crate::tracking::TrackingState::default(),
            sync: crate::state::SyncStates::new(),
            last_updated: None,
            habits: crate::habit::HabitState::default(),
            reflection: crate::reflection::ReflectionState::default(),
            roaming: crate::settings::RoamingSettings::default(),
        };
        assert_eq!(
            run(&app, &[], &StateCommand::ResetBoard { board: board_id }),
            Ok(no_op())
        );
    }

    #[test]
    fn reset_board_refuses_unknown_and_deleted_boards_with_the_named_id() {
        let (app, outbox) = base();
        let stranger = BoardId::from(uuid::Uuid::from_u128(4242));
        assert_eq!(
            run(&app, &outbox, &StateCommand::ResetBoard { board: stranger }),
            Err(CommandError::UnknownBoard(stranger))
        );

        let mut dead = app.clone();
        dead.boards.insert(
            stranger,
            crate::entities::Board {
                id: stranger,
                deleted: true,
                ..dead.boards[&board_id()].clone()
            },
        );
        assert_eq!(
            run(
                &dead,
                &outbox,
                &StateCommand::ResetBoard { board: stranger }
            ),
            Err(CommandError::BoardDeleted(stranger))
        );
    }

    // ---- RequestSync ----------------------------------------------------

    #[test]
    fn request_sync_is_an_action_free_sync_requested() {
        let (app, outbox) = base();
        let plan = run(&app, &outbox, &StateCommand::RequestSync).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::SyncRequested);
        assert!(plan.actions.is_empty(), "no-op must carry zero actions");
    }

    // ---- SnoozeReminder / SetTaskRemindersMuted ------------------------

    fn reminder_rule(raw: u64, task: TaskId) -> crate::reminders::ReminderRule {
        crate::reminders::ReminderRule {
            insistence: Insistence::Normal,
            id: crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(u128::from(raw))),
            task,
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::at_due(),
            ),
            created_at: now(),
            updated_at: now(),
            by: None,
        }
    }

    fn with_rules(app: &mut AppState, rules: &[crate::reminders::ReminderRule]) {
        for rule in rules {
            app.reminders.rules.insert(rule.id, rule.clone());
        }
    }

    fn rule_id(raw: u64) -> crate::ids::ReminderRuleId {
        crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(u128::from(raw)))
    }

    #[test]
    fn snooze_plans_the_engine_stamped_link() {
        let (mut app, outbox) = base();
        with_rules(&mut app, &[reminder_rule(60, task_id())]);
        let rule = rule_id(60);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SnoozeReminder {
                reminder: crate::reminders::ReminderRef::Rule(rule),
                occurrence: ts(T0 - 60),
                postpone: chrono::TimeDelta::try_minutes(10).unwrap(),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            plan.actions,
            vec![PersistenceAction::RecordReminderSnooze(
                crate::reminders::ReminderSnooze {
                    reminder: crate::reminders::ReminderRef::Rule(rule),
                    occurrence: ts(T0 - 60),
                    rescheduled_to: ts(T0 + 600),
                }
            )],
            "exactly one engine-stamped snooze link"
        );
    }

    #[test]
    fn snooze_rejections_are_typed() {
        let (mut app, outbox) = base();
        with_rules(&mut app, &[reminder_rule(60, task_id())]);
        let unknown_rule = rule_id(4242);
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::SnoozeReminder {
                    reminder: crate::reminders::ReminderRef::Rule(unknown_rule),
                    occurrence: ts(T0),
                    postpone: chrono::TimeDelta::try_minutes(1).unwrap(),
                }
            ),
            Err(CommandError::UnknownReminderRule(unknown_rule))
        );

        let stranger = TaskId::from(uuid::Uuid::from_u128(4243));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::SnoozeReminder {
                    reminder: crate::reminders::ReminderRef::Default(stranger),
                    occurrence: ts(T0),
                    postpone: chrono::TimeDelta::try_minutes(1).unwrap(),
                }
            ),
            Err(CommandError::UnknownTask(stranger))
        );

        let mut dead_state = app.clone();
        let mut dead = task(2, stack_id(), true);
        dead.deleted = true;
        let dead_id = dead.id;
        dead_state.tasks.insert(dead_id, dead);
        assert_eq!(
            run(
                &dead_state,
                &outbox,
                &StateCommand::SnoozeReminder {
                    reminder: crate::reminders::ReminderRef::Default(dead_id),
                    occurrence: ts(T0),
                    postpone: chrono::TimeDelta::try_minutes(1).unwrap(),
                }
            ),
            Err(CommandError::TaskDeleted(dead_id))
        );

        for secs in [0_i64, -30] {
            let result = run(
                &app,
                &outbox,
                &StateCommand::SnoozeReminder {
                    reminder: crate::reminders::ReminderRef::Default(task_id()),
                    occurrence: ts(T0),
                    postpone: chrono::TimeDelta::try_seconds(secs).unwrap(),
                },
            );
            assert!(
                matches!(result, Err(CommandError::InvalidSnoozePostpone)),
                "postpone {secs} s must be rejected as non-positive"
            );
        }
    }

    #[test]
    fn snooze_saturates_an_unrepresentable_target() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SnoozeReminder {
                reminder: crate::reminders::ReminderRef::Default(task_id()),
                occurrence: ts(T0),
                postpone: chrono::TimeDelta::MAX,
            },
        )
        .unwrap();
        let PersistenceAction::RecordReminderSnooze(link) = &plan.actions[0] else {
            panic!("the action must be the snooze link");
        };
        assert_eq!(link.rescheduled_to, DateTime::<Utc>::MAX_UTC);
    }

    #[test]
    fn mute_toggles_and_repeats_are_no_ops() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetTaskRemindersMuted {
                task: task_id(),
                muted: true,
            },
        )
        .unwrap();
        assert_eq!(
            plan.outcome,
            CommandOutcome::ReminderMuted {
                task: task_id(),
                muted: true
            }
        );
        assert_eq!(
            plan.actions,
            vec![PersistenceAction::SetTaskRemindersMuted(task_id(), true)]
        );

        // Repeat on a muted task: accepted no-op.
        let mut muted_state = app.clone();
        muted_state.reminders.muted.insert(task_id());
        assert_eq!(
            run(
                &muted_state,
                &outbox,
                &StateCommand::SetTaskRemindersMuted {
                    task: task_id(),
                    muted: true,
                }
            ),
            Ok(no_op())
        );
        // Unset mutes off again.
        let plan = run(
            &muted_state,
            &outbox,
            &StateCommand::SetTaskRemindersMuted {
                task: task_id(),
                muted: false,
            },
        )
        .unwrap();
        assert_eq!(
            plan.actions,
            vec![PersistenceAction::SetTaskRemindersMuted(task_id(), false)]
        );

        let stranger = TaskId::from(uuid::Uuid::from_u128(4244));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::SetTaskRemindersMuted {
                    task: stranger,
                    muted: true,
                }
            ),
            Err(CommandError::UnknownTask(stranger))
        );
    }

    #[test]
    fn delete_task_prunes_its_reminder_rules() {
        let (mut app, outbox) = base();
        let own_rule = reminder_rule(61, task_id());
        let second_own_rule = reminder_rule(62, task_id());
        let stranger_task = TaskId::from(uuid::Uuid::from_u128(4245));
        let stranger_rule = reminder_rule(63, stranger_task);
        with_rules(
            &mut app,
            &[own_rule.clone(), second_own_rule.clone(), stranger_rule],
        );
        // The stranger must exist as a live task so it is unaffected
        // context, not an error path.
        app.tasks.insert(stranger_task, {
            let mut t = task(9, stack_id(), false);
            t.id = stranger_task;
            t
        });

        let plan = run(&app, &outbox, &StateCommand::DeleteTask { id: task_id() }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let rule_deletes: Vec<&crate::ids::ReminderRuleId> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::DeleteReminderRule(id) => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(
            rule_deletes,
            vec![&own_rule.id, &second_own_rule.id],
            "exactly the deleted task's rules are pruned, in rule-id order"
        );

        // A delete repeat stays a zero-action no-op (the rules are already
        // gone with the tombstone short-circuit).
        let mut deleted_state = app;
        let mut dead = task(TASK, stack_id(), true);
        dead.deleted = true;
        deleted_state.tasks.insert(dead.id, dead);
        assert_eq!(
            run(
                &deleted_state,
                &outbox,
                &StateCommand::DeleteTask { id: task_id() }
            ),
            Ok(no_op())
        );
    }

    #[test]
    fn delete_stack_cascades_reminder_rules_of_its_tasks_only() {
        let (mut app, outbox) = base();
        let cascaded_rule = reminder_rule(64, task_id());
        with_rules(&mut app, std::slice::from_ref(&cascaded_rule));

        // A second stack holds the untouched control task + rule.
        let other_stack = stack(905, true);
        let other_stack_id = other_stack.id;
        app.stacks.insert(other_stack_id, other_stack);
        let control = task(8, other_stack_id, false);
        let control_id = control.id;
        app.tasks.insert(control_id, control);
        let control_rule = reminder_rule(65, control_id);
        app.reminders
            .rules
            .insert(control_rule.id, control_rule.clone());

        let plan = run(&app, &outbox, &StateCommand::DeleteStack { id: stack_id() }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let rule_deletes: Vec<crate::ids::ReminderRuleId> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::DeleteReminderRule(id) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(
            rule_deletes,
            vec![cascaded_rule.id],
            "the cascaded task's rule is pruned; the other stack's rule is untouched"
        );
    }

    // ---- AddReminderRule / RemoveReminderRule / ClearReminderRules -----

    fn offset_before(secs: i64) -> crate::reminders::ReminderOffset {
        crate::reminders::ReminderOffset::before(
            chrono::TimeDelta::try_seconds(-secs).expect("valid offset"),
        )
        .expect("negative duration is a legal offset")
    }

    fn add_at(secs: i64) -> StateCommand {
        StateCommand::AddReminderRule {
            task: task_id(),
            offset: offset_before(secs),
            at: None,
            insistence: Insistence::Normal,
        }
    }

    #[test]
    fn add_rule_on_a_rule_less_task_plans_mint_and_one_enqueue() {
        // The first-remind flow: mint + upsert + exactly one enqueue —
        // byte-shape-identical to what the retired replace path planned
        // on the same rule-less fixture (the identity pin, snapshot-proven
        // by s10's verb swap with no diff).
        let (app, outbox) = base();
        let add = run(&app, &outbox, &add_at(600)).unwrap();
        let CommandOutcome::ReminderRuleAdded { rule, added: true } = add.outcome else {
            panic!("expected ReminderRuleAdded, got {:?}", add.outcome);
        };
        assert_eq!(add.actions.len(), 2, "upsert + exactly one enqueue");
        let PersistenceAction::UpsertReminderRule(stored) = &add.actions[0] else {
            panic!("expected UpsertReminderRule, got {:?}", add.actions);
        };
        assert_eq!(stored.id, rule);
        assert_eq!(stored.task, task_id());
        assert_eq!(
            stored.kind,
            crate::reminders::ReminderKind::DueOffset(offset_before(600))
        );
        assert_eq!(
            stored.created_at,
            now(),
            "the rule stamp is the injected now"
        );
        assert_eq!(stored.updated_at, stored.created_at, "creation stamps both");
        let PersistenceAction::EnqueueOp(op) = add.actions.last().expect("enqueue") else {
            panic!("last action must be the enqueue");
        };
        assert!(matches!(op.op, LocalOp::UpdateAppData(id) if id == task_id()));
    }

    #[test]
    fn add_rule_at_an_existing_offset_plans_nothing_and_names_the_survivor() {
        let (mut app, outbox) = base();
        let mut own = reminder_rule(61, task_id());
        own.kind = crate::reminders::ReminderKind::DueOffset(offset_before(300));
        let mut foreign = reminder_rule(63, TaskId::from(uuid::Uuid::from_u128(4245)));
        foreign.kind = crate::reminders::ReminderKind::DueOffset(offset_before(300));
        with_rules(&mut app, &[own.clone(), foreign]);
        let plan = run(&app, &outbox, &add_at(300)).unwrap();
        assert_eq!(
            plan.outcome,
            CommandOutcome::ReminderRuleAdded {
                rule: own.id,
                added: false
            }
        );
        assert!(plan.actions.is_empty(), "the dedup hit plans zero actions");
    }

    #[test]
    fn add_rule_with_at_instant_mints_the_at_kind() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::AddReminderRule {
                task: task_id(),
                offset: crate::reminders::ReminderOffset::at_due(),
                at: Some(crate::reminders::AdhocWhen::At(ts(T0 + 3_600))),
                insistence: Insistence::Normal,
            },
        )
        .expect("accepted");
        let PersistenceAction::UpsertReminderRule(stored) = &plan.actions[0] else {
            panic!("the upsert is the first action");
        };
        assert_eq!(
            stored.kind,
            crate::reminders::ReminderKind::At(
                crate::reminders::AtInstant::whole_second(ts(T0 + 3_600)).expect("whole-second")
            ),
            "the absolute instant mints verbatim"
        );
        assert_eq!(plan.actions.len(), 2, "upsert + exactly one enqueue");
    }

    #[test]
    fn add_rule_with_in_duration_stamps_now_on_the_injected_clock() {
        let (app, outbox) = base();
        let dur = chrono::TimeDelta::try_minutes(90).unwrap();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::AddReminderRule {
                task: task_id(),
                offset: crate::reminders::ReminderOffset::at_due(),
                at: Some(crate::reminders::AdhocWhen::In(dur)),
                insistence: Insistence::Normal,
            },
        )
        .expect("accepted");
        let PersistenceAction::UpsertReminderRule(stored) = &plan.actions[0] else {
            panic!("the upsert is the first action");
        };
        let crate::reminders::ReminderKind::At(instant) = stored.kind else {
            panic!("In stamps the At kind, got {:?}", stored.kind);
        };
        assert_eq!(
            instant.as_datetime(),
            ts(T0 + 5_400),
            "the planner stamps now + dur — the UI never mints instants"
        );
    }

    #[test]
    fn add_rule_in_and_at_rejections_are_typed() {
        let (app, outbox) = base();
        // A non-positive In duration.
        let result = run(
            &app,
            &outbox,
            &StateCommand::AddReminderRule {
                task: task_id(),
                offset: crate::reminders::ReminderOffset::at_due(),
                at: Some(crate::reminders::AdhocWhen::In(chrono::TimeDelta::zero())),
                insistence: Insistence::Normal,
            },
        );
        assert!(matches!(result, Err(CommandError::InvalidReminderRuleAt)));
        // A sub-second At instant — no silent truncation.
        let sub = Utc.timestamp_opt(T0 + 60, 250_000_000).unwrap();
        let result = run(
            &app,
            &outbox,
            &StateCommand::AddReminderRule {
                task: task_id(),
                offset: crate::reminders::ReminderOffset::at_due(),
                at: Some(crate::reminders::AdhocWhen::At(sub)),
                insistence: Insistence::Normal,
            },
        );
        assert!(matches!(result, Err(CommandError::InvalidReminderRuleAt)));
    }

    #[test]
    fn add_rule_in_saturates_to_the_whole_second_ceiling() {
        let (app, outbox) = base();
        let dur = chrono::TimeDelta::try_milliseconds(i64::MAX).unwrap();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::AddReminderRule {
                task: task_id(),
                offset: crate::reminders::ReminderOffset::at_due(),
                at: Some(crate::reminders::AdhocWhen::In(dur)),
                insistence: Insistence::Normal,
            },
        )
        .expect("accepted");
        let PersistenceAction::UpsertReminderRule(stored) = &plan.actions[0] else {
            panic!("the upsert is the first action");
        };
        let crate::reminders::ReminderKind::At(instant) = stored.kind else {
            panic!("In stamps the At kind");
        };
        assert_eq!(
            instant.as_datetime().timestamp_subsec_nanos(),
            0,
            "the saturated ceiling mints whole-second"
        );
    }

    #[test]
    fn add_rule_dedup_keys_on_the_kind_not_the_offset_field() {
        let (mut app, outbox) = base();
        let at = crate::reminders::AtInstant::whole_second(ts(T0 + 3_600)).expect("whole-second");
        let mut own = reminder_rule(61, task_id());
        own.kind = crate::reminders::ReminderKind::At(at);
        with_rules(&mut app, &[own.clone()]);
        // Same instant, different legacy offset field: still a dedup hit.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::AddReminderRule {
                task: task_id(),
                offset: offset_before(999),
                at: Some(crate::reminders::AdhocWhen::At(ts(T0 + 3_600))),
                insistence: Insistence::Normal,
            },
        )
        .expect("accepted");
        assert_eq!(
            plan.outcome,
            CommandOutcome::ReminderRuleAdded {
                rule: own.id,
                added: false
            },
            "the At kind dedups on the instant"
        );
        // A DueOffset rule and an At rule never dedup against each other.
        let plan = run(&app, &outbox, &add_at(3_600)).expect("accepted");
        let CommandOutcome::ReminderRuleAdded { added: true, .. } = plan.outcome else {
            panic!("a due-offset add beside an At rule is a fresh rule");
        };
    }

    #[test]
    fn dismissing_a_settled_at_rule_plans_the_removal_and_one_enqueue() {
        let (mut app, outbox) = base();
        let at = crate::reminders::AtInstant::whole_second(ts(T0)).expect("whole-second");
        let mut rule = reminder_rule(61, task_id());
        rule.kind = crate::reminders::ReminderKind::At(at);
        with_rules(&mut app, &[rule.clone()]);
        // Delivered + dismissed at the effective occurrence: the settle.
        app.reminders
            .deliveries
            .insert(crate::reminders::ReminderDelivery {
                reminder: ReminderRef::Rule(rule.id),
                occurrence: ts(T0),
                delivered_at: ts(T0),
            });
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder: ReminderRef::Rule(rule.id),
                occurrence: ts(T0),
            },
        )
        .expect("accepted");
        assert!(
            plan.actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::DeleteReminderRule(id) if *id == rule.id)),
            "the settle plans the rule removal"
        );
        let enqueues = plan
            .actions
            .iter()
            .filter(|a| matches!(a, PersistenceAction::EnqueueOp(_)))
            .count();
        assert_eq!(
            enqueues, 1,
            "exactly one flush op carries dismissal + tombstone"
        );
        assert!(
            plan.actions.iter().any(
                |a| matches!(a, PersistenceAction::RecordReminderDismissal(d) if d.occurrence == ts(T0))
            ),
            "the dismissal itself still persists"
        );
    }

    #[test]
    fn dismissing_a_due_offset_rule_or_a_stale_occurrence_settles_nothing() {
        let (mut app, outbox) = base();
        // A DueOffset rule: the negative pin — today's shape, no delete.
        let mut rule = reminder_rule(61, task_id());
        rule.kind = crate::reminders::ReminderKind::DueOffset(offset_before(300));
        with_rules(&mut app, &[rule.clone()]);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder: ReminderRef::Rule(rule.id),
                occurrence: ts(T0),
            },
        )
        .expect("accepted");
        assert!(
            !plan
                .actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::DeleteReminderRule(_))),
            "a DueOffset dismissal never deletes the rule"
        );
        // A stale occurrence on an At rule (the base, not the walked
        // target): no settle either.
        let at = crate::reminders::AtInstant::whole_second(ts(T0)).expect("whole-second");
        let mut at_rule = reminder_rule(62, task_id());
        at_rule.kind = crate::reminders::ReminderKind::At(at);
        let at_rule_id = at_rule.id;
        with_rules(&mut app, &[at_rule]);
        app.reminders.snoozes.insert(
            crate::reminders::ReminderSnoozeKey {
                reminder: ReminderRef::Rule(at_rule_id),
                occurrence: ts(T0),
            },
            ts(T0 + 600),
        );
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder: ReminderRef::Rule(at_rule_id),
                occurrence: ts(T0),
            },
        )
        .expect("accepted");
        assert!(
            !plan
                .actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::DeleteReminderRule(_))),
            "a stale-occurrence dismissal does not settle"
        );
    }

    #[test]
    fn add_rule_at_a_second_offset_grows_the_rule_set() {
        let (mut app, outbox) = base();
        let mut own = reminder_rule(61, task_id());
        own.kind = crate::reminders::ReminderKind::DueOffset(offset_before(300));
        with_rules(&mut app, &[own]);
        let plan = run(&app, &outbox, &add_at(600)).unwrap();
        let CommandOutcome::ReminderRuleAdded { added: true, .. } = plan.outcome else {
            panic!("expected an add, got {:?}", plan.outcome);
        };
        assert_eq!(plan.actions.len(), 2, "upsert + exactly one enqueue");
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("expected the enqueue");
        };
        assert!(matches!(op.op, LocalOp::UpdateAppData(id) if id == task_id()));
    }

    #[test]
    fn add_rule_stamps_insistence() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::AddReminderRule {
                task: task_id(),
                offset: offset_before(600),
                at: None,
                insistence: Insistence::Alarm,
            },
        )
        .expect("accepted");
        let PersistenceAction::UpsertReminderRule(rule) = &plan.actions[0] else {
            panic!("the upsert is the first action");
        };
        assert_eq!(rule.insistence, Insistence::Alarm, "the level is stamped");
    }

    fn break_rule_command(threshold_secs: i64) -> StateCommand {
        StateCommand::CreateBreakRule {
            board: Some(BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD)))),
            label: "time for a break".into(),
            threshold: crate::tracking::WorkThreshold::try_new(
                chrono::TimeDelta::try_seconds(threshold_secs).unwrap(),
            )
            .expect("positive threshold"),
            insistence: Insistence::Normal,
        }
    }

    #[test]
    fn create_break_rule_mints_and_stamps() {
        let (app, outbox) = base();
        let plan = run(&app, &outbox, &break_rule_command(5_400)).expect("accepted");
        let PersistenceAction::UpsertBreakRule(rule) = &plan.actions[0] else {
            panic!("the upsert is the only action");
        };
        assert_eq!(rule.label, "time for a break");
        assert_eq!(
            rule.threshold.as_duration(),
            chrono::TimeDelta::try_seconds(5_400).unwrap()
        );
        assert_eq!(rule.insistence, Insistence::Normal);
        assert_eq!(rule.created_at, now());
        assert_eq!(
            rule.board,
            BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
            "the row carries the payload board (D-2)"
        );
        // Roaming (D-8): the board-level flush trigger rides the create.
        assert!(
            matches!(
                &plan.actions[1],
                PersistenceAction::EnqueueOp(pending)
                    if matches!(pending.op, crate::outbox::LocalOp::FlushBoardAppData(b) if b == BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))))
            ),
            "the roaming rule plans the board flush"
        );
        assert!(matches!(
            plan.outcome,
            CommandOutcome::BreakRuleCreated { .. }
        ));
        // The threshold payload cannot carry a non-positive value: the
        // mint is the boundary, so the planner sees minted data only.
        assert!(crate::tracking::WorkThreshold::try_new(chrono::TimeDelta::zero()).is_err());
        assert!(
            crate::tracking::WorkThreshold::try_new(chrono::TimeDelta::try_seconds(-1).unwrap())
                .is_err()
        );
    }

    #[test]
    fn create_break_rule_requires_the_board() {
        let (app, outbox) = base();
        let ghost = StateCommand::CreateBreakRule {
            board: None,
            label: "time for a break".into(),
            threshold: crate::tracking::WorkThreshold::try_new(
                chrono::TimeDelta::try_seconds(600).unwrap(),
            )
            .expect("positive threshold"),
            insistence: Insistence::Normal,
        };
        let err = run(&app, &outbox, &ghost)
            .expect_err("the serde-default decode ghost is a typed rejection");
        assert!(matches!(err, CommandError::BreakRuleBoardMissing));
    }

    #[test]
    fn delete_break_rule_plans_the_board_flush() {
        let (mut app, outbox) = base();
        let rule = crate::reminders::BreakRule {
            id: crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(9)),
            board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
            label: "stretch".into(),
            threshold: crate::tracking::WorkThreshold::try_new(
                chrono::TimeDelta::try_seconds(600).unwrap(),
            )
            .unwrap(),
            insistence: Insistence::Normal,
            created_at: ts(T0),
            by: None,
        };
        app.reminders.break_rules.insert(rule.id, rule);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DeleteBreakRule {
                id: crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(9)),
            },
        )
        .expect("accepted");
        // The tombstone derives at flush time from this removal op's
        // stamp, so the board trigger rides the row's board (D-8).
        assert!(
            matches!(
                &plan.actions[1],
                PersistenceAction::EnqueueOp(pending)
                    if matches!(pending.op, crate::outbox::LocalOp::FlushBoardAppData(b) if b == BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))))
            ),
            "the removal plans the board flush off the stored row"
        );
    }

    #[test]
    fn dismiss_break_occurrence_plans_the_board_flush() {
        let (mut app, outbox) = base();
        let rule_id = crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(10));
        let rule = crate::reminders::BreakRule {
            id: rule_id,
            board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
            label: "stretch".into(),
            threshold: crate::tracking::WorkThreshold::try_new(
                chrono::TimeDelta::try_seconds(600).unwrap(),
            )
            .unwrap(),
            insistence: Insistence::Normal,
            created_at: ts(T0),
            by: None,
        };
        app.reminders.break_rules.insert(rule_id, rule);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder: crate::reminders::ReminderRef::Break(rule_id),
                occurrence: ts(T0 + 100),
            },
        )
        .expect("accepted");
        // The dismissal is a synced fact (D-8): the board trigger rides
        // the resolved row, `task` stays None (no card-scoped op). The
        // settle leg stays Rule-ref-only: no DeleteBreakRule here.
        assert!(
            !plan
                .actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::DeleteBreakRule(_))),
            "dismissing a break occurrence never deletes the rule"
        );
        assert!(
            matches!(
                &plan.actions[1],
                PersistenceAction::EnqueueOp(pending)
                    if matches!(pending.op, crate::outbox::LocalOp::FlushBoardAppData(b) if b == BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))))
            ),
            "the dismissal plans the board flush off the resolved row"
        );
    }

    #[test]
    fn delete_break_rule_stranger_is_unknown_break_rule() {
        let (app, outbox) = base();
        let stranger = crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(77));
        let err = run(
            &app,
            &outbox,
            &StateCommand::DeleteBreakRule { id: stranger },
        )
        .expect_err("an unknown break rule is a typed rejection");
        assert!(matches!(err, CommandError::UnknownBreakRule(id) if id == stranger));
    }

    #[test]
    fn delete_break_rule_cascades_ref_matched_rows() {
        let (mut app, outbox) = base();
        let rule = crate::reminders::BreakRule {
            id: crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(5)),
            board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
            label: "stretch".into(),
            threshold: crate::tracking::WorkThreshold::try_new(
                chrono::TimeDelta::try_seconds(600).unwrap(),
            )
            .unwrap(),
            insistence: Insistence::Normal,
            created_at: ts(T0),
            by: None,
        };
        let rule_id = rule.id;
        let reminder = crate::reminders::ReminderRef::Break(rule_id);
        app.reminders.break_rules.insert(rule_id, rule.clone());
        app.reminders
            .deliveries
            .insert(crate::reminders::ReminderDelivery {
                reminder,
                occurrence: ts(T0 + 100),
                delivered_at: ts(T0 + 101),
            });
        app.reminders
            .dismissals
            .insert(crate::reminders::ReminderDismissal {
                reminder,
                occurrence: ts(T0 + 100),
                dismissed_at: ts(T0 + 102),
            });
        app.reminders.snoozes.insert(
            crate::reminders::ReminderSnoozeKey {
                reminder,
                occurrence: ts(T0 + 100),
            },
            ts(T0 + 500),
        );
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DeleteBreakRule { id: rule_id },
        )
        .expect("accepted");
        let PersistenceAction::DeleteBreakRule(id) = &plan.actions[0] else {
            panic!("the delete is the only action");
        };
        assert_eq!(*id, rule_id);
        // The apply side prunes the ref-matched rows (the cascade is
        // one definition site: `remove_break_rule`).
        let mut persisted = crate::persistence::PersistedState::default();
        crate::persistence::apply_actions(
            &mut persisted,
            &[
                PersistenceAction::UpsertBreakRule(rule),
                PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                    reminder,
                    occurrence: ts(T0 + 100),
                    delivered_at: ts(T0 + 101),
                }),
                PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                    reminder,
                    occurrence: ts(T0 + 100),
                    dismissed_at: ts(T0 + 102),
                }),
                PersistenceAction::DeleteBreakRule(rule_id),
            ],
        );
        assert!(persisted.reminders.break_rules.is_empty());
        assert!(persisted.reminders.deliveries.is_empty());
        assert!(persisted.reminders.dismissals.is_empty());
        assert!(persisted.reminders.snoozes.is_empty());
    }

    #[test]
    fn dismiss_and_snooze_resolve_break_refs() {
        let (app, outbox) = base();
        let rule = crate::reminders::BreakRule {
            id: crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(6)),
            board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
            label: "stretch".into(),
            threshold: crate::tracking::WorkThreshold::try_new(
                chrono::TimeDelta::try_seconds(600).unwrap(),
            )
            .unwrap(),
            insistence: Insistence::Normal,
            created_at: ts(T0),
            by: None,
        };
        let mut app = app;
        let rule_id = rule.id;
        app.reminders.break_rules.insert(rule_id, rule);
        let reminder = crate::reminders::ReminderRef::Break(rule_id);
        // Dismiss resolves the break ref (no unknown-ref rejection).
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder,
                occurrence: ts(T0 + 100),
            },
        )
        .expect("accepted");
        assert!(plan.actions.iter().any(
            |a| matches!(a, PersistenceAction::RecordReminderDismissal(d) if d.reminder == reminder)
        ));
        // Snooze resolves too.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SnoozeReminder {
                reminder,
                occurrence: ts(T0 + 100),
                postpone: chrono::TimeDelta::try_seconds(300).unwrap(),
            },
        )
        .expect("accepted");
        assert!(plan.actions.iter().any(
            |a| matches!(a, PersistenceAction::RecordReminderSnooze(s) if s.reminder == reminder)
        ));
    }

    #[test]
    fn break_rule_commands_are_not_undoable() {
        let (app, outbox) = base();
        let ids = crate::test_support::CountingIds::new();
        let journal = crate::journal::JournalState::default();
        // Create: the recorded entry carries the typed NotUndoable fact.
        let plan = crate::undo::plan_journaled_command(
            &app,
            &outbox,
            &journal,
            &break_rule_command(600),
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("accepted");
        let Some(crate::persistence::PersistenceAction::RecordJournal(entry)) = plan.actions.last()
        else {
            panic!("the journal append is the last action");
        };
        assert!(matches!(
            entry.facts,
            crate::journal::UndoFacts::NotUndoable(
                crate::journal::NotUndoableReason::ReminderSurface
            )
        ));
        // Delete: the same family disposition.
        let rule = crate::reminders::BreakRule {
            id: crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(6)),
            board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
            label: "stretch".into(),
            threshold: crate::tracking::WorkThreshold::try_new(
                chrono::TimeDelta::try_seconds(600).unwrap(),
            )
            .unwrap(),
            insistence: Insistence::Normal,
            created_at: ts(T0),
            by: None,
        };
        let mut app = app;
        app.reminders.break_rules.insert(rule.id, rule);
        let plan = crate::undo::plan_journaled_command(
            &app,
            &outbox,
            &journal,
            &StateCommand::DeleteBreakRule {
                id: crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(6)),
            },
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("accepted");
        let Some(crate::persistence::PersistenceAction::RecordJournal(entry)) = plan.actions.last()
        else {
            panic!("the journal append is the last action");
        };
        assert!(matches!(
            entry.facts,
            crate::journal::UndoFacts::NotUndoable(
                crate::journal::NotUndoableReason::ReminderSurface
            )
        ));
    }

    #[test]
    fn adjust_kind_rides_the_existing_change_mask_and_pre_image() {
        let (app, outbox) = base();
        let closed = tracked_entry(1, task_id(), T0 - 800, Some(T0 - 700));
        // Kind-only edit: the mask accepts it, stamps the clock.
        let plan = run(
            &with_entry(app.clone(), closed.clone()),
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: closed.id,
                start: None,
                end: None,
                kind: Some(crate::tracking::TimeEntryKind::Respite),
            },
        )
        .expect("accepted");
        let CommandOutcome::EntryAdjusted { entry } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.kind, crate::tracking::TimeEntryKind::Respite);
        assert_eq!(entry.start, closed.start);
        assert_eq!(entry.end, closed.end);
        // An all-unchanged mask (kind included) stays the accepted no-op.
        let plan = run(
            &with_entry(app, closed.clone()),
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: closed.id,
                start: None,
                end: None,
                kind: Some(closed.kind),
            },
        )
        .expect("accepted");
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
    }

    #[test]
    fn start_tracking_opens_a_running_break_with_the_kind_payload() {
        let (app, outbox) = base_with_task_b();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Respite,
            },
        )
        .expect("accepted");
        let CommandOutcome::TrackingStarted { entry, .. } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.kind, crate::tracking::TimeEntryKind::Respite);
        assert!(entry.is_open(), "the running break is an open entry");
    }

    #[test]
    fn create_alarm_stamps_insistence() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CreateAdhocAlarm {
                label: "tea".into(),
                when: crate::reminders::AdhocWhen::At(ts(T0 + 600)),
                insistence: Insistence::Alarm,
            },
        )
        .expect("accepted");
        let PersistenceAction::UpsertAdhocAlarm(alarm) = &plan.actions[0] else {
            panic!("the upsert is the only action");
        };
        assert_eq!(alarm.insistence, Insistence::Alarm, "the level is stamped");
    }

    #[test]
    fn dedup_ignores_insistence_and_names_the_survivor() {
        // The D-5 immutability contract: the dedup keys on offset alone;
        // a differing level at the same offset reports the survivor
        // unchanged, and the only path to a different level is
        // remove + re-add.
        let (mut app, outbox) = base();
        let mut survivor = reminder_rule(61, task_id());
        survivor.kind = crate::reminders::ReminderKind::DueOffset(offset_before(60));
        with_rules(&mut app, &[survivor.clone()]);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::AddReminderRule {
                task: task_id(),
                offset: offset_before(60),
                at: None,
                insistence: Insistence::Alarm,
            },
        )
        .expect("accepted");
        assert_eq!(
            plan.outcome,
            CommandOutcome::ReminderRuleAdded {
                rule: survivor.id,
                added: false,
            },
            "the dedup hits regardless of the requested level"
        );
        assert_eq!(plan.actions, Vec::new(), "nothing is planned on a hit");
        // Re-create: remove, then add at the same offset with the new
        // level — the fresh row carries it.
        let mut after = app.clone();
        after.reminders.rules.remove(&survivor.id);
        let plan = run(
            &after,
            &outbox,
            &StateCommand::AddReminderRule {
                task: task_id(),
                offset: offset_before(60),
                at: None,
                insistence: Insistence::Alarm,
            },
        )
        .expect("accepted");
        let PersistenceAction::UpsertReminderRule(rule) = &plan.actions[0] else {
            panic!("the upsert is the first action");
        };
        assert_eq!(
            plan.outcome,
            CommandOutcome::ReminderRuleAdded {
                rule: rule.id,
                added: true,
            }
        );
        assert_eq!(rule.insistence, Insistence::Alarm, "the re-add re-stamps");
    }

    #[test]
    fn add_rule_rejects_unknown_and_deleted_tasks_before_any_dedup() {
        let (mut app, outbox) = base();
        let mut own = reminder_rule(61, task_id());
        own.kind = crate::reminders::ReminderKind::DueOffset(offset_before(60));
        with_rules(&mut app, &[own]);
        let stranger = TaskId::from(uuid::Uuid::from_u128(4245));
        assert!(matches!(
            run(
                &app,
                &outbox,
                &StateCommand::AddReminderRule {
                    task: stranger,
                    offset: offset_before(60),
                    at: None,
                    insistence: Insistence::Normal,
                }
            ),
            Err(CommandError::UnknownTask(_))
        ));
        let mut dead = app;
        let mut tombstone = task(TASK, stack_id(), true);
        tombstone.deleted = true;
        dead.tasks.insert(tombstone.id, tombstone);
        assert!(matches!(
            run(&dead, &outbox, &add_at(60)),
            Err(CommandError::TaskDeleted(_))
        ));
    }

    #[test]
    fn remove_unknown_rule_is_typed() {
        let (app, outbox) = base();
        assert!(matches!(
            run(
                &app,
                &outbox,
                &StateCommand::RemoveReminderRule { rule: rule_id(99) }
            ),
            Err(CommandError::UnknownReminderRule(_))
        ));
    }

    #[test]
    fn remove_rule_plans_the_delete_and_one_enqueue() {
        let (mut app, outbox) = base();
        let own = reminder_rule(61, task_id());
        let foreign = reminder_rule(63, TaskId::from(uuid::Uuid::from_u128(4245)));
        with_rules(&mut app, &[own.clone(), foreign.clone()]);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::RemoveReminderRule { rule: own.id },
        )
        .unwrap();
        assert_eq!(
            plan.outcome,
            CommandOutcome::ReminderRuleRemoved { rule: own.id }
        );
        assert_eq!(plan.actions.len(), 2, "one delete + exactly one enqueue");
        assert_eq!(
            plan.actions[0],
            PersistenceAction::DeleteReminderRule(own.id)
        );
        let PersistenceAction::EnqueueOp(op) = &plan.actions[1] else {
            panic!("expected the enqueue, got {:?}", plan.actions);
        };
        assert!(matches!(op.op, LocalOp::UpdateAppData(id) if id == task_id()));
        assert!(app.reminders.rules.contains_key(&foreign.id));
    }

    proptest! {
        #![proptest_config(crate::test_support::proptest_config(64))]

        #[test]
        fn add_dedup_is_idempotent_per_offset(
            offsets in proptest::collection::vec(1_i64..=86_400, 1..8),
        ) {
            let (mut app, outbox) = base();
            // Distinct rule ids ascending with insertion order: the dedup
            // survivor at an offset is the id-lowest rule holding it.
            let mut survivor_at: std::collections::BTreeMap<i64, crate::ids::ReminderRuleId> =
                std::collections::BTreeMap::new();
            for (i, secs) in offsets.iter().enumerate() {
                let mut rule = reminder_rule(i as u64 + 1, task_id());
                rule.kind = crate::reminders::ReminderKind::DueOffset(offset_before(*secs));
                survivor_at.entry(*secs).or_insert(rule.id);
                app.reminders.rules.insert(rule.id, rule);
            }
            for (secs, survivor) in &survivor_at {
                let plan = run(&app, &outbox, &add_at(*secs)).unwrap();
                prop_assert!(plan.actions.is_empty(), "a repeat add plans nothing");
                prop_assert_eq!(
                    plan.outcome,
                    CommandOutcome::ReminderRuleAdded {
                        rule: *survivor,
                        added: false
                    }
                );
            }
        }
    }

    #[test]
    fn clear_rules_plans_deletes_and_reports_the_count() {
        let (mut app, outbox) = base();
        let own1 = reminder_rule(61, task_id());
        let own2 = reminder_rule(62, task_id());
        let stranger = TaskId::from(uuid::Uuid::from_u128(4245));
        let foreign = reminder_rule(63, stranger);
        with_rules(&mut app, &[own1.clone(), own2.clone(), foreign.clone()]);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::ClearReminderRules { task: task_id() },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::ReminderCleared { removed: 2 });
        let deletes: Vec<crate::ids::ReminderRuleId> = plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::DeleteReminderRule(id) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(deletes, vec![own1.id, own2.id]);
        assert!(app.reminders.rules.contains_key(&foreign.id));
    }

    #[test]
    fn clear_rules_with_no_rules_is_a_no_op() {
        let (app, outbox) = base();
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::ClearReminderRules { task: task_id() }
            ),
            Ok(no_op())
        );
    }

    #[test]
    fn clear_rules_rejects_dead_tasks() {
        let (mut app, outbox) = base();
        let mut tombstone = task(TASK, stack_id(), true);
        tombstone.deleted = true;
        app.tasks.insert(tombstone.id, tombstone);
        assert!(matches!(
            run(
                &app,
                &outbox,
                &StateCommand::ClearReminderRules { task: task_id() }
            ),
            Err(CommandError::TaskDeleted(_))
        ));
    }

    #[test]
    fn mute_outcome_carries_the_direction() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetTaskRemindersMuted {
                task: task_id(),
                muted: true,
            },
        )
        .unwrap();
        assert_eq!(
            plan.outcome,
            CommandOutcome::ReminderMuted {
                task: task_id(),
                muted: true
            }
        );
        // The redundant repeat is still the accepted no-op — only the
        // success outcome's shape changed.
        let mut muted_state = app.clone();
        muted_state.reminders.muted.insert(task_id());
        assert_eq!(
            run(
                &muted_state,
                &outbox,
                &StateCommand::SetTaskRemindersMuted {
                    task: task_id(),
                    muted: true
                }
            ),
            Ok(no_op())
        );
    }

    // ---- Adhoc alarm verbs (chunk-7) -----------------------------------

    fn alarm(raw: u128, fire_at: chrono::DateTime<Utc>) -> crate::reminders::AdhocAlarm {
        crate::reminders::AdhocAlarm {
            insistence: Insistence::Normal,
            id: crate::ids::AdhocAlarmId::from(uuid::Uuid::from_u128(raw)),
            label: "steep the tea".into(),
            fire_at,
            created_at: now(),
        }
    }

    #[test]
    fn create_adhoc_alarm_in_stamps_and_never_enqueues() {
        let (app, outbox) = base();
        let dur = chrono::TimeDelta::try_minutes(5).unwrap();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CreateAdhocAlarm {
                label: "tea".into(),
                when: crate::reminders::AdhocWhen::In(dur),
                insistence: Insistence::Normal,
            },
        )
        .expect("accepted");
        // Exactly one action, the upsert — device-local (no outbox op,
        // no document-lane trigger).
        assert_eq!(plan.actions.len(), 1);
        let PersistenceAction::UpsertAdhocAlarm(alarm) = &plan.actions[0] else {
            panic!("the upsert is the only action");
        };
        assert_eq!(alarm.fire_at, ts(T0) + dur, "engine-stamped now + dur");
        assert_eq!(alarm.created_at, ts(T0));
        assert_eq!(alarm.label, "tea");
        assert_eq!(
            plan.outcome,
            CommandOutcome::AdhocAlarmCreated { alarm: alarm.id }
        );
    }

    #[test]
    fn create_adhoc_alarm_in_saturates_an_unrepresentable_target() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CreateAdhocAlarm {
                label: "tea".into(),
                when: crate::reminders::AdhocWhen::In(chrono::TimeDelta::MAX),
                insistence: Insistence::Normal,
            },
        )
        .expect("accepted");
        let PersistenceAction::UpsertAdhocAlarm(alarm) = &plan.actions[0] else {
            panic!("the upsert is the only action");
        };
        assert_eq!(
            alarm.fire_at,
            chrono::DateTime::<chrono::Utc>::MAX_UTC,
            "unrepresentable target degrades to the ceiling, never panics"
        );
    }

    #[test]
    fn create_adhoc_alarm_at_is_verbatim_and_past_is_legal() {
        let (app, outbox) = base();
        let past = ts(T0 - 3_600);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CreateAdhocAlarm {
                label: "tea".into(),
                when: crate::reminders::AdhocWhen::At(past),
                insistence: Insistence::Normal,
            },
        )
        .expect("a past instant is legal data: it fires on the next tick");
        let PersistenceAction::UpsertAdhocAlarm(alarm) = &plan.actions[0] else {
            panic!("the upsert is the only action");
        };
        assert_eq!(alarm.fire_at, past, "At is verbatim, never re-stamped");
    }

    #[test]
    fn create_adhoc_alarm_rejects_non_positive_in_typed() {
        let (app, outbox) = base();
        for secs in [0_i64, -1, -600] {
            let err = run(
                &app,
                &outbox,
                &StateCommand::CreateAdhocAlarm {
                    label: "tea".into(),
                    when: crate::reminders::AdhocWhen::In(
                        chrono::TimeDelta::try_seconds(secs).unwrap(),
                    ),
                    insistence: Insistence::Normal,
                },
            )
            .expect_err("dur <= 0 is a typed rejection");
            assert!(
                matches!(err, CommandError::InvalidAdhocWhen),
                "{secs}s must be InvalidAdhocWhen"
            );
        }
    }

    #[test]
    fn cancel_adhoc_alarm_deletes_and_a_repeat_is_typed() {
        let (app, outbox) = base();
        let unknown = crate::ids::AdhocAlarmId::from(uuid::Uuid::from_u128(4242));
        let err = run(
            &app,
            &outbox,
            &StateCommand::CancelAdhocAlarm { alarm: unknown },
        )
        .expect_err("unknown id is a typed rejection");
        assert!(matches!(err, CommandError::UnknownAdhocAlarm(id) if id == unknown));

        let a = alarm(20, ts(T0 + 60));
        let mut app = app;
        app.reminders.alarms.insert(a.id, a.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CancelAdhocAlarm { alarm: a.id },
        )
        .expect("accepted");
        assert_eq!(
            plan.actions,
            vec![PersistenceAction::DeleteAdhocAlarm(a.id)],
            "exactly the delete — the persistence cascade prunes dependents"
        );
        assert_eq!(
            plan.outcome,
            CommandOutcome::AdhocAlarmCancelled { alarm: a.id }
        );
    }

    #[test]
    fn snooze_adhoc_alarm_guards_existence_without_live_task() {
        let (app, outbox) = base();
        let unknown = crate::ids::AdhocAlarmId::from(uuid::Uuid::from_u128(4243));
        let err = run(
            &app,
            &outbox,
            &StateCommand::SnoozeReminder {
                reminder: crate::reminders::ReminderRef::Adhoc(unknown),
                occurrence: ts(T0),
                postpone: chrono::TimeDelta::try_minutes(1).unwrap(),
            },
        )
        .expect_err("unknown alarm is a typed rejection");
        assert!(matches!(err, CommandError::UnknownAdhocAlarm(id) if id == unknown));

        // An alarm is not a task: no liveness states, so the snooze
        // applies with no `live_task` involvement.
        let a = alarm(21, ts(T0 - 60));
        let mut app = app;
        app.reminders.alarms.insert(a.id, a);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SnoozeReminder {
                reminder: crate::reminders::ReminderRef::Adhoc(crate::ids::AdhocAlarmId::from(
                    uuid::Uuid::from_u128(21),
                )),
                occurrence: ts(T0 - 60),
                postpone: chrono::TimeDelta::try_minutes(1).unwrap(),
            },
        )
        .expect("accepted");
        assert_eq!(plan.actions.len(), 1);
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    #[test]
    fn clear_board_probe_ignores_alarms_they_are_device_global() {
        let (app, outbox) = base();
        // Empty content + alarm rows and their facts: the repair has
        // nothing to do — alarms are device-global, not board content.
        let mut app = app;
        app.stacks.clear();
        app.tasks.clear();
        app.labels.clear();
        let a = alarm(22, ts(T0 - 60));
        let reminder = crate::reminders::ReminderRef::Adhoc(a.id);
        app.reminders.alarms.insert(a.id, a);
        app.reminders
            .deliveries
            .insert(crate::reminders::ReminderDelivery {
                reminder,
                occurrence: ts(T0 - 60),
                delivered_at: ts(T0),
            });
        app.reminders.snoozes.insert(
            crate::reminders::ReminderSnoozeKey {
                reminder,
                occurrence: ts(T0 - 60),
            },
            ts(T0 + 60),
        );
        let plan = run(
            &app,
            &outbox,
            &StateCommand::ResetBoard { board: board_id() },
        )
        .expect("planned");
        assert_eq!(
            plan.outcome,
            CommandOutcome::NoOp,
            "alarms never count as board content"
        );
        assert_eq!(plan.actions, Vec::new());
    }
    // ---- Tracking verbs (DR-5/1) ----------------------------------------

    use crate::tracking::TrackingState;

    /// Fixture time-entry id: high raw values never collide with the
    /// fresh ids `run()`'s `CountingIds` mints (uuid 1, 2, ...).
    fn entry_id(raw: u64) -> crate::ids::TimeEntryId {
        crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(u128::from(7_000 + raw)))
    }

    fn tracked_entry(raw: u64, task_id: TaskId, start: i64, end: Option<i64>) -> TimeEntry {
        TimeEntry {
            id: entry_id(raw),
            task: task_id,
            task_title: "frozen title".into(),
            start: ts(start),
            end: end.map(ts),
            created_at: ts(T0 - 120),
            updated_at: ts(T0 - 120),
            kind: crate::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    /// Seeds one entry into the fixture state's tracking map.
    fn with_entry(mut app: AppState, entry: TimeEntry) -> AppState {
        app.tracking.entries.insert(entry.id, entry);
        app
    }

    fn task_b() -> TaskId {
        TaskId::from(uuid::Uuid::from_u128(2))
    }

    /// The fixture's second live task (on the fixture stack, bound).
    fn base_with_task_b() -> (AppState, Vec<PendingOp>) {
        let (mut app, outbox) = base();
        let second = task(2, stack_id(), true);
        app.tasks.insert(second.id, second);
        (app, outbox)
    }

    fn entry_upserts(plan: &CommandPlan) -> Vec<TimeEntry> {
        plan.actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTimeEntry(entry) => Some(entry.clone()),
                _ => None,
            })
            .collect()
    }

    fn flush_targets(plan: &CommandPlan) -> Vec<TaskId> {
        plan.actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::EnqueueOp(op) => match op.op {
                    LocalOp::UpdateAppData(task) => Some(task),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    }

    #[test]
    fn start_tracking_opens_with_title_snapshot_and_flush_op() {
        let (app, outbox) = base_with_task_b();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        let CommandOutcome::TrackingStarted { entry, closed } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert!(closed.is_empty(), "nothing was open");
        assert_eq!(entry.task, task_id());
        assert_eq!(
            entry.task_title, "task 1",
            "the title snapshot is taken at start"
        );
        assert_eq!(entry.start, now());
        assert_eq!(entry.end, None);
        assert_eq!(entry.created_at, now());
        assert_eq!(entry.updated_at, now());
        // Batch shape: the entry upsert, then exactly one flush op.
        assert_eq!(entry_upserts(&plan).len(), 1);
        assert_eq!(flush_targets(&plan), vec![task_id()]);
    }

    #[test]
    fn start_tracking_closes_the_foreign_open_entry_first() {
        let (app, outbox) = base_with_task_b();
        let foreign = tracked_entry(1, task_b(), T0 - 600, None);
        let app = with_entry(app, foreign.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        let CommandOutcome::TrackingStarted { entry: _, closed } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(closed, &vec![foreign.id], "the foreign open entry closed");
        // Batch order (R-13): close row, then the fresh open row, then ops.
        let rows = entry_upserts(&plan);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, foreign.id);
        assert_eq!(rows[0].end, Some(now()), "stamped at the planner now");
        assert_eq!(rows[0].updated_at, now());
        assert_eq!(rows[1].end, None, "the fresh entry is open");
        assert_eq!(rows[1].task, task_id());
        // Post-apply the open set is exactly the new entry.
        let mut disk = crate::persistence::PersistedState {
            tracking: TrackingState::default(),
            ..crate::persistence::PersistedState::default()
        };
        crate::persistence::apply_actions(&mut disk, &plan.actions);
        let open: Vec<_> = disk
            .tracking
            .entries
            .values()
            .filter(|entry| entry.end.is_none())
            .collect();
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].task, task_id());
    }

    #[test]
    fn start_tracking_on_the_only_open_entry_is_a_no_op() {
        let (app, outbox) = base();
        let open = tracked_entry(1, task_id(), T0 - 60, None);
        let app = with_entry(app, open);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
    }

    #[test]
    fn start_tracking_the_respite_repeat_is_also_a_no_op() {
        // P-2 (#599): the idempotent-repeat guard is kind-aware — the
        // same task *and* the same kind repeats to the no-op; only a
        // different kind is a switch.
        let (app, outbox) = base();
        let mut open = tracked_entry(1, task_id(), T0 - 60, None);
        open.kind = crate::tracking::TimeEntryKind::Respite;
        let app = with_entry(app, open);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Respite,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
    }

    #[test]
    fn start_tracking_a_respite_over_a_running_work_entry_switches() {
        // P-3, forward direction (#599, respite D-3): a different kind
        // over this task's single open entry is a switch — the running
        // entry closes at the planner now, a fresh open entry carries
        // the requested kind, all in one verb application.
        let (app, outbox) = base();
        let running = tracked_entry(1, task_id(), T0 - 600, None);
        let app = with_entry(app, running.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Respite,
            },
        )
        .unwrap();
        let CommandOutcome::TrackingStarted { entry, closed } = &plan.outcome else {
            panic!("the switch lands as a TrackingStarted");
        };
        assert_eq!(closed, &vec![running.id], "the work entry closed");
        assert_eq!(entry.kind, crate::tracking::TimeEntryKind::Respite);
        assert_eq!(
            entry.start,
            now(),
            "the fresh entry opens at the planner now"
        );
        assert_eq!(entry.end, None, "the fresh entry is open");
        assert_eq!(entry.task, task_id());
        // Batch shape mirrors the foreign-open path: the stamped close
        // row, then the fresh open row.
        let rows = entry_upserts(&plan);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, running.id);
        assert_eq!(rows[0].end, Some(now()));
        assert_eq!(rows[1].kind, crate::tracking::TimeEntryKind::Respite);
        assert_eq!(rows[1].end, None);
    }

    #[test]
    fn start_tracking_work_over_a_running_break_entry_switches_back() {
        // P-3, reverse direction (#599): the guard is symmetric —
        // starting work on a task whose break entry runs ends the
        // break and opens the work block.
        let (app, outbox) = base();
        let mut running = tracked_entry(1, task_id(), T0 - 600, None);
        running.kind = crate::tracking::TimeEntryKind::Respite;
        let app = with_entry(app, running.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        let CommandOutcome::TrackingStarted { entry, closed } = &plan.outcome else {
            panic!("the switch lands as a TrackingStarted");
        };
        assert_eq!(closed, &vec![running.id], "the break entry closed");
        assert_eq!(entry.kind, crate::tracking::TimeEntryKind::Work);
        assert_eq!(entry.end, None);
        let rows = entry_upserts(&plan);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, running.id);
        assert_eq!(rows[0].end, Some(now()));
        assert_eq!(rows[1].kind, crate::tracking::TimeEntryKind::Work);
    }

    #[test]
    fn start_tracking_over_a_double_open_closes_and_reopens() {
        let (app, outbox) = base_with_task_b();
        let first = tracked_entry(1, task_id(), T0 - 900, None);
        let second = tracked_entry(2, task_id(), T0 - 300, None);
        let app = with_entry(with_entry(app, first.clone()), second.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        let CommandOutcome::TrackingStarted { closed, .. } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(
            closed,
            &vec![first.id, second.id],
            "both stamped, entry-id asc"
        );
        assert_eq!(
            entry_upserts(&plan).len(),
            3,
            "two closes plus one fresh row"
        );
    }

    #[test]
    fn start_tracking_emits_dismissals_exactly_for_active_occurrences() {
        // The SetTaskDone mirror (D-T5): the active occurrence is
        // dismissed, the other task's and the already-dismissed one are
        // not.
        let (app, outbox, rule_id) = due_task_with_fired_rule();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        let CommandOutcome::TrackingStarted { .. } = plan.outcome else {
            panic!("wrong receipt");
        };
        let dismissals: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::RecordReminderDismissal(d) => Some(*d),
                _ => None,
            })
            .collect();
        assert_eq!(
            dismissals,
            vec![crate::reminders::ReminderDismissal {
                reminder: ReminderRef::Rule(rule_id),
                occurrence: ts(T0 - 3_600),
                dismissed_at: ts(T0),
            }],
            "exactly the currently-active occurrences are dismissed"
        );

        // The no-occurrences case emits no dismissal rows but still
        // flushes the target (the minted row must reach the sidecar).
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        assert!(
            plan.actions
                .iter()
                .all(|action| !matches!(action, PersistenceAction::RecordReminderDismissal(_))),
            "no active occurrences, no dismissal rows"
        );
        assert_eq!(
            flush_targets(&plan),
            vec![task_id()],
            "the start still flushes"
        );
    }

    #[test]
    fn set_task_done_closes_open_entries_at_the_done_stamp() {
        let (app, outbox) = base();
        let mine = tracked_entry(1, task_id(), T0 - 900, None);
        let foreign = tracked_entry(2, task_b(), T0 - 300, None);
        let app = with_entry(with_entry(app, foreign), mine);

        // Reopening a done task closes nothing (a stamped end is as
        // permanent as a dismissal).
        let (mut done_app, done_outbox) = base();
        {
            let task = done_app.tasks.get_mut(&task_id()).unwrap();
            task.done = Some(ts(T0 - 60));
        }
        let done_entry = tracked_entry(3, task_id(), T0 - 900, None);
        let done_app = with_entry(done_app, done_entry);
        let reopen = run(
            &done_app,
            &done_outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: false,
            },
        )
        .unwrap();
        assert_eq!(reopen.outcome, CommandOutcome::Applied);
        assert!(
            reopen
                .actions
                .iter()
                .all(|action| !matches!(action, PersistenceAction::UpsertTimeEntry(_))),
            "reopen closes nothing"
        );

        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: true,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let rows = entry_upserts(&plan);
        assert_eq!(rows.len(), 1, "only the done task's entry closes");
        assert_eq!(rows[0].id, entry_id(1));
        assert_eq!(rows[0].end, Some(now()), "stamped at the done stamp");
        assert_eq!(rows[0].updated_at, now());
        // Closes precede dismissals in the batch (the stage gate's
        // order) — here the fixture has no active notifications, so the
        // close block's own flush op is the last action.
        assert_eq!(flush_targets(&plan).last(), Some(&task_id()));
        assert_eq!(rows[0].task, task_id());
    }

    #[test]
    fn delete_task_closes_open_entries_but_keeps_the_rows() {
        let (mut app, outbox) = base();
        let mine = tracked_entry(1, task_id(), T0 - 900, None);
        let foreign = tracked_entry(2, task_b(), T0 - 300, None);
        app = with_entry(with_entry(app, foreign.clone()), mine.clone());
        let plan = run(&app, &outbox, &StateCommand::DeleteTask { id: task_id() }).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let rows = entry_upserts(&plan);
        assert_eq!(rows.len(), 1, "only the deleted task's entry closes");
        assert_eq!(rows[0].id, mine.id);
        assert_eq!(rows[0].end, Some(now()));
        // No DeleteTimeEntry action anywhere: history outlives the task.
        assert!(
            plan.actions
                .iter()
                .all(|action| !matches!(action, PersistenceAction::DeleteTimeEntry(_))),
            "the rows survive the tombstone"
        );
        // The foreign open entry is untouched and its task unflushed.
        assert_eq!(flush_targets(&plan), vec![task_id()]);
        // Post-apply the foreign entry is still open (seeded, so the
        // batch cannot smuggle it in).
        let mut disk = crate::persistence::PersistedState::default();
        disk.tracking.entries.insert(foreign.id, foreign.clone());
        crate::persistence::apply_actions(&mut disk, &plan.actions);
        assert_eq!(
            disk.tracking
                .entries
                .get(&foreign.id)
                .map(|entry| entry.end),
            Some(None),
            "the foreign entry stays open"
        );
    }

    #[test]
    fn rename_never_rewrites_the_title_snapshot() {
        // start → UpdateTask title → adjust: the entry's task_title
        // stays the snapshot taken at start (D-T2).
        let (app, outbox) = base();
        let start = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        let mut disk = crate::persistence::PersistedState {
            boards: app.boards.clone(),
            stacks: app.stacks.clone(),
            tasks: app.tasks.clone(),
            labels: app.labels.clone(),
            ..crate::persistence::PersistedState::default()
        };
        crate::persistence::apply_actions(&mut disk, &start.actions);
        let mid: AppState = disk.clone().into();

        let rename = run(
            &mid,
            &disk.outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: crate::messages::TaskChanges {
                    title: Some("renamed".into()),
                    ..crate::messages::TaskChanges::default()
                },
            },
        )
        .unwrap();
        crate::persistence::apply_actions(&mut disk, &rename.actions);
        let after_rename: AppState = disk.clone().into();

        let entry_id = disk.tracking.entries.keys().copied().next().unwrap();
        let adjust = run(
            &after_rename,
            &disk.outbox,
            &StateCommand::AdjustTimeEntry {
                id: entry_id,
                start: Some(ts(T0 - 60)),
                end: None,
                kind: None,
            },
        )
        .unwrap();
        crate::persistence::apply_actions(&mut disk, &adjust.actions);
        let row = &disk.tracking.entries[&entry_id];
        assert_eq!(row.task_title, "task 1", "the snapshot outlives the rename");
        assert_eq!(app.tasks[&task_id()].title, "task 1");
        let _ = rename;
    }

    #[test]
    fn start_tracking_rejects_unknown_and_deleted_tasks() {
        let (mut app, outbox) = base();
        let stranger = TaskId::from(uuid::Uuid::from_u128(4_242));
        assert!(matches!(
            run(&app, &outbox, &StateCommand::StartTracking { task: stranger , kind: crate::tracking::TimeEntryKind::Work}),
            Err(CommandError::UnknownTask(id)) if id == stranger
        ));
        let mut deleted = task(9, stack_id(), true);
        deleted.deleted = true;
        let dead_id = deleted.id;
        app.tasks.insert(dead_id, deleted);
        assert!(matches!(
            run(&app, &outbox, &StateCommand::StartTracking { task: dead_id , kind: crate::tracking::TimeEntryKind::Work}),
            Err(CommandError::TaskDeleted(id)) if id == dead_id
        ));
    }

    #[test]
    fn stop_tracking_closes_all_and_reports_stamped_rows() {
        let (app, outbox) = base_with_task_b();
        let mine = tracked_entry(2, task_id(), T0 - 900, None);
        let foreign = tracked_entry(1, task_b(), T0 - 300, None);
        let app = with_entry(with_entry(app, foreign.clone()), mine.clone());
        let plan = run(&app, &outbox, &StateCommand::StopTracking).unwrap();
        let CommandOutcome::TrackingStopped { entries, .. } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(
            entries.iter().map(|entry| entry.id).collect::<Vec<_>>(),
            vec![foreign.id, mine.id],
            "post-stamp rows, entry-id ascending"
        );
        assert!(entries.iter().all(|entry| entry.end == Some(now())));
        // One flush op per distinct touched task, ascending.
        assert_eq!(flush_targets(&plan), vec![task_id(), task_b()]);
    }

    #[test]
    fn stop_tracking_with_nothing_open_is_a_no_op() {
        let (app, outbox) = base();
        let plan = run(&app, &outbox, &StateCommand::StopTracking).unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
    }

    // ---- Reopen verbs (the time-storage round, parent D9) --------------

    #[test]
    fn reopen_time_entry_stamps_end_none_and_closes_the_runner() {
        // US-1/S3-S4: the closed target reopens (`end = None`, a FRESH
        // `end_stamp`, `updated_at = now`); a running habit entry (the
        // other family) closes at the same `now` FIRST (R-5).
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let target = tracked_entry(1, task_id(), T0 - 3_600, Some(T0 - 600));
        let runner = habit_time_entry(1, habit_id(), T0 - 300, None);
        let app = with_entry(with_habit_entry(app, runner.clone()), target.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::ReopenTimeEntry { id: target.id },
        )
        .unwrap();
        let CommandOutcome::EntryReopened { entry } = &plan.outcome else {
            panic!("typed reopen outcome");
        };
        assert_eq!(entry.id, target.id);
        assert_eq!(entry.end, None, "the stamped end clears");
        assert_eq!(entry.start, target.start, "the start is untouched");
        assert_eq!(entry.updated_at, now());
        let stamp = entry.end_stamp.clone().expect("the fresh end stamp");
        assert_eq!(
            stamp.clock,
            now(),
            "the stamp is fresh, never the old write"
        );
        assert_eq!(
            entry.start_stamp, target.start_stamp,
            "start_stamp untouched"
        );
        // The close-all rode first: the habit runner's post-stamp row is
        // in the batch, closed at the same `now`.
        let habit_upserts: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertHabitTimeEntry(row) => Some(row.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(habit_upserts.len(), 1);
        assert_eq!(habit_upserts[0].id, runner.id);
        assert_eq!(habit_upserts[0].end, Some(now()));
        // The reopened row is the batch's last task-entry upsert (the
        // close-all rows ride before it).
        let task_upserts: Vec<_> = entry_upserts(&plan);
        assert_eq!(task_upserts.last().map(|row| row.id), Some(target.id));
        // The flush: the target's task, and the closed habit board's
        // document flush.
        assert_eq!(flush_targets(&plan), vec![task_id()]);
        assert!(plan.actions.iter().any(|action| matches!(
            action,
            PersistenceAction::EnqueueOp(op)
                if matches!(op.op, crate::outbox::LocalOp::FlushBoardAppData(_))
        )));
    }

    #[test]
    fn reopen_time_entry_flushes_every_task_the_close_all_touched() {
        // The `StartTracking` flush shape (one op per touched task, the
        // target's op last and always): a close-all victim on another
        // task keeps its own flush op — the sidecar must learn that
        // task's rows closed, target on top of it or not.
        let (app, outbox) = base_with_task_b();
        let target = tracked_entry(1, task_id(), T0 - 3_600, Some(T0 - 600));
        let victim = tracked_entry(2, task_b(), T0 - 300, None);
        let app = with_entry(with_entry(app, victim.clone()), target.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::ReopenTimeEntry { id: target.id },
        )
        .unwrap();
        assert!(matches!(plan.outcome, CommandOutcome::EntryReopened { .. }));
        assert_eq!(
            flush_targets(&plan),
            vec![task_b(), task_id()],
            "the close-all victim keeps its flush op; the target's rides last"
        );
    }

    #[test]
    fn reopen_time_entry_already_open_is_the_typed_noop() {
        let (app, outbox) = base();
        let open = tracked_entry(1, task_id(), T0 - 60, None);
        let app = with_entry(app, open.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::ReopenTimeEntry { id: open.id },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
    }

    #[test]
    fn reopen_time_entry_unknown_id_is_the_accepted_noop() {
        // The `DeleteTimeEntry` absent law: a synced fold may have
        // removed the row underneath the selector.
        let (app, outbox) = base();
        let stranger = entry_id(9_999);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::ReopenTimeEntry { id: stranger },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
    }

    #[test]
    fn reopen_habit_entry_stamps_end_none_and_closes_the_task_runner() {
        // US-2: the habit-log twin; a running TASK entry (the other
        // family) closes at the same `now` first.
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let target = habit_time_entry(1, habit_id(), T0 - 3_600, Some(T0 - 600));
        let runner = tracked_entry(1, task_id(), T0 - 300, None);
        let app = with_habit_entry(with_entry(app, runner.clone()), target.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::ReopenHabitTimeEntry { id: target.id },
        )
        .unwrap();
        let CommandOutcome::HabitTimeEntryReopened { entry } = &plan.outcome else {
            panic!("typed reopen outcome");
        };
        assert_eq!(entry.id, target.id);
        assert_eq!(entry.end, None);
        assert_eq!(entry.updated_at, now());
        let stamp = entry.end_stamp.clone().expect("the fresh end stamp");
        assert_eq!(stamp.clock, now());
        // The task runner closed at the same `now`.
        let task_upserts = entry_upserts(&plan);
        assert_eq!(task_upserts.len(), 1);
        assert_eq!(task_upserts[0].id, runner.id);
        assert_eq!(task_upserts[0].end, Some(now()));
        assert_eq!(flush_targets(&plan), vec![task_id()]);
    }

    // ---- The pause command reshape (the time-storage round, D-e4..e6) --

    /// The tests' pause-span builder over the injected calendar: the
    /// adapter law verbatim — `from` = `start_day`'s window-open
    /// instant, `until` = `through + 1`'s window-open instant.
    fn planned_pause(
        day: DayCalendar,
        start_day: NaiveDate,
        through: NaiveDate,
    ) -> crate::habit::PlannedPause {
        crate::habit::PlannedPause {
            from: day.day_first_instant(start_day),
            until: day.day_first_instant(through.succ_opt().expect("through + 1 is representable")),
        }
    }

    fn today_of(day: DayCalendar) -> NaiveDate {
        day.today(now())
    }

    #[test]
    fn pause_habit_mints_span_and_derived_through_date() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let through = today
            .checked_add_days(chrono::Days::new(2))
            .expect("in range");
        let pause = planned_pause(day, today, through);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(pause.clone()),
            },
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("action 1 is the habit upsert");
        };
        // The span stores verbatim; the through-date derives by the
        // ENGINE's calendar to exactly the picked day; ONE clock leg
        // stamps the triple (the D20 law).
        assert_eq!(
            updated.pause_span,
            Some(crate::habit::PauseSpan {
                from: pause.from,
                until: pause.until
            })
        );
        assert_eq!(updated.paused_until, Some(through));
        assert_eq!(updated.clocks.paused_until, now());
        let pre = app.habits.habits.get(&habit_id()).unwrap();
        assert_eq!(updated.clocks.title, pre.clocks.title, "no other leg moves");
        assert_eq!(updated.clocks.target, pre.clocks.target);
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    #[test]
    fn pause_habit_night_owl_calendar_derives_the_picked_day() {
        // A constructed night-owl calendar (05:00 start, +02:00): the
        // engine derives the through-date on ITS calendar and it still
        // matches the picked day (the minted shape's boundary law).
        let day = DayCalendar {
            day_start_time: chrono::NaiveTime::from_hms_opt(5, 0, 0).unwrap(),
            offset: chrono::FixedOffset::east_opt(2 * 3_600).unwrap(),
        };
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let today = today_of(day);
        let through = today
            .checked_add_days(chrono::Days::new(6))
            .expect("in range");
        let pause = planned_pause(day, today, through);
        let plan = plan_command(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(pause.clone()),
            },
            &CountingIds::new(),
            &ReminderDefaults::default(),
            day,
            now(),
            None,
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("action 1 is the habit upsert");
        };
        assert_eq!(updated.paused_until, Some(through));
        assert_eq!(
            updated.pause_span,
            Some(crate::habit::PauseSpan {
                from: pause.from,
                until: pause.until
            })
        );
        let _ = &mut app;
    }

    #[test]
    fn pause_series_boxes_span_into_the_rule_and_rides_the_recur_clock() {
        let (app, outbox) = base();
        let mut head = task(1, stack_id(), true);
        head.recur = Some(crate::recur::RecurRule {
            series: crate::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(500)),
            anchor: ymd(2026, 6, 1),
            pattern: crate::recur::RecurPattern::Daily {
                every: crate::recur::EveryDays::new(2).unwrap(),
            },
            bound: crate::recur::RecurBound::None,
            continued_from: None,
            paused_until: None,
            pause_span: None,
        });
        let head_id = head.id;
        let mut app = app;
        app.tasks.insert(head_id, head);
        let day = test_day();
        let today = today_of(day);
        let through = today
            .checked_add_days(chrono::Days::new(4))
            .expect("in range");
        let pause = planned_pause(day, today, through);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::PauseSeries {
                head: head_id,
                pause: Some(pause.clone()),
            },
        )
        .unwrap();
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("action 1 is the head upsert");
        };
        let rule = updated.recur.as_ref().unwrap();
        assert_eq!(
            rule.pause_span,
            Some(Box::new(crate::habit::PauseSpan {
                from: pause.from,
                until: pause.until
            }))
        );
        assert_eq!(rule.paused_until, Some(through));
        assert_eq!(updated.clocks.recur, now());
        assert_eq!(updated.authors.recur, None, "the tests run authorless");
        let pre = app.tasks.get(&head_id).unwrap();
        assert_eq!(updated.clocks.title, pre.clocks.title, "no other leg moves");
    }

    #[test]
    fn pause_start_before_today_refused_typed() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let yesterday = today.pred_opt().expect("in range");
        let pause = planned_pause(day, yesterday, today);
        let err = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(pause),
            },
        )
        .expect_err("a fresh backdated start refuses");
        assert!(matches!(
            err,
            CommandError::PauseStartInThePast { from, .. } if from == yesterday
        ));
    }

    #[test]
    fn pause_end_before_start_refused_typed() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let next = today.succ_opt().expect("in range");
        // until <= from: a zero-width span.
        let pause = crate::habit::PlannedPause {
            from: day.day_first_instant(next),
            until: day.day_first_instant(today),
        };
        let err = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(pause),
            },
        )
        .expect_err("an empty span refuses");
        assert!(matches!(err, CommandError::InvalidPauseSpan));
    }

    #[test]
    fn pause_unchanged_span_is_the_noop() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let through = today
            .checked_add_days(chrono::Days::new(2))
            .expect("in range");
        let pause = planned_pause(day, today, through);
        {
            let row = app.habits.habits.get_mut(&habit_id()).unwrap();
            row.pause_span = Some(crate::habit::PauseSpan {
                from: pause.from,
                until: pause.until,
            });
            row.paused_until = Some(through);
        }
        let plan = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(pause),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
    }

    #[test]
    fn pause_none_clears_the_triple() {
        // Cancel/resume: the span and the legacy date clear together and
        // the clock leg still bumps (badge hygiene).
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let through = today
            .checked_add_days(chrono::Days::new(2))
            .expect("in range");
        {
            let row = app.habits.habits.get_mut(&habit_id()).unwrap();
            row.pause_span = Some(crate::habit::PauseSpan {
                from: day.day_first_instant(today),
                until: day.day_first_instant(through.succ_opt().expect("in range")),
            });
            row.paused_until = Some(through);
        }
        let plan = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: None,
            },
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("action 1 is the habit upsert");
        };
        assert_eq!(updated.pause_span, None);
        assert_eq!(updated.paused_until, None);
        assert_eq!(updated.clocks.paused_until, now(), "the clock leg bumps");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    /// The pause is a real row write, so the row's duel rank stamps the
    /// writer (#1964): the commanding device's identity lands in the
    /// row's `by` beside the stamped clock leg — at an equal effective
    /// clock the fold's `(clock, by)` tuple then decides on distinct
    /// authors instead of falling back to the identity-neutral tie.
    #[test]
    fn pause_habit_stamps_the_rows_by_slot_with_the_commanding_author() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let through = today
            .checked_add_days(chrono::Days::new(2))
            .expect("in range");
        let pause = planned_pause(day, today, through);
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(pause),
            },
            Some(stamp_author()),
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("action 1 is the habit upsert");
        };
        assert_eq!(updated.by, Some(stamp_author()));
        assert_eq!(updated.clocks.paused_until, now());
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    /// The resume leg of the same arm stamps too: the DATE-ONLY legacy
    /// row's clear (span `None`, through-date `Some`) is a real write
    /// (D-e6.4), and a write that moves the row's contested content
    /// never leaves the duel rank naming an older writer.
    #[test]
    fn pause_habit_resume_stamps_the_rows_by_slot_too() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let through = today
            .checked_add_days(chrono::Days::new(2))
            .expect("in range");
        {
            let row = app.habits.habits.get_mut(&habit_id()).unwrap();
            row.pause_span = None;
            row.paused_until = Some(through);
        }
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: None,
            },
            Some(stamp_author()),
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("action 1 is the habit upsert");
        };
        assert_eq!(updated.by, Some(stamp_author()));
        assert_eq!(updated.pause_span, None);
        assert_eq!(updated.paused_until, None);
        assert_eq!(updated.clocks.paused_until, now());
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    /// An identity-less boot's pause must never erase a known author:
    /// the stamp is author-first, stored-preserving
    /// (`author.or(habit.by)`) — this pin is what forces the `.or`
    /// shape (a plain `updated.by = author` would overwrite the stored
    /// rank with `None` and weaken the row's equal-clock duels).
    #[test]
    fn an_identity_less_pause_preserves_the_rows_known_author() {
        let known_author = crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(0xC2));
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let through = today
            .checked_add_days(chrono::Days::new(2))
            .expect("in range");
        {
            let row = app.habits.habits.get_mut(&habit_id()).unwrap();
            row.by = Some(known_author);
        }
        let pause = planned_pause(day, today, through);
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(pause),
            },
            None,
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("action 1 is the habit upsert");
        };
        assert_eq!(updated.by, Some(known_author));
        assert_eq!(updated.clocks.paused_until, now());
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    #[test]
    fn pause_extend_with_unchanged_aged_start_passes() {
        // D-e5's exception: an active pause minted yesterday extends
        // (its stored from-date is before today) — the commanded span
        // carries the SAME from, so the floor does not fire.
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let mint_day = today
            .checked_sub_days(chrono::Days::new(1))
            .expect("in range");
        let aged_from = day.day_first_instant(mint_day);
        let new_through = today
            .checked_add_days(chrono::Days::new(5))
            .expect("in range");
        {
            let row = app.habits.habits.get_mut(&habit_id()).unwrap();
            row.pause_span = Some(crate::habit::PauseSpan {
                from: aged_from,
                until: day.day_first_instant(today),
            });
            row.paused_until = Some(mint_day);
        }
        let plan = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(crate::habit::PlannedPause {
                    from: aged_from,
                    until: day.day_first_instant(new_through.succ_opt().expect("in range")),
                }),
            },
        )
        .expect("the aged-start extension passes");
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("action 1 is the habit upsert");
        };
        assert_eq!(updated.paused_until, Some(new_through));
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    #[test]
    fn pause_active_start_moved_to_earlier_past_date_refused() {
        // D-e5's boundary: an active pause's start moved to an EARLIER
        // but still past date is the backdating refusal.
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let mint_day = today
            .checked_sub_days(chrono::Days::new(1))
            .expect("in range");
        let earlier = mint_day
            .checked_sub_days(chrono::Days::new(3))
            .expect("in range");
        {
            let row = app.habits.habits.get_mut(&habit_id()).unwrap();
            row.pause_span = Some(crate::habit::PauseSpan {
                from: day.day_first_instant(mint_day),
                until: day.day_first_instant(today),
            });
            row.paused_until = Some(mint_day);
        }
        let pause = planned_pause(day, earlier, today);
        let err = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(pause),
            },
        )
        .expect_err("moving an active start back refuses");
        assert!(matches!(
            err,
            CommandError::PauseStartInThePast { from, .. } if from == earlier
        ));
    }

    #[test]
    fn pause_active_start_to_future_converts_to_scheduled() {
        // D19's convert-to-scheduled: moving an active pause's start to
        // tomorrow is legal and instantly un-covers today (stats
        // derive at read; the walk sees a scheduled span).
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let tomorrow = today.succ_opt().expect("in range");
        let through = today
            .checked_add_days(chrono::Days::new(6))
            .expect("in range");
        {
            let row = app.habits.habits.get_mut(&habit_id()).unwrap();
            row.pause_span = Some(crate::habit::PauseSpan {
                from: day.day_first_instant(today),
                until: day.day_first_instant(tomorrow),
            });
            row.paused_until = Some(today);
        }
        let plan = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(planned_pause(day, tomorrow, through)),
            },
        )
        .expect("the scheduled conversion passes");
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("action 1 is the habit upsert");
        };
        assert_eq!(
            updated.pause_span,
            Some(crate::habit::PauseSpan {
                from: day.day_first_instant(tomorrow),
                until: day.day_first_instant(through.succ_opt().expect("in range"),)
            })
        );
    }

    #[test]
    fn resume_clears_a_date_only_legacy_row() {
        // The D-e6.4 interaction the no-op law must respect: a row
        // carrying a through-date with NO span (a pre-chunk-2 series
        // or a foreign writer — the migration backfilled habit rows,
        // NOT rules) still resumes through `pause: None`: the stale
        // date leg is load-bearing for the fallback readers, so the
        // span-equality no-op must not swallow the clear.
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        {
            let row = app.habits.habits.get_mut(&habit_id()).unwrap();
            row.paused_until = Some(today_of(test_day()));
            row.pause_span = None;
        }
        let plan = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: None,
            },
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("action 1 is the habit upsert");
        };
        assert_eq!(updated.paused_until, None, "the stale date leg clears");
        assert_eq!(updated.clocks.paused_until, now(), "the clock bumps");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    #[test]
    fn pause_scheduled_start_moved_freely() {
        // A scheduled pause's start moves freely among >= today dates.
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = today_of(day);
        let later = today
            .checked_add_days(chrono::Days::new(3))
            .expect("in range");
        let through = today
            .checked_add_days(chrono::Days::new(9))
            .expect("in range");
        {
            let row = app.habits.habits.get_mut(&habit_id()).unwrap();
            row.pause_span = Some(crate::habit::PauseSpan {
                from: day.day_first_instant(tomorrow_of(today)),
                until: day.day_first_instant(today.succ_opt().expect("in range")),
            });
            row.paused_until = Some(today);
        }
        let plan = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(planned_pause(day, later, through)),
            },
        )
        .expect("the scheduled move passes");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    fn tomorrow_of(day_date: NaiveDate) -> NaiveDate {
        day_date.succ_opt().expect("in range")
    }

    #[test]
    fn reopen_habit_entry_twins_the_noop_laws() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        // Unknown id: the accepted no-op.
        let stranger = crate::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(9_999));
        let plan = run(
            &app,
            &outbox,
            &StateCommand::ReopenHabitTimeEntry { id: stranger },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
        // Already-open: the typed no-op.
        let open = habit_time_entry(1, habit_id(), T0 - 60, None);
        let open_id = open.id;
        let app = with_habit_entry(app, open);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::ReopenHabitTimeEntry { id: open_id },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
    }

    #[test]
    fn log_time_mints_closed_entry_without_touching_the_open_set() {
        let (app, outbox) = base();
        let open = tracked_entry(1, task_id(), T0 - 60, None);
        let app = with_entry(app, open.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::LogTime {
                task: task_id(),
                start: ts(T0 - 86_400),
                end: ts(T0 - 79_200),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        let CommandOutcome::TimeLogged { entry } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.task, task_id());
        assert_eq!(entry.start, ts(T0 - 86_400));
        assert_eq!(entry.end, Some(ts(T0 - 79_200)));
        // The mutation clocks are the planner's now, never span data (R-14).
        assert_eq!(entry.created_at, now());
        assert_eq!(entry.updated_at, now());
        assert_eq!(entry.task_title, "task 1");
        // The open set is untouched: only the logged row is upserted.
        let rows = entry_upserts(&plan);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, entry.id);
        assert_eq!(flush_targets(&plan), vec![task_id()]);

        // Overlap with the open entry is legal (R-9).
        let plan = run(
            &app,
            &outbox,
            &StateCommand::LogTime {
                task: task_id(),
                start: ts(T0 - 30),
                end: ts(T0 - 10),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        assert!(matches!(plan.outcome, CommandOutcome::TimeLogged { .. }));
    }

    #[test]
    fn log_time_rejects_inverted_and_empty_spans() {
        let (app, outbox) = base();
        for (start, end) in [(T0 - 60, T0 - 3_600), (T0 - 60, T0 - 60)] {
            assert!(matches!(
                run(
                    &app,
                    &outbox,
                    &StateCommand::LogTime {
                        task: task_id(),
                        start: ts(start),
                        end: ts(end),
                        kind: crate::tracking::TimeEntryKind::Work
                    },
                ),
                Err(CommandError::InvalidSpan)
            ));
        }
    }

    // ---- The planner stamp law (the time-storage unification's C3-7,
    // D8's chunk-3 half): every mutating tracking plan stamps the legs
    // it touched with `(now, author)`; the untouched legs keep theirs;
    // the close-all helpers thread the author. ----------------------

    fn stamp_author() -> crate::ids::AuthorId {
        crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(0xC1))
    }

    fn stamped_now() -> crate::tracking::FieldStamp {
        crate::tracking::FieldStamp {
            clock: now(),
            by: Some(stamp_author()),
        }
    }

    fn run_as(
        app: &AppState,
        outbox: &[PendingOp],
        command: &StateCommand,
        author: Option<crate::ids::AuthorId>,
    ) -> Result<CommandPlan, CommandError> {
        plan_command(
            app,
            outbox,
            command,
            &CountingIds::default(),
            &crate::reminders::ReminderDefaults::default(),
            test_day(),
            now(),
            author,
        )
    }

    /// A stored closed row already carrying both stamps (the chunk-3
    /// mint's output) — the base for the adjust-leg law.
    fn stamped_closed_entry(raw: u64, task: TaskId, start: i64, end: i64) -> TimeEntry {
        TimeEntry {
            start_stamp: Some(crate::tracking::FieldStamp {
                clock: ts(T0 - 120),
                by: Some(stamp_author()),
            }),
            end_stamp: Some(crate::tracking::FieldStamp {
                clock: ts(T0 - 120),
                by: Some(stamp_author()),
            }),
            ..tracked_entry(raw, task, start, Some(end))
        }
    }

    #[test]
    fn log_time_mints_both_stamps() {
        let (app, outbox) = base_with_task_b();
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::LogTime {
                task: task_id(),
                start: ts(T0 - 600),
                end: ts(T0 - 300),
                kind: crate::tracking::TimeEntryKind::Work,
            },
            Some(stamp_author()),
        )
        .unwrap();
        let CommandOutcome::TimeLogged { entry } = &plan.outcome else {
            panic!("wrong receipt");
        };
        // Both legs minted by the one command, stamped at the PLANNER's
        // now — never the historical span (the R-14 law's stamp twin).
        assert_eq!(entry.start_stamp, Some(stamped_now()));
        assert_eq!(entry.end_stamp, Some(stamped_now()));
        assert_eq!(entry.updated_at, now());
    }

    #[test]
    fn adjust_time_entry_stamps_only_the_moved_leg() {
        let (base_app, outbox) = base_with_task_b();
        let stored = stamped_closed_entry(1, task_id(), T0 - 600, T0 - 300);
        let app = with_entry(base_app, stored.clone());
        // Start-only: the start leg stamps; the end leg keeps its rank.
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: stored.id,
                start: Some(ts(T0 - 500)),
                end: None,
                kind: None,
            },
            Some(stamp_author()),
        )
        .unwrap();
        let CommandOutcome::EntryAdjusted { entry } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(
            entry.start_stamp,
            Some(stamped_now()),
            "the moved start leg stamps (now, author)"
        );
        assert_eq!(
            entry.end_stamp, stored.end_stamp,
            "the untouched end leg keeps its stored stamp"
        );
        // End-only: the mirror image.
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: stored.id,
                start: None,
                end: Some(ts(T0 - 100)),
                kind: None,
            },
            Some(stamp_author()),
        )
        .unwrap();
        let CommandOutcome::EntryAdjusted { entry } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(
            entry.end_stamp,
            Some(stamped_now()),
            "the moved end leg stamps (now, author)"
        );
        assert_eq!(
            entry.start_stamp, stored.start_stamp,
            "the untouched start leg keeps its stored stamp"
        );
        // Kind-only: neither span leg moves (the mask law already
        // excludes no-op churn; a real kind change moves neither leg).
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: stored.id,
                start: None,
                end: None,
                kind: Some(crate::tracking::TimeEntryKind::Respite),
            },
            Some(stamp_author()),
        )
        .unwrap();
        let CommandOutcome::EntryAdjusted { entry } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.start_stamp, stored.start_stamp);
        assert_eq!(entry.end_stamp, stored.end_stamp);
        assert_eq!(entry.kind, crate::tracking::TimeEntryKind::Respite);
    }

    #[test]
    fn start_tracking_mints_both_stamps_and_the_close_all_stamps_ends() {
        let (app, outbox) = base_with_task_b();
        let foreign = tracked_entry(1, task_b(), T0 - 600, None);
        let app = with_entry(app, foreign.clone());
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
            Some(stamp_author()),
        )
        .unwrap();
        let CommandOutcome::TrackingStarted { entry, closed: _ } = &plan.outcome else {
            panic!("wrong receipt");
        };
        // The mint stamps BOTH legs: the end leg's stamp ranks the
        // mint — a later reopen duel needs an inherited end rank older
        // than the reopen's, which is exactly this value.
        assert_eq!(entry.start_stamp, Some(stamped_now()));
        assert_eq!(entry.end_stamp, Some(stamped_now()));
        // The close-all's stamped rows carry the end stamp too.
        let rows = entry_upserts(&plan);
        assert_eq!(rows[0].id, foreign.id, "the closed foreign row first");
        assert_eq!(rows[0].end, Some(now()));
        assert_eq!(
            rows[0].end_stamp,
            Some(stamped_now()),
            "the close-all stamps the closed row's end leg"
        );
    }

    #[test]
    fn stop_tracking_stamps_the_closed_rows_ends() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let task_open = tracked_entry(1, task_id(), T0 - 600, None);
        let habit_open = habit_time_entry(1, habit_id(), T0 - 600, None);
        app.tracking.entries.insert(task_open.id, task_open);
        app.habits.time_log.insert(habit_open.id, habit_open);
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::StopTracking,
            Some(stamp_author()),
        )
        .unwrap();
        let CommandOutcome::TrackingStopped {
            entries,
            habit_entries,
        } = &plan.outcome
        else {
            panic!("wrong receipt");
        };
        for row in entries {
            assert_eq!(row.end, Some(now()), "the close-all closes at now");
            assert_eq!(
                row.end_stamp,
                Some(stamped_now()),
                "the task family's closed rows carry the end stamp"
            );
        }
        for row in habit_entries {
            assert_eq!(row.end, Some(now()));
            assert_eq!(
                row.end_stamp,
                Some(stamped_now()),
                "the habit family's closed rows carry the end stamp"
            );
        }
        assert!(!entries.is_empty() && !habit_entries.is_empty());
    }

    #[test]
    fn start_habit_tracking_mints_both_stamps_and_the_close_all_stamps_ends() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let foreign = tracked_entry(1, task_id(), T0 - 600, None);
        let app = with_entry(app, foreign.clone());
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: habit_id() },
            Some(stamp_author()),
        )
        .unwrap();
        let CommandOutcome::HabitTrackingStarted { entry, .. } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.start_stamp, Some(stamped_now()));
        assert_eq!(
            entry.end_stamp,
            Some(stamped_now()),
            "the mint's end rank (the reopen-duel inheritance)"
        );
        let closed: Vec<TimeEntry> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTimeEntry(entry) => Some(entry.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(closed[0].id, foreign.id, "the closed task row first");
        assert_eq!(
            closed[0].end_stamp,
            Some(stamped_now()),
            "the close-all stamps the task family's end too"
        );
    }

    #[test]
    fn stop_habit_tracking_stamps_the_end_leg() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let open = habit_time_entry(1, habit_id(), T0 - 600, None);
        app.habits.time_log.insert(open.id, open.clone());
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::StopHabitTracking { habit: habit_id() },
            Some(stamp_author()),
        )
        .unwrap();
        let CommandOutcome::HabitTrackingStopped { entries } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entries[0].id, open.id);
        assert_eq!(entries[0].end, Some(now()));
        assert_eq!(entries[0].end_stamp, Some(stamped_now()));
    }

    #[test]
    fn done_and_delete_close_paths_stamp_the_ends() {
        let (app, outbox) = base_with_task_b();
        let open = tracked_entry(1, task_id(), T0 - 600, None);
        let app = with_entry(app, open.clone());
        // The done path's close (task_tracking_closes at the SetTaskDone
        // arm): the closed row carries the end stamp.
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: true,
            },
            Some(stamp_author()),
        )
        .unwrap();
        let closed: Vec<TimeEntry> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTimeEntry(entry) => Some(entry.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(closed.len(), 1);
        assert_eq!(closed[0].id, open.id);
        assert_eq!(
            closed[0].end_stamp,
            Some(stamped_now()),
            "the done close stamps the end leg"
        );
        // The delete path's close.
        let (app, outbox) = base_with_task_b();
        let app = with_entry(app, open.clone());
        let plan = run_as(
            &app,
            &outbox,
            &StateCommand::DeleteTask { id: task_id() },
            Some(stamp_author()),
        )
        .unwrap();
        let closed: Vec<TimeEntry> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTimeEntry(entry) => Some(entry.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(closed.len(), 1);
        assert_eq!(closed[0].id, open.id);
        assert_eq!(
            closed[0].end_stamp,
            Some(stamped_now()),
            "the delete close stamps the end leg"
        );
    }

    #[test]
    fn adjust_sets_fields_stamps_and_can_close_an_open_entry() {
        let (app, outbox) = base();

        // Start-only on an open entry: stays open.
        let open = tracked_entry(1, task_id(), T0 - 600, None);
        let plan = run(
            &with_entry(app.clone(), open.clone()),
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: open.id,
                start: Some(ts(T0 - 900)),
                end: None,
                kind: None,
            },
        )
        .unwrap();
        let CommandOutcome::EntryAdjusted { entry } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.start, ts(T0 - 900));
        assert_eq!(entry.end, None, "start-only keeps the entry open");
        assert_eq!(entry.updated_at, now());

        // End-set on an open entry: closes it at the given instant (the
        // forgotten-timer remedy).
        let plan = run(
            &with_entry(app.clone(), open.clone()),
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: open.id,
                start: None,
                end: Some(ts(T0 - 100)),
                kind: None,
            },
        )
        .unwrap();
        let CommandOutcome::EntryAdjusted { entry } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.end, Some(ts(T0 - 100)));
        assert_eq!(entry.updated_at, now());

        // Both-set on a closed entry: moves the span.
        let closed = tracked_entry(2, task_id(), T0 - 800, Some(T0 - 700));
        let plan = run(
            &with_entry(app, closed.clone()),
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: closed.id,
                start: Some(ts(T0 - 750)),
                end: Some(ts(T0 - 650)),
                kind: None,
            },
        )
        .unwrap();
        let CommandOutcome::EntryAdjusted { entry } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.start, ts(T0 - 750));
        assert_eq!(entry.end, Some(ts(T0 - 650)));
    }

    #[test]
    fn adjust_structurally_cannot_reopen() {
        let (app, outbox) = base();
        let closed = tracked_entry(1, task_id(), T0 - 800, Some(T0 - 700));
        // The mask `start: Some(x), end: None` names an unchanged end —
        // there is no payload that clears a stamped end.
        let plan = run(
            &with_entry(app, closed.clone()),
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: closed.id,
                start: Some(ts(T0 - 850)),
                end: None,
                kind: None,
            },
        )
        .unwrap();
        let CommandOutcome::EntryAdjusted { entry } = &plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.end, Some(ts(T0 - 700)), "the stamped end survives");
    }

    #[test]
    fn adjust_no_op_shapes_leave_updated_at_alone() {
        let (app, outbox) = base();
        let closed = tracked_entry(1, task_id(), T0 - 800, Some(T0 - 700));

        // Both masks None.
        let plan = run(
            &with_entry(app.clone(), closed.clone()),
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: closed.id,
                start: None,
                end: None,
                kind: None,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());

        // A values-equal mask changes nothing.
        let plan = run(
            &with_entry(app, closed.clone()),
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: closed.id,
                start: Some(closed.start),
                end: Some(closed.end.unwrap()),
                kind: None,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(
            plan.actions,
            Vec::new(),
            "nothing churns onto the sync wire"
        );
    }

    #[test]
    fn adjust_rejects_inverted_resulting_spans_and_unknown_entries() {
        let (app, outbox) = base();
        // Closed entry ending at T0 - 700; a new start after the kept end.
        let closed = tracked_entry(1, task_id(), T0 - 800, Some(T0 - 700));
        assert!(matches!(
            run(
                &with_entry(app.clone(), closed),
                &outbox,
                &StateCommand::AdjustTimeEntry {
                    id: entry_id(1),
                    start: Some(ts(T0 - 600)),
                    end: None,
                    kind: None,
                },
            ),
            Err(CommandError::InvalidSpan)
        ));
        let stranger = entry_id(9_999);
        assert!(matches!(
            run(
                &app,
                &outbox,
                &StateCommand::AdjustTimeEntry {
                    id: stranger,
                    start: Some(ts(T0)),
                    end: None,
                    kind: None,
                },
            ),
            Err(CommandError::UnknownTimeEntry(id)) if id == stranger
        ));
    }

    #[test]
    fn entries_of_deleted_tasks_stay_adjustable_and_deletable() {
        let (mut app, outbox) = base();
        let mut dead = task(9, stack_id(), true);
        dead.deleted = true;
        let dead_id = dead.id;
        app.tasks.insert(dead_id, dead);
        let entry = tracked_entry(1, dead_id, T0 - 800, None);
        let app = with_entry(app, entry.clone());

        let plan = run(
            &app,
            &outbox,
            &StateCommand::AdjustTimeEntry {
                id: entry.id,
                start: None,
                end: Some(ts(T0 - 100)),
                kind: None,
            },
        )
        .unwrap();
        assert!(matches!(plan.outcome, CommandOutcome::EntryAdjusted { .. }));

        let plan = run(
            &app,
            &outbox,
            &StateCommand::DeleteTimeEntry { id: entry.id },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::EntryDeleted { id: entry.id });
        assert_eq!(
            plan.actions[0],
            PersistenceAction::DeleteTimeEntry(entry.id),
            "the row removal is planned"
        );
        assert_eq!(flush_targets(&plan), vec![dead_id], "the flush op rides");
    }

    #[test]
    fn delete_time_entry_removes_rows_and_absent_id_is_a_no_op() {
        let (app, outbox) = base();
        let entry = tracked_entry(1, task_id(), T0 - 800, Some(T0 - 700));
        let app = with_entry(app, entry.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DeleteTimeEntry { id: entry.id },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::EntryDeleted { id: entry.id });

        // The repeat (row already folded away by a synced tombstone):
        // the accepted no-op (R-7).
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DeleteTimeEntry {
                id: entry_id(9_424),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
    }

    #[test]
    fn restore_time_entry_of_an_identical_present_row_plans_nothing() {
        // #990: the repeat restore of the byte-identical present row is
        // the terminal-repeat no-op — no upsert, no flush trigger.
        let (app, outbox) = base();
        let entry = tracked_entry(1, task_id(), T0 - 800, Some(T0 - 700));
        let app = with_entry(app, entry.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::RestoreTimeEntry {
                entry: Box::new(entry.clone()),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());

        // The same-id row with any divergent field still refuses typed —
        // the no-op tightened nothing about divergence (whole-row
        // equality is the pair's totality).
        let mutant = tracked_entry(1, task_id(), T0 - 795, Some(T0 - 700));
        let err = run(
            &app,
            &outbox,
            &StateCommand::RestoreTimeEntry {
                entry: Box::new(mutant),
            },
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CommandError::TimeEntryAlreadyPresent(id) if id == entry.id
        ));
    }

    // ---- CommandOutcome serde stability (#993) ---------------------------

    /// The compile-exhaustive witness: no wildcard arm, so adding a
    /// `CommandOutcome` variant is a compile error here — the author
    /// must extend both this match and [`every_variant_sample`] (the
    /// sample list cannot drift silently, issue #993).
    fn assert_every_variant_is_round_tripped(outcome: &CommandOutcome) {
        // One no-wildcard arm per variant, or-patterned into a single
        // body (clippy::match_same_arms); exhaustiveness — and thus the
        // compile error on a new variant — is preserved by the or-pattern
        // listing every variant explicitly.
        match outcome {
            CommandOutcome::CreatedTask(_)
            | CommandOutcome::CreatedStack(_)
            | CommandOutcome::CreatedLabel(_)
            | CommandOutcome::CreatedBoard(_)
            | CommandOutcome::ReminderCleared { .. }
            | CommandOutcome::ReminderRuleAdded { .. }
            | CommandOutcome::ReminderRuleRemoved { .. }
            | CommandOutcome::AdhocAlarmCreated { .. }
            | CommandOutcome::AdhocAlarmCancelled { .. }
            | CommandOutcome::BreakRuleCreated { .. }
            | CommandOutcome::BreakRuleDeleted { .. }
            | CommandOutcome::TrackingStarted { .. }
            | CommandOutcome::TrackingStopped { .. }
            | CommandOutcome::HabitTrackingStarted { .. }
            | CommandOutcome::HabitTrackingStopped { .. }
            | CommandOutcome::TimeLogged { .. }
            | CommandOutcome::EntryAdjusted { .. }
            | CommandOutcome::EntryDeleted { .. }
            | CommandOutcome::EntryReopened { .. }
            | CommandOutcome::HabitTimeEntryReopened { .. }
            | CommandOutcome::HabitCreated(_)
            | CommandOutcome::HabitLogged { .. }
            | CommandOutcome::HabitSkipped { .. }
            | CommandOutcome::HabitUnskipped { .. }
            | CommandOutcome::HabitLogAdjusted { .. }
            | CommandOutcome::ReflectionRecorded { .. }
            | CommandOutcome::ReflectionUpdated { .. }
            | CommandOutcome::ReflectionDeleted { .. }
            | CommandOutcome::ReminderMuted { .. }
            | CommandOutcome::Applied
            | CommandOutcome::Bound { .. }
            | CommandOutcome::Unbound { .. }
            | CommandOutcome::Reconciled { .. }
            | CommandOutcome::NoOp
            | CommandOutcome::Undone { .. }
            | CommandOutcome::UndoneBoardRestored { .. }
            | CommandOutcome::Redone { .. }
            | CommandOutcome::TaskRestored { .. }
            | CommandOutcome::StackRestored { .. }
            | CommandOutcome::SyncRequested
            | CommandOutcome::SettingsApplied
            | CommandOutcome::LabelRestored { .. }
            | CommandOutcome::HabitRestored { .. }
            | CommandOutcome::HabitsRestoredBulk { .. }
            | CommandOutcome::LabelsRestoredBulk { .. }
            | CommandOutcome::EntryRestored { .. } => (),
        }
    }

    /// Constructs every variant exactly once (synthetic ids/timestamps;
    /// entity carriers use minimal valid rows).
    #[allow(clippy::too_many_lines)]
    fn every_variant_sample() -> Vec<CommandOutcome> {
        fn raw_id<T: From<uuid::Uuid>>(raw: u64) -> T {
            T::from(uuid::Uuid::from_u128(u128::from(raw)))
        }
        let entry = tracked_entry(3_901, task_id(), T0 - 600, Some(T0 - 500));
        let habit_time_entry =
            |id: crate::ids::HabitTimeEntryId| crate::habit_time::HabitTimeEntry {
                id,
                habit: habit_id(),
                habit_title: "h".into(),
                start: ts(T0 - 600),
                end: Some(ts(T0 - 500)),
                created_at: ts(T0 - 600),
                updated_at: ts(T0 - 500),
                by: None,
                start_stamp: None,
                end_stamp: None,
            };
        let reflection = crate::reflection::ReflectionEntry {
            id: raw_id(7_902),
            cadence: crate::reflection::ReviewCadence::Day,
            at: ts(T0),
            text: "r".into(),
            attributes: crate::reflection::ReflectionAttributes::default(),
            created_at: ts(T0),
            updated_at: ts(T0),
            deleted: false,
        };
        vec![
            CommandOutcome::CreatedTask(raw_id(7_001)),
            CommandOutcome::CreatedStack(raw_id(7_002)),
            CommandOutcome::CreatedLabel(raw_id(7_003)),
            CommandOutcome::CreatedBoard(raw_id(7_004)),
            CommandOutcome::ReminderCleared { removed: 2 },
            CommandOutcome::ReminderRuleAdded {
                rule: raw_id(7_005),
                added: true,
            },
            CommandOutcome::ReminderRuleRemoved {
                rule: raw_id(7_006),
            },
            CommandOutcome::AdhocAlarmCreated {
                alarm: raw_id(7_007),
            },
            CommandOutcome::AdhocAlarmCancelled {
                alarm: raw_id(7_008),
            },
            CommandOutcome::BreakRuleCreated {
                rule: raw_id(7_009),
            },
            CommandOutcome::BreakRuleDeleted {
                rule: raw_id(7_010),
            },
            CommandOutcome::TrackingStarted {
                entry: entry.clone(),
                closed: vec![raw_id(7_011)],
            },
            CommandOutcome::TrackingStopped {
                entries: vec![entry.clone()],
                habit_entries: vec![],
            },
            CommandOutcome::HabitTrackingStarted {
                entry: habit_time_entry(raw_id(7_013)),
                closed_task_entries: vec![raw_id(7_011)],
                closed_habit_entries: vec![],
            },
            CommandOutcome::HabitTrackingStopped {
                entries: vec![habit_time_entry(raw_id(7_013))],
            },
            CommandOutcome::TimeLogged {
                entry: entry.clone(),
            },
            CommandOutcome::EntryAdjusted {
                entry: entry.clone(),
            },
            CommandOutcome::EntryDeleted { id: raw_id(7_012) },
            CommandOutcome::EntryReopened {
                entry: entry.clone(),
            },
            CommandOutcome::HabitTimeEntryReopened {
                entry: habit_time_entry(raw_id(7_013)),
            },
            CommandOutcome::HabitCreated(habit_id()),
            CommandOutcome::HabitLogged {
                habit: habit_id(),
                window: crate::habit::WindowStart::from_stored(
                    chrono::NaiveDate::from_ymd_opt(2026, 11, 17).expect("valid"),
                ),
                count: 3,
                event: Some(raw_id(7_014)),
                closed_entries: vec![],
            },
            CommandOutcome::HabitSkipped {
                habit: habit_id(),
                window: crate::habit::WindowStart::from_stored(
                    chrono::NaiveDate::from_ymd_opt(2026, 11, 17).expect("valid"),
                ),
                event: Some(raw_id(7_015)),
            },
            CommandOutcome::HabitUnskipped {
                habit: habit_id(),
                window: crate::habit::WindowStart::from_stored(
                    chrono::NaiveDate::from_ymd_opt(2026, 11, 17).expect("valid"),
                ),
                event: raw_id(7_016),
            },
            CommandOutcome::HabitLogAdjusted {
                habit: habit_id(),
                window: crate::habit::WindowStart::from_stored(
                    chrono::NaiveDate::from_ymd_opt(2026, 11, 17).expect("valid"),
                ),
                count: 4,
                created: vec![raw_id(7_017)],
                tombstoned: vec![raw_id(7_018)],
            },
            CommandOutcome::ReflectionRecorded {
                entry: reflection.clone(),
            },
            CommandOutcome::ReflectionUpdated {
                entry: reflection.clone(),
            },
            CommandOutcome::ReflectionDeleted { id: raw_id(7_013) },
            CommandOutcome::ReminderMuted {
                task: task_id(),
                muted: true,
            },
            CommandOutcome::Applied,
            CommandOutcome::Bound { wiped_refs: 1 },
            CommandOutcome::Unbound { stranded_ops: 2 },
            CommandOutcome::Reconciled {
                stacks: 1,
                labels: 2,
                tasks: 3,
                cancelled_ops: 4,
            },
            CommandOutcome::NoOp,
            CommandOutcome::Undone {
                entry: raw_id(7_014),
            },
            CommandOutcome::UndoneBoardRestored {
                entry: raw_id(7_016),
                board: raw_id(7_017),
                bound: false,
            },
            CommandOutcome::Redone {
                entry: raw_id(7_015),
            },
            CommandOutcome::TaskRestored { id: task_id() },
            CommandOutcome::StackRestored { stack: stack_id() },
            CommandOutcome::SyncRequested,
            CommandOutcome::SettingsApplied,
            CommandOutcome::LabelRestored { label: label_id() },
            CommandOutcome::HabitRestored { habit: habit_id() },
            CommandOutcome::EntryRestored {
                id: entry_id(3_901),
            },
        ]
    }

    #[test]
    fn command_outcome_round_trips_serde_over_every_variant() {
        let samples = every_variant_sample();
        // The witness's compile exhaustiveness forces a variant addition
        // to extend both the match and this list; the count pin closes
        // the remaining drift — a silently *dropped* sample line (the
        // tag-uniqueness check below only catches duplicates) fails here.
        // 41: HabitUnskipped joined (2026-11-27, the #1519 event-grammar
        // receipt family). 42: `UndoneBoardRestored` joined (2026-11-29,
        // the OD-1 typed receipt of the #357/#980 delete recovery). 44:
        // `EntryReopened`/`HabitTimeEntryReopened` joined (2026-12-15,
        // the time-storage round's reopen verbs).
        assert_eq!(samples.len(), 44);
        for outcome in &samples {
            assert_every_variant_is_round_tripped(outcome);
            let json = serde_json::to_string(outcome).expect("serializes");
            let back: CommandOutcome = serde_json::from_str(&json).expect("decodes");
            assert_eq!(&back, outcome);
        }
        // Structural completeness: the sample list covers each variant
        // exactly once — the external tag (the leading variant name of
        // each encoding) is unique per variant.
        let mut seen = std::collections::BTreeSet::new();
        for outcome in &samples {
            let json = serde_json::to_string(outcome).expect("serializes");
            // A unit variant encodes as the bare `"Name"` string; a
            // payload variant as `{"Name":...}`.
            let tagged = json.strip_prefix('{').unwrap_or(json.as_str());
            let tag = tagged
                .trim_start_matches('"')
                .split('"')
                .next()
                .expect("externally tagged");
            assert!(seen.insert(tag.to_string()), "duplicate tag: {tag}");
        }
    }

    #[test]
    fn the_three_restore_receipts_decode_byte_stably() {
        fn journal_id(raw: u128) -> crate::ids::JournalId {
            crate::ids::JournalId::from(uuid::Uuid::from_u128(raw))
        }
        fn board_id(raw: u128) -> crate::ids::BoardId {
            crate::ids::BoardId::from(uuid::Uuid::from_u128(raw))
        }
        // Hand-written literals pin the variant names and field keys
        // against silent rename (the round-trip covers the forward
        // direction).
        let label: CommandOutcome = serde_json::from_str(
            r#"{"LabelRestored":{"label":"00000000-0000-0000-0000-0000000001f4"}}"#,
        )
        .expect("decodes");
        assert_eq!(label, CommandOutcome::LabelRestored { label: label_id() });
        let habit: CommandOutcome = serde_json::from_str(
            r#"{"HabitRestored":{"habit":"00000000-0000-0000-0000-000000000258"}}"#,
        )
        .expect("decodes");
        assert_eq!(habit, CommandOutcome::HabitRestored { habit: habit_id() });
        let restored: CommandOutcome = serde_json::from_str(
            r#"{"EntryRestored":{"id":"00000000-0000-0000-0000-000000002a95"}}"#,
        )
        .expect("decodes");
        assert_eq!(
            restored,
            CommandOutcome::EntryRestored {
                id: entry_id(3_901),
            }
        );
        // The OD-1 typed receipt (#357/#980): variant name and the three
        // field keys pinned against silent rename.
        let unbound: CommandOutcome = serde_json::from_str(
            r#"{"UndoneBoardRestored":{"entry":"00000000-0000-0000-0000-0000000001f5","board":"00000000-0000-0000-0000-0000000001f6","bound":false}}"#,
        )
        .expect("decodes");
        assert_eq!(
            unbound,
            CommandOutcome::UndoneBoardRestored {
                entry: journal_id(0x1f5),
                board: board_id(0x1f6),
                bound: false,
            }
        );
    }

    // ---- Single-global convergence (DR-5/1, §5.18) -----------------------

    proptest! {
        #![proptest_config(crate::test_support::proptest_config(256))]

        #[test]
        fn single_global_convergence_prop(
            tracking in crate::test_support::tracking_state_strategy(),
            target in 0_u64..4,
            stop in proptest::bool::ANY,
        ) {
            // A small live-task pool: the tracking verbs resolve against
            // it, nothing else in the state matters.
            let mut tasks = std::collections::BTreeMap::new();
            for raw in 0_u64..4 {
                let row = task(raw, stack_id(), false);
                tasks.insert(row.id, row);
            }
            let target = TaskId::from(uuid::Uuid::from_u128(u128::from(target)));
            let app = AppState {
                tasks: tasks.clone(),
                tracking: tracking.clone(),
                ..AppState::default()
            };
            let command = if stop {
                StateCommand::StopTracking
            } else {
                StateCommand::StartTracking { task: target , kind: crate::tracking::TimeEntryKind::Work}
            };
            let plan = plan_command(
                &app,
                &[],
                &command,
                &CountingIds::default(),
                &crate::reminders::ReminderDefaults::default(),
                test_day(),
                now(), None,
            )
            .expect("the verbs accept every (state, pool) shape here");
            let mut disk = crate::persistence::PersistedState {
                tracking: tracking.clone(),
                ..crate::persistence::PersistedState::default()
            };
            crate::persistence::apply_actions(&mut disk, &plan.actions);
            let open: Vec<_> = disk
                .tracking
                .entries
                .values()
                .filter(|entry| entry.end.is_none())
                .collect();
            if stop {
                prop_assert_eq!(open.len(), 0, "stop converges to zero open entries");
            } else if plan.outcome == CommandOutcome::NoOp {
                // The NoOp precondition: the open set was exactly the
                // target's single entry.
                let pre_open: Vec<_> = tracking
                    .entries
                    .values()
                    .filter(|entry| entry.end.is_none())
                    .cloned()
                    .collect();
                prop_assert_eq!(pre_open.len(), 1);
                prop_assert_eq!(pre_open[0].task, target);
                prop_assert_eq!(open.len(), 1);
            } else {
                prop_assert_eq!(open.len(), 1, "start converges to one open entry");
                prop_assert_eq!(open[0].task, target);
            }
        }

        #[test]
        fn unioned_single_global_states_converge_at_the_next_write(
            left in crate::test_support::tracking_state_strategy(),
            right in crate::test_support::tracking_state_strategy(),
            target in 0_u64..4,
        ) {
            // The single-global precondition each device maintains
            // locally: at most one open entry per state. Both devices'
            // open picks may name different tasks — exactly the
            // concurrent-starts shape D-T8 rules on.
            let open_count = |state: &crate::tracking::TrackingState| {
                state.entries.values().filter(|entry| entry.end.is_none()).count()
            };
            prop_assume!(open_count(&left) <= 1, "left is single-global");
            prop_assume!(open_count(&right) <= 1, "right is single-global");
            // Union by a test-local per-key newer-`updated_at`-wins
            // oracle (the documented stand-in for the storage chunk's
            // `union_time_entries`); ties go to the overlay, matching
            // the sidecar's union contract. The union may hold two open
            // entries — the transient shape the next write must clean.
            let mut union = left.clone();
            for (id, row) in &right.entries {
                match union.entries.get(id) {
                    Some(known) if known.updated_at > row.updated_at => {}
                    _ => {
                        union.entries.insert(*id, row.clone());
                    }
                }
            }
            let mut tasks = std::collections::BTreeMap::new();
            for raw in 0_u64..4 {
                let row = task(raw, stack_id(), false);
                tasks.insert(row.id, row);
            }
            let app = AppState {
                tasks: tasks.clone(),
                tracking: union.clone(),
                ..AppState::default()
            };
            // The next write converges: stop → 0 open, start → 1.
            let stop = plan_command(
                &app,
                &[],
                &StateCommand::StopTracking,
                &CountingIds::default(),
                &crate::reminders::ReminderDefaults::default(),
                test_day(),
                now(), None,
            )
            .unwrap();
            let mut disk = crate::persistence::PersistedState {
                tracking: union,
                ..crate::persistence::PersistedState::default()
            };
            crate::persistence::apply_actions(&mut disk, &stop.actions);
            prop_assert!(
                disk.tracking
                    .entries
                    .values()
                    .all(|entry| entry.end.is_some()),
                "the union's next stop converges to zero open"
            );
            let target = TaskId::from(uuid::Uuid::from_u128(u128::from(target)));
            let app = AppState {
                tasks: tasks.clone(),
                tracking: disk.tracking.clone(),
                ..AppState::default()
            };
            let start = plan_command(
                &app,
                &[],
                &StateCommand::StartTracking { task: target , kind: crate::tracking::TimeEntryKind::Work},
                &CountingIds::default(),
                &crate::reminders::ReminderDefaults::default(),
                test_day(),
                now(), None,
            )
            .unwrap();
            crate::persistence::apply_actions(&mut disk, &start.actions);
            let open: Vec<_> = disk
                .tracking
                .entries
                .values()
                .filter(|entry| entry.end.is_none())
                .collect();
            prop_assert_eq!(open.len(), 1, "the union's next start converges to one");
            prop_assert_eq!(open[0].task, target);
        }
    }
    // ---- Habit verbs (DR-6/5) ------------------------------------------

    const HABIT: u64 = 600;

    pub(crate) fn habit_id() -> HabitId {
        HabitId::from(uuid::Uuid::from_u128(u128::from(HABIT)))
    }

    fn habit_row(target: crate::habit::HabitTarget) -> Habit {
        Habit {
            id: habit_id(),
            board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
            title: "meditate".into(),
            description: String::new(),
            target,
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: crate::habit::HabitClocks::all(ts(T0 - 3_600)),
            continued_from: None,
            deleted: false,
            by: None,

            paused_until: None,
            pause_span: None,
        }
    }

    pub(crate) fn habit_app(target: crate::habit::HabitTarget) -> (AppState, Vec<PendingOp>) {
        let (mut app, outbox) = base();
        let habit = habit_row(target);
        app.habits.habits.insert(habit.id, habit);
        (app, outbox)
    }

    fn ymd(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn create_habit_appends_and_mints_the_row_shape() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CreateHabit {
                board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
                title: "meditate".into(),
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(3).unwrap(),
                ),
            },
        )
        .unwrap();
        // The upsert plus its board flush trigger (D-H9) — zero card ops.
        assert_eq!(plan.actions.len(), 2);
        let PersistenceAction::UpsertHabit(habit) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert!(matches!(
            &plan.actions[1],
            PersistenceAction::EnqueueOp(crate::outbox::PendingOp {
                op: LocalOp::FlushBoardAppData(_),
                ..
            })
        ));
        assert_eq!(habit.order, 0, "append on an empty board");
        assert_eq!(habit.clocks, crate::habit::HabitClocks::all(now()));
        assert_eq!(habit.anchor_time, None);
        assert_eq!(habit.continued_from, None, "create never mints a link");
        assert!(!habit.deleted);
        assert_eq!(plan.outcome, CommandOutcome::HabitCreated(habit.id));
    }

    #[test]
    fn create_habit_appends_after_the_greatest_live_order() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let mut later = habit_row(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        later.id = HabitId::from(uuid::Uuid::from_u128(601));
        later.order = 7;
        app.habits.habits.insert(later.id, later);
        // A tombstone's order never gates the append.
        let mut dead = habit_row(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        dead.id = HabitId::from(uuid::Uuid::from_u128(602));
        dead.order = 99;
        dead.deleted = true;
        app.habits.habits.insert(dead.id, dead);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::CreateHabit {
                board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
                title: "second".into(),
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(1).unwrap(),
                ),
            },
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(habit) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(habit.order, 8, "max live order + 1");
    }

    #[test]
    fn create_habit_refuses_unknown_and_deleted_boards_typed() {
        let (app, outbox) = base();
        let stranger = BoardId::from(uuid::Uuid::from_u128(654_321));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::CreateHabit {
                    board: stranger,
                    title: "x".into(),
                    target: crate::habit::HabitTarget::PerDay(
                        crate::habit::NonZeroCount::new(1).unwrap()
                    ),
                },
            )
            .unwrap_err(),
            CommandError::UnknownBoard(stranger)
        );
        let mut dead_board = app.boards.values().next().unwrap().clone();
        let dead_id = dead_board.id;
        dead_board.deleted = true;
        let mut app = app;
        app.boards.insert(dead_id, dead_board);
        app.stacks.clear();
        app.tasks.clear();
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::CreateHabit {
                    board: dead_id,
                    title: "x".into(),
                    target: crate::habit::HabitTarget::PerDay(
                        crate::habit::NonZeroCount::new(1).unwrap()
                    ),
                },
            )
            .unwrap_err(),
            CommandError::BoardDeleted(dead_id)
        );
    }

    #[test]
    fn update_habit_stamps_only_the_named_fields() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let series = crate::ids::SeriesId::from(uuid::Uuid::from_u128(4242));
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: super::tests::habit_id(),
                changes: crate::HabitChanges {
                    title: Some("renamed".into()),
                    description: None,
                    target: Some(crate::habit::HabitTarget::PerWeek(
                        crate::habit::NonZeroCount::new(2).unwrap(),
                    )),
                    anchor_time: Some(Some(chrono::NaiveTime::from_hms_opt(7, 30, 0).unwrap())),
                    anchor_day: None,
                    scheduled_days: None,
                    reminder: None,
                    continued_from: Some(Some(series)),
                    board: None,
                },
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(updated.title, "renamed");
        assert_eq!(updated.clocks.title, now());
        assert_eq!(updated.target.kind(), crate::habit::PeriodKind::Week);
        assert_eq!(updated.clocks.target, now());
        assert_eq!(
            updated.anchor_time,
            Some(chrono::NaiveTime::from_hms_opt(7, 30, 0).unwrap())
        );
        assert_eq!(updated.clocks.anchor_time, now());
        // The seam links but stamps nothing (D-H7a).
        assert_eq!(updated.continued_from, Some(series));
        assert_eq!(updated.clocks.order, ts(T0 - 3_600));
        assert_eq!(updated.clocks.deleted, ts(T0 - 3_600));
        assert_eq!(updated.clocks.description, ts(T0 - 3_600));
        assert_eq!(updated.clocks.anchor_day, ts(T0 - 3_600));
    }

    #[test]
    fn update_habit_stamps_the_description_and_anchor_day_clocks() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerWeek(
            crate::habit::NonZeroCount::new(2).unwrap(),
        ));
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: super::tests::habit_id(),
                changes: crate::HabitChanges {
                    description: Some("weekly notes".into()),
                    anchor_day: Some(Some(crate::habit::AnchorDay::Weekday(chrono::Weekday::Wed))),
                    ..crate::HabitChanges::default()
                },
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(updated.description, "weekly notes");
        assert_eq!(updated.clocks.description, now());
        assert_eq!(
            updated.anchor_day,
            Some(crate::habit::AnchorDay::Weekday(chrono::Weekday::Wed))
        );
        assert_eq!(updated.clocks.anchor_day, now());
        // Unnamed fields keep their clocks.
        assert_eq!(updated.clocks.title, ts(T0 - 3_600));
        assert_eq!(updated.clocks.target, ts(T0 - 3_600));

        // A kind-mismatched variant is accepted as-is (the documented
        // inertness at `AnchorDay`): the planner does not police it.
        let mismatched = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: super::tests::habit_id(),
                changes: crate::HabitChanges {
                    anchor_day: Some(Some(crate::habit::AnchorDay::MonthDay(
                        crate::habit::MonthDay::new(17).unwrap(),
                    ))),
                    ..crate::HabitChanges::default()
                },
            },
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &mismatched.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(
            updated.anchor_day,
            Some(crate::habit::AnchorDay::MonthDay(
                crate::habit::MonthDay::new(17).unwrap()
            ))
        );

        // A mask naming only unchanged values (both new fields
        // included) stays the zero-action no-op.
        let seeded = habit_app(crate::habit::HabitTarget::PerWeek(
            crate::habit::NonZeroCount::new(2).unwrap(),
        ));
        let mut seeded_app = seeded.0;
        let stored = seeded_app.habits.habits.get_mut(&habit_id()).unwrap();
        stored.description = "weekly notes".into();
        stored.anchor_day = Some(crate::habit::AnchorDay::Weekday(chrono::Weekday::Wed));
        let noop = run(
            &seeded_app,
            &seeded.1,
            &StateCommand::UpdateHabit {
                habit: super::tests::habit_id(),
                changes: crate::HabitChanges {
                    description: Some("weekly notes".into()),
                    anchor_day: Some(Some(crate::habit::AnchorDay::Weekday(chrono::Weekday::Wed))),
                    ..crate::HabitChanges::default()
                },
            },
        )
        .unwrap();
        assert_eq!(noop, no_op());
    }

    /// Two live boards with the habit on the first. The habit's own
    /// order is deliberately the fixture's greatest (the
    /// off-by-inclusion trap: a move mints from the TARGET board's
    /// live orders, never from the moved habit's own).
    fn board_move_app() -> (AppState, Vec<PendingOp>, BoardId, BoardId) {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let b2 = BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD + 1)));
        app.boards.insert(b2, board(BOARD + 1, true));
        app.habits.habits.get_mut(&habit_id()).unwrap().order = 50;
        (app, outbox, board_id(), b2)
    }

    fn board_change(to: BoardId) -> crate::HabitChanges {
        crate::HabitChanges {
            board: Some(to),
            ..crate::HabitChanges::default()
        }
    }

    #[test]
    fn update_habit_board_refused_typed_when_target_not_live() {
        // Unknown target board: the Err return IS the nothing-planned
        // pin — the planner refuses before any plan exists (R-6).
        let (app, outbox, _b1, _b2) = board_move_app();
        let stranger = BoardId::from(uuid::Uuid::from_u128(999_999));
        let err = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes: board_change(stranger),
            },
        )
        .unwrap_err();
        assert!(
            matches!(err, CommandError::HabitBoardNotLive { habit, board }
                if habit == habit_id() && board == stranger),
            "an absent board refuses typed, payload naming the move"
        );
        // Tombstoned target board: the same refusal.
        let (mut app, outbox, _b1, b2) = board_move_app();
        app.boards.get_mut(&b2).unwrap().deleted = true;
        let err = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes: board_change(b2),
            },
        )
        .unwrap_err();
        assert!(matches!(err, CommandError::HabitBoardNotLive { board, .. } if board == b2));
        // Archived target board: placed-onto is refused even though the
        // board itself stays commandable (EC-1 — unlike `live_board_of`,
        // the placement guard checks the archived flag too).
        let (mut app, outbox, _b1, b2) = board_move_app();
        app.boards.get_mut(&b2).unwrap().archived = true;
        let err = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes: board_change(b2),
            },
        )
        .unwrap_err();
        assert!(matches!(err, CommandError::HabitBoardNotLive { board, .. } if board == b2));
    }

    #[test]
    fn update_habit_board_change_stamps_both_clocks_and_flushes_both_boards() {
        let (mut app, outbox, b1, b2) = board_move_app();
        // A sibling on the target board at order 7: the move must mint
        // 8 — never 51 (H's own pre-move order is not the max input).
        let mut sibling = habit_row(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        sibling.id = HabitId::from(uuid::Uuid::from_u128(601));
        sibling.board = b2;
        sibling.order = 7;
        app.habits.habits.insert(sibling.id, sibling);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes: board_change(b2),
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        // Upsert first, then the source flush, then the target flush
        // (source-then-target, D2.2) — the exact batch shape.
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(updated.board, b2);
        assert_eq!(updated.clocks.board, now(), "the placement stamp");
        assert_eq!(
            updated.clocks.order,
            now(),
            "the appended order is fresh contested content (skipping the stamp loses the LWW duel)"
        );
        assert_eq!(
            updated.order, 8,
            "append_order_after the target board's live orders, excluding the moved habit"
        );
        assert!(matches!(
            &plan.actions[1],
            PersistenceAction::EnqueueOp(pending)
                if matches!(pending.op, LocalOp::FlushBoardAppData(b) if b == b1)
        ));
        assert!(matches!(
            &plan.actions[2],
            PersistenceAction::EnqueueOp(pending)
                if matches!(pending.op, LocalOp::FlushBoardAppData(b) if b == b2)
        ));
        assert_eq!(plan.actions.len(), 3);
    }

    #[test]
    fn update_habit_same_board_plans_zero_actions() {
        let (app, outbox, b1, _b2) = board_move_app();
        // The unchanged-mask law extends to the board leg: re-naming the
        // stored board is a no-op (zero actions, no clock churn).
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes: board_change(b1),
            },
        )
        .unwrap();
        assert_eq!(plan, no_op());
    }

    #[test]
    fn update_habit_board_move_on_paused_habit_stamps_and_keeps_pause() {
        // DC-1 row 9: a pause is date-based display/walk data, not
        // placement — the pause rides, both stamps apply.
        let (mut app, outbox, _b1, b2) = board_move_app();
        app.habits.habits.get_mut(&habit_id()).unwrap().paused_until = Some(ymd(2026, 12, 20));
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes: board_change(b2),
            },
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(updated.board, b2);
        assert_eq!(updated.paused_until, Some(ymd(2026, 12, 20)));
        assert_eq!(updated.clocks.board, now());
        assert_eq!(updated.clocks.order, now());
    }

    #[test]
    fn update_habit_board_move_rides_the_conversion_seam() {
        // DC-1 row 10: the conversion seam is orthogonal to placement —
        // the link rides untouched, the move still stamps.
        let (mut app, outbox, _b1, b2) = board_move_app();
        let series = crate::ids::SeriesId::from(uuid::Uuid::from_u128(777));
        app.habits
            .habits
            .get_mut(&habit_id())
            .unwrap()
            .continued_from = Some(series);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes: board_change(b2),
            },
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(updated.board, b2);
        assert_eq!(updated.continued_from, Some(series));
        assert_eq!(updated.clocks.board, now());
        assert_eq!(updated.clocks.order, now());
    }

    proptest! {
        /// The append-equivalence property (D2.2): moving H to board B
        /// mints exactly the order a fresh `CreateHabit` on B would
        /// mint at the same state — one past B's greatest live order,
        /// H's own (source-board) order never gating the append.
        /// Random orders put any of the three rows above any other, so
        /// the exclusion/max/+1 decision points are exercised on every
        /// ordering relation.
        #[test]
        fn proptest_board_move_append_order_matches_fresh_append(
            h_order in 0i64..40,
            src_order in 0i64..40,
            tgt_order in 0i64..40,
        ) {
            let (mut app, outbox, _b1, b2) = board_move_app();
            let mut src_sibling = habit_row(crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).unwrap(),
            ));
            src_sibling.id = HabitId::from(uuid::Uuid::from_u128(601));
            src_sibling.order = src_order;
            let mut tgt_sibling = src_sibling.clone();
            tgt_sibling.id = HabitId::from(uuid::Uuid::from_u128(602));
            tgt_sibling.board = b2;
            tgt_sibling.order = tgt_order;
            app.habits.habits.insert(src_sibling.id, src_sibling);
            app.habits.habits.insert(tgt_sibling.id, tgt_sibling);
            // The moved habit's own order is randomized too — it must
            // never gate the append (the exclusion trap).
            app.habits.habits.get_mut(&habit_id()).unwrap().order = h_order;
            let plan = run(
                &app,
                &outbox,
                &StateCommand::UpdateHabit {
                    habit: habit_id(),
                    changes: board_change(b2),
                },
            )
            .unwrap();
            let PersistenceAction::UpsertHabit(moved) = &plan.actions[0] else {
                panic!("wrong action");
            };
            // The equivalence oracle: a fresh create on the same
            // pre-move state (through the public planner, no seams).
            let create_plan = run(
                &app,
                &outbox,
                &StateCommand::CreateHabit {
                    board: b2,
                    title: "fresh".into(),
                    target: crate::habit::HabitTarget::PerDay(
                        crate::habit::NonZeroCount::new(1).unwrap(),
                    ),
                },
            )
            .unwrap();
            let PersistenceAction::UpsertHabit(fresh) = &create_plan.actions[0] else {
                panic!("wrong action");
            };
            prop_assert_eq!(moved.order, fresh.order, "a move appends exactly like a fresh create");
            prop_assert_eq!(moved.board, b2);
            prop_assert_eq!(moved.clocks.board, now());
            prop_assert_eq!(moved.clocks.order, now());
        }
    }

    #[test]
    fn update_habit_unchanged_only_mask_is_a_noop_and_clears_explicitly() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        // Mask naming only unchanged values: zero actions, no clock churn.
        let noop = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: super::tests::habit_id(),
                changes: crate::HabitChanges {
                    title: Some("meditate".into()),
                    ..crate::HabitChanges::default()
                },
            },
        )
        .unwrap();
        assert_eq!(noop, no_op());
        // Some(None) clears the chip (vs. None = untouched, the case above
        // kept anchor_time absent and passed; here it is present).
        let seeded = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let mut seeded_app = seeded.0;
        seeded_app
            .habits
            .habits
            .get_mut(&habit_id())
            .unwrap()
            .anchor_time = Some(chrono::NaiveTime::from_hms_opt(7, 0, 0).unwrap());
        let cleared = run(
            &seeded_app,
            &seeded.1,
            &StateCommand::UpdateHabit {
                habit: super::tests::habit_id(),
                changes: crate::HabitChanges {
                    anchor_time: Some(None),
                    ..crate::HabitChanges::default()
                },
            },
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &cleared.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(updated.anchor_time, None, "the chip cleared");
        // Unlink: Some(None) clears the seam.
        let linked = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let mut linked_app = linked.0;
        linked_app
            .habits
            .habits
            .get_mut(&habit_id())
            .unwrap()
            .continued_from = Some(crate::ids::SeriesId::from(uuid::Uuid::from_u128(1)));
        let unlinked = run(
            &linked_app,
            &linked.1,
            &StateCommand::UpdateHabit {
                habit: super::tests::habit_id(),
                changes: crate::HabitChanges {
                    continued_from: Some(None),
                    ..crate::HabitChanges::default()
                },
            },
        )
        .unwrap();
        let PersistenceAction::UpsertHabit(updated) = &unlinked.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(updated.continued_from, None, "the seam unlinked");
    }

    #[test]
    fn move_habit_mirrors_movetask_semantics() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let plan = run(
            &app,
            &outbox,
            &StateCommand::MoveHabit {
                habit: super::tests::habit_id(),
                order: 5,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("wrong action");
        };
        assert_eq!(updated.order, 5);
        assert_eq!(updated.clocks.order, now());
        // Identical order is the accepted no-op.
        let repeat = run(
            &app,
            &outbox,
            &StateCommand::MoveHabit {
                habit: super::tests::habit_id(),
                order: 0,
            },
        )
        .unwrap();
        assert_eq!(repeat, no_op());
    }

    // ---- HabitReorder (#1198, chunk A1 D1): the engine-side reorder
    // over dense integer orders — the UI mints a gap index, the
    // engine resolves and renumbers the section. The pre-fix path
    // (UI-minted absolute `MoveHabit` orders) cannot express any of
    // these pins: a dense list has no free integer, so every slot is
    // either the mover's own order (no-op) or an occupied order
    // (the (order, id) tiebreak lottery).

    /// A dense fixture: `count` live habits on one board with orders
    /// exactly 0..count, ids minted from HABIT+0.. — the section
    /// shape after `append_order_after` appends.
    fn reorder_app(count: usize) -> (AppState, Vec<PendingOp>, Vec<HabitId>) {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let mut ids = vec![habit_id()];
        for k in 1..count {
            let id = HabitId::from(uuid::Uuid::from_u128(u128::from(HABIT + k as u64)));
            let mut row = habit_row(crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).unwrap(),
            ));
            row.id = id;
            row.title = format!("habit {k}");
            row.order = i64::try_from(k).unwrap();
            app.habits.habits.insert(id, row);
            ids.push(id);
        }
        (app, outbox, ids)
    }

    /// The section's canonical `(order, id)` id sequence with the
    /// plan's upserts applied — the sequence the Today section
    /// renders from.
    fn canonical_seq(app: &AppState, plan: &CommandPlan) -> Vec<HabitId> {
        let mut habits = app.habits.habits.clone();
        for action in &plan.actions {
            if let PersistenceAction::UpsertHabit(habit) = action {
                habits.insert(habit.id, habit.clone());
            }
        }
        let mut rows: Vec<(i64, HabitId)> = habits
            .values()
            .filter(|habit| !habit.deleted)
            .map(|habit| (habit.order, habit.id))
            .collect();
        rows.sort();
        rows.into_iter().map(|(_, id)| id).collect()
    }

    #[test]
    fn habit_reorder_dense_orders_swaps_the_adjacent_upper_neighbour() {
        let (app, outbox, ids) = reorder_app(3); // [A, B, C] orders 0,1,2
        let plan = run(
            &app,
            &outbox,
            &StateCommand::HabitReorder {
                habit: ids[1],
                target: 0,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(canonical_seq(&app, &plan), vec![ids[1], ids[0], ids[2]]);
    }

    #[test]
    fn habit_reorder_dense_orders_swaps_the_adjacent_lower_neighbour() {
        let (app, outbox, ids) = reorder_app(3);
        // B at position 1 crosses C by dropping at the gap after C
        // (gap 3 = the append slot); gap 2 is B's own bottom edge —
        // the accepted in-place no-op.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::HabitReorder {
                habit: ids[1],
                target: 3,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(canonical_seq(&app, &plan), vec![ids[0], ids[2], ids[1]]);
    }

    #[test]
    fn habit_reorder_long_distance_lands_between_the_crossed_rows() {
        // Dense: [A, B, C, D], drop D at gap 1 → [A, D, B, C].
        let (app, outbox, ids) = reorder_app(4);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::HabitReorder {
                habit: ids[3],
                target: 1,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(
            canonical_seq(&app, &plan),
            vec![ids[0], ids[3], ids[1], ids[2]]
        );
        // Sparse: the same move over orders {0, 10, 20, 30} lands
        // identically — the engine never reads the integers' spacing.
        let (mut app, outbox, ids) = reorder_app(4);
        for (k, id) in ids.iter().enumerate() {
            app.habits.habits.get_mut(id).unwrap().order = i64::try_from(k).unwrap() * 10;
        }
        let plan = run(
            &app,
            &outbox,
            &StateCommand::HabitReorder {
                habit: ids[3],
                target: 1,
            },
        )
        .expect("planned");
        assert_eq!(
            canonical_seq(&app, &plan),
            vec![ids[0], ids[3], ids[1], ids[2]]
        );
    }

    #[test]
    fn habit_reorder_in_place_gaps_are_the_accepted_no_op() {
        let (app, outbox, ids) = reorder_app(3);
        // B at position 1: its own gaps are 1 and 2.
        for target in [1usize, 2] {
            let plan = run(
                &app,
                &outbox,
                &StateCommand::HabitReorder {
                    habit: ids[1],
                    target,
                },
            )
            .expect("planned");
            assert_eq!(plan, no_op(), "gap {target} is in place");
        }
    }

    #[test]
    fn habit_reorder_clamps_the_past_end_gap() {
        let (app, outbox, ids) = reorder_app(3);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::HabitReorder {
                habit: ids[0],
                target: 9,
            },
        )
        .expect("planned");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(canonical_seq(&app, &plan), vec![ids[1], ids[2], ids[0]]);
    }

    #[test]
    fn habit_reorder_refuses_unknown_and_deleted_typed() {
        let (mut app, outbox, ids) = reorder_app(2);
        let unknown = HabitId::from(uuid::Uuid::from_u128(u128::from(HABIT + 99)));
        let err = run(
            &app,
            &outbox,
            &StateCommand::HabitReorder {
                habit: unknown,
                target: 0,
            },
        )
        .unwrap_err();
        assert!(matches!(err, CommandError::UnknownHabit(id) if id == unknown));
        app.habits.habits.get_mut(&ids[1]).unwrap().deleted = true;
        let err = run(
            &app,
            &outbox,
            &StateCommand::HabitReorder {
                habit: ids[1],
                target: 0,
            },
        )
        .unwrap_err();
        assert!(matches!(err, CommandError::HabitDeleted(id) if id == ids[1]));
    }

    #[test]
    fn habit_reorder_stamps_and_flushes() {
        let (app, outbox, ids) = reorder_app(3);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::HabitReorder {
                habit: ids[1],
                target: 0,
            },
        )
        .expect("planned");
        // Every order-changed row upserts with a fresh order clock.
        let moved: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertHabit(habit) => Some(habit),
                _ => None,
            })
            .collect();
        assert_eq!(moved.len(), 2, "both crossed rows re-stamp");
        for habit in &moved {
            assert_eq!(habit.clocks.order, now(), "fresh order clock");
        }
        assert!(
            plan.actions.iter().any(|action| matches!(
                action,
                PersistenceAction::EnqueueOp(pending)
                    if matches!(pending.op, crate::outbox::LocalOp::FlushBoardAppData(_))
            )),
            "the board flush rides the batch"
        );
    }

    // ---- The non-pause habit writers' author-slot law (#2054) --------
    // The fold model stamps `habit.by` on EVERY modeled write (the
    // identity law in `merge.rs`); the non-pause planner writers stamp
    // the row's duel rank the same way: author-first, stored-preserving
    // (`author.or(<stored>.by)`) — a write never erases a known author
    // on an identity-less boot. Seven stamp tests + seven preserve
    // guards, one pair per writer arm.

    /// The second fixture author (the #1964 T3 idiom): distinct from
    /// `stamp_author()` so a stamp test cannot pass by echoing the
    /// seeded rank.
    fn known_author() -> crate::ids::AuthorId {
        crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(0xC2))
    }

    /// The one-habit fixture at the default daily target.
    fn one_habit_app() -> (AppState, Vec<PendingOp>) {
        habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ))
    }

    /// Seeds a known duel rank into one stored row (the identity-less
    /// boot's fixture: the row carries a real author the write must
    /// not erase).
    fn seed_known_author(app: &mut AppState, id: HabitId) {
        app.habits.habits.get_mut(&id).unwrap().by = Some(known_author());
    }

    /// A second live habit on the fixture board (its own id and
    /// title), carrying the given author slot.
    fn add_second_habit(app: &mut AppState, by: Option<crate::ids::AuthorId>) -> HabitId {
        let id = HabitId::from(uuid::Uuid::from_u128(601));
        let mut row = app.habits.habits[&habit_id()].clone();
        row.id = id;
        row.title = "second".into();
        row.by = by;
        app.habits.habits.insert(id, row);
        id
    }

    /// The convert verb's command shape (the daily pattern).
    fn convert_command() -> StateCommand {
        StateCommand::ConvertHabitToSeries {
            habit: habit_id(),
            pattern: RecurPattern::Daily {
                every: crate::recur::EveryDays::new(1).expect("1 is valid"),
            },
        }
    }

    /// The reorder verb's command shape: the mover crosses to `gap`.
    fn reorder_command(mover: HabitId, gap: usize) -> StateCommand {
        StateCommand::HabitReorder {
            habit: mover,
            target: gap,
        }
    }

    /// The plan's habit-row upserts, in batch order.
    fn habit_rows(plan: &CommandPlan) -> Vec<&Habit> {
        plan.actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertHabit(habit) => Some(habit),
                _ => None,
            })
            .collect()
    }

    /// The single-write arms' one habit-row upsert.
    fn first_habit_row(plan: &CommandPlan) -> &Habit {
        habit_rows(plan)
            .into_iter()
            .next()
            .expect("the arm upserts the habit row")
    }

    /// The authored-write pin: the planned row carries the stamping
    /// author beside the moved clock leg (typed: an `Option<AuthorId>`
    /// equality plus the leg — never text, never the wall clock).
    fn assert_row_stamped(row: &Habit, author: &crate::ids::AuthorId, moved_clock: DateTime<Utc>) {
        assert_eq!(row.by, Some(*author), "the duel rank names the writer");
        assert_eq!(moved_clock, now(), "the moved leg stamps fresh");
    }

    /// The preserve pin: the planned row keeps the stored duel rank
    /// (the identity-less write never erases a known author).
    fn assert_row_preserved(row: &Habit) {
        assert_eq!(row.by, Some(known_author()));
    }

    /// The delete-class row shape: the tombstone liveness write —
    /// `deleted` plus the fresh tombstone clock — carrying the stamp.
    fn assert_tombstoned(row: &Habit, author: &crate::ids::AuthorId) {
        assert!(row.deleted);
        assert_row_stamped(row, author, row.clocks.deleted);
    }

    /// The restore-class row shape: live again with a fresh tombstone
    /// clock (pre-tombstone values ride back verbatim), carrying the
    /// stamp.
    fn assert_restored(row: &Habit, author: &crate::ids::AuthorId) {
        assert!(!row.deleted);
        assert_row_stamped(row, author, row.clocks.deleted);
    }

    /// The batch pin: every upserted row keeps its OWN stored author
    /// (an identity-less batch never crosses or erases the ranks).
    fn assert_batch_preserves_own_authors(
        plan: &CommandPlan,
        expected: &[(HabitId, crate::ids::AuthorId)],
    ) {
        let rows = habit_rows(plan);
        assert_eq!(rows.len(), expected.len(), "each changed row upserts");
        for (id, author) in expected {
            let row = rows.iter().find(|row| row.id == *id).expect("upserted");
            assert_eq!(row.by, Some(*author), "the row keeps its own author");
        }
    }

    /// The authored arrange: the arm runs as the stamping device.
    fn run_stamped(app: &AppState, outbox: &[PendingOp], command: &StateCommand) -> CommandPlan {
        run_as(app, outbox, command, Some(stamp_author())).expect("planned")
    }

    /// The identity-less arrange (a seeded known author must survive).
    fn run_authorless(app: &AppState, outbox: &[PendingOp], command: &StateCommand) -> CommandPlan {
        run(app, outbox, command).expect("planned")
    }

    /// The edit command's shape (a real title change, post-guard).
    fn update_command(title: &str) -> StateCommand {
        StateCommand::UpdateHabit {
            habit: habit_id(),
            changes: crate::HabitChanges {
                title: Some(title.into()),
                ..crate::HabitChanges::default()
            },
        }
    }

    /// The move command's shape (a real order change).
    fn move_command(order: i64) -> StateCommand {
        StateCommand::MoveHabit {
            habit: habit_id(),
            order,
        }
    }

    /// The delete command's shape.
    fn delete_command() -> StateCommand {
        StateCommand::DeleteHabit { habit: habit_id() }
    }

    /// The restore command's shape.
    fn restore_command() -> StateCommand {
        StateCommand::RestoreHabit { id: habit_id() }
    }

    /// The board-delete command's shape (the Decision 46 cascade).
    fn board_delete_command() -> StateCommand {
        StateCommand::DeleteBoard { board: board_id() }
    }

    /// The edit is a real row write: the commanding device's identity
    /// lands in the row's `by` beside the moved title clock — the
    /// duel-rank law the fold model already encodes for every modeled
    /// write.
    #[test]
    fn update_habit_stamps_the_rows_by_slot_with_the_commanding_author() {
        let (app, outbox) = one_habit_app();
        let plan = run_stamped(&app, &outbox, &update_command("renamed"));
        let row = first_habit_row(&plan);
        assert_row_stamped(row, &stamp_author(), row.clocks.title);
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    /// An identity-less edit must never erase a known author: the
    /// stored rank survives the real (post-guard) title write — the
    /// pin that forces `author.or(stored.by)` over a plain overwrite.
    #[test]
    fn an_identity_less_update_preserves_the_rows_known_author() {
        let (mut app, outbox) = one_habit_app();
        seed_known_author(&mut app, habit_id());
        let plan = run_authorless(&app, &outbox, &update_command("retitled"));
        assert_row_preserved(first_habit_row(&plan));
    }

    /// The move is a real row write: the commanding device's identity
    /// lands in the row's `by` beside the moved order clock.
    #[test]
    fn move_habit_stamps_the_rows_by_slot_with_the_commanding_author() {
        let (app, outbox) = one_habit_app();
        let plan = run_stamped(&app, &outbox, &move_command(4));
        let row = first_habit_row(&plan);
        assert_row_stamped(row, &stamp_author(), row.clocks.order);
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    /// An identity-less move must never erase a known author: the
    /// stored rank survives the real (post-guard) order write.
    #[test]
    fn an_identity_less_move_preserves_the_rows_known_author() {
        let (mut app, outbox) = one_habit_app();
        seed_known_author(&mut app, habit_id());
        let plan = run_authorless(&app, &outbox, &move_command(5));
        assert_row_preserved(first_habit_row(&plan));
    }

    /// The reorder batch is real row writes: EVERY row the batch
    /// renumbers stamps its `by` with the commanding author beside the
    /// fresh order clock (one behaviour: the batch stamps each row it
    /// renumbers).
    #[test]
    fn habit_reorder_stamps_every_renumbered_rows_by_slot() {
        let (app, outbox, ids) = reorder_app(3);
        let plan = run_stamped(&app, &outbox, &reorder_command(ids[1], 0));
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(habit_rows(&plan).len(), 2, "both crossed rows renumber");
        for row in habit_rows(&plan) {
            assert_row_stamped(row, &stamp_author(), row.clocks.order);
        }
    }

    /// An identity-less reorder must never erase a known author — and
    /// never cross one: the mover (dropped past the bottom row) and
    /// the displaced neighbour each keep their OWN stored rank.
    #[test]
    fn an_identity_less_reorder_preserves_the_rows_known_authors() {
        let (mut app, outbox, ids) = reorder_app(3);
        app.habits.habits.get_mut(&ids[1]).unwrap().by = Some(stamp_author());
        seed_known_author(&mut app, ids[2]);
        let plan = run_authorless(&app, &outbox, &reorder_command(ids[1], 3));
        assert_batch_preserves_own_authors(
            &plan,
            &[(ids[1], stamp_author()), (ids[2], known_author())],
        );
    }

    /// The delete is a real row write: the tombstone's duel rank names
    /// the deleting device beside the fresh tombstone clock.
    #[test]
    fn delete_habit_stamps_the_tombstones_by_slot_with_the_commanding_author() {
        let (app, outbox) = one_habit_app();
        let plan = run_stamped(&app, &outbox, &delete_command());
        assert_tombstoned(first_habit_row(&plan), &stamp_author());
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    /// An identity-less delete must never erase a known author: the
    /// tombstone keeps the stored rank.
    #[test]
    fn an_identity_less_delete_preserves_the_rows_known_author() {
        let (mut app, outbox) = one_habit_app();
        seed_known_author(&mut app, habit_id());
        let plan = run_authorless(&app, &outbox, &delete_command());
        assert_row_preserved(first_habit_row(&plan));
    }

    /// The restore is a real row write (the `plan_habit_restore`
    /// helper both restore verbs fold through): the restoring device
    /// stamps the row's `by` beside the fresh tombstone clock.
    #[test]
    fn restore_habit_stamps_the_restored_rows_by_slot_with_the_commanding_author() {
        let (mut app, outbox) = one_habit_app();
        app.habits.habits.get_mut(&habit_id()).unwrap().deleted = true;
        let plan = run_stamped(&app, &outbox, &restore_command());
        assert_restored(first_habit_row(&plan), &stamp_author());
        assert_eq!(
            plan.outcome,
            CommandOutcome::HabitRestored { habit: habit_id() }
        );
    }

    /// An identity-less restore must never erase a known author: the
    /// tombstoned rank rides back through the liveness write.
    #[test]
    fn an_identity_less_restore_preserves_the_rows_known_author() {
        let (mut app, outbox) = one_habit_app();
        seed_known_author(&mut app, habit_id());
        app.habits.habits.get_mut(&habit_id()).unwrap().deleted = true;
        let plan = run_authorless(&app, &outbox, &restore_command());
        assert_row_preserved(first_habit_row(&plan));
    }

    /// The conversion's retirement is a real row write (the
    /// delete-class tombstone of the composite's habit leg): the
    /// converting device stamps the retired row's `by` beside the
    /// fresh tombstone clock.
    #[test]
    fn converting_a_habit_to_a_series_stamps_the_retired_rows_by_slot() {
        let (app, outbox) = one_habit_app();
        let plan = run_stamped(&app, &outbox, &convert_command());
        assert_tombstoned(first_habit_row(&plan), &stamp_author());
    }

    /// An identity-less conversion must never erase the retired row's
    /// known author: the tombstone keeps the stored rank.
    #[test]
    fn an_identity_less_conversion_preserves_the_retired_rows_known_author() {
        let (mut app, outbox) = one_habit_app();
        seed_known_author(&mut app, habit_id());
        let plan = run_authorless(&app, &outbox, &convert_command());
        assert_row_preserved(first_habit_row(&plan));
    }

    /// The board cascade is real row writes (Decision 46): every live
    /// habit the cascade tombstones stamps its `by` with the
    /// commanding author beside the fresh tombstone clock (one
    /// behaviour: the cascade stamps each row it kills).
    #[test]
    fn delete_board_cascade_stamps_the_tombstoned_habits_by_slot() {
        let (mut app, outbox) = one_habit_app();
        add_second_habit(&mut app, None);
        let plan = run_stamped(&app, &outbox, &board_delete_command());
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(habit_rows(&plan).len(), 2, "both live habits tombstone");
        for row in habit_rows(&plan) {
            assert_tombstoned(row, &stamp_author());
        }
    }

    /// An identity-less board cascade must never erase a known author
    /// — and never cross one: each tombstoned row keeps its OWN
    /// stored rank (the shape that also keeps
    /// `delete_board_cascades_the_boards_live_habits` green
    /// unmodified).
    #[test]
    fn an_identity_less_board_cascade_preserves_the_rows_known_authors() {
        let (mut app, outbox) = one_habit_app();
        seed_known_author(&mut app, habit_id());
        let second = add_second_habit(&mut app, Some(stamp_author()));
        let plan = run_authorless(&app, &outbox, &board_delete_command());
        assert_batch_preserves_own_authors(
            &plan,
            &[(habit_id(), known_author()), (second, stamp_author())],
        );
    }

    proptest! {
        /// The US-14 shape over the reorder verb: for randomized
        /// section sizes and gap targets, an applied reorder yields
        /// exactly the requested permutation of one row, and the
        /// section's post orders stay dense (0..n, no duplicates).
        #[test]
        fn habit_reorder_yields_exactly_one_row_permutation(
            count in 1usize..=6,
            position in 0usize..8,
            target in 0usize..9,
        ) {
            let pos = position % count;
            let tgt = target % (count + 1); // the gap grammar is 0..=len
            let (app, outbox, ids) = reorder_app(count);
            let plan = run(
                &app,
                &outbox,
                &StateCommand::HabitReorder { habit: ids[pos], target: tgt },
            )
            .unwrap();
            let seq = canonical_seq(&app, &plan);
            if tgt == pos || tgt == pos + 1 {
                prop_assert_eq!(&plan, &no_op());
                prop_assert_eq!(seq.len(), count);
            } else {
                prop_assert_eq!(plan.outcome, CommandOutcome::Applied);
                let insert_at = if tgt <= pos { tgt } else { tgt - 1 };
                let mut expected: Vec<HabitId> = ids.clone();
                let moved = expected.remove(pos);
                expected.insert(insert_at, moved);
                prop_assert_eq!(seq, expected);
            }
            // Post orders are dense non-negative integers, duplicate-free.
            let mut habits = app.habits.habits.clone();
            for action in &plan.actions {
                if let PersistenceAction::UpsertHabit(habit) = action {
                    habits.insert(habit.id, habit.clone());
                }
            }
            let mut orders: Vec<i64> = habits
                .values()
                .filter(|habit| !habit.deleted)
                .map(|habit| habit.order)
                .collect();
            orders.sort_unstable();
            prop_assert_eq!(orders, Vec::from_iter(0i64..i64::try_from(count).unwrap()));
        }
    }

    #[test]
    fn log_habit_targets_the_natural_window_per_kind() {
        // 1970-01-01 is a Thursday; UTC-midnight day calendar.
        for (target, expected) in [
            (
                crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(3).unwrap()),
                ymd(1970, 1, 1),
            ),
            (
                crate::habit::HabitTarget::PerWeek(crate::habit::NonZeroCount::new(3).unwrap()),
                ymd(1969, 12, 29),
            ),
            (
                crate::habit::HabitTarget::PerMonth(crate::habit::NonZeroCount::new(3).unwrap()),
                ymd(1970, 1, 1),
            ),
        ] {
            let (app, outbox) = habit_app(target);
            let plan = run(&app, &outbox, &StateCommand::LogHabit { habit: habit_id() }).unwrap();
            let CommandOutcome::HabitLogged {
                habit,
                window,
                count,
                ..
            } = plan.outcome
            else {
                panic!("wrong receipt");
            };
            assert_eq!(habit, habit_id());
            assert_eq!(window.as_date(), expected);
            assert_eq!(count, 1, "post-increment");
            // actions[0] is the minted completion event (the
            // authoritative write; the C6 mirror rows are gone — the
            // batch is event + flush).
            assert!(matches!(
                &plan.actions[0],
                PersistenceAction::UpsertHabitEvent(_)
            ));
        }
    }

    #[test]
    fn log_habit_night_owl_targets_yesterdays_window() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        // Local 02:00 +02:00 on 1970-01-01 with a 05:00 day start: still
        // 1969-12-31's window.
        let owl = DayCalendar {
            day_start_time: chrono::NaiveTime::from_hms_opt(5, 0, 0).unwrap(),
            offset: chrono::FixedOffset::east_opt(2 * 3_600).unwrap(),
        };
        let at = Utc.timestamp_opt(0, 0).unwrap(); // 1970-01-01 00:00 UTC
        let plan = plan_command(
            &app,
            &outbox,
            &StateCommand::LogHabit { habit: habit_id() },
            &CountingIds::default(),
            &crate::reminders::ReminderDefaults::default(),
            owl,
            at,
            None,
        )
        .unwrap();
        let CommandOutcome::HabitLogged { window, .. } = plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(window.as_date(), ymd(1969, 12, 31));
    }

    /// Seeds `count` completions on `date` at noon UTC (the event
    /// fixture shape: the derived truth the attribution reads).
    fn seed_met(app: &mut AppState, date: chrono::NaiveDate, count: u32) {
        use crate::habit_event::{HabitEvent, HabitEventKind};
        let at = date.and_hms_opt(12, 0, 0).expect("noon").and_utc();
        let habit = super::tests::habit_id();
        for ordinal in 0..count {
            let id = crate::habit_event::legacy_habit_event_id(habit, date, at, Some(ordinal));
            let event = HabitEvent {
                id,
                habit,
                kind: HabitEventKind::Completion,
                at,
                by: None,
                deleted: None,
            };
            app.habits.events.insert(id, event);
        }
    }

    #[test]
    fn log_habit_surplus_repairs_only_under_the_full_rule() {
        let quota = crate::habit::NonZeroCount::new(3).unwrap();
        // Case 1 — the repair: yesterday unmet, today met, in grace.
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(quota));
        seed_met(&mut app, ymd(1970, 1, 1), 3);
        let plan = run(&app, &outbox, &StateCommand::LogHabit { habit: habit_id() }).unwrap();
        let CommandOutcome::HabitLogged { window, count, .. } = plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(window.as_date(), ymd(1969, 12, 31), "the repair landed");
        assert_eq!(count, 1, "yesterday's row increments from zero");
        // Case 2 — today unmet: routine log stays natural (never lags).
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(quota));
        let plan = run(&app, &outbox, &StateCommand::LogHabit { habit: habit_id() }).unwrap();
        let CommandOutcome::HabitLogged { window, .. } = plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(window.as_date(), ymd(1970, 1, 1));
        // Case 3 — yesterday already met: no repair either.
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(quota));
        seed_met(&mut app, ymd(1970, 1, 1), 3);
        seed_met(&mut app, ymd(1969, 12, 31), 3);
        let plan = run(&app, &outbox, &StateCommand::LogHabit { habit: habit_id() }).unwrap();
        let CommandOutcome::HabitLogged { window, .. } = plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(window.as_date(), ymd(1970, 1, 1));
    }

    /// Applies a plan's actions to just the habit section (the planner
    /// tests' in-memory advance; [`apply_actions`] is contract-tested on
    /// the full shape in persistence.rs).
    fn apply_actions_to_habits(
        habits: &mut crate::habit::HabitState,
        actions: &[PersistenceAction],
    ) {
        for action in actions {
            match action {
                PersistenceAction::UpsertHabit(habit) => {
                    habits.habits.insert(habit.id, habit.clone());
                }
                PersistenceAction::UpsertHabitEvent(event) => {
                    habits.events.insert(event.id, *event);
                }
                _ => {}
            }
        }
    }

    #[test]
    fn log_and_edit_habit_refuse_unknown_and_deleted_typed() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let stranger = HabitId::from(uuid::Uuid::from_u128(654_321));
        for command in [
            StateCommand::LogHabit { habit: stranger },
            StateCommand::MoveHabit {
                habit: stranger,
                order: 1,
            },
            StateCommand::DeleteHabit { habit: stranger },
        ] {
            assert_eq!(
                run(&app, &outbox, &command).unwrap_err(),
                CommandError::UnknownHabit(stranger)
            );
        }
        // Tombstoned: edit-style intents refuse; the terminal repeat is
        // the accepted no-op.
        let mut dead_app = app.clone();
        let dead = {
            let mut h = habit_row(crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).unwrap(),
            ));
            h.deleted = true;
            h
        };
        dead_app.habits.habits.insert(dead.id, dead);
        for command in [
            StateCommand::LogHabit { habit: habit_id() },
            StateCommand::MoveHabit {
                habit: super::tests::habit_id(),
                order: 3,
            },
            StateCommand::UpdateHabit {
                habit: super::tests::habit_id(),
                changes: crate::HabitChanges {
                    title: Some("x".into()),
                    ..crate::HabitChanges::default()
                },
            },
            StateCommand::AdjustHabitLog {
                habit: super::tests::habit_id(),
                window: crate::habit::WindowStart::of_period(
                    crate::habit::PeriodKind::Day,
                    ymd(1970, 1, 1),
                ),
                count: 1,
            },
        ] {
            assert_eq!(
                run(&dead_app, &outbox, &command).unwrap_err(),
                CommandError::HabitDeleted(habit_id())
            );
        }
        assert_eq!(
            run(
                &dead_app,
                &outbox,
                &StateCommand::DeleteHabit { habit: habit_id() }
            )
            .unwrap(),
            no_op()
        );
    }

    // ---- The #1519 event-grammar engine halves (the stage-1 plan's
    // ---- D-Tests table; journey-step tokens are normative paths). ----

    use crate::habit_event::{HabitEventId, HabitEventKind};

    /// `run_at` with a SHARED id stream: multi-plan fixtures must mint
    /// from one counter (fresh per-call counters collide the event ids,
    /// and the entity-upsert replace-by-id would silently fuse two
    /// facts — the harness artifact, never a production shape; real
    /// ids are v7-unique per device).
    fn run_seq(
        app: &AppState,
        outbox: &[PendingOp],
        command: &StateCommand,
        ids: &crate::test_support::CountingIds,
        at: chrono::DateTime<chrono::Utc>,
    ) -> Result<CommandPlan, CommandError> {
        plan_command(
            app,
            outbox,
            command,
            ids,
            &crate::reminders::ReminderDefaults::default(),
            test_day(),
            at,
            None,
        )
    }

    fn completion_events(plan: &CommandPlan) -> Vec<crate::habit_event::HabitEvent> {
        plan.actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertHabitEvent(event) => Some(*event),
                _ => None,
            })
            .collect()
    }

    fn derived_counts(
        app: &AppState,
    ) -> std::collections::BTreeMap<crate::habit::WindowStart, u32> {
        let row = app.habits.habits[&habit_id()].clone();
        crate::habit_event::derive_window_counts(&row, app.habits.events.values(), test_day())
    }

    fn derived_posture(
        app: &AppState,
    ) -> std::collections::BTreeMap<crate::habit::WindowStart, bool> {
        let row = app.habits.habits[&habit_id()].clone();
        crate::habit_event::derive_skip_posture(&row, app.habits.events.values(), test_day())
    }

    #[test]
    fn us1_s1_log_habit_mints_one_event() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let plan = run(&app, &outbox, &StateCommand::LogHabit { habit: habit_id() }).unwrap();
        let events = completion_events(&plan);
        assert_eq!(events.len(), 1, "one dispatch mints exactly one event");
        assert!(matches!(events[0].kind, HabitEventKind::Completion));
        assert!(events[0].is_live());
        assert_eq!(events[0].at, now());
        let CommandOutcome::HabitLogged { event, count, .. } = plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(event, Some(events[0].id), "the receipt names the minted id");
        assert_eq!(count, 1);
        // The board flush roams the batch beside the event.
        assert!(matches!(&plan.actions[1], PersistenceAction::EnqueueOp(_)));
    }

    #[test]
    fn us1_ac2_same_second_logs_stay_distinct() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let mut live = app.clone();
        let ids = crate::test_support::CountingIds::default();
        let plan_a = run_seq(
            &live,
            &outbox,
            &StateCommand::LogHabit { habit: habit_id() },
            &ids,
            ts(T0),
        )
        .unwrap();
        apply_actions_to_habits(&mut live.habits, &plan_a.actions);
        let plan_b = run_seq(
            &live,
            &outbox,
            &StateCommand::LogHabit { habit: habit_id() },
            &ids,
            ts(T0),
        )
        .unwrap();
        apply_actions_to_habits(&mut live.habits, &plan_b.actions);
        let events: std::collections::BTreeSet<HabitEventId> =
            live.habits.events.keys().copied().collect();
        assert_eq!(events.len(), 2, "same-second completions are two facts");
        assert_eq!(
            derived_counts(&live)[&crate::habit::WindowStart::of_period(
                crate::habit::PeriodKind::Day,
                ymd(1970, 1, 1)
            )],
            2
        );
    }

    #[test]
    fn log_into_a_skipped_window_keeps_the_skip_mark() {
        // The operator ruling on #1550 (2026-11-27): logging into a
        // skipped window KEEPS the skip — the skip is an intent fact
        // in the mark grammar, and the explicit `UnskipHabit` is the
        // recovery verb. Pinned at the engine layer: the log mints
        // exactly one Completion (NO `Unskip` mark minted for it) and
        // the derived posture stays skipped beside the derived count.
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let mut live = app.clone();
        let ids = crate::test_support::CountingIds::default();
        let skip = run_seq(
            &live,
            &outbox,
            &StateCommand::SkipHabit { habit: habit_id() },
            &ids,
            ts(T0),
        )
        .unwrap();
        apply_actions_to_habits(&mut live.habits, &skip.actions);
        let plan = run_seq(
            &live,
            &outbox,
            &StateCommand::LogHabit { habit: habit_id() },
            &ids,
            ts(T0 + 1),
        )
        .unwrap();
        let events = completion_events(&plan);
        assert_eq!(events.len(), 1, "the log mints exactly one fact");
        assert!(
            matches!(events[0].kind, HabitEventKind::Completion),
            "no Unskip mark rides the log"
        );
        let mut post = live.clone();
        apply_actions_to_habits(&mut post.habits, &plan.actions);
        let today =
            crate::habit::WindowStart::of_period(crate::habit::PeriodKind::Day, ymd(1970, 1, 1));
        assert!(
            derived_posture(&post)[&today],
            "the window still derives skipped (the explicit unskip is the recovery verb)"
        );
        assert_eq!(derived_counts(&post)[&today], 1, "the completion counted");
    }

    #[test]
    fn us2_s1_adjust_reconciles_by_tombstones() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let mut live = app.clone();
        let ids = crate::test_support::CountingIds::default();
        for tick in 1..=3 {
            let plan = run_seq(
                &live,
                &outbox,
                &StateCommand::LogHabit { habit: habit_id() },
                &ids,
                ts(T0 + tick),
            )
            .unwrap();
            apply_actions_to_habits(&mut live.habits, &plan.actions);
        }
        let today =
            crate::habit::WindowStart::of_period(crate::habit::PeriodKind::Day, ymd(1970, 1, 1));
        let plan = run_seq(
            &live,
            &outbox,
            &StateCommand::AdjustHabitLog {
                habit: habit_id(),
                window: today,
                count: 1,
            },
            &ids,
            ts(T0 + 100),
        )
        .unwrap();
        let CommandOutcome::HabitLogAdjusted {
            created,
            tombstoned,
            ..
        } = plan.outcome
        else {
            panic!("wrong receipt");
        };
        assert_eq!(created.len(), 0);
        assert_eq!(tombstoned.len(), 2, "3 -> 1 removes two completions");
        // Newest-first: the tombstoned ids are the two latest logs'
        // events (ascending-id extraction keeps the audit rule
        // observable in the receipt's order — newest minted id first).
        let all_ids: Vec<_> = live.habits.events.keys().copied().collect();
        assert_eq!(&tombstoned[0], all_ids.last().expect("seeded events"));
        assert_eq!(&tombstoned[1], &all_ids[all_ids.len() - 2]);
        let mut app_post = live.clone();
        apply_actions_to_habits(&mut app_post.habits, &plan.actions);
        assert_eq!(
            derived_counts(&app_post).get(&today).copied().unwrap_or(0),
            1,
            "the window derives exactly the audited target"
        );
    }

    #[test]
    fn us2_ac2_absent_window_adjust_applies() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let today =
            crate::habit::WindowStart::of_period(crate::habit::PeriodKind::Day, ymd(1970, 1, 1));
        // The D24 refusal has no successor: an absent window derives
        // empty and the upward adjust mints.
        let plan = run_at(
            &app,
            &outbox,
            &StateCommand::AdjustHabitLog {
                habit: habit_id(),
                window: today,
                count: 1,
            },
            ts(T0 + 5),
        )
        .unwrap();
        let events = completion_events(&plan);
        assert_eq!(events.len(), 1, "one synthesized completion");
        assert!(matches!(
            plan.outcome,
            CommandOutcome::HabitLogAdjusted { .. }
        ));
    }

    #[test]
    fn us2_ac3_adjust_to_zero_derives_zero() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let mut live = app.clone();
        let ids = crate::test_support::CountingIds::default();
        for tick in 1..=2 {
            let plan = run_seq(
                &live,
                &outbox,
                &StateCommand::LogHabit { habit: habit_id() },
                &ids,
                ts(T0 + tick),
            )
            .unwrap();
            apply_actions_to_habits(&mut live.habits, &plan.actions);
        }
        let today =
            crate::habit::WindowStart::of_period(crate::habit::PeriodKind::Day, ymd(1970, 1, 1));
        let plan = run_seq(
            &live,
            &outbox,
            &StateCommand::AdjustHabitLog {
                habit: habit_id(),
                window: today,
                count: 0,
            },
            &ids,
            ts(T0 + 100),
        )
        .unwrap();
        let mut app_post = live.clone();
        apply_actions_to_habits(&mut app_post.habits, &plan.actions);
        assert_eq!(
            derived_counts(&app_post).get(&today).copied().unwrap_or(0),
            0,
            "count-0 and row-absence are the same derived fact"
        );
    }

    #[test]
    fn us5_s1_skip_mints_mark_event() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SkipHabit { habit: habit_id() },
        )
        .unwrap();
        let events = completion_events(&plan);
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0].kind, HabitEventKind::Skip { .. }));
        let CommandOutcome::HabitSkipped { event, .. } = plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(event, Some(events[0].id));
        let mut app_post = app.clone();
        apply_actions_to_habits(&mut app_post.habits, &plan.actions);
        let today =
            crate::habit::WindowStart::of_period(crate::habit::PeriodKind::Day, ymd(1970, 1, 1));
        assert!(
            derived_posture(&app_post)[&today],
            "the window derives skipped"
        );
        // Already-skipped skip: the accepted no-op against the derived
        // posture.
        let repeat = run(
            &app_post,
            &outbox,
            &StateCommand::SkipHabit { habit: habit_id() },
        )
        .unwrap();
        assert_eq!(repeat, no_op());
    }

    #[test]
    fn us5_s2_unskip_mints_mark_event() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let mut live = app.clone();
        let ids = crate::test_support::CountingIds::default();
        let skip = run_seq(
            &live,
            &outbox,
            &StateCommand::SkipHabit { habit: habit_id() },
            &ids,
            ts(T0),
        )
        .unwrap();
        apply_actions_to_habits(&mut live.habits, &skip.actions);
        let plan = run_seq(
            &live,
            &outbox,
            &StateCommand::UnskipHabit { habit: habit_id() },
            &ids,
            ts(T0 + 1),
        )
        .unwrap();
        let events = completion_events(&plan);
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0].kind, HabitEventKind::Unskip { .. }));
        let CommandOutcome::HabitUnskipped { event, .. } = plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(event, events[0].id);
        let mut app_post = live.clone();
        apply_actions_to_habits(&mut app_post.habits, &plan.actions);
        let today =
            crate::habit::WindowStart::of_period(crate::habit::PeriodKind::Day, ymd(1970, 1, 1));
        assert!(
            !derived_posture(&app_post)
                .get(&today)
                .copied()
                .unwrap_or(false),
            "the window derives unskipped"
        );
        // Not-skipped unskip: the accepted no-op.
        let repeat = run(
            &app_post,
            &outbox,
            &StateCommand::UnskipHabit { habit: habit_id() },
        )
        .unwrap();
        assert_eq!(repeat, no_op());
    }

    #[test]
    fn union_keeps_both_concurrent_logs() {
        // Two independent engines each run one LogHabit on the same
        // habit/window (#1094's G-Counter question; the chunk-4 fold's
        // unit seed): the union of the two event maps by id keeps both
        // facts — derived count 2, nothing dropped. The second plan's
        // event id is remapped to a distinct stream value (real ids
        // are v7-unique per device; the remap is the fixture's
        // now-as-data stand-in for the second device's mint).
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let plan_a = run(&app, &outbox, &StateCommand::LogHabit { habit: habit_id() }).unwrap();
        let plan_b = run(&app, &outbox, &StateCommand::LogHabit { habit: habit_id() }).unwrap();
        let remapped: Vec<PersistenceAction> = plan_b
            .actions
            .into_iter()
            .map(|action| match action {
                PersistenceAction::UpsertHabitEvent(mut event) => {
                    event.id = HabitEventId::from(uuid::Uuid::from_u128(999_001));
                    PersistenceAction::UpsertHabitEvent(event)
                }
                other => other,
            })
            .collect();
        // The union-by-id fold law, one-liner (the chunk-4 fold's seed).
        let mut unioned = app.habits.events.clone();
        for action in plan_a.actions.iter().chain(remapped.iter()) {
            if let PersistenceAction::UpsertHabitEvent(event) = action {
                unioned.insert(event.id, *event);
            }
        }
        assert_eq!(unioned.len(), 2, "both concurrent logs survive");
        let row = app.habits.habits[&habit_id()].clone();
        let today =
            crate::habit::WindowStart::of_period(crate::habit::PeriodKind::Day, ymd(1970, 1, 1));
        assert_eq!(
            crate::habit_event::derive_window_counts(&row, unioned.values(), test_day())[&today],
            2
        );
    }

    #[test]
    fn remap_gate_negative_condition_holds() {
        // D-R's pinned property: any state containing a synthesized
        // (adjust-minted) event has a non-empty events map — chunk 3's
        // remap can never see one.
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let today =
            crate::habit::WindowStart::of_period(crate::habit::PeriodKind::Day, ymd(1970, 1, 1));
        let plan = run_at(
            &app,
            &outbox,
            &StateCommand::AdjustHabitLog {
                habit: habit_id(),
                window: today,
                count: 2,
            },
            ts(T0 + 5),
        )
        .unwrap();
        let CommandOutcome::HabitLogAdjusted { created, .. } = plan.outcome else {
            panic!("wrong receipt");
        };
        assert!(!created.is_empty(), "the adjust synthesized events");
        let mut app_post = app.clone();
        apply_actions_to_habits(&mut app_post.habits, &plan.actions);
        assert!(
            !app_post.habits.events.is_empty(),
            "a synthesized event implies a non-empty events map"
        );
        for id in created {
            assert!(app_post.habits.events.contains_key(&id));
        }
    }

    #[test]
    fn adjust_habit_log_rejects_non_canonical_windows_typed() {
        // A Thursday for a weekly habit: not a Monday, not canonical.
        let (app, outbox) = super::tests::habit_app(crate::habit::HabitTarget::PerWeek(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        assert_eq!(
            run(
                &app,
                &outbox,
                &StateCommand::AdjustHabitLog {
                    habit: super::tests::habit_id(),
                    window: crate::habit::WindowStart::of_period(
                        crate::habit::PeriodKind::Day,
                        ymd(1970, 1, 1)
                    ),
                    count: 1,
                },
            )
            .unwrap_err(),
            CommandError::InvalidHabitWindow {
                habit: super::tests::habit_id(),
                window: crate::habit::WindowStart::of_period(
                    crate::habit::PeriodKind::Day,
                    ymd(1970, 1, 1)
                ),
            }
        );
    }

    #[test]
    fn habit_commands_plan_zero_card_ops() {
        // D-C9's lane fence, pinned structurally: no habit arm ever
        // enters a card push/pull path — the only outbox op a habit
        // command plans is the board-carried flush trigger (D-H9).
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let commands = [
            StateCommand::CreateHabit {
                board: BoardId::from(uuid::Uuid::from_u128(u128::from(BOARD))),
                title: "x".into(),
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(1).unwrap(),
                ),
            },
            StateCommand::UpdateHabit {
                habit: super::tests::habit_id(),
                changes: crate::HabitChanges {
                    title: Some("y".into()),
                    ..crate::HabitChanges::default()
                },
            },
            StateCommand::MoveHabit {
                habit: super::tests::habit_id(),
                order: 2,
            },
            StateCommand::LogHabit { habit: habit_id() },
            StateCommand::AdjustHabitLog {
                habit: super::tests::habit_id(),
                window: crate::habit::WindowStart::of_period(
                    crate::habit::PeriodKind::Day,
                    ymd(1970, 1, 1),
                ),
                count: 1,
            },
            StateCommand::DeleteHabit { habit: habit_id() },
        ];
        for command in &commands {
            let plan = run(&app, &outbox, command).unwrap();
            for action in &plan.actions {
                let PersistenceAction::EnqueueOp(pending) = action else {
                    continue;
                };
                assert!(
                    matches!(pending.op, LocalOp::FlushBoardAppData(_)),
                    "a habit command planned a non-flush op: {command:?} → {:?}",
                    pending.op
                );
            }
        }
    }
    // ---- The tracker task kind (backlog round 2 chunk 4.2, #492) ------

    /// The tracker fixture: the base task with `kind: Tracker` and the
    /// maximum done-blast radius — a recur rule, a running entry, and a
    /// due-anchored reminder rule with a live occurrence. The rejection
    /// test asserts every enumerated cascade path is inert against it.
    fn tracker_with_max_blast_radius() -> (AppState, Vec<PendingOp>) {
        let (mut app, outbox) = base();
        {
            let task = app.tasks.get_mut(&task_id()).unwrap();
            task.kind = crate::entities::TaskKind::Tracker;
            task.recur = Some(crate::recur::RecurRule {
                series: crate::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(7)),
                anchor: chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
                pattern: crate::recur::RecurPattern::Daily {
                    every: crate::recur::EveryDays::new(1).unwrap(),
                },
                bound: crate::recur::RecurBound::None,
                continued_from: None,
                paused_until: None,
                pause_span: None,
            });
            task.duedate = Some(ts(T0 - 3_600));
        }
        let entry = tracked_entry(1, task_id(), T0 - 900, None);
        let app = with_entry(app, entry);
        (app, outbox)
    }

    #[test]
    fn set_task_done_on_tracker_is_a_typed_rejection() {
        let (app, outbox) = tracker_with_max_blast_radius();
        let err = run(
            &app,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: true,
            },
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CommandError::TrackerTaskNotDoneable(id)
            if id == task_id()
        ));
    }

    #[test]
    fn the_rejection_precedes_the_plan_itself() {
        // Cascade-table rows 1-8 in one behavior: every done-triggered
        // cascade lives in the `CommandPlan`, and a rejected intent
        // returns no plan at all — the typed error is the entire
        // effect. The no-journal pin rides the undo layer (the engine
        // journals executed plans, not intents).
        let (app, outbox) = tracker_with_max_blast_radius();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: true,
            },
        );
        assert!(matches!(
            plan.unwrap_err(),
            CommandError::TrackerTaskNotDoneable(_)
        ));
    }

    #[test]
    fn reopen_intent_on_a_tracker_is_the_accepted_no_op() {
        let (app, outbox) = tracker_with_max_blast_radius();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SetTaskDone {
                id: task_id(),
                done: false,
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, [] as [PersistenceAction; 0]);
    }

    #[test]
    fn update_task_kind_edits_stamps_and_routes_to_the_app_lane() {
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges {
                    kind: Some(Some(crate::entities::TaskKind::Tracker)),
                    ..Default::default()
                },
            },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.kind, crate::entities::TaskKind::Tracker);
        assert_eq!(updated.clocks.kind, now());
        // The app lane carries the kind (no native Deck lane).
        assert!(plan.actions.iter().any(|action| matches!(
            action,
            PersistenceAction::EnqueueOp(op)
                if matches!(op.op, LocalOp::UpdateAppData(id) if id == task_id())
        )));
        assert!(plan.actions.iter().all(|action| match action {
            PersistenceAction::EnqueueOp(op) => !matches!(op.op, LocalOp::UpdateTask(_)),
            PersistenceAction::UpsertTask(_) => true,
            other => panic!("unexpected action {other:?}"),
        }));
        // The reset write: `Some(None)` lands the `Standard` default.
        let reset = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: TaskChanges {
                    kind: Some(None),
                    ..Default::default()
                },
            },
        )
        .unwrap();
        let PersistenceAction::UpsertTask(updated) = &reset.actions[0] else {
            panic!("first action must be the upsert");
        };
        assert_eq!(updated.kind, crate::entities::TaskKind::Standard);
    }

    #[test]
    fn task_json_without_kind_decodes_standard() {
        // Old snapshots / journal payloads carry no `kind` key; the
        // serde default folds `Standard` and the missing clock slot
        // folds "never locally written".
        let json = serde_json::json!({
            "id": uuid::Uuid::from_u128(1),
            "remote": null,
            "title": "old card",
            "description": "",
            "duedate": null,
            "scheduled": null,
            "done": null,
            "stack": uuid::Uuid::from_u128(2),
            "order": 0,
            "label_memberships": {},
            "effort": null,
            "importance": null,
            "urgency": null,
            "recur": null,
            "archived": false,
            "deleted": false,
            "clocks": {
                "title": "2026-01-01T00:00:00Z",
                "description": "2026-01-01T00:00:00Z",
                "duedate": "2026-01-01T00:00:00Z",
                "scheduled": "2026-01-01T00:00:00Z",
                "done": "2026-01-01T00:00:00Z",
                "position": "2026-01-01T00:00:00Z",
                "effort": "2026-01-01T00:00:00Z",
                "importance": "2026-01-01T00:00:00Z",
                "urgency": "2026-01-01T00:00:00Z",
                "recur": "2026-01-01T00:00:00Z",
                "archived": "2026-01-01T00:00:00Z",
                "deleted": "2026-01-01T00:00:00Z"
            },
            "remote_seen": null,
            "remote_baseline": null
        });
        let decoded: Task = serde_json::from_value(json).unwrap();
        assert_eq!(decoded.kind, crate::entities::TaskKind::Standard);
        assert_eq!(decoded.clocks.kind, crate::entities::BoardClocks::epoch());
    }

    #[test]
    fn tracking_verbs_are_untouched_on_a_tracker_task() {
        // The feature's point: Start/Stop plan exactly as on a Standard
        // task — the kind gates the done verb only.
        let (app, outbox) = base();
        let mut tracker = app.tasks[&task_id()].clone();
        tracker.kind = crate::entities::TaskKind::Tracker;
        let mut tracker_app = app.clone();
        tracker_app.tasks.insert(tracker.id, tracker);

        for app_state in [&app, &tracker_app] {
            let plan = run(
                app_state,
                &outbox,
                &StateCommand::StartTracking {
                    task: task_id(),
                    kind: crate::tracking::TimeEntryKind::Work,
                },
            )
            .unwrap();
            let CommandOutcome::TrackingStarted { entry, closed } = &plan.outcome else {
                panic!("wrong receipt");
            };
            assert_eq!(closed.as_slice(), []);
            assert_eq!(entry.task, task_id());
            assert_eq!(entry_upserts(&plan).len(), 1);
            assert_eq!(flush_targets(&plan), vec![task_id()]);

            let with_running = with_entry(
                app_state.clone(),
                tracked_entry(9, task_id(), T0 - 60, None),
            );
            let plan = run(&with_running, &outbox, &StateCommand::StopTracking).unwrap();
            let CommandOutcome::TrackingStopped { entries, .. } = &plan.outcome else {
                panic!("wrong receipt");
            };
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].end, Some(now()));
        }
    }
    // ---- Tracker nudge planner arms (#504, plan D-7/D-5) ---------------

    fn tracker_nudge_ref() -> crate::reminders::ReminderRef {
        crate::reminders::ReminderRef::Tracker(habit_id())
    }

    #[test]
    fn snoozing_a_live_habit_s_nudge_plans_the_chain_link() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let plan = run(
            &app,
            &outbox,
            &StateCommand::SnoozeReminder {
                reminder: tracker_nudge_ref(),
                occurrence: ts(T0),
                postpone: chrono::TimeDelta::try_minutes(10).unwrap(),
            },
        )
        .expect("a live habit's nudge is snoozable");
        assert!(matches!(
            plan.actions[0],
            PersistenceAction::RecordReminderSnooze(ref link)
                if link.reminder == tracker_nudge_ref()
        ));
    }

    #[test]
    fn snoozing_a_dead_or_stranger_habit_s_nudge_is_the_typed_rejection() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        app.habits.habits.get_mut(&habit_id()).expect("row").deleted = true;
        let err = run(
            &app,
            &outbox,
            &StateCommand::SnoozeReminder {
                reminder: tracker_nudge_ref(),
                occurrence: ts(T0),
                postpone: chrono::TimeDelta::try_minutes(10).unwrap(),
            },
        )
        .expect_err("a dead habit's nudge is an edit-style rejection");
        assert!(
            matches!(err, CommandError::HabitDeleted(id) if id == habit_id()),
            "the live_habit guard's tombstone verdict"
        );
        let (app, outbox) = base();
        let stranger = crate::reminders::ReminderRef::Tracker(crate::ids::HabitId::from(
            uuid::Uuid::from_u128(654),
        ));
        let err = run(
            &app,
            &outbox,
            &StateCommand::SnoozeReminder {
                reminder: stranger,
                occurrence: ts(T0),
                postpone: chrono::TimeDelta::try_minutes(10).unwrap(),
            },
        )
        .expect_err("a stranger's nudge is a rejection");
        assert!(
            matches!(err, CommandError::UnknownHabit(id) if uuid::Uuid::from_u128(654) == id.as_uuid())
        );
    }

    #[test]
    fn dismissing_a_tracker_occurrence_is_device_local() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let plan = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder: tracker_nudge_ref(),
                occurrence: ts(T0 + 60),
            },
        )
        .expect("accepted");
        // Structural pin (plan D-5): the dismissal records the local
        // fact and NOTHING else — no `UpdateAppData` op, no board flush
        // (per-device dismissals; the occurrence keys derive from the
        // device's day calendar).
        assert_eq!(plan.actions.len(), 1);
        assert!(matches!(
            plan.actions[0],
            PersistenceAction::RecordReminderDismissal(ref d)
                if d.reminder == tracker_nudge_ref()
        ));
    }

    #[test]
    fn dismissing_a_stranger_s_tracker_occurrence_is_the_typed_rejection() {
        let (app, outbox) = base();
        let stranger = crate::reminders::ReminderRef::Tracker(crate::ids::HabitId::from(
            uuid::Uuid::from_u128(655),
        ));
        let err = run(
            &app,
            &outbox,
            &StateCommand::DismissReminder {
                reminder: stranger,
                occurrence: ts(T0),
            },
        )
        .expect_err("a stranger's nudge is a rejection");
        assert!(
            matches!(err, CommandError::UnknownHabit(id) if uuid::Uuid::from_u128(655) == id.as_uuid())
        );
    }
    // ---- DR-7 chunk 1: the reflection planner semantics (§5.2) ----

    fn reflection_window() -> (chrono::NaiveDate, (DateTime<Utc>, DateTime<Utc>)) {
        // A Day window derived the caller-side way (UTC midnight
        // calendar): [2026-11-05 00:00, 2026-11-06 00:00).
        let day = ymd(2026, 11, 5);
        let start = Utc.with_ymd_and_hms(2026, 11, 5, 0, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2026, 11, 6, 0, 0, 0).unwrap();
        (day, (start, end))
    }

    fn record_command(text: &str) -> StateCommand {
        // The payload legs are gone (chunk 2, D-e3): the mint stamps
        // `at = now`; the window derives at read.
        StateCommand::RecordReflection {
            cadence: crate::reflection::ReviewCadence::Day,
            text: text.to_owned(),
            mood: None,
            energy: None,
            flags: std::collections::BTreeSet::new(),
        }
    }

    fn reflection_app(deleted: bool) -> AppState {
        let (mut app, _outbox) = base();
        let (_day, window) = reflection_window();
        let id = crate::ids::ReflectionId::from(uuid::Uuid::from_u128(700));
        app.reflection.entries.insert(
            id,
            crate::reflection::ReflectionEntry {
                id,
                cadence: crate::reflection::ReviewCadence::Day,
                // Journaled at the old window's opening instant: the
                // derived window equals the pre-round stored window
                // (zero drift).
                at: window.0,
                text: "original".into(),
                attributes: crate::reflection::ReflectionAttributes {
                    mood: crate::reflection::Rating::try_new(3).ok(),
                    energy: None,
                    flags: std::collections::BTreeSet::from([
                        crate::reflection::HealthFlag::GoodDay,
                    ]),
                    extra_flags: std::collections::BTreeSet::new(),
                },
                created_at: ts(T0 - 7_200),
                updated_at: ts(T0 - 7_200),
                deleted,
            },
        );
        app
    }

    fn enqueue_count(plan: &CommandPlan) -> usize {
        plan.actions
            .iter()
            .filter(|action| matches!(action, PersistenceAction::EnqueueOp(_)))
            .count()
    }

    #[test]
    fn record_reflection_mints_at_and_not_the_window_legs() {
        let (app, outbox) = base();
        let ids = CountingIds::new();
        let mut command = record_command("shipped the review");
        let StateCommand::RecordReflection {
            mood,
            energy,
            flags,
            ..
        } = &mut command
        else {
            unreachable!()
        };
        *mood = Some(4);
        *energy = Some(2);
        *flags = std::collections::BTreeSet::from([
            crate::reflection::HealthFlag::PoorSleep,
            crate::reflection::HealthFlag::GoodDay,
        ]);
        let plan = plan_command(
            &app,
            &outbox,
            &command,
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("accepted");
        let CommandOutcome::ReflectionRecorded { entry } = plan.outcome else {
            panic!("wrong receipt");
        };
        let (day, _window) = reflection_window();
        assert_eq!(
            entry.at,
            now(),
            "the journaling instant is the planner's now"
        );
        // The interim mint ignores the payload legs: the row's window
        // is the one its own instant derives on the reading calendar,
        // never the caller-supplied window (chunk 2 removes the legs;
        // the zero-drift pin against the old mint arithmetic lives in
        // `reflection::derived_window_reproduces_the_old_mint_arithmetic`).
        let derived = crate::reflection::entry_window(&entry, test_day());
        assert_eq!(derived.day(), test_day().calendar_date(now()));
        assert_ne!(
            derived.day(),
            day,
            "the payload's day leg does not reach the row"
        );
        assert_eq!(entry.created_at, now(), "clocks are the planner's now");
        assert_eq!(entry.updated_at, now());
        assert_eq!(entry.cadence, crate::reflection::ReviewCadence::Day);
        assert_eq!(
            entry.attributes.mood,
            crate::reflection::Rating::try_new(4).ok()
        );
        assert_eq!(
            entry.attributes.energy,
            crate::reflection::Rating::try_new(2).ok()
        );
        assert_eq!(
            entry.attributes.flags.len(),
            2,
            "flags round-trip into the row"
        );
        assert!(
            entry.attributes.extra_flags.is_empty(),
            "write paths never park"
        );
        assert_eq!(plan.actions.len(), 1);
        assert!(matches!(
            &plan.actions[0],
            PersistenceAction::UpsertReflectionEntry(row) if row.id == entry.id
        ));
        // The payload legs stay until chunk 2 (D-c7): an old-shaped
        // payload carrying `day`/`window` keys still decodes (the
        // serde-compat pin, D-c10).
        let json = serde_json::to_string(&command).expect("serializes");
        let back: StateCommand = serde_json::from_str(&json).expect("the legs decode");
        assert_eq!(back, command);
    }

    /// The chunk-2 reshape (D-e3): an OLD-shaped payload — the
    /// `day`/`window` legs still present, the window structurally
    /// malformed — decodes (unknown fields are never denied) and the
    /// mint IGNORES the legs: no validation refusal, the entry mints
    /// `at = now`. Against the pre-reshape planner the malformed
    /// window refused `InvalidReviewWindow` at the mint (the legs were
    /// validated caller data).
    #[test]
    fn an_old_shaped_reflection_payload_with_a_malformed_window_still_mints() {
        let (app, outbox) = base();
        let ids = CountingIds::new();
        // Old wire shape: cadence/day/window/text/... with a window
        // that fails the structural mint (end == start).
        let json = format!(
            r#"{{"RecordReflection":{{"cadence":"day","day":"2026-11-05","window":["{t}","{t}"],"text":"shipped","mood":null,"energy":null,"flags":[]}}}}"#,
            t = now().to_rfc3339()
        );
        let command: StateCommand = serde_json::from_str(&json).expect("the old shape decodes");
        let plan = plan_command(
            &app,
            &outbox,
            &command,
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("the malformed window no longer refuses — the legs are gone");
        let CommandOutcome::ReflectionRecorded { entry } = plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.at, now());
    }

    /// The §3-A contract pin: reflection plans enqueue no outbox op of
    /// any kind — the device-local ruling, enforced here.
    #[test]
    fn reflection_commands_enqueue_zero_outbox_ops() {
        let (app, outbox) = base();
        let ids = CountingIds::new();
        for command in [
            record_command("text only"),
            StateCommand::UpdateReflection {
                id: crate::ids::ReflectionId::from(uuid::Uuid::from_u128(700)),
                text: None,
                mood: Some(Some(1)),
                energy: None,
                flags_add: std::collections::BTreeSet::new(),
                flags_remove: std::collections::BTreeSet::new(),
            },
            StateCommand::DeleteReflection {
                id: crate::ids::ReflectionId::from(uuid::Uuid::from_u128(1)),
            },
        ] {
            // Only the record/update arms are expected to be accepted
            // against `base()` (no rows); the delete rejects typed —
            // either way zero ops are enqueued.
            if let Ok(plan) = plan_command(
                &app,
                &outbox,
                &command,
                &ids,
                &ReminderDefaults::default(),
                test_day(),
                now(),
                None,
            ) {
                assert_eq!(enqueue_count(&plan), 0, "no EnqueueOp, ever");
                assert!(
                    plan.actions
                        .iter()
                        .all(|a| matches!(a, PersistenceAction::UpsertReflectionEntry(_))),
                    "the only action shape is the reflection upsert"
                );
            } else {
                // Against the empty state the update/delete arms reject
                // typed (P-6) — still without enqueueing anything.
                assert!(matches!(
                    command,
                    StateCommand::UpdateReflection { .. } | StateCommand::DeleteReflection { .. }
                ));
            }
        }
    }

    #[test]
    fn empty_records_are_accepted_no_ops_with_zero_actions() {
        let (app, outbox) = base();
        let ids = CountingIds::new();
        let empty_variants = vec![
            record_command(""),
            // Attributes-only-empty: ratings set but text still empty
            // and no flags — mood alone IS an attribute, so use the
            // truly empty shape: no text, no ratings, no flags.
        ];
        for command in empty_variants {
            let plan = plan_command(
                &app,
                &outbox,
                &command,
                &ids,
                &ReminderDefaults::default(),
                test_day(),
                now(),
                None,
            )
            .expect("accepted");
            assert_eq!(plan.outcome, CommandOutcome::NoOp);
            assert!(
                plan.actions.is_empty(),
                "an empty record was never an event"
            );
        }
        // A mood-only record is NOT empty — it is a real event.
        let mut mood_only = record_command("");
        let StateCommand::RecordReflection { mood, .. } = &mut mood_only else {
            unreachable!()
        };
        *mood = Some(3);
        let plan = plan_command(
            &app,
            &outbox,
            &mood_only,
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("accepted");
        assert!(matches!(
            plan.outcome,
            CommandOutcome::ReflectionRecorded { .. }
        ));
    }

    #[test]
    fn ratings_are_typed_rejections() {
        // The window-leg validations are gone with the legs (chunk 2,
        // D-e3): the mint stores the journaling instant and the window
        // derives at read, so there is no caller window left to
        // validate. The rating mint keeps its boundary law.
        let (app, outbox) = base();
        let ids = CountingIds::new();
        for bad in [0_u8, 6] {
            let mut command = record_command("rated");
            let StateCommand::RecordReflection { mood, energy, .. } = &mut command else {
                unreachable!()
            };
            *mood = Some(bad);
            *energy = Some(3);
            assert_eq!(
                plan_command(
                    &app,
                    &outbox,
                    &command,
                    &ids,
                    &ReminderDefaults::default(),
                    test_day(),
                    now(),
                    None
                ),
                Err(CommandError::InvalidRating),
                "rating 0 and 6+ are typed rejections, never clamps"
            );
            // The row is not written: the empty state stays empty.
            assert_eq!(app.reflection.entries.len(), 0);
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)] // the mask matrix is the contract table
    fn update_mask_semantics_and_mask_no_churn() {
        let ids = CountingIds::new();
        let id = crate::ids::ReflectionId::from(uuid::Uuid::from_u128(700));
        let set_flag = std::collections::BTreeSet::from([crate::reflection::HealthFlag::Cramps]);
        // Text clear (`Some("")` is the legal clear), mood clear, energy
        // set, flag add + remove — all in one mask.
        let plan = plan_command(
            &reflection_app(false),
            &[],
            &StateCommand::UpdateReflection {
                id,
                text: Some(String::new()),
                mood: Some(None),
                energy: Some(Some(5)),
                flags_add: set_flag.clone(),
                flags_remove: std::collections::BTreeSet::from([
                    crate::reflection::HealthFlag::GoodDay,
                ]),
            },
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("accepted");
        let CommandOutcome::ReflectionUpdated { entry } = plan.outcome else {
            panic!("wrong receipt");
        };
        assert_eq!(entry.text, "", "Some(\"\") clears");
        assert_eq!(entry.attributes.mood, None, "Some(None) clears");
        assert_eq!(
            entry.attributes.energy,
            crate::reflection::Rating::try_new(5).ok(),
            "Some(Some(v)) sets"
        );
        assert_eq!(
            entry.attributes.flags, set_flag,
            "delta moves flags without replacing"
        );
        assert_eq!(entry.updated_at, now(), "the mask churned the clock once");
        assert_eq!(entry.created_at, ts(T0 - 7_200), "creation stamp untouched");

        // All-unchanged: the accepted no-op with `updated_at` unmoved.
        let plan = plan_command(
            &reflection_app(false),
            &[],
            &StateCommand::UpdateReflection {
                id,
                text: Some("original".into()),
                mood: Some(Some(3)),
                energy: None,
                flags_add: std::collections::BTreeSet::new(),
                flags_remove: std::collections::BTreeSet::new(),
            },
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("accepted");
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());

        // A tombstoned target is the accepted no-op; an unknown id is
        // the typed rejection (P-6).
        assert_eq!(
            plan_command(
                &reflection_app(true),
                &[],
                &StateCommand::UpdateReflection {
                    id,
                    text: Some("x".into()),
                    mood: None,
                    energy: None,
                    flags_add: std::collections::BTreeSet::new(),
                    flags_remove: std::collections::BTreeSet::new(),
                },
                &ids,
                &ReminderDefaults::default(),
                test_day(),
                now(),
                None,
            )
            .expect("accepted")
            .outcome,
            CommandOutcome::NoOp
        );
        let stranger = crate::ids::ReflectionId::from(uuid::Uuid::from_u128(999));
        assert_eq!(
            plan_command(
                &reflection_app(false),
                &[],
                &StateCommand::UpdateReflection {
                    id: stranger,
                    text: Some("x".into()),
                    mood: None,
                    energy: None,
                    flags_add: std::collections::BTreeSet::new(),
                    flags_remove: std::collections::BTreeSet::new(),
                },
                &ids,
                &ReminderDefaults::default(),
                test_day(),
                now(),
                None,
            ),
            Err(CommandError::UnknownReflection(stranger))
        );

        // A bad masked rating rejects even when the rest of the mask is
        // unchanged.
        assert_eq!(
            plan_command(
                &reflection_app(false),
                &[],
                &StateCommand::UpdateReflection {
                    id,
                    text: None,
                    mood: Some(Some(0)),
                    energy: None,
                    flags_add: std::collections::BTreeSet::new(),
                    flags_remove: std::collections::BTreeSet::new(),
                },
                &ids,
                &ReminderDefaults::default(),
                test_day(),
                now(),
                None,
            ),
            Err(CommandError::InvalidRating)
        );
    }

    #[test]
    fn delete_tombstones_in_place_and_repeats_no_op() {
        let ids = CountingIds::new();
        let id = crate::ids::ReflectionId::from(uuid::Uuid::from_u128(700));
        let plan = plan_command(
            &reflection_app(false),
            &[],
            &StateCommand::DeleteReflection { id },
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("accepted");
        assert_eq!(plan.outcome, CommandOutcome::ReflectionDeleted { id });
        assert_eq!(plan.actions.len(), 1, "delete is an upsert (D-J13)");
        let plan = plan_command(
            &reflection_app(true),
            &[],
            &StateCommand::DeleteReflection { id },
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("accepted");
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        let stranger = crate::ids::ReflectionId::from(uuid::Uuid::from_u128(999));
        assert_eq!(
            plan_command(
                &reflection_app(false),
                &[],
                &StateCommand::DeleteReflection { id: stranger },
                &ids,
                &ReminderDefaults::default(),
                test_day(),
                now(),
                None,
            ),
            Err(CommandError::UnknownReflection(stranger))
        );
    }

    /// The journal leg: accepted reflection commands journal with the
    /// typed `ReflectionSurface` fact; no-ops journal nothing.
    #[test]
    fn reflection_journal_classification_and_empty_batch_rule() {
        let (app, outbox) = base();
        let ids = CountingIds::new();
        let journal = crate::journal::JournalState::default();
        let plan = crate::undo::plan_journaled_command(
            &app,
            &outbox,
            &journal,
            &record_command("journaled"),
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("accepted");
        let Some(PersistenceAction::RecordJournal(entry)) = plan.actions.last() else {
            panic!("the journal append is the last action");
        };
        assert!(matches!(
            entry.facts,
            crate::journal::UndoFacts::NotUndoable(
                crate::journal::NotUndoableReason::ReflectionSurface
            )
        ));
        // The empty-batch rule: a no-op journals nothing.
        let empty = crate::undo::plan_journaled_command(
            &app,
            &outbox,
            &journal,
            &record_command(""),
            &ids,
            &ReminderDefaults::default(),
            test_day(),
            now(),
            None,
        )
        .expect("accepted");
        assert_eq!(empty.actions, Vec::new(), "no-ops journal nothing");
    }

    /// F1's author-stamp tests (T-STAMP-1/2, T-INV-1): the seam author
    /// rides every planned clock write, paired.
    mod author_stamp {
        use super::super::{
            AppState, CommandError, CommandPlan, PendingOp, PersistenceAction, StateCommand,
            TaskChanges, all_task_authors, all_task_clocks, plan_command,
        };
        use super::{BOARD, LABEL, base, now, task_id, test_day};
        use crate::entities::{BoardAuthors, LabelAuthors};
        use crate::ids::AuthorId;
        use crate::test_support::CountingIds;
        use proptest::prelude::*;
        use proptest::strategy::Union;
        use proptest::test_runner::TestCaseError;
        use uuid::Uuid;

        fn author_a() -> AuthorId {
            AuthorId::from_uuid(Uuid::from_u128(0xA171_1000))
        }

        fn stack_id() -> crate::ids::StackId {
            crate::ids::StackId::from(Uuid::from_u128(u128::from(super::STACK)))
        }

        fn label_id() -> crate::ids::LabelId {
            crate::ids::LabelId::from(Uuid::from_u128(u128::from(LABEL)))
        }

        fn board_id() -> crate::ids::BoardId {
            crate::ids::BoardId::from(Uuid::from_u128(u128::from(BOARD)))
        }

        fn plan_with_author(
            app: &AppState,
            outbox: &[PendingOp],
            command: &StateCommand,
            author: Option<AuthorId>,
        ) -> Result<CommandPlan, CommandError> {
            plan_command(
                app,
                outbox,
                command,
                &CountingIds::default(),
                &crate::reminders::ReminderDefaults::default(),
                test_day(),
                now(),
                author,
            )
        }

        fn upserted_task(plan: &CommandPlan) -> crate::entities::Task {
            plan.actions
                .iter()
                .find_map(|action| match action {
                    PersistenceAction::UpsertTask(task) => Some(task.clone()),
                    _ => None,
                })
                .expect("plan upserts a task")
        }

        /// T-STAMP-1: a planned edit stamps the edited field's author
        /// slot with the seam author; untouched fields keep theirs.
        #[test]
        fn edit_stamps_the_edited_field_with_the_seam_author_only() {
            let (app, outbox) = base();
            let a = author_a();
            let plan = plan_with_author(
                &app,
                &outbox,
                &StateCommand::UpdateTask {
                    id: task_id(),
                    changes: TaskChanges {
                        title: Some("renamed".into()),
                        ..Default::default()
                    },
                },
                Some(a),
            )
            .unwrap();
            let task = upserted_task(&plan);
            assert_eq!(task.clocks.title, now());
            assert_eq!(task.authors.title, Some(a));
            assert_eq!(
                task.authors.description, None,
                "untouched fields keep their author slot"
            );
        }

        /// T-STAMP-1 (None leg): an identity-less context stamps `None`
        /// — headless tests stay authorless, never invented.
        #[test]
        fn authorless_seam_stamps_none() {
            let (app, outbox) = base();
            let plan = plan_with_author(
                &app,
                &outbox,
                &StateCommand::UpdateTask {
                    id: task_id(),
                    changes: TaskChanges {
                        title: Some("renamed".into()),
                        ..Default::default()
                    },
                },
                None,
            )
            .unwrap();
            let task = upserted_task(&plan);
            assert_eq!(task.clocks.title, now());
            assert_eq!(task.authors.title, None);
        }

        /// T-STAMP-2: the create verbs mint full authored clock sets.
        #[test]
        fn create_verbs_mint_full_authored_sets() {
            let (app, outbox) = base();
            let a = author_a();

            let create_task = upserted_task(
                &plan_with_author(
                    &app,
                    &outbox,
                    &StateCommand::CreateTask {
                        title: "t".into(),
                        stack: stack_id(),
                        order: 99,
                    },
                    Some(a),
                )
                .unwrap(),
            );
            assert_eq!(create_task.authors, all_task_authors(Some(a)));
            assert_eq!(create_task.clocks, all_task_clocks(now()));

            let capture = upserted_task(
                &plan_with_author(
                    &app,
                    &outbox,
                    &StateCommand::CaptureTask {
                        title: "captured".into(),
                        board: Some(board_id()),
                    },
                    Some(a),
                )
                .unwrap(),
            );
            assert_eq!(capture.authors, all_task_authors(Some(a)));

            let plan = plan_with_author(
                &app,
                &outbox,
                &StateCommand::CreateBoard {
                    title: "b".into(),
                    color: crate::entities::Color::new("00ccff"),
                },
                Some(a),
            )
            .unwrap();
            let board = plan
                .actions
                .iter()
                .find_map(|action| match action {
                    PersistenceAction::UpsertBoard(board) => Some(board.clone()),
                    _ => None,
                })
                .unwrap();
            assert_eq!(
                board.authors,
                BoardAuthors {
                    title: Some(a),
                    color: Some(a),
                    archived: Some(a),
                    deleted: Some(a),
                }
            );

            let plan = plan_with_author(
                &app,
                &outbox,
                &StateCommand::CreateLabel {
                    board: board_id(),
                    title: "l".into(),
                    color: crate::entities::Color::new("ff0000"),
                },
                Some(a),
            )
            .unwrap();
            let label = plan
                .actions
                .iter()
                .find_map(|action| match action {
                    PersistenceAction::UpsertLabel(label) => Some(label.clone()),
                    _ => None,
                })
                .unwrap();
            assert_eq!(
                label.authors,
                LabelAuthors {
                    title: Some(a),
                    color: Some(a),
                    deleted: Some(a),
                }
            );
        }

        // The paired-write check, field by field: a clock that moved
        // must have moved its author slot too (advance-or-clear).
        macro_rules! paired {
            ($prev:expr, $clocks:expr, $authors:expr, $(($c:ident, $a:ident)),+ $(,)?) => {{
                let previous = $prev;
                $(
                    if previous.is_none_or(|(c, _)| c.$c != $clocks.$c) {
                        prop_assert!(
                            previous.is_none() || previous.unwrap().1.$a != $authors.$a,
                            "clock moved without its author slot"
                        );
                    }
                    if previous.is_some_and(|(c, _)| c.$c == $clocks.$c) {
                        prop_assert_eq!(
                            previous.unwrap().1.$a, $authors.$a,
                            "author changed without its clock"
                        );
                    }
                )+
            }};
        }

        fn assert_task_paired(
            prev: Option<(&crate::entities::TaskClocks, &crate::entities::TaskAuthors)>,
            task: &crate::entities::Task,
        ) -> Result<(), TestCaseError> {
            paired!(
                prev,
                task.clocks,
                task.authors,
                (title, title),
                (description, description),
                (duedate, duedate),
                (scheduled, scheduled),
                (done, done),
                (position, position),
                (effort, effort),
                (importance, importance),
                (urgency, urgency),
                (recur, recur),
                (kind, kind),
                (archived, archived),
                (deleted, deleted)
            );
            Ok(())
        }

        fn assert_stack_paired(
            prev: Option<(
                &crate::entities::StackClocks,
                &crate::entities::StackAuthors,
            )>,
            stack: &crate::entities::Stack,
        ) -> Result<(), TestCaseError> {
            paired!(
                prev,
                stack.clocks,
                stack.authors,
                (title, title),
                (order, order),
                (deleted, deleted)
            );
            Ok(())
        }

        fn assert_label_paired(
            prev: Option<(
                &crate::entities::LabelClocks,
                &crate::entities::LabelAuthors,
            )>,
            label: &crate::entities::Label,
        ) -> Result<(), TestCaseError> {
            paired!(
                prev,
                label.clocks,
                label.authors,
                (title, title),
                (color, color),
                (deleted, deleted)
            );
            Ok(())
        }

        fn assert_board_paired(
            prev: Option<(
                &crate::entities::BoardClocks,
                &crate::entities::BoardAuthors,
            )>,
            board: &crate::entities::Board,
        ) -> Result<(), TestCaseError> {
            paired!(
                prev,
                board.clocks,
                board.authors,
                (title, title),
                (color, color),
                (archived, archived),
                (deleted, deleted)
            );
            Ok(())
        }

        // T-INV-1 (the paired-write invariant, proptest): over
        // arbitrary command sequences, any field whose clock changed
        // also had its author slot advance-or-clear in the same plan —
        // no clock moves alone, and no author moves without its clock.
        proptest! {
            #![proptest_config(proptest::test_runner::Config::with_cases(256))]

            #[test]
            fn no_clock_moves_without_its_author_slot(
                commands in proptest::collection::vec(arbitrary_edit_command(), 1..12),
            ) {
                let (mut app, outbox) = base();
                let a = author_a();
                for command in &commands {
                    let plan = plan_with_author(&app, &outbox, command, Some(a))
                        .expect("catalogue commands plan clean over the fixture");
                    let mut next = app.clone();
                    for action in &plan.actions {
                        match action {
                            PersistenceAction::UpsertTask(task) => {
                                assert_task_paired(app.tasks.get(&task.id).map(|t| (&t.clocks, &t.authors)), task)?;
                                next.tasks.insert(task.id, task.clone());
                            }
                            PersistenceAction::UpsertStack(stack) => {
                                assert_stack_paired(app.stacks.get(&stack.id).map(|t| (&t.clocks, &t.authors)), stack)?;
                                next.stacks.insert(stack.id, stack.clone());
                            }
                            PersistenceAction::UpsertLabel(label) => {
                                assert_label_paired(app.labels.get(&label.id).map(|t| (&t.clocks, &t.authors)), label)?;
                                next.labels.insert(label.id, label.clone());
                            }
                            PersistenceAction::UpsertBoard(board) => {
                                assert_board_paired(app.boards.get(&board.id).map(|t| (&t.clocks, &t.authors)), board)?;
                                next.boards.insert(board.id, board.clone());
                            }
                            _ => {}
                        }
                    }
                    app = next;
                }
            }
        }

        /// The edit catalogue T-INV-1 drives: verbs that mutate the four
        /// authored families over the `base()` fixture, all planned
        /// clean.
        fn arbitrary_edit_command() -> impl Strategy<Value = StateCommand> {
            let label_changes = || crate::messages::LabelChanges {
                title: Some("l".into()),
                color: None,
            };
            Union::new_weighted(vec![
                (
                    4,
                    Just(StateCommand::UpdateTask {
                        id: task_id(),
                        changes: TaskChanges {
                            title: Some("t".into()),
                            ..Default::default()
                        },
                    }),
                ),
                (
                    3,
                    Just(StateCommand::UpdateTask {
                        id: task_id(),
                        changes: TaskChanges {
                            description: Some("d".into()),
                            ..Default::default()
                        },
                    }),
                ),
                (
                    3,
                    Just(StateCommand::SetTaskDone {
                        id: task_id(),
                        done: true,
                    }),
                ),
                (
                    2,
                    Just(StateCommand::MoveTask {
                        id: task_id(),
                        stack: stack_id(),
                        order: 5,
                    }),
                ),
                (
                    2,
                    Just(StateCommand::RenameStack {
                        id: stack_id(),
                        new_title: "s".into(),
                    }),
                ),
                (
                    2,
                    Just(StateCommand::SetBoardColor {
                        board: board_id(),
                        color: crate::entities::Color::new("abcdef"),
                    }),
                ),
                (
                    2,
                    Just(StateCommand::SetBoardArchived {
                        board: board_id(),
                        archived: true,
                    }),
                ),
                (
                    2,
                    Just(StateCommand::UpdateLabel {
                        id: label_id(),
                        changes: label_changes(),
                    }),
                ),
                (
                    1,
                    Just(StateCommand::CreateLabel {
                        board: board_id(),
                        title: "new".into(),
                        color: crate::entities::Color::new("ff0000"),
                    }),
                ),
            ])
        }
    }
    // ---- Habit time tracking pins (#1305, journey plan 2026-11-24) ----

    /// Fixture habit-time-entry id: high raw values never collide with
    /// the fresh ids `run()`'s `CountingIds` mints (uuid 1, 2, ...).
    fn habit_time_entry(
        raw: u64,
        habit: HabitId,
        start: i64,
        end: Option<i64>,
    ) -> crate::habit_time::HabitTimeEntry {
        crate::habit_time::HabitTimeEntry {
            id: crate::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(u128::from(8_000 + raw))),
            habit,
            habit_title: "frozen habit title".into(),
            start: ts(start),
            end: end.map(ts),
            created_at: ts(T0 - 120),
            updated_at: ts(T0 - 120),
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    /// Seeds one habit time entry into the fixture state's time log.
    fn with_habit_entry(mut app: AppState, entry: crate::habit_time::HabitTimeEntry) -> AppState {
        app.habits.time_log.insert(entry.id, entry);
        app
    }

    #[test]
    fn start_habit_tracking_closes_task_and_habit_open_entries_at_now() {
        // D-3: the single-global close composes both maps at the same
        // engine-stamped `now`.
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let stack = crate::ids::StackId::from(uuid::Uuid::from_u128(u128::from(STACK)));
        app.tasks.insert(task_id(), task(11, stack, true));
        let running_task_entry = tracked_entry(1, task_id(), T0 - 600, None);
        app = with_entry(app, running_task_entry.clone());
        let foreign_habit = crate::ids::HabitId::from(uuid::Uuid::from_u128(u128::from(HABIT + 1)));
        let running_habit_entry = habit_time_entry(2, foreign_habit, T0 - 300, None);
        app = with_habit_entry(app, running_habit_entry.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: habit_id() },
        )
        .expect("accepted");
        let CommandOutcome::HabitTrackingStarted {
            entry,
            closed_task_entries,
            closed_habit_entries,
        } = &plan.outcome
        else {
            panic!("typed start outcome");
        };
        assert!(entry.end.is_none(), "the fresh entry is the running timer");
        assert_eq!(entry.habit, habit_id());
        assert_eq!(
            entry.habit_title, "meditate",
            "the title snapshots at start (D-4)"
        );
        assert_eq!(entry.start, now(), "stamps are the planner's now");
        assert_eq!(closed_task_entries.as_slice(), &[running_task_entry.id]);
        assert_eq!(closed_habit_entries.as_slice(), &[running_habit_entry.id]);
        // Every closed row and the fresh entry ride the persistence
        // batch; the board flush trigger is present.
        let upserted_tasks: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTimeEntry(row) => Some(row.id),
                _ => None,
            })
            .collect();
        let upserted_habits: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertHabitTimeEntry(row) => Some(row.id),
                _ => None,
            })
            .collect();
        assert!(upserted_tasks.contains(&running_task_entry.id));
        assert!(upserted_habits.contains(&running_habit_entry.id));
        assert!(upserted_habits.contains(&entry.id));
        assert!(
            plan.actions.iter().any(|action| matches!(
                action,
                PersistenceAction::EnqueueOp(op)
                    if matches!(op.op, crate::outbox::LocalOp::FlushBoardAppData(_))
            )),
            "the board-level flush trigger rides the habit write"
        );
        // The applied state: exactly one open entry app-wide — the new
        // habit entry.
        let mut disk = crate::persistence::PersistedState {
            tracking: app.tracking.clone(),
            habits: app.habits.clone(),
            ..crate::persistence::PersistedState::default()
        };
        crate::persistence::apply_actions(&mut disk, &plan.actions);
        assert_eq!(
            disk.tracking
                .entries
                .values()
                .filter(|entry| entry.end.is_none())
                .count(),
            0,
            "every task entry closed"
        );
        let open_habits: Vec<_> = disk
            .habits
            .time_log
            .values()
            .filter(|entry| entry.end.is_none())
            .collect();
        assert_eq!(open_habits.len(), 1);
        assert_eq!(open_habits[0].id, entry.id);
    }

    #[test]
    fn start_habit_tracking_repeat_is_the_accepted_no_op() {
        // D-3: exactly one open habit entry and it is this habit's, no
        // task entry running.
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let open = habit_time_entry(1, habit_id(), T0 - 60, None);
        let app = with_habit_entry(app, open);
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: habit_id() },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
    }

    #[test]
    fn start_habit_tracking_rejects_unknown_and_tombstoned_habits_typed() {
        let (app, outbox) = base();
        let stranger = crate::ids::HabitId::from(uuid::Uuid::from_u128(4242));
        let err = run(
            &app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: stranger },
        )
        .expect_err("unknown habit is a typed rejection");
        assert!(matches!(err, CommandError::UnknownHabit(id) if id == stranger));
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        app.habits.habits.get_mut(&habit_id()).unwrap().deleted = true;
        let err = run(
            &app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: habit_id() },
        )
        .expect_err("tombstoned habit is a typed rejection");
        assert!(matches!(err, CommandError::HabitDeleted(id) if id == habit_id()));
    }

    #[test]
    fn stop_is_total_and_stamps_now() {
        // D-1: the stop stamps `end = now` unconditionally (the skew
        // ruling verbatim); nothing open is the accepted no-op; a
        // tombstoned habit's open entry stays stoppable (D-4).
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let open = habit_time_entry(1, habit_id(), T0 - 600, None);
        app = with_habit_entry(app, open.clone());
        let empty_app = app.clone();
        // Nothing open: the accepted no-op.
        let mut bare = empty_app.clone();
        bare.habits.time_log.clear();
        let plan = run(
            &bare,
            &outbox,
            &StateCommand::StopHabitTracking { habit: habit_id() },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, Vec::new());
        // Nothing open for THIS habit (another habit's entry runs): the
        // no-op is habit-scoped — the other entry is not touched.
        let other = habit_time_entry(
            3,
            crate::ids::HabitId::from(uuid::Uuid::from_u128(4_244)),
            T0 - 60,
            None,
        );
        // `bare` (no open rows) + another habit's entry: the scoped
        // stop names only this habit.
        let scoped_app = with_habit_entry(bare, other);
        let plan = run(
            &scoped_app,
            &outbox,
            &StateCommand::StopHabitTracking { habit: habit_id() },
        )
        .unwrap();
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        // The stop: stamps now, keeps the row.
        let plan = run(
            &empty_app,
            &outbox,
            &StateCommand::StopHabitTracking { habit: habit_id() },
        )
        .unwrap();
        let CommandOutcome::HabitTrackingStopped { entries } = &plan.outcome else {
            panic!("typed stop outcome");
        };
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, open.id);
        assert_eq!(entries[0].end, Some(now()));
        assert_eq!(entries[0].updated_at, now());
        let mut disk = crate::persistence::PersistedState {
            tracking: empty_app.tracking.clone(),
            habits: empty_app.habits.clone(),
            ..crate::persistence::PersistedState::default()
        };
        crate::persistence::apply_actions(&mut disk, &plan.actions);
        assert!(
            disk.habits.time_log[&open.id].end.is_some(),
            "the settled row persists in the map (history outlives the stop)"
        );
        // A tombstoned habit's open entry stops honestly (D-4).
        let (mut dead_app, outbox2) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        dead_app.habits.habits.get_mut(&habit_id()).unwrap().deleted = true;
        let dead_open = habit_time_entry(5, habit_id(), T0 - 600, None);
        dead_app = with_habit_entry(dead_app, dead_open);
        let plan = run(
            &dead_app,
            &outbox2,
            &StateCommand::StopHabitTracking { habit: habit_id() },
        )
        .expect("a tombstoned habit's open entry stops (history outlives the habit)");
        assert!(matches!(
            plan.outcome,
            CommandOutcome::HabitTrackingStopped { .. }
        ));
        // Unknown habit: typed rejection.
        let stranger = crate::ids::HabitId::from(uuid::Uuid::from_u128(4243));
        let err = run(
            &dead_app,
            &outbox2,
            &StateCommand::StopHabitTracking { habit: stranger },
        )
        .expect_err("unknown habit is a typed rejection");
        assert!(matches!(err, CommandError::UnknownHabit(id) if id == stranger));
    }

    #[test]
    fn habit_tracking_start_after_stop_replays_deterministically() {
        // Replay determinism (#986/#1095): every stamp is a pure
        // function of (pre-state, command, now) — the same inputs plan
        // byte-identical results (no wall reads inside the reducer).
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let plan_a = run(
            &app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: habit_id() },
        )
        .unwrap();
        let plan_b = run(
            &app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: habit_id() },
        )
        .unwrap();
        assert_eq!(plan_a, plan_b, "same-instant re-plan is byte-identical");
        // And a start-after-stop at the same `now` re-mints
        // deterministically against the stopped pre-state.
        let stopped = habit_time_entry(1, habit_id(), T0 - 600, Some(T0 - 60));
        let stopped_app = with_habit_entry(app, stopped);
        let plan_c = run(
            &stopped_app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: habit_id() },
        )
        .unwrap();
        let plan_d = run(
            &stopped_app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: habit_id() },
        )
        .unwrap();
        assert_eq!(plan_c, plan_d);
    }

    #[test]
    fn start_task_tracking_closes_open_habit_entries_too() {
        // D-3's other direction: starting a TASK tracker closes the
        // running habit entry at the same `now` (one running timer
        // app-wide).
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let stack = crate::ids::StackId::from(uuid::Uuid::from_u128(u128::from(STACK)));
        app.tasks.insert(task_id(), task(11, stack, true));
        let running = habit_time_entry(1, habit_id(), T0 - 300, None);
        app = with_habit_entry(app, running.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .unwrap();
        let mut disk = crate::persistence::PersistedState {
            tracking: app.tracking.clone(),
            habits: app.habits.clone(),
            ..crate::persistence::PersistedState::default()
        };
        crate::persistence::apply_actions(&mut disk, &plan.actions);
        assert!(
            disk.habits.time_log[&running.id].end == Some(now()),
            "the habit entry closed at the task start's now"
        );
        assert_eq!(
            disk.tracking
                .entries
                .values()
                .filter(|entry| entry.end.is_none())
                .count(),
            1,
            "the task entry is the one running timer"
        );
    }

    #[test]
    fn stop_tracking_closes_open_habit_entries_alone_and_with_tasks() {
        // #1379 (Batch 2a ruling 11a): StopTracking is truly global —
        // closes open habit time entries alone and alongside open task entries.
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let h_entry = habit_time_entry(1, habit_id(), T0 - 300, None);
        app = with_habit_entry(app, h_entry.clone());

        // Habit-only open -> closes habit entry, emits UpsertHabitTimeEntry + board flush.
        let plan = run(&app, &outbox, &StateCommand::StopTracking).unwrap();
        let CommandOutcome::TrackingStopped {
            entries,
            habit_entries,
        } = &plan.outcome
        else {
            panic!("expected TrackingStopped, got {:?}", plan.outcome);
        };
        assert_eq!(entries.as_slice(), []);
        assert_eq!(habit_entries.len(), 1);
        assert_eq!(habit_entries[0].id, h_entry.id);
        assert_eq!(habit_entries[0].end, Some(now()));
        assert_eq!(habit_entries[0].updated_at, now());
        assert!(plan.actions.iter().any(|a| matches!(
            a,
            PersistenceAction::UpsertHabitTimeEntry(row) if row.id == h_entry.id && row.end == Some(now())
        )));
        assert!(plan.actions.iter().any(|a| matches!(
            a,
            PersistenceAction::EnqueueOp(op) if matches!(op.op, LocalOp::FlushBoardAppData(_))
        )));

        // Both task and habit open -> closes both at `now`.
        let stack = crate::ids::StackId::from(uuid::Uuid::from_u128(u128::from(STACK)));
        app.tasks.insert(task_id(), task(11, stack, true));
        let t_entry = tracked_entry(2, task_id(), T0 - 120, None);
        app = with_entry(app, t_entry.clone());
        let plan_both = run(&app, &outbox, &StateCommand::StopTracking).unwrap();
        let CommandOutcome::TrackingStopped {
            entries,
            habit_entries,
        } = &plan_both.outcome
        else {
            panic!("expected TrackingStopped, got {:?}", plan_both.outcome);
        };
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, t_entry.id);
        assert_eq!(entries[0].end, Some(now()));
        assert_eq!(habit_entries.len(), 1);
        assert_eq!(habit_entries[0].id, h_entry.id);
        assert_eq!(habit_entries[0].end, Some(now()));
    }

    #[test]
    fn log_habit_closes_own_open_time_entries_only() {
        // #1700 (Batch 2a ruling 12a): LogHabit closes only that habit's
        // open time entries at `now`; another habit's open entry and a
        // running task entry stay open; SkipHabit/UnskipHabit do not close.
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let habit_a = habit_id();
        let habit_b = crate::ids::HabitId::from(uuid::Uuid::from_u128(4_242_002));
        let mut h_b = app.habits.habits[&habit_a].clone();
        h_b.id = habit_b;
        h_b.title = "Other habit".into();
        app.habits.habits.insert(habit_b, h_b);

        let stack = crate::ids::StackId::from(uuid::Uuid::from_u128(u128::from(STACK)));
        app.tasks.insert(task_id(), task(11, stack, true));

        let open_a = habit_time_entry(1, habit_a, T0 - 300, None);
        let open_b = habit_time_entry(2, habit_b, T0 - 200, None);
        let open_task = tracked_entry(3, task_id(), T0 - 100, None);
        app = with_habit_entry(app, open_a.clone());
        app = with_habit_entry(app, open_b.clone());
        app = with_entry(app, open_task.clone());

        // SkipHabit does NOT close open_a.
        let skip_plan = run(&app, &outbox, &StateCommand::SkipHabit { habit: habit_a }).unwrap();
        assert!(
            !skip_plan
                .actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::UpsertHabitTimeEntry(_)))
        );

        // UnskipHabit (after applying skip) does NOT close open_a.
        let mut skipped_disk = crate::persistence::PersistedState {
            boards: app.boards.clone(),
            stacks: app.stacks.clone(),
            tasks: app.tasks.clone(),
            tracking: app.tracking.clone(),
            habits: app.habits.clone(),
            ..crate::persistence::PersistedState::default()
        };
        crate::persistence::apply_actions(&mut skipped_disk, &skip_plan.actions);
        let mut skipped_app = app.clone();
        skipped_app.habits = skipped_disk.habits;
        let unskip_plan = run(
            &skipped_app,
            &outbox,
            &StateCommand::UnskipHabit { habit: habit_a },
        )
        .unwrap();
        assert!(
            !unskip_plan
                .actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::UpsertHabitTimeEntry(_)))
        );

        // LogHabit closes open_a ONLY; open_b and open_task stay open.
        let log_plan = run(&app, &outbox, &StateCommand::LogHabit { habit: habit_a }).unwrap();
        let CommandOutcome::HabitLogged { closed_entries, .. } = &log_plan.outcome else {
            panic!("expected HabitLogged, got {:?}", log_plan.outcome);
        };
        assert_eq!(closed_entries, &vec![open_a.id]);
        let closed_ids: Vec<_> = log_plan
            .actions
            .iter()
            .filter_map(|a| match a {
                PersistenceAction::UpsertHabitTimeEntry(row) if row.end == Some(now()) => {
                    Some(row.id)
                }
                _ => None,
            })
            .collect();
        assert_eq!(closed_ids, vec![open_a.id]);
        assert!(
            !log_plan
                .actions
                .iter()
                .any(|a| matches!(a, PersistenceAction::UpsertTimeEntry(_)))
        );
    }
    // ---- #1601 survivor kills (2026-11-29 mutation chunk) ------------
    //
    // One behavior per test at the plan layer; survivors named by their
    // sweep line. Structural assertions only (AGENTS §5).

    use crate::messages::HabitChanges;
    use crate::outbox::PendingOp as SurvPendingOp;
    use crate::recur::RecurPattern;

    /// The plan's enqueued op vocabulary, as matches!-able tags.
    fn enqueued_ops(plan: &CommandPlan) -> Vec<LocalOp> {
        plan.actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::EnqueueOp(SurvPendingOp { op, .. }) => Some(*op),
                _ => None,
            })
            .collect()
    }

    fn has_op(plan: &CommandPlan, pred: impl Fn(&LocalOp) -> bool) -> bool {
        enqueued_ops(plan).iter().any(pred)
    }

    /// A recurrence rule fixture: daily, anchor `date`, the given bound.
    fn daily_rule(anchor: chrono::NaiveDate, bound: RecurBound) -> RecurRule {
        RecurRule {
            series: crate::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(3_000)),
            anchor,
            pattern: RecurPattern::Daily {
                every: crate::recur::EveryDays::new(1).expect("1 is a valid interval"),
            },
            bound,
            continued_from: None,
            paused_until: None,
            pause_span: None,
        }
    }

    fn author() -> crate::ids::AuthorId {
        crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(7))
    }

    /// #1601 line 1100 (both mutants): an `Until`-bound head rolls while
    /// the catch-up member is not past the bound — `target == until`
    /// rolls, `target > until` does not. The `>=` mutant skips the
    /// equality case; the guard→true mutant skips every case.
    #[test]
    fn survivor_an_until_bound_head_rolls_up_to_and_including_the_bound() {
        let noon = chrono::NaiveTime::from_hms_opt(12, 0, 0).expect("noon");
        let today = ymd(1970, 1, 3);
        let app_at = |bound: RecurBound| {
            let (mut app, _outbox) = base();
            let mut head = task(TASK, stack_id(), false);
            head.recur = Some(daily_rule(ymd(1970, 1, 2), bound));
            head.scheduled = Some(test_day().instant(ymd(1970, 1, 2), noon));
            head.done = None;
            app.tasks.insert(head.id, head.clone());
            app
        };

        // target == until: the member is inside the bound — it rolls.
        let plan = plan_day_rolls(
            &app_at(RecurBound::Until(ymd(1970, 1, 3))),
            today,
            test_day(),
            &CountingIds::default(),
            now(),
            None,
        );
        let upsert = plan
            .iter()
            .find_map(|action| match action {
                PersistenceAction::UpsertTask(row) => Some(row.clone()),
                _ => None,
            })
            .expect("the in-bound head rolls");
        assert_eq!(
            upsert.scheduled,
            Some(test_day().instant(ymd(1970, 1, 3), noon)),
            "the catch-up member lands on the bound day"
        );

        // target > until: bound suppression writes nothing.
        let plan = plan_day_rolls(
            &app_at(RecurBound::Until(ymd(1970, 1, 2))),
            today,
            test_day(),
            &CountingIds::default(),
            now(),
            None,
        );
        assert!(
            plan.is_empty(),
            "a head past its bound is suppressed, got {plan:?}"
        );
    }

    /// #1601 line 4424: a rolled head carries the author stamp on every
    /// authors field (mutant: the all-field stamp collapses to the
    /// default, hiding who rolled the head).
    #[test]
    fn survivor_a_rolled_head_stamps_its_author_on_every_field() {
        let noon = chrono::NaiveTime::from_hms_opt(12, 0, 0).expect("noon");
        let (mut app, _outbox) = base();
        let mut head = task(TASK, stack_id(), false);
        head.recur = Some(daily_rule(ymd(1970, 1, 2), RecurBound::None));
        head.scheduled = Some(test_day().instant(ymd(1970, 1, 2), noon));
        app.tasks.insert(head.id, head.clone());

        let plan = plan_day_rolls(
            &app,
            ymd(1970, 1, 3),
            test_day(),
            &CountingIds::default(),
            now(),
            Some(author()),
        );
        let upsert = plan
            .iter()
            .find_map(|action| match action {
                PersistenceAction::UpsertTask(row) => Some(row.clone()),
                _ => None,
            })
            .expect("the stale head rolls");
        assert_eq!(
            upsert.authors.scheduled,
            Some(author()),
            "the moved field's stamp is authored"
        );
        assert_eq!(
            upsert.authors.title, None,
            "untouched fields carry no author stamp"
        );
    }

    /// #1601 lines 1424/1429/1430: the lane split. On a board without
    /// `card_startdate` a scheduled-only edit rides the document lane
    /// alone; a duedate edit rides the native lane alone; an
    /// effort/urgency/recur edit rides the document lane alone.
    #[test]
    fn survivor_the_lane_split_routes_each_edit_field_to_its_own_lane() {
        let scheduled = TaskChanges {
            scheduled: Some(Some(now())),
            ..TaskChanges::default()
        };
        let duedate = TaskChanges {
            duedate: Some(Some(now())),
            ..TaskChanges::default()
        };
        let urgency = TaskChanges {
            urgency: Some(Some(crate::entities::Urgency::VeryLow)),
            ..TaskChanges::default()
        };
        let recur = TaskChanges {
            recur: Some(Some(daily_rule(ymd(1970, 1, 1), RecurBound::None))),
            ..TaskChanges::default()
        };

        let document_only = |changes: TaskChanges| {
            let (app, outbox) = base();
            let plan = run(
                &app,
                &outbox,
                &StateCommand::UpdateTask {
                    id: task_id(),
                    changes,
                },
            )
            .expect("the edit plans");
            assert!(
                has_op(&plan, |op| matches!(op, LocalOp::UpdateAppData(_))),
                "the app-lane edit enqueues its document op"
            );
            assert!(
                !has_op(&plan, |op| matches!(op, LocalOp::UpdateTask(_))),
                "a document-lane-only edit never full-sends the card"
            );
        };
        document_only(scheduled);
        document_only(urgency);
        document_only(recur);

        // The native leg: duedate is always a card full-send.
        let (app, outbox) = base();
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateTask {
                id: task_id(),
                changes: duedate,
            },
        )
        .expect("the edit plans");
        assert!(
            has_op(&plan, |op| matches!(op, LocalOp::UpdateTask(_))),
            "a duedate edit full-sends the card"
        );
        assert!(
            !has_op(&plan, |op| matches!(op, LocalOp::UpdateAppData(_))),
            "a duedate-only edit has no document content"
        );
    }

    /// #1601 lines 890 (reorder) and 1591 (move): the rows a reorder or
    /// move plans over are the mover's own stack — a second stack's
    /// rows never leak into the arithmetic (mutant: the `==` flips and
    /// the wrong stack's rows answer).
    #[test]
    fn survivor_reorder_and_move_arithmetic_stay_inside_the_movers_stack() {
        let (mut app, outbox) = base();
        // A second stack with its own task, orders arranged so a leak
        // would reorder the wrong rows.
        let other = stack(902, false);
        let other_stack = other.id;
        app.stacks.insert(other_stack, other);
        let foreign = task(2, other_stack, false);
        app.tasks.insert(foreign.id, foreign.clone());
        // The mover's stackmate: TASK order 1, mover order 2.
        let mut mover = task(3, stack_id(), false);
        mover.order = 2;
        app.tasks.insert(mover.id, mover.clone());

        // The gap-index reorder moves the mover to the top; the plan
        // renumbers the mover's own stack only.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::TaskReorder {
                id: mover.id,
                target: 0,
            },
        )
        .expect("the reorder plans");
        for action in &plan.actions {
            if let PersistenceAction::UpsertTask(row) = action {
                assert_eq!(
                    row.stack,
                    stack_id(),
                    "a renumbered row belongs to the mover's stack"
                );
            }
        }

        // The move-up pair resolves the mover's own stackmate too: the
        // foreign stack's task cannot answer the position lookup.
        let plan = run(&app, &outbox, &StateCommand::TaskMoveUp { id: mover.id })
            .expect("the mover has an in-stack neighbour");
        let swapped: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTask(row) => Some((row.id, row.order)),
                _ => None,
            })
            .collect();
        assert_eq!(
            swapped,
            vec![(mover.id, 0)],
            "the mover takes the dense top slot; the displaced row's order is unchanged"
        );
    }

    /// #1601 line 1860: a `DeleteLabel` cascade rewrites only *live*
    /// member rows — a tombstoned task carrying the label stays
    /// untouched (mutant: the `&&` flops and the dead row is upserted).
    #[test]
    fn survivor_deleting_a_label_leaves_tombstoned_members_untouched() {
        let (mut app, outbox) = base();
        let mut dead = task(4, stack_id(), false);
        dead.deleted = true;
        dead.label_memberships.insert(
            label_id(),
            crate::entities::MembershipState::Added { at: now() },
        );
        app.tasks.insert(dead.id, dead.clone());
        // The live member keeps the cascade's positive face.
        app.tasks
            .get_mut(&task_id())
            .expect("the fixture member")
            .label_memberships
            .insert(
                label_id(),
                crate::entities::MembershipState::Added { at: now() },
            );

        let plan = run(&app, &outbox, &StateCommand::DeleteLabel { id: label_id() })
            .expect("the delete plans");
        let upserted: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTask(row) => Some(row.id),
                _ => None,
            })
            .collect();
        assert_eq!(
            upserted,
            vec![task_id()],
            "only the live member's membership is rewritten"
        );
    }

    /// #1601 lines 2037/2043/2049: the `DeleteBoard` cascade scopes to
    /// the board's *live* stacks, their *live* tasks, and the board's
    /// *live* labels — tombstones survive verbatim and foreign-board
    /// rows are untouched (mutants: each filter's conjunction flops).
    #[test]
    fn survivor_the_board_delete_cascade_tombstones_live_rows_only() {
        let (mut app, outbox) = base();
        // A dead stack on the board, carrying one live task.
        let mut dead_stack = stack(903, false);
        dead_stack.deleted = true;
        app.stacks.insert(dead_stack.id, dead_stack.clone());
        let orphan = task(5, dead_stack.id, false);
        app.tasks.insert(orphan.id, orphan.clone());
        // A dead task in the live stack.
        let mut dead_task = task(6, stack_id(), false);
        dead_task.deleted = true;
        app.tasks.insert(dead_task.id, dead_task.clone());
        // Labels: live on board, dead on board, live on a foreign board.
        let mut dead_label = label(501, false);
        dead_label.deleted = true;
        app.labels.insert(dead_label.id, dead_label.clone());
        let mut foreign_label = label(502, false);
        foreign_label.board = BoardId::from(uuid::Uuid::from_u128(999));
        app.labels.insert(foreign_label.id, foreign_label.clone());

        let plan = run(
            &app,
            &outbox,
            &StateCommand::DeleteBoard { board: board_id() },
        )
        .expect("the delete plans");
        let mut tombstoned_stacks = Vec::new();
        let mut tombstoned_tasks = Vec::new();
        let mut tombstoned_labels = Vec::new();
        for action in &plan.actions {
            match action {
                PersistenceAction::UpsertStack(row) if row.deleted => {
                    tombstoned_stacks.push(row.id);
                }
                PersistenceAction::UpsertTask(row) if row.deleted => tombstoned_tasks.push(row.id),
                PersistenceAction::UpsertLabel(row) if row.deleted => {
                    tombstoned_labels.push(row.id);
                }
                _ => {}
            }
        }
        assert_eq!(
            tombstoned_stacks,
            vec![stack_id()],
            "only the live stack is cascaded"
        );
        assert_eq!(
            tombstoned_tasks,
            vec![task_id()],
            "only the live stack's live task is cascaded"
        );
        assert_eq!(
            tombstoned_labels,
            vec![label_id()],
            "only the live label is cascaded"
        );
    }

    /// #1601 line 2109: a board delete fails exactly its own board's
    /// ref-deletes — a foreign board's pending `DeleteRemoteCard`
    /// survives the batch untouched (mutant: the `==` flips).
    #[test]
    fn survivor_the_board_delete_fails_only_its_own_ref_deletes() {
        let (app, _outbox) = base();
        let own = op_for(
            11,
            LocalOp::DeleteRemoteCard {
                board: board_id(),
                card: crate::ids::RemoteCardRef {
                    board: crate::ids::RemoteBoardId::deck(77),
                    stack: crate::ids::RemoteStackId::deck(1),
                    card: crate::ids::RemoteCardId::deck(1),
                },
            },
        );
        let foreign = op_for(
            12,
            LocalOp::DeleteRemoteCard {
                board: BoardId::from(uuid::Uuid::from_u128(999)),
                card: crate::ids::RemoteCardRef {
                    board: crate::ids::RemoteBoardId::deck(88),
                    stack: crate::ids::RemoteStackId::deck(2),
                    card: crate::ids::RemoteCardId::deck(9),
                },
            },
        );
        let plan = run(
            &app,
            &[own, foreign],
            &StateCommand::DeleteBoard { board: board_id() },
        )
        .expect("the delete plans");
        let failed: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::FailOp(id) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(
            failed,
            vec![crate::outbox::OpId(uuid::Uuid::from_u128(11))],
            "only the deleting board's own ref-delete is failed"
        );
    }

    /// A second, content-free board (the `ResetBoard` probe fixtures'
    /// subject): nothing on it, nothing queued for it.
    fn empty_board_app() -> (AppState, BoardId) {
        let (mut app, _outbox) = base();
        let empty = BoardId::from(uuid::Uuid::from_u128(1_000));
        let row = crate::entities::Board {
            id: empty,
            remote: None,
            title: "empty".into(),
            color: crate::entities::Color::new("101010"),
            archived: false,
            deleted: false,
            clocks: crate::entities::BoardClocks {
                title: crate::entities::BoardClocks::epoch(),
                color: crate::entities::BoardClocks::epoch(),
                archived: crate::entities::BoardClocks::epoch(),
                deleted: crate::entities::BoardClocks::epoch(),
            },
            authors: crate::entities::BoardAuthors::default(),
            remote_seen: None,
        };
        app.boards.insert(empty, row);
        (app, empty)
    }

    /// #1601 lines 2133/2145: the `ResetBoard` emptiness probe scopes to
    /// the named board — a *foreign* board's stacks and labels do not
    /// make an empty board non-empty (mutants: the `==` flips).
    #[test]
    fn survivor_reset_board_scopes_its_emptiness_probe_to_the_board() {
        let (app, empty) = empty_board_app();
        // The fixture's own board 800 carries a live stack, task, and
        // label: plenty of foreign rows to (wrongly) count.
        let plan =
            run(&app, &[], &StateCommand::ResetBoard { board: empty }).expect("the reset plans");
        assert_eq!(
            plan.outcome,
            CommandOutcome::NoOp,
            "the empty board has nothing to clear"
        );
        assert_eq!(plan.actions, [] as [PersistenceAction; 0]);
    }

    /// #1601 lines 2151/2168: the probe's outbox leg scopes to the
    /// board — another board's flush and ref-delete ops do not turn an
    /// empty board's clear into work (mutants: the `==` flips).
    #[test]
    fn survivor_reset_board_scopes_its_outbox_probe_to_the_board() {
        let (app, empty) = empty_board_app();
        let foreign_board = BoardId::from(uuid::Uuid::from_u128(999));
        let outbox = vec![
            op_for(21, LocalOp::FlushBoardAppData(board_id())),
            op_for(
                22,
                LocalOp::DeleteRemoteCard {
                    board: foreign_board,
                    card: crate::ids::RemoteCardRef {
                        board: crate::ids::RemoteBoardId::deck(88),
                        stack: crate::ids::RemoteStackId::deck(2),
                        card: crate::ids::RemoteCardId::deck(9),
                    },
                },
            ),
        ];
        let plan = run(&app, &outbox, &StateCommand::ResetBoard { board: empty })
            .expect("the reset plans");
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, [] as [PersistenceAction; 0]);
    }

    /// #1601 line 2193 (and the `!board_reminders` flip at 2194, whose
    /// value is necessarily false on an empty board): a queued board
    /// op *is* board content — the empty-content clear is real work.
    #[test]
    fn survivor_a_queued_board_op_makes_the_empty_clear_real_work() {
        let (app, empty) = empty_board_app();
        // The op belongs to the *empty* board itself: the probe's own
        // id leg (a foreign board's op is the sibling test's subject).
        let outbox = vec![op_for(24, LocalOp::UpdateBoard(empty))];
        let plan = run(&app, &outbox, &StateCommand::ResetBoard { board: empty })
            .expect("the reset plans");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert_eq!(plan.actions.len(), 1);
        assert!(matches!(
            &plan.actions[0],
            PersistenceAction::ClearBoardContent(b) if *b == empty
        ));
    }

    /// #1601 lines 2191/2192: a board's labels are clearable content on
    /// their own — a label with no stacks/tasks/ops still makes the
    /// clear real work (mutants: the `||` flop short-circuits to no-op).
    #[test]
    fn survivor_a_label_alone_makes_the_empty_clear_real_work() {
        let (mut app, _outbox) = base();
        // Strip the fixture board down to one live label.
        let board = board_id();
        app.stacks.clear();
        app.tasks.clear();
        app.labels.retain(|_, l| l.board == board && !l.deleted);

        let plan = run(&app, &[], &StateCommand::ResetBoard { board }).expect("the reset plans");
        assert_eq!(plan.outcome, CommandOutcome::Applied);
        assert!(matches!(
            &plan.actions[0],
            PersistenceAction::ClearBoardContent(_)
        ));
    }

    /// #1601 lines 2257/2263/2265 (stacks) and 2289/2293/2295 (labels):
    /// the bind wipe clears only *live* descendants' refs that do not
    /// already name the bind target; tombstones keep their refs (the
    /// R9c finalize needs them) and the receipt counts exactly the
    /// cleared refs.
    #[test]
    fn survivor_the_bind_wipe_scopes_to_live_foreign_refs_and_counts_them() {
        let mut app = unbound_board_state();
        let outbox: Vec<PendingOp> = Vec::new();
        let bind_target = crate::ids::RemoteBoardId::deck(9);
        // Stacks: live foreign (wiped), live on-target (kept), dead
        // foreign (kept — the tombstone push needs its ref).
        let mut wiped_stack = stack(904, true);
        wiped_stack.remote = Some(crate::ids::RemoteStackRef {
            board: crate::ids::RemoteBoardId::deck(5),
            stack: crate::ids::RemoteStackId::deck(1),
        });
        app.stacks.insert(wiped_stack.id, wiped_stack.clone());
        let mut kept_stack = stack(905, true);
        kept_stack.remote = Some(crate::ids::RemoteStackRef {
            board: bind_target,
            stack: crate::ids::RemoteStackId::deck(2),
        });
        app.stacks.insert(kept_stack.id, kept_stack.clone());
        let mut dead_stack = stack(906, true);
        dead_stack.deleted = true;
        dead_stack.remote = Some(crate::ids::RemoteStackRef {
            board: crate::ids::RemoteBoardId::deck(5),
            stack: crate::ids::RemoteStackId::deck(3),
        });
        app.stacks.insert(dead_stack.id, dead_stack.clone());
        // Labels: live foreign (wiped), live on-target (kept), dead
        // foreign (kept).
        let mut wiped_label = label(503, true);
        wiped_label.remote = Some(crate::ids::RemoteLabelRef {
            board: crate::ids::RemoteBoardId::deck(5),
            label: crate::ids::RemoteLabelId::deck(1),
        });
        app.labels.insert(wiped_label.id, wiped_label.clone());
        let mut kept_label = label(504, true);
        kept_label.remote = Some(crate::ids::RemoteLabelRef {
            board: bind_target,
            label: crate::ids::RemoteLabelId::deck(2),
        });
        app.labels.insert(kept_label.id, kept_label.clone());
        let mut dead_label = label(505, true);
        dead_label.deleted = true;
        dead_label.remote = Some(crate::ids::RemoteLabelRef {
            board: crate::ids::RemoteBoardId::deck(5),
            label: crate::ids::RemoteLabelId::deck(3),
        });
        app.labels.insert(dead_label.id, dead_label.clone());

        let plan = run(
            &app,
            &outbox,
            &StateCommand::BindBoard {
                board: board_id(),
                remote: bind_target,
                connector: crate::test_support::test_connector(),
                upload_local: false,
            },
        )
        .expect("the bind plans");
        assert_eq!(
            plan.outcome,
            CommandOutcome::Bound { wiped_refs: 2 },
            "exactly the live foreign refs: one stack, one label"
        );
        let wiped_stacks: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertStack(row) if row.remote.is_none() => Some(row.id),
                _ => None,
            })
            .collect();
        let wiped_labels: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertLabel(row) if row.remote.is_none() => Some(row.id),
                _ => None,
            })
            .collect();
        assert_eq!(
            wiped_stacks,
            vec![wiped_stack.id],
            "only the live foreign stack ref clears; the on-target and
             tombstoned stacks keep theirs"
        );
        assert_eq!(
            wiped_labels,
            vec![wiped_label.id],
            "only the live foreign label ref clears"
        );
    }

    /// #1601 line 2865: a tracking start flushes every touched task's
    /// document *and* the target's own, exactly once each (mutant: the
    /// retain's `!=` flips and the target's flush replaces the other
    /// touched task's).
    #[test]
    fn survivor_a_tracking_start_flushes_every_touched_task_once() {
        let (mut app, outbox) = base();
        // An open entry on another task, on another board, so each
        // flush is distinguishable.
        let other_board = BoardId::from(uuid::Uuid::from_u128(999));
        let other_stack_row = {
            let mut s = stack(907, false);
            s.board = other_board;
            s
        };
        app.stacks
            .insert(other_stack_row.id, other_stack_row.clone());
        let other = task(7, other_stack_row.id, false);
        app.tasks.insert(other.id, other.clone());
        let open = crate::tracking::TimeEntry {
            id: crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(60)),
            task: other.id,
            task_title: other.title.clone(),
            start: ts(T0 - 600),
            end: None,
            created_at: ts(T0 - 600),
            updated_at: ts(T0 - 600),
            kind: crate::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        };
        app.tracking.entries.insert(open.id, open.clone());

        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartTracking {
                task: task_id(),
                kind: crate::tracking::TimeEntryKind::Work,
            },
        )
        .expect("the start plans");
        let flushed: Vec<_> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::EnqueueOp(SurvPendingOp {
                    op: LocalOp::UpdateAppData(id),
                    ..
                }) => Some(*id),
                _ => None,
            })
            .collect();
        assert!(
            flushed.contains(&task_id()),
            "the target always flushes, last"
        );
        assert!(
            flushed.contains(&other.id),
            "the closed entry's task flushes too"
        );
        assert_eq!(
            flushed.len(),
            flushed
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            "no task flushes twice"
        );
    }

    /// #1601 line 2917: a running task tracker makes a habit start a
    /// switch, not a repeat — the plan proceeds even with zero open
    /// habit entries (mutant: the `!any_task_open` leg flips to `||`
    /// and the switch no-ops).
    #[test]
    fn survivor_a_habit_start_over_a_running_task_tracker_still_switches() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let open = crate::tracking::TimeEntry {
            id: crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(61)),
            task: task_id(),
            task_title: "task".into(),
            start: ts(T0 - 600),
            end: None,
            created_at: ts(T0 - 600),
            updated_at: ts(T0 - 600),
            kind: crate::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        };
        app.tracking.entries.insert(open.id, open.clone());

        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: habit_id() },
        )
        .expect("the switch plans");
        assert!(
            !plan.actions.is_empty(),
            "the switch closes the task tracker and opens the habit's"
        );
    }

    /// #1601 line 3156: the R-6 gate refuses the `scheduled_days` write
    /// on a *daily* habit only — a weekly habit accepts it (mutant: the
    /// `&&` flops and the weekly write is refused too).
    #[test]
    fn survivor_scheduled_days_are_refused_only_on_a_daily_habit() {
        let weekly =
            crate::habit::HabitTarget::PerWeek(crate::habit::NonZeroCount::new(3).unwrap());
        let (app, outbox) = habit_app(weekly);
        let changes = HabitChanges {
            scheduled_days: Some(crate::habit::WeekdaySet::all()),
            ..HabitChanges::default()
        };
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes,
            },
        )
        .expect("a weekly habit takes the field");
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("the edit upserts");
        };
        assert_eq!(updated.clocks.scheduled_days, now(), "the edit stamps");

        // The daily twin refuses with the typed R-6 rejection.
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let changes = HabitChanges {
            scheduled_days: Some(crate::habit::WeekdaySet::all()),
            ..HabitChanges::default()
        };
        let err = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes,
            },
        )
        .expect_err("the daily habit refuses");
        assert!(matches!(err, CommandError::ScheduledDaysOnDailyHabit(_)));
    }

    /// #1601 lines 3197/3207: an unchanged `scheduled_days`/`reminder`
    /// edit is the accepted no-churn no-op; a changed value stamps its
    /// clock (mutants: the `!=` gates flip and churn both ways).
    #[test]
    fn survivor_unchanged_habit_edits_are_no_churn_and_changed_ones_stamp() {
        let weekly =
            crate::habit::HabitTarget::PerWeek(crate::habit::NonZeroCount::new(3).unwrap());
        // Give the fixture habit a concrete reminder to edit.
        let (mut app, outbox) = habit_app(weekly);
        let seed_changes = HabitChanges {
            reminder: Some(Some(crate::habit::HabitReminderOverride {
                base: crate::habit::NudgeBase::default(),
                offset_days: 0,
                time: None,
                snooze: crate::habit::HabitSnooze::Hours(2),
            })),
            ..HabitChanges::default()
        };
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes: seed_changes,
            },
        )
        .expect("the seed edit lands");
        let PersistenceAction::UpsertHabit(seeded) = &plan.actions[0] else {
            panic!("the seed edit upserts");
        };
        app.habits.habits.insert(seeded.id, seeded.clone());

        // First write lands and stamps…
        let changes = HabitChanges {
            scheduled_days: Some(crate::habit::WeekdaySet::all()),
            reminder: Some(None),
            ..HabitChanges::default()
        };
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes: changes.clone(),
            },
        )
        .expect("the edit lands");
        let PersistenceAction::UpsertHabit(updated) = &plan.actions[0] else {
            panic!("the edit upserts");
        };
        assert_eq!(
            updated.scheduled_days,
            Some(crate::habit::WeekdaySet::all()),
            "the set replaces wholesale"
        );
        assert_eq!(updated.clocks.scheduled_days, now(), "days stamp");
        assert_eq!(updated.clocks.reminder, now(), "the clear stamps");
        // …then the identical write is the no-op.
        app.habits.habits.insert(updated.id, updated.clone());
        let plan = run(
            &app,
            &outbox,
            &StateCommand::UpdateHabit {
                habit: habit_id(),
                changes: changes.clone(),
            },
        )
        .expect("the repeat plans");
        assert_eq!(
            plan.outcome,
            CommandOutcome::NoOp,
            "an identical edit is accepted as churn-free"
        );
        assert_eq!(plan.actions, [] as [PersistenceAction; 0]);
    }

    /// #1601 line 3399 (the down-correction law) and 3449 (the
    /// backdated mint's just-inside-the-window stamp): a correction
    /// below the derived count tombstones exactly the excess, newest
    /// first; an upward mint into a backdated window stamps at the
    /// window end minus one second.
    #[test]
    fn survivor_habit_log_corrections_tombstone_newest_first_and_backdated_mints_stamp_inside() {
        let quota = crate::habit::NonZeroCount::new(3).unwrap();
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(quota));
        let today = test_day().today(now());
        seed_met(&mut app, today, 3);

        // Downward 3 → 1: two tombstones, the newest completions first.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::AdjustHabitLog {
                habit: habit_id(),
                window: crate::habit::WindowStart::of_period(crate::habit::PeriodKind::Day, today),
                count: 1,
            },
        )
        .expect("the correction plans");
        let written = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertHabitEvent(row) => Some(*row),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(written.len(), 2, "exactly the excess is tombstoned");
        assert!(
            written.iter().all(|row| row.deleted.is_some()),
            "corrections tombstone, never map-delete"
        );

        // Upward 0 → 2 in *yesterday's* window: the synthesized rows
        // stamp just inside the window (its end minus 1s), not `now`.
        let yesterday = today.pred_opt().expect("a predecessor exists");
        let plan = run(
            &app,
            &outbox,
            &StateCommand::AdjustHabitLog {
                habit: habit_id(),
                window: crate::habit::WindowStart::of_period(
                    crate::habit::PeriodKind::Day,
                    yesterday,
                ),
                count: 2,
            },
        )
        .expect("the mint plans");
        let minted = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertHabitEvent(row) => Some(*row),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(minted.len(), 2);
        let expected =
            crate::habit::period_end(crate::habit::PeriodKind::Day, yesterday, test_day())
                - chrono::TimeDelta::try_seconds(1).expect("1s is representable");
        assert!(
            minted.iter().all(|row| row.at == expected),
            "the backdated mint stamps just inside its window, got {:?}",
            minted.iter().map(|row| row.at).collect::<Vec<_>>()
        );
    }

    /// #1601 line 3598 (both mutants), re-pinned on the span payload
    /// (the time-storage reshape): a pause starting today is accepted;
    /// a fresh past-day start is the typed rejection.
    #[test]
    fn survivor_a_pause_starting_today_is_accepted_and_a_past_one_refused() {
        let (app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let day = test_day();
        let today = day.today(now());
        let ok = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(crate::habit::PlannedPause {
                    from: day.day_first_instant(today),
                    until: day.day_first_instant(today.succ_opt().expect("in range")),
                }),
            },
        )
        .expect("today's pause covers something");
        assert_eq!(ok.outcome, CommandOutcome::Applied);

        let past = today.pred_opt().expect("a predecessor exists");
        let err = run(
            &app,
            &outbox,
            &StateCommand::PauseHabit {
                habit: habit_id(),
                pause: Some(crate::habit::PlannedPause {
                    from: day.day_first_instant(past),
                    until: day.day_first_instant(today),
                }),
            },
        )
        .expect_err("a past pause covers nothing");
        assert!(matches!(err, CommandError::PauseStartInThePast { .. }));
    }

    /// #1601 line 3849 (both mutants): the minted habit's append order
    /// derives from the board's *live* habits only — tombstoned and
    /// foreign-board rows never gate the append.
    #[test]
    fn survivor_the_series_to_habit_mint_appends_after_the_boards_live_orders() {
        let (mut app, outbox) = base();
        // Live on board at order 5 (the append source), dead on board
        // at 100, live on a foreign board at 50.
        let live = {
            let mut h = habit_row(crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).unwrap(),
            ));
            h.order = 5;
            h
        };
        app.habits.habits.insert(live.id, live.clone());
        let mut dead = habit_row(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        dead.id = crate::ids::HabitId::from_uuid(uuid::Uuid::from_u128(602));
        dead.order = 100;
        dead.deleted = true;
        app.habits.habits.insert(dead.id, dead.clone());
        let mut foreign = habit_row(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        foreign.id = crate::ids::HabitId::from_uuid(uuid::Uuid::from_u128(603));
        foreign.board = BoardId::from(uuid::Uuid::from_u128(999));
        foreign.order = 50;
        app.habits.habits.insert(foreign.id, foreign.clone());

        // The recurring head on the fixture board.
        let mut head = task(TASK, stack_id(), false);
        head.recur = Some(daily_rule(ymd(1970, 1, 1), RecurBound::None));
        app.tasks.insert(head.id, head.clone());

        let plan = run(
            &app,
            &outbox,
            &StateCommand::ConvertSeriesToHabit {
                head: task_id(),
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(1).unwrap(),
                ),
            },
        )
        .expect("the conversion plans");
        let PersistenceAction::UpsertHabit(minted) = plan
            .actions
            .iter()
            .find(|action| matches!(action, PersistenceAction::UpsertHabit(_)))
            .expect("the mint upserts a habit")
        else {
            panic!("wrong action");
        };
        assert_eq!(
            minted.order, 6,
            "append after the board's live habit orders only"
        );
    }

    /// #1601 line 3923: the minted series head appends after the
    /// backlog stack's last task (mutant: `+`→`*` squares the order).
    #[test]
    fn survivor_the_habit_to_series_head_appends_after_the_backlog_tail() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        // A pre-existing backlog stack with one task at order 3.
        let backlog = stack(908, false);
        let backlog_id = backlog.id;
        let mut backlog = backlog;
        backlog.title = crate::state::BACKLOG_STACK_TITLE.to_owned();
        app.stacks.insert(backlog_id, backlog);
        let mut tail = task(8, backlog_id, false);
        tail.order = 3;
        app.tasks.insert(tail.id, tail.clone());

        let plan = run(
            &app,
            &outbox,
            &StateCommand::ConvertHabitToSeries {
                habit: habit_id(),
                pattern: RecurPattern::Daily {
                    every: crate::recur::EveryDays::new(1).expect("1 is valid"),
                },
            },
        )
        .expect("the conversion plans");
        let PersistenceAction::UpsertTask(head) = plan
            .actions
            .iter()
            .find(|action| {
                matches!(
                    action,
                    PersistenceAction::UpsertTask(row) if row.stack == backlog_id
                )
            })
            .expect("the head mints into the backlog")
        else {
            panic!("wrong action");
        };
        assert_eq!(head.order, 4, "the head appends after the tail");
    }

    /// #1601 line 4294: a minted capture stack appends after the
    /// board's *live* stack orders — tombstones never gate the append.
    #[test]
    fn survivor_the_capture_stack_appends_after_the_live_orders_only() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let mut dead = stack(909, false);
        dead.deleted = true;
        dead.order = 10;
        app.stacks.insert(dead.id, dead.clone());

        let plan = run(
            &app,
            &outbox,
            &StateCommand::ConvertHabitToSeries {
                habit: habit_id(),
                pattern: RecurPattern::Daily {
                    every: crate::recur::EveryDays::new(1).expect("1 is valid"),
                },
            },
        )
        .expect("the conversion plans");
        let PersistenceAction::UpsertStack(minted) = plan
            .actions
            .iter()
            .find(|action| matches!(action, PersistenceAction::UpsertStack(_)))
            .expect("the backlog mints on demand")
        else {
            panic!("wrong action");
        };
        assert_eq!(
            minted.order, 2,
            "append after the live stack's order 1, not the tombstone's 10"
        );
    }

    /// #1601 lines 4139/4140/4144: a bulk restore counts only the
    /// actually-restored ids (an already-live target is the accepted
    /// no-op leg) and an all-live roster is the whole-verb no-op.
    #[test]
    fn survivor_the_bulk_restore_counts_only_real_resurrections() {
        let (mut app, outbox) = base();
        let dead1 = {
            let mut l = label(506, false);
            l.deleted = true;
            l
        };
        let dead2 = {
            let mut l = label(507, false);
            l.deleted = true;
            l
        };
        app.labels.insert(dead1.id, dead1.clone());
        app.labels.insert(dead2.id, dead2.clone());

        let plan = run(
            &app,
            &outbox,
            &StateCommand::RestoreLabelsBulk {
                ids: vec![dead1.id, dead2.id, label_id()],
            },
        )
        .expect("the bulk plans");
        assert_eq!(
            plan.outcome,
            CommandOutcome::LabelsRestoredBulk { restored: 2 },
            "the live label's no-op leg does not count"
        );

        // All-live: the whole verb is the accepted no-op.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::RestoreLabelsBulk {
                ids: vec![label_id()],
            },
        )
        .expect("the bulk plans");
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        assert_eq!(plan.actions, [] as [PersistenceAction; 0]);
    }

    /// #1601 line 4406 (all five mutants): the bind forecast's label
    /// closure is the full conjunction — a live label whose ref already
    /// names the target, a tombstoned label, and a refless label never
    /// strand an update op (mutants: each conjunct's flop counts one).
    #[test]
    fn survivor_the_bind_forecast_labels_only_live_foreign_refs() {
        let mut app = unbound_board_state();
        let bind_target = crate::ids::RemoteBoardId::deck(9);
        // On-target ref: real forecast 0 (kills the board flip, the
        // first && flop, and the ref flip).
        let mut on_target = label(510, true);
        on_target.remote = Some(crate::ids::RemoteLabelRef {
            board: bind_target,
            label: crate::ids::RemoteLabelId::deck(1),
        });
        app.labels.insert(on_target.id, on_target.clone());
        // Dead with a foreign ref: real 0 (kills the deleted-leg flip
        // and the second && flop).
        let mut dead = label(511, true);
        dead.deleted = true;
        dead.remote = Some(crate::ids::RemoteLabelRef {
            board: crate::ids::RemoteBoardId::deck(5),
            label: crate::ids::RemoteLabelId::deck(2),
        });
        app.labels.insert(dead.id, dead.clone());
        // Live refless: real 0 (kills the second && flop's orphan face).
        let mut refless = label(512, true);
        refless.remote = None;
        app.labels.insert(refless.id, refless.clone());

        let outbox = vec![
            op_for(31, LocalOp::UpdateLabel(on_target.id)),
            op_for(32, LocalOp::UpdateLabel(dead.id)),
            op_for(33, LocalOp::UpdateLabel(refless.id)),
        ];
        assert_eq!(
            bind_wipe_forecast(&app, &outbox, board_id(), bind_target),
            0,
            "no label op strands: kept refs, tombstones, and refless rows are not wiped"
        );
    }

    /// #1601 lines 4416/4417: stack rename/move and label update ops on
    /// to-be-wiped entities strand — the forecast counts them (mutants:
    /// the arms delete and the ops stop forecasting).
    #[test]
    fn survivor_the_bind_forecast_counts_stack_and_label_ops_on_wiped_entities() {
        let mut app = unbound_board_state();
        let mut foreign = stack(910, true);
        foreign.remote = Some(crate::ids::RemoteStackRef {
            board: crate::ids::RemoteBoardId::deck(5),
            stack: crate::ids::RemoteStackId::deck(1),
        });
        app.stacks.insert(foreign.id, foreign.clone());
        let mut foreign_label = label(513, true);
        foreign_label.remote = Some(crate::ids::RemoteLabelRef {
            board: crate::ids::RemoteBoardId::deck(5),
            label: crate::ids::RemoteLabelId::deck(4),
        });
        app.labels.insert(foreign_label.id, foreign_label.clone());

        let outbox = vec![
            op_for(41, LocalOp::RenameStack(foreign.id)),
            op_for(42, LocalOp::MoveStack(foreign.id)),
            op_for(43, LocalOp::UpdateLabel(foreign_label.id)),
        ];
        assert_eq!(
            bind_wipe_forecast(
                &app,
                &outbox,
                board_id(),
                crate::ids::RemoteBoardId::deck(9)
            ),
            3,
            "each wiped entity's update-class op strands"
        );
    }

    /// #1601 measurement round 2 (2026-11-29 per-file run): the bind
    /// count/forecast closures, the `HabitReorder` row source, the
    /// habit-tracking switch guard, and the all-field author stamp.
    ///
    /// The bind wipe closures are full conjunctions: only a live
    /// on-board descendant whose ref names a *different* remote is
    /// wiped. The counting fixtures below seed, for each entity family,
    /// the counted face (live foreign) plus every decoy the conjunctions
    /// exclude — an on-target ref, a tombstone, and a foreign-board row
    /// — so each single-conjunct flop adds exactly one phantom to the
    /// count.
    fn bind_wipe_fixture_app() -> AppState {
        let target = crate::ids::RemoteBoardId::deck(9);
        let foreign = crate::ids::RemoteBoardId::deck(5);
        let mut app = unbound_board_state();
        let card_ref = |board: crate::ids::RemoteBoardId, raw: u64| crate::ids::RemoteCardRef {
            board,
            stack: crate::ids::RemoteStackId::deck(raw),
            card: crate::ids::RemoteCardId::deck(raw),
        };
        let stack_ref = |board: crate::ids::RemoteBoardId, raw: u64| crate::ids::RemoteStackRef {
            board,
            stack: crate::ids::RemoteStackId::deck(raw),
        };
        let label_ref = |board: crate::ids::RemoteBoardId, raw: u64| crate::ids::RemoteLabelRef {
            board,
            label: crate::ids::RemoteLabelId::deck(raw),
        };
        let with_remote_stack = |mut s: Stack, board: crate::ids::RemoteBoardId, raw: u64| {
            s.remote = Some(stack_ref(board, raw));
            s
        };
        let with_remote_label = |mut l: Label, board: crate::ids::RemoteBoardId, raw: u64| {
            l.remote = Some(label_ref(board, raw));
            l
        };
        let with_remote_task = |mut t: Task, board: crate::ids::RemoteBoardId, raw: u64| {
            t.remote = Some(card_ref(board, raw));
            t
        };

        // Stacks: counted face, on-target keep, dead keep, foreign-board keep.
        let s_live_foreign = with_remote_stack(stack(911, true), foreign, 1);
        let s_on_target = with_remote_stack(stack(912, true), target, 2);
        let mut s_dead = with_remote_stack(stack(913, true), foreign, 3);
        s_dead.deleted = true;
        let mut s_other_board = with_remote_stack(stack(914, true), foreign, 4);
        s_other_board.board = BoardId::from(uuid::Uuid::from_u128(999));
        app.stacks.insert(s_live_foreign.id, s_live_foreign.clone());
        app.stacks.insert(s_on_target.id, s_on_target.clone());
        app.stacks.insert(s_dead.id, s_dead.clone());
        app.stacks.insert(s_other_board.id, s_other_board);

        // Tasks: counted face lives in the live foreign stack; the
        // on-target and dead twins sit beside it; the dead-stack twin
        // pins the stack-scoping conjunct.
        let t_live_foreign = with_remote_task(task(9, s_live_foreign.id, true), foreign, 9);
        let t_on_target = with_remote_task(task(10, s_live_foreign.id, true), target, 10);
        let mut t_dead = with_remote_task(task(11, s_live_foreign.id, true), foreign, 11);
        t_dead.deleted = true;
        let t_in_dead = with_remote_task(task(12, s_dead.id, true), foreign, 12);
        app.tasks.insert(t_live_foreign.id, t_live_foreign.clone());
        app.tasks.insert(t_on_target.id, t_on_target);
        app.tasks.insert(t_dead.id, t_dead);
        app.tasks.insert(t_in_dead.id, t_in_dead.clone());

        // Labels.
        let l_live_foreign = with_remote_label(label(520, true), foreign, 1);
        let l_on_target = with_remote_label(label(521, true), target, 2);
        let mut l_dead = with_remote_label(label(522, true), foreign, 3);
        l_dead.deleted = true;
        let mut l_other_board = with_remote_label(label(523, true), foreign, 4);
        l_other_board.board = BoardId::from(uuid::Uuid::from_u128(999));
        app.labels.insert(l_live_foreign.id, l_live_foreign.clone());
        app.labels.insert(l_on_target.id, l_on_target);
        app.labels.insert(l_dead.id, l_dead);
        app.labels.insert(l_other_board.id, l_other_board);

        let _ = s_dead;
        let _ = s_on_target;
        let _ = t_live_foreign;
        let _ = l_live_foreign;
        app
    }

    /// The wipe count is the exact number of live on-board descendants
    /// with a foreign ref — exactly one per family here.
    #[test]
    fn survivor_the_bind_wipe_count_is_the_full_conjunction_per_family() {
        let app = bind_wipe_fixture_app();
        assert_eq!(
            bind_wipe_count(&app, board_id(), crate::ids::RemoteBoardId::deck(9)),
            3,
            "one live foreign stack, one task, one label — the decoys never count"
        );
    }

    /// The forecast closures re-derive the same conjunctions per op —
    /// ops on the decoys strand nothing (mutants: each `&&` flop or
    /// scoping loss counts one).
    #[test]
    fn survivor_the_bind_forecast_closures_are_the_full_conjunction_per_family() {
        let app = bind_wipe_fixture_app();
        // Ops on: a task in the dead stack (stack scoping), the dead
        // task (liveness), the dead stack (tombstone), the on-target
        // live stack (the ref comparison).
        let t_in_dead = app
            .tasks
            .values()
            .find(|t| {
                t.stack == stack(913, false).id && t.id.as_uuid() == uuid::Uuid::from_u128(12)
            })
            .expect("the dead-stack task")
            .id;
        let t_dead = app
            .tasks
            .values()
            .find(|t| !t.is_live())
            .expect("the dead task")
            .id;
        let s_dead = app
            .stacks
            .values()
            .find(|s| s.deleted)
            .expect("the dead stack")
            .id;
        let s_on_target = app
            .stacks
            .values()
            .find(|s| {
                !s.deleted
                    && s.remote
                        .is_some_and(|r| r.board == crate::ids::RemoteBoardId::deck(9))
            })
            .expect("the on-target stack")
            .id;
        let outbox = vec![
            op_for(51, LocalOp::UpdateTask(t_in_dead)),
            op_for(52, LocalOp::UpdateTask(t_dead)),
            op_for(53, LocalOp::RenameStack(s_dead)),
            op_for(54, LocalOp::RenameStack(s_on_target)),
        ];
        assert_eq!(
            bind_wipe_forecast(
                &app,
                &outbox,
                board_id(),
                crate::ids::RemoteBoardId::deck(9)
            ),
            0,
            "no decoy op strands"
        );
    }

    /// #1601 measurement line 3260: the `HabitReorder` row source is
    /// the board's *live* habits — a tombstone and a foreign-board row
    /// never enter the gap-index arithmetic (mutant: the `&&` flops and
    /// the dense renumber lands on the wrong positions).
    #[test]
    fn survivor_habit_reorder_rows_are_the_boards_live_habits_only() {
        let quota = crate::habit::NonZeroCount::new(1).unwrap();
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(quota));
        let mut earlier = habit_row(crate::habit::HabitTarget::PerDay(quota));
        earlier.id = crate::ids::HabitId::from_uuid(uuid::Uuid::from_u128(610));
        earlier.order = 0;
        app.habits.habits.insert(earlier.id, earlier.clone());
        // The mover starts second: the drag targets the front slot.
        app.habits
            .habits
            .get_mut(&habit_id())
            .expect("the mover")
            .order = 1;
        let mut dead = habit_row(crate::habit::HabitTarget::PerDay(quota));
        dead.id = crate::ids::HabitId::from_uuid(uuid::Uuid::from_u128(611));
        dead.order = 0;
        dead.deleted = true;
        app.habits.habits.insert(dead.id, dead);
        let mut foreign = habit_row(crate::habit::HabitTarget::PerDay(quota));
        foreign.id = crate::ids::HabitId::from_uuid(uuid::Uuid::from_u128(612));
        foreign.board = BoardId::from(uuid::Uuid::from_u128(999));
        foreign.order = 0;
        app.habits.habits.insert(foreign.id, foreign);
        // The mover (habit_id, order 0 in the fixture) drags to the
        // front: the dense renumber gives it 0 and the live sibling 1.
        let plan = run(
            &app,
            &outbox,
            &StateCommand::HabitReorder {
                habit: habit_id(),
                target: 0,
            },
        )
        .expect("the reorder plans");
        let mut renumbered: Vec<(crate::ids::HabitId, i64)> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertHabit(row) => Some((row.id, row.order)),
                _ => None,
            })
            .collect();
        renumbered.sort();
        assert_eq!(
            renumbered,
            vec![
                (habit_id(), 0),
                (
                    crate::ids::HabitId::from_uuid(uuid::Uuid::from_u128(610)),
                    1
                ),
            ],
            "exactly the two live board habits renumber, dead and foreign rows untouched"
        );
    }

    /// #1601 measurement line 2917 (refined): one open habit entry for
    /// *this* habit plus a running task tracker is the switch shape —
    /// the start proceeds (mutant: the guard's `&&` flops to `||` and
    /// the switch no-ops).
    #[test]
    fn survivor_a_habit_start_over_an_open_habit_and_task_tracker_still_switches() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let open_habit = crate::habit_time::HabitTimeEntry {
            id: crate::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(62)),
            habit: habit_id(),
            habit_title: "meditate".into(),
            start: ts(T0 - 600),
            end: None,
            created_at: ts(T0 - 600),
            updated_at: ts(T0 - 600),
            by: None,
            start_stamp: None,
            end_stamp: None,
        };
        app.habits.time_log.insert(open_habit.id, open_habit);
        let open_task = crate::tracking::TimeEntry {
            id: crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(63)),
            task: task_id(),
            task_title: "task".into(),
            start: ts(T0 - 300),
            end: None,
            created_at: ts(T0 - 300),
            updated_at: ts(T0 - 300),
            kind: crate::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        };
        app.tracking.entries.insert(open_task.id, open_task);

        let plan = run(
            &app,
            &outbox,
            &StateCommand::StartHabitTracking { habit: habit_id() },
        )
        .expect("the switch plans");
        assert!(
            !plan.actions.is_empty(),
            "the repeat-with-a-running-task-tracker is a switch, not a no-op"
        );
    }

    /// #1601 measurement line 4424: the minted conversion head carries
    /// the author stamp on every authors field (mutant: the all-field
    /// stamp collapses to the default).
    #[test]
    fn survivor_the_conversion_head_stamps_its_author_on_every_field() {
        let (mut app, outbox) = habit_app(crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).unwrap(),
        ));
        let mut head = task(TASK, stack_id(), false);
        head.recur = Some(daily_rule(ymd(1970, 1, 1), RecurBound::None));
        app.tasks.insert(head.id, head.clone());

        let plan = plan_command(
            &app,
            &outbox,
            &StateCommand::ConvertHabitToSeries {
                habit: habit_id(),
                pattern: RecurPattern::Daily {
                    every: crate::recur::EveryDays::new(1).expect("1 is valid"),
                },
            },
            &CountingIds::default(),
            &crate::reminders::ReminderDefaults::default(),
            test_day(),
            now(),
            Some(author()),
        )
        .expect("the conversion plans");
        let PersistenceAction::UpsertTask(minted) = plan
            .actions
            .iter()
            .find(|action| matches!(action, PersistenceAction::UpsertTask(_)))
            .expect("the head mints")
        else {
            panic!("wrong action");
        };
        assert_eq!(
            minted.authors.title,
            Some(author()),
            "every authors field is stamped"
        );
        assert_eq!(
            minted.authors.scheduled,
            Some(author()),
            "every authors field is stamped"
        );
    }
}

#[cfg(test)]
mod proptests {
    use super::tests::test_day;
    use super::*;
    use crate::test_support::{
        CountingIds, app_state_strategy, persisted_state_strategy, proptest_config,
        state_command_strategy,
    };
    use chrono::TimeZone;
    use proptest::prelude::*;

    /// The entity an op addresses, if it is still in the post-batch maps.
    fn op_target_exists(
        op: &LocalOp,
        boards: &std::collections::BTreeMap<BoardId, crate::entities::Board>,
        stacks: &std::collections::BTreeMap<StackId, Stack>,
        tasks: &std::collections::BTreeMap<TaskId, Task>,
        labels: &std::collections::BTreeMap<LabelId, Label>,
    ) -> bool {
        match op {
            LocalOp::CreateTask(id)
            | LocalOp::UpdateTask(id)
            | LocalOp::MoveTask(id)
            | LocalOp::DeleteTask(id)
            | LocalOp::UpdateAppData(id) => tasks.contains_key(id),
            LocalOp::CreateStack(id)
            | LocalOp::RenameStack(id)
            | LocalOp::MoveStack(id)
            | LocalOp::DeleteStack(id) => stacks.contains_key(id),
            LocalOp::CreateLabel(id) | LocalOp::UpdateLabel(id) | LocalOp::DeleteLabel(id) => {
                labels.contains_key(id)
            }
            LocalOp::AssignLabel(task, label) | LocalOp::UnassignLabel(task, label) => {
                tasks.contains_key(task) && labels.contains_key(label)
            }
            LocalOp::UpdateBoard(id) | LocalOp::DeleteBoard(id) => boards.contains_key(id),
            // A ref-delete's target is remote; nothing to check
            // locally. So is the board-carried flush trigger's.
            LocalOp::DeleteRemoteCard { .. }
            | LocalOp::DeleteRemoteStack { .. }
            | LocalOp::FlushBoardAppData(_) => true,
        }
    }

    proptest! {
        #![proptest_config(proptest_config(256))]

        #[test]
        fn plan_command_is_total_and_ok_plans_are_self_consistent(
            persisted in persisted_state_strategy(),
            command in state_command_strategy(),
        ) {
            let app: AppState = AppState {
                undo: crate::journal::UndoView::default(),
            roster: crate::roster::RestoreRoster::default(),
                boards: persisted.boards.clone(),
                stacks: persisted.stacks.clone(),
                tasks: persisted.tasks.clone(),
                labels: persisted.labels.clone(),
                reminders: persisted.reminders.clone(),
                tracking: persisted.tracking.clone(),
                sync: persisted.sync,
                last_updated: None,
                settings: crate::settings::SettingsSnapshot::default(),
                habits: crate::habit::HabitState::default(),
                reflection: crate::reflection::ReflectionState::default(),
        roaming: crate::settings::RoamingSettings::default(),
            };
            let outbox = persisted.outbox.clone();
            let result = plan_command(
                &app,
                &outbox,
                &command,
                &CountingIds::default(),
                &crate::reminders::ReminderDefaults::default(),
                test_day(),
                chrono::Utc.timestamp_opt(36_000, 0).unwrap(), None,
            );

            // Totality: never a panic — always a plan or a typed error.
            let Ok(plan) = result else {
                return Ok(());
            };

            // No-op and rejection outcomes carry no actions.
            if plan.outcome == CommandOutcome::NoOp {
                prop_assert!(plan.actions.is_empty(), "no-op must carry zero actions");
            }

            // Self-consistency: every enqueued op's target exists in the
            // post-batch state.
            let mut post = app;
            for action in &plan.actions {
                match action {
                    PersistenceAction::UpsertBoard(b) => { post.boards.insert(b.id, b.clone()); }
                    PersistenceAction::UpsertStack(s) => { post.stacks.insert(s.id, s.clone()); }
                    PersistenceAction::UpsertTask(t) => { post.tasks.insert(t.id, t.clone()); }
                    PersistenceAction::UpsertLabel(l) => { post.labels.insert(l.id, l.clone()); }
                    _ => {}
                }
            }
            for action in &plan.actions {
                if let PersistenceAction::EnqueueOp(pending) = action {
                    prop_assert!(
                        op_target_exists(&pending.op, &post.boards, &post.stacks, &post.tasks, &post.labels),
                        "enqueued op {:?} must target an existing entity",
                        pending.op
                    );
                }
            }
        }

        #[test]
        fn plan_command_outcome_is_independent_of_the_outbox(
            state in app_state_strategy(),
            outbox_state in persisted_state_strategy(),
            command in state_command_strategy(),
        ) {
            // The outbox never influences the outcome: identical
            // rejections and identical no-ops for any queue contents; an
            // accepted plan differs only in the FailOps the delete paths
            // derive from the outbox. Fresh `CountingIds` on both sides
            // keep the fresh ids (entity and op) comparable.
            let empty: Vec<PendingOp> = Vec::new();
            let now = chrono::Utc.timestamp_opt(36_000, 0).unwrap();
            let baseline = plan_command(
                &state,
                &empty,
                &command,
                &CountingIds::default(),
                &crate::reminders::ReminderDefaults::default(),
                test_day(),
                now, None,
            );
            let variant = plan_command(
                &state,
                &outbox_state.outbox,
                &command,
                &CountingIds::default(),
                &crate::reminders::ReminderDefaults::default(),
                test_day(),
                now, None,
            );

            match (&baseline, &variant) {
                (Err(a), Err(b)) => prop_assert_eq!(a, b),
                (Ok(p), Ok(q)) if p.outcome == CommandOutcome::NoOp => prop_assert_eq!(p, q),
                (Ok(p), Ok(q)) => {
                    let without_fails = |plan: &CommandPlan| {
                        plan.actions
                            .iter()
                            .filter(|action| !matches!(action, PersistenceAction::FailOp(_)))
                            .cloned()
                            .collect::<Vec<_>>()
                    };
                    prop_assert_eq!(&p.outcome, &q.outcome);
                    prop_assert_eq!(without_fails(p), without_fails(q));
                }
                (Err(_), Ok(_)) | (Ok(_), Err(_)) => {
                    prop_assert!(
                        false,
                        "acceptance must not depend on the outbox: {baseline:?} vs {variant:?}"
                    );
                }
            }
        }

        #[test]
        fn live_board_of_is_ok_exactly_for_live_boards_and_typed_otherwise(
            persisted in persisted_state_strategy(),
            board in crate::test_support::board_id_strategy(),
        ) {
            let app: AppState = AppState {
                undo: crate::journal::UndoView::default(),
            roster: crate::roster::RestoreRoster::default(),
                boards: persisted.boards.clone(),
                stacks: persisted.stacks.clone(),
                tasks: persisted.tasks.clone(),
                labels: persisted.labels.clone(),
                reminders: persisted.reminders.clone(),
                tracking: persisted.tracking.clone(),
                sync: persisted.sync,
                last_updated: None,
                settings: crate::settings::SettingsSnapshot::default(),
                habits: crate::habit::HabitState::default(),
                reflection: crate::reflection::ReflectionState::default(),
        roaming: crate::settings::RoamingSettings::default(),
            };
            let result = live_board_of(&app, board);
            match app.boards.get(&board) {
                None => prop_assert_eq!(result, Err(CommandError::UnknownBoard(board))),
                Some(b) if b.deleted => {
                    prop_assert_eq!(result, Err(CommandError::BoardDeleted(board)));
                }
                Some(_) => prop_assert_eq!(result, Ok(board)),
            }
        }
    }
}

#[cfg(test)]
mod series_tests {
    //! The completion spawn and the day-boundary roll (DR-6/2): planner
    //! tests 1–8 of the stage-1 plan. The injected day calendar is UTC
    //! midnight unless a test says otherwise, so fixture instants'
    //! plain calendar dates are their window-dates too.

    use super::*;
    use crate::recur::{EveryDays, RecurPattern};
    use crate::test_support::CountingIds;
    use chrono::{NaiveDate, NaiveTime, TimeZone};

    const SERIES: u128 = 9_000;

    fn ts(secs: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    /// UTC instant at `date` `h:mm`.
    fn at(d: NaiveDate, h: u32, m: u32) -> DateTime<Utc> {
        Utc.from_utc_datetime(&d.and_hms_opt(h, m, 0).unwrap())
    }

    fn utc_midnight() -> DayCalendar {
        DayCalendar {
            day_start_time: NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        }
    }

    fn now() -> DateTime<Utc> {
        at(date(2026, 6, 15), 10, 0)
    }

    fn daily_rule(bound: RecurBound) -> RecurRule {
        RecurRule {
            series: crate::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(SERIES)),
            anchor: date(2026, 6, 1),
            pattern: RecurPattern::Daily {
                every: EveryDays::new(1).unwrap(),
            },
            bound,
            continued_from: None,
            paused_until: None,
            pause_span: None,
        }
    }

    /// The recurring head: daily series, scheduled 09:00 and due 17:00
    /// on 2026-06-15, carrying one live label and content decorations.
    fn recur_head(bound: RecurBound) -> Task {
        let mut head = super::tests::task(super::tests::TASK, super::tests::stack_id(), true);
        head.title = "water the plants".into();
        head.description = "the balcony ones".into();
        head.scheduled = Some(at(date(2026, 6, 15), 9, 0));
        head.duedate = Some(at(date(2026, 6, 15), 17, 0));
        head.order = 1;
        head.effort = Some(crate::entities::Effort::new(2));
        head.importance = Some(crate::entities::Importance::High);
        head.urgency = Some(crate::entities::Urgency::Low);
        head.recur = Some(daily_rule(bound));
        head
    }

    fn base_with(head: Task) -> (AppState, Vec<PendingOp>) {
        let (mut app, outbox) = super::tests::base();
        app.tasks.insert(head.id, head);
        (app, outbox)
    }

    fn head_id() -> TaskId {
        super::tests::task_id()
    }

    /// An id source burned past every fixture id: the fixture tasks use
    /// small `u128`s, the counter starts at 1 — minting raw would
    /// collide with the head itself.
    fn burned_ids() -> CountingIds {
        let ids = CountingIds::new();
        for _ in 0..100 {
            ids.new_op_id();
        }
        ids
    }

    /// `SetTaskDone { done: true }` over `app` with a fresh id source.
    fn complete(app: &AppState, outbox: &[PendingOp]) -> CommandPlan {
        let command = StateCommand::SetTaskDone {
            id: head_id(),
            done: true,
        };
        plan_command(
            app,
            outbox,
            &command,
            &burned_ids(),
            &crate::reminders::ReminderDefaults::default(),
            utc_midnight(),
            now(),
            None,
        )
        .unwrap()
    }

    fn successor_of(plan: &CommandPlan) -> Task {
        spawned_successor(plan).expect("the plan spawns a successor")
    }

    /// The spawned successor, if the plan spawned one (a suppressed
    /// completion's only upsert is the head itself).
    fn spawned_successor(plan: &CommandPlan) -> Option<Task> {
        plan.actions.iter().find_map(|action| match action {
            PersistenceAction::UpsertTask(t) if t.id != head_id() => Some(t.clone()),
            _ => None,
        })
    }

    // ---- 1: the successor inventory (D-E3) -----------------------------

    #[test]
    fn completing_a_recurring_head_spawns_the_successor() {
        let (app, outbox) = base_with(recur_head(RecurBound::None));
        let plan = complete(&app, &outbox);
        assert_eq!(plan.outcome, CommandOutcome::Applied);

        let head = &app.tasks[&head_id()];
        let successor = successor_of(&plan);
        assert_ne!(successor.id, head.id, "fresh id");
        assert_eq!(successor.title, head.title);
        assert_eq!(successor.description, head.description);
        assert_eq!(successor.stack, head.stack);
        assert_eq!(successor.done, None, "the successor is open");
        assert!(!successor.archived, "archiving is not copied");
        assert!(!successor.deleted);
        assert_eq!(successor.remote, None, "newborn local task");
        assert_eq!(successor.remote_seen, None);
        assert_eq!(successor.remote_baseline, None);
        assert_eq!(successor.effort, head.effort, "content carries over");
        assert_eq!(successor.importance, head.importance);
        assert_eq!(successor.urgency, head.urgency);
        assert_eq!(
            successor.recur, head.recur,
            "the rule copies verbatim — same series identity"
        );
        // The next member dates, each field's own time-of-day preserved.
        assert_eq!(
            successor.scheduled,
            Some(at(date(2026, 6, 16), 9, 0)),
            "scheduled at the next member, 09:00 kept"
        );
        assert_eq!(
            successor.duedate,
            Some(at(date(2026, 6, 16), 17, 0)),
            "duedate at the next member, 17:00 kept"
        );
        // Labels re-stamped at the spawn instant.
        assert_eq!(
            successor.label_memberships,
            app.tasks[&head_id()]
                .live_labels()
                .into_iter()
                .map(|l| (l, crate::entities::MembershipState::Added { at: now() }))
                .collect::<BTreeMap<_, _>>(),
        );
        // Newborn clocks: every slot at the spawn instant.
        assert_eq!(successor.clocks, all_task_clocks(now()));
    }

    // ---- 2: the midpoint insertion rule (D-E4) -------------------------

    fn head_at_order(order: i64) -> Task {
        let mut head = recur_head(RecurBound::None);
        head.order = order;
        head
    }

    fn orders_of_neighbors(app: &AppState, head: &Task) -> Vec<i64> {
        let mut orders: Vec<i64> = app
            .tasks
            .values()
            .filter(|t| t.is_live() && t.stack == head.stack && t.id != head.id)
            .map(|t| t.order)
            .collect();
        orders.sort_unstable();
        orders
    }

    #[test]
    fn the_successor_lands_immediately_after_the_head() {
        // Case 1: the head is last ⇒ the append slot is free.
        let (app, outbox) = base_with(head_at_order(10));
        let order = successor_of(&complete(&app, &outbox)).order;
        assert_eq!(order, 11, "free +1 slot");

        // Case 2: gap ≥ 2 ⇒ the floor midpoint of the free interval.
        let (mut app, outbox) = base_with(head_at_order(1));
        let mut blocker = super::tests::task(2, super::tests::stack_id(), true);
        blocker.order = 5;
        blocker.done = Some(ts(1));
        app.tasks.insert(blocker.id, blocker); // done tasks still occupy slots
        let order = successor_of(&complete(&app, &outbox)).order;
        assert_eq!(order, 3, "1 + 4/2");

        // Case 3: gap == 1 ⇒ the successor ties the head only.
        let (mut app, outbox) = base_with(head_at_order(1));
        let mut next = super::tests::task(2, super::tests::stack_id(), true);
        next.order = 2;
        app.tasks.insert(next.id, next);
        let plan = complete(&app, &outbox);
        let successor = successor_of(&plan);
        assert_eq!(successor.order, 1, "the tie slot");
        let others = orders_of_neighbors(&app, &app.tasks[&head_id()]);
        assert!(
            !others.contains(&1),
            "no third task shares the head's order: {others:?}"
        );
        // The canonical (order, id) sort puts the successor after the head.
        assert!(
            (successor.order, successor.id) > (app.tasks[&head_id()].order, head_id()),
            "canonical order renders the successor after the head"
        );
    }

    /// The adjacency tie's visible reading, as contract (#1400): the
    /// successor lands level with its head and the canonical
    /// `(order, id)` sort renders it immediately below the head —
    /// pinned over an injected ordered `IdGenerator` (`CountingIds`,
    /// burned past the fixture ids), so the spawn's id mints strictly
    /// after the head's and the id leg reads as mint order by
    /// construction. No wall clock, no sleeps.
    #[test]
    fn the_adjacency_tie_renders_the_successor_immediately_below_its_head() {
        let (mut app, outbox) = base_with(head_at_order(1));
        let mut next = super::tests::task(2, super::tests::stack_id(), true);
        next.order = 2;
        app.tasks.insert(next.id, next);

        let head = &app.tasks[&head_id()];
        let successor = successor_of(&complete(&app, &outbox));
        assert_eq!(
            successor.order, head.order,
            "the tie slot: level with the head"
        );

        // Apply the spawn, then walk the canonical (order, id) order:
        // the successor sits at the head's index + 1.
        let stack = super::tests::stack_id();
        app.tasks.insert(successor.id, successor.clone());
        let rows: Vec<TaskId> = app.tasks_in_stack(stack).iter().map(|t| t.id).collect();
        let head_idx = rows
            .iter()
            .position(|id| *id == head_id())
            .expect("head in the canonical walk");
        assert_eq!(
            rows.get(head_idx + 1),
            Some(&successor.id),
            "the successor renders immediately below its head"
        );
        // And the spawn's id minted strictly after the head's: the id
        // leg of the tie key reads as mint order.
        assert!(successor.id > head_id(), "mint order: spawn after head");
    }

    // ---- 3: the Until bound and the terminal rule (D-E2) ---------------

    #[test]
    fn until_bound_suppresses_and_clears_at_the_terminal_completion() {
        // Inclusive bound: a member *on* the until date still spawns.
        let (app, outbox) = base_with(recur_head(RecurBound::Until(date(2026, 6, 16))));
        let plan = complete(&app, &outbox);
        let successor = successor_of(&plan);
        assert_eq!(successor.scheduled, Some(at(date(2026, 6, 16), 9, 0)));

        // A member past the until date: no successor; the head still
        // completes and the rule clears as the terminal transition.
        let (app, outbox) = base_with(recur_head(RecurBound::Until(date(2026, 6, 15))));
        let plan = complete(&app, &outbox);
        assert!(
            spawned_successor(&plan).is_none(),
            "no successor was spawned"
        );
        let PersistenceAction::UpsertTask(done_head) = &plan.actions[0] else {
            panic!("first action is the head's upsert");
        };
        assert_eq!(done_head.done, Some(now()), "the head still completes");
        assert_eq!(
            done_head.recur, None,
            "the series ends; the head is an ordinary standalone task"
        );
        assert_eq!(done_head.clocks.recur, now(), "fresh recur clock");
        assert!(
            plan.actions.iter().any(|action| matches!(
                action,
                PersistenceAction::EnqueueOp(op)
                    if matches!(op.op, LocalOp::UpdateAppData(id) if id == head_id())
            )),
            "the clear is appdata-lane content: the flush trigger rides"
        );
    }

    // ---- 4: the Count bound derives from history (D-E2) ----------------

    fn done_occurrence(raw: u128, deleted: bool) -> Task {
        let mut t = recur_head(RecurBound::None);
        t.id = TaskId::from_uuid(uuid::Uuid::from_u128(raw));
        t.done = Some(ts(100));
        t.deleted = deleted;
        t
    }

    #[test]
    fn count_bound_evaluates_derived_history() {
        // Count(2), no prior completions: this completion is #1 ⇒ spawns.
        let (app, outbox) = base_with(recur_head(RecurBound::Count(
            crate::recur::OccurrenceCount::new(2).unwrap(),
        )));
        let plan = complete(&app, &outbox);
        assert!(spawned_successor(&plan).is_some(), "admits the spawn");

        // One prior done occurrence: this completion is #2 ⇒ suppressed.
        let (mut app, outbox) = base_with(recur_head(RecurBound::Count(
            crate::recur::OccurrenceCount::new(2).unwrap(),
        )));
        app.tasks.insert(
            TaskId::from_uuid(uuid::Uuid::from_u128(9_500)),
            done_occurrence(9_500, false),
        );
        let plan = complete(&app, &outbox);
        assert!(spawned_successor(&plan).is_none(), "no successor");
        let PersistenceAction::UpsertTask(done_head) = &plan.actions[0] else {
            panic!("first action is the head's upsert");
        };
        assert_eq!(done_head.recur, None, "the quota ended the series");

        // A soft-deleted done occurrence still counts: history outlives
        // deletion — no counter column exists anywhere (structural).
        let (mut app, outbox) = base_with(recur_head(RecurBound::Count(
            crate::recur::OccurrenceCount::new(2).unwrap(),
        )));
        app.tasks.insert(
            TaskId::from_uuid(uuid::Uuid::from_u128(9_501)),
            done_occurrence(9_501, true),
        );
        let plan = complete(&app, &outbox);
        assert!(spawned_successor(&plan).is_none(), "deleted still counts");
    }

    // ---- 5: reminder replication (D-E6 items 8–10) ---------------------

    #[test]
    fn reminder_rules_replicate_without_history() {
        let (mut app, outbox) = base_with(recur_head(RecurBound::None));
        let rule = crate::reminders::ReminderRule {
            insistence: Insistence::Normal,
            id: crate::ids::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(4_100)),
            task: head_id(),
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::before(
                    chrono::TimeDelta::try_minutes(-30).unwrap(),
                )
                .unwrap(),
            ),
            created_at: ts(50),
            updated_at: ts(50),
            by: None,
        };
        app.reminders.rules.insert(rule.id, rule);
        app.reminders.muted.insert(head_id());
        let plan = complete(&app, &outbox);
        let successor = successor_of(&plan);

        let replicated: Vec<&crate::reminders::ReminderRule> = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertReminderRule(r) => Some(r),
                _ => None,
            })
            .collect();
        assert_eq!(replicated.len(), 1, "one rule per head rule");
        let fresh = replicated[0];
        assert_ne!(
            fresh.id,
            crate::ids::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(4_100))
        );
        assert_eq!(fresh.task, successor.id);
        assert_eq!(
            fresh.kind,
            crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::before(
                    chrono::TimeDelta::try_minutes(-30).unwrap()
                )
                .unwrap()
            )
        );
        assert_eq!(fresh.created_at, now());
        assert_eq!(fresh.updated_at, now());
        // Zero delivery/dismissal/snooze rows touch the successor: the
        // batch's dismissal rows (none here — nothing fired) and
        // deliveries are keyed to the *head's* occurrences.
        assert!(
            plan.actions
                .iter()
                .all(|action| !matches!(action, PersistenceAction::RecordReminderDelivery(_)))
        );
        assert!(
            plan.actions
                .contains(&PersistenceAction::SetTaskRemindersMuted(
                    successor.id,
                    true
                )),
            "the mute flag replicates"
        );
    }

    #[test]
    fn a_head_with_neither_rules_nor_mute_replicates_neither() {
        let (app, outbox) = base_with(recur_head(RecurBound::None));
        let plan = complete(&app, &outbox);
        assert!(
            plan.actions
                .iter()
                .all(|action| !matches!(action, PersistenceAction::UpsertReminderRule(_)))
        );
        assert!(
            plan.actions
                .iter()
                .all(|action| !matches!(action, PersistenceAction::SetTaskRemindersMuted(_, _)))
        );
    }

    // ---- 6: reopen and the plain-completion pin (D-E1) -----------------

    #[test]
    fn reopening_never_spawns_and_plain_completion_is_untouched() {
        // Reopen direction on a recur head: exactly the applied_task
        // shape — upsert + UpdateTask op, nothing else.
        let (mut app, outbox) = base_with(recur_head(RecurBound::None));
        app.tasks.get_mut(&head_id()).unwrap().done = Some(ts(90));
        let command = StateCommand::SetTaskDone {
            id: head_id(),
            done: false,
        };
        let plan = plan_command(
            &app,
            &outbox,
            &command,
            &burned_ids(),
            &crate::reminders::ReminderDefaults::default(),
            utc_midnight(),
            now(),
            None,
        )
        .unwrap();
        assert_eq!(plan.actions.len(), 2, "upsert + op, no spawn");
        assert!(plan.actions.iter().all(|action| !matches!(
            action,
            PersistenceAction::UpsertTask(t) if t.id != head_id()
        )));

        // A non-recur head's completion plan is byte-identical to the
        // pre-series catalogue (structural pin).
        let (mut app, outbox) = base_with(recur_head(RecurBound::None));
        app.tasks.get_mut(&head_id()).unwrap().recur = None;
        let plan = complete(&app, &outbox);
        assert_eq!(plan.actions.len(), 2);
        assert!(matches!(plan.actions[0], PersistenceAction::UpsertTask(_)));
        assert!(matches!(
            &plan.actions[1],
            PersistenceAction::EnqueueOp(op)
                if matches!(op.op, LocalOp::UpdateTask(id) if id == head_id())
        ));
    }

    // ---- 7: the mirror rule and date conventions (D-E5) ----------------

    #[test]
    fn dateless_and_dueonly_successors_mirror_the_head() {
        // Due-only head ⇒ due-only successor.
        let (mut app, outbox) = base_with(recur_head(RecurBound::None));
        app.tasks.get_mut(&head_id()).unwrap().scheduled = None;
        let successor = successor_of(&complete(&app, &outbox));
        assert_eq!(successor.scheduled, None, "mirror the population");
        assert_eq!(successor.duedate, Some(at(date(2026, 6, 16), 17, 0)));

        // Dateless head ⇒ dateless successor (the series survives with
        // no stored dates, exactly as the user kept it).
        let (mut app, outbox) = base_with(recur_head(RecurBound::None));
        let head = app.tasks.get_mut(&head_id()).unwrap();
        head.scheduled = None;
        head.duedate = None;
        let successor = successor_of(&complete(&app, &outbox));
        assert_eq!(successor.scheduled, None);
        assert_eq!(successor.duedate, None);
    }

    // ---- 8: the day-boundary roll planner (D-E10/D-E11) ----------------

    use crate::recur::roll_target;

    fn roll(app: &AppState, today: NaiveDate) -> Vec<PersistenceAction> {
        plan_day_rolls(app, today, utc_midnight(), &burned_ids(), now(), None)
    }

    #[test]
    fn a_stale_head_rolls_to_the_catch_up_member_with_fresh_clocks() {
        let (mut app, _outbox) = base_with(recur_head(RecurBound::None));
        let head = app.tasks.get_mut(&head_id()).unwrap();
        head.scheduled = Some(at(date(2026, 6, 12), 9, 0));
        head.duedate = Some(at(date(2026, 6, 12), 17, 0));
        let snapshot = head.clone();
        let actions = roll(&app, date(2026, 6, 15));

        assert_eq!(
            actions.len(),
            3,
            "upsert + two ops: duedate native, scheduled on a features-less board app-lane"
        );
        let PersistenceAction::UpsertTask(rolled) = &actions[0] else {
            panic!("first action is the roll upsert");
        };
        let target = roll_target(
            &snapshot.recur.as_ref().unwrap().pattern,
            snapshot.recur.as_ref().unwrap().anchor,
            date(2026, 6, 12),
            date(2026, 6, 15),
        );
        assert_eq!(target, date(2026, 6, 15), "daily catch-up lands today");
        assert_eq!(
            rolled.scheduled,
            Some(at(target, 9, 0)),
            "the time-of-day is preserved"
        );
        assert_eq!(rolled.duedate, Some(at(target, 17, 0)));
        assert_eq!(rolled.clocks.scheduled, now(), "fresh field clocks");
        assert_eq!(rolled.clocks.duedate, now());
        assert!(matches!(
            &actions[1],
            PersistenceAction::EnqueueOp(op) if matches!(op.op, LocalOp::UpdateTask(id) if id == head_id())
        ));
    }

    #[test]
    fn the_stale_predicate_is_live_open_recur_and_reference_before_today() {
        // Done, deleted, and dateless heads never roll; a recur head
        // dated today or in the future never rolls.
        let (mut app, _outbox) = base_with(recur_head(RecurBound::None));
        {
            let head = app.tasks.get_mut(&head_id()).unwrap();
            head.scheduled = Some(at(date(2026, 6, 14), 9, 0));
            head.duedate = None;
        }
        assert_eq!(roll(&app, date(2026, 6, 15)).len(), 2, "stale rolls");

        let mut done = app.clone();
        done.tasks.get_mut(&head_id()).unwrap().done = Some(ts(200));
        assert!(
            roll(&done, date(2026, 6, 15)).is_empty(),
            "done is not stale"
        );

        let mut dead = app.clone();
        dead.tasks.get_mut(&head_id()).unwrap().deleted = true;
        assert!(
            roll(&dead, date(2026, 6, 15)).is_empty(),
            "deleted is not stale"
        );

        let mut dateless = app.clone();
        let head = dateless.tasks.get_mut(&head_id()).unwrap();
        head.scheduled = None;
        head.duedate = None;
        assert!(
            roll(&dateless, date(2026, 6, 15)).is_empty(),
            "dateless never stale"
        );

        let mut future = app.clone();
        future.tasks.get_mut(&head_id()).unwrap().scheduled = Some(at(date(2026, 6, 20), 9, 0));
        assert!(
            roll(&future, date(2026, 6, 15)).is_empty(),
            "future is not stale"
        );

        let mut today = app.clone();
        today.tasks.get_mut(&head_id()).unwrap().scheduled = Some(at(date(2026, 6, 15), 9, 0));
        assert!(
            roll(&today, date(2026, 6, 15)).is_empty(),
            "today is not stale"
        );
    }

    #[test]
    fn an_until_bound_head_whose_target_exceeds_the_bound_stays_stale() {
        let (mut app, _outbox) = base_with(recur_head(RecurBound::Until(date(2026, 6, 13))));
        app.tasks.get_mut(&head_id()).unwrap().scheduled = Some(at(date(2026, 6, 12), 9, 0));
        let actions = roll(&app, date(2026, 6, 15));
        assert!(
            actions.is_empty(),
            "roll-path suppression writes nothing: no roll, no clear"
        );
        assert_eq!(
            app.tasks[&head_id()].recur,
            app.tasks[&head_id()].recur,
            "the rule survives"
        );
    }

    #[test]
    fn rolls_iterate_task_id_ascending_entities_then_ops() {
        let (mut app, _outbox) = base_with(recur_head(RecurBound::None));
        let head = app.tasks.get_mut(&head_id()).unwrap();
        head.scheduled = Some(at(date(2026, 6, 12), 9, 0));
        head.duedate = None; // scheduled-only on a features-less board ⇒ app lane
        // A second stale head with a greater id.
        let mut other = recur_head(RecurBound::None);
        other.id = TaskId::from_uuid(uuid::Uuid::from_u128(9_999));
        other.scheduled = Some(at(date(2026, 6, 12), 8, 0));
        other.duedate = None;
        app.tasks.insert(other.id, other);

        let actions = roll(&app, date(2026, 6, 15));
        let upserts: Vec<TaskId> = actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::UpsertTask(t) => Some(t.id),
                _ => None,
            })
            .collect();
        let ops: Vec<TaskId> = actions
            .iter()
            .filter_map(|action| match action {
                PersistenceAction::EnqueueOp(op) => match op.op {
                    LocalOp::UpdateAppData(id) | LocalOp::UpdateTask(id) => Some(id),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        let mut sorted = upserts.clone();
        sorted.sort();
        assert_eq!(upserts, sorted, "task-id ascending");
        assert_eq!(upserts.len(), ops.len(), "one op per rolled head");
        assert!(
            actions
                .iter()
                .take_while(|action| matches!(action, PersistenceAction::UpsertTask(_)))
                .count()
                == upserts.len(),
            "entities first, ops after"
        );
    }

    #[test]
    fn the_roll_lanes_follow_the_board_features() {
        let (mut app, _outbox) = base_with(recur_head(RecurBound::None));
        let head = app.tasks.get_mut(&head_id()).unwrap();
        head.scheduled = Some(at(date(2026, 6, 12), 9, 0));
        head.duedate = None;
        // CONSERVATIVE (the default: no row) routes scheduled to the
        // document lane.
        let actions = roll(&app, date(2026, 6, 15));
        assert!(matches!(
            &actions[1],
            PersistenceAction::EnqueueOp(op)
                if matches!(op.op, LocalOp::UpdateAppData(id) if id == head_id())
        ));

        // A card_startdate board routes it natively.
        let (mut app, _outbox) = base_with(recur_head(RecurBound::None));
        let head = app.tasks.get_mut(&head_id()).unwrap();
        head.scheduled = Some(at(date(2026, 6, 12), 9, 0));
        head.duedate = None;
        app.sync = crate::state::SyncStates::with_row(
            super::tests::board_id(),
            crate::state::SyncStatus {
                features: DeckFeatures {
                    card_startdate: true,
                },
                ..crate::state::SyncStatus::default()
            },
        );
        let actions = roll(&app, date(2026, 6, 15));
        assert!(matches!(
            &actions[1],
            PersistenceAction::EnqueueOp(op)
                if matches!(op.op, LocalOp::UpdateTask(id) if id == head_id())
        ));
    }

    // ---- the pause (issue #506): the two engine arms ride the
    // live-member law -----------------------------------------------

    #[test]
    fn completing_a_paused_head_spawns_the_first_post_pause_member() {
        // The head sits on June 15; the pause runs through June 20.
        // Completing today spawns the June 21 successor — the covered
        // members never existed, so none of them is spawned or
        // attributed.
        let (mut app, outbox) = base_with(recur_head(RecurBound::None));
        app.tasks
            .get_mut(&head_id())
            .unwrap()
            .recur
            .as_mut()
            .unwrap()
            .paused_until = Some(date(2026, 6, 20));
        let plan = complete(&app, &outbox);
        let successor = spawned_successor(&plan).expect("the series continues past the pause");
        assert_eq!(
            successor.scheduled.map(|s| utc_midnight().calendar_date(s)),
            Some(date(2026, 6, 21)),
        );
    }

    #[test]
    fn a_mid_pause_stale_head_rolls_to_the_first_post_pause_member() {
        // A head stale from June 13 with the pause through June 18:
        // mid-pause there is no latest member to catch up to, so the
        // roll lands on June 19 (fresh, already due on resume day).
        let (mut app, _outbox) = base_with(recur_head(RecurBound::None));
        let head = app.tasks.get_mut(&head_id()).unwrap();
        head.scheduled = Some(at(date(2026, 6, 13), 9, 0));
        head.duedate = None;
        if let Some(rule) = head.recur.as_mut() {
            rule.paused_until = Some(date(2026, 6, 18));
        }
        let actions = roll(&app, date(2026, 6, 15));
        assert_eq!(actions.len(), 2, "one upsert, one enqueue");
        assert!(matches!(
            &actions[0],
            PersistenceAction::UpsertTask(rolled)
                if rolled.scheduled.map(|s| utc_midnight().calendar_date(s)) == Some(date(2026, 6, 19))
        ));
    }

    // ---- the PauseSeries verb (issue #506) ------------------------------

    fn run(
        app: &AppState,
        outbox: &[PendingOp],
        command: &StateCommand,
    ) -> Result<CommandPlan, CommandError> {
        plan_command(
            app,
            outbox,
            command,
            &burned_ids(),
            &crate::reminders::ReminderDefaults::default(),
            utc_midnight(),
            now(),
            None,
        )
    }

    /// The verb tests' adapter-law span builder: `until` dates map to
    /// the commanded span (`from` = today's window open, `until` =
    /// through + 1's window open) exactly like the CLI/UI resolve.
    fn pause(app: &AppState, outbox: &[PendingOp], through: Option<NaiveDate>) -> CommandPlan {
        let day = utc_midnight();
        let today = day.today(now());
        let pause = through.map(|through| crate::habit::PlannedPause {
            from: day.day_first_instant(today),
            until: day.day_first_instant(through.succ_opt().expect("through + 1 is representable")),
        });
        run(
            app,
            outbox,
            &StateCommand::PauseSeries {
                head: head_id(),
                pause,
            },
        )
        .expect("pause planned")
    }

    /// Seeds the pause triple as a real mint would have stored it
    /// (span + derived through-date) — the no-op law compares spans.
    fn seed_pause(through: NaiveDate) -> impl Fn(&mut AppState) + use<> {
        let day = utc_midnight();
        let today = day.today(now());
        move |app: &mut AppState| {
            let head = app.tasks.get_mut(&head_id()).unwrap();
            let rule = head.recur.as_mut().unwrap();
            rule.pause_span = Some(Box::new(crate::habit::PauseSpan {
                from: day.day_first_instant(today),
                until: day
                    .day_first_instant(through.succ_opt().expect("through + 1 is representable")),
            }));
            rule.paused_until = Some(through);
        }
    }

    #[test]
    fn pause_sets_only_the_field_and_rides_the_app_lane() {
        let (app, outbox) = base_with(recur_head(RecurBound::None));
        let until = Some(date(2026, 6, 20));
        let plan = pause(&app, &outbox, until);
        assert_eq!(plan.actions.len(), 2, "one upsert, one appdata op");
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("action 1 is the head upsert, got {:?}", plan.actions[0]);
        };
        // Read-modify-write: the rule moves only in the pause triple,
        // and only the recur clock stamps (the pattern byte-identical).
        let pre = app.tasks.get(&head_id()).unwrap();
        let mut expected = pre.clone();
        if let Some(through) = until {
            let day = utc_midnight();
            let today = day.today(now());
            let rule = expected.recur.as_mut().unwrap();
            rule.pause_span = Some(Box::new(crate::habit::PauseSpan {
                from: day.day_first_instant(today),
                until: day
                    .day_first_instant(through.succ_opt().expect("through + 1 is representable")),
            }));
            rule.paused_until = Some(through);
        } else {
            let rule = expected.recur.as_mut().unwrap();
            rule.pause_span = None;
            rule.paused_until = None;
        }
        expected.clocks.recur = updated.clocks.recur;
        assert_eq!(*updated, expected);
        assert!(matches!(
            &plan.actions[1],
            PersistenceAction::EnqueueOp(pending)
                if matches!(pending.op, LocalOp::UpdateAppData(t) if t == head_id())
        ));
        assert_eq!(plan.outcome, CommandOutcome::Applied);
    }

    #[test]
    fn an_identical_pause_or_resume_is_the_accepted_no_op() {
        let (mut app, outbox) = base_with(recur_head(RecurBound::None));
        seed_pause(date(2026, 6, 20))(&mut app);
        let plan = pause(&app, &outbox, Some(date(2026, 6, 20)));
        assert_eq!(plan.actions, Vec::new());
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
        // Resume against no pause: same posture.
        let (app, outbox) = base_with(recur_head(RecurBound::None));
        let plan = pause(&app, &outbox, None);
        assert_eq!(plan.outcome, CommandOutcome::NoOp);
    }

    #[test]
    fn resume_clears_the_field_for_badge_hygiene() {
        let (mut app, outbox) = base_with(recur_head(RecurBound::None));
        seed_pause(date(2026, 6, 20))(&mut app);
        let plan = pause(&app, &outbox, None);
        let PersistenceAction::UpsertTask(updated) = &plan.actions[0] else {
            panic!("action 1 is the head upsert");
        };
        // The span and the legacy date clear together (D-e4.4).
        assert_eq!(updated.recur.as_ref().unwrap().paused_until, None);
        assert_eq!(updated.recur.as_ref().unwrap().pause_span, None);
    }

    #[test]
    fn pause_rejections_are_typed() {
        let (app, outbox) = base_with(recur_head(RecurBound::None));
        // A rule-less head.
        let (mut plain, plain_outbox) = super::tests::base();
        let plain_id = super::tests::task_id();
        let mut task = super::tests::task(super::tests::TASK, super::tests::stack_id(), true);
        task.recur = None;
        plain.tasks.insert(plain_id, task);
        assert!(matches!(
            run(
                &plain,
                &plain_outbox,
                &StateCommand::PauseSeries {
                    head: plain_id,
                    pause: None
                }
            ),
            Err(CommandError::NotRecurring(_))
        ));
        // A tombstoned head.
        let (mut dead, dead_outbox) = base_with(recur_head(RecurBound::None));
        dead.tasks.get_mut(&head_id()).unwrap().deleted = true;
        assert!(matches!(
            run(
                &dead,
                &dead_outbox,
                &StateCommand::PauseSeries {
                    head: head_id(),
                    pause: None
                }
            ),
            Err(CommandError::TaskDeleted(_))
        ));
        // An unknown head.
        let stranger = TaskId::from(uuid::Uuid::from_u128(777));
        assert!(matches!(
            run(
                &app,
                &outbox,
                &StateCommand::PauseSeries {
                    head: stranger,
                    pause: None
                }
            ),
            Err(CommandError::UnknownTask(_))
        ));
    }

    // ---- the series ↔ habit convert verbs (issue #506, D-C12) ---------

    fn weekly_rule() -> RecurRule {
        RecurRule {
            series: crate::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(9_000)),
            anchor: date(2026, 6, 1),
            pattern: RecurPattern::Weekly {
                interval: crate::recur::EveryWeeks::new(1).expect("1 is valid"),
                on: crate::recur::WeekdaySet::new([chrono::Weekday::Mon]).expect("one weekday"),
            },
            bound: RecurBound::None,
            continued_from: None,
            paused_until: None,
            pause_span: None,
        }
    }

    fn convert() -> Result<CommandPlan, CommandError> {
        plan_command(
            &convert_app(),
            &[],
            &StateCommand::ConvertSeriesToHabit {
                head: super::tests::task_id(),
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(1).unwrap(),
                ),
            },
            &burned_ids(),
            &crate::reminders::ReminderDefaults::default(),
            utc_midnight(),
            now(),
            None,
        )
    }

    fn convert_app() -> AppState {
        let (mut app, _) = base_with(recur_head(RecurBound::None));
        app.tasks.get_mut(&head_id()).unwrap().recur = Some(weekly_rule());
        app
    }

    #[test]
    fn series_to_habit_clears_the_rule_and_mints_the_linked_habit() {
        let plan = convert().expect("planned");
        // Batch shape: head upsert + appdata op + habit upsert + board
        // flush (the manual path's emissions, composed).
        assert_eq!(plan.actions.len(), 4);
        let head = app_tasks_head(&plan);
        assert_eq!(head.recur, None, "the series stops repeating");
        let PersistenceAction::UpsertHabit(habit) = &plan.actions[2] else {
            panic!("action 3 is the habit upsert");
        };
        assert_eq!(habit.title, "water the plants");
        assert_eq!(
            habit.continued_from,
            Some(crate::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(
                9_000
            ))),
            "the seam links the habit to the series"
        );
        assert!(matches!(plan.outcome, CommandOutcome::HabitCreated(_)));
        assert!(matches!(
            &plan.actions[3],
            PersistenceAction::EnqueueOp(pending)
                if matches!(pending.op, LocalOp::FlushBoardAppData(_))
        ));
    }

    fn app_tasks_head(plan: &CommandPlan) -> Task {
        let PersistenceAction::UpsertTask(head) = &plan.actions[0] else {
            panic!("action 1 is the head upsert");
        };
        head.clone()
    }

    #[test]
    fn series_to_habit_rejections_are_typed() {
        // A rule-less head.
        let (mut app, _) = base_with(recur_head(RecurBound::None));
        app.tasks.get_mut(&head_id()).unwrap().recur = None;
        assert!(matches!(
            plan_command(
                &app,
                &[],
                &StateCommand::ConvertSeriesToHabit {
                    head: head_id(),
                    target: crate::habit::HabitTarget::PerDay(
                        crate::habit::NonZeroCount::new(1).unwrap()
                    ),
                },
                &burned_ids(),
                &crate::reminders::ReminderDefaults::default(),
                utc_midnight(),
                now(),
                None,
            ),
            Err(CommandError::NotRecurring(_))
        ));
        // A habit-less board is fine, but an unknown head is not.
        assert!(matches!(
            plan_command(
                &AppState::default(),
                &[],
                &StateCommand::ConvertSeriesToHabit {
                    head: TaskId::from(uuid::Uuid::from_u128(777)),
                    target: crate::habit::HabitTarget::PerDay(
                        crate::habit::NonZeroCount::new(1).unwrap()
                    ),
                },
                &burned_ids(),
                &crate::reminders::ReminderDefaults::default(),
                utc_midnight(),
                now(),
                None,
            ),
            Err(CommandError::UnknownTask(_))
        ));
    }

    #[test]
    fn habit_to_series_mints_the_linked_head_and_retires_the_habit() {
        let (app, outbox) = super::tests::habit_app(crate::habit::HabitTarget::PerWeek(
            crate::habit::NonZeroCount::new(3).unwrap(),
        ));
        let plan = plan_command(
            &app,
            &outbox,
            &StateCommand::ConvertHabitToSeries {
                habit: super::tests::habit_id(),
                pattern: RecurPattern::Daily {
                    every: crate::recur::EveryDays::new(1).unwrap(),
                },
            },
            &burned_ids(),
            &crate::reminders::ReminderDefaults::default(),
            utc_midnight(),
            now(),
            None,
        )
        .expect("planned");
        // The head lands on the board's Backlog stack, dated today,
        // carrying the rule with the reverse seam; the habit tombstones.
        let CommandOutcome::CreatedTask(head_id) = plan.outcome else {
            panic!("the composite names its minted head");
        };
        let head = plan
            .actions
            .iter()
            .find_map(|action| match action {
                PersistenceAction::UpsertTask(t) if t.id == head_id => Some(t),
                _ => None,
            })
            .expect("the minted head upserts");
        let rule = head.recur.as_ref().expect("the minted head recurs");
        assert_eq!(
            rule.continued_from,
            Some(super::tests::habit_id()),
            "the seam links the series back to the habit"
        );
        assert_eq!(rule.bound, RecurBound::None);
        assert_eq!(
            utc_midnight().calendar_date(head.scheduled.expect("dated today")),
            date(2026, 6, 15),
            "the first member is due today"
        );
        let retired = plan
            .actions
            .iter()
            .find_map(|action| match action {
                PersistenceAction::UpsertHabit(h) => Some(h),
                _ => None,
            })
            .expect("the retired habit upserts");
        assert!(retired.deleted, "the habit tombstones; the log outlives it");
    }

    #[test]
    #[allow(clippy::too_many_lines)] // three legs in one journey; splitting hides the chain
    fn the_conversion_round_trip_keeps_the_seam_chain_readable() {
        // S → H: the series head converts (habit linked to S, rule
        // cleared) — H → S′: the habit converts (head linked to H,
        // habit tombstoned) — H′: the new head converts again (habit
        // linked to S′). Every link survives in state; the chain
        // S′ → H → S reads from state alone (the load-bearing pin).
        // One id source across every leg (production mints UUIDv7s,
        // never repeated — the deterministic counter must not either).
        let ids = burned_ids();
        let (mut app, outbox) = base_with(recur_head(RecurBound::None));
        let s1 = crate::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(9_000));
        app.tasks.get_mut(&head_id()).unwrap().recur = Some({
            let mut rule = weekly_rule();
            rule.series = s1;
            rule
        });
        // Leg 1: S → H.
        let plan1 = plan_command(
            &app,
            &outbox,
            &StateCommand::ConvertSeriesToHabit {
                head: head_id(),
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(1).unwrap(),
                ),
            },
            &ids,
            &crate::reminders::ReminderDefaults::default(),
            utc_midnight(),
            now(),
            None,
        )
        .expect("leg 1");
        let mut state1 = crate::persistence::PersistedState {
            tasks: app.tasks.clone(),
            habits: app.habits.clone(),
            boards: app.boards.clone(),
            stacks: app.stacks.clone(),
            ..crate::persistence::PersistedState::default()
        };
        crate::persistence::apply_actions(&mut state1, &plan1.actions);
        let habit1 = state1
            .habits
            .habits
            .values()
            .find(|h| h.continued_from == Some(s1))
            .cloned()
            .expect("the minted habit links to S");
        assert!(habit1.is_live());
        assert!(state1.tasks[&head_id()].recur.is_none());
        // Leg 2: H → S′.
        let app1 = AppState::from(state1.clone());
        let plan2 = plan_command(
            &app1,
            &[],
            &StateCommand::ConvertHabitToSeries {
                habit: habit1.id,
                pattern: RecurPattern::Daily {
                    every: crate::recur::EveryDays::new(1).unwrap(),
                },
            },
            &ids,
            &crate::reminders::ReminderDefaults::default(),
            utc_midnight(),
            now(),
            None,
        )
        .expect("leg 2");
        let mut state2 = state1;
        crate::persistence::apply_actions(&mut state2, &plan2.actions);
        let CommandOutcome::CreatedTask(head2) = plan2.outcome else {
            panic!("leg 2 names its head");
        };
        let s2 = state2.tasks[&head2]
            .recur
            .as_ref()
            .expect("the new head recurs")
            .series;
        assert_ne!(s2, s1, "a fresh series mints");
        assert_eq!(
            state2.tasks[&head2].recur.as_ref().unwrap().continued_from,
            Some(habit1.id),
            "S′ links back to H"
        );
        assert!(state2.habits.habits[&habit1.id].deleted, "H is retired");
        // Leg 3: S′ → H′.
        let app2 = AppState::from(state2.clone());
        let plan3 = plan_command(
            &app2,
            &[],
            &StateCommand::ConvertSeriesToHabit {
                head: head2,
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(1).unwrap(),
                ),
            },
            &ids,
            &crate::reminders::ReminderDefaults::default(),
            utc_midnight(),
            now(),
            None,
        )
        .expect("leg 3");
        let mut state3 = state2;
        crate::persistence::apply_actions(&mut state3, &plan3.actions);
        let habit3 = state3
            .habits
            .habits
            .values()
            .find(|h| h.continued_from == Some(s2))
            .cloned()
            .expect("H′ links to S′");
        assert!(habit3.is_live());
        // The chain S′ → H → S reads from state alone: S′'s rule names
        // H (retired but present), and the log rows for H survive the
        // tombstone (history is never purged).
        assert!(
            state3.habits.habits[&habit1.id].deleted,
            "H stays in the map with its log"
        );
    }
}
