// SPDX-License-Identifier: MIT OR Apache-2.0
// Environment gate, not a weakened assertion: this suite drives the live
// tokio engine (timers, channel scheduling), which testing_strategy §10
// scopes out of Miri ("pure logic, serialization, and state-transition
// tests"). The transition logic it routes to is Miri-covered in the
// domain and in `core.rs`.
#![cfg_attr(miri, allow(dead_code))]
// insta itself is not Miri-clean (it opens a socketpair for its UI
// plumbing) — the S-series is environment-gated here and fully exercised
// in every native/CI gate. The engine logic beneath it IS Miri-covered
// (A-series + the domain pure suites).
//! Insta snapshot suite (S-series): the scenarios that define the
//! engine's behavioral contract. Each scenario captures the persisted
//! `PersistedState` as the whole-state disk contract, and checks the
//! published `AppState` against it structurally (memory ≡ disk) plus a
//! small memory-only tail snapshot (`{sync, last_updated}`). Insta
//! diffs read as contract changes (roadmap Phase 3 exit criterion).

use std::sync::Arc;

use taskboard_domain::ReminderKind;
use taskboard_domain::test_support::{CountingIds, InMemoryRepository};
use taskboard_domain::{
    Color, CommandOutcome, ImportedReflection, LocalOp, PushOutcome, PushResult, RedoConsent,
    ReflectionEntry, RemoteBoard, StateCommand, SyncErrorKind, SyncPhase, SyncReport, SystemEvent,
    UserDataReport,
};
use taskboard_state::DayRollConfig;

use insta::assert_yaml_snapshot;

mod common;

use common::{
    FixedClock, T0, backlog_stack, board, due_task, label, seed_board_state, stranger_task_id,
    test_validators, ts,
};
use std::collections::BTreeMap;

/// A board-bearing fake repo (no command creates boards) plus the
/// running engine over it. The clock advances one minute per message.
struct Scenario {
    handle: taskboard_state::EngineHandle,
    repo: Arc<InMemoryRepository>,
    report_tx: tokio::sync::mpsc::Sender<SyncReport>,
    /// The user-data lane's sender (the files actor's half; the U-series
    /// delivers reports through it).
    user_data_tx: tokio::sync::mpsc::Sender<UserDataReport>,
    system_tx: tokio::sync::broadcast::Sender<SystemEvent>,
    clock: Arc<FixedClock>,
}

impl Scenario {
    async fn start() -> Self {
        Self::start_with(seed_board_state("kiosk")).await
    }

    /// Stand-alone scenario: an empty db — `CreateBoard` is legal here.
    async fn start_empty() -> Self {
        Self::start_with(taskboard_domain::PersistedState::default()).await
    }

    async fn start_with(state: taskboard_domain::PersistedState) -> Self {
        let repo = Arc::new(InMemoryRepository::with_state(state));
        let clock = Arc::new(FixedClock::from_secs(T0));
        let (handle, _sync_in, report_tx, user_data_tx, system_tx, _notifications, _join) =
            crate::common::spawn_engine_with_user_data(
                repo.clone(),
                Arc::new(CountingIds::new()),
                clock.clone(),
                taskboard_domain::SettingsSnapshot::default(),
                DayRollConfig::disabled(),
                None,
            )
            .await;
        Self {
            handle,
            repo,
            report_tx,
            user_data_tx,
            system_tx,
            clock,
        }
    }

    /// A series scenario: the day-boundary roll is armed over the given
    /// persisted state and the logical clock starts at `clock_secs`
    /// (UTC-midnight calendar). The caller drives tokio's paused time
    /// for the timer wakes; `run` still steps the logical clock per
    /// command.
    async fn start_series(state: taskboard_domain::PersistedState, clock_secs: i64) -> Self {
        let repo = Arc::new(InMemoryRepository::with_state(state));
        let clock = Arc::new(FixedClock::from_secs(clock_secs));
        let (handle, _sync_in, report_tx, user_data_tx, system_tx, _notifications, _join) =
            crate::common::spawn_engine_with_user_data(
                repo.clone(),
                Arc::new(CountingIds::new()),
                clock.clone(),
                taskboard_domain::SettingsSnapshot::default(),
                DayRollConfig {
                    enabled: true,
                    offset: chrono::FixedOffset::east_opt(0).expect("zero offset"),
                },
                None,
            )
            .await;
        Self {
            handle,
            repo,
            report_tx,
            user_data_tx,
            system_tx,
            clock,
        }
    }

    /// The scenario's single board id (the seed or the minted one).
    fn board_id(&self) -> taskboard_domain::BoardId {
        *self
            .handle
            .shared_state()
            .load()
            .boards
            .keys()
            .next()
            .expect("the scenario has exactly one board")
    }

    async fn run(&mut self, command: StateCommand) -> CommandOutcome {
        self.clock.advance_secs(60);
        self.handle.execute(command).await.expect("accepted")
    }

    /// Like [`run`](Self::run), but keeps rejection results for tests
    /// that exercise them.
    async fn run_raw(
        &mut self,
        command: StateCommand,
    ) -> Result<CommandOutcome, taskboard_state::ExecuteError> {
        self.clock.advance_secs(60);
        self.handle.execute(command).await
    }

    /// The persisted whole-state contract dump stays the disk-shape
    /// defense (unexpected fields, renames, serde drift all surface
    /// here); the published half narrows to a *checked* memory ≡ disk
    /// equality plus the memory-only tail. New `AppState` fields must
    /// join the equality or the [`PublishedTail`] explicitly — nothing
    /// else covers a published-only field anymore.
    fn snap(&self, scenario: &str) {
        let app = self.handle.shared_state().load_full();
        let persisted = self.repo.snapshot();
        assert_eq!(app.boards, persisted.boards, "memory ≡ disk: boards");
        assert_eq!(app.stacks, persisted.stacks, "memory ≡ disk: stacks");
        assert_eq!(app.tasks, persisted.tasks, "memory ≡ disk: tasks");
        assert_eq!(app.labels, persisted.labels, "memory ≡ disk: labels");
        assert_eq!(
            app.reminders, persisted.reminders,
            "memory ≡ disk: reminders"
        );
        assert_eq!(app.tracking, persisted.tracking, "memory ≡ disk: tracking");
        assert_eq!(
            app.reflection, persisted.reflection,
            "memory ≡ disk: reflection"
        );
        assert_sync_stored(&app.sync, &persisted.sync);
        // The undo projection is derived from the persisted journal —
        // derive-and-compare pins the derivation (ADR 0019).
        assert_eq!(
            app.undo,
            taskboard_domain::UndoView::derive(&persisted.journal),
            "memory ≡ disk: undo projection"
        );
        let tail = PublishedTail {
            sync: &app.sync,
            undo: &app.undo,
            last_updated: app.last_updated,
        };
        // The snapshot filename is a function of the declared snapshot
        // name alone (#1163): the module-path prefix is disabled, so
        // renaming or merging this test binary never moves the corpus.
        let mut settings = insta::Settings::clone_current();
        settings.set_prepend_module_to_snapshot(false);
        settings.bind(|| {
            assert_yaml_snapshot!(format!("{scenario}_persisted_state"), &persisted);
            assert_yaml_snapshot!(format!("{scenario}_published_tail"), &tail);
        });
    }
}

/// The published half's snapshot body: the memory-only overlay
/// (`SyncStates`, with its per-row `counters`/`sidecar`/`features`) and
/// the live engine stamp. Field order matches the old published dump's
/// suffix so migrated files read as a verbatim tail.
#[derive(serde::Serialize)]
struct PublishedTail<'a> {
    sync: &'a taskboard_domain::SyncStates,
    undo: &'a taskboard_domain::UndoView,
    last_updated: Option<chrono::DateTime<chrono::Utc>>,
}

/// The stored projection of `app.sync` ≡ `persisted.sync`: equal key
/// sets and, per board, equal `phase`, `last_success`, `pending_ops`.
/// `SyncStatus.counters`/`sidecar`/`features` are deliberately excluded:
/// they are documented memory-only overlays (`taskboard-domain/src/
/// state.rs` — "Never persisted", `set_stored` never touches them), so
/// the stored side always carries their serde defaults. Excluding them
/// here is the documented projection, not a weakening — a divergence in
/// any stored field still fires.
fn assert_sync_stored(
    app: &taskboard_domain::SyncStates,
    persisted: &taskboard_domain::SyncStates,
) {
    assert_eq!(
        app.iter().count(),
        persisted.iter().count(),
        "memory ≡ disk: sync key sets differ in size"
    );
    for (board, published_row) in app.iter() {
        let stored_row = persisted
            .get(*board)
            .unwrap_or_else(|| panic!("memory ≡ disk: sync row missing on disk for {board:?}"));
        assert_eq!(
            published_row.phase, stored_row.phase,
            "memory ≡ disk: sync phase differs for {board:?}"
        );
        assert_eq!(
            published_row.last_success, stored_row.last_success,
            "memory ≡ disk: sync last_success differs for {board:?}"
        );
        assert_eq!(
            published_row.pending_ops, stored_row.pending_ops,
            "memory ≡ disk: sync pending_ops differs for {board:?}"
        );
    }
}

/// Load-bearing pin: a divergence in any stored sync field must fire
/// [`assert_sync_stored`] (one case per stored field).
#[test]
#[should_panic(expected = "memory ≡ disk: sync")]
fn assert_sync_stored_pins_a_stored_phase_divergence() {
    let board = common::board("kiosk").id;
    let mut disk = taskboard_domain::SyncStates::new();
    disk.set_stored(board, taskboard_domain::SyncPhase::Idle, None);
    let mut memory = disk.clone();
    memory.set_stored(board, taskboard_domain::SyncPhase::Offline, None);
    assert_sync_stored(&memory, &disk);
}

#[test]
#[should_panic(expected = "memory ≡ disk: sync")]
fn assert_sync_stored_pins_a_stored_last_success_divergence() {
    let board = common::board("kiosk").id;
    let mut disk = taskboard_domain::SyncStates::new();
    disk.set_stored(board, taskboard_domain::SyncPhase::Idle, None);
    let mut memory = disk.clone();
    memory.set_stored(board, taskboard_domain::SyncPhase::Idle, Some(ts(T0)));
    assert_sync_stored(&memory, &disk);
}

#[test]
#[should_panic(expected = "memory ≡ disk: sync")]
fn assert_sync_stored_pins_a_stored_pending_ops_divergence() {
    let board = common::board("kiosk").id;
    let mut disk = taskboard_domain::SyncStates::new();
    disk.set_stored(board, taskboard_domain::SyncPhase::Idle, None);
    let mut memory = disk.clone();
    // `pending_ops` is not settable via `set_stored`; the memory-side
    // overlay path (`get_mut`) is how the engine's derived depth lands.
    if let Some(row) = memory.get_mut(board) {
        row.pending_ops = 3;
    }
    assert_sync_stored(&memory, &disk);
}

/// A divergence confined to the memory-only overlays (`counters`,
/// `sidecar`, `features`) must NOT fire — that is the documented
/// projection, not a weakening.
#[test]
fn assert_sync_stored_ignores_memory_only_overlays() {
    use taskboard_domain::{DeckFeatures, SidecarHealth, SyncCounters};

    let board = common::board("kiosk").id;
    let mut disk = taskboard_domain::SyncStates::new();
    disk.set_stored(board, taskboard_domain::SyncPhase::Idle, None);
    let mut memory = disk.clone();
    if let Some(row) = memory.get_mut(board) {
        row.counters = SyncCounters {
            cycles: 7,
            ..SyncCounters::default()
        };
        row.sidecar = SidecarHealth::Healthy;
        row.features = DeckFeatures::CONSERVATIVE;
    }
    assert_sync_stored(&memory, &disk);
}

