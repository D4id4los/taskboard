// SPDX-License-Identifier: MIT OR Apache-2.0
//! The State Engine actor: a sequential command loop over pure
//! transition functions, publishing immutable [`AppState`] snapshots
//! through `ArcSwap` and repaint triggers through `broadcast` (ADR 0006).
//!
//! Per message the loop reads the injected clock once, then — for
//! mutating work — plans the actions (domain), applies the batch to the
//! repository, and *only then* interprets the same batch into memory.
//! Storage failure therefore needs no rollback: memory never advanced.
//!
//! The engine owns its command inbox, its signal broadcaster, and the
//! `Arc<ArcSwap<AppState>>`. Construction *takes* the external channel
//! halves (sync reports, system events, sync commands) — the app
//! bootstrap owns the channel graph and keeps the matching halves. The
//! one exception is the system-event emission seam: the engine holds it
//! only as a `broadcast::WeakSender`, so the external producers own that
//! channel's lifetime — when the last of them dies, the engine's final
//! input closes and the all-sources-closed exit becomes reachable.

use std::sync::Arc;

use tracing::instrument::Instrument as _;

use arc_swap::ArcSwap;
use chrono::NaiveDate;
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio::task::JoinHandle;

use taskboard_domain::{
    AppState, Clock, CommandOutcome, DeckFeatures, EngineSignal, IdGenerator, Notification,
    NotifierMessage, PersistedState, PersistenceAction, ReminderFiring, RepositoryError,
    SettingsSnapshot, SidecarHealth, StateCommand, StateRepository, SyncCommand, SyncCounters,
    SyncPhase, SyncStateReader, SyncStates, SyncStatus, SystemEvent, UserDataReport, ValidatorKey,
    apply_push_report_with_index, apply_sync_report_with_index, import_reflections,
    journal_push_marks, notifications_for, plan_day_rolls, plan_journaled_command,
};

use crate::config::DayRollConfig;
use crate::core::EngineCore;
use crate::error::{EngineStartupError, ExecuteError};
use crate::metrics::{EngineMetrics, EngineMetricsSnapshot};

/// Generous command buffer: UI dispatch is fire-and-forget `try_send`
/// (a panic in a sync UI callback is never correct), and a full buffer is
/// unreachable at human input rates.
const COMMAND_BUFFER: usize = 256;

const SIGNAL_BUFFER: usize = 64;

/// The engine inbox: channel-bearing envelopes owned by this crate, with
/// the domain payloads inside (payload/envelope split).
#[allow(clippy::large_enum_variant)]
// StateCommand just crossed the threshold (pause rule); boxing churns every send site for a local lint
#[derive(Debug)]
pub enum EngineEnvelope {
    /// Execute one [`StateCommand`]; the optional reply is the command
    /// receipt (CLI `execute`). `None` is the fire-and-forget UI path.
    Execute {
        /// The user intent.
        command: StateCommand,
        /// Request-response seam; a received reply implies the batch (if
        /// any) is durable.
        reply: Option<oneshot::Sender<Result<CommandOutcome, ExecuteError>>>,
    },
    /// Durability barrier: replies once every previously accepted command
    /// was applied, interpreted, and published (FIFO ordering makes the
    /// empty body correct — it settles reply-less `dispatch`es).
    Flush {
        /// Reply when the command queue is settled.
        reply: oneshot::Sender<()>,
    },
    /// The sync actor's read envelope (the domain's `SyncStateReader`
    /// port). Processed in the sequential loop, so a reply reflects the
    /// settled post-interpret state — same durability story as `Flush`.
    /// May carry the memory-only `Syncing` transient; consumers must not
    /// branch on `sync.phase`.
    ReadState {
        /// The full persisted shape (outbox, bindings, validators).
        reply: oneshot::Sender<Result<PersistedState, RepositoryError>>,
    },
    /// Registers a connector's command sender with the nudge registry:
    /// push, never replace (the engine is connector-count-agnostic; the
    /// app layer owns the at-most-one guard). The reply settles after the
    /// push — FIFO over the sequential loop makes the ack the proof that
    /// every later nudge fans out to this sender (the `Flush` durability
    /// story).
    AttachConnector {
        /// The connector's `SyncCommand` inbox sender.
        sync_out: mpsc::Sender<SyncCommand>,
        /// Ack; see [`AttachReceipt`].
        reply: oneshot::Sender<AttachReceipt>,
    },
}

/// The engine's answer to a connector attach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachReceipt {
    /// The sender is on the nudge registry.
    Attached,
    /// Declined: the engine is draining (post-`Shutdown`); the sender
    /// was not registered.
    Draining,
}

/// Typed attach-transport failures: the same event class
/// [`ExecuteError::EngineGone`] models for `execute`, kept separate
/// because attach is not a `StateCommand`.
#[derive(Debug, thiserror::Error)]
pub enum AttachError {
    /// The engine loop is stopped (or died before the ack).
    #[error("state engine unavailable")]
    EngineGone,
}

/// Cloneable handle to a running State Engine. Readers never need this
/// crate: the UI consumes [`EngineHandle::shared_state`] and
/// [`EngineHandle::subscribe`], both domain-typed.
#[derive(Debug, Clone)]
pub struct EngineHandle {
    commands: mpsc::Sender<EngineEnvelope>,
    signals: broadcast::Sender<EngineSignal>,
    state: Arc<ArcSwap<AppState>>,
    metrics: Arc<EngineMetrics>,
}

impl EngineHandle {
    /// Executes a command and awaits its receipt. The receipt implies
    /// durability (the loop replies only after `repo.apply` succeeded).
    ///
    /// # Errors
    ///
    /// [`ExecuteError::Rejected`] for semantic rejections,
    /// [`ExecuteError::Storage`] when the persistence batch failed (the
    /// published state is unchanged), [`ExecuteError::EngineGone`] when
    /// the engine loop is stopped.
    pub async fn execute(&self, command: StateCommand) -> Result<CommandOutcome, ExecuteError> {
        let (reply, rx) = oneshot::channel();
        self.commands
            .send(EngineEnvelope::Execute {
                command,
                reply: Some(reply),
            })
            .await
            .map_err(|_| ExecuteError::EngineGone)?;
        rx.await.map_err(|_| ExecuteError::EngineGone)?
    }

    /// Fire-and-forget dispatch for sync UI callbacks: never blocks, never
    /// panics. A full or closed inbox is logged and the command dropped —
    /// unreachable at human input rates.
    pub fn dispatch(&self, command: StateCommand) {
        let result = self.commands.try_send(EngineEnvelope::Execute {
            command,
            reply: None,
        });
        match result {
            Ok(()) => {}
            Err(tokio::sync::mpsc::error::TrySendError::Full(_)) => {
                tracing::error!("command dropped: engine inbox full");
            }
            Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
                tracing::error!("command dropped: engine stopped");
            }
        }
    }

    /// Durability barrier: resolves once every previously sent command
    /// (including reply-less `dispatch`es) was applied, interpreted, and
    /// published. The CLI exit path awaits this.
    pub async fn flush(&self) {
        let (reply, rx) = oneshot::channel();
        if self
            .commands
            .send(EngineEnvelope::Flush { reply })
            .await
            .is_err()
        {
            return; // engine gone; nothing left to wait for
        }
        let _ = rx.await;
    }

    /// Registers a connector's command sender with the engine's nudge
    /// registry (push, never replace). The receipt settles after the push
    /// (FIFO): once it arrives, every later nudge fans out to this sender.
    ///
    /// # Errors
    ///
    /// [`AttachError::EngineGone`] when the engine loop is stopped (or
    /// died before the ack).
    pub async fn attach_connector(
        &self,
        sync_out: mpsc::Sender<SyncCommand>,
    ) -> Result<AttachReceipt, AttachError> {
        let (reply, rx) = oneshot::channel();
        self.commands
            .send(EngineEnvelope::AttachConnector { sync_out, reply })
            .await
            .map_err(|_| AttachError::EngineGone)?;
        rx.await.map_err(|_| AttachError::EngineGone)
    }

    /// Subscribes to state-change signals (broadcast).
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<EngineSignal> {
        self.signals.subscribe()
    }

    /// A point-in-time read of the engine's activity counters
    /// (`EngineMetrics`) — handle-side atomics, never part of the
    /// published `AppState`.
    #[must_use]
    pub fn metrics(&self) -> EngineMetricsSnapshot {
        self.metrics.snapshot()
    }

    /// The UI-facing, lock-free read side.
    #[must_use]
    pub fn shared_state(&self) -> Arc<ArcSwap<AppState>> {
        Arc::clone(&self.state)
    }
}

/// The sync actor's read port over the engine envelope (ADR 0005: sync
/// reads the outbox/bindings/validators *via* the engine, never direct
/// SQL). A stopped engine surfaces as
/// [`RepositoryError::Unavailable`] — the port's transient error class,
/// mirroring `execute`'s `EngineGone` semantics.
impl SyncStateReader for EngineHandle {
    fn read_state(
        &self,
    ) -> taskboard_domain::BoxFuture<'_, Result<PersistedState, RepositoryError>> {
        Box::pin(async {
            let (reply, rx) = oneshot::channel();
            self.commands
                .send(EngineEnvelope::ReadState { reply })
                .await
                .map_err(|_| RepositoryError::Unavailable)?;
            rx.await.map_err(|_| RepositoryError::Unavailable)?
        })
    }

    /// The published snapshot's settings — lock-free, never an
    /// envelope: the value a stopped engine last published is still
    /// the honest answer (its file remains the boot authority).
    fn read_settings(&self) -> taskboard_domain::SettingsSnapshot {
        self.state.load().settings.clone()
    }
}

/// Spawns the State Engine onto the current runtime.
///
/// Boot hydrates from the repository and swaps the initial [`AppState`]
/// into the `ArcSwap` *before* the loop starts (the UI paints instantly
/// from cache; no boot signal — subscribers cannot have existed yet).
///
/// The engine holds the system-event seam only as a
/// [`broadcast::WeakSender`]: the caller's (and any other external
/// producer's) strong sender owns that channel's lifetime, and when the
/// last of them drops, the engine exits.
///
/// `settings` seeds the live settings snapshot (round-5 chunk 5): the
/// reminder scheduler's enabled/tick/defaults, the day-start time, and
/// every other editable knob are read from it per loop iteration and
/// replaced wholesale by `StateCommand::UpdateSettings`. The boot
/// snapshot is published with the hydrated state — the first
/// `AppState` a reader sees already carries it.
///
/// Spawns the State Engine **without** the files-substrate user-data
/// lane (the `spawn_state_engine_with_user_data` delegation): the lane
/// is created and its sender dropped immediately, so the engine's
/// user-data arm latches closed and stays inert — the exact shape every
/// harness and consumer without a files actor wants.
///
/// # Errors
///
/// [`EngineStartupError::Load`] when the boot hydration failed; the
/// engine is not started in that case.
#[allow(clippy::too_many_arguments)] // the injected seams ARE the constructor
pub async fn spawn_state_engine(
    repo: Arc<dyn StateRepository>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
    sync_out: mpsc::Sender<SyncCommand>,
    sync_reports: mpsc::Receiver<taskboard_domain::SyncReport>,
    system_out: broadcast::Sender<SystemEvent>,
    system: broadcast::Receiver<SystemEvent>,
    notifier: mpsc::Sender<NotifierMessage>,
    settings: SettingsSnapshot,
    day_roll: DayRollConfig,
    author: Option<taskboard_domain::ids::AuthorId>,
) -> Result<(EngineHandle, JoinHandle<()>), EngineStartupError> {
    let (user_data_tx, user_data) = mpsc::channel::<UserDataReport>(USER_DATA_REPORT_CAPACITY);
    drop(user_data_tx);
    spawn_state_engine_with_user_data(
        repo,
        ids,
        clock,
        sync_out,
        sync_reports,
        user_data,
        system_out,
        system,
        notifier,
        settings,
        day_roll,
        author,
    )
    .await
}

/// The user-data lane's capacity (DR-8 D-ES2): a files actor reports at
/// most once per poll cycle; four absorbed reports cannot fall behind a
/// human-observable cadence.
pub const USER_DATA_REPORT_CAPACITY: usize = 4;

