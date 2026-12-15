// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sync actor: one scheduled cycle — read (via the engine's
//! `SyncStateReader` port) → push (coalesced, dependency-ordered,
//! fetch-before-write) → pull (three conditional reads into a complete
//! `RemoteBoardSnapshot`) → report (evidence-then-verdict), with the
//! offline finite state machine around it (ADR 0007).
//!
//! The actor is stateless across restarts except the injected client: all
//! durable facts arrive via `read_state`; the in-memory pull cache is a
//! rebuildable optimization. Its board set is *derived*: every cycle the
//! actor syncs exactly the persisted bindings tagged with its own
//! connector id — a newly bound board is picked up by the next read with
//! no message at all (the `SetBoard` era is over). This actor reports
//! only *its own* connector's network episodes on the injected broadcast
//! (`SystemEvent::ConnectorLost`/`ConnectorRestored`, exactly once per
//! offline episode); counting those episodes into the global
//! `NetworkLost`/`NetworkRestored` is the app-layer authority's job
//! (`taskboard-app/src/authority.rs`) — no actor is the network
//! authority. `Shutdown` is the only event consumed from the broadcast.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{broadcast, mpsc};
use tokio::task::JoinHandle;

use taskboard_domain::{
    AppDataEvidence, AppDataUnreadable, BoardPullValidators, Clock, DeckBoardSnapshot,
    DeckFeatures, EntityTables, PushOutcome, PushResult, RemoteBoard, RemoteBoardId,
    RemoteBoardSnapshot, RemoteCardRef, RemoteLabel, RemoteStack, RemoteStackId, RemoteTask,
    SyncCommand, SyncErrorKind, SyncReport, SyncStateReader, SyncValidators, SystemEvent,
    ValidatorKey, flags_for, plan_pushes,
};

use crate::anchor;
use crate::client::{DeckClient, Fetch, Validators};
use crate::flush;
use crate::mapping;
use crate::mapping::classify_read;
use crate::migrate::{self, SiblingView};
use crate::model::StackFilter;
use crate::model::{Board, Label, Stack};
use crate::poll::poll_backoff;
use crate::push_exec::{BindingOverlay, GroupOutcome, PushExecutor};

/// The actor's boot-fixed seams. The cadence triple — poll interval,
/// initial backoff, backoff saturation — is **not** here since round-5
/// chunk 5: it is read per cycle through
/// [`SyncStateReader::read_settings`] (the engine's live settings
/// snapshot), so a settings edit applies without a respawn.
#[derive(Debug, Clone)]
pub struct SyncActorConfig {
    /// Wall-clock seam for every stamp the actor mints (`read_at`,
    /// dead-board tombstones, archive-mismatch corrections) — the same
    /// seam the engine runs on. Production injects `SystemClock`; the
    /// hermetic suites a fixed clock.
    pub clock: Arc<dyn Clock>,
    /// The injected day calendar (the D-F6 vocabulary, the same one the
    /// engine's day roll runs on): the habit-log wire retention's
    /// "today" is a device-local date, never a second timezone concept.
    pub day: taskboard_domain::DayCalendar,
    /// This device's author identity (F1's `by` stamp): minted state,
    /// injected at spawn alongside the clock — not configuration.
    /// `None` stamps authorless rows (an identity-less context).
    pub author: Option<taskboard_domain::ids::AuthorId>,
}

/// Spawns the sync actor onto the current runtime.
///
/// All channel halves are injected (the bootstrap owns the graph, mirroring
/// [`taskboard_domain::StateRepository`]-style seams): `commands` is the
/// engine's nudge inbox (`SyncNow`/`Detach`), `reports` carries cycle
/// reports to the engine, `system` is the broadcast this actor publishes
/// network events on (and subscribes to for `Shutdown`). `id` is the
/// config-minted connector name: the actor syncs every persisted binding
/// tagged with it, and nothing else.
///
/// # Examples
///
/// Wiring the actor over the Phase 5 channel graph (the bootstrap owns
/// every half; the engine handle implements [`taskboard_domain::
/// SyncStateReader`], and the actor publishes `NetworkLost`/`Restored`
/// next to the engine's own system feed):
///
/// ```no_run
/// use std::sync::Arc;
///
/// use taskboard_domain::{
///     PersistedState, RepositoryError, SyncCommand, SyncReport, SyncStateReader,
///     SystemClock, SystemEvent,
/// };
/// use taskboard_sync_nextcloud::{DeckClient, SyncActorConfig, spawn_sync_actor};
/// use tokio::sync::{broadcast, mpsc};
///
/// // In production: `taskboard_state::EngineHandle` implements the port.
/// #[derive(Debug)]
/// struct EngineView;
///
/// impl SyncStateReader for EngineView {
///     fn read_state(
///         &self,
///     ) -> taskboard_domain::BoxFuture<'_, Result<PersistedState, RepositoryError>> {
///         Box::pin(async { Ok(PersistedState::default()) })
///     }
///
///     fn read_settings(&self) -> taskboard_domain::SettingsSnapshot {
///         taskboard_domain::SettingsSnapshot::default()
///     }
/// }
///
/// # fn main() {
/// let client = DeckClient::new("https://cloud.example.com", "user", "app-password")
///     .expect("base URL must be valid");
/// let (nudges_tx, nudges_rx) = mpsc::channel::<SyncCommand>(16);
/// let (report_tx, report_rx) = mpsc::channel::<SyncReport>(16);
/// let (system_tx, _system_rx) = broadcast::channel::<SystemEvent>(16);
///
/// let cfg = SyncActorConfig {
///     clock: Arc::new(SystemClock),
///     day: taskboard_domain::days::DayCalendar {
///         day_start_time: chrono::NaiveTime::MIN,
///         offset: chrono::FixedOffset::east_opt(0).unwrap(),
///     },
///     author: None,
/// };
/// let actor = spawn_sync_actor(
///     taskboard_domain::ConnectorId::from("nextcloud"),
///     client,
///     Arc::new(EngineView),
///     nudges_rx,
///     report_tx,
///     system_tx,
///     cfg,
/// );
/// // The engine consumes `report_rx`, sends `SyncNow` over `nudges_tx`,
/// // and `actor` is aborted last at shutdown.
/// # let _ = (nudges_tx, report_rx, _system_rx, actor);
/// # }
#[allow(clippy::too_many_arguments)] // the injected seams ARE the constructor
#[must_use]
pub fn spawn_sync_actor(
    id: taskboard_domain::ConnectorId,
    client: DeckClient,
    state: Arc<dyn SyncStateReader>,
    commands: mpsc::Receiver<SyncCommand>,
    reports: mpsc::Sender<SyncReport>,
    system: broadcast::Sender<SystemEvent>,
    cfg: SyncActorConfig,
) -> JoinHandle<()> {
    tokio::spawn(run(id, client, state, commands, reports, system, cfg))
}

/// Local stamps of the bound cards (archived flag + `remote_seen`), the
/// detail refresh's comparison baseline keyed by remote ref.
type LocalCardStamps = std::collections::HashMap<
    (RemoteBoardId, taskboard_domain::RemoteCardId),
    (bool, Option<chrono::DateTime<chrono::Utc>>),
>;

/// In-memory cache of the last decoded listings, fill for `304`s. The
/// boards listing is shared across the connector's boards; the stack
/// listings key per remote board, so a rebind is a non-event — a newly
/// bound board has (or lacks) its own slot, and boards *in* the derived
/// set never lose their slot to set changes (no cache-clear-on-retarget;
/// slots for boards that left the set are pruned at cycle start). A cold
/// cache with warm validators forces one unconditional refetch — never a
/// partial snapshot (decision 9).
#[derive(Debug, Default)]
struct PullCache {
    boards: Option<Vec<Board>>,
    stacks_active: std::collections::BTreeMap<RemoteBoardId, Option<Vec<Stack>>>,
    stacks_archived: std::collections::BTreeMap<RemoteBoardId, Option<Vec<Stack>>>,
}