/// S1 — fresh-boot authoring: stack → task → edit → done → label →
/// assign → move → delete.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test]
async fn s1_fresh_boot_authoring() {
    let mut s = Scenario::start().await;
    let CommandOutcome::CreatedStack(stack) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "todo".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::CreatedTask(task) = s
        .run(StateCommand::CreateTask {
            title: "write report".into(),
            stack,
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::UpdateTask {
        id: task,
        changes: taskboard_domain::TaskChanges {
            title: None,
            description: Some("draft the Q4 report".into()),
            duedate: Some(Some(ts(T0 + 86_400))),
            scheduled: None,
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: None,

            archived: None,
        },
    })
    .await;
    s.run(StateCommand::SetTaskDone {
        id: task,
        done: true,
    })
    .await;
    let CommandOutcome::CreatedLabel(label) = s
        .run(StateCommand::CreateLabel {
            board: s.board_id(),
            title: "urgent".into(),
            color: Color::new("ff0000"),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::AssignLabel { task, label }).await;
    let CommandOutcome::CreatedStack(later) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "doing".into(),
            order: 2,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::MoveTask {
        id: task,
        stack: later,
        order: 9,
    })
    .await;
    // The unified move mint (ruling 39a, #1695 + #1355): the engine
    // snapshot stream's new variant coverage — the same task spliced
    // back to the first stack's gap 0 through the additive command
    // (a real cross-stack splice: the first stack keeps its rows, so
    // the aim is not the identity no-op).
    s.run(StateCommand::MoveTasksToGap {
        tasks: vec![task],
        stack,
        gap: 0,
    })
    .await;
    s.run(StateCommand::DeleteTask { id: task }).await;
    s.snap("s1");
    drop(s);
}

/// S2 — offline queue accumulation: many edits, no sync; the outbox
/// (and its derived `pending_ops`) grows with every accepted intent.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test]
async fn s2_offline_queue_accumulation() {
    let mut s = Scenario::start().await;
    let CommandOutcome::CreatedStack(stack) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "inbox".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let mut tasks = Vec::new();
    for n in 0..3 {
        let CommandOutcome::CreatedTask(task) = s
            .run(StateCommand::CreateTask {
                title: format!("task {n}"),
                stack,
                order: n,
            })
            .await
        else {
            panic!("wrong receipt");
        };
        tasks.push(task);
    }
    s.run(StateCommand::UpdateTask {
        id: tasks[0],
        changes: taskboard_domain::TaskChanges {
            title: Some("task 0 (renamed offline)".into()),
            ..Default::default()
        },
    })
    .await;
    s.run(StateCommand::SetTaskDone {
        id: tasks[1],
        done: true,
    })
    .await;
    s.snap("s2");
}

/// S3 — sync ingestion: a `Completed` report binds the board and pulls
/// remote entities in.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test(start_paused = true)]
async fn s3_sync_ingestion_binds_and_pulls() {
    let s = Scenario::start().await;
    s.clock.advance_secs(60);
    s.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::from_millis(250),
            connector: taskboard_domain::test_support::test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: taskboard_domain::RemoteBoardId::deck(77),
                        title: "kiosk".into(),
                        color: "0000ff".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    },
                    stacks: vec![taskboard_domain::RemoteStack {
                        id: taskboard_domain::RemoteStackRef {
                            board: taskboard_domain::RemoteBoardId::deck(77),
                            stack: taskboard_domain::RemoteStackId::deck(1),
                        },
                        title: "remote column".into(),
                        order: 1,
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    }],
                    tasks: vec![taskboard_domain::RemoteTask {
                        id: taskboard_domain::RemoteCardRef {
                            board: taskboard_domain::RemoteBoardId::deck(77),
                            stack: taskboard_domain::RemoteStackId::deck(1),
                            card: taskboard_domain::RemoteCardId::deck(10),
                        },
                        title: "remote card".into(),
                        description: String::new(),
                        duedate: None,
                        scheduled: None,
                        done: None,
                        stack: taskboard_domain::RemoteStackId::deck(1),
                        order: 1,
                        labels: std::collections::BTreeSet::default(),
                        archived: false,
                        last_modified: ts(T0),
                        created_at: ts(T0),
                    }],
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
    // Deterministic settle: the report is processed when the published
    // state shows the adopted board binding.
    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            let bound = s
                .handle
                .shared_state()
                .load_full()
                .boards
                .values()
                .any(|b| {
                    b.remote
                        == taskboard_domain::test_support::test_binding(
                            taskboard_domain::RemoteBoardId::deck(77),
                        )
                });
            if bound {
                break;
            }
            tokio::time::advance(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("report settles");
    s.snap("s3");
}

/// S4 — sync resolution: push outcomes complete ops (and dead-letter the
/// rejected one), draining `pending_ops`.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test(start_paused = true)]
async fn s4_sync_resolution_drains_outbox() {
    let mut s = Scenario::start().await;
    let CommandOutcome::CreatedStack(stack) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "todo".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let _task = s
        .run(StateCommand::CreateTask {
            title: "pushed".into(),
            stack,
            order: 1,
        })
        .await;
    let _label = s
        .run(StateCommand::CreateLabel {
            board: s.board_id(),
            title: "dead-lettered".into(),
            color: Color::new("000000"),
        })
        .await;

    // Read the op ids the engine enqueued (deterministic via CountingIds).
    let outbox = s.repo.snapshot().outbox;
    let push = |op: taskboard_domain::OpId, result: PushResult| PushOutcome { op, result };
    let mut pushes = Vec::new();
    for pending in &outbox {
        let result = match pending.op {
            LocalOp::CreateLabel(_) => PushResult::Rejected {
                kind: SyncErrorKind::BadRequest,
            },
            _ => PushResult::Applied { echo: None },
        };
        pushes.push(push(pending.op_id, result));
    }

    s.clock.advance_secs(60);
    s.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::from_millis(250),
            connector: taskboard_domain::test_support::test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: taskboard_domain::RemoteBoardId::deck(77),
                        title: "kiosk".into(),
                        color: "0000ff".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0 + 120),
                    },
                    stacks: vec![],
                    tasks: vec![],
                    labels: vec![],
                },
            )),
            pushes,
            validators: test_validators(),
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            if s.handle
                .shared_state()
                .load_full()
                .sync
                .aggregate()
                .last_success
                .is_some()
            {
                break;
            }
            tokio::time::advance(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("report settles");
    s.snap("s4");
}

/// S5 — rejection sequence: stale-id and no-op commands leave state and
/// outbox untouched.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test]
async fn s5_rejections_leave_state_untouched() {
    let mut s = Scenario::start().await;
    let CommandOutcome::CreatedStack(stack) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "todo".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::CreatedTask(task) = s
        .run(StateCommand::CreateTask {
            title: "real".into(),
            stack,
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let before = s.repo.snapshot();

    // Stale id: unknown task.
    let stranger = stranger_task_id();
    assert!(matches!(
        s.run_raw(StateCommand::SetTaskDone {
            id: stranger,
            done: true,
        })
        .await,
        Err(taskboard_state::ExecuteError::Rejected(
            taskboard_domain::CommandError::UnknownTask(_)
        ))
    ));
    // No-ops and rejections interleave; nothing may touch the state.
    let _ = s
        .run_raw(StateCommand::SetTaskDone {
            id: task,
            done: false,
        })
        .await
        .expect("accepted");
    assert!(matches!(
        s.run_raw(StateCommand::DeleteTask { id: stranger }).await,
        Err(taskboard_state::ExecuteError::Rejected(
            taskboard_domain::CommandError::UnknownTask(_)
        ))
    ));

    s.snap("s5");
    assert_eq!(
        s.repo.snapshot(),
        before,
        "rejections and no-ops must not touch the persisted state"
    );
}

/// S6 — network-lost/restored cycle: the phase machine's transitions.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test(start_paused = true)]
async fn s6_network_lost_restored_cycle() {
    // The offline transition addresses bound boards (C8): the scenario's
    // subject is a configured install, so it seeds the bound shape.
    let mut s = Scenario::start_with(common::seed_bound_board_state("kiosk")).await;
    let CommandOutcome::CreatedStack(_stack) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "todo".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };

    s.clock.advance_secs(60);
    s.system_tx
        .send(SystemEvent::NetworkLost)
        .expect("broadcast");
    // Deterministic settle: poll for the persisted Offline phase.
    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            if s.repo.snapshot().sync.aggregate().phase == SyncPhase::Offline {
                break;
            }
            tokio::time::advance(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("offline transition settles");

    s.clock.advance_secs(60);
    s.system_tx
        .send(SystemEvent::NetworkRestored)
        .expect("broadcast");
    // No phase change on restore; the next report fails with a typed kind.
    s.clock.advance_secs(60);
    s.report_tx
        .send(SyncReport::Failed {
            duration: std::time::Duration::from_millis(100),
            board: None,
            connector: taskboard_domain::test_support::test_connector(),
            kind: SyncErrorKind::Network,
            pushes: vec![],

            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            if s.repo.snapshot().sync.aggregate().phase
                == (SyncPhase::Failed {
                    last_error: SyncErrorKind::Network,
                })
            {
                break;
            }
            tokio::time::advance(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("failed phase settles");
    s.snap("s6");
}

/// S7 — stand-alone first run: board → stack → task authored from an
/// empty db, then `BindBoard` attaches the local board to a remote one
/// (the outbox stays queued for the connector's first cycle).
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test]
async fn s7_standalone_first_run_and_bind() {
    let mut s = Scenario::start_empty().await;
    let CommandOutcome::CreatedBoard(board) = s
        .run(StateCommand::CreateBoard {
            title: "personal".into(),
            color: Color::new("3366cc"),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    // The refusal lift: a second create mints a distinct board.
    let CommandOutcome::CreatedBoard(second_board) = s
        .run_raw(StateCommand::CreateBoard {
            title: "second".into(),
            color: Color::new("000000"),
        })
        .await
        .expect("the lift mints")
    else {
        panic!("wrong receipt");
    };
    assert_ne!(second_board, board);
    let CommandOutcome::CreatedStack(stack) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "todo".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::CreateTask {
        title: "first task".into(),
        stack,
        order: 1,
    })
    .await;
    s.run(StateCommand::BindBoard {
        board: s.board_id(),
        remote: taskboard_domain::RemoteBoardId::deck(77),
        connector: taskboard_domain::test_support::test_connector(),
        upload_local: false,
    })
    .await;
    // Rebinding to the same remote is the accepted no-op.
    let _ = s
        .run_raw(StateCommand::BindBoard {
            board: s.board_id(),
            remote: taskboard_domain::RemoteBoardId::deck(77),
            connector: taskboard_domain::test_support::test_connector(),
            upload_local: false,
        })
        .await
        .expect("accepted");
    let app = s.handle.shared_state().load_full();
    assert_eq!(
        app.boards[&board].remote,
        taskboard_domain::test_support::test_binding(taskboard_domain::RemoteBoardId::deck(77))
    );
    s.snap("s7");
    drop(s);
}

/// The bind-upload seed (#1770): one unbound board plus rows only —
/// two stacks, one label, two live tasks (one carrying the label), and
/// a habit row — the restore posture the undo retain manufactures:
/// outbox and journal empty. The rows reuse the shared fixtures'
/// builders with pinned ids (the snapshot corpus's determinism).
fn seed_populated_unbound_board_state() -> taskboard_domain::PersistedState {
    let board_id = taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(0xB0));
    let stack_id = taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(0xB1));
    let label_id = taskboard_domain::LabelId::from_uuid(uuid::Uuid::from_u128(0xB3));
    let mut board = board("restore me");
    board.id = board_id;
    board.color = Color::new("00ccff");
    let mut todo = backlog_stack(stack_id, board_id);
    todo.title = "todo".into();
    let mut doing = backlog_stack(
        taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(0xB2)),
        board_id,
    );
    doing.title = "doing".into();
    let label = label(label_id, board_id, "urgent", "ff0000");
    let mut first = due_task(
        taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(0xB4)),
        stack_id,
        None,
    );
    first.title = "first".into();
    first.label_memberships.insert(
        label_id,
        taskboard_domain::entities::MembershipState::Added { at: ts(T0) },
    );
    let mut second = due_task(
        taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(0xB5)),
        stack_id,
        None,
    );
    second.title = "second".into();
    let habit = taskboard_domain::habit::Habit {
        id: taskboard_domain::HabitId::from_uuid(uuid::Uuid::from_u128(0xB6)),
        board: board_id,
        title: "meditate".into(),
        description: String::new(),
        target: taskboard_domain::habit::HabitTarget::PerDay(
            taskboard_domain::habit::NonZeroCount::new(1).expect("non-zero"),
        ),
        order: 0,
        anchor_time: None,
        anchor_day: None,
        paused_until: None,
        scheduled_days: None,
        reminder: None,
        clocks: taskboard_domain::habit::HabitClocks::all(ts(T0)),
        continued_from: None,
        deleted: false,
        by: None,
        pause_span: None,
    };
    let mut state = taskboard_domain::PersistedState::default();
    state.boards.insert(board.id, board);
    state.stacks.insert(todo.id, todo);
    state.stacks.insert(doing.id, doing);
    state.labels.insert(label.id, label);
    state.tasks.insert(first.id, first);
    state.tasks.insert(second.id, second);
    state.habits.habits.insert(habit.id, habit);
    state
}

