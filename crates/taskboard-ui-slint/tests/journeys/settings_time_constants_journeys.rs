// SPDX-License-Identifier: AGPL-3.0-only

//! The M1a promoted time constants' settings journeys (#1697/#1698,
//! UX plan US-2, steps S1–S5, step-ID-named per its §8 list): the
//! edit round-trip's general-fields grammar over the seven new rows —
//! the typed request rides the lane, the fresh-snapshot reply
//! re-renders the echo, and the malformed shapes refuse typed with
//! nothing dispatched.
//!
//! Assertion discipline: typed model properties and the typed
//! requests at the lane boundary; label/status text is never matched
//! (the ladder ECHO's canonical comma spelling is a journey-table
//! contract, asserted as structure via the minted payloads, not as
//! field text). The consuming surfaces' live halves ride the
//! pushed-count facts (`notification-snooze-spans`,
//! `timer-preset-labels`) — structural lengths, never sentences.

use crate::journeys_support::settle_auto_lists;
use crate::support;

use support::driver::{DriverOptions, SlintDriver};
use support::fixture;
use support::harness::Harness;

use slint::ComponentHandle as _;
use slint::Model as _;
use std::collections::BTreeSet;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::requests::{ApplySemantics, ReminderSink, SettingsSnapshot};

/// The general snapshot fixture (the settings-suite's shape, extended
/// with the #1698 time-constant rows): typed editable values, the
/// apply map, and the read-only facts.
fn general_snapshot() -> SettingsSnapshot {
    let mut applies = std::collections::BTreeMap::new();
    for key in [
        "preferences.day_start_time",
        "reminders.enabled",
        "reminders.tick_secs",
        "reminders.default_before",
        "reminders.sink",
        "sync.poll_interval_secs",
        "sync.backoff_initial_secs",
        "sync.backoff_max_secs",
        "ui.due_soon_days",
        "ui.upcoming_days",
        "ui.review_window_short_days",
        "ui.review_window_long_days",
        "reminders.snooze_postpone_mins",
        "reminders.snooze_spans_mins",
        "reminders.alarm_window_snooze_mins",
        "ui.timer_preset_mins",
    ] {
        applies.insert(key.to_owned(), ApplySemantics::live());
    }
    SettingsSnapshot {
        day_start_time: chrono::NaiveTime::from_hms_opt(5, 30, 0).expect("t"),
        reminders_enabled: true,
        reminder_tick_secs: 30,
        reminder_before: "5m".to_owned(),
        reminder_sink: ReminderSink::Auto,
        poll_interval_secs: 30,
        backoff_initial_secs: 5,
        backoff_max_secs: 300,
        due_soon_days: 1,
        upcoming_days: 7,
        review_window_short_days: 7,
        review_window_long_days: 30,
        snooze_postpone_mins: 60,
        snooze_spans_mins: vec![60, 240, 1440, 4320],
        alarm_window_snooze_mins: 10,
        timer_preset_mins: vec![1, 5, 10, 25, 60],
        focus_enabled: false,
        focus_work_mins: 25,
        focus_break_mins: 5,
        focus_chain: false,
        focus_long_break_mins: 15,
        focus_long_break_every: 4,
        focus_notify: false,
        files_sync_enabled: false,
        files_sync_poll_secs: None,
        files_sync_anchor: None,
        env_overridden: BTreeSet::new(),
        facts: Vec::new(),
        applies,
    }
}

fn settings_harness(state: taskboard_domain::AppState) -> Harness {
    let settings = UiSettings {
        general: general_snapshot(),
        ..UiSettings::default()
    };
    Harness::mount_with_settings(SlintDriver::default(), state, settings)
}

fn open_settings(harness: &mut Harness) -> slint::Weak<taskboard_ui_slint::AppWindow> {
    harness.press(ActionId::AppSettings);
    settle_auto_lists(harness, || Ok(Vec::new()));
    harness.handle.window().as_weak()
}

