// SPDX-License-Identifier: AGPL-3.0-only
//! The exit-code table (#1230, #1175): the one-shot `*_command`
//! dispatchers propagate the `run_core` exit contract — success
//! receipt = 0, typed error = `report_to`'s code (1). One behavior,
//! one table: each row drives a real `*_command` over a standalone
//! tempdir config, `CommandIo` into `Vec` sinks, and asserts the
//! typed code only (never stderr text). Success legs kill the
//! `-> 1` replacements; failure legs kill the `-> 0` replacements.

use clap::Parser;

use taskboard_app::cli::{Cli, Command, ConfigCmd, TasksCmd};
use taskboard_app::commands::boards;
use taskboard_app::commands::breaks::{self, BreaksInvocation};
use taskboard_app::commands::habits::{self, HabitsInvocation};
use taskboard_app::commands::reminders::{self, RemindInvocation};
use taskboard_app::commands::repeat::{self, RepeatInvocation};
use taskboard_app::commands::tasks;
use taskboard_app::commands::timers::{self, TimersInvocation};
use taskboard_app::commands::track::{self, TrackInvocation};
use taskboard_app::commands::{BasicSession, CommandCtx, dispatch, dispatch_line, logout_command};

use crate::common;

use common::{disk_config, forbidden_store, one_json_line, taskboard_env_lock, tempdir, vec_io};

/// One `tasks list`/`tasks show` row through the real one-shot
/// `dispatch` over the shared disk config (the tasks family's
/// dispatcher entry — the family has no `*_command` shim).
async fn dispatch_tasks_row(config_path: &std::path::Path, cmd: TasksCmd) -> u8 {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let io = vec_io(&mut out, &mut err);
    dispatch(
        Command::Tasks { cmd },
        CommandCtx {
            config_path: Some(config_path.to_owned()),
            io,
        },
    )
    .await
}

/// Success legs: the pure-read modes over an empty standalone db each
/// yield the success receipt and exit 0. Kills every `*_command -> 1`
/// replacement (the mutated dispatcher cannot return 0).
#[tokio::test]
async fn exit_code_table_read_modes_all_exit_zero() {
    let dir = tempdir();
    let (config, config_path) = disk_config(dir.path(), "exit0.db");
    // The verbs resolve against the single-live-board default; seed it
    // so the pure reads are genuinely on their success receipt.
    boards::create(config.clone(), forbidden_store(), "seed board", None)
        .await
        .expect("board create boots");

    let mut cases: Vec<(String, u8)> = Vec::new();

    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code =
            breaks::breaks_command(&mut io, Some(config_path.clone()), BreaksInvocation::List)
                .await;
        cases.push(("breaks list".into(), code));
    }
    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code =
            timers::timers_command(&mut io, Some(config_path.clone()), TimersInvocation::List)
                .await;
        cases.push(("timers list".into(), code));
    }
    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code =
            reminders::remind_command(&mut io, Some(config_path.clone()), RemindInvocation::List)
                .await;
        cases.push(("remind list".into(), code));
    }
    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code = habits::habits_command(
            &mut io,
            Some(config_path.clone()),
            HabitsInvocation::List { board: None },
        )
        .await;
        cases.push(("habits list".into(), code));
    }
    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code =
            track::track_command(&mut io, Some(config_path.clone()), TrackInvocation::Status).await;
        cases.push(("track status".into(), code));
    }
    // The tasks family's read rows (D8): the pure reads drive the real
    // one-shot `dispatch` over the same disk config (the family has no
    // `*_command` shim — `dispatch` is its dispatcher entry).
    tasks::add(config.clone(), forbidden_store(), "seeded", None)
        .await
        .expect("task seeded for the show row");
    cases.push((
        "tasks list".into(),
        dispatch_tasks_row(&config_path, TasksCmd::List { stack: None }).await,
    ));
    cases.push((
        "tasks show".into(),
        dispatch_tasks_row(
            &config_path,
            TasksCmd::Show {
                task: "seeded".into(),
            },
        )
        .await,
    ));

    for (verb, code) in &cases {
        assert_eq!(*code, 0, "{verb} must exit 0 on the success receipt");
    }
}

