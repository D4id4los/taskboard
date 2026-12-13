// SPDX-License-Identifier: AGPL-3.0-only
//! The child-panel probe's `cp_b1` catalogue (#1254, M3b B1): the
//! standard `ChildOverlayPanel` mounted after an `AnchoredOverlayHost`
//! parent on the probe fixture. Every test name embeds its plan item
//! (no-underlay law / hit-test order / the C-4(a) knob / geometry);
//! every observation is a typed root seam or an intent counter; no
//! text assertions, no clocks, no quality ceilings.

use crate::support;

use slint::ComponentHandle as _;

use support::driver::{DriverOptions, advance_probe_clock, pointer_click_at};

include!(concat!(env!("OUT_DIR"), "/child_panel_probe.rs"));

fn run_probe(job: impl FnOnce(&ChildPanelProbe) + Send + 'static) {
    support::driver::run(
        DriverOptions {
            headless_renderer: false,
        },
        move |_driver| {
            let window = ChildPanelProbe::new().expect("the probe window instantiates");
            window.show().expect("show on the testing platform");
            job(&window);
        },
    );
}

/// The fixture's placed rects (window space), read off the seams.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

fn parent_panel(window: &ChildPanelProbe) -> Rect {
    Rect {
        x: window.get_parent_panel_x(),
        y: window.get_parent_panel_y(),
        w: window.get_parent_panel_width(),
        h: window.get_parent_panel_height(),
    }
}

fn parent_row(window: &ChildPanelProbe) -> Rect {
    Rect {
        x: window.get_parent_row_x(),
        y: window.get_parent_row_y(),
        w: window.get_parent_row_width(),
        h: window.get_parent_row_height(),
    }
}

fn child_panel(window: &ChildPanelProbe) -> Rect {
    Rect {
        x: window.get_child_panel_x(),
        y: window.get_child_panel_y(),
        w: window.get_child_panel_width(),
        h: window.get_child_panel_height(),
    }
}

// The #1823 modal pair's placed rects (window space), read off the
// mirrors.
fn modal_panel(window: &ChildPanelProbe) -> Rect {
    Rect {
        x: window.get_modal_panel_x(),
        y: window.get_modal_panel_y(),
        w: window.get_modal_panel_width(),
        h: window.get_modal_panel_height(),
    }
}

fn modal_row(window: &ChildPanelProbe) -> Rect {
    Rect {
        x: window.get_modal_row_x(),
        y: window.get_modal_row_y(),
        w: window.get_modal_row_width(),
        h: window.get_modal_row_height(),
    }
}

fn modal_child_panel(window: &ChildPanelProbe) -> Rect {
    Rect {
        x: window.get_modal_child_panel_x(),
        y: window.get_modal_child_panel_y(),
        w: window.get_modal_child_panel_width(),
        h: window.get_modal_child_panel_height(),
    }
}

fn modal_child_rect_published(window: &ChildPanelProbe) -> bool {
    let child = modal_child_panel(window);
    child.w > 0.0 && child.h > 0.0
}

/// A point strictly inside `rect`, a fraction in from its top-left
/// corner.
fn inside(rect: &Rect, fx: f32, fy: f32) -> (f32, f32) {
    (rect.x + rect.w * fx, rect.y + rect.h * fy)
}

/// A point outside every placed surface of the fixture: clear of the
/// parent panel on its lower-right side, still inside the window.
fn outside_point(window: &ChildPanelProbe) -> (f32, f32) {
    let parent = parent_panel(window);
    (parent.x + parent.w + 200.0, parent.y + parent.h + 200.0)
}

/// Ticks the mock clock until the mirrors publish the ready state (a
/// bounded predicate poll — the mirrors ride `changed` edges, one
/// layout pass behind the placement). Returns whether it was reached.
fn settle(window: &ChildPanelProbe, ready: impl Fn(&ChildPanelProbe) -> bool) -> bool {
    const DEADLINE_TICKS: usize = 64;
    for _ in 0..DEADLINE_TICKS {
        if ready(window) {
            return true;
        }
        advance_probe_clock(0);
    }
    ready(window)
}

fn child_rect_published(window: &ChildPanelProbe) -> bool {
    child_panel(window).w > 0.0 && child_panel(window).h > 0.0
}

fn reference_published(window: &ChildPanelProbe) -> bool {
    window.get_reference_x() > 0.0 || window.get_reference_y() > 0.0
}

