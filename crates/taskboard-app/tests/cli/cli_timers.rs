// SPDX-License-Identifier: AGPL-3.0-only
//! T-series: the `timers` verb family over hermetic standalone
//! tempdirs (no wiremock — a standalone core performs no network I/O).
//! One invocation is a full boot/work/shutdown "process"; durability is
//! proven across invocations on one db. Receipts are asserted as typed
//! values; error kinds via `error_kind()`, never message text.

use std::sync::Arc;

use chrono::Utc;
use clap::Parser;

use taskboard_app::cli::{Cli, Command, TimersCmd};
use taskboard_app::commands::output::{TimerAddReceipt, TimerCancelReceipt, TimersList};
use taskboard_app::commands::timers::{self, TimersInvocation};
use taskboard_app::commands::{BasicSession, CommandError, CommandIo, dispatch_line};
use taskboard_app::config::AppConfig;
use taskboard_domain::{
    AdhocAlarmId, AdhocWhen, CommandOutcome, Insistence, ReminderRef, StateCommand,
};

use crate::common;

use common::{
    booted_app, forbidden_store, one_json_line, session_pair, standalone_config, tempdir, vec_io,
    wait_until,
};

/// The `timers list` payload over a fresh boot (the persistence read).
async fn list(config: &AppConfig) -> TimersList {
    timers::list(config.clone(), forbidden_store())
        .await
        .expect("list boots")
}

/// T1: `timers add --in` stamps the fire instant from the engine clock
/// (`fire_at` is state truth, not an input echo), the receipt names the
/// fresh alarm, and a fresh boot's `list` sees it (durable).
#[tokio::test]
async fn t1_add_in_stamps_and_persists() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "t1.db");
    let before = chrono::Utc::now();
    let receipt: TimerAddReceipt = match timers::collapse(TimersCmd::Add {
        timer_label: "steep the tea".into(),
        in_: Some(chrono::TimeDelta::try_minutes(30).unwrap()),
        at: None,
        insistence: None,
    })
    .expect("one invocation")
    {
        TimersInvocation::Add {
            label,
            when,
            insistence,
        } => timers::add(config.clone(), forbidden_store(), &label, when, insistence)
            .await
            .expect("add boots"),
        _ => panic!("collapse yields the add"),
    };
    let now = chrono::Utc::now();
    assert_eq!(receipt.label, "steep the tea");
    assert!(
        receipt.fire_at - chrono::TimeDelta::try_minutes(30).unwrap() >= before
            && receipt.fire_at - chrono::TimeDelta::try_minutes(30).unwrap() <= now,
        "fire_at = (boot-clock) now + 30m, stamped inside [before, now]"
    );

    let rows = list(&config).await.timers;
    assert_eq!(rows.len(), 1, "durable across a fresh boot");
    assert_eq!(rows[0].alarm_id, receipt.alarm_id);
    assert_eq!(rows[0].fire_at, receipt.fire_at);
    assert_eq!(rows[0].effective_at, receipt.fire_at, "no chain yet");
    assert!(!rows[0].overdue, "future alarm is not overdue");
    assert!(rows[0].remaining.is_some(), "remaining time is positive");
}

/// T2: `--at` accepts the three grammars — an RFC-3339 instant is
/// verbatim; a bare `HH:MM` resolves host-local and rolls to tomorrow
/// when already past (strictly future); `YYYY-MM-DD` resolves to that
/// date's host-local midnight.
#[tokio::test]
async fn t2_at_grammars() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "t2.db");

    // (a) RFC-3339 verbatim.
    let receipt = run_add(&config, "rfc", &["--at", "2027-01-15T09:30:00Z"]).await;
    assert_eq!(
        receipt.fire_at,
        chrono::DateTime::parse_from_rfc3339("2027-01-15T09:30:00Z")
            .expect("rfc3339")
            .with_timezone(&Utc),
        "rfc3339 is verbatim"
    );

    // (b) HH:MM host-local, rolled forward when already past: the
    // typed wall clock is the requested time and the resolved day is
    // today or tomorrow relative to a pre-parse capture — the
    // production resolver reads after `before`, so a midnight step
    // mid-parse can only pick the successor (docs/testing_strategy.org
    // §6.2; no format-string text, no pinned date).
    let before = chrono::Local::now();
    let receipt = run_add(&config, "time", &["--at", "09:30"]).await;
    let local: chrono::DateTime<chrono::Local> = receipt.fire_at.into();
    assert_eq!(
        local.time(),
        chrono::NaiveTime::from_hms_opt(9, 30, 0).expect("09:30"),
        "the local wall clock is the requested time"
    );
    let today = before.date_naive();
    let tomorrow = today.succ_opt().expect("a date has a successor");
    assert!(
        today == local.date_naive() || tomorrow == local.date_naive(),
        "the rolled day is today or tomorrow relative to the pre-parse capture"
    );

    // (c) YYYY-MM-DD host-local midnight: the local date matches and
    // the wall clock is 00:00.
    let receipt = run_add(&config, "date", &["--at", "2030-03-01"]).await;
    let local: chrono::DateTime<chrono::Local> = receipt.fire_at.into();
    assert_eq!(local.format("%Y-%m-%d").to_string(), "2030-03-01");
    assert_eq!(local.format("%H:%M").to_string(), "00:00");
}

