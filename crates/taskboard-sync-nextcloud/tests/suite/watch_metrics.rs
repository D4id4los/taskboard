// SPDX-License-Identifier: MIT OR Apache-2.0
//! The #131/#138 Deck-connector scale-watch pins: the push phase's
//! `RemoteIndex` rebuild timing and the board/orphan drains' outbox
//! burst metrics, asserted structurally through the shared recording
//! `tracing` layer — typed levels and field values, never log text
//! (AGENTS.md §5).
//!
//! Determinism: `#[tokio::test(start_paused)]` over real wiremock I/O
//! (the A-series posture); cycles fire on nudges only.

use std::sync::Arc;
use std::time::Duration;

use taskboard_domain::test_support::tracing_recorder::TracingRecorder;
use taskboard_domain::{
    Board, ConnectorId, LocalOp, OpId, PendingOp, PersistedState, RemoteBoardId, StackClocks,
    SyncCommand, SyncReport, Task, TaskClocks,
};
use taskboard_sync_nextcloud::{DeckClient, SyncActorConfig, spawn_sync_actor};
use tokio::sync::{broadcast, mpsc};
use tracing_subscriber::layer::SubscriberExt as _;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::common::FixedClock;
use crate::common::hermetic::{
    BOARD, STACK, T, board_json, boards_json, card_json, stacks_json, start_server, ts, uuid,
};

/// No poll ticks inside the test horizon: cycles fire on nudges only,
/// keeping the wiremock request observables exact.
fn settings() -> taskboard_domain::SettingsSnapshot {
    taskboard_domain::SettingsSnapshot {
        poll_interval_secs: taskboard_domain::TickSecs::new(3_600).expect("nonzero"),
        backoff_initial_secs: taskboard_domain::TickSecs::new(1).expect("nonzero"),
        backoff_max_secs: taskboard_domain::TickSecs::new(4).expect("nonzero"),
        ..taskboard_domain::SettingsSnapshot::default()
    }
}

/// The actor plus every channel half a test needs.
struct Actor {
    commands: mpsc::Sender<SyncCommand>,
    reports: mpsc::Receiver<SyncReport>,
    /// Kept for symmetry with the A-series harness; detached at drop.
    #[allow(dead_code)]
    join: tokio::task::JoinHandle<()>,
}

fn task_clocks() -> TaskClocks {
    TaskClocks {
        title: ts(T),
        description: ts(T),
        duedate: ts(T),
        scheduled: ts(T),
        done: ts(T),
        position: ts(T),
        effort: ts(T),
        importance: ts(T),
        urgency: ts(T),
        recur: ts(T),
        kind: ts(T),
        archived: ts(T),
        deleted: ts(T),
    }
}

fn bound_board() -> Board {
    Board {
        id: taskboard_domain::BoardId::from(uuid(1)),
        remote: Some(taskboard_domain::RemoteBoardBinding {
            connector: ConnectorId::from("nextcloud"),
            board: RemoteBoardId::deck(BOARD),
        }),
        title: "board".into(),
        color: taskboard_domain::Color::new("00ff00"),
        archived: false,
        deleted: false,
        clocks: taskboard_domain::BoardClocks {
            title: ts(T),
            color: taskboard_domain::BoardClocks::epoch(),
            archived: taskboard_domain::BoardClocks::epoch(),
            deleted: taskboard_domain::BoardClocks::epoch(),
        },
        authors: taskboard_domain::entities::BoardAuthors::default(),
        remote_seen: Some(ts(T)),
    }
}

fn bound_stack() -> taskboard_domain::Stack {
    taskboard_domain::Stack {
        id: taskboard_domain::StackId::from(uuid(2)),
        remote: Some(taskboard_domain::RemoteStackRef {
            board: RemoteBoardId::deck(BOARD),
            stack: taskboard_domain::RemoteStackId::deck(STACK),
        }),
        board: taskboard_domain::BoardId::from(uuid(1)),
        title: "col".into(),
        order: 0,
        archived: false,
        deleted: false,
        clocks: StackClocks {
            title: ts(T),
            order: ts(T),
            deleted: ts(T),
        },
        authors: taskboard_domain::entities::StackAuthors::default(),
        remote_seen: Some(ts(T)),
    }
}