/// Mounts the child on the parent's row rect (the direct sibling
/// binding) and settles the placement pass.
fn mount_child(window: &ChildPanelProbe) {
    let row = parent_row(window);
    window.set_child_anchor_x(row.x);
    window.set_child_anchor_y(row.y);
    window.set_child_anchor_width(row.w);
    window.set_child_anchor_height(row.h);
    window.set_child_open(true);
    assert!(
        settle(window, child_rect_published),
        "the child's realized rect never published: {:?}",
        child_panel(window)
    );
}

/// The fixture invariant every pointer test rests on: the child is
/// placed below the parent row, overlapping the parent panel's dead
/// space, leaving the row's right end and the panel's band under the
/// child uncovered.
fn assert_fixture_shape(window: &ChildPanelProbe) -> (Rect, Rect, Rect) {
    let parent = parent_panel(window);
    let row = parent_row(window);
    let child = child_panel(window);
    assert!(
        parent.w > 0.0 && parent.h > 0.0,
        "the parent panel realizes"
    );
    assert!(row.w > 0.0 && row.h > 0.0, "the parent row realizes");
    assert!(
        child.w > 0.0 && child.h > 0.0,
        "the child panel realizes: {child:?}"
    );
    assert!(
        row.y + row.h <= child.y,
        "the child places below its anchor row: row {row:?} vs child {child:?}"
    );
    assert!(
        parent.contains(child.x + 1.0, child.y + 1.0),
        "the child overlaps the parent panel: child {child:?} vs parent {parent:?}"
    );
    assert!(
        child.x + child.w < row.x + row.w,
        "the child leaves the row's right end uncovered: \
         child {child:?} vs row {row:?}"
    );
    assert!(
        child.y + child.h < parent.y + parent.h,
        "the child leaves the parent's band under it uncovered: \
         child {child:?} vs parent {parent:?}"
    );
    (parent, row, child)
}

/// `cp_b1_no_underlay` (B1 item 4i): the child mounts no dismissal
/// layer of its own — a click outside the child but inside the
/// parent's surface resolves on the parent's underlay: the parent's
/// `dismissed` fires, the child's never does, and no child row sees
/// the click.
#[test]
fn cp_b1_no_underlay_outside_click_resolves_on_the_parent_underlay() {
    run_probe(|window| {
        mount_child(window);
        let (point_x, point_y) = {
            let (_, _, child) = assert_fixture_shape(window);
            let (x, y) = outside_point(window);
            assert!(!child.contains(x, y));
            (x, y)
        };

        pointer_click_at(window.window(), point_x, point_y);

        assert_eq!(window.get_parent_dismissed_count(), 1);
        assert_eq!(window.get_child_dismissed_count(), 0);
        assert_eq!(window.get_child_row_clicked_count(), 0);
    });
}

/// `cp_b1_hit_test_order` (B1 item 4ii): the child declared after the
/// parent hit-tests above the parent panel — a click on an overlapping
/// pixel reaches the child's row and no parent control — while the
/// parent's own row stays reachable where the child does not cover it.
#[test]
fn cp_b1_hit_test_order_the_child_is_hit_tested_above_the_parent_panel() {
    run_probe(|window| {
        mount_child(window);
        let (_, row, child) = assert_fixture_shape(window);

        let (overlap_x, overlap_y) = inside(&child, 0.5, 0.5);
        assert!(parent_panel(window).contains(overlap_x, overlap_y));
        pointer_click_at(window.window(), overlap_x, overlap_y);
        assert_eq!(window.get_child_row_clicked_count(), 1);
        assert_eq!(window.get_parent_row_clicked_count(), 0);

        let (row_x, row_y) = inside(&row, 0.9, 0.5);
        assert!(!child.contains(row_x, row_y));
        pointer_click_at(window.window(), row_x, row_y);
        assert_eq!(window.get_parent_row_clicked_count(), 1);
        assert_eq!(window.get_child_row_clicked_count(), 1);
        assert_eq!(window.get_parent_dismissed_count(), 0);
        assert_eq!(window.get_child_dismissed_count(), 0);
    });
}

/// `cp_b1_knob` (B1 item 4iii — C-4(a)): a click on the parent
/// panel's dead space while the child is open emits `child-dismissed`
/// and not the parent's `dismissed`; with the knob false the same
/// click absorbs silently (the default posture).
#[test]
fn cp_b1_knob_deadspace_click_closes_only_the_child_when_child_open() {
    run_probe(|window| {
        mount_child(window);
        let (parent, _, child) = assert_fixture_shape(window);
        // The uncovered dead space: the parent's band under the child.
        let (dead_x, dead_y) = (
            parent.x + parent.w / 2.0,
            (child.y + child.h + parent.y + parent.h) / 2.0,
        );
        assert!(parent.contains(dead_x, dead_y));
        assert!(!child.contains(dead_x, dead_y));

        // The knob on: child-first — only the child's dismissal.
        window.set_host_child_open(true);
        pointer_click_at(window.window(), dead_x, dead_y);
        assert_eq!(window.get_child_dismissed_count(), 1);
        assert_eq!(window.get_parent_dismissed_count(), 0);

        // The knob off (the default): the dead space absorbs.
        window.set_host_child_open(false);
        pointer_click_at(window.window(), dead_x, dead_y);
        assert_eq!(window.get_child_dismissed_count(), 1);
        assert_eq!(window.get_parent_dismissed_count(), 0);
        assert_eq!(window.get_parent_row_clicked_count(), 0);
    });
}

