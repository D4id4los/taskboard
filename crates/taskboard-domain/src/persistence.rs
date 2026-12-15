// SPDX-License-Identifier: MIT OR Apache-2.0
//! The persistence port and its data contract.
//!
//! The port is async-shaped without any async-runtime dependency: methods
//! return [`BoxFuture`] (the same hand-rolled pattern the sync crate uses
//! for its `RetrySleep` seam). One batched write side (`apply`) keeps the
//! contract surface small and stable; Phase 2 wraps the batch in a single
//! sqlite transaction.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::entities::{Board, Label, Stack};
use crate::ids::ReminderRuleId;
use crate::outbox::{OpId, PendingOp};
use crate::reminders::{ReminderDelivery, ReminderRef, ReminderSnooze, ReminderState};
use crate::state::{AppState, SyncStates, SyncStatus, derive_sync_states};

/// Hand-rolled boxed future alias: the domain may not depend on
/// `futures`, `tokio`, or `async-trait`.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Local disk-cache port (implemented by `taskboard-storage-sqlite` in
/// Phase 2; faked by `taskboard_domain::test_support::InMemoryRepository`).
pub trait StateRepository: Send + Sync + std::fmt::Debug {
    /// Full hydration for boot. Returns an empty/default state for a fresh
    /// database.
    ///
    /// # Errors
    ///
    /// [`RepositoryError::Unavailable`] while the backend is unreachable;
    /// [`RepositoryError::Corrupted`] when persisted data fails to decode.
    fn load(&self) -> BoxFuture<'_, Result<PersistedState, RepositoryError>>;

    /// The degraded-load diagnostics source, when the implementation
    /// quarantines journal rows (plan D-B2-6). `None` — the provided
    /// default — means "never degrades": the engine skips the hop
    /// entirely (every fake, every strict implementation).
    fn load_diagnostics(&self) -> Option<&dyn LoadDiagnosticsSource> {
        None
    }

    /// Apply a batch atomically: entity upserts and outbox/validator
    /// transitions land together or fail together.
    ///
    /// # Errors
    ///
    /// [`RepositoryError::Unavailable`] while the backend is unreachable;
    /// [`RepositoryError::Rejected`] when a write violates a backend
    /// constraint (ADR 0023); [`RepositoryError::Corrupted`] if an encoding
    /// invariant fails before persistence.
    fn apply(&self, actions: Vec<PersistenceAction>) -> BoxFuture<'_, Result<(), RepositoryError>>;
}

/// Which persisted table failed to decode. Closed enum — every hydratable
/// table (the plan §3.1 list plus the tables its draft enumeration
/// omitted: sync status, break rules, reflection entries, roaming
/// settings — a closed enum that lies is worse than a longer one).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PersistedTable {
    Boards,
    Stacks,
    Tasks,
    Labels,
    Outbox,
    Validators,
    SyncStatus,
    Reminders,
    Tracking,
    Habits,
    HabitLog,
    HabitDayLog,
    HabitTimeEntries,
    /// The habit event log (migration 0032, #1519 chunk 3). Additive
    /// variant: the enum rides in-memory typed decode contexts only
    /// (`CorruptionDetail` → diagnostics), never persisted, so the
    /// serde stability law is untouched by the insertion point.
    HabitEvent,
    BreakRules,
    Reflection,
    Roaming,
    CommandJournal,
    CommandJournalHead,
}

/// Where in the decode the failure fired.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecodeStage {
    /// A single column failed to parse (sqlx decode or the text-form
    /// parsers over one column).
    Column,
    /// Row-level integrity check or struct assembly failed.
    RowBuild,
    /// A JSON payload column failed serde decoding.
    Payload,
    /// A cross-row/table invariant failed (chain break, missing
    /// singleton).
    Invariant,
}

/// Why the value did not decode. Closed enum — no string payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecodeReason {
    MalformedUuid,
    MalformedClock,
    MalformedDate,
    UnknownEnumVariant,
    SerdePayload,
    OutOfRange,
    ConstraintViolation,
    MissingColumn,
}

/// Typed decode/invariant context carried by [`RepositoryError::Corrupted`]
/// (#1038) and [`RepositoryError::Rejected`] (ADR 0023).
/// Every field is a typed fact — never a formatted string (round law a).
/// Each leg is `Option`: a decode helper fills only the legs it knows,
/// and the row-decode caller attaches table + row key on the way out
/// ([`RepositoryError::attached`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CorruptionDetail {
    /// The table whose row failed; `None` when no caller attached one
    /// (the sqlx shape mapping has no table in hand).
    pub table: Option<PersistedTable>,
    /// The row's key (UUID where the schema has one); `None` for
    /// singleton rows and for rows whose id column itself failed to
    /// parse (untrusted garbage stays out of the typed context).
    pub row: Option<uuid::Uuid>,
    /// The decode stage.
    pub stage: Option<DecodeStage>,
    /// The decode reason.
    pub reason: Option<DecodeReason>,
}

impl CorruptionDetail {
    /// The all-`None` context — the sqlx shape mapping's detail (plan
    /// D-B2-4): no table/row in hand there, only the failure class.
    pub const UNKNOWN: Self = Self {
        table: None,
        row: None,
        stage: None,
        reason: None,
    };

    /// The `UNKNOWN` detail plus the stage/reason a decode helper knows.
    #[must_use]
    pub const fn staged(stage: DecodeStage, reason: DecodeReason) -> Self {
        Self {
            table: None,
            row: None,
            stage: Some(stage),
            reason: Some(reason),
        }
    }
}

/// What one degraded boot load quarantined (#1039): the typed details of
/// every dropped journal row (direct failures and orphaned descendants
/// alike), how many rows were dropped, and the re-pinned line head.
/// Emitted once per degraded load — never per row — over the storage →
/// engine diagnostics hop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LoadDiagnostics {
    /// One typed detail per dropped journal row.
    pub details: Vec<CorruptionDetail>,
    /// How many journal rows were dropped (bad rows + orphaned
    /// descendants).
    pub dropped: u32,
    /// The re-pinned line head after the quarantine pass.
    pub head: Option<crate::ids::JournalId>,
}

/// The read side of the storage → engine degraded-load diagnostics hop
/// (plan D-B2-6). The port's `load` signature stays stable; an
/// implementation that quarantined rows during its last successful
/// `load` publishes the diagnostics here, and the engine's boot
/// hydration call site takes them once and re-broadcasts
/// `SystemEvent::JournalDegraded`. Provided `None` by every fake and by
/// implementations with nothing to report.
pub trait LoadDiagnosticsSource: Send + Sync {
    /// Takes the pending diagnostics (if any), clearing them — one
    /// consumption per load, never a replayed signal.
    fn take_load_diagnostics(&self) -> Option<LoadDiagnostics>;
}

/// Persistence-layer failure classes (ADR 0023).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RepositoryError {
    /// Backend unreachable/locked/busy — transient, caller may retry.
    #[error("repository unavailable")]
    Unavailable,
    /// Persisted data failed integrity/decoding — not retryable. The
    /// payload is the typed decode context (#1038); the `Display` text
    /// renders it for humans, but the facts are the typed fields.
    #[error("repository data corrupted: {0:?}")]
    Corrupted(CorruptionDetail),
    /// Write rejected by a backend constraint (FK, UNIQUE, NOT NULL, CHECK)
    /// — not retryable as-is; the stored database remains intact (ADR 0023).
    #[error("repository rejected write: {0:?}")]
    Rejected(CorruptionDetail),
}

impl RepositoryError {
    /// Typed `Corrupted` construction (plan D-B2-4) — the one
    /// construction path; `..CorruptionDetail::UNKNOWN` fills the legs
    /// the caller cannot know.
    #[must_use]
    pub fn corrupted(detail: CorruptionDetail) -> Self {
        Self::Corrupted(detail)
    }

    /// Typed `Rejected` construction (ADR 0023) — write-time constraint
    /// violations where the persisted database remains intact.
    #[must_use]
    pub fn rejected(detail: CorruptionDetail) -> Self {
        Self::Rejected(detail)
    }

    /// Fills the table/row legs a decode helper could not know: the
    /// helper's error carries stage/reason; the row-decode caller adds
    /// its table and the row's parsed key (or `None` when the id column
    /// itself failed). Already-filled legs are kept — the innermost
    /// fact wins.
    #[must_use]
    pub fn attached(mut self, table: PersistedTable, row: Option<uuid::Uuid>) -> Self {
        if let Self::Corrupted(detail) = &mut self {
            detail.table = detail.table.or(Some(table));
            detail.row = detail.row.or(row);
        }
        self
    }

    /// The typed decode context, when this is a persisted-data decode
    /// failure. Returns `None` for transient [`Self::Unavailable`] and
    /// write-time [`Self::Rejected`] errors (ADR 0023).
    #[must_use]
    pub fn corruption_detail(&self) -> Option<CorruptionDetail> {
        match self {
            Self::Corrupted(detail) => Some(*detail),
            Self::Unavailable | Self::Rejected(_) => None,
        }
    }
}

/// The sync actor's read-only view of the engine's persisted state —
/// outbox, bindings, and validators included (ADR 0005: sync reads via the
/// engine, never direct SQL). Implemented by the state crate's engine
/// handle; faked by [`crate::test_support::InMemoryRepository`].
///
/// The replied [`PersistedState`] may carry the memory-only `Syncing`
/// phase transient that no repository `load()` can ever return; consumers
/// must therefore never branch on `sync.phase` — read the outbox,
/// bindings, and validators only.
pub trait SyncStateReader: Send + Sync + std::fmt::Debug {
    /// The full persisted shape at the time the (sequential) engine
    /// processes the read — same durability story as a flush barrier.
    ///
    /// # Errors
    ///
    /// [`RepositoryError::Unavailable`] while the engine is unreachable
    /// (stopped or restarting); [`RepositoryError::Corrupted`] is produced
    /// by implementations whose storage backend can fail to decode.
    fn read_state(&self) -> BoxFuture<'_, Result<PersistedState, RepositoryError>>;

    /// The engine's live settings snapshot (round-5 chunk 5, D-5.5):
    /// the sync actor's per-cycle cadence read. Lock-free in
    /// production (the engine handle reads its own published
    /// `ArcSwap`), so no future and no error arm — a stopped engine
    /// still has a last published value.
    fn read_settings(&self) -> crate::settings::SettingsSnapshot;
}

/// The full persisted dataset, hydrated at boot.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PersistedState {
    /// Boards.
    pub boards: BTreeMap<crate::ids::BoardId, Board>,
    /// Stacks.
    pub stacks: BTreeMap<crate::ids::StackId, Stack>,
    /// Tasks.
    pub tasks: BTreeMap<crate::ids::TaskId, crate::entities::Task>,
    /// Labels.
    pub labels: BTreeMap<crate::ids::LabelId, Label>,
    /// Pending outbox operations, in queue order.
    pub outbox: Vec<PendingOp>,
    /// Opaque conditional-read validators (mirror of the sync crate's
    /// `Validators`), persisted so polls survive restarts.
    pub validators: BTreeMap<ValidatorKey, SyncValidators>,
    /// Last-known sync status, keyed per board.
    pub sync: SyncStates,
    /// Persisted reminder facts (rules, delivery proofs, snooze links,
    /// muted tasks); delivered-ness and snoozed-ness are plain
    /// set-membership checks.
    pub reminders: ReminderState,
    /// Settled time-tracking history and the open entries (ADR 0017).
    pub tracking: crate::tracking::TrackingState,
    /// Habit trackers and their count log (DR-6/5).
    pub habits: crate::habit::HabitState,
    /// Reflection entries (DR-7, ADR 0021).
    pub reflection: crate::reflection::ReflectionState,
    /// The roaming settings home (DR-9 D-BF3): one row per roamer,
    /// keyed by the setting's stable name.
    pub roaming: crate::settings::RoamingSettings,
    /// The undo journal (ADR 0019): the tree of journaled commands and
    /// the persisted line head (R-U10 — the head moves on undo/redo
    /// without a new node, so it cannot be derived).
    pub journal: crate::journal::JournalState,
}

impl From<PersistedState> for AppState {
    fn from(persisted: PersistedState) -> Self {
        // Derived before the move-out (the roster reads the entity maps
        // and the journal — the same derive the engine's publish runs).
        let roster = crate::roster::RestoreRoster::derive_parts(
            &persisted.labels,
            &persisted.habits,
            &persisted.tracking,
            &persisted.journal,
        );
        Self {
            boards: persisted.boards,
            stacks: persisted.stacks,
            tasks: persisted.tasks,
            labels: persisted.labels,
            reminders: persisted.reminders,
            tracking: persisted.tracking,
            habits: persisted.habits,
            reflection: persisted.reflection,
            roaming: persisted.roaming,
            sync: persisted.sync,
            undo: crate::journal::UndoView::derive(&persisted.journal),
            roster,
            last_updated: None,
            // Memory-only: the engine's spawn seeds the real snapshot;
            // this conversion (test fakes, doc examples) carries the
            // default.
            settings: crate::settings::SettingsSnapshot::default(),
        }
    }
}

/// Which remote resource a validator bundle belongs to.
///
/// Serializes as a string (`"boards"`, `"stacks:<remote-board-id>"`) so it
/// can act as a JSON/YAML map key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ValidatorKey {
    /// The boards listing endpoint.
    Boards,
    /// The active-stacks listing endpoint of one board.
    Stacks(crate::ids::RemoteBoardId),
    /// The archived-stacks listing endpoint of one board (archived cards
    /// sync too — otherwise the completeness contract would tombstone them).
    ArchivedStacks(crate::ids::RemoteBoardId),
}

impl ValidatorKey {
    /// The text form shared by the serde wire encoding and the storage
    /// `validators.key` column — one definition, three consumers.
    /// The Deck legs keep the pre-widening bare-number forms (stored
    /// keys decode unchanged); a `Files` payload rides the additive
    /// `files:<uuid>` suffix (D-BF4: the payload is the domain UUID,
    /// not a wire number).
    #[must_use]
    pub fn text_form(self) -> String {
        match self {
            Self::Boards => "boards".to_owned(),
            Self::Stacks(crate::ids::RemoteBoardId::Deck(num)) => format!("stacks:{num}"),
            Self::Stacks(crate::ids::RemoteBoardId::Files(id)) => format!("stacks:files:{id}"),
            Self::ArchivedStacks(crate::ids::RemoteBoardId::Deck(num)) => {
                format!("archived_stacks:{num}")
            }
            Self::ArchivedStacks(crate::ids::RemoteBoardId::Files(id)) => {
                format!("archived_stacks:files:{id}")
            }
        }
    }

    /// Parses [`text_form`](Self::text_form) back; `None` on any other
    /// shape. A bare-number payload (every pre-widening key) decodes as
    /// the `Deck` leg — the mixed-fleet old-reader tolerance.
    #[must_use]
    pub fn parse_text_form(raw: &str) -> Option<Self> {
        if raw == "boards" {
            return Some(Self::Boards);
        }
        let parse_board = |payload: &str| match payload
            .strip_prefix("files:")
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
        {
            Some(id) => Some(crate::ids::RemoteBoardId::Files(id)),
            None => payload
                .parse::<u64>()
                .ok()
                .map(crate::ids::RemoteBoardId::Deck),
        };
        if let Some(payload) = raw.strip_prefix("archived_stacks:") {
            return parse_board(payload).map(Self::ArchivedStacks);
        }
        raw.strip_prefix("stacks:")
            .and_then(parse_board)
            .map(Self::Stacks)
    }
}

