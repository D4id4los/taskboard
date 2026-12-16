// SPDX-License-Identifier: AGPL-3.0-only
//! The `track reopen` CLI journeys (the time-storage unification
//! round's UX plan US-2, W-4/C4-6): the id resolves across BOTH entry
//! families from the published snapshot — the habit family's rows have
//! no other management surface (R-1/#1933) — and a neither-family id
//! is the CLI's typed refusal with nothing dispatched (AC-2). Receipts
//! are asserted as typed values; refusals via `matches!`, never
//! message text (the `cli_track` suite's discipline).

use clap::Parser;

use taskboard_app::cli::{Cli, Command};
use taskboard_app::commands::CommandError;
use taskboard_app::commands::habits;
use taskboard_app::commands::habits::HabitsInvocation;
use taskboard_app::commands::output::{TrackListView, TrackReopenFamily};
use taskboard_app::commands::tasks;
use taskboard_app::commands::track::{self, TrackInvocation};
use taskboard_app::config::AppConfig;

use crate::common;

use common::{forbidden_store, standalone_config, tempdir};

/// Parses one `taskboard track …` argv through the real clap surface
/// and collapses it (the dispatch entry's own shape).
fn parse_track(argv: &[&str]) -> TrackInvocation {
    let mut cmdline = vec!["taskboard"];
    cmdline.extend_from_slice(argv);
    let cli = Cli::try_parse_from(&cmdline).expect("the argv parses");
    let Some(Command::Track { cmd }) = cli.command else {
        panic!("the argv selects the track group");
    };
    track::collapse(cmd).expect("one invocation")
}

/// Parses one `taskboard habits …` argv (the `cli_habits` suite's
/// shape).
fn parse_habits(argv: &[&str]) -> HabitsInvocation {
    let mut cmdline = vec!["taskboard"];
    cmdline.extend_from_slice(argv);
    let cli = Cli::try_parse_from(&cmdline).expect("the argv parses");
    let Some(Command::Habits { cmd }) = cli.command else {
        panic!("the argv selects the habits group");
    };
    habits::collapse(cmd)
}

/// The dbs the seed scaffold already ran on (tests share no db, but
/// the seed may run several times against one).
fn seeded_dbs() -> &'static std::sync::Mutex<std::collections::HashSet<std::path::PathBuf>> {
    static S: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<std::path::PathBuf>>> =
        std::sync::OnceLock::new();
    S.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
}

/// Seeds one live task through a real boot (the `cli_track` suite's
/// shape): a fresh db gets its seed board + stack first, then the
/// task. Returns the task's uuid string.
async fn seed_task(config: &AppConfig, title: &str) -> String {
    let db = config.db_path().to_path_buf();
    if seeded_dbs().lock().expect("seed map").insert(db) {
        taskboard_app::commands::boards::create(
            config.clone(),
            forbidden_store(),
            "seed board",
            None,
        )
        .await
        .expect("board create boots");
        taskboard_app::commands::stacks::add(
            config.clone(),
            forbidden_store(),
            None,
            "seed stack",
            None,
        )
        .await
        .expect("stack add boots");
    }
    let receipt = tasks::add(config.clone(), forbidden_store(), title, Some("seed stack"))
        .await
        .expect("task add boots");
    receipt.id
}

/// Logs one closed entry over the task (the reopen fixture's row) and
/// returns its uuid string.
async fn seed_closed_entry(config: &AppConfig, task: &str) -> String {
    let receipt = track::log(
        config.clone(),
        forbidden_store(),
        task,
        track::LogMode::For(chrono::TimeDelta::try_minutes(30).expect("30 m")),
        taskboard_domain::tracking::TimeEntryKind::Work,
    )
    .await
    .expect("log boots");
    receipt.entry.entry_id
}

/// Seeds one habit tracker and returns its uuid string (the CLI is the
/// habit family's management surface — the add verb is the same path
/// the reopen's resolution serves).
async fn seed_habit(config: &AppConfig, title: &str) -> String {
    let outcome = habits::run(
        config.clone(),
        forbidden_store(),
        parse_habits(&["habits", "add", title, "--daily", "2"]),
    )
    .await
    .expect("habit add boots");
    let habits::HabitOutcome::Added(receipt) = outcome else {
        panic!("the add outcome: {outcome:?}");
    };
    receipt.habit.expect("the fresh habit row").habit_id
}