/// S-bind-upload (#1770): the publish posture over the restore seed —
/// `BindBoard { upload_local: true }` populates the outbox with the
/// create-class fan-out for every live descendant; the persisted state
/// pins the populated outbox and the journal entry's `upload_local:
/// true`.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test]
async fn s_bind_upload_snapshots_the_populated_outbox() {
    let mut s = Scenario::start_with(seed_populated_unbound_board_state()).await;
    s.run(StateCommand::BindBoard {
        board: s.board_id(),
        remote: taskboard_domain::RemoteBoardId::deck(77),
        connector: taskboard_domain::test_support::test_connector(),
        upload_local: true,
    })
    .await;
    s.snap("s_bind_upload");
}

/// Warm validator bundles (non-empty: the engine ignores empty bundles
/// by design — nothing reusable to store).
fn warm_validators() -> taskboard_domain::BoardPullValidators {
    let warm = taskboard_domain::SyncValidators {
        etag: Some("\"w1\"".into()),
        last_modified: Some("warm".into()),
    };
    taskboard_domain::BoardPullValidators {
        boards: warm.clone(),
        stacks: warm.clone(),
        archived_stacks: warm,
    }
}

/// S8 — board color/archive edits: each verb stamps its own field clock
/// only and converges on the single full-send `update_board` op.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test]
async fn s8_boards_color_archive() {
    let mut s = Scenario::start_empty().await;
    let CommandOutcome::CreatedBoard(_board) = s
        .run(StateCommand::CreateBoard {
            title: "personal".into(),
            color: Color::new("3366cc"),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::SetBoardColor {
        board: s.board_id(),
        color: Color::new("00c2e0"),
    })
    .await;
    // A same-color repeat is the accepted no-op (nothing persisted).
    s.run(StateCommand::SetBoardColor {
        board: s.board_id(),
        color: Color::new("00c2e0"),
    })
    .await;
    s.run(StateCommand::SetBoardArchived {
        board: s.board_id(),
        archived: true,
    })
    .await;
    s.snap("s8");
    drop(s);
}

/// S9 — board delete ceremony: the tombstone cascades to the live
/// stacks/tasks/label, cancels the doomed entities' queued ops, and
/// queues exactly one `delete_board` op.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test]
async fn s9_boards_delete_cascade() {
    let mut s = Scenario::start_empty().await;
    let CommandOutcome::CreatedBoard(board) = s
        .run(StateCommand::CreateBoard {
            title: "doomed".into(),
            color: Color::new("3366cc"),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::CreatedStack(first) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "todo".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::CreatedStack(second) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "doing".into(),
            order: 2,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    for n in 0..3 {
        s.run(StateCommand::CreateTask {
            title: format!("task {n}"),
            stack: if n == 2 { second } else { first },
            order: n,
        })
        .await;
    }
    s.run(StateCommand::CreateLabel {
        board,
        title: "urgent".into(),
        color: Color::new("ff0000"),
    })
    .await;
    // A queued op of a doomed task: the delete must cancel it.
    let outbox = s.repo.snapshot().outbox;
    let task_op = outbox
        .iter()
        .find(|o| matches!(o.op, LocalOp::CreateTask(_)))
        .expect("a queued create op");

    s.run(StateCommand::DeleteBoard { board }).await;
    // Repeat: the accepted terminal no-op.
    s.run(StateCommand::DeleteBoard { board }).await;
    let after = s.repo.snapshot();
    assert!(
        !after.outbox.iter().any(|o| o.op_id == task_op.op_id),
        "the doomed task's queued op is cancelled"
    );
    s.snap("s9");
    drop(s);
}

/// S10 — board reset: content, queued ops, validators, and reminder
/// facts clear in one bulk action; the board row and the sync status
/// survive (a bound board re-materializes from the next pull).
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test(start_paused = true)]
async fn s10_boards_reset() {
    let mut s = Scenario::start_empty().await;
    let CommandOutcome::CreatedBoard(board) = s
        .run(StateCommand::CreateBoard {
            title: "repair".into(),
            color: Color::new("3366cc"),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::CreatedStack(stack) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "todo".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::CreatedTask(task) = s
        .run(StateCommand::CreateTask {
            title: "doomed".into(),
            stack,
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::AddReminderRule {
        task,
        offset: taskboard_domain::ReminderOffset::at_due(),
        at: None,
        insistence: taskboard_domain::Insistence::Normal,
    })
    .await;
    s.run(StateCommand::BindBoard {
        board: s.board_id(),
        remote: taskboard_domain::RemoteBoardId::deck(77),
        connector: taskboard_domain::test_support::test_connector(),
        upload_local: false,
    })
    .await;
    // Warm validators: the reset must clear them (the 304 trap).
    s.clock.advance_secs(60);
    s.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::ZERO,
            connector: taskboard_domain::test_support::test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: taskboard_domain::RemoteBoardId::deck(77),
                        title: "repair".into(),
                        color: "3366cc".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    },
                    stacks: vec![],
                    tasks: vec![],
                    labels: vec![],
                },
            )),
            validators: warm_validators(),
            pushes: vec![],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            if !s.repo.snapshot().validators.is_empty() {
                break;
            }
            tokio::time::advance(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("validators settle");

    s.run(StateCommand::ResetBoard { board }).await;
    // Repeat: the accepted already-empty no-op.
    s.run(StateCommand::ResetBoard { board }).await;
    let after = s.repo.snapshot();
    assert!(
        after.stacks.is_empty()
            && after.tasks.is_empty()
            && after.labels.is_empty()
            && after.outbox.is_empty()
            && after.validators.is_empty()
            && after.reminders.rules.is_empty(),
        "the reset clears content, ops, validators, and reminder facts"
    );
    assert_eq!(after.boards.len(), 1, "the board row survives");
    s.snap("s10");
    drop(s);
}

/// S30 — first capture (#347, D-V5 v2): the unbound Inbox board, its
/// Inbox stack, and the task are minted in one batch; the board row
/// carries `remote: None` and no board op is queued — the stack + task
/// ops strand honestly until the user binds. The second capture appends
/// to the same stack (adoption, canonical-first landing).
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s30_capture_creates_the_unbound_inbox_then_appends() {
    let mut s = Scenario::start_empty().await;
    let CommandOutcome::CreatedTask(_) = s
        .run(StateCommand::CaptureTask {
            title: "first thought".into(),
            board: None,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.snap("s30a");
    s.run(StateCommand::CaptureTask {
        title: "second thought".into(),
        board: None,
    })
    .await;
    s.snap("s30b");
}

/// S31 — board-directed capture: `Some(board)` on the seeded board
/// (no Backlog) creates the Backlog appended; a second capture lands in
/// it. The seeded board stays untouched otherwise.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s31_capture_board_directed_creates_the_backlog() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    let CommandOutcome::CreatedTask(_) = s
        .run(StateCommand::CaptureTask {
            title: "triaged thought".into(),
            board: Some(board),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::CaptureTask {
        title: "second thought".into(),
        board: Some(board),
    })
    .await;
    s.snap("s31");
}

/// S32 — adoption: a live board titled exactly `Inbox` is adopted (not
/// duplicated); an *archived* one is not — a fresh unbound Inbox is
/// minted instead. The unknown board id is the one typed rejection.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s32_capture_adopts_a_live_inbox_not_an_archived_one() {
    let mut s = Scenario::start_empty().await;
    let CommandOutcome::CreatedBoard(live_inbox) = s
        .run(StateCommand::CreateBoard {
            title: "Inbox".into(),
            color: Color::new("3366cc"),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::CaptureTask {
        title: "adopted".into(),
        board: None,
    })
    .await;
    s.snap("s32a");

    // Archive the live inbox; the next capture must mint a fresh board.
    s.run(StateCommand::SetBoardArchived {
        board: live_inbox,
        archived: true,
    })
    .await;
    s.run(StateCommand::CaptureTask {
        title: "not adopted".into(),
        board: None,
    })
    .await;
    s.snap("s32b");

    // The happy path never errors — only a stranger board id does.
    let error = s
        .run_raw(StateCommand::CaptureTask {
            title: "x".into(),
            board: Some(stranger_board_id()),
        })
        .await
        .expect_err("an unknown board is the typed rejection");
    assert!(matches!(
        error,
        taskboard_state::ExecuteError::Rejected(taskboard_domain::CommandError::UnknownBoard(_))
    ));
}

/// A fired-notification seed: board + stack + a live open task with a due
/// date, one explicit rule (2 h before due, so the occurrence is in the
/// past at T0), and the delivery receipt for that occurrence — exactly
/// one active notification, no prior dismissals.
fn seed_fired_rule_state() -> taskboard_domain::PersistedState {
    use taskboard_domain::idgen::IdGenerator as _;
    use taskboard_domain::{
        PersistedState, ReminderDelivery, ReminderOffset, ReminderRef, ReminderRule, Stack,
        StackClocks, Task, TaskClocks,
    };
    let ids = CountingIds::new();
    let board = common::board("kiosk");
    let stack = Stack {
        id: ids.new_stack_id(),
        remote: None,
        board: board.id,
        title: "todo".into(),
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
    let task = Task {
        id: ids.new_task_id(),
        remote: None,
        label_memberships: std::collections::BTreeMap::new(),
        title: "fired task".into(),
        description: String::new(),
        duedate: Some(ts(T0 + 3_600)),
        scheduled: None,
        done: None,
        stack: stack.id,
        order: 1,
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: taskboard_domain::entities::TaskKind::Standard,

        archived: false,
        deleted: false,
        clocks: TaskClocks {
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
    };
    let rule = ReminderRule {
        insistence: taskboard_domain::Insistence::Normal,
        id: ids.new_reminder_rule_id(),
        task: task.id,
        kind: ReminderKind::DueOffset(
            ReminderOffset::before(chrono::TimeDelta::try_hours(-2).unwrap())
                .expect("negative offset"),
        ),
        created_at: ts(T0 - 60),
        updated_at: ts(T0 - 60),
        by: None,
    };
    let mut state = taskboard_domain::PersistedState {
        boards: [(board.id, board)].into_iter().collect(),
        stacks: [(stack.id, stack)].into_iter().collect(),
        tasks: [(task.id, task)].into_iter().collect(),
        ..PersistedState::default()
    };
    let rule_id = rule.id;
    state.reminders.rules.insert(rule.id, rule);
    state.reminders.deliveries.insert(ReminderDelivery {
        reminder: ReminderRef::Rule(rule_id),
        occurrence: ts(T0 - 3_600),
        delivered_at: ts(T0 - 3_600),
    });
    state
}

/// S34 — user dismissal (R3): the in-app Dismiss button's command
/// persists the dismissal stamped by the injected clock and queues the
/// watched task's `UpdateAppData` op (rule refs ride the synced
/// `dismissals` section via the document lane); the repeat is the
/// accepted no-op.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s34_dismiss_reminder_persists_and_repeats_as_noop() {
    let seed = seed_fired_rule_state();
    let rule_id = *seed.reminders.rules.keys().next().expect("one rule");
    let task_id = *seed.tasks.keys().next().expect("one task");
    let mut s = Scenario::start_with(seed).await;
    s.run(StateCommand::DismissReminder {
        reminder: taskboard_domain::ReminderRef::Rule(rule_id),
        occurrence: ts(T0 - 3_600),
    })
    .await;
    // Repeat: a dismissal is permanent for the occurrence.
    s.run(StateCommand::DismissReminder {
        reminder: taskboard_domain::ReminderRef::Rule(rule_id),
        occurrence: ts(T0 - 3_600),
    })
    .await;
    let persisted = s.repo.snapshot();
    assert_eq!(persisted.reminders.dismissals.len(), 1, "first write wins");
    assert!(persisted.outbox.iter().any(|op| matches!(
        op.op,
        taskboard_domain::LocalOp::UpdateAppData(t) if t == task_id
    )));
    s.snap("s34");
    drop(s);
}

/// S35 — the reopen hazard (R3.5.5): Mark Done dismisses the task's
/// currently-active occurrences as explicit rows in the same batch;
/// reopening emits nothing, and the stale occurrence stays dismissed.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s35_mark_done_dismisses_active_occurrences_reopen_does_not_resurrect() {
    let seed = seed_fired_rule_state();
    let task_id = *seed.tasks.keys().next().expect("one task");
    let mut s = Scenario::start_with(seed).await;
    s.run(StateCommand::SetTaskDone {
        id: task_id,
        done: true,
    })
    .await;
    s.snap("s35a");
    s.run(StateCommand::SetTaskDone {
        id: task_id,
        done: false,
    })
    .await;
    let persisted = s.repo.snapshot();
    assert_eq!(
        persisted.reminders.dismissals.len(),
        1,
        "the reopen emits nothing and dismisses nothing away"
    );
    s.snap("s35b");
    drop(s);
}

/// An id guaranteed absent from the state (the rejection test's target).
fn stranger_board_id() -> taskboard_domain::BoardId {
    common::stranger_board_id()
}

/// S33 — canonical-first among duplicates: two `Backlog`-titled stacks
/// on one board; board-directed capture lands in the smaller
/// `(order, id)` one.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s33_capture_lands_canonical_first_among_backlogs() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    s.run(StateCommand::CreateStack {
        board,
        title: "Backlog".into(),
        order: 5,
    })
    .await;
    s.run(StateCommand::CaptureTask {
        title: "earliest backlog".into(),
        board: Some(board),
    })
    .await;
    s.snap("s33");
}

/// S36 — the tracking surface enters the disk contract (DR-5/1): a
/// start mints the open row (s36a); a stop stamps it and a `LogTime`
/// adds a closed retroactive row (s36b). The serialized entry shape is
/// the contract chunk 2's codec must round-trip.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s36_tracking_rows_enter_the_disk_contract() {
    let mut s = Scenario::start().await;
    let CommandOutcome::CreatedStack(stack) = s
        .run(StateCommand::CreateStack {
            board: s.board_id(),
            title: "todo".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::CreatedTask(task) = s
        .run(StateCommand::CreateTask {
            title: "tracked work".into(),
            stack,
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::TrackingStarted { .. } = s
        .run(StateCommand::StartTracking {
            task,
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.snap("s36a");

    s.run(StateCommand::StopTracking).await;
    s.run(StateCommand::LogTime {
        task,
        start: ts(T0 - 86_400),
        end: ts(T0 - 79_200),
        kind: taskboard_domain::tracking::TimeEntryKind::Work,
    })
    .await;
    s.snap("s36b");
}

// ---------------------------------------------------------------------
// S39 — the reflection journey (DR-7 chunk 1): record → update →
// delete enters the disk contract. The tombstone rides the upsert
// (delete is an upsert, D-J13), and no scenario ever enqueues an
// outbox op for the family (the §3-A device-local contract).
// ---------------------------------------------------------------------

/// The serialized entry shape — stored window instants, the LWW
/// clocks, the curated flags — is the contract chunk 2's codec must
/// round-trip, and the tombstone row is the delete's whole story.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s39_reflection_rows_enter_the_disk_contract() {
    let mut s = Scenario::start().await;
    // The payload legs are gone (chunk 2, D-e3): the journal dumps the
    // command verbatim, so the s39 snapshots lose the day/window legs.
    let CommandOutcome::ReflectionRecorded { entry } = s
        .run(StateCommand::RecordReflection {
            cadence: taskboard_domain::ReviewCadence::Day,
            text: "shipped the reflection family".into(),
            mood: Some(4),
            energy: Some(2),
            flags: std::collections::BTreeSet::from([
                taskboard_domain::HealthFlag::GoodDay,
                taskboard_domain::HealthFlag::PoorSleep,
            ]),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.snap("s39a");

    s.run(StateCommand::UpdateReflection {
        id: entry.id,
        text: Some("shipped it, and fixed the flake".into()),
        mood: Some(None),
        energy: None,
        flags_add: std::collections::BTreeSet::from([taskboard_domain::HealthFlag::Cramps]),
        flags_remove: std::collections::BTreeSet::from([taskboard_domain::HealthFlag::PoorSleep]),
    })
    .await;
    s.snap("s39b");

    s.run(StateCommand::DeleteReflection { id: entry.id }).await;
    s.snap("s39c");
}

// ---------------------------------------------------------------------
// S37/S38 — the recurring series materialization (DR-6/2): the
// completion spawn (s37a–c) and the day-boundary roll (s38a–c) enter
// the disk contract. Existing scenarios are untouched: the roll
// scenarios opt in via their own fixture, and every other scenario's
// `taskboard_domain::SettingsSnapshot::default()` + disabled day roll never arms the
// timer.
// ---------------------------------------------------------------------

/// The series tests' boot instant: 2026-06-15 00:00:00 UTC.
const SERIES_T0: i64 = 1_781_481_600;

fn daily_rule(bound: taskboard_domain::RecurBound) -> taskboard_domain::RecurRule {
    taskboard_domain::RecurRule {
        series: taskboard_domain::SeriesId::from_uuid(uuid::Uuid::from_u128(9_000)),
        anchor: chrono::NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::recur::EveryDays::new(1).unwrap(),
        },
        bound,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    }
}

/// A persisted board + stack + recurring head (with one label, one
/// reminder rule, and the mute flag) + a live label entity.
/// The series head's reminder rule: 30m before due, stamped at the
/// series instant minus an hour.
fn series_rule(
    rule_id: taskboard_domain::ReminderRuleId,
    task_id: taskboard_domain::TaskId,
) -> taskboard_domain::ReminderRule {
    taskboard_domain::ReminderRule {
        insistence: taskboard_domain::Insistence::Normal,
        id: rule_id,
        task: task_id,
        kind: taskboard_domain::ReminderKind::DueOffset(
            taskboard_domain::ReminderOffset::before(chrono::TimeDelta::try_minutes(-30).unwrap())
                .unwrap(),
        ),
        created_at: ts(SERIES_T0 - 3_600),
        updated_at: ts(SERIES_T0 - 3_600),
        by: None,
    }
}

fn seed_series_state(
    scheduled: Option<i64>,
    duedate: Option<i64>,
    bound: taskboard_domain::RecurBound,
) -> taskboard_domain::PersistedState {
    use taskboard_domain::{Label, LabelClocks, Stack, StackClocks, StackId, TaskId};
    let mut state = seed_board_state("kiosk");
    let board_id = *state.boards.keys().next().expect("one board");
    let stack_id = StackId::from_uuid(uuid::Uuid::from_u128(500));
    state.stacks.insert(
        stack_id,
        Stack {
            id: stack_id,
            remote: None,
            board: board_id,
            title: "chores".into(),
            order: 1,
            archived: false,
            deleted: false,
            clocks: StackClocks {
                title: ts(SERIES_T0),
                order: ts(SERIES_T0),
                deleted: ts(SERIES_T0),
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: None,
        },
    );
    let label_id = taskboard_domain::LabelId::from_uuid(uuid::Uuid::from_u128(510));
    state.labels.insert(
        label_id,
        Label {
            id: label_id,
            remote: None,
            board: board_id,
            title: "weekly".into(),
            color: Color::new("00aa00"),
            deleted: false,
            clocks: LabelClocks {
                title: ts(SERIES_T0),
                color: ts(SERIES_T0),
                deleted: ts(SERIES_T0),
            },
            authors: taskboard_domain::entities::LabelAuthors::default(),
            remote_seen: None,
        },
    );
    let task_id = TaskId::from_uuid(uuid::Uuid::from_u128(600));
    let mut task = taskboard_domain::Task {
        id: task_id,
        remote: None,
        title: "water the plants".into(),
        description: "the balcony ones".into(),
        label_memberships: BTreeMap::from([(
            label_id,
            taskboard_domain::entities::MembershipState::Added { at: ts(SERIES_T0) },
        )]),
        duedate: duedate.map(ts),
        scheduled: scheduled.map(ts),
        done: None,
        stack: stack_id,
        order: 1,
        effort: Some(taskboard_domain::entities::Effort::new(600)),
        importance: Some(taskboard_domain::entities::Importance::High),
        urgency: Some(taskboard_domain::entities::Urgency::Low),
        recur: Some(daily_rule(bound)),
        kind: taskboard_domain::entities::TaskKind::Standard,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::TaskClocks {
            title: ts(SERIES_T0),
            description: ts(SERIES_T0),
            duedate: ts(SERIES_T0),
            scheduled: ts(SERIES_T0),
            done: ts(SERIES_T0),
            position: ts(SERIES_T0),
            effort: ts(SERIES_T0),
            importance: ts(SERIES_T0),
            urgency: ts(SERIES_T0),
            recur: ts(SERIES_T0),
            kind: ts(SERIES_T0),
            archived: ts(SERIES_T0),
            deleted: ts(SERIES_T0),
        },
        authors: taskboard_domain::entities::TaskAuthors::default(),
        remote_seen: None,
        remote_baseline: None,
    };
    let rule = series_rule(
        taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(700)),
        task_id,
    );
    let rule_id = rule.id;
    state.reminders.rules.insert(rule_id, rule);
    state.reminders.muted.insert(task_id);
    let _ = &mut task;
    state.tasks.insert(task_id, task);
    state
}

/// S37a — completing a recurring head spawns the successor: the whole
/// batch (done stamp, replicated rule, label ops, mute, successor
/// upsert) lands in one persisted contract dump.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s37a_completion_spawn_full_contents() {
    let mut s = Scenario::start_with(seed_series_state(
        Some(SERIES_T0 + 32_400),
        Some(SERIES_T0 + 61_200),
        taskboard_domain::RecurBound::None,
    ))
    .await;
    let head_id = s
        .handle
        .shared_state()
        .load()
        .tasks
        .keys()
        .next()
        .copied()
        .expect("the seeded head");
    let CommandOutcome::Applied = s
        .run(StateCommand::SetTaskDone {
            id: head_id,
            done: true,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.snap("s37a");
}

/// S37b — the Until bound's terminal transition: a member past the
/// until date suppresses the spawn; the same batch completes the head
/// and clears the rule (appdata-lane trigger included).
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s37b_until_bound_suppresses_and_clears() {
    let mut s = Scenario::start_with(seed_series_state(
        Some(SERIES_T0 + 32_400),
        None,
        taskboard_domain::RecurBound::Until(chrono::NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()),
    ))
    .await;
    let head_id = s
        .handle
        .shared_state()
        .load()
        .tasks
        .keys()
        .next()
        .copied()
        .expect("the seeded head");
    let CommandOutcome::Applied = s
        .run(StateCommand::SetTaskDone {
            id: head_id,
            done: true,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.snap("s37b");
}

/// S37c — the Count bound's final completion: one derived prior
/// completion plus this one exhausts `Count(2)`; the head completes
/// rule-less.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s37c_count_bound_final_completion() {
    let mut state = seed_series_state(Some(SERIES_T0 + 32_400), None, {
        taskboard_domain::RecurBound::Count(
            taskboard_domain::recur::OccurrenceCount::new(2).unwrap(),
        )
    });
    let prior = taskboard_domain::Task {
        id: taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(601)),
        remote: None,
        title: "prior occurrence".into(),
        description: String::new(),
        label_memberships: BTreeMap::new(),
        duedate: None,
        scheduled: Some(ts(SERIES_T0 - 86_400 + 32_400)),
        done: Some(ts(SERIES_T0 - 43_200)),
        stack: taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(500)),
        order: 2,
        effort: None,
        importance: None,
        urgency: None,
        recur: Some(daily_rule(taskboard_domain::RecurBound::Count(
            taskboard_domain::recur::OccurrenceCount::new(2).unwrap(),
        ))),
        kind: taskboard_domain::entities::TaskKind::Standard,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::TaskClocks {
            title: ts(SERIES_T0 - 86_400),
            description: ts(SERIES_T0 - 86_400),
            duedate: ts(SERIES_T0 - 86_400),
            scheduled: ts(SERIES_T0 - 86_400),
            done: ts(SERIES_T0 - 43_200),
            position: ts(SERIES_T0 - 86_400),
            effort: ts(SERIES_T0 - 86_400),
            importance: ts(SERIES_T0 - 86_400),
            urgency: ts(SERIES_T0 - 86_400),
            recur: ts(SERIES_T0 - 86_400),
            kind: ts(SERIES_T0 - 86_400),
            archived: ts(SERIES_T0 - 86_400),
            deleted: ts(SERIES_T0 - 86_400),
        },
        authors: taskboard_domain::entities::TaskAuthors::default(),
        remote_seen: None,
        remote_baseline: None,
    };
    state.tasks.insert(prior.id, prior);
    let mut s = Scenario::start_with(state).await;
    let head_id = s
        .handle
        .shared_state()
        .load()
        .tasks
        .values()
        .find(|t| t.done.is_none())
        .expect("the open head")
        .id;
    let CommandOutcome::Applied = s
        .run(StateCommand::SetTaskDone {
            id: head_id,
            done: true,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.snap("s37c");
}

/// Wakes the engine's day timer until `predicate` (over the persisted
/// dump) holds, under paused time — never a sleep-as-wait.
async fn wakes_until(
    repo: &InMemoryRepository,
    predicate: impl Fn(&taskboard_domain::PersistedState) -> bool,
) {
    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            if predicate(&repo.snapshot()) {
                return;
            }
            // One wake step plus the grace step for the tick's work.
            tokio::time::advance(std::time::Duration::from_secs(31)).await;
            tokio::time::advance(std::time::Duration::from_millis(200)).await;
        }
    })
    .await
    .expect("predicate satisfied within the deadline");
}

/// S38a — the day-boundary roll of one stale head (timer armed): the
/// catch-up member, fresh clocks, the lane ops.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn s38a_day_boundary_roll_of_one_stale_head() {
    let s = Scenario::start_series(
        seed_series_state(
            Some(SERIES_T0 - 86_400 + 32_400),
            Some(SERIES_T0 - 86_400 + 61_200),
            taskboard_domain::RecurBound::None,
        ),
        SERIES_T0,
    )
    .await;
    let head_id = s
        .handle
        .shared_state()
        .load()
        .tasks
        .keys()
        .next()
        .copied()
        .expect("the seeded head");
    wakes_until(&s.repo, |state| {
        state.tasks[&head_id].scheduled == Some(ts(SERIES_T0 + 32_400))
    })
    .await;
    s.snap("s38a");
}

/// S38b — quiet-day idempotence: two wakes, one rollover — the second
/// tick's watermark fast path persists nothing.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn s38b_quiet_day_idempotence() {
    let s = Scenario::start_series(
        seed_series_state(
            Some(SERIES_T0 - 86_400 + 32_400),
            None,
            taskboard_domain::RecurBound::None,
        ),
        SERIES_T0,
    )
    .await;
    let head_id = s
        .handle
        .shared_state()
        .load()
        .tasks
        .keys()
        .next()
        .copied()
        .expect("the seeded head");
    wakes_until(&s.repo, |state| {
        state.tasks[&head_id].scheduled == Some(ts(SERIES_T0 + 32_400))
    })
    .await;
    let settled = s.repo.snapshot();
    // A second wake on the same local day: full no-op.
    tokio::time::advance(std::time::Duration::from_secs(31)).await;
    tokio::time::advance(std::time::Duration::from_millis(200)).await;
    assert_eq!(s.repo.snapshot().tasks, settled.tasks, "rolled once");
    s.snap("s38b");
}

/// S38c — boot catch-up over a multi-day gap: the boot scan rolls the
/// stale head straight to the catch-up member (offline kiosk path).
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn s38c_boot_catchup_over_a_multi_day_gap() {
    // Boot three days after the head's date; the daily series catches
    // up to *today*, not day-by-day.
    let s = Scenario::start_series(
        seed_series_state(
            Some(SERIES_T0 - 3 * 86_400 + 32_400),
            None,
            taskboard_domain::RecurBound::None,
        ),
        SERIES_T0,
    )
    .await;
    let head_id = s
        .handle
        .shared_state()
        .load()
        .tasks
        .keys()
        .next()
        .copied()
        .expect("the seeded head");
    wakes_until(&s.repo, |state| {
        state.tasks[&head_id].scheduled == Some(ts(SERIES_T0 + 32_400))
    })
    .await;
    s.snap("s38c");
}
// ---- S41–S44: R3's resurrect carve-out (#130) ----------------------
// (numbered s41–s44 at rebase: DR-6/2's series scenes took the s37/s38
// snapshot-name slots first — one shared insta corpus, no reuse.)
// Fixtures: a board bound to remote 77 with one bound stack (remote 1)
// and one bound card (remote 10). Deterministic ids throughout; the
// clock advances one minute per message like every S-scene.

use taskboard_domain::{
    BoardClocks, RemoteBoardId, RemoteCardId, RemoteCardRef, RemoteEcho, RemoteStackId,
    RemoteStackRef, StackId, TaskClocks,
};

const SEED_BOARD_ID: u128 = 800;
const SEED_STACK_ID: u128 = 900;
const SEED_TASK_ID: u128 = 1000;
const SEED_OP_ID: u128 = 5000;

fn card_ref(card: u64) -> RemoteCardRef {
    RemoteCardRef {
        board: RemoteBoardId::deck(77),
        stack: RemoteStackId::deck(1),
        card: RemoteCardId::deck(card),
    }
}

fn stack_ref() -> RemoteStackRef {
    RemoteStackRef {
        board: RemoteBoardId::deck(77),
        stack: RemoteStackId::deck(1),
    }
}

/// The bound content seed. `unsynced` stamps the task's title clock one
/// minute past `remote_seen` and queues a matching `UpdateTask` — the
/// edit-after-last-sync shape the carve-out exists for.
fn bound_card_seed(unsynced: bool) -> taskboard_domain::PersistedState {
    let board_id = taskboard_domain::BoardId::from(uuid::Uuid::from_u128(SEED_BOARD_ID));
    let stack_id = StackId::from(uuid::Uuid::from_u128(SEED_STACK_ID));
    let task_id = taskboard_domain::TaskId::from(uuid::Uuid::from_u128(SEED_TASK_ID));
    let mut state = taskboard_domain::PersistedState::default();
    state.boards.insert(
        board_id,
        taskboard_domain::Board {
            id: board_id,
            remote: taskboard_domain::test_support::test_binding(RemoteBoardId::deck(77)),
            title: "kiosk".into(),
            color: Color::new("0000ff"),
            archived: false,
            deleted: false,
            clocks: BoardClocks {
                title: ts(T0),
                color: ts(T0),
                archived: ts(T0),
                deleted: ts(T0),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: Some(ts(T0)),
        },
    );
    state.stacks.insert(
        stack_id,
        taskboard_domain::Stack {
            id: stack_id,
            board: board_id,
            remote: Some(stack_ref()),
            title: "column".into(),
            order: 1,
            archived: false,
            deleted: false,
            clocks: taskboard_domain::StackClocks {
                title: ts(T0),
                order: ts(T0),
                deleted: ts(T0),
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: Some(ts(T0)),
        },
    );
    let mut task = taskboard_domain::Task {
        id: task_id,
        remote: Some(card_ref(10)),
        title: "held work".into(),
        description: String::new(),
        duedate: None,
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
        clocks: TaskClocks {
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
        remote_seen: Some(ts(T0)),
        remote_baseline: None,
    };
    if unsynced {
        task.clocks.title = ts(T0 + 60);
        state.outbox.push(taskboard_domain::PendingOp {
            op_id: taskboard_domain::OpId(uuid::Uuid::from_u128(SEED_OP_ID)),
            op: taskboard_domain::LocalOp::UpdateTask(task_id),
            queued_at: ts(T0 + 60),
        });
    }
    state.tasks.insert(task_id, task);
    state
}

/// A `Completed` report over the bound board with the given stacks and
/// cards (all stamped `last_modified` at `at`).
fn content_report(
    stacks: Vec<taskboard_domain::RemoteStack>,
    tasks: Vec<taskboard_domain::RemoteTask>,
    at: i64,
) -> SyncReport {
    SyncReport::Completed {
        app_data: taskboard_domain::AppDataEvidence::Absent,
        duration: std::time::Duration::from_millis(250),
        connector: taskboard_domain::test_support::test_connector(),
        snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
            taskboard_domain::DeckBoardSnapshot {
                board: RemoteBoard {
                    id: RemoteBoardId::deck(77),
                    title: "kiosk".into(),
                    color: "0000ff".into(),
                    archived: false,
                    deleted_at: None,
                    last_modified: ts(at),
                },
                stacks,
                tasks,
                labels: vec![],
            },
        )),
        validators: test_validators(),
        pushes: vec![],
        read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
        features: taskboard_domain::DeckFeatures::CONSERVATIVE,
    }
}

fn live_stack(at: i64) -> taskboard_domain::RemoteStack {
    taskboard_domain::RemoteStack {
        id: stack_ref(),
        title: "column".into(),
        order: 1,
        archived: false,
        deleted_at: None,
        last_modified: ts(at),
    }
}

fn remote_card(card: u64, title: &str, at: i64) -> taskboard_domain::RemoteTask {
    taskboard_domain::RemoteTask {
        id: card_ref(card),
        title: title.into(),
        description: String::new(),
        duedate: None,
        scheduled: None,
        done: None,
        stack: RemoteStackId::deck(1),
        order: 1,
        labels: std::collections::BTreeSet::default(),
        archived: false,
        last_modified: ts(at),
        created_at: ts(at),
    }
}

/// Polls the published task until the predicate holds (the S-scene
/// settle discipline: a deadline, never a fixed wait).
async fn wait_for_task(s: &Scenario, done: impl Fn(&taskboard_domain::Task) -> bool) {
    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            let hit = s
                .handle
                .shared_state()
                .load_full()
                .tasks
                .values()
                .next()
                .is_some_and(&done);
            if hit {
                break;
            }
            tokio::time::advance(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("report settles");
}

fn seed_task_id() -> taskboard_domain::TaskId {
    taskboard_domain::TaskId::from(uuid::Uuid::from_u128(SEED_TASK_ID))
}

/// S41 — the byte-identical pin at the disk-contract tier: a synced
/// card's remote absence tombstones, clears the binding, and emits no
/// event. The 99% path.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn s41_synced_card_absence_disappears() {
    let s = Scenario::start_with(bound_card_seed(false)).await;
    let mut events = s.system_tx.subscribe();

    s.clock.advance_secs(60);
    s.report_tx
        .send(content_report(vec![live_stack(T0 + 60)], vec![], T0 + 60))
        .await
        .expect("report channel open");
    wait_for_task(&s, |t| t.deleted && t.remote.is_none()).await;

    assert!(
        matches!(
            events.try_recv(),
            Err(tokio::sync::broadcast::error::TryRecvError::Empty)
        ),
        "no broadcast on the synced path"
    );
    s.snap("s41");
}

/// S42 — the carve-out's disk contract: the unsynced edit survives as a
/// live unbound task, the stale update dead-letters, one create queues,
/// and the broadcast carries `TaskResurrected` exactly once.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn s42_unsynced_edit_resurrects_as_new_card() {
    let s = Scenario::start_with(bound_card_seed(true)).await;
    let mut events = s.system_tx.subscribe();

    s.clock.advance_secs(60);
    s.report_tx
        .send(content_report(vec![live_stack(T0 + 60)], vec![], T0 + 60))
        .await
        .expect("report channel open");
    wait_for_task(&s, |t| !t.deleted && t.remote.is_none()).await;

    let mut resurrected = Vec::new();
    while let Ok(event) = events.try_recv() {
        if let SystemEvent::TaskResurrected(id) = event {
            resurrected.push(id);
        }
    }
    assert_eq!(resurrected, vec![seed_task_id()]);

    let persisted = s.repo.snapshot();
    assert!(
        !persisted
            .outbox
            .iter()
            .any(|p| p.op_id == taskboard_domain::OpId(uuid::Uuid::from_u128(SEED_OP_ID))),
        "the stale update is dead-lettered"
    );
    assert_eq!(
        persisted
            .outbox
            .iter()
            .filter(|p| matches!(p.op, taskboard_domain::LocalOp::CreateTask(_)))
            .count(),
        1,
        "exactly one create queued"
    );
    s.snap("s42");
}

/// S43 — one new card per contention episode: the create's echo rebinds,
/// and a second absence of the *fresh* card is an ordinary synced delete.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn s43_second_absence_after_rebind_tombstones() {
    let s = Scenario::start_with(bound_card_seed(true)).await;
    let mut events = s.system_tx.subscribe();

    // The resurrect cycle.
    s.clock.advance_secs(60);
    s.report_tx
        .send(content_report(vec![live_stack(T0 + 60)], vec![], T0 + 60))
        .await
        .expect("report channel open");
    wait_for_task(&s, |t| !t.deleted && t.remote.is_none()).await;

    // The create's push lands; the echo rebinds the fresh card (11).
    let create: taskboard_domain::PendingOp = s
        .repo
        .snapshot()
        .outbox
        .into_iter()
        .find(|p| matches!(p.op, taskboard_domain::LocalOp::CreateTask(_)))
        .expect("the resurrect queued one create");
    let mut echo = remote_card(11, "held work", T0 + 120);
    echo.title = s
        .handle
        .shared_state()
        .load_full()
        .tasks
        .values()
        .next()
        .expect("task survives")
        .title
        .clone();
    s.clock.advance_secs(60);
    s.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::from_millis(250),
            connector: taskboard_domain::test_support::test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: RemoteBoardId::deck(77),
                        title: "kiosk".into(),
                        color: "0000ff".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0 + 120),
                    },
                    stacks: vec![live_stack(T0 + 120)],
                    tasks: vec![echo],
                    labels: vec![],
                },
            )),
            validators: test_validators(),
            pushes: vec![PushOutcome {
                op: create.op_id,
                result: PushResult::Applied {
                    echo: Some(RemoteEcho::Task(remote_card(11, "held work", T0 + 120))),
                },
            }],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    wait_for_task(&s, |t| t.remote == Some(card_ref(11))).await;

    // Second delete of the fresh card: synced work ⇒ tombstone, no event.
    s.clock.advance_secs(60);
    s.report_tx
        .send(content_report(vec![live_stack(T0 + 180)], vec![], T0 + 180))
        .await
        .expect("report channel open");
    wait_for_task(&s, |t| t.deleted).await;

    let mut second_episode = Vec::new();
    while let Ok(event) = events.try_recv() {
        if let SystemEvent::TaskResurrected(id) = event {
            second_episode.push(id);
        }
    }
    assert_eq!(
        second_episode,
        vec![seed_task_id()],
        "exactly the first episode resurrected"
    );
    s.snap("s43");
}

