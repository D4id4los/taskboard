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
