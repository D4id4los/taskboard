// SPDX-License-Identifier: AGPL-3.0-only
//! The `tasks show` journeys (US-1) and the `tasks list` zero-board
//! refusal (US-2/S2) — chunk 1 of the CLI read-only twins dispatch
//! (#807). Harness law (`cli_tasks_json.rs` shape): real argv through
//! `Cli::try_parse_from`, a hermetic standalone db per test, seeded by
//! the real verb surfaces, `dispatch_line` into `Vec` sinks, and
//! structural assertions only — the canonical data forms inside the
//! JSON projection are assertable, help/error prose never is.

use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use clap::Parser;
use serde_json::Value;

use taskboard_app::cli::{Cli, Command};
use taskboard_app::commands::boards;
use taskboard_app::commands::labels;
use taskboard_app::commands::reminders::{self, RemindInvocation};
use taskboard_app::commands::repeat::{self, BoundSpec, PatternSpec, RepeatInvocation};
use taskboard_app::commands::stacks;
use taskboard_app::commands::tasks;
use taskboard_app::commands::track::{self, LogMode, TrackInvocation};
use taskboard_app::commands::{BasicSession, CommandIo, dispatch_line};
use taskboard_app::config::AppConfig;
use taskboard_domain::TaskChanges;
use taskboard_domain::{Effort, Importance, Urgency};

use crate::common;

use common::{forbidden_store, standalone_config, tempdir};

/// Parses one `taskboard …` argv through the real clap surface.
fn parse_cli(argv: &[&str]) -> Command {
    let mut cmdline = vec!["taskboard"];
    cmdline.extend_from_slice(argv);
    let cli = Cli::try_parse_from(&cmdline).expect("the argv parses");
    cli.command.expect("the argv selects a subcommand")
}

/// A standalone config bound to `dir`, mirrored to a real
/// `taskboard.toml` (the `cli_exit_codes.rs` shape: the `*_command`
/// one-shots resolve through `AppConfig::load(Some(path))`, not an
/// injected `AppConfig`). Same db as `standalone_config(dir, db)`.
fn disk_config(dir: &std::path::Path, db: &str) -> (AppConfig, std::path::PathBuf) {
    let config = standalone_config(dir, db);
    let config_path = dir.join("taskboard.toml");
    let toml = format!("[storage]\ndb_path = '{}'\n", dir.join(db).display());
    std::fs::write(&config_path, toml).expect("config written");
    (config, config_path)
}

/// Seeds one board, one stack, and one named task — each step a real
/// verb boot; durability rides the db.
async fn seed_board_stack_task(config: &AppConfig, task: &str) {
    boards::create(config.clone(), forbidden_store(), "seed board", None)
        .await
        .expect("board create boots");
    stacks::add(config.clone(), forbidden_store(), None, "seed stack", None)
        .await
        .expect("stack add boots");
    tasks::add(config.clone(), forbidden_store(), task, Some("seed stack"))
        .await
        .expect("task add boots");
}

/// Boots the dispatch target over the seeded db (the `cli_tasks_json.rs`
/// shape).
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

/// The session pair over one booted app (the `dispatch_line` inputs).
fn session_pair(config: &AppConfig) -> BasicSession {
    BasicSession {
        config: config.clone(),
        store: forbidden_store(),
        config_path: None,
    }
}

/// The `Vec`-backed `CommandIo` with the machine lane on.
fn vec_io<'a>(out: &'a mut Vec<u8>, err: &'a mut Vec<u8>) -> CommandIo<'a> {
    CommandIo {
        out,
        err,
        json: true,
    }
}

/// The stdout projection: exactly one line, one JSON value (the `--json`
/// is-one-line contract, asserted here so every read test inherits it).
fn one_json_line(bytes: &[u8]) -> Value {
    let text = std::str::from_utf8(bytes).expect("utf8 stdout");
    let mut lines = text.lines();
    let line = lines.next().expect("one stdout line");
    assert_eq!(lines.next(), None, "exactly one stdout line: {text:?}");
    serde_json::from_str(line).expect("one JSON projection line")
}

/// The stderr error envelope under `--json` (`report_to`'s shape).
fn error_envelope(bytes: &[u8]) -> Value {
    let text = std::str::from_utf8(bytes).expect("utf8 stderr");
    let mut lines = text.lines();
    let line = lines.next().expect("one stderr line");
    serde_json::from_str(line).expect("one JSON error envelope")
}

