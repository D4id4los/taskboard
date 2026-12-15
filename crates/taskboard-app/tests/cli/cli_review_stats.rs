// SPDX-License-Identifier: AGPL-3.0-only
//! The `review` read-group journeys (US-7, the CLI read-only twins):
//! `review status` (the day-review state) and `review stats` (the
//! effort-calibration aggregates over the configured trailing windows).
//! Harness law (the `cli_boards_roster.rs` shape): structural
//! assertions only — the JSON lane is the asserted surface; help and
//! error prose never is. Seeding rides the real verbs through the
//! one-shot `dispatch` (`journal add`, `capture`, `tasks edit`,
//! `tasks done`, `track log`); the un-reviewed window's label anchors
//! to a captured `now` in the fixture calendar (never a pinned date).

use chrono::Utc;
use clap::Parser;
use serde_json::Value;

use taskboard_app::cli::{
    Cli, Command, EffortSpec, ReflectionCmd, ReviewCmd, TaskEditFlags, TasksCmd, TrackCmd,
};
use taskboard_app::commands::{CommandCtx, dispatch};

use crate::common;

use common::{disk_config, one_json_line, tempdir, vec_io};

/// Drives one `review` line through the one-shot dispatch (the
/// `IpcOrLocal` lane's local leg; no daemon serves these tempdirs);
/// returns the exit code with the stdout/stderr captures.
async fn run_review(config_path: &std::path::Path, cmd: ReviewCmd) -> (u8, Vec<u8>, Vec<u8>) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Review { cmd },
            CommandCtx {
                config_path: Some(config_path.to_owned()),
                io,
            },
        )
        .await
    };
    (code, out, err)
}

/// The calendar the verbs read: the fresh-install settings snapshot's
/// live day-start (the `00:00` default) with the device's current fixed
/// UTC offset — the same construction `status_on`/`stats_on` perform,
/// so the fixture's anchor day is the verb's latest-closed window
/// label (the D4 calendar law, mirrored).
fn fixture_calendar() -> taskboard_domain::DayCalendar {
    taskboard_domain::DayCalendar {
        day_start_time: chrono::NaiveTime::MIN,
        offset: *chrono::Local::now().offset(),
    }
}

/// Records one day reflection through the real `journal add` dispatch
/// (the entry's day label is the fixture's anchor day).
async fn journal_add(config_path: &std::path::Path, day: chrono::NaiveDate, text: &str) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Reflection {
                cmd: ReflectionCmd::Add {
                    cadence: None,
                    day: Some(day),
                    mood: None,
                    energy: None,
                    flag: Vec::new(),
                    text_words: text.split_whitespace().map(str::to_owned).collect(),
                },
            },
            CommandCtx {
                config_path: Some(config_path.to_owned()),
                io,
            },
        )
        .await
    };
    assert_eq!(code, 0, "the day reflection records");
    assert!(err.is_empty(), "the record is a success shape");
}

/// Creates one task through the real `capture` dispatch (the global
/// Inbox mints on first capture — no board/stack dance); the title is
/// the exact-title selector the later seeds use.
async fn capture_task(config_path: &std::path::Path, title: &str) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Capture {
                title: title.to_owned(),
                board: None,
            },
            CommandCtx {
                config_path: Some(config_path.to_owned()),
                io,
            },
        )
        .await
    };
    assert_eq!(code, 0, "the capture lands");
    assert!(err.is_empty(), "the capture is a success shape");
}

/// Sets the effort estimate through the real `tasks edit` dispatch
/// (bare seconds; the domain text form's mint).
async fn edit_effort(config_path: &std::path::Path, task: &str, seconds: u64) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Tasks {
                cmd: TasksCmd::Edit {
                    task: task.to_owned(),
                    flags: TaskEditFlags {
                        effort: Some(EffortSpec::Set(taskboard_domain::Effort::new(seconds))),
                        ..TaskEditFlags::default()
                    },
                },
            },
            CommandCtx {
                config_path: Some(config_path.to_owned()),
                io,
            },
        )
        .await
    };
    assert_eq!(code, 0, "the effort edit lands");
    assert!(err.is_empty(), "the edit is a success shape");
}

