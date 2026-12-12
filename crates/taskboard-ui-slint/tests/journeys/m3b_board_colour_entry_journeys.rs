// SPDX-License-Identifier: AGPL-3.0-only

//! The M3b board-colour-entry UX journeys (issue #1446; journey plan
//! `.artifacts/plans/2026-12-04-m3b-board-colour-entry-ux-plan.md`) —
//! the plan §8's step-ID-named evidence file for the board strip's
//! shared `ColourPickerAssembly` mount (the implementation plan's
//! chunk 2; delivers #1620's one-to-one assembly mirror).
//!
//! Assertion discipline: typed outcomes only — the exact
//! `SetBoardColor` masks at the fake-engine boundary, the pushed draft
//! halves (text/validity/preview/low-contrast), and the picker
//! projection properties. Colour values are asserted as hex strings
//! through the presentation conversions the mint owns. No label or
//! status text is ever matched. No sleeps: every dispatch lands inside
//! one mock-clock pass.
//!
//! Keyboard note (US-2/S2, US-3/S2): the Return legs drive the field's
//! real keystroke. The operator ruling (2026-12-12, option b — match
//! the labels picker) puts the strip's panel scope in focus at arm and
//! makes the entry field the masked walk's stop 1: the first Tab walks
//! to it (Shift+Tab walks back from the SV scope), and the walk's
//! clamped stops are the mount's (panel scope, field, SV, hue, grid).
//! The Return drives the widget's accept funnel (the probe tier pins
//! the funnel's ordering contract).

use crate::support;

use slint::ComponentHandle as _;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::{Harness, focus_stop};

use slint::Model as _;
use taskboard_domain::StateCommand;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke;
use taskboard_ui_slint::presentation;

/// The strip's grid's accessible address (the board mount's
/// `grid-label` — an element address, never assertion text).
const GRID_LABEL: &str = "Board colour palette";

/// The strip's entry field's typed focus fact (the field's own
/// structure, never a label read — the strip's `TextInput`'s
/// accessible-label read is None under the testing backend's a11y
/// tree, the `focused_label` seam's recorded gap).
fn field_holds_focus(harness: &Harness) -> bool {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::EditingFacts>()
        .get_text_focus_count()
        > 0
}

/// The walk cursor fact (the clamp oracle; the labels twin's
/// `mask_facts` shape, local to this member): stop 0 is the strip's
/// panel scope, stop 1 the entry field (the 2026-12-12 ruling's
/// reading order).
fn mask_cursor(harness: &Harness) -> i32 {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::MaskWalkFacts>()
        .get_cursor()
}

/// The focused item's element ids (the labels twin's structural
/// address — the scope carries no accessible label under the testing
/// backend's a11y tree, so the scope stop's landing is read through
/// the element id, never label text).
fn focused_carries(harness: &Harness, element_id: &str) -> bool {
    use i_slint_core::item_tree::{ItemRc, ParentItemTraversalMode};
    use i_slint_core::window::WindowInner;
    let focused = WindowInner::from_pub(harness.handle.window().window())
        .focus_item
        .borrow()
        .upgrade();
    let Some(item) = focused else {
        return false;
    };
    let ids = |item: &ItemRc| {
        let count = item.element_count().unwrap_or(0);
        (0..count)
            .filter_map(|index| item.element_type_names_and_ids(index))
            .flatten()
            .filter_map(|(_, id)| {
                if id.is_empty() {
                    None
                } else {
                    Some(id.clone())
                }
            })
            .collect::<Vec<_>>()
    };
    // The runtime qualifies ids with their component ("AppWindow::
    // strip-panel-scope"); the structural address is the bare id.
    let chain = std::iter::successors(Some(item), |parent| {
        parent.parent_item(ParentItemTraversalMode::StopAtPopups)
    })
    .flat_map(|item| ids(&item))
    .map(|id| id.rsplit("::").next().unwrap_or(&id).to_owned())
    .collect::<Vec<_>>();
    chain.iter().any(|id| id == element_id)
}