/// Decorates the seeded `decorated` task with every badge fact — the
/// urgent label, a Markdown description, effort, the canonical levels,
/// a daily rule, a muted reminder — and returns the captured `(now,
/// due, scheduled)` the assertions read back. The dates anchor to the
/// captured instant (clock-seam law) and deliberately sit in the
/// future: this task repeats, so the boot's day roll (`plan_day_rolls`)
/// advances any recur head whose scheduled/duedate local date is in the
/// past — a past-dated fixture here would be rolled between edit and
/// show, and the projection would honestly read the rolled state.
/// Future dates are roll-inert; the overdue marker leg lives on the
/// rule-less task in `us1_s3`, where a past due date is stable.
async fn seed_decorated_task(
    config: &AppConfig,
    config_path: &std::path::Path,
) -> (
    chrono::DateTime<Utc>,
    chrono::DateTime<Utc>,
    chrono::DateTime<Utc>,
) {
    labels::add(config.clone(), forbidden_store(), None, "urgent", None)
        .await
        .expect("label add boots");
    tasks::label(config.clone(), forbidden_store(), "decorated", "urgent")
        .await
        .expect("label assign boots");
    let now = Utc::now();
    let due = now + TimeDelta::try_hours(48).unwrap();
    let scheduled = now + TimeDelta::try_hours(24).unwrap();
    let changes = TaskChanges {
        description: Some("# Note\nbody text".into()),
        duedate: Some(Some(due)),
        scheduled: Some(Some(scheduled)),
        effort: Some(Some(Effort::new(5400))),
        importance: Some(Some(Importance::High)),
        urgency: Some(Some(Urgency::Low)),
        ..TaskChanges::default()
    };
    tasks::edit(config.clone(), forbidden_store(), "decorated", changes)
        .await
        .expect("edit boots");
    let mut out = Vec::new();
    let mut err = Vec::new();
    {
        let mut io = vec_io(&mut out, &mut err);
        let code = repeat::repeat_command(
            &mut io,
            Some(config_path.to_owned()),
            RepeatInvocation::Set {
                task: "decorated".into(),
                pattern: PatternSpec::Daily(taskboard_domain::EveryDays::new(1).expect("1 day")),
                bound: BoundSpec::None,
            },
        )
        .await;
        assert_eq!(code, 0, "the rule set receipts with exit 0");
    }
    for invocation in [
        RemindInvocation::Add {
            task: "decorated".into(),
            before: Some(TimeDelta::try_minutes(30).unwrap()),
            insistence: taskboard_domain::Insistence::Normal,
        },
        RemindInvocation::Mute {
            task: "decorated".into(),
            muted: true,
        },
    ] {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code =
            reminders::remind_command(&mut io, Some(config_path.to_owned()), invocation).await;
        assert_eq!(code, 0, "the remind step receipts with exit 0");
    }
    (now, due, scheduled)
}

/// Logs three deterministic closed blocks (60s + 30s Work, 45s
/// Respite) as fully authored spans — no engine-now dependence; the
/// open-entry accrual law is pinned at the domain fold's own unit
/// test, the lowest layer owning it.
async fn seed_tracked_blocks(config_path: &std::path::Path, now: chrono::DateTime<Utc>) {
    let work_one = (
        now - TimeDelta::try_seconds(90).unwrap(),
        now - TimeDelta::try_seconds(30).unwrap(),
    );
    let work_two = (
        now - TimeDelta::try_seconds(330).unwrap(),
        now - TimeDelta::try_seconds(300).unwrap(),
    );
    let respite = (
        now - TimeDelta::try_seconds(120).unwrap(),
        now - TimeDelta::try_seconds(75).unwrap(),
    );
    for (span, kind) in [
        (work_one, taskboard_domain::tracking::TimeEntryKind::Work),
        (work_two, taskboard_domain::tracking::TimeEntryKind::Work),
        (respite, taskboard_domain::tracking::TimeEntryKind::Respite),
    ] {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code = track::track_command(
            &mut io,
            Some(config_path.to_owned()),
            TrackInvocation::Log {
                task: "decorated".into(),
                mode: LogMode::Span(span.0, span.1),
                kind,
            },
        )
        .await;
        assert_eq!(code, 0, "the log step receipts with exit 0");
    }
}

