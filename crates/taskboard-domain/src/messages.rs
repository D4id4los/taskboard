// SPDX-License-Identifier: MIT OR Apache-2.0
//! Inter-actor message payloads.
//!
//! Every type here is pure data. The channel-bearing *envelopes* (e.g. a
//! persistence `Flush { reply: oneshot::Sender<()> }` barrier for CLI
//! exit) are declared by the actor crates that own the channels — the
//! domain cannot name `tokio::sync::oneshot::Sender`. All of these travel
//! on `tokio::sync::mpsc`/`broadcast` channels verbatim.

use serde::{Deserialize, Serialize};

use crate::entities::Color;
use crate::habit::{HabitTarget, WindowStart};
use crate::ids::{
    BoardId, ConnectorId, HabitId, JournalId, LabelId, RemoteBoardId, StackId, TaskId,
};
use crate::reminders::ReminderRef;
use crate::remote::{PushOutcome, RemoteBoardSnapshot};
use crate::state::SyncErrorKind;

/// UI/CLI → State Engine command (mpsc payload).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StateCommand {
    /// Create a task in the given stack at the given order.
    CreateTask {
        /// Initial title.
        title: String,
        /// Target stack.
        stack: StackId,
        /// Requested sort order.
        order: i64,
    },
    /// Quick capture (#347, D-V5 v2): `board: None` lands in the
    /// app-global Inbox (the designated board, created unbound on first
    /// capture); `Some(board)` lands in that board's Backlog stack
    /// (created on demand). Never errors on the happy path; title
    /// validation stays at the edges.
    CaptureTask {
        /// The captured thought, verbatim.
        title: String,
        /// `None` = the global Inbox; `Some(board)` = that board's
        /// Backlog.
        board: Option<BoardId>,
    },
    /// Edit task fields (sparse changeset; untouched fields keep clocks).
    UpdateTask {
        /// Task to edit.
        id: TaskId,
        /// The edits.
        changes: TaskChanges,
    },
    /// Complete or reopen a task.
    SetTaskDone {
        /// Task to change.
        id: TaskId,
        /// `true` = complete (stamp now), `false` = reopen.
        done: bool,
    },
    /// Move a task (stack and/or order — one composite intent).
    MoveTask {
        /// Task to move.
        id: TaskId,
        /// Target stack.
        stack: StackId,
        /// Requested sort order.
        order: i64,
    },
    /// Move a task one step up its stack's order (US-14, #1031): the
    /// Today-scope compact-move twin of the habit pair. B3 (2026-11-24,
    /// #1247): the engine resolves the stroke through the same
    /// gap-index reorder law [`StateCommand::TaskReorder`] speaks — up
    /// targets the row above's gap (`position - 1`, the habit pair's
    /// superseded minting law verbatim) and the mover lands **beyond**
    /// the crossed neighbour with a dense renumber; the old
    /// floor-midpoint slot arithmetic (whose width-1 interval pinned
    /// every dense adjacent move to a silent no-op) is retired. A
    /// boundary stroke (already the stack's first live row) is the
    /// typed refusal — never a wrap.
    TaskMoveUp {
        /// Task to move.
        id: TaskId,
    },
    /// Move a task one step down its stack's order (US-14, #1031).
    /// See [`StateCommand::TaskMoveUp`] for the shared semantics; down
    /// targets the gap after the lower neighbour (`position + 2` —
    /// `position + 1` is the mover's own bottom edge, the accepted
    /// in-place no-op). A boundary stroke (already the stack's last
    /// live row) refuses typed.
    TaskMoveDown {
        /// Task to move.
        id: TaskId,
    },
    /// Reorder a task by **gap index** into its stack's live sequence
    /// (`0..=len`, clamped; B3, 2026-11-24, #1247 — the #1198 chunk A1
    /// D1 habit law promoted to THE task-order law): the UI mints
    /// target indices only — the engine resolves the move over the
    /// canonical `(order, id)` row source and renumbers the stack
    /// dense, so dense integer orders can never wedge the verb the
    /// absolute-order [`StateCommand::MoveTask`] mint could. The
    /// mover's own gaps (its position or `position + 1`) are the
    /// accepted no-op. `MoveTask` stays the CLI's verb, the cross-stack
    /// verb, and the undo inverse's payload untouched.
    TaskReorder {
        /// Task to move.
        id: TaskId,
        /// Gap index into the stack's current live sequence.
        target: usize,
    },
    /// Move one or more tasks to a (stack, gap) aim — the ONE move
    /// mint (ruling 39a, 2026-12-03, #1695 + #1355): the UI's pointer
    /// drop, the keyboard confirm and the multi-selection drop all
    /// build this command (`order.rs::move_aim_command` /
    /// `order.rs::move_set_aim_command`), so command equivalence is by
    /// construction and every aim — same-stack, cross-stack, interior,
    /// gap 0, dense — is expressible. The engine resolves the gap over
    /// the target stack's canonical `(order, id)` live rows EXCLUDING
    /// the moved set, splices the set at the clamped gap in payload
    /// order, and renumbers dense. Deliberate leniencies, documented
    /// here and pinned in the tests: dead members are absorbed
    /// (dropped, the rest land), an all-dead `tasks` is the accepted
    /// no-op, `gap` past the end clamps to the append slot, duplicate
    /// members collapse to their first occurrence. `MoveTask` stays
    /// the CLI's absolute verb and the undo inverse's payload;
    /// `TaskReorder` stays as a legacy alias whose arm delegates here
    /// (journal decode compatibility).
    MoveTasksToGap {
        /// The moved tasks in the caller's anchor order (single move =
        /// one member).
        tasks: Vec<TaskId>,
        /// The target stack (same-stack aims included).
        stack: StackId,
        /// Gap index into the target stack's live sequence excluding
        /// the moved set.
        gap: usize,
    },
    /// Delete (tombstone) a task.
    DeleteTask {
        /// Task to delete.
        id: TaskId,
    },
    /// Create a stack at the given order on the named board.
    CreateStack {
        /// Target board.
        board: BoardId,
        /// Stack title.
        title: String,
        /// Requested sort order.
        order: i64,
    },
    /// Rename a stack.
    RenameStack {
        /// Stack to rename.
        id: StackId,
        /// New title.
        new_title: String,
    },
    /// Delete a stack.
    DeleteStack {
        /// Stack to delete.
        id: StackId,
    },
    /// Reorder a stack on the bound board (no-op when the order is
    /// unchanged; pushes as a full-send like [`StateCommand::RenameStack`]).
    MoveStack {
        /// Stack to reorder.
        id: StackId,
        /// Requested sort order within the board.
        order: i64,
    },
    /// Create a label on the named board.
    CreateLabel {
        /// Target board.
        board: BoardId,
        /// Label title.
        title: String,
        /// Label color.
        color: Color,
    },
    /// Edit a label.
    UpdateLabel {
        /// Label to edit.
        id: LabelId,
        /// The edits.
        changes: LabelChanges,
    },
    /// Delete a label.
    DeleteLabel {
        /// Label to delete.
        id: LabelId,
    },
    /// Attach a label to a task.
    AssignLabel {
        /// Task.
        task: TaskId,
        /// Label.
        label: LabelId,
    },
    /// Remove a label from a task.
    UnassignLabel {
        /// Task.
        task: TaskId,
        /// Label.
        label: LabelId,
    },
    /// Create a local board (always mints; titles are not uniqueness
    /// keys). The stand-alone first-run command; carries no outbox op —
    /// server-side creation is the `publish` ceremony's job.
    CreateBoard {
        /// Board title.
        title: String,
        /// Board color (lenient; validated at the CLI boundary).
        color: Color,
    },
    /// Attach the named local board to an existing remote board. The next
    /// pull matches by this binding and merges instead of adopting a
    /// duplicate; the outbox then drains onto the remote board. The
    /// connector tag is the command's (D6-1): the app layer resolves and
    /// guards the name against the configured set; the engine mints the
    /// binding from the command verbatim (config-blind by the topology
    /// rule) and scopes its equality/refusal comparisons to the full
    /// binding.
    BindBoard {
        /// The local board to bind.
        board: BoardId,
        /// The remote board to bind to.
        remote: RemoteBoardId,
        /// The connector that will own the binding.
        connector: ConnectorId,
        /// Publish posture (`publish_on`): after the bind-wipe, enqueue
        /// the create-class ops for every live descendant left unbound,
        /// plus `UpdateBoard` when the board is archived and one
        /// `FlushBoardAppData` when the board holds document-lane
        /// content. `false` (serde default) is today's behaviour
        /// byte-for-byte.
        #[serde(default)]
        upload_local: bool,
    },
    /// Rename the named board's title (accepted no-op when unchanged;
    /// pushes as a full-send when the board is bound).
    RenameBoard {
        /// Target board.
        board: BoardId,
        /// New title.
        title: String,
    },
    /// Set the named board's color (accepted no-op when unchanged; pushes
    /// as a full-send when the board is bound).
    SetBoardColor {
        /// Target board.
        board: BoardId,
        /// The new color (lenient domain value; boundary layers validate).
        color: Color,
    },
    /// Archive or unarchive the named board (one verb, both directions;
    /// accepted no-op when unchanged). Archived boards stay commandable.
    /// Pushes as a full-send when the board is bound.
    SetBoardArchived {
        /// Target board.
        board: BoardId,
        /// `true` = archive, `false` = unarchive.
        archived: bool,
    },
    /// Delete the named board: a local tombstone ceremony that
    /// cascades to its live stacks, tasks, and labels, cancels the
    /// pending ops of the doomed entities, and queues one board-delete
    /// op (uniformly, bound or not — the planner noop-completes an
    /// unbound board's group). Repeat is an accepted no-op.
    DeleteBoard {
        /// The board to delete.
        board: BoardId,
    },
    /// Clear the named board's local content (stacks, tasks, labels,
    /// outbox entries, sync validators, reminder facts) in one
    /// local-only repair action; the board row and the connect session
    /// survive. A bound board re-materializes from the next pull under
    /// fresh local ids. Already-empty is an accepted no-op.
    ResetBoard {
        /// The board to reset.
        board: BoardId,
    },
    /// Snooze a fired reminder occurrence: reschedule it to
    /// `now + postpone` (engine-stamped via the injected clock). The
    /// occurrence is opaque link data — a stale link is inert by map
    /// semantics, so no effective-occurrence check is made.
    SnoozeReminder {
        /// Which reminder was snoozed.
        reminder: ReminderRef,
        /// The occurrence being snoozed.
        occurrence: chrono::DateTime<chrono::Utc>,
        /// How far to push the occurrence out (must be positive).
        postpone: chrono::TimeDelta,
    },
    /// Mute (`true`) or unmute (`false`) all firings of a task. The
    /// overdue banner is unaffected (board truth, not nagging policy).
    SetTaskRemindersMuted {
        /// The task whose firings are muted or unmuted.
        task: TaskId,
        /// `true` = mute, `false` = unmute.
        muted: bool,
    },
    /// Dismiss a fired reminder occurrence (R3): the in-app notification
    /// surface's Dismiss button. The engine stamps `dismissed_at` via its
    /// injected clock; the dismissal is permanent for the occurrence
    /// (there is no un-dismiss), so a repeat is the accepted no-op. Rule
    /// and default refs enqueue the watched task's `UpdateAppData` op —
    /// rule-ref dismissal rows ride the synced `dismissals` document
    /// section (default/adhoc rows stay device-local); adhoc refs enqueue
    /// nothing (alarms do not sync). An unknown reminder ref is a typed
    /// rejection; an unknown/unfired occurrence is accepted idempotently.
    DismissReminder {
        /// Which reminder's notification was dismissed.
        reminder: ReminderRef,
        /// The occurrence being dismissed.
        occurrence: chrono::DateTime<chrono::Utc>,
    },
    /// Add one reminder rule to the task's rule set — unless a rule at
    /// this exact kind already exists, in which case nothing is
    /// planned and the receipt names the surviving rule (the dedup is
    /// sound because `(task, kind)` fully determines *firing*
    /// semantics: a `DueOffset` rule's `occurrence_of` is pure in
    /// `(offset, duedate)`, an `At` rule's occurrence is pure in the
    /// instant; insistence is flavour and never keys the dedup — a
    /// different level of the same kind is a re-create, remove + add).
    /// Legal on a task without a duedate: a `DueOffset` rule arms when
    /// a duedate arrives (occurrence arithmetic is due-anchored); an
    /// `At` rule fires regardless (r4 decision 2).
    AddReminderRule {
        /// The task the rule watches.
        task: TaskId,
        /// Legacy field, kept for the journal/IPC wire: the
        /// due-anchored offset. Read iff `at` is `None` — the payload
        /// is additive, never a rename, so a pre-change journal leaf
        /// keeps decoding at load.
        offset: crate::reminders::ReminderOffset,
        /// The at/in timing input (r4 decision 2). Absent (the serde
        /// default) = the legacy due-offset shape; `At` carries a
        /// minted instant (sub-second is a typed rejection); `In` is
        /// stamped `now + dur` by the engine's injected clock — the UI
        /// never mints instants.
        #[serde(default)]
        at: Option<crate::reminders::AdhocWhen>,
        /// How loudly the rule insists (stamped at creation, immutable
        /// per row).
        insistence: crate::reminders::Insistence,
    },
    /// Remove the named reminder rule (deliveries and snooze links are
    /// pruned by the persistence cascade; the sidecar flush derives the
    /// document tombstone). An unknown rule id is a typed rejection.
    RemoveReminderRule {
        /// The rule to remove.
        rule: crate::ids::ReminderRuleId,
    },
    /// Remove all of the task's explicit reminder rules. Zero existing
    /// rules is an accepted no-op (idempotent repeat).
    ClearReminderRules {
        /// The task whose rules are removed.
        task: TaskId,
    },
    /// Atomic re-target of a Deck-bound board's binding to another
    /// Deck connector (the files-sync-status plan US-10, D-11): the
    /// binding's connector is replaced and the remote id is preserved
    /// verbatim — the ceremony's identity-preservation pin. The
    /// engine validates the binding exists and is Deck-typed (typed
    /// refusal otherwise) and journals the change (the
    /// BindBoard/UnbindBoard family — one reversible step).
    RebindBoard {
        /// The Deck-bound board to re-target.
        board: BoardId,
        /// The target connector (config-minted kebab; the app layer
        /// resolves and guards the name, the engine is config-blind).
        connector: ConnectorId,
        /// The unchanged Deck remote id (preserved verbatim).
        remote: RemoteBoardId,
    },
    /// Detach the named board's remote binding: the board row, its
    /// content, and its queued ops survive (the ops strand honestly and
    /// drain on a re-bind); only the binding and the board's sync-status
    /// row go. Tombstoned boards refuse (the R9c tombstone push needs
    /// the binding until it finalizes); an already-unbound board is an
    /// accepted no-op.
    UnbindBoard {
        /// The board to unbind.
        board: BoardId,
    },
    /// Deterministically merge same-title duplicate entities the bind
    /// ceremony's pull adopted alongside pre-existing local-only rows
    /// (survivor keeps the local id and gains the remote ref; the
    /// duplicate row is neutralized as a ref-less tombstone). Idempotent:
    /// a second pass over settled state is an accepted no-op.
    ReconcileByTitle {
        /// The board whose entities reconcile.
        board: BoardId,
    },
    /// Create a standalone alarm: fires once at the stamped instant,
    /// then dies by settlement (the post-batch prune). Device-local —
    /// no sync op, no sidecar section.
    CreateAdhocAlarm {
        /// The notification title (no task to snapshot a title from).
        label: String,
        /// Absolute instant or engine-stamped duration.
        when: crate::reminders::AdhocWhen,
        /// How loudly the alarm insists (stamped at creation).
        insistence: crate::reminders::Insistence,
    },
    /// Cancel a standalone alarm (its deliveries and snooze links are
    /// pruned by the persistence cascade). An unknown id is a typed
    /// rejection — cancel deletes the row, so a repeat targets nothing.
    CancelAdhocAlarm {
        /// The alarm to cancel.
        alarm: crate::ids::AdhocAlarmId,
    },
    /// Create a break rule: fires when accumulated tracked work since
    /// the last respite-marked entry reaches the threshold (issue
    /// #495). Roaming (#588, D-2/D-3): the rule joins the named board's
    /// synced `break-rules` section and plans the board's flush
    /// trigger. The threshold rides the mint: a zero or negative value
    /// is unrepresentable in the payload.
    CreateBreakRule {
        /// The board the rule roams with. `None` decodes old journal
        /// payloads (the additive-field precedent) and is a typed
        /// rejection at the planner — a decode ghost with no live
        /// path, since break-rule commands are `NotUndoable` and are
        /// never re-planned; live surfaces always send `Some`.
        #[serde(default)]
        board: Option<crate::ids::BoardId>,
        /// The notification title.
        label: String,
        /// The accumulated-work threshold.
        threshold: crate::tracking::WorkThreshold,
        /// How loudly the reminder insists (stamped at creation).
        insistence: crate::reminders::Insistence,
    },
    /// Remove the named break rule (its deliveries, dismissals, and
    /// snooze links are pruned by the persistence cascade). An unknown
    /// id is a typed rejection — cancel deletes the row, so a repeat
    /// targets nothing (the `CancelAdhocAlarm` law).
    DeleteBreakRule {
        /// The rule to remove.
        id: crate::ids::BreakRuleId,
    },
    /// Start tracking the named live task: every open entry closes at the
    /// engine-stamped `now` (the single-global intent — starting anywhere
    /// stops what any device left running), a fresh open entry is minted
    /// (title snapshotted), and the task's currently-active reminder
    /// occurrences are dismissed exactly as `SetTaskDone` dismisses them.
    /// Idempotent repeat: exactly one open entry exists and it is this
    /// task's — the accepted no-op. Unknown/deleted task is a typed
    /// rejection.
    StartTracking {
        /// The task to track.
        task: TaskId,
        /// What the open entry counts as. Default-off: `Work` unless
        /// marked — `Respite` opens the *running break* (`track stop`
        /// closes it like any open entry). Old journal payloads decode
        /// `Work`.
        #[serde(default)]
        kind: crate::tracking::TimeEntryKind,
    },
    /// Close every open entry at the engine-stamped `now`. Nothing open
    /// is the accepted no-op.
    StopTracking,
    /// Start tracking the named live habit (journey plan
    /// 2026-11-24 D-1/D-3, #1305): every open entry — task **or**
    /// habit — closes at the engine-stamped `now` (the single-global
    /// intent extended across subjects), and a fresh open entry is
    /// minted with the habit's title snapshotted (D-4). Kind-less: no
    /// break-reminder consumer exists for habits (adding a kind later
    /// is additive). Idempotent repeat: exactly one open habit entry
    /// exists, it is this habit's, and no task entry runs — the
    /// accepted no-op. Unknown/tombstoned habit is a typed rejection.
    /// Old journal payloads never carry this variant (the additive
    /// enum law).
    StartHabitTracking {
        /// The habit to track.
        habit: HabitId,
    },
    /// Close the named habit's open time entries at the engine-stamped
    /// `now` (D-1: the stop stamps `end = now` unconditionally — the
    /// task stop's skew ruling verbatim; D-4: a tombstoned habit's
    /// open entry stays stoppable — history outlives the habit).
    /// Nothing open is the accepted no-op. Unknown habit is a typed
    /// rejection.
    StopHabitTracking {
        /// The habit whose entries close.
        habit: HabitId,
    },
    /// Log a retroactive, closed entry for the live task. The span must
    /// validate (`end > start`) or the command is a typed rejection.
    /// Never touches the open set (logging yesterday's block while
    /// today's timer runs is legal). Overlaps with other entries are
    /// legal by design.
    LogTime {
        /// The task the block belongs to.
        task: TaskId,
        /// Span start.
        start: chrono::DateTime<chrono::Utc>,
        /// Span end (strictly after `start`).
        end: chrono::DateTime<chrono::Utc>,
        /// What the block counts as. Default-off (`Work`); `Respite`
        /// logs a retroactive break block. Old journal payloads decode
        /// `Work`.
        #[serde(default)]
        kind: crate::tracking::TimeEntryKind,
    },
    /// Adjust an entry's span. Each field is a *change mask*: `None` =
    /// unchanged; there is deliberately no way to clear an `end` — a
    /// *history edit* never resurrects a running timer (ADR 0017, the
    /// surviving law; the structural asymmetry is dead since the
    /// reopen verbs, the 2026-12-15 amendment note). Setting an end on
    /// an open entry closes it. The resulting span must validate; a
    /// mask naming only unchanged values is the accepted no-op.
    /// Entries of soft-deleted tasks stay adjustable (history outlives
    /// the task).
    AdjustTimeEntry {
        /// The entry to adjust.
        id: crate::ids::TimeEntryId,
        /// New start, or unchanged.
        start: Option<chrono::DateTime<chrono::Utc>>,
        /// New end, or unchanged. `None` never *clears* an end — only
        /// the reopen verbs do (the sanctioned resurrection, ADR 0017
        /// amended).
        end: Option<chrono::DateTime<chrono::Utc>>,
        /// New kind, or unchanged — the same change-mask semantics: the
        /// retroactive marking/remarking of history (`None` = unchanged;
        /// the mask rides the existing closed-entry pre-image).
        kind: Option<crate::tracking::TimeEntryKind>,
    },
    /// Delete one entry — globally (the storage/roaming chunk drives a
    /// wire tombstone). An id naming no entry is the accepted no-op: a
    /// synced tombstone may have folded the row away already, making the
    /// local repeat redundant rather than wrong.
    DeleteTimeEntry {
        /// The entry to delete.
        id: crate::ids::TimeEntryId,
    },
    /// Reopen one closed task time entry (the time-storage round's
    /// resurrection verb, parent D9; UX US-1): its stamped end clears
    /// (`end = None` with a **fresh** `end_stamp` — the
    /// tombstone-per-field law, D8's reopen clause) and the entry
    /// becomes the running timer. Every open entry of BOTH families
    /// (task **and** habit) closes at the same engine `now` first —
    /// the [`StateCommand::StartTracking`] close-all law, R-5; the
    /// target cannot be among them (an already-open target is the
    /// typed no-op, the idempotent-repeat law). An id naming no entry
    /// is the accepted no-op (the [`StateCommand::DeleteTimeEntry`]
    /// absent law: a synced fold may have removed the row underneath
    /// the selector). The undo inverse restores the closed row exactly
    /// — values AND stamps — through the synthesis-only
    /// [`StateCommand::RestoreTimeEntryVerbatim`]; the close-all rows'
    /// closures are separate facts the undo never resurrects.
    ReopenTimeEntry {
        /// The closed entry to reopen.
        id: crate::ids::TimeEntryId,
    },
    /// The habit-side twin of [`StateCommand::ReopenTimeEntry`] (UX
    /// US-2; there is no GUI list surface for habit time entries — the
    /// CLI is the path): the same close-all across families, the same
    /// fresh `end_stamp`, the same undo posture through
    /// [`StateCommand::RestoreHabitTimeEntryVerbatim`].
    ReopenHabitTimeEntry {
        /// The closed habit time entry to reopen.
        id: crate::ids::HabitTimeEntryId,
    },
    /// Pause (`pause = Some`) or resume (`pause = None`) a recurring
    /// series (issue #506, D-C10; the time-storage reshape, parent
    /// D19): the covered members — those whose whole member window
    /// lies inside the span (D18) — do not exist (no miss, no credit).
    /// The adapter resolves both span instants through its calendar
    /// ([`crate::habit::PlannedPause`]); the engine derives the legacy
    /// through-date leg at every write and stamps the triple under the
    /// ONE `clocks.recur` leg (D20). Read-modify-write inside the
    /// planner: only the pause triple moves on the current rule, never
    /// a whole-rule replace from the client (a concurrent pattern edit
    /// cannot be clobbered). An unchanged span (value-equal, both
    /// `None` included) is the accepted no-op. A rule-less or
    /// tombstoned head is a typed rejection. Serde: `#[serde(default)]`
    /// — an old `until`-shaped payload decodes pause-less (the leg is
    /// replaced, not added); new payloads on old builds do not decode
    /// (the standing no-downgrade posture).
    PauseSeries {
        /// The recurring head whose series pauses.
        head: TaskId,
        /// The commanded span; `None` resumes (the cancel-vs-resume
        /// single leg).
        #[serde(default)]
        pause: Option<crate::habit::PlannedPause>,
    },
    /// One-click series → habit conversion (issue #506, D-C12's verb):
    /// mints a habit on the head's board linked to the series
    /// (`continued_from` — the §4.7 seam), and stops the series by
    /// clearing the head's rule (§3.7 "stop repeating" — the head
    /// remains an ordinary task; its history stays). The guided flow
    /// feeds `target` (the preset chips' quota); the planner composes
    /// what the manual two-step path would, as one journaled command.
    /// A rule-less head is a typed rejection.
    ConvertSeriesToHabit {
        /// The recurring head whose series converts.
        head: TaskId,
        /// The habit quota the minted habit carries.
        target: crate::habit::HabitTarget,
    },
    /// One-click habit → series conversion (issue #506, D-C12's verb):
    /// mints an ordinary task head in the habit's board's Backlog stack
    /// (created on demand — the capture precedent) carrying a rule
    /// whose `continued_from` names the habit (the seam, reverse
    /// direction), then tombstones the habit — the log outlives the
    /// tracker, history is never purged. The retired habit's visible
    /// history lives in the log itself (D-3: no series-side streak
    /// union exists to read it into).
    ConvertHabitToSeries {
        /// The habit that converts.
        habit: HabitId,
        /// The series' interval grammar.
        pattern: crate::recur::RecurPattern,
    },
    /// Create a habit tracker on the live board: the payload carries no
    /// order (the planner appends, D-H11) and no conversion link (the
    /// §4.7 seam links an already-created pair only, D-H7a). Zero quotas
    /// are unrepresentable — the target rides the mint.
    CreateHabit {
        /// The owning board (must be live).
        board: BoardId,
        /// Display title.
        title: String,
        /// The quota per period.
        target: crate::habit::HabitTarget,
    },
    /// Edit a habit's fields (sparse changeset; untouched fields keep
    /// clocks). The target may change kind freely — former-kind log rows
    /// stay in the map but become analytically inert (D-H12).
    UpdateHabit {
        /// Habit to edit.
        habit: HabitId,
        /// The edits.
        changes: HabitChanges,
    },
    /// Reorder a habit in its board's list (the `MoveTask` precedent;
    /// the engine renumbers dense after applying). Identical order is
    /// the accepted no-op.
    MoveHabit {
        /// Habit to move.
        habit: HabitId,
        /// Requested sort order.
        order: i64,
    },
    /// Reorder a habit by **gap index** into its board's live
    /// sequence (`0..=len`, clamped; #1198 chunk A1 D1): the UI mints
    /// target indices only — the engine resolves the move over the
    /// canonical `(order, id)` row source and renumbers the section
    /// dense, so dense integer orders can never wedge the verb the
    /// absolute-order [`StateCommand::MoveHabit`] mint could. The
    /// mover's own gaps (its position or `position + 1`) are the
    /// accepted no-op. `MoveHabit` stays the CLI's verb (and the
    /// undo inverse's payload) untouched.
    HabitReorder {
        /// Habit to move.
        habit: HabitId,
        /// Gap index into the section's current live sequence.
        target: usize,
    },
    /// Log one occurrence of the habit: exactly one increment into the
    /// window the attribution picks ([`taskboard_domain::habit::log_window`]
    /// — the natural window, or the previous one under the surplus-
    /// repairs rule). Never a no-op: every invocation is +1 by design
    /// (count habits). The receipt names the window the increment landed
    /// in — user-visible feedback, not silent repair.
    LogHabit {
        /// The habit to count against.
        habit: HabitId,
    },
    /// Audited correction of one window's count (set, overwrite, or
    /// backdate — this is the explicit valve the automatic path never
    /// uses). The window must be a canonical period start of the habit's
    /// *current* target kind or the command is a typed rejection. A count
    /// of 0 is legal (an emptied window keeps its row, honestly clocked).
    AdjustHabitLog {
        /// The habit whose window is corrected.
        habit: HabitId,
        /// The canonical window to correct.
        window: WindowStart,
        /// The corrected count.
        count: u32,
    },
    /// Mark the habit's **current canonical window** skipped (the typed
    /// planned skip, issue #955): one typed `Skip` mark event mints and
    /// the posture derives skipped (Ruling B) — the streak walk treats
    /// the window as transparent — neither counts nor breaks. R-4: skip targets the
    /// current window only (past windows are the audited `AdjustHabitLog`
    /// valve's); R-5: skip is period-grain, one mark per canonical
    /// window. Window minted planner-side via
    /// `WindowStart::of_period(kind, day.today(now))` — the `LogHabit`
    /// posture. A window already marked is the accepted no-op. The
    /// journal entry carries the prior row shape as its pre-image, so
    /// the skip pops via the global undo line.
    SkipHabit {
        /// The habit whose current window is skipped.
        habit: HabitId,
    },
    /// Clear the typed skip mark on the habit's current canonical
    /// window (the skip's undo inverse). A window without the mark is
    /// the accepted no-op; the row's count is untouched — the mark
    /// flips, never the counted history.
    UnskipHabit {
        /// The habit whose current window's mark clears.
        habit: HabitId,
    },
    /// Tombstone one habit event by id (the #1519 exact inverse's
    /// synthesis verb — the `RestoreTask` catalogue precedent: planned
    /// by the undo synthesis, never surfaced as a UI/CLI verb). An
    /// absent id is the typed `UnknownHabitEvent` rejection. The
    /// receipt is bare `Applied`.
    TombstoneHabitEvent {
        /// The event to tombstone.
        event: crate::habit_event::HabitEventId,
    },
    /// Restore one habit event row verbatim — including its tombstone
    /// state (the #900 verbatim-resurrect precedent at event grain;
    /// the adjust pre-image's restore payload). Catalogue verb only
    /// (never a UI/CLI surface): the receipt is bare `Applied`.
    RestoreHabitEvent {
        /// The verbatim row to restore.
        event: crate::habit_event::HabitEvent,
    },
    /// Restore one task time entry row **verbatim** — values AND
    /// field stamps, nothing re-derived (the #900 verbatim law at row
    /// grain: a re-stamp would forge a different stored fact).
    /// Synthesis-only (the [`StateCommand::RestoreHabitEvent`]
    /// catalogue posture — planned by the undo machinery, never a
    /// UI/CLI surface): the reopen's undo inverse and the
    /// close-by-adjust inverse ride it, because neither the
    /// [`StateCommand::AdjustTimeEntry`] mask (structurally cannot
    /// express "clear an end") nor a re-planned
    /// [`StateCommand::ReopenTimeEntry`] (would mint a fresh stamp)
    /// can restore the pre-row byte-exactly. The row-present guard is
    /// an update-restore posture: the payload rewrites a row that
    /// exists.
    RestoreTimeEntryVerbatim {
        /// The verbatim row to restore (stamps included).
        entry: Box<crate::tracking::TimeEntry>,
    },
    /// The habit-side twin of [`StateCommand::RestoreTimeEntryVerbatim`]
    /// (the reopen's undo inverse over `app.habits.time_log`; the same
    /// verbatim law, the same synthesis-only catalogue posture).
    RestoreHabitTimeEntryVerbatim {
        /// The verbatim row to restore (stamps included).
        entry: Box<crate::habit_time::HabitTimeEntry>,
    },
    /// Restore one habit's pause triple — the span, the legacy
    /// through-date, and the pause clock — exactly as captured
    /// (field-scoped, never the whole row: a whole-row verbatim upsert
    /// would revert concurrent non-pause field edits the per-field
    /// clock guards protect). Synthesis-only (the
    /// [`StateCommand::RestoreHabitEvent`] catalogue posture — planned
    /// by the undo machinery, never a UI/CLI surface); **no
    /// validation** — the restore posture: an undo is not a forward
    /// intent, and the no-backdating floor is a forward law that would
    /// otherwise refuse restoring every aged active posture.
    RestoreHabitPause {
        /// The habit whose pause triple restores.
        habit: HabitId,
        /// The restored span (`None` = the pre-pause resume posture).
        pause: Option<crate::habit::PauseSpan>,
        /// The restored legacy through-date.
        paused_until: Option<chrono::NaiveDate>,
        /// The restored pause clock (byte-exact, including the pre's
        /// clock — a fresh stamp would forge a different stored fact,
        /// the #900 law).
        clock: chrono::DateTime<chrono::Utc>,
    },
    /// Pause a habit over a commanded span (the `PauseSeries` twin,
    /// issue #958; the time-storage reshape, parent D19): covered
    /// windows are transparent in the streak walk (no miss, no
    /// credit) and the tracker nudge disarms while the span contains
    /// now (a scheduled pause keeps nudges armed until its start
    /// instant). The adapter resolves both span instants through its
    /// calendar ([`crate::habit::PlannedPause`]); the engine derives
    /// the legacy through-date leg at every write and stamps the
    /// triple under the ONE `clocks.paused_until` leg (D20).
    /// Read-modify-write on the field only (the `PauseSeries`
    /// posture); `None` resumes (badge hygiene); an unchanged span
    /// (value-equal, both `None` included) is the accepted no-op. A
    /// `until > from` span or a backdated start is the typed
    /// [`crate::command::CommandError::InvalidPauseSpan`] /
    /// [`crate::command::CommandError::PauseStartInThePast`]. Serde:
    /// `#[serde(default)]` — an old `until`-shaped payload decodes
    /// pause-less; new payloads on old builds do not decode (the
    /// standing posture).
    PauseHabit {
        /// The habit to pause.
        habit: HabitId,
        /// The commanded span; `None` resumes (the cancel-vs-resume
        /// single leg).
        #[serde(default)]
        pause: Option<crate::habit::PlannedPause>,
    },
    /// Delete (tombstone) a habit. The log is never touched — history
    /// outlives the tracker. A repeat is the accepted no-op.
    DeleteHabit {
        /// Habit to delete.
        habit: HabitId,
    },
    /// Record one reflection entry (DR-7 D-J6). The row stores the
    /// journaling instant (`at = now`); the reviewed window derives at
    /// read on the reading device's calendar (`entry_window`) — the
    /// caller-supplied `day`/`window` legs are GONE (chunk 2, D-e3:
    /// they were walk-supplied caller data the mint ignored). An empty
    /// record (no text ∧ no attributes) is the accepted no-op.
    /// Device-local: never enqueues an outbox op of any kind. Old
    /// payloads carrying the removed legs decode (serde ignores
    /// unknown fields; new payloads on old builds do not — the
    /// standing no-downgrade posture).
    RecordReflection {
        /// The reviewed window's cadence.
        cadence: crate::reflection::ReviewCadence,
        /// The free-text body (may be empty).
        text: String,
        /// The mood mint input (`Some(1..=5)`); the planner mints — bad
        /// numbers are typed rejections, never clamps.
        mood: Option<u8>,
        /// The energy mint input.
        energy: Option<u8>,
        /// The curated health flags (typed — an unknown name cannot
        /// reach the planner).
        flags: std::collections::BTreeSet<crate::reflection::HealthFlag>,
    },
    /// Edit one reflection entry. Every slot is a change mask (`None` =
    /// unchanged); the rating slots are double-Options (`Some(None)` =
    /// clear, `Some(Some(v))` = set, minted at the planner — bad numbers
    /// are typed rejections, never clamps). Flags move by delta
    /// (`flags_add`/`flags_remove`), never whole-set replace — a
    /// fat-fingered edit cannot wipe the flag set. Text `Some("")` is
    /// the legal clear. All-unchanged is the accepted no-op (clocks
    /// untouched). A tombstoned target is the accepted no-op.
    UpdateReflection {
        /// The entry to edit.
        id: crate::ids::ReflectionId,
        /// The new text, or unchanged.
        text: Option<String>,
        /// The mood change mask.
        #[serde(
            default,
            deserialize_with = "deserialize_double_option",
            skip_serializing_if = "Option::is_none"
        )]
        mood: Option<Option<u8>>,
        /// The energy change mask.
        #[serde(
            default,
            deserialize_with = "deserialize_double_option",
            skip_serializing_if = "Option::is_none"
        )]
        energy: Option<Option<u8>>,
        /// Flags to add to the set (the delta's positive half; empty by
        /// default so old payloads decode clean).
        #[serde(default)]
        flags_add: std::collections::BTreeSet<crate::reflection::HealthFlag>,
        /// Flags to remove from the set (the delta's negative half).
        #[serde(default)]
        flags_remove: std::collections::BTreeSet<crate::reflection::HealthFlag>,
    },
    /// Tombstone one reflection entry in place (the row survives;
    /// DR-7 D-J2). A repeat on an already-deleted entry is the accepted
    /// no-op; an unknown id is a typed rejection (decision P-6 — the
    /// device-local family has no sync fold that could have removed a
    /// row underneath a selector, so absence is a genuine user error).
    DeleteReflection {
        /// The entry to tombstone.
        id: crate::ids::ReflectionId,
    },
    /// Undo the line head's journaled command (ADR 0019). Engine-routed:
    /// the journal wrapper plans it (`plan_undo`) before the ordinary
    /// catalogue sees it — a direct dispatch is a typed rejection, not a
    /// silent fall-through. The undo line survives restarts.
    Undo,
    /// Redo the head's most recent child (greatest `(created_at, id)` —
    /// the D5 editor rule). Engine-routed symmetric to [`StateCommand::Undo`].
    ///
    /// `consent` gates the OD-3 re-arm (wave-1 #357/#980; target pinning
    /// #1659): a redo target that is a `DeleteBoard` entry re-arms the
    /// forward ceremony's consent — `RedoConsent::None` refuses typed
    /// (`RedoConfirmationRequired`, nothing dispatched, the redo entry
    /// stays on the stack), `RedoConsent::Confirmed` is single-shot CLI
    /// consent (`--confirm`), and `RedoConsent::ForEntry(entry)` pins
    /// consent to the exact journal entry the UI strip named (refusing
    /// typed with `RedoTargetMismatch` if the redo head moved before
    /// confirm). Never persisted.
    Redo {
        /// Informed consent for a destructive re-delete (OD-3, #1659).
        #[serde(default)]
        consent: RedoConsent,
    },
    /// Undo the line head's journaled command, but only if it touched
    /// `board` (issue #355): the strict frontier rule — the head is
    /// checked, never skipped past, so an out-of-scope (or untagged)
    /// head refuses typed (`NothingToUndoForBoard`) instead of being
    /// walked around. Engine-routed like [`StateCommand::Undo`];
    /// never persisted.
    UndoOnBoard {
        /// The board whose scope the undo answers to.
        board: BoardId,
    },
    /// Redo the greatest `(created_at, id)` child of the head whose
    /// journal entry is tagged with `board` (issue #355): the D5
    /// editor rule narrowed to one board's tag — siblings are
    /// alternative continuations, so selecting among the in-scope
    /// children is the existing freedom, not a new semantics.
    /// Engine-routed symmetric to [`StateCommand::UndoOnBoard`];
    /// never persisted.
    RedoOnBoard {
        /// The board whose scope the redo answers to.
        board: BoardId,
        /// Informed consent for a destructive re-delete (OD-3, #1659,
        /// see [`StateCommand::Redo`]).
        #[serde(default)]
        consent: RedoConsent,
    },
    /// Jump the undo line back to a named journal entry (UF2, #353):
    /// the branch-picker's ancestor verb. Engine-routed like
    /// [`StateCommand::Undo`] — the journal wrapper plans it (a bounded
    /// walk of the existing `plan_undo` planner: one command, N
    /// internal steps, each step's D-U2 pushed/retract behaviour
    /// applied per entry) before the ordinary catalogue sees it. The
    /// head lands exactly on `target`; the walk's receipt names the
    /// final entry it undid. Typed refusals: `TargetNotInLine` (the id
    /// is not an ancestor of the current head — a stale picker row
    /// after an intervening edit), plus the planners' own refusals
    /// surfaced unchanged. Never persisted.
    UndoTo {
        /// The journal entry the head must land on.
        target: JournalId,
    },
    /// Redo down a chosen branch (UF2, #353): the branch-picker's
    /// sibling verb — the one thing repeated `Redo` (the D5
    /// greatest-child rule) cannot express. Engine-routed like
    /// [`StateCommand::Redo`]: the walk first undoes back to the
    /// target's fork (the deepest common ancestor of the head and the
    /// target — the §7 law "undo to the fork, then redo down the
    /// chosen sibling"), replans the forward intents along the
    /// fork→target path, then keeps the greatest-child walk going to
    /// the branch's tip — the head lands on the tip and the receipt
    /// names it. `TargetNotInLine` when the target shares no fork with
    /// the head (a stale picker row); the planners' refusals surface
    /// unchanged. Never persisted.
    RedoTo {
        /// The journal entry naming the chosen branch.
        target: JournalId,
        /// Informed consent for a destructive re-delete (OD-3, #1659,
        /// see [`StateCommand::Redo`]) — a delete entry mid-walk re-arms
        /// the same way (the picker is an offer surface, not a consent
        /// surface).
        #[serde(default)]
        consent: RedoConsent,
    },
    /// Resurrect one tombstoned task from a journal pre-image — the
    /// inverse *instrument* of `DeleteTask`'s undo (ADR 0019 §11), not a
    /// v1 user surface. Three cases: pending delete op ⇒ retraction
    /// (`FailOp`, no new op — the server never knew); pushed delete ⇒
    /// resurrect with a fresh create op (Deck undelete is re-POST;
    /// remote identity churns, honestly); never-pushed unbound ⇒ local
    /// resurrect. A live target is the accepted no-op; an unknown id is
    /// a typed rejection.
    RestoreTask {
        /// The tombstoned task to resurrect.
        id: TaskId,
        /// The pre-image entity the journal recorded at delete time; its
        /// values ride back verbatim, only the tombstone clock refreshes.
        resurrect: Box<crate::entities::Task>,
    },
    /// User-visible refresh request; the engine forwards it to the sync
    /// actor.
    RequestSync,
    /// Replace the engine's live settings wholesale (round-5 chunk 5,
    /// D-5.2): the app lane mints the full snapshot from the freshly
    /// proven config file after every per-field commit. Never
    /// journaled, never persisted (the file overlay is the store); the
    /// engine applies, publishes, and announces
    /// [`SystemEvent::SettingsChanged`]. A value, not a patch — no
    /// partial-update variant exists by design.
    ///
    /// The snapshot rides a `Box` (#1944, the time-storage chunk-2
    /// D-e1): `SettingsSnapshot` was the enum's largest unboxed payload
    /// and kept every `StateCommand`-shaped value at its size on the
    /// UI's dispatch path. Serde-transparent (`Box<T>` serializes as
    /// `T`); the variant is never journaled and never persisted, so
    /// the boxing has zero persisted-format impact.
    UpdateSettings {
        /// The already-minted snapshot (no raw strings cross here).
        settings: Box<crate::settings::SettingsSnapshot>,
    },
    /// Publishes one local roam-set write into the roaming settings
    /// home (the #701 publish path, US-7 — Q1 ruled two-way): the app
    /// lane stamps `clock` fresh at the settings write port via its
    /// injected `Clock` and dispatches per changed key; the engine
    /// folds the row through the landed per-key LWW
    /// ([`taskboard_domain::import_settings`], ties-to-import),
    /// persists via the landed `UpsertRoamingSetting` batch, and
    /// publishes — the store-and-forward posture carries it to the
    /// fleet. An equal-value or clock-stale publish is the fold's
    /// silent no-op (`NoOp` receipt, no batch, no write, no publish).
    /// Never journaled, never persisted as a command (the
    /// `UpdateSettings` boxing precedent): the engine's special arm
    /// handles it before the planner; the row's persistence is the
    /// home's own upsert, not a command record.
    PublishRoamingSetting {
        /// The written value (its variant names the roam-set key).
        value: crate::settings::RoamingSettingValue,
        /// The write clock the app lane stamped at the write port.
        clock: chrono::DateTime<chrono::Utc>,
    },
    /// Restore a tombstoned stack (the #356 recovery surface,
    /// `RestoreTask`'s stack-shaped sibling). Forward verb: the **stack
    /// entity only** — tasks tombstoned by an old `DeleteStack` cascade
    /// are *not* resurrected here (deliberate leniency: each tombstone
    /// keeps its own `RestoreTask` recovery path; the combined
    /// stack+members surface is the `DeleteStack` *undo* inverse). The
    /// three-case planner mirrors `RestoreTask` verbatim: a pending
    /// `DeleteStack` op retracts (`FailOp`, no new op); a pushed/bound
    /// stack re-POSTs as a `CreateStack` op (identity churn is the
    /// honest price, D-U2); otherwise a local resurrect. A live target
    /// is the accepted no-op; an unknown id is a typed rejection.
    RestoreStack {
        /// The tombstoned stack to resurrect.
        id: StackId,
    },
    /// Resurrect one tombstoned label (the #901 restore-family verb,
    /// `RestoreStack`'s label-shaped sibling). The three-case planner
    /// mirrors `RestoreTask` verbatim: a pending `DeleteLabel` op
    /// retracts (`FailOp`, no new op); a pushed/bound label re-POSTs as
    /// a `CreateLabel` op (identity churn is the honest price, D-U2);
    /// otherwise a local resurrect. The resurrected label keeps its
    /// pre-tombstone values verbatim with a fresh tombstone clock. The
    /// entity-death-dominance membership removals stay removed — each
    /// membership's recovery surface is the ordinary `AssignLabel`
    /// verb. A live target is the accepted no-op; an unknown id is a
    /// typed rejection.
    RestoreLabel {
        /// The tombstoned label to resurrect.
        id: LabelId,
    },
    /// Re-materialize one hard-deleted time entry from a verbatim
    /// payload (the #901 restore-family verb; payload-carrying because
    /// the row is gone — the `RestoreTask { id, resurrect }`
    /// precedent). The planner stamps nothing and restores the payload
    /// verbatim; a present *different* row with the same id is a typed
    /// refusal (ids are minted once — a same-id row is divergence,
    /// never clobbered); a gone owner task is a typed rejection.
    RestoreTimeEntry {
        /// The deleted entry to restore, verbatim.
        entry: Box<crate::tracking::TimeEntry>,
    },
    /// Resurrect one tombstoned habit (the #901 restore-family verb).
    /// Tombstone-only delete means an id-only verb: the habit flips
    /// live with pre-tombstone values verbatim and a fresh tombstone
    /// clock; the log is never touched (D26 — history outlives the
    /// tracker). No pending/pushed split: the delete roams the board
    /// flush (D-H9), so the restore is `UpsertHabit` + board flush. A
    /// live target is the accepted no-op; an unknown id is a typed
    /// rejection.
    RestoreHabit {
        /// The tombstoned habit to resurrect.
        id: HabitId,
    },
    /// Restore a whole tombstone roster in ONE undoable journal fact
    /// (#1345, the bulk confirm's verb): the confirm resurrects every
    /// id at once and the journal captures the rows' pre-images as one
    /// bundle, so ONE `Undo` re-deletes the roster the bulk created —
    /// unlike N × [`StateCommand::RestoreHabit`], each its own undo
    /// step. Ids that are not tombstoned restore nothing (their leg is
    /// the accepted no-op); an empty roster is the whole-verb no-op.
    /// The journal/undo law rides the single-row restore verbatim
    /// (pre-images in, re-delete inverses out — N rows, one fact).
    RestoreHabitsBulk {
        /// The tombstoned habits to resurrect (the roster).
        ids: Vec<HabitId>,
    },
    /// The labels twin of [`StateCommand::RestoreHabitsBulk`] (#1345):
    /// the labels overlay's restore-all confirm as one journal fact.
    RestoreLabelsBulk {
        /// The tombstoned labels to resurrect (the roster).
        ids: Vec<LabelId>,
    },
    /// Re-materialize one hard-deleted time entry **from the journal's
    /// own pre-image** (the zero-input restore, the undo-family
    /// amendment D-5 of 2026-11-23): `from` names the journaled
    /// `DeleteTimeEntry` entry whose captured
    /// `PreImage::TimeEntry { before: Some(row) }` is the verbatim
    /// payload. The wrapper is journal-addressed — it plans only
    /// through [`crate::undo::plan_journaled_command`] (the engine's
    /// one journaled entry point); a direct `plan_command` route is the
    /// typed [`crate::command::CommandError::RestoreFromJournalOutsideLine`].
    /// The resolved row rides the existing payload-carrying
    /// `RestoreTimeEntry { entry }` internally — the single write path,
    /// serde-pinned (#993) and unchanged; **no payload crosses any
    /// surface** (surfaces pick a journal id and confirm, nothing
    /// more). Typed refusals: unknown journal id (evicted beyond the
    /// retention ring — the honest bound), not-a-delete entry,
    /// `before: None`. Undoing it re-deletes (the #1187 law — the
    /// journaled `PreImages` of the restore's own writes).
    RestoreTimeEntryFromJournal {
        /// The journaled `DeleteTimeEntry` entry to restore from.
        from: crate::ids::JournalId,
    },
}