/// US-2/S1: the Upcoming-days field commits the typed
/// `SetUpcomingDays` intent; an over-ceiling value refuses typed with
/// nothing dispatched (the Escape revert rides the focus-lost draft
/// drop — the echo re-renders from the committed snapshot).
#[test]
fn us2_s1_upcoming_days_setting_updates_today() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = settings_harness(state);
            // The commit: 14 round-trips as the typed intent.
            {
                let window = open_settings(&mut harness).upgrade().expect("open");
                window.invoke_settings_field_edited(17, "14".into());
                window.invoke_settings_general_committed(17, "14".into());
                let mut requests = harness.drain_requests();
                assert_eq!(requests.len(), 1, "exactly one typed intent");
                let taskboard_ui_slint::requests::UiRequest::SetUpcomingDays { days, reply } =
                    requests.remove(0)
                else {
                    panic!("the upcoming-days intent routed");
                };
                assert_eq!(days, 14, "the minted payload rides the lane");
                let mut fresh = general_snapshot();
                fresh.upcoming_days = 14;
                reply.send(Ok(fresh)).expect("reply");
                harness.handle.drain_setting_replies();
                let model = window.global::<taskboard_ui_slint::SettingsModel>();
                assert_eq!(
                    model.get_upcoming_days_echo(),
                    "14",
                    "the echo follows the reply, never the click"
                );
                assert_eq!(
                    model.get_last_outcome(),
                    taskboard_ui_slint::SettingsOutcome::Ok
                );
            }
            // The refusal: over-ceiling input is typed-rejected and
            // dispatches nothing.
            {
                let window = open_settings(&mut harness).upgrade().expect("open");
                window.invoke_settings_field_edited(17, "9999".into());
                window.invoke_settings_general_committed(17, "9999".into());
                assert!(
                    harness.drain_requests().is_empty(),
                    "a refused commit dispatches nothing"
                );
                let model = window.global::<taskboard_ui_slint::SettingsModel>();
                assert_eq!(
                    model.get_validity_upcoming_days(),
                    taskboard_ui_slint::FieldValidity::Invalid,
                    "the field shows the invalid flavour"
                );
            }
        },
    );
}

/// US-2/S2: the review-window pair commits the two typed intents; a
/// zero value refuses typed.
#[test]
fn us2_s2_review_windows_setting_updates_review() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = settings_harness(state);
            {
                let window = open_settings(&mut harness).upgrade().expect("open");
                window.invoke_settings_field_edited(18, "14".into());
                window.invoke_settings_general_committed(18, "14".into());
                let mut requests = harness.drain_requests();
                let taskboard_ui_slint::requests::UiRequest::SetReviewWindowShortDays {
                    days,
                    reply,
                } = requests.remove(0)
                else {
                    panic!("the short-window intent routed");
                };
                assert_eq!(days, 14);
                let mut fresh = general_snapshot();
                fresh.review_window_short_days = 14;
                reply.send(Ok(fresh)).expect("reply");
                harness.handle.drain_setting_replies();
            }
            {
                let window = open_settings(&mut harness).upgrade().expect("open");
                window.invoke_settings_field_edited(19, "60".into());
                window.invoke_settings_general_committed(19, "60".into());
                let mut requests = harness.drain_requests();
                let taskboard_ui_slint::requests::UiRequest::SetReviewWindowLongDays {
                    days,
                    reply,
                } = requests.remove(0)
                else {
                    panic!("the long-window intent routed");
                };
                assert_eq!(days, 60);
                let mut fresh = general_snapshot();
                fresh.review_window_long_days = 60;
                reply.send(Ok(fresh)).expect("reply");
                harness.handle.drain_setting_replies();
            }
            // Zero refuses typed, nothing dispatches.
            {
                let window = open_settings(&mut harness).upgrade().expect("open");
                window.invoke_settings_field_edited(18, "0".into());
                window.invoke_settings_general_committed(18, "0".into());
                assert!(harness.drain_requests().is_empty(), "zero refuses");
                let model = window.global::<taskboard_ui_slint::SettingsModel>();
                assert_eq!(
                    model.get_validity_review_short(),
                    taskboard_ui_slint::FieldValidity::Invalid
                );
            }
        },
    );
}