impl Serialize for ValidatorKey {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text_form())
    }
}

impl<'de> Deserialize<'de> for ValidatorKey {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse_text_form(&raw).ok_or_else(|| serde::de::Error::custom("invalid validator key"))
    }
}

/// Opaque conditional-read validators for one endpoint.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncValidators {
    /// `ETag` header value.
    pub etag: Option<String>,
    /// `Last-Modified` header value.
    pub last_modified: Option<String>,
}

/// One write the engine asks the repository to persist. Entity upserts and
/// outbox/validator transitions are batched so they can land in one
/// transaction.
#[allow(clippy::large_enum_variant)] // Task just crossed the threshold (recur rule); boxing churns every match site for a local lint
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PersistenceAction {
    /// Insert or replace a board.
    UpsertBoard(Board),
    /// Insert or replace a stack.
    UpsertStack(Stack),
    /// Insert or replace a task.
    UpsertTask(crate::entities::Task),
    /// Insert or replace a label.
    UpsertLabel(Label),
    /// Append an operation to the outbox.
    EnqueueOp(PendingOp),
    /// Remove a completed (successfully pushed) op.
    CompleteOp(OpId),
    /// Remove a dead-lettered / cancelled op.
    FailOp(OpId),
    /// Store validators for one endpoint.
    UpsertValidators(ValidatorKey, SyncValidators),
    /// Persist the stored part of one board's sync status (phase + last
    /// success). `pending_ops` is NOT stored: implementations derive it at
    /// load time from the outbox attribution, so a stored counter can never
    /// drift from the queue it summarizes.
    UpsertSyncStatus(crate::ids::BoardId, SyncStatus),
    /// Drop one board's sync-status row: the `UnbindBoard` ceremony's
    /// cleanup — a stale `Synced`/`Failed` row for an unbound board
    /// would be a lie the badge could show. Absent row = no-op.
    DeleteSyncStatus(crate::ids::BoardId),
    /// Insert or replace a reminder rule.
    UpsertReminderRule(crate::reminders::ReminderRule),
    /// Remove a rule **and prune its deliveries and snooze links**:
    /// bounded growth without a background GC.
    DeleteReminderRule(ReminderRuleId),
    /// Record a delivery proof. Set-union on the `(reminder, occurrence)`
    /// key: a replayed delivery is a no-op — first write wins (the SQL
    /// primary-key parity; the crash-between-apply-and-notify moment
    /// stays benign).
    RecordReminderDelivery(ReminderDelivery),
    /// Record a user dismissal (R3). Set-union on the `(reminder,
    /// occurrence)` key exactly like a delivery: a replayed dismissal is
    /// a no-op — first write wins (a dismissal is permanent for its
    /// occurrence; there is no un-dismiss).
    RecordReminderDismissal(crate::reminders::ReminderDismissal),
    /// Record a snooze link. Replaces any prior link for the same
    /// `(reminder, occurrence)`.
    RecordReminderSnooze(ReminderSnooze),
    /// Remove exactly these delivery rows — the engine's stale-deliveries
    /// sweep output (age + unconsulted,
    /// [`stale_deliveries`](crate::reminders::stale_deliveries)).
    /// Absent rows are skipped: a replayed prune is a no-op (the
    /// `EnqueueOp` replay parity). Deliveries are per-device facts (R3):
    /// this action is engine-minted local bookkeeping and never enters
    /// any sync lane. Removing a row the evaluator still consults would
    /// break the at-most-once guard — emission-side correctness is
    /// pinned by the sweep's unobservability property; interpretation is
    /// a dumb set difference on purpose.
    PruneReminderDeliveries(Vec<ReminderDelivery>),
    /// Upsert one roaming `settings`-section row (DR-9 D-BF3): the
    /// import fold's adopted winner applied verbatim (the
    /// `UpsertReflectionEntry` mirror — the action carries the row;
    /// the key is the value's stable setting name). An import is not a
    /// user command: like the reflection import, no undo-journal entry
    /// exists.
    UpsertRoamingSetting(String, crate::settings::RoamingSettingRow),
    /// Mute (`true`) or unmute (`false`) all firings of a task. The
    /// overdue banner is unaffected by construction (it never reads the
    /// muted set).
    SetTaskRemindersMuted(crate::ids::TaskId, bool),
    /// Insert or replace a standalone alarm.
    UpsertAdhocAlarm(crate::reminders::AdhocAlarm),
    /// Remove an alarm **and prune its `Adhoc`-ref deliveries and
    /// snooze links** (the `DeleteReminderRule` cascade shape):
    /// nothing can re-fire from a pruned map row.
    DeleteAdhocAlarm(crate::ids::AdhocAlarmId),
    /// Insert or replace a break rule.
    UpsertBreakRule(crate::reminders::BreakRule),
    /// Remove a break rule **and prune its `Break`-ref deliveries,
    /// dismissals, and snooze links** (the `remove_break_rule` cascade
    /// shape): nothing can re-fire from a pruned map row.
    DeleteBreakRule(crate::ids::BreakRuleId),
    /// Insert or replace a time entry.
    UpsertTimeEntry(crate::tracking::TimeEntry),
    /// Remove a time entry (the storage/roaming chunk derives the wire
    /// tombstone at flush).
    DeleteTimeEntry(crate::ids::TimeEntryId),
    /// Insert or replace a habit time entry (#1305, journey plan D-1 —
    /// the `UpsertTimeEntry` twin; the open entry IS the running
    /// timer, persisted like any other row).
    UpsertHabitTimeEntry(crate::habit_time::HabitTimeEntry),
    /// Remove a habit time entry (a strictly newer peer tombstone's
    /// fold consequence, #1305 D-6; no local verb produces it).
    DeleteHabitTimeEntry(crate::ids::HabitTimeEntryId),
    /// Insert or replace a habit (entity upsert discipline — replace by
    /// id; the tombstone rides the row).
    UpsertHabit(crate::habit::Habit),
    /// Insert or replace a habit event by its id (the entity-upsert
    /// discipline: identical uuid = identical fact; the deletion
    /// tombstone rides the row — the #1519 event-log Ruling C2). The
    /// sqlite twin is INSERT OR REPLACE by primary key (migration
    /// 0032, a later chunk); no LWW guards — the fold arbitrates
    /// nothing, the event's own facts carry the order.
    UpsertHabitEvent(crate::habit_event::HabitEvent),
    /// Insert or replace a reflection entry (entity upsert discipline —
    /// replace by id; the tombstone rides the row, so delete is an
    /// upsert — DR-7 D-J13). Device-local: never enters a sync lane.
    /// Storage writes this via a runtime-checked statement until
    /// migration 0022 lands (#637, the R-11 exception).
    UpsertReflectionEntry(crate::reflection::ReflectionEntry),
    /// Clear the local content of one board: stacks, tasks, labels,
    /// outbox entries, sync validators, and reminder facts (rules,
    /// deliveries, snooze links, mutes) of its tasks. The board row
    /// itself (identity, binding, clocks, `remote_seen`) and the sync
    /// status survive. The `ResetBoard` repair's single bulk action.
    ClearBoardContent(crate::ids::BoardId),
    /// Append one journal entry and move the head onto it (ADR 0019):
    /// the journaled command's own batch carries this action, appended
    /// last — the applied batch and the interpreted batch stay identical
    /// (the single-advance rule). The apply arm runs the R-U11 retention
    /// eviction (the sqlite twin mirrors it with the same pure helper —
    /// D11).
    RecordJournal(crate::journal::JournalEntry),
    /// Flip one entry's pushed flag to `true` (idempotent by
    /// construction — the double-apply is pinned). Emitted by the
    /// engine's R-U9 post-pass when a completed push completed one of
    /// the entry's ops: the exact pushed-edit boundary signal
    /// (D-U2/D-U3).
    MarkJournalPushed(crate::ids::JournalId),
    /// Move the persisted line head (R-U10: undo/redo write no nodes —
    /// they move the head in their own batch, so the line survives
    /// restarts). `None` is legal (the emptied line).
    MoveJournalHead(Option<crate::ids::JournalId>),
    /// Re-keys a board onto a mover's ids and swaps its binding from
    /// Deck to files in one write (D-BF11).
    AdoptMovedBoard(Box<crate::board_move::BoardRekey>),
}