/// Informed consent for a destructive redo (OD-3, wave-1 #357/#980;
/// target pinning #1659):
/// - [`RedoConsent::None`]: no consent — a `DeleteBoard` redo refuses
///   typed with [`crate::command::CommandError::RedoConfirmationRequired`];
///   non-delete entries replan normally.
/// - [`RedoConsent::Confirmed`]: blanket consent from a single-shot CLI
///   `--confirm` invocation (or `RedoTo`, whose `target` already pins
///   the branch).
/// - [`RedoConsent::ForEntry`]: consent pinned to the exact journal
///   entry the UI's re-armed strip named. On a bare `Redo` /
///   `RedoOnBoard`, if the head's greatest in-scope child is no longer
///   that entry at commit time (a cross-lane head move between arming
///   and confirm), the engine refuses typed with
///   [`crate::command::CommandError::RedoTargetMismatch`] without
///   re-planning.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RedoConsent {
    /// No destructive-redo consent (the default).
    #[default]
    None,
    /// Single-shot blanket consent (CLI `--confirm`).
    Confirmed,
    /// Consent pinned to one exact journal entry (UI consent strip).
    ForEntry(JournalId),
}

impl RedoConsent {
    /// Whether this consent permits re-deleting for `entry`.
    #[must_use]
    pub fn permits(self, entry: JournalId) -> bool {
        match self {
            Self::None => false,
            Self::Confirmed => true,
            Self::ForEntry(expected) => expected == entry,
        }
    }
}