/// S44 — cascade territory: a card with unsynced edits listed under a
/// remotely-deleted stack keeps tombstone-wins (D-3d), no event.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn s44_cascade_absence_stays_tombstoned() {
    let s = Scenario::start_with(bound_card_seed(true)).await;
    let mut events = s.system_tx.subscribe();

    let mut dead_stack = live_stack(T0 + 60);
    dead_stack.deleted_at = Some(ts(T0 + 60));
    s.clock.advance_secs(60);
    s.report_tx
        .send(content_report(
            vec![dead_stack],
            // Cache lag: the card is still listed under the dead stack.
            vec![remote_card(10, "held work", T0)],
            T0 + 60,
        ))
        .await
        .expect("report channel open");
    wait_for_task(&s, |t| t.deleted).await;

    assert!(
        matches!(
            events.try_recv(),
            Err(tokio::sync::broadcast::error::TryRecvError::Empty)
        ),
        "cascade territory never resurrects"
    );
    s.snap("s44");
}

// ---------------------------------------------------------------------
/// #1345: the bulk restore is ONE journal fact, and ONE `Undo`
/// re-tombstones the whole roster it resurrected — the pre-bulk
/// `AppState` tree comes back exactly (typed facts; the snapshot is
/// the disk contract beside them).
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s55_bulk_habit_restore_is_one_fact_and_one_undo() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    let mut roster = Vec::new();
    for title in ["meditate", "stretch"] {
        let CommandOutcome::HabitCreated(habit) = s
            .run(StateCommand::CreateHabit {
                board,
                title: title.into(),
                target: taskboard_domain::HabitTarget::PerDay(
                    taskboard_domain::NonZeroCount::new(1).unwrap(),
                ),
            })
            .await
        else {
            panic!("wrong receipt");
        };
        roster.push(habit);
    }
    for habit in &roster {
        s.run(StateCommand::DeleteHabit { habit: *habit }).await;
    }
    let pre_bulk = s.handle.shared_state().load_full();
    let undo_len = pre_bulk.undo.recent.len();

    // The bulk confirm: ONE journal fact, not N.
    let CommandOutcome::HabitsRestoredBulk { restored } = s
        .run(StateCommand::RestoreHabitsBulk {
            ids: roster.clone(),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    assert_eq!(restored, 2, "both tombstoned legs moved");
    let post_bulk = s.handle.shared_state().load_full();
    assert_eq!(
        post_bulk.undo.recent.len(),
        undo_len + 1,
        "the bulk confirm emits exactly ONE journal fact"
    );
    assert!(
        roster
            .iter()
            .all(|habit| !post_bulk.habits.habits[habit].deleted),
        "the roster is live"
    );

    // ONE Undo: the whole roster walks back to the pre-bulk tree.
    s.run(StateCommand::Undo).await;
    let post_undo = s.handle.shared_state().load_full();
    for habit in &roster {
        assert!(
            post_undo.habits.habits[habit].deleted,
            "one Undo re-tombstones the row"
        );
    }
    // The re-delete rides the ordinary `DeleteHabit` inverse, so the
    // tombstone clock re-stamps (the single-row restore undo's exact
    // semantics) — every content field comes back verbatim.
    let strip_tombstone_clock = |tree: &std::collections::BTreeMap<
        taskboard_domain::HabitId,
        taskboard_domain::habit::Habit,
    >| {
        tree.iter()
            .map(|(id, habit)| {
                let mut habit = habit.clone();
                habit.clocks.deleted = taskboard_domain::BoardClocks::epoch();
                (*id, habit)
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    assert_eq!(
        strip_tombstone_clock(&post_undo.habits.habits),
        strip_tombstone_clock(&pre_bulk.habits.habits),
        "one Undo restores the pre-bulk tree (fresh tombstone stamps)"
    );
    s.snap("s55");
}

/// The labels twin (#1345): the restore-all overlay confirm as one
/// fact, one `Undo` re-deleting the roster.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s56_bulk_label_restore_is_one_fact_and_one_undo() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    let mut roster = Vec::new();
    for title in ["urgent", "chore"] {
        let CommandOutcome::CreatedLabel(label) = s
            .run(StateCommand::CreateLabel {
                board,
                title: title.into(),
                color: taskboard_domain::Color::new("0082c9"),
            })
            .await
        else {
            panic!("wrong receipt");
        };
        roster.push(label);
    }
    for label in &roster {
        s.run(StateCommand::DeleteLabel { id: *label }).await;
    }
    let pre_bulk = s.handle.shared_state().load_full();
    let undo_len = pre_bulk.undo.recent.len();
    let CommandOutcome::LabelsRestoredBulk { restored } = s
        .run(StateCommand::RestoreLabelsBulk {
            ids: roster.clone(),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    assert_eq!(restored, 2);
    let post_bulk = s.handle.shared_state().load_full();
    assert_eq!(post_bulk.undo.recent.len(), undo_len + 1, "one fact, not N");
    s.run(StateCommand::Undo).await;
    let post_undo = s.handle.shared_state().load_full();
    // The tombstone clock re-stamps (the single-row semantics); the
    // content comes back verbatim.
    let strip_tombstone_clock =
        |tree: &std::collections::BTreeMap<taskboard_domain::LabelId, taskboard_domain::Label>| {
            tree.iter()
                .map(|(id, label)| {
                    let mut label = label.clone();
                    label.clocks.deleted = taskboard_domain::BoardClocks::epoch();
                    (*id, label)
                })
                .collect::<std::collections::BTreeMap<_, _>>()
        };
    assert_eq!(
        strip_tombstone_clock(&post_undo.labels),
        strip_tombstone_clock(&pre_bulk.labels),
        "one Undo restores the pre-bulk tree (fresh tombstone stamps)"
    );
    s.snap("s56");
}

// S45 — the habit trackers enter the disk contract (DR-6/5). One
// scenario pair: the created habit with its first log increment (s45a),
// then the audited correction, a second window's row, and the
// tombstone — the log outliving the tracker (s45b). The `habits`
// section's serialized shape (entity fields, the `(habit, window)`
// string wire key, per-row count + clock) is the contract.
// ---------------------------------------------------------------------

#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s45a_created_habit_and_first_log_enter_the_disk_contract() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    let CommandOutcome::HabitCreated(habit) = s
        .run(StateCommand::CreateHabit {
            board,
            title: "meditate".into(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(3).unwrap(),
            ),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::HabitLogged { .. } = s.run(StateCommand::LogHabit { habit }).await else {
        panic!("wrong receipt");
    };
    s.snap("s45a");
}

#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s45b_adjust_second_window_and_tombstone() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    let CommandOutcome::HabitCreated(habit) = s
        .run(StateCommand::CreateHabit {
            board,
            title: "meditate".into(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(3).unwrap(),
            ),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::LogHabit { habit }).await;
    // Yesterday's audited backfill (the explicit valve) plus a second
    // today increment.
    s.run(StateCommand::AdjustHabitLog {
        habit,
        window: taskboard_domain::WindowStart::of_period(
            taskboard_domain::PeriodKind::Day,
            chrono::NaiveDate::from_ymd_opt(1970, 1, 1).expect("epoch") - chrono::Days::new(1),
        ),
        count: 2,
    })
    .await;
    s.run(StateCommand::LogHabit { habit }).await;
    // The tombstone: the rows survive it (history outlives).
    let CommandOutcome::Applied = s.run(StateCommand::DeleteHabit { habit }).await else {
        panic!("wrong receipt");
    };
    s.snap("s45b");
}

// S45c — the editor round-trip (H4 D5, US-5/AC-1): one sparse
// `UpdateHabit` naming every field lands all of them (title,
// description, quota, the double-Option anchor time + day) in the
// disk contract; the untampered clock slots show which fields the
// editor left untouched.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s45c_editor_changeset_round_trip_enters_the_disk_contract() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    let CommandOutcome::HabitCreated(habit) = s
        .run(StateCommand::CreateHabit {
            board,
            title: "meditate".into(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(3).unwrap(),
            ),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::Applied = s
        .run(StateCommand::UpdateHabit {
            habit,
            changes: taskboard_domain::HabitChanges {
                title: Some("sit".into()),
                description: Some("morning sit".into()),
                target: Some(taskboard_domain::HabitTarget::PerWeek(
                    taskboard_domain::NonZeroCount::new(2).unwrap(),
                )),
                anchor_time: Some(Some(chrono::NaiveTime::from_hms_opt(7, 0, 0).unwrap())),
                anchor_day: Some(Some(taskboard_domain::habit::AnchorDay::Weekday(
                    chrono::Weekday::Wed,
                ))),
                ..taskboard_domain::HabitChanges::default()
            },
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.snap("s45c");
}

// ---- S-series: the undo line (ADR 0019) ---------------------------------

/// s50: undo restores the pre-image values and moves the persisted head;
/// the disk contract carries the journal.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s50_undo_restores_and_moves_the_head() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    s.run(StateCommand::CreateStack {
        board,
        title: "stack".into(),
        order: 1,
    })
    .await;
    s.run(StateCommand::CreateTask {
        title: "undo me".into(),
        stack: *s
            .handle
            .shared_state()
            .load()
            .stacks
            .keys()
            .next()
            .expect("stack"),
        order: 1,
    })
    .await;
    s.run(StateCommand::UpdateTask {
        id: *s
            .handle
            .shared_state()
            .load()
            .tasks
            .keys()
            .next()
            .expect("task"),
        changes: taskboard_domain::TaskChanges {
            title: Some("renamed".into()),
            ..taskboard_domain::TaskChanges::default()
        },
    })
    .await;
    // Undo the rename: the pre-image value rides back, the head moves
    // without a new node (the persisted `head` field is the pin).
    s.run(StateCommand::Undo).await;
    s.snap("s50");
}

/// s51: redo re-applies the forward intent as a fresh edit.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s51_redo_reapplies_forward() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    s.run(StateCommand::CreateStack {
        board,
        title: "stack".into(),
        order: 1,
    })
    .await;
    let stack = *s
        .handle
        .shared_state()
        .load()
        .stacks
        .keys()
        .next()
        .expect("stack");
    s.run(StateCommand::CreateTask {
        title: "redo me".into(),
        stack,
        order: 1,
    })
    .await;
    s.run(StateCommand::Undo).await;
    s.run(StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .await;
    s.snap("s51");
}

/// s52: a `NotUndoable` head still journals (the line records it; undo
/// refuses typed — R-U6 — and the head never moves).
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s52_a_not_undoable_head_journals_and_refuses() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    s.run(StateCommand::CreateStack {
        board,
        title: "stack".into(),
        order: 1,
    })
    .await;
    let stack = *s
        .handle
        .shared_state()
        .load()
        .stacks
        .keys()
        .next()
        .expect("stack");
    s.run(StateCommand::CreateTask {
        title: "t".into(),
        stack,
        order: 1,
    })
    .await;
    let task = *s
        .handle
        .shared_state()
        .load()
        .tasks
        .keys()
        .next()
        .expect("task");
    // The mute is reminder-surface ephemera: journaled NotUndoable.
    s.run(StateCommand::SetTaskRemindersMuted { task, muted: true })
        .await;
    // The refusal: the snapshot pins the untouched journal (the head
    // never moved) plus the still-can_undo projection.
    let _rejected = s.run_raw(StateCommand::Undo).await;
    s.snap("s52");
}

/// s53: the #356 stack delete/restore cycle — the delete journals its
/// full cascade pre-images (reclassified undoable, D-1), the undo
/// restores the stack and its member through the composite planner
/// (D-3), and the line's head/redone path read honestly from the
/// persisted journal (the delete entry's facts are the pin).
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[tokio::test]
async fn s53_stack_delete_undo_restores_the_cascade() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    s.run(StateCommand::CreateStack {
        board,
        title: "stack".into(),
        order: 1,
    })
    .await;
    let stack = *s
        .handle
        .shared_state()
        .load()
        .stacks
        .keys()
        .next()
        .expect("stack");
    s.run(StateCommand::CreateTask {
        title: "cascaded".into(),
        stack,
        order: 1,
    })
    .await;
    s.run(StateCommand::DeleteStack { id: stack }).await;
    s.run(StateCommand::Undo).await;
    s.snap("s53");
}

/// s54: the #354 rule-verb undo family (UF1) — an add undone by the
/// ordinary remove, a removal undone by the verbatim resurrect; the
/// persisted contract shows the rule rows' identities and the journal
/// pre-images the widening records.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s54_reminder_rule_verbs_undo_through_pre_images() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    s.run(StateCommand::CreateStack {
        board,
        title: "stack".into(),
        order: 1,
    })
    .await;
    let stack = *s
        .handle
        .shared_state()
        .load()
        .stacks
        .keys()
        .next()
        .expect("stack");
    s.run(StateCommand::CreateTask {
        title: "reminded".into(),
        stack,
        order: 1,
    })
    .await;
    let task = *s
        .handle
        .shared_state()
        .load()
        .tasks
        .keys()
        .next()
        .expect("task");
    s.run(StateCommand::AddReminderRule {
        task,
        offset: taskboard_domain::ReminderOffset::before(chrono::TimeDelta::minutes(-30))
            .expect("valid"),
        at: None,
        insistence: taskboard_domain::Insistence::Normal,
    })
    .await;
    s.run(StateCommand::Undo).await;
    s.run(StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .await;
    s.run(StateCommand::RemoveReminderRule {
        rule: *s
            .handle
            .shared_state()
            .load()
            .reminders
            .rules
            .keys()
            .next()
            .expect("the redo re-added the rule"),
    })
    .await;
    s.run(StateCommand::Undo).await;
    s.snap("s54");
}