/// Spawns the State Engine with the files-substrate user-data lane
/// (DR-8 D-ES2): a sibling `mpsc::Receiver<UserDataReport>` beside the
/// sync-report lane, same loop, same ingest seams, same publish
/// discipline. A closed lane is inert (the latch), never fatal.
///
/// # Errors
///
/// [`EngineStartupError::Load`] when the boot hydration failed; the
/// engine is not started in that case.
#[allow(clippy::too_many_arguments)] // the injected seams ARE the constructor
pub async fn spawn_state_engine_with_user_data(
    repo: Arc<dyn StateRepository>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
    sync_out: mpsc::Sender<SyncCommand>,
    sync_reports: mpsc::Receiver<taskboard_domain::SyncReport>,
    user_data: mpsc::Receiver<UserDataReport>,
    system_out: broadcast::Sender<SystemEvent>,
    system: broadcast::Receiver<SystemEvent>,
    notifier: mpsc::Sender<NotifierMessage>,
    settings: SettingsSnapshot,
    day_roll: DayRollConfig,
    author: Option<taskboard_domain::ids::AuthorId>,
) -> Result<(EngineHandle, JoinHandle<()>), EngineStartupError> {
    let persisted = repo.load().await.map_err(EngineStartupError::Load)?;
    // The degraded-boot hop (plan D-B2-6, #1039): the repository may
    // have quarantined undecodable journal rows during this load. The
    // engine takes the storage-published diagnostics once and
    // re-broadcasts the typed system event — one event per degraded
    // load, never per row; a healthy (or fake) repository publishes
    // nothing and the boot path is bit-for-bit unchanged (round law c).
    let diagnostics = repo
        .load_diagnostics()
        .and_then(taskboard_domain::persistence::LoadDiagnosticsSource::take_load_diagnostics)
        .filter(|diagnostics| !diagnostics.details.is_empty());
    if let Some(diagnostics) = diagnostics {
        tracing::warn!(
            dropped = diagnostics.dropped,
            head = ?diagnostics.head,
            details = ?diagnostics.details,
            "boot load degraded: command journal rows quarantined"
        );
        let _ = system_out.send(SystemEvent::JournalDegraded {
            details: diagnostics.details,
            dropped: diagnostics.dropped,
            // The raw-uuid payload shape: the D-J1 vocabulary ruling
            // keeps the undo substrate's `Journal*` spelling in its
            // homes, and `CorruptionDetail::row` already carries the
            // same raw shape.
            head: diagnostics.head.map(taskboard_domain::JournalId::as_uuid),
        });
    }
    // Log the counts straight off the hydrated data — never clone the
    // whole state just to print its sizes.
    tracing::info!(
        boards = persisted.boards.len(),
        stacks = persisted.stacks.len(),
        tasks = persisted.tasks.len(),
        labels = persisted.labels.len(),
        outbox = persisted.outbox.len(),
        "state engine hydrated"
    );
    // The #135 scale-watch diagnostics: the tombstone/DB-bloat inventory
    // rides the same hydrated data — no extra storage query, no
    // migration; the oldest-tombstone age comes from the injected clock,
    // never the wall clock.
    let tombstones = taskboard_domain::tombstone_stats(&persisted, clock.now());
    let _ = taskboard_domain::emit_tombstone_watch(
        &tombstones,
        taskboard_domain::TombstoneWatchThresholds::DEFAULT,
    );
    let mut core = EngineCore::from_persisted(persisted);
    core.set_settings(settings);

    let shared = Arc::new(ArcSwap::from_pointee(core.app()));
    let (commands, command_rx) = mpsc::channel(COMMAND_BUFFER);
    let (signals, _) = broadcast::channel(SIGNAL_BUFFER);
    let metrics = Arc::new(EngineMetrics::default());
    let handle = EngineHandle {
        commands,
        signals: signals.clone(),
        state: Arc::clone(&shared),
        metrics: Arc::clone(&metrics),
    };
    let join = tokio::spawn(run_loop(
        core,
        EngineParts {
            repo,
            ids,
            clock,
            sync_out,
            metrics,
            // Weak by design (#316): the engine must not pin its own
            // system channel open — external producers own its lifetime,
            // and their death is what makes the all-sources exit
            // reachable.
            system_out: system_out.downgrade(),
            notifier,
            day_roll,
            author,
        },
        shared,
        signals,
        command_rx,
        sync_reports,
        user_data,
        system,
    ));
    Ok((handle, join))
}

/// The loop's injected seams, grouped so no helper takes more than a
/// couple of arguments.
struct EngineParts {
    repo: Arc<dyn StateRepository>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
    sync_out: mpsc::Sender<SyncCommand>,
    metrics: Arc<EngineMetrics>,
    system_out: broadcast::WeakSender<SystemEvent>,
    notifier: mpsc::Sender<NotifierMessage>,
    day_roll: DayRollConfig,
    /// This device's author identity (F1): the planner's stamp source
    /// and the sidecar folds' local author leg. `None` = headless
    /// (tests, identity-less boot windows) — rows stamp authorless.
    author: Option<taskboard_domain::ids::AuthorId>,
}

#[allow(
        clippy::single_match_else, // select! arms read best as match arms
        clippy::too_many_lines, // one biased loop; the arms ARE the design
        clippy::too_many_arguments // the injected seams ARE the constructor
)]
async fn run_loop(
    mut core: EngineCore,
    parts: EngineParts,
    shared: Arc<ArcSwap<AppState>>,
    signals: broadcast::Sender<EngineSignal>,
    mut commands: mpsc::Receiver<EngineEnvelope>,
    mut sync_reports: mpsc::Receiver<taskboard_domain::SyncReport>,
    mut user_data: mpsc::Receiver<UserDataReport>,
    mut system: broadcast::Receiver<SystemEvent>,
) {
    let EngineParts {
        repo,
        ids,
        clock,
        sync_out,
        metrics,
        system_out,
        notifier,
        day_roll,
        author,
    } = parts;
    // Edge-trigger state for `StorageFailed`: the event fires on the
    // ok->fail transition (a dying disk fires once per failure epoch,
    // not once per command) and any successful persistence resets it.
    let mut storage_failing = false;
    // The nudge registry: one entry per registered connector. The boot
    // entry is the constructor's sender — under `standalone` its
    // receiver is dropped at boot, so the entry is dead by construction
    // and the first fan-out prunes it (nudges fail closed either way).
    let mut sync_outs = vec![sync_out];
    let mut commands_open = true;
    let mut reports_open = true;
    let mut user_data_open = true;
    let mut system_open = true;
    // Drain mode (ADR 0008): after `SystemEvent::Shutdown` the engine
    // declines new work but keeps ingesting sync reports until the
    // reports channel closes — the sync actor owns the sender, so its
    // exit is exactly when the last cycle's evidence has landed.
    let mut draining = false;
    // The connectors currently in an offline episode (the per-connector
    // `ConnectorLost`/`ConnectorRestored` edges, D-W7): while a
    // connector is lost, its boards' rows *hold* the `Offline` phase —
    // every backoff cycle's `Failed { Network }` verdict must not
    // overwrite the `ConnectorLost` stamp (k7; the journey's D5-18
    // per-board health read depends on the steady state).
    // The set's value is the episode-start stamp (#1613): the engine
    // clock's instant when `ConnectorLost` inserted the connector. A
    // `Completed` report reaps the entry only when the report's
    // `read_at` postdates the stamp — a cycle that read the engine
    // state *before* the outage is in-flight, and its success (an
    // mpsc-delivered report can land after the broadcast-borne
    // `ConnectorLost` was processed) is not evidence the outage ended.
    let mut lost_connectors: std::collections::HashMap<
        taskboard_domain::ConnectorId,
        chrono::DateTime<chrono::Utc>,
    > = std::collections::HashMap::new();
    // The reminder tick arm (design §5.2), deadline-driven (D2): the
    // wake is `min(next due instant, now + tick)` at the *live*
    // `settings.tick_secs` — the tick is the fallback sweep, never the
    // firing mechanism — recomputed after every wake, executed command,
    // and ingested sync report. The boot tick stays immediate
    // (`next_wake = now`): an undelivered reminder from before a reboot
    // fires on the first loop pass. With reminders disabled and the day
    // roll off the
    // select! precondition keeps the sleep future from ever being
    // constructed, so such an engine performs zero timer work (the
    // paused-time suites stay auto-advance-free); the precondition is
    // re-evaluated per loop iteration, so a live disable stops
    // constructing the sleep. The day-boundary roll shares the wake
    // (D-E8): either engine arming the timer is enough — the accepted
    // coupling is one clock read + date compare per wake on a
    // reminders-off kiosk.
    let mut next_wake = tokio::time::Instant::now();
    // The day roll's watermark (D-E9): engine-internal edge state like
    // `storage_failing`, never persisted as user state — a restart
    // re-scans once, which is the boot catch-up path and is idempotent
    // by the stale predicate's construction.
    let mut last_roll: Option<NaiveDate> = None;

    loop {
        if draining && !reports_open && !user_data_open {
            tracing::info!("state engine stopped: drain complete");
            return;
        }
        if !draining && !commands_open && !reports_open && !user_data_open && !system_open {
            break;
        }
        // Drain disarms the timer outright: timer wakes are not
        // ignored, they never happen. An undelivered reminder survives
        // to the next boot's first tick.
        let timer_armed = !draining && (day_roll.enabled || core.settings().reminders_enabled);
        tokio::select! {
            biased; // deterministic drain order: commands, reports, system

            maybe_command = commands.recv(), if commands_open => match maybe_command {
                Some(EngineEnvelope::Execute { command, reply }) => {
                    if draining {
                        // Declined, not executed: shutdown stopped new
                        // work. The reply mirrors a stopped engine.
                        tracing::debug!("command declined: engine draining");
                        if let Some(reply) = reply {
                            let _ = reply.send(Err(ExecuteError::EngineGone));
                        }
                        continue;
                    }
                    metrics.count_command();
                    execute_command(
                        &mut core,
                        &shared,
                        &signals,
                        Seams {
                            repo: &repo,
                            ids: ids.as_ref(),
                            clock: clock.as_ref(),
                            sync_outs: &mut sync_outs,
                            system_out: &system_out,
                            notifier: &notifier,
                            author,
                        },
                        &metrics,
                        day_roll.offset,
                        command,
                        reply,
                        &mut storage_failing,
                    )
                    .await;
                    // The re-arm, superset-shaped (round-5 chunk 6): every
                    // executed command can change a due, a rule, a
                    // receipt, an eligibility input, or the cadence (the
                    // exhaustive per-variant list lives in the chunk
                    // plan's re-arm table) — recomputing from
                    // post-command state after every command is pure,
                    // idempotent, and cannot miss a variant. The
                    // due-now-honoring flavor makes a mutation that
                    // created a past-due reminder fire on the timer's
                    // next poll, not the next tick.
                    if timer_armed {
                        next_wake = arm_next_wake(&core, clock.as_ref(), day_roll.offset, true);
                    }
                }
                Some(EngineEnvelope::Flush { reply }) => {
                    // FIFO: everything before this was applied, interpreted,
                    // and published. In drain mode the pre-drain prefix is
                    // already settled, so the immediate reply preserves the
                    // barrier semantics.
                    let _ = reply.send(());
                }
                Some(EngineEnvelope::ReadState { reply }) => {
                    let _ = reply.send(Ok(core.persisted_view()));
                }
                Some(EngineEnvelope::AttachConnector { sync_out, reply }) => {
                    if draining {
                        // Mirrors Execute's decline: no new work — and no
                        // new connectors — after Shutdown.
                        tracing::debug!("connector attach declined: engine draining");
                        let _ = reply.send(AttachReceipt::Draining);
                    } else {
                        sync_outs.push(sync_out);
                        let _ = reply.send(AttachReceipt::Attached);
                    }
                }
                None => commands_open = false,
            },

            maybe_report = sync_reports.recv(), if reports_open => match maybe_report {
                Some(report) => {
                    // (#1558) Positive-evidence reap: a `Completed`
                    // report proves the reporting connector's transport
                    // is up. An actor that died mid-outage and was
                    // re-attached never emits `ConnectorRestored` (the
                    // new instance's `was_offline` latch starts unset,
                    // so its first success is silent) — its first
                    // success is the only signal that the stale episode
                    // entry is over. Reap here, idempotent with the
                    // `ConnectorRestored` edge: during a genuine outage
                    // no `Completed` reports arrive, so a live episode
                    // is never dropped early. (#1613) Stamp-gated: only
                    // a report whose `read_at` postdates the episode
                    // stamp counts — a cycle that read the engine state
                    // before the outage was in-flight when
                    // `ConnectorLost` arrived, and its (later-landing)
                    // success is not evidence the outage ended.
                    if let taskboard_domain::SyncReport::Completed {
                        connector, read_at, ..
                    } = &report
                        && lost_connectors
                            .get(connector)
                            .is_some_and(|stamp| read_at > stamp)
                    {
                        lost_connectors.remove(connector);
                    }
                    let day = core.settings().day_calendar(day_roll.offset);
                    ingest_sync_report(
                        &mut core,
                        &shared,
                        &signals,
                        IngestSeams {
                            repo: &repo,
                            ids: ids.as_ref(),
                            clock: clock.as_ref(),
                            notifier: &notifier,
                        },
                        &metrics,
                        &system_out,
                        &lost_connectors,
                        report,
                        day,
                    )
                    .await;
                    // A merged report can change dues and the sidecar
                    // folds change rules and receipts: the same
                    // recompute as the command arm.
                    if timer_armed {
                        next_wake = arm_next_wake(&core, clock.as_ref(), day_roll.offset, true);
                    }
                }
                None => {
                    if draining {
                        // The sync actor exited after Shutdown: the drain
                        // is complete, checked at the top of the loop.
                        tracing::info!("sync report channel closed; drain complete");
                    } else {
                        // The sync actor died; the engine is a daemon and must
                        // not follow it.
                        tracing::warn!("sync report channel closed; continuing without sync");
                    }
                    reports_open = false;
                }
            },

            maybe_user = user_data.recv(), if user_data_open => match maybe_user {
                Some(report) => {
                    ingest_user_data_report(
                        &mut core,
                        &shared,
                        &repo,
                        clock.as_ref(),
                        &signals,
                        &metrics,
                        report,
                    )
                    .await;
                }
                None => {
                    // Same daemon rule as the sync lane: a closed lane
                    // is inert, never fatal.
                    tracing::debug!("user-data lane closed; continuing without it");
                    user_data_open = false;
                }
            },

            maybe_event = system.recv(), if system_open => match maybe_event {
                Ok(SystemEvent::Shutdown) => {
                    if draining {
                        // Already draining: idempotent (G6).
                        tracing::debug!("shutdown event ignored: engine already draining");
                    } else {
                        tracing::info!("state engine entering shutdown drain");
                        draining = true;
                    }
                }
                Ok(SystemEvent::NetworkLost) if !draining => {
                    go_offline(
                        &mut core,
                        &shared,
                        &signals,
                        &repo,
                        clock.as_ref(),
                        &metrics,
                        None,
                    )
                    .await;
                }
                Ok(SystemEvent::NetworkRestored) if !draining => {
                    // No phase change: the next report is the evidence; a
                    // self-declared "idle" would be a guess.
                    forward_sync_now(&mut sync_outs);
                }
                Ok(SystemEvent::ConnectorLost(c)) if !draining => {
                    // One connector's episode: only its boards flip.
                    // Idempotent per board, so the authority's global
                    // follow-up (N=1) is a no-op second pass. The
                    // episode's start stamp arms the #1613 reap gate.
                    lost_connectors.insert(c.clone(), clock.as_ref().now());
                    go_offline(
                        &mut core,
                        &shared,
                        &signals,
                        &repo,
                        clock.as_ref(),
                        &metrics,
                        Some(&c),
                    )
                    .await;
                }
                Ok(SystemEvent::ConnectorRestored(c)) if !draining => {
                    lost_connectors.remove(&c);
                    forward_sync_now(&mut sync_outs);
                }
                Ok(
                    SystemEvent::NetworkLost
                        | SystemEvent::NetworkRestored
                        | SystemEvent::ConnectorLost(_)
                        | SystemEvent::ConnectorRestored(_),
                ) => {
                    tracing::debug!("network event ignored: engine draining");
                }
                // The engine never acts on its own StorageFailed, and
                // it is `TaskResurrected`'s and `SettingsChanged`'s
                // producer too: all three are emit-upstream-only
                // verdicts (compiler-forced arm). The config watcher's
                // reload outcome rides the same posture (#909): the
                // value lives in the published settings, which the
                // engine just applied or kept — the report is not an
                // instruction.
                Ok(
                    SystemEvent::StorageFailed
                    | SystemEvent::TaskResurrected(_)
                    | SystemEvent::SettingsChanged
                    | SystemEvent::ConfigReload(_)
                    // The boot hop's own event (#1039): the engine is its
                    // producer — the boot broadcast happened before this
                    // loop started; a replayed or externally-sent copy is
                    // an emit-upstream-only verdict, never an instruction.
                    | SystemEvent::JournalDegraded { .. },
                ) => {}
                Err(broadcast::error::RecvError::Closed) => system_open = false,
                Err(broadcast::error::RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "system event backlog overflowed");
                }
            },

            () = tokio::time::sleep_until(next_wake), if timer_armed => {
                metrics.count_tick();
                // Each tick runs under its own flag: an engine with only
                // one of the two enabled performs only that engine's work.
                // Both flags and the calendar are live reads.
                let day = core.settings().day_calendar(day_roll.offset);
                if core.settings().reminders_enabled {
                    reminder_tick(
                        &mut core,
                        &shared,
                        &signals,
                        TickSeams {
                            repo: &repo,
                            clock: clock.as_ref(),
                            system_out: &system_out,
                            notifier: &notifier,
                        },
                        &metrics,
                        day,
                        &mut storage_failing,
                    )
                    .await;
                }
                if day_roll.enabled {
                    day_tick(
                        &mut core,
                        &shared,
                        &signals,
                        DaySeams {
                            repo: &repo,
                            ids: ids.as_ref(),
                            clock: clock.as_ref(),
                            system_out: &system_out,
                            author,
                        },
                        &metrics,
                        day,
                        &mut last_roll,
                        &mut storage_failing,
                    )
                    .await;
                }
                // The post-wake re-arm, clamped: the tick floor stands
                // (the fallback sweep's cadence and the anti-busy-loop
                // guarantee — a permanently-unresolvable deadline, e.g. a
                // delivery persist that keeps failing, degrades to this
                // cadence instead of a spin), and only a deadline
                // strictly ahead of `now` pulls it earlier. The re-arm
                // guard is the second line of defence (issue #2011): a
                // wake that does not advance past the instant this loop
                // just woke for degrades to the tick cadence.
                next_wake = resolve_rearm(
                    next_wake,
                    arm_next_wake(&core, clock.as_ref(), day_roll.offset, false),
                    tokio::time::Instant::now(),
                    core.settings().tick_secs.duration(),
                );
            }
        }
    }
    tracing::info!("state engine stopped: all inbox sources closed");
}

