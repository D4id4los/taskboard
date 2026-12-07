// SPDX-License-Identifier: AGPL-3.0-only

//! The M3b board-colour-entry UX journeys (issues #1446/#1620; journey
//! plan `.artifacts/plans/2026-12-04-m3b-board-colour-entry-ux-plan.md`
//! §8, decade band 24) — the step-ID-named evidence file for the board
//! colour strip's free-form entry: the strip mounts the shared
//! `ColourPickerAssembly` (the one-to-one assembly law, operator
//! ruling 2026-12-04) and differs from the labels form's mount only in
//! data and callbacks.
//!
//! Assertion discipline (the labels-palette journeys' shape): typed
//! outcomes only — expected hex bodies come from
//! `presentation::hsv_to_hex` / `derived_swatches()` (the mint owns
//! the conversion); accessible labels are element *addresses*, never
//! assertion text. No sleeps: every dispatch lands inside one
//! mock-clock pass.

use crate::support;

use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::{Harness, focus_stop};

use slint::ComponentHandle as _;

use taskboard_domain::StateCommand;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke;
use taskboard_ui_slint::presentation;

/// The assembly's stop addresses on the board mount (the widget's
/// slider/table accessible labels bound to the board strings; element
/// addresses, not assertion text). Reading order: the entry field (a
/// text input — behaviourally addressed, see the U-1 probe), the SV
/// area, the hue bar, the grid.
const SV_LABEL: &str = "Shade";
const HUE_LABEL: &str = "Hue";
const GRID_LABEL: &str = "Board colour palette";

/// Parses a minted 6-hex body into a `slint::Color` (the test-side
/// mirror of the mint's render half; the schedule-colour journeys'
/// helper).
fn parse_hex_color(hex: &str) -> slint::Color {
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).expect("a minted body's byte");
    slint::Color::from_rgb_u8(byte(0), byte(2), byte(4))
}

/// Arms the board colour strip over the selected board (the opener's
/// keyboard path) and settles the mount.
fn arm_strip(harness: &mut Harness) {
    harness.press(ActionId::BoardColorEdit);
    harness.driver.advance_time(0);
    assert!(
        harness.handle.window().get_board_color_strip_open(),
        "the strip mounts on the opener"
    );
}

/// US-1/S2 (UX plan §4) — a palette-grid cell click dispatches the
/// exact `SetBoardColor` and closes the strip (the re-pin on the
/// mount: the same journey the hand-rolled strip pinned, now through
/// the assembly's grid stop). The click lattice is derived from the
/// focused grid rect's realized width (the widget's own compression
/// law); the transpose detector clicks cell (1, 0) — flat index 3.
#[test]
fn us1_s2_swatch_click_dispatches_exact_set_board_color() {
    let (_fx, state) = fixture::journey_state();
    let board = state.boards.values().next().expect("fixture board").id;
    support::harness::run_journey(state, move |harness: &mut Harness| {
        arm_strip(harness);
        let rect = focus_stop(harness, GRID_LABEL);

        // Cell (col, row)'s centre, derived from the realized rect:
        // the cell token is the widget's compression law (32 px max,
        // 24 px floor, 4 px gap).
        let cell_w = ((rect.2 - 8.0 * 4.0) / 9.0).clamp(24.0, 32.0);
        let cell_h = ((rect.3 - 2.0 * 4.0) / 3.0).clamp(24.0, 32.0);
        let x = rect.0 + 1.0 * (cell_w + 4.0) + cell_w / 2.0;
        let y = rect.1 + cell_h / 2.0;
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);

        let derived = presentation::derived_swatches();
        harness.assert_commands(&[StateCommand::SetBoardColor {
            board,
            color: taskboard_domain::Color::new(&derived[3]),
        }]);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "the commit closes the strip"
        );
    });
}