// ---------------------------------------------------------------------
// U-series — the user-data import journeys (DR-8 chunk 3, D-ES3/4):
// how foreign wire rows enter the disk contract. The rows carry their
// own clocks (the engine stamps nothing); the disk contract shows the
// tombstone-in-place grammar and the stale skip.
// ---------------------------------------------------------------------

/// A wire entry with explicit foreign clocks.
fn wire_entry(id_raw: u128, text: &str, created: i64, updated: i64) -> ImportedReflection {
    ImportedReflection::Entry(ReflectionEntry {
        id: taskboard_domain::ReflectionId::from(uuid::Uuid::from_u128(id_raw)),
        cadence: taskboard_domain::ReviewCadence::Day,
        at: common::ts(1_793_836_800),
        text: text.to_owned(),
        attributes: taskboard_domain::ReflectionAttributes::default(),
        created_at: common::ts(created),
        updated_at: common::ts(updated),
        deleted: false,
    })
}

impl Scenario {
    /// Delivers a user-data report and waits until the engine has
    /// applied it (the reflection home in the *published* state equals
    /// the persisted one — the ingest is durable before `snap`).
    async fn deliver(&mut self, journal: Vec<ImportedReflection>) {
        self.user_data_tx
            .send(UserDataReport {
                journal,
                settings: Vec::new(),
                proofs: Vec::new(),
            })
            .await
            .expect("lane open");
        // Determinism by construction: the loop is sequential — the next
        // command/flush observes everything the report did. A no-op
        // command (`RequestSync` with no connectors) is the barrier.
        let _ = self.handle.execute(StateCommand::RequestSync).await;
    }
}