/// Runs one `timers add --at …` through the real clap parse and the
/// one-shot lane, returning the receipt.
async fn run_add(config: &AppConfig, label: &str, args: &[&str]) -> TimerAddReceipt {
    let mut cmdline = vec!["taskboard", "timers", "add", label];
    cmdline.extend_from_slice(args);
    let cli = Cli::try_parse_from(&cmdline).expect("the flag grammar accepts the value");
    let Some(Command::Timers { cmd }) = cli.command else {
        panic!("the argv selects the timers group");
    };
    match timers::collapse(cmd).expect("add collapses") {
        TimersInvocation::Add {
            label,
            when,
            insistence,
        } => timers::add(config.clone(), forbidden_store(), &label, when, insistence)
            .await
            .expect("add boots"),
        _ => panic!("the argv selects add"),
    }
}

/// T3: `list` orders rows canonically `(fire_at, id)` and is a pure
/// read (empty on a fresh db).
#[tokio::test]
async fn t3_list_empty_then_canonical_order() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "t3.db");
    assert_eq!(list(&config).await.timers.len(), 0, "fresh db is empty");

    let a = run_add(&config, "later", &["--in", "2h"]).await;
    let b = run_add(&config, "sooner", &["--in", "10m"]).await;
    let rows = list(&config).await.timers;
    assert_eq!(
        rows.iter().map(|r| r.alarm_id.as_str()).collect::<Vec<_>>(),
        vec![b.alarm_id, a.alarm_id],
        "canonical (fire_at, id) order, not insertion order"
    );
}

/// T4: cancel resolves all three selector kinds; a repeat is the typed
/// unknown-alarm refusal (terminal-by-deletion); ambiguous prefixes
/// refuse with the candidates; the receipt projects the pre-execute
/// row.
#[tokio::test]
async fn t4_cancel_selectors_and_typed_refusals() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "t4.db");
    let a = run_add(&config, "unique-tea", &["--in", "1h"]).await;
    let b = run_add(&config, "unique-toast", &["--in", "2h"]).await;

    // (a) full uuid.
    let receipt = run_cancel(&config, &a.alarm_id).await.expect("uuid hit");
    assert_eq!(receipt.alarm_id, a.alarm_id);
    assert_eq!(receipt.label, "unique-tea");
    // The repeat is terminal-by-deletion: typed unknown.
    let err = run_cancel(&config, &a.alarm_id)
        .await
        .expect_err("a repeat targets nothing");
    assert!(matches!(err, CommandError::UnknownAdhocAlarm(_)));

    // (b) unique ≥8-char uuid prefix.
    let prefix = b.alarm_id[..8].to_owned();
    let receipt = run_cancel(&config, &prefix).await.expect("prefix hit");
    assert_eq!(receipt.alarm_id, b.alarm_id);

    // (c) case-folded label prefix.
    let c = run_add(&config, "Water the plants", &["--in", "3h"]).await;
    let receipt = run_cancel(&config, "water THE").await.expect("label hit");
    assert_eq!(receipt.alarm_id, c.alarm_id);

    assert!(list(&config).await.timers.is_empty(), "all cancelled");
}

async fn run_cancel(
    config: &AppConfig,
    selector: &str,
) -> Result<TimerCancelReceipt, CommandError> {
    timers::cancel(config.clone(), forbidden_store(), selector).await
}

