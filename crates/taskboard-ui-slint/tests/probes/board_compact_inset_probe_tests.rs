// SPDX-License-Identifier: AGPL-3.0-only

//! The board compact leg's window-edge inset suite (#1910): the real
//! `BoardLayout` in the compact regime at two content scales. The
//! operator's ruling on record (#1910, 2026-12-13): the leg's rail,
//! cards, ghost and bar slot must not paint flush against the window
//! edges — one `Theme.space-3` gutter per edge, the #2052
//! viewport-gutter rule carried to the compact leg (the legs are
//! mutually exclusive `if` arms, so the inset never stacks with the
//! regular leg's viewport gutter). Typed length assertions only — no
//! pixel, text or image oracles.

use crate::support;

use support::driver::{DriverOptions, advance_probe_clock, find_all_by_id_on};

include!(concat!(env!("OUT_DIR"), "/board_compact_inset_probe.rs"));

/// The compact fixture: ONE stack with ONE task and a one-segment
/// bar model — the switcher row, the selected column's card row and
/// the add-task ghost all mount, and the compact leg's
/// `dropdown-at: 0` override makes the bar's dropdown field the
/// visible switcher control with a single segment.
fn mount_compact_fixture(window: &BoardCompactInsetProbe) {
    let column = StackColumnModel {
        title: "c".into(),
        tasks: slint::ModelRc::from(std::rc::Rc::new(slint::VecModel::from(vec![
            TaskCardModel {
                title: "task-0".into(),
                ..Default::default()
            },
        ]))),
        // The compact leg's viewport rides the padded leg's own width
        // (no resolved-width consumption); the field is regular-leg
        // input — a truthful value, never a sentinel.
        width_px: 576.0,
        ..Default::default()
    };
    window.set_stacks(slint::ModelRc::from(std::rc::Rc::new(
        slint::VecModel::from(vec![column]),
    )));
    let bar = BoardBarModel {
        segments: slint::ModelRc::from(std::rc::Rc::new(slint::VecModel::from(vec![
            BoardSegmentModel {
                title: "b".into(),
                ..Default::default()
            },
        ]))),
        selected: 0,
        rows: slint::ModelRc::from(std::rc::Rc::new(slint::VecModel::from(vec![DropdownRow {
            label: "b".into(),
            selected: true,
            ..Default::default()
        }]))),
        ..Default::default()
    };
    window.set_board_bar(bar);
}

/// Drives one arm: the pushed compact fact (the global push — the
/// mapping itself keeps its own unit + proptest coverage) and the
/// arm's content scale, over a 600×900 window (the compact golden
/// cells' width; every 600 px-window cell is compact at every base
/// scale — the breakpoint mapping is unscaled).
fn run_arm(scale: f32, job: impl FnOnce(&BoardCompactInsetProbe) + Send + 'static) {
    support::driver::run(
        DriverOptions {
            headless_renderer: false,
        },
        move |_driver| {
            let window = BoardCompactInsetProbe::new().expect("the probe window instantiates");
            window.global::<Theme>().set_base_scale(scale);
            window
                .global::<Responsive>()
                .set_current_breakpoint(Breakpoint::Compact);
            mount_compact_fixture(&window);
            window.show().expect("show on the testing platform");
            window
                .window()
                .set_size(slint::LogicalSize::new(600.0, 900.0));
            advance_probe_clock(0);
            job(&window);
        },
    );
}

/// A compact-leg child's window box as `(x, width)` — the inset pins
/// read the pair against the window's 600-px width. The compact
/// fixture mounts exactly one instance of each queried id.
fn leg_child_box(window: &BoardCompactInsetProbe, id: &str) -> (f32, f32) {
    let elements = find_all_by_id_on(window, id);
    assert_eq!(elements.len(), 1, "{id} mounts exactly once");
    let element = &elements[0];
    (element.absolute_position().x, element.size().width)
}