/// Sparse task edit: `None` = untouched, `Some(_)` = set. Stamp the
/// matching field clock only for `Some` entries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskChanges {
    /// New title.
    pub title: Option<String>,
    /// New description.
    pub description: Option<String>,
    /// New due date; `Some(None)` clears it, `None` leaves it untouched.
    /// The inner layer survives serde: an explicit `null` deserializes to
    /// `Some(None)` (clear), an absent field to `None` (untouched).
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub duedate: Option<Option<chrono::DateTime<chrono::Utc>>>,
    /// New scheduled start; `Some(None)` clears it, `None` = untouched.
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub scheduled: Option<Option<chrono::DateTime<chrono::Utc>>>,
    /// New effort estimate; `Some(None)` clears it, `None` = untouched.
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub effort: Option<Option<crate::entities::Effort>>,
    /// New importance; `Some(None)` clears it, `None` = untouched.
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub importance: Option<Option<crate::entities::Importance>>,
    /// New urgency; `Some(None)` clears it, `None` = untouched.
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub urgency: Option<Option<crate::entities::Urgency>>,
    /// New recurring-series rule; `Some(None)` detaches the series,
    /// `None` = untouched.
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub recur: Option<Option<crate::recur::RecurRule>>,
    /// New task kind; `Some(None)` resets to the `Standard` default,
    /// `None` = untouched.
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub kind: Option<Option<crate::entities::TaskKind>>,
    /// New archived flag.
    pub archived: Option<bool>,
}

