// SPDX-License-Identifier: MIT OR Apache-2.0
//! Fixtures shared by the state crate's integration suites: the logical
//! test clock, a board-bearing persisted seed, and stranger ids. Each
//! test binary uses a different subset, hence the module-level
//! `dead_code` allowance.

#![allow(dead_code)]

use chrono::TimeZone as _;

use taskboard_domain::idgen::IdGenerator;
use taskboard_domain::test_support::CountingIds;
use taskboard_domain::{Board, PersistedState, TaskId};

pub const T0: i64 = 36_000; // 10:00:00Z

pub fn ts(secs: i64) -> chrono::DateTime<chrono::Utc> {
    chrono::Utc.timestamp_opt(secs, 0).unwrap()
}

/// Logical clock: every message in a scenario observes the same instant
/// unless advanced explicitly. The shared domain double (#1264); the
/// suites keep the `FixedClock` spelling via this alias.
pub type FixedClock = taskboard_domain::test_support::ManualClock;

/// A live (unbound) board with a deterministic id — no command creates
/// boards, so scenarios seed one.
pub fn board(title: &str) -> Board {
    let ids = CountingIds::new();
    Board {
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
    }
}

/// The suites' standard stack row: "backlog", order 1, clocks at `T0`.
#[must_use]
pub fn backlog_stack(
    id: taskboard_domain::StackId,
    board: taskboard_domain::BoardId,
) -> taskboard_domain::Stack {
    taskboard_domain::Stack {
        id,
        remote: None,
        board,
        title: "backlog".into(),
        order: 1,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::StackClocks {
            title: ts(T0),
            order: ts(T0),
            deleted: ts(T0),
        },
        authors: taskboard_domain::entities::StackAuthors::default(),
        remote_seen: None,
    }
}

/// The suites' standard open task row: "task", order 1, clocks at `T0`,
/// due at `duedate_secs` when given.
#[must_use]
pub fn due_task(
    id: TaskId,
    stack: taskboard_domain::StackId,
    duedate_secs: Option<i64>,
) -> taskboard_domain::Task {
    use taskboard_domain::{Task, TaskClocks};

    Task {
        id,
        remote: None,
        title: "task".into(),
        description: String::new(),
        duedate: duedate_secs.map(ts),
        scheduled: None,
        done: None,
        stack,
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
        remote_seen: None,
        remote_baseline: None,
    }
}

/// The suites' standard label row: unbound, clocks at `T0`.
#[must_use]
pub fn label(
    id: taskboard_domain::LabelId,
    board: taskboard_domain::BoardId,
    title: &str,
    color: &str,
) -> taskboard_domain::Label {
    taskboard_domain::Label {
        id,
        remote: None,
        board,
        title: title.into(),
        color: taskboard_domain::Color::new(color),
        deleted: false,
        clocks: taskboard_domain::entities::LabelClocks {
            title: ts(T0),
            color: ts(T0),
            deleted: ts(T0),
        },
        authors: taskboard_domain::entities::LabelAuthors::default(),
        remote_seen: None,
    }
}

/// A live board + one stack ("backlog", id 500) + one open task (id 600)
/// due at `duedate_secs` — the minimal engine seed for the settings and
/// reminder suites (single stack/task, so "the" task is well-defined).
#[must_use]
pub fn seed_stack_with_due_task(duedate_secs: Option<i64>) -> PersistedState {
    let board = board("board");
    let stack = backlog_stack(
        taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(500)),
        board.id,
    );
    let task = due_task(
        TaskId::from_uuid(uuid::Uuid::from_u128(600)),
        stack.id,
        duedate_secs,
    );
    let mut state = PersistedState::default();
    state.boards.insert(board.id, board);
    state.stacks.insert(stack.id, stack);
    state.tasks.insert(task.id, task);
    state
}

/// A persisted state holding exactly one live board.
pub fn seed_board_state(title: &str) -> PersistedState {
    let board = board(title);
    let mut state = PersistedState::default();
    state.boards.insert(board.id, board);
    state
}

/// [`seed_board_state`] with the board bound: the per-board status
/// semantics (failed reports, offline transitions) address bound boards,
/// so scenarios exercising them seed this shape.
#[must_use]
pub fn seed_bound_board_state(title: &str) -> PersistedState {
    let mut state = seed_board_state(title);
    let board = state.boards.values_mut().next().expect("one board");
    board.remote =
        taskboard_domain::test_support::test_binding(taskboard_domain::RemoteBoardId::deck(42));
    state
}

