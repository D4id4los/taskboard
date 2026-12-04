// SPDX-License-Identifier: AGPL-3.0-only

//! The M3b overlay-stacking journeys (#1254 stage A): the raw-pointer
//! click-consumption pins over the window-level host stacks — the
//! sweep's behavior halves on the real `AppWindow`.
//!
//! The pointer facts these journeys pin are the HOST GRAMMAR's
//! today-outcomes (the dismissal underlay of a later-mounted host is
//! hit-tested before every earlier host's panel), which the
//! recommended ruling R-1(c) would make the permanent contract. If
//! the operator rules R-1(b) (underlay-click forwarding) for a pair,
//! THAT pair's journey is re-pinned to the forwarded outcome in the
//! same commit that lands the rule — none of these pins is a
//! limitation pin, and none may be weakened to pass.
//!
//! Pair table: `tests/inventory/overlay_host_stacking_inventory.rs`;
//! doc annex: `docs/widget_interactions.org` ("Stacked window-level
//! overlay hosts", law pending R-1).

use crate::journeys_support::{open_setter, press_preset, state_habit};
use crate::support;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::Preset;

/// The recorded point of a labelled element's clickable surface (the
/// accessible-button match when a container shares the label),
/// captured BEFORE a newer host mount can cover it — never
/// element-query under a mounted overlay (#1023) — and after the
/// settle pass (the fresh-mount layout delivery: a clock tick plus a
/// parked hover, the menu-shell probe's recorded idiom).
fn point_of(harness: &mut Harness, label: &str) -> (f32, f32) {
    harness.driver.advance_time(0);
    harness.driver.hover_at(1.0, 99_999.0);
    harness.driver.advance_time(0);
    let candidates = harness.driver.find_all_by_label(label);
    let element = candidates
        .iter()
        .find(|e| e.is_accessible_button())
        .or_else(|| candidates.first())
        .unwrap_or_else(|| panic!("the element {label:?} is mounted"));
    support::driver::centre(element)
}

// -- US-1: the editor + picker pair (the #1206 contract face) ----------
// (The picker-mount re-anchoring's geometry pins live at the probe
// layer — the om suite's `om_us2_s2_*` disjointness / keep-alive
// tests; the journey layer adds the raw-click consumption, not a
// duplicate.)

/// `us1_s2` (the #1206 regression pin, in the contract's terms): with
/// the picker open, a raw click aimed at the editor's clear
/// affordance resolves through the picker's dismissal underlay — the
/// picker drops, the editor and its typed buffer stay armed, and the
/// SECOND click at the same point reaches the affordance (the
/// staged clear routes `edited("")`).
#[test]
fn us1_s2_editor_affordance_click_reaches_editor_under_picker() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        // The editor opens with the picker default-open (r4 D25);
        // close it via the toggle so the buffer can be typed first.
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_task_model().date_picker_open);
        harness.clear_seeded();
        harness.type_text("2030-03-01");
        // Record the affordance's point while it is uncovered.
        let clear_point = point_of(harness, "Clear");
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(window.get_task_model().date_picker_open);
            assert!(window.get_task_model().due_open, "the editor is armed");
        }

        // Click 1: the picker's underlay consumes it (the picker
        // drops; nothing else acts).
        harness.driver.click_at(clear_point.0, clear_point.1);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().date_picker_open,
                "the raw click on the editor panel resolves to the \
                 picker's dismissal (the underlay law's two-click path)"
            );
            assert!(window.get_task_model().due_open, "the editor stays armed");
            assert_eq!(
                window.get_task_model().due_text,
                "2030-03-01",
                "the consumed click never reached the affordance: the \
                 typed buffer is intact"
            );
        }

        // Click 2: the same point now reaches the affordance.
        harness.driver.click_at(20.0, 20.0);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(
            window.get_task_model().due_text.is_empty(),
            "the second click reaches the clear affordance (the staged \
             clear routed edited(\"\"))"
        );
    });
}

// -- US-2: the track panel + grid pair (the discriminating pair) ------

/// `us2_s2` (the sweep's discriminating pair): with the track form's
/// date grid open over the entries panel, a raw click on the panel
/// area the grid does not cover (the date row — the grid's own
/// anchor, uncovered by G-2) resolves through the grid's dismissal
/// underlay — the grid drops and the toggle does NOT act — and the
/// SECOND click at the same point reaches the panel's toggle (the
/// grid re-opens). Under the recommended R-1(c) this two-click path
/// IS the ruled outcome and this pin is permanent; under R-1(b) the
/// outcome changes and this journey is re-pinned in the ruling's
/// commit.
#[test]
fn us2_s2_panel_click_dismisses_the_grid_first_and_the_second_click_lands() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        press_preset(&mut *harness, Preset::Standard, ActionId::NavFocusDown);
        press_preset(&mut *harness, Preset::Standard, ActionId::TaskEdit);
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_track_form_open());

        // Record the toggle's point while the grid is closed.
        let toggle_point = point_of(harness, "Calendar");
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_track_form_grid_open(),
            "the calendar toggle opened the grid overlay"
        );

        // Click 1 on the uncovered panel area: the grid's underlay
        // consumes it (the grid drops; the toggle does not act).
        harness.driver.click_at(toggle_point.0, toggle_point.1);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_track_form_grid_open(),
                "the panel click dismisses the grid first (the \
                 underlay law's two-click path)"
            );
            assert!(
                window.get_track_form_open(),
                "the form survives the grid's dismissal"
            );
        }

        // Click 2: the same point reaches the panel's toggle.
        harness.driver.click_at(toggle_point.0, toggle_point.1);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_track_form_grid_open(),
            "the second click lands on the panel (the grid re-opens)"
        );
    });
}