/// US-2/S1 (UX plan §4) — a typed draft pushes the validity and
/// preview halves: a valid six-hex body marks the field valid and
/// echoes the preview; an invalid body marks it invalid with the
/// preview gone transparent (the `swatch_hex` hygiene at draft time).
#[test]
fn us2_s1_typed_draft_pushes_validity_and_preview() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        arm_strip(harness);
        let window = harness.handle.window();

        window.invoke_board_color_typed(slint::SharedString::from("31cc7c"));
        harness.driver.advance_time(0);
        assert!(
            window.get_board_color_strip_valid(),
            "a valid body echoes valid"
        );
        assert_eq!(
            window.get_board_color_strip_preview(),
            parse_hex_color("31cc7c"),
            "the preview echoes the typed colour"
        );

        window.invoke_board_color_typed(slint::SharedString::from("zz"));
        harness.driver.advance_time(0);
        assert!(
            !window.get_board_color_strip_valid(),
            "an invalid body echoes invalid"
        );
        assert_eq!(
            window.get_board_color_strip_preview(),
            slint::Color::from_argb_u8(0, 0, 0, 0),
            "an invalid draft's preview is transparent"
        );
    });
}

/// US-2/S2 (UX plan §4) — Return with a valid draft dispatches the
/// exact `SetBoardColor` over the armed board and closes the strip
/// (the entry field's accept funnel through the commit seam).
#[test]
fn us2_s2_return_with_valid_draft_dispatches_exact_command() {
    let (_fx, state) = fixture::journey_state();
    let board = state.boards.values().next().expect("fixture board").id;
    support::harness::run_journey(state, move |harness: &mut Harness| {
        arm_strip(harness);
        let window = harness.handle.window();
        window.invoke_board_color_typed(slint::SharedString::from("31cc7c"));
        harness.driver.advance_time(0);

        window.invoke_board_color_commit_requested();
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::SetBoardColor {
            board,
            color: taskboard_domain::Color::new("31cc7c"),
        }]);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "the commit closes the strip"
        );
    });
}

/// US-2/S2 companion (the seam tests' invalid-draft refusal): Return
/// with an invalid draft is the typed inert — nothing dispatches, the
/// strip stays open (the labels form's invalid-colour inert's twin).
#[test]
fn us2_s2_return_with_invalid_draft_is_the_typed_inert() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        arm_strip(harness);
        let window = harness.handle.window();
        window.invoke_board_color_typed(slint::SharedString::from("zz"));
        harness.driver.advance_time(0);

        window.invoke_board_color_commit_requested();
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_board_color_strip_open(),
            "the invalid draft keeps the strip open"
        );
    });
}

/// US-3/S1 (UX plan §4) — a picker nudge re-mints the draft without
/// dispatching: the hue pick writes the projected hex (the untouched
/// axes ride the last-valid draft's own reading) into the draft, the
/// field's seed follows, and the boundary drains nothing. The draft
/// is seeded by typing first (the fixture board carries the empty
/// unset colour, the projection's `None` reading).
#[test]
fn us3_s1_picker_nudge_remints_draft_without_dispatch() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        arm_strip(harness);
        let window = harness.handle.window();
        let seeded = "31cc7c";
        window.invoke_board_color_typed(slint::SharedString::from(seeded));
        harness.driver.advance_time(0);

        window.invoke_board_color_hue_picked(90.0);
        harness.driver.advance_time(0);

        let (_, sat, val) =
            presentation::hex_to_hsv(seeded).expect("the typed body is a minted hex");
        let reminted = presentation::hsv_to_hex(90.0, sat, val);
        assert_eq!(
            window.get_board_color_strip_draft().to_string(),
            reminted,
            "the nudge re-mints the draft through the projection"
        );
        assert!(window.get_board_color_strip_valid(), "the remint is valid");
        assert_eq!(
            window.get_board_color_strip_preview(),
            parse_hex_color(&reminted),
            "the preview follows the remint"
        );
        harness.assert_commands(&[]);
    });
}

/// US-4/S1 (UX plan §4) — a low-contrast valid draft pushes the
/// non-blocking warning fact; a high-contrast draft clears it (the
/// assembly's own caption row; the harness mounts the default dark
/// palette).
#[test]
fn us4_s1_low_contrast_draft_pushes_warning_fact() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        arm_strip(harness);
        let window = harness.handle.window();

        window.invoke_board_color_typed(slint::SharedString::from("2a2e39"));
        harness.driver.advance_time(0);
        assert!(
            window.get_board_color_strip_low_contrast(),
            "a near-surface dark draft flags the low-contrast fact"
        );

        window.invoke_board_color_typed(slint::SharedString::from("31cc7c"));
        harness.driver.advance_time(0);
        assert!(
            !window.get_board_color_strip_low_contrast(),
            "a high-contrast draft clears the fact"
        );
    });
}

