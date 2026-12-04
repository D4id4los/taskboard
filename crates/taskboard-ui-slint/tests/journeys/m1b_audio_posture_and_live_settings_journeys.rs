// SPDX-License-Identifier: AGPL-3.0-only

//! The Medium Batch M1b journeys (the audio-posture & live-settings UX
//! plan, `2026-12-03-m1b-audio-posture-and-live-settings-ux-plan.md`):
//! the posture watch paints its three surfaces (US-61), the Test chime
//! dispatches and folds its typed outcome (US-62), and the three
//! ruling-66a toggles dispatch their existing lanes (US-63/64/65).
//! Typed edges only — chip/caption sentences are never asserted
//! (AGENTS §5); the posture lane is driven through the harness's
//! sender + the public drain seam (the delivery-health precedent).

use crate::journeys_support::{no_rows, settle_auto_lists};
use crate::support;
use slint::ComponentHandle as _;
use support::fixture;
use support::harness::Harness;
use taskboard_ui_slint::SettingsModel;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::presentation::{AudioGateReason, AudioPosture};
use taskboard_ui_slint::requests::{ChimeTestOutcome, ReminderSink, SettingsSnapshot, UiRequest};
use taskboard_ui_slint::{SettingsOutcome, View};

/// The settings journeys' preamble: Settings open, the auto-lists
/// settled, the request lane clear for the test's own demands (the
/// `settings_general_and_focus_journeys` preamble's shape).
fn open_settings(harness: &mut Harness) {
    harness.press(ActionId::AppSettings);
    settle_auto_lists(harness, no_rows);
}

/// US-61/S1: the status-bar chip follows the posture watch — hidden at
/// the healthy default (no chrome noise), visible for the gated-by-
/// sink and degraded postures, hidden again when the posture recovers.
/// Typed edges only; the kiosk cell (R-3) is the presentation fold's
/// pin, not a window journey (the desktop harness has no kiosk bit).
#[test]
fn us61_s1_audio_chip_follows_the_posture_watch() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        let window = harness.handle.window();
        assert!(
            !window.get_audio_chip_visible(),
            "the healthy default hides the chip"
        );

        // The gated-by-sink posture: the chip appears.
        harness
            .audio_tx
            .send(AudioPosture::Gated {
                reason: AudioGateReason::SinkChoice,
            })
            .expect("the watch send");
        assert!(
            harness.handle.drain_audio_posture(),
            "the drain reports the change"
        );
        assert!(
            window.get_audio_chip_visible(),
            "the gated posture shows the chip"
        );
        assert!(
            !window.get_audio_chip().is_empty(),
            "the visible chip names its posture"
        );

        // The degraded posture: the chip stays (the message swaps).
        harness
            .audio_tx
            .send(AudioPosture::Degraded)
            .expect("the watch send");
        assert!(harness.handle.drain_audio_posture());
        assert!(window.get_audio_chip_visible());

        // The recovery: the chip clears on the next drain.
        harness
            .audio_tx
            .send(AudioPosture::Enabled)
            .expect("the watch send");
        assert!(harness.handle.drain_audio_posture());
        assert!(
            !window.get_audio_chip_visible(),
            "the recovery clears the chip"
        );
    });
}

/// US-61/S2: the Settings caption row follows the posture watch —
/// absent at the healthy default, visible for every non-Enabled
/// posture, and the Test chime button's enabled gate follows (degraded
/// keeps it — the retry trigger; gated kills it).
#[test]
fn us61_s2_settings_caption_follows_the_posture_watch() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        open_settings(harness);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Settings,
            "the settings surface opened"
        );
        let window = harness.handle.window();
        let model = || window.global::<SettingsModel>();
        assert!(!model().get_audio_gated_visible(), "healthy: no caption");
        assert!(
            model().get_audio_test_chime_enabled(),
            "healthy: the button is enabled"
        );

        // The degraded posture: the caption explains, the button stays
        // enabled (it is the recovery trigger).
        harness
            .audio_tx
            .send(AudioPosture::Degraded)
            .expect("the watch send");
        harness.handle.drain_audio_posture();
        assert!(model().get_audio_gated_visible());
        assert!(!model().get_audio_note().is_empty());
        assert!(model().get_audio_test_chime_enabled());

        // The gated posture: the caption explains, the button dies
        // (nothing to test).
        harness
            .audio_tx
            .send(AudioPosture::Gated {
                reason: AudioGateReason::SinkChoice,
            })
            .expect("the watch send");
        harness.handle.drain_audio_posture();
        assert!(model().get_audio_gated_visible());
        assert!(!model().get_audio_test_chime_enabled());

        // The recovery: the caption row vanishes.
        harness
            .audio_tx
            .send(AudioPosture::Enabled)
            .expect("the watch send");
        harness.handle.drain_audio_posture();
        assert!(!model().get_audio_gated_visible());
    });
}

