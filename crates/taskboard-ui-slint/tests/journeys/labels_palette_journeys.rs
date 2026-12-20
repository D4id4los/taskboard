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

use slint::ComponentHandle as _;

use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::{Harness, focus_stop};

use taskboard_ui_slint::keymap::stroke;
use taskboard_ui_slint::presentation;

/// The grid tab stop's accessible address (the widget's
/// `accessible-label`; an element address, not assertion text).
const GRID_LABEL: &str = "Label colour palette";
/// The picker pair's accessible addresses (the widget's slider roles;
/// element addresses, not assertion text).
const SV_LABEL: &str = "Shade";
const HUE_LABEL: &str = "Hue";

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

fn focus_grid(harness: &mut Harness) -> (f32, f32, f32, f32) {
    focus_stop(harness, GRID_LABEL)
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

/// The picker gesture's expected projection from the final pointer
/// position and the stop's settled rect: the widget's own `sat-at` /
/// `val-at` / `hue-at` pointer mapping (the geometry IS the oracle's
/// input — no re-derived constants).
fn sv_at(rect: (f32, f32, f32, f32), x: f32, y: f32) -> (f32, f32) {
    (
        ((x - rect.0) / rect.2).clamp(0.0, 1.0),
        1.0 - ((y - rect.1) / rect.3).clamp(0.0, 1.0),
    )
}

fn hue_at(rect: (f32, f32, f32, f32), x: f32) -> f32 {
    ((x - rect.0) / rect.2).clamp(0.0, 0.9999) * 360.0
}

/// US-41/S1 (AC-2, W-3) — an SV drag on the enlarged tone area
/// rewrites the draft hex exactly as US-28/S1's adapter seam does, on
/// the ENLARGED geometry: the stop's settled rect is the full dialog
/// body width (the 328 px band — red against the 16 px predecessor),
/// and a press-drag-release across the band lands the draft on the
/// final pointer position's saturation/value over the untouched hue.
#[test]
#[allow(clippy::float_cmp)] // exact token facts are the point
fn us41_s1_sv_drag_writes_the_draft_hex() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        open_label_form(harness);
        let seed = harness
            .handle
            .window()
            .get_label_overlay_form_colour()
            .to_string();
        let (hue, _sat, _val) = presentation::hex_to_hsv(&seed).expect("a minted seed");

        // A reachable desktop posture, pinned: the testing backend's
        // window size leaks across a process's tests, so the enlarged
        // band's width fact needs an explicit viewport (the width law
        // realizes the 360 px dialog from a 376 px viewport up).
        harness.driver.set_window_size(1024, 800);
        harness.driver.advance_time(0);
        let rect = focus_stop(harness, SV_LABEL);
        assert_eq!(
            rect.2, 328.0,
            "the SV band spans the dialog body's inner width"
        );

        let (sx, sy) = (rect.0 + rect.2 * 0.25, rect.1 + rect.3 / 3.0);
        let (fx, fy) = (rect.0 + rect.2 * 0.75, rect.1 + rect.3 * 2.0 / 3.0);
        harness.driver.press_at(sx, sy);
        harness.driver.advance_time(0);
        harness.driver.drag_move_to(fx, fy);
        harness.driver.advance_time(0);
        harness.driver.release_at(fx, fy);
        harness.driver.advance_time(0);

        let (sat, val) = sv_at(rect, fx, fy);
        assert_eq!(
            harness
                .handle
                .window()
                .get_label_overlay_form_colour()
                .to_string(),
            presentation::hsv_to_hex(hue, f64::from(sat), f64::from(val)),
            "the SV drag lands the draft on the final pointer position's tone"
        );
    });
}