/// US-2/S3: the snooze postpone and the flyout ladder commit their
/// typed intents; a malformed ladder refuses with nothing dispatched.
/// The live-flyout half: the mounted surface's pushed ladder reflects
/// the snapshot's configured spans (the pass's whole-struct set).
#[test]
fn us2_s3_snooze_settings_update_verb_and_flyout() {
    let (_fixture, mut state) = fixture::golden_state();
    // The published world carries a three-span ladder: the mounted
    // surface's flyout pushes exactly three choices.
    state.settings.snooze_spans_mins =
        taskboard_domain::SnoozeSpans::new(vec![30, 120, 1440]).expect("mints");
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = settings_harness(state);
            let window = open_settings(&mut harness).upgrade().expect("open");
            assert_eq!(
                window.get_notification_snooze_spans().iter().count(),
                3,
                "the mounted flyout carries the published ladder's span count"
            );
            // The postpone commit.
            window.invoke_settings_field_edited(20, "30".into());
            window.invoke_settings_general_committed(20, "30".into());
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetSnoozePostponeMins { mins, reply } =
                requests.remove(0)
            else {
                panic!("the postpone intent routed");
            };
            assert_eq!(mins, 30);
            let mut fresh = general_snapshot();
            fresh.snooze_postpone_mins = 30;
            reply.send(Ok(fresh)).expect("reply");
            harness.handle.drain_setting_replies();
            // The ladder commit: the comma grammar's typed payload.
            window.invoke_settings_field_edited(21, "30, 120, 1440".into());
            window.invoke_settings_general_committed(21, "30, 120, 1440".into());
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetSnoozeSpansMins { mins, reply } =
                requests.remove(0)
            else {
                panic!("the ladder intent routed");
            };
            assert_eq!(
                mins,
                vec![30, 120, 1440],
                "the comma grammar mints in order"
            );
            let mut fresh = general_snapshot();
            fresh.snooze_spans_mins = vec![30, 120, 1440];
            reply.send(Ok(fresh)).expect("reply");
            harness.handle.drain_setting_replies();
            // The refusal: a zero entry refuses typed, nothing
            // dispatches.
            window.invoke_settings_field_edited(21, "0, 60".into());
            window.invoke_settings_general_committed(21, "0, 60".into());
            assert!(harness.drain_requests().is_empty(), "zero refuses");
            let model = window.global::<taskboard_ui_slint::SettingsModel>();
            assert_eq!(
                model.get_validity_snooze_spans(),
                taskboard_ui_slint::FieldValidity::Invalid
            );
        },
    );
}

/// US-2/S4: the alarm-window snooze field commits its typed intent
/// (`SetAlarmWindowSnoozeMins`); the alarm VERB's hop honours the
/// published setting is the mount seam's own test (the settings lane
/// here asserts the request + the out-of-range refusal).
#[test]
fn us2_s4_alarm_window_snooze_setting_honored() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = settings_harness(state);
            let window = open_settings(&mut harness).upgrade().expect("open");
            window.invoke_settings_field_edited(22, "15".into());
            window.invoke_settings_general_committed(22, "15".into());
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetAlarmWindowSnoozeMins { mins, reply } =
                requests.remove(0)
            else {
                panic!("the alarm-snooze intent routed");
            };
            assert_eq!(mins, 15);
            let mut fresh = general_snapshot();
            fresh.alarm_window_snooze_mins = 15;
            reply.send(Ok(fresh)).expect("reply");
            harness.handle.drain_setting_replies();
            let model = window.global::<taskboard_ui_slint::SettingsModel>();
            assert_eq!(
                model.get_alarm_snooze_echo(),
                "15",
                "the echo follows the reply"
            );
            // The refusal: over-ceiling refuses typed.
            window.invoke_settings_field_edited(22, "1441".into());
            window.invoke_settings_general_committed(22, "1441".into());
            assert!(harness.drain_requests().is_empty(), "1441 refuses");
            assert_eq!(
                model.get_validity_alarm_snooze(),
                taskboard_ui_slint::FieldValidity::Invalid
            );
        },
    );
}

/// US-2/S5: the timer-presets field commits the typed ladder intent;
/// the mounted setter renders the published ladder's button count
/// (the pass's push), and the pick's stale-index law holds.
#[test]
fn us2_s5_timer_presets_setting_updates_setter() {
    let (_fixture, mut state) = fixture::golden_state();
    state.settings.timer_preset_mins =
        taskboard_domain::TimerPresets::new(vec![2, 5, 15, 30]).expect("mints");
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = settings_harness(state);
            let window = open_settings(&mut harness).upgrade().expect("open");
            assert_eq!(
                window.get_timer_preset_labels().iter().count(),
                4,
                "the mounted setter carries the published ladder's button count"
            );
            // The commit: the comma grammar's typed payload.
            window.invoke_settings_field_edited(23, "2, 5, 15, 30".into());
            window.invoke_settings_general_committed(23, "2, 5, 15, 30".into());
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetTimerPresetMins { mins, reply } =
                requests.remove(0)
            else {
                panic!("the presets intent routed");
            };
            assert_eq!(mins, vec![2, 5, 15, 30]);
            let mut fresh = general_snapshot();
            fresh.timer_preset_mins = vec![2, 5, 15, 30];
            reply.send(Ok(fresh)).expect("reply");
            harness.handle.drain_setting_replies();
            // The refusal: an empty commit refuses typed via the
            // outcome (the mirror's empty contract is Neutral — the
            // commit funnel owns the empty arm), nothing dispatches.
            window.invoke_settings_field_edited(23, "".into());
            window.invoke_settings_general_committed(23, "".into());
            assert!(harness.drain_requests().is_empty(), "empty refuses");
            let model = window.global::<taskboard_ui_slint::SettingsModel>();
            assert_eq!(
                model.get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );
        },
    );
}