/// The loop's mutable state (ADR 0007 decision 12). No sticky target
/// exists: the board set derives from the persisted bindings every cycle.
struct LoopState {
    cache: PullCache,
    rerun_requested: bool,
    failure_streak: u32,
    offline: bool,
    /// The freshest advertised `Retry-After` delay; a floor on the
    /// autonomous poll backoff. Overwritten by every failure observation,
    /// ignored on success (the streak resets, so `poll_interval` wins).
    retry_after_floor: Duration,
    /// The connector's derived capability flags (D18): probed once per
    /// actor lifetime before the select loop, [`DeckFeatures::CONSERVATIVE`]
    /// on any probe failure. In-memory like everything else here; an
    /// actor respawn (reconnect / re-attach) re-probes.
    features: DeckFeatures,
    /// Per-board sidecar document cache: the attachment metadata pair of
    /// the last successful ingest plus the parsed document (in-memory
    /// only — D-S4 item 3; no new `ValidatorKey` kind: attachment
    /// content has no HTTP validators, so the persisted validator table
    /// is the wrong home). Retention mirrors the pull cache.
    documents: std::collections::BTreeMap<RemoteBoardId, CachedAppData>,
    /// The GC-eviction reservoir (#350, plan D11): per board, the
    /// card-keyed sidecar entries the board's own flush GC dropped —
    /// migration fuel for sibling boards whose snapshots list the card.
    /// Never uploaded, never folded; consumed when a migration carrying
    /// the keys lands; inert entries are bounded by moves+deletions per
    /// process lifetime.
    evicted: std::collections::BTreeMap<RemoteBoardId, taskboard_domain::AppDataSections>,
}

/// The skew margin for time-derived conclusions, at any time boundary
/// (issue #133's named tolerance, twinned into this crate; the files
/// crate carries its own twin; per the skew plan §4 the constant is
/// module-scope, twinned-per-crate — this is the Deck crate's twin).
/// A time-derived conclusion ("this cache entry is still inside its
/// window") is never trusted within this many seconds of its
/// boundary: the freshness guard reads the margin into its due point
/// so the skip never fires *late*. Consumed — not replaced — by
/// [`SIDECAR_REVALIDATE_SECS`]'s guard (issue #885).
/// Public so the wiremock harness's band test can anchor its age
/// advances to the named constant instead of a literal.
pub const SKEW_BAND_SECS: i64 = 2;

/// The sidecar cache's revalidation cadence (issue #885): a Deck
/// sidecar cache entry is trusted — answers from the cache on
/// unchanged Deck metadata — until its revalidation due point,
/// `fetched_at + SIDECAR_REVALIDATE_SECS`, pulled forward by
/// [`SKEW_BAND_SECS`]. Replaces the round-8 single-constant band
/// (issue #868), whose two-second window re-fetched the sidecar once
/// per scheduled cycle; at the default poll cadence the skip now
/// costs one attachment GET per board per ~300 s. A Deck-crate
/// cadence constant, not a twin of anything — the files crate has no
/// sidecar. Public so the wiremock harness's band test can anchor its
/// age advances to the named constant instead of a literal.
pub const SIDECAR_REVALIDATE_SECS: i64 = 300;

/// One board's last successful document ingest (D11). Only a
/// `Document`-class evidence inserts or refreshes an entry; every
/// failure form leaves the cache untouched — the next cycle re-GETs,
/// the honest retry.
#[derive(Debug, Clone)]
struct CachedAppData {
    last_modified: i64,
    filesize: i64,
    /// Unix seconds when the entry's content was last fetched or
    /// written by this actor, stamped from the injected clock at the
    /// insert site (issue #868's fetch-time seam: the equal-validator
    /// skip trusts the entry only while it is fresh — never
    /// indefinitely).
    fetched_at: i64,
    document: taskboard_domain::AppDataDocument,
}

#[allow(
    clippy::single_match_else, // select! arms read best as match arms
    clippy::too_many_lines // one biased loop; the arms ARE the design
)]
async fn run(
    id: taskboard_domain::ConnectorId,
    client: DeckClient,
    state: Arc<dyn SyncStateReader>,
    mut commands: mpsc::Receiver<SyncCommand>,
    reports: mpsc::Sender<SyncReport>,
    system: broadcast::Sender<SystemEvent>,
    cfg: SyncActorConfig,
) {
    tracing::info!(connector = %id, "sync actor started");
    let mut sys_rx = system.subscribe();
    let mut sys_open = true;
    let mut st = LoopState {
        cache: PullCache::default(),
        rerun_requested: false,
        failure_streak: 0,
        offline: false,
        retry_after_floor: Duration::ZERO,
        features: probe_features(&client).await,
        documents: std::collections::BTreeMap::new(),
        evicted: std::collections::BTreeMap::new(),
    };
    // First cycle fires immediately; an empty derived set is a silent
    // skip on poll ticks (no `NoBoard` report — decision 10).
    let mut deadline = tokio::time::Instant::now();

    loop {
        tokio::select! {
            biased;

            cmd = commands.recv() => match cmd {
                Some(SyncCommand::SyncNow) => {
                    cycle(&id, &client, &state, &reports, &system, &mut st, &cfg, true).await;
                    deadline = reschedule(&st, &state.read_settings());
                }
                Some(SyncCommand::Detach) => {
                    // Connector-only detach (WI-H): the credential dies
                    // with this task; the engine sees the reports sender
                    // drop and continues without sync.
                    tracing::info!("sync actor stopping: connector detached");
                    return;
                }
                None => {
                    tracing::info!("sync actor stopping: command inbox closed");
                    return;
                }
            },

            () = tokio::time::sleep_until(deadline) => {
                cycle(&id, &client, &state, &reports, &system, &mut st, &cfg, false).await;
                deadline = reschedule(&st, &state.read_settings());
            },

            event = sys_rx.recv(), if sys_open => match event {
                Ok(SystemEvent::Shutdown) => {
                    tracing::info!("sync actor stopping: shutdown event");
                    return;
                }
                Ok(SystemEvent::SettingsChanged) => {
                    // The min rule: a shortened cadence applies at once,
                    // a lengthened one never postpones an armed
                    // deadline. The candidate goes through `reschedule`
                    // so a failure streak keeps its backoff curve
                    // instead of collapsing to the poll interval.
                    deadline = deadline.min(reschedule(&st, &state.read_settings()));
                }
                Ok(
                    SystemEvent::StorageFailed
                        | SystemEvent::TaskResurrected(_)
                        | SystemEvent::ConfigReload(_)
                        // The boot-degraded verdict (#1039) is the
                        // engine's own broadcast: no sync concern.
                        | SystemEvent::JournalDegraded { .. }
                        | SystemEvent::NetworkLost
                        | SystemEvent::NetworkRestored
                        | SystemEvent::ConnectorLost(_)
                        | SystemEvent::ConnectorRestored(_),
                ) => {
                    // The engine's persistence signal is no sync concern;
                    // the whole network vocabulary belongs to the app-layer
                    // authority — this actor reports only its own
                    // connector's episodes and counts nothing, not even
                    // its own events.
                }
                Err(broadcast::error::RecvError::Closed) => {
                    tracing::warn!("system broadcast closed; continuing without shutdown watch");
                    sys_open = false;
                }
                Err(broadcast::error::RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "system event backlog overflowed");
                }
            },
        }

        // Nudge absorber (ADR 0006): whatever accumulated in the inbox
        // during the cycle collapses into one immediate rerun.
        while let Ok(cmd) = commands.try_recv() {
            match cmd {
                SyncCommand::SyncNow => st.rerun_requested = true,
                SyncCommand::Detach => {
                    // Queued while a cycle ran: still a detach — processed
                    // right after the cycle, never absorbed.
                    tracing::info!("sync actor stopping: connector detached");
                    return;
                }
            }
        }
        if st.rerun_requested {
            st.rerun_requested = false;
            deadline = tokio::time::Instant::now();
        }
    }
}

