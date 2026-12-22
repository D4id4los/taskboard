// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tier 2 harness for the D-series: the full engine + sync-actor pair
//! (the Phase 5 channel graph) over the in-memory repository, pointed at
//! the dockerized Nextcloud. Assertion surface is the engine's published
//! `AppState` plus raw `DeckClient` reads — never actor internals.
//!
//! Not every D-test uses every helper.
#![allow(dead_code)]

use std::sync::Arc;
use std::time::Duration;

use taskboard_domain::test_support::{CountingIds, InMemoryRepository};
use taskboard_domain::{AppState, Clock, SyncCommand, SyncPhase, SystemEvent};
use taskboard_state::spawn_state_engine;
use taskboard_sync_nextcloud::{DeckClient, SyncActorConfig, spawn_sync_actor};
use tokio::sync::{broadcast, mpsc};

use super::LIVE_DEADLINE;

/// The cadences the engine is seeded with (the actor reads them live
/// through the engine facet): whole seconds, the snapshot's unit.
fn settings() -> taskboard_domain::SettingsSnapshot {
    taskboard_domain::SettingsSnapshot {
        poll_interval_secs: taskboard_domain::TickSecs::new(1).expect("nonzero"),
        backoff_initial_secs: taskboard_domain::TickSecs::new(1).expect("nonzero"),
        backoff_max_secs: taskboard_domain::TickSecs::new(2).expect("nonzero"),
        ..taskboard_domain::SettingsSnapshot::default()
    }
}

fn cfg() -> SyncActorConfig {
    SyncActorConfig {
        // The docker tier runs against a real server: real timing is the
        // subject, injected explicitly through the seam.
        clock: Arc::new(taskboard_domain::SystemClock),
        day: taskboard_domain::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        },
        author: None,
    }
}

/// The engine + actor pair over one shared fake repository.
pub(crate) struct SyncPair {
    pub engine: taskboard_state::EngineHandle,
    engine_join: tokio::task::JoinHandle<()>,
    pub repo: Arc<InMemoryRepository>,
    commands: mpsc::Sender<SyncCommand>,
    _system_tx: broadcast::Sender<SystemEvent>,
}

/// Boots the pair against `client` (a live-tier Deck client).
pub(crate) async fn boot_pair(client: DeckClient) -> SyncPair {
    let repo = Arc::new(InMemoryRepository::new());
    let ids: Arc<dyn taskboard_domain::IdGenerator> = Arc::new(CountingIds::new());
    let clock: Arc<dyn Clock> = Arc::new(taskboard_domain::SystemClock);
    let (nudges_tx, nudges_rx) = mpsc::channel::<SyncCommand>(16);
    let (report_tx, report_rx) = mpsc::channel(16);
    let (system_tx, system_engine_rx) = broadcast::channel(16);

    let (notifier, _notifications) = mpsc::channel::<taskboard_domain::NotifierMessage>(64);
    let (engine, engine_join) = spawn_state_engine(
        repo.clone(),
        ids,
        clock,
        nudges_tx.clone(),
        report_rx,
        system_tx.clone(),
        system_engine_rx,
        notifier,
        settings(),
        taskboard_state::DayRollConfig::disabled(),
        None,
    )
    .await
    .expect("engine boots");

    let state_reader: Arc<dyn taskboard_domain::SyncStateReader> = Arc::new(engine.clone());
    let _actor = spawn_sync_actor(
        taskboard_domain::ConnectorId::from("nextcloud"),
        client,
        state_reader,
        nudges_rx,
        report_tx,
        system_tx.clone(),
        cfg(),
    );

    SyncPair {
        engine,
        engine_join,
        repo,
        // The actor's command inlet: engine nudges and test-driven
        // nudges share it (the production graph).
        commands: nudges_tx,
        _system_tx: system_tx,
    }
}

impl SyncPair {
    /// Binds the local board to the remote board through the engine (the
    /// ceremony's real path, chunk 3 onward): the next cycle's derived set
    /// picks the binding up with no targeting message.
    pub(crate) async fn set_board(&self, board: u64) {
        let local = self
            .engine
            .execute(taskboard_domain::StateCommand::CreateBoard {
                title: "pair board".into(),
                color: taskboard_domain::Color::new("00ff00"),
            })
            .await
            .expect("board created");
        let taskboard_domain::CommandOutcome::CreatedBoard(board_id) = local else {
            panic!("expected a CreatedBoard receipt");
        };
        self.engine
            .execute(taskboard_domain::StateCommand::BindBoard {
                board: board_id,
                remote: taskboard_domain::RemoteBoardId::deck(board),
                connector: taskboard_domain::test_support::test_connector(),
                upload_local: false,
            })
            .await
            .expect("board bound");
        self.sync_now().await;
    }

    /// Nudges a cycle (the engine does this after every mutating command).
    pub(crate) async fn sync_now(&self) {
        self.commands
            .send(SyncCommand::SyncNow)
            .await
            .expect("actor command channel open");
    }

    /// Stops the pair (engine last, per the Phase 5 shutdown ordering).
    pub(crate) async fn shutdown(self) {
        self.engine.flush().await;
        self.engine_join.abort();
    }
}

/// Polls the published state until `pred` holds (deadline-guarded).
pub(crate) async fn eventually(pair: &SyncPair, pred: impl Fn(&AppState) -> bool) {
    tokio::time::timeout(LIVE_DEADLINE, async {
        loop {
            if pred(&pair.engine.shared_state().load_full()) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("predicate satisfied within the live deadline");
}

/// The sync phase the published state reports.
pub(crate) fn phase(pair: &SyncPair) -> SyncPhase {
    pair.engine
        .shared_state()
        .load_full()
        .sync
        .aggregate()
        .phase
}