/// A task bound to card 55 under the bound stack.
fn bound_task() -> Task {
    Task {
        id: taskboard_domain::TaskId::from(uuid(10)),
        remote: Some(taskboard_domain::RemoteCardRef {
            board: RemoteBoardId::deck(BOARD),
            stack: taskboard_domain::RemoteStackId::deck(STACK),
            card: taskboard_domain::RemoteCardId::deck(55),
        }),
        title: "edited locally".into(),
        description: String::new(),
        duedate: None,
        scheduled: None,
        done: None,
        stack: taskboard_domain::StackId::from(uuid(2)),
        order: 5,
        label_memberships: std::collections::BTreeMap::new(),
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: taskboard_domain::entities::TaskKind::Standard,
        archived: false,
        deleted: false,
        clocks: task_clocks(),
        authors: taskboard_domain::entities::TaskAuthors::default(),
        remote_seen: Some(ts(T)),
        remote_baseline: None,
    }
}

/// The watch fixture: a bound board, stack, and task, plus `count`
/// duplicate `UpdateTask` ops on that one task — the push-burst shape.
fn repo_with_duplicate_updates(
    count: usize,
) -> Arc<taskboard_domain::test_support::InMemoryRepository> {
    let mut state = PersistedState::default();
    state.boards.insert(bound_board().id, bound_board());
    let stack = bound_stack();
    state.stacks.insert(stack.id, stack);
    let task = bound_task();
    state.tasks.insert(task.id, task);
    for seq in 0..count {
        state.outbox.push(PendingOp {
            op_id: OpId(uuid(100 + seq as u128)),
            op: LocalOp::UpdateTask(taskboard_domain::TaskId::from(uuid(10))),
            queued_at: ts(T),
        });
    }
    Arc::new(taskboard_domain::test_support::InMemoryRepository::with_state(state))
}

fn spawn(
    server: &MockServer,
    repo: Arc<taskboard_domain::test_support::InMemoryRepository>,
) -> Actor {
    repo.set_settings(settings());
    // No armed client transport (the #1485 paused-clock posture): a
    // local wiremock response cannot genuinely stall.
    let client = DeckClient::with_test_timeouts(&server.uri(), "u", "t", None, None).unwrap();
    let (commands, command_rx) = mpsc::channel(16);
    let (report_tx, report_rx) = mpsc::channel(16);
    let (system_tx, _system_rx) = broadcast::channel(16);
    let join = spawn_sync_actor(
        ConnectorId::from("nextcloud"),
        client,
        repo,
        command_rx,
        report_tx,
        system_tx,
        SyncActorConfig {
            clock: Arc::new(FixedClock::new(ts(T + 1000))),
            day: taskboard_domain::DayCalendar {
                day_start_time: chrono::NaiveTime::MIN,
                offset: taskboard_state::DayRollConfig::disabled().offset,
            },
            author: None,
        },
    );
    Actor {
        commands,
        reports: report_rx,
        join,
    }
}

/// Receives the next report, advancing (paused) time only while waiting;
/// bounded in wall-clock so a wedged actor fails instead of hanging.
async fn next_report(actor: &mut Actor) -> SyncReport {
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    loop {
        if let Ok(report) = actor.reports.try_recv() {
            return report;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "actor produced no report within the deadline"
        );
        tokio::time::advance(Duration::from_millis(10)).await;
    }
}

/// The watch events for one `watch_metric` value, oldest first.
fn metric_events(
    recorder: &TracingRecorder,
    watch_metric: &str,
) -> Vec<taskboard_domain::test_support::tracing_recorder::RecordedEvent> {
    recorder
        .recorded_events()
        .into_iter()
        .filter(|event| event.fields.get("watch_metric").map(String::as_str) == Some(watch_metric))
        .collect()
}