/// One capabilities probe per actor lifetime (D18): `Ok` + a Deck
/// version ⇒ the derived flags; `Ok` without a deck section, or any
/// typed error, ⇒ the conservative arm with one typed warning — the
/// degraded lane is *correct*, never a surfaced error. Awaited once at
/// actor start, before the select loop; an actor respawn re-probes.
async fn probe_features(client: &DeckClient) -> DeckFeatures {
    match client.capabilities().await {
        Ok(caps) => {
            if let Some(version) = caps.deck_version {
                let features = flags_for(&version);
                tracing::info!(?features, "deck capability flags derived");
                features
            } else {
                tracing::warn!(
                    "capabilities carry no deck section: deriving conservative feature flags"
                );
                DeckFeatures::CONSERVATIVE
            }
        }
        Err(err) => {
            tracing::warn!(
                ?err,
                "capabilities probe failed: deriving conservative feature flags"
            );
            DeckFeatures::CONSERVATIVE
        }
    }
}

/// The next wake-up: `poll_interval` after success, the failure backoff
/// after a failure streak — both from the per-cycle settings read.
fn reschedule(
    st: &LoopState,
    settings: &taskboard_domain::SettingsSnapshot,
) -> tokio::time::Instant {
    let delay = if st.failure_streak == 0 {
        settings.poll_interval_secs.duration()
    } else {
        poll_backoff(
            st.failure_streak,
            settings.backoff_initial_secs.duration(),
            settings.backoff_max_secs.duration(),
            st.retry_after_floor,
        )
    };
    tokio::time::Instant::now() + delay
}

/// The boards this connector's actor owns: persisted bindings tagged
/// with this actor's id, live and tombstoned alike (R9c: a deleting
/// board's finalizing push is a sync fact), in board-id order. Recomputed
/// from the persisted state every cycle — the derived set is the only
/// target source (D3-2's semantics live here now: a finalized tombstone's
/// cleared binding drops the board; a fresh actor derives from persisted
/// bindings; boards tagged with *another* connector are excluded).
fn owned_boards(
    id: &taskboard_domain::ConnectorId,
    boards: &std::collections::BTreeMap<taskboard_domain::BoardId, taskboard_domain::Board>,
) -> Vec<(
    taskboard_domain::BoardId,
    taskboard_domain::RemoteBoardBinding,
)> {
    boards
        .iter()
        .filter_map(|(board_id, board)| {
            let binding = board.remote.as_ref()?;
            (binding.connector == *id).then(|| (*board_id, binding.clone()))
        })
        .collect()
}

