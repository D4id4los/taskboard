// SPDX-License-Identifier: AGPL-3.0-only

//! Batch 3b alarm, Wayland, focus & settings polish UX journeys (the
//! accepted UX journey plan's §8-nominated evidence file):
//! - US-59 (#1406, ruling 29b): the concentration overlay mounts on
//!   `ModalDialogHost` with the visible scrim; the scrim click and
//!   Escape close with zero commands; the dismissal grammar is
//!   exactly today's.
//!
//! (US-57's journeys live in `settings_surface_journeys.rs`; US-55's
//! and US-56's in `tests/probes/alarm_window_{drag,placement}_tests.rs`;
//! US-60's and US-61's join this file with their commits.)

include!(concat!(env!("OUT_DIR"), "/focus_overlay_host_probe.rs"));

use crate::support;
use support::driver::{DriverOptions, JourneyDriver as _};
use support::fixture;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;

// -- US-59: the overlay speaks the dialog grammar (#1406) -------------

/// US-59/S1 (#1406 AC-3's scrim fact + the host mount): the host's
/// `scrim-color` observation seam reads the `Theme.scrim` token while
/// the overlay is open — the typed seam, never pixels — and the walk
/// mask arms with the host's `walk-stops: 1` (the migration's
/// idempotence with the composition's own ritual).
#[test]
fn us59_s1_overlay_mounts_on_the_host_with_the_scrim() {
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let window = FocusOverlayHostProbe::new()
                .expect("the probe window instantiates on the testing backend");
            window.show().expect("show on the testing platform");
            support::driver::advance_probe_clock(0);

            assert!(
                window.get_mask_extent() == 1,
                "the host armed the walk mask with its one walk stop"
            );
            assert_eq!(
                window.get_scrim_color(),
                window.get_theme_scrim(),
                "the dismissal layer paints the scrim token"
            );
            // The realized panel: the host's panel law produced real
            // geometry (the migration's pixel-equal placement claim,
            // typed as non-degenerate facts).
            assert!(window.get_panel_width() > 0.0);
            assert!(window.get_panel_height() > 0.0);
        },
    );
}

/// US-59/S2 (#1406 AC-2): a click on the scrim (outside the panel)
/// closes the overlay through the host's dismissal layer — the
/// retired backdrop's exact callback — with zero commands.
#[test]
fn us59_s2_scrim_click_closes_the_overlay() {
    let (_fixture, state) = focus_enabled_state_bound();
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_focus_overlay_open(),
            "the overlay opened"
        );

        // The scrim corner: the centered panel never reaches the
        // window's top-left region.
        harness.driver.click_at(10.0, 10.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_focus_overlay_open(),
            "the scrim click closed the overlay"
        );
        harness.assert_commands(&[]);
    });
}

/// US-59/S3 (#1406 AC-1, the standing reachability re-proven on the
/// new mount): a raw Escape closes the overlay with zero commands —
/// the host carries no key handlers, the root capture layer routes.
#[test]
fn us59_s3_escape_closes_the_overlay_with_zero_commands() {
    let (_fixture, state) = focus_enabled_state_bound();
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_focus_overlay_open());

        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_focus_overlay_open(),
            "raw Escape closed the overlay"
        );
        harness.assert_commands(&[]);
    });
}

/// The focus fixture bound for the harness journeys (the fixture
/// tuple flattened; the golden fixture's board carries the focus
/// session's live entry).
fn focus_enabled_state_bound() -> (support::fixture::Fixture, taskboard_domain::AppState) {
    let (fx, mut state) = fixture::golden_state();
    let timing = taskboard_domain::focus::FocusTiming::try_new(
        chrono::TimeDelta::minutes(25),
        chrono::TimeDelta::minutes(5),
        chrono::TimeDelta::minutes(15),
        4,
    )
    .expect("positive timings");
    state.settings = taskboard_domain::SettingsSnapshot {
        focus_enabled: true,
        focus: Some(timing),
        ..taskboard_domain::SettingsSnapshot::default()
    };
    (fx, state)
}