/// Focuses the strip's entry field: under the 2026-12-12 ruling the
/// arm-time landing holds the panel scope, so the helper walks the
/// masked stops until the field holds focus (the walk's stop 1, or
/// the wrap from the tail). Returns the focused rect (the #1023-safe
/// geometry seam, the `focus_stop` shape).
fn focus_field(harness: &mut Harness) -> (f32, f32, f32, f32) {
    for _ in 0..12 {
        if field_holds_focus(harness) {
            break;
        }
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
    }
    assert!(
        field_holds_focus(harness),
        "the strip's entry field is reachable through the walk"
    );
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
    panic!("the entry field's rect settles within the deadline");
}

/// The fixture board whose colour the strip arms over (the journey
/// fixture's first board — the same board `us29_s2`'s shape arms).
fn armed_board(state: &taskboard_domain::AppState) -> taskboard_domain::BoardId {
    state.boards.values().next().expect("fixture board").id
}

/// Parses a minted 6-hex body into a `slint::Color` (the test-side
/// mirror of the mint's render half).
fn parse_hex_color(hex: &str) -> slint::Color {
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).expect("a minted body's byte");
    slint::Color::from_rgb_u8(byte(0), byte(2), byte(4))
}

/// The board-bar segment row's pushed colour for the selected board.
fn bar_segment_colour(harness: &Harness) -> slint::Color {
    let bar = harness.handle.window().get_board_bar_model();
    bar.segments
        .row_data(usize::try_from(bar.selected).unwrap_or(usize::MAX))
        .expect("the selected segment row")
        .color
}

/// US-1/S1 (W-1) — the board context menu's colour row arms the strip:
/// the menu closes first (the invoke funnel), `Flow::BoardColorPick`
/// arms over the selected board, and the strip mounts.
#[test]
fn us1_s1_menu_row_arms_the_board_colour_strip() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness
            .handle
            .window()
            .invoke_board_segment_context_requested(0, 200.0, 200.0);
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Board color…");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_board_color_strip_open(),
            "the colour row armed the strip"
        );
    });
}

/// US-1/S2 (W-1) — a swatch click on the mounted assembly dispatches
/// the exact `SetBoardColor` and ends the flow (the strip unmounts).
#[test]
fn us1_s2_swatch_click_dispatches_exact_set_board_color() {
    let (_fixture, state) = fixture::journey_state();
    let board = armed_board(&state);
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        let derived = presentation::derived_swatches();
        harness.handle.window().invoke_board_color_picked(6);
        let orange_dark = derived[6].clone();
        harness.assert_commands(&[StateCommand::SetBoardColor {
            board,
            color: taskboard_domain::Color::new(&orange_dark),
        }]);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "the commit ends the flow — the strip unmounts"
        );
    });
}

/// US-1/S3 — the board bar echoes the recolour: after the swatch
/// commit's refresh pass and the engine echo's apply, the selected
/// segment's pushed colour is the exact swatch.
#[test]
fn us1_s3_board_bar_echoes_the_recolour() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        let derived = presentation::derived_swatches();
        harness.handle.window().invoke_board_color_picked(6);
        harness.driver.advance_time(0);
        // The engine's echo applies the command to the shared state;
        // the bar's next push carries the recolour.
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        assert_eq!(
            bar_segment_colour(harness),
            parse_hex_color(&derived[6]),
            "the board bar's segment carries the committed swatch"
        );
    });
}

/// US-1/S4 / US-5's pointer twin (W-7) — an outside click dismisses:
/// the underlay's click ends the flow with zero commands dispatched.
#[test]
fn us1_s4_outside_click_cancels_with_nothing_dispatched() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.driver.set_window_size(1000, 900);
        harness.driver.advance_time(0);
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_board_color_strip_open(),
            "the strip armed"
        );
        // The bottom-left corner: far from the panel hanging below the
        // board bar (the anchor is top-of-window chrome).
        harness.driver.click_at(10.0, 880.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "the outside click dismissed the strip"
        );
        harness.assert_commands(&[]);
    });
}