/// Deserializes `T` into `Some(Some(T))`, preserving an explicit `null`
/// as `Some(None)` — needed for the clear-vs-untouched distinction.
#[allow(clippy::option_option)] // clear (`Some(None)`) vs untouched (`None`)
fn deserialize_double_option<'de, T, D>(de: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Deserialize::deserialize(de).map(Some)
}

/// Sparse habit edit: `None` = untouched, `Some(_)` = set (the
/// `TaskChanges` discipline). Stamp the matching field clock only for
/// `Some` entries; `continued_from` stamps nothing (seam data, D-H7a).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HabitChanges {
    /// New title.
    pub title: Option<String>,
    /// New description (the `TaskChanges.description` shape verbatim:
    /// plain single option — `Some("")` clears, `None` = untouched;
    /// no clear-vs-untouched ambiguity).
    pub description: Option<String>,
    /// New quota (count *and* period kind may change).
    pub target: Option<HabitTarget>,
    /// New display anchor chip; `Some(None)` clears it, `None` =
    /// untouched. The inner layer survives serde: an explicit `null`
    /// deserializes to `Some(None)` (clear), an absent field to `None`
    /// (untouched).
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub anchor_time: Option<Option<chrono::NaiveTime>>,
    /// New display/nudge anchor day (O-1 option b); `Some(None)`
    /// clears it, `None` = untouched — the `anchor_time` test twin.
    /// A variant mismatched to the target kind is inert at read time
    /// (documented leniency at
    /// [`crate::habit::AnchorDay`]); the CLI refuses mismatches at
    /// parse time, the domain does not police it.
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub anchor_day: Option<Option<crate::habit::AnchorDay>>,
    /// The scheduled weekdays *inside* a weekly/monthly canonical
    /// window (HF4, R-6). **Plain single option** — a set replaces the
    /// stored one wholesale; clearing means the *full seven-day set*
    /// ("no schedule" and "every day" are one posture for a
    /// weekly/monthly habit; the empty set is unmintable). The planner
    /// refuses the field on a `PerDay` habit with a typed rejection —
    /// the field would be inert there (R-6), and inert writes are not
    /// accepted (no validate-and-forget).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduled_days: Option<crate::habit::WeekdaySet>,
    /// The habit's reminder override (HF4, #959); `Some(None)` clears
    /// it, `None` = untouched — the `anchor_time` test twin. An
    /// override does not require an `anchor_time` (the override's own
    /// `time` field is the fallback time-of-day).
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub reminder: Option<Option<crate::habit::HabitReminderOverride>>,
    /// The §4.7 conversion seam's write path: `Some(Some(series))`
    /// links, `Some(None)` unlinks, `None` = untouched. Settable only
    /// here — create never mints a link, and the field carries no clock
    /// slot (D-H7a).
    #[serde(
        default,
        deserialize_with = "deserialize_double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub continued_from: Option<Option<crate::ids::SeriesId>>,
    /// New target board (#1766 D1). **Plain single option**, NOT the
    /// `anchor_time`/`reminder` double-option twin: a board is
    /// reassigned, never cleared — `None` = untouched, `Some(to)` =
    /// move. The planner refuses a non-live target typed
    /// (`CommandError::HabitBoardNotLive`) before any plan exists, and
    /// stamps `clocks.board`/`clocks.order` and appends the order on
    /// the target board on change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board: Option<crate::ids::BoardId>,
}

