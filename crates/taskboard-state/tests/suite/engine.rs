// SPDX-License-Identifier: MIT OR Apache-2.0
//! Async black-box routing suite (A-series): one behavior per test, at
//! the engine-thread layer only — command *semantics* are pinned in the
//! domain's pure suite and are not re-asserted here.
//!
//! Determinism: fixed/advancing logical clock, counting ids, oneshot
//! replies and the Flush barrier as completion signals, paused-time
//! polling with timeout guards (no wall-clock sleeps).
//!
//! The suite is Miri-clean and runs under Miri too (it only exercises
//! basic tokio scheduling, no timers); the transition logic it routes to
//! is Miri-covered in the domain and in `core.rs`.

use std::sync::Arc;
use std::time::Duration;

use std::collections::BTreeMap;
use taskboard_domain::persistence::{
    BoxFuture, PersistedState, PersistenceAction, RepositoryError, TaskRepository,
};
use taskboard_domain::test_support::{CountingIds, InMemoryRepository};
use taskboard_domain::{
    AppState, Clock, CommandOutcome, EngineSignal, IdGenerator, ImportedReflection,
    NotifierMessage, ReflectionEntry, RemoteBoard, RemoteBoardId, SettingsSnapshot, Stack,
    StackClocks, StackId, StateCommand, SyncCommand, SyncErrorKind, SyncPhase, SyncReport,
    SystemEvent, TickSecs, UserDataReport,
};
use taskboard_state::{
    DayRollConfig, EngineStartupError, ExecuteError, spawn_state_engine,
    spawn_state_engine_with_user_data,
};

use crate::common;

use crate::common::{
    FixedClock, FlakyRepository, T0, seed_board_state, seed_bound_board_state, test_validators, ts,
};

/// Delegates to an in-memory repository and records every applied batch —
/// the observation seam for "append nothing" assertions (the domain fake
/// keeps state only).
#[derive(Debug)]
struct RecordingRepository {
    inner: InMemoryRepository,
    log: std::sync::Mutex<Vec<Vec<PersistenceAction>>>,
}

impl RecordingRepository {
    fn seeded() -> Self {
        Self {
            inner: InMemoryRepository::with_state(seed_board_state("board")),
            log: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn batches(&self) -> Vec<Vec<PersistenceAction>> {
        self.log.lock().expect("poisoned").clone()
    }

    fn clear_batches(&self) {
        self.log.lock().expect("poisoned").clear();
    }

    /// The persisted outbox (the board lane's queue).
    fn inner_outbox(&self) -> Vec<taskboard_domain::PendingOp> {
        self.inner.snapshot().outbox
    }

    /// The persisted undo journal.
    fn inner_journal(&self) -> taskboard_domain::JournalState {
        self.inner.snapshot().journal
    }
}

impl TaskRepository for RecordingRepository {
    fn load(&self) -> BoxFuture<'_, Result<PersistedState, RepositoryError>> {
        self.inner.load()
    }

    fn apply(&self, actions: Vec<PersistenceAction>) -> BoxFuture<'_, Result<(), RepositoryError>> {
        Box::pin(async move {
            self.log.lock().expect("poisoned").push(actions.clone());
            self.inner.apply(actions).await
        })
    }
}

/// Always fails loads: the boot-hydration failure class.
#[derive(Debug)]
struct DeadRepository;

impl TaskRepository for DeadRepository {
    fn load(&self) -> BoxFuture<'_, Result<PersistedState, RepositoryError>> {
        Box::pin(async { Err(RepositoryError::Unavailable) })
    }

    fn apply(
        &self,
        _actions: Vec<PersistenceAction>,
    ) -> BoxFuture<'_, Result<(), RepositoryError>> {
        Box::pin(async { Err(RepositoryError::Unavailable) })
    }
}

/// The engine's dependencies, with every seam exposed. Reminders are
/// disabled by default (the auto-advance policy); reminder tests opt in
/// via the `reminders` field.
struct Spawner {
    repo: Arc<dyn TaskRepository>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
    reminders: SettingsSnapshot,
    /// The day roll is disabled by default (the same auto-advance
    /// policy); the day-tick tests opt in via this field.
    day_roll: DayRollConfig,
    /// The engine's author identity (F1): the planner's stamp source.
    author: Option<taskboard_domain::ids::AuthorId>,
}

impl Default for Spawner {
    fn default() -> Self {
        // Every scenario is seeded with one live board: board-scoped
        // commands name their target, and `Harness::board_id` expects
        // exactly one.
        Self {
            repo: Arc::new(InMemoryRepository::with_state(seed_board_state("board"))),
            ids: Arc::new(CountingIds::new()),
            clock: Arc::new(FixedClock::from_secs(T0)),
            reminders: taskboard_domain::SettingsSnapshot::default(),
            day_roll: DayRollConfig::disabled(),
            author: None,
        }
    }
}

/// All engine channel halves a test may need.
struct Harness {
    handle: taskboard_state::EngineHandle,
    sync_in: tokio::sync::mpsc::Receiver<SyncCommand>,
    report_tx: tokio::sync::mpsc::Sender<SyncReport>,
    /// The user-data lane's sender (the files actor's half); the U-series
    /// delivers through it, and dropping it pins the closed-lane latch.
    user_data_tx: tokio::sync::mpsc::Sender<UserDataReport>,
    system_tx: tokio::sync::broadcast::Sender<SystemEvent>,
    /// The engine's notifier out half: the withdraw direction's witness
    /// (the reminder suite owns fire-path coverage).
    notifications: tokio::sync::mpsc::Receiver<NotifierMessage>,
    join: tokio::task::JoinHandle<()>,
}

async fn spawn(spawner: Spawner) -> Harness {
    let (sync_out, sync_in) = tokio::sync::mpsc::channel::<SyncCommand>(8);
    let (report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
    let (user_data_tx, user_data) = tokio::sync::mpsc::channel::<UserDataReport>(4);
    let (system_tx, system_rx) = tokio::sync::broadcast::channel::<SystemEvent>(8);
    let (notifier, notifications) = tokio::sync::mpsc::channel::<NotifierMessage>(64);
    let (handle, join) = spawn_state_engine_with_user_data(
        spawner.repo,
        spawner.ids,
        spawner.clock,
        sync_out,
        report_rx,
        user_data,
        system_tx.clone(),
        system_rx,
        notifier,
        spawner.reminders,
        spawner.day_roll,
        spawner.author,
    )
    .await
    .expect("engine boots");
    Harness {
        handle,
        sync_in,
        report_tx,
        user_data_tx,
        system_tx,
        notifications,
        join,
    }
}

async fn harness() -> Harness {
    spawn(Spawner::default()).await
}

impl Harness {
    /// The harness's single seeded board id (`seed_board_state` mints
    /// exactly one).
    fn board_id(&self) -> taskboard_domain::BoardId {
        *self
            .handle
            .shared_state()
            .load()
            .boards
            .keys()
            .next()
            .expect("the fixture has exactly one board")
    }
}

/// Polls `predicate` against the shared state with a (paused-time)
/// deadline — never a fixed sleep.
async fn eventually(handle: &taskboard_state::EngineHandle, pred: impl Fn(&AppState) -> bool) {
    let deadline = Duration::from_secs(60);
    tokio::time::timeout(deadline, async {
        loop {
            if pred(&handle.shared_state().load_full()) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("predicate satisfied within the deadline");
}

/// Drains pending signals and returns how many repaint triggers arrived.
fn drain_signals(rx: &mut tokio::sync::broadcast::Receiver<EngineSignal>) -> usize {
    let mut count = 0;
    while rx.try_recv().is_ok() {
        count += 1;
    }
    count
}

/// Waits until the engine has entered drain mode. There is no state-level
/// observation of the transition, so this polls with a harmless command
/// (`RequestSync` has no `Err` outcome other than `EngineGone`) under a
/// deadline — the reply *is* the drain-mode signal.
async fn wait_draining(handle: &taskboard_state::EngineHandle) {
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            if handle
                .execute(StateCommand::RequestSync)
                .await
                .is_err_and(|err| matches!(err, ExecuteError::EngineGone))
            {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("engine entered drain mode within the deadline");
}

// ---------------------------------------------------------------------
// A-series
// ---------------------------------------------------------------------

/// A1: the execute reply carries the receipt and the entity is queryable
/// through the shared state.
#[tokio::test(start_paused = true)]
async fn a1_execute_reply_carries_receipt_and_state_is_queryable() {
    let h = harness().await;
    let stack = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "backlog".into(),
            order: 1,
        })
        .await
        .expect("accepted");
    let CommandOutcome::CreatedStack(stack_id) = stack else {
        panic!("wrong receipt: {stack:?}");
    };
    let outcome = h
        .handle
        .execute(StateCommand::CreateTask {
            title: "write tests".into(),
            stack: stack_id,
            order: 1,
        })
        .await
        .expect("accepted");
    let CommandOutcome::CreatedTask(task_id) = outcome else {
        panic!("wrong receipt: {outcome:?}");
    };
    let app = h.handle.shared_state().load_full();
    assert_eq!(app.tasks[&task_id].title, "write tests");
    assert_eq!(app.tasks[&task_id].stack, stack_id);
    drop(h);
}

/// A2: a reply-less dispatch still persists and signals (observed after
/// the flush barrier).
#[tokio::test(start_paused = true)]
async fn a2_dispatch_persists_and_signals() {
    let h = harness().await;
    let mut signals = h.handle.subscribe();
    let stack = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "backlog".into(),
            order: 1,
        })
        .await
        .expect("accepted");
    let CommandOutcome::CreatedStack(stack_id) = stack else {
        panic!("wrong receipt");
    };
    // The setup command already published (entity + syncing transient);
    // drain so the dispatch's own signal is isolated.
    let _ = drain_signals(&mut signals);

    h.handle.dispatch(StateCommand::CreateTask {
        title: "silent".into(),
        stack: stack_id,
        order: 1,
    });
    h.handle.flush().await;

    let app = h.handle.shared_state().load_full();
    assert!(app.tasks.values().any(|t| t.title == "silent"));
    assert_eq!(
        drain_signals(&mut signals),
        1,
        "exactly one repaint trigger"
    );
}

/// A3: the flush barrier settles every previously dispatched command.
#[tokio::test(start_paused = true)]
async fn a3_flush_barrier_settles_dispatches() {
    let h = harness().await;
    let stack = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "backlog".into(),
            order: 1,
        })
        .await
        .expect("accepted");
    let CommandOutcome::CreatedStack(stack_id) = stack else {
        panic!("wrong receipt");
    };
    for n in 0..5 {
        h.handle.dispatch(StateCommand::CreateTask {
            title: format!("task {n}"),
            stack: stack_id,
            order: n,
        });
    }
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert_eq!(
        app.tasks.len(),
        5,
        "every dispatch landed before flush returned"
    );
}

/// A4: the nudge is forwarded iff the accepted batch enqueued >= 1 op.
#[tokio::test(start_paused = true)]
async fn a4_nudge_forwarded_iff_ops_enqueued() {
    let mut h = harness().await;
    let stack = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "backlog".into(),
            order: 1,
        })
        .await
        .expect("accepted");
    let CommandOutcome::CreatedStack(stack_id) = stack else {
        panic!("wrong receipt");
    };

    // A mutating command forwards a nudge…
    h.handle
        .execute(StateCommand::CreateTask {
            title: "task".into(),
            stack: stack_id,
            order: 1,
        })
        .await
        .expect("accepted");
    let CommandOutcome::CreatedTask(task_id) = h
        .handle
        .execute(StateCommand::CreateTask {
            title: "second".into(),
            stack: stack_id,
            order: 2,
        })
        .await
        .expect("accepted")
    else {
        panic!("wrong receipt");
    };
    assert!(matches!(h.sync_in.try_recv(), Ok(SyncCommand::SyncNow)));
    // Drain the earlier commands' nudges before the no-op check.
    while h.sync_in.try_recv().is_ok() {}

    // …a no-op command does not.
    h.handle
        .execute(StateCommand::SetTaskDone {
            id: task_id,
            done: false, // already open: accepted no-op
        })
        .await
        .expect("accepted");
    assert!(
        h.sync_in.try_recv().is_err(),
        "a no-op must not nudge the sync actor"
    );
}

/// A5: a `Completed` report is ingested — the adopted entity and the
/// last-success stamp become visible in the published state.
#[tokio::test(start_paused = true)]
async fn a5_completed_report_ingestion_publishes() {
    let h = harness().await;
    h.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::ZERO,
            connector: taskboard_domain::test_support::test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: RemoteBoardId::deck(77),
                        title: "remote board".into(),
                        color: "00ff00".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    },
                    stacks: vec![],
                    tasks: vec![],
                    labels: vec![],
                },
            )),
            validators: test_validators(),
            pushes: vec![],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");

    eventually(&h.handle, |app| {
        !app.boards.is_empty()
            && app.boards.values().any(|b| {
                b.remote == taskboard_domain::test_support::test_binding(RemoteBoardId::deck(77))
            })
            && app.sync.aggregate().last_success == Some(ts(T0))
            && app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;
}

/// A6: a `Failed` report sets the typed phase.
#[tokio::test(start_paused = true)]
async fn a6_failed_report_sets_typed_phase() {
    // The per-board status write addresses bound boards.
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    })
    .await;
    h.report_tx
        .send(SyncReport::Failed {
            duration: std::time::Duration::ZERO,
            board: None,
            connector: taskboard_domain::test_support::test_connector(),
            kind: SyncErrorKind::Auth,
            pushes: vec![],

            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");

    eventually(&h.handle, |app| {
        app.sync.aggregate().phase
            == SyncPhase::Failed {
                last_error: SyncErrorKind::Auth,
            }
    })
    .await;
}

/// A7: `NetworkLost` persists the Offline phase; `NetworkRestored` only
/// forwards a nudge (no self-declared phase change).
#[tokio::test(start_paused = true)]
async fn a7_network_lost_persists_offline_and_restored_only_nudges() {
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    })
    .await;
    h.system_tx
        .send(SystemEvent::NetworkLost)
        .expect("broadcast");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase == SyncPhase::Offline
    })
    .await;

    h.system_tx
        .send(SystemEvent::NetworkRestored)
        .expect("broadcast");
    // No state changes on restore: the nudge itself is the completion
    // signal, awaited with a paused-time deadline (never a fixed sleep).
    let nudge = tokio::time::timeout(Duration::from_secs(60), h.sync_in.recv()).await;
    assert!(
        matches!(nudge, Ok(Some(SyncCommand::SyncNow))),
        "NetworkRestored must forward a sync nudge, got {nudge:?}"
    );
    assert_eq!(
        h.handle.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Offline,
        "restoration alone is no evidence; the phase stays until a report"
    );
}

/// A7's per-connector sibling: `ConnectorLost(c)` flips only c's bound
/// boards to `Offline`; the board bound to another connector keeps its
/// phase (the scoped write derives its target set from the binding tags).
#[tokio::test(start_paused = true)]
async fn a7c_connector_lost_flips_only_that_connectors_boards() {
    let mut state = common::seed_bound_board_state("alpha-board");
    let alpha_board = *state.boards.keys().next().expect("seeded board");
    // The second board is a re-tagged clone of the seeded shape with a
    // distinct id (`common::board` mints the same deterministic id).
    let beta_board = taskboard_domain::BoardId::from(uuid::Uuid::from_u128(2));
    let mut beta = state.boards[&alpha_board].clone();
    beta.id = beta_board;
    beta.title = "beta-board".into();
    beta.remote = Some(taskboard_domain::RemoteBoardBinding {
        connector: taskboard_domain::ConnectorId::from("beta"),
        board: taskboard_domain::RemoteBoardId::deck(43),
    });
    state.boards.insert(beta_board, beta);
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;

    h.system_tx
        .send(SystemEvent::ConnectorLost(
            taskboard_domain::ConnectorId::from("nextcloud"),
        ))
        .expect("broadcast");
    eventually(&h.handle, |app| {
        app.sync
            .get(alpha_board)
            .is_some_and(|row| row.phase == SyncPhase::Offline)
    })
    .await;
    assert_eq!(
        h.handle
            .shared_state()
            .load_full()
            .sync
            .get(beta_board)
            .map(|row| row.phase),
        Some(SyncPhase::Idle),
        "the other connector's board keeps its phase"
    );
}

/// The offline episode's steady state: while a connector is lost, every
/// backoff cycle re-reports `Failed { Network }`, and those verdicts
/// must not overwrite the `ConnectorLost` stamp — the row *holds*
/// `Offline` for the outage's duration (the D5-18 exit criterion reads
/// per-connector health off these rows; a Failed-flicker-then-latch
/// would make a down connector indistinguishable from a transient
/// error).
#[tokio::test(start_paused = true)]
async fn k7_failed_network_verdicts_hold_offline_while_the_connector_is_lost() {
    let h = spawn(bound_harness()).await;
    // Settle the row Idle on evidence, then lose the connector.
    h.report_tx
        .send(counter_report(
            RemoteBoardId::deck(42),
            std::time::Duration::ZERO,
        ))
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;
    h.system_tx
        .send(SystemEvent::ConnectorLost(
            taskboard_domain::test_support::test_connector(),
        ))
        .expect("broadcast");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase == SyncPhase::Offline
    })
    .await;

    // The actor's episode latch keeps firing `Failed { Network }` per
    // backoff cycle (its `ConnectorLost` edge fired once, above).
    h.report_tx
        .send(failed_report())
        .await
        .expect("report channel open");
    // The verdict landed (its counters applied); the phase held.
    eventually(&h.handle, |app| app.sync.aggregate().counters.failures == 1).await;
    assert_eq!(
        h.handle.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Offline,
        "a network verdict from a lost connector must not overwrite Offline"
    );
}