/// US-2/S1 (W-2) — typed hex pushes the draft halves: the draft text
/// echoes, the validity fact flips with `Color::parse`, and the
/// preview echo mints/transparent-izes with it — nothing dispatches.
#[test]
fn us2_s1_typed_draft_pushes_validity_and_preview() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);

        harness
            .handle
            .window()
            .invoke_board_color_typed(slint::SharedString::from("3a70d6"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .get_board_color_strip_draft()
                .to_string(),
            "3a70d6",
            "the typed draft echoes"
        );
        assert!(
            harness.handle.window().get_board_color_strip_draft_valid(),
            "the valid mint"
        );
        assert_eq!(
            harness.handle.window().get_board_color_strip_preview(),
            parse_hex_color("3a70d6"),
            "the preview echo mints the draft"
        );

        // An invalid intermediate: the validity echo flips and the
        // preview goes transparent (the `swatch_hex` hygiene).
        harness
            .handle
            .window()
            .invoke_board_color_typed(slint::SharedString::from("zz"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_board_color_strip_draft_valid(),
            "the invalid echo"
        );
        assert_eq!(
            harness.handle.window().get_board_color_strip_preview(),
            slint::Color::default(),
            "an invalid draft renders no preview"
        );
        harness.assert_commands(&[]);
    });
}

/// US-2/S2 (W-3) — typing into the field and pressing Return
/// dispatches the exact `SetBoardColor` and closes the strip (the
/// field's accept funnel: the typed text IS the draft, then the
/// commit). The operator ruling (2026-12-12, option b — match the
/// labels picker, #1446) moves the arm-time focus onto the strip's
/// panel scope: the entry field does NOT hold it, the first Tab walks
/// to the field (the masked walk's stop 1), and the typed text then
/// builds the draft — the labels picker's focus shape, pinned here.
#[test]
fn us2_s2_return_with_valid_draft_dispatches_exact_command() {
    let (_fixture, state) = fixture::journey_state();
    let board = armed_board(&state);
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);
        // The ruled arm-time posture (the labels picker's shape): the
        // panel scope holds focus — the entry field does not — and the
        // walk cursor sits on the scope's stop.
        assert!(
            !field_holds_focus(harness),
            "the arm-time focus lands on the panel scope, not the entry field"
        );
        assert_eq!(mask_cursor(harness), 0, "the panel scope is walk stop 0");

        // The first Tab: the masked walk lands the entry field.
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert!(
            field_holds_focus(harness),
            "the first Tab puts focus on the entry field"
        );
        assert_eq!(mask_cursor(harness), 1, "the entry field is walk stop 1");

        harness.type_text("3a70d6");
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .get_board_color_strip_draft()
                .to_string(),
            "3a70d6",
            "the typed characters build the draft"
        );

        harness.stroke(stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);

        harness.assert_commands(&[StateCommand::SetBoardColor {
            board,
            color: taskboard_domain::Color::new("3a70d6"),
        }]);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "the commit ends the flow"
        );
    });
}

/// US-2 AC-2 (W-3's refusal half) — Return with an invalid draft
/// refuses: nothing dispatches and the strip stays armed. The typed
/// draft rides the ruled arm shape: one Tab from the panel scope onto
/// the entry field, then the keystrokes.
#[test]
fn us2_s2_invalid_return_refuses_and_stays_armed() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        harness.type_text("zz9");
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_board_color_strip_draft_valid(),
            "the fixture draft is invalid"
        );

        harness.stroke(stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);

        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_board_color_strip_open(),
            "the refused commit leaves the strip armed"
        );
    });
}

/// US-2/S3 — the board bar echoes the typed recolour: the committed
/// draft lands on the selected segment's pushed colour. The typed
/// draft rides the ruled arm shape: one Tab from the panel scope onto
/// the entry field, then the keystrokes.
#[test]
fn us2_s3_board_bar_echoes_the_typed_recolour() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        harness.type_text("3a70d6");
        harness.driver.advance_time(0);
        harness.stroke(stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        // The engine's echo applies the command to the shared state;
        // the bar's next push carries the recolour.
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        assert_eq!(
            bar_segment_colour(harness),
            parse_hex_color("3a70d6"),
            "the board bar's segment carries the typed colour"
        );
    });
}

