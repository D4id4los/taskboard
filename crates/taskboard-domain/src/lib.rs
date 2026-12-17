// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pure domain types, entities, and inter-actor protocols for `taskboard`.
//!
//! This crate is the functional core of the system. It must remain pure:
//! zero network, zero UI, zero persistence, and zero asynchronous runtime
//! dependencies. All inter-actor communication types ([`StateCommand`]-style
//! message payloads) live here so that every other workspace crate can
//! share them without coupling to each other.
//!
//! Design rules (see `AGENTS.md`):
//! - Domain logic is expressed as pure functions: inputs in, outputs out,
//!   no hidden mutable state. Merge functions never read the clock or
//!   generate ids — time and identity are always data passed in.
//! - IO interfaces (ports, e.g. [`StateRepository`]) are defined here as
//!   traits returning [`BoxFuture`] (no `async-trait`/`tokio`) and
//!   implemented by adapter crates (`taskboard-storage-sqlite`).
//! - The sync conflict policy ([`apply_sync_report`] and the per-entity
//!   primitives) is executed by the state engine, never by the sync actor.
//!
//! Module map: identifiers ([`ids`]), time seam ([`clock`]), identity
//! seam ([`idgen`]), entities ([`entities`]), state ([`state`]), remote
//! views ([`remote`]), outbox ([`outbox`]), persistence port
//! ([`persistence`]) with the shared batch semantics ([`apply_actions`]),
//! messages ([`messages`]), local command semantics ([`command`]),
//! conflict-policy algebra ([`merge`]) and its fixed-order composition
//! ([`pipeline`]), push planning ([`push`]), the sidecar app-data
//! document ([`appdata`]), probed server capabilities ([`capabilities`]),
//! fuzzy title search ([`find`](mod@crate::find)), habit trackers
//! ([`habit`]), the undo
//! journal substrate ([`journal`]), the title reconcile pass
//! ([`reconcile`]), time tracking ([`tracking`]), the undo planning
//! layer ([`undo`]), reminders ([`reminders`]), day boundaries
//! ([`days`]), date-entry grammar ([`date_entry`]), recurring-series rules ([`recur`]), reflection entries
//! ([`reflection`]) and their statistics ([`reflection_stats`]). The private `verify`
//! module holds the kani bounded-model harnesses.

#![forbid(unsafe_code)]

pub mod appdata;
pub mod board_move;
pub mod calibration;
pub mod capabilities;
pub mod clock;
pub mod command;
pub mod date_entry;
pub mod days;
pub mod entities;
pub mod find;
pub mod focus;
pub mod habit;
pub mod habit_event;
pub mod habit_time;
pub mod idgen;
pub mod ids;
pub mod journal;
pub mod merge;
pub mod messages;
pub mod order;
pub mod outbox;
pub mod ownership;
pub mod persistence;
pub mod pipeline;
pub mod push;
pub mod reconcile;
pub mod recur;
pub mod reflection;
pub mod reflection_stats;
pub mod reminders;
pub mod remote;
pub mod roster;
pub mod settings;
pub mod state;
pub mod time;
pub mod tracking;
pub mod tracking_stats;
pub mod undo;
pub mod watch;

/// Kani bounded-model-checking harnesses (compiled only under Kani's
/// own rustc driver — never by tests, clippy, or coverage).
#[cfg(kani)]
mod verify;

/// Compiled for our own tests (dev-dep `proptest`) and for downstream
/// crates that enable the `test-support` feature.
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;

#[cfg(test)]
pub(crate) mod merge_testutil;

