// SPDX-License-Identifier: AGPL-3.0-only

//! The board columns' focus-into-view seek suite (#1365, D-1365b):
//! the real `BoardLayout` on the shared testing backend. The #1302
//! law's horizontal half: a focus landing in a clipped column (the
//! overflow regime — resolved widths summing past the row) moves the
//! columns row's `content-x` so the landed column is inside the
//! viewport, and a landing in the fitting regime moves nothing (no
//! dead scroll range). Typed length assertions only — no pixel, text
//! or image oracles. The adapter-side landing resolution is already
//! pinned (`reminders_menus_and_palette_journeys.rs`, the board hint arms); this suite is the
//! consumption half — one behavior, one test, lowest layer per
//! surface.

use crate::support;

use slint::ComponentHandle as _;

include!(concat!(env!("OUT_DIR"), "/columns_seek_probe.rs"));

/// A column card model at `width` resolved px, no rows (the seek is
/// column-granular; the cards' own vertical consumption is theirs).
fn column(title: &str, width: f32) -> StackColumnModel {
    StackColumnModel {
        title: title.into(),
        width_px: width,
        ..Default::default()
    }
}

/// The columns layout's window x (the Flickable translation's
/// witness): the element query over the probe's debug-info tree.
fn columns_layout_window_x(window: &ColumnsSeekProbe) -> f32 {
    let elements = support::driver::find_all_by_id_on(window, "BoardLayout::columns");
    assert_eq!(elements.len(), 1, "the columns layout mounts exactly once");
    // The re-land (2026-11-25, #1419 ruling) reads the current
    // driver seam — `window_pos` was withdrawn as an orphaned
    // duplicate of `absolute_position`.
    let pos = elements[0].absolute_position();
    pos.x
}

/// The columns layout's window width — the content extent the
/// reachable range reads (`view - content-width`).
fn columns_layout_width(window: &ColumnsSeekProbe) -> f32 {
    let elements = support::driver::find_all_by_id_on(window, "BoardLayout::columns");
    assert_eq!(elements.len(), 1, "the columns layout mounts exactly once");
    elements[0].size().width
}

/// The columns viewport's window box — the Flickable element's own
/// `(origin x, width)`. Its edges are the clip edges: mid-scroll the
/// content severs exactly here, so the gutter law (#2052) reads this
/// box, not the window's.
fn columns_viewport_box(window: &ColumnsSeekProbe) -> (f32, f32) {
    let elements = support::driver::find_all_by_id_on(window, "BoardLayout::columns-row");
    assert_eq!(
        elements.len(),
        1,
        "the columns viewport mounts exactly once"
    );
    let viewport = &elements[0];
    (viewport.absolute_position().x, viewport.size().width)
}

/// Replaces the probe's column model with `widths` (the resize legs'
/// geometry change — a model swap the layout pass folds on the next
/// clock turn, the `changed content-width` re-clamp's trigger).
fn set_widths(window: &ColumnsSeekProbe, widths: &[f32]) {
    let model = std::rc::Rc::new(slint::VecModel::from(
        widths
            .iter()
            .enumerate()
            .map(|(i, w)| column(&format!("col-{i}"), *w))
            .collect::<Vec<_>>(),
    ));
    window.set_stacks(slint::ModelRc::from(model));
    support::driver::advance_probe_clock(0);
}

fn run_probe(widths: &'static [f32], job: impl FnOnce(&ColumnsSeekProbe) + Send + 'static) {
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: false,
        },
        move |_driver| {
            let window = ColumnsSeekProbe::new().expect("the probe window instantiates");
            let model = std::rc::Rc::new(slint::VecModel::from(
                widths
                    .iter()
                    .enumerate()
                    .map(|(i, w)| column(&format!("col-{i}"), *w))
                    .collect::<Vec<_>>(),
            ));
            window.set_stacks(slint::ModelRc::from(model));
            window.show().expect("show on the testing platform");
            // The viewport the seek law reads: the 1000 × 900 window
            // (the journey window's frame; the probe's default winit
            // window is device-dependent).
            window
                .window()
                .set_size(slint::LogicalSize::new(1000.0, 900.0));
            job(&window);
        },
    );
}