/// `us2_s3`: with the grid open, a day-cell click lands the picked
/// date in the form's date field — the child picker completes (the
/// grid drops, its flag mirrors the ended level) and the parent form
/// formats the returned date into its date text.
#[test]
fn us2_s3_grid_day_click_lands_in_form_field() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        press_preset(&mut *harness, Preset::Standard, ActionId::NavFocusDown);
        press_preset(&mut *harness, Preset::Standard, ActionId::TaskEdit);
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_track_form_grid_open());

        // A day-cell click lands the date in the form's field (the
        // 15th is in-month for the seeded draft's grid, cell index
        // 1 + 14 — the row offset plus the month day).
        harness
            .handle
            .window()
            .invoke_track_form_day_clicked(1 + 14);
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert!(
            !window.get_track_form_grid_open(),
            "the day click completes the child picker (the grid drops)"
        );
        assert!(
            !window.get_track_form_date_text().is_empty(),
            "the picked date lands in the form's date field"
        );
    });
}

// -- US-3: the modal + dropdown pair (#813's sanctioned order) --------

/// `us3_s1`: with the capture modal up, its target-board field arms
/// the ONE generic dropdown host — the deliberately-last mount (#813)
/// — whose flyout paints and hit-tests above the modal scrim.
#[test]
fn us3_s1_dropdown_mounts_above_modal_scrim() {
    let (state, _board_a, _board_b, _idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_capture_open());

        harness.driver.click_by_label("Capture target");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);

        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::DropdownFacts>();
        assert!(facts.get_open(), "the field click armed the dropdown host");
        assert!(
            facts.get_consumer() == taskboard_ui_slint::DropdownConsumer::CaptureTarget,
            "the capture modal's consumer discriminates the flyout"
        );
        assert!(
            harness.handle.window().get_capture_open(),
            "the modal stays up under the flyout"
        );
    });
}

/// `us3_s2` (#813's behavioral face): with the capture modal up and
/// its dropdown flyout open, a raw click on a flyout row acts (the
/// pick lands) and never resolves the modal — no accept, no dismiss.
#[test]
fn us3_s2_flyout_row_click_reaches_row_above_modal() {
    let (state, _board_a, _board_b, idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_capture_open());

        harness.driver.click_by_label("Capture target");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::DropdownFacts>()
                .get_open()
        );

        // The raw click on the flyout row (hit-tested above the
        // modal's scrim by the #813 mount order). The row's point
        // reads the host's mirrored facts, never the element query:
        // the virtualized ListView's fresh rows report stale geometry
        // (#1023's class). Rows are space-6 tall (the flyout's
        // one-space-6 pitch, `dropdown-flyout.slint`); the flyout's
        // rows ARE the capture options (option 0 is the inbox), so
        // the row index is the capture index.
        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::DropdownFacts>();
        let row = usize::try_from(idx).expect("the capture index indexes the flyout");
        assert_eq!(
            facts
                .get_rows()
                .row_data(row)
                .expect("the flyout carries the board's row")
                .label
                .as_str(),
            "Zeta Project",
            "the flyout's row discriminates the second board"
        );
        let row_x = facts.get_anchor_x() + facts.get_anchor_width() / 2.0;
        #[allow(clippy::cast_precision_loss)] // a bounded row index into a pixel offset
        let row_y = facts.get_panel_y() + 24.0 * (row as f32 + 0.5);
        harness.driver.click_at(row_x, row_y);
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert_eq!(
            window.get_capture_target_index(),
            idx,
            "the flyout row's click lands the pick above the modal"
        );
        assert!(
            window.get_capture_open(),
            "the row click never resolves the modal (no accept, no \
             dismiss — the modal is untouched)"
        );
        assert!(
            !window
                .global::<taskboard_ui_slint::DropdownFacts>()
                .get_open(),
            "the select-close drops the flyout"
        );
    });
}

// -- US-4: the exclusivity rows (the quota vs setter candidate) -------

/// `us4_s1` (the sweep's settled exclusivity row): with the timer
/// setter popover armed, a click on the quota popover's opener is
/// INERT — whichever host layer sits over the opener at this
/// geometry (the setter's absorbing panel, or its dismissal underlay)
/// consumes the click, and the quota's arm never runs. After a
/// deterministic dismissal of the armed setter (its bare-Escape
/// doorway arm), the SAME click arms the quota — no dead zone. The
/// exclusivity is the pointer grammar's, never an adapter
/// cross-close (the inventory's scans).
#[test]
fn us4_s1_exclusive_pair_opener_pinned() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        // Record the quota opener's point while no popover is up.
        let opener_point = point_of(harness, "0/2");
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());

        // Click 1 on the opener: consumed by the armed setter's host
        // layer — the opener's arm never runs.
        harness.driver.click_at(opener_point.0, opener_point.1);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_quota_open(),
            "the opener is inert while the setter is armed (the click \
             is consumed, the quota never arms)"
        );

        // The armed setter's deterministic dismissal: its bare-Escape
        // doorway arm (the presentation state's explicit decline).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the setter's Escape arm dismisses it"
        );

        // Click 2: the opener acts now that no host covers it.
        harness.driver.click_at(opener_point.0, opener_point.1);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_quota_open(),
            "the same click arms the quota once the setter is gone \
             (no dead zone)"
        );
    });
}
