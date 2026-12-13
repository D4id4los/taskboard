// SPDX-License-Identifier: AGPL-3.0-only
//! P-series (DR-6/4): the `tasks repeat` verb family over hermetic
//! standalone tempdirs (no network I/O; one invocation is a full
//! boot/work/shutdown "process"). Receipts are asserted as typed
//! values; error kinds via `error_kind()`, never message text; the
//! clap grammar is pinned via `Cli::try_parse_from` (usage errors are
//! exit 2). Label renderings are UX text and never asserted.

use std::sync::Arc;

use chrono::{NaiveDate, Utc};
use clap::Parser;
use serde_json::Value;

use taskboard_app::cli::{Cli, Command, TasksCmd};
use taskboard_app::commands::output::RepeatReceipt;
use taskboard_app::commands::{BasicSession, CommandIo, dispatch_line, repeat};
use taskboard_app::config::AppConfig;
use taskboard_domain::{EveryDays, EveryWeeks, MonthlyAnchor, OccurrenceCount};

use crate::common;

use common::{forbidden_store, standalone_config, tempdir};

/// Seeds board → stack → task through one-shot verbs (each test gets a
/// fresh db; the board is minted only when the db has none — a second
/// live board would break the default resolution).
async fn seed(config: &AppConfig, stack: &str, title: &str) {
    use taskboard_app::commands::{boards, stacks, tasks};
    if let Err(taskboard_app::commands::CommandError::AmbiguousBoard { candidates }) =
        stacks::add(config.clone(), forbidden_store(), None, stack, None).await
        && candidates.is_empty()
    {
        let _ = boards::create(config.clone(), forbidden_store(), "Personal", None).await;
        let _ = stacks::add(config.clone(), forbidden_store(), None, stack, None).await;
    }
    let _ = tasks::add(config.clone(), forbidden_store(), title, Some(stack)).await;
}

/// The repeat invocation the grammar tests fold from: exactly one mode
/// flag plus optional bounds.
fn set_invocation(
    task: &str,
    pattern: repeat::PatternSpec,
    bound: repeat::BoundSpec,
) -> repeat::RepeatInvocation {
    repeat::RepeatInvocation::Set {
        task: task.to_owned(),
        pattern,
        bound,
    }
}

fn off_invocation(task: &str) -> repeat::RepeatInvocation {
    repeat::RepeatInvocation::Off {
        task: task.to_owned(),
    }
}

// ---- the clap grammar (T5) ----

#[test]
fn the_pattern_flags_parse_bare_and_valued() {
    let ok = Cli::try_parse_from(["taskboard", "tasks", "repeat", "t", "--daily"])
        .expect("bare --daily parses");
    let Some(Command::Tasks {
        cmd: TasksCmd::Repeat(args),
    }) = ok.command
    else {
        panic!("expected the Repeat variant");
    };
    assert_eq!(args.task, "t");
    assert_eq!(
        args.mode.daily,
        Some(EveryDays::new(1).unwrap()),
        "bare = 1"
    );
    assert_eq!(args.mode.weekly, None);
    assert!(!args.mode.off);

    let ok = Cli::try_parse_from(["taskboard", "tasks", "repeat", "t", "--daily", "3"])
        .expect("valued --daily parses");
    let Some(Command::Tasks {
        cmd: TasksCmd::Repeat(args),
    }) = ok.command
    else {
        panic!("expected the Repeat variant");
    };
    assert_eq!(args.mode.daily, Some(EveryDays::new(3).unwrap()));

    // Bare --weekly keeps the task-weekday default through the parse.
    let ok = Cli::try_parse_from(["taskboard", "tasks", "repeat", "t", "--weekly"])
        .expect("bare --weekly parses");
    let Some(Command::Tasks {
        cmd: TasksCmd::Repeat(args),
    }) = ok.command
    else {
        panic!("expected the Repeat variant");
    };
    assert_eq!(
        args.mode.weekly,
        Some(taskboard_app::cli::WeekdaysFlag::TaskWeekday)
    );
    let ok = Cli::try_parse_from([
        "taskboard",
        "tasks",
        "repeat",
        "t",
        "--weekly",
        "fri,mon",
        "--every-weeks",
        "2",
    ])
    .expect("--weekly with days and interval parses");
    let Some(Command::Tasks {
        cmd: TasksCmd::Repeat(args),
    }) = ok.command
    else {
        panic!("expected the Repeat variant");
    };
    assert_eq!(args.every_weeks, Some(EveryWeeks::new(2).unwrap()));
    // Set semantics: the parse canonicalizes (dedup + order) via the mint.
    let Some(taskboard_app::cli::WeekdaysFlag::Days(days)) = args.mode.weekly else {
        panic!("valued --weekly");
    };
    assert_eq!(days.text_form(), "mon,fri");

    let ok = Cli::try_parse_from([
        "taskboard",
        "tasks",
        "repeat",
        "t",
        "--daily",
        "--until",
        "2026-12-31",
    ])
    .expect("--until parses");
    let Some(Command::Tasks {
        cmd: TasksCmd::Repeat(args),
    }) = ok.command
    else {
        panic!("expected the Repeat variant");
    };
    assert_eq!(
        args.until,
        Some(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap())
    );

    let ok =
        Cli::try_parse_from(["taskboard", "tasks", "repeat", "t", "--off"]).expect("--off parses");
    let Some(Command::Tasks {
        cmd: TasksCmd::Repeat(args),
    }) = ok.command
    else {
        panic!("expected the Repeat variant");
    };
    assert!(args.mode.off);
}

/// The `--monthly`/`--off` half of the flag table (split to keep each
/// test inside the function-length budget).
#[test]
fn the_monthly_and_off_flags_parse_bare_and_valued() {
    // Bare --monthly keeps the task-day default; valued forms parse.
    let ok = Cli::try_parse_from(["taskboard", "tasks", "repeat", "t", "--monthly"])
        .expect("bare --monthly parses");
    let Some(Command::Tasks {
        cmd: TasksCmd::Repeat(args),
    }) = ok.command
    else {
        panic!("expected the Repeat variant");
    };
    assert_eq!(
        args.mode.monthly,
        Some(taskboard_app::cli::MonthlyFlag::TaskDay)
    );
    let ok = Cli::try_parse_from(["taskboard", "tasks", "repeat", "t", "--monthly", "2nd-mon"])
        .expect("nth-weekday --monthly parses");
    let Some(Command::Tasks {
        cmd: TasksCmd::Repeat(args),
    }) = ok.command
    else {
        panic!("expected the Repeat variant");
    };
    assert_eq!(
        args.mode.monthly,
        Some(taskboard_app::cli::MonthlyFlag::Anchor(
            MonthlyAnchor::parse_text_form("2nd-mon").unwrap()
        ))
    );

    let ok =
        Cli::try_parse_from(["taskboard", "tasks", "repeat", "t", "--off"]).expect("--off parses");
    let Some(Command::Tasks {
        cmd: TasksCmd::Repeat(args),
    }) = ok.command
    else {
        panic!("expected the Repeat variant");
    };
    assert!(args.mode.off);
}