/// One cycle. `commanded` distinguishes nudges (which report `NoBoard` on
/// an empty derived set) from poll ticks (which silently skip). One read,
/// then a per-board loop: push (that board's ops only) → pull (its own
/// cache slots) → one report per board. A board's failure continues the
/// loop; a Network-classified failure ends the cycle early (the transport
/// is shared and down; `go_offline` stamps the unattempted boards' rows
/// anyway — D-12). Backoff stays actor-global.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
// the cycle IS the design; the seams ARE the constructor
// The cycle leg's duration instrumentation (#1533): the span covers the
// whole tick; the closing event carries `duration_ms` (below).
#[tracing::instrument(level = "debug", name = "deck_cycle", skip_all, fields(connector = %id))]
async fn cycle(
    id: &taskboard_domain::ConnectorId,
    client: &DeckClient,
    state: &Arc<dyn SyncStateReader>,
    reports: &mpsc::Sender<SyncReport>,
    system: &broadcast::Sender<SystemEvent>,
    st: &mut LoopState,
    cfg: &SyncActorConfig,
    commanded: bool,
) {
    // ---- read ----------------------------------------------------------
    // The read instant is stamped *before* the read issues: an op queued
    // between the stamp and the reply was not seen by this cycle's push, so
    // the merge must protect its fields from the pull's stamps (the
    // self-clobber guard on `SyncReport::Completed`). Conservative by
    // construction — over-protection only keeps a newer local intent.
    // Wall-clock note: every stamp flows through the injected `Clock` seam;
    // production runs engine and actor on one `SystemClock`.
    let read_at = cfg.clock.now();
    let started = std::time::Instant::now();
    let persisted = match state.read_state().await {
        Ok(persisted) => persisted,
        Err(err) => {
            // Engine mid-restart (or a corrupted store): back off, no
            // report — the engine re-nudges or the poll tick retries.
            tracing::error!(?err, "cycle aborted: engine state unreadable");
            st.failure_streak += 1;
            st.retry_after_floor = Duration::ZERO;
            return;
        }
    };

    // ---- derive --------------------------------------------------------
    let owned = owned_boards(id, &persisted.boards);
    let tables = EntityTables {
        tasks: &persisted.tasks,
        stacks: &persisted.stacks,
        labels: &persisted.labels,
        boards: &persisted.boards,
    };
    // The board-less outbox ops (owning entity rows wiped) are cycle-level
    // bookkeeping under the orphan law (plan
    // `.artifacts/plans/2026-11-24-sync-orphan-lanes-plan.md` §1): the
    // planner synthesizes a no-op completion for them, so they drain
    // every cycle — either riding the first owned board's planning pass
    // below, or (zero owned boards) through the standalone drain.
    let orphan_ops: Vec<taskboard_domain::PendingOp> = persisted
        .outbox
        .iter()
        .filter(|entry| entry.op.owning_board(&tables).is_none())
        .cloned()
        .collect();
    if owned.is_empty() {
        if commanded {
            tracing::debug!("cycle skipped: no board bound for this connector");
            send_report(
                reports,
                SyncReport::Failed {
                    connector: id.clone(),
                    kind: SyncErrorKind::NoBoard,
                    pushes: Vec::new(),
                    read_at: cfg.clock.now(),
                    board: None,
                    duration: started.elapsed(),
                    features: st.features,
                },
            )
            .await;
        }
        // #1256: the zero-board leg of the orphan law — no board lane
        // exists, so the orphans drain standalone instead of stranding
        // behind the early return.
        drain_standalone_orphans(
            id,
            client,
            reports,
            system,
            st,
            &orphan_ops,
            &persisted,
            started,
            read_at,
        )
        .await;
        return;
    }
    // Memory proportional to the live set: slots for remote ids that left
    // the derived set are pruned (D-10); boards in the set never lose
    // their slot to set changes.
    let live: std::collections::BTreeSet<RemoteBoardId> =
        owned.iter().map(|(_, binding)| binding.board).collect();
    st.cache
        .stacks_active
        .retain(|board, _| live.contains(board));
    st.cache
        .stacks_archived
        .retain(|board, _| live.contains(board));
    st.documents.retain(|board, _| live.contains(board));
    st.evicted.retain(|board, _| live.contains(board));

    // Bound cards' (archived, remote_seen), for the listing-lag detail
    // refresh (tier-2 verified: Deck's listings lag its cache, so an
    // archive/unarchive can carry a stale version stamp that LWW would
    // silently drop).
    let local_cards: LocalCardStamps = persisted
        .tasks
        .values()
        .filter_map(|t| {
            let r = t.remote.as_ref()?;
            Some(((r.board, r.card), (t.archived, t.remote_seen)))
        })
        .collect();

    let was_offline = st.offline;
    let mut any_completed = false;
    for (index, (board_id, binding)) in owned.iter().enumerate() {
        let target = binding.board;
        // D-BF4: the Deck connector addresses Deck-tagged payloads only.
        // A Files payload in a binding this connector owns is a routing
        // bug — the board is skipped loudly, and no Deck endpoint is ever
        // addressed with a foreign id.
        let Some(target_deck) = target.as_deck() else {
            tracing::warn!(board = %target, connector = %id, "board skipped: non-deck payload in a Deck connector's binding");
            continue;
        };
        tracing::info!(board = target_deck, connector = %id, "board sync started");
        let mut board_ops: Vec<taskboard_domain::PendingOp> = persisted
            .outbox
            .iter()
            .filter(|entry| entry.op.owning_board(&tables) == Some(*board_id))
            .cloned()
            .collect();
        if index == 0 {
            board_ops.extend(orphan_ops.iter().cloned());
        }

        // ---- push (before pull: the R3 hazard, ADR 0007) ---------------
        let mut pushes: Vec<PushOutcome> = Vec::new();
        let mut deferred_flush: Option<taskboard_domain::PushGroup> = None;
        if !board_ops.is_empty() {
            // The #131 scale-watch: the push overlay's rebuild is timed
            // here at the actor boundary (the domain stays wall-clock
            // free) and the sample rides the structured watch event.
            let index_started = std::time::Instant::now();
            let index = taskboard_domain::RemoteIndex::from_bindings(
                persisted
                    .tasks
                    .iter()
                    .filter_map(|(id, t)| Some((t.remote?, *id))),
                persisted
                    .stacks
                    .iter()
                    .filter_map(|(id, s)| Some((s.remote?, *id))),
                persisted
                    .labels
                    .iter()
                    .filter_map(|(id, l)| Some((l.remote?, *id))),
            );
            let index_elapsed_ms =
                u64::try_from(index_started.elapsed().as_millis()).unwrap_or(u64::MAX);
            let index_sample = taskboard_domain::RemoteIndexRebuildSample::from_persisted_and_index(
                taskboard_domain::RemoteIndexSite::DeckPushPlan,
                &persisted,
                &index,
                index_elapsed_ms,
            );
            let _ = taskboard_domain::emit_remote_index_watch(
                &index_sample,
                taskboard_domain::RemoteIndexWatchThresholds::DEFAULT,
            );
            // Board-scoped overlay: refs of *other* boards must never be
            // visible here — `card_of` stamps the cycle's board id, and an
            // unfiltered overlay would mis-tag foreign refs.
            let overlay = BindingOverlay::from_index(target, &index);
            let mut executor = PushExecutor::new(client, overlay, st.features);
            let ownership =
                taskboard_domain::ownership::BoardOwnershipMap::from_boards(&persisted.boards);
            // The #138 scale-watch: the drain's burst shape is measured
            // without touching the grouping or the execution order.
            let groups = plan_pushes(&board_ops, tables, &ownership);
            let burst = taskboard_domain::analyze_outbox_burst(&board_ops);
            let _ = taskboard_domain::emit_outbox_burst_watch(
                taskboard_domain::OutboxDrainSite::DeckBoardDrain,
                &burst,
                groups.len(),
                taskboard_domain::OutboxWatchThresholds::DEFAULT,
            );
            for group in groups {
                // The flush executes post-pull (D-S4 item 4's position
                // ruling): document groups are stashed, never executed
                // in the push phase.
                if matches!(group.target, taskboard_domain::PushTarget::Document(_)) {
                    deferred_flush = Some(group);
                    continue;
                }
                match executor.execute(&group, &board_ops, tables).await {
                    GroupOutcome::Outcomes(mut outcomes) => pushes.append(&mut outcomes),
                    GroupOutcome::Aborted { landed, floor } => {
                        // Transport failure: no pull — the snapshot would
                        // predate the unfinished pushes anyway. The landed
                        // outcomes travel as evidence; the aborting error's
                        // advertised hint floors the next cycle's schedule
                        // (a 429 mid-push must not be retried on the bare
                        // curve); the episode edge fires once and the
                        // cycle ends (D-12).
                        pushes.extend(landed);
                        fail_cycle(
                            id,
                            st,
                            reports,
                            system,
                            SyncErrorKind::Network,
                            floor,
                            Some(target),
                            started,
                            pushes,
                            read_at,
                        )
                        .await;
                        return;
                    }
                }
            }
        }

        // ---- pull -------------------------------------------------------
        let local_board = persisted
            .boards
            .get(board_id)
            .map(|b| (b.title.clone(), b.color.as_str().to_owned()));
        let pull = pull_snapshot(
            client,
            target,
            &persisted.validators,
            &mut st.cache,
            local_board,
            &local_cards,
            cfg.clock.as_ref(),
        )
        .await;
        let pulled = match pull {
            Ok(pulled) => pulled,
            Err(err) => {
                let kind = classify_read(&err);
                let network = matches!(kind, SyncErrorKind::Network);
                fail_cycle(
                    id,
                    st,
                    reports,
                    system,
                    kind,
                    err.advertised_floor(),
                    Some(target),
                    started,
                    pushes,
                    read_at,
                )
                .await;
                if network {
                    // Shared transport down: remaining boards unattempted,
                    // no reports for them (go_offline stamps their rows).
                    return;
                }
                continue;
            }
        };

        // ---- sidecar evidence (D10): discovery + download ---------------
        // The snapshot and pushes are unaffected evidence: no download or
        // decode row below may fail the cycle (D-S7's invariant).
        let snapshot = pulled.snapshot;
        let validators = pulled.validators;
        let (app_data, discovery, _detail_attachments) = match sidecar_evidence(
            client,
            target,
            &snapshot,
            pulled.detail_attachments,
            st,
            cfg.clock.as_ref(),
        )
        .await
        {
            Ok(read) => read,
            Err(err) => {
                let kind = classify_read(&err);
                let network = matches!(kind, SyncErrorKind::Network);
                fail_cycle(
                    id,
                    st,
                    reports,
                    system,
                    kind,
                    err.advertised_floor(),
                    Some(target),
                    started,
                    pushes,
                    read_at,
                )
                .await;
                if network {
                    return;
                }
                continue;
            }
        };

        // ---- cross-board migration fragment (#350, plan D1/D2) ---------
        // Computed once per destination cycle, between evidence and the
        // work gate: keyed on the snapshot's card set, never gated by
        // engine adoption. Evidence-class scoped (D5): the fragment runs
        // only where the flush may write (Document, Absent, ForeignBoard
        // — the same allow-list the attempt gate uses below); every
        // Unreadable form suppresses it, so the flush's unreadable fence
        // swallows the migration too. Sibling enumeration is pure
        // in-memory map iteration — infallible (D6).
        let snapshot_cards: std::collections::BTreeSet<String> = snapshot
            .tasks
            .iter()
            .filter_map(|task| task.id.card.as_deck().map(|num| num.to_string()))
            .collect();
        let migration: taskboard_domain::AppDataSections = {
            let empty = taskboard_domain::AppDataSections::default();
            let mut siblings: std::collections::BTreeMap<RemoteBoardId, SiblingView<'_>> =
                std::collections::BTreeMap::new();
            for (board, cached) in &st.documents {
                if *board != target {
                    siblings.insert(
                        *board,
                        SiblingView {
                            document: Some(&cached.document),
                            reservoir: &empty,
                        },
                    );
                }
            }
            for (board, reservoir) in &st.evicted {
                if *board != target {
                    siblings
                        .entry(*board)
                        .and_modify(|view| view.reservoir = reservoir)
                        .or_insert_with(|| SiblingView {
                            document: None,
                            reservoir,
                        });
                }
            }
            match &app_data {
                AppDataEvidence::Document(document) => {
                    migrate::migrate_fragment(&document.sections, &snapshot_cards, &siblings)
                }
                AppDataEvidence::Absent
                | AppDataEvidence::Unreadable(AppDataUnreadable::ForeignBoard) => {
                    migrate::migrate_fragment(&empty, &snapshot_cards, &siblings)
                }
                AppDataEvidence::Unreadable(_) => taskboard_domain::AppDataSections::default(),
            }
        };

        // ---- flush (between pull and report, D-S4 item 4) ---------------
        // The ceremony's write arms wake exactly when the flush has work
        // (lazy, D-S1; zero sidecar cost otherwise, D-S8).
        let has_work = flush::has_flush_work(
            deferred_flush.as_ref(),
            &migration,
            &app_data,
            tables,
            &persisted.reminders.rules,
            &persisted.tracking.entries,
            &persisted.habits,
            &persisted.reminders.break_rules,
            cfg.day.today(read_at),
            read_at,
            *board_id,
            st.features.card_startdate,
        );
        if has_work {
            let action = anchor::anchor_action(&discovery, true);
            let read_evidence = &app_data;
            // The flush's read-succeeded allow-list (default-deny): a
            // future unreadable form lands in `attempt = false` by
            // construction — the write side may never act on evidence
            // it could not read (D-S7's fence).
            let attempt = matches!(
                read_evidence,
                AppDataEvidence::Document(_)
                    | AppDataEvidence::Absent
                    | AppDataEvidence::Unreadable(AppDataUnreadable::ForeignBoard)
            );
            if attempt {
                let verdict = flush::run_flush(flush::FlushCtx {
                    client,
                    target,
                    features: st.features,
                    read_at,
                    snapshot: &snapshot,
                    evidence: read_evidence,
                    action: &action,
                    group: deferred_flush.as_ref(),
                    outbox: &board_ops,
                    tasks: &persisted.tasks,
                    stacks: &persisted.stacks,
                    rules: &persisted.reminders.rules,
                    dismissals: &persisted.reminders.dismissals,
                    entries: &persisted.tracking.entries,
                    habits: &persisted.habits,
                    break_rules: &persisted.reminders.break_rules,
                    board: *board_id,
                    today: cfg.day.today(read_at),
                    migration: &migration,
                    author: cfg.author,
                })
                .await;
                match verdict {
                    flush::FlushVerdict::Idle => {
                        // Ops stay queued; the cycle still reports Completed.
                    }
                    flush::FlushVerdict::Applied {
                        outcomes,
                        stamp,
                        document,
                        evicted,
                    } => {
                        pushes.extend(outcomes);
                        // The cache refresh: the next cycle must not
                        // re-GET our own write (D-S4 item 4). The
                        // freshness stamp rides the injected clock
                        // like every stamp the actor mints; past the
                        // #868 band the entry re-fetches like any
                        // other — never trusted indefinitely.
                        st.documents.insert(
                            target,
                            CachedAppData {
                                last_modified: stamp.last_modified,
                                filesize: stamp.filesize,
                                fetched_at: cfg.clock.now().timestamp(),
                                document: *document,
                            },
                        );
                        feed_reservoir(st, target, evicted);
                        consume_reservoirs(st, &migration);
                    }
                    flush::FlushVerdict::AppliedUncached { outcomes, evicted } => {
                        pushes.extend(outcomes);
                        feed_reservoir(st, target, evicted);
                        consume_reservoirs(st, &migration);
                    }
                    flush::FlushVerdict::DeadLettered { primary } => {
                        pushes.push(PushOutcome {
                            op: primary,
                            result: PushResult::Rejected {
                                kind: SyncErrorKind::BadRequest,
                            },
                        });
                    }
                }
            }
        }

        // ---- report (one per board) -------------------------------------
        any_completed = true;
        let sent = send_report(
            reports,
            SyncReport::Completed {
                connector: id.clone(),
                snapshot: Box::new(RemoteBoardSnapshot::Deck(snapshot)),
                validators,
                pushes,
                read_at,
                duration: started.elapsed(),
                app_data,
                features: st.features,
            },
        )
        .await;
        if !sent {
            tracing::warn!("report dropped: engine report channel closed");
        }
        tracing::info!(board = target_deck, "board sync completed");
    }

    if any_completed {
        // Cycle-level success bookkeeping: the backoff resets only when at
        // least one board completed; the restore edge fires once, after
        // the report (the engine nudge lands on this actor's absorber).
        st.failure_streak = 0;
        if was_offline {
            // Report-then-restore: the Completed reports landed inside the
            // board loop above; the per-connector restore edge fires once,
            // in the cycle's closing block.
            let _ = system.send(SystemEvent::ConnectorRestored(id.clone()));
            tracing::info!(connector = %id, "connector restored");
        }
        st.offline = false;
    }
    tracing::info!(
        duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        "sync cycle completed"
    );
}