/// US-41/S2 (AC-2, W-4) — a hue drag on the enlarged bar (BELOW the SV
/// area) rewrites the draft's hue axis through the identical seam: the
/// bar's settled rect is the full dialog body width, and a drag across
/// it lands the draft on the final position's hue over the untouched
/// sat/val.
#[test]
#[allow(clippy::float_cmp)] // exact token facts are the point
fn us41_s2_hue_drag_writes_the_draft_hex() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        open_label_form(harness);
        let seed = harness
            .handle
            .window()
            .get_label_overlay_form_colour()
            .to_string();
        let (_hue, sat, val) = presentation::hex_to_hsv(&seed).expect("a minted seed");

        harness.driver.set_window_size(1024, 800);
        harness.driver.advance_time(0);
        let sv_rect = focus_stop(harness, SV_LABEL);
        let rect = focus_stop(harness, HUE_LABEL);
        assert_eq!(
            rect.2, 328.0,
            "the hue bar spans the dialog body's inner width"
        );
        assert!(
            rect.1 > sv_rect.1,
            "the hue bar sits BELOW the SV area (the accepted ruling)"
        );

        let sx = rect.0 + rect.2 * 0.2;
        let fx = rect.0 + rect.2 * 0.8;
        harness.driver.press_at(sx, rect.1 + rect.3 / 2.0);
        harness.driver.advance_time(0);
        harness.driver.drag_move_to(fx, rect.1 + rect.3 / 2.0);
        harness.driver.advance_time(0);
        harness.driver.release_at(fx, rect.1 + rect.3 / 2.0);
        harness.driver.advance_time(0);

        let hue = hue_at(rect, fx);
        assert_eq!(
            harness
                .handle
                .window()
                .get_label_overlay_form_colour()
                .to_string(),
            presentation::hsv_to_hex(f64::from(hue), sat, val),
            "the hue drag lands the draft on the final position's hue"
        );
    });
}

// -- the mask-walk extent's single source (#854) ----------------------

/// The host facts triple (armed, extent, cursor) — the clamp oracle
/// (the walk journeys' `mask_facts` shape, local to this member).
fn mask_facts(harness: &Harness) -> (bool, i32, i32) {
    let mask = harness
        .handle
        .window()
        .global::<taskboard_ui_slint::MaskWalkFacts>();
    (mask.get_armed(), mask.get_extent(), mask.get_cursor())
}

/// The extent law's single-source pin (#854): the host mounts bind
/// their `walk-stops` to the panel's `watch-extent`, so the form-open
/// flip re-arms the walk past the roster stops and the host's D-W1-4
/// clamp cannot amputate it — Tab walks the form's full stop ladder
/// (the last stop is 8) and wraps to the panel scope. A host literal
/// drifting from the panel's law clamps the cursor at its stale
/// extent minus one and fails here (the labels-picker-enlarge plan §8
/// bug's exact shape, pinned at the derived values).
#[test]
fn us40_s5_the_host_walk_tracks_the_panel_extent_through_the_form_flip() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        // The roster posture first: 3 stops (panel, add, close).
        harness.handle.window().invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        assert_eq!(mask_facts(&*harness), (true, 3, 0), "the roster extent");
        // The form flip: the panel re-arms 9; the host's `walk-stops`
        // binds the same source, so the clamp allows the full ladder.
        harness
            .handle
            .window()
            .invoke_labels_overlay_add_requested();
        harness.driver.advance_time(0);
        assert_eq!(mask_facts(&*harness).1, 9, "the form extent");
        // Tab to the last stop and past it: cursor 8, then wrap —
        // a stale host extent (3) would clamp the cursor at 2.
        for expected in 1..=8_i32 {
            harness.stroke(stroke::parse("Tab").expect("Tab parses"));
            harness.driver.advance_time(0);
            assert_eq!(mask_facts(&*harness).2, expected, "stop {expected}");
        }
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_facts(&*harness).2, 0, "the walk wrapped");
    });
}

// -- the colour field's typed-keystroke law (#1845) -------------------

/// The colour field's typed focus fact (the m3b twin's
/// `field_holds_focus` shape, local to this member): the count the
/// `TextField` publication latch publishes on every landing.
fn text_focus_count(harness: &Harness) -> i32 {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::EditingFacts>()
        .get_text_focus_count()
}

/// The form's pushed draft hex (the colour field's display text — the
/// typed oracle's data read).
fn form_colour(harness: &Harness) -> String {
    harness
        .handle
        .window()
        .get_label_overlay_form_colour()
        .to_string()
}

/// The typed oracle's order-free half: the draft's characters as a
/// multiset (the nonce re-grab's caret position is a native
/// `TextInput` detail — the journey pins the keystroke LANDING, not
/// where it inserted).
fn sorted_chars(text: &str) -> Vec<char> {
    let mut chars: Vec<char> = text.chars().collect();
    chars.sort_unstable();
    chars
}