#[test]
fn incoherent_flag_combinations_are_usage_errors() {
    let conflicts: [(&str, Vec<&str>); 13] = [
        ("two patterns", vec!["--daily", "--weekly"]),
        ("three patterns", vec!["--daily", "--monthly"]),
        ("off with a pattern", vec!["--off", "--daily"]),
        ("off with a bound", vec!["--off", "--count", "3"]),
        (
            "until with count",
            vec!["--daily", "--until", "2026-12-31", "--count", "3"],
        ),
        ("every-weeks without weekly", vec!["--every-weeks", "2"]),
        ("bound without a pattern", vec!["--until", "2026-12-31"]),
        ("count without a pattern", vec!["--count", "3"]),
        (
            "pause with a pattern",
            vec!["--daily", "--pause", "2026-12-31"],
        ),
        (
            "pause with a bound",
            vec!["--pause", "2026-12-31", "--count", "3"],
        ),
        ("resume with a pattern", vec!["--resume", "--daily"]),
        (
            "resume with a bound",
            vec!["--resume", "--until", "2026-12-31"],
        ),
        (
            "pause with resume",
            vec!["--pause", "2026-12-31", "--resume"],
        ),
    ];
    for (what, extra) in conflicts {
        let mut argv = vec!["taskboard", "tasks", "repeat", "t"];
        argv.extend(extra);
        let err = Cli::try_parse_from(argv).expect_err(what);
        assert_eq!(err.exit_code(), 2, "{what}");
    }
    // No mode at all is a usage error (the group is required).
    let err =
        Cli::try_parse_from(["taskboard", "tasks", "repeat", "t"]).expect_err("a mode is required");
    assert_eq!(err.exit_code(), 2);
}

#[test]
fn bad_flag_values_are_usage_errors() {
    for (value, argv_tail) in [
        ("count 0", vec!["--count", "0"]),
        ("daily 0", vec!["--daily", "0"]),
        ("unknown weekday", vec!["--weekly", "mon,x"]),
        ("capitalized weekday", vec!["--weekly", "Mon"]),
        ("nth out of range", vec!["--monthly", "15th-mon"]),
        ("non-date until", vec!["--daily", "--until", "tomorrow"]),
    ] {
        let mut argv = vec!["taskboard", "tasks", "repeat", "t"];
        argv.extend(argv_tail);
        let err = Cli::try_parse_from(argv).expect_err(value);
        assert_eq!(err.exit_code(), 2, "{value}");
    }
}

/// US-3/S3 (chunk 2, D1): `--preview` is the pure-read mode of the
/// repeat grammar — it parses alone (clap knocks out the required
/// `repeat-mode` group's requirement for a present conflicting flag)
/// and conflicts at the parse boundary with every mutation mode (the
/// group id covers all six mode flags) and every bound flag (spelled
/// explicitly — the bounds are not group members). Usage errors are
/// clap's exit 2; no boot occurs at the parse boundary. The conflict
/// legs pin the typed `ArgumentConflict` kind so an unknown-argument
/// accident (the flag silently missing) cannot pass for the contract.
#[test]
fn us3_s3_preview_conflicts_are_clap_usage_errors() {
    use clap::error::ErrorKind;

    let ok = Cli::try_parse_from(["taskboard", "tasks", "repeat", "t", "--preview"])
        .expect("bare --preview parses (the pure-read mode alone)");
    let Some(Command::Tasks {
        cmd: repeat @ TasksCmd::Repeat(_),
    }) = ok.command
    else {
        panic!("expected the Repeat variant");
    };
    // And it collapses to the Preview invocation — the routing input
    // the dispatchers' mode switch reads (a parse-only pin: the mode
    // flag alone is useless unless it folds to the pure read).
    assert!(matches!(
        repeat::collapse(repeat),
        Some(repeat::RepeatInvocation::Preview { ref task }) if task == "t"
    ));

    // The full Part II §7 contract list: the six mutation modes (group
    // members — `multiple = false` covers each pairwise) and the three
    // bounds (spelled conflicts on the flag). Every leg refuses at the
    // parse boundary with clap's ArgumentConflict.
    for (what, extra) in [
        ("preview with a pattern", vec!["--preview", "--daily"]),
        ("preview with weekly", vec!["--preview", "--weekly"]),
        ("preview with monthly", vec!["--preview", "--monthly"]),
        ("preview with the clear mode", vec!["--preview", "--off"]),
        (
            "preview with the pause mode",
            vec!["--preview", "--pause", "2027-01-01"],
        ),
        (
            "preview with the resume mode",
            vec!["--preview", "--resume"],
        ),
        (
            "preview with a weeks bound",
            vec!["--preview", "--every-weeks", "2"],
        ),
        (
            "preview with an until bound",
            vec!["--preview", "--until", "2027-01-01"],
        ),
        (
            "preview with a count bound",
            vec!["--preview", "--count", "3"],
        ),
    ] {
        let mut argv = vec!["taskboard", "tasks", "repeat", "t"];
        argv.extend(extra);
        let err = Cli::try_parse_from(argv).expect_err(what);
        assert_eq!(err.exit_code(), 2, "{what}: the clap usage convention");
        assert_eq!(
            err.kind(),
            ErrorKind::ArgumentConflict,
            "{what}: the conflict is clap-recognized, not an unknown-argument accident"
        );
    }
}

// ---- the collapse (T6) ----