/// Reservoir feed (D11): a landed flush's GC-evicted entries join the
/// board's reservoir; a re-evicted key is fresher and overwrites.
fn feed_reservoir(
    st: &mut LoopState,
    target: RemoteBoardId,
    evicted: taskboard_domain::AppDataSections,
) {
    if migrate::is_empty(&evicted) {
        return;
    }
    let reservoir = st.evicted.entry(target).or_default();
    macro_rules! feed {
        ($section:ident) => {
            if let Some(entries) = evicted.$section {
                reservoir.$section.get_or_insert_default().extend(entries);
            }
        };
    }
    feed!(tasks);
    feed!(reminder_rules);
    feed!(dismissals);
}

/// Reservoir consume (D11): when a flush carrying migrated entries
/// lands, the migrated card keys leave every origin's reservoir — the
/// repair is done; on `Idle` nothing is consumed and the next cycle
/// retries. Inert keys (deleted cards, move-backs) are never consulted
/// and simply age with the process.
fn consume_reservoirs(st: &mut LoopState, migrated: &taskboard_domain::AppDataSections) {
    let mut keys: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    macro_rules! collect {
        ($section:ident) => {
            if let Some(entries) = &migrated.$section {
                keys.extend(entries.keys().map(String::as_str));
            }
        };
    }
    collect!(tasks);
    collect!(reminder_rules);
    collect!(dismissals);
    if keys.is_empty() {
        return;
    }
    for reservoir in st.evicted.values_mut() {
        macro_rules! consume {
            ($section:ident) => {
                if let Some(entries) = &mut reservoir.$section {
                    entries.retain(|card, _| !keys.contains(card.as_str()));
                    if entries.is_empty() {
                        reservoir.$section = None;
                    }
                }
            };
        }
        consume!(tasks);
        consume!(reminder_rules);
        consume!(dismissals);
    }
}

/// The zero-board leg of the orphan law (plan
/// `.artifacts/plans/2026-11-24-sync-orphan-lanes-plan.md` §1, #1256):
/// plan the board-less ops and execute whatever the planner produces —
/// the shape is never assumed to be a no-op, so a planner change
/// cannot strand ops behind a now-wrong assumption. The outcomes
/// publish through the engine's push-only report path
/// (`Failed { board: None }` carrying evidence): the ops complete, and
/// no board's sync row is touched — no board exists to attribute the
/// cycle to, so no `last_success` advances. A `Document` group has no
/// flush lane here (no board, no sidecar document to anchor on); the
/// op stays queued loudly and retries with the next cycle.
#[allow(clippy::too_many_arguments)] // the cycle context is the argument list
async fn drain_standalone_orphans(
    id: &taskboard_domain::ConnectorId,
    client: &DeckClient,
    reports: &mpsc::Sender<SyncReport>,
    system: &broadcast::Sender<SystemEvent>,
    st: &mut LoopState,
    orphan_ops: &[taskboard_domain::PendingOp],
    persisted: &taskboard_domain::PersistedState,
    started: std::time::Instant,
    read_at: chrono::DateTime<chrono::Utc>,
) {
    if orphan_ops.is_empty() {
        // Zero-cost guard first: the empty lane publishes nothing.
        return;
    }
    let tables = EntityTables {
        tasks: &persisted.tasks,
        stacks: &persisted.stacks,
        labels: &persisted.labels,
        boards: &persisted.boards,
    };
    let ownership = taskboard_domain::ownership::BoardOwnershipMap::from_boards(&persisted.boards);
    let mut executor = PushExecutor::new(client, BindingOverlay::orphan_drain(), st.features);
    let mut pushes: Vec<PushOutcome> = Vec::new();
    // The #138 scale-watch: the orphan drain's burst shape, measured
    // without touching the grouping or the execution order.
    let groups = plan_pushes(orphan_ops, tables, &ownership);
    let burst = taskboard_domain::analyze_outbox_burst(orphan_ops);
    let _ = taskboard_domain::emit_outbox_burst_watch(
        taskboard_domain::OutboxDrainSite::DeckOrphanDrain,
        &burst,
        groups.len(),
        taskboard_domain::OutboxWatchThresholds::DEFAULT,
    );
    for group in groups {
        if matches!(group.target, taskboard_domain::PushTarget::Document(_)) {
            tracing::warn!(
                connector = %id,
                "orphan flush trigger has no board lane; op stays queued"
            );
            continue;
        }
        match executor.execute(&group, orphan_ops, tables).await {
            GroupOutcome::Outcomes(mut outcomes) => pushes.append(&mut outcomes),
            GroupOutcome::Aborted { landed, floor } => {
                // Shared transport down mid-drain: the landed evidence
                // travels, the episode edge fires, the cycle ends (the
                // same D-12 shape as an in-cycle abort).
                pushes.extend(landed);
                fail_cycle(
                    id,
                    st,
                    reports,
                    system,
                    SyncErrorKind::Network,
                    floor,
                    None,
                    started,
                    pushes,
                    read_at,
                )
                .await;
                return;
            }
        }
    }
    if pushes.is_empty() {
        return;
    }
    tracing::debug!(connector = %id, ops = pushes.len(), "standalone orphan drain");
    send_report(
        reports,
        SyncReport::Failed {
            connector: id.clone(),
            kind: SyncErrorKind::NoBoard,
            pushes,
            read_at,
            board: None,
            duration: started.elapsed(),
            features: st.features,
        },
    )
    .await;
}