/// #1558: the episode set reaps on positive evidence. A connector's
/// actor that dies mid-outage and is re-attached never emits
/// `ConnectorRestored` (the new instance's `was_offline` latch starts
/// unset, so its first success is silent) — the stale episode entry
/// would over-hold `Offline` on every later transient `Failed {
/// Network }` verdict. A `Completed` report from the connector proves
/// its transport is up, so the engine reaps the entry there; a later
/// network verdict must stamp `Failed { Network }`, not `Offline`.
#[tokio::test(start_paused = true)]
async fn k8_completed_report_from_a_restarted_actor_reaps_the_stale_offline_episode() {
    let h = spawn(bound_harness()).await;
    // Settle the row Idle on evidence, then lose the connector.
    h.report_tx
        .send(counter_report(
            RemoteBoardId::deck(42),
            std::time::Duration::ZERO,
        ))
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;
    h.system_tx
        .send(SystemEvent::ConnectorLost(
            taskboard_domain::test_support::test_connector(),
        ))
        .expect("broadcast");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase == SyncPhase::Offline
    })
    .await;

    // The actor dies mid-outage and is re-attached: the new instance's
    // first cycle succeeds — transport evidence, and by construction no
    // `ConnectorRestored` ever fires (the latch starts unset).
    h.report_tx
        .send(counter_report(
            RemoteBoardId::deck(42),
            std::time::Duration::ZERO,
        ))
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;

    // A later transient network verdict from the restarted actor: the
    // stale episode entry must be gone — `Failed { Network }`, never
    // the `Offline` hold.
    h.report_tx
        .send(failed_report())
        .await
        .expect("report channel open");
    // The verdict landed (its counters applied); the phase stamps the
    // plain failure.
    eventually(&h.handle, |app| app.sync.aggregate().counters.failures == 1).await;
    assert_eq!(
        h.handle.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Failed {
            last_error: SyncErrorKind::Network
        },
        "a Completed report from a restarted actor must reap the stale \
         episode entry; the next network verdict stamps the plain failure"
    );
}

/// #1613: the reap is stamp-gated. Reports travel the in-process mpsc
/// while `ConnectorLost` arrives on the broadcast channel, so a cycle
/// whose `read_at` predates the outage can land its `Completed` after
/// the engine processed `ConnectorLost`. That success is a pre-outage
/// in-flight request, not evidence the outage ended — the episode
/// entry must survive it, and a later network verdict keeps the
/// `Offline` hold instead of stamping the plain failure. Ordering is
/// deterministic through the harness: the `Offline` phase is observed
/// (the stamp exists) before the stale report is sent, and the stale
/// report's landing is observed via its counters before the verdict.
#[tokio::test(start_paused = true)]
async fn k8b_a_completed_report_older_than_the_outage_does_not_reap_the_episode() {
    let h = spawn(bound_harness()).await;
    // Settle the row Idle on evidence, then lose the connector.
    h.report_tx
        .send(counter_report(
            RemoteBoardId::deck(42),
            std::time::Duration::ZERO,
        ))
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;
    h.system_tx
        .send(SystemEvent::ConnectorLost(
            taskboard_domain::test_support::test_connector(),
        ))
        .expect("broadcast");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase == SyncPhase::Offline
    })
    .await;

    // The pre-outage in-flight cycle: its `read_at` strictly predates
    // the episode stamp (the harness clock is fixed at `T0`, so the
    // engine stamps the episode at `T0`).
    h.report_tx
        .send(counter_report_with_read_at(
            RemoteBoardId::deck(42),
            std::time::Duration::ZERO,
            common::ts(T0 - 1),
        ))
        .await
        .expect("report channel open");
    // The stale report landed (its snapshot evidence applied — the
    // phase re-stamps Idle) but must not have reaped the entry.
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;

    // The outage continues: a network verdict must still find the
    // episode entry — `Offline`, never the plain failure stamp.
    h.report_tx
        .send(failed_report())
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| app.sync.aggregate().counters.failures == 1).await;
    assert_eq!(
        h.handle.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Offline,
        "a Completed report whose read_at predates the outage must not \
         reap the episode entry; the hold survives for the episode"
    );
}

/// A7's empty-target sibling: a `ConnectorLost` for a connector with no
/// bound boards writes nothing anywhere.
#[tokio::test(start_paused = true)]
async fn a7d_connector_lost_without_bound_boards_writes_nothing() {
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    })
    .await;
    let mut signals = h.handle.subscribe();

    h.system_tx
        .send(SystemEvent::ConnectorLost(
            taskboard_domain::ConnectorId::from("beta"),
        ))
        .expect("broadcast");
    h.handle.flush().await;
    assert_eq!(drain_signals(&mut signals), 0, "no write, no repaint");
    assert_eq!(
        h.handle.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle,
        "no board flipped"
    );
}

/// A7's per-connector restore sibling: `ConnectorRestored(c)` forwards
/// the sync nudge and changes no phase.
#[tokio::test(start_paused = true)]
async fn a7e_connector_restored_forwards_the_nudge_only() {
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    })
    .await;

    h.system_tx
        .send(SystemEvent::ConnectorRestored(
            taskboard_domain::ConnectorId::from("nextcloud"),
        ))
        .expect("broadcast");
    let nudge = tokio::time::timeout(Duration::from_secs(60), h.sync_in.recv()).await;
    assert!(
        matches!(nudge, Ok(Some(SyncCommand::SyncNow))),
        "ConnectorRestored must forward a sync nudge, got {nudge:?}"
    );
    assert_eq!(
        h.handle.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle,
        "restoration alone is no evidence; the phase stays until a report"
    );
}

/// A7's draining sibling: per-connector network events arriving during
/// the shutdown drain are ignored — no offline write, no nudge.
#[tokio::test(start_paused = true)]
async fn a7f_draining_engine_ignores_connector_events() {
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    })
    .await;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");

    h.system_tx
        .send(SystemEvent::ConnectorLost(
            taskboard_domain::ConnectorId::from("nextcloud"),
        ))
        .expect("broadcast");
    h.system_tx
        .send(SystemEvent::ConnectorRestored(
            taskboard_domain::ConnectorId::from("nextcloud"),
        ))
        .expect("broadcast");
    h.handle.flush().await;
    while h.sync_in.try_recv().is_ok() {}
    assert_eq!(
        h.handle.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle,
        "draining: no offline write"
    );
    assert!(
        h.sync_in.try_recv().is_err(),
        "draining: no nudge forwarded"
    );

    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure
    tokio::time::timeout(Duration::from_secs(60), h.join)
        .await
        .expect("engine exits after drain")
        .expect("clean exit");
}

/// A8: `Shutdown` starts the shutdown drain; the loop exits once the
/// reports channel closes (timeout guard, not a sleep).
#[tokio::test(start_paused = true)]
async fn a8_shutdown_drains_then_exits_when_reports_close() {
    let h = harness().await;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure // the sync actor exiting is what ends the drain
    tokio::time::timeout(Duration::from_secs(60), h.join)
        .await
        .expect("engine exits after drain")
        .expect("clean exit");
}

/// A9: a storage failure replies `Storage`, leaves the published state
/// unchanged and signal-free, and the next command succeeds against the
/// unchanged state.
#[tokio::test(start_paused = true)]
async fn a9_storage_failure_reverts_nothing_and_recovers() {
    let h = spawn(Spawner {
        repo: Arc::new(FlakyRepository::new(1, seed_board_state("board"))),
        ..Spawner::default()
    })
    .await;
    let mut signals = h.handle.subscribe();

    let failed = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "doomed".into(),
            order: 1,
        })
        .await;
    assert!(
        matches!(
            failed,
            Err(ExecuteError::Storage(RepositoryError::Unavailable))
        ),
        "the first apply must surface as a storage failure, got {failed:?}"
    );
    assert!(
        h.handle.shared_state().load_full().stacks.is_empty(),
        "memory never advanced"
    );
    h.handle.flush().await;
    assert_eq!(
        drain_signals(&mut signals),
        0,
        "a failed command must not signal"
    );

    // Retry succeeds against the unchanged state.
    let retried = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "doomed".into(),
            order: 1,
        })
        .await;
    assert!(matches!(retried, Ok(CommandOutcome::CreatedStack(_))));
}

/// A17: `StorageFailed` is edge-triggered — one event per failure epoch
/// (a dying disk fires once, not once per command), reset by any
/// successful persistence.
#[tokio::test(start_paused = true)]
async fn a17_storage_failed_is_edge_triggered_per_epoch() {
    let repo = Arc::new(FlakyRepository::new(1, seed_board_state("board")));
    let h = spawn(Spawner {
        repo: repo.clone() as Arc<dyn TaskRepository>,
        ..Spawner::default()
    })
    .await;
    let mut events = h.system_tx.subscribe();

    let drain = |events: &mut tokio::sync::broadcast::Receiver<SystemEvent>| {
        let mut count = 0;
        while matches!(
            events.try_recv(),
            Ok(SystemEvent::StorageFailed
                | SystemEvent::NetworkLost
                | SystemEvent::NetworkRestored
                | SystemEvent::Shutdown)
        ) {
            count += 1;
        }
        count
    };

    // First failure: the event fires.
    let failed = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "doomed".into(),
            order: 1,
        })
        .await;
    assert!(matches!(
        failed,
        Err(ExecuteError::Storage(RepositoryError::Unavailable))
    ));
    h.handle.flush().await;
    assert_eq!(drain(&mut events), 1, "the first failure fires the event");

    // A second command failing in the same epoch: still one event.
    repo.rearm(1);
    let _ = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "doomed again".into(),
            order: 2,
        })
        .await;
    h.handle.flush().await;
    assert_eq!(drain(&mut events), 0, "the same epoch must not re-fire");

    // Recovery resets the edge; the next failure fires again.
    let retried = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "survivor".into(),
            order: 1,
        })
        .await;
    assert!(retried.is_ok(), "recovery succeeds");
    h.handle.flush().await;
    assert_eq!(drain(&mut events), 0);
    repo.rearm(1);
    let _ = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "doomed once more".into(),
            order: 3,
        })
        .await;
    h.handle.flush().await;
    assert_eq!(drain(&mut events), 1, "a new epoch fires again");
    drop(h);
}

/// A10: executing on a stopped engine yields `EngineGone`.
#[tokio::test(start_paused = true)]
async fn a10_execute_after_shutdown_is_engine_gone() {
    let h = harness().await;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    wait_draining(&h.handle).await;

    // The engine is draining, not gone: it still services its inbox to
    // decline the command with a reply (never a hang).
    let result = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "late".into(),
            order: 1,
        })
        .await;
    assert!(matches!(result, Err(ExecuteError::EngineGone)));

    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure
    tokio::time::timeout(Duration::from_secs(60), h.join)
        .await
        .expect("engine exits after drain")
        .expect("clean");
}

/// A11: boot hydration publishes the persisted state before any command.
#[tokio::test(start_paused = true)]
async fn a11_boot_hydration_publishes_pre_loop() {
    let (state, stack_id) = seeded_stack_state();
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;

    let app = h.handle.shared_state().load_full();
    assert!(
        app.stacks.contains_key(&stack_id),
        "the hydrated stack is visible before any command"
    );
    assert_eq!(app.sync.aggregate().pending_ops, 0);
}

/// A12: a failing boot repo surfaces `EngineStartupError::Load` and no
/// engine is started.
#[tokio::test(start_paused = true)]
async fn a12_boot_failure_surfaces_load_error() {
    let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<SyncCommand>(8);
    let (_report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
    let (system_tx, system_rx) = tokio::sync::broadcast::channel::<SystemEvent>(8);
    let (notifier, _notifications) = tokio::sync::mpsc::channel::<NotifierMessage>(64);
    let result = spawn_state_engine(
        Arc::new(DeadRepository),
        Arc::new(CountingIds::new()),
        Arc::new(FixedClock::from_secs(T0)),
        sync_out,
        report_rx,
        system_tx,
        system_rx,
        notifier,
        taskboard_domain::SettingsSnapshot::default(),
        DayRollConfig::disabled(),
        None,
    )
    .await;
    assert!(matches!(
        result,
        Err(EngineStartupError::Load(RepositoryError::Unavailable))
    ));
}

// ---------------------------------------------------------------------
// shared fixtures
// ---------------------------------------------------------------------

fn seeded_stack_state() -> (PersistedState, StackId) {
    let ids = CountingIds::new();
    let board_id = ids.new_board_id();
    let stack = Stack {
        id: ids.new_stack_id(),
        remote: None,
        board: board_id,
        title: "backlog".into(),
        order: 1,
        archived: false,
        deleted: false,
        clocks: StackClocks {
            title: ts(T0),
            order: ts(T0),
            deleted: ts(T0),
        },
        authors: taskboard_domain::entities::StackAuthors::default(),
        remote_seen: None,
    };
    let stack_id = stack.id;
    let mut state = PersistedState::default();
    state.stacks.insert(stack.id, stack);
    (state, stack_id)
}

// ---------------------------------------------------------------------
// SyncStateReader routing (phase 4 §4.1)
// ---------------------------------------------------------------------

/// The `SyncStateReader` impl replies with the engine's full persisted
/// shape — outbox and validators included, which the published `AppState`
/// deliberately omits — reflecting every previously accepted message (FIFO,
/// same durability story as the `Flush` barrier).
#[tokio::test(start_paused = true)]
async fn read_state_returns_the_post_apply_persisted_shape() {
    use taskboard_domain::SyncStateReader as _;

    let h = spawn(Spawner::default()).await;
    h.handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "backlog".into(),
            order: 1,
        })
        .await
        .expect("accepted");

    let read = h.handle.read_state().await.expect("engine reachable");
    assert_eq!(read.outbox.len(), 1, "the outbox travels in the reply");
    assert_eq!(read.stacks.len(), 1, "the accepted stack is in the reply");
    let app = h.handle.shared_state().load_full();
    assert_eq!(read.stacks, app.stacks, "memory ≡ the replied shape");
}

/// A stopped engine surfaces as the port's transient `Unavailable`, not a
/// panic and not a hang.
#[tokio::test(start_paused = true)]
async fn read_state_on_a_stopped_engine_maps_to_unavailable() {
    use taskboard_domain::SyncStateReader as _;

    let h = spawn(Spawner::default()).await;
    h.join.abort();
    // Give the loop a chance to observe the abort; either way the handle's
    // send eventually fails once the task is gone.
    let outcome = h.handle.read_state().await;
    assert!(
        matches!(outcome, Err(RepositoryError::Unavailable)),
        "a stopped engine must map to Unavailable, got {outcome:?}"
    );
}

/// A `Completed` report's validators are persisted under the engine's own
/// board binding (phase 4 decision 4) — and identical validators on the
/// next report append nothing (iff-different rule).
#[tokio::test(start_paused = true)]
async fn completed_report_persists_validators_under_the_board_binding() {
    let h = spawn(Spawner::default()).await;
    let validators = taskboard_domain::BoardPullValidators {
        boards: taskboard_domain::SyncValidators {
            etag: Some("\"b1\"".into()),
            last_modified: None,
        },
        stacks: taskboard_domain::SyncValidators {
            etag: Some("\"s1\"".into()),
            last_modified: None,
        },
        archived_stacks: taskboard_domain::SyncValidators {
            etag: Some("\"a1\"".into()),
            last_modified: None,
        },
    };
    h.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::ZERO,
            connector: taskboard_domain::test_support::test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: RemoteBoardId::deck(77),
                        title: "remote board".into(),
                        color: "00ff00".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    },
                    stacks: vec![],
                    tasks: vec![],
                    labels: vec![],
                },
            )),
            validators: validators.clone(),
            pushes: vec![],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.boards.values().any(|b| {
            b.remote == taskboard_domain::test_support::test_binding(RemoteBoardId::deck(77))
        })
    })
    .await;

    // Deterministic settle via a Flush: the batch is durable.
    h.handle.flush().await;
    let read = taskboard_domain::SyncStateReader::read_state(&h.handle)
        .await
        .expect("reachable");
    assert_eq!(
        read.validators.get(&taskboard_domain::ValidatorKey::Boards),
        Some(&validators.boards),
    );
    assert_eq!(
        read.validators.get(&taskboard_domain::ValidatorKey::Stacks(
            RemoteBoardId::deck(77)
        )),
        Some(&validators.stacks),
    );
    assert_eq!(
        read.validators
            .get(&taskboard_domain::ValidatorKey::ArchivedStacks(
                RemoteBoardId::deck(77)
            )),
        Some(&validators.archived_stacks),
    );
}

/// The report's own board owns the validator keys at ≥2 bound boards:
/// a `Completed` report for the *second* board files its validators
/// under the second board's remote id — never under the first-bound
/// board's (the pre-chunk-4 pick, which would misfile them at ≥2).
#[tokio::test(start_paused = true)]
async fn validators_file_under_the_reported_board_not_the_first_bound_one() {
    let (state, _second) = two_bound_boards();
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;

    let mut validators = etag_validators();
    validators.stacks.etag = Some("\"s9\"".into());
    validators.archived_stacks.etag = Some("\"a9\"".into());
    h.report_tx
        .send(completed_report_for(
            RemoteBoardId::deck(9),
            validators.clone(),
        ))
        .await
        .expect("report channel open");
    h.handle.flush().await;

    let read = taskboard_domain::SyncStateReader::read_state(&h.handle)
        .await
        .expect("reachable");
    assert_eq!(
        read.validators.get(&taskboard_domain::ValidatorKey::Stacks(
            RemoteBoardId::deck(9)
        )),
        Some(&validators.stacks),
        "the reported board owns the stacks key",
    );
    assert_eq!(
        read.validators
            .get(&taskboard_domain::ValidatorKey::ArchivedStacks(
                RemoteBoardId::deck(9)
            )),
        Some(&validators.archived_stacks),
    );
    assert_eq!(
        read.validators.get(&taskboard_domain::ValidatorKey::Stacks(
            RemoteBoardId::deck(7)
        )),
        None,
        "nothing misfiles under the first-bound board's remote id",
    );
}

/// One `Completed` report per board settles *each* bound board's own
/// status row — the per-board map, not a single shared phase.
#[tokio::test(start_paused = true)]
async fn per_board_reports_settle_each_bound_boards_row() {
    let (state, _second) = two_bound_boards();
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;

    for remote in [RemoteBoardId::deck(9), RemoteBoardId::deck(7)] {
        h.report_tx
            .send(completed_report_for(remote, test_validators()))
            .await
            .expect("report channel open");
    }
    eventually(&h.handle, |app| {
        app.boards.len() == 2
            && app.boards.values().all(|b| {
                app.sync.get(b.id).is_some_and(|row| {
                    row.phase == SyncPhase::Idle && row.last_success == Some(ts(T0))
                })
            })
    })
    .await;
}

