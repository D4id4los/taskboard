// SPDX-License-Identifier: MIT OR Apache-2.0
//! The #131/#135 scale-watch instrumentation pins: the boot hydration's
//! tombstone/DB-bloat diagnostics and the sync-report ingestion's
//! `RemoteIndex` rebuild metrics, asserted structurally through the
//! shared recording `tracing` layer — typed `tracing::Level`s and
//! structured field values, never log text (AGENTS.md §5).

use std::sync::Arc;

use taskboard_domain::test_support::tracing_recorder::{RecordedEvent, TracingRecorder};
use taskboard_domain::test_support::{CountingIds, InMemoryRepository, mint_board, mint_task};
use taskboard_domain::{OpId, PersistedState, RemoteBoard, RemoteBoardId};
use taskboard_state::EngineHandle;
use tracing_subscriber::layer::SubscriberExt as _;
use uuid::Uuid;

use crate::common::{
    FixedClock, T0, applied_push, completed_report, deck_snapshot, eventually, failed_report,
    files_snapshot, seed_board_state, seed_bound_board_state, spawn_engine_with_user_data, ts,
};

/// The watch events for one `watch_metric` value, oldest first.
fn metric_events(recorder: &TracingRecorder, watch_metric: &str) -> Vec<RecordedEvent> {
    recorder
        .recorded_events()
        .into_iter()
        .filter(|event| event.fields.get("watch_metric").map(String::as_str) == Some(watch_metric))
        .collect()
}

/// One tombstoned task row whose tombstone is stamped at `deleted_at`.
fn dead_task(
    raw: u128,
    stack: taskboard_domain::StackId,
    deleted_at: i64,
) -> taskboard_domain::entities::Task {
    let mut task = mint_task(raw, stack, "dead");
    task.deleted = true;
    task.clocks.deleted = ts(deleted_at);
    task
}

/// Boots the engine over `state` with the recorder installed before the
/// spawn (the boot emits during hydration).
async fn boot(state: PersistedState, recorder: &TracingRecorder) -> EngineHandle {
    let repo = Arc::new(InMemoryRepository::with_state(state));
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::Registry::default().with(recorder.clone()),
    );
    let (handle, _sync_in, _report_tx, _user_data_tx, _system_tx, _notifications, _join) =
        spawn_engine_with_user_data(
            repo,
            Arc::new(CountingIds::new()),
            Arc::new(FixedClock::from_secs(T0)),
            taskboard_domain::SettingsSnapshot::default(),
            taskboard_state::DayRollConfig::disabled(),
            None,
        )
        .await;
    handle
}

/// The one behaviour (#135): booting the engine emits one INFO-level
/// `tombstone_bloat` event carrying the hydrated inventory — per-table
/// counts and the oldest tombstone's age from the injected clock — and
/// no WARN when the state sits under the thresholds.
#[tokio::test(start_paused = true)]
async fn boot_hydration_emits_info_tombstone_diagnostics_under_threshold() {
    let mut state = seed_board_state("board");
    let stack_id = taskboard_domain::StackId::from_uuid(Uuid::from_u128(500));
    // 2 live tasks + 1 tombstoned 2 days before the engine's clock.
    for raw in [600u128, 601] {
        let live = mint_task(raw, stack_id, "live");
        state.tasks.insert(live.id, live);
    }
    let dead = dead_task(602, stack_id, T0 - 2 * 86_400);
    state.tasks.insert(dead.id, dead);

    let recorder = TracingRecorder::default();
    let _handle = boot(state, &recorder).await;

    let events = metric_events(&recorder, "tombstone_bloat");
    assert_eq!(events.len(), 1, "one diagnostics event per boot");
    let boot_event = &events[0];
    assert_eq!(boot_event.level, tracing::Level::INFO);
    // 1 live board + 2 live tasks.
    assert_eq!(
        boot_event.fields.get("total_live").map(String::as_str),
        Some("3")
    );
    assert_eq!(
        boot_event
            .fields
            .get("total_tombstones")
            .map(String::as_str),
        Some("1")
    );
    assert_eq!(
        boot_event
            .fields
            .get("tasks_tombstones")
            .map(String::as_str),
        Some("1")
    );
    assert_eq!(
        boot_event
            .fields
            .get("oldest_tombstone_age_days")
            .map(String::as_str),
        Some("2"),
        "the age comes from the injected clock's instant"
    );
    assert!(
        !boot_event.fields.contains_key("count_exceeded"),
        "the under-threshold event carries no verdict legs"
    );
    assert!(
        events
            .iter()
            .all(|event| event.level != tracing::Level::WARN),
        "no bloat warning under the thresholds"
    );
}

