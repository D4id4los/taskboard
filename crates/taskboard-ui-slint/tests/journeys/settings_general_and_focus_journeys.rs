// SPDX-License-Identifier: AGPL-3.0-only

//! General settings snapshot/edit/env-lock/busy, focus settings J-F1..J-F9, and theme/scale env-lock journeys.

use crate::journeys_support::{connector_row, items, no_rows, settle_auto_lists};
use crate::support;
use slint::ComponentHandle as _;
use slint::Model as _;
use std::collections::BTreeSet;
use support::driver::{DriverOptions, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::AppState;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::requests::{
    ApplySemantics, ReminderSink, SectionApply, SettingsFact, SettingsSnapshot,
};

// ---------------------------------------------------------------------
// The settings editor's general surface (the GUI settings editor
// chunk, J-1..J-7 of the plan's catalogue). Assertion discipline as
// everywhere: typed model properties and the typed requests that
// reached the lane boundary; label/status text is never matched.

/// The general snapshot fixture (the hand-over's shape): typed
/// editable values, the exhaustive apply map, and the read-only
/// facts. Env-locked variants clone-and-lock.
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
        "focus.enabled",
        "focus.work_mins",
        "focus.break_mins",
        "focus.chain",
        "focus.long_break_mins",
        "focus.long_break_every",
        "focus.notify",
    ] {
        // The fixture's base marks every key OnRestart so badge
        // mechanism legs can flip single keys to Live; the
        // ruling-66a trio (#1768) carries the registry's real
        // verdict — Live — because the deleted restart-caption
        // properties would otherwise lie about the conversion.
        applies.insert(
            key.to_owned(),
            if matches!(key, "reminders.sink" | "focus.enabled" | "focus.notify") {
                ApplySemantics::live()
            } else {
                ApplySemantics::on_restart("fixture")
            },
        );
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
        focus_enabled: true,
        focus_work_mins: 25,
        focus_break_mins: 5,
        focus_chain: false,
        focus_long_break_mins: 15,
        focus_long_break_every: 4,
        focus_notify: true,
        files_sync_enabled: false,
        files_sync_poll_secs: None,
        files_sync_anchor: None,
        env_overridden: BTreeSet::new(),
        facts: vec![
            SettingsFact {
                key: "app.mode",
                value: "desktop".to_owned(),
                apply: SectionApply::OnRestart,
            },
            SettingsFact {
                key: "web.token",
                value: "true".to_owned(),
                apply: SectionApply::OnRestart,
            },
            SettingsFact {
                key: "ui.stack_widths",
                value: "3".to_owned(),
                apply: SectionApply::Live,
            },
        ],
        applies,
        // The quiet class everywhere: no divergence in this fixture
        // (the roaming journeys mint their own divergence sets).
        roaming: std::collections::BTreeMap::new(),
    }
}

fn general_harness(state: AppState, snapshot: SettingsSnapshot) -> Harness {
    let settings = UiSettings {
        general: snapshot,
        ..UiSettings::default()
    };
    Harness::mount_with_settings(SlintDriver::default(), state, settings)
}

/// J-1 — the render journey: the new sections render the snapshot's
/// values (typed echoes), the read-only facts render with their apply
/// badges, and nothing dispatches at mount.
#[test]
fn the_general_sections_render_the_snapshot() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            // The typed echoes (draft-free at mount).
            assert_eq!(model().get_day_start_echo(), "05:30");
            assert_eq!(model().get_tick_echo(), "30");
            assert_eq!(model().get_before_echo(), "5m");
            assert_eq!(model().get_poll_echo(), "30");
            assert_eq!(model().get_backoff_initial_echo(), "5");
            assert_eq!(model().get_backoff_max_echo(), "300");
            assert_eq!(model().get_due_soon_echo(), "1");
            assert_eq!(
                model().get_reminders_enabled_index(),
                0,
                "On renders selected"
            );
            assert_eq!(model().get_sink_index(), 0, "auto renders selected");

            // The read-only facts render one row per fact.
            assert_eq!(model().get_facts().row_count(), 3);
            let token_row = (0..model().get_facts().row_count())
                .find_map(|i| {
                    model()
                        .get_facts()
                        .row_data(i)
                        .filter(|row| row.key == "web.token")
                })
                .expect("the token presence row renders");
            assert_eq!(token_row.value, "true", "presence, never the value");
            let widths_row = (0..model().get_facts().row_count())
                .find_map(|i| {
                    model()
                        .get_facts()
                        .row_data(i)
                        .filter(|row| row.key == "ui.stack_widths")
                })
                .expect("the fenced-subtree presence row renders");
            assert!(!widths_row.on_restart, "the fenced subtree applies live");

            // The apply facts render per editable field (J-5's
            // structural presence, pinned here for the group).
            assert!(model().get_day_start_on_restart());
            assert!(model().get_tick_on_restart());
            assert!(model().get_reminders_enabled_on_restart());
            assert!(model().get_due_soon_on_restart());

            assert!(
                harness.drain_requests().is_empty(),
                "rendering dispatches nothing"
            );
        },
    );
}

