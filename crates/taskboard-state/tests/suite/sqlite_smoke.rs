// SPDX-License-Identifier: MIT OR Apache-2.0
//! I1: engine ↔ port adapter ↔ storage actor ↔ sqlite in one routing
//! smoke. One command round-trips durably; a second engine boot on the
//! same file-backed database hydrates the task.
//!
//! Environment gate, not a weakened assertion: the smoke creates a real
//! temp directory (`mkdir` is unavailable under Miri isolation) and
//! drives sqlite FFI, both outside testing-strategy §10's Miri scope —
//! the routing logic it exercises is Miri-covered by the A-series.

use std::sync::Arc;

use taskboard_domain::NotifierMessage;
use taskboard_domain::persistence::StateRepository;
use taskboard_domain::test_support::CountingIds;
use taskboard_domain::{CommandOutcome, StateCommand, SyncCommand, SyncReport, SystemEvent};
use taskboard_state::spawn_state_engine;

use crate::common;

use crate::common::{FixedClock, T0};

#[cfg_attr(miri, ignore)] // tempdir mkdir + sqlite FFI (environment gate)
#[tokio::test]
async fn i1_engine_roundtrips_durably_through_the_sqlite_actor() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("taskboard.db");

    // First boot: seed a live board (no command creates boards), then
    // author one stack + one task through the full stack.
    {
        let repo = taskboard_storage_sqlite::open(
            &db_path,
            taskboard_domain::ConnectorId::from("nextcloud"),
        )
        .await
        .expect("db opens");
        let (storage, storage_join) = taskboard_storage_sqlite::spawn_storage_actor(Arc::new(repo));
        let repo_port: Arc<dyn StateRepository> = Arc::new(storage);
        let board = seeded_board();
        repo_port
            .apply(vec![taskboard_domain::PersistenceAction::UpsertBoard(
                board,
            )])
            .await
            .expect("board seeded");
        let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<SyncCommand>(8);
        let (report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
        let (system_tx, system_rx) = tokio::sync::broadcast::channel::<SystemEvent>(8);

        let (notifier, _notifications) = tokio::sync::mpsc::channel::<NotifierMessage>(64);
        let (engine, engine_join) = spawn_state_engine(
            repo_port,
            Arc::new(CountingIds::new()),
            Arc::new(FixedClock::from_secs(T0)),
            sync_out,
            report_rx,
            system_tx.clone(),
            system_rx,
            notifier,
            taskboard_domain::SettingsSnapshot::default(),
            taskboard_state::DayRollConfig::disabled(),
            None,
        )
        .await
        .expect("engine boots");

        let board_id = seeded_board().id;
        let stack = engine
            .execute(StateCommand::CreateStack {
                board: board_id,
                title: "todo".into(),
                order: 1,
            })
            .await
            .expect("accepted");
        let CommandOutcome::CreatedStack(stack_id) = stack else {
            panic!("wrong receipt: {stack:?}");
        };
        engine
            .execute(StateCommand::CreateTask {
                title: "durable".into(),
                stack: stack_id,
                order: 1,
            })
            .await
            .expect("accepted");
        engine.flush().await; // durability barrier before shutdown

        system_tx.send(SystemEvent::Shutdown).expect("broadcast");
        // The drain ends when the reports channel closes — drop the
        // sender (the sync actor's stand-in) before awaiting the engine.
        drop(report_tx);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(60), engine_join)
            .await
            .expect("engine drain completes");
        drop(storage_join); // storage actor keeps its own lifecycle
    }

    // Second boot on the same file: the hydration sees the authored data.
    {
        let repo = taskboard_storage_sqlite::open(
            &db_path,
            taskboard_domain::ConnectorId::from("nextcloud"),
        )
        .await
        .expect("db reopens");
        let (storage, _storage_join) =
            taskboard_storage_sqlite::spawn_storage_actor(Arc::new(repo));
        let repo_port: Arc<dyn StateRepository> = Arc::new(storage);
        let hydrated = repo_port.load().await.expect("load");
        assert_eq!(hydrated.stacks.len(), 1);
        assert_eq!(hydrated.tasks.len(), 1);
        assert_eq!(
            hydrated
                .tasks
                .values()
                .next()
                .expect("task persisted")
                .title,
            "durable"
        );
        assert_eq!(
            hydrated.sync.aggregate().pending_ops,
            2,
            "outbox depth derived at load"
        );
    }
}

/// A live board entity with a deterministic id.
fn seeded_board() -> taskboard_domain::Board {
    common::board("board")
}