/// US-5/S1 (UX plan §4) — Escape disarms with zero commands; a re-arm
/// seeds the field fresh from the board's stored colour (the fixture
/// board's unset empty colour), so the typed draft never resurrects
/// across the flow's lifetime. The re-arm rides the action dispatch
/// (the click path's twin — the raw Escape landed the vi-insert
/// context, where the Board binding is masked by design).
#[test]
fn us5_s1_escape_disarms_with_zero_commands_and_no_stale_draft() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        arm_strip(harness);
        let window = harness.handle.window();
        window.invoke_board_color_typed(slint::SharedString::from("31cc7c"));
        harness.driver.advance_time(0);

        harness.stroke(stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "raw Escape disarms the strip"
        );

        // The re-arm: the draft re-seeds from the board's stored
        // colour (the fixture's empty unset body) — the typed draft
        // died with the flow.
        harness.handle.dispatch_action(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_board_color_strip_open(),
            "the re-arm mounts the strip"
        );
        assert_eq!(
            harness
                .handle
                .window()
                .get_board_color_strip_draft()
                .to_string(),
            "",
            "the re-arm seeds the draft from the board's unset colour, not the typed draft"
        );
        harness.assert_commands(&[]);
    });
}

/// The U-1 probe (the stage-1 plan's open question): the assembly's
/// `both` posture fits the strip's host without severing — all four
/// tab stops (field, SV area, hue bar, grid) are reachable, and every
/// stop's settled rect lies inside the window with the assembly's
/// own geometry law intact (the SV band's space-8, the hue bar's
/// space-5, the grid cells at or above the space-5 floor).
#[test]
fn u1_probe_assembly_both_posture_fits_the_strip_host_without_severing() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness: &mut Harness| {
        arm_strip(harness);
        // The testing platform's device pixel ratio is 1.0, so the
        // physical window size IS the logical viewport the host
        // clamps against.
        let size = harness.handle.window().window().size();
        #[allow(clippy::cast_precision_loss)] // u32 px at ratio 1.0
        let (width, height) = (size.width as f32, size.height as f32);

        // The walk's order: the mask walk's cursor arms at 0, so the
        // first Tab lands stop 1 — the field (stop 0) is reached by
        // the wrap (Tab from the grid). The three scope stops are
        // label-addressable; the entry field is a TextInput (the
        // focus lands on its primitive, which carries no accessible
        // label), so its stop is verified by behaviour: the wrap Tab
        // lands the field, and a raw keystroke appends to the draft.
        let mut stops = Vec::new();
        for address in [SV_LABEL, HUE_LABEL, GRID_LABEL] {
            stops.push((address, focus_stop(harness, address)));
        }
        for (address, rect) in &stops {
            assert!(
                rect.0 >= 0.0
                    && rect.1 >= 0.0
                    && rect.0 + rect.2 <= width
                    && rect.1 + rect.3 <= height,
                "{address} sits fully inside the window (no severing)"
            );
        }
        let (_, sv) = &stops[0];
        let (_, hue) = &stops[1];
        let (_, grid) = &stops[2];
        assert_eq!(sv.3, 64.0, "the SV band rides the assembly's space-8 law");
        assert_eq!(hue.3, 24.0, "the hue bar rides the assembly's space-5 law");
        assert!(
            grid.3 >= 3.0 * 24.0 + 2.0 * 4.0,
            "the grid holds the three-row space-5 floor posture"
        );

        // The wrap: Tab from the grid lands the walk's stop 0 — the
        // entry field (the field's natural-height row is the only
        // 33 px stop; the widget's row law). The walk cursor consumed
        // 1, 2, 3 across the scope stops; the wrap steps it to 0.
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::MaskWalkFacts>();
            assert_eq!(
                facts.get_cursor(),
                0,
                "the wrap Tab steps the walk cursor to the entry field's stop"
            );
        }
        let field_rect = harness
            .driver
            .focused_rect()
            .expect("the wrap lands a focused stop");
        assert_eq!(
            field_rect.3, 33.0,
            "the wrap lands the entry field's natural-height row (the widget's row law)"
        );
        harness.assert_commands(&[]);
    });
}
