// SPDX-License-Identifier: AGPL-3.0-only

//! The labels-palette UX journeys (issues #1598, #1460's swatch half;
//! journey plan `.artifacts/plans/2026-11-28-labels-palette-ux-
//! journey-plan.md` US-40) — the plan §8's step-ID-named evidence file
//! for the preset grid (dispatch chunk 2; the enlarged picker's
//! US-41 legs land in chunk 3).
//!
//! Assertion discipline: typed outcomes only — the draft hex is
//! asserted through `presentation::derived_swatches()`'s exact bodies
//! (the mint owns the conversion); accessible labels are element
//! *addresses*, never assertion text. No sleeps: every dispatch lands
//! inside one mock-clock pass.
//!
//! Geometry seam: the grid's rect is read through the FOCUSED item's
//! window-space geometry (`driver::focused_rect`) after walking Tab to
//! its single tab stop — never an element query on the form's
//! conditional mount (the #1023 stale-read law). The click lattice is
//! derived from that rect's realized width (the widget's own
//! compression law: the full 32 px posture where the dialog host
//! allows it, the 24 px floor under the narrow board-mount dialog) —
//! the exact-hex oracle validates every offset.

use crate::support;

use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use taskboard_ui_slint::keymap::stroke;
use taskboard_ui_slint::presentation;

/// The grid tab stop's accessible address (the widget's
/// `accessible-label`; an element address, not assertion text).
const GRID_LABEL: &str = "Label colour palette";

/// The labels-overlay create-form preamble (the schedule-colour
/// journeys' shape): the board roster overlay + one open create form
/// seeded with the palette's first base.
fn open_label_form(harness: &mut Harness) {
    let window = harness.handle.window();
    window.invoke_labels_manage_asked();
    harness.driver.advance_time(0);
    window.invoke_labels_overlay_add_requested();
    harness.driver.advance_time(0);
}

/// Walks Tab (bounded loop — the stop layout is the dialog's, not this
/// test's contract) until the grid's single tab stop holds focus, and
/// returns its settled window-space rect (`focused_rect`, the
/// #1023-safe geometry seam). "Settled": the dialog's height
/// transition re-centers the panel, so the rect is polled on the mock
/// clock to quiescence (unchanged across three consecutive passes) —
/// a mid-transition read would dispatch the click against a stale
/// origin.
fn focus_grid(harness: &mut Harness) -> (f32, f32, f32, f32) {
    for _ in 0..24 {
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        if harness.driver.focused_label().as_deref() == Some(GRID_LABEL) {
            let mut previous: Option<(f32, f32, f32, f32)> = None;
            let mut stable = 0;
            for _ in 0..64 {
                harness.driver.advance_time(0);
                let current = harness.driver.focused_rect();
                #[allow(clippy::float_cmp)] // exact quiescence contract
                if current.is_some() && current == previous {
                    stable += 1;
                } else {
                    stable = 0;
                }
                previous = current;
                if stable >= 3 {
                    return previous.expect("a settled rect");
                }
            }
            panic!("the grid rect settles within the deadline");
        }
    }
    panic!("the palette grid is reachable as a tab stop");
}

/// Cell (col, row)'s click centre in window coordinates, derived from
/// the grid rect's realized width: the cell token is the widget's
/// compression law (the 32 px max, the 24 px floor — the 4 px gap is
/// constant), so the lattice follows whatever posture the dialog host
/// gives the grid.
fn cell_at(rect: (f32, f32, f32, f32), col: f32, row: f32) -> (f32, f32) {
    // Width and height compress independently (the columns follow the
    // realized width, the rows the realized height — the observed
    // postures mix a 24 px column floor with 32 px rows).
    let cell_w = ((rect.2 - 8.0 * 4.0) / 9.0).clamp(24.0, 32.0);
    let cell_h = ((rect.3 - 2.0 * 4.0) / 3.0).clamp(24.0, 32.0);
    let pitch_x = cell_w + 4.0;
    let pitch_y = cell_h + 4.0;
    (
        rect.0 + col * pitch_x + cell_w / 2.0,
        rect.1 + row * pitch_y + cell_h / 2.0,
    )
}

/// US-40/S1 (AC-2, W-1) — a palette-grid cell click re-seeds the
/// draft to the cell's exact value: the flat `col·3+row` index
/// travels verbatim through the widget mount (ladder-major —
/// clicking the second base's darker tone lands on 3), the adapter
/// re-seeds the draft hex, and the colour field's text takes the
/// exact value (the `swatch-selected` re-seed edge, per selection).
#[test]
fn us40_s1_grid_cell_click_reseeds_the_draft() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        open_label_form(harness);
        let derived = presentation::derived_swatches();
        let rect = focus_grid(harness);

        // Middle cell (base 1's darker tone, flat 3): the transpose
        // detector — a row-major mapping would dispatch 1 here.
        let (x, y) = cell_at(rect, 1.0, 0.0);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .get_label_overlay_form_colour()
                .to_string(),
            derived[3],
            "cell (1,0) re-seeds the draft to flat index 3's exact hex"
        );

        // The far corner (base 8's lighter tone, flat 26): the second
        // click also proves the re-seed edge fires again. The rect is
        // the settled pre-click read — post-push geometry reads on the
        // conditional form mount are the #1023 stale-read class.
        let (x, y) = cell_at(rect, 8.0, 2.0);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .get_label_overlay_form_colour()
                .to_string(),
            derived[26],
            "cell (8,2) re-seeds the draft to flat index 26's exact hex"
        );
    });
}

/// US-40/S2 (AC-3, W-2) — the grid's keyboard path re-seeds the
/// draft: Tab reaches the ONE tab stop, the roving cursor initialises
/// to the armed `swatch-selected` (recognition over recall — the
/// armed index is resolved from the seeded draft's own palette
/// member), an arrow strides the cursor (flat +3 per column), and
/// Enter activates the identical `swatch-clicked` seam a click rides.
#[test]
fn us40_s2_grid_keyboard_reseeds_the_draft() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        open_label_form(harness);
        let derived = presentation::derived_swatches();

        let seed = harness
            .handle
            .window()
            .get_label_overlay_form_colour()
            .to_string();
        let armed = derived
            .iter()
            .position(|hex| hex == &seed)
            .expect("the seeded draft is a palette tone (the armed swatch)");

        focus_grid(harness);

        // One Right arrow strides flat +3 (the cursor started on the
        // armed tone); Enter activates the seam.
        harness.stroke(stroke::parse("Right").expect("Right parses"));
        harness.driver.advance_time(0);
        harness.stroke(stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .get_label_overlay_form_colour()
                .to_string(),
            derived[armed + 3],
            "the keyboard activation re-seeds the draft to the cursor's exact hex"
        );
    });
}