/// Applies a batch of [`PersistenceAction`]s to a [`PersistedState`] —
/// the executable definition of the port's batch contract, shared by the
/// state engine's memory advance and the repository implementations
/// (fakes and sqlite alike). One semantics, enforced once.
///
/// Per-action semantics: entity upserts replace by id; [`PersistenceAction::
/// EnqueueOp`] appends (an in-place replace on id collision mirrors the
/// sqlite upsert on `op_id` — contract-pinned); `CompleteOp`/`FailOp`
/// remove by op id; `UpsertValidators` replaces the key;
/// `UpsertSyncStatus` sets one board's phase + last success only
/// (`pending_ops` is never stored). Reminder actions: rule upserts
/// replace by id; a rule delete prunes the rule's deliveries, dismissals,
/// and snooze links with it; a delivery or dismissal insert is set-union
/// on the `(reminder, occurrence)` key (first write wins); a snooze link
/// replaces any prior link for the same key; mute toggles membership.
/// Time-entry actions: upserts replace by id, deletes remove the row —
/// history rows have no dependents to prune. A final derivation re-computes
/// `sync.pending_ops` from the outbox depth, and fully-dismissed snooze
/// links are compacted — both derivations run unconditionally after
/// every batch (both this function and `load()` derive them). Alarm
/// rows join the same unconditional derivation: an alarm whose
/// effective occurrence is delivered AND dismissed (the R3 settle) is
/// pruned with its dependents, always after the compaction (the order
/// the composition needs). The sync
/// projection is derived the same way: every board materialized,
/// `pending_ops` attributed from the outbox.
#[allow(clippy::too_many_lines)] // one exhaustive semantics table; the arms ARE the contract
pub fn apply_actions(state: &mut PersistedState, actions: &[PersistenceAction]) {
    for action in actions {
        match action {
            PersistenceAction::UpsertBoard(board) => {
                state.boards.insert(board.id, board.clone());
            }
            PersistenceAction::UpsertStack(stack) => {
                state.stacks.insert(stack.id, stack.clone());
            }
            PersistenceAction::UpsertTask(task) => {
                state.tasks.insert(task.id, task.clone());
            }
            PersistenceAction::UpsertLabel(label) => {
                state.labels.insert(label.id, label.clone());
            }
            PersistenceAction::EnqueueOp(op) => {
                // Re-enqueueing an existing id replaces the entry in place
                // and keeps its queue position (parity with the sqlite
                // upsert on `op_id`, contract-pinned).
                match state.outbox.iter_mut().find(|e| e.op_id == op.op_id) {
                    Some(slot) => *slot = op.clone(),
                    None => state.outbox.push(op.clone()),
                }
            }
            PersistenceAction::CompleteOp(op_id) | PersistenceAction::FailOp(op_id) => {
                state.outbox.retain(|entry| entry.op_id != *op_id);
            }
            PersistenceAction::UpsertValidators(key, validators) => {
                state.validators.insert(*key, validators.clone());
            }
            PersistenceAction::UpsertSyncStatus(board, status) => {
                // The stored part is phase + last success; the row's
                // memory-only fields (sidecar health, capability flags)
                // ride the in-memory map too — they are derivations the
                // engine published with this very batch, never persisted.
                state
                    .sync
                    .set_stored(*board, status.phase, status.last_success);
                if let Some(row) = state.sync.get_mut(*board) {
                    row.sidecar = status.sidecar;
                    row.features = status.features;
                }
            }
            PersistenceAction::DeleteSyncStatus(board) => {
                state.sync.remove(*board);
            }
            PersistenceAction::AdoptMovedBoard(rekey) => {
                crate::board_move::apply_adoption(state, rekey);
            }
            PersistenceAction::UpsertReminderRule(rule) => {
                state.reminders.rules.insert(rule.id, rule.clone());
            }
            PersistenceAction::DeleteReminderRule(id) => {
                state.reminders.rules.remove(id);
                state
                    .reminders
                    .deliveries
                    .retain(|d| d.reminder != ReminderRef::Rule(*id));
                state
                    .reminders
                    .dismissals
                    .retain(|d| d.reminder != ReminderRef::Rule(*id));
                state
                    .reminders
                    .snoozes
                    .retain(|key, _| key.reminder != ReminderRef::Rule(*id));
            }
            PersistenceAction::UpsertAdhocAlarm(alarm) => {
                state.reminders.alarms.insert(alarm.id, alarm.clone());
            }
            PersistenceAction::DeleteAdhocAlarm(id) => {
                crate::reminders::remove_alarm(&mut state.reminders, *id);
            }
            PersistenceAction::UpsertBreakRule(rule) => {
                state.reminders.break_rules.insert(rule.id, rule.clone());
            }
            PersistenceAction::DeleteBreakRule(id) => {
                crate::reminders::remove_break_rule(&mut state.reminders, *id);
            }
            PersistenceAction::UpsertTimeEntry(entry) => {
                state.tracking.entries.insert(entry.id, entry.clone());
            }
            PersistenceAction::UpsertHabitTimeEntry(entry) => {
                state.habits.time_log.insert(entry.id, entry.clone());
            }
            PersistenceAction::DeleteHabitTimeEntry(id) => {
                state.habits.time_log.remove(id);
            }
            PersistenceAction::DeleteTimeEntry(id) => {
                state.tracking.entries.remove(id);
            }
            PersistenceAction::UpsertHabit(habit) => {
                state.habits.habits.insert(habit.id, habit.clone());
                // The tombstone cascade (#504, plan D-7): a deleted
                // habit's tracker-ref receipts are dead weight — prune
                // them so a resurrected row re-arms honestly. The log is
                // never touched (count facts are not receipts).
                if habit.deleted {
                    crate::reminders::remove_habit_nudge(&mut state.reminders, habit.id);
                }
            }
            PersistenceAction::UpsertHabitEvent(event) => {
                // Entity upsert: replace by id — identical uuid is the
                // identical fact, and the tombstone rides the row (the
                // `UpsertHabit` discipline; no LWW guard — the event's
                // own `at`/tombstone facts carry the order, the fold
                // arbitrates nothing).
                state.habits.events.insert(event.id, *event);
            }
            PersistenceAction::UpsertReflectionEntry(entry) => {
                state.reflection.entries.insert(entry.id, entry.clone());
            }
            PersistenceAction::RecordReminderDelivery(delivery) => {
                if !state
                    .reminders
                    .is_delivered(&delivery.reminder, &delivery.occurrence)
                {
                    state.reminders.deliveries.insert(*delivery);
                }
            }
            PersistenceAction::UpsertRoamingSetting(name, setting) => {
                // The import winner applied verbatim — no guard here:
                // the guard ran in the fold, and the action must land
                // exactly the folded home (the actions-mirror-state
                // law).
                state.roaming.0.insert(name.clone(), setting.clone());
            }
            PersistenceAction::RecordReminderDismissal(dismissal) => {
                if !state
                    .reminders
                    .is_dismissed(&dismissal.reminder, &dismissal.occurrence)
                {
                    state.reminders.dismissals.insert(*dismissal);
                }
            }
            PersistenceAction::RecordReminderSnooze(snooze) => {
                state.reminders.snoozes.insert(
                    crate::reminders::ReminderSnoozeKey {
                        reminder: snooze.reminder,
                        occurrence: snooze.occurrence,
                    },
                    snooze.rescheduled_to,
                );
            }
            PersistenceAction::SetTaskRemindersMuted(task, muted) => {
                if *muted {
                    state.reminders.muted.insert(*task);
                } else {
                    state.reminders.muted.remove(task);
                }
            }
            PersistenceAction::PruneReminderDeliveries(doomed) => {
                // Order-independent, deterministic set difference — the
                // identical shape the sqlite twin's per-row DELETEs
                // execute (the lockstep contract). Absent rows are
                // skipped by construction.
                let doomed: std::collections::BTreeSet<&ReminderDelivery> = doomed.iter().collect();
                state.reminders.deliveries.retain(|d| !doomed.contains(&d));
            }
            PersistenceAction::ClearBoardContent(board) => {
                // Scoped to the one board: collect its entity ids first,
                // then drop rows by membership. The board row and the sync
                // status are never touched.
                let board_stacks: Vec<crate::ids::StackId> = state
                    .stacks
                    .iter()
                    .filter(|(_, s)| s.board == *board)
                    .map(|(id, _)| *id)
                    .collect();
                let board_tasks: Vec<crate::ids::TaskId> = state
                    .tasks
                    .iter()
                    .filter(|(_, t)| {
                        state
                            .stacks
                            .get(&t.stack)
                            .is_some_and(|s| s.board == *board)
                    })
                    .map(|(id, _)| *id)
                    .collect();
                let board_labels: Vec<crate::ids::LabelId> = state
                    .labels
                    .iter()
                    .filter(|(_, l)| l.board == *board)
                    .map(|(id, _)| *id)
                    .collect();

                // Reminder facts of the board's tasks: rules prune their
                // deliveries, dismissals, and snooze links (the
                // DeleteReminderRule parity); default-reminder facts and
                // mutes go by task.
                let rule_ids: Vec<crate::ids::ReminderRuleId> = state
                    .reminders
                    .rules
                    .values()
                    .filter(|r| board_tasks.contains(&r.task))
                    .map(|r| r.id)
                    .collect();
                for rule_id in rule_ids {
                    state.reminders.rules.remove(&rule_id);
                    let reminder = crate::reminders::ReminderRef::Rule(rule_id);
                    state
                        .reminders
                        .deliveries
                        .retain(|d| d.reminder != reminder);
                    state
                        .reminders
                        .dismissals
                        .retain(|d| d.reminder != reminder);
                    state
                        .reminders
                        .snoozes
                        .retain(|key, _| key.reminder != reminder);
                }
                for task in &board_tasks {
                    state.reminders.muted.remove(task);
                    let reminder = crate::reminders::ReminderRef::Default(*task);
                    state
                        .reminders
                        .deliveries
                        .retain(|d| d.reminder != reminder);
                    state
                        .reminders
                        .dismissals
                        .retain(|d| d.reminder != reminder);
                    state
                        .reminders
                        .snoozes
                        .retain(|key, _| key.reminder != reminder);
                }

                for task in &board_tasks {
                    state.tasks.remove(task);
                }
                for stack in &board_stacks {
                    state.stacks.remove(stack);
                }
                for label in &board_labels {
                    state.labels.remove(label);
                }
                let board_stacks: std::collections::BTreeSet<crate::ids::StackId> =
                    board_stacks.into_iter().collect();
                let board_labels: std::collections::BTreeSet<crate::ids::LabelId> =
                    board_labels.into_iter().collect();
                let board_tasks: std::collections::BTreeSet<crate::ids::TaskId> =
                    board_tasks.into_iter().collect();
                state.outbox.retain(|entry| {
                    let doomed = match entry.op {
                        crate::outbox::LocalOp::UpdateBoard(id)
                        | crate::outbox::LocalOp::DeleteBoard(id)
                        // A wiped board's flush trigger dies with it (the
                        // document rebuilds from the wiped state).
                        | crate::outbox::LocalOp::FlushBoardAppData(id) => id == *board,
                        crate::outbox::LocalOp::CreateTask(id)
                        | crate::outbox::LocalOp::UpdateTask(id)
                        | crate::outbox::LocalOp::MoveTask(id)
                        | crate::outbox::LocalOp::DeleteTask(id)
                        | crate::outbox::LocalOp::AssignLabel(id, _)
                        | crate::outbox::LocalOp::UnassignLabel(id, _)
                        | crate::outbox::LocalOp::UpdateAppData(id) => board_tasks.contains(&id),
                        crate::outbox::LocalOp::CreateStack(id)
                        | crate::outbox::LocalOp::RenameStack(id)
                        | crate::outbox::LocalOp::MoveStack(id)
                        | crate::outbox::LocalOp::DeleteStack(id) => board_stacks.contains(&id),
                        crate::outbox::LocalOp::CreateLabel(id)
                        | crate::outbox::LocalOp::UpdateLabel(id)
                        | crate::outbox::LocalOp::DeleteLabel(id) => board_labels.contains(&id),
                        // Ref-deletes carry their board exactly; a wiped
                        // board's queued ref-deletes die with it.
                        crate::outbox::LocalOp::DeleteRemoteCard { board: b, .. }
                        | crate::outbox::LocalOp::DeleteRemoteStack { board: b, .. } => b == *board,
                    };
                    !doomed
                });
                state.validators.retain(|key, _| match key {
                    ValidatorKey::Boards => false,
                    // Another board's stack validators are none of this
                    // action's business (multi-board safety; the MVP holds
                    // 0..1 boards, so the bound remote board is the one).
                    ValidatorKey::Stacks(b) | ValidatorKey::ArchivedStacks(b) => {
                        Some(*b)
                            != state
                                .boards
                                .get(board)
                                .and_then(|row| row.remote.as_ref())
                                .map(|r| r.board)
                    }
                });
            }
            PersistenceAction::RecordJournal(entry) => {
                // Replace-or-append by id (an idempotent replay parity
                // with the sqlite INSERT .. ON CONFLICT), then the head
                // moves onto the entry.
                match state.journal.entries.iter_mut().find(|e| e.id == entry.id) {
                    Some(slot) => *slot = entry.clone(),
                    None => state.journal.entries.push(entry.clone()),
                }
                state.journal.head = Some(entry.id);
                // R-U11 retention: the same pure helper the sqlite mirror
                // runs inside its record transaction (memory ≡ disk).
                let evicted =
                    crate::journal::evict_journal(&state.journal.entries, entry.created_at);
                if !evicted.is_empty() {
                    state.journal.entries.retain(|e| !evicted.contains(&e.id));
                    // A pruned line reports `NothingToUndo` — the ruled
                    // graceful degradation (only reachable in degenerate
                    // shapes; the incoming entry is never its own leaf).
                    if state.journal.head.is_some_and(|h| evicted.contains(&h)) {
                        state.journal.head = None;
                    }
                }
            }
            PersistenceAction::MarkJournalPushed(id) => {
                // Idempotent by construction: an absent entry (evicted)
                // or an already-pushed one both leave the line untouched.
                if let Some(entry) = state.journal.entries.iter_mut().find(|e| e.id == *id) {
                    entry.pushed = true;
                }
            }
            PersistenceAction::MoveJournalHead(head) => {
                state.journal.head = *head;
            }
        }
    }
    // A snooze link whose source and target occurrences are both
    // dismissed (the R3 settle) can never influence evaluation again —
    // both endpoints are dead in both readers. Pruning it bounds chain
    // growth with zero behavioral change (the compaction-unobservability
    // property, both readers). Delivered-ness is not a criterion: a
    // delivered-but-undismissed occurrence is the live in-app surface,
    // and pruning its link would resurrect a dismissed notification.
    crate::reminders::compact_snooze_chains(&mut state.reminders);
    // An alarm whose effective occurrence is delivered AND dismissed is
    // settled — prune it (with its deliveries, dismissals, and snooze
    // links). Between fire and dismiss the row lives: the in-app
    // surface's alarm arm. The caller-order is load-bearing: compaction
    // first lets a just-settled chain revert to its base before the
    // check reads it (the composition pinned by the mis-order catcher).
    crate::reminders::prune_settled_alarms(&mut state.reminders);
    // The `At` rules' settle backstop (r4 D31): an `At`-kinded rule
    // whose effective occurrence is delivered AND dismissed is settled —
    // prune the row only (receipts deliberately survive, keeping the
    // shape re-fire-proof under any later document re-adoption; the
    // planner-side settle tombstones instead). Same caller-order
    // discipline: compaction first, alarms, then `At` rules.
    crate::reminders::prune_settled_at_rules(&mut state.reminders);
    // Derived, never tracked: after every batch the per-board pending
    // counts are re-derived from the outbox they summarize.
    derive_sync_states(
        &state.boards,
        &state.stacks,
        &state.tasks,
        &state.labels,
        &state.outbox,
        &mut state.sync,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reminders::Insistence;
    use crate::test_support;
    use proptest::prelude::*;

    use chrono::{DateTime, TimeZone, Utc};

    fn ts(secs: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn test_day() -> crate::days::DayCalendar {
        crate::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        }
    }

    #[test]
    fn validator_key_text_form_is_the_serde_wire_form_and_round_trips() {
        for (key, form) in [
            (ValidatorKey::Boards, "boards".to_owned()),
            (
                ValidatorKey::Stacks(crate::ids::RemoteBoardId::deck(9)),
                "stacks:9".to_owned(),
            ),
            (
                ValidatorKey::ArchivedStacks(crate::ids::RemoteBoardId::deck(9)),
                "archived_stacks:9".to_owned(),
            ),
        ] {
            assert_eq!(key.text_form(), form);
            // The hand-rolled serde impls delegate to the pair: the
            // wire form IS the text form.
            assert_eq!(serde_json::to_value(key).unwrap(), serde_json::json!(form));
            assert_eq!(ValidatorKey::parse_text_form(&form), Some(key));
        }
        assert_eq!(ValidatorKey::parse_text_form("labels"), None);
        assert_eq!(ValidatorKey::parse_text_form("stacks:x"), None);
        assert_eq!(ValidatorKey::parse_text_form("archived_stacks:x"), None);
        assert_eq!(ValidatorKey::parse_text_form(""), None);
    }

    /// T10 — the validator-key tolerance (D-BF4): a Files payload rides
    /// the additive `files:<uuid>` suffix, and every pre-widening bare
    /// number form decodes as the `Deck` leg — old journal rows and
    /// stored `validators` keys roundtrip untouched (rows written while
    /// the table was named `sync_metadata` carry the same text).
    #[test]
    fn validator_key_files_form_is_additive_and_old_forms_decode_as_deck() {
        let files_id = uuid::Uuid::from_u128(0xF11E);
        let stacks = ValidatorKey::Stacks(crate::ids::RemoteBoardId::files(files_id));
        assert_eq!(stacks.text_form(), format!("stacks:files:{files_id}"));
        assert_eq!(
            ValidatorKey::parse_text_form(&stacks.text_form()),
            Some(stacks)
        );
        let archived = ValidatorKey::ArchivedStacks(crate::ids::RemoteBoardId::files(files_id));
        assert_eq!(
            archived.text_form(),
            format!("archived_stacks:files:{files_id}")
        );
        assert_eq!(
            ValidatorKey::parse_text_form(&archived.text_form()),
            Some(archived)
        );
        // Old bare forms (every pre-widening key): Deck.
        assert_eq!(
            ValidatorKey::parse_text_form("stacks:42"),
            Some(ValidatorKey::Stacks(crate::ids::RemoteBoardId::deck(42)))
        );
        assert_eq!(
            ValidatorKey::parse_text_form("archived_stacks:42"),
            Some(ValidatorKey::ArchivedStacks(
                crate::ids::RemoteBoardId::deck(42)
            ))
        );
        // A malformed files payload never parses as either leg.
        assert_eq!(
            ValidatorKey::parse_text_form("stacks:files:not-a-uuid"),
            None
        );
        // The serde wire form stays the text form for both legs.
        assert_eq!(
            serde_json::to_value(stacks).unwrap(),
            serde_json::json!(stacks.text_form())
        );
    }

    fn task_with_id(raw: u128) -> crate::entities::Task {
        let id = crate::ids::TaskId::from(uuid::Uuid::from_u128(raw));
        crate::entities::Task {
            id,
            remote: None,
            title: format!("task {raw}"),
            description: String::new(),
            duedate: None,
            done: None,
            scheduled: None,
            stack: crate::ids::StackId::from(uuid::Uuid::from_u128(1)),
            order: 0,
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

    fn op(raw: u128, target: crate::ids::TaskId) -> PendingOp {
        PendingOp {
            op_id: OpId(uuid::Uuid::from_u128(raw)),
            op: crate::outbox::LocalOp::UpdateTask(target),
            queued_at: ts(200),
        }
    }

    #[test]
    fn entity_upserts_replace_by_id() {
        let mut state = PersistedState::default();
        let task = task_with_id(1);
        apply_actions(&mut state, &[PersistenceAction::UpsertTask(task.clone())]);
        let mut renamed = task.clone();
        renamed.title = "renamed".into();
        apply_actions(&mut state, &[PersistenceAction::UpsertTask(renamed)]);
        assert_eq!(state.tasks.len(), 1, "replace, not append");
        assert_eq!(state.tasks[&task.id].title, "renamed");
    }

    #[test]
    fn enqueue_appends_and_reenqueue_keeps_queue_position() {
        let mut state = PersistedState::default();
        let task = task_with_id(1);
        let first = op(10, task.id);
        let second = op(11, task.id);
        apply_actions(
            &mut state,
            &[
                PersistenceAction::EnqueueOp(first.clone()),
                PersistenceAction::EnqueueOp(second.clone()),
            ],
        );
        assert_eq!(state.outbox, vec![first.clone(), second.clone()]);

        // Same id, new payload: replaces in place, keeps its position.
        let mut replaced = first.clone();
        replaced.queued_at = ts(300);
        apply_actions(
            &mut state,
            &[PersistenceAction::EnqueueOp(replaced.clone())],
        );
        assert_eq!(state.outbox, vec![replaced, second]);
    }

    #[test]
    fn complete_and_fail_remove_by_op_id() {
        let mut state = PersistedState::default();
        let task = task_with_id(1);
        let a = op(10, task.id);
        let b = op(11, task.id);
        apply_actions(
            &mut state,
            &[
                PersistenceAction::EnqueueOp(a.clone()),
                PersistenceAction::EnqueueOp(b.clone()),
                PersistenceAction::CompleteOp(a.op_id),
                PersistenceAction::FailOp(b.op_id),
            ],
        );
        assert!(state.outbox.is_empty(), "both removals land");
    }

    #[test]
    fn validators_upsert_and_status_write_partial_fields() {
        let mut state = PersistedState::default();
        let key = ValidatorKey::Boards;
        apply_actions(
            &mut state,
            &[PersistenceAction::UpsertValidators(
                key,
                SyncValidators {
                    etag: Some("v1".into()),
                    last_modified: None,
                },
            )],
        );
        apply_actions(
            &mut state,
            &[PersistenceAction::UpsertValidators(
                key,
                SyncValidators {
                    etag: None,
                    last_modified: Some("lm".into()),
                },
            )],
        );
        assert_eq!(
            state.validators[&key],
            SyncValidators {
                etag: None,
                last_modified: Some("lm".into())
            },
            "upsert replaces the whole bundle"
        );

        let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(71));
        state
            .sync
            .set_stored(board, SyncStatus::default().phase, None);
        apply_actions(
            &mut state,
            &[PersistenceAction::UpsertSyncStatus(
                board,
                SyncStatus {
                    phase: crate::state::SyncPhase::Offline,
                    last_success: Some(ts(400)),
                    pending_ops: 9999, // ignored: derived, never stored
                    counters: crate::state::SyncCounters::default(),
                    ..SyncStatus::default()
                },
            )],
        );
        let stored = state.sync.get(board).expect("board row");
        assert_eq!(stored.phase, crate::state::SyncPhase::Offline);
        assert_eq!(stored.last_success, Some(ts(400)));
        assert_eq!(
            stored.pending_ops, 0,
            "the counter is re-derived from the (empty) outbox after the batch"
        );
    }

    #[test]
    fn delete_sync_status_removes_only_that_row() {
        let mut state = PersistedState::default();
        let known = crate::ids::BoardId::from(uuid::Uuid::from_u128(71));
        let orphan = crate::ids::BoardId::from(uuid::Uuid::from_u128(72));
        // The known board exists in the maps (its row re-materializes as
        // a default after the delete); the orphan has no board row at
        // all (its row is dropped wholesale).
        state.boards.insert(
            known,
            crate::entities::Board {
                id: known,
                remote: None,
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
        );
        for board in [known, orphan] {
            apply_actions(
                &mut state,
                &[PersistenceAction::UpsertSyncStatus(
                    board,
                    SyncStatus {
                        phase: crate::state::SyncPhase::Failed {
                            last_error: crate::state::SyncErrorKind::Network,
                        },
                        last_success: Some(ts(400)),
                        pending_ops: 0,
                        counters: crate::state::SyncCounters::default(),
                        ..SyncStatus::default()
                    },
                )],
            );
        }
        apply_actions(&mut state, &[PersistenceAction::DeleteSyncStatus(known)]);
        // The deleted board is known to the maps, so the derivation
        // re-materializes a default row — the *stored* part (phase,
        // last success) is what the delete clears.
        let known_row = state.sync.get(known).expect("materialized default row");
        assert_eq!(known_row.phase, crate::state::SyncPhase::Idle);
        assert_eq!(known_row.last_success, None);
        // A row of a board absent from the maps survives untouched —
        // the delete removes only the named board's row.
        let orphan_row = state.sync.get(orphan).expect("only the named row goes");
        assert_eq!(
            orphan_row.phase,
            crate::state::SyncPhase::Failed {
                last_error: crate::state::SyncErrorKind::Network
            }
        );
        assert_eq!(orphan_row.last_success, Some(ts(400)));
    }

    #[test]
    fn pending_ops_are_rederived_from_the_outbox_after_every_batch() {
        let mut state = PersistedState::default();
        let task = task_with_id(1);
        // The stack and task the ops target must exist: attribution runs
        // through the entity graph (a torn state cannot attribute).
        let stack = crate::entities::Stack {
            id: task.stack,
            remote: None,
            board: crate::ids::BoardId::from(uuid::Uuid::from_u128(9)),
            title: "stack".into(),
            order: 0,
            archived: false,
            deleted: false,
            clocks: crate::entities::StackClocks {
                title: ts(100),
                order: ts(100),
                deleted: ts(100),
            },
            authors: crate::entities::StackAuthors::default(),
            remote_seen: None,
        };
        state.stacks.insert(stack.id, stack);
        state.tasks.insert(task.id, task.clone());
        apply_actions(
            &mut state,
            &[
                PersistenceAction::EnqueueOp(op(10, task.id)),
                PersistenceAction::EnqueueOp(op(11, task.id)),
            ],
        );
        assert_eq!(state.sync.aggregate().pending_ops, 2);
        apply_actions(
            &mut state,
            &[PersistenceAction::CompleteOp(OpId(uuid::Uuid::from_u128(
                10,
            )))],
        );
        assert_eq!(state.sync.aggregate().pending_ops, 1);
    }

    #[test]
    #[allow(clippy::too_many_lines)] // the fixture IS the scope proof
    fn clear_board_content_clears_exactly_the_board_scope() {
        use crate::entities::{Board, Label, Stack};
        use crate::ids::{BoardId, LabelId, StackId};
        let board = BoardId::from(uuid::Uuid::from_u128(11));
        let other = BoardId::from(uuid::Uuid::from_u128(12));
        let stack = StackId::from(uuid::Uuid::from_u128(21));
        let other_stack = StackId::from(uuid::Uuid::from_u128(22));
        let task = crate::ids::TaskId::from(uuid::Uuid::from_u128(31));
        let other_task = crate::ids::TaskId::from(uuid::Uuid::from_u128(32));
        let label = LabelId::from(uuid::Uuid::from_u128(41));
        let clocks = crate::entities::BoardClocks {
            title: ts(100),
            color: ts(100),
            archived: ts(100),
            deleted: ts(100),
        };
        let board_row = |id, remote| Board {
            id,
            remote,
            title: format!("board {id:?}"),
            color: crate::entities::Color::new("0000ff"),
            archived: false,
            deleted: false,
            clocks,
            authors: crate::entities::BoardAuthors::default(),
            remote_seen: None,
        };
        let stack_row = |id, b| Stack {
            id,
            remote: None,
            board: b,
            title: format!("stack {id:?}"),
            order: 0,
            archived: false,
            deleted: false,
            clocks: crate::entities::StackClocks {
                title: ts(100),
                order: ts(100),
                deleted: ts(100),
            },
            authors: crate::entities::StackAuthors::default(),
            remote_seen: None,
        };
        let task_row = |id, s| crate::entities::Task {
            id,
            remote: None,
            title: format!("task {id:?}"),
            description: String::new(),
            duedate: None,
            done: None,
            scheduled: None,
            stack: s,
            order: 0,
            label_memberships: BTreeMap::new(),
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
        };
        let label_row = |id, b| Label {
            id,
            remote: None,
            board: b,
            title: format!("label {id:?}"),
            color: crate::entities::Color::new("00ff00"),
            deleted: false,
            clocks: crate::entities::LabelClocks {
                title: ts(100),
                color: ts(100),
                deleted: ts(100),
            },
            authors: crate::entities::LabelAuthors::default(),
            remote_seen: None,
        };
        let rule = crate::reminders::ReminderRule {
            insistence: Insistence::Normal,
            id: crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(51)),
            task,
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::at_due(),
            ),
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        };
        let mut state = PersistedState::default();
        let actions = vec![
            // The doomed board (bound), a second (untouched) board.
            PersistenceAction::UpsertBoard(board_row(
                board,
                crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(7)),
            )),
            PersistenceAction::UpsertBoard(board_row(
                other,
                crate::test_support::test_binding(crate::ids::RemoteBoardId::deck(8)),
            )),
            PersistenceAction::UpsertStack(stack_row(stack, board)),
            PersistenceAction::UpsertStack(stack_row(other_stack, other)),
            PersistenceAction::UpsertTask(task_row(task, stack)),
            PersistenceAction::UpsertTask(task_row(other_task, other_stack)),
            PersistenceAction::UpsertLabel(label_row(label, board)),
            PersistenceAction::UpsertReminderRule(rule.clone()),
            PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                reminder: crate::reminders::ReminderRef::Rule(rule.id),
                occurrence: ts(1_000),
                delivered_at: ts(1_001),
            }),
            PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                reminder: crate::reminders::ReminderRef::Default(task),
                occurrence: ts(2_000),
                delivered_at: ts(2_001),
            }),
            PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                reminder: crate::reminders::ReminderRef::Rule(rule.id),
                occurrence: ts(1_000),
                dismissed_at: ts(1_002),
            }),
            PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                reminder: crate::reminders::ReminderRef::Default(task),
                occurrence: ts(2_000),
                dismissed_at: ts(2_002),
            }),
            PersistenceAction::RecordReminderSnooze(crate::reminders::ReminderSnooze {
                reminder: crate::reminders::ReminderRef::Rule(rule.id),
                occurrence: ts(1_500),
                rescheduled_to: ts(9_000),
            }),
            PersistenceAction::RecordReminderSnooze(crate::reminders::ReminderSnooze {
                reminder: crate::reminders::ReminderRef::Default(task),
                occurrence: ts(2_500),
                rescheduled_to: ts(9_100),
            }),
            PersistenceAction::SetTaskRemindersMuted(task, true),
            // Ops: the board's own, its children's, and the other
            // board's (untouched).
            PersistenceAction::EnqueueOp(crate::outbox::PendingOp {
                op_id: OpId(uuid::Uuid::from_u128(61)),
                op: crate::outbox::LocalOp::UpdateBoard(board),
                queued_at: ts(200),
            }),
            PersistenceAction::EnqueueOp(crate::outbox::PendingOp {
                op_id: OpId(uuid::Uuid::from_u128(62)),
                op: crate::outbox::LocalOp::UpdateTask(task),
                queued_at: ts(200),
            }),
            PersistenceAction::EnqueueOp(crate::outbox::PendingOp {
                op_id: OpId(uuid::Uuid::from_u128(63)),
                op: crate::outbox::LocalOp::DeleteStack(stack),
                queued_at: ts(200),
            }),
            PersistenceAction::EnqueueOp(crate::outbox::PendingOp {
                op_id: OpId(uuid::Uuid::from_u128(64)),
                op: crate::outbox::LocalOp::DeleteLabel(label),
                queued_at: ts(200),
            }),
            PersistenceAction::EnqueueOp(crate::outbox::PendingOp {
                op_id: OpId(uuid::Uuid::from_u128(65)),
                op: crate::outbox::LocalOp::UpdateTask(other_task),
                queued_at: ts(200),
            }),
            PersistenceAction::UpsertValidators(ValidatorKey::Boards, SyncValidators::default()),
            PersistenceAction::UpsertValidators(
                ValidatorKey::Stacks(crate::ids::RemoteBoardId::deck(7)),
                SyncValidators::default(),
            ),
            PersistenceAction::UpsertValidators(
                ValidatorKey::Stacks(crate::ids::RemoteBoardId::deck(8)),
                SyncValidators::default(),
            ),
            PersistenceAction::UpsertSyncStatus(
                board,
                SyncStatus {
                    phase: crate::state::SyncPhase::Idle,
                    last_success: Some(ts(300)),
                    pending_ops: 0,
                    counters: crate::state::SyncCounters::default(),
                    ..SyncStatus::default()
                },
            ),
        ];
        apply_actions(&mut state, &actions);

        apply_actions(&mut state, &[PersistenceAction::ClearBoardContent(board)]);

        assert!(
            state.stacks.contains_key(&other_stack),
            "the other board's stack survives"
        );
        assert!(
            state.tasks.contains_key(&other_task),
            "the other board's task survives"
        );
        assert!(
            !state.stacks.contains_key(&stack)
                && !state.tasks.contains_key(&task)
                && !state.labels.contains_key(&label),
            "the board's content rows are gone"
        );
        assert!(
            state.boards.contains_key(&board),
            "the board row (identity, binding, clocks) survives"
        );
        let remaining_ops: Vec<_> = state.outbox.iter().map(|o| o.op_id.0).collect();
        assert_eq!(
            remaining_ops,
            vec![uuid::Uuid::from_u128(65)],
            "only the other board's op survives"
        );
        assert!(
            !state.validators.contains_key(&ValidatorKey::Boards)
                && !state
                    .validators
                    .contains_key(&ValidatorKey::Stacks(crate::ids::RemoteBoardId::deck(7))),
            "the board's validators are cleared"
        );
        assert!(
            state
                .validators
                .contains_key(&ValidatorKey::Stacks(crate::ids::RemoteBoardId::deck(8))),
            "the other board's validators survive"
        );
        assert!(state.reminders.rules.is_empty());
        assert!(state.reminders.deliveries.is_empty());
        assert!(
            state.reminders.dismissals.is_empty(),
            "the board's dismissal facts clear with its content"
        );
        assert!(
            state.reminders.snoozes.is_empty(),
            "the board's snooze links clear with its content"
        );
        assert!(!state.reminders.muted.contains(&task));
        assert_eq!(
            state.sync.aggregate().last_success,
            Some(ts(300)),
            "sync status survives"
        );
        assert_eq!(state.sync.aggregate().pending_ops, 1);
    }

    // ---- corruption_detail + the cascade arms (#1612) -----------------

    #[test]
    fn corruption_detail_splits_the_variants() {
        let detail = CorruptionDetail {
            table: Some(PersistedTable::Tasks),
            row: Some(uuid::Uuid::from_u128(9)),
            stage: None,
            reason: None,
        };
        let corrupted = RepositoryError::corrupted(detail);
        assert_eq!(corrupted.corruption_detail(), Some(detail));
        assert_eq!(RepositoryError::Unavailable.corruption_detail(), None);
        let rejected = RepositoryError::rejected(CorruptionDetail::staged(
            DecodeStage::Invariant,
            DecodeReason::ConstraintViolation,
        ));
        assert_eq!(rejected.corruption_detail(), None);
    }

    #[test]
    fn delete_reminder_rule_cascades_only_its_rows() {
        let rule = |raw: u128| crate::reminders::ReminderRule {
            insistence: Insistence::Normal,
            id: crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(raw)),
            task: crate::ids::TaskId::from(uuid::Uuid::from_u128(1)),
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::at_due(),
            ),
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        };
        let (keep, drop) = (rule(10), rule(11));
        let delivery = |raw: i64, reminder: crate::reminders::ReminderRef| {
            crate::reminders::ReminderDelivery {
                reminder,
                occurrence: ts(raw),
                delivered_at: ts(raw + 1),
            }
        };
        let dismissal = |raw: i64,
                         reminder: crate::reminders::ReminderRef|
         -> crate::reminders::ReminderDismissal {
            crate::reminders::ReminderDismissal {
                reminder,
                occurrence: ts(raw),
                dismissed_at: ts(raw + 2),
            }
        };
        let snooze_key =
            |reminder: crate::reminders::ReminderRef| crate::reminders::ReminderSnoozeKey {
                reminder,
                occurrence: ts(5_000),
            };
        let mut state = PersistedState::default();
        state.reminders.rules.insert(keep.id, keep.clone());
        state.reminders.rules.insert(drop.id, drop.clone());
        for rule_ref in [
            crate::reminders::ReminderRef::Rule(keep.id),
            crate::reminders::ReminderRef::Rule(drop.id),
        ] {
            state.reminders.deliveries.insert(delivery(1_000, rule_ref));
            state
                .reminders
                .dismissals
                .insert(dismissal(1_000, rule_ref));
            state
                .reminders
                .snoozes
                .insert(snooze_key(rule_ref), ts(6_000));
        }
        apply_actions(
            &mut state,
            &[PersistenceAction::DeleteReminderRule(drop.id)],
        );
        assert!(!state.reminders.rules.contains_key(&drop.id));
        assert!(state.reminders.rules.contains_key(&keep.id));
        let keep_ref = crate::reminders::ReminderRef::Rule(keep.id);
        let drop_ref = crate::reminders::ReminderRef::Rule(drop.id);
        assert!(
            state
                .reminders
                .deliveries
                .iter()
                .all(|d| d.reminder == keep_ref),
            "the dropped rule's deliveries die with it"
        );
        assert!(
            state
                .reminders
                .dismissals
                .iter()
                .all(|d| d.reminder == keep_ref),
            "the dropped rule's dismissals die with it"
        );
        assert!(
            state
                .reminders
                .snoozes
                .keys()
                .all(|key| key.reminder == keep_ref),
            "the dropped rule's snooze links die with it"
        );
        let _ = (keep_ref, drop_ref);
    }

    #[test]
    fn a_wipe_dooms_only_the_boards_queued_ref_deletes() {
        let board_row = |id| crate::entities::Board {
            id,
            remote: None,
            title: format!("board {id:?}"),
            color: crate::entities::Color::new("00ff00"),
            archived: false,
            deleted: false,
            clocks: crate::entities::BoardClocks {
                title: ts(100),
                color: ts(100),
                archived: ts(100),
                deleted: ts(100),
            },
            authors: crate::entities::BoardAuthors::default(),
            remote_seen: None,
        };
        let (board, other) = (
            crate::ids::BoardId::from(uuid::Uuid::from_u128(1)),
            crate::ids::BoardId::from(uuid::Uuid::from_u128(2)),
        );
        let mut state = PersistedState::default();
        state.boards.insert(board, board_row(board));
        state.boards.insert(other, board_row(other));
        let ref_delete = |op: u128, board: crate::ids::BoardId| -> crate::outbox::PendingOp {
            crate::outbox::PendingOp {
                op_id: OpId(uuid::Uuid::from_u128(op)),
                op: crate::outbox::LocalOp::DeleteRemoteCard {
                    board,
                    card: crate::ids::RemoteCardRef {
                        board: crate::ids::RemoteBoardId::deck(7),
                        stack: crate::ids::RemoteStackId::deck(1),
                        card: crate::ids::RemoteCardId::deck(1),
                    },
                },
                queued_at: ts(200),
            }
        };
        state.outbox = vec![ref_delete(61, board), ref_delete(62, other)];
        apply_actions(&mut state, &[PersistenceAction::ClearBoardContent(board)]);
        let remaining: Vec<_> = state.outbox.iter().map(|o| o.op_id.0).collect();
        assert_eq!(
            remaining,
            vec![uuid::Uuid::from_u128(62)],
            "only the other board's ref-delete survives"
        );
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        #[test]
        fn empty_batch_is_identity(state in test_support::persisted_state_strategy()) {
            // Identity is claimed on invariant-satisfying states: normalize
            // the derived projection by running the (empty) batch once.
            let mut expected = state.clone();
            apply_actions(&mut expected, &[]);
            let mut got = state;
            apply_actions(&mut got, &[]);
            prop_assert_eq!(got, expected);
        }
    }

    // ---- Reminder actions (chunk-1 semantics, defined once here) ------

    fn time_entry(raw: u128, start: i64, end: Option<i64>) -> crate::tracking::TimeEntry {
        crate::tracking::TimeEntry {
            id: crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(raw)),
            task: crate::ids::TaskId::from(uuid::Uuid::from_u128(900)),
            task_title: "task 900".into(),
            start: ts(start),
            end: end.map(ts),
            created_at: ts(100),
            updated_at: ts(100),
            kind: crate::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    #[test]
    fn upsert_time_entry_replaces_by_id() {
        let mut state = PersistedState::default();
        let entry = time_entry(1, 1_000, None);
        apply_actions(
            &mut state,
            &[PersistenceAction::UpsertTimeEntry(entry.clone())],
        );
        let mut stamped = entry.clone();
        stamped.end = Some(ts(2_000));
        stamped.updated_at = ts(2_500);
        apply_actions(&mut state, &[PersistenceAction::UpsertTimeEntry(stamped)]);
        assert_eq!(state.tracking.entries.len(), 1, "replace, not append");
        assert_eq!(
            state.tracking.entries[&entry.id].end,
            Some(ts(2_000)),
            "the second write wins"
        );
    }

    #[test]
    fn delete_time_entry_removes_the_row() {
        let mut state = PersistedState::default();
        let entry = time_entry(1, 1_000, Some(2_000));
        apply_actions(&mut state, &[PersistenceAction::UpsertTimeEntry(entry)]);
        apply_actions(
            &mut state,
            &[PersistenceAction::DeleteTimeEntry(
                crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(1)),
            )],
        );
        assert!(state.tracking.entries.is_empty(), "the row is gone");
        // Removing an absent row is fine (the repeat is benign).
        apply_actions(
            &mut state,
            &[PersistenceAction::DeleteTimeEntry(
                crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(1)),
            )],
        );
    }

    // ---- Habit actions (DR-6/5 semantics, defined once here) ----------

    fn habit_row(raw: u128) -> crate::habit::Habit {
        crate::habit::Habit {
            id: crate::ids::HabitId::from(uuid::Uuid::from_u128(raw)),
            board: crate::ids::BoardId::from(uuid::Uuid::from_u128(900)),
            title: format!("habit {raw}"),
            description: String::new(),
            target: crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(1).unwrap()),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: crate::habit::HabitClocks::all(ts(100)),
            continued_from: None,
            deleted: false,
            by: None,

            paused_until: None,
            pause_span: None,
        }
    }

    #[test]
    fn upsert_habit_replaces_by_id() {
        let mut state = PersistedState::default();
        let habit = habit_row(1);
        apply_actions(&mut state, &[PersistenceAction::UpsertHabit(habit.clone())]);
        let mut renamed = habit.clone();
        renamed.title = "renamed".into();
        renamed.clocks.title = ts(200);
        apply_actions(&mut state, &[PersistenceAction::UpsertHabit(renamed)]);
        assert_eq!(state.habits.habits.len(), 1, "replace, not append");
        assert_eq!(state.habits.habits[&habit.id].title, "renamed");
    }

    fn habit_event_row(raw: u128) -> crate::habit_event::HabitEvent {
        crate::habit_event::HabitEvent {
            id: crate::habit_event::HabitEventId::from(uuid::Uuid::from_u128(raw)),
            habit: crate::ids::HabitId::from(uuid::Uuid::from_u128(1)),
            kind: crate::habit_event::HabitEventKind::Completion,
            at: ts(1_000),
            by: None,
            deleted: None,
        }
    }

    #[test]
    fn upsert_habit_event_replaces_by_id_and_the_tombstone_rides_the_row() {
        let mut state = PersistedState::default();
        let event = habit_event_row(10);
        apply_actions(&mut state, &[PersistenceAction::UpsertHabitEvent(event)]);
        assert_eq!(state.habits.events.len(), 1);
        assert!(state.habits.events[&event.id].is_live());
        // An older re-emission of the same id replaces (the entity-upsert
        // discipline: identical uuid = identical fact; no LWW guard).
        let mut tombstoned = event;
        tombstoned.deleted = Some(crate::habit_event::HabitEventTombstone {
            at: ts(2_000),
            by: None,
        });
        apply_actions(
            &mut state,
            &[PersistenceAction::UpsertHabitEvent(tombstoned)],
        );
        assert_eq!(state.habits.events.len(), 1, "replace, not append");
        assert!(!state.habits.events[&tombstoned.id].is_live());
        // A second id is an independent row (set-union shape).
        let other = habit_event_row(11);
        apply_actions(&mut state, &[PersistenceAction::UpsertHabitEvent(other)]);
        assert_eq!(state.habits.events.len(), 2);
    }

    #[test]
    fn habit_events_round_trip_through_the_persisted_state_serde() {
        let mut state = PersistedState::default();
        let mut event = habit_event_row(12);
        event.by = Some(crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(9)));
        apply_actions(&mut state, &[PersistenceAction::UpsertHabitEvent(event)]);
        let json = serde_json::to_string(&state).expect("serializes");
        let decoded: PersistedState = serde_json::from_str(&json).expect("decodes");
        assert_eq!(decoded.habits.events, state.habits.events);
    }

    fn reminder_rule(raw: u128) -> crate::reminders::ReminderRule {
        crate::reminders::ReminderRule {
            insistence: Insistence::Normal,
            id: crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(raw)),
            task: crate::ids::TaskId::from(uuid::Uuid::from_u128(raw + 1)),
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::at_due(),
            ),
            created_at: ts(100),
            updated_at: ts(100),
            by: None,
        }
    }

    #[test]
    fn reminder_rule_upsert_replaces_by_id_and_delete_prunes_dependents() {
        let mut state = PersistedState::default();
        let rule = reminder_rule(1);
        apply_actions(
            &mut state,
            &[PersistenceAction::UpsertReminderRule(rule.clone())],
        );
        let mut renamed = rule.clone();
        renamed.kind = crate::reminders::ReminderKind::DueOffset(
            crate::reminders::ReminderOffset::before(chrono::TimeDelta::try_minutes(-5).unwrap())
                .unwrap(),
        );
        apply_actions(
            &mut state,
            &[PersistenceAction::UpsertReminderRule(renamed)],
        );
        assert_eq!(state.reminders.rules.len(), 1, "replace, not append");

        let r = crate::reminders::ReminderRef::Rule(rule.id);
        let task_ref = crate::reminders::ReminderRef::Default(rule.task);
        apply_actions(
            &mut state,
            &[
                PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                    reminder: r,
                    occurrence: ts(1_000),
                    delivered_at: ts(1_001),
                }),
                PersistenceAction::RecordReminderSnooze(crate::reminders::ReminderSnooze {
                    reminder: r,
                    occurrence: ts(2_000),
                    rescheduled_to: ts(3_000),
                }),
                PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                    reminder: r,
                    occurrence: ts(1_000),
                    dismissed_at: ts(1_002),
                }),
                // A default-reminder row must survive the rule delete.
                PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                    reminder: task_ref,
                    occurrence: ts(1_000),
                    delivered_at: ts(1_001),
                }),
                PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                    reminder: task_ref,
                    occurrence: ts(1_000),
                    dismissed_at: ts(1_002),
                }),
            ],
        );
        apply_actions(
            &mut state,
            &[PersistenceAction::DeleteReminderRule(rule.id)],
        );
        assert!(state.reminders.rules.is_empty());
        assert_eq!(
            state.reminders.deliveries.len(),
            1,
            "only the default-reminder delivery survives"
        );
        assert_eq!(
            state.reminders.dismissals.len(),
            1,
            "only the default-reminder dismissal survives"
        );
        assert!(state.reminders.snoozes.is_empty());
    }

    #[test]
    fn reminder_dismissal_replay_is_a_no_op_first_write_wins() {
        let mut state = PersistedState::default();
        let r = crate::reminders::ReminderRef::Default(crate::ids::TaskId::from(
            uuid::Uuid::from_u128(5),
        ));
        let first = crate::reminders::ReminderDismissal {
            reminder: r,
            occurrence: ts(1_000),
            dismissed_at: ts(1_002),
        };
        let replay = crate::reminders::ReminderDismissal {
            reminder: r,
            occurrence: ts(1_000),
            dismissed_at: ts(9_999),
        };
        apply_actions(
            &mut state,
            &[
                PersistenceAction::RecordReminderDismissal(first),
                PersistenceAction::RecordReminderDismissal(replay),
            ],
        );
        assert_eq!(
            state
                .reminders
                .dismissals
                .iter()
                .copied()
                .collect::<Vec<_>>(),
            vec![first],
            "the replay must not replace the first dismissal"
        );
    }

    #[test]
    fn reminder_delivery_replay_is_a_no_op_first_write_wins() {
        let mut state = PersistedState::default();
        let r = crate::reminders::ReminderRef::Default(crate::ids::TaskId::from(
            uuid::Uuid::from_u128(5),
        ));
        let first = crate::reminders::ReminderDelivery {
            reminder: r,
            occurrence: ts(1_000),
            delivered_at: ts(1_001),
        };
        let replay = crate::reminders::ReminderDelivery {
            reminder: r,
            occurrence: ts(1_000),
            delivered_at: ts(9_999),
        };
        apply_actions(
            &mut state,
            &[
                PersistenceAction::RecordReminderDelivery(first),
                PersistenceAction::RecordReminderDelivery(replay),
            ],
        );
        assert_eq!(
            state
                .reminders
                .deliveries
                .iter()
                .copied()
                .collect::<Vec<_>>(),
            vec![first],
            "the replay must not replace the first proof"
        );
    }

    /// P-I (the interpretation pin): `PruneReminderDeliveries` removes
    /// exactly the named rows; a replayed identical prune is a no-op; a
    /// prune naming absent rows is a no-op. The interpretation is a dumb
    /// set difference — the sqlite twin's per-row DELETEs execute the
    /// same shape (the lockstep contract, pinned repository-side).
    #[test]
    fn prune_reminder_deliveries_is_an_idempotent_set_difference() {
        let mut state = PersistedState::default();
        let r = crate::reminders::ReminderRef::Default(crate::ids::TaskId::from(
            uuid::Uuid::from_u128(5),
        ));
        let doomed = crate::reminders::ReminderDelivery {
            reminder: r,
            occurrence: ts(1_000),
            delivered_at: ts(1_001),
        };
        let kept = crate::reminders::ReminderDelivery {
            reminder: r,
            occurrence: ts(2_000),
            delivered_at: ts(2_001),
        };
        apply_actions(
            &mut state,
            &[
                PersistenceAction::RecordReminderDelivery(doomed),
                PersistenceAction::RecordReminderDelivery(kept),
            ],
        );
        apply_actions(
            &mut state,
            &[PersistenceAction::PruneReminderDeliveries(vec![
                doomed,
                // An absent row named alongside the doomed one: skipped.
                crate::reminders::ReminderDelivery {
                    reminder: r,
                    occurrence: ts(50_000),
                    delivered_at: ts(50_001),
                },
            ])],
        );
        assert_eq!(
            state
                .reminders
                .deliveries
                .iter()
                .copied()
                .collect::<Vec<_>>(),
            vec![kept],
            "exactly the named present rows go"
        );
        // A replayed identical prune is a no-op.
        apply_actions(
            &mut state,
            &[PersistenceAction::PruneReminderDeliveries(vec![doomed])],
        );
        assert_eq!(
            state
                .reminders
                .deliveries
                .iter()
                .copied()
                .collect::<Vec<_>>(),
            vec![kept],
            "the replayed prune changes nothing"
        );
    }

    /// A prune batch rides the same `apply_actions` tail as every other
    /// batch: the post-batch derivations (snooze compaction) still run
    /// after it — order-orthogonality.
    #[test]
    fn a_prune_batch_still_runs_the_post_batch_derivations() {
        let mut state = PersistedState::default();
        let r = crate::reminders::ReminderRef::Default(crate::ids::TaskId::from(
            uuid::Uuid::from_u128(6),
        ));
        let settled = |occ: i64| crate::reminders::ReminderDelivery {
            reminder: r,
            occurrence: ts(occ),
            delivered_at: ts(occ + 1),
        };
        let dismissed = |occ: i64| crate::reminders::ReminderDismissal {
            reminder: r,
            occurrence: ts(occ),
            dismissed_at: ts(occ + 2),
        };
        apply_actions(
            &mut state,
            &[
                PersistenceAction::RecordReminderDelivery(settled(1_000)),
                PersistenceAction::RecordReminderDismissal(dismissed(1_000)),
                PersistenceAction::RecordReminderDelivery(settled(2_000)),
                PersistenceAction::RecordReminderDismissal(dismissed(2_000)),
                PersistenceAction::RecordReminderSnooze(crate::reminders::ReminderSnooze {
                    reminder: r,
                    occurrence: ts(1_000),
                    rescheduled_to: ts(2_000),
                }),
            ],
        );
        apply_actions(
            &mut state,
            &[PersistenceAction::PruneReminderDeliveries(vec![settled(
                1_000,
            )])],
        );
        assert!(
            state.reminders.snoozes.is_empty(),
            "the fully-dismissed link compacts in the same batch as the prune"
        );
    }

    #[test]
    fn reminder_snooze_replaces_the_prior_link_for_the_same_key() {
        let mut state = PersistedState::default();
        let r = crate::reminders::ReminderRef::Default(crate::ids::TaskId::from(
            uuid::Uuid::from_u128(5),
        ));
        let first = crate::reminders::ReminderSnooze {
            reminder: r,
            occurrence: ts(1_000),
            rescheduled_to: ts(2_000),
        };
        let second = crate::reminders::ReminderSnooze {
            reminder: r,
            occurrence: ts(1_000),
            rescheduled_to: ts(3_000),
        };
        apply_actions(
            &mut state,
            &[
                PersistenceAction::RecordReminderSnooze(first),
                PersistenceAction::RecordReminderSnooze(second),
            ],
        );
        assert_eq!(
            state
                .reminders
                .snoozes
                .get(&crate::reminders::ReminderSnoozeKey {
                    reminder: r,
                    occurrence: ts(1_000),
                }),
            Some(&ts(3_000))
        );
        assert_eq!(state.reminders.snoozes.len(), 1);
    }

    #[test]
    fn task_mute_toggles_membership_without_touching_the_banner_inputs() {
        let mut state = PersistedState::default();
        let task = crate::ids::TaskId::from(uuid::Uuid::from_u128(5));
        apply_actions(
            &mut state,
            &[
                PersistenceAction::SetTaskRemindersMuted(task, true),
                PersistenceAction::SetTaskRemindersMuted(task, true),
            ],
        );
        assert_eq!(state.reminders.muted.len(), 1, "set is idempotent");
        apply_actions(
            &mut state,
            &[PersistenceAction::SetTaskRemindersMuted(task, false)],
        );
        assert!(state.reminders.muted.is_empty());
    }

    /// Re-timed 2026-10-26 (#474): delivery-keyed compaction was the
    /// pre-R3 contract; DR-1 R3
    /// (`.artifacts/plans/2026-10-25-reminder-rule-sync-design-round-plan.md`
    /// §4-R3) makes dismissal the settle. The persistence half of the
    /// old pin is intact: the compaction still lands in the same
    /// post-pass batch, keyed on both endpoints dismissed.
    #[test]
    fn snooze_compaction_prunes_only_fully_dismissed_links() {
        let mut state = PersistedState::default();
        let r = crate::reminders::ReminderRef::Default(crate::ids::TaskId::from(
            uuid::Uuid::from_u128(5),
        ));
        let snooze = |from: i64, to: i64| crate::reminders::ReminderSnooze {
            reminder: r,
            occurrence: ts(from),
            rescheduled_to: ts(to),
        };
        let delivery = |at: i64| crate::reminders::ReminderDelivery {
            reminder: r,
            occurrence: ts(at),
            delivered_at: ts(at + 1),
        };
        let dismissal = |at: i64| crate::reminders::ReminderDismissal {
            reminder: r,
            occurrence: ts(at),
            dismissed_at: ts(at + 2),
        };
        // Pruned: both endpoints delivered AND dismissed.
        let settled = snooze(1_000, 2_000);
        // Pruned: both endpoints dismissed, deliveries irrelevant now —
        // an undelivered-∧-dismissed link is equally dead in both readers.
        let settled_undelivered = snooze(3_000, 4_000);
        // Kept: both endpoints delivered but UNDISMISSED — the old
        // contract's "settled" link, now the live-surface discriminator.
        let live_delivered = snooze(5_000, 6_000);
        // Kept: only the source dismissed.
        let source_dismissed = snooze(7_000, 8_000);
        // Kept: only the target dismissed.
        let target_dismissed = snooze(9_000, 10_000);
        apply_actions(
            &mut state,
            &[
                PersistenceAction::RecordReminderSnooze(settled),
                PersistenceAction::RecordReminderSnooze(settled_undelivered),
                PersistenceAction::RecordReminderSnooze(live_delivered),
                PersistenceAction::RecordReminderSnooze(source_dismissed),
                PersistenceAction::RecordReminderSnooze(target_dismissed),
                PersistenceAction::RecordReminderDelivery(delivery(1_000)),
                PersistenceAction::RecordReminderDelivery(delivery(2_000)),
                PersistenceAction::RecordReminderDelivery(delivery(5_000)),
                PersistenceAction::RecordReminderDelivery(delivery(6_000)),
                PersistenceAction::RecordReminderDelivery(delivery(8_000)),
                PersistenceAction::RecordReminderDismissal(dismissal(1_000)),
                PersistenceAction::RecordReminderDismissal(dismissal(2_000)),
                PersistenceAction::RecordReminderDismissal(dismissal(3_000)),
                PersistenceAction::RecordReminderDismissal(dismissal(4_000)),
                PersistenceAction::RecordReminderDismissal(dismissal(7_000)),
                PersistenceAction::RecordReminderDismissal(dismissal(10_000)),
            ],
        );
        let key = |at: i64| crate::reminders::ReminderSnoozeKey {
            reminder: r,
            occurrence: ts(at),
        };
        assert!(
            !state.reminders.snoozes.contains_key(&key(1_000))
                && !state.reminders.snoozes.contains_key(&key(3_000)),
            "fully-dismissed links prune in the same post-pass, delivered or not"
        );
        assert!(
            state.reminders.snoozes.contains_key(&key(5_000))
                && state.reminders.snoozes.contains_key(&key(7_000))
                && state.reminders.snoozes.contains_key(&key(9_000)),
            "a link with any undismissed endpoint still influences the walk"
        );
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        #[test]
        fn p5_settlement_roundtrip_through_apply_actions(
            (app, reminders) in test_support::app_state_strategy()
                .prop_map(|app| (app.tasks.clone(), app.reminders.clone())),
            offset in test_support::reminder_offset_strategy(),
            now in test_support::timestamp_strategy(),
            snooze_mask in any::<u64>(),
            mute_mask in any::<u64>(),
        ) {
            let defaults = crate::reminders::ReminderDefaults { default_before: offset };
            let target = now + chrono::TimeDelta::try_minutes(10).unwrap();
            let f1 = crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &reminders, &defaults, now);
            let mut actions = Vec::new();
            let mut batch_snoozed = std::collections::BTreeSet::new();
            for (i, f) in f1.iter().enumerate() {
                actions.push(PersistenceAction::RecordReminderDelivery(
                    crate::reminders::ReminderDelivery {
                        reminder: f.reminder,
                        occurrence: f.occurrence,
                        delivered_at: now,
                    },
                ));
                // Snooze a subset with a strictly future target: the
                // delivery settles the original occurrence, the link
                // moves the next one.
                if (snooze_mask >> i) & 1 == 1 {
                    batch_snoozed.insert(f.reminder);
                    actions.push(PersistenceAction::RecordReminderSnooze(
                        crate::reminders::ReminderSnooze {
                            reminder: f.reminder,
                            occurrence: f.occurrence,
                            rescheduled_to: target,
                        },
                    ));
                }
            }
            for (i, task_id) in app.keys().enumerate() {
                if (mute_mask >> (i % 64)) & 1 == 1 {
                    actions.push(PersistenceAction::SetTaskRemindersMuted(*task_id, true));
                }
            }
            let mut state = PersistedState {
                reminders,
                ..PersistedState::default()
            };
            apply_actions(&mut state, &actions);
            let settled = &state.reminders;

            // (a) nothing fires again at `now`...
            let f2 = crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), settled, &defaults, now);
            prop_assert!(f2.is_empty(), "settled occurrences must not refire");
            // (b) reminders THIS batch snoozed stay quiet below their
            // (now + 10 m) target. Only the batch's own links qualify as
            // the suppressed set: a generated link's target may land
            // inside the probe window, and firing exactly at a link's
            // target is legal (P7) — a reminder-identity proxy over all
            // links would forbid that legal fire.
            let probe = now + chrono::TimeDelta::try_minutes(9).unwrap();
            let at_probe = crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), settled, &defaults, probe);
            prop_assert!(
                at_probe
                    .iter()
                    .all(|f| !batch_snoozed.contains(&f.reminder) || f.occurrence >= target),
                "a batch-snoozed reminder must not fire below its target"
            );
            // (c) muted tasks contribute zero task firings.
            let fired_tasks: std::collections::BTreeSet<_> =
                crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), settled, &defaults, now + chrono::TimeDelta::try_minutes(20).unwrap())
                    .into_iter()
                    .filter_map(|f| match f.anchor {
                        crate::reminders::ReminderAnchor::Task(t) => Some(t),
                        crate::reminders::ReminderAnchor::Alarm(_)
                        | crate::reminders::ReminderAnchor::Break(_)
                        | crate::reminders::ReminderAnchor::Tracker(_) => None,
                    })
                    .collect();
            prop_assert!(fired_tasks.iter().all(|t| !settled.muted.contains(t)));
            // (d) persisted invariants: <= 1 delivery and <= 1 dismissal
            // per key; compacted (a surviving link has at least one
            // undismissed endpoint — the dismissal-keyed criterion).
            let keys: std::collections::BTreeSet<_> = settled
                .deliveries
                .iter()
                .map(|d| (d.reminder, d.occurrence))
                .collect();
            prop_assert_eq!(keys.len(), settled.deliveries.len());
            let dismissal_keys: std::collections::BTreeSet<_> = settled
                .dismissals
                .iter()
                .map(|d| (d.reminder, d.occurrence))
                .collect();
            prop_assert_eq!(dismissal_keys.len(), settled.dismissals.len());
            for key in settled.snoozes.keys() {
                prop_assert!(
                    !settled.is_dismissed(&key.reminder, &key.occurrence)
                        || !settled.is_dismissed(&key.reminder, &settled.snoozes[key])
                );
            }
        }

        #[test]
        fn compaction_is_unobservable_in_due_firings(
            (app, reminders) in test_support::app_state_strategy()
                .prop_map(|app| (app.tasks.clone(), app.reminders.clone())),
            offset in test_support::reminder_offset_strategy(),
            now in test_support::timestamp_strategy(),
        ) {
            let defaults = crate::reminders::ReminderDefaults { default_before: offset };
            let mut normalized = PersistedState {
                reminders: reminders.clone(),
                ..PersistedState::default()
            };
            apply_actions(&mut normalized, &[]);
            let got_plain = crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &reminders, &defaults, now);
            let got_compacted =
                crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &normalized.reminders, &defaults, now);
            prop_assert_eq!(got_plain, got_compacted);
            // The second reader (the resurrection hole): the in-app
            // surface must be equally untouched by the post-pass.
            prop_assert_eq!(
                crate::reminders::active_notifications(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &reminders, &defaults, now),
                crate::reminders::active_notifications(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &normalized.reminders, &defaults, now),
                "compaction never changes the active surface",
            );
        }

        #[test]
        fn compaction_is_unobservable_on_hand_uncompacted_states(
            (app, reminders) in test_support::app_state_strategy()
                .prop_map(|app| (app.tasks.clone(), app.reminders.clone())),
            offset in test_support::reminder_offset_strategy(),
            now in test_support::timestamp_strategy(),
        ) {
            let defaults = crate::reminders::ReminderDefaults { default_before: offset };
            // Un-compact: dismiss both endpoints of an existing link, the
            // representable-but-unsanctioned shape the (dismissal-keyed)
            // normalization prunes.
            let mut dirty = reminders.clone();
            if let Some((&key, &target)) = reminders.snoozes.iter().next() {
                for occurrence in [key.occurrence, target] {
                    dirty.dismissals.insert(crate::reminders::ReminderDismissal {
                        reminder: key.reminder,
                        occurrence,
                        dismissed_at: now,
                    });
                }
            }
            let mut normalized = PersistedState {
                reminders: dirty.clone(),
                ..PersistedState::default()
            };
            apply_actions(&mut normalized, &[]);
            prop_assert_eq!(
                crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &dirty, &defaults, now),
                crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &normalized.reminders, &defaults, now)
            );
            prop_assert_eq!(
                crate::reminders::active_notifications(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &dirty, &defaults, now),
                crate::reminders::active_notifications(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &normalized.reminders, &defaults, now),
                "compaction never changes the active surface",
            );
        }

        #[test]
        fn the_post_pass_never_resurrects_a_dismissed_notification(
            (app, reminders) in test_support::app_state_strategy()
                .prop_map(|app| (app.tasks.clone(), app.reminders.clone())),
            offset in test_support::reminder_offset_strategy(),
            now in test_support::timestamp_strategy(),
        ) {
            let defaults = crate::reminders::ReminderDefaults { default_before: offset };
            let due_before: std::collections::BTreeSet<_> =
                crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &reminders, &defaults, now)
                    .into_iter()
                    .map(|f| (f.reminder, f.occurrence))
                    .collect();
            let active_before: std::collections::BTreeSet<_> =
                crate::reminders::active_notifications(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &reminders, &defaults, now)
                    .into_iter()
                    .map(|n| (n.reminder, n.occurrence))
                    .collect();
            let mut after = PersistedState {
                reminders: reminders.clone(),
                ..PersistedState::default()
            };
            apply_actions(&mut after, &[]);
            let due_after: std::collections::BTreeSet<_> =
                crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &after.reminders, &defaults, now)
                    .into_iter()
                    .map(|f| (f.reminder, f.occurrence))
                    .collect();
            let active_after: std::collections::BTreeSet<_> =
                crate::reminders::active_notifications(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &after.reminders, &defaults, now)
                    .into_iter()
                    .map(|n| (n.reminder, n.occurrence))
                    .collect();
            // Directional (arbitrary states): the post-pass never ADDS a
            // firing or an active row. Two-sided equality is the ruled
            // composition's interior-settlement exception (a dismissed
            // walk prefix reclaims its unreachable tail); recorded
            // behavior, pinned deterministically by the mis-order
            // catcher. The active reader is the point: under the old
            // delivery-keyed criteria this subset law fails on the
            // resurrection trace.
            prop_assert!(due_after.is_subset(&due_before));
            prop_assert!(active_after.is_subset(&active_before));
        }
    }

    #[test]
    fn invalid_validator_key_string_is_rejected() {
        assert!(serde_json::from_str::<ValidatorKey>("\"not-a-key\"").is_err());
        assert!(serde_json::from_str::<ValidatorKey>("\"stacks:\"").is_err());
    }

    #[test]
    fn archived_stacks_validator_key_roundtrips_through_serde() {
        let key = ValidatorKey::ArchivedStacks(crate::ids::RemoteBoardId::deck(9));
        let back: ValidatorKey =
            serde_json::from_str(&serde_json::to_string(&key).unwrap()).unwrap();
        assert_eq!(back, key);
        assert_eq!(
            serde_json::to_string(&key).unwrap(),
            serde_json::to_string("archived_stacks:9").unwrap(),
            "the wire tag is the storage codec's text form"
        );
    }

    // ---- Alarm settlement (chunk-7): the prune and its property set --

    fn adhoc_alarm(raw: u128, fire_at_secs: i64) -> crate::reminders::AdhocAlarm {
        crate::reminders::AdhocAlarm {
            insistence: Insistence::Normal,
            id: crate::ids::AdhocAlarmId::from(uuid::Uuid::from_u128(raw)),
            label: "steep the tea".into(),
            fire_at: ts(fire_at_secs),
            created_at: ts(100),
        }
    }

    #[test]
    fn adhoc_alarm_delete_cascades_dependents_and_nothing_elses() {
        let mut state = PersistedState::default();
        let a = adhoc_alarm(30, 1_000);
        let task = crate::ids::TaskId::from(uuid::Uuid::from_u128(5));
        let task_ref = crate::reminders::ReminderRef::Default(task);
        apply_actions(
            &mut state,
            &[
                PersistenceAction::UpsertAdhocAlarm(a.clone()),
                PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                    reminder: crate::reminders::ReminderRef::Adhoc(a.id),
                    occurrence: ts(1_000),
                    delivered_at: ts(1_001),
                }),
                PersistenceAction::RecordReminderSnooze(crate::reminders::ReminderSnooze {
                    reminder: crate::reminders::ReminderRef::Adhoc(a.id),
                    occurrence: ts(2_000),
                    rescheduled_to: ts(3_000),
                }),
                PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                    reminder: crate::reminders::ReminderRef::Adhoc(a.id),
                    occurrence: ts(1_000),
                    dismissed_at: ts(1_002),
                }),
                // A task-reminder row must survive the alarm delete.
                PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                    reminder: task_ref,
                    occurrence: ts(1_000),
                    delivered_at: ts(1_001),
                }),
                PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                    reminder: task_ref,
                    occurrence: ts(1_000),
                    dismissed_at: ts(1_002),
                }),
            ],
        );
        apply_actions(&mut state, &[PersistenceAction::DeleteAdhocAlarm(a.id)]);
        assert!(state.reminders.alarms.is_empty());
        assert_eq!(
            state.reminders.deliveries.len(),
            1,
            "only the task-reminder delivery survives"
        );
        assert_eq!(
            state.reminders.dismissals.len(),
            1,
            "only the task-reminder dismissal survives"
        );
        assert!(state.reminders.snoozes.is_empty());
    }

    #[test]
    fn cancelled_alarm_is_quiet_at_every_now() {
        let mut state = PersistedState::default();
        let a = adhoc_alarm(31, 500);
        let alarm_id = a.id;
        apply_actions(
            &mut state,
            &[PersistenceAction::UpsertAdhocAlarm(a.clone())],
        );
        // Fires before the cancel...
        let app: AppState = state.clone().into();
        let defaults = crate::reminders::ReminderDefaults::default();
        assert_eq!(
            crate::reminders::due_firings(
                &app.tasks,
                &state.tracking,
                &crate::habit::HabitState::default(),
                test_day(),
                &state.reminders,
                &defaults,
                ts(500)
            )
            .len(),
            1
        );
        // ...and never after it: the batch `CancelAdhocAlarm` plans is
        // exactly `DeleteAdhocAlarm`, and nothing can re-fire from a
        // pruned map row (snooze links go with the row).
        apply_actions(
            &mut state,
            &[
                PersistenceAction::RecordReminderSnooze(crate::reminders::ReminderSnooze {
                    reminder: crate::reminders::ReminderRef::Adhoc(alarm_id),
                    occurrence: ts(500),
                    rescheduled_to: ts(9_000),
                }),
                PersistenceAction::DeleteAdhocAlarm(alarm_id),
            ],
        );
        for now in [499, 500, 9_000, 10_000] {
            let app: AppState = state.clone().into();
            let firings = crate::reminders::due_firings(
                &app.tasks,
                &state.tracking,
                &crate::habit::HabitState::default(),
                test_day(),
                &state.reminders,
                &defaults,
                ts(now),
            );
            assert!(
                firings
                    .iter()
                    .all(|f| f.reminder != crate::reminders::ReminderRef::Adhoc(alarm_id)),
                "no re-fire at now={now}"
            );
        }
    }

    #[test]
    fn the_prune_runs_after_compaction_settled_chain_reverts_then_prunes() {
        // Re-timed 2026-10-26 (#474): the mis-order catcher, re-keyed to
        // the dismissal criteria. A two-link chain (base→m→t) with base
        // and m delivered AND dismissed, t undelivered. Compaction
        // first drops the fully-dismissed base→m link, the walk reverts
        // to base, and the prune removes the alarm whose remaining m→t
        // link is unreachable garbage (the ruled interior-settlement
        // composition: the user settled the walk's reachable prefix).
        // Prune-first (or dropped) would read effective = t
        // (undelivered) and keep the zombie through round one.
        let mut state = PersistedState::default();
        let a = adhoc_alarm(32, 1_000);
        let reminder = crate::reminders::ReminderRef::Adhoc(a.id);
        apply_actions(
            &mut state,
            &[
                PersistenceAction::UpsertAdhocAlarm(a),
                PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                    reminder,
                    occurrence: ts(1_000),
                    delivered_at: ts(1_001),
                }),
                PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                    reminder,
                    occurrence: ts(2_000),
                    delivered_at: ts(2_001),
                }),
                PersistenceAction::RecordReminderSnooze(crate::reminders::ReminderSnooze {
                    reminder,
                    occurrence: ts(1_000),
                    rescheduled_to: ts(2_000),
                }),
                PersistenceAction::RecordReminderSnooze(crate::reminders::ReminderSnooze {
                    reminder,
                    occurrence: ts(2_000),
                    rescheduled_to: ts(3_000),
                }),
                PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                    reminder,
                    occurrence: ts(1_000),
                    dismissed_at: ts(1_002),
                }),
                PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                    reminder,
                    occurrence: ts(2_000),
                    dismissed_at: ts(2_002),
                }),
            ],
        );
        // One post-pass (the empty batch) must run compaction → prune.
        apply_actions(&mut state, &[]);
        assert!(
            state.reminders.alarms.is_empty(),
            "the settled alarm prunes in the same post-pass"
        );
    }

    #[test]
    fn prune_settled_alarms_keys_on_delivered_and_dismissed() {
        let mut state = PersistedState::default();
        // Delivered only: the fired-but-undismissed alarm is the live
        // in-app surface — it survives (the old contract pruned it here).
        let fired = adhoc_alarm(40, 1_000);
        // Delivered AND dismissed at the effective occurrence: settled,
        // pruned with all dependents in the same batch.
        let settled = adhoc_alarm(41, 2_000);
        // Dismissed but unfired (pre-dismissal is legal data): no
        // delivery, so not settled — survives and fires never.
        let predismissed = adhoc_alarm(42, 3_000);
        let fired_ref = crate::reminders::ReminderRef::Adhoc(fired.id);
        let settled_ref = crate::reminders::ReminderRef::Adhoc(settled.id);
        let predismissed_ref = crate::reminders::ReminderRef::Adhoc(predismissed.id);
        let delivery = |at: i64| {
            PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                reminder: settled_ref,
                occurrence: ts(at),
                delivered_at: ts(at + 1),
            })
        };
        apply_actions(
            &mut state,
            &[
                PersistenceAction::UpsertAdhocAlarm(fired.clone()),
                PersistenceAction::UpsertAdhocAlarm(settled.clone()),
                PersistenceAction::UpsertAdhocAlarm(predismissed.clone()),
                delivery(2_000),
                PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                    reminder: settled_ref,
                    occurrence: ts(2_000),
                    dismissed_at: ts(2_002),
                }),
                PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                    reminder: predismissed_ref,
                    occurrence: ts(3_000),
                    dismissed_at: ts(3_002),
                }),
                // A live delivery for the fired alarm: keeps it on the
                // surface, keyed delivered ∧ ¬dismissed.
                PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                    reminder: fired_ref,
                    occurrence: ts(1_000),
                    delivered_at: ts(1_001),
                }),
            ],
        );
        assert!(
            state.reminders.alarms.contains_key(&fired.id),
            "delivered-but-undismissed is the live surface, not a settle"
        );
        assert!(
            !state.reminders.alarms.contains_key(&settled.id),
            "delivered ∧ dismissed prunes in the same batch"
        );
        assert_eq!(
            state.reminders.deliveries.len(),
            1,
            "the settled alarm's delivery cascades; the fired alarm's survives"
        );
        assert!(state.reminders.is_delivered(&fired_ref, &ts(1_000)));
        assert!(
            state.reminders.alarms.contains_key(&predismissed.id),
            "dismissed-but-unfired has no delivery, so it is not settled"
        );
        let app: AppState = state.clone().into();
        for now in [3_000, 4_000, 10_000] {
            assert!(
                crate::reminders::due_firings(
                    &app.tasks,
                    &state.tracking,
                    &crate::habit::HabitState::default(),
                    test_day(),
                    &state.reminders,
                    &crate::reminders::ReminderDefaults::default(),
                    ts(now)
                )
                .iter()
                .all(|f| f.reminder != predismissed_ref),
                "a pre-dismissed alarm fires never"
            );
        }
        // Settled is a fixed point.
        apply_actions(&mut state, &[]);
        assert!(state.reminders.alarms.contains_key(&fired.id));
        assert!(state.reminders.alarms.contains_key(&predismissed.id));
    }

    #[test]
    #[allow(clippy::too_many_lines)] // the trace IS the scope proof
    fn dismissed_notification_does_not_resurrect_through_compaction() {
        // The design round's §1 resurrection trace, deterministic: fire
        // → snooze → fire → dismiss → the surface stays empty and every
        // dependent row is reclaimed in the dismissal batch's post-pass.
        // Red under the old criteria: the delivery batch pruned the row
        // (delivered-only), and with only the prune re-timed the
        // both-delivered compaction reverted the walk to the
        // undismissed base — the resurrected row this test forbids.
        let mut state = PersistedState::default();
        let a = adhoc_alarm(43, 1_000);
        let reminder = crate::reminders::ReminderRef::Adhoc(a.id);
        let defaults = crate::reminders::ReminderDefaults::default();
        apply_actions(
            &mut state,
            &[PersistenceAction::UpsertAdhocAlarm(a.clone())],
        );
        assert!(state.reminders.alarms.contains_key(&a.id));

        // Fire t1_000: the alarm row AND its delivery survive.
        apply_actions(
            &mut state,
            &[PersistenceAction::RecordReminderDelivery(
                crate::reminders::ReminderDelivery {
                    reminder,
                    occurrence: ts(1_000),
                    delivered_at: ts(1_001),
                },
            )],
        );
        assert!(state.reminders.alarms.contains_key(&a.id));
        assert_eq!(state.reminders.deliveries.len(), 1);
        let app: AppState = state.clone().into();
        assert_eq!(
            crate::reminders::active_notifications(
                &app.tasks,
                &state.tracking,
                &crate::habit::HabitState::default(),
                test_day(),
                &state.reminders,
                &defaults,
                ts(1_000)
            ),
            vec![crate::reminders::Notification {
                insistence: Insistence::Normal,
                reminder,
                anchor: crate::reminders::ReminderAnchor::Alarm(a.id),
                title: "steep the tea".into(),
                occurrence: ts(1_000),
            }],
        );

        // Snooze t1_000 → t2_000: the row leaves the surface by
        // derivation (the effective occurrence moves past `now`).
        apply_actions(
            &mut state,
            &[PersistenceAction::RecordReminderSnooze(
                crate::reminders::ReminderSnooze {
                    reminder,
                    occurrence: ts(1_000),
                    rescheduled_to: ts(2_000),
                },
            )],
        );
        let app: AppState = state.clone().into();
        assert_eq!(
            crate::reminders::active_notifications(
                &app.tasks,
                &state.tracking,
                &crate::habit::HabitState::default(),
                test_day(),
                &state.reminders,
                &defaults,
                ts(1_500)
            ),
            [] as [crate::reminders::Notification; 0],
        );

        // Fire t2_000: alive, one surface row at the new occurrence.
        apply_actions(
            &mut state,
            &[PersistenceAction::RecordReminderDelivery(
                crate::reminders::ReminderDelivery {
                    reminder,
                    occurrence: ts(2_000),
                    delivered_at: ts(2_001),
                },
            )],
        );
        assert!(state.reminders.alarms.contains_key(&a.id));
        let app: AppState = state.clone().into();
        assert_eq!(
            crate::reminders::active_notifications(
                &app.tasks,
                &state.tracking,
                &crate::habit::HabitState::default(),
                test_day(),
                &state.reminders,
                &defaults,
                ts(2_000)
            )
            .iter()
            .map(|n| (n.reminder, n.occurrence))
            .collect::<Vec<_>>(),
            vec![(reminder, ts(2_000))],
        );

        // Dismiss t2_000: the link survives compaction (its source is
        // undismissed), the prune reclaims the settled alarm with all
        // dependents — the surface stays empty at t2_000 and beyond.
        apply_actions(
            &mut state,
            &[PersistenceAction::RecordReminderDismissal(
                crate::reminders::ReminderDismissal {
                    reminder,
                    occurrence: ts(2_000),
                    dismissed_at: ts(2_002),
                },
            )],
        );
        assert!(state.reminders.alarms.is_empty());
        assert!(state.reminders.deliveries.is_empty());
        assert!(state.reminders.snoozes.is_empty());
        assert!(state.reminders.dismissals.is_empty());
        let app: AppState = state.clone().into();
        for now in [2_000, 3_000, 10_000] {
            assert!(
                crate::reminders::active_notifications(
                    &app.tasks,
                    &state.tracking,
                    &crate::habit::HabitState::default(),
                    test_day(),
                    &state.reminders,
                    &defaults,
                    ts(now)
                )
                .is_empty(),
                "no resurrection at now={now}"
            );
        }

        // Empty batch: a fixed point, still empty.
        apply_actions(&mut state, &[]);
        assert!(state.reminders.alarms.is_empty());
    }

    #[test]
    fn the_composition_narrative_through_batches_only() {
        // Re-timed 2026-10-26 (#474): delivery-keyed settlement was the
        // pre-R3 contract; DR-1 R3
        // (`.artifacts/plans/2026-10-25-reminder-rule-sync-design-round-plan.md`
        // §4-R3) makes dismissal the settle. The persistence half of the
        // old pin is intact: the prune still lands in the same post-pass
        // batch as the action that settles the occurrence — now the
        // dismissal batch, not the delivery batch. D-R7's sentence made
        // concrete, on the sanctioned path: create → the user snoozes
        // the pending occurrence (link data is opaque; snoozing before
        // the fire is typed-legal) → the alarm fires at its target →
        // the delivery batch leaves the row AND its delivery AND the
        // link alive (the live in-app surface) → the dismissal batch
        // settles it: the prune removes the alarm and its dependents in
        // the SAME post-pass. All through `apply_actions` batches, no
        // direct mutation. (The plan's literal deliver-base-then-snooze
        // sequence is unrepresentable: an unsnoozed fire's delivery
        // settles its occurrence but no longer prunes the row — the
        // snooze now targets a live row; recorded as a stage-2
        // deviation note, updated for the fired-alarm survival window.)
        let mut state = PersistedState::default();
        let a = adhoc_alarm(33, 1_000);
        let reminder = crate::reminders::ReminderRef::Adhoc(a.id);
        apply_actions(
            &mut state,
            &[PersistenceAction::UpsertAdhocAlarm(a.clone())],
        );
        // Snooze the pending occurrence to 2_000.
        apply_actions(
            &mut state,
            &[PersistenceAction::RecordReminderSnooze(
                crate::reminders::ReminderSnooze {
                    reminder,
                    occurrence: ts(1_000),
                    rescheduled_to: ts(2_000),
                },
            )],
        );
        // Below the target: alive, quiet (the chain moved the fire).
        let app: AppState = state.clone().into();
        assert_eq!(
            crate::reminders::due_firings(
                &app.tasks,
                &state.tracking,
                &crate::habit::HabitState::default(),
                test_day(),
                &state.reminders,
                &crate::reminders::ReminderDefaults::default(),
                ts(1_500),
            ),
            Vec::new()
        );
        // Fire at the target: the evaluator delivers it; the delivery
        // batch's post-pass keeps the row alive — delivery and link
        // intact, the in-app surface carrying the fired occurrence.
        apply_actions(
            &mut state,
            &[PersistenceAction::RecordReminderDelivery(
                crate::reminders::ReminderDelivery {
                    reminder,
                    occurrence: ts(2_000),
                    delivered_at: ts(2_001),
                },
            )],
        );
        assert!(
            state.reminders.alarms.contains_key(&a.id),
            "fired is not settled"
        );
        assert_eq!(state.reminders.deliveries.len(), 1);
        assert_eq!(state.reminders.snoozes.len(), 1);
        let app: AppState = state.clone().into();
        assert_eq!(
            crate::reminders::active_notifications(
                &app.tasks,
                &state.tracking,
                &crate::habit::HabitState::default(),
                test_day(),
                &state.reminders,
                &crate::reminders::ReminderDefaults::default(),
                ts(2_000),
            )
            .len(),
            1,
            "the fired alarm is the live in-app surface"
        );
        // Dismiss at the effective occurrence: the dismissal batch's
        // post-pass prunes the settled alarm with its deliveries,
        // dismissals, and snooze links.
        apply_actions(
            &mut state,
            &[PersistenceAction::RecordReminderDismissal(
                crate::reminders::ReminderDismissal {
                    reminder,
                    occurrence: ts(2_000),
                    dismissed_at: ts(2_002),
                },
            )],
        );
        assert!(state.reminders.alarms.is_empty());
        assert!(state.reminders.snoozes.is_empty());
        assert!(state.reminders.deliveries.is_empty());
        assert!(state.reminders.dismissals.is_empty());
        // One more batch: settled is a fixed point.
        apply_actions(&mut state, &[]);
        assert!(state.reminders.alarms.is_empty());
        assert!(state.reminders.snoozes.is_empty());
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        #[test]
        fn alarm_prune_is_unobservable_in_due_firings(
            (app, reminders) in test_support::app_state_strategy()
                .prop_map(|app| (app.tasks.clone(), app.reminders.clone())),
            offset in test_support::reminder_offset_strategy(),
            now in test_support::timestamp_strategy(),
        ) {
            let defaults = crate::reminders::ReminderDefaults { default_before: offset };
            let mut pruned = reminders.clone();
            crate::reminders::prune_settled_alarms(&mut pruned);
            prop_assert_eq!(
                crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &reminders, &defaults, now),
                crate::reminders::due_firings(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &pruned, &defaults, now),
                "the prune never changes what fires",
            );
            // The second reader: a settled (delivered ∧ dismissed)
            // alarm contributes no active row, so removing it cannot
            // change the surface.
            prop_assert_eq!(
                crate::reminders::active_notifications(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &reminders, &defaults, now),
                crate::reminders::active_notifications(&app, &crate::tracking::TrackingState::default(), &crate::habit::HabitState::default(), test_day(), &pruned, &defaults, now),
                "the prune never changes the active surface",
            );
        }
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        #[test]
        fn persisted_state_roundtrips_through_serde(state in test_support::persisted_state_strategy()) {
            let json = serde_json::to_string(&state).unwrap();
            let back: PersistedState = serde_json::from_str(&json).unwrap();
            prop_assert_eq!(back, state);
        }

        #[test]
        fn persisted_state_maps_into_app_state(state in test_support::persisted_state_strategy()) {
            let app: AppState = state.clone().into();
            prop_assert_eq!(app.boards, state.boards);
            prop_assert_eq!(app.stacks, state.stacks);
            prop_assert_eq!(app.tasks, state.tasks);
            prop_assert_eq!(app.labels, state.labels);
            prop_assert_eq!(app.sync, state.sync);
            prop_assert!(app.last_updated.is_none());
        }

        #[test]
        fn board_id_used_as_validator_key_roundtrips(b in any::<u64>()) {
            let key = ValidatorKey::Stacks(crate::ids::RemoteBoardId::deck(b));
            let back: ValidatorKey =
                serde_json::from_str(&serde_json::to_string(&key).unwrap()).unwrap();
            prop_assert_eq!(back, key);
        }
    }

    // ---- The tracker nudge family (#504) --------------------------------

    fn tracker_habit_for_props(
        id: crate::ids::HabitId,
        target: crate::habit::HabitTarget,
        anchor: chrono::NaiveTime,
    ) -> crate::habit::Habit {
        crate::habit::Habit {
            id,
            board: crate::ids::BoardId::from(uuid::Uuid::from_u128(800)),
            title: "prop habit".to_owned(),
            description: String::new(),
            target,
            order: 0,
            anchor_time: Some(anchor),
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: crate::habit::HabitClocks::all(ts(100)),
            continued_from: None,
            deleted: false,
            by: None,

            paused_until: None,
            pause_span: None,
        }
    }

    #[test]
    fn tracker_nudge_receipts_are_at_most_once_per_key_through_apply_actions() {
        let habit = tracker_habit_for_props(
            crate::ids::HabitId::from(uuid::Uuid::from_u128(7)),
            crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(1).unwrap()),
            chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
        );
        let mut state = PersistedState::default();
        apply_actions(&mut state, &[PersistenceAction::UpsertHabit(habit.clone())]);
        let day = crate::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        };
        let defaults = crate::reminders::ReminderDefaults::default();
        let app: AppState = state.clone().into();
        let firings = crate::reminders::due_firings(
            &app.tasks,
            &state.tracking,
            &state.habits,
            day,
            &state.reminders,
            &defaults,
            ts(1_000_000),
        );
        let tracker: Vec<_> = firings
            .iter()
            .filter(|f| matches!(f.reminder, crate::reminders::ReminderRef::Tracker(_)))
            .collect();
        assert_eq!(tracker.len(), 1, "the armed habit fires exactly once");
        let key = (tracker[0].reminder, tracker[0].occurrence);
        // The same delivery twice: the ≤ 1-row-per-key invariant holds.
        let delivery = crate::reminders::ReminderDelivery {
            reminder: key.0,
            occurrence: key.1,
            delivered_at: ts(1_000_000),
        };
        apply_actions(
            &mut state,
            &[
                PersistenceAction::RecordReminderDelivery(delivery),
                PersistenceAction::RecordReminderDelivery(delivery),
            ],
        );
        assert_eq!(
            state
                .reminders
                .deliveries
                .iter()
                .filter(|d| (d.reminder, d.occurrence) == key)
                .count(),
            1,
            "≤ 1 delivery per (Tracker, occurrence)"
        );
        // The receipt suppresses the next evaluation.
        let app: AppState = state.clone().into();
        let after: Vec<_> = crate::reminders::due_firings(
            &app.tasks,
            &state.tracking,
            &state.habits,
            day,
            &state.reminders,
            &defaults,
            ts(1_000_000),
        )
        .into_iter()
        .filter(|f| f.reminder == key.0)
        .collect();
        assert!(after.is_empty(), "the receipt guards the second toast");
    }

    #[test]
    fn deleting_a_habit_prunes_its_nudge_receipts_but_not_its_log() {
        let habit = tracker_habit_for_props(
            crate::ids::HabitId::from(uuid::Uuid::from_u128(11)),
            crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(1).unwrap()),
            chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
        );
        let mut state = PersistedState::default();
        apply_actions(&mut state, &[PersistenceAction::UpsertHabit(habit.clone())]);
        let event = crate::habit_event::HabitEvent {
            id: crate::habit_event::HabitEventId::from(uuid::Uuid::from_u128(11_001)),
            habit: habit.id,
            kind: crate::habit_event::HabitEventKind::Completion,
            at: ts(500),
            by: None,
            deleted: None,
        };
        apply_actions(
            &mut state,
            &[
                PersistenceAction::UpsertHabitEvent(event),
                PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                    reminder: crate::reminders::ReminderRef::Tracker(habit.id),
                    occurrence: ts(1_000_000),
                    delivered_at: ts(1_000_000),
                }),
                PersistenceAction::RecordReminderDismissal(crate::reminders::ReminderDismissal {
                    reminder: crate::reminders::ReminderRef::Tracker(habit.id),
                    occurrence: ts(1_000_000),
                    dismissed_at: ts(1_000_000),
                }),
                PersistenceAction::RecordReminderSnooze(crate::reminders::ReminderSnooze {
                    reminder: crate::reminders::ReminderRef::Tracker(habit.id),
                    occurrence: ts(1_000_000),
                    rescheduled_to: ts(2_000_000),
                }),
            ],
        );
        // The tombstone lands via the same UpsertHabit action the
        // DeleteHabit planner plans — the cascade prunes the tracker-ref
        // receipts in the same batch.
        let mut tombstoned = habit.clone();
        tombstoned.deleted = true;
        apply_actions(&mut state, &[PersistenceAction::UpsertHabit(tombstoned)]);
        let reminder = crate::reminders::ReminderRef::Tracker(habit.id);
        assert!(
            state
                .reminders
                .deliveries
                .iter()
                .all(|d| d.reminder != reminder),
            "no delivery receipt survives the tombstone"
        );
        assert!(
            state
                .reminders
                .dismissals
                .iter()
                .all(|d| d.reminder != reminder),
            "no dismissal survives the tombstone"
        );
        assert!(
            state
                .reminders
                .snoozes
                .keys()
                .all(|k| k.reminder != reminder),
            "no snooze link survives the tombstone"
        );
        assert_eq!(
            state.habits.events.len(),
            1,
            "count facts are not receipts — the event log outlives the tracker"
        );
    }

    proptest! {
        #![proptest_config(test_support::proptest_config(256))]

        #[test]
        fn p_tracker_nudge_suppression_is_unobservable_under_compaction(
            anchor_secs in 0_u32..86_400_u32,
            day_start_secs in 0_u32..86_400_u32,
            ce_day in 20_000_i32..60_000_i32,
            quota in 1_u32..4_u32,
            count in 0_u32..5_u32,
            now_secs in 1_000_000_i64..2_000_000_i64,
        ) {
            let anchor = chrono::NaiveTime::from_num_seconds_from_midnight_opt(anchor_secs, 0)
                .expect("in-range seconds-of-day");
            let day = crate::days::DayCalendar {
                day_start_time: chrono::NaiveTime::from_num_seconds_from_midnight_opt(day_start_secs, 0)
                    .expect("in-range seconds-of-day"),
                offset: chrono::FixedOffset::east_opt(0).unwrap(),
            };
            let id = crate::ids::HabitId::from(uuid::Uuid::from_u128(9));
            let habit = tracker_habit_for_props(
                id,
                crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(quota).unwrap()),
                anchor,
            );
            let mut state = PersistedState::default();
            apply_actions(&mut state, &[PersistenceAction::UpsertHabit(habit.clone())]);
            let now_date = crate::days::DayCalendar {
                day_start_time: day.day_start_time,
                offset: day.offset,
            }
            .today(Utc.timestamp_opt(now_secs, 0).unwrap())
            .checked_add_days(chrono::Days::new((ce_day.rem_euclid(30)) as u64))
            .expect("in-range date");
            let window = crate::habit::WindowStart::of_period(
                crate::habit::PeriodKind::Day,
                now_date,
            );
            for ordinal in 0..count {
                let at = Utc
                    .timestamp_opt(now_secs, 0)
                    .unwrap();
                let id_ev = crate::habit_event::legacy_habit_event_id(
                    id,
                    window.as_date(),
                    at,
                    Some(ordinal),
                );
                state.habits.events.insert(
                    id_ev,
                    crate::habit_event::HabitEvent {
                        id: id_ev,
                        habit: id,
                        kind: crate::habit_event::HabitEventKind::Completion,
                        at,
                        by: None,
                        deleted: None,
                    },
                );
            }
            let now = Utc.timestamp_opt(now_secs, 0).unwrap();
            let defaults = crate::reminders::ReminderDefaults::default();
            let evaluate = |state: &PersistedState| {
                let app: AppState = state.clone().into();
                (
                    crate::reminders::due_firings(&app.tasks, &state.tracking, &state.habits, day, &state.reminders, &defaults, now),
                    crate::reminders::active_notifications(&app.tasks, &state.tracking, &state.habits, day, &state.reminders, &defaults, now),
                )
            };
            let (firings, _surface) = evaluate(&state);
            // Whatever the gate decided, applying the delivery batch for
            // every firing keeps both readers stable under snooze-chain
            // compaction (the unobservability property, tracker-shaped).
            let mut acted = state.clone();
            let actions: Vec<PersistenceAction> = firings
                .iter()
                .map(|f| {
                    PersistenceAction::RecordReminderDelivery(crate::reminders::ReminderDelivery {
                        reminder: f.reminder,
                        occurrence: f.occurrence,
                        delivered_at: now,
                    })
                })
                .collect();
            apply_actions(&mut acted, &actions);
            let (firings_after, surface_after) = evaluate(&acted);
            crate::reminders::compact_snooze_chains(&mut acted.reminders);
            let (firings_compacted, surface_compacted) = evaluate(&acted);
            prop_assert_eq!(&firings_after, &firings_compacted);
            prop_assert_eq!(&surface_after, &surface_compacted);
            // At-most-once: no tracker ref re-fires after its receipt.
            prop_assert!(
                firings_after
                    .iter()
                    .all(|f| firings.iter().all(|before| {
                        before.reminder != f.reminder || before.occurrence == f.occurrence
                    })),
                "a tracker nudge never re-fires behind its receipt"
            );
        }
    }
}
