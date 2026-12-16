// SPDX-License-Identifier: AGPL-3.0-only
//! The CLI pause-span journeys (the time-storage unification round's
//! UX plan US-5/S7, W-8/C4-7): the pause verbs' `--from` plans the
//! scheduled span — the adapter-side resolution on the CLI's own
//! calendar (`resolve_planned_pause`), the receipts carrying the typed
//! span fields, the engine's typed refusals passed through
//! structurally. Receipts are asserted as typed values; refusals via
//! `matches!`, never message text.

use clap::Parser;

use taskboard_app::cli::{Cli, Command};
use taskboard_app::commands::CommandError;
use taskboard_app::commands::habits;
use taskboard_app::commands::habits::HabitsInvocation;
use taskboard_app::commands::output::HabitPauseReceipt;
use taskboard_app::commands::repeat;
use taskboard_app::config::AppConfig;

use crate::common;

use common::{forbidden_store, standalone_config, tempdir};

/// Parses one `taskboard habits …` argv (the `cli_habits` suite's
/// shape).
fn parse(argv: &[&str]) -> HabitsInvocation {
    let mut cmdline = vec!["taskboard"];
    cmdline.extend_from_slice(argv);
    let cli = Cli::try_parse_from(&cmdline).expect("the argv parses");
    let Some(Command::Habits { cmd }) = cli.command else {
        panic!("the argv selects the habits group");
    };
    habits::collapse(cmd)
}

/// Parses one `taskboard tasks repeat …` argv (the `cli_repeat`
/// suite's shape).
fn parse_repeat(argv: &[&str]) -> repeat::RepeatInvocation {
    let mut cmdline = vec!["taskboard"];
    cmdline.extend_from_slice(argv);
    let cli = Cli::try_parse_from(&cmdline).expect("the argv parses");
    let Some(Command::Tasks { cmd }) = cli.command else {
        panic!("the argv selects the tasks group");
    };
    repeat::collapse(cmd).expect("one invocation")
}

async fn run_one(
    config: &AppConfig,
    invocation: HabitsInvocation,
) -> Result<habits::HabitOutcome, CommandError> {
    habits::run(config.clone(), forbidden_store(), invocation).await
}

/// Seeds the fresh db with its board and one tracker; returns the
/// config.
async fn seeded_config(dir: &std::path::Path, db: &str) -> AppConfig {
    let config = standalone_config(dir, db);
    taskboard_app::commands::boards::create(config.clone(), forbidden_store(), "seed board", None)
        .await
        .expect("board create boots");
    run_one(&config, parse(&["habits", "add", "water", "--daily", "2"]))
        .await
        .expect("habit add boots");
    config
}

/// US-5/S7 (W-8, AC-4): `--from` plans the SCHEDULED span — the
/// receipt's typed span fields carry the resolved instants (the
/// start's day-open and the through+1 morning through the CLI's own
/// calendar) and the scheduled posture. The far-future dates keep the
/// assertion clock-free.
#[tokio::test]
async fn us5_s7_cli_pause_from_plans_the_scheduled_span() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "pause-from.db").await;
    let day = config.resolved_day_calendar();

    let from = chrono::NaiveDate::from_ymd_opt(2999, 12, 1).expect("valid date");
    let through = chrono::NaiveDate::from_ymd_opt(2999, 12, 31).expect("valid date");
    let outcome = run_one(
        &config,
        parse(&[
            "habits",
            "pause",
            "water",
            "--until",
            &through.to_string(),
            "--from",
            &from.to_string(),
        ]),
    )
    .await
    .expect("pause boots");
    let habits::HabitOutcome::Paused(HabitPauseReceipt { span, .. }) = outcome else {
        panic!("the pause outcome: {outcome:?}");
    };
    let span = span.expect("the pause stores the span");
    assert_eq!(
        span.posture,
        taskboard_app::commands::output::HabitPausePostureView::Scheduled,
        "a future start plans the scheduled posture"
    );
    assert_eq!(
        span.from,
        day.day_first_instant(from),
        "the start resolves through the CLI's calendar"
    );
    assert_eq!(
        span.until,
        day.day_first_instant(through.succ_opt().expect("next day")),
        "the end is the morning after the through-day"
    );
    assert_eq!(
        span.through,
        Some(through),
        "the derived through-date reads back"
    );
}