/// US-61/S3: the `StatusPanel`'s Audio row reports the typed posture —
/// the panel global carries the posture the drain pushed, read-only on
/// every platform (kiosk included, R-3).
#[test]
fn us61_s3_status_panel_reports_the_audio_posture() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        let window = harness.handle.window();
        let panel = window.global::<taskboard_ui_slint::StatusPanelFacts>();
        assert_eq!(
            panel.get_audio_posture(),
            taskboard_ui_slint::StatusAudioPosture::Enabled,
            "the healthy default renders enabled"
        );

        // The gated posture lands on the panel global through the
        // same drain.
        harness
            .audio_tx
            .send(AudioPosture::Gated {
                reason: AudioGateReason::Frontend,
            })
            .expect("the watch send");
        harness.handle.drain_audio_posture();
        assert_eq!(
            panel.get_audio_posture(),
            taskboard_ui_slint::StatusAudioPosture::Gated
        );

        // The degraded posture, then the recovery.
        harness
            .audio_tx
            .send(AudioPosture::Degraded)
            .expect("the watch send");
        harness.handle.drain_audio_posture();
        assert_eq!(
            panel.get_audio_posture(),
            taskboard_ui_slint::StatusAudioPosture::Degraded
        );
        harness
            .audio_tx
            .send(AudioPosture::Enabled)
            .expect("the watch send");
        harness.handle.drain_audio_posture();
        assert_eq!(
            panel.get_audio_posture(),
            taskboard_ui_slint::StatusAudioPosture::Enabled
        );
    });
}

/// US-62/S1+S2 (the paired steps' evidence): the Test chime click
/// dispatches exactly one typed request, the answered outcome folds
/// into the settings status line (Played → ok), a failing outcome
/// folds the failure posture, the gated posture disables the button
/// (no dispatch), and a successful test on a degraded path clears the
/// posture surfaces on the next drain (S2's recovery leg).
#[test]
fn us62_s1_s2_test_chime_dispatches_folds_outcome_and_recovers() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        open_settings(harness);
        let window = harness.handle.window();
        let model = || window.global::<SettingsModel>();

        // The degraded posture: the button is the retry trigger.
        harness
            .audio_tx
            .send(AudioPosture::Degraded)
            .expect("the watch send");
        harness.handle.drain_audio_posture();
        assert!(model().get_audio_test_chime_enabled());

        // The click: exactly one typed demand rides the lane (the
        // window seam is the click's own address — the adapter
        // installed `on_test_chime_clicked` over it).
        window.invoke_test_chime_clicked();
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "exactly one Test chime demand");
        let UiRequest::TestChime { reply } = requests.remove(0) else {
            panic!("the test chime intent routed");
        };

        // S1's fold: the Played outcome lands the ok posture.
        reply
            .send(ChimeTestOutcome::Played)
            .expect("the reply lane is alive");
        harness.handle.drain_chime_test();
        assert_eq!(model().get_last_outcome(), SettingsOutcome::Ok);

        // The failing outcome: the failure posture (the retry
        // cool-down re-arms app-side).
        window.invoke_test_chime_clicked();
        let mut requests = harness.drain_requests();
        let UiRequest::TestChime { reply } = requests.remove(0) else {
            panic!("the second demand routed");
        };
        reply
            .send(ChimeTestOutcome::Failed)
            .expect("the reply lane is alive");
        harness.handle.drain_chime_test();
        assert_eq!(model().get_last_outcome(), SettingsOutcome::Failed);

        // S2's recovery leg: the successful test re-publishes Enabled
        // on the posture watch — the chip, the caption, and the button
        // gate clear on the next drain, no restart.
        harness
            .audio_tx
            .send(AudioPosture::Enabled)
            .expect("the watch send");
        harness.handle.drain_audio_posture();
        assert!(!window.get_audio_chip_visible());
        assert!(!model().get_audio_gated_visible());
        assert!(model().get_audio_test_chime_enabled());

        // The gated posture disables the button (the markup gate —
        // the TextButton grammar refuses a disabled activation, the
        // widget's own tested law; the posture caption explains).
        harness
            .audio_tx
            .send(AudioPosture::Gated {
                reason: AudioGateReason::SinkChoice,
            })
            .expect("the watch send");
        harness.handle.drain_audio_posture();
        assert!(!model().get_audio_test_chime_enabled());
    });
}

/// The choice journeys' hand-over snapshot: the toggles boot On (the
/// segmented controls' selected index 0) — the dispatch journeys'
/// fixture.
fn toggles_on_snapshot() -> taskboard_ui_slint::requests::SettingsSnapshot {
    taskboard_ui_slint::requests::SettingsSnapshot {
        focus_enabled: true,
        focus_notify: true,
        ..taskboard_ui_slint::requests::SettingsSnapshot::default()
    }
}