/// The law's overflow leg: three columns at 500 px each (1500 summed
/// against the 1000 px row) — a landing targeting the last column
/// seeks the row left so the clipped column is inside the viewport.
#[test]
fn a_landing_in_a_clipped_column_seeks_the_row() {
    run_probe(&[500.0, 500.0, 500.0], |window| {
        support::driver::advance_probe_clock(0);
        let hint = window.global::<FocusScrollHint>();
        hint.set_target_a(2);
        hint.set_target_b(-1);
        hint.set_nonce(hint.get_nonce() + 1);
        support::driver::advance_probe_clock(0);

        // The read seam is element geometry: the columns layout's
        // window x translates by the Flickable's content-x (at rest it
        // sits at the row's left padding, a small positive offset).
        let x = columns_layout_window_x(window);
        assert!(
            x < 0.0,
            "the clipped column's landing must seek the row left \
             (columns window x = {x}, still at rest)"
        );
        // Structural clamp: no overshoot past the content's right edge
        // (the content-vs-viewport slack bounds the shift; the layout's
        // own padding rides inside the translated content).
        assert!(
            x >= -550.0,
            "the seek clamps to the content (columns window x = {x})"
        );
    });
}

/// The law's fitting leg: three columns at 300 px each (900 summed,
/// inside the 1000 px row) — a landing on any column moves nothing.
#[test]
#[allow(clippy::float_cmp)] // the no-dead-range identity is exact by design
fn a_landing_in_the_fitting_regime_rearms_nothing() {
    run_probe(&[300.0, 300.0, 300.0], |window| {
        support::driver::advance_probe_clock(0);
        let hint = window.global::<FocusScrollHint>();
        hint.set_target_a(2);
        hint.set_target_b(-1);
        hint.set_nonce(hint.get_nonce() + 1);
        support::driver::advance_probe_clock(0);

        let x = columns_layout_window_x(window);
        let (viewport_x, _) = columns_viewport_box(window);
        assert!(
            x == viewport_x,
            "the fitting regime has no dead scroll range: the layout box \
             rides at the viewport origin \
             (columns window x = {x}, viewport x = {viewport_x})"
        );
    });
}

/// The viewport's left gutter (#2052's rung): the Flickable insets
/// off the window's left edge by one `Theme.space-3` (12 px at the
/// probe's base scale; the suite's window-edge constants are
/// hardcoded — `us76_s1`'s precedent) instead of carrying it as the
/// scrolled row's `padding-left`, so a mid-scroll clip never severs
/// content AT the window edge.
#[test]
fn the_columns_viewport_insets_off_the_left_window_edge() {
    run_probe(&[500.0, 500.0, 500.0], |window| {
        support::driver::advance_probe_clock(0);
        let (viewport_x, _) = columns_viewport_box(window);
        assert!(
            viewport_x >= 12.0,
            "the columns viewport carries the left gutter \
             (viewport x = {viewport_x}, Theme.space-3 = 12 px)"
        );
    });
}

/// The viewport's right gutter (#1932 §3.1's decided rung, folded
/// into the same arithmetic move): the Flickable's right edge stops
/// one `Theme.space-3` short of the window's right edge (1000 px at
/// the probe's base scale), so the overflow cut lands inside the
/// window, behind a gutter band.
#[test]
fn the_columns_viewport_insets_off_the_right_window_edge() {
    run_probe(&[500.0, 500.0, 500.0], |window| {
        support::driver::advance_probe_clock(0);
        let (viewport_x, viewport_width) = columns_viewport_box(window);
        assert!(
            viewport_x + viewport_width <= 1000.0 - 12.0,
            "the columns viewport carries the right gutter \
             (viewport right edge = {}, window = 1000 px)",
            viewport_x + viewport_width
        );
    });
}

/// Lands the focus hint on `column` (the nonce edge that fires the
/// seek) and lets the handler pass run.
fn land_column(window: &ColumnsSeekProbe, column: i32) {
    let hint = window.global::<FocusScrollHint>();
    hint.set_target_a(column);
    hint.set_target_b(-1);
    hint.set_nonce(hint.get_nonce() + 1);
    support::driver::advance_probe_clock(0);
}

/// The columns row's `drop-zone` delegates, window x ascending — the
/// columns' live geometry (the seek's read seam for the landed
/// column's own edges).
fn drop_zone_rects(window: &ColumnsSeekProbe) -> Vec<(slint::LogicalPosition, slint::LogicalSize)> {
    let mut rects: Vec<_> = support::driver::find_all_by_id_on(window, "BoardLayout::drop-zone")
        .into_iter()
        .map(|element| (element.absolute_position(), element.size()))
        .collect();
    rects.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    rects
}