/// The labels colour field's typed-keystroke law (#1845 — the one
/// surface the 2026-12-12 comment left open): every re-landing of the
/// assembly-mounted colour field through the masked walk — the direct
/// Tab landing, the Tab-away/Shift+Tab hop, and the full wrap —
/// publishes `EditingFacts.text-focus-count`, so the key monopoly
/// declines the next bare printable into the focused field, the walk
/// cursor holds, and nothing dispatches until a commit (the fake
/// engine's boundary stays empty). The typed draft is asserted
/// order-free (a multiset over the seed's and the typed characters).
/// UX legs: the labels-palette journey plan §5 flow map's `field` node
/// ("type hex in colour field") with §8's seam-twin note
/// (`.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md`),
/// and the m3b plan's US-2/S1 typed twin (`.artifacts/plans/
/// 2026-12-04-m3b-board-colour-entry-ux-plan.md` — the one-to-one
/// assembly law makes this the same widget's consumer-side twin). The
/// wrap leg repeats `us40_s5`'s route as arrange only — its
/// assertions here are the publication law, disjoint from that extent
/// law.
#[test]
fn the_labels_colour_field_typed_keystrokes_ride_the_walk_re_landing() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        open_label_form(harness);

        // The arm posture: the panel scope's (the fresh conditional's
        // init grab does not take — the recorded Slint negative), so
        // the count reads 0 at the flip and the walk arms at stop 0.
        assert_eq!(
            mask_facts(&*harness),
            (true, 9, 0),
            "the form flip arms the walk at the form extent"
        );
        assert_eq!(text_focus_count(harness), 0, "the flip lands no text focus");
        let seed = form_colour(harness);

        // The direct landing: stop 1 (the title field), stop 2 (the
        // colour field).
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_facts(&*harness).2, 1, "stop 1 is the title field");
        assert!(text_focus_count(harness) > 0, "the title landing publishes");
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_facts(&*harness).2, 2, "stop 2 is the colour field");
        assert!(
            text_focus_count(harness) > 0,
            "the direct landing publishes the count"
        );
        assert_eq!(
            form_colour(harness),
            seed,
            "the landing leaves the mount seed"
        );

        // The hop: Tab away onto the SV scope (the loss half
        // publishes too), Shift+Tab back — the hop re-landing.
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_facts(&*harness).2, 3, "stop 3 is the SV scope");
        assert_eq!(
            text_focus_count(harness),
            0,
            "the field's loss publishes the decrement"
        );
        harness.stroke(stroke::parse("Shift+Tab").expect("Shift+Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            mask_facts(&*harness).2,
            2,
            "the hop re-lands the colour field"
        );
        assert!(
            text_focus_count(harness) > 0,
            "the hop re-landing publishes the count"
        );

        // The first keystroke rides: the monopoly declines the bare
        // printable into the focused field.
        harness.type_text("f");
        harness.driver.advance_time(0);
        let mut expected: Vec<char> = seed.chars().chain("f".chars()).collect();
        expected.sort_unstable();
        assert_eq!(
            sorted_chars(&form_colour(harness)),
            expected,
            "the typed keystroke lands in the field's draft"
        );
        assert_eq!(
            mask_facts(&*harness).2,
            2,
            "the keystroke does not move the walk"
        );
        harness.assert_commands(&[]);

        // The wrap landing: Tab through the form's tail stops
        // (`us40_s5`'s route, arrange only), wrap to the panel scope,
        // then walk back onto the colour field.
        for stop in 3..=8_i32 {
            harness.stroke(stroke::parse("Tab").expect("Tab parses"));
            harness.driver.advance_time(0);
            assert_eq!(mask_facts(&*harness).2, stop, "stop {stop}");
        }
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_facts(&*harness).2, 0, "the walk wrapped");
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_facts(&*harness).2, 1, "the wrapped walk re-enters");
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            mask_facts(&*harness).2,
            2,
            "the wrap re-lands the colour field"
        );
        assert!(
            text_focus_count(harness) > 0,
            "the wrap re-landing publishes the count"
        );

        // The second keystroke rides the wrap re-landing the same way.
        harness.type_text("a");
        harness.driver.advance_time(0);
        let mut expected: Vec<char> = seed.chars().chain("fa".chars()).collect();
        expected.sort_unstable();
        assert_eq!(
            sorted_chars(&form_colour(harness)),
            expected,
            "the wrap re-landing takes the next keystroke"
        );
        assert_eq!(
            mask_facts(&*harness).2,
            2,
            "the cursor holds through the wrap"
        );
        harness.assert_commands(&[]);
    });
}
