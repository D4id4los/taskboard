// SPDX-License-Identifier: AGPL-3.0-only

//! The board-level dead-zone click-out probe suite (#1546, UX plan W-2):
//! mounts the real `BoardLayout` with zero stacks so W-1
//! (`dead-zone-click-out-viewport`) is unmounted and W-2
//! (`dead-zone-click-out`) is the sole dead-zone `TouchArea`.
//!
//! Because `text-flow-focus-lost` only increments its own counter and
//! never closes `flow-open`, `dead-zone-clicks` isolates W-2's hit
//! delivery, flow-gating, and z-order contract even when the empty-board
//! stack-create `TextField` is mounted. Typed counters and element
//! geometry only — no text oracles, no sleeps.

use crate::support;

use slint::ComponentHandle as _;
use support::driver::{
    DriverOptions, Element, advance_probe_clock, centre, find_all_by_id_on, find_all_by_label_on,
    pointer_click_at,
};

include!(concat!(env!("OUT_DIR"), "/board_click_out_probe.rs"));

fn run_probe(
    flow_open: bool,
    stack_create_open: bool,
    job: impl FnOnce(&BoardClickOutProbe) + Send + 'static,
) {
    support::driver::run(
        DriverOptions {
            headless_renderer: false,
        },
        move |_driver| {
            let window = BoardClickOutProbe::new().expect("the probe window instantiates");
            // Set properties before show/layout so conditional subtrees
            // materialize once with settled geometry (#1023).
            window.set_flow_open(flow_open);
            window.set_stack_create_open(stack_create_open);
            window.show().expect("show on the testing platform");
            window
                .window()
                .set_size(slint::LogicalSize::new(1000.0, 900.0));
            advance_probe_clock(0);
            job(&window);
        },
    );
}

fn point_outside(x: f32, y: f32, element: &Element) -> bool {
    let pos = element.absolute_position();
    let size = element.size();
    x < pos.x || x > pos.x + size.width || y < pos.y || y > pos.y + size.height
}

fn find_stack_create_field(window: &BoardClickOutProbe) -> Option<Element> {
    find_all_by_label_on(window, "New stack name")
        .into_iter()
        .find(Element::is_text_input)
}

/// Resolves W-2's lower-left corner on the empty board after asserting
/// structurally that W-2 is mounted once, W-1 is unmounted, and the
/// target point lies strictly outside every aimed empty-board control.
fn w2_dead_space_point(window: &BoardClickOutProbe) -> (f32, f32) {
    let w2 = find_all_by_id_on(window, "BoardLayout::dead-zone-click-out");
    assert_eq!(w2.len(), 1, "W-2 mounts exactly once on the empty board");
    let w1 = find_all_by_id_on(window, "BoardLayout::dead-zone-click-out-viewport");
    assert!(
        w1.is_empty(),
        "W-1 stays unmounted when stacks is empty (found {})",
        w1.len()
    );

    let pos = w2[0].absolute_position();
    let size = w2[0].size();
    assert!(
        size.width > 20.0 && size.height > 20.0,
        "W-2 must have non-trivial geometry ({}x{})",
        size.width,
        size.height
    );
    let point = (pos.x + 10.0, pos.y + size.height - 10.0);

    for id in [
        "BoardLayout::new-stack-cta",
        "BoardLayout::default-preset-cta",
    ] {
        let elements = find_all_by_id_on(window, id);
        assert_eq!(elements.len(), 1, "{id} mounts exactly once");
        assert!(
            point_outside(point.0, point.1, &elements[0]),
            "dead-space point {point:?} must lie outside {id}"
        );
    }
    if let Some(field) = find_stack_create_field(window) {
        assert!(
            point_outside(point.0, point.1, &field),
            "dead-space point {point:?} must lie outside the stack-create field"
        );
    }
    point
}

/// W-2 hit-delivery contract (#1546): with the empty-board stack-create
/// `TextField` mounted and `flow-open: true`, clicking empty board space
/// must fire `board-dead-zone-clicked` directly (independent of
/// `text-flow-focus-lost`). Turns RED if W-2 is disabled, deleted, or
/// unwired.
#[test]
fn w2_fires_dead_zone_clicked_on_empty_board_with_stack_create_open() {
    run_probe(true, true, |window| {
        assert!(
            find_stack_create_field(window).is_some(),
            "the empty-board stack-create field is mounted"
        );
        let (x, y) = w2_dead_space_point(window);
        pointer_click_at(window.window(), x, y);
        assert_eq!(
            window.get_dead_zone_clicks(),
            1,
            "W-2 must fire board-dead-zone-clicked on empty board space"
        );
    });
}

/// W-2 flow-gating contract: with `flow-open: false`, W-2 stays
/// disabled and clicking empty board space never fires
/// `board-dead-zone-clicked`. Turns RED if W-2 loses its
/// `enabled: root.flow-open` gate.
#[test]
fn w2_is_silent_when_flow_is_closed() {
    run_probe(false, false, |window| {
        let (x, y) = w2_dead_space_point(window);
        pointer_click_at(window.window(), x, y);
        assert_eq!(
            window.get_dead_zone_clicks(),
            0,
            "W-2 must stay silent when flow-open is false"
        );
    });
}

/// W-2 z-order contract: declared beneath the empty-board layout, W-2
/// must yield to every aimed surface (`new-stack-cta` and the
/// stack-create `TextField`) even while `flow-open: true`. Turns RED if
/// W-2 is raised above the empty-board `VerticalLayout`.
#[test]
fn w2_yields_to_aimed_empty_board_surfaces() {
    run_probe(true, true, |window| {
        let ctas = find_all_by_id_on(window, "BoardLayout::new-stack-cta");
        assert_eq!(ctas.len(), 1, "new-stack-cta mounts exactly once");
        let (cta_x, cta_y) = centre(&ctas[0]);
        pointer_click_at(window.window(), cta_x, cta_y);
        assert_eq!(
            window.get_cta_clicks(),
            1,
            "clicking the CTA fires its seam"
        );
        assert_eq!(
            window.get_dead_zone_clicks(),
            0,
            "W-2 must not steal clicks from new-stack-cta"
        );

        let field =
            find_stack_create_field(window).expect("the empty-board stack-create field is mounted");
        let (field_x, field_y) = centre(&field);
        pointer_click_at(window.window(), field_x, field_y);
        assert_eq!(
            window.get_dead_zone_clicks(),
            0,
            "W-2 must not steal clicks from the stack-create TextField"
        );
    });
}