/// A `Completed` report's validator triple with empty header sets: no
/// `UpsertValidators` action can follow (nothing stored to differ from).
pub fn test_validators() -> taskboard_domain::BoardPullValidators {
    let empty = taskboard_domain::SyncValidators::default();
    taskboard_domain::BoardPullValidators {
        boards: empty.clone(),
        stacks: empty.clone(),
        archived_stacks: empty,
    }
}

/// An id guaranteed absent from the current scenario: burned from a fresh
/// counter far past any id count a scenario can reach.
pub fn stranger_task_id() -> TaskId {
    let ids = CountingIds::new();
    for _ in 0..1_000 {
        ids.new_op_id();
    }
    ids.new_task_id()
}

/// An id guaranteed absent from the current scenario (board analogue of
/// [`stranger_task_id`]).
pub fn stranger_board_id() -> taskboard_domain::BoardId {
    let ids = CountingIds::new();
    for _ in 0..1_000 {
        ids.new_op_id();
    }
    ids.new_board_id()
}

/// Fails the first `failures` applies with `Unavailable`, then delegates —
/// non-mutating on failure, matching transactional reality.
#[derive(Debug)]
pub struct FlakyRepository {
    inner: taskboard_domain::test_support::InMemoryRepository,
    remaining_failures: std::sync::atomic::AtomicU32,
}

impl FlakyRepository {
    pub fn new(failures: u32, state: PersistedState) -> Self {
        Self {
            inner: taskboard_domain::test_support::InMemoryRepository::with_state(state),
            remaining_failures: std::sync::atomic::AtomicU32::new(failures),
        }
    }

    /// Re-arms the failure injector (the edge-trigger test walks the
    /// fail -> recover -> fail cycle).
    pub fn rearm(&self, failures: u32) {
        self.remaining_failures
            .store(failures, std::sync::atomic::Ordering::SeqCst);
    }
}

impl taskboard_domain::persistence::StateRepository for FlakyRepository {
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
        Box::pin(async move {
            let should_fail = self
                .remaining_failures
                .try_update(
                    std::sync::atomic::Ordering::SeqCst,
                    std::sync::atomic::Ordering::SeqCst,
                    |n| (n > 0).then(|| n - 1),
                )
                .is_ok();
            if should_fail {
                return Err(taskboard_domain::persistence::RepositoryError::Unavailable);
            }
            self.inner.apply(actions).await
        })
    }
}

/// Counts applies (the P-N quiet-tick pin): delegates everything to the
/// in-memory interpreter, remembers how many batches landed.
#[derive(Debug)]
pub struct CountingRepository {
    inner: taskboard_domain::test_support::InMemoryRepository,
    applies: std::sync::atomic::AtomicU32,
}

impl CountingRepository {
    pub fn new(state: PersistedState) -> Self {
        Self {
            inner: taskboard_domain::test_support::InMemoryRepository::with_state(state),
            applies: std::sync::atomic::AtomicU32::new(0),
        }
    }