/// US-2/S1 (W-4, AC-1): the TASK family leg — `track reopen` over a
/// closed task entry's id dispatches `ReopenTimeEntry` and the receipt
/// carries the reopened row's typed span state (end absent, running).
#[tokio::test]
async fn us2_s1_cli_reopen_routes_by_family_task_leg() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "reopen-task.db");
    let task = seed_task(&config, "reopen me").await;
    let closed = seed_closed_entry(&config, &task).await;

    let receipt = match parse_track(&["track", "reopen", &closed]) {
        TrackInvocation::Reopen { entry } => {
            track::reopen(config.clone(), forbidden_store(), &entry)
                .await
                .expect("reopen boots")
        }
        _ => panic!("the argv selects reopen"),
    };
    assert_eq!(
        receipt.family,
        TrackReopenFamily::Task,
        "the id resolved into the task family"
    );
    assert!(receipt.found, "the reopened row is in the post-state");
    assert!(receipt.running, "the reopened entry is the running timer");
    assert_eq!(receipt.end, None, "the end cleared (the reopen's stamp)");
    assert_eq!(receipt.entry_id, closed, "the receipt names the row");
}

/// US-2/S1 (W-4, AC-1): the HABIT family leg — the CLI is that
/// family's only management surface (R-1/#1933), so a closed habit
/// time entry's id routes `ReopenHabitTimeEntry` and opens.
#[tokio::test]
async fn us2_s1_cli_reopen_routes_by_family_habit_leg() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "reopen-habit.db");
    taskboard_app::commands::boards::create(config.clone(), forbidden_store(), "habit board", None)
        .await
        .expect("board create boots");
    let habit = seed_habit(&config, "water").await;
    let habit_id = taskboard_domain::HabitId::from_uuid(
        uuid::Uuid::parse_str(&habit).expect("the receipt uuid parses"),
    );

    // The habit family's rows mint only through the engine (no CLI
    // tracking verb exists for them): boot one session and drive the
    // open/close pair directly, then release the instance lock before
    // the reopen boots its own core.
    let closed = {
        let app = common::booted_app(&config, dir.path()).await;
        app.engine
            .execute(taskboard_domain::StateCommand::StartHabitTracking { habit: habit_id })
            .await
            .expect("start habit tracking");
        app.engine
            .execute(taskboard_domain::StateCommand::StopHabitTracking { habit: habit_id })
            .await
            .expect("stop habit tracking");
        let state = app.engine.shared_state();
        let closed = state
            .load_full()
            .habits
            .time_log
            .values()
            .find(|entry| entry.habit == habit_id && entry.end.is_some())
            .map(|entry| entry.id.as_uuid().to_string())
            .expect("the closed habit entry seeded");
        drop(state);
        let _ = app.shutdown().await;
        closed
    };

    let receipt = match parse_track(&["track", "reopen", &closed]) {
        TrackInvocation::Reopen { entry } => {
            track::reopen(config.clone(), forbidden_store(), &entry)
                .await
                .expect("reopen boots")
        }
        _ => panic!("the argv selects reopen"),
    };
    assert_eq!(
        receipt.family,
        TrackReopenFamily::Habit,
        "the id resolved into the habit family"
    );
    assert!(receipt.found, "the reopened row is in the post-state");
    assert!(
        receipt.running,
        "the reopened habit entry is the running timer"
    );
    assert_eq!(receipt.end, None, "the end cleared");
}

/// US-2/S2 (W-4, AC-2): an unknown id is the CLI's typed refusal —
/// and nothing dispatched: the seeded closed entry stays closed
/// afterwards.
#[tokio::test]
async fn us2_s2_unknown_id_typed_error() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "reopen-unknown.db");
    let task = seed_task(&config, "stays closed").await;
    let closed = seed_closed_entry(&config, &task).await;

    let error = match parse_track(&["track", "reopen", "00000000-0000-0000-0000-000000000000"]) {
        TrackInvocation::Reopen { entry } => {
            track::reopen(config.clone(), forbidden_store(), &entry)
                .await
                .expect_err("the neither-family id refuses typed")
        }
        _ => panic!("the argv selects reopen"),
    };
    assert!(
        matches!(error, CommandError::UnknownTimeEntry { .. }),
        "the refusal is the typed unknown-entry class, got {error:?}"
    );

    // Nothing dispatched: the seeded entry's span is untouched in the
    // published projection (no new open row, the end still stamped).
    let view = match parse_track(&["track", "list", "--task", &task]) {
        TrackInvocation::List { task, since } => {
            track::list(config.clone(), forbidden_store(), task.as_deref(), since)
                .await
                .expect("list boots")
        }
        _ => panic!("the argv selects list"),
    };
    let TrackListView { entries, .. } = view;
    let row = entries
        .iter()
        .find(|row| row.entry_id == closed)
        .expect("the seeded entry still lists");
    assert!(
        row.end.is_some(),
        "the refused reopen left the entry closed"
    );
}
