// SPDX-License-Identifier: AGPL-3.0-only
//! `taskboard track` (D-T14) and `taskboard export` (D-T15): the
//! time-tracking verb family and the raw-payload export verb — the
//! timers two-lane recipe: one-shot wrappers over
//! [`super::tasks::with_core`], `*_on` seams on a booted session core,
//! one [`collapse`] definition site consumed by both lanes. The CLI
//! only parses and dispatches: duration phrases, CSV/JSON renders, the
//! day-window projection, and the filters are pure functions;
//! receipts are state truth read back from the published snapshot,
//! never input echoes; export is raw stdout data (pipes are the
//! contract — no file writing, no clipboard) and deliberately bypasses
//! the `--json` receipt envelope (D-T15's recorded exception, D-TC10).

use std::path::PathBuf;
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};

use taskboard_domain::ids::HabitTimeEntryId;
use taskboard_domain::{
    AppState, CommandOutcome, DayCalendar, StateCommand, TimeEntryId, TrackingState,
};

use crate::cli::{ExportFormat, ExportWhat, TrackCmd};
use crate::commands::output::{
    ExportRow, TrackAdjustReceipt, TrackDeleteReceipt, TrackEntryRow, TrackHabitEntryRow,
    TrackListView, TrackLogReceipt, TrackReopenFamily, TrackReopenReceipt, TrackStartReceipt,
    TrackStatusView, TrackStopReceipt,
};
use crate::commands::{CommandError, outcome_mismatch};
use crate::config::AppConfig;
use crate::secrets::CredentialStore;

/// The header row of the CSV payload (D-TC11's fixed column contract).
const EXPORT_CSV_HEADER: &str = "entry_id,task_id,task_title,start,end,duration_seconds,kind";

/// Boots the core and starts tracking the selected live task (the
/// one-shot lane).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn start(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task_selector: &str,
    kind: taskboard_domain::tracking::TimeEntryKind,
) -> Result<TrackStartReceipt, CommandError> {
    let selector = task_selector.to_owned();
    super::tasks::with_core(config, store, async |app| {
        start_on(app, &selector, kind).await
    })
    .await
}

/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn stop(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
) -> Result<TrackStopReceipt, CommandError> {
    super::tasks::with_core(config, store, async |app| stop_on(app).await).await
}

/// The `track status` steps on a booted core. `day` *and* `now`
/// travel as data (the D-F6 consumer contract): the caller resolves
/// both once per invocation — `day` from the validated config
/// ([`AppConfig::resolved_day_calendar`]), `now` from a single clock
/// capture — never mid-flight, and the handler never re-reads the
/// clock.
#[must_use]
pub fn status_on(app: &crate::App, day: DayCalendar, now: DateTime<Utc>) -> TrackStatusView {
    let state = app.engine.shared_state().load_full();
    status_view(&state.tracking, day, now)
}

/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn status(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    day: DayCalendar,
    now: DateTime<Utc>,
) -> Result<TrackStatusView, CommandError> {
    super::tasks::with_core(config, store, async |app| Ok(status_on(app, day, now))).await
}

/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn list(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task_selector: Option<&str>,
    since: Option<NaiveDate>,
) -> Result<TrackListView, CommandError> {
    let selector = task_selector.map(str::to_owned);
    super::tasks::with_core(config, store, async |app| {
        list_on(app, selector.as_deref(), since)
    })
    .await
}

/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn log(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task_selector: &str,
    mode: LogMode,
    kind: taskboard_domain::tracking::TimeEntryKind,
) -> Result<TrackLogReceipt, CommandError> {
    let selector = task_selector.to_owned();
    super::tasks::with_core(config, store, async |app| {
        log_on(app, &selector, mode, kind).await
    })
    .await
}

/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn adjust(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    entry_selector: &str,
    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,
    kind: Option<taskboard_domain::tracking::TimeEntryKind>,
) -> Result<TrackAdjustReceipt, CommandError> {
    let selector = entry_selector.to_owned();
    super::tasks::with_core(config, store, async |app| {
        adjust_on(app, &selector, start, end, kind).await
    })
    .await
}

/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn delete(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    entry_selector: &str,
) -> Result<TrackDeleteReceipt, CommandError> {
    let selector = entry_selector.to_owned();
    super::tasks::with_core(config, store, async |app| delete_on(app, &selector).await).await
}

/// Boots the core and reopens the resolved entry (the one-shot lane).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn reopen(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    entry_selector: &str,
) -> Result<TrackReopenReceipt, CommandError> {
    let selector = entry_selector.to_owned();
    super::tasks::with_core(config, store, async |app| reopen_on(app, &selector).await).await
}

/// The `track reopen` steps on a booted core (the time-storage
/// round's C4-6): resolve the id across both families from the
/// published snapshot, dispatch the family's verb, project the
/// receipt from the post-state — the row is read back, never an echo.
/// A neither-family id is the CLI's typed refusal (nothing
/// dispatched — the engine's accepted-absent law keeps its sync-race
/// backstop role); an already-open target is the engine's typed no-op
/// (the idempotent receipt).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn reopen_on(
    app: &crate::App,
    entry_selector: &str,
) -> Result<TrackReopenReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let target = resolve_reopen_target(&state, entry_selector)?;
    drop(state);
    let (entry_id, family, command) = match target {
        ReopenTarget::Task(id) => (
            id.as_uuid().to_string(),
            TrackReopenFamily::Task,
            StateCommand::ReopenTimeEntry { id },
        ),
        ReopenTarget::Habit(id) => (
            id.as_uuid().to_string(),
            TrackReopenFamily::Habit,
            StateCommand::ReopenHabitTimeEntry { id },
        ),
    };
    match app.engine.execute(command).await? {
        CommandOutcome::EntryReopened { .. }
        | CommandOutcome::HabitTimeEntryReopened { .. }
        | CommandOutcome::NoOp => {
            // The receipt is state truth: the row read back from the
            // post-state (the close-all may have touched other rows —
            // the receipt names only the addressed row, the close-all
            // rows ride the engine's actions as landed).
            let state = app.engine.shared_state().load_full();
            let (end, found) = match target {
                ReopenTarget::Task(id) => (
                    state.tracking.entries.get(&id).and_then(|row| row.end),
                    state.tracking.entries.contains_key(&id),
                ),
                ReopenTarget::Habit(id) => (
                    state.habits.time_log.get(&id).and_then(|row| row.end),
                    state.habits.time_log.contains_key(&id),
                ),
            };
            Ok(TrackReopenReceipt {
                entry_id,
                family,
                found,
                end,
                running: found && end.is_none(),
            })
        }
        _ => Err(outcome_mismatch()),
    }
}

/// Boots the core and projects the export payload (the one-shot lane).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn export(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    query: ExportQuery,
) -> Result<ExportPayload, CommandError> {
    super::tasks::with_core(config, store, async |app| export_on(app, &query)).await
}

/// The `track start` steps on a booted core (the session seam):
/// resolve the task selector, execute, project the receipt from the
/// post-state — the entry is read back from the published snapshot,
/// never an echo of the input.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Only via `expect` on the post-execute row read: both pinned
/// outcomes name an open entry of this task in the same-state
/// projection, so the read cannot miss.
pub async fn start_on(
    app: &crate::App,
    task_selector: &str,
    kind: taskboard_domain::tracking::TimeEntryKind,
) -> Result<TrackStartReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let task = super::tasks::resolve_task(&state, task_selector)?;
    drop(state);
    let now = Utc::now();
    match app
        .engine
        .execute(StateCommand::StartTracking { task, kind })
        .await?
    {
        CommandOutcome::TrackingStarted { entry, closed } => {
            let state = app.engine.shared_state().load_full();
            let entry = state
                .tracking
                .entries
                .get(&entry.id)
                .cloned()
                .expect("the start outcome names the minted entry");
            Ok(TrackStartReceipt {
                started: true,
                entry: entry_row(&entry, now),
                closed: closed.iter().map(|id| id.as_uuid().to_string()).collect(),
            })
        }
        // The idempotent repeat: exactly one open entry exists and it
        // is this task's (the payload contract) — the receipt projects
        // it with `started: false` and an empty `closed`.
        CommandOutcome::NoOp => {
            let state = app.engine.shared_state().load_full();
            let entry = state
                .tracking
                .entries
                .values()
                .find(|entry| entry.is_open() && entry.task == task)
                .cloned()
                .expect("the idempotent no-op names this task's open entry");
            Ok(TrackStartReceipt {
                started: false,
                entry: entry_row(&entry, now),
                closed: Vec::new(),
            })
        }
        _ => Err(outcome_mismatch()),
    }
}

/// The `track stop` steps on a booted core: close everything open at
/// the engine's now, project the stamped rows from the outcome.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn stop_on(app: &crate::App) -> Result<TrackStopReceipt, CommandError> {
    let now = Utc::now();
    match app.engine.execute(StateCommand::StopTracking).await? {
        CommandOutcome::TrackingStopped {
            entries,
            habit_entries,
        } => Ok(TrackStopReceipt {
            stopped: true,
            entries: entries.iter().map(|entry| entry_row(entry, now)).collect(),
            habit_entries: habit_entries
                .iter()
                .map(|entry| habit_entry_row(entry, now))
                .collect(),
        }),
        CommandOutcome::NoOp => Ok(TrackStopReceipt {
            stopped: false,
            entries: Vec::new(),
            habit_entries: Vec::new(),
        }),
        _ => Err(outcome_mismatch()),
    }
}

/// The `track log` steps on a booted core: resolve the task selector,
/// stamp the span (`--for` ends at the command layer's `now`), execute.
/// An invalid span (empty or inverted, a zero `--for` included) is the
/// planner's typed [`taskboard_domain::CommandError::InvalidSpan`]
/// rejection — `invalid-span`, exit 1 — never a clap refusal (D-TC8).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Only via `expect` on the post-execute row read: the log outcome
/// names the minted entry, so the same-state projection cannot miss.
pub async fn log_on(
    app: &crate::App,
    task_selector: &str,
    mode: LogMode,
    kind: taskboard_domain::tracking::TimeEntryKind,
) -> Result<TrackLogReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let task = super::tasks::resolve_task(&state, task_selector)?;
    drop(state);
    let now = Utc::now();
    let (start, end) = match mode {
        LogMode::For(duration) => (now - duration, now),
        LogMode::Span(from, to) => (from, to),
    };
    match app
        .engine
        .execute(StateCommand::LogTime {
            task,
            start,
            end,
            kind,
        })
        .await?
    {
        CommandOutcome::TimeLogged { entry } => {
            let state = app.engine.shared_state().load_full();
            let entry = state
                .tracking
                .entries
                .get(&entry.id)
                .cloned()
                .expect("the log outcome names the minted entry");
            Ok(TrackLogReceipt {
                entry: entry_row(&entry, now),
            })
        }
        _ => Err(outcome_mismatch()),
    }
}