/// Completes one task through the real `tasks done` dispatch — the
/// done stamp lands inside both trailing windows by construction (the
/// trailing window always contains its own present).
async fn done_task(config_path: &std::path::Path, task: &str) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Tasks {
                cmd: TasksCmd::Done {
                    task: task.to_owned(),
                    undo: false,
                },
            },
            CommandCtx {
                config_path: Some(config_path.to_owned()),
                io,
            },
        )
        .await
    };
    assert_eq!(code, 0, "the completion lands");
    assert!(err.is_empty(), "the completion is a success shape");
}

/// Logs one retroactive work block through the real `track log`
/// dispatch (the block ends now; the actual side is the lifetime sum).
async fn track_log(config_path: &std::path::Path, task: &str, block: chrono::TimeDelta) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Track {
                cmd: TrackCmd::Log {
                    task: task.to_owned(),
                    for_: Some(block),
                    from: None,
                    to: None,
                    kind: None,
                },
            },
            CommandCtx {
                config_path: Some(config_path.to_owned()),
                io,
            },
        )
        .await
    };
    assert_eq!(code, 0, "the work block logs");
    assert!(err.is_empty(), "the log is a success shape");
}

/// US-7/S1 (AC-1): a recorded day reflection flips the latest closed
/// window to reviewed — `done`, the window label, and the recorded
/// entry's day, typed; the escape half is a fresh install whose
/// un-reviewed window renders due honestly (two hermetic installs).
/// The window label anchors to a captured `now` in the fixture
/// calendar, never a pinned date; the residual race (the verb's own
/// capture straddling local midnight inside one dispatch's latency) is
/// the anchored-fixture law's accepted window.
#[tokio::test]
async fn us7_s1_currently_pins_the_interim_legless_mint_labeling() {
    let calendar = fixture_calendar();
    let yesterday = calendar
        .today(Utc::now())
        .pred_opt()
        .expect("a predecessor day exists");
    let yesterday_iso = yesterday.to_string();

    // The recorded leg. DEBT PIN (the stage-1 plan D-c7 interim):
    // still pending chunk 4 — the mint stamps `at = now` and ignores
    // the `--day` leg (chunk 2 removed the payload legs and kept the
    // flag parsed but receipt-neutral; chunk 4 owns the verb's
    // window-caller contract), so a recorded entry labels TODAY on
    // the reading calendar while `review status` asks about the latest
    // CLOSED day
    // — the recorded entry does not satisfy yesterday's window, and
    // the card renders due honestly. The assertion pins the interim
    // truth; chunk 2/4 reshape it back to a satisfied card.
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us7s1.db");
    journal_add(&config_path, yesterday, "calm evening").await;
    let (code, out, err) = run_review(&config_path, ReviewCmd::Status).await;
    assert_eq!(code, 0, "the status read is a success shape");
    let status = one_json_line(&out);
    assert_eq!(
        status["done"], false,
        "the interim legless mint cannot satisfy the latest closed window"
    );
    assert_eq!(
        status["window_day"],
        yesterday_iso.as_str(),
        "the latest closed window's label"
    );
    assert!(
        status["reviewed_day"].is_null(),
        "no reviewed day when the window reads due"
    );
    assert_eq!(status["cadence"], "day", "the card's cadence word");
    let mut keys: Vec<&str> = status
        .as_object()
        .expect("the status object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec!["cadence", "done", "reviewed_day", "window_day"],
        "the four typed facts, nothing invented"
    );
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );

    // The escape half: a fresh install's un-reviewed window renders
    // due honestly.
    let fresh = tempdir();
    let (_config, fresh_path) = disk_config(fresh.path(), "us7s1-empty.db");
    let (code, out, err) = run_review(&fresh_path, ReviewCmd::Status).await;
    assert_eq!(code, 0, "the un-reviewed window is not a refusal");
    let status = one_json_line(&out);
    assert_eq!(
        status["done"], false,
        "the un-reviewed window renders due honestly"
    );
    assert_eq!(status["window_day"], yesterday_iso.as_str());
    assert!(
        status["reviewed_day"].is_null(),
        "nothing recorded on the fresh install"
    );
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// US-7/S2 (US-7/S2, W-11): the window aggregates ride the typed
/// fields — one compared completion (estimate 30m, one logged 45m work
/// block) and one unestimated tracked completion. The trailing windows
/// always contain their own present, so the done stamps are members by
/// construction; the ledger is the wider window's rows newest-first,
/// and the unestimated row's gap is the honest null. The second read
/// is byte-identical (the pure-read invariant).
#[tokio::test]
async fn us7_s2_stats_carry_the_window_aggregates() {
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us7s2.db");
    capture_task(&config_path, "compared completion").await;
    edit_effort(&config_path, "compared completion", 1800).await;
    track_log(
        &config_path,
        "compared completion",
        chrono::TimeDelta::try_minutes(45).expect("45m representable"),
    )
    .await;
    done_task(&config_path, "compared completion").await;
    capture_task(&config_path, "unestimated completion").await;
    track_log(
        &config_path,
        "unestimated completion",
        chrono::TimeDelta::try_minutes(10).expect("10m representable"),
    )
    .await;
    done_task(&config_path, "unestimated completion").await;

    let (code, out, err) = run_review(&config_path, ReviewCmd::Stats).await;
    assert_eq!(code, 0, "the stats read is a success shape");
    let stats = one_json_line(&out);
    // The compared row: actual 45m − estimate 30m = the positive gap
    // (the planning-fallacy direction); the unestimated row is the
    // named skip, never a zero.
    assert_eq!(stats["short"]["empty"], false);
    assert_eq!(stats["short"]["estimated_seconds"], 1800);
    assert_eq!(stats["short"]["actual_seconds"], 2700);
    assert_eq!(stats["short"]["gap_seconds"], 900);
    assert_eq!(stats["short"]["compared"], 1);
    assert_eq!(stats["short"]["skipped_unestimated"], 1);
    assert_eq!(stats["short"]["skipped_untracked"], 0);
    // The long window contains the short window's members by
    // construction (the same end, the earlier start); the aggregate
    // sums the compared rows only, so the unestimated member rides the
    // skip counter, never the seconds.
    assert_eq!(stats["long"]["empty"], false);
    assert_eq!(stats["long"]["estimated_seconds"], 1800);
    assert_eq!(stats["long"]["actual_seconds"], 2700);
    assert_eq!(stats["long"]["gap_seconds"], 900);
    assert_eq!(stats["long"]["compared"], 1);
    assert_eq!(stats["long"]["skipped_unestimated"], 1);
    // The configured window lengths echo (the scripting consumer's
    // bounds without recomputing them).
    assert_eq!(stats["short_days"], 7);
    assert_eq!(stats["long_days"], 30);
    // The ledger: the wider window's rows, newest completion first
    // (the fold's own order); the unestimated row carries the honest
    // nulls, the compared row the typed seconds.
    let ledger = stats["ledger"].as_array().expect("the ledger array");
    assert_eq!(ledger.len(), 2, "both completions are ledger rows");
    assert_eq!(ledger[0]["title"], "unestimated completion");
    assert_eq!(ledger[1]["title"], "compared completion");
    for row in ledger {
        assert!(row["task"].is_string(), "the task uuid is typed");
        assert!(row["completed"].is_string(), "the completion date is typed");
        assert!(row["tracked"].is_boolean(), "the tracked flag is typed");
    }
    assert!(
        ledger[0]["estimate_seconds"].is_null(),
        "unestimated: the honest null"
    );
    assert_eq!(ledger[0]["actual_seconds"], 600);
    assert!(
        ledger[0]["gap_seconds"].is_null(),
        "the gap is null when the row is not compared, never zero-counted"
    );
    assert_eq!(ledger[1]["estimate_seconds"], 1800);
    assert_eq!(ledger[1]["actual_seconds"], 2700);
    assert_eq!(ledger[1]["gap_seconds"], 900);

    let (second_code, second_out, second_err) = run_review(&config_path, ReviewCmd::Stats).await;
    assert_eq!(second_code, 0);
    assert_eq!(second_out, out, "the second read is byte-identical");
    assert_eq!(second_err, err);
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// US-7/S3 (W-10, W-11): both verbs on a fresh install render the
/// typed empty states, exit 0 — no fabricated percentages (the typed
/// window object carries exactly the seven honest fields), no
/// fabricated ledger rows.
#[tokio::test]
async fn us7_s3_empty_history_renders_typed_empties() {
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us7s3.db");
    let calendar = fixture_calendar();
    let yesterday = calendar
        .today(Utc::now())
        .pred_opt()
        .expect("a predecessor day exists")
        .to_string();

    let (code, out, err) = run_review(&config_path, ReviewCmd::Status).await;
    assert_eq!(code, 0, "the empty status is a success shape");
    let unreviewed = one_json_line(&out);
    assert_eq!(unreviewed["done"], false);
    assert_eq!(unreviewed["reviewed_day"], Value::Null);
    assert_eq!(unreviewed["window_day"], yesterday.as_str());
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );

    let (code, out, err) = run_review(&config_path, ReviewCmd::Stats).await;
    assert_eq!(code, 0, "the typed empty is a success shape");
    let stats = one_json_line(&out);
    for name in ["short", "long"] {
        let window = &stats[name];
        assert_eq!(
            window["empty"], true,
            "{name}: the empty collapse flag is honest"
        );
        assert_eq!(window["compared"], 0);
        assert_eq!(window["estimated_seconds"], 0);
        assert_eq!(window["actual_seconds"], 0);
        assert_eq!(window["gap_seconds"], 0);
        assert_eq!(window["skipped_unestimated"], 0);
        assert_eq!(window["skipped_untracked"], 0);
        let mut keys: Vec<&str> = window
            .as_object()
            .unwrap_or_else(|| panic!("{name} is a typed object"))
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            vec![
                "actual_seconds",
                "compared",
                "empty",
                "estimated_seconds",
                "gap_seconds",
                "skipped_unestimated",
                "skipped_untracked"
            ],
            "{name}: exactly the seven honest fields — no invented percentage"
        );
    }
    assert_eq!(
        stats["ledger"].as_array().expect("the ledger array").len(),
        0,
        "no fabricated ledger rows"
    );
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// The `--json` lane is exactly one typed line per verb, parsed
/// through the real clap surface (the global flag rides the top-level
/// `Cli`; the verbs themselves carry no flags).
#[tokio::test]
async fn us7_s4_review_json_is_one_typed_line() {
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us7s4.db");

    for (argv, expected) in [("status", ReviewCmd::Status), ("stats", ReviewCmd::Stats)] {
        let cli =
            Cli::try_parse_from(["taskboard", "--json", "review", argv]).expect("the argv parses");
        assert!(cli.json, "the global --json flag parses");
        assert!(
            matches!(cli.command, Some(Command::Review { cmd }) if cmd == expected),
            "the flag-less {argv} subcommand"
        );
        let (code, out, err) = run_review(&config_path, expected).await;
        assert_eq!(code, 0, "{argv}: the read is a success shape");
        // `one_json_line` asserts the exactly-one-line contract itself.
        one_json_line(&out);
        assert!(
            err.is_empty(),
            "a successful read writes nothing to the error lane"
        );
    }
}