/// The first column's content-space left edge, read at rest (before
/// any seek): the leftmost visible drop-zone's window x at rest IS
/// its content-space coordinate (the layout translation is 0). The
/// seek oracle anchors to this observed geometry instead of
/// hardcoding the theme's spacing constants.
fn first_column_content_left(window: &ColumnsSeekProbe) -> (f32, f32) {
    let zones = drop_zone_rects(window);
    assert!(
        !zones.is_empty(),
        "the leftmost column's drop-zone renders at rest"
    );
    let (position, size) = zones[0];
    (position.x, size.width)
}

/// The bug's live posture (#2052): mid-scroll, the left gutter stays
/// put. The row's content rides left of the viewport origin (a real
/// scrolled offset) while the viewport's own left edge — the clip
/// origin — keeps its `Theme.space-3` inset, so a scrolled-out column
/// severs at the gutter, never at the window edge.
#[test]
fn the_scrolled_columns_keep_the_left_gutter() {
    run_probe(&[500.0, 500.0, 500.0], |window| {
        support::driver::advance_probe_clock(0);
        land_column(window, 2);
        let (viewport_x, _) = columns_viewport_box(window);
        let layout_x = columns_layout_window_x(window);
        assert!(
            layout_x < viewport_x,
            "the landing really scrolled the row (layout box x = {layout_x}, \
             viewport x = {viewport_x})"
        );
        assert!(
            viewport_x >= 12.0,
            "the left gutter is scroll-invariant: the clip origin stays \
             inset (viewport x = {viewport_x}, Theme.space-3 = 12 px)"
        );
    });
}

/// The at-rest identity guard (#2052's proof obligation): the gutter
/// ownership move (row padding → viewport inset) must leave every
/// card's at-rest window origin exactly where it was — the first
/// column's drop-zone renders at window x = 12 (the row's left frame;
/// `Theme.space-3` at the probe's base scale). Any future edit that
/// shifts the at-rest content origin turns this red.
#[test]
#[allow(clippy::float_cmp)] // the at-rest identity is exact by design
fn the_columns_cards_keep_their_at_rest_origin() {
    run_probe(&[500.0, 500.0, 500.0], |window| {
        support::driver::advance_probe_clock(0);
        let zones = drop_zone_rects(window);
        assert!(!zones.is_empty(), "the columns render at rest");
        let first_x = zones[0].0.x;
        assert!(
            first_x == 12.0,
            "the first card keeps its at-rest window origin \
             (first drop-zone x = {first_x})"
        );
    });
}

/// US-74/S1 (ruling 40a, #1365) — the leftward seek arm: after the
/// row scrolled right, a landing in the LEFT-clipped column seeks the
/// row RIGHT so the landed column's left edge enters the viewport.
/// The pre-fix `left < 0` arm was dead code (a layout child's
/// content-space x is never negative), so the landing moved nothing —
/// the seek that fired is itself the regression pin.
#[test]
fn us74_s1_a_landing_left_of_the_viewport_seeks_the_row_right() {
    run_probe(&[500.0, 500.0, 500.0], |window| {
        support::driver::advance_probe_clock(0);
        let (content_left, _) = first_column_content_left(window);
        // The viewport's window box at rest (the box is
        // scroll-invariant — the gutter twin asserts exactly that):
        // the bound's clip edges, the same oracle the #2052/#2066
        // re-anchored siblings read.
        let (viewport_x, _) = columns_viewport_box(window);
        // Column 0's content-space left: the at-rest window x LESS the
        // viewport origin (the window read carries the viewport's
        // inset gutter; shedding it here keeps the seek bound
        // viewport-relative instead of double-counting the origin —
        // the #2066 recipe, us74_s1's turn).
        let content_space_left = content_left - viewport_x;

        // Scroll right first: the right-clipped column's landing.
        land_column(window, 2);
        let scrolled = columns_layout_window_x(window);
        assert!(
            scrolled < 0.0,
            "the right-clipped landing scrolled the row (columns window x = {scrolled})"
        );

        // Land the left-clipped column 0: the row must move right and
        // the landed column's left edge enter the viewport.
        land_column(window, 0);
        let returned = columns_layout_window_x(window);
        assert!(
            returned > scrolled,
            "the left-clipped landing seeks the row right \
             (columns window x = {returned}, the pre-fix dead arm moved nothing)"
        );
        assert!(
            content_space_left + returned >= viewport_x,
            "the landed column's left edge entered the viewport \
             (content left = {content_space_left}, columns window x = {returned}, \
             viewport x = {viewport_x})"
        );
    });
}