/// US-3/S1 (W-4/W-5) — a picker nudge re-mints the draft without
/// dispatching: the hue rewrite keeps the last-valid draft's untouched
/// axes (the arm-time seed is the lenient empty body — the labels
/// twin's `(hue, 1, 1)` fallback), the SV rewrite keeps the hue, the
/// preview echo follows. Nothing dispatches until the commit
/// affordance.
#[test]
fn us3_s1_picker_nudge_remints_draft_without_dispatch() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);

        // The hue seam: the untouched axes ride the invalid seed's
        // fallback (the labels twin's `unwrap_or((hue, 1, 1))`).
        harness.handle.window().invoke_board_color_hue_picked(210.0);
        harness.driver.advance_time(0);
        let projected = presentation::hsv_to_hex(210.0, 1.0, 1.0);
        assert_eq!(
            harness
                .handle
                .window()
                .get_board_color_strip_draft()
                .to_string(),
            projected,
            "the hue nudge re-mints the draft"
        );
        assert_eq!(
            harness.handle.window().get_board_color_strip_preview(),
            parse_hex_color(&projected),
            "the preview echo follows the re-mint"
        );
        harness.assert_commands(&[]);

        // The SV seam: the hue axis holds.
        harness
            .handle
            .window()
            .invoke_board_color_sat_val_picked(0.5, 0.8);
        harness.driver.advance_time(0);
        let (hue, _, _) = presentation::hex_to_hsv(&projected).expect("the minted draft mints");
        let reprojected = presentation::hsv_to_hex(hue, 0.5, 0.8);
        assert_eq!(
            harness
                .handle
                .window()
                .get_board_color_strip_draft()
                .to_string(),
            reprojected,
            "the SV nudge keeps the hue axis"
        );
        harness.assert_commands(&[]);
    });
}

/// US-3/S2 (W-3's picked half) — Return commits the picked colour: the
/// re-minted draft (not the arm-time seed) dispatches verbatim. The
/// gesture's focus lands on the picker scope (the pointer drag's own
/// grab — the seam invoke is preceded by the scope's focus, the real
/// gesture's shape), so the field's display text follows the re-mint
/// through the widget's gesture re-seed edge.
#[test]
fn us3_s2_return_commits_the_picked_colour() {
    let (_fixture, state) = fixture::journey_state();
    let board = armed_board(&state);
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);
        let picked = presentation::hsv_to_hex(120.0, 1.0, 1.0);

        // The real gesture's focus shape: the drag grabs the picker
        // scope (the field lets go — the gesture re-seed's gate).
        // The scope is walk stop 2 under the ruling's reading order
        // (panel scope, field, SV, hue, grid).
        harness.focus_scope(|w| w.invoke_mask_focus(2), "Shade");
        harness.handle.window().invoke_board_color_hue_picked(120.0);
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .get_board_color_strip_draft()
                .to_string(),
            picked,
            "the picked draft holds"
        );

        // The user walks back to the field and commits.
        focus_field(harness);
        harness.stroke(stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::SetBoardColor {
            board,
            color: taskboard_domain::Color::new(&picked),
        }]);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "the picked commit ends the flow"
        );
    });
}

/// US-4/S1 (W-6) — the low-contrast fact pushes with the draft: a
/// draft under 3:1 against the strip's panel surface pushes true, a
/// legible draft pushes false (typed outcomes — never caption text).
#[test]
fn us4_s1_low_contrast_draft_pushes_warning_fact() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);

        // A near-surface dark tone (the presentation unit test's
        // exact below-3:1 pair against the dark `surface-raised`).
        harness
            .handle
            .window()
            .invoke_board_color_typed(slint::SharedString::from("2a2e39"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_board_color_strip_low_contrast(),
            "the below-3:1 draft pushes the warning fact"
        );

        // The palette's first base is a legible tone on the surface.
        let legible = presentation::derived_swatches()[0].clone();
        harness
            .handle
            .window()
            .invoke_board_color_typed(slint::SharedString::from(legible.as_str()));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_board_color_strip_low_contrast(),
            "a legible draft clears the warning fact"
        );
        harness.assert_commands(&[]);
    });
}

/// US-5/S1 (W-7) — Escape disarms with a half-typed draft and zero
/// commands: the flow's dismiss funnel ends the strip, nothing
/// dispatched.
#[test]
fn us5_s1_escape_disarms_with_zero_commands() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_board_color_typed(slint::SharedString::from("31cc"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_board_color_strip_open(),
            "the strip armed"
        );

        harness.stroke(stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "Escape disarmed the strip"
        );
        harness.assert_commands(&[]);
    });
}

