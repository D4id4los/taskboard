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

use taskboard_domain::test_support::tracing_recorder::{RecordedEvent, TracingRecorder};
use taskboard_domain::{LocalOp, OpId, PendingOp, PersistedState, SyncCommand, SyncReport};
use tracing_subscriber::layer::SubscriberExt as _;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

use crate::common::actor_fixtures::{
    bound_board, bound_stack, bound_task, cfg, mount_standard_pull, next_report, settings,
    spawn_with_settings,
};
use crate::common::hermetic::{BOARD, STACK, T, card_json, start_server, ts, uuid};

/// The watch events for one `watch_metric` value, oldest first.
fn metric_events(recorder: &TracingRecorder, watch_metric: &str) -> Vec<RecordedEvent> {
    recorder
        .recorded_events()
        .into_iter()
        .filter(|event| event.fields.get("watch_metric").map(String::as_str) == Some(watch_metric))
        .collect()
}

/// The watch fixture: a bound board, stack, and task, plus `count`
/// duplicate `UpdateTask` ops on that one task — the push-burst shape.
fn repo_with_duplicate_updates(
    count: usize,
) -> Arc<taskboard_domain::test_support::InMemoryRepository> {
    let mut state = PersistedState::default();
    state.boards.insert(bound_board().id, bound_board());
    let stack = bound_stack(2, STACK);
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
    mount_standard_pull(
        &server,
        &serde_json::json!([]),
        serde_json::json!([card_json(55, "edited locally")]),
    )
    .await;

    let recorder = TracingRecorder::default();
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::Registry::default().with(recorder.clone()),
    );

    let mut actor = spawn_with_settings(&server, repo_with_duplicate_updates(3), cfg(), settings());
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

    let mut actor = spawn_with_settings(&server, repo, cfg(), settings());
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