/// US-74/S2 (ruling 40a, #1365) — the seek under scroll is a MINIMAL
/// window-space shift: after the row scrolled right, a landing in the
/// partially-clipped second column puts the whole column inside the
/// viewport (both edges), with no overshoot past either content edge.
/// The pre-fix rightward arm subtracted the content-space overflow —
/// correct only at rest — so the column did not fully enter.
#[test]
fn us74_s2_the_seek_is_a_minimal_shift_under_scroll() {
    run_probe(&[500.0, 500.0, 500.0], |window| {
        support::driver::advance_probe_clock(0);
        // The SECOND column's content-space geometry: the probe's
        // fixture (three 500 px columns in the 1000 px window) keeps
        // columns 0 and 1 in the visible traversal at rest — column
        // 1's left is gutter + column 0's width + spacing, inside the
        // window — and the traversal drops only fully-clipped zones,
        // so zones[1] IS column 1's zone at rest (the at-rest indices
        // are the only stable addressing; the #2066 re-anchor reads
        // both bound edges from this one capture).
        let zones = drop_zone_rects(window);
        assert!(
            zones.len() >= 2,
            "columns 0 and 1 render visible drop-zones at rest ({} visible)",
            zones.len()
        );
        // The viewport's window box at rest (the box is
        // scroll-invariant): both bounds' clip edges, the same oracle
        // the #2052 re-anchored siblings read.
        let (viewport_x, viewport_width) = columns_viewport_box(window);
        // Column 1's content-space left: the at-rest window x LESS the
        // viewport origin (the window read carries the viewport's
        // inset gutter; shedding it here keeps the seek bounds
        // viewport-relative instead of double-counting the origin).
        let second_content_left = zones[1].0.x - viewport_x;

        // Scroll right first (the row is no longer at rest).
        land_column(window, 2);
        assert!(
            columns_layout_window_x(window) < 0.0,
            "the row scrolled right"
        );

        // Land the second column: it must fully enter the viewport —
        // both edges inside the viewport box (the landed column's own
        // width is its at-rest zone width).
        land_column(window, 1);
        let x = columns_layout_window_x(window);
        assert!(
            second_content_left + x >= viewport_x,
            "the landed column's left edge entered the viewport \
             (content left = {second_content_left}, columns window x = {x}, \
             viewport x = {viewport_x})"
        );
        assert!(
            second_content_left + x + zones[1].1.width <= viewport_x + viewport_width,
            "the landed column's right edge stayed inside the viewport \
             (content left = {second_content_left}, columns window x = {x}, \
             viewport x = {viewport_x}, viewport width = {viewport_width})"
        );
    });
}

/// US-75/S1 (ruling 40a, #1365) — the content shrink re-clamps the
/// offset into the reachable range: after the row scrolled right, a
/// narrower model leaves the stale offset outside the new range —
/// dead space the pre-fix code never reclaimed; the re-clamped row's
/// rightmost content edge sits flush inside the viewport, and a
/// shrink into the fitting regime pins the offset at 0.
#[test]
#[allow(clippy::float_cmp)] // the re-clamp identities are exact by design
fn us75_s1_content_shrink_reclamps_the_offset_no_dead_space() {
    run_probe(&[500.0, 500.0, 500.0], |window| {
        support::driver::advance_probe_clock(0);
        // Scroll right first.
        land_column(window, 2);
        assert!(
            columns_layout_window_x(window) < 0.0,
            "the row scrolled right"
        );

        // Shrink the content to two columns: the offset re-clamps so
        // the rightmost content edge sits inside the viewport (the
        // reachable range [view - content-width, 0], viewport-relative).
        set_widths(window, &[500.0, 500.0]);
        let (viewport_x, viewport_width) = columns_viewport_box(window);
        let x = columns_layout_window_x(window);
        let content_width = columns_layout_width(window);
        assert!(
            x <= viewport_x,
            "the offset never scrolls past the viewport's left edge \
             (x = {x}, viewport x = {viewport_x})"
        );
        assert!(
            x >= (viewport_x + viewport_width) - content_width,
            "no dead space right of the content: the offset stays within the \
             reachable range (x = {x}, content width = {content_width}, \
             viewport x = {viewport_x}, viewport width = {viewport_width})"
        );

        // Shrink into the fitting regime: the offset pins at the
        // viewport origin.
        set_widths(window, &[300.0]);
        let x = columns_layout_window_x(window);
        let (viewport_x, _) = columns_viewport_box(window);
        assert!(
            x == viewport_x,
            "the fitting regime pins the offset at the viewport origin \
             (x = {x}, viewport x = {viewport_x})"
        );
    });
}