/// The `track adjust` steps on a booted core: resolve the entry
/// selector, execute the change mask. The zero-flag mask is the
/// planner's accepted no-op (`changed: false`, the current row).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Only via `expect` on the post-execute row read: resolution and the
/// no-op path both guarantee the entry exists in the projected state.
pub async fn adjust_on(
    app: &crate::App,
    entry_selector: &str,
    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,
    kind: Option<taskboard_domain::tracking::TimeEntryKind>,
) -> Result<TrackAdjustReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let id = resolve_time_entry(&state, entry_selector)?;
    drop(state);
    let now = Utc::now();
    match app
        .engine
        .execute(StateCommand::AdjustTimeEntry {
            id,
            start,
            end,
            kind,
        })
        .await?
    {
        CommandOutcome::EntryAdjusted { entry } => {
            let state = app.engine.shared_state().load_full();
            let entry = state
                .tracking
                .entries
                .get(&entry.id)
                .cloned()
                .expect("the adjust outcome names the adjusted entry");
            Ok(TrackAdjustReceipt {
                changed: true,
                entry: entry_row(&entry, now),
            })
        }
        CommandOutcome::NoOp => {
            let state = app.engine.shared_state().load_full();
            let entry = state
                .tracking
                .entries
                .get(&id)
                .cloned()
                .expect("resolution guarantees the entry exists");
            Ok(TrackAdjustReceipt {
                changed: false,
                entry: entry_row(&entry, now),
            })
        }
        _ => Err(outcome_mismatch()),
    }
}

/// The `track delete` steps on a booted core: a full uuid is used
/// verbatim (no existence requirement — the honest repeat rides the
/// domain's accepted-absent no-op), a prefix resolves against the
/// current entries. Repeats project `deleted: false` (D-TC9), never
/// terminal-by-deletion.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn delete_on(
    app: &crate::App,
    entry_selector: &str,
) -> Result<TrackDeleteReceipt, CommandError> {
    let id = if let Ok(uuid) = uuid::Uuid::parse_str(entry_selector) {
        // Full uuid: no existence requirement — the honest repeat rides
        // the domain's accepted-absent no-op.
        TimeEntryId::from_uuid(uuid)
    } else {
        let state = app.engine.shared_state().load_full();
        resolve_time_entry(&state, entry_selector)?
    };
    let entry_id = id.as_uuid().to_string();
    match app
        .engine
        .execute(StateCommand::DeleteTimeEntry { id })
        .await?
    {
        CommandOutcome::EntryDeleted { .. } => Ok(TrackDeleteReceipt {
            entry_id,
            deleted: true,
        }),
        CommandOutcome::NoOp => Ok(TrackDeleteReceipt {
            entry_id,
            deleted: false,
        }),
        _ => Err(outcome_mismatch()),
    }
}

/// Boots the core and re-materializes the flag payload (the one-shot
/// lane).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
#[allow(clippy::too_many_arguments)] // the D-4 flag bag, one parameter per flag
pub async fn restore(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    entry: Option<String>,
    task_selector: &str,
    start: DateTime<Utc>,
    end: Option<DateTime<Utc>>,
    kind: taskboard_domain::tracking::TimeEntryKind,
    id: Option<uuid::Uuid>,
) -> Result<CommandOutcome, CommandError> {
    let selector = task_selector.to_owned();
    super::tasks::with_core(config, store, async |app| {
        restore_on(app, entry.as_deref(), &selector, start, end, kind, id).await
    })
    .await
}

/// The `track restore` steps on a booted core (both dispatch lanes):
/// resolve the owner task, assemble the payload verbatim from the
/// flags (D-4 — the id slot: `--id` override, positional full uuid,
/// or a fresh v7; the row stamps are the assembler's `now`), execute
/// [`StateCommand::RestoreTimeEntry`], and return the engine's pinned
/// receipt (`EntryRestored`, or `NoOp` for the exact already-restored
/// fact) — the `--json` payload is the serde-pinned `CommandOutcome`
/// itself (journey D-3/W-5). A positional prefix is the typed refusal
/// before any dispatch: a hard-deleted row cannot prefix-resolve
/// (ids are the restore family's address, D-2).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) async fn restore_on(
    app: &crate::App,
    entry: Option<&str>,
    task_selector: &str,
    start: DateTime<Utc>,
    end: Option<DateTime<Utc>>,
    kind: taskboard_domain::tracking::TimeEntryKind,
    id: Option<uuid::Uuid>,
) -> Result<CommandOutcome, CommandError> {
    // The id slot resolves before the task does — the positional is
    // the entry's own address, and a prefix is a typed refusal, never
    // a fresh-mint fallback for a half-typed id.
    let positional_id = match entry {
        Some(selector) => match uuid::Uuid::parse_str(selector) {
            Ok(uuid) => Some(uuid),
            Err(_) => {
                return Err(CommandError::UnknownTimeEntry {
                    selector: selector.to_owned(),
                });
            }
        },
        None => None,
    };
    let state = app.engine.shared_state().load_full();
    let task = super::tasks::resolve_task(&state, task_selector)?;
    // The snapshot rides the payload: the engine restores verbatim and
    // stamps nothing, so the title travels with the flags.
    let task_title = state
        .tasks
        .get(&task)
        .map(|t| t.title.clone())
        .expect("resolve_task guarantees the live row");
    drop(state);
    let restored_id = id.or(positional_id).unwrap_or_else(uuid::Uuid::now_v7);
    let payload = taskboard_domain::tracking::TimeEntry {
        id: TimeEntryId::from_uuid(restored_id),
        task,
        task_title,
        start,
        end,
        created_at: Utc::now(),
        updated_at: Utc::now(),
        kind,
        by: None,
        start_stamp: None,
        end_stamp: None,
    };
    match app
        .engine
        .execute(StateCommand::RestoreTimeEntry {
            entry: Box::new(payload),
        })
        .await?
    {
        // The pinned receipt family: the restore fact, or the exact
        // already-restored no-op. Anything else is an engine contract
        // break (the divergence refusal surfaces typed through `?`).
        outcome @ (CommandOutcome::EntryRestored { .. } | CommandOutcome::NoOp) => Ok(outcome),
        _ => Err(outcome_mismatch()),
    }
}

/// The zero-input `restore --from` steps on a booted core (the
/// amendment D-5's CLI face): resolve the journal-id selector against
/// the published roster's restorable deletes (the roster row is the
/// contract — ids are the restore family's address, D-2), dispatch
/// `RestoreTimeEntryFromJournal`, and return the engine's pinned
/// receipt (`EntryRestored`, or `NoOp` for the exact already-restored
/// fact). The typed refusals fire before any dispatch: an
/// unknown/ambiguous selector, a non-delete target, a `None`-pre-image
/// ghost, an evicted id.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) async fn restore_from_journal_on(
    app: &crate::App,
    selector: &str,
) -> Result<CommandOutcome, CommandError> {
    let state = app.engine.shared_state().load_full();
    let from = resolve_journal_entry(&state, selector)?;
    drop(state);
    match app
        .engine
        .execute(taskboard_domain::StateCommand::RestoreTimeEntryFromJournal { from })
        .await?
    {
        outcome @ (CommandOutcome::EntryRestored { .. } | CommandOutcome::NoOp) => Ok(outcome),
        _ => Err(outcome_mismatch()),
    }
}

/// Resolves a `--from` selector against the published roster's
/// deleted-entry rows (`resolve_time_entry`'s grammar over a different
/// row source): exact uuid → unique ≥8-char lowercased uuid prefix →
/// typed miss/ambiguity. The roster is the honest row source — an
/// evicted pre-image is a miss, never a dispatch.
///
/// # Errors
///
/// [`CommandError::UnknownJournalEntry`] /
/// [`CommandError::AmbiguousJournalEntry`] — typed, never text-matched.
fn resolve_journal_entry(
    state: &AppState,
    selector: &str,
) -> Result<taskboard_domain::JournalId, CommandError> {
    use taskboard_domain::JournalId;
    let rows = &state.roster.deleted_entries;
    if let Ok(uuid) = uuid::Uuid::parse_str(selector) {
        let id = JournalId::from_uuid(uuid);
        if rows.iter().any(|row| row.journal_id == id) {
            return Ok(id);
        }
    }
    if selector.len() >= 8 {
        let needle = selector.to_lowercase();
        // Pass 1: the journal id (the engine arm's own address).
        let hits: Vec<JournalId> = rows
            .iter()
            .map(|row| row.journal_id)
            .filter(|id| id.as_uuid().to_string().starts_with(&needle))
            .collect();
        match hits.as_slice() {
            [id] => return Ok(*id),
            [] => {}
            [_, ..] => {
                return Err(CommandError::AmbiguousJournalEntry {
                    candidates: hits.iter().map(|id| id.as_uuid().to_string()).collect(),
                });
            }
        }
        // Pass 2: the deleted entry's own id — the stable public
        // identity the `track delete` receipt names — resolves to its
        // newest delete's journal id (the roster row is the contract).
        let hits: Vec<taskboard_domain::TimeEntryId> = rows
            .iter()
            .map(|row| row.entry_id)
            .filter(|id| id.as_uuid().to_string().starts_with(&needle))
            .collect();
        match hits.as_slice() {
            [entry_id] => {
                return Ok(rows
                    .iter()
                    .find(|row| row.entry_id == *entry_id)
                    .map(|row| row.journal_id)
                    .expect("the pass matched a roster row"));
            }
            [] => {}
            [_, ..] => {
                // The refusal always lists journal ids (#1293): each
                // entry-id hit maps through its roster row, so both
                // passes carry the one identity the `--from` selector
                // consumes.
                let candidates: Vec<String> = hits
                    .iter()
                    .map(|entry_id| {
                        rows.iter()
                            .find(|row| row.entry_id == *entry_id)
                            .map(|row| row.journal_id)
                            .expect("the hit matched a roster row")
                            .as_uuid()
                            .to_string()
                    })
                    .collect();
                return Err(CommandError::AmbiguousJournalEntry { candidates });
            }
        }
    }
    Err(CommandError::UnknownJournalEntry {
        selector: selector.to_owned(),
    })
}

/// Boots the core and runs the zero-input `--from` restore (the
/// one-shot lane).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn restore_from_journal(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    selector: &str,
) -> Result<CommandOutcome, CommandError> {
    let selector = selector.to_owned();
    super::tasks::with_core(config, store, async |app| {
        restore_from_journal_on(app, &selector).await
    })
    .await
}

/// The human render of the restore receipt (D-3: the typed fact).
#[must_use]
pub fn render_text_restore(outcome: &CommandOutcome) -> String {
    match outcome {
        CommandOutcome::EntryRestored { id } => format!("restored entry {}", id.as_uuid()),
        CommandOutcome::NoOp => "entry is already present (nothing to restore)".to_owned(),
        _ => "unexpected restore receipt".to_owned(),
    }
}

/// The `track list` steps on a booted core: resolve the optional task
/// selector (live tasks only — `resolve_task`'s existing contract),
/// project the canonical rows.
///
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub fn list_on(
    app: &crate::App,
    task_selector: Option<&str>,
    since: Option<NaiveDate>,
) -> Result<TrackListView, CommandError> {
    let state = app.engine.shared_state().load_full();
    let task = task_selector
        .map(|selector| super::tasks::resolve_task(&state, selector))
        .transpose()?;
    Ok(list_view(&state.tracking, task, since, Utc::now()))
}

/// The `export` steps on a booted core: resolve the optional
/// selectors, apply the inclusive UTC-day filters on `entry.start`,
/// project the payload rows. The rows carry their `duration_seconds`
/// derived at this instant (an open row accrues to the export
/// instant); rendering to bytes is the emit site's pure job.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Only via `expect` on the day successor — unreachable for any
/// representable filter date (the `day_start` comment).
pub fn export_on(app: &crate::App, query: &ExportQuery) -> Result<ExportPayload, CommandError> {
    #[cfg(feature = "pdf-export")]
    if query.layout.is_some() || query.out.is_some() || query.no_open {
        return Err(CommandError::ExportOptionsNotApplicable);
    }
    match query.what {
        ExportWhat::Reflection => export_reflection_on(app, query),
        ExportWhat::Tracking => export_tracking_on(app, query),
        #[cfg(feature = "pdf-export")]
        ExportWhat::Pdf => {
            // Unreachable through the lanes: both intercept `--what
            // pdf` before this state-only seam (the leg needs the
            // config's destination default, which does not travel
            // here) — see `export_pdf_on`.
            Err(CommandError::ExportFiltersNotApplicable)
        }
    }
}