#[test]
fn every_flag_tuple_folds_to_exactly_one_invocation() {
    use taskboard_app::cli::{MonthlyFlag, RepeatArgs, RepeatModeFlags, WeekdaysFlag};

    let fold = |args: RepeatArgs| {
        repeat::collapse(TasksCmd::Repeat(args)).expect("a clap-valid Repeat always collapses")
    };
    let mode = |daily, weekly, monthly, off| RepeatModeFlags {
        daily,
        weekly,
        monthly,
        off,
        pause: None,
        resume: false,
    };
    // Bare defaults survive the collapse as `None`s for the handler.
    match fold(RepeatArgs {
        task: "t".into(),
        mode: mode(None, Some(WeekdaysFlag::TaskWeekday), None, false),
        preview: false,
        every_weeks: None,
        until: None,
        count: None,
    }) {
        repeat::RepeatInvocation::Set {
            pattern: repeat::PatternSpec::Weekly { interval, on },
            bound: repeat::BoundSpec::None,
            ..
        } => {
            assert_eq!(interval.get(), 1, "no --every-weeks = every week");
            assert!(on.is_none(), "bare --weekly stays handler-resolved");
        }
        other => panic!("weekly folds wrong: {other:?}"),
    }
    match fold(RepeatArgs {
        task: "t".into(),
        mode: mode(None, None, Some(MonthlyFlag::TaskDay), false),
        preview: false,
        every_weeks: None,
        until: None,
        count: None,
    }) {
        repeat::RepeatInvocation::Set {
            pattern: repeat::PatternSpec::Monthly { on },
            ..
        } => assert!(on.is_none(), "bare --monthly stays handler-resolved"),
        other => panic!("monthly folds wrong: {other:?}"),
    }
    // The interval and the bounds ride.
    match fold(RepeatArgs {
        task: "t".into(),
        mode: mode(Some(EveryDays::new(2).unwrap()), None, None, false),
        preview: false,
        every_weeks: None,
        until: Some(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()),
        count: None,
    }) {
        repeat::RepeatInvocation::Set {
            pattern: repeat::PatternSpec::Daily(every),
            bound: repeat::BoundSpec::Until(date),
            ..
        } => {
            assert_eq!(every.get(), 2);
            assert_eq!(date, NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
        }
        other => panic!("daily folds wrong: {other:?}"),
    }
    let folded = fold(RepeatArgs {
        task: "t".into(),
        mode: mode(None, None, None, true),
        preview: false,
        every_weeks: None,
        until: None,
        count: None,
    });
    assert!(matches!(
        folded,
        repeat::RepeatInvocation::Off { ref task } if task == "t"
    ));
}

/// The count-bound leg and the non-Repeat guard (split from the fold
/// table above to keep each test inside the function-length budget;
/// every assertion of the original table is preserved).
#[test]
fn the_count_bound_folds_as_itself_and_non_repeat_does_not_collapse() {
    use taskboard_app::cli::{RepeatArgs, RepeatModeFlags, WeekdaysFlag};

    let fold = |args: RepeatArgs| {
        repeat::collapse(TasksCmd::Repeat(args)).expect("a clap-valid Repeat always collapses")
    };
    let mode = |daily, weekly, monthly, off| RepeatModeFlags {
        daily,
        weekly,
        monthly,
        off,
        pause: None,
        resume: false,
    };
    // A count bound folds as itself (never misread as until).
    match fold(RepeatArgs {
        task: "t".into(),
        mode: mode(
            None,
            Some(WeekdaysFlag::Days(
                taskboard_domain::WeekdaySet::parse_text_form("mon").unwrap(),
            )),
            None,
            false,
        ),
        preview: false,
        every_weeks: Some(EveryWeeks::new(2).unwrap()),
        until: None,
        count: Some(OccurrenceCount::new(5).unwrap()),
    }) {
        repeat::RepeatInvocation::Set {
            pattern:
                repeat::PatternSpec::Weekly {
                    interval,
                    on: Some(days),
                },
            bound: repeat::BoundSpec::Count(n),
            ..
        } => {
            assert_eq!(interval.get(), 2);
            assert_eq!(days.len(), 1);
            assert_eq!(n.get(), 5);
        }
        other => panic!("weekly+count folds wrong: {other:?}"),
    }
    // Non-Repeat commands do not collapse.
    assert!(repeat::collapse(TasksCmd::List { stack: None }).is_none());
}

// ---- the verb family over hermetic cores (T7–T11) ----

/// noon UTC on `d`: a scheduled/duedate instant whose *calendar date*
/// is `d` under any device offset in ±12h (the hermetic anchor pin —
/// the date is offset-independent by construction).
fn noon_utc(d: NaiveDate) -> chrono::DateTime<Utc> {
    d.and_hms_opt(12, 0, 0)
        .expect("noon is a valid time")
        .and_utc()
}

/// P1: `--daily` on a seeded task sets a rule (receipt carries
/// series/anchor/pattern/next), and across a fresh boot `--off` clears
/// it (the clear is durable: the next set mints a *new* series — a
/// surviving rule would have been re-scheduled under the old id).
#[tokio::test]
async fn p1_set_receipts_and_the_off_clear_is_durable() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "p1.db");
    seed(&config, "Todo", "Water plants").await;

    let receipt = repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Water plants",
            repeat::PatternSpec::Daily(EveryDays::new(1).unwrap()),
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect("set");
    let RepeatReceipt {
        task_id,
        task_title,
        rule,
    } = receipt;
    assert_eq!(task_title, "Water plants");
    assert_ne!(task_id, "");
    let rule = rule.expect("the set left a rule in post-state");
    assert_ne!(rule.series, "", "the series id is minted");
    assert_eq!(rule.pattern, "daily");
    assert_eq!(rule.bound, "");
    assert!(rule.next.is_some(), "an unbounded daily series has a next");

    // A fresh boot's --off clears it, durably.
    let off = repeat::repeat(
        config.clone(),
        forbidden_store(),
        off_invocation("Water plants"),
    )
    .await
    .expect("off");
    assert_eq!(off.rule, None);

    // The proof the clear persisted: the next set mints a *new* series
    // (D-S4 keeps a surviving rule's id).
    let again = repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Water plants",
            repeat::PatternSpec::Daily(EveryDays::new(2).unwrap()),
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect("set again");
    let again_rule = again.rule.expect("the re-set left a rule");
    assert_ne!(again_rule.series, rule.series, "the clear was durable");
    assert_eq!(again_rule.pattern, "every 2d");
}