pub use appdata::{
    ANCHOR_CARD_TITLE, APPDATA_FORMAT, AppDataDocument, AppDataSections,
    BREAK_DISMISSALS_ENTRY_KEY, BreakRuleEntry, DismissalEntry, DismissalsEntry,
    HABIT_EVENT_SYNC_RETENTION_DAYS, HabitLogRecord, HabitRecord, MODELED_TASK_FIELD_KEYS,
    ModeledValue, RuleEntry, RulesEntry, TRACKING_SYNC_RETENTION_DAYS, TaskEntry, TaskFieldWrite,
    TimeEntryRecord, break_dismissal_wire_key, break_dismissals_entry_for, break_rules_for,
    derive_break_rule_tombstones, derive_rule_tombstones, derive_time_entry_tombstones,
    dismissal_wire_key, dismissals_entry_for, habit_events_for, habits_for,
    lane_gc_old_habit_events, lane_gc_old_habit_log, lane_gc_old_time_entries, lane_gc_scheduled,
    modeled_key, moved_habit_records_for, prune_absent_cards, rules_entry_for, task_entry_for,
    time_entries_for, union,
};
pub use appdata::{HabitTimeRecord, habit_time_entries_for, lane_gc_old_habit_time_entries};
pub use calibration::{CalibrationAggregate, CalibrationReport, CalibrationRow, calibrate};
pub use capabilities::{DeckFeatures, flags_for};
pub use clock::{Clock, SystemClock};
pub use command::{
    CommandError, CommandOutcome, CommandPlan, bind_wipe_count, bind_wipe_forecast, plan_command,
    plan_day_rolls,
};
pub use date_entry::{
    AtSpec, BareDateStamp, DateEntry, DateEntryError, DueSpec, parse_calendar_date, resolve_local,
};
pub use days::{DayCalendar, day_window, trailing_days_window, window_start};
pub use entities::{
    Board, BoardClocks, Color, Effort, Importance, InvalidColor, Label, LabelClocks, Stack,
    StackClocks, Task, TaskClocks, Urgency,
};
pub use find::{MatchQuality, SearchHit, SearchTarget, find};
pub use habit::{
    AdherenceRatio, AnchorDay, Habit, HabitClocks, HabitLogEntry, HabitLogKey, HabitState,
    HabitTarget, InvalidHabitTarget, MonthDay, NonZeroCount, PauseSpan, PeriodKind, PlannedPause,
    WindowStart, adherence, best_streak, habit_is_paused_at, habit_streak_unioned, log_window,
    pause_covers_window, pause_span_covers_window, pause_through_date, per_period_totals,
    period_after, period_before, period_end, period_start, statistics_horizon, streak,
};
pub use habit_time::{HabitTimeEntry, HabitTimeLog};
pub use idgen::{IdGenerator, UuidV7Generator};
pub use ids::{
    AdhocAlarmId, BoardId, BreakRuleId, ConnectorId, HabitId, JournalId, LabelId, ReflectionId,
    ReminderRuleId, RemoteBoardBinding, RemoteBoardId, RemoteCardId, RemoteCardRef, RemoteLabelId,
    RemoteLabelRef, RemoteStackId, RemoteStackRef, SeriesId, StackId, TaskId, TimeEntryId,
};
pub use journal::{
    EntityStamps, JOURNAL_AGE_FLOOR, JOURNAL_CAP, JournalEntity, JournalEntry, JournalState,
    NotUndoableReason, PreImage, RedoDeleteTarget, UNDO_RECENT_WINDOW, UndoFacts, UndoField,
    UndoLabel, UndoView, UndoWatermark, command_label, evict_journal, evict_journal_ids,
};
pub use merge::{
    BreakRuleFoldChanges, RuleFoldChanges, adopt_board_if_newer, adopt_label_after_push,
    adopt_remote_board, adopt_remote_label, adopt_remote_stack, adopt_remote_task,
    adopt_stack_after_push, adopt_task_after_push, finalize_pushed_task_delete,
    fold_break_dismissals, fold_break_rules, fold_reminder_dismissals, fold_reminder_rules,
    merge_label, merge_stack, merge_task, tombstone_label, tombstone_stack, tombstone_task,
};
pub use messages::{
    AppDataEvidence, AppDataUnreadable, ConfigReloadOutcome, EngineSignal, HabitChanges,
    ImportedReflection, ImportedSetting, LabelChanges, RedoConsent, StateCommand, SyncCommand,
    SyncReport, SystemEvent, TaskChanges, UserDataReport,
};
pub use outbox::{LocalOp, OpId, PendingOp};
pub use ownership::BoardOwnershipMap;
pub use persistence::{
    BoxFuture, PersistedState, PersistenceAction, RepositoryError, StateRepository,
    SyncStateReader, SyncValidators, ValidatorKey, apply_actions,
};
pub use pipeline::{
    apply_files_board_snapshot, apply_files_board_snapshot_with_index, apply_push_report,
    apply_push_report_with_index, apply_sync_report, apply_sync_report_with_index,
};
pub use push::{
    CardShape, EntityTables, MaterializedOp, NewCardShape, PushGroup, PushTarget,
    TargetRowPresence, plan_pushes,
};
pub use reconcile::{ReconcileCounts, normalized_title, plan_reconcile};
pub use recur::{
    DayOfMonth, DraftBound, DraftPattern, EveryDays, EveryWeeks, InvalidRecur, MonthlyAnchor,
    NextOccurrence, NthWeek, OccurrenceCount, OccurrenceOutcome, RecurBound, RecurPattern,
    RecurRule, WeekdaySet, assemble_rule, next_after, next_live_after, next_occurrence,
    occurrence_outcome, occurs_on, roll_reference_date, roll_target, schedule,
    series_reference_date,
};
pub use reflection::{
    DEFAULT_TEMPLATES, HealthFlag, InvalidRating, InvalidReviewWindow, Rating,
    ReflectionAttributes, ReflectionEntry, ReflectionImport, ReflectionState, ReflectionTemplate,
    ReviewCadence, ReviewDue, ReviewWindow, UnknownHealthFlag, compose_reflection_text,
    compose_reflection_text_with_notes, entry_window, import_reflections, review_due,
    review_window, window_done, window_misses,
};
pub use reflection_stats::{
    DayRatings, FlagOccurrences, RatingMean, WindowRatings, daily_rating_series, past_entries,
    window_ratings,
};
pub use reminders::{
    AdhocAlarm, AdhocWhen, AtInstant, BreakRule, Insistence, InvalidAtInstant,
    InvalidReminderOffset, Notification, NotifierMessage, ReminderAnchor, ReminderDefaults,
    ReminderDelivery, ReminderDismissal, ReminderFiring, ReminderKind, ReminderOffset, ReminderRef,
    ReminderRule, ReminderSnooze, ReminderSnoozeKey, ReminderState, active_notifications,
    alarm_occurrence, at_rule_occurrence, dismissal_settles_at_rule, due_firings, due_soon,
    effective_occurrence, import_deliveries, next_due_instant, notifications_for, occurrence_of,
    overdue_tasks, prune_settled_alarms, prune_settled_at_rules,
};
pub use remote::{
    BoardPullValidators, DeckBoardSnapshot, PushOutcome, PushResult, RemoteBoard,
    RemoteBoardSnapshot, RemoteEcho, RemoteIndex, RemoteLabel, RemoteStack, RemoteTask,
    resolve_label,
};
pub use roster::{DeletedEntryRow, RestoreRoster, RestoreRow};
pub use settings::{
    AlarmSnoozeMinutes, DueSoonDays, InvalidAlarmSnoozeMinutes, InvalidDueSoonDays,
    InvalidReviewWindowDays, InvalidSnoozeMinutes, InvalidSnoozeSpans, InvalidTickSecs,
    InvalidTimerPresets, InvalidUpcomingDays, ROAMING_SETTING_NAMES, ReminderSinkChoice,
    ReviewWindowDays, RoamingPosture, RoamingSettingRow, RoamingSettingValue, RoamingSettings,
    SettingsSnapshot, SnoozeMinutes, SnoozeSpans, TickSecs, TimerPresets, UpcomingDays,
    import_settings, merge_roaming_settings,
};
pub use state::{
    AppState, SidecarHealth, SyncCounters, SyncErrorKind, SyncPhase, SyncStates, SyncStatus,
    aggregate_rows, attributed_board, derive_sidecar_health, derive_sync_states,
};
pub use tracking::{
    ClosedSpan, SpanRejected, TimeEntry, TimeEntryKind, TrackingState, WorkThreshold,
    accumulated_work, break_crossing, tracked_in_window, tracked_total_seconds, work_in_window,
};
pub use tracking_stats::{
    DayTotal, WindowSplit, WorkBlockReading, daily_split_series, window_split, work_blocks,
};
pub use undo::{
    journal_push_marks, plan_journaled_command, plan_redo, plan_redo_to, plan_undo, plan_undo_to,
    pre_images,
};
pub use watch::{
    OutboxBurstStats, OutboxDrainSite, OutboxWatchThresholds, OutboxWatchVerdict,
    RemoteIndexRebuildSample, RemoteIndexSite, RemoteIndexWatchThresholds, RemoteIndexWatchVerdict,
    TombstoneStats, TombstoneWatchThresholds, TombstoneWatchVerdict, analyze_outbox_burst,
    classify_outbox_burst, classify_remote_index_rebuild, classify_tombstones,
    emit_outbox_burst_watch, emit_remote_index_watch, emit_tombstone_watch, tombstone_stats,
};
