// SPDX-License-Identifier: AGPL-3.0-only

//! The M2c option-switcher chrome journeys (UX plan
//! `.artifacts/plans/2026-12-04-m2c-option-switcher-chrome-ux-plan.md`,
//! #1708, stage 2's claimed rows US-90/91/92): the segmented control's
//! re-chromed presentation re-verified through the real surface — the
//! pre-round dispatch grammar unchanged (US-90/S2, US-91/S2), the
//! disabled swallow re-verified through the chrome change (US-90/S4,
//! US-91/S3), and the ruled geometry folding over the kiosk/desktop
//! scales and the live palette push (US-92/S1–S3). The chrome's own
//! token facts live in the widget probes
//! (`widget_framework_probe_tests.rs::us90_s1`/`us90_s3`/`us91_s1`);
//! this suite drives the mounted app.

use crate::journeys_support::{no_rows, settle_auto_lists, tab_to};
use crate::support;

use slint::ComponentHandle as _;
use support::driver::{Element, JourneyDriver as _};
use support::fixture;
use support::harness::{Harness, run_journey, run_journey_with_settings};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::requests::UiRequest;
use taskboard_ui_slint::{UiScale, UiSettings, View};

/// The toolbar switcher's segment stop for `label`.
///
/// The a11y address; the label's non-radio twins (captions, cards)
/// never carry the `RadioButton` role.
fn segmented_radio(harness: &Harness, label: &str) -> Element {
    harness
        .driver
        .find_all_by_label(label)
        .into_iter()
        .find(support::driver::Element::is_radio_button)
        .unwrap_or_else(|| panic!("the {label:?} segment's radio stop renders"))
}

/// The switcher's row-inset fold (US-92's law): the realized segment
/// row starts one scaled focus-ring-width inside the radio group's box
/// (`2px * base-scale`) and every segment rect stays inside that inset
/// row — the geometry the re-baselined scale-axis goldens pin on the
/// pixel tier.
fn assert_switcher_inset_fold(harness: &Harness, inset: f32) {
    let group = harness
        .driver
        .find_by_label("View")
        .expect("the toolbar switcher's radio group renders");
    let (gx, gy, gw, gh) = {
        let pos = group.absolute_position();
        let size = group.size();
        (pos.x, pos.y, size.width, size.height)
    };
    assert!(
        gw > 0.0 && gh > 0.0,
        "precondition: the group element realizes a box"
    );
    let near = |a: f32, b: f32| (a - b).abs() < 0.5;
    for label in ["Board", "Today"] {
        let radio = segmented_radio(harness, label);
        let pos = radio.absolute_position();
        let size = radio.size();
        if label == "Board" {
            // The first slot: the exact realized inset origin.
            assert!(
                near(pos.x, gx + inset),
                "the segment row folds one scaled focus-ring-width inside the group's \
                 left edge (x {}, expected {})",
                pos.x,
                gx + inset
            );
        }
        assert!(
            pos.y >= gy + inset - 0.5 && pos.y + size.height <= gy + gh - inset + 0.5,
            "{label}: the segment rect stays inside the inset row vertically"
        );
        assert!(
            pos.x >= gx + inset - 0.5 && pos.x + size.width <= gx + gw - inset + 0.5,
            "{label}: the segment rect stays inside the inset row horizontally"
        );
    }
}

/// US-90/S2 (W-4): the pointer pick still routes the exact pre-round
/// view switch — the toolbar's Today/Board segments dispatch the same
/// `NavFocusBoard`/`ViewToday` actions the keyboard uses, the echo
/// follows the pick, and no engine command joins the ride (zero-delta,
/// a presentation round).
#[test]
fn us90_s2_pointer_pick_still_dispatches_existing_command() {
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the mount escapes to the board (the switcher's Board segment lit)"
        );

        segmented_radio(harness, "Today").invoke_default_action();
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Today,
            "the Today pick routes the pre-round ViewToday switch"
        );
        assert_eq!(
            harness.handle.window().get_switcher_index(),
            1,
            "the echo follows"
        );
        harness.assert_commands(&[]);

        segmented_radio(harness, "Board").invoke_default_action();
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the Board pick routes the pre-round NavFocusBoard switch"
        );
        assert_eq!(
            harness.handle.window().get_switcher_index(),
            0,
            "the echo follows"
        );
        harness.assert_commands(&[]);
    });
}

/// US-90/S4 (W-3): a disabled segment renders dimmed (the a11y
/// enabled=false state — the dimmed label tone itself is the widget
/// probes' colour seam) and its pick is swallowed with zero
/// dispatches (the settings Backend picker's `segment-enabled`
/// mount, r2 D32).
#[test]
fn us90_s4_disabled_segment_renders_dimmed_and_swallows_pick() {
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);

        let standalone = segmented_radio(harness, "Standalone");
        assert_eq!(
            standalone.accessible_enabled(),
            Some(false),
            "the disabled segment renders the a11y disabled state"
        );
        standalone.invoke_default_action();
        harness.driver.advance_time(0);
        assert!(
            harness.drain_requests().is_empty(),
            "the disabled segment's pick is swallowed"
        );
        harness.assert_commands(&[]);
        assert!(
            !segmented_radio(harness, "Standalone").is_checked(),
            "the pick moved no selection"
        );
    });
}