/// P2: the anchor chain — scheduled calendar date, duedate calendar
/// date, else the window-date of now (the domain's own constructor
/// computes the dateless expectation; the day-start config pins the
/// window flavor). The instants sit at noon UTC, so every leg's
/// calendar date is offset-independent by construction.
#[tokio::test]
async fn p2_anchor_chain_scheduled_duedate_then_window_today() {
    use taskboard_domain::TaskChanges;

    let dir = tempdir();
    let config = standalone_config(dir.path(), "p2.db");
    seed(&config, "S1", "Scheduled one").await;
    seed(&config, "S2", "Due only").await;
    seed(&config, "S3", "Dateless one").await;

    let edit = |config: &AppConfig, title: &str, changes: TaskChanges| {
        let config = config.clone();
        let title = title.to_owned();
        async move {
            taskboard_app::commands::tasks::edit(config, forbidden_store(), &title, changes)
                .await
                .expect("edit");
        }
    };
    edit(
        &config,
        "Scheduled one",
        TaskChanges {
            scheduled: Some(Some(noon_utc(NaiveDate::from_ymd_opt(2026, 3, 5).unwrap()))),
            ..TaskChanges::default()
        },
    )
    .await;
    edit(
        &config,
        "Due only",
        TaskChanges {
            duedate: Some(Some(noon_utc(NaiveDate::from_ymd_opt(2026, 4, 6).unwrap()))),
            ..TaskChanges::default()
        },
    )
    .await;

    let daily = || repeat::PatternSpec::Daily(EveryDays::new(1).unwrap());
    let receipt = repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation("Scheduled one", daily(), repeat::BoundSpec::None),
    )
    .await
    .expect("scheduled anchor");
    assert_eq!(
        receipt.rule.expect("rule").anchor,
        NaiveDate::from_ymd_opt(2026, 3, 5).unwrap(),
        "scheduled wins the chain"
    );

    let receipt = repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation("Due only", daily(), repeat::BoundSpec::None),
    )
    .await
    .expect("duedate anchor");
    assert_eq!(
        receipt.rule.expect("rule").anchor,
        NaiveDate::from_ymd_opt(2026, 4, 6).unwrap(),
        "duedate is the fallback"
    );

    // Dateless: the window-date of now, computed by the same calendar
    // the verb reads (no reimplementation). The two clock reads flank
    // the verb call, so the answer must sit inside their window-date
    // neighborhood.
    let before = config.resolved_day_calendar().today(Utc::now());
    let receipt = repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation("Dateless one", daily(), repeat::BoundSpec::None),
    )
    .await
    .expect("dateless anchor");
    let after = config.resolved_day_calendar().today(Utc::now());
    let anchor = receipt.rule.expect("rule").anchor;
    let neighbors = [
        before.pred_opt().expect("a date has a predecessor"),
        before,
        before.succ_opt().expect("a date has a successor"),
    ];
    assert!(
        neighbors.contains(&anchor),
        "dateless anchor {anchor} is the window-date of the call (window {before}..{after})"
    );

    // The `[preferences] day_start_time` config pins the window-date
    // flavor: the same structural check under a night-owl day start —
    // the verb's dateless anchor is *that* calendar's window-date.
    let mut owl = standalone_config(dir.path(), "p2.db");
    owl.preferences.day_start_time = "23:59".to_owned();
    seed(&owl, "Todo", "Owl one").await;
    let owl_before = owl.resolved_day_calendar().today(Utc::now());
    let receipt = repeat::repeat(
        owl.clone(),
        forbidden_store(),
        set_invocation("Owl one", daily(), repeat::BoundSpec::None),
    )
    .await
    .expect("dateless anchor under the night-owl window");
    let owl_anchor = receipt.rule.expect("rule").anchor;
    let owl_neighbors = [
        owl_before.pred_opt().expect("a date has a predecessor"),
        owl_before,
        owl_before.succ_opt().expect("a date has a successor"),
    ];
    assert!(
        owl_neighbors.contains(&owl_anchor),
        "night-owl anchor {owl_anchor} is the owl window-date of the call (window {owl_before})"
    );
}

/// P3: re-scheduling an already-recurring task keeps the series
/// identity and replaces pattern/bound (D-S4).
#[tokio::test]
async fn p3_re_repeat_keeps_the_series_and_replaces_the_shape() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "p3.db");
    seed(&config, "Todo", "Re-scheduled").await;

    let first = repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Re-scheduled",
            repeat::PatternSpec::Daily(EveryDays::new(1).unwrap()),
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect("first set");
    let first_rule = first.rule.expect("rule");

    let second = repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Re-scheduled",
            repeat::PatternSpec::Weekly {
                interval: EveryWeeks::new(2).unwrap(),
                on: Some(taskboard_domain::WeekdaySet::parse_text_form("mon,wed,fri").unwrap()),
            },
            repeat::BoundSpec::Count(OccurrenceCount::new(4).unwrap()),
        ),
    )
    .await
    .expect("second set");
    let second_rule = second.rule.expect("rule");
    assert_eq!(
        second_rule.series, first_rule.series,
        "the series identity survives the re-schedule"
    );
    assert_eq!(second_rule.pattern, "every 2w on mon,wed,fri");
    assert_eq!(second_rule.bound, "count 4");
    // The anchor is never touched by a re-schedule.
    assert_eq!(second_rule.anchor, first_rule.anchor);
}

/// P4: `--off` clears (receipt `rule: None`); a repeated `--off` stays
/// a success with `rule: None` — the post-state truth, no pre-check.
#[tokio::test]
async fn p4_off_clears_and_repeats() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "p4.db");
    seed(&config, "Todo", "Stop me").await;
    repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Stop me",
            repeat::PatternSpec::Daily(EveryDays::new(1).unwrap()),
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect("set");

    let off = repeat::repeat(config.clone(), forbidden_store(), off_invocation("Stop me"))
        .await
        .expect("off");
    assert_eq!(off.rule, None);

    // An `--off` on a task that never repeated is the same post-state.
    seed(&config, "Todo2", "Never repeated").await;
    let off = repeat::repeat(
        config.clone(),
        forbidden_store(),
        off_invocation("Never repeated"),
    )
    .await
    .expect("off on a plain task");
    assert_eq!(off.rule, None);
}