    pub fn applies(&self) -> u32 {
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

// ---- engine-boot plumbing (shared with the watch-metric pins; the
// Sonar new-code duplication gate keeps one home per harness block) ----

use std::sync::Arc;

use taskboard_domain::{
    AppState, Clock, ConnectorId, DeckFeatures, NotifierMessage, PushOutcome, RemoteBoard,
    RemoteBoardSnapshot, SettingsSnapshot, StateRepository, SyncCommand, SyncReport, SystemEvent,
    UserDataReport,
};
use taskboard_state::{DayRollConfig, EngineHandle};

/// The engine boot's channel plumbing, shared by the engine suite and
/// the watch-metric pins: every channel pair is built here — the one
/// home of the spawn arg list — and the driveable halves ride the
/// return tuple.
///
/// # Panics
///
/// Panics if the engine fails to boot — a fixture error, not an input
/// condition.
#[allow(clippy::too_many_arguments)] // the injected seams ARE the constructor
pub async fn spawn_engine_with_user_data(
    repo: Arc<dyn StateRepository>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
    settings: SettingsSnapshot,
    day_roll: DayRollConfig,
    author: Option<taskboard_domain::ids::AuthorId>,
) -> (
    EngineHandle,
    tokio::sync::mpsc::Receiver<SyncCommand>,
    tokio::sync::mpsc::Sender<SyncReport>,
    tokio::sync::mpsc::Sender<UserDataReport>,
    tokio::sync::broadcast::Sender<SystemEvent>,
    tokio::sync::mpsc::Receiver<NotifierMessage>,
    tokio::task::JoinHandle<()>,
) {
    let (sync_out, sync_in) = tokio::sync::mpsc::channel::<SyncCommand>(8);
    let (report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
    let (user_data_tx, user_data) = tokio::sync::mpsc::channel::<UserDataReport>(4);
    let (system_tx, system_rx) = tokio::sync::broadcast::channel::<SystemEvent>(8);
    let (notifier, notifications) = tokio::sync::mpsc::channel::<NotifierMessage>(64);
    let (handle, join) = taskboard_state::spawn_state_engine_with_user_data(
        repo,
        ids,
        clock,
        sync_out,
        report_rx,
        user_data,
        system_tx.clone(),
        system_rx,
        notifier,
        settings,
        day_roll,
        author,
    )
    .await
    .expect("engine boots");
    (
        handle,
        sync_in,
        report_tx,
        user_data_tx,
        system_tx,
        notifications,
        join,
    )
}

/// Polls `predicate` against the shared state, stepping paused time in
/// 5 ms `advance` turns under the virtual deadline — never a fixed sleep.
pub async fn eventually(handle: &EngineHandle, pred: impl Fn(&AppState) -> bool) {
    let deadline = std::time::Duration::from_secs(60);
    tokio::time::timeout(deadline, async {
        loop {
            if pred(&handle.shared_state().load_full()) {
                return;
            }
            tokio::time::advance(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("predicate satisfied within the deadline");
}

/// A `Completed` report over `snapshot` with the suites' neutral
/// defaults: no app-data evidence, no pushes, the conditional-read
/// triple empty, and the far-future read stamp.
#[must_use]
pub fn completed_report(connector: ConnectorId, snapshot: RemoteBoardSnapshot) -> SyncReport {
    SyncReport::Completed {
        app_data: taskboard_domain::AppDataEvidence::Absent,
        duration: std::time::Duration::ZERO,
        connector,
        snapshot: Box::new(snapshot),
        validators: test_validators(),
        pushes: Vec::new(),
        read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
        features: DeckFeatures::CONSERVATIVE,
    }
}

/// A `Failed` report over `pushes` with the suites' neutral defaults:
/// zero duration, the network verdict, and the far-future read stamp.
#[must_use]
pub fn failed_report(
    connector: ConnectorId,
    board: Option<taskboard_domain::RemoteBoardId>,
    pushes: Vec<PushOutcome>,
) -> SyncReport {
    SyncReport::Failed {
        duration: std::time::Duration::ZERO,
        board,
        connector,
        kind: taskboard_domain::SyncErrorKind::Network,
        pushes,
        read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
        features: DeckFeatures::CONSERVATIVE,
    }
}

/// A `Completed` Deck report's snapshot over one remote board.
#[must_use]
pub fn deck_snapshot(board: RemoteBoard) -> RemoteBoardSnapshot {
    RemoteBoardSnapshot::Deck(taskboard_domain::DeckBoardSnapshot {
        board,
        stacks: Vec::new(),
        tasks: Vec::new(),
        labels: Vec::new(),
    })
}

/// A `Completed` Files report's snapshot over one files-bound board.
#[must_use]
pub fn files_snapshot(board: taskboard_domain::RemoteBoardId) -> RemoteBoardSnapshot {
    RemoteBoardSnapshot::Files(taskboard_domain::remote::FilesBoardSnapshot {
        board,
        up_to_seq: 1,
        board_row: None,
        stacks: Vec::new(),
        tasks: Vec::new(),
        labels: Vec::new(),
        sections: None,
    })
}

/// The Deck push outcome for `op` with no echo (the stranger-op shape).
#[must_use]
pub fn applied_push(op: taskboard_domain::OpId) -> PushOutcome {
    PushOutcome {
        op,
        result: taskboard_domain::PushResult::Applied { echo: None },
    }
}
