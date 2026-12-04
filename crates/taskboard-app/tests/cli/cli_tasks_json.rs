// SPDX-License-Identifier: AGPL-3.0-only
//! #1588's survivor kill (2026-11-29 mutation-survivors chunk): the
//! `tasks history --json` flag's `io.json |= json` fold in the tasks
//! dispatch. Mutating `|=` to `&=` silently demotes the machine lane
//! to the text lane — these tests pin both directions structurally
//! (JSON parses / text does not), never asserting message text
//! (AGENTS §5).

use std::sync::Arc;

use clap::Parser;

use taskboard_app::cli::{Cli, Command};
use taskboard_app::commands::boards;
use taskboard_app::commands::stacks;
use taskboard_app::commands::tasks;
use taskboard_app::commands::{BasicSession, CommandIo, dispatch_line};
use taskboard_app::config::AppConfig;

use crate::common;

use common::{forbidden_store, standalone_config, tempdir};

/// Parses one `taskboard tasks …` argv through the real clap surface.
fn parse_tasks(argv: &[&str]) -> Command {
    let mut cmdline = vec!["taskboard"];
    cmdline.extend_from_slice(argv);
    let cli = Cli::try_parse_from(&cmdline).expect("the argv parses");
    let command = cli.command;
    let Some(Command::Tasks { .. }) = command else {
        panic!("the argv selects the tasks group");
    };
    command.expect("the group matches above")
}

/// Boots the session lane with one seeded board/stack/task on a fresh
/// hermetic db (the `cli_undo.rs` shape: each seeding step is one full
/// boot; durability rides the db).
async fn seeded_session(dir: &std::path::Path, db: &str) -> (AppConfig, BasicSession) {
    let config = standalone_config(dir, db);
    boards::create(config.clone(), forbidden_store(), "seed board", None)
        .await
        .expect("board create boots");
    stacks::add(config.clone(), forbidden_store(), None, "seed stack", None)
        .await
        .expect("stack add boots");
    tasks::add(
        config.clone(),
        forbidden_store(),
        "seed task",
        Some("seed stack"),
    )
    .await
    .expect("task add boots");
    let session = BasicSession {
        config: config.clone(),
        store: forbidden_store(),
        config_path: None,
    };
    (config, session)
}

/// Boots the dispatch target over the seeded db (the `cli_journal.rs`
/// J16 shape).
async fn booted_app(config: &AppConfig, dir: &std::path::Path) -> taskboard_app::App {
    taskboard_app::bootstrap::bootstrap_in(
        config.clone(),
        forbidden_store(),
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("session boots")
}

/// The `--json` flag ORs into the output lane even when the session
/// itself booted with `json: false`: stdout is the JSON projection
/// (the `recent` window array, structurally), stderr stays empty.
#[tokio::test]
async fn survivor_tasks_history_json_flag_forces_the_json_lane() {
    let dir = tempdir();
    let (config, session) = seeded_session(dir.path(), "history_json_flag.db").await;
    let app = booted_app(&config, dir.path()).await;
    let cli = parse_tasks(&["tasks", "history", "--json"]);

    let mut out = Vec::new();
    let mut err = Vec::new();
    {
        let mut io = CommandIo {
            out: &mut out,
            err: &mut err,
            json: false,
        };
        let code = dispatch_line(&session, &app, cli, &mut io).await;
        assert_eq!(code, 0, "history exits 0");
    }
    app.shutdown().await;

    let projection: serde_json::Value =
        serde_json::from_slice(&out).expect("--json output is one JSON projection line");
    let recent = projection["recent"]
        .as_array()
        .expect("the recent window is an array");
    assert!(
        !recent.is_empty(),
        "the seeded create is in the published window"
    );
    assert!(
        recent[0]["id"].is_string(),
        "rows address by their typed id"
    );
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// Without the flag the dispatch stays on the text lane: the output is
/// not a JSON document (structural negative; the text itself is class
/// (a) and never asserted).
#[tokio::test]
async fn survivor_tasks_history_without_the_flag_stays_on_the_text_lane() {
    let dir = tempdir();
    let (config, session) = seeded_session(dir.path(), "history_text_flag.db").await;
    let app = booted_app(&config, dir.path()).await;
    let cli = parse_tasks(&["tasks", "history"]);

    let mut out = Vec::new();
    let mut err = Vec::new();
    {
        let mut io = CommandIo {
            out: &mut out,
            err: &mut err,
            json: false,
        };
        let code = dispatch_line(&session, &app, cli, &mut io).await;
        assert_eq!(code, 0, "history exits 0");
    }
    app.shutdown().await;

    assert!(!out.is_empty(), "the text lane still renders");
    assert!(
        serde_json::from_slice::<serde_json::Value>(&out).is_err(),
        "the unflagged output is not the JSON projection"
    );
}