/// The journal leg (D-J12): the live entries under the inclusive
/// day filters, canonical `(window_start, id)` order — the window
/// derives at read (`entry_window`, D-c9) and the day filters key on
/// the derived window's opening, the pre-round stored-window
/// semantics through the one derivation (zero drift). The raw
/// journaling instant is NOT the filter key: on a shifted calendar its
/// UTC date can trail the window's, which would re-bucket entries the
/// stored-window law kept.
/// `--task`/`--board` under `--what journal` is a typed rejection —
/// the ruling names `--since`/`--until` the journal leg's only
/// filters, and silently ignoring a passed filter is the worst
/// outcome for a data command.
///
/// # Errors
///
/// [`CommandError::ExportFiltersNotApplicable`] — tracking-only
/// filters under the journal leg.
///
/// # Panics
///
/// Only via `expect` on the day successor — unreachable for any
/// representable filter date (the `day_start` comment).
fn export_reflection_on(
    app: &crate::App,
    query: &ExportQuery,
) -> Result<ExportPayload, CommandError> {
    if query.task.is_some() || query.board.is_some() {
        return Err(CommandError::ExportFiltersNotApplicable);
    }
    let state = app.engine.shared_state().load_full();
    let calendar = app.config.resolved_day_calendar();
    let since_stamp = query.since.map(day_start);
    let until_stamp = query
        .until
        .map(|date| date.succ_opt().expect("tomorrow exists"))
        .map(day_start);
    let window_open = |entry: &taskboard_domain::ReflectionEntry| {
        taskboard_domain::entry_window(entry, calendar).start()
    };
    let mut rows: Vec<&taskboard_domain::ReflectionEntry> = state
        .reflection
        .live_entries()
        .filter(|entry| since_stamp.is_none_or(|start| window_open(entry) >= start))
        .filter(|entry| until_stamp.is_none_or(|end| window_open(entry) < end))
        .collect();
    rows.sort_by_key(|entry| (window_open(entry), entry.id));
    Ok(ExportPayload::Reflection {
        rows: rows
            .iter()
            .map(|e| reflection_export_row(e, calendar))
            .collect(),
        format: query.format.unwrap_or_default(),
    })
}

/// The tracking leg — today's body verbatim (the default arm compiles
/// to the same code path the bare verb always ran; the byte-compat pin
/// is structural: default == explicit `--what tracking`).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Only via `expect` on the day successor — unreachable for any
/// representable filter date (the `day_start` comment).
fn export_tracking_on(
    app: &crate::App,
    query: &ExportQuery,
) -> Result<ExportPayload, CommandError> {
    let state = app.engine.shared_state().load_full();
    export_tracking_state(&state, query)
}

/// The tracking leg over a loaded state snapshot (the drain's W-6
/// seam — the GUI request arm calls this on the forwarder's engine
/// handle; the CLI lanes call the `&App` wrapper above). One body,
/// two frontends: the O-5 parity law is a function boundary, not a
/// copy.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) fn export_tracking_state(
    state: &taskboard_domain::AppState,
    query: &ExportQuery,
) -> Result<ExportPayload, CommandError> {
    let task = query
        .task
        .as_deref()
        .map(|selector| super::tasks::resolve_task(state, selector))
        .transpose()?;
    let board = query
        .board
        .as_deref()
        .map(|selector| super::resolve_live_board(state, selector))
        .transpose()?;
    let since_stamp = query.since.map(day_start);
    let until_stamp = query
        .until
        .map(|date| date.succ_opt().expect("tomorrow exists"))
        .map(day_start);
    let now = Utc::now();
    let mut rows: Vec<&taskboard_domain::TimeEntry> = state
        .tracking
        .entries
        .values()
        .filter(|entry| since_stamp.is_none_or(|start| entry.start >= start))
        .filter(|entry| until_stamp.is_none_or(|end| entry.start < end))
        .filter(|entry| task.is_none_or(|task| entry.task == task))
        .filter(|entry| board.is_none_or(|board| stack_belongs_to_board(state, entry, board)))
        .collect();
    rows.sort_by_key(|entry| (entry.start, entry.id));
    Ok(ExportPayload::Tracking {
        rows: rows.iter().map(|entry| entry_row(entry, now)).collect(),
        format: query.format.unwrap_or_default(),
    })
}

/// Whether the entry's task's stack belongs to `board`. Entries whose
/// task row is absent (e.g. after a board reset) attribute nowhere and
/// are skipped under a `--board` filter (D-TC12); soft-deleted tasks
/// keep their stack ref, so attribution survives deletion.
fn stack_belongs_to_board(
    state: &AppState,
    entry: &taskboard_domain::TimeEntry,
    board: taskboard_domain::BoardId,
) -> bool {
    state
        .tasks
        .get(&entry.task)
        .and_then(|task| state.stacks.get(&task.stack))
        .is_some_and(|stack| stack.board == board)
}

/// `YYYY-MM-DD`'s midnight UTC — the shared UTC-day arithmetic of the
/// start-inclusive filters (D-TC12: deliberately plain UTC,
/// deterministic for scripted pipelines; the `day_start_time` window
/// stays a *display* concern on `status`).
///
/// # Panics
///
/// Never: midnight is a valid time-of-day for every date chrono
/// represents.
#[must_use]
pub fn day_start(date: NaiveDate) -> DateTime<Utc> {
    date.and_hms_opt(0, 0, 0)
        .expect("midnight is valid")
        .and_utc()
}

/// Resolves an entry selector against the tracking map (D-TC4:
/// [`super::timers::resolve_alarm`] minus the label pass — entries
/// carry no title of their own, so a label-style pass would silently
/// match across tasks): exact uuid → unique ≥8-char lowercased uuid
/// prefix ([`CommandError::AmbiguousTimeEntry`] on multi-hit) → typed
/// miss. A shorter non-uuid selector is a miss, not an ambiguity.
///
/// # Errors
///
/// [`CommandError::UnknownTimeEntry`] / [`CommandError::AmbiguousTimeEntry`]
/// — typed, never text-matched in the engine.
pub fn resolve_time_entry(state: &AppState, selector: &str) -> Result<TimeEntryId, CommandError> {
    let entries = &state.tracking.entries;
    if let Ok(uuid) = uuid::Uuid::parse_str(selector) {
        let id = TimeEntryId::from_uuid(uuid);
        if entries.contains_key(&id) {
            return Ok(id);
        }
    }
    if selector.len() >= 8 {
        let needle = selector.to_lowercase();
        let hits: Vec<TimeEntryId> = entries
            .keys()
            .filter(|id| id.as_uuid().to_string().starts_with(&needle))
            .copied()
            .collect();
        match hits.as_slice() {
            [id] => return Ok(*id),
            [] => {}
            [_, ..] => {
                return Err(CommandError::AmbiguousTimeEntry {
                    candidates: hits.iter().map(|id| id.as_uuid().to_string()).collect(),
                });
            }
        }
    }
    Err(CommandError::UnknownTimeEntry {
        selector: selector.to_owned(),
    })
}

/// The family-resolved reopen target (the time-storage round's C4-6):
/// the id's arm — the CLI dispatches the family's own verb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReopenTarget {
    /// The task family's row.
    Task(TimeEntryId),
    /// The habit family's row (the CLI is that family's only
    /// management surface — R-1/#1933).
    Habit(HabitTimeEntryId),
}

/// Resolves a reopen selector across BOTH entry families from the
/// published snapshot (the C4-6 lookup): exact uuid in either map →
/// unique ≥8-char prefix over the merged candidates (a collision is
/// the typed ambiguity, candidates in deterministic map order) → the
/// typed miss. The miss refuses BEFORE any dispatch; the engine's
/// accepted-absent law stays the sync-race backstop for a row that
/// folds away mid-race.
///
/// # Errors
///
/// [`CommandError::UnknownTimeEntry`] / [`CommandError::AmbiguousTimeEntry`]
/// — typed, never text-matched in the engine.
pub fn resolve_reopen_target(
    state: &AppState,
    selector: &str,
) -> Result<ReopenTarget, CommandError> {
    if let Ok(uuid) = uuid::Uuid::parse_str(selector) {
        let task_id = TimeEntryId::from_uuid(uuid);
        if state.tracking.entries.contains_key(&task_id) {
            return Ok(ReopenTarget::Task(task_id));
        }
        let habit_id = HabitTimeEntryId::from(uuid);
        if state.habits.time_log.contains_key(&habit_id) {
            return Ok(ReopenTarget::Habit(habit_id));
        }
    }
    if selector.len() >= 8 {
        let needle = selector.to_lowercase();
        let task_hits: Vec<TimeEntryId> = state
            .tracking
            .entries
            .keys()
            .filter(|id| id.as_uuid().to_string().starts_with(&needle))
            .copied()
            .collect();
        let habit_hits: Vec<HabitTimeEntryId> = state
            .habits
            .time_log
            .keys()
            .filter(|id| id.as_uuid().to_string().starts_with(&needle))
            .copied()
            .collect();
        match (task_hits.as_slice(), habit_hits.as_slice()) {
            ([id], []) => return Ok(ReopenTarget::Task(*id)),
            ([], [id]) => return Ok(ReopenTarget::Habit(*id)),
            ([..], [..]) if task_hits.len() + habit_hits.len() > 1 => {
                return Err(CommandError::AmbiguousTimeEntry {
                    candidates: task_hits
                        .iter()
                        .map(|id| id.as_uuid().to_string())
                        .chain(habit_hits.iter().map(|id| id.as_uuid().to_string()))
                        .collect(),
                });
            }
            _ => {}
        }
    }
    Err(CommandError::UnknownTimeEntry {
        selector: selector.to_owned(),
    })
}