/// P5: typed refusals — a pattern on a done task is `task-done`;
/// selector failures keep their cascade kinds.
#[tokio::test]
async fn p5_typed_refusals() {
    use taskboard_app::commands::CommandError;

    let dir = tempdir();
    let config = standalone_config(dir.path(), "p5.db");
    seed(&config, "Todo", "Finished").await;
    taskboard_app::commands::tasks::done(config.clone(), forbidden_store(), "Finished", false)
        .await
        .expect("done");

    let err = repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Finished",
            repeat::PatternSpec::Daily(EveryDays::new(1).unwrap()),
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect_err("done task refuses a pattern");
    assert!(matches!(err, CommandError::TaskDone { ref selector } if selector == "Finished"));
    assert_eq!(err.error_kind(), "task-done");
    assert_eq!(err.error_detail().as_deref(), Some("Finished"));

    // --off passes on the done head (clearing a dead rule is honest
    // cleanup).
    let off = repeat::repeat(
        config.clone(),
        forbidden_store(),
        off_invocation("Finished"),
    )
    .await
    .expect("off on a done task");
    assert_eq!(off.rule, None);

    let err = repeat::repeat(
        config.clone(),
        forbidden_store(),
        off_invocation("no-such-task"),
    )
    .await
    .expect_err("unknown selector");
    assert_eq!(err.error_kind(), "unknown-task");

    // An ambiguous title keeps its kind.
    seed(&config, "A", "Duplicate").await;
    seed(&config, "B", "Duplicate").await;
    let err = repeat::repeat(
        config.clone(),
        forbidden_store(),
        off_invocation("Duplicate"),
    )
    .await
    .expect_err("ambiguous selector");
    assert_eq!(err.error_kind(), "ambiguous-task");
}

/// P6: the session lane serves set + off end to end over a booted
/// session (`dispatch_line`, the r10 shape); the `--until` bound
/// projects into the receipt; durability across the session.
#[tokio::test]
async fn p6_session_lane_serves_repeat_end_to_end() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "p6.db");
    seed(&config, "Todo", "Session repeat").await;

    let store = forbidden_store();
    let app = taskboard_app::bootstrap::bootstrap_in(
        config.clone(),
        store.clone(),
        Arc::new(taskboard_app::notifications::LogSink),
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

    let repeat_cmd = |mode: taskboard_app::cli::RepeatModeFlags,
                      until: Option<NaiveDate>,
                      count: Option<OccurrenceCount>| {
        Command::Tasks {
            cmd: TasksCmd::Repeat(taskboard_app::cli::RepeatArgs {
                task: "Session repeat".to_owned(),
                mode,
                preview: false,
                every_weeks: None,
                until,
                count,
            }),
        }
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    {
        let mut io = CommandIo {
            out: &mut out,
            err: &mut err,
            json: true,
        };
        let code = dispatch_line(
            &session,
            &app,
            repeat_cmd(
                taskboard_app::cli::RepeatModeFlags {
                    daily: Some(EveryDays::new(1).unwrap()),
                    weekly: None,
                    monthly: None,
                    off: false,
                    pause: None,
                    resume: false,
                },
                Some(NaiveDate::from_ymd_opt(2027, 1, 31).unwrap()),
                None,
            ),
            &mut io,
        )
        .await;
        assert_eq!(code, 0, "stderr: {}", String::from_utf8_lossy(&err));

        let code = dispatch_line(
            &session,
            &app,
            repeat_cmd(
                taskboard_app::cli::RepeatModeFlags {
                    daily: None,
                    weekly: None,
                    monthly: None,
                    off: true,
                    pause: None,
                    resume: false,
                },
                None,
                None,
            ),
            &mut io,
        )
        .await;
        assert_eq!(code, 0, "stderr: {}", String::from_utf8_lossy(&err));
    }
    app.shutdown().await;

    // Both receipts emitted one JSON line each.
    let lines: Vec<&[u8]> = out
        .split(|b| *b == b'\n')
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(lines.len(), 2);
    let set_receipt: RepeatReceipt =
        serde_json::from_slice(lines[0]).expect("the set receipt is the first line");
    let rule = set_receipt.rule.expect("the session set left a rule");
    assert_eq!(rule.bound, "until 2027-01-31");
    assert!(
        rule.next
            .is_some_and(|d| d <= NaiveDate::from_ymd_opt(2027, 1, 31).unwrap())
    );
    let off_receipt: RepeatReceipt = serde_json::from_slice(lines[1]).expect("the off receipt");
    assert_eq!(off_receipt.rule, None);
}

/// The route table picks the IPC-or-local lane for a `Repeat` command
/// (the lane-table row; pinned structurally in the routing unit test —
/// this is the same shape asserted there).
#[test]
fn repeat_routes_ipc_or_local() {
    use taskboard_app::commands::{IpcRoute, route_for_ipc};
    let command = Command::Tasks {
        cmd: TasksCmd::Repeat(taskboard_app::cli::RepeatArgs {
            task: "t".to_owned(),
            mode: taskboard_app::cli::RepeatModeFlags {
                daily: Some(EveryDays::new(1).unwrap()),
                weekly: None,
                monthly: None,
                off: false,
                pause: None,
                resume: false,
            },
            preview: false,
            every_weeks: None,
            until: None,
            count: None,
        }),
    };
    assert_eq!(route_for_ipc(&command), IpcRoute::IpcOrLocal);
}

/// The `--until` bound and the next-member projection agree: a daily
/// series bounded before tomorrow advertises nothing past the bound
/// (the receipt's `next: None` shape) when the next member exceeds it.
#[tokio::test]
async fn p7_until_bound_exhaustion_projects_next_none() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "p7.db");
    seed(&config, "Todo", "Bounded one").await;

    // A tight bound *in the past*: the daily next member (tomorrow or
    // the roll target) is past it, so the receipt advertises `None` —
    // this head is the series' last.
    let receipt = repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Bounded one",
            repeat::PatternSpec::Daily(EveryDays::new(1).unwrap()),
            repeat::BoundSpec::Until(
                Utc::now()
                    .date_naive()
                    .pred_opt()
                    .expect("yesterday exists"),
            ),
        ),
    )
    .await
    .expect("bounded set");
    let rule = receipt.rule.expect("rule");
    assert_eq!(rule.next, None, "the next member is past the Until bound");
    // And the domain law agrees with itself across a re-read: a
    // bounded series keeps its pattern render.
    assert_eq!(rule.pattern, "daily");
}

// ---- the pause flags (issue #506) ----