/// T5: ambiguous selectors refuse typed with the candidates; misses are
/// the unknown-alarm kind.
#[tokio::test]
async fn t5_selector_errors_keep_their_kinds() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "t5.db");
    let a = run_add(&config, "tea early", &["--in", "1h"]).await;
    let b = run_add(&config, "tea late", &["--in", "2h"]).await;

    // Same 8-char prefix is unlikely, but same label prefix "tea" hits
    // both: ambiguous with candidates.
    let err = timers::cancel(config.clone(), forbidden_store(), "tea")
        .await
        .expect_err("two labels share the prefix");
    let CommandError::AmbiguousAdhocAlarm { candidates } = err else {
        panic!("the shared prefix is typed ambiguous");
    };
    assert_eq!(candidates.len(), 2);
    assert!(candidates.contains(&a.alarm_id) && candidates.contains(&b.alarm_id));

    let err = timers::cancel(config.clone(), forbidden_store(), "nope")
        .await
        .expect_err("a miss");
    assert!(matches!(err, CommandError::UnknownAdhocAlarm(sel) if sel == "nope"));
}

/// T6: the clap rules — exactly one of `--in`/`--at`; a malformed
/// `--at` is a usage error (exit 2), never a boot.
#[test]
fn t6_clap_mode_and_value_rules() {
    // Both flags: usage error.
    let both = Cli::try_parse_from([
        "taskboard",
        "timers",
        "add",
        "tea",
        "--in",
        "10m",
        "--at",
        "09:30",
    ]);
    assert!(both.is_err(), "in/at conflict");

    // Neither: usage error (the required group).
    let neither = Cli::try_parse_from(["taskboard", "timers", "add", "tea"]);
    assert!(neither.is_err(), "one of --in/--at is required");

    // Garbage --at: usage error.
    let garbage = Cli::try_parse_from(["taskboard", "timers", "add", "tea", "--at", "soonish"]);
    assert!(garbage.is_err(), "the grammar rejects the value");
}

/// T7: the session lane routes the timers verbs over the `*_on` seams
/// (no boot churn between lines).
#[tokio::test]
async fn t7_session_lane_routes_timers() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "t7.db");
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

    let mut out = Vec::new();
    let mut err = Vec::new();
    {
        let mut io = CommandIo {
            out: &mut out,
            err: &mut err,
            json: true,
        };
        for (cmd, expected) in [
            (
                TimersCmd::Add {
                    timer_label: "tea".into(),
                    in_: Some(chrono::TimeDelta::try_minutes(5).unwrap()),
                    at: None,
                    insistence: None,
                },
                0,
            ),
            (TimersCmd::List {}, 0),
            (
                TimersCmd::Cancel {
                    selector: "tea".into(),
                },
                0,
            ),
            // The repeat is terminal-by-deletion: typed refusal, the
            // typed-error exit code (the same table the reminders use).
            (
                TimersCmd::Cancel {
                    selector: "tea".into(),
                },
                1,
            ),
        ] {
            let code = dispatch_line(&session, &app, Command::Timers { cmd }, &mut io).await;
            assert_eq!(code, expected, "stderr: {}", String::from_utf8_lossy(&err));
        }
    }
    app.shutdown().await;

    // Three stdout JSON lanes (add, list, cancel); the refusal is an
    // error envelope on stderr, typed, not stdout text.
    let lines: Vec<&[u8]> = out
        .split(|b| *b == b'\n')
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(lines.len(), 3);
    let stderr_text = String::from_utf8_lossy(&err);
    assert!(stderr_text.contains("\"unknown-adhoc-alarm\""));
}

/// T-insistence: `--insistence alarm` rides the clap parse, the receipt
/// carries the level (read back from the alarms map), and the list row
/// exposes it; the omitted flag folds `Normal`.
#[tokio::test]
async fn t_add_insistence_receipt_and_list_row_carry_the_level() {
    use taskboard_domain::Insistence;
    let dir = tempdir();
    let config = standalone_config(dir.path(), "insist.db");

    let receipt = run_add(
        &config,
        "loud tea",
        &["--in", "2m", "--insistence", "alarm"],
    )
    .await;
    assert_eq!(receipt.insistence, Insistence::Alarm);
    let rows = list(&config).await.timers;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].alarm_id, receipt.alarm_id);
    assert_eq!(rows[0].insistence, Insistence::Alarm);

    let receipt = run_add(&config, "quiet tea", &["--in", "2m"]).await;
    assert_eq!(receipt.insistence, Insistence::Normal);
}

