// SPDX-License-Identifier: MIT OR Apache-2.0
//! The #131/#135 scale-watch instrumentation pins: the boot hydration's
//! tombstone/DB-bloat diagnostics and the sync-report ingestion's
//! `RemoteIndex` rebuild metrics, asserted structurally through the
//! shared recording `tracing` layer — typed `tracing::Level`s and
//! structured field values, never log text (AGENTS.md §5).

use std::sync::Arc;
use std::time::Duration;

use taskboard_domain::test_support::tracing_recorder::{RecordedEvent, TracingRecorder};
use taskboard_domain::test_support::{CountingIds, InMemoryRepository, mint_board, mint_task};
use taskboard_domain::{
    AppState, OpId, PersistedState, PushOutcome, PushResult, RemoteBoard, RemoteBoardId,
    SettingsSnapshot, SyncErrorKind, SyncReport,
};
use taskboard_state::{DayRollConfig, EngineHandle, spawn_state_engine};
use tracing_subscriber::layer::SubscriberExt as _;
use uuid::Uuid;

use crate::common::{
    FixedClock, T0, seed_board_state, seed_bound_board_state, test_validators, ts,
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
/// spawn (the boot emits during hydration) and every channel half wired.
async fn boot(state: PersistedState, recorder: &TracingRecorder) -> EngineHandle {
    let repo = Arc::new(InMemoryRepository::with_state(state));
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::Registry::default().with(recorder.clone()),
    );
    let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<taskboard_domain::SyncCommand>(8);
    let (_report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
    let (system_tx, system_rx) = tokio::sync::broadcast::channel(8);
    let (notifier, _notifications) = tokio::sync::mpsc::channel(64);
    let (handle, _join) = spawn_state_engine(
        repo,
        Arc::new(CountingIds::new()),
        Arc::new(FixedClock::from_secs(T0)),
        sync_out,
        report_rx,
        system_tx,
        system_rx,
        notifier,
        SettingsSnapshot::default(),
        DayRollConfig::disabled(),
        None,
    )
    .await
    .expect("engine boots");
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
    let mut dead_board = taskboard_domain::test_support::mint_board(8_000, "dead board");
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
    let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<taskboard_domain::SyncCommand>(8);
    let (report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
    let (system_tx, system_rx) = tokio::sync::broadcast::channel(8);
    let (notifier, _notifications) = tokio::sync::mpsc::channel(64);
    let (handle, _join) = spawn_state_engine(
        repo,
        Arc::new(CountingIds::new()),
        Arc::new(FixedClock::from_secs(T0)),
        sync_out,
        report_rx,
        system_tx,
        system_rx,
        notifier,
        SettingsSnapshot::default(),
        DayRollConfig::disabled(),
        None,
    )
    .await
    .expect("engine boots");

    // Arm 1: a Deck snapshot report.
    report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: Duration::ZERO,
            connector: taskboard_domain::test_support::test_connector(),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Deck(
                taskboard_domain::DeckBoardSnapshot {
                    board: RemoteBoard {
                        id: RemoteBoardId::deck(42),
                        title: "remote".into(),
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
    eventually(&handle, |app| {
        app.boards.values().any(|board| {
            board.remote == taskboard_domain::test_support::test_binding(RemoteBoardId::deck(42))
        })
    })
    .await;

    // Arm 2: a Files snapshot report over the files-bound board.
    let files_snapshot = taskboard_domain::remote::FilesBoardSnapshot {
        board: RemoteBoardId::files(Uuid::from_u128(3_300)),
        up_to_seq: 1,
        board_row: None,
        stacks: Vec::new(),
        tasks: Vec::new(),
        labels: Vec::new(),
        sections: None,
    };
    report_tx
        .send(SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: Duration::ZERO,
            connector: taskboard_domain::ConnectorId::from("files-sync"),
            snapshot: Box::new(taskboard_domain::RemoteBoardSnapshot::Files(files_snapshot)),
            validators: test_validators(),
            pushes: vec![],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
        .await
        .expect("report channel open");
    eventually(&handle, |app| app.sync.aggregate().counters.cycles >= 2).await;

    // Arm 3: a failed-with-pushes report (the evidence-then-verdict arm;
    // the push outcome addresses a stranger op id, the same tolerated
    // shape the files-lane counter pin uses).
    report_tx
        .send(SyncReport::Failed {
            duration: Duration::ZERO,
            board: Some(RemoteBoardId::deck(42)),
            connector: taskboard_domain::test_support::test_connector(),
            kind: SyncErrorKind::Network,
            pushes: vec![PushOutcome {
                op: OpId(Uuid::from_u128(5_000)),
                result: PushResult::Applied { echo: None },
            }],
            read_at: chrono::DateTime::<chrono::Utc>::MAX_UTC,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        })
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

/// Polls `predicate` against the shared state with a (paused-time)
/// deadline — never a fixed sleep.
async fn eventually(handle: &EngineHandle, pred: impl Fn(&AppState) -> bool) {
    tokio::time::timeout(Duration::from_secs(60), async {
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