/// Sparse label edit: `None` = untouched.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelChanges {
    /// New title.
    pub title: Option<String>,
    /// New color.
    pub color: Option<Color>,
}

/// Global system notification (broadcast payload). `NetworkLost`/
/// `NetworkRestored` are the all-down authority's vocabulary (the
/// app-layer counting task); the per-connector variants are each sync
/// actor's own episode report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SystemEvent {
    /// Network connectivity lost (every configured connector down —
    /// emitted by the app-layer authority).
    NetworkLost,
    /// Network connectivity restored (the first connector back —
    /// emitted by the app-layer authority).
    NetworkRestored,
    /// One connector's transport failed (its offline episode began).
    ConnectorLost(ConnectorId),
    /// One connector's transport recovered (its episode ended).
    ConnectorRestored(ConnectorId),
    /// Graceful shutdown requested.
    Shutdown,
    /// A persistence write failed and was rejected (memory unchanged);
    /// first failure since the last success — the banner signal for the
    /// UI, not an error report (the command reply carries the typed
    /// repository error).
    StorageFailed,
    /// A remote card delete contended with unsynced local work; the
    /// task survived as a live, unbound task and one `CreateTask` op
    /// was re-enqueued (R3's resurrect carve-out, #130). Non-blocking
    /// surfacing only — status line / CLI line / tracing, never a
    /// prompt (kiosk and daemon sessions must not block).
    TaskResurrected(TaskId),
    /// The engine applied a new settings snapshot (round-5 chunk 5,
    /// D-5.4): the doorbell for actors that do not read the
    /// engine-signal bus (the sync actors re-arm their poll deadline).
    /// The *value* lives in the published `AppState::settings`; this
    /// event carries nothing. A `Lagged` consumer misses at most one
    /// re-arm until its next natural wake (poll deadline, state
    /// publish) — consumers re-read the value per iteration, so a
    /// missed doorbell costs one stale-cadence cycle, never a value.
    SettingsChanged,
    /// The config live-reload watcher finished one debounced reload
    /// attempt (#909, journey US-1): typed payload, never log text —
    /// the settings/UI lane may surface the outcome read-only later
    /// (no surface in the #909/#910 chunk). One event per trailing
    /// edge; a `Lagged` consumer misses at most the *outcome report*,
    /// never a value (the value lives in the published settings).
    ConfigReload(ConfigReloadOutcome),
    /// The boot hydration quarantined undecodable `command_journal`
    /// rows (#1039): the app started on healthy authoritative state,
    /// but the undo line degraded — the named rows (and their orphaned
    /// descendants) were dropped and the line head re-pinned. One event
    /// per degraded load, never per row; the payload is fully typed
    /// (plan D-B2-6) so a UI badge can be added later without another
    /// decode-path change.
    JournalDegraded {
        /// One typed detail per dropped journal row.
        details: Vec<crate::persistence::CorruptionDetail>,
        /// How many journal rows were dropped (bad rows + orphaned
        /// descendants).
        dropped: u32,
        /// The re-pinned line head after the quarantine pass (the row's
        /// UUID — the same raw shape `CorruptionDetail::row` carries, so
        /// the undo substrate's `Journal*` spelling stays in its D-J1
        /// homes).
        head: Option<uuid::Uuid>,
    },
}