/// The repaint-signal seam. `publish` is generic over this so a test can
/// spy at the send point; production monomorphizes onto the broadcast
/// sender at zero cost.
trait SignalSink {
    fn signal_updated(&self);
}

impl SignalSink for broadcast::Sender<EngineSignal> {
    fn signal_updated(&self) {
        let _ = self.send(EngineSignal::StateUpdated);
    }
}

/// Publishes the core's projection and signals the repaint — swap first,
/// signal after, so a waking UI reads fresh state. The order is pinned by
/// `tests::publish_signals_only_after_the_swap_is_visible` (the spy sink
/// observes the shared snapshot *at the send point*: a send-before-store
/// reordering fails the test).
fn publish<S: SignalSink>(
    core: &EngineCore,
    shared: &ArcSwap<AppState>,
    sink: &S,
    metrics: &EngineMetrics,
) {
    shared.store(Arc::new(core.app()));
    metrics.count_signal();
    sink.signal_updated();
}

/// The deadline-driven wake computation (round-5 chunk 6, D2): the tick
/// floor pulled earlier to the next reminder due instant when one
/// exists. `honor_due_now` selects the flavor —
///
/// - `true` (boot, command re-arm, report re-arm): a deadline at or
///   before `now` maps to the current instant, so the timer's next poll
///   wakes immediately (the boot first tick; a mutation that created a
///   past-due reminder fires at once).
/// - `false` (the post-wake re-arm): only a deadline strictly ahead of
///   `now` is honored — the tick floor is the anti-busy-loop clamp, so
///   a permanently-unresolvable deadline (a delivery persist that keeps
///   failing) degrades to the tick cadence instead of spinning.
///
/// Disarmed engines (`reminders_enabled` false) ride the floor alone:
/// the deadline query serves the reminder families only, and the day
/// roll keeps the tick coupling it has always had.
///
/// The floor is load-bearing but not the last line of defence (issue
/// #2011): only the post-wake re-arm (`honor_due_now = false`) wraps
/// this function's result in [`resolve_rearm`], and the guard's rule
/// is precise — a re-arm whose wake did not advance the clock past the
/// instant just fired (a candidate at or before the instant the timer
/// just fired for) falls back to the tick cadence. So broken
/// arithmetic (the 2026-12-18 sweep's `+` → `-` mutants) can arm a
/// past wake at most once before the guard catches the spin; the
/// arithmetic itself stays pinned by `the_wake_never_lies_behind_now`.
fn arm_next_wake(
    core: &EngineCore,
    clock: &dyn Clock,
    boot_offset: chrono::FixedOffset,
    honor_due_now: bool,
) -> tokio::time::Instant {
    let floor = tokio::time::Instant::now() + core.settings().tick_secs.duration();
    if !core.settings().reminders_enabled {
        return floor;
    }
    let now = clock.now();
    let day = core.settings().day_calendar(boot_offset);
    let deadline = core.next_reminder_deadline(day, &core.settings().reminder_defaults(), now);
    let Some(deadline) = deadline.filter(|due| honor_due_now || *due > now) else {
        return floor;
    };
    let due_instant = match (deadline - now).to_std() {
        Ok(delta) => tokio::time::Instant::now() + delta,
        Err(_) => tokio::time::Instant::now(),
    };
    floor.min(due_instant)
}

/// The post-wake re-arm's progress guard (issue #2011, Decision 43):
/// the loop's second line of defence against a past timer wake.
/// `previous_wake` is the instant the timer just fired for,
/// `candidate` the freshly computed wake, `now` the tokio instant at
/// re-arm time, `tick` the live tick cadence.
///
/// A candidate **strictly later** than `previous_wake` progresses and
/// passes through unchanged — in correct code the post-wake re-arm
/// provably always does (`sleep_until(previous_wake)` completed, so
/// tokio time has reached it; the floor leg is `now + tick` with
/// `tick ≥ 1 s` by `TickSecs`'s mint; the deadline leg honors only a
/// `due > clock_now` delta). A candidate at or before `previous_wake`
/// is already reached — `sleep_until` of it is immediately Ready — so
/// re-arming it re-polls a Ready timer with nothing new awaited: the
/// busy-spin of the 2026-12-18 sweep's `arm_next_wake` `+` → `-`
/// mutants (report §3.1). The guard does not trust the candidate's
/// arithmetic (under those very mutants the floor itself is broken): it
/// falls back to the raw `now + tick`, warning once per engagement —
/// at most once per tick, since the fallback arms one full tick ahead.
///
/// The command and sync-report re-arms (`honor_due_now = true`) are
/// deliberately not wrapped: a due-now re-arm legitimately targets the
/// current instant and a mid-sleep command legitimately re-arms
/// earlier than the pending wake — and neither can start the spin,
/// because every timer fire flows through this guarded site.
fn resolve_rearm(
    previous_wake: tokio::time::Instant,
    candidate: tokio::time::Instant,
    now: tokio::time::Instant,
    tick: std::time::Duration,
) -> tokio::time::Instant {
    if candidate > previous_wake {
        candidate
    } else {
        tracing::warn!(
            ?previous_wake,
            ?candidate,
            "state engine wake re-arm did not advance past the fired instant; \
             falling back to the tick cadence"
        );
        now + tick
    }
}

/// The command path's injected seams.
struct Seams<'a> {
    repo: &'a Arc<dyn StateRepository>,
    ids: &'a dyn IdGenerator,
    clock: &'a dyn Clock,
    sync_outs: &'a mut Vec<mpsc::Sender<SyncCommand>>,
    system_out: &'a broadcast::WeakSender<SystemEvent>,
    notifier: &'a mpsc::Sender<NotifierMessage>,
    author: Option<taskboard_domain::ids::AuthorId>,
}

/// The sync nudge's engine half (the `RequestSync` special arm): mark
/// the bound boards' transient `Syncing` rows and forward the nudge to
/// the sync actors — no board-scoped commands exist yet (chunk 2):
/// both nudge sites derive the set engine-side, every bound board.
fn execute_request_sync(
    core: &mut EngineCore,
    shared: &Arc<ArcSwap<AppState>>,
    signals: &broadcast::Sender<EngineSignal>,
    metrics: &EngineMetrics,
    sync_outs: &mut Vec<mpsc::Sender<SyncCommand>>,
    reply: Option<oneshot::Sender<Result<CommandOutcome, ExecuteError>>>,
) {
    let forwarded = forward_sync_now(sync_outs);
    let outcome = if forwarded {
        if mark_bound_syncing(core) {
            publish(core, shared, signals, metrics);
        }
        CommandOutcome::SyncRequested
    } else {
        CommandOutcome::NoOp
    };
    if let Some(reply) = reply {
        let _ = reply.send(Ok(outcome));
    }
}