/// US-5/S7 (W-8, AC-1's CLI half): the DEFAULT start plans the ACTIVE
/// posture — committing without `--from` spans from the running day
/// (the ruled today default), so the span contains the captured now.
/// The instant's exact date rides `resolve_planned_pause`'s own unit
/// test (the pure fn is the lowest layer; the CLI asserts posture +
/// containment structurally).
#[tokio::test]
async fn the_default_pause_plans_the_active_posture() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "pause-default.db").await;
    let day = config.resolved_day_calendar();

    let through = chrono::NaiveDate::from_ymd_opt(2999, 12, 31).expect("valid date");
    let outcome = run_one(
        &config,
        parse(&["habits", "pause", "water", "--until", &through.to_string()]),
    )
    .await
    .expect("pause boots");
    let habits::HabitOutcome::Paused(HabitPauseReceipt { span, .. }) = outcome else {
        panic!("the pause outcome: {outcome:?}");
    };
    let span = span.expect("the pause stores the span");
    assert_eq!(
        span.posture,
        taskboard_app::commands::output::HabitPausePostureView::Active,
        "the default start pauses now (the active posture)"
    );
    assert_eq!(
        span.until,
        day.day_first_instant(through.succ_opt().expect("next day")),
        "the end is the morning after the through-day"
    );
    // The ruled default's semantic: the span contains the captured now
    // (single-read capture, the anchor idiom).
    let now = chrono::Utc::now();
    assert!(
        span.from <= now && now < span.until,
        "the default span covers now (from = today's window open)"
    );
}

/// US-5/S7's escape (R-4): a `--from` before today is the engine's
/// typed refusal passed through structurally — nonzero-typed, nothing
/// applied.
#[tokio::test]
async fn the_past_from_refuses_typedly() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "pause-past.db").await;

    let error = run_one(
        &config,
        parse(&[
            "habits",
            "pause",
            "water",
            "--until",
            "2999-12-31",
            "--from",
            "2000-01-01",
        ]),
    )
    .await
    .expect_err("the past start refuses");
    assert!(
        matches!(
            error,
            CommandError::Engine(ref inner)
                if matches!(
                    &**inner,
                    taskboard_state::ExecuteError::Rejected(
                        taskboard_domain::CommandError::PauseStartInThePast { .. }
                    )
                )
        ),
        "the refusal is the engine's typed past-start class, got {error:?}"
    );
}

/// The series twin (C4-7): `repeat --pause --from` plans the same
/// scheduled span over the recurring head, the receipt's rule carrying
/// the typed span fields.
#[tokio::test]
async fn the_repeat_pause_from_plans_the_scheduled_span() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "repeat-from.db").await;
    let day = config.resolved_day_calendar();

    taskboard_app::commands::tasks::add(config.clone(), forbidden_store(), "series head", None)
        .await
        .expect("task add boots");
    // The pause verb addresses a recurring head: set the pattern first
    // (a separate invocation — the clap conflicts keep `--from` out of
    // a set arm).
    let _set = repeat::repeat(
        config.clone(),
        forbidden_store(),
        parse_repeat(&["tasks", "repeat", "series head", "--daily", "1"]),
    )
    .await
    .expect("the pattern sets");

    let from = chrono::NaiveDate::from_ymd_opt(2999, 12, 1).expect("valid date");
    let through = chrono::NaiveDate::from_ymd_opt(2999, 12, 31).expect("valid date");
    let receipt = repeat::repeat(
        config.clone(),
        forbidden_store(),
        parse_repeat(&[
            "tasks",
            "repeat",
            "series head",
            "--pause",
            &through.to_string(),
            "--from",
            &from.to_string(),
        ]),
    )
    .await
    .expect("repeat boots");
    let rule = receipt.rule.expect("the paused rule");
    let span = rule.pause_span.expect("the span rides the rule receipt");
    assert_eq!(
        span.posture,
        taskboard_app::commands::output::RecurPausePostureView::Scheduled,
        "the series' future start plans the scheduled posture"
    );
    assert_eq!(
        span.from,
        day.day_first_instant(from),
        "the series span's start resolves through the CLI's calendar"
    );
    assert_eq!(
        span.until,
        day.day_first_instant(through.succ_opt().expect("next day")),
        "the series span's end is the morning after the through-day"
    );
}