/// The one behaviour (#131 + #138): a push cycle over a bound board
/// times its `RemoteIndex` push-overlay build (`deck_push_plan`) and
/// measures the board drain's burst — 3 duplicate updates on one task
/// coalesce to 1 planned group with 2 redundant siblings.
#[allow(clippy::too_many_lines)] // the pull+push mounts ARE the scenario
#[tokio::test(start_paused = true)]
async fn deck_push_cycle_emits_remote_index_and_outbox_burst_metrics() {
    let server = start_server().await;
    // The push: pre-flight GET then the full-send PUT, both answering.
    Mock::given(method("GET"))
        .and(path(format!(
            "/index.php/apps/deck/api/v1.0/boards/{BOARD}/stacks/{STACK}/cards/55"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(card_json(55, "edited locally")))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!(
            "/index.php/apps/deck/api/v1.0/boards/{BOARD}/stacks/{STACK}/cards/55"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(card_json(55, "edited locally")))
        .mount(&server)
        .await;
    // The pull after the push.
    Mock::given(method("GET"))
        .and(path("/index.php/apps/deck/api/v1.0/boards".to_string()))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("ETag", "\"gen-1\"")
                .set_body_string(boards_json(false, &serde_json::json!([]))),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/index.php/apps/deck/api/v1.0/boards/{BOARD}"
        )))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("ETag", "\"gen-1\"")
                .set_body_string(board_json(false, &serde_json::json!([]))),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/index.php/apps/deck/api/v1.0/boards/{BOARD}/stacks"
        )))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("ETag", "\"gen-1\"")
                .set_body_string(stacks_json(&serde_json::json!([card_json(
                    55,
                    "edited locally"
                )]))),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/index.php/apps/deck/api/v1.0/boards/{BOARD}/stacks/archived"
        )))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("ETag", "\"gen-1\"")
                .set_body_string("[]"),
        )
        .mount(&server)
        .await;

    let recorder = TracingRecorder::default();
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::Registry::default().with(recorder.clone()),
    );

    let mut actor = spawn(&server, repo_with_duplicate_updates(3));
    actor
        .commands
        .send(SyncCommand::SyncNow)
        .await
        .expect("commands channel open");
    let report = next_report(&mut actor).await;
    assert!(
        matches!(report, SyncReport::Completed { .. }),
        "the cycle completes: {report:?}"
    );

    let rebuilds = metric_events(&recorder, "remote_index_rebuild");
    assert_eq!(rebuilds.len(), 1, "one rebuild sample per cycle");
    assert_eq!(
        rebuilds[0].fields.get("site").map(String::as_str),
        Some("deck_push_plan")
    );
    assert!(
        rebuilds[0].fields.contains_key("elapsed_ms"),
        "the rebuild event names its timing"
    );

    let bursts = metric_events(&recorder, "outbox_push_burst");
    assert_eq!(bursts.len(), 1, "one burst sample per board drain");
    let event = &bursts[0];
    assert_eq!(
        event.fields.get("site").map(String::as_str),
        Some("deck_board_drain")
    );
    assert_eq!(
        event.fields.get("queued_ops").map(String::as_str),
        Some("3")
    );
    assert_eq!(
        event.fields.get("distinct_entities").map(String::as_str),
        Some("1")
    );
    assert_eq!(
        event.fields.get("coalescible_ops").map(String::as_str),
        Some("2")
    );
    assert_eq!(
        event.fields.get("planned_groups").map(String::as_str),
        Some("1")
    );
}

/// The one behaviour (#138, the zero-board leg): a standalone orphan
/// drain measures its burst — 2 duplicate `UpdateBoard` ops on a wiped
/// board collapse to 1 synthetic group with 1 redundant sibling, and no
/// remote request is needed.
#[tokio::test(start_paused = true)]
async fn deck_standalone_orphan_drain_emits_outbox_burst_metrics() {
    let server = start_server().await;
    let mut state = PersistedState::default();
    // No bound boards: the cycle takes the standalone orphan drain. Two
    // duplicate UpdateBoard ops on a wiped board id (owning_board None).
    for seq in 0..2u128 {
        state.outbox.push(PendingOp {
            op_id: OpId(uuid(200 + seq)),
            op: LocalOp::UpdateBoard(taskboard_domain::BoardId::from(uuid(9_999))),
            queued_at: ts(T),
        });
    }
    let repo = Arc::new(taskboard_domain::test_support::InMemoryRepository::with_state(state));

    let recorder = TracingRecorder::default();
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::Registry::default().with(recorder.clone()),
    );

    let mut actor = spawn(&server, repo);
    actor
        .commands
        .send(SyncCommand::SyncNow)
        .await
        .expect("commands channel open");
    let report = next_report(&mut actor).await;
    assert!(
        matches!(report, SyncReport::Failed { .. }),
        "the zero-board cycle reports NoBoard: {report:?}"
    );

    let bursts = metric_events(&recorder, "outbox_push_burst");
    assert_eq!(bursts.len(), 1, "one burst sample for the orphan drain");
    let event = &bursts[0];
    assert_eq!(
        event.fields.get("site").map(String::as_str),
        Some("deck_orphan_drain")
    );
    assert_eq!(
        event.fields.get("queued_ops").map(String::as_str),
        Some("2")
    );
    assert_eq!(
        event.fields.get("distinct_entities").map(String::as_str),
        Some("1")
    );
    assert_eq!(
        event.fields.get("coalescible_ops").map(String::as_str),
        Some("1")
    );
    assert_eq!(
        event.fields.get("planned_groups").map(String::as_str),
        Some("1")
    );
}