/// The live-settings apply (round-5 chunk 5, D-5.2): memory-only
/// like `last_updated` — no journal row, no outbox op, no sqlite
/// write (the file overlay is the store). The snapshot arrived
/// already minted; the newtypes make an invalid value
/// unrepresentable, which *is* the validation. Publish first so
/// every `ArcSwap` reader woken by `StateUpdated` sees the new
/// values; the system doorbell then wakes the actors that do
/// not read the engine-signal bus.
fn apply_settings_snapshot(
    core: &mut EngineCore,
    shared: &Arc<ArcSwap<AppState>>,
    signals: &broadcast::Sender<EngineSignal>,
    metrics: &EngineMetrics,
    system_out: &broadcast::WeakSender<SystemEvent>,
    settings: taskboard_domain::SettingsSnapshot,
) {
    core.set_settings(settings);
    publish(core, shared, signals, metrics);
    if let Some(system_out) = system_out.upgrade() {
        let _ = system_out.send(SystemEvent::SettingsChanged);
    }
}

/// The roaming publish arm (the #701 publish path, US-7): the ingest
/// arm's shape verbatim — fold the single row through the landed
/// per-key LWW on a clone, then persist-then-interpret the emitted
/// batch. Applied == 0 (the value equals the local row, or the clock
/// lost the LWW guard) is the silent no-op: no batch, no write, no
/// publish, no stamp. The command itself is never journaled and never
/// persisted — the batch carries the home's own `UpsertRoamingSetting`,
/// the same grammar every synced home writes through.
#[allow(clippy::too_many_arguments)] // the seams + receipt are the context
async fn execute_roaming_publish(
    core: &mut EngineCore,
    shared: &Arc<ArcSwap<AppState>>,
    repo: &Arc<dyn StateRepository>,
    clock: &dyn Clock,
    signals: &broadcast::Sender<EngineSignal>,
    metrics: &EngineMetrics,
    system_out: &broadcast::WeakSender<SystemEvent>,
    storage_failing: &mut bool,
    value: taskboard_domain::RoamingSettingValue,
    stamped: chrono::DateTime<chrono::Utc>,
    reply: Option<oneshot::Sender<Result<CommandOutcome, ExecuteError>>>,
) {
    let mut roaming = core.app().roaming.clone();
    let import = taskboard_domain::import_settings(
        &mut roaming,
        &[taskboard_domain::ImportedSetting {
            value,
            clock: stamped,
        }],
    );
    if import.applied == 0 {
        if let Some(reply) = reply {
            let _ = reply.send(Ok(CommandOutcome::NoOp));
        }
        return;
    }
    let persist_started = std::time::Instant::now();
    if let Err(err) = persist_batch(repo.as_ref(), &import.actions).await {
        // Memory never advanced (interpret runs only after a
        // successful apply) — the planner path's discard rule.
        tracing::error!(
            ?err,
            duration_ms = u64::try_from(persist_started.elapsed().as_millis()).unwrap_or(u64::MAX),
            "roaming publish batch lost; state unchanged"
        );
        note_storage_failure(storage_failing, system_out);
        if let Some(reply) = reply {
            let _ = reply.send(Err(ExecuteError::Storage(err)));
        }
        return;
    }
    core.interpret(&import.actions, clock.now());
    publish(core, shared, signals, metrics);
    if let Some(reply) = reply {
        let _ = reply.send(Ok(CommandOutcome::Applied));
    }
}

/// Applies one planned batch to the repository — the engine's
/// per-batch persist leg. The `engine_persist` span (with the
/// batch's `actions` count) and the caller's `duration_ms` events make
/// the persist-before-interpret leg readable from traces (#1533).
async fn persist_batch(
    repo: &dyn StateRepository,
    actions: &[PersistenceAction],
) -> Result<(), RepositoryError> {
    repo.apply(actions.to_vec())
        .instrument(tracing::debug_span!(
            "engine_persist",
            actions = actions.len()
        ))
        .await
}

#[allow(clippy::too_many_arguments)] // the seams + receipt + metrics are the context
async fn execute_command(
    core: &mut EngineCore,
    shared: &Arc<ArcSwap<AppState>>,
    signals: &broadcast::Sender<EngineSignal>,
    seams: Seams<'_>,
    metrics: &EngineMetrics,
    boot_offset: chrono::FixedOffset,
    command: StateCommand,
    reply: Option<oneshot::Sender<Result<CommandOutcome, ExecuteError>>>,
    storage_failing: &mut bool,
) {
    tracing::debug!("command received");
    let now = seams.clock.now();

    if let StateCommand::RequestSync = command {
        execute_request_sync(core, shared, signals, metrics, seams.sync_outs, reply);
        return;
    }

    if let StateCommand::UpdateSettings { settings } = command {
        apply_settings_snapshot(core, shared, signals, metrics, seams.system_out, *settings);
        if let Some(reply) = reply {
            let _ = reply.send(Ok(CommandOutcome::SettingsApplied));
        }
        return;
    }

    if let StateCommand::PublishRoamingSetting {
        value,
        clock: stamped,
    } = command
    {
        execute_roaming_publish(
            core,
            shared,
            seams.repo,
            seams.clock,
            signals,
            metrics,
            seams.system_out,
            storage_failing,
            value,
            stamped,
            reply,
        )
        .await;
        return;
    }

    execute_journaled(
        core,
        shared,
        signals,
        seams,
        metrics,
        boot_offset,
        command,
        reply,
        storage_failing,
        now,
    )
    .await;
}

/// The journaled pipeline's tail (everything past the engine's three
/// special arms): plan through the catalogue with the journal capture,
/// persist-then-interpret, publish once, withdraw. `now` rides in —
/// captured once at the command boundary.
#[allow(clippy::too_many_arguments)] // the seams + receipt are the context
async fn execute_journaled(
    core: &mut EngineCore,
    shared: &Arc<ArcSwap<AppState>>,
    signals: &broadcast::Sender<EngineSignal>,
    seams: Seams<'_>,
    metrics: &EngineMetrics,
    boot_offset: chrono::FixedOffset,
    command: StateCommand,
    reply: Option<oneshot::Sender<Result<CommandOutcome, ExecuteError>>>,
    storage_failing: &mut bool,
    now: chrono::DateTime<chrono::Utc>,
) {
    let Seams {
        repo,
        ids,
        clock: _clock,
        sync_outs,
        system_out,
        notifier,
        author,
    } = seams;
    // Live reads: the planner's implicit-reminder defaults and the day
    // calendar come from the current snapshot, never a spawn capture.
    let reminder_defaults = core.settings().reminder_defaults();
    let day = core.settings().day_calendar(boot_offset);
    let plan = match plan_journaled_command(
        &core.app(),
        core.outbox(),
        core.journal(),
        &command,
        ids,
        &reminder_defaults,
        day,
        now,
        author,
    ) {
        Ok(plan) => plan,
        Err(rejection) => {
            tracing::warn!(?rejection, "command rejected");
            metrics.count_rejection();
            if let Some(reply) = reply {
                let _ = reply.send(Err(ExecuteError::Rejected(rejection)));
            }
            return;
        }
    };

    if plan.actions.is_empty() {
        // Accepted no-op: nothing persisted, published, or signaled.
        if let Some(reply) = reply {
            let _ = reply.send(Ok(plan.outcome));
        }
        return;
    }

    // The per-batch persist leg's duration instrumentation (#1533):
    // the span + `duration_ms` field make the persist-before-interpret
    // leg readable from traces (the #1485 hypothesis check).
    let persist_started = std::time::Instant::now();
    if let Err(err) = persist_batch(repo.as_ref(), &plan.actions).await {
        // Memory never advanced (interpret runs only after a
        // successful apply) — no rollback needed.
        tracing::error!(
            ?err,
            duration_ms = u64::try_from(persist_started.elapsed().as_millis()).unwrap_or(u64::MAX),
            "persisted batch lost; state unchanged"
        );
        note_storage_failure(storage_failing, system_out);
        if let Some(reply) = reply {
            let _ = reply.send(Err(ExecuteError::Storage(err)));
        }
        return;
    }
    tracing::debug!(
        duration_ms = u64::try_from(persist_started.elapsed().as_millis()).unwrap_or(u64::MAX),
        actions = plan.actions.len(),
        "persist batch applied"
    );
    *storage_failing = false;
    let changed = core.interpret(&plan.actions, now);
    // Nudge iff the batch enqueued >= 1 op; a successful forward marks
    // the memory-only `Syncing` transient. One mutating message publishes
    // at most once: the entity change and the transient land in a single
    // swap + signal (the nudge is a channel send, safe before publish —
    // the report it triggers cannot be ingested until this message
    // finishes).
    let enqueued_ops = plan
        .actions
        .iter()
        .any(|action| matches!(action, PersistenceAction::EnqueueOp(_)));
    let marked_syncing = enqueued_ops && forward_sync_now(sync_outs) && mark_bound_syncing(core);
    if changed || marked_syncing {
        publish(core, shared, signals, metrics);
    }
    // The withdraw direction (design D-10): every landing dismissal — a
    // local `DismissReminder` or the Mark Done planner's rows — asks the
    // sinks to withdraw the OS toast. Derived from the applied batch, so
    // both write sites share one mechanism.
    send_withdrawals(notifier, withdrawals_for(&plan.actions)).await;
    if let Some(reply) = reply {
        let _ = reply.send(Ok(plan.outcome));
    }
}

/// Fire-and-forget nudge, fanned out to every registered connector.
/// Forwarded iff any send lands (`Ok`, or `Full` — a full inbox means a
/// cycle is already pending); `Closed` entries are pruned right here,
/// one mechanism covering both dead paths: a standalone boot's dropped
/// receiver and a detached actor's. A dead connector is a `debug!`
/// event — no connector exists in engine-only tests, and the sync actor
/// owns dedupe.
fn forward_sync_now(sync_outs: &mut Vec<mpsc::Sender<SyncCommand>>) -> bool {
    let mut forwarded = false;
    sync_outs.retain(|out| match out.try_send(SyncCommand::SyncNow) {
        Ok(()) => {
            tracing::debug!("sync nudge forwarded");
            forwarded = true;
            true
        }
        Err(tokio::sync::mpsc::error::TrySendError::Full(_)) => {
            tracing::debug!("sync nudge coalesced: channel full");
            forwarded = true;
            true
        }
        Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
            tracing::debug!("sync nudge dropped: no sync actor");
            false
        }
    });
    forwarded
}

/// The #131 scale-watch seam: times the [`RemoteIndex`] rebuild off the
/// engine's state, emits the structured watch verdict, and returns the
/// index for the pipeline call. The `std::time::Instant` lives here at
/// the actor boundary — the domain stays wall-clock-free (AGENTS §2).
fn build_observed_remote_index(
    app: &AppState,
    site: taskboard_domain::RemoteIndexSite,
) -> taskboard_domain::RemoteIndex {
    let started = std::time::Instant::now();
    let index = taskboard_domain::RemoteIndex::from_state(app);
    let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let sample = taskboard_domain::RemoteIndexRebuildSample::from_state_and_index(
        site, app, &index, elapsed_ms,
    );
    let _ = taskboard_domain::emit_remote_index_watch(
        &sample,
        taskboard_domain::RemoteIndexWatchThresholds::DEFAULT,
    );
    index
}