/// `repeat --off` success leg: a seeded head whose rule is cleared —
/// the typed receipt exits 0 (kills `repeat_command -> 1`). D2 fork
/// recorded: `Off` on a rule-less head is a typed no-op receipt, so
/// the seeded head carries no rule; the seed exists only to prove the
/// task resolution + receipt path.
#[tokio::test]
async fn repeat_off_on_seeded_head_exits_zero() {
    let dir = tempdir();
    let (config, config_path) = disk_config(dir.path(), "repeat0.db");
    boards::create(config.clone(), forbidden_store(), "seed board", None)
        .await
        .expect("board create boots");
    tasks::add(config.clone(), forbidden_store(), "seeded", None)
        .await
        .expect("task seeded");

    let mut out = Vec::new();
    let mut err = Vec::new();
    let mut io = vec_io(&mut out, &mut err);
    let code = repeat::repeat_command(
        &mut io,
        Some(config_path),
        RepeatInvocation::Off {
            task: "seeded".into(),
        },
    )
    .await;
    assert_eq!(code, 0, "the off receipt exits 0");
}

/// The recur-preview exit rows (#1230 table; chunk 2 of the CLI
/// read-only twins, plan §6): `--preview` on a repeating head is the
/// success receipt (0, the `run_core` contract) and on a rule-less
/// head the typed `TaskNotRecurring` refusal (1, via `report_to`).
/// The conflict row is the parse-boundary clap usage error (2),
/// pinned in `repeat_preview_conflict_is_a_clap_usage_error` below.
#[tokio::test]
async fn repeat_preview_repeating_head_exits_zero_rule_less_exits_one() {
    let dir = tempdir();
    let (config, config_path) = disk_config(dir.path(), "exitpreview.db");
    boards::create(config.clone(), forbidden_store(), "seed board", None)
        .await
        .expect("board create boots");
    tasks::add(config.clone(), forbidden_store(), "recurring", None)
        .await
        .expect("the repeating head seeded");
    tasks::add(config.clone(), forbidden_store(), "plain", None)
        .await
        .expect("the rule-less head seeded");
    repeat::repeat(
        config.clone(),
        forbidden_store(),
        RepeatInvocation::Set {
            task: "recurring".into(),
            pattern: repeat::PatternSpec::Daily(
                taskboard_domain::EveryDays::new(1).expect("1 day"),
            ),
            bound: repeat::BoundSpec::None,
        },
    )
    .await
    .expect("the rule set");

    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code = repeat::repeat_command(
            &mut io,
            Some(config_path.clone()),
            RepeatInvocation::Preview {
                task: "recurring".into(),
            },
        )
        .await;
        assert_eq!(code, 0, "the preview success receipt exits 0");
    }
    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code = repeat::repeat_command(
            &mut io,
            Some(config_path),
            RepeatInvocation::Preview {
                task: "plain".into(),
            },
        )
        .await;
        assert_eq!(
            code, 1,
            "the rule-less preview is the typed refusal (report_to)"
        );
    }
}

/// The clap usage row (chunk 2): `--preview` beside a mode flag is a
/// parse-boundary refusal — clap's exit 2, never a dispatcher code
/// (the `repeat-mode` group's `multiple = false` law; no boot occurs).
#[test]
fn repeat_preview_conflict_is_a_clap_usage_error() {
    let err = Cli::try_parse_from(["taskboard", "tasks", "repeat", "t", "--preview", "--daily"])
        .expect_err("the preview/mode conflict refuses at the parse boundary");
    assert_eq!(err.exit_code(), 2, "the clap usage convention");
}