/// US-1/S1 (AC-1): a task decorated with every badge fact projects each
/// one typed — labels, description, due, scheduled, effort, importance,
/// urgency, the series rule, the reminder mute, and the lifetime
/// tracked total (Work-only, deterministic closed blocks).
#[tokio::test]
async fn us1_s1_show_projects_the_decorated_task() {
    let dir = tempdir();
    let (config, config_path) = disk_config(dir.path(), "us1s1.db");
    seed_board_stack_task(&config, "decorated").await;
    let (now, due, scheduled) = seed_decorated_task(&config, &config_path).await;
    // 60s + 30s Work count toward the total; the 45s Respite block
    // never does (the D-11/DR-5 ruling).
    seed_tracked_blocks(&config_path, now).await;

    let view = tasks::show(config.clone(), forbidden_store(), "decorated")
        .await
        .expect("show reads the published snapshot");

    assert!(
        view.id.parse::<uuid::Uuid>().is_ok(),
        "the id is the uuid scripting source"
    );
    assert_eq!(view.title, "decorated");
    assert!(!view.done, "the completion view over the open task");
    assert_eq!(view.stack_title, "seed stack");
    assert!(
        view.stack_id.parse::<uuid::Uuid>().is_ok(),
        "the owning stack's uuid"
    );
    assert_eq!(view.order, 0, "the first task appends at 0");
    assert_eq!(view.labels, vec!["urgent"]);
    assert_eq!(view.description, "# Note\nbody text");
    assert_eq!(view.duedate, Some(due), "the stored due instant");
    assert_eq!(
        view.due_marker, None,
        "a due beyond the due-soon horizon carries no banner"
    );
    assert_eq!(view.scheduled, Some(scheduled), "the scheduled instant");
    assert_eq!(view.effort, Some(5400), "effort in whole seconds");
    assert_eq!(view.importance.as_deref(), Some("high"));
    assert_eq!(view.urgency.as_deref(), Some("low"));
    let rule = view.rule.as_ref().expect("the decorated task repeats");
    assert_eq!(rule.pattern, "daily", "the canonical pattern form");
    assert_eq!(rule.bound, "", "an unbounded series' canonical bound");
    assert!(
        rule.series.parse::<uuid::Uuid>().is_ok(),
        "the series uuid rides the receipt shape"
    );
    assert!(
        rule.next.is_some(),
        "an unbounded daily series always advertises a next member"
    );
    assert_eq!(rule.paused_until, None, "the series is not paused");
    assert!(
        view.reminders_muted,
        "the muted reminder fact rides the projection"
    );
    assert_eq!(
        view.tracked_total_seconds, 90,
        "Work-kind closed blocks only; respite excluded"
    );
}

/// US-1/S2: an ambiguous title refuses typed (exit 1) with both
/// `title - uuid` candidate rows in the structural detail, and the
/// full uuid disambiguates to that exact task.
#[tokio::test]
async fn us1_s2_ambiguous_title_refuses_with_candidate_rows() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us1s2.db");
    seed_board_stack_task(&config, "twin").await;
    let second = tasks::add(
        config.clone(),
        forbidden_store(),
        "twin",
        Some("seed stack"),
    )
    .await
    .expect("the duplicate title appends");
    let first = tasks::add(
        config.clone(),
        forbidden_store(),
        "twin",
        Some("seed stack"),
    )
    .await
    .expect("the third same-title appends");

    let app = booted_app(&config, dir.path()).await;
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        dispatch_line(
            &session_pair(&config),
            &app,
            parse_cli(&["tasks", "show", "twin"]),
            &mut io,
        )
        .await
    };
    app.shutdown().await;
    assert_eq!(code, 1, "the ambiguous selector is the typed refusal");
    let envelope = error_envelope(&err);
    assert_eq!(
        envelope["error"]["kind"], "ambiguous-task",
        "the typed discriminator"
    );
    let detail = envelope["error"]["detail"].as_str().expect("the detail");
    for id in [second.id.as_str(), first.id.as_str()] {
        let row = format!("twin - {id}");
        assert!(
            detail.contains(&row),
            "the structural detail carries the `title - uuid` row {row:?}: {detail:?}"
        );
    }

    // The escape: the full uuid resolves to that task.
    let app = booted_app(&config, dir.path()).await;
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        dispatch_line(
            &session_pair(&config),
            &app,
            parse_cli(&["tasks", "show", first.id.as_str()]),
            &mut io,
        )
        .await
    };
    app.shutdown().await;
    assert_eq!(code, 0, "the full uuid disambiguates");
    let projection = one_json_line(&out);
    assert_eq!(
        projection["id"], first.id,
        "the escape resolves to the addressed task"
    );
}