#[allow(clippy::too_many_lines)] // one report, three arms; the arms ARE the design
#[allow(clippy::too_many_arguments)] // the injected seams ARE the constructor
async fn ingest_sync_report(
    core: &mut EngineCore,
    shared: &Arc<ArcSwap<AppState>>,
    signals: &broadcast::Sender<EngineSignal>,
    seams: IngestSeams<'_>,
    metrics: &EngineMetrics,
    system_out: &broadcast::WeakSender<SystemEvent>,
    lost_connectors: &std::collections::HashMap<
        taskboard_domain::ConnectorId,
        chrono::DateTime<chrono::Utc>,
    >,
    report: taskboard_domain::SyncReport,
    day: taskboard_domain::days::DayCalendar,
) {
    let IngestSeams {
        repo,
        ids,
        clock,
        notifier,
    } = seams;
    tracing::debug!("sync report ingested");
    let now = clock.now();
    let (actions, deltas, _system_events) = match report {
        taskboard_domain::SyncReport::BoardMoved {
            connector,
            board,
            adoption,
        } => {
            let app = core.app();
            let tables = taskboard_domain::push::EntityTables {
                tasks: &app.tasks,
                stacks: &app.stacks,
                labels: &app.labels,
                boards: &app.boards,
            };
            let planned = taskboard_domain::board_move::plan_board_adoption(
                &tables,
                core.outbox(),
                board,
                &adoption,
                &connector,
            );
            let actions = planned.unwrap_or_else(|refusal| {
                tracing::warn!(?refusal, ?board, "moved board not adopted");
                Vec::new()
            });
            (
                actions,
                Vec::new(),
                Vec::<taskboard_domain::SystemEvent>::new(),
            )
        }
        taskboard_domain::SyncReport::Completed {
            connector,
            snapshot,
            validators,
            pushes,
            read_at,
            duration,
            app_data,
            features,
        } => {
            // D-BF4: the payload itself is the backend tag. The Deck leg
            // is the pipeline verbatim (regression-pinned); a
            // Files-tagged snapshot names a remote no binding of this
            // shape can hold — structurally "not mine", folded as
            // nothing (chunk 5 owns the files ingestion lane).
            match *snapshot {
                taskboard_domain::RemoteBoardSnapshot::Deck(snapshot)
                    if taskboard_domain::ownership::holder_of(
                        &core.app(),
                        &connector,
                        &snapshot.board.id,
                    )
                    .is_none()
                        && core.is_retired_deck(&taskboard_domain::RemoteBoardBinding {
                            connector: connector.clone(),
                            board: snapshot.board.id,
                        }) =>
                {
                    // A cycle that overlapped an unbind or a move:
                    // folding it would mint a duplicate board.
                    tracing::debug!(connector = %connector, "deck report for a retired binding dropped");
                    (
                        Vec::new(),
                        Vec::new(),
                        Vec::<taskboard_domain::SystemEvent>::new(),
                    )
                }
                taskboard_domain::RemoteBoardSnapshot::Deck(snapshot) => {
                    let app = core.app();
                    let ctx = build_observed_remote_index(
                        &app,
                        taskboard_domain::RemoteIndexSite::DeckSyncReport,
                    );
                    let (merged, mut batch, system_events) = apply_sync_report_with_index(
                        &app,
                        core.outbox(),
                        &snapshot,
                        &pushes,
                        read_at,
                        ids,
                        now,
                        &connector,
                        &app_data,
                        features,
                        day,
                        ctx,
                    );
                    // The pipeline's broadcast verdicts (R3's resurrect is the
                    // only producer today): upgrade-or-drop like the storage
                    // edge — a closed channel means no receiver can ever
                    // appear, and the skipped emission is unobservable.
                    for event in system_events {
                        if let Some(system_out) = system_out.upgrade() {
                            let _ = system_out.send(event);
                        }
                    }
                    append_status_if_changed(core, &mut batch, &merged.sync);
                    // The binding may have been adopted by this very batch, so the
                    // keys derive from the post-merge board — "its own binding" is
                    // the engine's after it ingests the report.
                    append_validators_if_changed(
                        core,
                        &mut batch,
                        &validators,
                        &merged,
                        snapshot.board.id,
                    );
                    // Counter delta: every remote entity the snapshot carried is a
                    // pull (the board itself included); the push outcomes are the
                    // board's landed ops.
                    let pulls =
                        1 + snapshot.stacks.len() + snapshot.tasks.len() + snapshot.labels.len();
                    let delta = SyncCounters {
                        cycles: 1,
                        pushes: pushes.len() as u64,
                        pulls: pulls as u64,
                        last_cycle: Some(duration),
                        ..SyncCounters::default()
                    };
                    let deltas = if let Some(board) =
                        resolve_board(&merged, &connector, snapshot.board.id)
                    {
                        vec![(board, delta)]
                    } else {
                        tracing::debug!(connector = %connector, "counter delta dropped: no board");
                        Vec::new()
                    };
                    (batch, deltas, Vec::<taskboard_domain::SystemEvent>::new())
                }
                taskboard_domain::RemoteBoardSnapshot::Files(snapshot) => {
                    // The files lane runs the SAME pipeline primitives
                    // (D-BF9's reuse-not-fork law): pair merges, push
                    // outcomes, section folds — no second merger exists.
                    // The files lane raises no system events: its
                    // deletions settle as ordinary field duels — there
                    // is no echo machinery to resurrect against.
                    let app = core.app();
                    let ctx = build_observed_remote_index(
                        &app,
                        taskboard_domain::RemoteIndexSite::FilesBoardSnapshot,
                    );
                    let (merged, mut batch) =
                        taskboard_domain::apply_files_board_snapshot_with_index(
                            &app,
                            core.outbox(),
                            &snapshot,
                            &pushes,
                            read_at,
                            ids,
                            now,
                            &connector,
                            ctx,
                        );
                    append_status_if_changed(core, &mut batch, &merged.sync);
                    // The files report carries no pull validators (its
                    // change detection is the chunk watermark, not an
                    // etag counter), so nothing binds here — the
                    // binding is the domain-UUID identity itself.
                    let pulls =
                        1 + snapshot.stacks.len() + snapshot.tasks.len() + snapshot.labels.len();
                    let delta = SyncCounters {
                        cycles: 1,
                        pushes: pushes.len() as u64,
                        pulls: pulls as u64,
                        last_cycle: Some(duration),
                        ..SyncCounters::default()
                    };
                    let deltas = if let Some(board) =
                        resolve_board(&merged, &connector, snapshot.board)
                    {
                        vec![(board, delta)]
                    } else {
                        tracing::debug!(connector = %connector, "counter delta dropped: no board");
                        Vec::new()
                    };
                    (batch, deltas, Vec::<taskboard_domain::SystemEvent>::new())
                }
            }
        }
        taskboard_domain::SyncReport::Failed {
            connector,
            kind,
            pushes,
            duration,
            ..
        } if pushes.is_empty() => {
            // No board identity exists anywhere in the report: every board
            // bound to the *reporting* connector carries the verdict with
            // its own row's last success (per-connector attribution — the
            // report names its connector). A board-less failure vanishes
            // from the map — the aggregate stays idle.
            let bound = core.app().bound_boards_of(&connector);
            // The outage is the operative fact while the episode lasts
            // (k7): a `Network` verdict from a lost connector leaves the
            // rows the `ConnectorLost` stamp wrote at `Offline`, instead
            // of flickering `Failed { Network }` over them every backoff
            // cycle. Non-network kinds (and any verdict from a
            // connected connector) keep the plain failure phase.
            let phase = if matches!(kind, taskboard_domain::SyncErrorKind::Network)
                && lost_connectors.contains_key(&connector)
            {
                SyncPhase::Offline
            } else {
                SyncPhase::Failed { last_error: kind }
            };
            let delta = SyncCounters {
                cycles: 1,
                failures: 1,
                last_cycle: Some(duration),
                ..SyncCounters::default()
            };
            let actions = bound
                .iter()
                .map(|board| {
                    let current = core.sync_status(*board);
                    PersistenceAction::UpsertSyncStatus(*board, sync_status_action(current, phase))
                })
                .collect::<Vec<PersistenceAction>>();
            // Connector-wide verdict: every bound board's counters carry it.
            let deltas = bound
                .into_iter()
                .map(|board| (board, delta.clone()))
                .collect();
            (actions, deltas, Vec::new())
        }
        // Evidence-then-verdict (phase 4 decision 3): the cycle's completed
        // pushes land even though the pull aborted — no snapshot merge, no
        // reconciliation, no cascade (that is `apply_push_report`'s job).
        taskboard_domain::SyncReport::Failed {
            connector,
            pushes,
            read_at,
            board,
            duration,
            features,
            ..
        } => {
            // The cycle's board: the report names it, and the per-board
            // sync bookkeeping attributes to it (plan
            // 2026-11-21-sync-report-attribution §2). The report's board
            // is in the remote id space; resolve it against the pre-cycle
            // state. Unresolvable (board-less or unbound) — no row: the
            // same vanish-from-the-map rule the counters lane applies.
            let cycle_board =
                board.and_then(|remote| resolve_board(&core.app(), &connector, remote));
            let app = core.app();
            let ctx =
                build_observed_remote_index(&app, taskboard_domain::RemoteIndexSite::PushReport);
            let (merged, mut batch) = apply_push_report_with_index(
                &app,
                core.outbox(),
                &pushes,
                read_at,
                ids,
                now,
                cycle_board,
                features,
                ctx,
            );
            append_status_if_changed(core, &mut batch, &merged.sync);
            // Board-scoped verdict: the report names its failing board.
            let delta = SyncCounters {
                cycles: 1,
                pushes: pushes.len() as u64,
                failures: 1,
                last_cycle: Some(duration),
                ..SyncCounters::default()
            };
            let deltas = if let Some(resolved) =
                board.and_then(|remote| resolve_board(&merged, &connector, remote))
            {
                vec![(resolved, delta)]
            } else {
                tracing::debug!(connector = %connector, "counter delta dropped: no board");
                Vec::new()
            };
            (batch, deltas, Vec::new())
        }
    };

    // The R-U9 post-pass (ADR 0019): every completed push flips its
    // owning journal entries' pushed flag in the same batch — the
    // applied batch and the interpreted batch stay identical, and the
    // flip is crash-consistent with the completion it annotates.
    let marks = journal_push_marks(core.journal(), &actions);
    let mut actions = actions;
    if !marks.is_empty() {
        actions.extend(marks);
    }

    if actions.is_empty() {
        // A no-change cycle (fast path, nothing merged): the counters
        // still ride the existing ingestion wake — a counted cycle
        // publishes, so the dashboard sees the motion.
        if record_deltas(core, deltas) {
            publish(core, shared, signals, metrics);
        }
        return;
    }

    if let Err(err) = repo.apply(actions.clone()).await {
        // Discard the report: state unchanged, the next cycle
        // re-delivers the same server truth. Nothing counted — the
        // same discard rule as the state itself.
        tracing::error!(?err, "sync batch lost; report discarded");
    } else {
        let changed = core.interpret(&actions, now);
        let counted = record_deltas(core, deltas);
        if changed || counted {
            publish(core, shared, signals, metrics);
        }
        // The withdraw direction for folded synced dismissals (design
        // D-10): the fold only emits newly-inserted rows, so a relayed
        // section never re-withdraws already-settled occurrences.
        send_withdrawals(notifier, withdrawals_for(&actions)).await;
    }
}

/// Ingests one files-substrate user-data report (DR-8 D-ES6): the pure
/// import fold over a clone of the reflection home, then — **iff** it
/// applied a row — the same persist-then-interpret batch path every
/// command uses, and a publish. A no-op report does nothing: no batch,
/// no write, no publish, no stamp. Never any board machinery: no
/// outbox op, no `LocalOp`, no undo journal entry (an import is not a
/// user command — it is not undoable and must not shadow the undo
/// vocabulary), no sync-status row.
async fn ingest_user_data_report(
    core: &mut EngineCore,
    shared: &Arc<ArcSwap<AppState>>,
    repo: &Arc<dyn StateRepository>,
    clock: &dyn Clock,
    signals: &broadcast::Sender<EngineSignal>,
    metrics: &EngineMetrics,
    report: UserDataReport,
) {
    tracing::debug!(
        journal = report.journal.len(),
        settings = report.settings.len(),
        proofs = report.proofs.len(),
        "user-data report ingested"
    );
    // D-BF3: the journal arm's shape verbatim, grown by the settings
    // and proofs sections — fold all three homes on clones first; a
    // report whose rows all fold to nothing is a full no-op (no batch,
    // no write, no publish, no stamp).
    let mut candidate = core.app().reflection.clone();
    let outcome = import_reflections(&mut candidate, &report.journal);
    let mut roaming = core.app().roaming.clone();
    let settings_import = taskboard_domain::import_settings(&mut roaming, &report.settings);
    let mut reminders = core.app().reminders.clone();
    let proofs_import = taskboard_domain::import_deliveries(&mut reminders, &report.proofs);
    let applied = outcome.applied + settings_import.applied + proofs_import.applied;
    if applied == 0 {
        return;
    }
    // The emitted batch replays to exactly the folded homes (the
    // domain's actions-mirror-state law), so persisting then
    // interpreting the batch lands the same state — memory ≡ disk by
    // the engine's single-advance rule (ADR 0006), never a second
    // write path.
    let mut actions = outcome.actions;
    actions.extend(settings_import.actions);
    actions.extend(proofs_import.actions);
    if let Err(err) = repo.apply(actions.clone()).await {
        // Discard the report: state unchanged; the next cycle's delta
        // re-delivers the same rows.
        tracing::error!(?err, "user-data batch lost; report discarded");
        return;
    }
    core.interpret(&actions, clock.now());
    publish(core, shared, signals, metrics);
}