/// u1 — an import into an empty home: the entry lands verbatim; the
/// absent-target tombstone materialises no ghost row (counted, never
/// minted).
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn u1_import_into_empty_home() {
    let mut s = Scenario::start_empty().await;
    s.deliver(vec![
        wire_entry(10, "arrived from the fleet", 900, 5_000),
        ImportedReflection::Tombstone {
            id: taskboard_domain::ReflectionId::from(uuid::Uuid::from_u128(11)),
            clock: common::ts(5_001),
        },
    ])
    .await;
    s.snap("u1");
}

/// u2 — a newer edit replaces: the second report's row (clock strictly
/// newer, content different) replaces the imported row; the `created_at`
/// is the winner's own (taken verbatim, never re-stamped).
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn u2_import_newer_edit() {
    let mut s = Scenario::start_empty().await;
    s.deliver(vec![wire_entry(10, "first sight", 900, 5_000)])
        .await;
    s.snap("u2a");
    s.deliver(vec![wire_entry(10, "edited on the peer", 900, 6_000)])
        .await;
    s.snap("u2b");
}

/// u3 — a tombstone applies in place: the body survives (the wire
/// grammar carries none; the local row keeps it), the clock moves to
/// the tombstone's.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn u3_import_tombstone_in_place() {
    let mut s = Scenario::start_empty().await;
    s.deliver(vec![wire_entry(10, "about to be deleted", 900, 5_000)])
        .await;
    s.deliver(vec![ImportedReflection::Tombstone {
        id: taskboard_domain::ReflectionId::from(uuid::Uuid::from_u128(10)),
        clock: common::ts(7_000),
    }])
    .await;
    s.snap("u3");
}