/// The config live-reload watcher's typed outcome per debounced
/// reload attempt (#909, journey US-1/S1–S4). Copy-typed so it rides
/// the broadcast envelope: the failure classes are discriminants, not
/// message strings — a refusal names *what stage* refused, and the
/// blamed field (when any) travels through the config error's own
/// typed channel where a surface needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConfigReloadOutcome {
    /// The reloaded document proved bootable and differed from the
    /// published settings — the whole-snapshot `UpdateSettings`
    /// applied (US-1/S4).
    Applied,
    /// The decoded snapshot equals the published settings — no-op:
    /// the app's own write-through saves and no-op external saves
    /// cost one decode, never an engine round trip (US-1/S4, AC-4).
    Unchanged,
    /// The file was missing or unreadable at the attempt (a
    /// rename-storm's mid-rename instant) — skipped, retried on the
    /// next trailing edge; never an error loop (US-1/S2, AC-3).
    SkippedTransient,
    /// The file failed the file-layer decode — the engine keeps the
    /// last-known-good snapshot (US-1/S3, AC-5).
    RefusedDecode,
    /// The file decoded but failed `validate` — the engine keeps the
    /// last-known-good snapshot (US-1/S3, AC-5).
    RefusedValidate,
    /// An engine was handed but could not apply (stopped mid-flight) —
    /// the typed next-start-shaped outcome: the file stays the boot
    /// authority and the watcher keeps running (US-1/S4).
    EngineGone,
    /// The watcher could not start (no inotify descriptor, an exotic
    /// filesystem): live reload is disabled for this session — one
    /// typed broadcast, never an error loop, never a poll fallback
    /// (US-1/S1 escape). The restart contract degrades to the
    /// pre-#909 behavior.
    WatcherDisabled,
}