/// The apply badges render the registry's verdicts mechanically
/// (round-5 chunk 5, D-5.6): a `Live` key renders without the restart
/// badge, a justified `OnRestart` key with it — the structural
/// `on-restart` property, never label text.
#[test]
fn the_apply_badges_follow_the_registry_verdicts() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut snapshot = general_snapshot();
            snapshot
                .applies
                .insert("reminders.tick_secs".to_owned(), ApplySemantics::live());
            snapshot.applies.insert(
                "preferences.day_start_time".to_owned(),
                ApplySemantics::live(),
            );
            snapshot.applies.insert(
                "reminders.enabled".to_owned(),
                ApplySemantics::on_restart("fixture: the badge mechanism's OnRestart leg"),
            );
            let mut harness = general_harness(state, snapshot);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();
            assert!(
                !model().get_tick_on_restart(),
                "a live key carries no badge"
            );
            assert!(!model().get_day_start_on_restart());
            assert!(
                model().get_reminders_enabled_on_restart(),
                "a justified key carries it"
            );
            assert!(
                harness.drain_requests().is_empty(),
                "rendering dispatches nothing"
            );
        },
    );
}

/// J-2 — the edit round-trip (the acceptance core): a valid edit
/// commits, exactly the typed intent dispatches with the minted
/// payload, the fresh-snapshot reply re-renders the row's echo (never
/// the click), and the outcome lands Ok.
#[test]
fn the_general_edit_round_trip_routes_and_echoes_the_reply() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            // Stage the edit (per keystroke), commit on Return's seam.
            window.invoke_settings_field_edited(6, "45".into());
            assert_eq!(model().get_tick_echo(), "45", "the draft is the echo");
            window.invoke_settings_general_committed(6, "45".into());
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1, "exactly one typed intent");
            let taskboard_ui_slint::requests::UiRequest::SetReminderTick { secs, reply } =
                requests.remove(0)
            else {
                panic!("the tick intent routed");
            };
            assert_eq!(secs, 45, "the minted payload rides the lane");

            // The reply carries the fresh snapshot; the echo follows
            // the reply (the committed value), not the click.
            let mut fresh = general_snapshot();
            fresh.reminder_tick_secs = 45;
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(model().get_tick_echo(), "45");
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Ok
            );

            // The choice grammar: pick dispatches on the pick (the
            // keymap preset's rule), the reply re-renders the index.
            window.invoke_settings_reminders_picked(1);
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1);
            let taskboard_ui_slint::requests::UiRequest::SetRemindersEnabled { enabled, reply } =
                requests.remove(0)
            else {
                panic!("the toggle intent routed");
            };
            assert!(!enabled);
            let mut fresh = general_snapshot();
            fresh.reminders_enabled = false;
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(
                model().get_reminders_enabled_index(),
                1,
                "the selection echoes the replied value"
            );
            window.invoke_settings_sink_picked(2);
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetReminderSink { sink, reply } =
                requests.remove(0)
            else {
                panic!("the sink intent routed");
            };
            assert_eq!(sink, ReminderSink::Desktop);
            let mut fresh = general_snapshot();
            fresh.reminder_sink = ReminderSink::Desktop;
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(model().get_sink_index(), 2);
        },
    );
}