/// The T8 seed: a live board/stack chain, one task due at T0, and a
/// −90 s explicit rule on it (occurrence T0 − 90).
fn due_rule_seed() -> Vec<taskboard_domain::PersistenceAction> {
    use taskboard_domain::entities::Stack;
    use taskboard_domain::idgen::IdGenerator as _;
    use taskboard_domain::reminders::{ReminderKind, ReminderOffset, ReminderRule};
    use taskboard_domain::{PersistenceAction, Task, TaskClocks};

    let ids = CountingIds::new();
    let board = seeded_board();
    let stack = Stack {
        id: ids.new_stack_id(),
        remote: None,
        board: board.id,
        title: "s".into(),
        order: 1,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::StackClocks {
            title: common::ts(T0),
            order: common::ts(T0),
            deleted: common::ts(T0),
        },
        authors: taskboard_domain::entities::StackAuthors::default(),
        remote_seen: None,
    };
    let task = Task {
        id: ids.new_task_id(),
        remote: None,
        title: "due".into(),
        description: String::new(),
        duedate: Some(common::ts(T0)),
        scheduled: None,
        done: None,
        stack: stack.id,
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
            title: common::ts(T0),
            description: common::ts(T0),
            duedate: common::ts(T0),
            scheduled: common::ts(T0),
            done: common::ts(T0),
            position: common::ts(T0),
            effort: common::ts(T0),
            importance: common::ts(T0),
            urgency: common::ts(T0),
            recur: common::ts(T0),
            kind: common::ts(T0),

            archived: common::ts(T0),
            deleted: common::ts(T0),
        },
        authors: taskboard_domain::entities::TaskAuthors::default(),
        remote_seen: None,
        remote_baseline: None,
    };
    let rule_id = taskboard_domain::ids::ReminderRuleId::from(uuid::Uuid::from_u128(0x28));
    let rule = ReminderRule {
        insistence: taskboard_domain::Insistence::Normal,
        id: rule_id,
        task: task.id,
        kind: ReminderKind::DueOffset(
            ReminderOffset::before(chrono::TimeDelta::try_seconds(-90).unwrap())
                .expect("whole-second"),
        ),
        created_at: common::ts(T0),
        updated_at: common::ts(T0),
        by: None,
    };
    vec![
        PersistenceAction::UpsertBoard(board),
        PersistenceAction::UpsertStack(stack),
        PersistenceAction::UpsertTask(task),
        PersistenceAction::UpsertReminderRule(rule),
    ]
}