/// A `Failed` report carrying completed pushes lands them (decision 3):
/// the op completes, the echo binds, the phase returns to `Idle` — and no
/// tombstoning happens for the missing snapshot.
#[allow(clippy::too_many_lines)] // the binding setup is the scenario
#[tokio::test(start_paused = true)]
async fn failed_report_with_pushes_applies_the_evidence() {
    use taskboard_domain::SyncStateReader as _;

    let h = spawn(Spawner::default()).await;
    // Bind board 77 and its stack 9 first, so the create's echo can bind.
    h.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::ZERO,
            connector: taskboard_domain::test_support::test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: RemoteBoardId::deck(77),
                        title: "remote board".into(),
                        color: "00ff00".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    },
                    stacks: vec![taskboard_domain::RemoteStack {
                        id: taskboard_domain::RemoteStackRef {
                            board: RemoteBoardId::deck(77),
                            stack: taskboard_domain::RemoteStackId::deck(9),
                        },
                        title: "backlog".into(),
                        order: 0,
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    }],
                    tasks: vec![],
                    labels: vec![],
                },
            )),
            validators: test_validators(),
            pushes: vec![],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| !app.stacks.is_empty()).await;
    h.handle.flush().await;
    let stack_id = *taskboard_domain::SyncStateReader::read_state(&h.handle)
        .await
        .expect("read")
        .stacks
        .keys()
        .next()
        .expect("adopted stack");
    let CommandOutcome::CreatedTask(task_id) = h
        .handle
        .execute(StateCommand::CreateTask {
            title: "offline draft".into(),
            stack: stack_id,
            order: 0,
        })
        .await
        .expect("accepted")
    else {
        panic!("wrong receipt");
    };
    let op_id = h
        .handle
        .read_state()
        .await
        .expect("read")
        .outbox
        .iter()
        .find(|op| matches!(op.op, taskboard_domain::LocalOp::CreateTask(id) if id == task_id))
        .map(|op| op.op_id)
        .expect("the create op is queued");

    let mut echo_card: taskboard_domain::DeckBoardSnapshot = taskboard_domain::DeckBoardSnapshot {
        board: RemoteBoard {
            id: RemoteBoardId::deck(77),
            title: "b".into(),
            color: "00ff00".into(),
            archived: false,
            deleted_at: None,
            last_modified: ts(T0),
        },
        stacks: vec![],
        tasks: vec![],
        labels: vec![],
    };
    echo_card.tasks.push(taskboard_domain::RemoteTask {
        id: taskboard_domain::RemoteCardRef {
            board: RemoteBoardId::deck(77),
            stack: taskboard_domain::RemoteStackId::deck(9),
            card: taskboard_domain::RemoteCardId::deck(42),
        },
        title: "offline draft".into(),
        description: String::new(),
        duedate: None,
        scheduled: None,
        done: None,
        stack: taskboard_domain::RemoteStackId::deck(9),
        order: 0,
        labels: std::collections::BTreeSet::new(),
        archived: false,
        last_modified: ts(T0 + 60),
        created_at: ts(T0 + 60),
    });
    let echo = echo_card.tasks.pop().expect("echo task");
    h.report_tx
        .send(SyncReport::Failed {
            duration: std::time::Duration::ZERO,
            // A real cycle that pushed names its board (the Deck actor
            // sends Some whenever pushes exist; None is the board-less
            // NoBoard skip, which carries an empty pushes vec) — the
            // row attribution keys on it (2026-11-21
            // sync-report-attribution plan §2).
            board: Some(RemoteBoardId::deck(77)),
            connector: taskboard_domain::test_support::test_connector(),
            kind: SyncErrorKind::Network,
            pushes: vec![taskboard_domain::PushOutcome {
                op: op_id,
                result: taskboard_domain::PushResult::Applied {
                    echo: Some(taskboard_domain::RemoteEcho::Task(echo)),
                },
            }],

            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");

    eventually(&h.handle, |app| {
        app.sync.aggregate().pending_ops == 0
            && app.tasks.get(&task_id).is_some_and(|t| {
                t.remote
                    == Some(taskboard_domain::RemoteCardRef {
                        board: RemoteBoardId::deck(77),
                        stack: taskboard_domain::RemoteStackId::deck(9),
                        card: taskboard_domain::RemoteCardId::deck(42),
                    })
            })
            && app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;
}

// ---------------------------------------------------------------------
// G-series: shutdown linger-drain semantics (ADR 0008)
// ---------------------------------------------------------------------

/// A failed cycle report whose ingestion flips the published phase — the
/// observable evidence that a report *landed*.
fn failed_report() -> SyncReport {
    SyncReport::Failed {
        duration: std::time::Duration::ZERO,
        board: None,
        connector: taskboard_domain::test_support::test_connector(),
        kind: SyncErrorKind::Network,
        pushes: vec![],
        read_at: ts(T0),
        features: taskboard_domain::DeckFeatures::CONSERVATIVE,
    }
}

/// G1: a report sent *after* `Shutdown` is still ingested — the drain
/// keeps landing cycle evidence instead of dropping it (the
/// duplicate-create window).
#[tokio::test(start_paused = true)]
async fn g1_shutdown_keeps_ingesting_reports() {
    // The per-board status write addresses bound boards.
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    })
    .await;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    h.report_tx
        .send(failed_report())
        .await
        .expect("channel open");

    eventually(&h.handle, |app| {
        app.sync.aggregate().phase
            == SyncPhase::Failed {
                last_error: SyncErrorKind::Network,
            }
    })
    .await;

    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure
    tokio::time::timeout(Duration::from_secs(60), h.join)
        .await
        .expect("engine exits after drain")
        .expect("clean");
}

/// G2: in drain mode `Execute` is declined with `EngineGone` and `Flush`
/// still answers promptly (the barrier never hangs).
#[tokio::test(start_paused = true)]
async fn g2_drain_declines_execute_and_answers_flush() {
    let h = harness().await;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    wait_draining(&h.handle).await;

    let declined = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "late".into(),
            order: 1,
        })
        .await;
    assert!(matches!(declined, Err(ExecuteError::EngineGone)));

    tokio::time::timeout(Duration::from_secs(60), h.handle.flush())
        .await
        .expect("drain-mode flush answers promptly");

    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure
    tokio::time::timeout(Duration::from_secs(60), h.join)
        .await
        .expect("engine exits after drain")
        .expect("clean");
}

/// G3: closing the reports channel after `Shutdown` ends the drain — the
/// engine task exits (the sync actor owns the sender, so its exit is the
/// drain's end signal).
#[tokio::test(start_paused = true)]
async fn g3_reports_close_ends_the_drain() {
    let h = harness().await;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure
    tokio::time::timeout(Duration::from_secs(60), h.join)
        .await
        .expect("drain ends when reports close")
        .expect("clean");
}

/// G4: `Shutdown` with the reports channel *already* closed exits
/// immediately — no drain that can never end.
#[tokio::test(start_paused = true)]
async fn g4_shutdown_with_reports_already_closed_exits_immediately() {
    let h = harness().await;
    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure
    // Let the engine observe the closure first (it logs and keeps
    // running as a daemon); the shutdown then drains an empty channel.
    eventually_idle(&h.handle).await;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    tokio::time::timeout(Duration::from_secs(60), h.join)
        .await
        .expect("immediate exit")
        .expect("clean");
}

/// G5: a report sent *before* `Shutdown` is ingested before the drain
/// begins (biased order: reports are drained ahead of system events).
#[tokio::test(start_paused = true)]
async fn g5_pre_shutdown_reports_ingest_before_drain() {
    // The per-board status write addresses bound boards.
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    })
    .await;
    h.report_tx
        .send(failed_report())
        .await
        .expect("channel open");
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");

    eventually(&h.handle, |app| {
        app.sync.aggregate().phase
            == SyncPhase::Failed {
                last_error: SyncErrorKind::Network,
            }
    })
    .await;

    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure
    tokio::time::timeout(Duration::from_secs(60), h.join)
        .await
        .expect("engine exits after drain")
        .expect("clean");
}

/// G6: a second `Shutdown` during the drain is ignored — idempotent, no
/// state corruption, no premature exit.
#[tokio::test(start_paused = true)]
async fn g6_second_shutdown_during_drain_is_ignored() {
    let h = harness().await;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure
    tokio::time::timeout(Duration::from_secs(60), h.join)
        .await
        .expect("engine exits after drain")
        .expect("clean");
}

/// Polls until the engine has observed the reports-channel closure
/// (observable as... nothing in state — so this waits for the *absence*
/// of an exit across a bounded window instead: the daemon contract).
async fn eventually_idle(handle: &taskboard_state::EngineHandle) {
    // The engine must still be running: a command is accepted (a no-op
    // create against an unbound board would be rejected — use flush as a
    // liveness probe instead).
    tokio::time::timeout(Duration::from_secs(60), handle.flush())
        .await
        .expect("engine still services commands after reports closed");
}

// ---------------------------------------------------------------------
// A-series: stand-alone board commands
// ---------------------------------------------------------------------

/// A13: `CreateBoard` on an empty db replies `CreatedBoard`, publishes the
/// board, and persists exactly the `UpsertBoard` (no outbox op).
#[tokio::test(start_paused = true)]
async fn a13_create_board_persists_and_publishes() {
    let repo = Arc::new(InMemoryRepository::with_state(PersistedState::default()));
    let h = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;
    let mut signals = h.handle.subscribe();
    let outcome = h
        .handle
        .execute(StateCommand::CreateBoard {
            title: "personal".into(),
            color: taskboard_domain::Color::new("3366cc"),
        })
        .await
        .expect("accepted");
    let CommandOutcome::CreatedBoard(board_id) = outcome else {
        panic!("wrong receipt: {outcome:?}");
    };
    let app = h.handle.shared_state().load_full();
    let board = &app.boards[&board_id];
    assert_eq!(board.title, "personal");
    assert_eq!(board.remote, None);
    // Exactly one upsert in the batch: no outbox op was enqueued.
    assert_eq!(repo.snapshot().outbox, [], "no outbox op was enqueued");
    assert_eq!(drain_signals(&mut signals), 1, "published");
    drop(h);
}

/// A14: `CreateBoard` always mints — a second create lands a distinct
/// board (the refusal lift; titles are not uniqueness keys).
#[tokio::test(start_paused = true)]
async fn a14_create_board_always_mints_a_distinct_board() {
    let h = harness().await;
    let outcome = h
        .handle
        .execute(StateCommand::CreateBoard {
            title: "second".into(),
            color: taskboard_domain::Color::new("000000"),
        })
        .await
        .expect("accepted");
    let CommandOutcome::CreatedBoard(second) = outcome else {
        panic!("wrong receipt: {outcome:?}");
    };
    assert!(
        h.handle.shared_state().load().boards.contains_key(&second),
        "the second board is live in the published state"
    );
    drop(h);
}

/// A15: `BindBoard` mutates the board row in memory and persistence.
#[tokio::test(start_paused = true)]
async fn a15_bind_board_sets_the_remote_binding() {
    // The harness board ships bound (the configured-install fixture);
    // the binding act itself needs an unbound one.
    let mut unbound = common::seed_bound_board_state("board");
    for board in unbound.boards.values_mut() {
        board.remote = None;
    }
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(unbound)),
        ..Spawner::default()
    })
    .await;
    let outcome = h
        .handle
        .execute(StateCommand::BindBoard {
            board: h.board_id(),
            remote: RemoteBoardId::deck(42),
            connector: taskboard_domain::test_support::test_connector(),
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::Bound { wiped_refs: 0 });
    let app = h.handle.shared_state().load_full();
    assert!(
        app.boards
            .values()
            .any(|b| b.remote
                == taskboard_domain::test_support::test_binding(RemoteBoardId::deck(42)))
    );
    drop(h);
}

/// Routing only (the semantics live in the domain corpus): `UnbindBoard`
/// executes end to end — the published state loses the binding and the
/// board's stored status row drops to the derived default — and a
/// repeat is an accepted `NoOp`.
#[tokio::test(start_paused = true)]
async fn unbind_arm_executes_publishes_and_repeats_as_noop() {
    let mut seeded = common::seed_bound_board_state("board");
    let board_id = seeded.boards.values().next().expect("one board").id;
    // A stale stored status row: the unbind must drop it (a stale
    // `Failed`/`Synced` row for an unbound board would be a lie).
    seeded.sync.set_stored(
        board_id,
        SyncPhase::Failed {
            last_error: SyncErrorKind::Network,
        },
        Some(common::ts(common::T0)),
    );
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(seeded)),
        ..Spawner::default()
    })
    .await;

    let outcome = h
        .handle
        .execute(StateCommand::UnbindBoard { board: board_id })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::Unbound { stranded_ops: 0 });

    let app = h.handle.shared_state().load_full();
    assert_eq!(app.boards[&board_id].remote, None, "binding cleared");
    let row = app.sync.get(board_id).expect("derived row");
    assert_eq!(row.phase, SyncPhase::Idle, "stored status dropped");
    assert_eq!(row.last_success, None, "stored last success dropped");

    let outcome = h
        .handle
        .execute(StateCommand::UnbindBoard { board: board_id })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::NoOp, "idempotent repeat");
    drop(h);
}

/// Routing only: `ReconcileByTitle` over a settled single-board state
/// is an accepted `NoOp` (no candidates) — the engine rides the
/// domain's plan-apply-interpret path untouched.
#[tokio::test(start_paused = true)]
async fn reconcile_arm_over_settled_state_is_noop() {
    let h = harness().await;
    let outcome = h
        .handle
        .execute(StateCommand::ReconcileByTitle {
            board: h.board_id(),
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::NoOp);
    drop(h);
}

/// A16: `MoveStack` routes end to end — `Applied`, the order change is
/// published, the sync nudge rides the enqueued op; an unchanged order
/// is an accepted `NoOp` that enqueues nothing.
#[tokio::test(start_paused = true)]
async fn a16_move_stack_routes_applies_and_nudges_iff_changed() {
    let mut h = harness().await;
    let created = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "todo".into(),
            order: 0,
        })
        .await
        .expect("accepted");
    let CommandOutcome::CreatedStack(stack_id) = created else {
        panic!("wrong receipt");
    };
    // Drain the setup's nudge + signal.
    while h.sync_in.try_recv().is_ok() {}

    let outcome = h
        .handle
        .execute(StateCommand::MoveStack {
            id: stack_id,
            order: 7,
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::Applied);
    let app = h.handle.shared_state().load_full();
    assert_eq!(app.stacks[&stack_id].order, 7);
    drop(app);
    assert!(
        h.sync_in.recv().await.is_some(),
        "an enqueued op forwards the sync nudge"
    );

    // Unchanged order: NoOp, no nudge.
    let outcome = h
        .handle
        .execute(StateCommand::MoveStack {
            id: stack_id,
            order: 7,
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::NoOp);
    assert!(h.sync_in.try_recv().is_err(), "a no-op enqueues nothing");
    drop(h);
}

// ---------------------------------------------------------------------
// WI-H: the engine survives connector death
// ---------------------------------------------------------------------

/// A detached/died sync actor drops the reports sender mid-life; the
/// engine is a daemon and must keep serving local edits (the
/// "continuing without sync" contract the WI-H detach relies on).
/// `RequestSync` afterwards answers `NoOp` — the nudge fails closed on
/// the dead channel without marking `Syncing`.
#[tokio::test(start_paused = true)]
async fn h1_engine_continues_without_sync_after_the_reports_channel_closes() {
    let h = harness().await;
    let board = h.board_id();
    // The actor is gone: its inbox receiver is gone with it.
    drop(h.sync_in);

    // The connector dies: the reports sender drops (the actor's exit).
    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure

    // Local editing keeps working: create a stack and a task.
    let stack = h
        .handle
        .execute(StateCommand::CreateStack {
            board,
            title: "backlog".into(),
            order: 1,
        })
        .await
        .expect("accepted");
    let CommandOutcome::CreatedStack(stack_id) = stack else {
        panic!("wrong receipt: {stack:?}");
    };
    let outcome = h
        .handle
        .execute(StateCommand::CreateTask {
            title: "offline edit".into(),
            stack: stack_id,
            order: 1,
        })
        .await
        .expect("accepted");
    assert!(matches!(outcome, CommandOutcome::CreatedTask(_)));

    // The sync nudge fails closed: NoOp, and the phase never lies.
    let outcome = h
        .handle
        .execute(StateCommand::RequestSync)
        .await
        .expect("the engine still answers");
    assert_eq!(outcome, CommandOutcome::NoOp);
    assert_eq!(
        h.handle.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle,
        "a dead connector must not mark the engine Syncing"
    );
}

// ---------------------------------------------------------------------
// F4: loop lifecycle + ingestion-equality negatives (#240)
// ---------------------------------------------------------------------

/// F4-01: with the command inbox and the reports channel both closed, the
/// engine stays a daemon while a system-event producer still lives — the
/// `NetworkLost` event must still be ingested into the persisted Offline
/// phase. (The mirror contract h1 pins for connector death.)
#[tokio::test(start_paused = true)]
async fn engine_stays_a_daemon_when_commands_and_reports_close() {
    // The per-board offline write addresses bound boards.
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    })
    .await;
    let Harness {
        handle,
        report_tx,
        system_tx,
        ..
    } = h;
    let state = handle.shared_state();
    drop(handle); // closes the command inbox
    drop(report_tx);

    system_tx
        .send(SystemEvent::NetworkLost)
        .expect("the engine is still a system-channel receiver");

    let deadline = Duration::from_secs(60);
    tokio::time::timeout(deadline, async {
        loop {
            if state.load_full().sync.aggregate().phase == SyncPhase::Offline {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the live engine ingests the network event after its other sources closed");
}

/// #316 / #240: with every source closed — commands, reports, and (the
/// #316 fix) the system channel's external producers — the engine task
/// joins cleanly. The mid-test execute pins that the engine serves
/// while any source lives: the exit is all-sources-closed, not
/// any-source-closed.
#[tokio::test(start_paused = true)]
async fn engine_exits_when_all_sources_close() {
    let Harness {
        handle,
        report_tx,
        system_tx,
        join,
        ..
    } = harness().await;

    drop(report_tx);
    drop(system_tx); // the last external strong sender: the channel closes

    // Commands are still open: the engine must still be serving.
    let outcome = handle
        .execute(StateCommand::CreateStack {
            board: *handle
                .shared_state()
                .load()
                .boards
                .keys()
                .next()
                .expect("one board"),
            title: "alive".into(),
            order: 1,
        })
        .await
        .expect("the engine serves while its command inbox is open");
    assert!(matches!(outcome, CommandOutcome::CreatedStack(_)));

    drop(handle); // all sources closed

    tokio::time::timeout(Duration::from_secs(60), join)
        .await
        .expect("the engine exits once every source closed")
        .expect("clean exit");
}

/// #316 (upgrade-on-send semantics): once every external producer of the
/// system channel has died, a storage failure emits nothing — the channel
/// is closed, no receiver can appear — and the loop is unaffected: the
/// engine answers the failure with `Storage`, then recovers.
#[tokio::test(start_paused = true)]
async fn storage_failed_is_silent_after_the_last_external_producer_dies() {
    let repo = Arc::new(FlakyRepository::new(1, seed_board_state("board")));
    let h = spawn(Spawner {
        repo: repo.clone() as Arc<dyn TaskRepository>,
        ..Spawner::default()
    })
    .await;
    let mut events = h.system_tx.subscribe();
    let board = h.board_id();
    drop(h.system_tx); // the last external strong sender

    let failed = h
        .handle
        .execute(StateCommand::CreateStack {
            board,
            title: "doomed".into(),
            order: 1,
        })
        .await;
    assert!(matches!(
        failed,
        Err(ExecuteError::Storage(RepositoryError::Unavailable))
    ));
    h.handle.flush().await;
    // Typed: nothing was ever delivered, and the channel is observably
    // closed (try_recv surfaces Closed only on a closed, drained
    // buffer — an arriving StorageFailed would surface Ok(..)).
    assert!(matches!(
        events.try_recv(),
        Err(tokio::sync::broadcast::error::TryRecvError::Closed)
    ));

    // The loop survived the upgrade failure: recovery still serves.
    let recovered = h
        .handle
        .execute(StateCommand::CreateStack {
            board,
            title: "after".into(),
            order: 1,
        })
        .await;
    assert!(matches!(recovered, Ok(CommandOutcome::CreatedStack(_))));
}

/// A `Completed` report's validator triple with etag-bearing keys —
/// non-default, so the first report has something to store.
fn etag_validators() -> taskboard_domain::BoardPullValidators {
    let mk = |etag: &str| taskboard_domain::SyncValidators {
        etag: Some(etag.into()),
        last_modified: None,
    };
    taskboard_domain::BoardPullValidators {
        boards: mk("\"b1\""),
        stacks: mk("\"s1\""),
        archived_stacks: mk("\"a1\""),
    }
}

/// The fixture `Completed` report: board 77, no stacks/tasks/labels,
/// etag validators, fixed `read_at` — byte-identical on every call.
/// Chunk 4's engine-side fold wiring: the sidecar evidence and the
/// probed flags pass through ingestion and land on the report's board
/// row — the published `AppState` carries the typed warning (F3's
/// engine half) without the app layer re-deriving anything.
#[tokio::test(start_paused = true)]
async fn completed_report_derives_sidecar_health_and_features_on_the_row() {
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    })
    .await;
    let evidence = taskboard_domain::AppDataEvidence::Unreadable(
        taskboard_domain::AppDataUnreadable::FormatTooNew { format: 99 },
    );
    let mut report = completed_report();
    let taskboard_domain::SyncReport::Completed {
        ref mut app_data, ..
    } = report
    else {
        unreachable!("fixture");
    };
    *app_data = evidence;
    h.report_tx.send(report).await.expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.iter().any(|(_, row)| {
            row.sidecar
                == taskboard_domain::SidecarHealth::Unreadable(
                    taskboard_domain::AppDataUnreadable::FormatTooNew { format: 99 },
                )
        })
    })
    .await;
}