/// J-3 — the typed-refusal journey: an unparseable day start, a zero
/// tick, and the `initial > max` crossing refuse at the seam — no
/// request dispatches, the field's validity flavour renders the typed
/// kind, the status line renders the refusal outcome. A refused draft
/// stays visible (the typo remains under its flavour).
#[test]
fn invalid_general_commits_refuse_typed_without_routing() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            window.invoke_settings_field_edited(6, "0".into());
            window.invoke_settings_general_committed(6, "0".into());
            assert!(
                harness.drain_requests().is_empty(),
                "a refusal routes nothing"
            );
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );
            assert_eq!(
                model().get_validity_tick(),
                taskboard_ui_slint::FieldValidity::Invalid,
                "the flavour renders the typed kind"
            );

            // Unparseable day start: same shape (the draft staged
            // first — the flavour renders from the staged buffer, the
            // scale field's grammar).
            window.invoke_settings_field_edited(5, "abc".into());
            window.invoke_settings_general_committed(5, "abc".into());
            assert!(harness.drain_requests().is_empty());
            assert_eq!(
                model().get_validity_day_start(),
                taskboard_ui_slint::FieldValidity::Invalid
            );

            // The ordering rule (plan D8): initial above the committed
            // max refuses at the seam, attributed to the offending
            // field — no lane traffic.
            window.invoke_settings_field_edited(9, "400".into());
            window.invoke_settings_general_committed(9, "400".into());
            assert!(harness.drain_requests().is_empty());
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected,
                "the crossing refuses visibly at the seam (the status                  line carries it; the per-field flavour is the                  per-keystroke predicate's)"
            );
            // Symmetric: max below the committed initial.
            window.invoke_settings_field_edited(10, "3".into());
            window.invoke_settings_general_committed(10, "3".into());
            assert!(harness.drain_requests().is_empty());
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );

            // A valid commit clears the stale drafts' flavours: the
            // tick edit refused above stays in its draft; focus loss
            // discards it (the scale field's grammar).
            window.invoke_settings_general_focus_lost(6);
            assert_eq!(
                model().get_validity_tick(),
                taskboard_ui_slint::FieldValidity::Neutral,
                "the discarded draft renders neutral again"
            );
            assert_eq!(model().get_tick_echo(), "30", "the echo re-syncs");
        },
    );
}

/// T-38 (#821): the busy lane's refusal carries its typed posture —
/// a second op under a parked request renders `Rejected` with the
/// `RequestPending` detail class (the old shape was the generic
/// detail-less refusal) and the status line renders. Typed facts
/// only; the sentence text is never asserted.
#[test]
fn a_click_under_a_pending_request_refuses_with_the_busy_posture() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            // The first op routes; its reply is deliberately left
            // parked — the request lane stays pending.
            window.invoke_settings_reminders_picked(1);
            assert_eq!(harness.drain_requests().len(), 1, "the first op routed");

            // A second op under the parked request: the busy refusal
            // (typed posture, zero lane traffic).
            window.invoke_settings_sink_picked(1);
            assert!(
                harness.drain_requests().is_empty(),
                "the busy click routes nothing"
            );
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );
            assert!(
                model().get_last_error_request_pending(),
                "the typed busy posture renders"
            );
            assert_ne!(
                model().get_status_text(),
                "",
                "the status line carries the refusal"
            );
        },
    );
}

/// J-4 — the env-override journey: a key in the hand-over's env set
/// renders read-only (the env-locked fact present, the badge fact
/// pushed), and its commit is absorbed at the defence arm — nothing
/// dispatches, nothing pretends to apply.
#[test]
fn env_overridden_keys_render_locked_and_refuse_the_seam() {
    let (_fixture, state) = fixture::golden_state();
    let mut snapshot = general_snapshot();
    snapshot.env_overridden = BTreeSet::from(["reminders.tick_secs".to_owned()]);
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, snapshot);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            assert!(model().get_tick_env_locked(), "the env fact rides the row");

            // The defence in depth: even a routed commit on the
            // locked key never dispatches (the effective value cannot
            // move while the env stands).
            window.invoke_settings_general_committed(6, "45".into());
            assert!(
                harness.drain_requests().is_empty(),
                "the locked key never dispatches"
            );

            // A reply must not lift the lock: the env set is
            // hand-over state, preserved across replies.
            window.invoke_settings_general_committed(11, "7".into());
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetDueSoonDays { reply, .. } =
                requests.remove(0)
            else {
                panic!("the unlocked field routed");
            };
            let fresh = general_snapshot();
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert!(
                model().get_tick_env_locked(),
                "the reply preserved the standing env set"
            );
        },
    );
}