/// US-91/S2 (W-6): `Return` and `Space` pick the focused segment — the
/// `RadioStop` raw-key half, re-verified through the chrome change on
/// the settings keymap picker (the segmented mount whose chain leaves
/// `Return`/`Space` unbound, so the strokes reach the focused stop; on
/// view chains the app's capture layer binds both strokes, the
/// recorded reason this journey speaks through the settings surface).
#[test]
fn us91_s2_return_space_picks_focused_segment() {
    use taskboard_ui_slint::keymap::Preset;

    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);

        tab_to(&mut *harness, "Emacs");
        harness.stroke(parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        let requests = harness.drain_requests();
        assert!(
            matches!(
                requests.as_slice(),
                [UiRequest::SetKeymapPreset {
                    preset: Preset::Emacs,
                    ..
                }]
            ),
            "Return picks the focused segment: {requests:?}"
        );
        drop(requests);
        harness.handle.drain_setting_replies();
        harness.assert_commands(&[]);

        tab_to(&mut *harness, "Vi");
        harness.stroke(parse("Space").expect("Space parses"));
        harness.driver.advance_time(0);
        let requests = harness.drain_requests();
        assert!(
            matches!(
                requests.as_slice(),
                [UiRequest::SetKeymapPreset {
                    preset: Preset::Vi,
                    ..
                }]
            ),
            "Space picks the focused segment: {requests:?}"
        );
        drop(requests);
        harness.handle.drain_setting_replies();
        harness.assert_commands(&[]);
    });
}

/// US-91/S3 (W-7): the focused disabled segment absorbs the
/// activation stroke — `Return` and `Space` both route zero dispatches
/// (the r2 D32 pick gate re-verified through the chrome change).
#[test]
fn us91_s3_disabled_focused_segment_swallows_activation() {
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);

        tab_to(&mut *harness, "Standalone");
        assert_eq!(
            segmented_radio(harness, "Standalone").accessible_enabled(),
            Some(false),
            "the focused stop is the disabled segment"
        );
        for key in ["Return", "Space"] {
            harness.stroke(parse(key).expect("the stroke parses"));
            harness.driver.advance_time(0);
            assert!(
                harness.drain_requests().is_empty(),
                "{key} on the focused disabled segment routes no request"
            );
            harness.assert_commands(&[]);
        }
    });
}

/// US-92/S1 (W-8): at the kiosk base-scale (0.5) the ruled geometry
/// folds — every chrome dimension scales over `base-scale`, the
/// segment row still starts one scaled focus-ring-width inside the
/// ring (1px at 0.5).
#[test]
fn us92_s1_half_scale_geometry_folds_and_golden_holds() {
    let (_fixture, state) = fixture::golden_state();
    let settings = UiSettings {
        scale: UiScale::new(0.5).expect("valid"),
        ..UiSettings::default()
    };
    run_journey_with_settings(state, settings, move |harness| {
        assert_switcher_inset_fold(harness, 1.0);
    });
}

/// US-92/S2 (W-9): the same recipe folds at the desktop 3.0 scale
/// (6px ring, 6px inset) — the 3.0-axis goldens hold on the pixel
/// tier.
#[test]
fn us92_s2_triple_scale_geometry_folds_and_golden_holds() {
    let (_fixture, state) = fixture::golden_state();
    let settings = UiSettings {
        scale: UiScale::new(3.0).expect("valid"),
        ..UiSettings::default()
    };
    run_journey_with_settings(state, settings, move |harness| {
        assert_switcher_inset_fold(harness, 6.0);
    });
}

/// US-92/S3 (W-10): the light palette rides the settings picker's
/// existing `SetTheme` request — the selection fill token becomes the
/// white island, the track the light sunken grey; switching back
/// restores the dark values byte-identically (the push is total).
#[test]
fn us92_s3_light_palette_pair_and_live_switch() {
    use taskboard_ui_slint::palette::{Palette, ThemeName};

    // The generated getters return slint `Color`s; the byte-splitting
    // shifts are exact (masked palette words).
    let color = |rgb: u32| {
        #[allow(clippy::cast_possible_truncation)]
        slint::Color::from_rgb_u8(
            ((rgb >> 16) & 0xff) as u8,
            ((rgb >> 8) & 0xff) as u8,
            (rgb & 0xff) as u8,
        )
    };
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        let window = harness.handle.window();
        let theme = || window.global::<taskboard_ui_slint::Theme>();

        // Mount: the dark pair (the D-1 numbers' dark leg).
        assert_eq!(
            theme().get_surface_sunken(),
            color(Palette::DARK.surface_sunken)
        );
        assert_eq!(
            theme().get_selection_fill(),
            color(Palette::DARK.selection_fill)
        );

        // Pick Light: the palette live-applies on the pick (D4), one
        // typed request rides.
        window.invoke_settings_theme_picked(1);
        assert_eq!(
            theme().get_surface_sunken(),
            color(Palette::LIGHT.surface_sunken),
            "the live push swaps the track to the light sunken grey"
        );
        assert_eq!(
            theme().get_selection_fill(),
            color(Palette::LIGHT.selection_fill),
            "the live push swaps the selection fill to the white island"
        );
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "one SetTheme per pick");
        let UiRequest::SetTheme {
            theme: chosen,
            reply,
        } = requests.remove(0)
        else {
            panic!("the theme request routed");
        };
        assert_eq!(chosen, ThemeName::LIGHT, "the choice rides typed");
        reply.send(Ok(())).expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        harness.driver.advance_time(0);

        // Switch back: the push is total — the dark values restore.
        window.invoke_settings_theme_picked(0);
        assert_eq!(
            theme().get_surface_sunken(),
            color(Palette::DARK.surface_sunken)
        );
        assert_eq!(
            theme().get_selection_fill(),
            color(Palette::DARK.selection_fill)
        );
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "one SetTheme per pick");
        let UiRequest::SetTheme { reply, .. } = requests.remove(0) else {
            panic!("the second theme request routed");
        };
        reply.send(Ok(())).expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        harness.driver.advance_time(0);
    });
}