/// The timers render family's structural pins (#1229): one line per
/// timer row (plus the empty family's line), single-line receipts,
/// and the branch fields (insistence, label) must surface.
#[test]
fn timers_render_arity_and_distinguishment() {
    use taskboard_app::commands::output::{
        TimerAddReceipt, TimerCancelReceipt, TimerRow, TimersList,
    };
    use taskboard_domain::Insistence;

    let stamp = chrono::Utc::now();
    let row = |id: &str, label: &str, insistence: Insistence| TimerRow {
        alarm_id: id.to_owned(),
        label: label.to_owned(),
        fire_at: stamp,
        effective_at: stamp,
        overdue: false,
        remaining: None,
        insistence,
    };
    let list = |timers: Vec<TimerRow>| timers::render_text_list(&TimersList { timers });
    assert_eq!(
        list(vec![
            row("a1", "tea", Insistence::Normal),
            row("a2", "call", Insistence::Alarm)
        ])
        .split('\n')
        .count(),
        2,
        "one line per timer"
    );
    assert_eq!(
        list(Vec::new()).split('\n').count(),
        1,
        "the empty family renders its own line"
    );
    assert_ne!(
        list(vec![row("a1", "tea", Insistence::Normal)]),
        list(vec![row("a1", "tea", Insistence::Alarm)]),
        "the insistence branch must surface"
    );

    let add = |insistence: Insistence| {
        timers::render_text_add(&TimerAddReceipt {
            alarm_id: "a1".to_owned(),
            label: "tea".to_owned(),
            fire_at: stamp,
            insistence,
        })
    };
    assert_eq!(add(Insistence::Normal).split('\n').count(), 1);
    assert_ne!(add(Insistence::Normal), add(Insistence::Alarm));

    let cancel = |label: &str| {
        timers::render_text_cancel(&TimerCancelReceipt {
            alarm_id: "a1".to_owned(),
            label: label.to_owned(),
        })
    };
    assert_eq!(cancel("tea").split('\n').count(), 1);
    assert_ne!(cancel("tea"), cancel("call"), "the label must surface");
}

/// Runs one `timers occurrences` argv through the real clap surface and
/// the session lane (`dispatch_line`), so the test exercises the same
/// route a user's terminal line takes.
async fn run_occurrences(
    session: &BasicSession,
    app: &taskboard_app::App,
    io: &mut CommandIo<'_>,
) -> u8 {
    let cli = Cli::try_parse_from(["taskboard", "timers", "occurrences"])
        .expect("the flag-less verb parses");
    let Some(Command::Timers { cmd }) = cli.command else {
        panic!("the argv selects the timers group");
    };
    dispatch_line(session, app, Command::Timers { cmd }, io).await
}

/// Seeds one past-due standalone alarm through the real engine command
/// and waits for the engine's tick batch to record its delivery — the
/// awaiting fact is the state actor's, never hand-minted. `now` is the
/// test's single captured instant; the fire stamp anchors one minute
/// before it (the clock-seam law: relative oracle, anchored fixture).
/// The engine's immediate-wake law delivers a past-due create without
/// any fixed wait.
async fn seed_past_due_alarm(
    app: &taskboard_app::App,
    label: &str,
    now: chrono::DateTime<chrono::Utc>,
    insistence: Insistence,
) -> AdhocAlarmId {
    let outcome = app
        .engine
        .execute(StateCommand::CreateAdhocAlarm {
            label: label.to_owned(),
            when: AdhocWhen::At(now - chrono::TimeDelta::try_minutes(1).expect("1m")),
            insistence,
        })
        .await
        .expect("the create executes");
    let CommandOutcome::AdhocAlarmCreated { alarm } = outcome else {
        panic!("the create names the minted alarm");
    };
    let reminder = ReminderRef::Adhoc(alarm);
    wait_until(
        || {
            app.engine
                .shared_state()
                .load()
                .reminders
                .deliveries
                .iter()
                .any(|d| d.reminder == reminder)
        },
        "the engine tick records the past-due alarm's delivery",
    )
    .await;
    alarm
}