/// An empty Return refuses typed and dispatches nothing: the field's
/// `accepted` seam fires on Return regardless of content, and the
/// mirror's empty contract is Neutral — so an empty Return reaches the
/// commit seam where the typed mints `expect` a validated parse. The
/// refusal is the visible Rejected outcome, never a mint attempt.
#[test]
fn an_empty_return_refuses_typed_without_routing() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            // Every text seam, committed empty (the untouched field's
            // Return) and whitespace-only (the cleared field's
            // Return): no mint attempt, no lane traffic.
            for index in [5, 6, 7, 8, 9, 10, 11] {
                for text in ["", "   "] {
                    window.invoke_settings_general_committed(index, text.into());
                    assert!(
                        harness.drain_requests().is_empty(),
                        "an empty commit on field {index} routes nothing"
                    );
                    assert_eq!(
                        model().get_last_outcome(),
                        taskboard_ui_slint::SettingsOutcome::Rejected,
                        "field {index}: the empty commit refuses visibly"
                    );
                }
            }
        },
    );
}

/// J-6 — the general fields' draft lifecycle: a Return-less edit
/// never survives the surface (the scale field's §5.1 invariant,
/// extended to the new fields — the mount dies the staged buffer and
/// the echo re-renders the committed value). The insert-mask
/// engagement itself is the shared `TextField` widget's D18 machinery,
/// pinned once by the editing-facts lifecycle journey (the testing
/// backend cannot focus a settings field: the recorded
/// "a `TouchArea` click never moves focus" negative, and the fields
/// opt out of autofocus by the initial-focus contract — the plan's
/// focus/commit halves are therefore pinned at the draft seam here).
#[test]
fn a_general_return_less_edit_never_survives_the_surface() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            // Stage a Return-less edit: the draft is the echo.
            window.invoke_settings_field_edited(7, "90m".into());
            assert_eq!(model().get_before_echo(), "90m", "the draft renders");

            // The surface closes and reopens: the staged draft died.
            harness.press(ActionId::AppSettings);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            assert_eq!(
                window
                    .global::<taskboard_ui_slint::SettingsModel>()
                    .get_before_echo(),
                "5m",
                "the mount re-renders the committed echo"
            );

            // The focus-loss seam shares the grammar: a staged draft
            // dies and the echo re-syncs without any surface change.
            window.invoke_settings_field_edited(7, "2h".into());
            assert_eq!(
                window
                    .global::<taskboard_ui_slint::SettingsModel>()
                    .get_before_echo(),
                "2h"
            );
            window.invoke_settings_general_focus_lost(7);
            assert_eq!(
                window
                    .global::<taskboard_ui_slint::SettingsModel>()
                    .get_before_echo(),
                "5m",
                "the focus-loss discard re-syncs the echo"
            );
        },
    );
}

/// J-7 — the busy machine covers the new arms: an editor op in flight
/// disables the other settings ops — a second commit during the
/// flight refuses visibly and routes nothing (the D34 machine's one
/// op at a time).
#[test]
fn a_general_op_in_flight_gates_the_other_settings_ops() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            window.invoke_settings_general_committed(6, "45".into());
            assert!(model().get_busy(), "the busy gate is up");

            // A second editor commit mid-flight: visible refusal,
            // nothing routes.
            window.invoke_settings_general_committed(11, "7".into());
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );

            // The reply lands: the gate lifts, the next op routes.
            let mut lane = harness.requests_rx.lock().expect("requests lock");
            let drained: Vec<_> =
                std::iter::from_fn(|| lane.as_mut().and_then(|lane| lane.try_recv().ok()))
                    .collect();
            assert_eq!(
                drained.len(),
                1,
                "exactly the first op is in the lane — the busy gate                  routed nothing extra"
            );
            let taskboard_ui_slint::requests::UiRequest::SetReminderTick { reply, .. } =
                drained.into_iter().next().expect("the op routes")
            else {
                panic!("the tick op routes");
            };
            drop(lane);
            reply
                .send(Ok(general_snapshot()))
                .expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert!(!model().get_busy());
            window.invoke_settings_general_committed(11, "7".into());
            assert_eq!(harness.drain_requests().len(), 1, "the gate lifted");
        },
    );
}