/// T8 (the F11-03 double-fire impossibility, end to end): a −90 s rule
/// fires at its occurrence O; the delivery is persisted; a reload
/// through the real sqlite repo re-derives the *same* occurrence — the
/// whole-second type guarantees the recomputed offset matches the
/// column — so nothing re-fires. Pre-fix, a sub-second offset truncated
/// on write and reloaded to a different occurrence.
#[cfg_attr(miri, ignore)] // tempdir mkdir + sqlite FFI (environment gate)
#[tokio::test]
async fn reloaded_rule_never_refires_a_delivered_occurrence() {
    use taskboard_domain::due_firings;
    use taskboard_domain::reminders::{ReminderDefaults, ReminderOffset};

    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("taskboard.db");

    {
        let repo = taskboard_storage_sqlite::open(
            &db_path,
            taskboard_domain::ConnectorId::from("nextcloud"),
        )
        .await
        .expect("db opens");
        let (storage, storage_join) = taskboard_storage_sqlite::spawn_storage_actor(Arc::new(repo));
        let repo_port: Arc<dyn StateRepository> = Arc::new(storage);

        repo_port.apply(due_rule_seed()).await.expect("seeded");

        let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<SyncCommand>(8);
        let (report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
        let (system_tx, system_rx) = tokio::sync::broadcast::channel::<SystemEvent>(8);
        let (notifier, _notifications) = tokio::sync::mpsc::channel::<NotifierMessage>(64);
        let (engine, engine_join) = taskboard_state::spawn_state_engine(
            repo_port,
            Arc::new(CountingIds::new()),
            Arc::new(FixedClock::from_secs(T0)), // now ≥ occurrence: the rule is eligible
            sync_out,
            report_rx,
            system_tx.clone(),
            system_rx,
            notifier,
            taskboard_domain::SettingsSnapshot {
                reminders_enabled: true,
                tick_secs: taskboard_domain::TickSecs::new(1).expect("nonzero"),
                reminder_before: ReminderOffset::at_due(),
                ..taskboard_domain::SettingsSnapshot::default()
            },
            taskboard_state::DayRollConfig::disabled(),
            None,
        )
        .await
        .expect("engine boots");

        // The immediate first tick fires (rule and implicit default)
        // and records the delivery markers; poll for the marker in the
        // shared state, then flush (the durability barrier).
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            loop {
                if !engine
                    .shared_state()
                    .load_full()
                    .reminders
                    .deliveries
                    .is_empty()
                {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the first tick fired and settled");
        engine.flush().await;

        system_tx.send(SystemEvent::Shutdown).expect("broadcast");
        drop(report_tx);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(60), engine_join)
            .await
            .expect("engine drain completes");
        drop(storage_join);
    };

    // Reload through the real sqlite repo and re-evaluate: the delivered
    // occurrence must stay settled.
    let repo =
        taskboard_storage_sqlite::open(&db_path, taskboard_domain::ConnectorId::from("nextcloud"))
            .await
            .expect("db reopens");
    let loaded = repo.load().await.expect("load");
    assert!(
        !loaded.reminders.deliveries.is_empty(),
        "the delivery markers persisted"
    );
    let defaults = ReminderDefaults {
        default_before: ReminderOffset::at_due(),
    };
    let firings = due_firings(
        &loaded.tasks,
        &loaded.tracking,
        &loaded.habits,
        taskboard_domain::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        },
        &loaded.reminders,
        &defaults,
        common::ts(T0 + 3_600),
    );
    assert!(
        firings.is_empty(),
        "a delivered occurrence never re-fires after reload: {firings:?}"
    );
}

/// The undo line over the real stack (ADR 0019): one create + one undo
/// through the full engine↔storage↔sqlite route; a second boot hydrates
/// the moved head (R-U10's v1 contract, end to end).
#[cfg_attr(miri, ignore)] // tempdir mkdir + sqlite FFI (environment gate)
#[tokio::test]
async fn i2_undo_line_survives_a_restart_over_sqlite() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("taskboard.db");

    // First boot: board seed, one stack create, one undo.
    let entry_id = {
        let repo = taskboard_storage_sqlite::open(
            &db_path,
            taskboard_domain::ConnectorId::from("nextcloud"),
        )
        .await
        .expect("db opens");
        let (storage, storage_join) = taskboard_storage_sqlite::spawn_storage_actor(Arc::new(repo));
        let repo_port: Arc<dyn StateRepository> = Arc::new(storage);
        repo_port
            .apply(vec![taskboard_domain::PersistenceAction::UpsertBoard(
                seeded_board(),
            )])
            .await
            .expect("board seeded");
        let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<SyncCommand>(8);
        let (report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
        let (system_tx, system_rx) = tokio::sync::broadcast::channel::<SystemEvent>(8);
        let (notifier, _notifications) = tokio::sync::mpsc::channel::<NotifierMessage>(64);
        let (engine, engine_join) = spawn_state_engine(
            repo_port,
            Arc::new(CountingIds::new()),
            Arc::new(FixedClock::from_secs(T0)),
            sync_out,
            report_rx,
            system_tx.clone(),
            system_rx,
            notifier,
            taskboard_domain::SettingsSnapshot::default(),
            taskboard_state::DayRollConfig::disabled(),
            None,
        )
        .await
        .expect("engine boots");
        let CommandOutcome::CreatedStack(_stack_id) = engine
            .execute(StateCommand::CreateStack {
                board: seeded_board().id,
                title: "todo".into(),
                order: 1,
            })
            .await
            .expect("accepted")
        else {
            panic!("wrong receipt");
        };
        let outcome = engine.execute(StateCommand::Undo).await.expect("accepted");
        let CommandOutcome::Undone { entry } = outcome else {
            panic!("wrong receipt: {outcome:?}");
        };
        engine.flush().await;
        system_tx.send(SystemEvent::Shutdown).expect("broadcast");
        drop(report_tx);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(60), engine_join)
            .await
            .expect("engine drain completes");
        drop(storage_join);
        entry
    };

    // Second boot: the stack is tombstoned, the journal carries the
    // entry, and the head sits on the pre-undo node (the empty line).
    let repo =
        taskboard_storage_sqlite::open(&db_path, taskboard_domain::ConnectorId::from("nextcloud"))
            .await
            .expect("db reopens");
    let hydrated = repo.load().await.expect("load");
    let stack = hydrated.stacks.values().next().expect("stack row");
    assert!(stack.deleted, "the undo landed durably");
    assert_eq!(hydrated.journal.entries.len(), 1);
    assert_eq!(
        hydrated.journal.head, None,
        "the head moved off the only entry: the empty line survives restarts"
    );
    // The undone entry is still queryable by receipt (the tree stays).
    assert_eq!(hydrated.journal.entries[0].id, entry_id);
}
