// SPDX-License-Identifier: MIT OR Apache-2.0
//! The #1533 engine persist-leg duration instrumentation pin: one
//! command's persist batch carries the `engine_persist` span (with the
//! `actions` field) and an event carrying `duration_ms` — asserted
//! structurally through a recording `tracing` layer, never log text.

use std::sync::Arc;

use crate::common::{FixedClock, T0, seed_board_state};
use taskboard_domain::StateCommand;
use taskboard_domain::test_support::tracing_recorder::TracingRecorder;
use taskboard_domain::test_support::{CountingIds, InMemoryRepository};
use taskboard_state::spawn_state_engine;
use tracing_subscriber::layer::SubscriberExt as _;

/// The one behaviour (#1533): one mutating command's persist batch is
/// timed — the `engine_persist` span names the action count and the
/// settle event carries `duration_ms`.
#[tokio::test]
async fn the_persist_leg_spans_the_batch_and_times_it() {
    let repo = Arc::new(InMemoryRepository::with_state(seed_board_state("span")));
    let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<taskboard_domain::SyncCommand>(8);
    let (_report_tx, report_rx) = tokio::sync::mpsc::channel::<taskboard_domain::SyncReport>(8);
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
        taskboard_domain::SettingsSnapshot::default(),
        taskboard_state::DayRollConfig::disabled(),
        None,
    )
    .await
    .expect("engine boots");

    let board = *handle
        .shared_state()
        .load()
        .boards
        .keys()
        .next()
        .expect("the fixture has one board");

    let recorder = TracingRecorder::default();
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::Registry::default().with(recorder.clone()),
    );

    handle
        .execute(StateCommand::CreateStack {
            board,
            title: "backlog".into(),
            order: 1,
        })
        .await
        .expect("accepted");

    let spans = recorder.spans();
    let persist = spans
        .iter()
        .find(|span| span.name == "engine_persist")
        .expect("the persist span exists");
    let actions = persist
        .fields
        .get("actions")
        .expect("the persist span names the action count")
        .parse::<u64>()
        .expect("the action count is a number");
    assert!(actions >= 1, "the persist span names the batch's actions");
    let events = recorder.events();
    let settle = events
        .iter()
        .find(|event| event.contains_key("duration_ms"))
        .expect("the settle event carries a duration_ms field");
    let settle_actions = settle
        .get("actions")
        .expect("the settle event carries the action count")
        .parse::<u64>()
        .expect("the action count is a number");
    assert_eq!(
        settle_actions, actions,
        "the settle event counts the same batch"
    );
}