fn completed_report() -> SyncReport {
    completed_report_for(RemoteBoardId::deck(77), etag_validators())
}

/// [`completed_report`] parameterized by the reported board and its
/// validators — the ≥2-boards scenarios name a non-default board.
fn completed_report_for(
    board: RemoteBoardId,
    validators: taskboard_domain::BoardPullValidators,
) -> SyncReport {
    SyncReport::Completed {
        app_data: taskboard_domain::AppDataEvidence::Absent,
        duration: std::time::Duration::ZERO,
        connector: taskboard_domain::test_support::test_connector(),
        snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
            taskboard_domain::DeckBoardSnapshot {
                board: RemoteBoard {
                    id: board,
                    title: "remote board".into(),
                    color: "00ff00".into(),
                    archived: false,
                    deleted_at: None,
                    last_modified: ts(T0),
                },
                stacks: vec![],
                tasks: vec![],
                labels: vec![],
            },
        )),
        validators,
        pushes: vec![],
        read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
        features: taskboard_domain::DeckFeatures::CONSERVATIVE,
    }
}

/// Two live boards bound to *distinct* remote boards, both tagged with
/// the engine's default connector — the ≥2-boards-per-connector shape
/// the per-board report semantics exist for. Board-id order puts
/// `first` (remote 7) ahead of `second` (remote 9): a first-bound pick
/// and the report's own board disagree exactly here.
fn two_bound_boards() -> (PersistedState, taskboard_domain::BoardId) {
    let mut state = PersistedState::default();
    for (raw, remote) in [(1_u128, 7_u64), (2, 9)] {
        let mut board = common::board("bound");
        board.id = taskboard_domain::BoardId::from(uuid::Uuid::from_u128(raw));
        board.remote = Some(taskboard_domain::RemoteBoardBinding {
            connector: taskboard_domain::ConnectorId::from("nextcloud"),
            board: RemoteBoardId::deck(remote),
        });
        state.boards.insert(board.id, board);
    }
    let second = taskboard_domain::BoardId::from(uuid::Uuid::from_u128(2));
    (state, second)
}

/// F4-02a: sending the *identical* `Completed` report a second time
/// appends nothing — the iff-differs batching means no second batch
/// reaches the repository at all (the empty-batch fast path).
#[tokio::test(start_paused = true)]
async fn identical_completed_report_appends_nothing() {
    let repo = Arc::new(RecordingRepository::seeded());
    let h = spawn(Spawner {
        repo: repo.clone() as Arc<dyn TaskRepository>,
        ..Spawner::default()
    })
    .await;

    h.report_tx
        .send(completed_report())
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.boards.values().any(|b| {
            b.remote == taskboard_domain::test_support::test_binding(RemoteBoardId::deck(77))
        }) && app.sync.aggregate().last_success == Some(ts(T0))
            && app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;
    h.handle.flush().await;

    // The identical report, then a marker report whose ingestion is the
    // settle signal (the identical report publishes nothing to wait for;
    // mpsc FIFO orders it first).
    h.report_tx
        .send(completed_report())
        .await
        .expect("report channel open");
    h.report_tx
        .send(SyncReport::Failed {
            duration: std::time::Duration::ZERO,
            board: None,
            connector: taskboard_domain::test_support::test_connector(),
            kind: SyncErrorKind::Auth,
            pushes: vec![],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase
            == SyncPhase::Failed {
                last_error: SyncErrorKind::Auth,
            }
    })
    .await;

    let batches = repo.batches();
    assert_eq!(
        batches.len(),
        2,
        "the identical report must contribute zero batches"
    );
    let first = &batches[0];
    assert_eq!(
        first
            .iter()
            .filter(|a| matches!(a, PersistenceAction::UpsertValidators(..)))
            .count(),
        3,
        "the first report stores its three validators"
    );
    assert_eq!(
        first
            .iter()
            .filter(|a| matches!(a, PersistenceAction::UpsertBoard(..)))
            .count(),
        1,
        "the first report adopts the board"
    );
    for batch in batches.iter().skip(1) {
        assert!(
            !batch
                .iter()
                .any(|a| matches!(a, PersistenceAction::UpsertValidators(..))),
            "no batch after the first may re-store validators"
        );
    }
    assert_eq!(
        batches[1].len(),
        1,
        "the marker batch is the status write alone"
    );
    assert!(matches!(
        batches[1][0],
        PersistenceAction::UpsertSyncStatus(..)
    ));
}

/// F4-02b: a subsequent `Failed` report carries the last-success stamp
/// forward instead of clearing it — the status write reads the engine's
/// carried status, not a default.
#[tokio::test(start_paused = true)]
async fn failed_report_keeps_the_last_success_stamp() {
    let h = harness().await;
    h.report_tx
        .send(completed_report())
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.aggregate().last_success == Some(ts(T0))
            && app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;
    let stamp = h
        .handle
        .shared_state()
        .load_full()
        .sync
        .aggregate()
        .last_success;

    h.report_tx
        .send(SyncReport::Failed {
            duration: std::time::Duration::ZERO,
            board: None,
            connector: taskboard_domain::test_support::test_connector(),
            kind: SyncErrorKind::Network,
            pushes: vec![],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase
            == SyncPhase::Failed {
                last_error: SyncErrorKind::Network,
            }
    })
    .await;

    assert_eq!(
        h.handle
            .shared_state()
            .load_full()
            .sync
            .aggregate()
            .last_success,
        stamp,
        "the failure verdict must not erase the last success"
    );
}

// ---------------------------------------------------------------------
// WI-J: the connector registry and attach
// ---------------------------------------------------------------------

/// Poll/receive deadline shared by the j-series (paused-time guarded).
const RECV_DEADLINE: Duration = Duration::from_secs(60);

/// Timeout-guarded receive of one nudged `SyncCommand` — the reply *is*
/// the completion signal, never a sleep.
async fn expect_nudge(rx: &mut tokio::sync::mpsc::Receiver<SyncCommand>) -> SyncCommand {
    tokio::time::timeout(RECV_DEADLINE, rx.recv())
        .await
        .expect("nudge arrives within the deadline")
        .expect("the nudged sender is live")
}

/// j1: attach registers the sender; every nudge issued *after* the ack
/// fans out through it (the ack's FIFO proof).
#[tokio::test(start_paused = true)]
async fn j1_attach_registers_the_sender_and_later_nudges_fan_out() {
    let h = harness().await;
    let (tx, mut rx) = tokio::sync::mpsc::channel::<SyncCommand>(8);

    let receipt = h.handle.attach_connector(tx).await.expect("attach ack");
    assert_eq!(receipt, taskboard_state::AttachReceipt::Attached);

    let outcome = h
        .handle
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::SyncRequested);
    assert_eq!(expect_nudge(&mut rx).await, SyncCommand::SyncNow);
}

/// j2: the standalone dead entry (receiver dropped at boot, reports
/// channel still open — the parked-sender world) prunes on the first
/// fan-out, and the registry keeps accepting entries afterwards.
#[tokio::test(start_paused = true)]
async fn j2_standalone_dead_entry_prunes_and_the_registry_keeps_working() {
    let h = harness().await;
    drop(h.sync_in);

    // Fail closed: NoOp, and no `Syncing` transient despite the open
    // reports channel (fact 4's trap, now with a parked sender).
    let outcome = h
        .handle
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::NoOp);
    assert_eq!(
        h.handle.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle
    );

    // The prune emptied the registry; it still accepts entries.
    let (tx, mut rx) = tokio::sync::mpsc::channel::<SyncCommand>(8);
    let receipt = h.handle.attach_connector(tx).await.expect("attach ack");
    assert_eq!(receipt, taskboard_state::AttachReceipt::Attached);

    let outcome = h
        .handle
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::SyncRequested);
    assert_eq!(expect_nudge(&mut rx).await, SyncCommand::SyncNow);
}

/// j3: fan-out forwards iff any send lands; `Closed` entries prune
/// lazily over both dead paths — a sender dead *after* attach (the
/// detached-actor path) and, per j2, the one dead at boot.
#[tokio::test(start_paused = true)]
async fn j3_fan_out_forwards_iff_any_send_lands_and_prunes_dead_entries() {
    let h = harness().await;
    // The boot entry is dead by construction here (j2's standalone
    // origin) and prunes on the first fan-out pass.
    drop(h.sync_in);
    let (tx_a, rx_a) = tokio::sync::mpsc::channel::<SyncCommand>(8);
    let (tx_b, mut rx_b) = tokio::sync::mpsc::channel::<SyncCommand>(8);
    h.handle.attach_connector(tx_a).await.expect("attach ack");
    h.handle.attach_connector(tx_b).await.expect("attach ack");

    // A's receiver dies after attach (the detached-actor dead path):
    // the nudge still forwards through B, and A's dead entry is pruned
    // in the same pass.
    drop(rx_a);
    let outcome = h
        .handle
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::SyncRequested);
    assert_eq!(expect_nudge(&mut rx_b).await, SyncCommand::SyncNow);

    // All dead: the registry is empty and the nudge fails closed.
    drop(rx_b);
    let outcome = h
        .handle
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::NoOp);
}

/// j4: a full connector inbox still counts as forwarded (`Full` is a
/// coalesce, not a failure) — pinned through the new fan-out, with the
/// boot entry dropped so only the full inbox can carry the outcome.
#[tokio::test(start_paused = true)]
async fn j4_full_connector_inbox_still_counts_as_forwarded() {
    let h = harness().await;
    drop(h.sync_in);
    // Capacity 1, never drained: the first nudge lands (`Ok`), the
    // second coalesces (`Full`).
    let (tx, _rx_kept) = tokio::sync::mpsc::channel::<SyncCommand>(1);
    h.handle.attach_connector(tx).await.expect("attach ack");

    let outcome = h
        .handle
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::SyncRequested);
    let outcome = h
        .handle
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::SyncRequested);
}

/// j5: attach during drain is declined typed — and the decline leaves
/// the loop's exit conditions untouched (the engine still finishes its
/// drain once the reports channel closes).
#[tokio::test(start_paused = true)]
async fn j5_attach_during_drain_is_declined_typed() {
    let h = harness().await;
    h.system_tx
        .send(SystemEvent::Shutdown)
        .expect("system live");
    wait_draining(&h.handle).await;

    let (tx, _rx) = tokio::sync::mpsc::channel::<SyncCommand>(8);
    let receipt = h.handle.attach_connector(tx).await.expect("attach ack");
    assert_eq!(receipt, taskboard_state::AttachReceipt::Draining);

    drop(h.report_tx);
    drop(h.user_data_tx); // the files actor exiting is the lane's closure
    tokio::time::timeout(RECV_DEADLINE, h.join)
        .await
        .expect("the engine drains and stops within the deadline")
        .expect("the loop exits cleanly");
}

// ---------------------------------------------------------------------
// K-series: sync counters on the published rows + engine metrics (#156/#145)
// ---------------------------------------------------------------------

/// A `Completed` report with a non-empty snapshot (two stacks, three
/// tasks, one label) and one landed push outcome.
fn counter_report(board: RemoteBoardId, duration: std::time::Duration) -> SyncReport {
    counter_report_with_read_at(board, duration, chrono::DateTime::<chrono::Utc>::MAX_UTC)
}

/// The k8 neighbourhood's stale-report twin: a `Completed` whose
/// `read_at` the test pins explicitly (#1613).
fn counter_report_with_read_at(
    board: RemoteBoardId,
    duration: std::time::Duration,
    read_at: chrono::DateTime<chrono::Utc>,
) -> SyncReport {
    SyncReport::Completed {
        app_data: taskboard_domain::AppDataEvidence::Absent,
        duration,
        connector: taskboard_domain::test_support::test_connector(),
        snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
            taskboard_domain::DeckBoardSnapshot {
                board: RemoteBoard {
                    id: board,
                    title: "remote board".into(),
                    color: "00ff00".into(),
                    archived: false,
                    deleted_at: None,
                    last_modified: ts(T0),
                },
                stacks: [0_i64, 1]
                    .into_iter()
                    .map(|i| taskboard_domain::RemoteStack {
                        id: taskboard_domain::RemoteStackRef {
                            board,
                            stack: taskboard_domain::RemoteStackId::deck(i.unsigned_abs()),
                        },
                        title: format!("col{i}"),
                        order: i,
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    })
                    .collect(),
                tasks: vec![],
                labels: vec![taskboard_domain::RemoteLabel {
                    id: taskboard_domain::RemoteLabelRef {
                        board,
                        label: taskboard_domain::RemoteLabelId::deck(5),
                    },
                    title: "bug".into(),
                    color: "ff0000".into(),
                    deleted_at: None,
                    last_modified: ts(T0),
                }],
            },
        )),
        validators: test_validators(),
        pushes: vec![taskboard_domain::PushOutcome {
            op: taskboard_domain::OpId(uuid::Uuid::from_u128(500)),
            result: taskboard_domain::PushResult::Applied { echo: None },
        }],
        read_at,
        features: taskboard_domain::DeckFeatures::CONSERVATIVE,
    }
}

fn bound_harness() -> Spawner {
    Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    }
}

/// A completed report counts its cycle, its landed push, every pulled
/// entity (the board itself included: 1 + 2 stacks + 3 tasks + 1 label —
/// here tasks are empty, so 1 + 2 + 0 + 1), and the cycle's wall duration
/// onto its board's row.
#[tokio::test(start_paused = true)]
async fn k1_a_completed_report_counts_cycle_pushes_pulls_and_duration_on_its_board() {
    let h = spawn(bound_harness()).await;
    h.report_tx
        .send(counter_report(
            RemoteBoardId::deck(42),
            std::time::Duration::from_millis(250),
        ))
        .await
        .expect("report channel open");

    eventually(&h.handle, |app| app.sync.aggregate().counters.cycles == 1).await;
    let counters = h
        .handle
        .shared_state()
        .load_full()
        .sync
        .aggregate()
        .counters;
    assert_eq!(counters.cycles, 1);
    assert_eq!(counters.pushes, 1);
    assert_eq!(counters.pulls, 4);
    assert_eq!(counters.failures, 0);
    assert_eq!(
        counters.last_cycle,
        Some(std::time::Duration::from_millis(250))
    );
}