/// One resolved `track` invocation: the clap subcommand collapsed to
/// exactly one mode.
#[derive(Debug, Clone)]
pub enum TrackInvocation {
    /// `start <task> [--kind]`.
    Start {
        /// The task selector.
        task: String,
        /// What the open entry counts as; `Work` when omitted.
        kind: taskboard_domain::tracking::TimeEntryKind,
    },
    /// `stop`.
    Stop,
    /// `status` (pure read + the day-window total).
    Status,
    /// `list [--task] [--since]` (pure read).
    List {
        /// The optional task selector.
        task: Option<String>,
        /// The inclusive UTC-day lower bound.
        since: Option<NaiveDate>,
    },
    /// `log <task>` in exactly one span mode.
    Log {
        /// The task selector.
        task: String,
        /// The collapsed span mode.
        mode: LogMode,
        /// What the block counts as; `Work` when omitted.
        kind: taskboard_domain::tracking::TimeEntryKind,
    },
    /// `adjust <entry> [--start] [--end] [--kind]` (the change mask).
    Adjust {
        /// The entry selector.
        entry: String,
        /// New start, or unchanged.
        start: Option<DateTime<Utc>>,
        /// New end, or unchanged.
        end: Option<DateTime<Utc>>,
        /// New kind, or unchanged.
        kind: Option<taskboard_domain::tracking::TimeEntryKind>,
    },
    /// `delete <entry>`.
    Delete {
        /// The entry selector.
        entry: String,
    },
    /// `reopen <entry>` — the closed entry's resurrection verb (the
    /// time-storage round's C4-6): the id resolves across BOTH entry
    /// families (the habit family's only management surface), one
    /// activation dispatches the family's verb.
    Reopen {
        /// The entry selector.
        entry: String,
    },
    /// `restore [--id] --task <task> --start <stamp> …` — the #901
    /// restore-family verb's first surface: the payload assembles from
    /// flags (journey D-4) and rides `RestoreTimeEntry` verbatim.
    Restore {
        /// The restored entry's id slot (positional uuid, `--id`
        /// override, or a fresh v7).
        entry: Option<String>,
        /// The owner-task selector.
        task: String,
        /// The span start.
        start: DateTime<Utc>,
        /// The span end (`None` = open).
        end: Option<DateTime<Utc>>,
        /// What the entry counts as (`Work` when omitted).
        kind: taskboard_domain::tracking::TimeEntryKind,
        /// The `--id` override.
        id: Option<uuid::Uuid>,
    },
    /// `restore --from <journal-id/prefix>` — the zero-input
    /// journal-addressed restore (the undo-family amendment D-5): the
    /// payload never crosses the CLI; the journaled delete's pre-image
    /// is the contract.
    RestoreFromJournal {
        /// The journal-id selector (full uuid | unique ≥8-char prefix).
        from: String,
    },
}

/// The collapsed `log` span mode: a length ending at the command
/// layer's `now`, or an absolute `[from, to)` pair. Span *validity*
/// (strictly positive) is the planner's law, not the collapse's
/// (D-TC8) — a zero `--for` is the typed `invalid-span`, never a
/// panic at the vacuous-unreachable branch.
#[derive(Debug, Clone)]
pub enum LogMode {
    /// A block of this length ending now.
    For(TimeDelta),
    /// An absolute span.
    Span(DateTime<Utc>, DateTime<Utc>),
}

/// Collapses the clap subcommand into exactly one invocation. One
/// definition site for both dispatch lanes (D-TC2). `None` is returned
/// only for the clap-unreachable vacuous log group — total for direct
/// calls (the [`super::timers::collapse`] comment).
///
/// # Panics
///
/// Only via `expect` on the restore slots clap itself requires
/// (`required_unless_present = "from"`) — unreachable through the
/// clap surface.
#[must_use]
pub fn collapse(cmd: TrackCmd) -> Option<TrackInvocation> {
    match cmd {
        TrackCmd::Start { task, kind } => Some(TrackInvocation::Start {
            task,
            kind: kind.unwrap_or_default(),
        }),
        TrackCmd::Stop => Some(TrackInvocation::Stop),
        TrackCmd::Status => Some(TrackInvocation::Status),
        TrackCmd::List { task, since } => Some(TrackInvocation::List { task, since }),
        TrackCmd::Log {
            task,
            for_,
            from,
            to,
            kind,
        } => {
            let mode = match (for_, from, to) {
                (Some(duration), _, _) => LogMode::For(duration),
                (None, Some(from), Some(to)) => LogMode::Span(from, to),
                // Unreachable through clap (the paired required group);
                // `None` keeps `collapse` total for direct calls.
                (None, _, _) => return None,
            };
            Some(TrackInvocation::Log {
                task,
                mode,
                kind: kind.unwrap_or_default(),
            })
        }
        TrackCmd::Adjust {
            entry,
            start,
            end,
            kind,
        } => Some(TrackInvocation::Adjust {
            entry,
            start,
            end,
            kind,
        }),
        TrackCmd::Delete { entry } => Some(TrackInvocation::Delete { entry }),
        TrackCmd::Reopen { entry } => Some(TrackInvocation::Reopen { entry }),
        TrackCmd::Restore {
            from: Some(from), ..
        } => Some(TrackInvocation::RestoreFromJournal { from }),
        TrackCmd::Restore {
            from: None,
            entry,
            task,
            start,
            end,
            kind,
            id,
        } => Some(TrackInvocation::Restore {
            entry,
            // clap's `required_unless_present = "from"` guarantees both
            // slots once `--from` is absent.
            task: task.expect("the clap-required task slot"),
            start: start.expect("the clap-required start slot"),
            end,
            kind: kind.unwrap_or_default(),
            id,
        }),
    }
}

/// The `export` flag bag: `Export` has no subcommands, so the flags
/// are the invocation (no collapse — D-TC2).
#[derive(Debug, Clone, Default)]
pub struct ExportQuery {
    /// The data family to emit (`Tracking` when omitted — the
    /// byte-compat default).
    pub what: ExportWhat,
    /// The payload format (`Csv` when omitted).
    pub format: Option<ExportFormat>,
    /// Entries starting on/after this UTC day (inclusive).
    pub since: Option<NaiveDate>,
    /// Entries starting before the day after this UTC day (inclusive
    /// of the named day).
    pub until: Option<NaiveDate>,
    /// The optional live-task selector.
    pub task: Option<String>,
    /// The optional live-board selector.
    pub board: Option<String>,
    /// The print layout override (pdf leg; `None` = the config
    /// default, else `fold`).
    #[cfg(feature = "pdf-export")]
    pub layout: Option<crate::cli::PdfLayout>,
    /// The explicit pdf destination (pdf leg; `None` = the config
    /// default directory + the dated file name).
    #[cfg(feature = "pdf-export")]
    pub out: Option<PathBuf>,
    /// Skip the viewer open, overriding `[export] open_after_export`
    /// (pdf leg; `false` = the config posture).
    #[cfg(feature = "pdf-export")]
    pub no_open: bool,
}

/// The export payload: rows as data, rendered to bytes at the emit
/// site. Deliberately never `emit_to`'d — the payload bypasses the
/// `--json` receipt envelope (D-TC10's recorded exception).
#[derive(Debug, Clone)]
pub enum ExportPayload {
    /// The D-T15 tracking payload (rows canonical `(start, id)`
    /// ascending).
    Tracking {
        /// The entry rows.
        rows: Vec<ExportRow>,
        /// The selected payload format.
        format: ExportFormat,
    },
    /// The D-J12 journal payload (rows canonical `(window_start, id)`
    /// ascending; the ruled eleven columns, live entries only).
    Reflection {
        /// The reflection rows.
        rows: Vec<ReflectionExportRow>,
        /// The selected payload format.
        format: ExportFormat,
    },
}

/// Renders the payload to its wire bytes: CSV (RFC-4180, header row,
/// RFC-3339 stamps, an open row's empty `end` cell) or a single-line,
/// newline-terminated JSON array (`"end": null` for open rows). Pure —
/// zero rows are header-only CSV / `[]`, success. The payload bypasses
/// the `--json` receipt envelope for both families (the recorded
/// D-T15/D-TC10 exception; D-J12 inherits it).
#[must_use]
pub fn render_payload(payload: &ExportPayload) -> String {
    match payload {
        ExportPayload::Tracking { rows, format } => match format {
            ExportFormat::Csv => render_csv(rows),
            ExportFormat::Json => render_json(rows),
        },
        ExportPayload::Reflection { rows, format } => match format {
            ExportFormat::Csv => render_reflection_csv(rows),
            ExportFormat::Json => render_reflection_json(rows),
        },
    }
}