// ---- #625: the focus settings editor's journeys (J-F1..J-F9) -----------

/// J-F1 — the render journey: the seven focus rows render the
/// snapshot's typed echoes and segmented indices, the on-restart
/// facts ride the rows, the promoted keys are absent from the facts
/// and nothing dispatches at mount.
#[test]
fn the_focus_rows_render_the_snapshot() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            assert_eq!(model().get_focus_work_echo(), "25");
            assert_eq!(model().get_focus_break_echo(), "5");
            assert_eq!(model().get_focus_long_break_echo(), "15");
            assert_eq!(model().get_focus_every_echo(), "4");
            assert_eq!(model().get_focus_enabled_index(), 0, "On renders selected");
            assert_eq!(model().get_focus_chain_index(), 1, "Off renders selected");
            assert_eq!(model().get_focus_notify_index(), 0, "On renders selected");

            // The on-restart captions' facts are pushed per row; the
            // ruling-66a trio's captions retired (#1768 — the knobs
            // apply live), so only the fixture's OnRestart rows carry
            // badges.
            assert!(model().get_focus_work_on_restart());
            assert!(model().get_focus_every_on_restart());

            // The promoted keys left the facts: a key renders exactly
            // once, never both editable and read-only (D-FS2).
            for row_index in 0..model().get_facts().row_count() {
                let row = model().get_facts().row_data(row_index).expect("row");
                assert!(
                    !row.key.starts_with("focus."),
                    "the {key} fact left the read-only list",
                    key = row.key
                );
            }

            assert!(
                harness.drain_requests().is_empty(),
                "rendering dispatches nothing"
            );
        },
    );
}

/// J-F2 — the edit round-trip: a staged edit commits on Return,
/// exactly the typed intent dispatches with the minted payload, the
/// fresh-snapshot reply re-renders the echo; a pick dispatches the
/// toggle intent and the reply re-renders the index.
#[test]
fn a_focus_edit_round_trips_and_echoes_the_reply() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            window.invoke_settings_field_edited(12, "45".into());
            assert_eq!(model().get_focus_work_echo(), "45", "the draft renders");
            window.invoke_settings_general_committed(12, "45".into());
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1, "exactly one typed intent");
            let taskboard_ui_slint::requests::UiRequest::SetFocusWorkMins { mins, reply } =
                requests.remove(0)
            else {
                panic!("the work-minutes intent routed");
            };
            assert_eq!(mins, 45, "the minted payload rides the lane");

            let mut fresh = general_snapshot();
            fresh.focus_work_mins = 45;
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(model().get_focus_work_echo(), "45");
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Ok
            );

            // The pick grammar: dispatch on the pick, the reply
            // re-renders the selection.
            window.invoke_settings_focus_enabled_picked(1);
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1);
            let taskboard_ui_slint::requests::UiRequest::SetFocusEnabled { enabled, reply } =
                requests.remove(0)
            else {
                panic!("the toggle intent routed");
            };
            assert!(!enabled);
            let mut fresh = general_snapshot();
            fresh.focus_enabled = false;
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(
                model().get_focus_enabled_index(),
                1,
                "the selection echoes the replied value"
            );
        },
    );
}