/// The one behaviour (#135, warn leg): a boot whose hydrated inventory
/// sits exactly on the ratio boundary warns once with the ratio leg.
#[tokio::test(start_paused = true)]
async fn boot_hydration_emits_warn_when_tombstone_threshold_exceeded() {
    let mut state = seed_board_state("board");
    let stack_id = taskboard_domain::StackId::from_uuid(Uuid::from_u128(500));
    // 101 live rows (the seeded board + 100 tasks) against 101 dead rows
    // (100 tasks + 1 board): ratio exactly 50%, the ratio floor (100)
    // reached, the absolute count (101 < 500) not.
    for raw in 600u128..700 {
        let live = mint_task(raw, stack_id, "live");
        state.tasks.insert(live.id, live);
    }
    for raw in 700u128..800 {
        let dead = dead_task(raw, stack_id, T0 - 86_400);
        state.tasks.insert(dead.id, dead);
    }
    let mut dead_board = mint_board(8_000, "dead board");
    dead_board.deleted = true;
    dead_board.clocks.deleted = ts(T0 - 86_400);
    state.boards.insert(dead_board.id, dead_board);

    let recorder = TracingRecorder::default();
    let _handle = boot(state, &recorder).await;

    let events = metric_events(&recorder, "tombstone_bloat");
    assert_eq!(events.len(), 1, "one diagnostics event per boot");
    let boot_event = &events[0];
    assert_eq!(boot_event.level, tracing::Level::WARN);
    assert_eq!(
        boot_event
            .fields
            .get("total_tombstones")
            .map(String::as_str),
        Some("101")
    );
    assert_eq!(
        boot_event
            .fields
            .get("tombstone_ratio_pct")
            .map(String::as_str),
        Some("50")
    );
    assert_eq!(
        boot_event.fields.get("count_exceeded").map(String::as_str),
        Some("false")
    );
    assert_eq!(
        boot_event.fields.get("ratio_exceeded").map(String::as_str),
        Some("true")
    );
}

/// The one behaviour (#131): every sync-report arm that rebuilds the
/// `RemoteIndex` emits one `remote_index_rebuild` event naming its site
/// with the timing and scale fields.
#[allow(clippy::too_many_lines)] // the three report fixtures ARE the scenario
#[tokio::test(start_paused = true)]
async fn sync_report_ingestion_emits_remote_index_rebuild_metrics_for_all_three_arms() {
    // One deck-bound board (the Deck and Failed arms) and one
    // files-bound board (the Files arm) in one persisted state.
    let mut state = seed_bound_board_state("board");
    let deck_board = state
        .boards
        .values()
        .next()
        .expect("the deck fixture board")
        .clone();
    let stack = taskboard_domain::test_support::mint_stack(9_002, deck_board.id, "col");
    let task = mint_task(9_003, stack.id, "card");
    state.stacks.insert(stack.id, stack);
    state.tasks.insert(task.id, task);
    let mut files_board = mint_board(9_001, "files board");
    files_board.remote = Some(taskboard_domain::RemoteBoardBinding {
        connector: taskboard_domain::ConnectorId::from("files-sync"),
        board: RemoteBoardId::files(Uuid::from_u128(3_300)),
    });
    state.boards.insert(files_board.id, files_board);
    let repo = Arc::new(InMemoryRepository::with_state(state));

    let recorder = TracingRecorder::default();
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::Registry::default().with(recorder.clone()),
    );
    let (handle, _sync_in, report_tx, _user_data_tx, _system_tx, _notifications, _join) =
        spawn_engine_with_user_data(
            repo,
            Arc::new(CountingIds::new()),
            Arc::new(FixedClock::from_secs(T0)),
            taskboard_domain::SettingsSnapshot::default(),
            taskboard_state::DayRollConfig::disabled(),
            None,
        )
        .await;

    // Arm 1: a Deck snapshot report.
    report_tx
        .send(completed_report(
            taskboard_domain::test_support::test_connector(),
            deck_snapshot(RemoteBoard {
                id: RemoteBoardId::deck(42),
                title: "remote".into(),
                color: "00ff00".into(),
                archived: false,
                deleted_at: None,
                last_modified: ts(T0),
            }),
        ))
        .await
        .expect("report channel open");
    eventually(&handle, |app| {
        app.boards.values().any(|board| {
            board.remote == taskboard_domain::test_support::test_binding(RemoteBoardId::deck(42))
        })
    })
    .await;

    // Arm 2: a Files snapshot report over the files-bound board.
    report_tx
        .send(completed_report(
            taskboard_domain::ConnectorId::from("files-sync"),
            files_snapshot(RemoteBoardId::files(Uuid::from_u128(3_300))),
        ))
        .await
        .expect("report channel open");
    eventually(&handle, |app| app.sync.aggregate().counters.cycles >= 2).await;

    // Arm 3: a failed-with-pushes report (the evidence-then-verdict arm;
    // the push outcome addresses a stranger op id, the same tolerated
    // shape the files-lane counter pin uses).
    report_tx
        .send(failed_report(
            taskboard_domain::test_support::test_connector(),
            Some(RemoteBoardId::deck(42)),
            vec![applied_push(OpId(Uuid::from_u128(5_000)))],
        ))
        .await
        .expect("report channel open");
    eventually(&handle, |app| app.sync.aggregate().counters.failures >= 1).await;

    let events = metric_events(&recorder, "remote_index_rebuild");
    assert_eq!(events.len(), 3, "one rebuild event per ingested arm");
    let sites: Vec<_> = events
        .iter()
        .map(|event| event.fields.get("site").map(|site| (*site).clone()))
        .collect();
    assert!(
        sites.contains(&Some("deck_sync_report".to_owned())),
        "the Deck arm names its site: {sites:?}"
    );
    assert!(
        sites.contains(&Some("files_board_snapshot".to_owned())),
        "the Files arm names its site: {sites:?}"
    );
    assert!(
        sites.contains(&Some("push_report".to_owned())),
        "the failed-with-pushes arm names its site: {sites:?}"
    );
    for event in &events {
        assert!(
            event.fields.contains_key("elapsed_ms"),
            "every rebuild event names its timing"
        );
        assert!(
            event.fields.get("scanned_total").map(String::as_str) == Some("2"),
            "the fixture scans one stack + one task per rebuild"
        );
        assert!(
            event.fields.contains_key("indexed_total"),
            "every rebuild event names its indexed scale"
        );
    }
}