/// u4 — a local edit out-ranks a stale report row: the local
/// `UpdateReflection` at T2 (the engine's own clock), then a report row
/// carrying the pre-edit clock T1 — skipped; the home is unchanged.
#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn u4_stale_row_skipped_after_local_edit() {
    let mut s = Scenario::start().await;
    let CommandOutcome::ReflectionRecorded { entry } = s
        .run(StateCommand::RecordReflection {
            cadence: taskboard_domain::ReviewCadence::Day,
            text: "the local truth".into(),
            mood: None,
            energy: None,
            flags: std::collections::BTreeSet::new(),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::UpdateReflection {
        id: entry.id,
        text: Some("the newer local truth".into()),
        mood: None,
        energy: None,
        flags_add: std::collections::BTreeSet::new(),
        flags_remove: std::collections::BTreeSet::new(),
    })
    .await;
    // The stale competitor: the recorded row's own first clock, pre-edit
    // content (T1 < the update's T2).
    let stale = ImportedReflection::Entry(ReflectionEntry {
        updated_at: entry.created_at,
        text: "the fleet's stale copy".into(),
        ..entry.clone()
    });
    s.deliver(vec![stale]).await;
    s.snap("u4");
}

/// S-deck-golden — the Deck full-sync golden (the identity-widening's
/// pre-pin, dispatch chunk 3): bind → offline queue → one `Completed`
/// cycle carrying a full snapshot, non-empty validators, and a push
/// echo that binds the queued card. Captured on pre-widening code; the
/// connector-tag sweep must pass both snapshots unmodified — a pin edit
/// there is a finding, not a fix.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[allow(clippy::too_many_lines)] // one journey: bind, queue, one cycle, settle
#[tokio::test(start_paused = true)]
async fn s_deck_full_sync_golden() {
    let mut s = Scenario::start_empty().await;
    let CommandOutcome::CreatedBoard(board) = s
        .run(StateCommand::CreateBoard {
            title: "golden".into(),
            color: Color::new("3366cc"),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::BindBoard {
        board,
        remote: taskboard_domain::RemoteBoardId::deck(42),
        connector: taskboard_domain::test_support::test_connector(),
        upload_local: false,
    })
    .await;
    let CommandOutcome::CreatedStack(stack) = s
        .run(StateCommand::CreateStack {
            board,
            title: "column".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let CommandOutcome::CreatedTask(task) = s
        .run(StateCommand::CreateTask {
            title: "offline card".into(),
            stack,
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    // The queued op the push echo answers.
    let queued_op = s
        .repo
        .snapshot()
        .outbox
        .iter()
        .find(|pending| pending.op == taskboard_domain::LocalOp::CreateTask(task))
        .map(|pending| pending.op_id)
        .expect("the offline create is queued");

    let filled = taskboard_domain::BoardPullValidators {
        boards: taskboard_domain::SyncValidators {
            etag: Some("\"b42\"".into()),
            last_modified: Some("Wed, 11 Nov 2026 00:00:00 GMT".into()),
        },
        stacks: taskboard_domain::SyncValidators {
            etag: Some("\"s42\"".into()),
            last_modified: Some("Wed, 11 Nov 2026 00:00:01 GMT".into()),
        },
        archived_stacks: taskboard_domain::SyncValidators::default(),
    };
    let label = taskboard_domain::RemoteLabel {
        id: taskboard_domain::RemoteLabelRef {
            board: taskboard_domain::RemoteBoardId::deck(42),
            label: taskboard_domain::RemoteLabelId::deck(7),
        },
        title: "urgent".into(),
        color: "ff0000".into(),
        deleted_at: None,
        last_modified: ts(T0),
    };
    let mut labelled = golden_card(10, "offline card", T0);
    labelled.labels = std::collections::BTreeSet::from([taskboard_domain::RemoteLabelId::deck(7)]);
    s.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::from_millis(250),
            connector: taskboard_domain::test_support::test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: taskboard_domain::RemoteBoardId::deck(42),
                        title: "golden".into(),
                        color: "3366cc".into(),
                        archived: false,
                        deleted_at: None,
                        last_modified: ts(T0),
                    },
                    stacks: vec![golden_stack(T0)],
                    tasks: vec![labelled, golden_card(11, "second card", T0)],
                    labels: vec![label],
                },
            )),
            validators: filled,
            pushes: vec![taskboard_domain::PushOutcome {
                op: queued_op,
                result: taskboard_domain::PushResult::Applied {
                    echo: Some(taskboard_domain::RemoteEcho::Task(golden_card(
                        10,
                        "offline card",
                        T0,
                    ))),
                },
            }],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    // Deterministic settle: the echo adopted the card's remote ref.
    wait_for_task(&s, |t| {
        t.remote
            == Some(taskboard_domain::RemoteCardRef {
                board: taskboard_domain::RemoteBoardId::deck(42),
                stack: taskboard_domain::RemoteStackId::deck(1),
                card: taskboard_domain::RemoteCardId::deck(10),
            })
    })
    .await;
    s.snap("s_deck_full_sync_golden");
    drop(s);
}

/// S-files-golden — the files lane's ingestion golden (dispatch chunk
/// 5): a `Files`-tagged snapshot — the folded board as domain rows —
/// through the existing per-field LWW pipeline. The duel legs are the
/// chunk-1 order: the peer row's title carries an *author* stamp at an
/// equal clock, so the authored row wins; the queued offline op
/// settles through `Applied { echo: None }` (files echo semantics:
/// identity needs no echo); the sections document folds a time entry
/// keyed by the domain-UUID card key. A second merge implementation
/// (seq-ordered or author-blind) cannot produce this tree.
#[cfg_attr(miri, ignore)] // insta needs socketpair (environment gate)
#[allow(clippy::too_many_lines)] // one journey: bind, queue, one files cycle, settle
#[tokio::test(start_paused = true)]
async fn s_files_board_sync_golden() {
    const BOARD_UUID: uuid::Uuid = uuid::Uuid::from_u128(0xB0A1D);
    let mut s = Scenario::start_empty().await;
    let CommandOutcome::CreatedBoard(board) = s
        .run(StateCommand::CreateBoard {
            title: "files board".into(),
            color: Color::new("2a9d8f"),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::BindBoard {
        board,
        remote: taskboard_domain::RemoteBoardId::files(BOARD_UUID),
        connector: taskboard_domain::ConnectorId::from("files-sync"),
        upload_local: false,
    })
    .await;
    let CommandOutcome::CreatedStack(stack) = s
        .run(StateCommand::CreateStack {
            board,
            title: "column".into(),
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    // On files the domain UUID *is* the remote identity: the peer's
    // row arriving under the local task's UUID is the same row, and
    // their equal clocks duel on the author leg.
    let CommandOutcome::CreatedTask(local_task) = s
        .run(StateCommand::CreateTask {
            title: "offline card".into(),
            stack,
            order: 1,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    let queued_op = s
        .repo
        .snapshot()
        .outbox
        .iter()
        .find(|pending| pending.op == taskboard_domain::LocalOp::CreateTask(local_task))
        .map(|pending| pending.op_id)
        .expect("the offline create is queued");

    let local_row = s
        .handle
        .shared_state()
        .load_full()
        .tasks
        .get(&local_task)
        .expect("the local row exists")
        .clone();
    // Equal title clocks, different authors: the authored peer row
    // wins (chunk 1's `None < Some` order leg).
    let mut peer_task = local_row.clone();
    peer_task.title = "peer rename".into();
    peer_task.authors.title = Some(taskboard_domain::ids::AuthorId::from_uuid(
        uuid::Uuid::from_u128(0xBEEF),
    ));
    let peer_new_task = {
        let mut row = files_task_row_defaults(ts(T0 + 120));
        row.id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(0xCAFE));
        row.stack = stack;
        row.title = "adopted from peer".into();
        row
    };
    let sections = taskboard_domain::appdata::AppDataDocument {
        format: 1,
        board: taskboard_domain::RemoteBoardId::files(BOARD_UUID),
        sections: taskboard_domain::appdata::AppDataSections {
            time_entries: Some(
                [(
                    // The card key is the domain UUID on files.
                    peer_new_task.id.as_uuid().to_string(),
                    taskboard_domain::appdata::TimeEntryRecord::Entry {
                        task: Some(peer_new_task.id.as_uuid().to_string()),
                        title: "folded entry".into(),
                        start: ts(T0),
                        end: None,
                        created: ts(T0),
                        clock: ts(T0 + 120),
                        kind: taskboard_domain::tracking::TimeEntryKind::Work,
                        by: None,
                        start_stamp: None,
                        end_stamp: None,
                    },
                )]
                .into_iter()
                .collect(),
            ),
            ..taskboard_domain::appdata::AppDataSections::default()
        },
        unknown: BTreeMap::default(),
    };
    s.report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::from_millis(120),
            connector: taskboard_domain::ConnectorId::from("files-sync"),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Files(
                taskboard_domain::remote::FilesBoardSnapshot {
                    board: taskboard_domain::RemoteBoardId::files(BOARD_UUID),
                    up_to_seq: 7,
                    board_row: None,
                    stacks: vec![files_stack_row(stack, ts(T0 + 120), None)],
                    tasks: vec![peer_task, peer_new_task],
                    labels: Vec::new(),
                    sections: Some(Box::new(sections)),
                },
            )),
            validators: taskboard_domain::BoardPullValidators {
                boards: taskboard_domain::SyncValidators::default(),
                stacks: taskboard_domain::SyncValidators::default(),
                archived_stacks: taskboard_domain::SyncValidators::default(),
            },
            pushes: vec![taskboard_domain::PushOutcome {
                op: queued_op,
                result: taskboard_domain::PushResult::Applied { echo: None },
            }],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    // The author leg decides the equal-clock duel; a files board's
    // children carry no remote ids (the domain UUID is the identity).
    wait_for_task(&s, |t| t.title == "peer rename" && t.remote.is_none()).await;
    // The queued create settled through its echo-less Applied.
    wait_for_outbox(&s, 1, "the adopted peer card's op only remains").await;
    s.snap("s_files_board_sync_golden");
    drop(s);
}

/// A peer task row skeleton: zero clocks (an unset field never duels),
/// unset everything else — the caller names id/stack/title.
fn files_task_row_defaults(at: chrono::DateTime<chrono::Utc>) -> taskboard_domain::Task {
    taskboard_domain::Task {
        id: taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(0)),
        remote: None,
        title: String::new(),
        description: String::new(),
        duedate: None,
        scheduled: None,
        done: None,
        stack: taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(0)),
        order: 0,
        label_memberships: BTreeMap::new(),
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: taskboard_domain::entities::TaskKind::Standard,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::TaskClocks {
            title: at,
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
    }
}

fn files_stack_row(
    stack: taskboard_domain::StackId,
    at: chrono::DateTime<chrono::Utc>,
    by: Option<taskboard_domain::ids::AuthorId>,
) -> taskboard_domain::Stack {
    let default = ts(0);
    taskboard_domain::Stack {
        id: stack,
        board: taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(0xB0A1D)),
        remote: None,
        title: "column".into(),
        order: 1,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::StackClocks {
            title: at,
            order: default,
            deleted: default,
        },
        authors: taskboard_domain::entities::StackAuthors {
            title: by,
            ..taskboard_domain::entities::StackAuthors::default()
        },
        remote_seen: None,
    }
}

async fn wait_for_outbox(s: &Scenario, expected: usize, why: &'static str) {
    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            if s.repo.snapshot().outbox.len() == expected {
                break;
            }
            tokio::time::advance(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .expect(why);
}

fn golden_stack(at: i64) -> taskboard_domain::RemoteStack {
    taskboard_domain::RemoteStack {
        id: taskboard_domain::RemoteStackRef {
            board: taskboard_domain::RemoteBoardId::deck(42),
            stack: taskboard_domain::RemoteStackId::deck(1),
        },
        title: "column".into(),
        order: 1,
        archived: false,
        deleted_at: None,
        last_modified: ts(at),
    }
}

fn golden_card(card: u64, title: &str, at: i64) -> taskboard_domain::RemoteTask {
    taskboard_domain::RemoteTask {
        id: taskboard_domain::RemoteCardRef {
            board: taskboard_domain::RemoteBoardId::deck(42),
            stack: taskboard_domain::RemoteStackId::deck(1),
            card: taskboard_domain::RemoteCardId::deck(card),
        },
        title: title.into(),
        description: String::new(),
        duedate: None,
        scheduled: None,
        done: None,
        stack: taskboard_domain::RemoteStackId::deck(1),
        order: 1,
        labels: std::collections::BTreeSet::default(),
        archived: false,
        last_modified: ts(at),
        created_at: ts(at),
    }
}

// ---------------------------------------------------------------------
// S42 — the reopen journey (the time-storage round, parent D9/UX
// US-1/US-4): a tracked entry closes, reopens (close-all across
// families, the fresh end stamp), and its undo restores the closed row
// byte-exact through the verbatim synthesis verb. The journal dumps
// the commands verbatim — the scenario pins the new variants' disk
// shape and the PreImage::TimeEntry pre-images.
// ---------------------------------------------------------------------

#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s42_reopen_and_undo_enter_the_disk_contract() {
    let mut s = Scenario::start_with({
        let mut state = seed_board_state("kiosk");
        let board = *state.boards.keys().next().expect("one board");
        let stack = taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(201));
        state
            .stacks
            .insert(stack, common::backlog_stack(stack, board));
        let task = common::due_task(
            taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(202)),
            stack,
            None,
        );
        state.tasks.insert(task.id, task);
        state
    })
    .await;
    let task = s
        .handle
        .shared_state()
        .load()
        .tasks
        .keys()
        .next()
        .copied()
        .expect("seed task");
    let CommandOutcome::TrackingStarted { entry, .. } = s
        .run(StateCommand::StartTracking {
            task,
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
        })
        .await
    else {
        panic!("wrong receipt");
    };
    s.run(StateCommand::StopTracking).await;
    s.snap("s42a");

    // The reopen: the entry becomes the running timer again.
    s.run(StateCommand::ReopenTimeEntry { id: entry.id }).await;
    s.snap("s42b");

    // The undo restores the closed row exactly (the close-all closure
    // is a separate fact — nothing else ran here).
    s.run(StateCommand::Undo).await;
    s.snap("s42c");
}