/// US-6/S1 (W-8): an alarm-insistent alarm the engine tick delivered
/// surfaces as exactly one awaiting row — the alarm id, the window's
/// reminder ref, the delivered occurrence, the carried title, the
/// insistence — and the normal-insistence control seeded alongside is
/// absent (the window's own filter rides the projection, not a copy).
/// The text lane renders one line for the one row. Exit 0 on both lanes.
#[tokio::test]
async fn us6_s1_occurrences_lists_the_awaiting_rows() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us6-s1.db");
    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);
    let now = Utc::now();
    let alarm_id = seed_past_due_alarm(&app, "steep the tea", now, Insistence::Alarm).await;
    seed_past_due_alarm(&app, "quiet tea", now, Insistence::Normal).await;

    // The delivered receipt is the occurrence oracle: state truth the
    // engine stamped, anchored to the captured `now`.
    let delivered = {
        let state = app.engine.shared_state().load_full();
        state
            .reminders
            .deliveries
            .iter()
            .find(|d| d.reminder == ReminderRef::Adhoc(alarm_id))
            .map(|d| d.occurrence)
            .expect("the delivery waited for above")
    };

    let mut out = Vec::new();
    let mut err = Vec::new();
    {
        let mut io = vec_io(&mut out, &mut err);
        assert_eq!(run_occurrences(&session, &app, &mut io).await, 0);
    }
    let payload = one_json_line(&out);
    let rows = payload["occurrences"]
        .as_array()
        .expect("the typed occurrences array");
    assert_eq!(
        rows.len(),
        1,
        "the alarm-insistent row only — the Normal control never surfaces"
    );
    let row = &rows[0];
    assert_eq!(row["alarm_id"], alarm_id.as_uuid().to_string());
    assert_eq!(row["title"], "steep the tea");
    assert_eq!(row["insistence"], "alarm");
    let fired = chrono::DateTime::parse_from_rfc3339(row["occurrence"].as_str().expect("rfc3339"))
        .expect("parseable occurrence")
        .with_timezone(&Utc);
    assert_eq!(
        fired, delivered,
        "the fire instant is the delivered receipt's"
    );
    assert_eq!(
        row["reminder"]["Adhoc"],
        alarm_id.as_uuid().to_string(),
        "the window's ack-verb reminder ref rides verbatim"
    );

    // Text lane: line arity only — prose is never asserted.
    let mut text_out = Vec::new();
    let mut text_err = Vec::new();
    {
        let mut io = CommandIo {
            out: &mut text_out,
            err: &mut text_err,
            json: false,
        };
        assert_eq!(run_occurrences(&session, &app, &mut io).await, 0);
    }
    assert_eq!(text_err, [] as [u8; 0]);
    assert_eq!(
        String::from_utf8_lossy(&text_out).lines().count(),
        1,
        "one line for the one awaiting row"
    );
    app.shutdown().await;
}

/// US-6/S2: nothing awaiting on a fresh boot — the typed empty payload
/// under `--json` and the honest one-line empty in the text lane, exit
/// 0 on both. An empty window is the success shape.
#[tokio::test]
async fn us6_s2_empty_awaiting_set_is_a_typed_empty() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us6-s2.db");
    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);

    let mut out = Vec::new();
    let mut err = Vec::new();
    {
        let mut io = vec_io(&mut out, &mut err);
        assert_eq!(run_occurrences(&session, &app, &mut io).await, 0);
    }
    let payload = one_json_line(&out);
    assert_eq!(
        payload["occurrences"]
            .as_array()
            .expect("the typed occurrences array")
            .len(),
        0,
        "the empty set is typed, not a note or a null"
    );

    let mut text_out = Vec::new();
    let mut text_err = Vec::new();
    {
        let mut io = CommandIo {
            out: &mut text_out,
            err: &mut text_err,
            json: false,
        };
        assert_eq!(run_occurrences(&session, &app, &mut io).await, 0);
    }
    assert_eq!(text_err, [] as [u8; 0]);
    assert_eq!(
        String::from_utf8_lossy(&text_out).lines().count(),
        1,
        "the empty family renders its own single line"
    );
    app.shutdown().await;
}

/// US-6/S3: the display-only invariant — the second `--json` read is
/// byte-identical to the first, and the whole published `AppState` is
/// equal across the reads: no delivery, dismissal, journal entry, or
/// `last_updated` stamp moved, because the read dispatches nothing.
#[tokio::test]
async fn us6_s3_second_read_is_identical_and_the_journal_untouched() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "us6-s3.db");
    let app = booted_app(&config, dir.path()).await;
    let session = session_pair(&config);
    seed_past_due_alarm(&app, "steep the tea", Utc::now(), Insistence::Alarm).await;

    let mut first = Vec::new();
    let mut first_err = Vec::new();
    {
        let mut io = vec_io(&mut first, &mut first_err);
        assert_eq!(run_occurrences(&session, &app, &mut io).await, 0);
    }
    let state_after_first = app.engine.shared_state().load_full();

    let mut second = Vec::new();
    let mut second_err = Vec::new();
    {
        let mut io = vec_io(&mut second, &mut second_err);
        assert_eq!(run_occurrences(&session, &app, &mut io).await, 0);
    }
    let state_after_second = app.engine.shared_state().load_full();

    assert_eq!(first, second, "byte-identical JSON reads");
    assert_eq!(
        String::from_utf8_lossy(&first).lines().count(),
        1,
        "one JSON line per read"
    );
    assert_eq!(
        *state_after_first, *state_after_second,
        "whole-state equality — nothing was recorded between the reads"
    );
    app.shutdown().await;
}
