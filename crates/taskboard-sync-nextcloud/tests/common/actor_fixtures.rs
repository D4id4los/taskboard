// SPDX-License-Identifier: MIT OR Apache-2.0
//! Shared wiremock-actor harness (the A-series fixtures, extracted so
//! the watch-metric pins consume one home instead of duplicating the
//! A-series helpers — the Sonar new-code duplication gate).
//!
//! The deterministic posture is the A-series suite's: paused
//! tokio time over real wiremock I/O, nudge-driven cycles (no poll
//! ticks inside a test horizon), and wall-clock-bounded waits.

use std::sync::Arc;
use std::time::Duration;

use taskboard_domain::test_support::InMemoryRepository;
use taskboard_domain::{
    Board, ConnectorId, RemoteBoardId, StackClocks, SyncCommand, SyncReport, SystemEvent, Task,
    TaskClocks,
};
use taskboard_sync_nextcloud::{DeckClient, SyncActorConfig, spawn_sync_actor};
use tokio::sync::{broadcast, mpsc};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::common::FixedClock;
use crate::common::hermetic::{BOARD, STACK, T, board_json, boards_json, stacks_json, ts, uuid};

/// Wall-clock cap per wait: the paused-clock stepping is virtual, but
/// the actor's progress depends on real wiremock I/O.
pub(crate) const WALL_DEADLINE: Duration = Duration::from_secs(30);

/// The cadences the fake reader answers with (the actor reads them
/// live per cycle — round-5 chunk 5): no poll ticks inside a test
/// horizon, so cycles fire only on nudges and backoff deadlines (all
/// test-driven), keeping the request-count observables exact.
pub(crate) fn settings() -> taskboard_domain::SettingsSnapshot {
    taskboard_domain::SettingsSnapshot {
        poll_interval_secs: taskboard_domain::TickSecs::new(3_600).expect("nonzero"),
        backoff_initial_secs: taskboard_domain::TickSecs::new(1).expect("nonzero"),
        backoff_max_secs: taskboard_domain::TickSecs::new(4).expect("nonzero"),
        ..taskboard_domain::SettingsSnapshot::default()
    }
}

/// The suites' standard config: every LWW-participating stamp the actor
/// mints is `T + 1000` — after every fixture stamp, preserving the
/// real-clock orderings.
pub(crate) fn cfg() -> SyncActorConfig {
    SyncActorConfig {
        clock: Arc::new(FixedClock::new(ts(T + 1000))),
        day: taskboard_domain::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: taskboard_state::DayRollConfig::disabled().offset,
        },
        author: None,
    }
}

/// The actor plus every channel half a suite needs.
#[allow(dead_code)] // not every suite reads every half
pub(crate) struct Actor {
    pub(crate) repo: Arc<InMemoryRepository>,
    pub(crate) commands: mpsc::Sender<SyncCommand>,
    pub(crate) reports: mpsc::Receiver<SyncReport>,
    pub(crate) system_tx: broadcast::Sender<SystemEvent>,
    pub(crate) system_rx: broadcast::Receiver<SystemEvent>,
    pub(crate) join: tokio::task::JoinHandle<()>,
}

pub(crate) fn task_clocks() -> TaskClocks {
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

pub(crate) fn stack_clocks() -> StackClocks {
    StackClocks {
        title: ts(T),
        order: ts(T),
        deleted: ts(T),
    }
}

pub(crate) fn bound_board() -> Board {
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

pub(crate) fn bound_stack(local: u128, remote: u64) -> taskboard_domain::Stack {
    taskboard_domain::Stack {
        id: taskboard_domain::StackId::from(uuid(local)),
        remote: Some(taskboard_domain::RemoteStackRef {
            board: RemoteBoardId::deck(BOARD),
            stack: taskboard_domain::RemoteStackId::deck(remote),
        }),
        board: taskboard_domain::BoardId::from(uuid(1)),
        title: "col".into(),
        order: 0,
        archived: false,
        deleted: false,
        clocks: stack_clocks(),
        authors: taskboard_domain::entities::StackAuthors::default(),
        remote_seen: Some(ts(T)),
    }
}

/// A task bound to card 55 under stack 7 (the A-series' bound-card
/// fixture); scenarios mutate the returned row for their shape.
pub(crate) fn bound_task() -> Task {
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

/// The fake reader carries the given live settings from the spawn on;
/// no armed client transport (the #1485 paused-clock posture: a local
/// wiremock response cannot genuinely stall).
pub(crate) fn spawn_with_settings(
    server: &MockServer,
    repo: Arc<InMemoryRepository>,
    cfg: SyncActorConfig,
    settings: taskboard_domain::SettingsSnapshot,
) -> Actor {
    repo.set_settings(settings);
    let client = DeckClient::with_test_timeouts(&server.uri(), "u", "t", None, None).unwrap();
    let (commands, command_rx) = mpsc::channel(16);
    let (report_tx, report_rx) = mpsc::channel(16);
    let (system_tx, system_rx) = broadcast::channel(16);
    let join = spawn_sync_actor(
        ConnectorId::from("nextcloud"),
        client,
        repo.clone(),
        command_rx,
        report_tx,
        system_tx.clone(),
        cfg,
    );
    Actor {
        repo,
        commands,
        reports: report_rx,
        system_tx,
        system_rx,
        join,
    }
}

/// Mounts the standard happy pull: boards listing, the board detail
/// (authoritative labels read), active stacks, empty archived stacks —
/// all live, with `ETag`s so conditional follow-ups work. `labels` is
/// the board's label set as both listings and the detail carry it.
pub(crate) async fn mount_standard_pull(
    server: &MockServer,
    labels: &serde_json::Value,
    cards: serde_json::Value,
) {
    for (p, body) in [
        (
            "/index.php/apps/deck/api/v1.0/boards".to_string(),
            boards_json(false, labels),
        ),
        (
            format!("/index.php/apps/deck/api/v1.0/boards/{BOARD}"),
            board_json(false, labels),
        ),
        (
            format!("/index.php/apps/deck/api/v1.0/boards/{BOARD}/stacks"),
            stacks_json(&cards),
        ),
        (
            format!("/index.php/apps/deck/api/v1.0/boards/{BOARD}/stacks/archived"),
            "[]".to_string(),
        ),
    ] {
        Mock::given(method("GET"))
            .and(path(p))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("ETag", "\"gen-1\"")
                    .set_body_string(body),
            )
            .mount(server)
            .await;
    }
}

/// Receives the next report, advancing (paused) time only while waiting
/// — actor timers (retries, backoff, poll deadlines) fire inside this
/// loop and nowhere else. Bounded in wall-clock time: a wedged actor
/// fails the test within the deadline instead of hanging it.
pub(crate) async fn next_report(actor: &mut Actor) -> SyncReport {
    let deadline = std::time::Instant::now() + WALL_DEADLINE;
    loop {
        if let Ok(report) = actor.reports.try_recv() {
            return report;
        }
        let reports_open = !actor.reports.is_closed();
        assert!(
            std::time::Instant::now() < deadline,
            "actor produced no report within the deadline (reports channel still open: {reports_open})"
        );
        tokio::time::advance(Duration::from_millis(10)).await;
    }
}