/// Transport-classified failures broadcast `ConnectorLost` for this
/// actor's own connector exactly once per offline episode and advance
/// the backoff; other kinds only back off.
#[allow(clippy::too_many_arguments)] // the cycle context is the argument list
async fn fail_cycle(
    id: &taskboard_domain::ConnectorId,
    st: &mut LoopState,
    reports: &mpsc::Sender<SyncReport>,
    system: &broadcast::Sender<SystemEvent>,
    kind: SyncErrorKind,
    floor: Duration,
    board: Option<taskboard_domain::RemoteBoardId>,
    started: std::time::Instant,
    pushes: Vec<PushOutcome>,
    read_at: chrono::DateTime<chrono::Utc>,
) {
    if matches!(kind, SyncErrorKind::Network) && !st.offline {
        let _ = system.send(SystemEvent::ConnectorLost(id.clone()));
        st.offline = true;
        tracing::warn!(connector = %id, "connector lost");
    }
    st.failure_streak = st.failure_streak.saturating_add(1);
    // Freshest hint wins: a stale advertisement never outlives the next
    // failure observation; success ignores the field entirely (streak 0
    // schedules `poll_interval`).
    st.retry_after_floor = floor;
    tracing::warn!(?kind, streak = st.failure_streak, "sync cycle failed");
    send_report(
        reports,
        SyncReport::Failed {
            connector: id.clone(),
            kind,
            pushes,
            read_at,
            board,
            duration: started.elapsed(),
            features: st.features,
        },
    )
    .await;
}

/// `None` when the reports channel closed (engine restart): the cycle's
/// work is discarded — the next cycle re-reads.
async fn send_report(reports: &mpsc::Sender<SyncReport>, report: SyncReport) -> bool {
    if reports.send(report).await.is_err() {
        tracing::warn!("report dropped: engine report channel closed");
        return false;
    }
    true
}

/// The per-board sidecar evidence (D10): scan the pulled snapshot for
/// exact-title anchor matches, fetch the missing card details (one GET
/// per unbound match — normally zero), apply the ceremony's action face,
/// and download the document only when the metadata pair says the
/// content changed (D11's cache). Success-only caching: only
/// `Document`-class evidence touches `LoopState.documents`.
#[allow(clippy::type_complexity)] // the triple is the read's products
#[allow(clippy::too_many_lines)] // discovery + tombstone + cache guard + download, one order
async fn sidecar_evidence(
    client: &DeckClient,
    target: RemoteBoardId,
    snapshot: &DeckBoardSnapshot,
    mut details: std::collections::HashMap<RemoteCardRef, Vec<crate::model::Attachment>>,
    st: &mut LoopState,
    clock: &dyn taskboard_domain::Clock,
) -> Result<
    (
        AppDataEvidence,
        anchor::AnchorDiscovery,
        std::collections::HashMap<RemoteCardRef, Vec<crate::model::Attachment>>,
    ),
    crate::error::DeckError,
> {
    // Deck-lane only: the cycle gate skips non-deck bindings before
    // this runs; the wire numbers below address Deck endpoints only.
    let target_deck = target
        .as_deck()
        .expect("sidecar evidence is Deck-lane only: the cycle gate proves the tag");
    // A dead board's reads answer 404/403: the ceremony is skipped
    // entirely, evidence `Absent` (D10 item 1).
    if snapshot.board.deleted_at.is_some() {
        return Ok((
            AppDataEvidence::Absent,
            anchor::AnchorDiscovery::default(),
            details,
        ));
    }
    let mut discovery = anchor::scan_snapshot(snapshot, &details);
    for card_ref in discovery.unconfirmed.clone() {
        if details.contains_key(&card_ref) {
            continue;
        }
        match client
            .card(
                target_deck,
                card_ref
                    .stack
                    .as_deck()
                    .expect("deck-tagged: the snapshot is the Deck leg"),
                card_ref
                    .card
                    .as_deck()
                    .expect("deck-tagged: the snapshot is the Deck leg"),
            )
            .await
        {
            Ok(detail) => {
                details.insert(card_ref, detail.attachments);
            }
            // A vanished match keeps the discovery honest without failing
            // the cycle (the detail-refresh 404 carve-out's precedent).
            Err(crate::error::DeckError::NotFound | crate::error::DeckError::Forbidden) => {}
            Err(err) => return Err(err),
        }
    }
    discovery = anchor::scan_snapshot(snapshot, &details);
    let Some(candidate) = anchor::pick(&discovery).cloned() else {
        // No confirmed carrier: `Absent`, no download (the decision
        // table's silent state; the write arms wake only on flush work).
        return Ok((AppDataEvidence::Absent, discovery, details));
    };
    if candidate.tombstoned {
        return Ok((AppDataEvidence::Absent, discovery, details));
    }
    if let Some(cached) = st.documents.get(&target)
        && cached.last_modified == candidate.last_modified
        && cached.filesize == candidate.filesize
        && clock.now().timestamp() - cached.fetched_at < SIDECAR_REVALIDATE_SECS - SKEW_BAND_SECS
    {
        // Metadata equal AND inside the revalidation window ⇒ skip the
        // content GET; re-folding the cached document is idempotent
        // (chunk 4's guarantee). Row-5 verdict (chunk-E plan §3): Deck
        // revisions churn on write, so equal metadata ⇒ equal content.
        // #885's cadence band: the skip is honored until the due point
        // (`fetched_at + SIDECAR_REVALIDATE_SECS`), pulled forward by
        // [`SKEW_BAND_SECS`] so a time-derived conclusion is never
        // trusted within the skew margin of the boundary — past the
        // adjusted boundary the fall-through re-fetches and restamps.
        return Ok((
            AppDataEvidence::Document(Box::new(cached.document.clone())),
            discovery,
            details,
        ));
    }
    match client
        .download_attachment(
            target_deck,
            candidate
                .card
                .stack
                .as_deck()
                .expect("deck-tagged: the snapshot is the Deck leg"),
            candidate
                .card
                .card
                .as_deck()
                .expect("deck-tagged: the snapshot is the Deck leg"),
            candidate.attachment_id,
        )
        .await
    {
        Ok(bytes) => {
            let evidence = anchor::build_evidence(&bytes, target);
            if let AppDataEvidence::Document(document) = &evidence {
                st.documents.insert(
                    target,
                    CachedAppData {
                        last_modified: candidate.last_modified,
                        filesize: candidate.filesize,
                        fetched_at: clock.now().timestamp(),
                        document: (**document).clone(),
                    },
                );
            }
            Ok((evidence, discovery, details))
        }
        Err(err) => {
            // The reason travels typed, never silence (the loud fence's
            // point); the snapshot and pushes are unaffected evidence.
            tracing::warn!(
                board = target_deck,
                ?err,
                "sidecar document download failed; folding nothing this cycle"
            );
            Ok((
                AppDataEvidence::Unreadable(mapping::classify_download_evidence(&err)),
                discovery,
                details,
            ))
        }
    }
}