/// Failure legs: an unknown selector is a typed `CommandError`, and
/// `report_to` yields exit 1. Kills every `*_command -> 0`
/// replacement (the mutated dispatcher cannot return 1).
#[tokio::test]
async fn exit_code_table_unknown_selectors_exit_one() {
    let dir = tempdir();
    let (config, config_path) = disk_config(dir.path(), "exit1.db");
    boards::create(config.clone(), forbidden_store(), "seed board", None)
        .await
        .expect("board create boots");

    let mut cases: Vec<(String, u8)> = Vec::new();

    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        // UnknownHabit — the typed refusal for an unresolvable selector.
        let code = habits::habits_command(
            &mut io,
            Some(config_path.clone()),
            HabitsInvocation::Log {
                habit: "zzzzzzzz".into(),
            },
        )
        .await;
        cases.push(("habits log unknown".into(), code));
    }
    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code = breaks::breaks_command(
            &mut io,
            Some(config_path.clone()),
            BreaksInvocation::Remove("zzzzzzzz".into()),
        )
        .await;
        cases.push(("breaks remove unknown".into(), code));
    }
    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        let code = timers::timers_command(
            &mut io,
            Some(config_path.clone()),
            TimersInvocation::Cancel("zzzzzzzz".into()),
        )
        .await;
        cases.push(("timers cancel unknown".into(), code));
    }
    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        // UnknownTask — `--clear` on a task that does not exist.
        let code = reminders::remind_command(
            &mut io,
            Some(config_path.clone()),
            RemindInvocation::Clear("no such task".into()),
        )
        .await;
        cases.push(("remind clear unknown".into(), code));
    }
    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        // UnknownTask — `--off` on a task that does not exist (the
        // `repeat_command -> 0` replacement's kill leg).
        let code = repeat::repeat_command(
            &mut io,
            Some(config_path.clone()),
            RepeatInvocation::Off {
                task: "no such task".into(),
            },
        )
        .await;
        cases.push(("repeat off unknown".into(), code));
    }
    {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut io = vec_io(&mut out, &mut err);
        // UnknownTask — `start` on a task that does not exist (the
        // `track_command -> 0` replacement's kill leg).
        let code = track::track_command(
            &mut io,
            Some(config_path.clone()),
            TrackInvocation::Start {
                task: "no such task".into(),
                kind: taskboard_domain::tracking::TimeEntryKind::Work,
            },
        )
        .await;
        cases.push(("track start unknown".into(), code));
    }

    for (verb, code) in &cases {
        assert_eq!(*code, 1, "{verb} must exit 1 on the typed refusal");
    }
}

/// The `tasks show` refusal rows (D8): unknown selector, ambiguous
/// title, and a tombstone's exact uuid — all the typed exit 1 (the
/// no-tombstone-leg law; the `dispatch_tasks_row -> 0` replacement's
/// kill legs). The same table contract as the unknown-selector table
/// above, one family slice.
#[tokio::test]
async fn tasks_show_selector_refusals_exit_one() {
    let dir = tempdir();
    let (config, config_path) = disk_config(dir.path(), "exitshow.db");
    boards::create(config.clone(), forbidden_store(), "seed board", None)
        .await
        .expect("board create boots");
    tasks::add(config.clone(), forbidden_store(), "twin", None)
        .await
        .expect("twin one seeded");
    tasks::add(config.clone(), forbidden_store(), "twin", None)
        .await
        .expect("twin two seeded");
    let ghost = tasks::add(config.clone(), forbidden_store(), "ghost", None)
        .await
        .expect("ghost seeded");
    tasks::delete(config.clone(), forbidden_store(), "ghost")
        .await
        .expect("ghost tombstoned");

    let mut cases: Vec<(String, u8)> = Vec::new();
    cases.push((
        "tasks show unknown".into(),
        dispatch_tasks_row(
            &config_path,
            TasksCmd::Show {
                task: "no such task".into(),
            },
        )
        .await,
    ));
    cases.push((
        "tasks show ambiguous".into(),
        dispatch_tasks_row(
            &config_path,
            TasksCmd::Show {
                task: "twin".into(),
            },
        )
        .await,
    ));
    cases.push((
        "tasks show tombstoned".into(),
        dispatch_tasks_row(
            &config_path,
            TasksCmd::Show {
                task: ghost.id.clone(),
            },
        )
        .await,
    ));

    for (verb, code) in &cases {
        assert_eq!(*code, 1, "{verb} must exit 1 on the typed refusal");
    }
}

/// The zero-live-board `tasks list` row (D8 / US-2/S2): the no-board
/// posture is the typed refusal (exit 1), never the empty shell.
#[tokio::test]
async fn tasks_list_without_a_board_exits_one() {
    let dir = tempdir();
    let (config, config_path) = disk_config(dir.path(), "exitnoboard.db");
    // Deliberately no board.
    drop(config);
    let code = dispatch_tasks_row(&config_path, TasksCmd::List { stack: None }).await;
    assert_eq!(code, 1, "the zero-board list refuses typed");
}

/// The clap usage row (D8): `tasks show` without its positional is a
/// parse-boundary refusal — clap's exit 2, never a dispatcher code.
#[test]
fn tasks_show_without_a_selector_is_a_clap_usage_error() {
    let err = Cli::try_parse_from(["taskboard", "tasks", "show"])
        .expect_err("the positional is required");
    assert_eq!(err.exit_code(), 2, "the clap usage convention");
}