#[test]
fn pause_and_resume_flags_collapse_to_the_pause_invocation() {
    use taskboard_app::cli::{RepeatArgs, RepeatModeFlags};

    let fold = |args: RepeatArgs| {
        repeat::collapse(TasksCmd::Repeat(args)).expect("a clap-valid Repeat always collapses")
    };
    let mode = |daily, weekly, monthly, off, pause, resume| RepeatModeFlags {
        daily,
        weekly,
        monthly,
        off,
        pause,
        resume,
    };
    // `--pause <date>` carries the inclusive date.
    match fold(RepeatArgs {
        task: "t".into(),
        mode: mode(
            None,
            None,
            None,
            false,
            Some(noon_date(2026, 12, 31)),
            false,
        ),
        preview: false,
        every_weeks: None,
        until: None,
        count: None,
    }) {
        repeat::RepeatInvocation::Pause { until: Some(d), .. } => {
            assert_eq!(d, noon_date(2026, 12, 31));
        }
        other => panic!("expected Pause, got {other:?}"),
    }
    // `--resume` collapses to the clearing arm.
    match fold(RepeatArgs {
        task: "t".into(),
        mode: mode(None, None, None, false, None, true),
        preview: false,
        every_weeks: None,
        until: None,
        count: None,
    }) {
        repeat::RepeatInvocation::Pause { until: None, .. } => {}
        other => panic!("expected the resume arm, got {other:?}"),
    }
    // The other modes are untouched.
    match fold(RepeatArgs {
        task: "t".into(),
        mode: mode(None, None, None, true, None, false),
        preview: false,
        every_weeks: None,
        until: None,
        count: None,
    }) {
        repeat::RepeatInvocation::Off { .. } => {}
        other => panic!("expected Off, got {other:?}"),
    }
}

fn noon_date(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

/// P8: the pause verb (issue #506) — `--pause` sets the inclusive
/// pause on the rule (receipt carries it; the next member skips the
/// covered range), `--resume` clears it, and a pause against a
/// rule-less head is the domain's typed rejection surfaced verbatim.
#[tokio::test]
async fn p8_pause_and_resume_ride_the_domain_verb() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "p8.db");
    seed(&config, "Todo", "Water plants").await;

    let pause_invocation = |until: Option<NaiveDate>| repeat::RepeatInvocation::Pause {
        task: "Water plants".into(),
        until,
    };

    // Pausing a rule-less head: the domain's NotRecurring, surfaced.
    let err = repeat::repeat(
        config.clone(),
        forbidden_store(),
        pause_invocation(Some(noon_date(2026, 12, 31))),
    )
    .await
    .expect_err("rule-less head refuses");
    assert_eq!(err.error_kind(), "not-recurring");

    // Set, pause, resume: the receipt carries the pause field's truth.
    repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Water plants",
            repeat::PatternSpec::Daily(EveryDays::new(1).unwrap()),
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect("set");
    let paused = repeat::repeat(
        config.clone(),
        forbidden_store(),
        pause_invocation(Some(noon_date(2026, 12, 31))),
    )
    .await
    .expect("paused");
    let rule = paused.rule.expect("the pause kept the rule");
    assert_eq!(rule.paused_until, Some(noon_date(2026, 12, 31)));
    // Structural pause pin: a pause covering today and tomorrow moves
    // the advertised next member past it — the covered members do not
    // exist, so the badge cannot land inside the pause.
    let today = chrono::Utc::now().date_naive();
    let through = today + chrono::Days::new(2);
    let mid = repeat::repeat(
        config.clone(),
        forbidden_store(),
        pause_invocation(Some(through)),
    )
    .await
    .expect("paused mid");
    let next = mid
        .rule
        .expect("rule")
        .next
        .expect("an unbounded daily series resumes");
    assert!(next > through, "no advertised member inside the pause");

    let resumed = repeat::repeat(config.clone(), forbidden_store(), pause_invocation(None))
        .await
        .expect("resumed");
    assert_eq!(
        resumed.rule.expect("rule").paused_until,
        None,
        "the resume cleared the field"
    );
}

/// US-4/S1 CLI front (task-detail-editor UX plan D-9, #759): re-setting
/// the rule of a paused series preserves the pause — the same mint the
/// GUI editor shares; `PauseSeries` remains the only clearer.
#[tokio::test]
async fn us4_s1_cli_rule_replace_preserves_paused_until() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us4-s1.db");
    seed(&config, "Todo", "Water plants").await;

    let pause_invocation = |until: Option<NaiveDate>| repeat::RepeatInvocation::Pause {
        task: "Water plants".into(),
        until,
    };

    repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Water plants",
            repeat::PatternSpec::Daily(EveryDays::new(2).unwrap()),
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect("set");
    repeat::repeat(
        config.clone(),
        forbidden_store(),
        pause_invocation(Some(noon_date(2026, 12, 1))),
    )
    .await
    .expect("paused");
    // The replacement: a different pattern on the paused series.
    let replaced = repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Water plants",
            repeat::PatternSpec::Weekly {
                interval: EveryWeeks::new(1).unwrap(),
                on: None,
            },
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect("re-set");
    let rule = replaced.rule.expect("the replacement kept the rule");
    assert_eq!(
        rule.paused_until,
        Some(noon_date(2026, 12, 1)),
        "the re-set mint preserves the series pause"
    );
}

/// The repeat render's structural pins (#1229): exactly one line, and
/// the rule's presence arm plus the pause/bound fields must surface
/// (a wholesale replacement collapses both).
#[test]
fn repeat_render_arity_and_distinguishment() {
    use taskboard_app::commands::output::{RecurRuleReceipt, RepeatReceipt};

    let receipt = |rule: Option<RecurRuleReceipt>| RepeatReceipt {
        task_id: "t".to_owned(),
        task_title: "task".to_owned(),
        rule,
    };
    let rule = |pattern: &str, paused_until: Option<chrono::NaiveDate>| RecurRuleReceipt {
        series: "s".to_owned(),
        anchor: chrono::NaiveDate::from_ymd_opt(2026, 1, 1).expect("date"),
        pattern: pattern.to_owned(),
        bound: String::new(),
        next: None,
        paused_until,
    };
    let on = repeat::render_text_repeat(&receipt(Some(rule("--daily", None))));
    let off = repeat::render_text_repeat(&receipt(None));
    assert_eq!(on.split('\n').count(), 1);
    assert_eq!(off.split('\n').count(), 1);
    assert_ne!(on, off, "the set vs cleared arm must surface");
    assert_ne!(
        repeat::render_text_repeat(&receipt(Some(rule("--daily", None)))),
        repeat::render_text_repeat(&receipt(Some(rule("--weekly", None)))),
        "the pattern must surface"
    );
    assert_ne!(
        repeat::render_text_repeat(&receipt(Some(rule("--daily", None)))),
        repeat::render_text_repeat(&receipt(Some(rule(
            "--daily",
            Some(chrono::NaiveDate::from_ymd_opt(2026, 2, 1).expect("date")),
        )))),
        "the paused phrase must surface"
    );
}

// ---- the recur preview (US-3, chunk 2 of the read-only twins) ----