/// US-63/S1+S2: the Focus mode toggle dispatches its existing lane in
/// both directions (the live effect is the app crate's seam — here the
/// routing + the reply echo).
#[test]
fn us63_s1_s2_focus_enabled_toggle_applies_live() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey_with_settings(
        state,
        taskboard_ui_slint::UiSettings {
            general: toggles_on_snapshot(),
            ..taskboard_ui_slint::UiSettings::default()
        },
        move |harness| {
            open_settings(harness);
            let window = harness.handle.window();
            let model = || window.global::<SettingsModel>();
            assert_eq!(model().get_focus_enabled_index(), 0, "On renders selected");

            // S2's direction first (the boot state is On): pick Off.
            window.invoke_settings_focus_enabled_picked(1);
            let mut requests = harness.drain_requests();
            let UiRequest::SetFocusEnabled { enabled, reply } = requests.remove(0) else {
                panic!("the focus-enabled intent routed");
            };
            assert!(!enabled);
            let fresh = SettingsSnapshot {
                focus_enabled: false,
                ..SettingsSnapshot::default()
            };
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(
                model().get_focus_enabled_index(),
                1,
                "the echo follows the reply"
            );

            // S1's direction: pick On — the same lane, the reverse payload.
            window.invoke_settings_focus_enabled_picked(0);
            let mut requests = harness.drain_requests();
            let UiRequest::SetFocusEnabled { enabled, reply } = requests.remove(0) else {
                panic!("the re-enable intent routed");
            };
            assert!(enabled);
            let fresh = SettingsSnapshot {
                focus_enabled: true,
                ..SettingsSnapshot::default()
            };
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(model().get_focus_enabled_index(), 0);
        },
    );
}

/// US-64/S1+S2: the Announcements toggle dispatches its existing lane
/// in both directions (the per-boundary consult is the app crate's
/// seam — here the routing + the reply echo).
#[test]
fn us64_s1_s2_focus_notify_toggle_applies_live() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey_with_settings(
        state,
        taskboard_ui_slint::UiSettings {
            general: toggles_on_snapshot(),
            ..taskboard_ui_slint::UiSettings::default()
        },
        move |harness| {
            open_settings(harness);
            let window = harness.handle.window();
            let model = || window.global::<SettingsModel>();
            assert_eq!(model().get_focus_notify_index(), 0, "On renders selected");

            // S2's direction: pick Off.
            window.invoke_settings_focus_notify_picked(1);
            let mut requests = harness.drain_requests();
            let UiRequest::SetFocusNotify { enabled, reply } = requests.remove(0) else {
                panic!("the focus-notify intent routed");
            };
            assert!(!enabled);
            let fresh = SettingsSnapshot {
                focus_notify: false,
                ..SettingsSnapshot::default()
            };
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(
                model().get_focus_notify_index(),
                1,
                "the echo follows the reply"
            );

            // S1's direction: pick On.
            window.invoke_settings_focus_notify_picked(0);
            let mut requests = harness.drain_requests();
            let UiRequest::SetFocusNotify { enabled, reply } = requests.remove(0) else {
                panic!("the re-enable intent routed");
            };
            assert!(enabled);
            let fresh = SettingsSnapshot {
                focus_notify: true,
                ..SettingsSnapshot::default()
            };
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(model().get_focus_notify_index(), 0);
        },
    );
}

/// US-65/S1+S2: the Notifier pick reroutes its lane in both
/// directions, the reply echoes the index, and the app-side
/// re-adjudication (the posture watch) is the seam the posture
/// journeys pin — the UI half proves the routing + echo.
#[test]
fn us65_s1_s2_sink_pick_reroutes_and_readjudicates() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        open_settings(harness);
        let window = harness.handle.window();
        let model = || window.global::<SettingsModel>();
        assert_eq!(model().get_sink_index(), 0, "Auto renders selected");

        // S1: pick Desktop.
        window.invoke_settings_sink_picked(2);
        let mut requests = harness.drain_requests();
        let UiRequest::SetReminderSink { sink, reply } = requests.remove(0) else {
            panic!("the sink intent routed");
        };
        assert_eq!(sink, ReminderSink::Desktop);
        let fresh = SettingsSnapshot {
            reminder_sink: ReminderSink::Desktop,
            ..SettingsSnapshot::default()
        };
        reply.send(Ok(fresh)).expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert_eq!(model().get_sink_index(), 2, "the echo follows the reply");

        // S2: pick Log — the app-side posture re-adjudicates to
        // Gated { SinkChoice } (the chip appears per US-61/S1's
        // watch journey); the UI half proves the routing + echo.
        window.invoke_settings_sink_picked(1);
        let mut requests = harness.drain_requests();
        let UiRequest::SetReminderSink { sink, reply } = requests.remove(0) else {
            panic!("the log pick routed");
        };
        assert_eq!(sink, ReminderSink::Log);
        let fresh = SettingsSnapshot {
            reminder_sink: ReminderSink::Log,
            ..SettingsSnapshot::default()
        };
        reply.send(Ok(fresh)).expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert_eq!(model().get_sink_index(), 1);
    });
}