/// J-F3 — the typed-refusal journey: out-of-bounds minutes refuse at
/// the seam — the validity flavour renders Invalid, the status shows
/// the refusal outcome, zero requests dispatch, and the draft stays
/// visible under its flavour.
#[test]
fn invalid_focus_commits_refuse_typed_without_routing() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            for text in ["0", "241"] {
                window.invoke_settings_field_edited(12, text.into());
                window.invoke_settings_general_committed(12, text.into());
                assert!(
                    harness.drain_requests().is_empty(),
                    "{text}: a refusal routes nothing"
                );
                assert_eq!(
                    model().get_validity_focus_work(),
                    taskboard_ui_slint::FieldValidity::Invalid,
                    "{text}: the flavour renders the typed kind"
                );
                assert_eq!(
                    model().get_last_outcome(),
                    taskboard_ui_slint::SettingsOutcome::Rejected
                );
                assert_eq!(
                    model().get_focus_work_echo(),
                    text,
                    "{text}: the refused draft stays visible"
                );
            }

            for text in ["0", "25"] {
                window.invoke_settings_field_edited(15, text.into());
                window.invoke_settings_general_committed(15, text.into());
                assert!(
                    harness.drain_requests().is_empty(),
                    "{text}: the every bound refuses without routing"
                );
                assert_eq!(
                    model().get_validity_focus_every(),
                    taskboard_ui_slint::FieldValidity::Invalid
                );
            }

            // The discarded draft renders neutral again.
            window.invoke_settings_general_focus_lost(12);
            assert_eq!(
                model().get_validity_focus_work(),
                taskboard_ui_slint::FieldValidity::Neutral
            );
            assert_eq!(model().get_focus_work_echo(), "25", "the echo re-syncs");
        },
    );
}

/// J-F4 — the env-override journey: a focus key in the hand-over env
/// set locks its row and the commit/pick is absorbed at the defence
/// arm — nothing dispatches.
#[test]
fn env_locked_focus_rows_render_locked_and_refuse_the_seam() {
    let (_fixture, state) = fixture::golden_state();
    let mut snapshot = general_snapshot();
    snapshot.env_overridden =
        BTreeSet::from(["focus.work_mins".to_owned(), "focus.notify".to_owned()]);
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, snapshot);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            assert!(model().get_focus_work_env_locked());
            assert!(model().get_focus_notify_env_locked());
            assert!(!model().get_focus_break_env_locked());

            window.invoke_settings_general_committed(12, "45".into());
            assert!(
                harness.drain_requests().is_empty(),
                "the locked keys never dispatch"
            );
            // T-16 (#799): the refusal renders typed — the rejected
            // outcome plus the `EnvLocked` detail class, structurally.
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );
            assert!(
                model().get_last_error_env_locked(),
                "the env-locked detail class renders"
            );

            window.invoke_settings_focus_notify_picked(1);
            assert!(harness.drain_requests().is_empty());
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );
            assert!(model().get_last_error_env_locked());
        },
    );
}

/// US-6/S1 (#1512, plan D2): under a `ui.theme` env override the
/// Theme row renders its env-locked posture — the pushed property is
/// the control's disabled binding and the annotation's visibility
/// binding (the focus-enabled-env-locked grammar), so the widget path
/// is structurally unreachable. The seam-level typed refusal stays
/// #1529's (no `Field::Theme` on this branch — the recorded
/// diff-shape rule), so the inertness asserted here is the widget
/// grammar's, the same layer the sibling rows render from.
#[test]
fn us6_s1_an_env_locked_theme_row_renders_the_locked_posture() {
    let (_fixture, state) = fixture::golden_state();
    let mut snapshot = general_snapshot();
    snapshot.env_overridden = BTreeSet::from(["ui.theme".to_owned()]);
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, snapshot);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            assert!(
                model().get_theme_env_locked(),
                "the ui.theme override pushes the locked posture"
            );
            assert!(
                harness.drain_requests().is_empty(),
                "the locked posture opens with nothing routed"
            );
        },
    );
}

/// T4 (#1512, plan D2, invariant 6): the push truth table — without
/// the `ui.theme` key in `env_overridden` the Theme row's locked
/// posture stays false, so the row renders enabled and behaves
/// exactly as before the property existed.
#[test]
fn the_theme_rows_env_lock_push_follows_the_snapshot_truth_table() {
    let (_fixture, state) = fixture::golden_state();
    let snapshot = general_snapshot();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, snapshot);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            assert!(
                !window
                    .global::<taskboard_ui_slint::SettingsModel>()
                    .get_theme_env_locked(),
                "no ui.theme override, no lock"
            );
        },
    );
}