/// Engine → UI repaint trigger (broadcast payload).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineSignal {
    /// The published `AppState` changed; re-render.
    StateUpdated,
}

/// Engine/app → sync actor command (mpsc payload). Each actor derives its
/// board set from the persisted bindings tagged with its own connector id
/// every cycle — no targeted targeting command exists (the retired
/// `SetBoard` told a single-target actor its one binding; the tagged
/// binding world needs no message).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncCommand {
    /// Nudge: run a sync cycle ASAP (after local edits and for `sync`).
    SyncNow,
    /// Connector-only detach (WI-H): the actor finishes any in-flight
    /// cycle, then returns — dropping its client (the in-memory
    /// credential) and its reports sender. Never the `Shutdown`
    /// broadcast, which drains the whole engine; this stops the
    /// connector only (ADR 0012 amendment).
    Detach,
}

/// The per-board sidecar document's evidence on a completed cycle
/// (D-S4): a typed enum, never a bare `Option` — the reason travels
/// end-to-end so the stranding is loud (the ruled D-S2 addition).
/// In-process mpsc only; serde lives on the document types in
/// [`crate::appdata`].
#[derive(Debug, Clone, PartialEq)]
pub enum AppDataEvidence {
    /// A decoded, format-compatible, board-matching document — the only
    /// variant the fold (chunk 4) may consume.
    Document(Box<crate::appdata::AppDataDocument>),
    /// Nothing to read: no anchor card, no attachment, or only a
    /// tombstoned attachment. The normal silent state.
    Absent,
    /// There was something to read, and reading it failed for a typed
    /// reason — folds nothing.
    Unreadable(AppDataUnreadable),
}

/// Why sidecar evidence could not be read (D-S7's fence rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AppDataUnreadable {
    /// The document's `format` is newer than this build's
    /// [`crate::appdata::APPDATA_FORMAT`] — folds and flushes nothing
    /// until the device upgrades.
    FormatTooNew {
        /// The document's too-new format version.
        format: u32,
    },
    /// The content download failed with a transport-class error
    /// (connection, DNS/TLS, timeout) or a rate-limit/service-unavailable
    /// budget exhausted after retries — self-heals by retrying. Also the
    /// conservative fallback for download outcomes nothing else
    /// classifies.
    Transport,
    /// The server refused the download: 401 (credential rejected) or
    /// 403 (the account cannot read the attachment). Retrying cannot
    /// self-heal until credentials or the ACL change; the lane stays
    /// fold-only.
    AccessDenied,
    /// The server answered the download with a persistent fault: an
    /// immediate 5xx, or a 4xx rejection that is neither auth nor
    /// access (400/409/412). The runbook's manual-restore territory.
    ServerFault,
    /// The body is not decodable (corrupt JSON, missing envelope keys).
    Decode,
    /// The decoded `board` is not the cycling board (rode in on a moved
    /// card).
    ForeignBoard,
}

/// Sync actor → engine report (mpsc payload).
///
/// Evidence-then-verdict (phase 4 decision 3): a `Failed` cycle still
/// carries the push outcomes that *completed* before the abort, so the
/// engine lands them (ops complete, create echoes bind) instead of
/// re-POSTing completed creates next cycle — Deck has no idempotency keys.
#[derive(Debug, Clone, PartialEq)]
pub enum SyncReport {
    /// A board this device holds on Deck was moved to the files tier by
    /// another device: the engine re-keys and rebinds it (D-BF11).
    BoardMoved {
        /// The files connector that found the commit record.
        connector: ConnectorId,
        /// This device's board.
        board: crate::ids::BoardId,
        /// The mover's mapping.
        adoption: Box<crate::board_move::BoardAdoption>,
    },
    /// A cycle finished pushing and pulling; the engine executes the merge
    /// policy against this data.
    Completed {
        /// The reporting connector (per-connector attribution, DF-1's
        /// recorded scope): remote board ids are only unique per server,
        /// so N ≥ 2 attribution keys on the connector too. In-process
        /// mpsc only — never persisted, never on the IPC wire.
        connector: crate::ids::ConnectorId,
        /// Complete remote view of the board at sync time (completeness
        /// contract: absence means the resource is gone server-side).
        /// Boxed: a snapshot dwarfs the other variants and reports travel
        /// by value over mpsc.
        snapshot: Box<RemoteBoardSnapshot>,
        /// Conditional-read validators of the three pulled endpoints; the
        /// engine keys them against its own board binding.
        validators: crate::remote::BoardPullValidators,
        /// Outcomes of the ops pushed during this cycle.
        pushes: Vec<PushOutcome>,
        /// The instant the actor read the engine state this cycle planned
        /// from. Outbox ops queued after it were never seen by the cycle's
        /// push, so the snapshot's values for their fields are not evidence
        /// against the local intent — the merge protects those fields
        /// instead of letting the pull's stamps self-clobber newer local
        /// edits (see `apply_sync_report`). The engine passes this through
        /// verbatim; both sides share one process clock.
        read_at: chrono::DateTime<chrono::Utc>,
        /// Wall duration of the cycle up to this report (monotonic
        /// `Instant` elapsed, actor-measured). On multi-board cycles a
        /// later board's duration includes earlier boards' time; the
        /// engine folds the max.
        duration: std::time::Duration,
        /// The board's sidecar-document evidence (D-S4): `Absent` at
        /// minimum, never silence-by-erasure. `Failed` carries no
        /// evidence — a failed cycle folds nothing.
        app_data: AppDataEvidence,
        /// The connector's probed capability flags: they ride every
        /// report (both variants — a failure streak after an actor
        /// respawn must still refresh the engine's recorded flags), and
        /// the engine records them on the report's board row. In-process
        /// mpsc only; the actor probes at construction.
        features: crate::capabilities::DeckFeatures,
    },
    /// The cycle failed before producing a snapshot.
    Failed {
        /// The reporting connector: the failed verdict's row writes scope
        /// to *this* connector's boards.
        connector: crate::ids::ConnectorId,
        /// Deck-agnostic failure class.
        kind: SyncErrorKind,
        /// Successful push outcomes from the aborted cycle; empty when the
        /// cycle failed before (or during) its first push.
        pushes: Vec<PushOutcome>,
        /// Same contract as `Completed::read_at`: the echo adoption in the
        /// landed push evidence must not clobber edits queued after the
        /// cycle's read either.
        read_at: chrono::DateTime<chrono::Utc>,
        /// The failing board in the actor's remote id space (`None` when
        /// no board identity exists — the commanded `NoBoard` skip); the
        /// engine attributes the failure without a second report.
        board: Option<RemoteBoardId>,
        /// Wall duration of the cycle up to this report (see
        /// `Completed::duration`).
        duration: std::time::Duration,
        /// The connector's probed capability flags (see
        /// `Completed::features` — the same ride-both-variants rule).
        features: crate::capabilities::DeckFeatures,
    },
}

/// Files-substrate actor → engine (DR-8 D-SF11 / D-ES1): the merged
/// per-user sections whose rows differ from what the actor last
/// derived from published state. Never board-shaped — it rides its own
/// engine lane beside [`SyncReport`], never through the board pipeline,
/// and nothing it carries can reach the outbox.
///
/// The domain cannot see the wire crate, so the report carries decoded
/// domain rows: one field per typed section (v1: `journal`); a future
/// section is a new field. `Verbatim` wire rows and undecodable bodies
/// never cross this seam (the connector drops and counts them).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UserDataReport {
    /// The `journal` wire section's decoded rows (the domain vocabulary
    /// is `reflection` — `journal` is the wire name only).
    pub journal: Vec<ImportedReflection>,
    /// The `settings` wire section's decoded rows (DR-9 D-BF3).
    pub settings: Vec<ImportedSetting>,
    /// The `proofs` wire section's decoded delivery proofs (D-BF3's
    /// set-union rows).
    pub proofs: Vec<crate::reminders::ReminderDelivery>,
}

/// One decoded row of the `journal` wire section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportedReflection {
    /// A decoded live row; `entry.updated_at` is the wire clock and
    /// `entry.deleted == false`.
    Entry(crate::reflection::ReflectionEntry),
    /// A wire tombstone: id + clock only (the wire grammar carries no
    /// body; the local row keeps its body in place).
    Tombstone {
        id: crate::ids::ReflectionId,
        clock: chrono::DateTime<chrono::Utc>,
    },
}