/// Boots the dispatch target over the seeded db (the `cli_tasks_show`
/// shape) for the preview journeys.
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

/// Parses one `taskboard …` argv through the real clap surface.
fn parse_cli(argv: &[&str]) -> Command {
    let mut cmdline = vec!["taskboard"];
    cmdline.extend_from_slice(argv);
    let cli = Cli::try_parse_from(&cmdline).expect("the argv parses");
    cli.command.expect("the argv selects a subcommand")
}

/// The stdout projection: exactly one line, one JSON value (the
/// `--json` is-one-line contract, asserted here so every preview test
/// inherits it).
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

/// A standalone config bound to `dir`, mirrored to a real
/// `taskboard.toml` (the `cli_exit_codes` shape: the `*_command`
/// one-shots resolve through `AppConfig::load(Some(path))`).
fn disk_config(dir: &std::path::Path, db: &str) -> (AppConfig, std::path::PathBuf) {
    let config = standalone_config(dir, db);
    let config_path = dir.join("taskboard.toml");
    let toml = format!("[storage]\ndb_path = '{}'\n", dir.join(db).display());
    std::fs::write(&config_path, toml).expect("config written");
    (config, config_path)
}

/// The `tasks show` projection's rule object over a fresh boot — the
/// stored-state read the unchanged-state legs compare against.
async fn shown_rule(config: &AppConfig, dir: &std::path::Path, task: &str) -> Value {
    let app = booted_app(config, dir).await;
    let session = session_pair(config);
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        dispatch_line(
            &session,
            &app,
            parse_cli(&["--json", "tasks", "show", task]),
            &mut io,
        )
        .await
    };
    app.shutdown().await;
    assert_eq!(
        code,
        0,
        "the show read exits 0: {}",
        String::from_utf8_lossy(&err)
    );
    one_json_line(&out)["rule"].clone()
}

/// US-3/S1 + AC-1 (chunk 2, D2/D6): a daily rule previews its bounded
/// upcoming members — exit 0, non-empty, exactly the deterministic
/// bound for an unbounded daily rule, strictly ascending, first member
/// = the receipt's advertised next. The pure-read invariant (AC-1):
/// the second preview is byte-identical and the stored rule facts are
/// unchanged across the reads.
#[tokio::test]
async fn us3_s1_preview_lists_the_bounded_occurrences() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us3s1.db");
    seed(&config, "Todo", "Water plants").await;
    repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Water plants",
            repeat::PatternSpec::Daily(EveryDays::new(1).unwrap()),
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect("set");
    let rule_before = shown_rule(&config, dir.path(), "Water plants").await;

    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);
    let preview_argv = ["--json", "tasks", "repeat", "Water plants", "--preview"];
    let mut first = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut first, &mut err);
        dispatch_line(&session, &app, parse_cli(&preview_argv), &mut io).await
    };
    let mut second = Vec::new();
    let mut err_second = Vec::new();
    let code_second = {
        let mut io = vec_io(&mut second, &mut err_second);
        dispatch_line(&session, &app, parse_cli(&preview_argv), &mut io).await
    };
    app.shutdown().await;

    assert_eq!(
        code,
        0,
        "the preview receipts exit 0: {}",
        String::from_utf8_lossy(&err)
    );
    assert_eq!(code_second, 0);
    assert_eq!(
        first, second,
        "the second preview is byte-identical (the pure-read invariant)"
    );

    let view = one_json_line(&first);
    let occurrences = view["occurrences"]
        .as_array()
        .expect("occurrences is an array");
    assert!(
        !occurrences.is_empty(),
        "an unbounded daily series previews its members"
    );
    assert_eq!(
        occurrences.len(),
        5,
        "the deterministic bound (plan D2, PREVIEW_OCCURRENCES = 5) fills for an unbounded daily rule"
    );
    let dates: Vec<NaiveDate> = occurrences
        .iter()
        .map(|d| {
            NaiveDate::parse_from_str(d.as_str().expect("an ISO date string"), "%Y-%m-%d")
                .expect("an ISO date")
        })
        .collect();
    for pair in dates.windows(2) {
        assert!(pair[0] < pair[1], "members ascend strictly");
    }
    assert_eq!(
        occurrences[0].as_str(),
        view["rule"]["next"].as_str(),
        "the first previewed member is the receipt's advertised next"
    );

    // The stored rule facts are unchanged by the read. `next` is the
    // clock-derived projection (asserted above within one payload);
    // the stored identity is these five fields.
    let rule_after = shown_rule(&config, dir.path(), "Water plants").await;
    for field in ["series", "anchor", "pattern", "bound", "paused_until"] {
        assert_eq!(
            rule_after[field], rule_before[field],
            "the stored rule field {field} is unchanged by the pure read"
        );
    }
}

/// US-3/S2 (chunk 2, D4): a rule-less task's preview is the typed
/// no-series refusal — exit 1 with the `task-not-recurring`
/// discriminator, deterministic across reads, and the state stays
/// untouched (the task still shows rule-less).
#[tokio::test]
async fn us3_s2_preview_of_a_rule_less_task_refuses_typed() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us3s2.db");
    seed(&config, "Todo", "Plain task").await;

    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);
    let preview_argv = ["--json", "tasks", "repeat", "Plain task", "--preview"];
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        dispatch_line(&session, &app, parse_cli(&preview_argv), &mut io).await
    };
    let mut out_second = Vec::new();
    let mut err_second = Vec::new();
    let code_second = {
        let mut io = vec_io(&mut out_second, &mut err_second);
        dispatch_line(&session, &app, parse_cli(&preview_argv), &mut io).await
    };
    app.shutdown().await;

    assert_eq!(code, 1, "the rule-less preview refuses");
    assert_eq!(code_second, 1);
    let envelope = error_envelope(&err);
    assert_eq!(
        envelope["error"]["kind"], "task-not-recurring",
        "the typed no-series discriminator"
    );
    assert_eq!(err, err_second, "the refusal is deterministic across reads");
    let rule = shown_rule(&config, dir.path(), "Plain task").await;
    assert_eq!(rule, Value::Null, "the refusal left the task rule-less");
}