/// `cp_b1_geometry` (B1 item 4iv): the child's placed rect equals the
/// `AnchoredOverlay` helper's output for the same anchor — below, the
/// above flip near the floor, and the right-edge clamp.
#[test]
fn cp_b1_geometry_the_placed_rect_equals_the_anchored_overlay_output() {
    run_probe(|window| {
        // The probe's default anchor: the parent's row rect.
        let row = parent_row(window);
        window.set_child_anchor_x(row.x);
        window.set_child_anchor_y(row.y);
        window.set_child_anchor_width(row.w);
        window.set_child_anchor_height(row.h);
        window.set_child_open(true);
        assert!(
            settle(window, child_rect_published),
            "the child's realized rect never published: {:?}",
            child_panel(window)
        );
        let (_, row, _) = assert_fixture_shape(window);

        // Below: the anchor row high in the window.
        let legs: [(f32, f32, f32, bool); 3] = [
            (row.x, row.y, window.get_viewport_floor(), false),
            // Near the floor: below does not fit, the panel flips above.
            (
                row.x,
                window.get_viewport_floor() - row.h,
                window.get_viewport_floor(),
                true,
            ),
            // Near the right edge: x clamps into the viewport band.
            (
                window.window().size().to_logical(1.0).width - row.w,
                row.y,
                window.get_viewport_floor(),
                false,
            ),
        ];
        for (anchor_x, anchor_y, floor, flipped) in legs {
            window.set_child_anchor_x(anchor_x);
            window.set_child_anchor_y(anchor_y);
            window.set_viewport_floor(floor);
            advance_probe_clock(0);
            // The oracle's publish edge: the placed rect and the
            // helper's output agree once the pass settles (compared
            // bit-for-bit — the placement law is byte-equal).
            let agrees = |window: &ChildPanelProbe| {
                reference_published(window)
                    && child_panel(window).x.to_bits() == window.get_reference_x().to_bits()
                    && child_panel(window).y.to_bits() == window.get_reference_y().to_bits()
            };
            let settled = settle(window, agrees);
            assert!(
                settled,
                "the placed rect never met the helper's output: \
                 child {:?} vs helper ({}, {})",
                child_panel(window),
                window.get_reference_x(),
                window.get_reference_y()
            );

            let child = child_panel(window);
            assert!(
                child.w > 0.0 && child.h > 0.0,
                "the child panel realizes: {child:?}"
            );
            assert_eq!(child.x, window.get_reference_x(), "placed x {child:?}");
            assert_eq!(child.y, window.get_reference_y(), "placed y {child:?}");
            assert_eq!(
                window.get_child_flipped(),
                window.get_reference_flipped(),
                "the flip verdict follows the helper: {child:?}"
            );
            assert_eq!(
                window.get_child_flipped(),
                flipped,
                "the flip verdict for anchor y {anchor_y} under floor {floor}: {child:?}"
            );
        }
    });
}

/// `cp_b1_scrim_arm` (B1 item 1 — the optional `scrim` arm, mounted
/// by no consumer in B1): with the arm on, the panel carries the
/// modal-child posture — a click outside the child emits the child's
/// own `dismissed` and never reaches the parent's underlay.
#[test]
fn cp_b1_scrim_arm_routes_outside_clicks_to_the_child_dismissal() {
    run_probe(|window| {
        mount_child(window);
        window.set_child_scrim(true);
        advance_probe_clock(0);
        let (_, _, child) = assert_fixture_shape(window);
        let (x, y) = outside_point(window);
        assert!(!child.contains(x, y));

        pointer_click_at(window.window(), x, y);

        assert_eq!(window.get_child_dismissed_count(), 1);
        assert_eq!(window.get_parent_dismissed_count(), 0);
    });
}

// -- the #1823 modal catalogue ------------------------------------------
// The same C-4(a) grammar over a `ModalDialogHost` parent (#1823): the
// dialog panel's absorbing root routes the dead-space click to
// `child-dismissed` while `child-open` holds, the child mounts no
// underlay of its own, and the scrim keeps resolving the parent's own
// seam (the adapter's child-first ladder).