/// US-75/S2 (ruling 40a, #1365) — the viewport growth re-clamps
/// toward 0: a wider window shrinks the reachable range until the
/// fitting regime clamps the scrolled offset to 0 (the symmetric
/// twin of the shrink leg).
#[test]
#[allow(clippy::float_cmp)] // the re-clamp identity is exact by design
fn us75_s2_viewport_growth_reclamps_toward_zero() {
    run_probe(&[500.0, 500.0, 500.0], |window| {
        support::driver::advance_probe_clock(0);
        land_column(window, 2);
        assert!(
            columns_layout_window_x(window) < 0.0,
            "the row scrolled right"
        );

        // Widen the window past the content: the offset re-clamps to
        // the viewport origin.
        window
            .window()
            .set_size(slint::LogicalSize::new(1600.0, 900.0));
        support::driver::advance_probe_clock(0);
        let x = columns_layout_window_x(window);
        let (viewport_x, _) = columns_viewport_box(window);
        assert!(
            x == viewport_x,
            "the grown viewport re-clamps the offset to the viewport origin \
             (x = {x}, viewport x = {viewport_x})"
        );
    });
}

/// Reads the strip's block out of the composition source (comment-
/// blanked, brace-balanced) — the paint-only guard's structural
/// query: the `columns-scrollbar` block declares no `TouchArea` child.
fn columns_scrollbar_block_has_no_touch_area() -> bool {
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/ui/compositions/board-layout.slint"
    ));
    // Blank line comments so the guard's own prose cannot trip the
    // token scan.
    let mut blanked = String::with_capacity(source.len());
    for line in source.lines() {
        let Some(index) = line.find("//") else {
            blanked.push_str(line);
            blanked.push('\n');
            continue;
        };
        blanked.push_str(&line[..index]);
        blanked.push('\n');
    }
    let Some(start) = blanked.find("columns-scrollbar := Rectangle {") else {
        return false;
    };
    let open = blanked[start..].find('{').expect("the id opens a block") + start;
    let mut depth = 0usize;
    for (offset, c) in blanked[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    let block = &blanked[open..=open + offset];
                    return !block.contains("TouchArea");
                }
            }
            _ => {}
        }
    }
    false
}

/// US-76/S1 (ruling 40a, #1365) — the overflow regime paints the
/// scrollbar affordance: exactly one strip mounts, it is passive
/// paint (no interactive role, and the composition block declares no
/// `TouchArea` child — the dead-zone and gap-drop hit-testing laws stay
/// green through the journeys), and it hangs at the columns row's
/// bottom edge.
#[test]
fn us76_s1_the_overflow_regime_paints_the_scrollbar() {
    run_probe(&[500.0, 500.0, 500.0], |window| {
        support::driver::advance_probe_clock(0);
        let strips = support::driver::find_all_by_id_on(window, "BoardLayout::columns-scrollbar");
        assert_eq!(
            strips.len(),
            1,
            "the overflow regime mounts exactly one strip"
        );
        let strip = &strips[0];
        assert!(
            !strip.is_accessible_button(),
            "the strip is paint-only: no interactive role"
        );
        // The strip hangs at the row's bottom edge: below the columns
        // layout's top and inside its vertical band (the columns
        // layout's box is the row's content box).
        let columns = support::driver::find_all_by_id_on(window, "BoardLayout::columns");
        assert_eq!(columns.len(), 1, "the columns layout mounts once");
        let strip_position = strip.absolute_position();
        let strip_size = strip.size();
        let columns_position = columns[0].absolute_position();
        let columns_size = columns[0].size();
        assert!(
            strip_position.y > columns_position.y,
            "the strip hangs at the row's bottom, not the top"
        );
        assert!(
            strip_position.y + strip_size.height <= columns_position.y + columns_size.height,
            "the strip stays inside the row's vertical band"
        );
        assert!(
            strip_position.x >= 0.0 && strip_position.x + strip_size.width <= 1000.0,
            "the strip spans the row's width inset"
        );
        assert!(
            columns_scrollbar_block_has_no_touch_area(),
            "the strip's composition block declares no TouchArea (paint-only)"
        );
    });
}

/// US-76/S2 (ruling 40a, #1365) — the fitting regime paints no strip.
#[test]
fn us76_s2_the_fitting_regime_paints_no_scrollbar() {
    run_probe(&[300.0, 300.0, 300.0], |window| {
        support::driver::advance_probe_clock(0);
        let strips = support::driver::find_all_by_id_on(window, "BoardLayout::columns-scrollbar");
        assert!(
            strips.is_empty(),
            "the fitting regime mounts no strip (got {})",
            strips.len()
        );
    });
}