/// Assembles the complete board snapshot from three conditional reads
/// (decisions 9 and 11). All-or-nothing: any read failing after retries
/// fails the whole pull — never a partial snapshot.
#[allow(clippy::too_many_lines)] // three endpoints + confirm/synthesis, one order
#[allow(clippy::too_many_arguments)]
/// The pull's products: the complete snapshot, the conditional-read
/// validators, and the attachment metadata captured from every bound
/// card's detail refresh (D10 item 1 — zero marginal GETs).
struct Pulled {
    snapshot: DeckBoardSnapshot,
    validators: BoardPullValidators,
    detail_attachments: std::collections::HashMap<RemoteCardRef, Vec<crate::model::Attachment>>,
}

#[allow(clippy::too_many_lines)] // three endpoints + confirm/synthesis + detail capture, one order
async fn pull_snapshot(
    client: &DeckClient,
    target: RemoteBoardId,
    persisted: &std::collections::BTreeMap<ValidatorKey, SyncValidators>,
    cache: &mut PullCache,
    local_board: Option<(String, String)>,
    local_cards: &LocalCardStamps,
    clock: &dyn Clock,
) -> Result<Pulled, crate::error::DeckError> {
    // Deck-lane only: the cycle gate skips non-deck bindings before
    // this runs, so the wire numbers below address Deck endpoints only.
    let target_deck = target
        .as_deck()
        .expect("pull_snapshot is Deck-lane only: the cycle gate proves the tag");
    let boards_v = persisted
        .get(&ValidatorKey::Boards)
        .map(|v| Validators {
            etag: v.etag.clone(),
            last_modified: v.last_modified.clone(),
        })
        .unwrap_or_default();
    let boards_raw = client.fetch_boards(&boards_v).await?;
    let (boards_data, boards_val) = fill(
        cache.boards.take(),
        boards_raw,
        client.fetch_boards(&Validators::default()),
    )
    .await?;
    let listed = boards_data
        .as_ref()
        .and_then(|boards| boards.iter().find(|b| b.id == target_deck).cloned());
    cache.boards = boards_data;

    // Board absence from the listing is a tombstone, confirmed in a second
    // step (decision 11) — a filtered listing must never cascade-destruct.
    let (board, labels, dead_board) = match listed {
        Some(listed_board) => {
            // The listing entry is only a hint; labels and board content
            // are authoritative in the board *detail* payload (tier-2
            // verified: the boards listing carries `labels: []` even for
            // labelled boards on Nextcloud 35).
            match client.board(target_deck).await {
                Ok(detail) => (
                    mapping::map_board(&detail),
                    inline_labels(&detail),
                    !detail.is_live(),
                ),
                Err(err)
                    if matches!(
                        err,
                        crate::error::DeckError::NotFound | crate::error::DeckError::Forbidden
                    ) =>
                {
                    // A listed-but-unreadable board is dead (tier-2
                    // verified: a soft-deleted board's detail answers 403
                    // while the lagging listing may still claim it live).
                    tracing::debug!(
                        board = target_deck,
                        ?err,
                        "listed board unreadable: treating as dead"
                    );
                    // The delete observation is stamped "now": Deck does
                    // not advance `lastModified` on a soft delete (tier-2
                    // verified), so the listed stamps would lose every LWW
                    // comparison against the local board's `remote_seen`
                    // and the tombstone could never be adopted. The
                    // deletion itself is the freshest fact we hold.
                    let mut dead = mapping::map_board(&listed_board);
                    dead.deleted_at = Some(clock.now());
                    dead.last_modified = dead.last_modified.max(clock.now());
                    (dead, inline_labels(&listed_board), true)
                }
                Err(err) => return Err(err),
            }
        }
        None => match client.board(target_deck).await {
            Ok(board) => (
                mapping::map_board(&board),
                inline_labels(&board),
                !board.is_live(),
            ),
            Err(err @ (crate::error::DeckError::NotFound | crate::error::DeckError::Forbidden)) => {
                tracing::warn!(
                    board = target_deck,
                    ?err,
                    "board gone: synthesizing tombstone"
                );
                let (title, color) = local_board.unwrap_or_else(|| (String::new(), String::new()));
                (
                    RemoteBoard {
                        id: target,
                        title,
                        color,
                        archived: false,
                        deleted_at: Some(clock.now()),
                        last_modified: clock.now(),
                    },
                    Vec::new(),
                    true,
                )
            }
            Err(err) => return Err(err),
        },
    };

    let stacks_v = |key: &ValidatorKey| {
        persisted
            .get(key)
            .map(|v| Validators {
                etag: v.etag.clone(),
                last_modified: v.last_modified.clone(),
            })
            .unwrap_or_default()
    };
    let (active, active_v) = fetch_stacks_listing(
        client,
        target,
        StackFilter::Active,
        stacks_v(&ValidatorKey::Stacks(target)),
        cache.stacks_active.entry(target).or_default(),
        dead_board,
    )
    .await?;
    let (archived, archived_v) = fetch_stacks_listing(
        client,
        target,
        StackFilter::Archived,
        stacks_v(&ValidatorKey::ArchivedStacks(target)),
        cache.stacks_archived.entry(target).or_default(),
        dead_board,
    )
    .await?;

    // Merge both listings: the archived entries carry `archived = true`;
    // a card listed live wins over its archived-listing twin.
    let mut stacks: Vec<RemoteStack> = Vec::new();
    let mut tasks: Vec<RemoteTask> = Vec::new();
    let mut seen_cards: std::collections::BTreeSet<taskboard_domain::RemoteCardId> =
        std::collections::BTreeSet::new();
    for stack in &active {
        stacks.push(mapping::map_stack(stack, target));
        for card in &stack.cards {
            tasks.push(mapping::map_card(card, target));
            seen_cards.insert(taskboard_domain::RemoteCardId::deck(card.id));
        }
    }
    for stack in &archived {
        if !stacks
            .iter()
            .any(|s| s.id.stack == RemoteStackId::deck(stack.id))
        {
            stacks.push(mapping::map_stack(stack, target));
        }
        for card in &stack.cards {
            if seen_cards.insert(taskboard_domain::RemoteCardId::deck(card.id)) {
                let mut view = mapping::map_card(card, target);
                view.archived = true;
                tasks.push(view);
            }
        }
    }

    // Detail refresh for every *bound* card (tier-2 verified on Nextcloud
    // 35: an archive/unarchive does not advance the card's last_modified —
    // no stamp-based rule can ever observe the flag — and the listings lag
    // Deck's cache besides). The authoritative per-card detail settles the
    // flag; one GET per bound card per cycle is negligible at kiosk scale.
    // Unbound (freshly echoed) cards keep the listing view. Per-card
    // *conditional* detail fetches are the scaling path (backlog).
    //
    // When the flag disagrees with the local one, the view is stamped with
    // the observation time: the server offers no version stamp for the
    // archive flag, so "observed now" is the only truthful recency and
    // LWW adopts it (same reasoning as the synthesized dead-board stamp).
    //
    // All-or-nothing: a bound card whose authoritative detail cannot be
    // read fails the whole cycle — reporting the stale listing view would
    // merge its stamp first and lock the truth out of LWW forever. A 404
    // detail keeps the listing view (read-your-writes lag; presence is
    // re-observed next cycle).
    //
    // A dead board skips the refresh entirely: every read of a dead board
    // answers 404/403 (tier-2 verified), the tombstone snapshot is valid
    // from the empty listings alone, and per-card details would fail the
    // cycle forever — the cascade could never land.
    let mut detail_attachments: std::collections::HashMap<
        RemoteCardRef,
        Vec<crate::model::Attachment>,
    > = std::collections::HashMap::new();
    if !dead_board {
        for view in &mut tasks {
            let Some(&(local_archived, _)) = local_cards.get(&(view.id.board, view.id.card)) else {
                continue;
            };
            match client
                .card(
                    target_deck,
                    view.id
                        .stack
                        .as_deck()
                        .expect("deck-tagged: the snapshot is the Deck leg"),
                    view.id
                        .card
                        .as_deck()
                        .expect("deck-tagged: the snapshot is the Deck leg"),
                )
                .await
            {
                Ok(detail) => {
                    detail_attachments.insert(view.id, detail.attachments.clone());
                    let mut refreshed = mapping::map_card(&detail, target);
                    if refreshed.archived != local_archived {
                        refreshed.last_modified = refreshed.last_modified.max(clock.now());
                    }
                    *view = refreshed;
                }
                Err(crate::error::DeckError::NotFound) => {}
                Err(err) => return Err(err),
            }
        }
    }

    let validators = BoardPullValidators {
        boards: to_sync(&boards_val),
        stacks: to_sync(&active_v),
        archived_stacks: to_sync(&archived_v),
    };
    let snapshot = DeckBoardSnapshot {
        board,
        stacks,
        tasks,
        labels,
    };
    Ok(Pulled {
        snapshot,
        validators,
        detail_attachments,
    })
}