/// US-1/S3: the `--json` lane is exactly one typed line — the global
/// flag forces the lane even when the io starts on the text lane.
#[tokio::test]
async fn us1_s3_show_json_is_one_typed_line() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us1s3.db");
    seed_board_stack_task(&config, "decorated").await;
    let now = Utc::now();
    let changes = TaskChanges {
        duedate: Some(Some(now - TimeDelta::try_hours(1).unwrap())),
        importance: Some(Some(Importance::High)),
        ..TaskChanges::default()
    };
    tasks::edit(config.clone(), forbidden_store(), "decorated", changes)
        .await
        .expect("edit boots");
    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);

    let mut out = Vec::new();
    let mut err = Vec::new();
    {
        // The machine lane, mirroring main's `io.json = cli.json` fold:
        // the global --json flag parses through the real clap surface
        // (the argv position proves it), and the lane it selects is the
        // one the JSON asserts below read.
        let mut io = vec_io(&mut out, &mut err);
        let code = dispatch_line(
            &session,
            &app,
            parse_cli(&["--json", "tasks", "show", "decorated"]),
            &mut io,
        )
        .await;
        assert_eq!(code, 0, "the decorated task shows with exit 0");
    }
    app.shutdown().await;

    let projection = one_json_line(&out);
    let labels = projection["labels"].as_array().expect("labels is an array");
    assert!(labels.is_empty(), "the bare task carries the empty set");
    assert_eq!(
        projection["importance"], "high",
        "the canonical hyphenated level name"
    );
    let due_marker = projection["due_marker"].as_str();
    assert_eq!(
        due_marker,
        Some("overdue"),
        "the rule-less task's past due is roll-inert, so the marker is the kebab-case overdue form"
    );
    let rule = &projection["rule"];
    assert!(rule.is_null() || rule.is_object(), "rule object or null");
    assert!(
        projection["reminders_muted"].is_boolean(),
        "the mute flag is typed"
    );
    assert!(
        projection["tracked_total_seconds"].is_u64(),
        "the tracked total is unsigned seconds"
    );
    assert!(
        projection["description"].is_string(),
        "the description is the raw Markdown (never absent)"
    );
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// US-1/S4: a bare task shows the honest nulls — the empty facts ARE
/// the success shape (exit 0; no fabricated content anywhere).
#[tokio::test]
async fn us1_s4_show_of_a_bare_task_renders_honest_nulls() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us1s4.db");
    seed_board_stack_task(&config, "bare").await;
    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        dispatch_line(
            &session,
            &app,
            parse_cli(&["tasks", "show", "bare"]),
            &mut io,
        )
        .await
    };
    app.shutdown().await;

    assert_eq!(code, 0, "the bare task is a success shape");
    let projection = one_json_line(&out);
    assert_eq!(projection["rule"], Value::Null, "not repeating");
    assert_eq!(projection["reminders_muted"], false, "not muted");
    assert_eq!(projection["tracked_total_seconds"], 0, "never tracked");
    assert_eq!(projection["labels"], Value::Array(vec![]), "no labels");
    assert_eq!(projection["description"], "", "the honest empty Markdown");
    assert_eq!(projection["due_marker"], Value::Null, "no due banner");
    assert_eq!(projection["duedate"], Value::Null, "no due date");
    assert_eq!(projection["done"], false, "open");
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// US-1/S1's escape lane: an unknown selector refuses typed (exit 1),
/// and a tombstone's exact uuid — the delete-repeat affordance —
/// refuses for `show` all the same (no tombstone leg is the show law).
#[tokio::test]
async fn us1_show_unknown_selector_and_tombstone_refuse_typed() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us1unknown.db");
    seed_board_stack_task(&config, "seed task").await;
    let ghost = tasks::add(
        config.clone(),
        forbidden_store(),
        "ghost",
        Some("seed stack"),
    )
    .await
    .expect("the ghost appends");
    tasks::delete(config.clone(), forbidden_store(), "ghost")
        .await
        .expect("the delete tombstones");
    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        dispatch_line(
            &session,
            &app,
            parse_cli(&["tasks", "show", "no such task"]),
            &mut io,
        )
        .await
    };
    assert_eq!(code, 1, "the unknown selector refuses");
    let envelope = error_envelope(&err);
    assert_eq!(envelope["error"]["kind"], "unknown-task");

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        dispatch_line(
            &session,
            &app,
            parse_cli(&["tasks", "show", ghost.id.as_str()]),
            &mut io,
        )
        .await
    };
    app.shutdown().await;
    assert_eq!(code, 1, "a tombstoned selector refuses for show too");
    let envelope = error_envelope(&err);
    assert_eq!(
        envelope["error"]["kind"], "unknown-task",
        "no tombstone leg: the unknown class, typed"
    );
}
/// US-2/S2: `tasks list` on a zero-live-board state refuses typed
/// (exit 1) instead of rendering the empty shell — the no-board
/// posture names the missing board, typed.
#[tokio::test]
async fn us2_s2_list_without_a_board_refuses_typed() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us2s2.db");
    // Deliberately NO board: the fresh-install shape.
    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        dispatch_line(&session, &app, parse_cli(&["tasks", "list"]), &mut io).await
    };
    app.shutdown().await;

    assert_eq!(code, 1, "the zero-live-board run refuses");
    let envelope = error_envelope(&err);
    assert_eq!(
        envelope["error"]["kind"], "ambiguous-board",
        "the typed no-board refusal class (zero candidates)"
    );
}