/// The masked walk's edge law under the 2026-12-12 ruling (option b —
/// match the labels picker): the strip's five-stop walk wraps at both
/// mask edges exactly as the labels twins pin — Tab past the grid
/// lands the panel scope (stop 0, the roster twin's wrap at
/// `focus_restore_and_board_interaction_journeys.rs`; the form-open
/// twin's at `labels_palette_journeys.rs` `us40_s5`), and Shift+Tab from
/// the scope wraps backwards to the grid (stop 4). Real key events;
/// typed outcomes only — the walk cursor, the element-id carrier and
/// the stops' accessible addresses.
#[test]
fn the_strip_walk_edges_wrap_as_the_labels_picker_does() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);
        // The arm anchor: the walk starts at the scope's stop (the
        // ruling's landing; us2_s2 pins the arm focus — here it
        // anchors the outbound leg).
        assert_eq!(mask_cursor(harness), 0, "the walk arms at the scope's stop");
        assert!(
            focused_carries(harness, "strip-panel-scope"),
            "the panel scope holds the arm focus"
        );

        // Tab to the grid: the cursor steps the ruled reading order
        // (scope, field, SV, hue, grid) and each stop lands.
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_cursor(harness), 1, "stop 1 is the entry field");
        assert!(field_holds_focus(harness), "stop 1 lands the field");
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_cursor(harness), 2, "stop 2 is the SV scope");
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Shade"),
            "stop 2 lands the SV scope"
        );
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_cursor(harness), 3, "stop 3 is the hue bar");
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Hue"),
            "stop 3 lands the hue bar"
        );
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_cursor(harness), 4, "stop 4 is the grid");
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some(GRID_LABEL),
            "stop 4 lands the grid"
        );

        // Tab past the grid: the walk wraps to the panel scope.
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_cursor(harness), 0, "the forward walk wrapped");
        assert!(
            focused_carries(harness, "strip-panel-scope"),
            "the forward wrap landed the panel scope"
        );

        // Shift+Tab from the scope: the walk wraps backwards to the
        // grid (the backwards edge).
        harness.stroke(stroke::parse("Shift+Tab").expect("Shift+Tab parses"));
        harness.driver.advance_time(0);
        assert_eq!(mask_cursor(harness), 4, "the backwards walk wrapped");
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some(GRID_LABEL),
            "the backwards wrap landed the grid"
        );
    });
}

/// The U-1 height probe (the implementation plan's unverified fact): the
/// assembly's `both` posture inside the strip's host settles without
/// severing — the entry row, the picker pair and the grid are walk-reachable
/// stops whose realized rects sit inside the window (the host's
/// viewport floor), and the grid holds its full 32 px posture (the
/// content-lifted panel width law).
#[test]
fn u1_the_assembly_fits_the_strip_host_without_severing() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        harness.driver.set_window_size(1000, 900);
        harness.driver.advance_time(0);
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);

        // Every assembly stop is walk-reachable in reading order and
        // realizes inside the window: the entry field, the SV area,
        // the hue bar, then the grid.
        let field = focus_field(harness);
        let sv = focus_stop(harness, "Shade");
        let hue = focus_stop(harness, "Hue");
        let grid = focus_stop(harness, GRID_LABEL);

        for (name, rect) in [("field", field), ("sv", sv), ("hue", hue), ("grid", grid)] {
            assert!(
                rect.1 >= 0.0 && rect.1 + rect.3 <= 900.0,
                "the {name} stop sits inside the window floor: {rect:?}"
            );
            assert!(rect.3 > 0.0, "the {name} stop realized with height");
        }
        // The reading order: the entry row, then the SV band above the
        // hue bar, then the grid.
        assert!(field.1 < sv.1, "the entry row precedes the SV area");
        assert!(sv.1 < hue.1, "the SV band sits above the hue bar");
        assert!(hue.1 < grid.1, "the hue bar precedes the grid");
        // The full posture: the grid's realized width is the 9×32 px +
        // 8×4 px lattice (the content-lifted panel width — never the
        // compressed floor regime inside the strip's host).
        assert_eq!(
            grid.2, 320.0,
            "the grid holds the full 32 px posture in the strip's host"
        );
    });
}