/// The trap pin: a no-change cycle (the identical report replays to an
/// empty action batch) still counts its cycle AND still publishes — the
/// counters ride the existing ingestion wake; no new wake source.
#[tokio::test(start_paused = true)]
async fn k2_a_no_change_cycle_still_counts_and_publishes() {
    let h = spawn(bound_harness()).await;
    let mut signals = h.handle.subscribe();
    let report = counter_report(RemoteBoardId::deck(42), std::time::Duration::from_millis(5));
    h.report_tx.send(report.clone()).await.expect("open");
    eventually(&h.handle, |app| app.sync.aggregate().counters.cycles == 1).await;
    let _ = drain_signals(&mut signals);

    h.report_tx.send(report).await.expect("open");
    eventually(&h.handle, |app| app.sync.aggregate().counters.cycles == 2).await;
    let signal = tokio::time::timeout(std::time::Duration::from_secs(60), signals.recv()).await;
    assert!(
        matches!(signal, Ok(Ok(EngineSignal::StateUpdated))),
        "the counted no-change cycle must publish: got {signal:?}"
    );
}

/// A connector-wide failure (no board identity) counts the cycle, the
/// failure, and the duration on *every* board bound to the reporting
/// connector — pushes untouched.
#[tokio::test(start_paused = true)]
async fn k3_a_connector_wide_failure_counts_every_connector_board() {
    let (state, _) = two_bound_boards();
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;
    h.report_tx
        .send(SyncReport::Failed {
            connector: taskboard_domain::test_support::test_connector(),
            kind: SyncErrorKind::Network,
            pushes: vec![],
            read_at: ts(T0),
            board: None,
            duration: std::time::Duration::from_millis(100),
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");

    eventually(&h.handle, |app| {
        app.boards.len() == 2
            && app
                .boards
                .keys()
                .all(|b| app.sync.get(*b).is_some_and(|r| r.counters.cycles == 1))
    })
    .await;
    for board in h.handle.shared_state().load_full().boards.keys() {
        let counters = h
            .handle
            .shared_state()
            .load_full()
            .sync
            .get(*board)
            .unwrap()
            .counters
            .clone();
        assert_eq!(counters.cycles, 1);
        assert_eq!(counters.failures, 1);
        assert_eq!(counters.pushes, 0);
        assert_eq!(
            counters.last_cycle,
            Some(std::time::Duration::from_millis(100))
        );
    }
}

/// A board-scoped failure counts only the resolved failing board.
#[tokio::test(start_paused = true)]
async fn k4_a_board_scoped_failure_counts_only_the_failing_board() {
    let (state, second) = two_bound_boards();
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;
    // The evidence arm (board-scoped) requires push evidence: an empty
    // `pushes` is the connector-wide verdict by the ingestion's guard.
    h.report_tx
        .send(SyncReport::Failed {
            connector: taskboard_domain::test_support::test_connector(),
            kind: SyncErrorKind::Auth,
            pushes: vec![taskboard_domain::PushOutcome {
                op: taskboard_domain::OpId(uuid::Uuid::from_u128(501)),
                result: taskboard_domain::PushResult::Applied { echo: None },
            }],
            read_at: ts(T0),
            board: Some(RemoteBoardId::deck(9)),
            duration: std::time::Duration::from_millis(40),
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");

    eventually(&h.handle, |app| {
        app.sync.get(second).is_some_and(|r| r.counters.cycles == 1)
    })
    .await;
    let app = h.handle.shared_state().load_full();
    let failing = app.sync.get(second).unwrap().counters.clone();
    assert_eq!(failing.cycles, 1);
    assert_eq!(failing.failures, 1);
    assert_eq!(
        failing.last_cycle,
        Some(std::time::Duration::from_millis(40))
    );
    for (board, row) in app.sync.iter() {
        if *board != second {
            assert_eq!(
                row.counters.cycles, 0,
                "the other board's counters are untouched"
            );
        }
    }
}

/// The offline episode edge: two `NetworkLost` events inside one episode
/// count once; a restore (a cycle's evidence lands, the phase leaves
/// `Offline`) re-arms the edge for the next loss.
#[tokio::test(start_paused = true)]
async fn k5_network_lost_counts_one_episode_per_board_until_restored() {
    let h = spawn(bound_harness()).await;
    h.system_tx.send(SystemEvent::NetworkLost).expect("send");
    h.system_tx.send(SystemEvent::NetworkLost).expect("send");
    eventually(&h.handle, |app| {
        app.sync.aggregate().counters.offline_episodes == 1
    })
    .await;

    // Restore: the next report is the evidence; it moves the phase out of
    // `Offline`, re-arming the episode edge.
    h.system_tx
        .send(SystemEvent::NetworkRestored)
        .expect("send");
    h.report_tx
        .send(counter_report(
            RemoteBoardId::deck(42),
            std::time::Duration::ZERO,
        ))
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;
    h.system_tx.send(SystemEvent::NetworkLost).expect("send");
    eventually(&h.handle, |app| {
        app.sync.aggregate().counters.offline_episodes == 2
    })
    .await;
}

/// Counters are cumulative per process run: a fresh engine over the same
/// repository starts from zero by construction (the counters never enter
/// the persisted shape).
#[tokio::test(start_paused = true)]
async fn k6_counters_restart_from_zero_on_a_fresh_engine_over_the_same_repo() {
    let repo: Arc<dyn TaskRepository> = Arc::new(InMemoryRepository::with_state(
        common::seed_bound_board_state("board"),
    ));
    let first = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;
    first
        .report_tx
        .send(counter_report(
            RemoteBoardId::deck(42),
            std::time::Duration::from_millis(1),
        ))
        .await
        .expect("report channel open");
    eventually(&first.handle, |app| {
        app.sync.aggregate().counters.cycles == 1
    })
    .await;
    first.join.abort();
    drop(first);

    let second = spawn(Spawner {
        repo,
        ..Spawner::default()
    })
    .await;
    eventually(&second.handle, |app| app.boards.len() == 1).await;
    let counters = second
        .handle
        .shared_state()
        .load_full()
        .sync
        .aggregate()
        .counters;
    assert_eq!(counters.cycles, 0, "a new engine restarts from zero");
    assert_eq!(counters.last_cycle, None);
}

/// Nudges and the `Syncing` transient count no cycles — only reports do.
#[tokio::test(start_paused = true)]
async fn k7_nudges_and_mark_syncing_count_no_cycles() {
    let h = spawn(bound_harness()).await;
    let outcome = h
        .handle
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::SyncRequested);
    let counters = h
        .handle
        .shared_state()
        .load_full()
        .sync
        .aggregate()
        .counters;
    assert_eq!(counters.cycles, 0);
    assert_eq!(counters.last_cycle, None);
}

/// The handle's engine metrics: an accepted mutating command counts one
/// command and one publish signal; a semantically rejected one counts the
/// rejection. Exact snapshots — the counters are the status surface's
/// facts, never in `AppState`.
#[tokio::test(start_paused = true)]
async fn k8_the_handle_counts_commands_rejections_and_signals() {
    use taskboard_state::EngineMetricsSnapshot as Snap;

    let h = harness().await;
    h.handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "backlog".into(),
            order: 1,
        })
        .await
        .expect("accepted");
    assert_eq!(
        h.handle.metrics(),
        Snap {
            commands: 1,
            rejections: 0,
            signals: 1,
            ticks: 0,
        }
    );
    let rejected = h
        .handle
        .execute(StateCommand::CreateTask {
            title: "orphan".into(),
            stack: taskboard_domain::StackId::from(uuid::Uuid::from_u128(424_242)),
            order: 1,
        })
        .await;
    assert!(
        matches!(rejected, Err(ExecuteError::Rejected(_))),
        "an unknown stack must be a typed rejection"
    );
    assert_eq!(
        h.handle.metrics(),
        Snap {
            commands: 2,
            rejections: 1,
            signals: 1,
            ticks: 0,
        }
    );
}

// ---- The withdraw direction, folded-synced arm (R3, design D-10) --------

/// A synced dismissal folded from a `Completed` report's document lands
/// the best-effort `Withdraw` on the notifier channel — the same
/// derivation the local `DismissReminder` path uses. A relayed section
/// re-folds nothing (the fold emits newly-inserted rows only), so the
/// withdrawal is exactly one.
#[tokio::test(start_paused = true)]
#[allow(clippy::too_many_lines)] // the fixture is the length; the assertions are two
async fn folded_synced_dismissal_withdraws_the_toast() {
    use taskboard_domain::{
        AppDataDocument, AppDataEvidence, AppDataSections, DeckFeatures, DismissalEntry,
        DismissalsEntry, ReminderRuleId, RemoteCardId, RemoteCardRef, RemoteStackId,
        RemoteStackRef, dismissal_wire_key, test_support::test_connector,
    };

    const CARD: u64 = 7;
    const STACK: u64 = 5;

    // Local truth: a bound board, one bound stack, one bound task.
    let board_id = taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(1));
    let stack_id = taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(2));
    let task_id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(3));
    let mut state = seed_bound_board_state("board");
    let board = state.boards.values_mut().next().expect("one board");
    board.id = board_id;
    state.stacks.insert(
        stack_id,
        taskboard_domain::Stack {
            id: stack_id,
            remote: Some(taskboard_domain::RemoteStackRef {
                board: RemoteBoardId::deck(42),
                stack: RemoteStackId::deck(STACK),
            }),
            board: board_id,
            title: "backlog".into(),
            order: 1,
            archived: false,
            deleted: false,
            clocks: taskboard_domain::StackClocks {
                title: ts(T0),
                order: ts(T0),
                deleted: taskboard_domain::BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: None,
        },
    );
    state.tasks.insert(
        task_id,
        taskboard_domain::Task {
            id: task_id,
            remote: Some(RemoteCardRef {
                board: RemoteBoardId::deck(42),
                stack: RemoteStackId::deck(STACK),
                card: RemoteCardId::deck(CARD),
            }),
            title: "task".into(),
            description: String::new(),
            label_memberships: BTreeMap::new(),
            duedate: Some(ts(T0)),
            scheduled: None,
            done: None,
            stack: stack_id,
            order: 1,
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,

            archived: false,
            deleted: false,
            clocks: taskboard_domain::TaskClocks {
                title: ts(T0),
                description: ts(T0),
                duedate: ts(T0),
                scheduled: ts(T0),
                done: ts(T0),
                position: ts(T0),
                effort: ts(T0),
                importance: ts(T0),
                urgency: ts(T0),
                recur: ts(T0),
                kind: ts(T0),

                archived: ts(T0),
                deleted: ts(T0),
            },
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        },
    );

    let spawner = Spawner {
        repo: Arc::new(taskboard_domain::test_support::InMemoryRepository::with_state(state)),
        ..Spawner::default()
    };
    let mut h = spawn(spawner).await;

    // The synced fact: rule 0xa's occurrence at the task's due instant
    // was dismissed on another device.
    let dismissed_rule = ReminderRuleId::from(uuid::Uuid::from_u128(0xa));
    let occurrence = ts(T0);
    let evidence = AppDataEvidence::Document(Box::new(AppDataDocument {
        format: taskboard_domain::appdata::APPDATA_FORMAT,
        board: RemoteBoardId::deck(42),
        sections: AppDataSections {
            habits: None,
            habit_log: None,
            habit_events: None,
            break_rules: None,
            tasks: None,
            reminder_rules: None,
            time_entries: None,
            dismissals: Some(
                [(
                    CARD.to_string(),
                    DismissalsEntry {
                        dismissals: [(
                            dismissal_wire_key(dismissed_rule, occurrence),
                            DismissalEntry::Dismissed {
                                dismissed_at: ts(T0 - 30),
                                by: None,
                            },
                        )]
                        .into(),
                        unknown: std::collections::BTreeMap::new(),
                    },
                )]
                .into(),
            ),
            unknown: std::collections::BTreeMap::new(),
            habit_time_entries: None,
        },
        unknown: std::collections::BTreeMap::new(),
    }));

    h.report_tx
        .send(SyncReport::Completed {
            app_data: evidence,
            duration: Duration::ZERO,
            connector: test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: RemoteBoardId::deck(42),
                        title: "remote board".into(),
                        color: "00ff00".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    },
                    stacks: vec![taskboard_domain::RemoteStack {
                        id: RemoteStackRef {
                            board: RemoteBoardId::deck(42),
                            stack: RemoteStackId::deck(STACK),
                        },
                        title: "backlog".into(),
                        order: 1,
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    }],
                    tasks: vec![taskboard_domain::RemoteTask {
                        id: RemoteCardRef {
                            board: RemoteBoardId::deck(42),
                            stack: RemoteStackId::deck(STACK),
                            card: RemoteCardId::deck(CARD),
                        },
                        title: "task".into(),
                        description: String::new(),
                        duedate: Some(ts(T0)),
                        scheduled: None,
                        done: None,
                        stack: RemoteStackId::deck(STACK),
                        order: 1,
                        labels: std::collections::BTreeSet::new(),
                        archived: false,
                        last_modified: ts(T0),
                        created_at: ts(T0),
                    }],
                    labels: vec![],
                },
            )),
            validators: test_validators(),
            pushes: vec![],
            read_at: ts(T0),
            features: DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");

    eventually(&h.handle, |app| {
        app.reminders
            .dismissals
            .contains(&taskboard_domain::ReminderDismissal {
                reminder: taskboard_domain::ReminderRef::Rule(dismissed_rule),
                occurrence,
                dismissed_at: ts(T0 - 30),
            })
    })
    .await;

    // The fold landed exactly one new row, so exactly one withdrawal.
    // Bounded wait: the withdrawal follows the publish the predicate
    // above observed.
    let message = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            match h.notifications.try_recv() {
                Ok(message) => return message,
                Err(_) => tokio::time::advance(Duration::from_millis(1)).await,
            }
        }
    })
    .await
    .expect("the withdraw lands within the deadline");
    assert_eq!(
        message,
        NotifierMessage::Withdraw {
            reminder: taskboard_domain::ReminderRef::Rule(dismissed_rule),
            occurrence,
        }
    );
    assert!(
        h.notifications.try_recv().is_err(),
        "a re-folded row is not re-withdrawn"
    );
}

/// The generation signal is wall-step-immune: two `Completed` reports
/// advance `counters.cycles` monotonically even when the injected clock
/// steps *backward* between them — `last_success` honestly moves back
/// with the clock (a display fact), while the cycle count is what
/// freshness consumers may rely on.
#[tokio::test(start_paused = true)]
async fn counters_advance_across_a_backward_clock_step() {
    let clock = Arc::new(FixedClock::from_secs(T0));
    let h = spawn(Spawner {
        clock: clock.clone(),
        ..Spawner::default()
    })
    .await;

    h.report_tx
        .send(completed_report())
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.aggregate().counters.cycles == 1
            && app.sync.aggregate().last_success == Some(ts(T0))
            && app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;

    // The backward step: a wall-stamp freshness comparison would read
    // the next report's stamp as older and misreport the cycle.
    clock.advance_secs(-3_600);

    h.report_tx
        .send(completed_report())
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.aggregate().counters.cycles == 2
            && app.sync.aggregate().last_success == Some(ts(T0 - 3_600))
            && app.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;
}

// ---------------------------------------------------------------------
// DR-6/2: the day-boundary roll (the day tick) and the completion spawn
// ---------------------------------------------------------------------

/// 2026-06-15 00:00:00 UTC — the day-roll tests' logical boot instant
/// (UTC-midnight calendar: the window-date of any instant on 06-15 is
/// 06-15).
const DAY0: i64 = 1_781_481_600;

fn day(secs: i64) -> chrono::DateTime<chrono::Utc> {
    common::ts(secs)
}

fn utc_calendar() -> taskboard_domain::DayCalendar {
    taskboard_domain::DayCalendar {
        day_start_time: chrono::NaiveTime::MIN,
        offset: chrono::FixedOffset::east_opt(0).expect("zero is a valid offset"),
    }
}

fn day_roll_enabled() -> DayRollConfig {
    DayRollConfig {
        enabled: true,
        offset: utc_calendar().offset,
    }
}

/// A daily recurring rule anchored on 2026-06-01, unbounded.
fn daily_rule() -> taskboard_domain::RecurRule {
    taskboard_domain::RecurRule {
        series: taskboard_domain::SeriesId::from_uuid(uuid::Uuid::from_u128(9_000)),
        anchor: chrono::NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::recur::EveryDays::new(1).unwrap(),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
    }
}

/// A board + stack + one recurring head (scheduled/duedate per the
/// caller, both at 09:00/17:00 on `day_secs`'s date).
fn seed_series_state(scheduled: Option<i64>, duedate: Option<i64>) -> PersistedState {
    let mut state = seed_board_state("board");
    let board_id = *state.boards.keys().next().expect("one board");
    let stack_id = StackId::from_uuid(uuid::Uuid::from_u128(500));
    state.stacks.insert(
        stack_id,
        Stack {
            id: stack_id,
            remote: None,
            board: board_id,
            title: "stack".into(),
            order: 1,
            archived: false,
            deleted: false,
            clocks: StackClocks {
                title: day(DAY0),
                order: day(DAY0),
                deleted: day(DAY0),
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: None,
        },
    );
    let task_id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(600));
    state.tasks.insert(
        task_id,
        taskboard_domain::Task {
            id: task_id,
            remote: None,
            title: "recurring head".into(),
            description: String::new(),
            label_memberships: BTreeMap::new(),
            duedate: duedate.map(day),
            scheduled: scheduled.map(day),
            done: None,
            stack: stack_id,
            order: 1,
            effort: None,
            importance: None,
            urgency: None,
            recur: Some(daily_rule()),
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: taskboard_domain::TaskClocks {
                title: day(DAY0),
                description: day(DAY0),
                duedate: day(DAY0),
                scheduled: day(DAY0),
                done: day(DAY0),
                position: day(DAY0),
                effort: day(DAY0),
                importance: day(DAY0),
                urgency: day(DAY0),
                recur: day(DAY0),
                kind: day(DAY0),
                archived: day(DAY0),
                deleted: day(DAY0),
            },
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        },
    );
    state
}

fn head_task(app: &AppState) -> taskboard_domain::Task {
    app.tasks
        .values()
        .find(|t| t.recur.is_some())
        .cloned()
        .expect("the seeded recurring head")
}