/// One decoded row of the `settings` wire section (DR-9 D-BF3): the
/// typed value plus its per-key write clock. The map key (the
/// setting's stable name) equals `value.key_name()` by construction —
/// the decoder mints through [`crate::settings::RoamingSettingValue::
/// decode`], so an unknown name or a shape that fails the value's own
/// decode never crosses this seam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedSetting {
    /// The setting's value (its variant names the wire key).
    pub value: crate::settings::RoamingSettingValue,
    /// The row's write clock (the wire row's `clock`).
    pub clock: chrono::DateTime<chrono::Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support;
    use proptest::prelude::*;

    /// The DR-8 chunk-3 pin: `SyncReport` is not widened by the
    /// per-user lane. An exhaustive match with no wildcard arm —
    /// adding a variant fails compilation here, and the per-user
    /// report is a separate type that cannot be placed in the board
    /// lane's channel.
    #[test]
    fn sync_report_keeps_exactly_its_two_board_shaped_variants() {
        fn classify(report: &SyncReport) -> bool {
            match report {
                SyncReport::Completed { .. } => true,
                SyncReport::Failed { .. } | SyncReport::BoardMoved { .. } => false,
            }
        }
        let failed = SyncReport::Failed {
            connector: test_support::test_connector(),
            kind: SyncErrorKind::Network,
            pushes: Vec::new(),
            read_at: chrono::DateTime::<chrono::Utc>::UNIX_EPOCH,
            board: None,
            duration: std::time::Duration::ZERO,
            features: crate::capabilities::DeckFeatures::default(),
        };
        assert!(!classify(&failed));
        let user_data = UserDataReport::default();
        assert_eq!(user_data.journal, Vec::new());
    }

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(256))]

        #[test]
        fn task_changes_roundtrip_through_serde(changes in test_support::task_changes_strategy()) {
            let json = serde_json::to_string(&changes).unwrap();
            let back: TaskChanges = serde_json::from_str(&json).unwrap();
            prop_assert_eq!(back, changes);
        }

        #[test]
        fn label_changes_roundtrip_through_serde(changes in test_support::label_changes_strategy()) {
            let json = serde_json::to_string(&changes).unwrap();
            let back: LabelChanges = serde_json::from_str(&json).unwrap();
            prop_assert_eq!(back, changes);
        }
    }

    /// The `anchor_day` clear-vs-untouched distinction (the
    /// `anchor_time` test twin): an explicit `null` deserializes to
    /// `Some(None)` (clear), an absent field to `None` (untouched),
    /// and a set value round-trips.
    #[test]
    fn habit_changes_anchor_day_serde_keeps_the_double_option_layers() {
        let cleared: HabitChanges = serde_json::from_str(r#"{"anchor_day":null}"#).unwrap();
        assert_eq!(cleared.anchor_day, Some(None), "explicit null = clear");
        let untouched: HabitChanges = serde_json::from_str("{}").unwrap();
        assert_eq!(untouched.anchor_day, None, "absent field = untouched");
        let set = HabitChanges {
            anchor_day: Some(Some(crate::habit::AnchorDay::Weekday(chrono::Weekday::Wed))),
            ..HabitChanges::default()
        };
        let json = serde_json::to_string(&set).unwrap();
        let back: HabitChanges = serde_json::from_str(&json).unwrap();
        assert_eq!(back, set);
        // The description rides the plain single option (Some("") clears).
        let cleared_desc: HabitChanges = serde_json::from_str(r#"{"description":""}"#).unwrap();
        assert_eq!(cleared_desc.description, Some(String::new()));
        let untouched_desc: HabitChanges = serde_json::from_str("{}").unwrap();
        assert_eq!(untouched_desc.description, None);
    }

    /// The board leg is a plain single option (D1: a board is
    /// reassigned, never cleared — no clear-vs-untouched ambiguity, so
    /// NOT the `anchor_time`/`reminder` double-option twin). Absent
    /// decodes `None` (untouched), a uuid decodes `Some`, and a `None`
    /// leg skips the key on the wire — an untouched mask's journal
    /// bytes are unchanged by the field.
    #[test]
    fn habit_changes_board_is_plain_single_option_serde() {
        let untouched: HabitChanges = serde_json::from_str("{}").unwrap();
        assert_eq!(untouched.board, None, "absent field = untouched");
        let to = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x0e8b));
        let set = HabitChanges {
            board: Some(to),
            ..HabitChanges::default()
        };
        let back: HabitChanges =
            serde_json::from_str(r#"{"board":"00000000-0000-0000-0000-000000000e8b"}"#).unwrap();
        assert_eq!(
            back, set,
            "a uuid decodes Some (a reassignment, never a clear)"
        );
        let json = serde_json::to_value(&set).unwrap();
        assert_eq!(
            json.get("board"),
            Some(&serde_json::Value::String(
                "00000000-0000-0000-0000-000000000e8b".into(),
            ))
        );
        let round: HabitChanges = serde_json::from_value(json).unwrap();
        assert_eq!(round, set);
        // An untouched mask serializes without the key at all.
        let empty_json = serde_json::to_value(HabitChanges::default()).unwrap();
        assert!(
            empty_json.get("board").is_none(),
            "None skips the key (the change-mask additive law)"
        );
    }

    #[test]
    fn enums_travel_by_clone() {
        let events = [
            SystemEvent::Shutdown,
            SystemEvent::NetworkLost,
            SystemEvent::ConnectorLost(ConnectorId::from("work")),
            SystemEvent::ConnectorRestored(ConnectorId::from("work")),
        ];
        for event in events.clone() {
            let _moved = event.clone();
        }
        let commands = [SyncCommand::SyncNow, SyncCommand::Detach];
        for _command in commands {}
        let signals = [EngineSignal::StateUpdated; 2];
        assert_eq!(signals[0], signals[1]);
    }

    /// The per-connector system variants travel the wire like their
    /// siblings (lossless serde round trips carrying the id).
    #[test]
    fn connector_system_events_round_trip_through_serde() {
        let lost = SystemEvent::ConnectorLost(ConnectorId::from("work"));
        let json = serde_json::to_string(&lost).expect("serialize");
        assert_eq!(
            serde_json::from_str::<SystemEvent>(&json).expect("deserialize"),
            lost
        );

        let restored = SystemEvent::ConnectorRestored(ConnectorId::from("nc-2"));
        let json = serde_json::to_string(&restored).expect("serialize");
        assert_eq!(
            serde_json::from_str::<SystemEvent>(&json).expect("deserialize"),
            restored
        );
    }

    /// The resurrect variant travels the wire like its siblings
    /// (lossless serde round trip carrying the id).
    #[test]
    fn task_resurrected_round_trips_through_serde() {
        let resurrected = SystemEvent::TaskResurrected(TaskId::from(uuid::Uuid::from_u128(42)));
        let json = serde_json::to_string(&resurrected).expect("serialize");
        assert_eq!(
            serde_json::from_str::<SystemEvent>(&json).expect("deserialize"),
            resurrected
        );
    }

    /// The detach variant travels the wire like its siblings (lossless
    /// serde round trip).
    #[test]
    fn sync_command_detach_round_trips_through_serde() {
        let json = serde_json::to_string(&SyncCommand::Detach).expect("serialize");
        let back: SyncCommand = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, SyncCommand::Detach);
    }

    /// Persisted-state compatibility for the unreadable evidence enum
    /// (issue #401): rows written by a pre-split build (only the four
    /// original variant names) still decode, and the two download-split
    /// variants round-trip losslessly.
    #[test]
    fn unreadable_evidence_old_rows_decode_and_new_round_trip() {
        for name in ["Transport", "Decode", "ForeignBoard"] {
            let json = format!(r#"{{"Unreadable":"{name}"}}"#);
            let health: crate::state::SidecarHealth =
                serde_json::from_str(&json).expect("old row decodes");
            assert!(matches!(health, crate::state::SidecarHealth::Unreadable(_)));
        }
        // FormatTooNew carries its payload on both sides of the wire.
        let too_new: crate::state::SidecarHealth =
            serde_json::from_str(r#"{"Unreadable":{"FormatTooNew":{"format":99}}}"#)
                .expect("old row decodes");
        assert_eq!(
            too_new,
            crate::state::SidecarHealth::Unreadable(AppDataUnreadable::FormatTooNew { format: 99 })
        );
        for variant in [
            AppDataUnreadable::AccessDenied,
            AppDataUnreadable::ServerFault,
        ] {
            let json = serde_json::to_string(&crate::state::SidecarHealth::Unreadable(variant))
                .expect("serialize");
            assert_eq!(
                serde_json::from_str::<crate::state::SidecarHealth>(&json).expect("deserialize"),
                crate::state::SidecarHealth::Unreadable(variant)
            );
        }
    }

    /// The #1944 layout tripwire (chunk 2, D-e1): `UpdateSettings`
    /// carries its snapshot in a `Box`, so `SettingsSnapshot` no longer
    /// sets the enum's size — the next-largest unboxed variant does
    /// (`UpdateTask`: `TaskId` 16 B + `TaskChanges` 200 B = 216 B), and
    /// the enum's discriminant rides a niche, so the enum measures
    /// exactly its largest payload. Measured 224 pre-boxing
    /// (`UpdateSettings` 216 and `UpdateTask` 216 tied), 216
    /// post-boxing. The UI's `DispatchOutcome::Command` variant clears
    /// clippy's `large_enum_variant` by ONE byte (216 − 17 `UiEffect` =
    /// 199, against the lint's 200-B between-variant difference
    /// threshold) — a legitimate variant growth re-fires it. A
    /// tripwire, not a ceiling: a legitimate variant growth must
    /// re-run the measure (`std::mem::size_of` in a scratch probe) and
    /// re-pin here with the variant named — never silently (#1944).
    #[test]
    fn state_command_stays_boxed_small() {
        assert_eq!(
            std::mem::size_of::<StateCommand>(),
            216,
            "the enum grew — re-measure and re-pin with the variant named (#1944)"
        );
    }

    /// The boxed payload is serde-transparent: the wire form of
    /// `UpdateSettings` is exactly `{"settings": <snapshot>}` — no
    /// boxing artifact on either direction (the #993 posture over
    /// `UpdateSettings`; the variant is never journaled, so this is
    /// the same-build receipt/decode surface only).
    #[test]
    fn update_settings_receipt_round_trip() {
        let snapshot = crate::settings::SettingsSnapshot::default();
        let command = StateCommand::UpdateSettings {
            settings: Box::new(snapshot.clone()),
        };
        let json = serde_json::to_string(&command).expect("serialize");
        assert_eq!(
            json,
            format!(
                r#"{{"UpdateSettings":{{"settings":{}}}}}"#,
                serde_json::to_string(&snapshot).expect("serialize")
            ),
            "the Box must not change the wire shape"
        );
        let back: StateCommand = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, command);
    }
}