/// The session-lane failure leg (`habits_line -> 0` kill): a booted
/// app's `dispatch_line` over an unknown-habit edit refuses with the
/// typed exit code 1 — the mutated `habits_line` returning 0 cannot.
#[tokio::test]
async fn session_lane_unknown_habit_edit_exits_one() {
    let dir = tempdir();
    let (config, _) = disk_config(dir.path(), "lane1.db");
    let store = forbidden_store();
    let app = taskboard_app::bootstrap::bootstrap_in(
        config.clone(),
        store.clone(),
        std::sync::Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("session boots");
    let session = BasicSession {
        config: config.clone(),
        store,
        config_path: None,
    };

    let mut out = Vec::new();
    let mut err = Vec::new();
    let mut io = vec_io(&mut out, &mut err);
    let code = dispatch_line(
        &session,
        &app,
        Command::Habits {
            cmd: taskboard_app::cli::HabitsCmd::Log {
                habit: "zzzzzzzz".into(),
            },
        },
        &mut io,
    )
    .await;
    app.shutdown().await;
    assert_eq!(code, 1, "the session lane's typed refusal exits 1");
}

/// The logout leg (#1175, D4): the one-shot dispatcher deletes (or —
/// the file-store leg recorded per plan §9 — idempotently accepts the
/// already-absent secret), the daemon nudge degrades typedly (no
/// daemon socket exists in the test env), and the exit code stays 0.
/// The nudge never moves the exit code: the mutation is on the
/// success receipt, which the degraded nudge cannot redirect. Kills
/// `logout_command -> 1`. The no-daemon degradation maps to the clean
/// `DaemonConnectorState::None` arm (`nudge_warning`'s contract: `None`
/// for the clean arms), so the sink stays empty by design — asserted
/// nowhere.
#[tokio::test]
async fn logout_with_degraded_nudge_still_exits_zero() {
    let dir = tempdir();
    let config_path = dir.path().join("taskboard.toml");
    let toml = format!(
        "[nextcloud]\nserver_url = 'https://cloud.example.com'\nusername = 'alice'\n\
         credential_store = 'file'\n[storage]\ndb_path = '{}'\n",
        dir.path().join("logout.db").display()
    );
    std::fs::write(&config_path, toml).expect("config written");

    let mut out = Vec::new();
    let mut err = Vec::new();
    let mut io = vec_io(&mut out, &mut err);
    let code = logout_command(&mut io, Some(config_path.clone())).await;
    assert_eq!(
        code, 0,
        "logout succeeds (idempotent empty store) and the degraded nudge never moves the code"
    );
    // The identity keys left the file: the teardown really ran.
    let text = std::fs::read_to_string(&config_path).expect("config readable");
    assert!(!text.contains("server_url"));
    assert!(!text.contains("username"));
}

/// The `config print` leg (#1886): a config that decodes but fails
/// validation is not a refusal — the print receipt exits 0 and the
/// validity verdict rides the payload (`valid: false` plus the typed
/// `invalid_kind`), the error lane stays empty. Kills a `Print`-arm
/// `if view.valid { 0 } else { 1 }` replacement (the mutated arm
/// cannot return 0 on the invalid leg). The config family has no
/// `*_command` shim; `dispatch` is its entry — the tasks rows' shape.
#[tokio::test]
async fn config_print_decodes_but_invalid_config_still_exits_zero() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "exitprint.db");
    // The toml parses; the zero timeout is below the `[sync]` duration
    // predicate, so `validate` refuses the decoded config.
    let toml = std::fs::read_to_string(&config_path).expect("config readable");
    std::fs::write(
        &config_path,
        toml + "[sync]\nhttp_connect_timeout_secs = 0\n",
    )
    .expect("config written");

    let mut out = Vec::new();
    let mut err = Vec::new();
    let io = vec_io(&mut out, &mut err);
    let code = dispatch(
        Command::Config {
            cmd: ConfigCmd::Print,
        },
        CommandCtx {
            config_path: Some(config_path),
            io,
        },
    )
    .await;
    assert_eq!(code, 0, "the decodes-but-invalid leg is not a refusal");
    let projection = one_json_line(&out);
    assert_eq!(projection["valid"], false, "the validity verdict is false");
    assert!(
        projection["invalid_kind"].is_string(),
        "the typed invalid-kind discriminant rides the payload"
    );
    assert!(err.is_empty(), "no error envelope on the exit-0 leg");
}