/// One stacks listing with cache fill and the dead-board 404 carve-out
/// (all three reads of a dead board are expected to 404 — empty listings
/// make the tombstone snapshot valid, decision 11).
async fn fetch_stacks_listing(
    client: &DeckClient,
    target: RemoteBoardId,
    filter: StackFilter,
    validators: Validators,
    cache_slot: &mut Option<Vec<Stack>>,
    dead_board: bool,
) -> Result<(Vec<Stack>, Validators), crate::error::DeckError> {
    // Deck-lane only: the cycle gate proves the tag (see pull_snapshot).
    let target_deck = target
        .as_deck()
        .expect("stacks listing is Deck-lane only: the cycle gate proves the tag");
    let fetched = match client.fetch_stacks(target_deck, filter, &validators).await {
        Ok(fetched) => fetched,
        Err(crate::error::DeckError::NotFound | crate::error::DeckError::Forbidden)
            if dead_board =>
        {
            // All reads of a dead board answer 404/403 (tier-2 verified):
            // empty listings make the tombstone snapshot valid.
            tracing::debug!(board = target_deck, ?filter, "dead board: empty listing");
            return Ok((Vec::new(), Validators::default()));
        }
        Err(err) => return Err(err),
    };
    let (data, validators) = fill(
        cache_slot.take(),
        fetched,
        client.fetch_stacks(target_deck, filter, &Validators::default()),
    )
    .await?;
    cache_slot.clone_from(&data);
    Ok((data.unwrap_or_default(), validators))
}

/// Conditional fetch with cache fill: `304` resolves from the in-memory
/// cache; a cache miss forces one unconditional refetch (warmth rule).
async fn fill<T>(
    cached: Option<T>,
    fetched: Fetch<T>,
    refetch: impl Future<Output = Result<Fetch<T>, crate::error::DeckError>>,
) -> Result<(Option<T>, Validators), crate::error::DeckError>
where
    T: Clone,
{
    if let Some(data) = fetched.data {
        return Ok((Some(data), fetched.validators));
    }
    let Some(cached) = cached else {
        tracing::warn!("304 with a cold cache: unconditional refetch");
        let fresh = refetch.await?;
        return Ok((fresh.data, fresh.validators));
    };
    tracing::debug!("conditional read hit the cache (304)");
    Ok((Some(cached), fetched.validators))
}

fn inline_labels(board: &Board) -> Vec<RemoteLabel> {
    board
        .labels
        .iter()
        .map(|label: &Label| mapping::map_label(label, RemoteBoardId::deck(board.id)))
        .collect()
}

fn to_sync(validators: &Validators) -> SyncValidators {
    SyncValidators {
        etag: validators.etag.clone(),
        last_modified: validators.last_modified.clone(),
    }
}

#[cfg(test)]
mod guard_tests {
    use super::*;
    use std::collections::BTreeMap;

    fn board(
        id: u128,
        connector: Option<&str>,
        remote: Option<u64>,
        deleted: bool,
    ) -> taskboard_domain::Board {
        taskboard_domain::Board {
            id: taskboard_domain::BoardId::from(uuid::Uuid::from_u128(id)),
            remote: remote.map(|board| taskboard_domain::RemoteBoardBinding {
                connector: taskboard_domain::ConnectorId::from(connector.unwrap_or("nextcloud")),
                board: RemoteBoardId::deck(board),
            }),
            title: "board".into(),
            color: taskboard_domain::entities::Color::new("0000ff"),
            archived: false,
            deleted,
            clocks: taskboard_domain::entities::BoardClocks {
                title: taskboard_domain::entities::BoardClocks::epoch(),
                color: taskboard_domain::entities::BoardClocks::epoch(),
                archived: taskboard_domain::entities::BoardClocks::epoch(),
                deleted: taskboard_domain::entities::BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        }
    }

    fn boards(
        rows: &[taskboard_domain::Board],
    ) -> BTreeMap<taskboard_domain::BoardId, taskboard_domain::Board> {
        rows.iter().map(|b| (b.id, b.clone())).collect()
    }

    fn owned_remote(rows: &[taskboard_domain::Board]) -> Vec<u64> {
        owned_boards(
            &taskboard_domain::ConnectorId::from("nextcloud"),
            &boards(rows),
        )
        .into_iter()
        .filter_map(|(_, binding)| binding.board.as_deck())
        .collect()
    }

    #[test]
    fn finalized_tombstone_drops_out_of_the_set() {
        // After the finalize (binding cleared), the tombstone no longer
        // holds a binding: the derived set drops it next cycle.
        assert!(
            owned_remote(&[board(1, None, None, true)]).is_empty(),
            "a finalized tombstone has no binding to derive from"
        );
    }

    #[test]
    fn tombstoned_board_stays_in_the_set() {
        // R9c drain: a deleting board's binding survives until its
        // tombstone push finalizes — the derived set keeps it so the
        // delete drains through the owning connector.
        assert_eq!(owned_remote(&[board(1, None, Some(7), true)]), vec![7]);
    }

    #[test]
    fn fresh_actor_derives_the_set_from_persisted_bindings() {
        // Decision 13: a restarted actor targets the persisted binding
        // with no message at all.
        assert_eq!(owned_remote(&[board(1, None, Some(3), false)]), vec![3]);
    }

    #[test]
    fn foreign_tagged_boards_are_excluded() {
        // The N=2 predicate, testable at N=1 with a hand-tagged fixture:
        // another connector's board is not this actor's to sync.
        let rows = [
            board(1, None, Some(3), false),
            board(2, Some("other"), Some(9), false),
        ];
        assert_eq!(owned_remote(&rows), vec![3]);
    }

    #[test]
    fn the_set_is_in_board_id_order() {
        let first = board(1, None, Some(30), false);
        let second = board(2, None, Some(10), false);
        // Board ids in insertion (ordered-map) order, remote ids reversed:
        // the cycle walks board-id order, not remote-id order.
        assert_eq!(owned_remote(&[first, second]), vec![30, 10]);
    }
}