/// The local board whose tagged binding matches `(connector, remote)` —
/// the same attribution rule `append_validators_if_changed` applies to
/// the report snapshot's board (the connector tag included: remote ids
/// are only unique per server).
fn resolve_board(
    app: &AppState,
    connector: &taskboard_domain::ConnectorId,
    remote: taskboard_domain::RemoteBoardId,
) -> Option<taskboard_domain::BoardId> {
    app.boards
        .values()
        .find(|b| {
            b.remote
                .as_ref()
                .is_some_and(|r| r.connector == *connector && r.board == remote)
        })
        .map(|b| b.id)
}

/// Records the report's per-board counter deltas (memory-only
/// observability, strictly after `interpret`, before `publish`); returns
/// whether anything was recorded. An unresolvable board drops its delta —
/// counters are observability, not accounting.
fn record_deltas(
    core: &mut EngineCore,
    deltas: impl IntoIterator<Item = (taskboard_domain::BoardId, SyncCounters)>,
) -> bool {
    let mut counted = false;
    for (board, delta) in deltas {
        core.record_report(board, &delta);
        counted = true;
    }
    counted
}

/// Appends one `UpsertSyncStatus` per board whose stable part (phase or
/// `last_success`) actually changed against the engine's stored rows; a
/// missing row compares as the default (so a first write lands, a
/// materialized default does not). `pending_ops` is derived, never stored.
fn append_status_if_changed(
    core: &EngineCore,
    batch: &mut Vec<PersistenceAction>,
    merged: &SyncStates,
) {
    for (board, status) in merged.iter() {
        let (current_phase, current_success) = core
            .sync_status(*board)
            .map_or((SyncPhase::Idle, None), |row| (row.phase, row.last_success));
        if status.phase != current_phase || status.last_success != current_success {
            batch.push(PersistenceAction::UpsertSyncStatus(*board, status.clone()));
        }
    }
}

/// Marks every bound board's row `Syncing` (memory-only transient);
/// returns whether any row changed.
fn mark_bound_syncing(core: &mut EngineCore) -> bool {
    let boards = core.app().bound_boards();
    boards.into_iter().any(|board| core.mark_syncing(board))
}

/// Appends one `UpsertValidators` per key derived from the report's
/// `BoardPullValidators`, keyed by the report snapshot's own board — the
/// local board whose binding names the snapshot's remote id (phase 4
/// decision 4 — the actor never reasons about storage keys; D-11: at ≥2
/// boards per connector the report's board, not a first-bound pick,
/// owns these keys). No-op when no bound board matches or nothing
/// differs from the stored values.
fn append_validators_if_changed(
    core: &EngineCore,
    batch: &mut Vec<PersistenceAction>,
    validators: &taskboard_domain::BoardPullValidators,
    merged: &AppState,
    snapshot_board: taskboard_domain::RemoteBoardId,
) {
    let Some(_board_row) = merged
        .boards
        .values()
        .find(|b| b.remote.as_ref().map(|r| r.board) == Some(snapshot_board))
    else {
        return;
    };
    let incoming = [
        (ValidatorKey::Boards, &validators.boards),
        (ValidatorKey::Stacks(snapshot_board), &validators.stacks),
        (
            ValidatorKey::ArchivedStacks(snapshot_board),
            &validators.archived_stacks,
        ),
    ];
    for (key, value) in incoming {
        // An empty bundle carries nothing reusable and would wrongly clear
        // a warm key after a header-less 200; keep the stored one instead.
        if *value == taskboard_domain::SyncValidators::default() {
            continue;
        }
        if core.validators().get(&key) != Some(value) {
            batch.push(PersistenceAction::UpsertValidators(key, value.clone()));
        }
    }
}

async fn go_offline(
    core: &mut EngineCore,
    shared: &Arc<ArcSwap<AppState>>,
    signals: &broadcast::Sender<EngineSignal>,
    repo: &Arc<dyn StateRepository>,
    clock: &dyn Clock,
    metrics: &EngineMetrics,
    scope: Option<&taskboard_domain::ConnectorId>,
) {
    // Per-board idempotence: one Offline write per bound board not
    // already offline; the batch is empty (a no-action no-op) iff every
    // bound board is already offline — or none is bound. `scope` narrows
    // the target set to the boards bound to one connector (the
    // per-connector episode edge, derived from the binding tags);
    // `None` is the global all-down write.
    let bound: Vec<taskboard_domain::BoardId> = match scope {
        Some(connector) => core.app().bound_boards_of(connector),
        None => core.app().bound_boards(),
    };
    let targets: Vec<taskboard_domain::BoardId> = bound
        .into_iter()
        .filter(|board| {
            !core
                .sync_status(*board)
                .is_some_and(|row| matches!(row.phase, SyncPhase::Offline))
        })
        .collect();
    if targets.is_empty() {
        return;
    }
    let now = clock.now();
    let episode_boards: Vec<taskboard_domain::BoardId> = targets.clone();
    let actions: Vec<PersistenceAction> = targets
        .into_iter()
        .map(|board| {
            let current = core.sync_status(board);
            PersistenceAction::UpsertSyncStatus(
                board,
                sync_status_action(current, SyncPhase::Offline),
            )
        })
        .collect();
    if let Err(err) = repo.apply(actions.clone()).await {
        tracing::error!(?err, "offline transition lost");
    } else {
        core.interpret(&actions, now);
        // One episode per written target board: the "not already
        // Offline" filter above made repeat events within one episode
        // a no-op, so the edge is counted exactly once. Something
        // always counted here (targets is non-empty), so the publish
        // is unconditional.
        for board in &episode_boards {
            core.record_offline_episode(*board);
        }
        publish(core, shared, signals, metrics);
    }
}

/// The verdict row a failed/offline transition persists for one bound
/// board: the phase flips; `last_success`, the sidecar health, and the
/// probed features carry over from the current row; the memory-only
/// fields (`counters`) stay at their defaults — `EngineCore::app`
/// overlays them from the live rows, and the storage codec never
/// persists them.
fn sync_status_action(current: Option<&SyncStatus>, phase: SyncPhase) -> SyncStatus {
    SyncStatus {
        phase,
        last_success: current.and_then(|row| row.last_success),
        sidecar: current.map_or(SidecarHealth::default(), |row| row.sidecar),
        features: current.map_or(DeckFeatures::default(), |row| row.features),
        ..SyncStatus::default()
    }
}

/// The shared `StorageFailed` edge trigger (one epoch semantics): the
/// event fires on the ok->fail transition only, and any successful
/// persistence resets the edge. Both write paths — commands and reminder
/// ticks — surface a dying disk as the same banner signal.
fn note_storage_failure(
    storage_failing: &mut bool,
    system_out: &broadcast::WeakSender<SystemEvent>,
) {
    if !*storage_failing {
        // Weak by design (#316): upgrade failure means every external
        // producer died and the channel is closed — no receiver can ever
        // appear (a WeakSender cannot subscribe), so the skipped
        // emission is unobservable, the same silent no-op as
        // send-to-zero-receivers.
        if let Some(system_out) = system_out.upgrade() {
            let _ = system_out.send(SystemEvent::StorageFailed);
        }
    }
    *storage_failing = true;
}

/// The report-ingest path's seams.
struct IngestSeams<'a> {
    repo: &'a Arc<dyn StateRepository>,
    ids: &'a dyn IdGenerator,
    clock: &'a dyn Clock,
    notifier: &'a mpsc::Sender<NotifierMessage>,
}

/// The day roll's seams.
struct DaySeams<'a> {
    repo: &'a Arc<dyn StateRepository>,
    ids: &'a dyn IdGenerator,
    clock: &'a dyn Clock,
    system_out: &'a broadcast::WeakSender<SystemEvent>,
    author: Option<taskboard_domain::ids::AuthorId>,
}

/// The reminder tick's seams.
struct TickSeams<'a> {
    repo: &'a Arc<dyn StateRepository>,
    clock: &'a dyn Clock,
    system_out: &'a broadcast::WeakSender<SystemEvent>,
    notifier: &'a mpsc::Sender<NotifierMessage>,
}

/// One reminder tick, shaped like [`ingest_sync_report`]: read the clock
/// once, evaluate the pure firings, persist the delivery markers, and
/// only then notify — the marker is the notification permit, so nothing
/// fires on a failed batch (durable-then-notify, design §6). A quiet
/// tick is a no-op: nothing persisted, published, or signaled.
#[allow(clippy::too_many_arguments)] // the injected seams ARE the constructor
async fn reminder_tick(
    core: &mut EngineCore,
    shared: &Arc<ArcSwap<AppState>>,
    signals: &broadcast::Sender<EngineSignal>,
    seams: TickSeams<'_>,
    metrics: &EngineMetrics,
    day: taskboard_domain::DayCalendar,
    storage_failing: &mut bool,
) {
    let TickSeams {
        repo,
        clock,
        system_out,
        notifier,
    } = seams;
    let now = clock.now();
    // The live defaults (round-5 chunk 5): read at the tick, never a
    // spawn capture.
    let defaults = core.settings().reminder_defaults();
    let firings = core.due_reminder_firings(day, &defaults, now);
    // Issue #201: the tick also emits the stale-delivery sweep —
    // delivery rows no reader consults whose occurrence has aged past
    // the horizon. The sweep rides the reminder tick (the same
    // subsystem owns the facts, the clock read, and the cadence); a
    // lost batch prunes nothing and re-sweeps next tick (the tick's
    // failure discipline — with state fixed the stale set only grows as
    // `now` advances).
    let stale = taskboard_domain::reminders::stale_deliveries(
        core.tasks(),
        core.tracking(),
        core.habits(),
        day,
        core.reminders(),
        &defaults,
        now,
        taskboard_domain::reminders::delivery_prune_age(),
    );
    if firings.is_empty() && stale.is_empty() {
        return;
    }
    let mut actions = stale_prune_batch(&stale);
    actions.extend(delivery_batch(&firings, now));
    if let Err(err) = repo.apply(actions.clone()).await {
        // Nothing fires: the delivery marker was never durably recorded,
        // and memory never advanced either.
        tracing::error!(?err, "reminder delivery batch lost; nothing fires");
        note_storage_failure(storage_failing, system_out);
        return;
    }
    *storage_failing = false;
    let payloads = notifications_for(&firings, core.tasks(), core.habits(), core.reminders());
    if core.interpret(&actions, now) {
        publish(core, shared, signals, metrics);
    }
    send_notifications(notifier, payloads).await;
}

/// One day-boundary tick (DR-6/2 D-E9), shaped like [`reminder_tick`]:
/// the injected clock is read once, the roll batch is computed purely,
/// and persistence precedes publish (durable-then-publish). The
/// watermark advances only after a successful apply — a failed batch is
/// retried on the next tick, and a quiet day (already rolled, or nothing
/// stale) is a full no-op: nothing computed, written, or published.
/// The watermark is engine bookkeeping, not user state.
#[allow(clippy::too_many_arguments)] // the seams + watermark + edge are the context
async fn day_tick(
    core: &mut EngineCore,
    shared: &Arc<ArcSwap<AppState>>,
    signals: &broadcast::Sender<EngineSignal>,
    seams: DaySeams<'_>,
    metrics: &EngineMetrics,
    day: taskboard_domain::DayCalendar,
    last_roll: &mut Option<NaiveDate>,
    storage_failing: &mut bool,
) {
    let DaySeams {
        repo,
        ids,
        clock,
        system_out,
        author,
    } = seams;
    let now = clock.now();
    // `day` is re-minted per tick from the live day-start time. The
    // watermark keeps its same-date guard: a day-start change that
    // moves "today" forward rolls at this tick; a backwards move that
    // re-enters the already-rolled date does NOT re-roll — intended
    // semantics (pinned by the engine suite), not debt.
    let today = day.today(now);
    if *last_roll == Some(today) {
        return; // the quiet fast path
    }
    let actions = plan_day_rolls(&core.app(), today, day, ids, now, author);
    if actions.is_empty() {
        // A quiet day: the watermark advance is the whole effect.
        *last_roll = Some(today);
        return;
    }
    if let Err(err) = repo.apply(actions.clone()).await {
        // Nothing rolled: memory never advanced and the watermark did
        // not move — the next tick retries the same rollover.
        tracing::error!(?err, "day-roll batch lost; nothing rolled");
        note_storage_failure(storage_failing, system_out);
        return;
    }
    *storage_failing = false;
    if core.interpret(&actions, now) {
        publish(core, shared, signals, metrics);
    }
    *last_roll = Some(today);
}