// ---------------------------------------------------------------------
// S43 — the pause-span journey (the time-storage round, parent
// D19/D20/UX US-5/US-6): the commanded span mints the D20 triple under
// one clock leg (the engine derives the legacy through-date), an edit
// extends, and the undo restores the pre-edit triple field-scoped
// through RestoreHabitPause. The journal dumps the reshaped
// `pause: Option<PlannedPause>` payloads verbatim.
// ---------------------------------------------------------------------

#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn s43_pause_span_sequences_enter_the_disk_contract() {
    let mut s = Scenario::start().await;
    let board = s.board_id();
    let CommandOutcome::HabitCreated(habit) = s
        .run(StateCommand::CreateHabit {
            board,
            title: "stretch".into(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(1).unwrap(),
            ),
        })
        .await
    else {
        panic!("wrong receipt");
    };
    // The adapter-law span on the engine's UTC-midnight calendar: from
    // = today's window open (T0 = 1970-01-01T10:00Z), until = the
    // morning after the picked through-day (today + 2).
    let day = taskboard_domain::days::DayCalendar {
        day_start_time: chrono::NaiveTime::MIN,
        offset: chrono::FixedOffset::east_opt(0).unwrap(),
    };
    let today = day.today(common::ts(T0));
    let span = |through: chrono::NaiveDate| {
        Some(taskboard_domain::habit::PlannedPause {
            from: day.day_first_instant(today),
            until: day.day_first_instant(through.succ_opt().expect("through + 1 is representable")),
        })
    };
    let through_a = today.checked_add_days(chrono::Days::new(2)).unwrap();
    s.run(StateCommand::PauseHabit {
        habit,
        pause: span(through_a),
    })
    .await;
    s.snap("s43a");

    // The edit-extend (the vacation runs long).
    let through_b = today.checked_add_days(chrono::Days::new(9)).unwrap();
    s.run(StateCommand::PauseHabit {
        habit,
        pause: span(through_b),
    })
    .await;
    s.snap("s43b");

    // The undo restores the pre-edit triple field-scoped.
    s.run(StateCommand::Undo).await;
    s.snap("s43c");
}