/// Mounts the modal pair's child on the dialog row rect (the direct
/// sibling binding) and settles the placement pass.
fn mount_modal_child(window: &ChildPanelProbe) {
    window.set_modal_open(true);
    window.set_modal_child_open(true);
    window.set_modal_host_child_open(true);
    assert!(
        settle(window, modal_child_rect_published),
        "the modal child's realized rect never published: {:?}",
        modal_child_panel(window)
    );
}

/// The modal fixture invariant: the child places below its anchor row,
/// and the dialog keeps a dead-space band beside the row (inside the
/// panel, clear of row and child). Returns the three rects.
fn assert_modal_fixture_shape(window: &ChildPanelProbe) -> (Rect, Rect, Rect, (f32, f32)) {
    let panel = modal_panel(window);
    let row = modal_row(window);
    let child = modal_child_panel(window);
    assert!(
        panel.w > 0.0 && panel.h > 0.0,
        "the modal panel realizes: {panel:?}"
    );
    assert!(
        row.w > 0.0 && row.h > 0.0,
        "the modal row realizes: {row:?}"
    );
    assert!(
        child.w > 0.0 && child.h > 0.0,
        "the modal child panel realizes: {child:?}"
    );
    assert!(
        row.y + row.h <= child.y,
        "the child places below its anchor row: row {row:?} vs child {child:?}"
    );
    // The dead-space band beside the row: clear of the row and of the
    // child, inside the panel.
    let (dead_x, dead_y) = (row.x + row.w + 40.0, row.y + row.h / 2.0);
    assert!(
        panel.contains(dead_x, dead_y),
        "the dead-space point sits inside the dialog panel: panel \
         {panel:?} vs point ({dead_x}, {dead_y})"
    );
    assert!(
        !row.contains(dead_x, dead_y) && !child.contains(dead_x, dead_y),
        "the dead-space point clears row {row:?} and child {child:?}"
    );
    (panel, row, child, (dead_x, dead_y))
}

/// `cp_1823_modal_knob` (#1823 — the modal host's C-4(a) knob): a
/// click on the dialog panel's dead space while the child is open
/// emits `child-dismissed` and never the parent's `dismissed`; the
/// row beside the child is reached in ONE click; with the knob false
/// the dead space absorbs silently (the byte-identical default).
#[test]
fn cp_1823_modal_knob_deadspace_click_closes_only_the_child_when_child_open() {
    run_probe(|window| {
        mount_modal_child(window);
        let (_, row, _, (dead_x, dead_y)) = assert_modal_fixture_shape(window);

        // The knob on: child-first — only the child's dismissal.
        pointer_click_at(window.window(), dead_x, dead_y);
        assert_eq!(window.get_modal_child_dismissed_count(), 1);
        assert_eq!(window.get_modal_dismissed_count(), 0);

        // The aimed row is reached in one click while the child is
        // open (the no-underlay grammar: nothing sits between).
        let (row_x, row_y) = inside(&row, 0.5, 0.5);
        assert!(!modal_child_panel(window).contains(row_x, row_y));
        pointer_click_at(window.window(), row_x, row_y);
        assert_eq!(window.get_modal_row_clicked_count(), 1);
        assert_eq!(window.get_modal_child_row_clicked_count(), 0);
        assert_eq!(window.get_modal_dismissed_count(), 0);

        // The knob off (the default posture): the dead space absorbs.
        window.set_modal_host_child_open(false);
        pointer_click_at(window.window(), dead_x, dead_y);
        assert_eq!(window.get_modal_child_dismissed_count(), 1);
        assert_eq!(window.get_modal_dismissed_count(), 0);
    });
}

/// `cp_1823_modal_scrim` (#1823 — the scrim keeps the parent's seam):
/// the child mounts no underlay, so a click outside the dialog panel
/// entirely resolves on the scrim's dismissal route (the parent's own
/// seam — the adapter resolves it child-first) and never emits the
/// child's dismissal.
#[test]
fn cp_1823_modal_scrim_click_resolves_the_parent_seam_with_the_child_open() {
    run_probe(|window| {
        mount_modal_child(window);
        let (panel, _, child, _) = assert_modal_fixture_shape(window);
        let (x, y) = (2.0, 2.0);
        assert!(!panel.contains(x, y) && !child.contains(x, y));

        pointer_click_at(window.window(), x, y);

        assert_eq!(window.get_modal_dismissed_count(), 1);
        assert_eq!(window.get_modal_child_dismissed_count(), 0);
        assert_eq!(window.get_modal_child_row_clicked_count(), 0);
    });
}