/// One timer wake: the engine's tick cadence is the default snapshot's
/// 1 s, so a 31 s paused-time step lands a wake at every second within
/// the window, plus a grace step for the spawned work to settle (the
/// day-roll journeys ride the watermark's fast path, so extra quiet
/// wakes are invisible).
async fn one_wake() {
    tokio::time::advance(Duration::from_secs(31)).await;
    tokio::time::advance(Duration::from_millis(200)).await;
}

#[tokio::test(start_paused = true)]
async fn rollover_rolls_stale_heads_once() {
    // The head sits at yesterday; today's first tick rolls it to today.
    let clock = Arc::new(FixedClock::from_secs(DAY0));
    let repo = Arc::new(InMemoryRepository::with_state(seed_series_state(
        Some(DAY0 - 86_400 + 32_400),
        None,
    )));
    let h = spawn(Spawner {
        repo: repo.clone(),
        clock: clock.clone(),
        day_roll: day_roll_enabled(),
        ..Spawner::default()
    })
    .await;

    one_wake().await;
    let target = day(DAY0 + 32_400); // today 09:00 preserved
    eventually(&h.handle, |app| head_task(app).scheduled == Some(target)).await;

    // Repeated wakes within the same local day change nothing (the
    // watermark fast path): no write, no publish.
    let quiet_repo = repo.snapshot();
    let mut signals = h.handle.subscribe();
    clock.advance_secs(3_600);
    one_wake().await;
    one_wake().await;
    assert_eq!(
        repo.snapshot().tasks,
        quiet_repo.tasks,
        "the same day never rolls twice"
    );
    assert_eq!(
        drain_signals(&mut signals),
        0,
        "a watermarked day publishes nothing"
    );
}

#[tokio::test(start_paused = true)]
async fn a_quiet_day_is_a_full_no_op() {
    // The head is dated today: nothing is stale across the rollover.
    let clock = Arc::new(FixedClock::from_secs(DAY0));
    let repo = Arc::new(InMemoryRepository::with_state(seed_series_state(
        Some(DAY0 + 32_400),
        None,
    )));
    let h = spawn(Spawner {
        repo: repo.clone(),
        clock: clock.clone(),
        day_roll: day_roll_enabled(),
        ..Spawner::default()
    })
    .await;

    let mut signals = h.handle.subscribe();
    let quiet_repo = repo.snapshot();
    clock.advance_secs(3_600);
    one_wake().await;
    one_wake().await;
    assert_eq!(
        repo.snapshot().tasks,
        quiet_repo.tasks,
        "a quiet day persists nothing"
    );
    // Deadline-guarded emptiness: bounded wait, then assert no signal.
    tokio::time::timeout(Duration::from_millis(200), async {
        loop {
            assert_eq!(
                drain_signals(&mut signals),
                0,
                "a quiet day must not signal StateUpdated"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect_err("no StateUpdated arrived within the deadline");
}

#[tokio::test(start_paused = true)]
async fn boot_catchup_rolls_once_not_per_tick() {
    // A multi-day gap onto a non-member day: the weekly head rolls by
    // `roll_target`'s skip-ahead case, and later ticks stay quiet.
    let wednesday = day(1_781_654_400); // 2026-06-17 00:00 UTC
    let clock = Arc::new(FixedClock::from_secs(wednesday.timestamp()));
    let monday_09 = 1_781_514_000; // 2026-06-15 09:00 UTC (stale, a member)
    let next_monday_09 = 1_782_118_800; // 2026-06-22 09:00 UTC
    let mut state = seed_series_state(Some(monday_09), None);
    let task = state.tasks.values_mut().next().expect("the head");
    task.recur = Some(taskboard_domain::RecurRule {
        pattern: taskboard_domain::RecurPattern::Weekly {
            interval: taskboard_domain::recur::EveryWeeks::new(1).unwrap(),
            on: taskboard_domain::recur::WeekdaySet::new([chrono::Weekday::Mon]).unwrap(),
        },
        ..daily_rule()
    });
    let repo = Arc::new(InMemoryRepository::with_state(state));
    let h = spawn(Spawner {
        repo: repo.clone(),
        clock: clock.clone(),
        day_roll: day_roll_enabled(),
        ..Spawner::default()
    })
    .await;

    one_wake().await;
    eventually(&h.handle, |app| {
        head_task(app).scheduled == Some(day(next_monday_09))
    })
    .await;

    // The next local day's tick is quiet: the roll happened once.
    let quiet_repo = repo.snapshot();
    clock.advance_secs(86_400);
    one_wake().await;
    assert_eq!(repo.snapshot().tasks, quiet_repo.tasks);
}

#[tokio::test(start_paused = true)]
async fn storage_failure_defers_the_roll_until_it_heals() {
    // First tick fails: nothing rolls, `StorageFailed` fires once, and
    // the watermark did not advance — the healed next tick rolls the
    // same day.
    let clock = Arc::new(FixedClock::from_secs(DAY0));
    let repo = Arc::new(FlakyRepository::new(
        1,
        seed_series_state(Some(DAY0 - 86_400 + 32_400), None),
    ));
    let (system_tx, boot_rx) = tokio::sync::broadcast::channel::<SystemEvent>(8);
    // Subscribe before the spawn, and keep a strong sender alive: the
    // engine holds the seam only as a `WeakSender`, so the test owns the
    // channel's lifetime.
    let mut system_rx = system_tx.subscribe();
    let channel_liveness = system_tx.clone();
    let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<SyncCommand>(8);
    let (_report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
    let (notifier, _notifications) = tokio::sync::mpsc::channel::<NotifierMessage>(64);
    let (handle, _join) = spawn_state_engine(
        repo.clone(),
        Arc::new(CountingIds::new()),
        clock.clone(),
        sync_out,
        report_rx,
        system_tx,
        boot_rx,
        notifier,
        taskboard_domain::SettingsSnapshot::default(),
        day_roll_enabled(),
        None,
    )
    .await
    .expect("engine boots");
    let _keepalive = channel_liveness;

    let target = day(DAY0 + 32_400);
    one_wake().await;
    assert_ne!(
        head_task(&handle.shared_state().load()).scheduled,
        Some(target),
        "the failed batch rolled nothing"
    );
    // The failure surfaced as the shared banner signal (the edge fired
    // once for this failure epoch).
    let event = tokio::time::timeout(Duration::from_millis(200), system_rx.recv())
        .await
        .expect("an event arrived")
        .expect("channel open");
    assert!(matches!(event, SystemEvent::StorageFailed));

    // The healed next tick rolls (durable-then-advance): the watermark
    // never moved, so the retry is the same rollover.
    one_wake().await;
    eventually(&handle, |app| head_task(app).scheduled == Some(target)).await;
}

#[tokio::test(start_paused = true)]
async fn the_roll_re_arms_reminders_by_construction() {
    // A due-anchored rule on a stale head: the roll moves the due date,
    // and the next reminder tick fires the *new* occurrence instant —
    // the moved date is a new `(reminder, occurrence)` key, no reminder
    // code involved.
    let clock = Arc::new(FixedClock::from_secs(DAY0));
    let old_due = DAY0 - 2 * 86_400 + 61_200; // 2026-06-13 17:00 UTC
    let mut state = seed_series_state(None, Some(old_due));
    let rule_id = taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(700));
    let task_id = state.tasks.keys().next().copied().expect("the head");
    state.reminders.rules.insert(
        rule_id,
        taskboard_domain::ReminderRule {
            insistence: taskboard_domain::Insistence::Normal,
            id: rule_id,
            task: task_id,
            kind: taskboard_domain::ReminderKind::DueOffset(
                taskboard_domain::ReminderOffset::before(chrono::TimeDelta::try_hours(-1).unwrap())
                    .unwrap(),
            ),
            created_at: day(DAY0 - 86_400),
            updated_at: day(DAY0 - 86_400),
            by: None,
        },
    );
    let repo = Arc::new(InMemoryRepository::with_state(state));
    let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<SyncCommand>(8);
    let (_report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
    let (system_tx, system_rx) = tokio::sync::broadcast::channel::<SystemEvent>(8);
    let (notifier, _notifications) = tokio::sync::mpsc::channel::<NotifierMessage>(64);
    let (handle, _join) = spawn_state_engine(
        repo.clone(),
        Arc::new(CountingIds::new()),
        clock.clone(),
        sync_out,
        report_rx,
        system_tx,
        system_rx,
        notifier,
        SettingsSnapshot {
            reminders_enabled: true,
            tick_secs: TickSecs::new(1).expect("nonzero"),
            ..SettingsSnapshot::default()
        },
        day_roll_enabled(),
        None,
    )
    .await
    .expect("engine boots");

    // The roll lands on the first (shared) wake…
    let new_due = DAY0 + 61_200; // 2026-06-15 17:00 UTC
    eventually(&handle, |app| head_task(app).duedate == Some(day(new_due))).await;

    // …and the new occurrence (new due − 1 h) delivers on a later tick.
    let new_occurrence = day(new_due - 3_600);
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            let delivered = repo.snapshot().reminders.deliveries.iter().any(|d| {
                d.reminder == taskboard_domain::ReminderRef::Rule(rule_id)
                    && d.occurrence == new_occurrence
            });
            if delivered {
                return;
            }
            // The occurrence is due only once the logical clock passes
            // it: step the clock an hour and wake the ticks.
            clock.advance_secs(3_600);
            tokio::time::advance(Duration::from_secs(2)).await;
        }
    })
    .await
    .expect("the rolled occurrence delivered within the deadline");
    // The old occurrence delivered too (it was due before the roll and
    // fired on the first wake): both facts are keyed to their own
    // occurrence — nothing was overwritten.
    let old_occurrence = day(old_due - 3_600);
    assert!(
        repo.snapshot()
            .reminders
            .deliveries
            .iter()
            .any(
                |d| d.reminder == taskboard_domain::ReminderRef::Rule(rule_id)
                    && d.occurrence == old_occurrence
            )
    );
}

#[tokio::test(start_paused = true)]
async fn completing_a_recurring_head_spawns_over_the_live_engine() {
    // The spawn end-to-end: the receipt is the domain plan's, the whole
    // batch persists, and the published state carries the open
    // successor with the rule copied verbatim.
    let clock = Arc::new(FixedClock::from_secs(DAY0));
    let repo = Arc::new(InMemoryRepository::with_state(seed_series_state(
        Some(DAY0 + 32_400),
        Some(DAY0 + 61_200),
    )));
    let h = spawn(Spawner {
        repo: repo.clone(),
        clock: clock.clone(),
        ..Spawner::default()
    })
    .await;

    let head_id = h
        .handle
        .shared_state()
        .load()
        .tasks
        .values()
        .find(|t| t.recur.is_some())
        .expect("the seeded head")
        .id;
    let outcome = h
        .handle
        .execute(StateCommand::SetTaskDone {
            id: head_id,
            done: true,
        })
        .await
        .expect("accepted");
    assert!(matches!(outcome, CommandOutcome::Applied));

    eventually(&h.handle, |app| app.tasks.len() == 2).await;
    let app = h.handle.shared_state().load_full();
    let successor = app
        .tasks
        .values()
        .find(|t| t.id != head_id)
        .expect("the spawned successor");
    assert_eq!(successor.done, None, "the successor is open");
    assert_eq!(
        successor.recur, app.tasks[&head_id].recur,
        "the rule copies verbatim"
    );
    // Memory ≡ disk: the successor row persisted.
    assert_eq!(
        repo.snapshot().tasks.get(&successor.id).map(|t| t.done),
        Some(None),
        "the successor is durable"
    );
}

// ---- the tracker task kind (backlog round 2 chunk 4.2, #492) ------

/// A tracker task on the harness board: stack + task, converted via
/// the kind edit (the same route the surfaces drive).
async fn tracker_task(h: &Harness) -> taskboard_domain::TaskId {
    let board = h.board_id();
    let stack = match h
        .handle
        .execute(StateCommand::CreateStack {
            board,
            title: "s".into(),
            order: 1,
        })
        .await
        .expect("accepted")
    {
        CommandOutcome::CreatedStack(id) => id,
        other => panic!("wrong receipt: {other:?}"),
    };
    let task = match h
        .handle
        .execute(StateCommand::CreateTask {
            title: "meditate".into(),
            stack,
            order: 1,
        })
        .await
        .expect("accepted")
    {
        CommandOutcome::CreatedTask(id) => id,
        other => panic!("wrong receipt: {other:?}"),
    };
    h.handle
        .execute(StateCommand::UpdateTask {
            id: task,
            changes: taskboard_domain::messages::TaskChanges {
                kind: Some(Some(taskboard_domain::entities::TaskKind::Tracker)),
                ..Default::default()
            },
        })
        .await
        .expect("accepted");
    task
}

#[tokio::test(start_paused = true)]
async fn the_engine_surfaces_the_tracker_rejection_typed() {
    let h = harness().await;
    let task = tracker_task(&h).await;
    let outcome = h
        .handle
        .execute(StateCommand::SetTaskDone {
            id: task,
            done: true,
        })
        .await;
    match outcome {
        Err(taskboard_state::ExecuteError::Rejected(
            taskboard_domain::CommandError::TrackerTaskNotDoneable(got),
        )) => assert_eq!(got, task),
        other => panic!("expected typed rejection, got {other:?}"),
    }
    // Reopen intent stays the accepted no-op across the boundary.
    let outcome = h
        .handle
        .execute(StateCommand::SetTaskDone {
            id: task,
            done: false,
        })
        .await
        .expect("accepted");
    assert!(matches!(
        outcome,
        CommandOutcome::NoOp | CommandOutcome::Applied
    ));
}

/// Seeds a pre-kind state: one board, one stack, one task — everything
/// at the epoch clock, `kind: Standard` (what a fresh pre-0019 database
/// looks like hydrated).
fn pre_kind_seed_state() -> taskboard_domain::PersistedState {
    let board = taskboard_domain::BoardId::from(uuid::Uuid::from_u128(1));
    let stack = taskboard_domain::StackId::from(uuid::Uuid::from_u128(2));
    let task_id = taskboard_domain::TaskId::from(uuid::Uuid::from_u128(3));
    let ts = taskboard_domain::BoardClocks::epoch();
    let mut state = taskboard_domain::PersistedState::default();
    state.boards.insert(
        board,
        taskboard_domain::Board {
            id: board,
            remote: None,
            title: "b".into(),
            color: taskboard_domain::Color::new("0082c9"),
            archived: false,
            deleted: false,
            clocks: taskboard_domain::BoardClocks {
                title: ts,
                color: ts,
                archived: ts,
                deleted: ts,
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
            board,
            title: "s".into(),
            order: 1,
            archived: false,
            deleted: false,
            clocks: taskboard_domain::StackClocks {
                title: ts,
                order: ts,
                deleted: ts,
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: None,
        },
    );
    state.tasks.insert(
        task_id,
        taskboard_domain::Task {
            id: task_id,
            remote: None,
            title: "t".into(),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack,
            order: 1,
            label_memberships: std::collections::BTreeMap::default(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: taskboard_domain::TaskClocks {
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
        },
    );
    state
}

/// Rewinds a serialized snapshot to its pre-kind shape: strips every
/// `kind` key, wherever serde chose to nest it.
fn strip_kind_keys(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            map.remove("kind");
            for (_, v) in map.iter_mut() {
                strip_kind_keys(v);
            }
        }
        serde_json::Value::Array(items) => {
            for v in items.iter_mut() {
                strip_kind_keys(v);
            }
        }
        _ => {}
    }
}

#[test]
fn an_old_state_snapshot_without_kinds_decodes() {
    // A pre-kind snapshot JSON blob (every task/clock without the
    // `kind` keys) decodes with every task `Standard` and its kind
    // clock "never locally written" — the restart-compat pin.
    let mut blob = serde_json::to_value(pre_kind_seed_state()).expect("the snapshot serializes");
    strip_kind_keys(&mut blob);
    let decoded: taskboard_domain::PersistedState =
        serde_json::from_value(blob).expect("a pre-kind snapshot decodes");
    let task_id = taskboard_domain::TaskId::from(uuid::Uuid::from_u128(3));
    assert_eq!(
        decoded.tasks[&task_id].kind,
        taskboard_domain::entities::TaskKind::Standard
    );
    assert_eq!(
        decoded.tasks[&task_id].clocks.kind,
        taskboard_domain::BoardClocks::epoch()
    );
}

// ---- The break folds, board-level arms (#588, chunk 1.2) ----------------

/// A pulled document carrying a board-level `break-rules` row and the
/// reserved `break` dismissals entry lands in the engine state through
/// the §5b board-level fold arms: the rule adopts with the
/// fold-stamped locally-bound board, the Break-ref dismissal imports
/// without a rule-existence check (the fold-order property), and the
/// folded row withdraws the local toast through the ref-generic
/// `withdrawals_for` path. Each entry folds under its own grammar: a
/// card entry carrying adversarial `break:` keys imports nothing (the
/// per-card loop never reads the reserved entry, and its grammar
/// rejects the break form).
#[tokio::test(start_paused = true)]
#[allow(clippy::too_many_lines)] // the fixture is the length; the assertions are three
async fn break_rules_and_reserved_entry_fold_into_engine_state() {
    use taskboard_domain::{
        AppDataDocument, AppDataEvidence, AppDataSections, BREAK_DISMISSALS_ENTRY_KEY, BreakRuleId,
        DeckFeatures, DismissalEntry, DismissalsEntry, RemoteCardId, RemoteCardRef, RemoteStackId,
        RemoteStackRef, WorkThreshold, break_dismissal_wire_key, test_support::test_connector,
    };

    const CARD: u64 = 7;
    const STACK: u64 = 5;

    let board_id = taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(1));
    let stack_id = taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(2));
    let task_id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(3));
    let mut state = seed_bound_board_state("board");
    let board = state.boards.values_mut().next().expect("one board");
    board.id = board_id;
    state.stacks.insert(
        stack_id,
        taskboard_domain::Stack {
            id: stack_id,
            remote: Some(taskboard_domain::RemoteStackRef {
                board: RemoteBoardId::deck(42),
                stack: RemoteStackId::deck(STACK),
            }),
            board: board_id,
            title: "backlog".into(),
            order: 1,
            archived: false,
            deleted: false,
            clocks: taskboard_domain::StackClocks {
                title: ts(T0),
                order: ts(T0),
                deleted: taskboard_domain::BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: None,
        },
    );
    state.tasks.insert(
        task_id,
        taskboard_domain::Task {
            id: task_id,
            remote: Some(RemoteCardRef {
                board: RemoteBoardId::deck(42),
                stack: RemoteStackId::deck(STACK),
                card: RemoteCardId::deck(CARD),
            }),
            title: "task".into(),
            description: String::new(),
            label_memberships: BTreeMap::new(),
            duedate: Some(ts(T0)),
            scheduled: None,
            done: None,
            stack: stack_id,
            order: 1,
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: taskboard_domain::TaskClocks {
                title: ts(T0),
                description: ts(T0),
                duedate: ts(T0),
                scheduled: ts(T0),
                done: ts(T0),
                position: ts(T0),
                effort: ts(T0),
                importance: ts(T0),
                urgency: ts(T0),
                recur: ts(T0),
                kind: ts(T0),
                archived: ts(T0),
                deleted: ts(T0),
            },
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        },
    );

    let spawner = Spawner {
        repo: Arc::new(taskboard_domain::test_support::InMemoryRepository::with_state(state)),
        ..Spawner::default()
    };
    let mut h = spawn(spawner).await;

    // The foreign truth: rule 0xe on the shared board, its occurrence
    // dismissed on another device.
    let rule = BreakRuleId::from_uuid(uuid::Uuid::from_u128(0xe));
    let occurrence = ts(T0 + 6_000);
    let evidence = AppDataEvidence::Document(Box::new(AppDataDocument {
        format: taskboard_domain::appdata::APPDATA_FORMAT,
        board: RemoteBoardId::deck(42),
        sections: AppDataSections {
            break_rules: Some(
                [(
                    rule.as_uuid().to_string(),
                    taskboard_domain::BreakRuleEntry::Rule {
                        label: "time for a break".to_owned(),
                        threshold: WorkThreshold::try_new(
                            chrono::TimeDelta::try_seconds(1_500).unwrap(),
                        )
                        .expect("positive threshold"),
                        created: ts(T0 - 10),
                        clock: ts(T0 - 10),
                        insistence: taskboard_domain::Insistence::Alarm,
                        by: None,
                    },
                )]
                .into_iter()
                .collect(),
            ),
            dismissals: Some(
                [
                    // The adversarial card entry: break-grammar keys
                    // under a card key fold nothing (the card loop's
                    // grammar rejects the break form).
                    (
                        CARD.to_string(),
                        DismissalsEntry {
                            dismissals: [(
                                break_dismissal_wire_key(rule, occurrence),
                                DismissalEntry::Dismissed {
                                    dismissed_at: ts(T0 - 30),
                                    by: None,
                                },
                            )]
                            .into(),
                            unknown: std::collections::BTreeMap::new(),
                        },
                    ),
                    // The reserved board-level entry folds.
                    (
                        BREAK_DISMISSALS_ENTRY_KEY.to_owned(),
                        DismissalsEntry {
                            dismissals: [(
                                break_dismissal_wire_key(rule, occurrence),
                                DismissalEntry::Dismissed {
                                    dismissed_at: ts(T0 - 30),
                                    by: None,
                                },
                            )]
                            .into(),
                            unknown: std::collections::BTreeMap::new(),
                        },
                    ),
                ]
                .into_iter()
                .collect(),
            ),
            habits: None,
            habit_log: None,
            habit_events: None,
            tasks: None,
            reminder_rules: None,
            time_entries: None,
            unknown: std::collections::BTreeMap::new(),
            habit_time_entries: None,
        },
        unknown: std::collections::BTreeMap::new(),
    }));

    h.report_tx
        .send(SyncReport::Completed {
            app_data: evidence,
            duration: Duration::ZERO,
            connector: test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: RemoteBoardId::deck(42),
                        title: "remote board".into(),
                        color: "00ff00".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    },
                    stacks: vec![taskboard_domain::RemoteStack {
                        id: RemoteStackRef {
                            board: RemoteBoardId::deck(42),
                            stack: RemoteStackId::deck(STACK),
                        },
                        title: "backlog".into(),
                        order: 1,
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    }],
                    tasks: vec![taskboard_domain::RemoteTask {
                        id: RemoteCardRef {
                            board: RemoteBoardId::deck(42),
                            stack: RemoteStackId::deck(STACK),
                            card: RemoteCardId::deck(CARD),
                        },
                        title: "task".into(),
                        description: String::new(),
                        duedate: Some(ts(T0)),
                        scheduled: None,
                        done: None,
                        stack: RemoteStackId::deck(STACK),
                        order: 1,
                        labels: std::collections::BTreeSet::new(),
                        archived: false,
                        last_modified: ts(T0),
                        created_at: ts(T0),
                    }],
                    labels: vec![],
                },
            )),
            validators: test_validators(),
            pushes: vec![],
            read_at: ts(T0),
            features: DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");

    eventually(&h.handle, |app| {
        // The rule adopted with the fold-stamped board (no board rode
        // the wire).
        app.reminders.break_rules.get(&rule).is_some_and(|row| {
            row.board == board_id && row.label == "time for a break"
        }) && app
            .reminders
            .dismissals
            .contains(&taskboard_domain::ReminderDismissal {
                reminder: taskboard_domain::ReminderRef::Break(rule),
                occurrence,
                dismissed_at: ts(T0 - 30),
            })
            // The adversarial card entry folded nothing under the
            // Rule-ref grammar.
            && !app
                .reminders
                .dismissals
                .iter()
                .any(|d| matches!(d.reminder, taskboard_domain::ReminderRef::Rule(_)))
    })
    .await;

    // The folded dismissal withdraws the local toast (the ref-generic
    // withdraw direction). Bounded wait: the withdrawal follows the
    // publish the predicate above observed.
    let message = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            match h.notifications.try_recv() {
                Ok(message) => return message,
                Err(_) => tokio::time::advance(Duration::from_millis(1)).await,
            }
        }
    })
    .await
    .expect("the withdraw lands within the deadline");
    assert_eq!(
        message,
        NotifierMessage::Withdraw {
            reminder: taskboard_domain::ReminderRef::Break(rule),
            occurrence,
        }
    );
    assert!(
        h.notifications.try_recv().is_err(),
        "a re-folded row is not re-withdrawn"
    );
}