/// T6 (#1528, plan D3, invariant 6): the push truth table's other
/// half at the scale row — without the `ui.scale` key in
/// `env_overridden` the Scale row's locked posture stays false, so
/// the row renders enabled and behaves exactly as before the
/// property existed.
#[test]
fn the_scale_rows_env_lock_push_follows_the_snapshot_truth_table() {
    let (_fixture, state) = fixture::golden_state();
    let snapshot = general_snapshot();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, snapshot);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            assert!(
                !window
                    .global::<taskboard_ui_slint::SettingsModel>()
                    .get_scale_env_locked(),
                "no ui.scale override, no lock"
            );
        },
    );
}

/// T7 (#1528, plan D3): under a `ui.scale` env override the Scale
/// row renders its env-locked posture (the pushed property drives
/// the slider's `enabled`, the field's `read-only` and the
/// annotation's visibility), and a commit attempt through the seam
/// is structurally inert: the typed defence arm at
/// `apply_scale_commit` routes nothing and refuses with the
/// `EnvLocked` detail class — the same T-16 projection the sibling
/// rows render.
#[test]
fn an_env_locked_scale_row_refuses_the_commit_seam_typed() {
    let (_fixture, state) = fixture::golden_state();
    let mut snapshot = general_snapshot();
    snapshot.env_overridden = BTreeSet::from(["ui.scale".to_owned()]);
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, snapshot);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            assert!(
                model().get_scale_env_locked(),
                "the ui.scale override pushes the locked posture"
            );
            window.invoke_settings_scale_committed("2".into());
            assert!(
                harness.drain_requests().is_empty(),
                "the locked scale commit never dispatches"
            );
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );
            assert!(
                model().get_last_error_env_locked(),
                "the env-locked detail class renders"
            );
        },
    );
}

/// T-16 (#799) — the env-locked absorb's second family: the Files
/// toggle's pick refuses typed (the `EnvLocked` detail class renders)
/// and never routes; a knob pick on a locked choice row refuses the
/// same way (the sweep's representative).
#[test]
fn env_locked_files_pick_and_choice_picks_refuse_typed() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut snapshot = general_snapshot();
    snapshot.env_overridden =
        BTreeSet::from(["files_sync.enabled".to_owned(), "reminders.sink".to_owned()]);
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        general: snapshot,
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let model = || window.global::<taskboard_ui_slint::SettingsModel>();

        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
        let files_pick = items(&*harness)
            .iter()
            .position(|item| item.kind == K::Files)
            .expect("the Files row renders") as i32;
        assert!(
            items(&*harness)
                .iter()
                .find(|item| item.kind == K::Files)
                .expect("the Files row renders")
                .files_enabled_pinned,
            "the env fact rides the row"
        );
        window.invoke_settings_files_picked(files_pick, 0);
        assert!(
            harness.drain_requests().is_empty(),
            "a locked pick routes nothing"
        );
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Rejected
        );
        assert!(model().get_last_error_env_locked());

        // The choice-row representative (the sink pick — the same
        // commit-on-pick grammar as the other toggles).
        window.invoke_settings_sink_picked(1);
        assert!(harness.drain_requests().is_empty());
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Rejected
        );
        assert!(model().get_last_error_env_locked());
    });
}

/// J-F5 — the empty-Return arm at the new indices: no mint attempt,
/// no lane traffic, a visible typed refusal.
#[test]
fn an_empty_focus_return_refuses_typed_without_routing() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            for index in [12, 13, 14, 15] {
                for text in ["", "   "] {
                    window.invoke_settings_general_committed(index, text.into());
                    assert!(
                        harness.drain_requests().is_empty(),
                        "an empty commit on field {index} routes nothing"
                    );
                    assert_eq!(
                        model().get_last_outcome(),
                        taskboard_ui_slint::SettingsOutcome::Rejected,
                        "field {index}: the empty commit refuses visibly"
                    );
                }
            }
        },
    );
}