/// The ruling's rung (#1910): the compact nav rail — the stack
/// switcher row — insets off the left window edge by one
/// `Theme.space-3` (12 px at the arm's base scale; the suite's
/// window-edge constants are hardcoded — the `us76_s1` precedent).
#[test]
fn the_compact_nav_rail_insets_off_the_left_window_edge() {
    run_arm(1.0, |window| {
        let (switcher_x, _) = leg_child_box(window, "BoardLayout::switcher");
        assert!(
            switcher_x >= 12.0,
            "the compact switcher carries the left window gutter \
             (switcher x = {switcher_x}, Theme.space-3 = 12 px)"
        );
    });
}

/// The rail's right twin: the switcher row stops one `Theme.space-3`
/// short of the right window edge.
#[test]
fn the_compact_nav_rail_insets_off_the_right_window_edge() {
    run_arm(1.0, |window| {
        let (switcher_x, switcher_w) = leg_child_box(window, "BoardLayout::switcher");
        assert!(
            switcher_x + switcher_w <= 600.0 - 12.0,
            "the compact switcher carries the right window gutter \
             (switcher right edge = {}, window = 600 px)",
            switcher_x + switcher_w
        );
    });
}

/// The kiosk-scale twin (the issue's `board-0.5-600` cell): the
/// inset scales with the content scale — one `Theme.space-3` at
/// scale 0.5 is 6 window px per edge.
#[test]
fn the_compact_nav_rail_keeps_its_inset_at_half_scale() {
    run_arm(0.5, |window| {
        let (switcher_x, switcher_w) = leg_child_box(window, "BoardLayout::switcher");
        assert!(
            switcher_x >= 6.0,
            "the half-scale compact switcher carries the left window \
             gutter (switcher x = {switcher_x}, Theme.space-3 × 0.5 = 6 px)"
        );
        assert!(
            switcher_x + switcher_w <= 600.0 - 6.0,
            "the half-scale compact switcher carries the right window \
             gutter (switcher right edge = {}, window = 600 px)",
            switcher_x + switcher_w
        );
    });
}

/// The re-measure's finding (the issue's runs #3/#4): the compact
/// task card's fill spans the full window width — the card row (the
/// drag wrapper the card fills) must inset off BOTH edges.
#[test]
fn the_compact_cards_inset_off_both_window_edges() {
    run_arm(1.0, |window| {
        let (card_x, card_w) = leg_child_box(window, "BoardLayout::compact-drag");
        assert!(
            card_x >= 12.0,
            "the compact card row carries the left window gutter \
             (card x = {card_x}, Theme.space-3 = 12 px)"
        );
        assert!(
            card_x + card_w <= 600.0 - 12.0,
            "the compact card row carries the right window gutter \
             (card right edge = {}, window = 600 px)",
            card_x + card_w
        );
    });
}

/// The ghost and the bar slot share the inset: the add-task ghost
/// and the bar's dropdown field (whose own `space-1` forward offset
/// rides INSIDE the slot — the field keeps its 4-px-forward posture
/// relative to the rail line) both stop one `Theme.space-3` short of
/// the edges.
#[test]
fn the_compact_ghost_and_bar_slot_inset_off_both_window_edges() {
    run_arm(1.0, |window| {
        for id in ["BoardLayout::add-task-compact", "BoardBar::bar-dd"] {
            let (x, w) = leg_child_box(window, id);
            assert!(
                x >= 12.0,
                "{id} carries the left window gutter \
                 (x = {x}, Theme.space-3 = 12 px)"
            );
            assert!(
                x + w <= 600.0 - 12.0,
                "{id} carries the right window gutter \
                 (right edge = {}, window = 600 px)",
                x + w
            );
        }
    });
}

/// The at-rest identity guard (the `columns_seek` `first_x == 12.0`
/// precedent): the ruled inset is EXACTLY one `Theme.space-3` at the
/// arm's base scale — the rail renders at window x = 12. Any future
/// edit that shifts the at-rest rail origin turns this red.
#[test]
#[allow(clippy::float_cmp)] // the at-rest identity is exact by design
fn the_compact_leg_keeps_its_at_rest_rail_origin() {
    run_arm(1.0, |window| {
        let (switcher_x, _) = leg_child_box(window, "BoardLayout::switcher");
        assert!(
            switcher_x == 12.0,
            "the compact rail's at-rest origin is exactly one space-3 \
             (switcher x = {switcher_x})"
        );
    });
}