// ---------------------------------------------------------------------
// U-series — the user-data lane (DR-8 chunk 3, D-ES2/D-ES6). One
// behavior per test at the engine-thread layer only: the import fold's
// semantics are pinned in the domain, the journeys in the snapshot
// suite; these pin the *routing*: the batch grammar, the board
// machinery's silence, the no-op path, the closed-lane latch.
// ---------------------------------------------------------------------

/// A live imported entry with an explicit clock (the wire carries
/// foreign clocks; the engine stamps nothing).
fn wire_entry(id_raw: u128, text: &str, updated_secs: i64) -> ImportedReflection {
    ImportedReflection::Entry(ReflectionEntry {
        id: taskboard_domain::ReflectionId::from(uuid::Uuid::from_u128(id_raw)),
        cadence: taskboard_domain::ReviewCadence::Day,
        day: chrono::NaiveDate::from_ymd_opt(2026, 11, 5).expect("date"),
        window_start: common::ts(1_000),
        window_end: common::ts(1_000 + 86_400),
        text: text.to_owned(),
        attributes: taskboard_domain::ReflectionAttributes::default(),
        created_at: common::ts(900),
        updated_at: common::ts(updated_secs),
        deleted: false,
    })
}

/// Polls until the shared pointer is stable across two successive
/// samples — the quiescence signal for "nothing else published after
/// this point" (an idle loop never publishes spontaneously).
async fn quiesced_pointer(handle: &taskboard_state::EngineHandle) -> Arc<AppState> {
    let mut last = handle.shared_state().load_full();
    loop {
        tokio::time::sleep(Duration::from_millis(5)).await;
        let now = handle.shared_state().load_full();
        if Arc::ptr_eq(&now, &last) {
            return now;
        }
        last = now;
    }
}

/// The no-board-ops pin (D-SF11/D-ES6, one journey): an import lands in
/// the reflection home and the persistence batches carry only
/// `UpsertReflectionEntry`; the outbox, the undo journal, and the sync
/// rows are byte-identical; an absent-target tombstone materialises no
/// ghost row.
#[tokio::test(start_paused = true)]
async fn u1_import_lands_without_touching_any_board_machinery() {
    let repo = Arc::new(RecordingRepository::seeded());
    let h = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;

    let outbox_before = repo.inner_outbox();
    let journal_before = repo.inner_journal();
    let sync_before = h.handle.shared_state().load().sync.clone();

    let absent_id = uuid::Uuid::from_u128(777);
    h.user_data_tx
        .send(UserDataReport {
            journal: vec![
                wire_entry(42, "from the fleet", 5_000),
                ImportedReflection::Tombstone {
                    id: taskboard_domain::ReflectionId::from(absent_id),
                    clock: common::ts(5_001),
                },
            ],
            settings: Vec::new(),
            proofs: Vec::new(),
        })
        .await
        .expect("lane open");
    eventually(&h.handle, |app| {
        app.reflection
            .entries
            .contains_key(&taskboard_domain::ReflectionId::from(
                uuid::Uuid::from_u128(42),
            ))
    })
    .await;

    let app = h.handle.shared_state().load_full();
    // Only the entry landed; the absent-target tombstone minted nothing.
    assert_eq!(app.reflection.entries.len(), 1);
    // The batch grammar: only reflection upserts, ever.
    for batch in repo.batches() {
        assert!(
            batch
                .iter()
                .all(|a| matches!(a, PersistenceAction::UpsertReflectionEntry(_))),
            "batch: {batch:?}"
        );
    }
    // The board machinery's silence.
    assert_eq!(repo.inner_outbox(), outbox_before, "no outbox op");
    assert_eq!(repo.inner_journal(), journal_before, "no undo entry");
    assert_eq!(app.sync, sync_before, "no sync-status row");
    assert_eq!(
        app.undo,
        taskboard_domain::UndoView::derive(&repo.inner_journal()),
        "the undo projection is untouched"
    );
}

/// The no-op pin: a report whose rows are all absent-stale applies no
/// batch and publishes nothing — after a marker command's publish has
/// quiesced, the shared pointer is exactly the marker's.
#[tokio::test(start_paused = true)]
async fn u2_noop_report_writes_and_publishes_nothing() {
    let repo = Arc::new(RecordingRepository::seeded());
    let h = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;
    let reflection_before = h.handle.shared_state().load().reflection.clone();

    // Empty report, then an all-stale one for an id the home never held.
    h.user_data_tx
        .send(UserDataReport {
            journal: Vec::new(),
            settings: Vec::new(),
            proofs: Vec::new(),
        })
        .await
        .expect("lane open");
    h.user_data_tx
        .send(UserDataReport {
            journal: vec![ImportedReflection::Tombstone {
                id: taskboard_domain::ReflectionId::from(uuid::Uuid::from_u128(778)),
                clock: common::ts(5_002),
            }],
            settings: Vec::new(),
            proofs: Vec::new(),
        })
        .await
        .expect("lane open");

    // (An absent id always inserts — that is u1's journey; the stale
    // skip is the snapshot suite's u4. The no-op family here is: an
    // empty report and an absent-target tombstone.)

    // The marker: a real command publishes; wait for it to land.
    let marker = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "marker".into(),
            order: 1,
        })
        .await
        .expect("accepted");
    assert!(matches!(marker, CommandOutcome::CreatedStack(_)));
    let after_marker = quiesced_pointer(&h.handle).await;

    // Nothing after the marker published: the no-ops wrote nothing.
    let app = h.handle.shared_state().load_full();
    assert!(
        Arc::ptr_eq(&app, &after_marker),
        "no publish after the marker"
    );
    assert_eq!(app.reflection, reflection_before, "the home is untouched");
    for batch in repo.batches() {
        assert!(!batch.is_empty(), "a no-op never applies an empty batch");
    }
}

/// The D-BF3 journeys: a report carrying one setting and one proof
/// folds both homes, persists the mixed batch
/// (`UpsertRoamingSetting` + `RecordReminderDelivery`), publishes
/// once, and a replayed identical report is the full no-op (no batch
/// lands, nothing publishes).
#[tokio::test(start_paused = true)]
async fn u4_settings_and_proofs_ingest_and_replay_idempotently() {
    let repo = Arc::new(RecordingRepository::seeded());
    let h = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;

    let setting = taskboard_domain::ImportedSetting {
        value: taskboard_domain::RoamingSettingValue::DayStartTime(
            chrono::NaiveTime::from_hms_opt(5, 30, 0).expect("time"),
        ),
        clock: common::ts(5_000),
    };
    let proof = taskboard_domain::ReminderDelivery {
        reminder: taskboard_domain::ReminderRef::Rule(taskboard_domain::ReminderRuleId::from(
            uuid::Uuid::from_u128(0x2f_1a),
        )),
        occurrence: common::ts(1_000),
        delivered_at: common::ts(2_000),
    };
    h.user_data_tx
        .send(UserDataReport {
            journal: Vec::new(),
            settings: vec![setting.clone()],
            proofs: vec![proof],
        })
        .await
        .expect("lane open");
    eventually(&h.handle, |app| {
        app.roaming.0.contains_key("day_start_time")
    })
    .await;
    eventually(&h.handle, |app| !app.reminders.deliveries.is_empty()).await;

    let app = h.handle.shared_state().load_full();
    assert_eq!(
        app.roaming.0["day_start_time"].value,
        taskboard_domain::RoamingSettingValue::DayStartTime(
            chrono::NaiveTime::from_hms_opt(5, 30, 0).expect("time")
        )
    );
    // The batch grammar: exactly the two import actions, in order.
    let last = repo.batches().last().expect("a batch landed").clone();
    assert_eq!(last.len(), 2);
    assert!(matches!(
        &last[0],
        PersistenceAction::UpsertRoamingSetting(name, _)
            if name == "day_start_time"
    ));
    assert!(matches!(
        &last[1],
        PersistenceAction::RecordReminderDelivery(_)
    ));
    // The board machinery's silence (u1's law extends).
    assert!(repo.inner_outbox().is_empty(), "no outbox op");

    // The replay: an identical report is the full no-op.
    // Settle the first report so the cleared log starts quiet.
    let _settled = quiesced_pointer(&h.handle).await;
    repo.clear_batches();
    h.user_data_tx
        .send(UserDataReport {
            journal: Vec::new(),
            settings: vec![setting],
            proofs: vec![proof],
        })
        .await
        .expect("lane open");
    let marker = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "marker".into(),
            order: 1,
        })
        .await
        .expect("accepted");
    assert!(matches!(marker, CommandOutcome::CreatedStack(_)));
    let after_marker = quiesced_pointer(&h.handle).await;
    assert!(
        Arc::ptr_eq(&h.handle.shared_state().load_full(), &after_marker),
        "the replay published nothing"
    );
    // The replay contributed nothing: every batch after it carries only
    // the marker's stack op, never an import action.
    for batch in repo.batches() {
        assert!(
            batch.iter().all(|a| {
                !matches!(
                    a,
                    PersistenceAction::UpsertRoamingSetting(_, _)
                        | PersistenceAction::RecordReminderDelivery(_)
                )
            }),
            "batch: {batch:?}"
        );
    }
}

/// The latch pin: a closed user-data lane is inert, never fatal — the
/// loop keeps serving commands (and the same daemon rule holds for the
/// lane the harness dropped).
#[tokio::test(start_paused = true)]
async fn u3_closed_user_data_lane_keeps_serving_commands() {
    let mut h = harness().await;
    let (closed_tx, _) = tokio::sync::mpsc::channel::<UserDataReport>(1);
    drop(std::mem::replace(&mut h.user_data_tx, closed_tx));
    // Give the loop a chance to observe the closure, then prove it is
    // alive and serving.
    tokio::time::sleep(Duration::from_millis(20)).await;
    let outcome = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "after closure".into(),
            order: 2,
        })
        .await
        .expect("the engine still serves commands");
    assert!(matches!(outcome, CommandOutcome::CreatedStack(_)));
}

// ---------------------------------------------------------------------
// F1 author journeys
// ---------------------------------------------------------------------

/// T-JOURNEY-1 (stamping half): an engine spawned with the boot's
/// device identity stamps `Some(author)` on every clock a local command
/// advances — the whole create-set at once, then exactly the edited
/// field on an update. The authorless engine (the default fixture) is
/// pinned by the whole existing suite.
#[tokio::test(start_paused = true)]
async fn j1_authored_engine_stamps_some_on_every_local_write() {
    use taskboard_domain::ids::AuthorId;

    let author = AuthorId::from_uuid(uuid::Uuid::from_u128(0x6A_11));
    let h = spawn(Spawner {
        author: Some(author),
        ..Spawner::default()
    })
    .await;

    let board = h.board_id();
    h.handle
        .execute(StateCommand::CaptureTask {
            title: "captured".into(),
            board: Some(board),
        })
        .await
        .expect("accepted");

    eventually(&h.handle, |state| {
        state
            .tasks
            .values()
            .next()
            .is_some_and(|task| task.title == "captured")
    })
    .await;
    let state = h.handle.shared_state().load_full();
    let task = state.tasks.values().next().expect("the captured task");
    assert_eq!(
        task.authors.title,
        Some(author),
        "the identity rides the planner's stamp"
    );
    assert_eq!(
        task.authors,
        taskboard_domain::entities::TaskAuthors {
            title: Some(author),
            description: Some(author),
            duedate: Some(author),
            scheduled: Some(author),
            done: Some(author),
            position: Some(author),
            effort: Some(author),
            importance: Some(author),
            urgency: Some(author),
            recur: Some(author),
            kind: Some(author),
            archived: Some(author),
            deleted: Some(author),
        },
        "creates mint the full authored set"
    );

    // The edit leg: exactly the edited field's slot moves.
    let task_id = task.id;
    h.handle
        .execute(StateCommand::UpdateTask {
            id: task_id,
            changes: taskboard_domain::messages::TaskChanges {
                title: Some("edited".into()),
                ..Default::default()
            },
        })
        .await
        .expect("accepted");
    eventually(&h.handle, |state| {
        state
            .tasks
            .get(&task_id)
            .is_some_and(|task| task.title == "edited")
    })
    .await;
    let state = h.handle.shared_state().load_full();
    let task = state.tasks.get(&task_id).expect("still there");
    assert_eq!(task.authors.title, Some(author));
}