/// The CSV rendering: the fixed header, then one row per entry, fields
/// quoted only when needed ([`csv_field`]).
#[must_use]
pub fn render_csv(rows: &[ExportRow]) -> String {
    let mut out = String::from(EXPORT_CSV_HEADER);
    out.push('\n');
    for row in rows {
        let cells = [
            csv_field(&row.entry_id),
            csv_field(&row.task_id),
            csv_field(&row.task_title),
            row.start.to_rfc3339(),
            row.end.map_or(String::new(), |end| end.to_rfc3339()),
            row.duration_seconds.to_string(),
            row.kind.text_form().to_owned(),
        ];
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    out
}

/// The JSON rendering: a single-line serde array of the same six
/// fields, newline-terminated — `jq` is the consumer.
///
/// # Panics
///
/// Never: the projection serialization is total.
#[must_use]
pub fn render_json(rows: &[ExportRow]) -> String {
    let mut line = serde_json::to_string(rows).expect("row serialization is total");
    line.push('\n');
    line
}

/// One `--what journal` export row: the ruled eleven columns exactly
/// (D-J12 — `extra_flags` and tombstones are deliberately not
/// exportable in v0.2; both survive in storage/state, a recorded
/// limitation, not an accident). The JSON object shape is the
/// contract.
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct ReflectionExportRow {
    /// The entry's uuid.
    pub entry_id: String,
    /// The window-date label (`YYYY-MM-DD`).
    pub day: NaiveDate,
    /// The cadence's text form (`"day"` / `"week"` / `"month"`).
    pub cadence: String,
    /// The reviewed window's opening instant.
    pub window_start: DateTime<Utc>,
    /// The reviewed window's closing instant (exclusive).
    pub window_end: DateTime<Utc>,
    /// Mood rating, `1..=5` (`null`/empty when unset).
    pub mood: Option<u8>,
    /// Energy rating, `1..=5`.
    pub energy: Option<u8>,
    /// The curated flag names (a real JSON array in the JSON payload;
    /// the JSON-array text in the CSV cell — the storage encoding).
    pub flags: Vec<String>,
    /// The free-text body.
    pub text: String,
    /// Row creation stamp.
    pub created_at: DateTime<Utc>,
    /// The last mutation stamp.
    pub updated_at: DateTime<Utc>,
}

/// The journal CSV header: the ruled column list, in ruled order (the
/// header is data, not a label — the key-set pin makes any addition a
/// red test).
const REFLECTION_EXPORT_CSV_HEADER: &str =
    "entry_id,day,cadence,window_start,window_end,mood,energy,flags,text,created_at,updated_at";

/// Projects a live entry onto its export row.
#[must_use]
pub fn reflection_export_row(
    entry: &taskboard_domain::ReflectionEntry,
    calendar: taskboard_domain::DayCalendar,
) -> ReflectionExportRow {
    // The window derives at read on the export's calendar (D7); the
    // receipt columns keep their names and shapes.
    let window = taskboard_domain::entry_window(entry, calendar);
    ReflectionExportRow {
        entry_id: entry.id.as_uuid().to_string(),
        day: window.day(),
        cadence: entry.cadence.text_form().to_owned(),
        window_start: window.start(),
        window_end: window.end(),
        mood: entry
            .attributes
            .mood
            .map(taskboard_domain::reflection::Rating::get),
        energy: entry
            .attributes
            .energy
            .map(taskboard_domain::reflection::Rating::get),
        flags: entry
            .attributes
            .flags
            .iter()
            .map(|f| f.text_form().to_owned())
            .collect(),
        text: entry.text.clone(),
        created_at: entry.created_at,
        updated_at: entry.updated_at,
    }
}

/// The journal CSV rendering: the ruled header, then one row per live
/// entry; `day` as `YYYY-MM-DD`, stamps RFC-3339, unset ratings as
/// empty cells, `flags` as the JSON-array text (the storage encoding),
/// `text` through [`csv_field`].
///
/// # Panics
///
/// Never: the flag names serialize (the storage encoding's totality).
#[must_use]
pub fn render_reflection_csv(rows: &[ReflectionExportRow]) -> String {
    let mut out = String::from(REFLECTION_EXPORT_CSV_HEADER);
    out.push('\n');
    for row in rows {
        let flags_cell = serde_json::to_string(&row.flags).expect("flag names serialize");
        let cells = [
            csv_field(&row.entry_id),
            row.day.to_string(),
            csv_field(&row.cadence),
            row.window_start.to_rfc3339(),
            row.window_end.to_rfc3339(),
            row.mood.map_or(String::new(), |m| m.to_string()),
            row.energy.map_or(String::new(), |e| e.to_string()),
            csv_field(&flags_cell),
            csv_field(&row.text),
            row.created_at.to_rfc3339(),
            row.updated_at.to_rfc3339(),
        ];
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    out
}

/// The journal JSON rendering: a single-line, newline-terminated array
/// of the eleven ruled keys (`null` ratings, real flag arrays — `jq`
/// is the consumer). Pure — zero rows is `[]`, success.
///
/// # Panics
///
/// Never: the projection serialization is total.
#[must_use]
pub fn render_reflection_json(rows: &[ReflectionExportRow]) -> String {
    let mut line = serde_json::to_string(rows).expect("row serialization is total");
    line.push('\n');
    line
}

/// Minimal RFC-4180 quoting: wrap and double-quote only when the field
/// contains a comma, a double quote, a newline, or a carriage return.
/// Hand-rolled, no new dependency (the `cargo deny` fence).
#[must_use]
pub fn csv_field(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_owned()
    }
}

/// The human duration vocabulary: `<h>h <m>m` composition at minute
/// granularity (v1 is minute-granular by the round's non-goals) —
/// `90m` → `"1h 30m"`, `45s` → `"0m"`, zero → `"0m"`, hours-only
/// → `"1h 0m"`. Negative deltas clamp at zero (a degenerate span
/// renders as nothing, mirroring the domain's read clamp).
#[must_use]
pub fn duration_phrase(delta: TimeDelta) -> String {
    let minutes = delta.num_minutes().max(0);
    if minutes == 0 {
        return "0m".to_owned();
    }
    format!("{}h {}m", minutes / 60, minutes % 60)
}

/// The `track status` projection (pure — the lowest layer owning the
/// day-window behavior): every open entry newest-first
/// ([`taskboard_domain::TrackingState::newest_open`]'s ordering applied
/// over the whole open set), plus `tracked_in_window`'s split-at-the-
/// boundary total over the `day` window as of `now`. `now` is read at
/// the command layer — the app boundary may read clocks; this stays
/// pure.
#[must_use]
pub fn status_view(
    entries: &TrackingState,
    day: DayCalendar,
    now: DateTime<Utc>,
) -> TrackStatusView {
    let mut open: Vec<&taskboard_domain::TimeEntry> = entries.open_entries().collect();
    open.sort_by_key(|entry| std::cmp::Reverse((entry.start, entry.id)));
    let window = taskboard_domain::day_window(now, day.day_start_time, day.offset);
    // Work-only (D-11): respite-marked entries count against the work
    // streak, never toward the tracked-today total.
    let total = taskboard_domain::work_in_window(entries.entries.values(), window, now);
    TrackStatusView {
        open: open.iter().map(|entry| entry_row(entry, now)).collect(),
        tracked_today_seconds: u64::try_from(total.num_seconds()).unwrap_or(0),
    }
}

/// The `track list` projection (pure): canonical `(start, id)`
/// ascending over the filtered set. The task filter matches by id
/// (pre-resolved — only live tasks select); `since` keeps entries
/// starting on/after that day's midnight UTC.
#[must_use]
pub fn list_view(
    entries: &TrackingState,
    task: Option<taskboard_domain::TaskId>,
    since: Option<NaiveDate>,
    now: DateTime<Utc>,
) -> TrackListView {
    let since_stamp = since.map(day_start);
    let mut rows: Vec<&taskboard_domain::TimeEntry> = entries
        .entries
        .values()
        .filter(|entry| task.is_none_or(|task| entry.task == task))
        .filter(|entry| since_stamp.is_none_or(|start| entry.start >= start))
        .collect();
    rows.sort_by_key(|entry| (entry.start, entry.id));
    TrackListView {
        entries: rows.iter().map(|entry| entry_row(entry, now)).collect(),
    }
}

/// Projects one entry onto the six-column row; `duration_seconds` is
/// derived at this instant (clamped ≥ 0 by the domain read).
fn entry_row(entry: &taskboard_domain::TimeEntry, now: DateTime<Utc>) -> TrackEntryRow {
    TrackEntryRow {
        entry_id: entry.id.as_uuid().to_string(),
        task_id: entry.task.as_uuid().to_string(),
        task_title: entry.task_title.clone(),
        start: entry.start,
        end: entry.end,
        duration_seconds: u64::try_from(entry.duration(now).num_seconds()).unwrap_or(0),
        kind: entry.kind,
    }
}

/// Projects one habit time entry onto its CLI receipt row (#1379).
fn habit_entry_row(
    entry: &taskboard_domain::HabitTimeEntry,
    now: DateTime<Utc>,
) -> TrackHabitEntryRow {
    TrackHabitEntryRow {
        entry_id: entry.id.as_uuid().to_string(),
        habit_id: entry.habit.as_uuid().to_string(),
        habit_title: entry.habit_title.clone(),
        start: entry.start,
        end: entry.end,
        duration_seconds: u64::try_from(entry.duration(now).num_seconds()).unwrap_or(0),
    }
}

/// The human-readable `status` render: open rows (title, elapsed
/// phrase, entry id) and the tracked-today total in phrase and
/// whole-seconds forms — state truth read back, never an input echo.
#[must_use]
pub fn render_text_status(view: &TrackStatusView) -> String {
    use std::fmt::Write as _;
    let mut lines = Vec::new();
    if view.open.is_empty() {
        lines.push("nothing running".to_owned());
    }
    for row in &view.open {
        let phrase = duration_phrase(
            TimeDelta::try_seconds(i64::try_from(row.duration_seconds).unwrap_or(i64::MAX))
                .unwrap_or_default(),
        );
        let mut line = format!(
            "{} — {} (entry {}, started {})",
            row.task_title,
            phrase,
            row.entry_id,
            row.start.to_rfc3339()
        );
        if row.end.is_none() {
            let _ = write!(line, " [open]");
        }
        lines.push(line);
    }
    let total =
        TimeDelta::try_seconds(i64::try_from(view.tracked_today_seconds).unwrap_or(i64::MAX))
            .unwrap_or_default();
    lines.push(format!(
        "tracked today: {} ({}s)",
        duration_phrase(total),
        view.tracked_today_seconds
    ));
    lines.join("\n")
}

/// The human-readable `list` render.
#[must_use]
pub fn render_text_list(view: &TrackListView) -> String {
    if view.entries.is_empty() {
        return "no entries".to_owned();
    }
    view.entries
        .iter()
        .map(|row| {
            let phrase = duration_phrase(
                TimeDelta::try_seconds(i64::try_from(row.duration_seconds).unwrap_or(i64::MAX))
                    .unwrap_or_default(),
            );
            let end = row
                .end
                .map_or_else(|| "open".to_owned(), |end| end.to_rfc3339());
            format!(
                "{} … {}  {} — {} (entry {})",
                row.start.to_rfc3339(),
                end,
                row.task_title,
                phrase,
                row.entry_id
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The human-readable `start` receipt (the stamped value, not an echo).
#[must_use]
pub fn render_text_start(receipt: &TrackStartReceipt) -> String {
    use std::fmt::Write as _;
    let phrase = duration_phrase(
        TimeDelta::try_seconds(i64::try_from(receipt.entry.duration_seconds).unwrap_or(i64::MAX))
            .unwrap_or_default(),
    );
    let mut line = format!(
        "tracking \"{}\" since {} ({} elapsed, entry {})",
        receipt.entry.task_title,
        receipt.entry.start.to_rfc3339(),
        phrase,
        receipt.entry.entry_id
    );
    if !receipt.started {
        let _ = write!(line, " [already running]");
    }
    if !receipt.closed.is_empty() {
        let _ = write!(line, " [closed {}]", receipt.closed.join(", "));
    }
    line
}

/// The human-readable `stop` receipt.
#[must_use]
pub fn render_text_stop(receipt: &TrackStopReceipt) -> String {
    if !receipt.stopped {
        return "nothing was running".to_owned();
    }
    let mut lines: Vec<String> = receipt
        .entries
        .iter()
        .map(|row| {
            let phrase = duration_phrase(
                TimeDelta::try_seconds(i64::try_from(row.duration_seconds).unwrap_or(i64::MAX))
                    .unwrap_or_default(),
            );
            format!(
                "closed \"{}\" ({} elapsed, entry {})",
                row.task_title, phrase, row.entry_id
            )
        })
        .collect();
    lines.extend(receipt.habit_entries.iter().map(|row| {
        let phrase = duration_phrase(
            TimeDelta::try_seconds(i64::try_from(row.duration_seconds).unwrap_or(i64::MAX))
                .unwrap_or_default(),
        );
        format!(
            "closed \"{}\" ({} elapsed, entry {})",
            row.habit_title, phrase, row.entry_id
        )
    }));
    lines.join("\n")
}

/// The human-readable `log` receipt.
#[must_use]
pub fn render_text_log(receipt: &TrackLogReceipt) -> String {
    let row = &receipt.entry;
    let phrase = duration_phrase(
        TimeDelta::try_seconds(i64::try_from(row.duration_seconds).unwrap_or(i64::MAX))
            .unwrap_or_default(),
    );
    format!(
        "logged {} on \"{}\" ({} … {}, entry {})",
        phrase,
        row.task_title,
        row.start.to_rfc3339(),
        row.end
            .map_or_else(|| "open".to_owned(), |end| end.to_rfc3339()),
        row.entry_id
    )
}

/// The human-readable `adjust` receipt.
#[must_use]
pub fn render_text_adjust(receipt: &TrackAdjustReceipt) -> String {
    let row = &receipt.entry;
    let mut line = format!(
        "entry {} on \"{}\" ({} … {})",
        row.entry_id,
        row.task_title,
        row.start.to_rfc3339(),
        row.end
            .map_or_else(|| "open".to_owned(), |end| end.to_rfc3339()),
    );
    if !receipt.changed {
        line.push_str(" — nothing to change");
    }
    line
}

/// The human-readable `delete` receipt.
#[must_use]
pub fn render_text_delete(receipt: &TrackDeleteReceipt) -> String {
    if receipt.deleted {
        format!("deleted entry {}", receipt.entry_id)
    } else {
        format!(
            "entry {} is already absent (nothing to delete)",
            receipt.entry_id
        )
    }
}

/// The human-readable `reopen` receipt (the time-storage round's
/// C4-6): the typed span state, phrased. UX copy — never asserted.
#[must_use]
pub fn render_text_reopen(receipt: &TrackReopenReceipt) -> String {
    if !receipt.found {
        return format!(
            "entry {} is already absent (nothing to reopen)",
            receipt.entry_id
        );
    }
    if receipt.running {
        format!("entry {} is the running timer", receipt.entry_id)
    } else {
        format!(
            "entry {} still holds its end at projection time",
            receipt.entry_id
        )
    }
}

/// The one-shot `track` dispatch: the mode switch over
/// [`super::run_core`], each mode with its own handler and renderer.
#[allow(clippy::too_many_lines)] // one arm per subcommand, kept flat for review
pub async fn track_command(
    io: &mut crate::commands::CommandIo<'_>,
    config_path: Option<PathBuf>,
    invocation: TrackInvocation,
) -> u8 {
    match invocation {
        TrackInvocation::Status => {
            super::run_core(io, config_path, render_text_status, |config, store| {
                let day = config.resolved_day_calendar();
                let now = Utc::now();
                async move { status(config, store, day, now).await }
            })
            .await
        }
        TrackInvocation::List { task, since } => super::run_core(
            io,
            config_path,
            render_text_list,
            move |config, store| async move { list(config, store, task.as_deref(), since).await },
        )
        .await,
        TrackInvocation::Stop => {
            super::run_core(
                io,
                config_path,
                render_text_stop,
                |config, store| async move { stop(config, store).await },
            )
            .await
        }
        TrackInvocation::Start { task, kind } => {
            super::run_core(
                io,
                config_path,
                render_text_start,
                move |config, store| async move { start(config, store, &task, kind).await },
            )
            .await
        }
        TrackInvocation::Log { task, mode, kind } => {
            super::run_core(
                io,
                config_path,
                render_text_log,
                move |config, store| async move { log(config, store, &task, mode, kind).await },
            )
            .await
        }
        TrackInvocation::Adjust {
            entry,
            start,
            end,
            kind,
        } => {
            super::run_core(
                io,
                config_path,
                render_text_adjust,
                move |config, store| async move {
                    adjust(config, store, &entry, start, end, kind).await
                },
            )
            .await
        }
        TrackInvocation::Delete { entry } => {
            super::run_core(
                io,
                config_path,
                render_text_delete,
                move |config, store| async move { delete(config, store, &entry).await },
            )
            .await
        }
        TrackInvocation::Reopen { entry } => {
            super::run_core(
                io,
                config_path,
                render_text_reopen,
                move |config, store| async move { reopen(config, store, &entry).await },
            )
            .await
        }
        TrackInvocation::RestoreFromJournal { from } => super::run_core(
            io,
            config_path,
            render_text_restore,
            move |config, store| async move { restore_from_journal(config, store, &from).await },
        )
        .await,
        TrackInvocation::Restore {
            entry,
            task,
            start,
            end,
            kind,
            id,
        } => {
            super::run_core(
                io,
                config_path,
                render_text_restore,
                move |config, store| async move {
                    restore(config, store, entry, &task, start, end, kind, id).await
                },
            )
            .await
        }
    }
}

/// The session-lane mode switch (`dispatch_line`): pure core reads and
/// mutations, no boot. The status total rides the session's resolved
/// day calendar, passed as data (D-TC5/D-TC13).
pub async fn track_line(
    app: &crate::App,
    day: DayCalendar,
    io: &mut crate::commands::CommandIo<'_>,
    invocation: TrackInvocation,
) -> u8 {
    match invocation {
        TrackInvocation::Status => {
            // One clock capture per dispatch line, inside the arm so
            // non-status verbs pay nothing; `now` travels as data.
            let now = Utc::now();
            crate::commands::emit_result(io, Ok(status_on(app, day, now)), render_text_status)
        }
        TrackInvocation::List { task, since } => {
            crate::commands::emit_result(io, list_on(app, task.as_deref(), since), render_text_list)
        }
        TrackInvocation::Stop => {
            crate::commands::emit_result(io, stop_on(app).await, render_text_stop)
        }
        TrackInvocation::Start { task, kind } => {
            crate::commands::emit_result(io, start_on(app, &task, kind).await, render_text_start)
        }
        TrackInvocation::Log { task, mode, kind } => {
            crate::commands::emit_result(io, log_on(app, &task, mode, kind).await, render_text_log)
        }
        TrackInvocation::Adjust {
            entry,
            start,
            end,
            kind,
        } => crate::commands::emit_result(
            io,
            adjust_on(app, &entry, start, end, kind).await,
            render_text_adjust,
        ),
        TrackInvocation::Delete { entry } => {
            crate::commands::emit_result(io, delete_on(app, &entry).await, render_text_delete)
        }
        TrackInvocation::Reopen { entry } => {
            crate::commands::emit_result(io, reopen_on(app, &entry).await, render_text_reopen)
        }
        TrackInvocation::RestoreFromJournal { from } => crate::commands::emit_result(
            io,
            restore_from_journal_on(app, &from).await,
            render_text_restore,
        ),
        TrackInvocation::Restore {
            entry,
            task,
            start,
            end,
            kind,
            id,
        } => crate::commands::emit_result(
            io,
            restore_on(app, entry.as_deref(), &task, start, end, kind, id).await,
            render_text_restore,
        ),
    }
}

/// The one-shot `export` dispatch. Not [`super::run_core`]: the payload
/// bypasses the receipt envelope — raw bytes on `out` regardless of
/// `--json` (D-TC10); failures still ride the typed envelope on `err`.
pub async fn export_command(
    io: &mut crate::commands::CommandIo<'_>,
    config_path: Option<PathBuf>,
    query: ExportQuery,
) -> u8 {
    #[cfg(feature = "pdf-export")]
    if query.what == ExportWhat::Pdf {
        return export_pdf_command(io, config_path, query).await;
    }
    match super::core_ctx(config_path) {
        Ok((config, store)) => match export(config, store, query).await {
            Ok(payload) => {
                let _ = io.out.write_all(render_payload(&payload).as_bytes());
                0
            }
            Err(err) => crate::commands::report_to(io, &err),
        },
        Err(err) => crate::commands::report_to(io, &err),
    }
}

/// The one-shot `export --what pdf` dispatch (feature-gated): boots
/// the core, writes the file, opens the viewer best-effort. The
/// receipt rides the normal envelope (`--json` on stdout; plain text
/// prints the path); an open failure keeps exit 0 with a stderr
/// warning.
#[cfg(feature = "pdf-export")]
async fn export_pdf_command(
    io: &mut crate::commands::CommandIo<'_>,
    config_path: Option<PathBuf>,
    query: ExportQuery,
) -> u8 {
    match super::core_ctx(config_path) {
        Ok((config, store)) => {
            let leg = super::tasks::with_core(config.clone(), store, async |app| {
                export_pdf_on(app, &config, &query, PdfLane::OneShot)
            })
            .await;
            match leg {
                Ok(receipt) => {
                    pdf_receipt(io, &receipt);
                    0
                }
                Err(err) => crate::commands::report_to(io, &err),
            }
        }
        Err(err) => crate::commands::report_to(io, &err),
    }
}

/// The session-lane `export --what pdf` (feature-gated): the daemon
/// writes the file — absolute `--out` only, the wire carries no cwd —
/// and never opens the user's viewer (`opened` stays `Skipped`, the
/// honest receipt; the one-shot lane is the auto-open path).
#[cfg(feature = "pdf-export")]
pub(crate) fn export_pdf_line(
    app: &crate::App,
    io: &mut crate::commands::CommandIo<'_>,
    query: &ExportQuery,
) -> u8 {
    match export_pdf_on(app, &app.config, query, PdfLane::Session) {
        Ok(receipt) => {
            pdf_receipt(io, &receipt);
            0
        }
        Err(err) => crate::commands::report_to(io, &err),
    }
}

/// Prints the pdf receipt: plain text prints the path; `--json` the
/// envelope. A typed, non-fatal open failure warns on stderr first
/// (the UX text is never asserted — the receipt is the contract).
#[cfg(feature = "pdf-export")]
fn pdf_receipt(
    io: &mut crate::commands::CommandIo<'_>,
    receipt: &crate::commands::output::PdfExportReceipt,
) {
    if let crate::commands::output::OpenOutcome::Failed(_) = receipt.opened {
        let _ = writeln!(
            io.err,
            "warning: the pdf viewer could not be opened (typed in the receipt)"
        );
    }
    crate::commands::emit_to(io, receipt, &receipt.path.display().to_string());
}

/// The session-lane `export` (the mirror of [`export_command`]): raw
/// bytes on `out` regardless of `--json`; the daemon's captured-buffer
/// relay carries them byte-verbatim (ADR 0012 — no relay change). The
/// pdf leg intercepts here too: the daemon writes the file (absolute
/// `--out` only — the wire carries no cwd) and never opens the user's
/// viewer (`opened` stays `Skipped`).
pub fn export_line(
    app: &crate::App,
    io: &mut crate::commands::CommandIo<'_>,
    query: &ExportQuery,
) -> u8 {
    match export_on(app, query) {
        Ok(payload) => {
            let _ = io.out.write_all(render_payload(&payload).as_bytes());
            0
        }
        Err(err) => crate::commands::report_to(io, &err),
    }
}

/// The pdf-leg lane: who resolves a relative destination and who may
/// open the viewer. The session lane's IPC wire carries no cwd, so an
/// explicit `--out` there must be absolute (typed, plan §7.1), and
/// the daemon never opens the user's viewer (`opened` stays `Skipped`
/// — the receipt is honest about it, the one-shot lane is the
/// auto-open path).
#[cfg(feature = "pdf-export")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PdfLane {
    /// The one-shot process: cwd resolution and the viewer open.
    OneShot,
    /// The daemon session: absolute destinations only, never opens.
    Session,
}

/// The `export --what pdf` steps on a booted core (both lanes' shared
/// body): project the today sheet, render the fixed layout, write the
/// file (typed path outcomes — stdout stays the data families'
/// payload lane), and open the viewer best-effort (typed and
/// non-fatal; the written file is the deliverable).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
#[cfg(feature = "pdf-export")]
pub(crate) fn export_pdf_on(
    app: &crate::App,
    config: &crate::config::AppConfig,
    query: &ExportQuery,
    lane: PdfLane,
) -> Result<crate::commands::output::PdfExportReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    export_pdf_state(&state, config, query, lane)
}

/// The pdf leg over a loaded state snapshot (the drain's W-6 seam —
/// the GUI request arm calls this on the forwarder's engine handle;
/// the CLI lanes call the `&App` wrapper above). One body, two
/// frontends: the O-5 parity law is a function boundary, not a copy.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
#[cfg(feature = "pdf-export")]
pub(crate) fn export_pdf_state(
    state: &taskboard_domain::AppState,
    config: &crate::config::AppConfig,
    query: &ExportQuery,
    lane: PdfLane,
) -> Result<crate::commands::output::PdfExportReceipt, CommandError> {
    use crate::pdf::deliver::{PdfDestination, SheetName, expand_tilde, open_in_viewer};
    use crate::pdf::layout::PrintLayout;

    if query.format.is_some()
        || query.since.is_some()
        || query.until.is_some()
        || query.task.is_some()
        || query.board.is_some()
    {
        return Err(CommandError::ExportFiltersNotApplicable);
    }
    // The flag wins; else the config key (an unknown key is a typed
    // refusal, never silently ignored); else the fold sheet.
    let sheet = match query.layout {
        Some(crate::cli::PdfLayout::Fold) => SheetName::Fold,
        Some(crate::cli::PdfLayout::A4) => SheetName::A4,
        Some(crate::cli::PdfLayout::A5) => SheetName::A5,
        Some(crate::cli::PdfLayout::A6) => SheetName::A6,
        None => match config.export.pdf_layout.as_deref() {
            None => SheetName::Fold,
            Some(text) => SheetName::parse(text).ok_or(CommandError::UnknownPdfLayout)?,
        },
    };
    let layout = match sheet {
        SheetName::Fold => PrintLayout::FoldA6x4,
        SheetName::A4 => PrintLayout::A4,
        SheetName::A5 => PrintLayout::A5,
        SheetName::A6 => PrintLayout::A6,
    };

    let now = Utc::now();
    let calendar = config.resolved_day_calendar();
    let day = crate::pdf::layout::print_day(state, now, calendar);
    let fonts = crate::pdf::render::FontAssets::embedded();
    let sheets = crate::pdf::layout::layout_day(
        &day,
        layout,
        &crate::pdf::measure::FontMetrics::embedded_regular(),
    );
    let bytes =
        crate::pdf::render::render(&sheets, &fonts).map_err(|_| CommandError::ExportPdfRender)?;

    let destination = if let Some(out) = query.out.clone() {
        let expanded = expand_tilde(&out);
        let resolved = if expanded.is_absolute() {
            expanded
        } else if lane == PdfLane::OneShot {
            let cwd = std::env::current_dir().map_err(|err| {
                CommandError::ExportPdfPath(crate::pdf::deliver::PdfPathError::Write(err.kind()))
            })?;
            cwd.join(expanded)
        } else {
            return Err(CommandError::ExportPdfPath(
                crate::pdf::deliver::PdfPathError::NotAbsolute,
            ));
        };
        PdfDestination::mint(resolved, true)?
    } else {
        let dir = crate::pdf::deliver::default_pdf_dir(
            config
                .export
                .pdf_dir
                .as_deref()
                .map(expand_tilde)
                .as_deref(),
            // No documents dir on the platform: the platform data
            // dir is the device-local fallback (a kiosk's).
            crate::platform_dirs::data_dir().as_deref(),
        );
        // The #1560 guard: an armed sentinel plus a resolved default
        // under the real home refuses typed — the fallback must not
        // write into the operator's home.
        if let Some(path) = crate::config::sandboxed_default_refusal(&dir) {
            return Err(CommandError::ExportSandboxedHome { path });
        }
        PdfDestination::mint(
            dir.join(crate::pdf::deliver::pdf_file_name(day.date, sheet)),
            false,
        )?
    };
    destination.write(&bytes)?;

    let open_allowed =
        lane == PdfLane::OneShot && !query.no_open && config.export.open_after_export;
    let opened = if open_allowed {
        match open_in_viewer(destination.path()) {
            Ok(()) => crate::commands::output::OpenOutcome::Opened,
            Err(err) => crate::commands::output::OpenOutcome::Failed((&err).into()),
        }
    } else {
        crate::commands::output::OpenOutcome::Skipped
    };
    Ok(crate::commands::output::PdfExportReceipt {
        path: destination.path().to_path_buf(),
        pages: sheets.len(),
        opened,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone as _;
    use taskboard_domain::TaskId;

    fn ts(secs: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn entry(
        raw: u128,
        task_raw: u128,
        title: &str,
        start: i64,
        end: Option<i64>,
    ) -> taskboard_domain::TimeEntry {
        taskboard_domain::TimeEntry {
            id: TimeEntryId::from(uuid::Uuid::from_u128(raw)),
            task: TaskId::from(uuid::Uuid::from_u128(task_raw)),
            task_title: title.to_owned(),
            start: ts(start),
            end: end.map(ts),
            created_at: ts(100),
            updated_at: ts(100),
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    fn tracking_state(entries: &[taskboard_domain::TimeEntry]) -> TrackingState {
        let mut state = TrackingState::default();
        for e in entries {
            state.entries.insert(e.id, e.clone());
        }
        state
    }

    fn phrase_of_seconds(secs: i64) -> String {
        duration_phrase(TimeDelta::try_seconds(secs).expect("secs"))
    }

    // ---- resolve_journal_entry's ambiguous-prefix identity (#1293) ----

    fn roster_row(journal_raw: u128, entry_raw: u128) -> taskboard_domain::DeletedEntryRow {
        taskboard_domain::DeletedEntryRow {
            entry_id: taskboard_domain::TimeEntryId::from(uuid::Uuid::from_u128(entry_raw)),
            journal_id: taskboard_domain::JournalId::from_uuid(uuid::Uuid::from_u128(journal_raw)),
            label: "entry".to_owned(),
        }
    }

    /// The refusal always lists journal ids (#1293): two roster rows
    /// whose *entry-id* uuid prefixes collide under one selector produce
    /// an `AmbiguousJournalEntry` whose candidates are exactly the rows'
    /// journal-id uuids — the single identity pass 1 lists and the
    /// `--from` selector consumes. Typed structural facts; no prose.
    #[test]
    fn the_entry_id_pass_lists_journal_ids_in_its_refusal() {
        // Shared high prefix on the entry ids; journal ids elsewhere.
        let prefix = "aaaaaaaa-1111-2222-3333-44";
        let entry_a = uuid::Uuid::parse_str(&format!("{prefix}4444444401")).unwrap();
        let entry_b = uuid::Uuid::parse_str(&format!("{prefix}4444444402")).unwrap();
        let journal_a = uuid::Uuid::from_u128(0x000B_EEF1);
        let journal_b = uuid::Uuid::from_u128(0x000B_EEF2);
        let mut state = taskboard_domain::AppState::default();
        state.roster.deleted_entries = vec![
            roster_row(journal_a.as_u128(), entry_a.as_u128()),
            roster_row(journal_b.as_u128(), entry_b.as_u128()),
        ];

        let err = resolve_journal_entry(&state, prefix)
            .expect_err("the colliding entry-id prefix is ambiguous");

        let CommandError::AmbiguousJournalEntry { candidates } = err else {
            panic!("the refusal must be the typed ambiguous variant");
        };
        let journals = [journal_a.as_u128(), journal_b.as_u128()];
        assert_eq!(candidates.len(), 2, "both colliding rows are candidates");
        for candidate in &candidates {
            let raw = uuid::Uuid::parse_str(candidate)
                .expect("a candidate is a uuid")
                .as_u128();
            assert!(
                journals.contains(&raw),
                "every candidate is one of the rows' journal ids"
            );
        }
    }

    // ---- duration_phrase --------------------------------------------------

    /// The v7-prefix hazard (#1284): two same-millisecond journal ids
    /// share the 12-hex-char v7 timestamp prefix, so a ≥8-char selector
    /// over a journal family hits the typed ambiguity far more often
    /// than the v4-shaped entity ids — the refusal must list BOTH
    /// candidates (the operator lengthens the prefix from the
    /// refusal), and a unique longer prefix resolves. Typed
    /// structural facts; the ≥8 minimum stays the documented
    /// convention.
    #[test]
    fn same_millisecond_v7_journal_ids_resolve_loud_ambiguous_then_unique() {
        // Two v7 ids minted inside one millisecond share the leading
        // 12 hex chars (the 48-bit unix-ms timestamp).
        let a = uuid::Uuid::now_v7();
        let b = uuid::Uuid::now_v7();
        let a_str = a.to_string();
        let b_str = b.to_string();
        let shared = a_str
            .chars()
            .zip(b_str.chars())
            .take_while(|(x, y)| x == y)
            .map(|(x, _)| x)
            .collect::<String>();
        let mut state = taskboard_domain::AppState::default();
        state.roster.deleted_entries = vec![
            roster_row(a.as_u128(), uuid::Uuid::from_u128(0x1001).as_u128()),
            roster_row(b.as_u128(), uuid::Uuid::from_u128(0x1002).as_u128()),
        ];

        // The shared prefix (≥8 chars, v7 guarantees 12) is ambiguous
        // with BOTH journal ids as candidates.
        assert!(
            shared.chars().count() >= 8,
            "same-millisecond v7 ids share a >=8-char prefix (got {shared})"
        );
        let err =
            resolve_journal_entry(&state, &shared).expect_err("the shared v7 prefix is ambiguous");
        let CommandError::AmbiguousJournalEntry { candidates } = err else {
            panic!("the refusal must be the typed ambiguous variant");
        };
        assert_eq!(candidates.len(), 2, "both journal ids are candidates");
        assert!(
            candidates.contains(&a_str) && candidates.contains(&b_str),
            "the candidates are exactly the two same-millisecond journal ids"
        );

        // A prefix extended past the shared span resolves to the
        // unique row it names.
        let longer = &a_str[..shared.chars().count() + 4];
        let resolved =
            resolve_journal_entry(&state, longer).expect("the longer unique prefix resolves");
        assert_eq!(resolved, taskboard_domain::JournalId::from_uuid(a));
    }

    #[test]
    fn duration_phrase_composes_hours_and_minutes_at_minute_granularity() {
        assert_eq!(
            phrase_of_seconds(90 * 60),
            "1h 30m",
            "90m composes to 1h 30m"
        );
        assert_eq!(
            phrase_of_seconds(60 * 60),
            "1h 0m",
            "hours-only keeps the zero minutes"
        );
        assert_eq!(phrase_of_seconds(0), "0m", "zero is the honest 0m");
        assert_eq!(phrase_of_seconds(45), "0m", "sub-minute truncates to 0m");
        assert_eq!(phrase_of_seconds(-30), "0m", "negative clamps at zero");
    }

    // ---- csv_field ----------------------------------------------------------

    #[test]
    fn csv_field_quotes_only_when_a_special_byte_is_present() {
        assert_eq!(csv_field("plain"), "plain");
        assert_eq!(csv_field(""), "");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("a\"b"), "\"a\"\"b\"", "embedded quotes double");
        assert_eq!(csv_field("a\nb"), "\"a\nb\"");
        assert_eq!(
            csv_field("a\r\nb"),
            "\"a\r\nb\"",
            "CRLF quotes like any newline class"
        );
    }

    // ---- parse grammar lives beside the fns (cli.rs); the collapse is here —

    #[test]
    fn collapse_yields_every_subcommand_exactly_once() {
        use crate::cli::TrackCmd;
        assert!(matches!(
            collapse(TrackCmd::Start { task: "t".into(), kind: None }),
            Some(TrackInvocation::Start { ref task, kind: _ }) if task == "t"
        ));
        assert!(matches!(
            collapse(TrackCmd::Stop),
            Some(TrackInvocation::Stop)
        ));
        assert!(matches!(
            collapse(TrackCmd::Status),
            Some(TrackInvocation::Status)
        ));
        assert!(matches!(
            collapse(TrackCmd::List {
                task: None,
                since: None
            }),
            Some(TrackInvocation::List {
                task: None,
                since: None
            })
        ));
        assert!(matches!(
            collapse(TrackCmd::Adjust { entry: "e".into(), start: None, end: None, kind: None }),
            Some(TrackInvocation::Adjust { ref entry, start: None, end: None, kind: _ }) if entry == "e"
        ));
        assert!(matches!(
            collapse(TrackCmd::Delete { entry: "e".into() }),
            Some(TrackInvocation::Delete { ref entry }) if entry == "e"
        ));
    }

    #[test]
    fn collapse_folds_the_three_log_modes_and_keeps_the_vacuous_group_total() {
        use crate::cli::TrackCmd;
        let for_mode = collapse(TrackCmd::Log {
            task: "t".into(),
            for_: Some(TimeDelta::try_minutes(90).expect("90m")),
            from: None,
            to: None,
            kind: None,
        });
        assert!(
            matches!(
                for_mode,
                Some(TrackInvocation::Log {
                    mode: LogMode::For(_),
                    ..
                })
            ),
            "--for collapses to the For mode"
        );
        let from = ts(1_000);
        let to = ts(2_000);
        let span_mode = collapse(TrackCmd::Log {
            task: "t".into(),
            for_: None,
            from: Some(from),
            to: Some(to),
            kind: None,
        });
        let Some(TrackInvocation::Log {
            task: span_task,
            mode: LogMode::Span(span_from, span_to),
            ..
        }) = span_mode
        else {
            panic!("--from/--to collapse to the absolute span");
        };
        assert_eq!(span_task, "t");
        assert_eq!((span_from, span_to), (from, to));
        // The clap-unreachable vacuous group stays total for direct calls.
        assert!(
            collapse(TrackCmd::Log {
                task: "t".into(),
                for_: None,
                from: None,
                to: None,
                kind: None,
            })
            .is_none()
        );
    }

    // ---- resolve_time_entry -------------------------------------------------

    fn app_state_with(entries: &[taskboard_domain::TimeEntry]) -> AppState {
        AppState {
            tracking: tracking_state(entries),
            ..AppState::default()
        }
    }

    #[test]
    fn resolve_time_entry_hits_exact_uuid_then_unique_prefix() {
        // The u128 values are placed in the uuid's most-significant
        // hex digits so the first 8 chars of the textual form differ.
        let full = uuid::Uuid::from_u128(0xa1b2_c3d4_0000_0000_0000_0000_0000_0001);
        let other = uuid::Uuid::from_u128(0xfedc_ba09_0000_0000_0000_0000_0000_0002);
        let state = app_state_with(&[
            entry(
                0xa1b2_c3d4_0000_0000_0000_0000_0000_0001,
                900,
                "tea",
                1_000,
                None,
            ),
            entry(
                0xfedc_ba09_0000_0000_0000_0000_0000_0002,
                900,
                "toast",
                2_000,
                None,
            ),
        ]);
        let id = resolve_time_entry(&state, &full.to_string()).expect("exact uuid hit");
        assert_eq!(id.as_uuid(), full);
        let selector = full.to_string();
        let id = resolve_time_entry(&state, &selector[..8]).expect("unique 8-char prefix hit");
        assert_eq!(id.as_uuid(), full);
        // A <8-char non-uuid selector is a miss, not an ambiguity.
        let err = resolve_time_entry(&state, "aa").expect_err("too short is a miss");
        assert!(matches!(err, CommandError::UnknownTimeEntry { ref selector } if selector == "aa"));
        assert_eq!(err.error_kind(), "unknown-time-entry");
        let _ = other;
    }

    #[test]
    fn resolve_time_entry_names_both_candidates_on_a_prefix_collision() {
        // Minted v7 ids cannot be forced to collide hermetically —
        // hand-built twins sharing an 8-char prefix (the tracking.rs
        // test module's own Uuid::from_u128 pattern).
        let twin_a = uuid::Uuid::from_u128(0x1234_0000_0000_0001);
        let twin_b = uuid::Uuid::from_u128(0x1234_0000_0000_0002);
        let state = app_state_with(&[
            entry(0x1234_0000_0000_0001, 900, "a", 1_000, None),
            entry(0x1234_0000_0000_0002, 900, "b", 2_000, None),
        ]);
        let err = resolve_time_entry(&state, &twin_a.to_string()[..8]).expect_err("two hits");
        let CommandError::AmbiguousTimeEntry { candidates } = err else {
            panic!("the shared prefix is typed ambiguous");
        };
        assert_eq!(candidates.len(), 2);
        assert!(candidates.contains(&twin_a.to_string()));
        assert!(candidates.contains(&twin_b.to_string()));
        assert_eq!(
            resolve_time_entry(&state, &twin_a.to_string())
                .err()
                .map(|e| e.error_kind()),
            None,
            "the full uuid still hits exactly"
        );
    }

    #[test]
    fn resolve_time_entry_refuses_misses_typedly() {
        let state = app_state_with(&[entry(0xaaa1, 900, "tea", 1_000, None)]);
        let err = resolve_time_entry(&state, "ffffffff").expect_err("no hit");
        assert!(matches!(err, CommandError::UnknownTimeEntry { .. }));
        assert_eq!(err.error_kind(), "unknown-time-entry");
    }

    // ---- render goldens ------------------------------------------------------

    fn row(raw: u128, title: &str, start: i64, end: Option<i64>, duration: u64) -> ExportRow {
        let mut r = row_with_kind(
            raw,
            title,
            start,
            end,
            duration,
            taskboard_domain::tracking::TimeEntryKind::Work,
        );
        r.kind = taskboard_domain::tracking::TimeEntryKind::Work;
        r
    }

    fn row_with_kind(
        raw: u128,
        title: &str,
        start: i64,
        end: Option<i64>,
        duration: u64,
        kind: taskboard_domain::tracking::TimeEntryKind,
    ) -> ExportRow {
        let entry = entry(raw, 900, title, start, end);
        TrackEntryRow {
            duration_seconds: duration,
            kind,
            ..entry_row(&entry, ts(0))
        }
    }

    /// The golden fixtures are data, constructed once, asserted
    /// verbatim (fixed timestamps — boot-stamped rows are never
    /// byte-golded).
    #[test]
    fn render_csv_golden_keeps_header_order_and_the_open_empty_end_cell() {
        let rows = vec![
            row(
                0x0011,
                "tea, with \"quotes\"\nand a newline",
                1_000,
                Some(4_600),
                3_600,
            ),
            row(0x0012, "open work", 5_000, None, 300),
        ];
        let csv = render_csv(&rows);
        let expected = concat!(
            "entry_id,task_id,task_title,start,end,duration_seconds,kind\n",
            "00000000-0000-0000-0000-000000000011,00000000-0000-0000-0000-000000000384,",
            "\"tea, with \"\"quotes\"\"\nand a newline\",",
            "1970-01-01T00:16:40+00:00,1970-01-01T01:16:40+00:00,3600,work\n",
            "00000000-0000-0000-0000-000000000012,00000000-0000-0000-0000-000000000384,",
            "open work,1970-01-01T01:23:20+00:00,,300,work\n",
        );
        assert_eq!(csv, expected);
    }

    #[test]
    fn render_json_golden_is_a_single_line_array_with_null_end_for_open_rows() {
        let rows = vec![row(0x0012, "open work", 5_000, None, 300)];
        let json = render_json(&rows);
        assert_eq!(
            json,
            concat!(
                "[{\"entry_id\":\"00000000-0000-0000-0000-000000000012\",",
                "\"task_id\":\"00000000-0000-0000-0000-000000000384\",",
                "\"task_title\":\"open work\",",
                "\"start\":\"1970-01-01T01:23:20Z\",\"end\":null,\"duration_seconds\":300,",
                "\"kind\":\"work\"}]\n",
            )
        );
        assert_eq!(json.lines().count(), 1, "single line, newline-terminated");
        let empty = render_json(&[]);
        assert_eq!(empty, "[]\n", "zero rows export as an empty array");
        assert_eq!(
            render_csv(&[]),
            format!("{EXPORT_CSV_HEADER}\n"),
            "zero rows are header-only"
        );
    }

    // ---- list / status projections ------------------------------------------

    #[test]
    fn list_view_orders_canonically_and_filters_by_task_and_since() {
        let task_a = TaskId::from(uuid::Uuid::from_u128(900));
        // Two days before the epoch, the day before, and inside
        // 1970-01-01 — so the `--since` cut has a day boundary to bite.
        let early_a = entry(1, 900, "a early", -2 * 86_400, Some(-2 * 86_400 + 1_000));
        let late_a = entry(2, 900, "a late", 1_000, Some(2_000));
        let other_b = entry(3, 901, "b", -86_400, None);
        let state = tracking_state(&[late_a.clone(), early_a.clone(), other_b.clone()]);

        let view = list_view(&state, None, None, ts(9_999));
        assert_eq!(
            view.entries
                .iter()
                .map(|r| r.entry_id.as_str())
                .collect::<Vec<_>>(),
            vec![
                early_a.id.as_uuid().to_string(),
                other_b.id.as_uuid().to_string(),
                late_a.id.as_uuid().to_string(),
            ],
            "canonical (start, id) ascending, not insertion order"
        );

        let view = list_view(&state, Some(task_a), None, ts(9_999));
        assert_eq!(view.entries.len(), 2, "the other task's entries vanish");
        assert!(
            view.entries
                .iter()
                .all(|r| r.task_id == task_a.as_uuid().to_string())
        );

        // `--since` cuts by start: midnight UTC of 1970-01-01 keeps
        // only the in-day row, drops the two earlier days' entries
        // (the unfiltered open row of task b is dropped by the day cut
        // too).
        let view = list_view(
            &state,
            None,
            Some(NaiveDate::from_ymd_opt(1970, 1, 1).expect("date")),
            ts(9_999),
        );
        assert_eq!(view.entries.len(), 1);
        assert_eq!(view.entries[0].entry_id, late_a.id.as_uuid().to_string());
    }

    #[test]
    fn status_view_lists_open_newest_first_and_splits_spanning_entries_at_the_window() {
        // Non-midnight day start, explicit fixed offset — host-TZ
        // independent by design (the D-F6 contract).
        let day = DayCalendar {
            day_start_time: chrono::NaiveTime::from_hms_opt(5, 0, 0).expect("05:00"),
            offset: chrono::FixedOffset::east_opt(2 * 3_600).expect("+02:00"),
        };
        // The window containing `now`: 05:00 local at +02:00 opens at
        // 03:00Z — but `now` = 03:46:40Z on 1970-01-01 is *before* that
        // opening, so the window stepped back a day:
        // [1969-12-31T03:00Z, 1970-01-01T03:00Z) = [-75_600, 10_800).
        let now = ts(10_000);
        let inside = entry(1, 900, "inside", 4_000, Some(5_000)); // fully in-window: 1000s
        // Spans the window start (−75_600 = 1969-12-31T03:00Z): only
        // [−75_600, −75_300] counts → 300s.
        let spanning = entry(2, 900, "spanning", -79_200, Some(-75_300));
        let open = entry(3, 900, "open", 6_000, None); // accrues [6_000, 10_000) → 4000s
        let later_open = entry(5, 900, "later open", 7_000, None); // newest open
        let closed_outside = entry(4, 900, "before the window", -90_000, Some(-89_000)); // 0
        let state = tracking_state(&[spanning, closed_outside, open.clone(), later_open.clone()]);
        let mut state = state;
        state.entries.insert(inside.id, inside.clone());

        let view = status_view(&state, day, now);
        // Newest-first open set: the later open entry, then the earlier.
        assert_eq!(view.open.len(), 2, "all open entries are shown honestly");
        assert_eq!(view.open[0].entry_id, later_open.id.as_uuid().to_string());
        assert_eq!(view.open[1].entry_id, open.id.as_uuid().to_string());
        // The exact split-at-the-boundary sum: 1000 (inside) + 300
        // (the spanning entry's in-window segment) + 4000 + 3000 (the
        // two open entries, accrued to `now`); the out-of-window closed
        // row contributes nothing.
        assert_eq!(view.tracked_today_seconds, 1000 + 300 + 4_000 + 3_000);
    }

    #[test]
    fn status_view_tracked_today_excludes_respite_marked_entries() {
        // D-11 through the CLI view: a respite-marked entry inside the
        // window contributes zero to the total; the identical work row
        // contributes fully.
        let day = DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("UTC"),
        };
        let now = ts(10_000);
        let mut respite = entry(1, 900, "coffee", 4_000, Some(5_000));
        respite.kind = taskboard_domain::tracking::TimeEntryKind::Respite;
        let work = entry(2, 900, "sprint", 6_000, Some(7_000));
        let mut state = tracking_state(&[respite, work]);
        // keep inserted map identical (tracking_state inserts by id)
        let _ = &mut state;
        let view = status_view(&state, day, now);
        assert_eq!(view.tracked_today_seconds, 1_000, "work only");
    }
}