/// J-F6 — the draft lifecycle arm: a Return-less focus edit never
/// survives — focus loss re-syncs the echo to the committed value.
#[test]
fn a_focus_return_less_edit_never_survives_the_surface() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            window.invoke_settings_field_edited(12, "60".into());
            assert_eq!(model().get_focus_work_echo(), "60", "the draft renders");

            window.invoke_settings_general_focus_lost(12);
            assert_eq!(
                model().get_focus_work_echo(),
                "25",
                "the focus-loss discard re-syncs the echo"
            );

            // The mount shares the grammar: closing and reopening the
            // surface kills a staged draft.
            window.invoke_settings_field_edited(15, "8".into());
            harness.press(ActionId::AppSettings);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            assert_eq!(
                window
                    .global::<taskboard_ui_slint::SettingsModel>()
                    .get_focus_every_echo(),
                "4",
                "the mount re-renders the committed echo"
            );
        },
    );
}

/// J-F7 — the busy machine covers the focus seams: an editor op in
/// flight gates the other settings ops (one op at a time).
#[test]
fn a_focus_op_in_flight_gates_the_other_settings_ops() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            window.invoke_settings_general_committed(12, "30".into());
            assert!(model().get_busy(), "the busy gate is up");

            window.invoke_settings_general_committed(11, "7".into());
            window.invoke_settings_focus_enabled_picked(1);
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );
            let mut lane = harness.requests_rx.lock().expect("requests lock");
            let drained: Vec<_> =
                std::iter::from_fn(|| lane.as_mut().and_then(|lane| lane.try_recv().ok()))
                    .collect();
            drop(lane);
            assert_eq!(
                drained.len(),
                1,
                "exactly the first op is in the lane — the gate routed nothing extra"
            );
            let taskboard_ui_slint::requests::UiRequest::SetFocusWorkMins { reply, .. } =
                drained.into_iter().next().expect("the op routes")
            else {
                panic!("the focus op routes");
            };
            reply
                .send(Ok(general_snapshot()))
                .expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert!(!model().get_busy(), "the reply lifted the gate");
        },
    );
}

/// J-F8 — the failed-persist revert: an `Err` reply leaves the VM's
/// snapshot untouched, so the echo re-derives from the last-known-good
/// file value; the outcome renders typed; no retry loop, no stuck
/// Busy.
#[test]
fn a_failed_focus_persist_reverts_the_echo_and_shows_the_outcome() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            window.invoke_settings_general_committed(13, "10".into());
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetFocusBreakMins { reply, .. } =
                requests.remove(0)
            else {
                panic!("the break intent routed");
            };
            reply
                .send(Err(
                    taskboard_ui_slint::requests::SettingsError::PersistRejected,
                ))
                .expect("the reply lane is alive");
            harness.handle.drain_setting_replies();

            assert_eq!(
                model().get_focus_break_echo(),
                "5",
                "the failed value never sticks — the echo re-derives"
            );
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected,
                "the typed outcome renders"
            );
            assert!(!model().get_busy(), "no stuck Busy");

            // No retry loop: the next op routes normally.
            window.invoke_settings_general_committed(11, "7".into());
            assert_eq!(harness.drain_requests().len(), 1);
        },
    );
}

/// J-F9 — the commit-on-release structural pin (D-FS8): these rows
/// mount no gesture widget — per-keystroke edits dispatch zero
/// requests; only the single Return seam routes, one intent per
/// commit.
#[test]
fn focus_keystrokes_never_dispatch_until_the_commit_seam() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = general_harness(state, general_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();

            for partial in ["4", "45", "450"] {
                window.invoke_settings_field_edited(12, partial.into());
            }
            assert!(
                harness.drain_requests().is_empty(),
                "keystrokes dispatch nothing"
            );

            window.invoke_settings_general_committed(12, "45".into());
            let requests = harness.drain_requests();
            assert_eq!(
                requests.len(),
                1,
                "the single Return seam dispatches exactly one intent"
            );
            assert!(matches!(
                requests[0],
                taskboard_ui_slint::requests::UiRequest::SetFocusWorkMins { .. }
            ));
        },
    );
}