/// D5 (chunk 2): a paused series previews only post-pause members —
/// every listed member lies strictly after `paused_until` (the pause
/// covers members that do not exist), and the projection names the
/// pause (`paused_until` rides the receipt). The pause anchors
/// relative to the captured now (clock-seam law).
#[tokio::test]
async fn preview_of_a_paused_series_lists_live_members_and_names_the_pause() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us3paused.db");
    seed(&config, "Todo", "Water plants").await;
    repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Water plants",
            repeat::PatternSpec::Daily(EveryDays::new(1).unwrap()),
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect("set");
    let now = Utc::now();
    let through = now
        .date_naive()
        .checked_add_signed(chrono::TimeDelta::try_days(2).expect("2 days"))
        .expect("in-range date");
    repeat::repeat(
        config.clone(),
        forbidden_store(),
        repeat::RepeatInvocation::Pause {
            task: "Water plants".into(),
            until: Some(through),
        },
    )
    .await
    .expect("paused");

    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        dispatch_line(
            &session,
            &app,
            parse_cli(&["--json", "tasks", "repeat", "Water plants", "--preview"]),
            &mut io,
        )
        .await
    };
    app.shutdown().await;

    assert_eq!(
        code,
        0,
        "the paused series previews honestly: {}",
        String::from_utf8_lossy(&err)
    );
    let view = one_json_line(&out);
    let through_iso = through.to_string();
    assert_eq!(
        view["rule"]["paused_until"].as_str(),
        Some(through_iso.as_str()),
        "the pause rides the projection"
    );
    let occurrences = view["occurrences"]
        .as_array()
        .expect("occurrences is an array");
    assert!(
        !occurrences.is_empty(),
        "a paused series still previews its post-pause members"
    );
    for d in occurrences {
        let date = NaiveDate::parse_from_str(d.as_str().expect("an ISO date string"), "%Y-%m-%d")
            .expect("an ISO date");
        assert!(
            date > through,
            "no member inside the pause: {date} vs paused through {through}"
        );
    }
    assert_eq!(
        occurrences[0].as_str(),
        view["rule"]["next"].as_str(),
        "the receipt and the preview fold agree mid-pause"
    );
}

/// The preview's wire shape (chunk 2, dispatch plan §4.3): the
/// one-shot `repeat_command` mode switch routes `--preview` to the
/// pure read and emits exactly one typed JSON line — the view's
/// identity fields, the embedded receipt's typed fields, and the
/// bounded members as ISO dates.
#[tokio::test]
async fn preview_json_is_one_typed_line() {
    let dir = tempdir();
    let (config, config_path) = disk_config(dir.path(), "us3json.db");
    seed(&config, "Todo", "Water plants").await;
    repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Water plants",
            repeat::PatternSpec::Daily(EveryDays::new(1).unwrap()),
            repeat::BoundSpec::None,
        ),
    )
    .await
    .expect("set");

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        repeat::repeat_command(
            &mut io,
            Some(config_path.clone()),
            repeat::RepeatInvocation::Preview {
                task: "Water plants".to_owned(),
            },
        )
        .await
    };
    assert_eq!(
        code,
        0,
        "the preview receipts: {}",
        String::from_utf8_lossy(&err)
    );
    let view = one_json_line(&out);
    assert!(
        view["task_id"]
            .as_str()
            .expect("task_id")
            .parse::<uuid::Uuid>()
            .is_ok(),
        "the task's uuid is the scripting source"
    );
    assert_eq!(view["task_title"], "Water plants");
    let rule = &view["rule"];
    assert!(rule.is_object(), "the rule rides as the receipt object");
    assert!(
        rule["series"]
            .as_str()
            .expect("series")
            .parse::<uuid::Uuid>()
            .is_ok(),
        "the series uuid"
    );
    assert_eq!(rule["pattern"], "daily");
    assert_eq!(rule["bound"], "", "an unbounded series' canonical bound");
    assert!(
        rule["next"].is_string(),
        "an unbounded daily series advertises a next member"
    );
    assert_eq!(rule["paused_until"], Value::Null, "not paused");
    let occurrences = view["occurrences"]
        .as_array()
        .expect("occurrences is an array");
    assert_eq!(
        occurrences.len(),
        5,
        "the deterministic bound (plan D2, PREVIEW_OCCURRENCES = 5)"
    );
    for d in occurrences {
        let parsed = NaiveDate::parse_from_str(d.as_str().expect("an ISO date string"), "%Y-%m-%d");
        assert!(parsed.is_ok(), "each member is an ISO date: {d}");
    }
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// The `Until` bound ends the preview before the series does
/// (chunk-2 D2, the `schedule` fold's bound law — plan §4's
/// Until-bound leg): every listed member lies at or before the bound
/// and the list stops under the fixed window bound. The bound date
/// anchors relative to the captured now (the plan §4 date-literal
/// exception); the assertions stay structural — never a pinned date.
#[tokio::test]
async fn preview_of_an_until_bound_stops_before_the_series_does() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us3until.db");
    seed(&config, "Todo", "Water plants").await;
    let now = Utc::now();
    let through = now
        .date_naive()
        .checked_add_signed(chrono::TimeDelta::try_days(2).expect("2 days"))
        .expect("in-range date");
    repeat::repeat(
        config.clone(),
        forbidden_store(),
        set_invocation(
            "Water plants",
            repeat::PatternSpec::Daily(EveryDays::new(1).unwrap()),
            repeat::BoundSpec::Until(through),
        ),
    )
    .await
    .expect("bounded set");

    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let mut io = vec_io(&mut out, &mut err);
        dispatch_line(
            &session,
            &app,
            parse_cli(&["--json", "tasks", "repeat", "Water plants", "--preview"]),
            &mut io,
        )
        .await
    };
    app.shutdown().await;

    assert_eq!(
        code,
        0,
        "the bounded series previews honestly: {}",
        String::from_utf8_lossy(&err)
    );
    let view = one_json_line(&out);
    let through_iso = through.to_string();
    assert_eq!(
        view["rule"]["bound"],
        format!("until {through_iso}"),
        "the canonical bound form names the stop"
    );
    let occurrences = view["occurrences"]
        .as_array()
        .expect("occurrences is an array");
    assert!(
        !occurrences.is_empty(),
        "a series bounded past today still previews its members"
    );
    for d in occurrences {
        let date = NaiveDate::parse_from_str(d.as_str().expect("an ISO date string"), "%Y-%m-%d")
            .expect("an ISO date");
        assert!(
            date <= through,
            "no member past the bound: {date} > {through}"
        );
    }
    assert!(
        occurrences.len() < 5,
        "the bound stops the list under the fixed window bound: {}",
        occurrences.len()
    );
    assert_eq!(
        occurrences[0].as_str(),
        view["rule"]["next"].as_str(),
        "the receipt and the preview fold agree at the bound"
    );
}