/// T6 — the second-claim refusal journey (D-BF5): binding a second live
/// board to a `(connector, remote)` pair another board already holds is
/// a typed refusal, and the refused claim leaves the state untouched
/// (never an overwrite, never silent).
#[tokio::test(start_paused = true)]
async fn second_claim_on_an_owned_remote_is_a_typed_refusal() {
    let mut seeded = common::seed_board_state("holder");
    let holder_id = seeded.boards.values().next().expect("one board").id;
    let claimant = taskboard_domain::entities::Board {
        id: taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(0x5ECC)),
        remote: None,
        title: "claimant".into(),
        color: taskboard_domain::Color::new("101010"),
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
    };
    let claimant_id = claimant.id;
    seeded.boards.insert(claimant_id, claimant);
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(seeded)),
        ..Spawner::default()
    })
    .await;

    let connector = taskboard_domain::test_support::test_connector();
    let outcome = h
        .handle
        .execute(StateCommand::BindBoard {
            board: holder_id,
            remote: RemoteBoardId::deck(42),
            connector: connector.clone(),
        })
        .await
        .expect("the first claim binds");
    assert_eq!(outcome, CommandOutcome::Bound { wiped_refs: 0 });

    let rejected = h
        .handle
        .execute(StateCommand::BindBoard {
            board: claimant_id,
            remote: RemoteBoardId::deck(42),
            connector,
        })
        .await
        .expect_err("the second claim refuses");
    let taskboard_state::ExecuteError::Rejected(taskboard_domain::CommandError::RemoteBoardInUse {
        remote,
        board,
    }) = &rejected
    else {
        panic!("typed second-claim refusal expected, got {rejected:?}");
    };
    assert_eq!(*remote, RemoteBoardId::deck(42));
    assert_eq!(*board, holder_id);

    // The refusal leaves the state exactly as the first claim left it.
    let app = h.handle.shared_state().load_full();
    assert_eq!(
        app.boards[&claimant_id].remote, None,
        "the refused claim never lands"
    );
    assert_eq!(
        app.boards[&holder_id].remote,
        taskboard_domain::test_support::test_binding(RemoteBoardId::deck(42)),
        "the holder keeps its binding"
    );
    drop(h);
}

/// T7 — report attribution is ownership-scoped (D-BF5): a `Completed`
/// report naming a board bound to a *different* connector is
/// structurally unresolvable — nothing merges, nothing binds.
#[tokio::test(start_paused = true)]
async fn cross_connector_report_folds_nothing() {
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(
            common::seed_bound_board_state("board"),
        )),
        ..Spawner::default()
    })
    .await;
    let before = h.handle.shared_state().load_full();

    h.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::ZERO,
            // The report names the holder's remote id through a
            // different connector: a genuinely different remote board.
            connector: taskboard_domain::ConnectorId::from("other-connector"),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: RemoteBoardId::deck(42),
                        title: "not ours".into(),
                        color: "000000".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    },
                    stacks: vec![],
                    tasks: vec![],
                    labels: vec![],
                },
            )),
            validators: common::test_validators(),
            pushes: vec![],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    // Deterministic settle: reports on the same channel are processed
    // in order, so a follow-up report from the *owning* connector that
    // observably lands proves the foreign one was already folded —
    // and the foreign board's title proves it folded nothing.
    h.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::ZERO,
            connector: taskboard_domain::test_support::test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: RemoteBoardId::deck(42),
                        title: "ours".into(),
                        color: "00ff00".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0 + 60),
                    },
                    stacks: vec![],
                    tasks: vec![],
                    labels: vec![],
                },
            )),
            validators: common::test_validators(),
            pushes: vec![],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    eventually(&h.handle, |app| {
        app.boards.values().any(|b| b.title == "ours")
    })
    .await;
    let after = h.handle.shared_state().load_full();
    // The foreign connector's report adopts its own remote (R1 — a
    // different connector is a genuinely different id space) as a
    // *separate* board; the holder is never conflated with it.
    let foreign = after
        .boards
        .values()
        .find(|b| b.title == "not ours")
        .expect("the foreign report lands under its own connector");
    assert_eq!(
        foreign.remote.as_ref().map(|b| b.connector.as_str()),
        Some("other-connector"),
        "the foreign adoption carries the foreign tag"
    );
    let holder = after
        .boards
        .values()
        .find(|b| b.title == "ours")
        .expect("the owning connector's report merged the holder");
    assert_eq!(
        holder.remote,
        taskboard_domain::test_support::test_binding(RemoteBoardId::deck(42)),
        "the holder keeps its binding: no cross-connector overwrite"
    );
    assert_eq!(after.stacks.len(), before.stacks.len());
    assert_eq!(after.tasks.len(), before.tasks.len());
    drop(h);
}

// ---------------------------------------------------------------------
// #1611 survivor kills (2026-11-29 mutation chunk). One behavior per
// test, lowest reachable layer; the A-series harness reused verbatim.
// ---------------------------------------------------------------------

/// A recording repo seeded with one bound board (deck 42) — the shape
/// the report-attribution scenarios below need.
fn bound_recording_repo() -> Arc<RecordingRepository> {
    Arc::new(RecordingRepository {
        inner: InMemoryRepository::with_state(common::seed_bound_board_state("board")),
        log: std::sync::Mutex::new(Vec::new()),
    })
}

/// The `mark_bound_syncing` true-leg: a `RequestSync` over a bound
/// board flips the row's memory-only phase to `Syncing` and publishes
/// it (mutant: the marker constant-false-s and the flip never lands).
#[tokio::test(start_paused = true)]
async fn survivor_request_sync_marks_the_bound_board_syncing() {
    let h = spawn(bound_harness()).await;
    let reply = h.handle.execute(StateCommand::RequestSync).await;
    assert!(
        matches!(reply, Ok(CommandOutcome::SyncRequested)),
        "the nudge forwards, got {reply:?}"
    );
    eventually(&h.handle, |app| {
        app.sync
            .iter()
            .any(|(_, row)| row.phase == SyncPhase::Syncing)
    })
    .await;
}

/// The `mark_bound_syncing` false-leg: over a board-less connector the
/// marker reports "nothing changed" — no repaint signal may fire
/// (mutant: constant-true publishes on every nudge).
#[tokio::test(start_paused = true)]
async fn survivor_request_sync_over_no_bound_board_publishes_nothing() {
    let h = harness().await;
    let mut signals = h.handle.subscribe();
    let reply = h.handle.execute(StateCommand::RequestSync).await;
    assert!(matches!(reply, Ok(CommandOutcome::SyncRequested)));
    h.handle.flush().await;
    assert_eq!(
        drain_signals(&mut signals),
        0,
        "nothing marked, nothing published"
    );
}

/// The `sync_status_action` carry-over: a failed verdict row keeps the
/// prior cycle's sidecar health and probed features (mutants: the
/// `sidecar`/`features` fields drop to their defaults).
#[tokio::test(start_paused = true)]
async fn survivor_failed_verdict_row_keeps_sidecar_and_features() {
    let repo = bound_recording_repo();
    let h = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;

    // Cycle one: a Completed report derives non-default sidecar health
    // and features onto the row (the F3 shape).
    let mut report = completed_report();
    {
        let taskboard_domain::SyncReport::Completed {
            ref mut app_data, ..
        } = report
        else {
            unreachable!("fixture");
        };
        *app_data = taskboard_domain::AppDataEvidence::Unreadable(
            taskboard_domain::AppDataUnreadable::FormatTooNew { format: 99 },
        );
    }
    {
        let taskboard_domain::SyncReport::Completed {
            ref mut features, ..
        } = report
        else {
            unreachable!("fixture");
        };
        // NATIVE, not the default: the carry-over must be observable
        // against `DeckFeatures::default()` (== CONSERVATIVE).
        *features = taskboard_domain::DeckFeatures::NATIVE;
    }
    h.report_tx.send(report).await.expect("report channel open");
    eventually(&h.handle, |app| {
        app.sync.iter().any(|(_, row)| {
            row.sidecar
                == taskboard_domain::SidecarHealth::Unreadable(
                    taskboard_domain::AppDataUnreadable::FormatTooNew { format: 99 },
                )
        })
    })
    .await;

    // Cycle two: a push-less failed verdict rewrites the row — the
    // carry-over is the observable contract.
    repo.clear_batches();
    h.report_tx
        .send(SyncReport::Failed {
            connector: taskboard_domain::test_support::test_connector(),
            kind: SyncErrorKind::Server,
            pushes: Vec::new(),
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            board: None,
            duration: std::time::Duration::ZERO,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    h.handle.flush().await;

    let verdict_rows: Vec<taskboard_domain::SyncStatus> = repo
        .batches()
        .iter()
        .flatten()
        .filter_map(|action| match action {
            PersistenceAction::UpsertSyncStatus(_, row) => Some(row.clone()),
            _ => None,
        })
        .collect();
    let verdict = verdict_rows
        .iter()
        .find(|row| matches!(row.phase, SyncPhase::Failed { .. }))
        .expect("the failed verdict row is persisted");
    assert!(
        matches!(verdict.phase, SyncPhase::Failed { .. }),
        "the phase flips"
    );
    assert_eq!(
        verdict.sidecar,
        taskboard_domain::SidecarHealth::Unreadable(
            taskboard_domain::AppDataUnreadable::FormatTooNew { format: 99 }
        ),
        "the sidecar health carries over"
    );
    assert_eq!(
        verdict.features,
        taskboard_domain::DeckFeatures::NATIVE,
        "the probed features carry over"
    );
}

/// The retired-binding drop guard (#1611's actor survivor): after an
/// unbind retired this binding, a stale Completed Deck cycle for it
/// must fold as nothing — no duplicate board materializes (mutant: the
/// guard is `false` and the fold mints a second board).
#[tokio::test(start_paused = true)]
async fn survivor_a_stale_deck_cycle_for_a_retired_binding_drops() {
    let h = spawn(bound_harness()).await;

    // The unbind retires the deck binding (the R9c in-process set).
    let unbound = h
        .handle
        .execute(StateCommand::UnbindBoard {
            board: h.board_id(),
        })
        .await;
    assert!(
        matches!(unbound, Ok(CommandOutcome::Unbound { .. })),
        "the unbind lands, got {unbound:?}"
    );
    h.handle.flush().await;

    // The cycle that overlapped the unbind finally lands.
    h.report_tx
        .send(counter_report(
            RemoteBoardId::deck(42),
            std::time::Duration::from_millis(5),
        ))
        .await
        .expect("report channel open");

    // Quiescence barrier: a later command publishes; after it, the
    // stale cycle's fate is settled.
    let marker = h
        .handle
        .execute(StateCommand::CreateStack {
            board: h.board_id(),
            title: "marker".into(),
            order: 1,
        })
        .await;
    assert!(marker.is_ok(), "the engine still commands");
    h.handle.flush().await;

    let after = h.handle.shared_state().load_full();
    assert_eq!(
        after.boards.len(),
        1,
        "the stale cycle minted no duplicate board"
    );
    assert!(
        after.boards.values().all(|board| board.remote.is_none()),
        "the stale cycle did not re-bind the unbound board"
    );
}

/// The drain quiescence predicate (ADR 0008): during a drain the engine
/// keeps ingesting sync reports until the *reports* lane closes — the
/// sync actor's exit is exactly when the last cycle's evidence has
/// landed (mutant: the `!` deletion exits while reports are open).
#[tokio::test(start_paused = true)]
async fn survivor_drain_keeps_ingesting_reports_until_the_lane_closes() {
    let h = spawn(bound_harness()).await;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    wait_draining(&h.handle).await;

    h.report_tx
        .send(counter_report(
            RemoteBoardId::deck(42),
            std::time::Duration::from_millis(5),
        ))
        .await
        .expect("the reports lane is still open during the drain");
    eventually(&h.handle, |app| app.sync.aggregate().counters.cycles == 1).await;

    drop(h.report_tx);
    drop(h.user_data_tx);
    tokio::time::timeout(Duration::from_secs(60), h.join)
        .await
        .expect("engine exits after the drain completes")
        .expect("clean exit");
}

/// The all-lanes-closed break predicate: closing *only* the commands
/// lane must not break the loop — reports keep ingesting (mutant: the
/// `&&`→`||` split breaks early on the commands closure alone).
#[tokio::test(start_paused = true)]
async fn survivor_closing_only_the_commands_lane_keeps_the_loop_alive() {
    let repo = bound_recording_repo();
    let Harness {
        handle,
        report_tx,
        user_data_tx,
        system_tx,
        sync_in,
        notifications,
        join,
    } = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;
    // The handle owns the commands lane's last sender; drop it (and
    // keep the system bus open — the break predicate must not fire on
    // the commands closure alone).
    drop(handle);
    drop(sync_in);
    drop(notifications);

    report_tx
        .send(counter_report(
            RemoteBoardId::deck(42),
            std::time::Duration::from_millis(5),
        ))
        .await
        .expect("the reports lane is still open");
    // The repo batch is the landing witness (the handle is gone, so the
    // published snapshot is unreachable); a deadline poll, never a sleep.
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            if !repo.batches().is_empty() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the report is ingested after the commands lane closes");

    drop(report_tx);
    drop(user_data_tx);
    drop(system_tx);
    tokio::time::timeout(Duration::from_secs(60), join)
        .await
        .expect("engine exits once every lane closes")
        .expect("clean exit");
}

/// The files-lane counter delta (#1611's `SyncCounters` survivors in the
/// files ingestion block): a Files-tagged snapshot counts the same
/// `1 + stacks + tasks + labels` pulls and the landed pushes onto its
/// board's row.
#[tokio::test(start_paused = true)]
async fn survivor_a_files_cycle_counts_pulls_and_pushes_on_its_board() {
    // The board must be files-bound for the report to resolve; the
    // fixture binds deck 42, so bind a second board files-side instead.
    let mut state = PersistedState::default();
    let mut board = common::board("files board");
    board.remote = Some(taskboard_domain::RemoteBoardBinding {
        connector: taskboard_domain::ConnectorId::from("files-sync"),
        board: RemoteBoardId::files(uuid::Uuid::from_u128(3_300)),
    });
    state.boards.insert(board.id, board);
    let repo = Arc::new(RecordingRepository {
        inner: InMemoryRepository::with_state(state),
        log: std::sync::Mutex::new(Vec::new()),
    });
    let h = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;

    let files_uuid = uuid::Uuid::from_u128(3_300);
    let files_board = RemoteBoardId::files(files_uuid);
    let label = taskboard_domain::Label {
        id: taskboard_domain::LabelId::from(uuid::Uuid::from_u128(9)),
        remote: None,
        board: taskboard_domain::BoardId::from_uuid(files_uuid),
        title: "tag".into(),
        color: taskboard_domain::Color::new("ff0000"),
        deleted: false,
        clocks: taskboard_domain::LabelClocks {
            title: common::ts(T0),
            color: common::ts(T0),
            deleted: common::ts(T0),
        },
        authors: taskboard_domain::entities::LabelAuthors::default(),
        remote_seen: None,
    };
    let snapshot = taskboard_domain::remote::FilesBoardSnapshot {
        board: files_board,
        up_to_seq: 1,
        board_row: None,
        stacks: Vec::new(),
        tasks: Vec::new(),
        labels: vec![label],
        sections: None,
    };
    h.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::from_millis(7),
            connector: taskboard_domain::ConnectorId::from("files-sync"),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Files(snapshot)),
            validators: test_validators(),
            pushes: vec![taskboard_domain::PushOutcome {
                op: taskboard_domain::OpId(uuid::Uuid::from_u128(501)),
                result: taskboard_domain::PushResult::Applied { echo: None },
            }],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");

    eventually(&h.handle, |app| app.sync.aggregate().counters.cycles == 1).await;
    let counters = h
        .handle
        .shared_state()
        .load_full()
        .sync
        .aggregate()
        .counters;
    assert_eq!(counters.pulls, 2, "1 board + 1 label");
    assert_eq!(counters.pushes, 1, "the landed push outcome");
}

/// The evidence-then-verdict leg (#1611 survivor: the `pushes` field of
/// the failed-with-pushes delta): a `Failed` report's landed pushes
/// count onto its board's row alongside the failure.
#[tokio::test(start_paused = true)]
async fn survivor_a_failed_cycle_still_counts_its_landed_pushes() {
    let h = spawn(bound_harness()).await;
    h.report_tx
        .send(SyncReport::Failed {
            connector: taskboard_domain::test_support::test_connector(),
            kind: SyncErrorKind::Server,
            pushes: vec![taskboard_domain::PushOutcome {
                op: taskboard_domain::OpId(uuid::Uuid::from_u128(600)),
                result: taskboard_domain::PushResult::Applied { echo: None },
            }],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            board: Some(RemoteBoardId::deck(42)),
            duration: std::time::Duration::from_millis(9),
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");

    eventually(&h.handle, |app| app.sync.aggregate().counters.failures == 1).await;
    let counters = h
        .handle
        .shared_state()
        .load_full()
        .sync
        .aggregate()
        .counters;
    assert_eq!(counters.pushes, 1, "the landed push evidence counts");
    assert_eq!(counters.failures, 1);
}

/// The user-data applied-counter sum (#1611 survivor: a `+`→`*` flop
/// zeroes the sum whenever any lane is empty): a settings-only report
/// lands its row even though the journal and proof lanes are empty.
#[tokio::test(start_paused = true)]
async fn survivor_a_settings_only_user_data_report_lands() {
    let repo = bound_recording_repo();
    let h = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;
    h.user_data_tx
        .send(UserDataReport {
            journal: Vec::new(),
            settings: vec![taskboard_domain::ImportedSetting {
                value: taskboard_domain::RoamingSettingValue::FocusEnabled(true),
                clock: common::ts(5_000),
            }],
            proofs: Vec::new(),
        })
        .await
        .expect("lane open");
    // The landing witness: the settings batch reaches the repo.
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            if repo
                .batches()
                .iter()
                .flatten()
                .any(|action| matches!(action, PersistenceAction::UpsertRoamingSetting(_, _)))
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the settings row lands");
}