/// The routing-table row (the dispatch plan's unit-pin mandate): both
/// `review` verbs ride the `IpcOrLocal` lane — a daemon's database
/// answers, so the facts are the serving database's (the D-TC1
/// argument); the lane table is compile-exhaustive, the pin keeps the
/// lane honest.
#[test]
fn route_pin_review_rides_the_ipc_or_local_lane() {
    use taskboard_app::commands::{IpcRoute, route_for_ipc};
    assert_eq!(
        route_for_ipc(&Command::Review {
            cmd: ReviewCmd::Status
        }),
        IpcRoute::IpcOrLocal
    );
    assert_eq!(
        route_for_ipc(&Command::Review {
            cmd: ReviewCmd::Stats
        }),
        IpcRoute::IpcOrLocal
    );
}

/// The text lane's canonical forms (the `cli_boards_roster.rs` render
/// pin's shape): the aggregate blocks speak the GUI's own
/// `review_window` phrases, the ledger's estimate column the estimate
/// of record's canonical form (`effort_phrase` — the GUI ledger's own
/// cell formatter), and the absent columns dash. Canonical data forms
/// only — the plan's harness law names these render fns assertable.
#[test]
fn review_text_lane_carries_the_canonical_forms() {
    use taskboard_app::commands::output::{
        ReviewLedgerRow, ReviewStatsView, ReviewStatusView, ReviewWindowStats,
        render_text_review_stats, render_text_review_status,
    };

    {
        let status_view = ReviewStatusView {
            done: false,
            cadence: "day".to_owned(),
            window_day: Some("2026-12-12".to_owned()),
            reviewed_day: None,
        };
        assert_eq!(
            render_text_review_status(&status_view),
            "cadence: day\nwindow: 2026-12-12\nreviewed: -",
            "the un-reviewed window: the label present, the entry's day dashed"
        );
    }

    let window = |empty: bool| ReviewWindowStats {
        estimated_seconds: if empty { 0 } else { 1800 },
        actual_seconds: if empty { 0 } else { 2700 },
        gap_seconds: if empty { 0 } else { 900 },
        compared: usize::from(!empty),
        skipped_unestimated: usize::from(!empty),
        skipped_untracked: 0,
        empty,
    };
    let stats_view = ReviewStatsView {
        short: window(false),
        long: window(true),
        short_days: 7,
        long_days: 30,
        ledger: vec![
            ReviewLedgerRow {
                task: "00000000-0000-0000-0000-0000000000a1".to_owned(),
                title: "compared".to_owned(),
                completed: "2026-12-13".to_owned(),
                estimate_seconds: Some(1800),
                actual_seconds: 2700,
                tracked: true,
                gap_seconds: Some(900),
            },
            ReviewLedgerRow {
                task: "00000000-0000-0000-0000-0000000000a2".to_owned(),
                title: "unestimated".to_owned(),
                completed: "2026-12-13".to_owned(),
                estimate_seconds: None,
                actual_seconds: 600,
                tracked: true,
                gap_seconds: None,
            },
        ],
    };
    let text = render_text_review_stats(&stats_view);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "window: 7 days", "the short block's day label");
    assert_eq!(
        lines[1], "estimated: 30m 0s",
        "the GUI's own aggregate phrase"
    );
    assert_eq!(
        lines[3], "gap: over by 15m 0s",
        "the gap's direction phrase"
    );
    assert_eq!(
        lines[4], "compared: 1 of 2 compared, 1 unestimated, 0 untracked",
        "the honest denominator line, skips named"
    );
    assert_eq!(lines[5], "window: 30 days", "the long block's day label");
    assert_eq!(
        lines[8], "gap: on target",
        "the empty aggregate's zero gap is the GUI's own phrase"
    );
    assert_eq!(
        lines[10],
        "00000000-0000-0000-0000-0000000000a1\tcompared\t2026-12-13\t30m\t45m 0s\tover by 15m 0s",
        "the compared row: the estimate of record's canonical form, the measured duration's phrase"
    );
    assert_eq!(
        lines[11], "00000000-0000-0000-0000-0000000000a2\tunestimated\t2026-12-13\t-\t10m 0s\t-",
        "the unestimated row: estimate and gap dashed, never zero-counted"
    );
}
