// SPDX-License-Identifier: AGPL-3.0-only

//! The done checkbox's hover-flag probe suite (UX-R8 chunk-5 D-8,
//! US-6/AC-1): the card's `done-hover` out property resolves and
//! reads false at rest — the model fact the house hover treatment
//! consumes (the flag, never styling text; the transition itself is
//! platform-driven, the `TouchArea`'s has-hover).

use crate::support;

use slint::ComponentHandle as _;

use support::driver::{DriverOptions, SlintDriver, advance_probe_clock};

include!(concat!(env!("OUT_DIR"), "/task_card_hover_probe.rs"));

fn run_probe(job: impl FnOnce(&TaskCardHoverProbe, &mut SlintDriver) + Send + 'static) {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        move |driver: &mut SlintDriver| {
            let window = TaskCardHoverProbe::new().expect("the probe window instantiates");
            window.show().expect("show on the testing platform");
            job(&window, driver);
        },
    );
}

/// US-6/AC-1: the flag exists, resolves through the card's checkbox
/// seam, and reads false at rest (the treatment composes on it).
#[test]
fn us6_s1_the_done_checkbox_carries_the_hover_flag() {
    run_probe(|window, _driver| {
        assert!(!window.get_hover(), "the checkbox is unhovered at rest");
    });
}

// ---- #1459: the track control's tooltip arm ------------------------
// The control arms the TooltipState global itself (the card-level
// tooltip is superseded at its rect); the armed text is the state-
// aware verb pair the a11y layer reads.

fn track_center(window: &TaskCardHoverProbe) -> (f32, f32) {
    let rect = window.global::<TrackRectFacts>();
    (
        rect.get_x() + rect.get_width() / 2.0,
        rect.get_y() + rect.get_height() / 2.0,
    )
}

fn move_pointer(window: &TaskCardHoverProbe, x: f32, y: f32) {
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(x, y),
        });
    advance_probe_clock(0);
}

/// Hovering the track control arms the tooltip; leaving disarms. The
/// armed text discriminates the two track states (the running card
/// arms the stop verb, the idle card the track verb) — structural
/// reads of the global's armed state and the pair's distinctness, no
/// prose assertions.
#[test]
fn s1_hovering_the_track_control_arms_the_state_aware_tooltip() {
    run_probe(|window, _driver| {
        // Prime the testing backend's geometry pass (the recorded
        // idiom) so the published rect is realized before the read.
        move_pointer(window, 1.0, 1.0);
        let (x, y) = track_center(window);
        move_pointer(window, x, y);
        assert!(window.get_tip_pending(), "hover arms the control's tooltip");
        let idle_text = window.get_tip_text();

        move_pointer(window, 1.0, 1.0);
        assert!(!window.get_tip_pending(), "leave disarms the tooltip");

        // The state-aware arm: the running card's verb differs from
        // the idle card's (which arm the label derives from).
        window.set_probe_track_state(TrackCardState::RunningHere);
        advance_probe_clock(0);
        move_pointer(window, x, y);
        assert!(window.get_tip_pending(), "the running card arms too");
        assert_ne!(
            window.get_tip_text(),
            idle_text,
            "the armed verb flips with the track state"
        );
        move_pointer(window, 1.0, 1.0);
        assert!(!window.get_tip_pending());
    });
}

/// US-2/S1 (#1690): `done-box` clears the anchor selection ring
/// (`padding-left: Theme.space-2`), `track-control` is vertically centred
/// inside `TaskCard`, and active titles (`Typography.body-emphasized`)
/// render larger/bolder than done titles (`Typography.caption`).
#[test]
fn us2_s1_task_card_polish_geometry_and_typography() {
    run_probe(|window, _driver| {
        move_pointer(window, 1.0, 1.0);
        // 1. Left padding clears the doubled anchor selection ring.
        assert!(
            window.get_theme_space_2() > window.get_anchor_border_width(),
            "flat Theme.space-2 left padding ({}) must clear anchor ring ({})",
            window.get_theme_space_2(),
            window.get_anchor_border_width(),
        );
        // 2. track-control is vertically centred in its TaskCard row.
        let rect = window.global::<TrackRectFacts>();
        let card_h = window.get_tc_height();
        let expected_offset = (card_h - rect.get_height()) / 2.0;
        let actual_offset = rect.get_y() - window.get_tc_y();
        assert!(
            (actual_offset - expected_offset).abs() <= 1.0,
            "track-control must be vertically centred: actual offset {actual_offset}, expected {expected_offset}"
        );
        // 3. Active title (body-emphasized) is strictly wider than done title
        //    (caption) for identical text.
        assert!(
            window.get_active_title_preferred_width() > window.get_done_title_preferred_width(),
            "active title ({}) must be emphasized over done title ({})",
            window.get_active_title_preferred_width(),
            window.get_done_title_preferred_width(),
        );
    });
}