/// Maps the firings onto the batch that settles them: one
/// `RecordReminderDelivery` per firing, stamped at the tick's clock read.
fn delivery_batch(
    firings: &[ReminderFiring],
    now: chrono::DateTime<chrono::Utc>,
) -> Vec<PersistenceAction> {
    firings
        .iter()
        .map(|firing| {
            PersistenceAction::RecordReminderDelivery(taskboard_domain::ReminderDelivery {
                reminder: firing.reminder,
                occurrence: firing.occurrence,
                delivered_at: now,
            })
        })
        .collect()
}

/// The sweep's batch slice: `[]` on a quiet sweep, one prune action
/// naming the whole stale set otherwise (the batch prefix — the records
/// of a firing tick land after it, in the same transaction).
fn stale_prune_batch(
    stale: &std::collections::BTreeSet<taskboard_domain::ReminderDelivery>,
) -> Vec<PersistenceAction> {
    if stale.is_empty() {
        Vec::new()
    } else {
        vec![PersistenceAction::PruneReminderDeliveries(
            stale.iter().copied().collect(),
        )]
    }
}

/// Outbound delivery, after the markers are durable. `send`, not
/// `try_send`: a full channel backpressures the tick (at-most-once by
/// construction; drop-on-full would be a lost toast by choice). A closed
/// channel is a `debug!` no-op — headless configs are legal.
async fn send_notifications(notifier: &mpsc::Sender<NotifierMessage>, payloads: Vec<Notification>) {
    for payload in payloads {
        if notifier.send(NotifierMessage::Fire(payload)).await.is_err() {
            tracing::debug!("notification dropped: no notifier consumer");
        }
    }
}

/// The withdraw direction (design D-10): every `RecordReminderDismissal`
/// in an applied batch becomes one best-effort `Withdraw` to the sinks.
/// Covers all three dismissal write sites — the local `DismissReminder`
/// command, the Mark Done planner's rows, and a folded synced fact —
/// with one derivation, so the emission sites cannot drift.
fn withdrawals_for(actions: &[PersistenceAction]) -> Vec<NotifierMessage> {
    actions
        .iter()
        .filter_map(|action| match action {
            PersistenceAction::RecordReminderDismissal(dismissal) => {
                Some(NotifierMessage::Withdraw {
                    reminder: dismissal.reminder,
                    occurrence: dismissal.occurrence,
                })
            }
            _ => None,
        })
        .collect()
}

/// Best-effort by contract: a closed channel (headless config) or a
/// failed send is a `debug!` no-op — a withdrawal failure is never an
/// error surface.
async fn send_withdrawals(
    notifier: &mpsc::Sender<NotifierMessage>,
    withdrawals: Vec<NotifierMessage>,
) {
    for message in withdrawals {
        if notifier.send(message).await.is_err() {
            tracing::debug!("withdrawal dropped: no notifier consumer");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use taskboard_domain::test_support::CountingIds;

    /// Whole-second stamp helper (the domain roaming tests' `ts`
    /// shape): fixtures stamp fixed, distinct clocks — never the wall
    /// clock.
    fn ts(secs: i64) -> chrono::DateTime<chrono::Utc> {
        use chrono::TimeZone as _;
        chrono::Utc
            .timestamp_opt(secs, 0)
            .single()
            .expect("in-range stamp")
    }

    /// `us2_s1_stale_roaming_row_is_skipped_without_a_change_publish`
    /// (US-2/S1's escape, the ingest arm's silence law): an ingest
    /// row that loses the per-key LWW guard — an older clock than the
    /// local row — folds to nothing: no batch, no write, no
    /// publish-side change. The fresh-row contrast at the end proves
    /// the fixture observes real publishes (a green silence is only
    /// evidence when the same wiring is shown to fire).
    #[tokio::test]
    async fn us2_s1_stale_roaming_row_is_skipped_without_a_change_publish() {
        use taskboard_domain::test_support::{InMemoryRepository, ManualClock};
        use taskboard_domain::{DueSoonDays, RoamingSettingRow, RoamingSettingValue};

        let mut persisted = PersistedState::default();
        persisted.roaming.0.insert(
            "due_soon_days".to_owned(),
            RoamingSettingRow {
                value: RoamingSettingValue::DueSoonDays(DueSoonDays::new(7).unwrap()),
                clock: ts(2_000),
            },
        );
        let mut core = EngineCore::from_persisted(persisted.clone());
        let shared = Arc::new(ArcSwap::from_pointee(AppState::from(persisted.clone())));
        let (signals, mut signal_rx) = broadcast::channel::<EngineSignal>(4);
        let repo: Arc<dyn StateRepository> = Arc::new(InMemoryRepository::with_state(persisted));
        let clock = ManualClock::from_secs(9_000);
        let (_notifier, _notifier_rx) = mpsc::channel::<NotifierMessage>(4);
        let metrics = EngineMetrics::default();
        let (system_tx, _system_rx) = broadcast::channel::<SystemEvent>(4);
        let _system_out = system_tx.downgrade();

        // The stale row: an older clock than the local row's.
        let stale = taskboard_domain::ImportedSetting {
            value: RoamingSettingValue::DueSoonDays(DueSoonDays::new(3).unwrap()),
            clock: ts(1_000),
        };
        ingest_user_data_report(
            &mut core,
            &shared,
            &repo,
            &clock,
            &signals,
            &metrics,
            UserDataReport {
                journal: Vec::new(),
                settings: vec![stale],
                proofs: Vec::new(),
            },
        )
        .await;
        assert!(
            signal_rx.try_recv().is_err(),
            "a stale row publishes nothing"
        );
        assert_eq!(
            core.app().roaming.0["due_soon_days"].clock,
            ts(2_000),
            "the local row stands"
        );
        let stored = taskboard_domain::StateRepository::load(repo.as_ref())
            .await
            .expect("the fake loads");
        assert_eq!(
            stored.roaming.0["due_soon_days"].clock,
            ts(2_000),
            "nothing was written for the stale row"
        );

        // The contrast: a fresher row folds and publishes — the same
        // wiring, observably live.
        let fresh = taskboard_domain::ImportedSetting {
            value: RoamingSettingValue::DueSoonDays(DueSoonDays::new(9).unwrap()),
            clock: ts(3_000),
        };
        ingest_user_data_report(
            &mut core,
            &shared,
            &repo,
            &clock,
            &signals,
            &metrics,
            UserDataReport {
                journal: Vec::new(),
                settings: vec![fresh],
                proofs: Vec::new(),
            },
        )
        .await;
        assert_eq!(
            signal_rx.try_recv().expect("the fresh row publishes"),
            EngineSignal::StateUpdated,
            "the changed home publishes"
        );
        assert_eq!(
            core.app().roaming.0["due_soon_days"].value,
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(9).unwrap())
        );
    }

    /// A fabricated `PersistedState` carrying one marker board with a
    /// known title — the observable effect `publish` must swap in before
    /// it signals.
    fn marker_state(title: &str) -> PersistedState {
        let ids = CountingIds::new();
        let board = taskboard_domain::Board {
            id: ids.new_board_id(),
            remote: None,
            title: title.into(),
            color: taskboard_domain::Color::new("0000ff"),
            archived: false,
            deleted: false,
            clocks: taskboard_domain::BoardClocks {
                color: taskboard_domain::BoardClocks::epoch(),
                archived: taskboard_domain::BoardClocks::epoch(),
                deleted: taskboard_domain::BoardClocks::epoch(),
                title: taskboard_domain::BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        };
        let mut state = PersistedState::default();
        state.boards.insert(board.id, board);
        state
    }

    /// A spy sink that, at the exact point `publish` would send the
    /// repaint signal, reads the shared snapshot and records whether the
    /// fabricated effect is already visible. This is the only
    /// observation point that can distinguish the two orderings: a
    /// subscriber woken by a real broadcast would race the runtime's
    /// scheduling, but the spy runs inline — correct order ⇒ visible,
    /// send-before-store ⇒ the store has not happened yet ⇒ not visible.
    struct OrderSpy {
        shared: Arc<ArcSwap<AppState>>,
        marker_title: &'static str,
        marker_visible_at_send: std::sync::Mutex<bool>,
    }

    impl SignalSink for OrderSpy {
        fn signal_updated(&self) {
            let visible = self
                .shared
                .load()
                .boards
                .values()
                .any(|board| board.title == self.marker_title);
            *self.marker_visible_at_send.lock().expect("poisoned") = visible;
        }
    }

    /// #280 F9-07: the publish contract "swap first, signal after"
    /// is compiler-pinned here, not by doc comment. If the body of
    /// `publish` is reordered (send before store), the spy observes a
    /// snapshot without the marker and this test fails — deterministically,
    /// single-threaded, no clock.
    #[test]
    fn publish_signals_only_after_the_swap_is_visible() {
        let title = "publish-order-pin";
        let core = EngineCore::from_persisted(marker_state(title));
        let shared = Arc::new(ArcSwap::from_pointee(AppState::from(
            PersistedState::default(),
        )));
        let spy = OrderSpy {
            shared: Arc::clone(&shared),
            marker_title: "publish-order-pin",
            marker_visible_at_send: std::sync::Mutex::new(false),
        };
        let metrics = EngineMetrics::default();

        publish(&core, &shared, &spy, &metrics);

        assert!(
            *spy.marker_visible_at_send.lock().expect("poisoned"),
            "the repaint signal was sent before the swapped snapshot became visible"
        );
    }

    /// Direct unit test of [`ingest_sync_report`]'s `Failed { pushes: [] }`
    /// phase-selection rule (k7): a `Network` verdict from a *lost*
    /// connector holds `Offline`, while a connected connector's `Network`
    /// verdict and any non-network verdict (even from a lost connector)
    /// stamp `Failed { last_error }`.
    ///
    /// Running directly against `ingest_sync_report` in the lib unit-test
    /// binary pins both weekly-delta timeout mutants from run 46445588268
    /// (`replace ingest_sync_report with ()` and `replace && with ||`)
    /// with zero sleeps, zero polling, and an injected clock — before the
    /// integration suites' `eventually` loops run, so either mutation
    /// fails typed in milliseconds instead of hanging into a TIMEOUT.
    #[tokio::test]
    async fn ingest_failed_report_holds_offline_only_for_lost_connector_network_errors() {
        use std::collections::HashMap;
        use std::time::Duration;
        use taskboard_domain::test_support::{
            InMemoryRepository, ManualClock, test_binding, test_connector,
        };
        use taskboard_domain::{RemoteBoardId, SyncErrorKind, SyncReport};

        let connector = test_connector();
        let mut persisted = marker_state("bound");
        let board = persisted.boards.values_mut().next().expect("one board");
        board.remote = test_binding(RemoteBoardId::deck(42));
        let mut core = EngineCore::from_persisted(persisted.clone());
        let shared = Arc::new(ArcSwap::from_pointee(core.app()));
        let (signals, _rx) = broadcast::channel::<EngineSignal>(4);
        let repo: Arc<dyn StateRepository> = Arc::new(InMemoryRepository::with_state(persisted));
        let ids = CountingIds::new();
        let clock = ManualClock::from_secs(36_000);
        let (notifier, _notifier_rx) = mpsc::channel::<NotifierMessage>(4);
        let metrics = EngineMetrics::default();
        let (system_tx, _system_rx) = broadcast::channel::<SystemEvent>(4);
        let system_out = system_tx.downgrade();
        let day = taskboard_domain::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("UTC offset"),
        };
        let seams = || IngestSeams {
            repo: &repo,
            ids: &ids,
            clock: &clock,
            notifier: &notifier,
        };
        let failed = |kind| SyncReport::Failed {
            connector: connector.clone(),
            board: None,
            kind,
            pushes: Vec::new(),
            duration: Duration::ZERO,
            read_at: clock.now(),
            features: DeckFeatures::CONSERVATIVE,
        };
        let no_outage = HashMap::new();
        let lost = HashMap::from([(connector.clone(), clock.now())]);

        // (1) Connected + Network -> Failed { Network }
        //     (kills `replace ingest_sync_report with ()` and `&& -> ||`).
        // (2) Lost + Auth -> Failed { Auth } (also kills `&& -> ||`).
        // (3) Lost + Network -> Offline (pins the true branch of `&&`).
        for (kind, outage, expected, why) in [
            (
                SyncErrorKind::Network,
                &no_outage,
                SyncPhase::Failed {
                    last_error: SyncErrorKind::Network,
                },
                "a connected connector's Network failure stamps Failed { Network }",
            ),
            (
                SyncErrorKind::Auth,
                &lost,
                SyncPhase::Failed {
                    last_error: SyncErrorKind::Auth,
                },
                "a non-network failure from a lost connector still stamps Failed",
            ),
            (
                SyncErrorKind::Network,
                &lost,
                SyncPhase::Offline,
                "a Network failure from a lost connector holds Offline",
            ),
        ] {
            ingest_sync_report(
                &mut core,
                &shared,
                &signals,
                seams(),
                &metrics,
                &system_out,
                outage,
                failed(kind),
                day,
            )
            .await;
            assert_eq!(shared.load().sync.aggregate().phase, expected, "{why}");
        }
    }

    /// An apply-counting [`StateRepository`] over the in-memory fake —
    /// the persist-leg observation the publish-arm tests need (a
    /// silent no-op writes nothing; an applied row writes its batch).
    #[derive(Debug)]
    struct CountingRepository {
        inner: taskboard_domain::test_support::InMemoryRepository,
        applies: std::sync::atomic::AtomicU32,
    }

    impl CountingRepository {
        fn new(state: PersistedState) -> Self {
            Self {
                inner: taskboard_domain::test_support::InMemoryRepository::with_state(state),
                applies: std::sync::atomic::AtomicU32::new(0),
            }
        }

        fn applies(&self) -> u32 {
            self.applies.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    impl taskboard_domain::persistence::StateRepository for CountingRepository {
        fn load(
            &self,
        ) -> taskboard_domain::persistence::BoxFuture<
            '_,
            Result<PersistedState, taskboard_domain::persistence::RepositoryError>,
        > {
            self.inner.load()
        }

        fn apply(
            &self,
            actions: Vec<taskboard_domain::persistence::PersistenceAction>,
        ) -> taskboard_domain::persistence::BoxFuture<
            '_,
            Result<(), taskboard_domain::persistence::RepositoryError>,
        > {
            self.applies
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.inner.apply(actions)
        }
    }

    /// A fresh roaming key adopts (US-7's applied leg): the arm
    /// persists the batch first, interprets it into the home, publishes,
    /// and answers `Applied`. The 2026-12-18 sweep's two survivors live
    /// exactly here — the arm had NO state-layer test (no state test
    /// sends `PublishRoamingSetting`), so both the body-removal and the
    /// LWW-guard flip survived. Body removal never replies (the dropped
    /// oneshot errors the await); the `==` flip takes the no-op branch
    /// for an applied row and answers `NoOp` without a write.
    #[tokio::test]
    async fn publishing_a_fresh_roaming_key_applies_persists_and_answers_applied() {
        use taskboard_domain::test_support::ManualClock;
        use taskboard_domain::{DueSoonDays, RoamingSettingValue};

        let persisted = PersistedState::default();
        let mut core = EngineCore::from_persisted(persisted.clone());
        let shared = Arc::new(ArcSwap::from_pointee(AppState::from(persisted.clone())));
        let (signals, mut signal_rx) = broadcast::channel::<EngineSignal>(4);
        let repo = Arc::new(CountingRepository::new(persisted.clone()));
        let repo_dyn: Arc<dyn StateRepository> = repo.clone();
        let clock = ManualClock::from_secs(9_000);
        let metrics = EngineMetrics::default();
        let (system_tx, _system_rx) = broadcast::channel::<SystemEvent>(4);
        let system_out = system_tx.downgrade();
        let mut storage_failing = false;

        let (reply_tx, reply_rx) = oneshot::channel();
        execute_roaming_publish(
            &mut core,
            &shared,
            &repo_dyn,
            &clock,
            &signals,
            &metrics,
            &system_out,
            &mut storage_failing,
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(5).expect("in range")),
            ts(4_000),
            Some(reply_tx),
        )
        .await;
        assert!(
            matches!(
                reply_rx.await.expect("the arm replies"),
                Ok(CommandOutcome::Applied)
            ),
            "an applied row answers Applied"
        );
        assert_eq!(
            repo.applies(),
            1,
            "the applied row's batch reaches the repository"
        );
        assert_eq!(
            core.app().roaming.0["due_soon_days"].value,
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(5).expect("in range")),
            "the interpret lands the row in the home"
        );
        assert_eq!(
            signal_rx.try_recv().expect("the applied home publishes"),
            EngineSignal::StateUpdated
        );
        let stored = taskboard_domain::StateRepository::load(repo_dyn.as_ref())
            .await
            .expect("the fake loads");
        assert_eq!(
            stored.roaming.0["due_soon_days"].clock,
            ts(4_000),
            "the batch persists the row at its own clock"
        );
    }

    /// The publish arm's silent no-op (the arm doc's law): an identical
    /// republish — same value AND same clock — loses the fold's adopt
    /// gate (`applied == 0`) and answers `NoOp` with no batch, no
    /// write, no publish, no stamp. The `==` flip takes the OTHER side
    /// here: it persists the identical row and answers `Applied`.
    #[tokio::test]
    async fn republishing_an_identical_roaming_row_answers_noop_without_persisting() {
        use taskboard_domain::test_support::ManualClock;
        use taskboard_domain::{DueSoonDays, RoamingSettingRow, RoamingSettingValue};

        let mut persisted = PersistedState::default();
        persisted.roaming.0.insert(
            "due_soon_days".to_owned(),
            RoamingSettingRow {
                value: RoamingSettingValue::DueSoonDays(DueSoonDays::new(5).expect("in range")),
                clock: ts(4_000),
            },
        );
        let mut core = EngineCore::from_persisted(persisted.clone());
        let shared = Arc::new(ArcSwap::from_pointee(AppState::from(persisted.clone())));
        let (signals, mut signal_rx) = broadcast::channel::<EngineSignal>(4);
        let repo = Arc::new(CountingRepository::new(persisted.clone()));
        let repo_dyn: Arc<dyn StateRepository> = repo.clone();
        let clock = ManualClock::from_secs(9_000);
        let metrics = EngineMetrics::default();
        let (system_tx, _system_rx) = broadcast::channel::<SystemEvent>(4);
        let system_out = system_tx.downgrade();
        let mut storage_failing = false;

        let (reply_tx, reply_rx) = oneshot::channel();
        execute_roaming_publish(
            &mut core,
            &shared,
            &repo_dyn,
            &clock,
            &signals,
            &metrics,
            &system_out,
            &mut storage_failing,
            RoamingSettingValue::DueSoonDays(DueSoonDays::new(5).expect("in range")),
            ts(4_000),
            Some(reply_tx),
        )
        .await;
        assert!(
            matches!(
                reply_rx.await.expect("the arm replies"),
                Ok(CommandOutcome::NoOp)
            ),
            "an identical row is the idempotence skip"
        );
        assert_eq!(
            repo.applies(),
            0,
            "the no-op arm never reaches the repository"
        );
        assert!(
            signal_rx.try_recv().is_err(),
            "the no-op arm publishes nothing"
        );
    }

    /// The wake's floor law (the function doc's anti-busy-loop clamp,
    /// actor.rs `arm_next_wake`): the returned wake NEVER lies behind
    /// now — the tick floor is `now + tick`, and a deadline strictly
    /// ahead contributes `now + delta`. The 2026-12-18 sweep's two
    /// `+` → `-` timeouts (lines 888/899) put the wake in the past,
    /// where `sleep_until` fires immediately and the post-wake re-arm
    /// recomputes the same past instant — the loop spins without a
    /// yield point (the production hazard the chunk report carries;
    /// every timer-armed suite test starves, which is why the mutants
    /// read as TIMEOUTs). This pin catches the flip at the function's
    /// own layer, on a frozen clock, in milliseconds.
    #[tokio::test(start_paused = true)]
    async fn the_wake_never_lies_behind_now() {
        use taskboard_domain::test_support::ManualClock;
        use taskboard_domain::{ReminderOffset, TickSecs};

        let t0 = tokio::time::Instant::now();
        let day = taskboard_domain::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("UTC offset"),
        };
        let clock = ManualClock::from_secs(9_000);

        // Leg 1 — the floor alone (reminders off): the wake is exactly
        // one tick ahead of now, never behind.
        let mut core = EngineCore::from_persisted(PersistedState::default());
        core.set_settings(taskboard_domain::SettingsSnapshot {
            reminders_enabled: false,
            tick_secs: TickSecs::new(60).expect("nonzero"),
            ..taskboard_domain::SettingsSnapshot::default()
        });
        let wake = arm_next_wake(&core, &clock, day.offset, false);
        assert_eq!(
            wake,
            t0 + std::time::Duration::from_secs(60),
            "the floor leg: the wake is the tick floor ahead of now"
        );

        // Leg 2 — a deadline strictly ahead, honored on the post-wake
        // flavor: the wake is `now + delta` (5 s), the nearer of the
        // two, never behind.
        let due = ts(9_005);
        let mut persisted = PersistedState::default();
        let ids = CountingIds::new();
        let (task_id, stack_id) = (ids.new_task_id(), ids.new_stack_id());
        persisted.tasks.insert(
            task_id,
            taskboard_domain::Task {
                id: task_id,
                remote: None,
                title: "wake-pin".into(),
                description: String::new(),
                duedate: Some(due),
                scheduled: None,
                done: None,
                stack: stack_id,
                order: 1,
                label_memberships: std::collections::BTreeMap::new(),
                effort: None,
                importance: None,
                urgency: None,
                recur: None,
                kind: taskboard_domain::entities::TaskKind::Standard,
                archived: false,
                deleted: false,
                clocks: taskboard_domain::TaskClocks {
                    title: ts(8_000),
                    description: ts(8_000),
                    duedate: ts(8_000),
                    scheduled: ts(8_000),
                    done: ts(8_000),
                    position: ts(8_000),
                    effort: ts(8_000),
                    importance: ts(8_000),
                    urgency: ts(8_000),
                    recur: ts(8_000),
                    kind: ts(8_000),
                    archived: ts(8_000),
                    deleted: ts(8_000),
                },
                authors: taskboard_domain::entities::TaskAuthors::default(),
                remote_seen: None,
                remote_baseline: None,
            },
        );
        let mut core = EngineCore::from_persisted(persisted);
        core.set_settings(taskboard_domain::SettingsSnapshot {
            reminders_enabled: true,
            tick_secs: TickSecs::new(60).expect("nonzero"),
            reminder_before: ReminderOffset::at_due(),
            ..taskboard_domain::SettingsSnapshot::default()
        });
        let wake = arm_next_wake(&core, &clock, day.offset, false);
        assert_eq!(
            wake,
            t0 + std::time::Duration::from_secs(5),
            "the due leg: the wake is the deadline's delta ahead of now"
        );
    }

    /// The re-arm guard's fallback leg, behind shape (issue #2011,
    /// Decision 43): a candidate wake lying BEHIND the instant the
    /// timer just fired for (the sweep's `:899:50` `+` → `-` mutant's
    /// shape — `now + delta` decaying to `now - delta`) is already
    /// reached, so re-arming it would re-poll a Ready timer forever.
    /// The guard replaces it with the tick cadence computed from the
    /// raw re-arm instant, trusting none of the candidate's broken
    /// arithmetic.
    #[tokio::test(start_paused = true)]
    async fn a_rearm_behind_the_fired_wake_falls_back_to_the_tick_cadence() {
        let t0 = tokio::time::Instant::now();
        let tick = std::time::Duration::from_secs(60);
        let wake = resolve_rearm(t0, t0 - std::time::Duration::from_secs(5), t0, tick);
        assert_eq!(
            wake,
            t0 + tick,
            "a behind-the-fired-wake candidate falls back to now + tick"
        );
    }

    /// The re-arm guard's fallback leg, equality edge (issue #2011):
    /// a candidate exactly at the fired instant is no progress either —
    /// `sleep_until` of an already-reached instant is immediately
    /// Ready, the spin's first iteration. Same fallback.
    #[tokio::test(start_paused = true)]
    async fn a_rearm_repeating_the_fired_wake_falls_back_to_the_tick_cadence() {
        let t0 = tokio::time::Instant::now();
        let tick = std::time::Duration::from_secs(60);
        let wake = resolve_rearm(t0, t0, t0, tick);
        assert_eq!(
            wake,
            t0 + tick,
            "a candidate repeating the fired instant falls back to now + tick"
        );
    }

    /// The re-arm guard's pass-through leg (issue #2011): a candidate
    /// strictly ahead of the fired instant is progress — a legitimately
    /// earlier but future deadline is honored exactly, unclamped and
    /// undelayed. The guard never touches the normal path.
    #[tokio::test(start_paused = true)]
    async fn an_advancing_rearm_is_honored_unchanged() {
        let t0 = tokio::time::Instant::now();
        let tick = std::time::Duration::from_secs(60);
        let candidate = t0 + std::time::Duration::from_secs(5);
        let wake = resolve_rearm(t0, candidate, t0, tick);
        assert_eq!(
            wake, candidate,
            "an advancing candidate is honored exactly as computed"
        );
    }
}
