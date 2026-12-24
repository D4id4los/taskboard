// SPDX-License-Identifier: AGPL-3.0-only

//! The M3b overlay-stacking journeys (#1254 stage A): the raw-pointer
//! and raw-chord pins over the window-level host stacks — the sweep's
//! behavior halves on the real `AppWindow`.
//!
//! The pointer facts these journeys pin are the HOST GRAMMAR's
//! today-outcomes (the dismissal underlay of a later-mounted host is
//! hit-tested before every earlier host's panel). The operator has
//! since RULED R-1 (2026-12-04, the hybrid: the child surfaces nest,
//! the independents run one at a time) and C-4(a): stage B's chunks
//! flip the pinned outcomes those rulings replace and re-pin the
//! flipping journeys in the same commits. The stage-A flip targets
//! carried `currently_pins` names until their chunks flipped them
//! (`us1_s2` in B2a, `us2_s2` in B2b; the `us4_s2` setter
//! stacks were re-pinned by chunk B3 — the modality rule,
//! closes-the-other). No pin may be weakened to pass.
//!
//! Pair table: `tests/inventory/overlay_host_stacking_inventory.rs`;
//! doc annex: `docs/widget_interactions.org` ("The overlay stacking
//! law" — the ruled contract, M3b stage B landed).

use crate::board_drag_and_timers_journeys::{click_popover_label, click_popover_segment};
use crate::habit_surface_journeys::{us7_habit_row_index, us7_open_palette};
use crate::journeys_support::{
    click_field_centre, local_midnight, mask_facts, open_setter, point_of, press_preset,
    run_series_pause_journey, state_habit, step_shift_tab, step_tab, tab_to, walk_open,
    window_end_utc,
};
use crate::support;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::Preset;

/// The `KeyboardState` menu mount bit (the `us4_s2` chord legs' read).
fn menu_open(harness: &Harness) -> bool {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::KeyboardState>()
        .get_menu_open()
}

/// The `KeyboardState` undo-picker mount bit (the `us4_s2` chord
/// legs' read).
fn undo_picker_open(harness: &Harness) -> bool {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::KeyboardState>()
        .get_undo_picker_open()
}

// -- US-1: the editor + picker pair (the #1206 contract face) ----------
// (The picker-mount re-anchoring's geometry pins live at the probe
// layer — the om suite's `om_us2_s2_*` disjointness / keep-alive
// tests; the journey layer adds the raw-click consumption, not a
// duplicate.)

/// `us1_s2` (US-1/S2, the ruled contract — M3b B2a): the picker is
/// the editor host's nested child panel (no underlay of its own), so
/// with the picker open ONE raw click aimed at the editor's clear
/// affordance reaches the affordance directly — the staged clear
/// routes `edited("")` on the first click, the editor stays armed,
/// and nothing dismisses. (Stage A pinned the two-click path through
/// the picker's window-level underlay; chunk B2a flipped it.)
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
            assert_eq!(window.get_task_model().due_text, "2030-03-01");
        }

        // ONE click: the child mounts no underlay, so the pointer
        // path delivers it to the affordance.
        harness.driver.click_at(clear_point.0, clear_point.1);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(
            window.get_task_model().due_text.is_empty(),
            "the first click reaches the clear affordance (the staged \
             clear routed edited(\"\"))"
        );
        assert!(
            window.get_task_model().due_open,
            "the affordance's click is never a dismissal: the editor stays armed"
        );
        assert!(
            window.get_task_model().date_picker_open,
            "the affordance's click never closes the child"
        );
    });
}

/// `us1_s3` (US-1/S3's ladder leg, the ruled C-4(a) — M3b B2a): with
/// the picker open, a raw click OUTSIDE the editor panel closes only
/// the child (the editor host's underlay resolves child-first); the
/// editor and its typed buffer stay armed. The click that follows,
/// with the child gone, settles the editor (the pre-M3b law).
#[test]
fn us1_s3_outside_click_closes_only_the_picker_then_settles_the_editor() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_task_model().date_picker_open);
        harness.clear_seeded();
        harness.type_text("2030-03-01");
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        assert_eq!(
            harness.handle.window().get_task_model().due_text,
            "2030-03-01"
        );
        harness.engine.drain();

        // Click 1, outside the editor panel (the window's top-left
        // corner, above the detail surface's field rows).
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().date_picker_open,
                "the outside click closes the child"
            );
            assert!(
                window.get_task_model().due_open,
                "the outside click closes ONLY the child: the editor stays armed"
            );
            assert_eq!(
                window.get_task_model().due_text,
                "2030-03-01",
                "the typed buffer survives the child's dismissal"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "closing the child dispatches nothing"
            );
        }

        // Click 2, the same point: the child is gone, so the parent
        // resolves — the parseable buffer commits.
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "the second outside click settles the editor"
        );
        harness.assert_commands(&[taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 3, 1))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
    });
}

// -- US-2: the track panel + grid pair (the discriminating pair) ------

/// `us2_s2` (US-2/S2, the ruled contract — M3b B2b): the grid is the
/// entries host's nested child panel (no underlay of its own), so
/// with the grid open ONE raw click aimed at the panel reaches the
/// aimed control directly — the date field takes the click (the
/// keystroke lands in it) and the grid stays open — the toggle on the
/// same row acts in that one click, and a click on the panel's dead
/// space closes ONLY the grid (the C-4(a) ladder; the form and the
/// overlay stay). (Stage A pinned the two-click path through the
/// grid's window-level underlay; chunk B2b flipped it.)
#[test]
fn us2_s2_panel_click_reaches_panel_one_click() {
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

        // Record the aimed points while the grid is closed (never an
        // element query under a mounted overlay, #1023): the date
        // field, the calendar toggle, and the dead-space band beside
        // the toggle (the form's right padding strip). All three sit
        // on the date row, which no grid leg moves (an invalid edit
        // grows the hint row BELOW the row).
        let field_point = point_of(harness, "Date");
        let toggle_point = point_of(harness, "Calendar");
        let dead_point = {
            let toggle = harness
                .driver
                .find_by_label("Calendar")
                .expect("the calendar toggle mounts");
            let pos = toggle.absolute_position();
            let size = toggle.size();
            (pos.x + size.width + 6.0, pos.y + size.height / 2.0)
        };
        let date_text_before = harness
            .handle
            .window()
            .get_track_form_date_text()
            .to_string();
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_track_form_grid_open(),
            "the calendar toggle opened the grid overlay"
        );

        // ONE click on the aimed control: the child mounts no
        // underlay, so the pointer path delivers it — the field takes
        // the click and the keystroke lands in it (never a
        // dismissal).
        harness.driver.click_at(field_point.0, field_point.1);
        harness.driver.advance_time(0);
        harness.type_text("2");
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert_eq!(
                window.get_track_form_date_text(),
                format!("{date_text_before}2"),
                "the first click reaches the aimed panel control (the \
                 keystroke lands in the date field)"
            );
            assert!(
                window.get_track_form_grid_open(),
                "the aimed click is never a dismissal: the grid stays \
                 open"
            );
            assert!(
                window.get_track_form_open(),
                "the form survives the aimed click"
            );
        }

        // The toggle on the same row: ONE click acts (its own seam
        // closes the grid — the forced-unmount pass), ONE more
        // re-opens it.
        harness.driver.click_at(toggle_point.0, toggle_point.1);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_track_form_grid_open(),
            "the toggle acts in the one click"
        );
        harness.driver.click_at(toggle_point.0, toggle_point.1);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_track_form_grid_open(),
            "the toggle re-opens the grid"
        );

        // The panel's dead space (no control aimed at): closes ONLY
        // the grid — the form and the overlay stay, nothing
        // dispatches (the C-4(a) ladder's child rung).
        harness.driver.click_at(dead_point.0, dead_point.1);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_track_form_grid_open(),
                "the dead-space click closes only the grid"
            );
            assert!(
                window.get_track_form_open(),
                "the form survives the grid's dismissal"
            );
            assert!(
                window.get_task_model().track_entries_open,
                "the overlay stays armed (the parent rung never fired)"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "closing the child dispatches nothing"
            );
        }
    });
}

/// The track FORM face's dead band absorbs without a render (#2023):
/// with the form open and NO child overlay up, ONE pointer click on
/// the panel's dead-band strip beside the Calendar toggle is absorbed
/// by the host's dead space (the C-4(a) childless default) — the form
/// and the overlay stay armed and nothing dispatches. No snapshot and
/// no render settle precede the click: the panel's height must be
/// correct from the mount's first evaluation (the form face's height
/// seed), never after some settle pass delivers the `changed` mirror.
#[test]
fn us1_s2_track_form_face_dead_band_absorbs_without_a_render() {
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

        // The dead point: the Calendar toggle's realized right edge +6
        // (the strip beside the toggle, on the date row's height).
        let dead_point = {
            let toggle = harness
                .driver
                .find_by_label("Calendar")
                .expect("the calendar toggle mounts");
            let pos = toggle.absolute_position();
            let size = toggle.size();
            (pos.x + size.width + 6.0, pos.y + size.height / 2.0)
        };

        // ONE click, NO snapshot, NO render settle: the band absorbs on
        // the mount's first evaluation or the law is broken.
        harness.driver.click_at(dead_point.0, dead_point.1);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                window.get_track_form_open(),
                "the childless band click absorbs: the form stays open"
            );
            assert!(
                window.get_task_model().track_entries_open,
                "the childless band click absorbs: the overlay stays \
                 armed (the underlay's dismissal ladder never fired)"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "an absorbed band click dispatches nothing"
            );
        }
    });
}

/// The grid legs' shared staging (`us2_s3`/`us2_s4`/`us2_s5`): open
/// the focused task's track form, add a row, open the calendar grid —
/// the three tests' identical preamble deduplicated by call; each
/// leg's own assertions stay inline.
fn stage_track_form_grid(harness: &mut Harness) {
    press_preset(harness, Preset::Standard, ActionId::NavFocusDown);
    press_preset(harness, Preset::Standard, ActionId::TaskEdit);
    harness.driver.click_by_label("Time entries");
    harness.driver.advance_time(0);
    harness.handle.window().invoke_track_form_add_requested();
    harness.driver.advance_time(0);
    harness.driver.advance_time(0);
    harness.driver.click_by_label("Calendar");
    harness.driver.advance_time(0);
    harness.driver.advance_time(0);
    assert!(harness.handle.window().get_track_form_grid_open());
}

/// `us2_s3`: with the grid open, a day-cell click lands the picked
/// date in the form's date field — the child picker completes (the
/// grid drops, its flag mirrors the ended level) and the parent form
/// formats the returned date into its date text.
#[test]
fn us2_s3_grid_day_click_lands_in_form_field() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        stage_track_form_grid(&mut *harness);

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

/// `us2_s4`: with the grid open, the Commit keystroke ends the child
/// picker `Cancelled` like the toggle close and the dead-space
/// dismissal do — the rung's forced refresh pass is what unmounts the
/// retired level's grid mirror (the grid drops), the parent form
/// stays, and the close dispatches nothing (#1903; latent until the
/// rung is ever armed).
#[test]
fn us2_s4_grid_commit_key_drops_the_grid() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        stage_track_form_grid(&mut *harness);

        // The Commit keystroke (code 8) rides the grid's key seam —
        // the same direct-seam idiom `us2_s3` uses for the unreachable
        // day click. The child ends `Cancelled`; the rung's forced
        // pass is what unmounts the grid mirror.
        harness.handle.window().invoke_track_form_grid_key(8);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_track_form_grid_open(),
                "the Commit rung's forced pass drops the grid mirror"
            );
            assert!(
                window.get_track_form_open(),
                "the form survives the child's Cancelled exit"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "closing the child dispatches nothing"
            );
        }
    });
}

/// `us2_s5` (#2106): the picked date paints in the date field's
/// BUFFER (the a11y value seam), not just in the model the refresh
/// pushes — the display half of `us2_s3`'s landing law.
#[test]
fn us2_s5_picked_date_paints_in_the_field_buffer() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        stage_track_form_grid(&mut *harness);

        harness
            .handle
            .window()
            .invoke_track_form_day_clicked(1 + 14);
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        let model_text = window.get_track_form_date_text().to_string();
        assert!(
            !model_text.is_empty(),
            "the picked date lands in the form's date model"
        );
        let field = harness
            .driver
            .find_by_label("Date")
            .filter(support::driver::Element::is_text_input)
            .expect("the form's date field is addressable");
        assert_eq!(
            field.value().as_deref(),
            Some(model_text.as_str()),
            "the picked date paints in the date field's buffer"
        );
    });
}

// -- US-2/S10-S14: the staged track calendar's control walk (#2277) --
// (decision 21: Tab walks into the staged track-entry calendar, as the
// due and scheduled date editors do; the walk legs' focused-label
// oracle is the established structural focus address.)

/// `us2_s10` (#2277): with the entries overlay, the entry form and the
/// staged calendar grid all armed, one raw Tab lands the painted grid
/// instead of tearing the stack down — the staged child, the form and
/// the overlay all survive, the mask publishes the overlay's
/// degenerate extent with the cursor on the grid stop, and nothing
/// dispatches.
#[test]
fn us2_s10_tab_walks_into_the_staged_track_calendar() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        stage_track_form_grid(&mut *harness);

        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Calendar grid"),
            "the walk lands the painted calendar grid"
        );
        {
            let window = harness.handle.window();
            assert!(window.get_track_form_open(), "the form survives the walk");
            assert!(
                window.get_track_form_grid_open(),
                "the staged child survives the walk"
            );
            assert!(
                window.get_task_model().track_entries_open,
                "the overlay survives the walk"
            );
        }
        assert_eq!(
            mask_facts(harness),
            (true, 1, 0),
            "the overlay's degenerate mask publishes the grid stop"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the walk dispatches nothing"
        );
    });
}

/// `us2_s11` (#2277, the §2.5 measurement): a typed date in the form's
/// buffer survives the walk — the grid takes focus with the typed text
/// still in the field and the boundary drains empty, so the walk can
/// neither commit nor discard the draft (the kept arm never settles;
/// the RED run's drain observation is recorded in the commit body).
#[test]
fn us2_s11_the_walk_keeps_the_typed_date_in_the_form_buffer() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        press_preset(harness, Preset::Standard, ActionId::NavFocusDown);
        press_preset(harness, Preset::Standard, ActionId::TaskEdit);
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_track_form_open());

        // The pointer press is the field's focus seam (a text input
        // has no AT default action — `click_field_centre`'s own doc).
        click_field_centre(harness, "Date");
        harness.type_text("2030-03-01");
        harness.driver.advance_time(0);
        let buffer_before = harness
            .handle
            .window()
            .get_track_form_date_text()
            .to_string();
        assert!(
            !buffer_before.is_empty(),
            "typed precondition: the date text landed in the field"
        );
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_track_form_grid_open(),
            "typed precondition: the calendar staged over the typed form"
        );

        step_tab(harness);
        // The §2.5 measurement rides the landing clause: the boundary
        // is captured FIRST, so the RED run's failure quotes the
        // observation (empty ⇒ the fold discards the draft, it never
        // commits; a dispatched log/adjust would falsify the premise).
        let boundary = harness.engine.drain();
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Calendar grid"),
            "the walk lands the grid with the form's buffer held (the \
             walk path's boundary drained {} command(s) — the §2.5 \
             discard observation)",
            boundary.len()
        );
        assert_eq!(
            harness.handle.window().get_track_form_date_text().as_str(),
            buffer_before.as_str(),
            "the typed date survives the walk in the form's buffer"
        );
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().track_entries_open,
                "the overlay survives the walk"
            );
            assert!(window.get_track_form_open(), "the form survives");
        }
        assert!(
            boundary.is_empty(),
            "nothing committed and nothing discarded on the walk"
        );
    });
}

/// `us2_s12` (#2277): with the walk landed on the grid, Shift+Tab
/// re-lands the same degenerate stop — extent 1's backwards verdict is
/// also stop 0, so the clamp holds both directions and the walk cannot
/// leak out of the overlay (the posture survives, nothing dispatches).
#[test]
fn us2_s12_shift_tab_stays_in_the_staged_walk() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        stage_track_form_grid(&mut *harness);
        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Calendar grid"),
            "typed precondition: the walk landed the grid"
        );

        step_shift_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Calendar grid"),
            "the backwards step re-lands the same stop"
        );
        {
            let window = harness.handle.window();
            assert!(
                window.get_track_form_grid_open() && window.get_track_form_open(),
                "the grid and the form both hold through the clamp"
            );
            assert!(
                window.get_task_model().track_entries_open,
                "the overlay holds through the clamp"
            );
        }
        assert!(
            harness.engine.drain().is_empty(),
            "the held walk dispatches nothing"
        );
    });
}

/// `us2_s13` (#2277): from the landed grid, Escape steps the D-TS2
/// ladder one rung per stroke — the first ends exactly the top child
/// (the grid alone; the form and the overlay stay), the second ends
/// the form (the list stays). The window never strands focusless: the
/// post-rung focused-label read is recorded here, not pinned to a
/// specific stop.
#[test]
fn us2_s13_escape_from_the_landed_grid_steps_one_rung() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        stage_track_form_grid(&mut *harness);
        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Calendar grid"),
            "typed precondition: the grid holds focus before the ladder"
        );

        // The first rung: the grid's Cancelled end alone. One
        // compound read keeps the rung's three facts together.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_track_form_grid_open()
                    && window.get_track_form_open()
                    && window.get_task_model().track_entries_open,
                "the grid rung ends the grid alone; form and overlay stay"
            );
            assert!(
                harness.driver.focused_label().is_some(),
                "the window never strands focusless after the grid rung"
            );
        }
        assert!(
            harness.engine.drain().is_empty(),
            "the grid rung dispatches nothing"
        );

        // The second rung: the form's own end (the list stays).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_track_form_open() && window.get_task_model().track_entries_open,
                "the form rung ends the form; the overlay stays"
            );
        }
        assert!(
            harness.engine.drain().is_empty(),
            "the form rung dispatches nothing"
        );
    });
}

/// `us2_s14` (#2277): the centered-modal face's twin — the same Tab
/// lands the same grid over Today's modal host and the form, the grid
/// child and the dialog all survive. The fix is face-blind (the walk
/// is adapter-side; the adapter never reads the face).
#[test]
fn us2_s14_the_modal_face_walk_lands_the_grid() {
    run_modal_face_journey(|harness| {
        track_modal_with_grid_open(harness);

        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Calendar grid"),
            "the modal face's walk lands the grid"
        );
        {
            let window = harness.handle.window();
            assert!(
                window.get_track_form_grid_open() && window.get_track_form_open(),
                "the modal face's grid and form survive the walk"
            );
            assert!(
                window.get_task_model().track_entries_open,
                "the modal dialog survives the walk"
            );
        }
        assert!(
            harness.engine.drain().is_empty(),
            "the modal face's walk dispatches nothing"
        );
    });
}

// -- US-3: the modal + dropdown pair (M3b B2d nested child) -----------

/// Recorded uncovered points inside the capture dialog (captured while
/// the target dropdown is closed per #1023).
struct CapturePoints {
    field: (f32, f32),
    toggle: (f32, f32),
    deadspace: (f32, f32),
}

fn open_capture_recording_points(harness: &mut Harness) -> CapturePoints {
    harness.driver.set_window_size(1000, 900);
    harness.driver.advance_time(0);
    harness.handle.dispatch_action(ActionId::CaptureQuick);
    harness.driver.advance_time(0);
    harness.driver.hover_at(1.0, 99_999.0);
    harness.driver.advance_time(0);
    assert!(harness.handle.window().get_capture_open());

    let field_el = harness
        .driver
        .find_all_by_id("CaptureOverlay::capture-field")
        .into_iter()
        .next()
        .expect("CaptureOverlay::capture-field mounts");
    let field = support::driver::centre(&field_el);

    let toggle_el = harness
        .driver
        .find_by_label("Capture target")
        .expect("Capture target dropdown mounts");
    let toggle = support::driver::centre(&toggle_el);
    let pos = toggle_el.absolute_position();
    let size = toggle_el.size();
    // Passive "Target" label directly left of the dropdown inside the
    // dialog panel: falls through to `ModalDialogHost::deadspace`.
    let deadspace = (pos.x - 16.0, pos.y + size.height / 2.0);

    CapturePoints {
        field,
        toggle,
        deadspace,
    }
}

fn click_capture_target_toggle(harness: &mut Harness, pts: &CapturePoints) {
    harness.driver.click_at(pts.toggle.0, pts.toggle.1);
    harness.driver.advance_time(0);
    harness.driver.advance_time(0);
}

fn dropdown_open(harness: &Harness) -> bool {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::DropdownFacts>()
        .get_open()
}

fn assert_only_capture_dropdown_closed(harness: &mut Harness, trigger: &str) {
    harness.driver.advance_time(0);
    assert!(
        !dropdown_open(harness),
        "{trigger}: target dropdown should close"
    );
    assert!(
        harness.handle.window().get_capture_open(),
        "{trigger}: capture modal should stay open"
    );
    harness.assert_commands(&[]);
}

/// `us3_s1` (US-3/S1, M3b B2d — R-1 hybrid nested child): with the
/// capture modal up, its target-board dropdown mounts as the modal's
/// `ChildOverlayPanel` inside `capture-unit` (no underlay of its own,
/// excluded from window-level `dropdown-host`). Clicking the capture
/// text field focuses it and accepts keystrokes in ONE click (while
/// walk-away closes the dropdown); clicking the toggle closes and
/// re-opens in one click each; resizing over the Board view never lets
/// closed background dropdowns clobber `DropdownFacts.anchor-*`.
#[test]
fn us3_s1_capture_dropdown_mounts_as_nested_child() {
    let (state, _board_a, _board_b, _idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey(state, move |harness| {
        // Switch to Board view so `BoardBar`'s closed `Dropdown`s are
        // mounted behind the capture modal for the resize leg.
        harness.press(ActionId::NavNextView);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Board
        );

        let pts = open_capture_recording_points(harness);
        click_capture_target_toggle(harness, &pts);

        {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::DropdownFacts>();
            assert!(facts.get_open(), "the field click armed the child flyout");
            assert!(
                facts.get_consumer() == taskboard_ui_slint::DropdownConsumer::CaptureTarget,
                "the capture modal's consumer discriminates the flyout"
            );
            assert!(
                harness.handle.window().get_capture_open(),
                "the modal stays up under the child flyout"
            );
            assert!(
                facts.get_panel_y() >= facts.get_anchor_y() + facts.get_anchor_height() - 0.5,
                "the child flyout mirrors its placed rect below the anchor"
            );
            assert!(
                facts.get_panel_x() >= 0.0,
                "the child flyout mirrors a clamped horizontal origin"
            );
        }

        // One-click leg (the R-1 hybrid win): no child underlay sits
        // over `capture-field`, so ONE raw click focuses the text field
        // immediately, walk-away closes the dropdown, and typing enters
        // the capture buffer straight away.
        harness.driver.click_at(pts.field.0, pts.field.1);
        harness.driver.advance_time(0);
        harness.type_text("nested draft");
        assert_only_capture_dropdown_closed(harness, "one-click field focus");
        harness.handle.window().invoke_capture_accepted();
        harness.driver.advance_time(0);
        harness.assert_commands(&[taskboard_domain::StateCommand::CaptureTask {
            title: "nested draft".into(),
            board: None,
        }]);

        // Toggle leg: open → one click closes → one click re-opens.
        click_capture_target_toggle(harness, &pts);
        assert!(dropdown_open(harness), "the toggle opened the child flyout");
        click_capture_target_toggle(harness, &pts);
        assert!(
            !dropdown_open(harness),
            "the toggle closed the child flyout in ONE click"
        );
        click_capture_target_toggle(harness, &pts);
        assert!(
            dropdown_open(harness),
            "the next toggle click re-opened the child flyout"
        );

        // Resize anchor-clobber leg (D5): resizing while open over
        // Board view must keep `DropdownFacts.anchor_{x,y}` on the
        // centered capture modal (never clobbered by closed top-bar
        // `bar-dd`) and keep the child flyout aligned below it.
        let initial_top = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::DropdownFacts>()
            .get_anchor_y();
        harness.driver.set_window_size(700, 900);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::DropdownFacts>();
        let resized_left = facts.get_anchor_x();
        let resized_top = facts.get_anchor_y();
        assert!(
            facts.get_open(),
            "resizing keeps the capture target dropdown open"
        );
        assert!(
            resized_left > 80.0 && resized_top > 200.0 && (resized_top - initial_top).abs() < 40.0,
            "closed background dropdowns must not clobber capture's anchor \
             (left={resized_left}, initial_top={initial_top}, resized_top={resized_top})"
        );
        assert!(
            facts.get_panel_y() >= resized_top + facts.get_anchor_height() - 0.5,
            "resized child flyout stays aligned below capture's anchor"
        );
    });
}

/// `us3_s2` (US-3/S2, M3b B2d): with the capture modal up and its
/// nested target-dropdown child panel open, a raw click on a flyout
/// row acts (the pick lands), closes the flyout, preserves the modal,
/// and dispatches no commit command.
#[test]
fn us3_s2_flyout_row_click_reaches_row_above_modal() {
    let (state, _board_a, _board_b, idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey(state, move |harness| {
        let pts = open_capture_recording_points(harness);
        click_capture_target_toggle(harness, &pts);
        assert!(dropdown_open(harness));

        // The raw click on the flyout row inside `capture-unit`'s
        // `ChildOverlayPanel` (declared after `capture-host`). The row
        // point reads the mirrored facts, never an element query on
        // the virtualized ListView (#1023). Rows are space-6 (24 px)
        // tall; option 0 is the inbox, so `idx` indexes the flyout row.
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
        assert_only_capture_dropdown_closed(harness, "flyout row click");
        assert_eq!(
            harness.handle.window().get_capture_target_index(),
            idx,
            "the flyout row's click lands the pick above the modal"
        );

        // Re-open at the unchanged anchor: `changed open` re-mirrors
        // `DropdownFacts.panel-{x,y}` so row 0 (Inbox) is immediately
        // clickable on a second open too.
        click_capture_target_toggle(harness, &pts);
        assert!(dropdown_open(harness));
        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::DropdownFacts>();
        let inbox_x = facts.get_panel_x() + facts.get_anchor_width() / 2.0;
        let inbox_y = facts.get_panel_y() + 12.0;
        harness.driver.click_at(inbox_x, inbox_y);
        assert_only_capture_dropdown_closed(harness, "re-opened flyout inbox row click");
        assert_eq!(
            harness.handle.window().get_capture_target_index(),
            0,
            "re-opening at an unchanged anchor still lands row 0 (Inbox)"
        );
        assert!(harness.handle.window().get_capture_target_is_inbox());
    });
}

/// `us3_s2` C-4(a) + scrim + Escape ladder leg (M3b B2d): dead-space
/// clicks close only the dropdown (`#1823` knob), scrim left-clicks
/// resolve child-first before `#976`'s edit-kind commit-and-close,
/// scrim right-clicks resolve child-first without committing, and
/// Escape resolves dropdown-first before discarding capture.
#[test]
fn us3_s2_capture_dropdown_deadspace_scrim_and_escape_ladders() {
    let (state, _board_a, _board_b, _idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey(state, move |harness| {
        let pts = open_capture_recording_points(harness);
        harness.type_text("keep draft");
        harness.driver.advance_time(0);
        click_capture_target_toggle(harness, &pts);
        assert!(dropdown_open(harness));

        // 1. Panel dead-space C-4(a) leg (#1823): closes ONLY dropdown;
        // second dead-space click absorbs silently.
        harness.driver.click_at(pts.deadspace.0, pts.deadspace.1);
        assert_only_capture_dropdown_closed(harness, "panel dead-space click");

        harness.driver.click_at(pts.deadspace.0, pts.deadspace.1);
        assert_only_capture_dropdown_closed(harness, "childless dead-space click");

        // 2. Scrim left-click 2-rung ladder: Click 1 closes ONLY the
        // dropdown (draft NOT committed); Click 2 commits and closes
        // (#976 edit-kind contract preserved).
        click_capture_target_toggle(harness, &pts);
        assert!(dropdown_open(harness));
        harness.driver.click_at(6.0, 6.0);
        assert_only_capture_dropdown_closed(harness, "first scrim left-click");

        harness.driver.click_at(6.0, 6.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_capture_open(),
            "second scrim click closes capture modal"
        );
        harness.assert_commands(&[taskboard_domain::StateCommand::CaptureTask {
            title: "keep draft".into(),
            board: None,
        }]);

        // 3. Scrim right-click child-first leg: closes ONLY dropdown
        // (draft NOT committed).
        let pts = open_capture_recording_points(harness);
        harness.type_text("right draft");
        harness.driver.advance_time(0);
        click_capture_target_toggle(harness, &pts);
        assert!(dropdown_open(harness));
        harness.driver.right_click_at(6.0, 6.0);
        assert_only_capture_dropdown_closed(harness, "scrim right-click");

        // 4. Escape 2-rung ladder: Escape 1 closes ONLY dropdown;
        // Escape 2 discards draft and closes capture.
        click_capture_target_toggle(harness, &pts);
        assert!(dropdown_open(harness));
        let esc = taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses");
        harness.stroke(esc);
        assert_only_capture_dropdown_closed(harness, "first Escape");

        harness.stroke(esc);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_capture_open(),
            "second Escape discards draft and closes capture modal"
        );
        harness.assert_commands(&[]);
    });
}

// -- US-4: the modality rule (one independent overlay at a time) -----

/// The three independent popovers' open bits, read together.
#[derive(Debug, PartialEq, Eq)]
struct Popovers {
    setter: bool,
    quota: bool,
    pause: bool,
}

fn popovers(harness: &Harness) -> Popovers {
    let window = harness.handle.window();
    Popovers {
        setter: window.get_timer_setter_open(),
        quota: window.get_habits_quota_open(),
        pause: window.get_habits_pause_open(),
    }
}

/// `us4_s1` (UX plan §4 US-4/S1 — re-pinned by chunk B3 to the ruled
/// modality, closes-the-other): one independent overlay at a time is a
/// STRUCTURAL ADAPTER INVARIANT, not an accident of the pointer
/// grammar. Each opener of the popover family settles its armed
/// siblings before it arms itself — the setter's open seam closes an
/// armed quota and an armed pause editor, the quota's arming arm
/// closes an armed setter and pause, the pause opener's arms close an
/// armed setter and quota. The openers fire through their existing
/// seams (the direct pointer route is underlay-exclusive: the first
/// host's layer consumes the second opener's click — the leg below
/// keeps that fact).
#[test]
fn us4_s1_exclusive_pair_opener_pinned() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let quota_point = point_of(harness, "0/2");
        open_setter(harness);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: true,
                quota: false,
                pause: false
            }
        );

        // The pointer face (unchanged by B3): with the setter armed,
        // the quota opener's click is consumed by the setter's host
        // layer — the quota never arms while the setter stays.
        harness.driver.click_at(quota_point.0, quota_point.1);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_habits_quota_open());

        // The setter's Escape doorway arm dismisses it; the same
        // click then arms the quota (no dead zone).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_timer_setter_open());
        harness.driver.click_at(quota_point.0, quota_point.1);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_quota_open());

        // The structural invariant, the setter's open seam over the
        // armed quota: the quota closes, the setter arms.
        harness.handle.window().invoke_timers_setter_opened();
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: true,
                quota: false,
                pause: false
            },
            "the setter's open seam closes the armed quota (closes-the-other)"
        );

        // The pause opener's seam over the armed setter: the setter
        // closes, the pause editor arms.
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: true
            },
            "the pause opener closes the armed setter (closes-the-other)"
        );

        // The quota's arming arm over the armed pause editor: the
        // pause closes, the quota arms.
        harness.handle.window().invoke_habits_quota_edit_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: true,
                pause: false
            },
            "the quota's arming arm closes the armed pause editor (closes-the-other)"
        );

        // The pause opener's EFFECT arm (the chord/menu route) over
        // the armed quota: the quota closes, the pause editor arms.
        harness.handle.dispatch_action(ActionId::HabitPause);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: true
            },
            "the HabitPauseOpen effect closes the armed quota (closes-the-other)"
        );
    });
}

/// `us4_s1`, the remaining ordered pairs (the same structural
/// invariant, the other opener arms): the pause opener's SEAM arm
/// over the armed quota, the setter's open seam over the armed pause
/// editor, the quota's arming seam over the armed setter — each
/// closes the armed sibling before it arms.
#[test]
fn us4_s1_the_remaining_opener_arms_close_their_siblings() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_quota_edit_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: true,
                pause: false
            }
        );

        // The pause opener's SEAM arm over the armed quota: the quota
        // closes, the pause editor arms.
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: true
            },
            "the pause seam closes the armed quota (closes-the-other)"
        );

        // The setter's open seam over the armed pause editor: the
        // pause closes, the setter arms.
        harness.handle.window().invoke_timers_setter_opened();
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: true,
                quota: false,
                pause: false
            },
            "the setter's open seam closes the armed pause editor (closes-the-other)"
        );

        // The quota's arming seam over the armed setter: the setter
        // closes, the quota arms.
        harness.handle.window().invoke_habits_quota_edit_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: true,
                pause: false
            },
            "the quota's arming arm closes the armed setter (closes-the-other)"
        );

        // Escape leaves the quota (its own dismissal).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: false
            }
        );
    });
}

// -- US-4/S1, the own-dismissal aftermath (#1821): the keyboard -------
// survives every OWN dismissal of the two focus-grabbing popovers.
// The panels take Slint focus (the setter's nonce hand-off, the pause
// editor's autofocus THROUGH field) and the conditional mount's
// unmount kills the focus owner with no loss event — so each
// own-close entry arm owes the take-over settle's tail
// (`exit_focus_handoff`, else the view-scope refocus). The next raw
// chord after the dismissal resolves.

/// `us4_s1` (US-4/S1's Escape/failure column, #1821): the setter's
/// own bare-Escape dismissal returns the keyboard. The issue's repro,
/// pinned: before the fix the dismissal closed the panel and killed
/// its focused scope with it — the next raw chord dropped.
#[test]
fn us4_s1_own_escape_dismissal_returns_the_keyboard() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());

        // The setter's own Escape doorway arm dismisses it.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the own Escape dismissed the setter"
        );

        // The keyboard survives: the menu chord resolves right after
        // the dismissal (the view scope holds the focus again).
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness),
            "the menu chord resolves right after the setter's own Escape"
        );

        // Contrast tail: bare Escape closes the menu again — the
        // keyboard stays live on the view scope.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "bare Escape closes the menu (the contrast tail)"
        );
    });
}

/// `us4_s1`, the walked-stop variant (#2090's stage-3 addition): the
/// setter's own Escape dismisses WHILE a walked-to activation stop
/// (the commit) holds focus — the panel's unmount fires no loss
/// event, so the disarm funnel's settle owes BOTH halves: the D20
/// counts re-baseline (a stuck activation count would defer EVERY
/// later bare Return/Space — the #2065 face) and the keyboard comes
/// back (#1821's face, riding the funnel since #2090 moved the
/// Escape arm's inline hand-back into it).
#[test]
fn us4_s1_escape_from_a_walked_stop_rebaselines_the_census() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());

        // The walk reaches the commit stop — an activation-census
        // member, so the count climbs.
        tab_to(harness, "Set timer");
        assert_eq!(
            harness.activation_focus_count(),
            1,
            "the walked-to commit is the one counted stop"
        );

        // The own Escape dismisses it with the stop focused.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the own Escape dismissed the setter"
        );

        // The funnel's settle re-baselined both counts: the activation
        // count did NOT stick at 1 (the unmount fired no loss event —
        // only the reset could clear it), and the text count stayed
        // re-baselined with it.
        assert_eq!(
            harness.activation_focus_count(),
            0,
            "the disarm settle re-baselined the activation count"
        );
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the disarm settle re-baselined the text count"
        );

        // The keyboard survived: the menu chord resolves right after
        // the walked-stop dismissal (the #1821 face).
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness),
            "the menu chord resolves right after the walked-stop Escape"
        );
    });
}

/// `us4_s1`, the pause twin (#1821): the pause editor's THROUGH field
/// grabs the focus on mount (the #1464 ruling) and dies with the
/// inline mount — the editor's own bare-Escape arm owes the same
/// hand-off tail. (The editor is no census site, so the hand-off
/// degenerates to the view-scope refocus — exactly what its
/// take-over close already proves.)
#[test]
fn us4_s1_pause_own_escape_dismissal_returns_the_keyboard() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The pause opener's seam arms the editor over the habit.
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_pause_open());

        // The editor's own Escape doorway arm dismisses it.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "the own Escape dismissed the pause editor"
        );

        // The keyboard survives: the menu chord resolves right after
        // the dismissal.
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness),
            "the menu chord resolves right after the pause editor's own Escape"
        );
    });
}

/// `us4_s1`, the same step's pointer face (#1821): the host underlay's
/// scrim click routes `timer-setter-dismiss-requested` — and the
/// underlay `TouchArea` grabs no focus, so the click does not re-seat
/// the owner the panel's unmount killed. The dismiss seam owes the
/// same tail.
#[test]
fn us4_s1_scrim_dismissal_returns_the_keyboard() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());

        // The underlay click dismisses the setter: the window's
        // top-left corner, clear of the anchored panel (the `us1_s3`
        // outside-click corner — the underlay is hit-tested before
        // every earlier sibling, so no element query is needed).
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the scrim click dismissed the setter"
        );

        // The keyboard survives: the menu chord resolves right after
        // the dismissal (the underlay click never re-seated focus).
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness),
            "the menu chord resolves right after the scrim dismissal"
        );
    });
}

// -- US-4/S1, the commit-close aftermath (#2044): the keyboard --------
// survives every COMMIT close of the two focus-grabbing popovers — the
// same unmount law #1821 pinned for the dismissals, on the success
// path. A commit press itself fires no focus loss (the parity legs'
// pointer click was the only thing that ever re-seated the view), so
// the close owes the disarm settle (`settle_popover_disarm_facts`)
// explicitly: the D20 reset for the stuck `text-focus-count` + the
// focus hand-off for the owner that died with the mount.
// The setter leg's ordered-fixture clicks reuse the board journeys'
// shared helpers (`click_popover_segment`/`click_popover_label`) —
// the one definition of the discipline, not a per-file copy.

/// `us4_s1` (#2044): the pause editor's THROUGH field holds the focus
/// when its `accepted` commit dispatches the pause — and the field
/// dies with the inline mount (the window unmount lands at the
/// engine's outcome pass) firing no loss event. Without the commit
/// close's settle the count sticks at 1 and the next chord drops.
#[test]
fn us4_s1_pause_commit_dispatch_returns_the_keyboard() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The pause opener's seam arms the editor over the habit; the
        // THROUGH field grabs the focus on mount (the #1464 ruling's
        // opt-in — the count is the oracle, the M3a P5 record).
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_pause_open());
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the THROUGH field's autofocus holds the one focus"
        );

        // The keyboard commit: the future through-date typed into the
        // focused field, Return fires its `accepted` — the commit
        // seam. Single-read capture (§6.1 tool 6): the date is this
        // leg's only clock read; the +5d margin clears the fixture's
        // anchored today for the draft gate. The asserted oracles
        // (flags, count, chord) are not clock-derived.
        let through = (chrono::Local::now().date_naive() + chrono::Duration::days(5))
            .format("%Y-%m-%d")
            .to_string();
        harness.type_text(&through);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);

        // The commit dispatched exactly the pause command.
        let drained = harness.engine.drain();
        assert!(
            matches!(
                drained.as_slice(),
                [taskboard_domain::StateCommand::PauseHabit { .. }]
            ),
            "the typed commit dispatched exactly the pause, got {drained:?}"
        );

        // The outcome pass closes the editor (the window unmount
        // rides the engine's outcome pass, not the seam).
        harness.engine.settle(&harness.handle);
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "the accepted commit closed the pause editor"
        );

        // The keyboard survived the close: the count re-baselined
        // (the D20 oracle) and the menu chord resolves.
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the commit close re-baselined the text-focus count"
        );
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness),
            "the menu chord resolves right after the pause commit"
        );

        // Contrast tail: bare Escape closes the menu again — the
        // keyboard stays live on the view scope.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "bare Escape closes the menu (the contrast tail)"
        );
    });
}

/// `us4_s1` (#2044): the setter's label field holds the focus when the
/// commit seam fires — the exact seam the commit button's `clicked`
/// emits, on the typed path, with no pointer event near the close.
/// The field dies with the popover unmount; without the close's
/// settle the count sticks at 1 and the next chord drops.
#[test]
fn us4_s1_setter_commit_dispatch_returns_the_keyboard() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());

        // The typed path's setup, all BEFORE the close (the probe's
        // mask fact: only a post-close pointer re-seats focus): the
        // 5m preset (the ordered-fixture radio click), then the
        // popover's label field (the last text-input match), typed.
        click_popover_segment(harness, "5m");
        click_popover_label(harness);
        harness.type_text("Tea");
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the label field holds the one focus at the commit"
        );

        // The commit seam fires with NO pointer event — the exact
        // seam the commit button's `clicked` emits, the field's
        // focus untouched.
        let accepted = harness
            .handle
            .window()
            .invoke_timer_setter_commit_requested("Tea".into());
        assert!(accepted, "the composed commit was accepted");
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "a successful commit closes the popover"
        );
        let drained = harness.engine.drain();
        assert!(
            matches!(
                drained.as_slice(),
                [taskboard_domain::StateCommand::CreateAdhocAlarm { .. }]
            ),
            "the commit dispatched exactly the create, got {drained:?}"
        );

        // The keyboard survived the close: the count re-baselined
        // (the D20 oracle) and the menu chord resolves.
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the commit close re-baselined the text-focus count"
        );
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness),
            "the menu chord resolves right after the setter commit"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2111 option B): while the
/// timer setter holds, NO key resolves against the view beneath it —
/// the panel takes the keyboard over completely, as the quota already
/// does. The bare Return that today opens the walked habit's editor
/// UNDERNEATH the open panel (the #2111 measurement's DIAG2111R face)
/// must be inert: the drained command lane stays empty, the view
/// identity never flips, the panel stays armed.
#[test]
fn us4_s2_bare_return_over_the_armed_setter_never_opens_the_beneath_editor() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The measurement's exact recipe: the walk cursor seats on the
        // habit row, the native walk reaches the header button, and the
        // census activation opens the panel (the keyboard open is the
        // issue's prescribed setup).
        harness.press(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        tab_to(harness, "Set a timer");
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_timer_setter_open());

        // The beneath-facing stroke: inert under the mask.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the bare Return never opens the walked habit's editor \
             beneath the open setter"
        );
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "the setter stays armed (the stroke did not dismiss it)"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2111 option B): the Space
/// twin — the bare Space that today routes `LogHabit` over the walk
/// cursor (the #2111 measurement's DIAG2111S face: a real engine
/// write completing the habit beneath the open panel) must be inert:
/// nothing drains, the view never flips, the panel stays armed and
/// the stroke never touched it (the echoed preset index reads its
/// open value).
#[test]
fn us4_s2_bare_space_over_the_armed_setter_never_logs_the_beneath_habit() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        harness.press(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        tab_to(harness, "Set a timer");
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_timer_setter_open());

        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Space").expect("Space parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the bare Space never completes the walked habit beneath \
             the open setter"
        );
        assert!(harness.handle.window().get_timer_setter_open());
        assert_eq!(
            harness.handle.window().get_timer_setter_preset_index(),
            0,
            "the stroke never touched the panel (the preset pick is \
             the panel's own key)"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2150 option 1): while the
/// habit pause editor holds, NO key resolves against the list
/// beneath it — the same ruled takeover as the timer setter. The
/// bare Space that today routes `LogHabit` over the walk cursor once
/// one raw Tab walks focus off the fields (the editor's commit/cancel
/// `IconButtons` are tab stops but publish no activation focus, so
/// the D20 pull flips Normal and the unmasked chain resolves) must be
/// inert: the drained lane stays empty, the view never flips, and the
/// stroke lands on the focused cancel button — which writes nothing
/// (the destructive-role dismissal law) and closes the editor.
#[test]
fn us4_s2_bare_space_over_the_armed_pause_editor_never_logs_the_beneath_habit() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The measurement's recipe: the walk cursor seats on the habit
        // row, the opener arms the editor (the seam seeds the subject
        // and flips the flag), one raw Tab walks focus off the fields.
        harness.press(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_pause_open());
        tab_to(harness, "Cancel pause");

        // The beneath-facing stroke: inert under the mask — the
        // focused cancel button takes it (cancel writes nothing).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Space").expect("Space parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "the editor's own cancel took the stroke (the Unhandled \
             tail yields to the focused button) and closed it"
        );
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the bare Space never completes the walked habit beneath \
             the open pause editor"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2150 option 1): the Return
/// twin — the bare Return that today routes `HabitEdit` over the
/// walk cursor (the habit editor mounts UNDERNEATH the open editor,
/// the #2111 faces one popover earlier) must be inert: the drained
/// lane stays empty, the view never flips, the editor closes by its
/// own cancel.
#[test]
fn us4_s2_bare_return_over_the_armed_pause_editor_never_opens_the_beneath_editor() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        harness.press(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_pause_open());
        tab_to(harness, "Cancel pause");

        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "the editor's own cancel took the Return and closed it"
        );
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the bare Return never opens the walked habit's editor \
             beneath the open pause editor"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2150 option 1): the create
/// form's leak face is WORSE than the pause editor's — the form arms
/// fieldless (both fields `autofocus: false`), so mode stays Normal
/// at arm and the unmasked `[Today, ViNormal, Global]` chain is
/// visible from the FIRST stroke with no Tab step at all. The bare
/// Space that today routes `LogHabit` over the walk cursor must be
/// inert: nothing drains, and the form stays armed (nothing focused
/// to take the stroke — plain inertness).
#[test]
fn us4_s2_bare_space_over_the_armed_create_form_never_logs_the_beneath_habit() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        harness.press(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_create_asked();
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_create_open());

        // The beneath-facing stroke from the first stroke, NO Tab: the
        // form arms fieldless, mode Normal at once.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Space").expect("Space parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_habits_create_open(),
            "the form stays armed (nothing focused to take the stroke)"
        );
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the bare Space never completes the walked habit beneath \
             the armed create form"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2150 option 1): the Return
/// twin — the bare Return that today routes `HabitEdit` over the
/// walk cursor (the habit editor mounts beneath the armed form from
/// the first stroke) must be inert: the drained lane stays empty, the
/// form stays armed, the view never flips.
#[test]
fn us4_s2_bare_return_over_the_armed_create_form_never_opens_the_beneath_editor() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        harness.press(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_create_asked();
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_create_open());

        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_habits_create_open(),
            "the form stays armed (the stroke did not close it)"
        );
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the bare Return never opens the walked habit's editor \
             beneath the armed create form"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2150 option 1): the pause
/// editor's OWN walk — the bare Tab pair is the editor's mask walk
/// (the contained clamp, the setter/quota idiom), not the native
/// traversal: five raw hops stay inside the editor's four-stop ladder
/// (0 the Starts field, 1 the Through field, 2 the commit button,
/// 3 the cancel button), the mask facts read the armed four-stop
/// extent with the cursor following each landing, and Shift+Tab walks
/// backwards. Today the walk IS the native traversal: the hop leaks
/// out of the editor into the beneath rows' controls and the mask
/// facts read the degenerate host arm (the #2074 bug class).
#[test]
fn us4_s2_the_pause_walk_stays_inside_the_editor() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_pause_open());

        // Five raw Tab hops: every landing stays inside the ladder
        // and the cursor follows it (the mount posture is the ruled
        // autofocus on the Through field, cursor 1 — the first hop
        // steps 1 → 2, the list's end wraps INSIDE, never leaking).
        // The landing's typed focus fact: stops 0/1 are the date
        // fields (the text-focus oracle — a field's focus lands on
        // the inner text input whose accessible label is empty), and
        // stops 2/3 are the buttons (the accessible label).
        for _ in 0..5 {
            step_tab(harness);
            let (armed, extent, cursor) = mask_facts(harness);
            assert!(
                armed && extent == 4,
                "the armed host pushed the editor's four-stop extent \
                 (armed={armed} extent={extent})"
            );
            if cursor == 0 || cursor == 1 {
                assert_eq!(
                    harness.text_focus_count(),
                    1,
                    "stop {cursor} is a field stop — it holds the text \
                     focus (the beneath rows' controls are not stops)"
                );
            } else {
                let label = harness
                    .driver
                    .focused_label()
                    .unwrap_or_else(|| panic!("a stop holds focus after the hop"));
                let expected = if cursor == 2 {
                    "Pause through the typed date"
                } else {
                    "Cancel pause"
                };
                assert_eq!(
                    label.as_str(),
                    expected,
                    "the walk landed on the mapped stop {cursor}"
                );
            }
        }

        // One Shift+Tab walks backwards.
        step_shift_tab(harness);
        let (armed, extent, cursor) = mask_facts(harness);
        assert!(armed && extent == 4, "the armed walk extent holds");
        if cursor == 0 || cursor == 1 {
            assert_eq!(
                harness.text_focus_count(),
                1,
                "the backwards hop landed on the field stop {cursor}"
            );
        } else {
            let label = harness
                .driver
                .focused_label()
                .unwrap_or_else(|| panic!("a stop holds focus after the backwards hop"));
            let expected = if cursor == 2 {
                "Pause through the typed date"
            } else {
                "Cancel pause"
            };
            assert_eq!(
                label.as_str(),
                expected,
                "the backwards hop landed on the mapped stop {cursor}"
            );
        }
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2150 option 1): the create
/// form's OWN walk — the form arms with its title field focused (the
/// mount grab's face, law 4's cursor-0 arming; the r7 UX plan's own
/// recorded open posture "armed, title field focused"), and the bare
/// Tab pair walks the form's ladder (0 the title field, 1 the quota
/// field, 2 the target segments, 3 the Create button, 4 the Cancel
/// button, plus the board picker joining while it is mounted),
/// wrapping INSIDE the form. Today no stop-0 mount grab and no ladder
/// exist: the first hop lands wherever the native traversal starts
/// and can leak out of the form.
#[test]
fn us4_s2_the_create_walk_stays_inside_the_form() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        harness.handle.window().invoke_habits_create_asked();
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_create_open());

        // The mounted-stop expression: the board picker joins while
        // mounted (the fixture's option count decides), so the extent
        // reads 6 with the picker and 5 without.
        let extent = if harness
            .handle
            .window()
            .get_habits_create_board_picker_mounted()
        {
            6
        } else {
            5
        };

        // The mount grab's face: stop 0 (the title field) holds the
        // text focus (the text-focus oracle — the field's focus lands
        // on the inner text input whose accessible label is empty).
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the form arms with its title field focused (the mount \
             grab — the walk's stop 0)"
        );
        assert_eq!(
            mask_facts(harness),
            (true, extent, 0),
            "the armed form pushed its own extent and cursor 0"
        );

        // Six raw Tab hops: every landing stays inside the form's
        // stops and the cursor follows it (the full ladder wraps
        // INSIDE, never leaking into the beneath rows). The landing's
        // typed focus fact per stop: 0/1 the fields (the text-focus
        // oracle), 2 the segment group (the walk cursor is the
        // typed fact — the slot's focus mirror carries no accessible
        // label of its own), 3/4 the buttons, 5 the board picker's
        // field (its accessible label).
        for _ in 0..6 {
            step_tab(harness);
            let (armed, walked_extent, cursor) = mask_facts(harness);
            assert!(
                armed && walked_extent == extent,
                "the armed walk extent holds (armed={armed} \
                 extent={walked_extent})"
            );
            if cursor == 0 || cursor == 1 {
                assert_eq!(
                    harness.text_focus_count(),
                    1,
                    "stop {cursor} is a field stop — it holds the text \
                     focus (the beneath rows' controls are not stops)"
                );
            } else if cursor == 2 {
                // The segment group holds focus (the slot mirror's
                // focus is inside the group's FocusScope); the walk
                // cursor is the typed landing fact.
            } else {
                let label = harness
                    .driver
                    .focused_label()
                    .unwrap_or_else(|| panic!("a stop holds focus after the hop"));
                let expected = match cursor {
                    3 => "Create habit",
                    4 => "Cancel create",
                    _ => "Habit board",
                };
                assert_eq!(
                    label.as_str(),
                    expected,
                    "the walk landed on the mapped stop {cursor}"
                );
            }
        }

        // One Shift+Tab walks backwards.
        step_shift_tab(harness);
        let (armed, walked_extent, cursor) = mask_facts(harness);
        assert!(armed && walked_extent == extent, "the armed extent holds");
        assert!(
            cursor >= 0 && cursor < walked_extent,
            "the cursor sat inside the ladder after the backwards hop"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2154 — the fielded-popover
/// type rule): while the series pause editor holds, NO key resolves
/// against the detail beneath it. The bare Space that today routes
/// `TaskComplete` over the subject task (the detail's Space row
/// resolves once the walk cursor's seat — the subject — answers the
/// verb) must be inert: the drained lane stays empty, the view never
/// flips, and the stroke lands on the focused cancel button — which
/// writes nothing (the destructive-role dismissal law) and closes
/// the editor.
#[test]
fn us4_s2_bare_space_over_the_armed_series_pause_never_completes_the_beneath_task() {
    run_series_pause_journey(|harness| {
        tab_to(harness, "Cancel pause");

        // The beneath-facing stroke: inert under the mask — the
        // focused cancel button takes it (cancel writes nothing).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Space").expect("Space parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_task_model().recur_pause_open,
            "the editor's own cancel took the stroke (the Unhandled \
             tail yields to the focused button) and closed it"
        );
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::TaskDetail,
            "the bare Space never completes the subject task beneath \
             the open series pause editor"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2154): the Return twin —
/// the bare Return that today routes `TaskTitleEdit` (the title
/// editor mounts UNDERNEATH the open editor) must be inert: the
/// drained lane stays empty, no title editor mounts, the pause
/// editor closes by its own cancel.
#[test]
fn us4_s2_bare_return_over_the_armed_series_pause_never_edits_the_beneath_title() {
    run_series_pause_journey(|harness| {
        tab_to(harness, "Cancel pause");

        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_task_model().recur_pause_open,
            "the editor's own cancel took the Return and closed it"
        );
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::TaskDetail,
            "the bare Return never opens the title editor beneath the \
             open series pause editor"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2154): bare Escape
/// DISMISSES the armed series pause editor (cancel semantics —
/// cancel writes nothing). Today NO dismissal arm exists: the
/// Global `TaskMoveCancel` Escape row resolves beneath (the walk
/// cancel runs) and the editor STAYS open — the leak this leg
/// flips.
#[test]
fn us4_s2_bare_escape_dismisses_the_armed_series_pause() {
    run_series_pause_journey(|harness| {
        // The doorway stroke: the editor's own dismissal.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_task_model().recur_pause_open,
            "bare Escape dismisses the armed series pause editor (the \
             doorway arm — cancel writes nothing)"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2154): the menu chord is
/// INERT over the armed series pause editor — nothing mounts, the
/// editor keeps the keyboard, and bare Escape dismisses it first.
/// Today the editor arms NO mask (and it is NOT an
/// `IndependentPopover` — the chord's takeover never settles it),
/// so the menu chord OPENS and STACKS the menu over the still-open
/// editor — the stacking face this leg flips.
#[test]
fn us4_s2_the_menu_chord_over_the_armed_series_pause_is_inert() {
    run_series_pause_journey(|harness| {
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "the menu chord never resolves over the armed series \
             pause editor (the SeriesPause total mask truncates the \
             chain — the #2154 ruling)"
        );
        assert!(
            harness.handle.window().get_task_model().recur_pause_open,
            "the editor stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().recur_pause_open,
            "bare Escape dismisses the armed series pause editor (the \
             doorway arm)"
        );
        assert!(!menu_open(harness));
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2154): the series pause
/// editor's OWN walk — the bare Tab pair is the editor's mask walk
/// (the contained clamp, the setter/quota idiom), not the native
/// traversal: five raw hops stay inside the editor's four-stop
/// ladder (0 the Starts field, 1 the Through field, 2 the commit
/// button, 3 the cancel button), the mask facts read the armed
/// four-stop extent with the cursor following each landing, and
/// Shift+Tab walks backwards. Today the walk IS the native
/// traversal: the hop leaks out of the editor into the detail's
/// controls and the mask facts read nothing armed.
#[test]
fn us4_s2_the_series_pause_walk_stays_inside_the_editor() {
    run_series_pause_journey(|harness| {
        // Five raw Tab hops: every landing stays inside the ladder
        // and the cursor follows it. The landing's typed focus fact:
        // stops 0/1 are the date fields (the text-focus oracle — a
        // field's focus lands on the inner text input whose
        // accessible label is empty), stops 2/3 the buttons (the
        // accessible label).
        for _ in 0..5 {
            step_tab(harness);
            let (armed, extent, cursor) = mask_facts(harness);
            assert!(
                armed && extent == 4,
                "the armed panel pushed the editor's four-stop extent \
                 (armed={armed} extent={extent})"
            );
            if cursor == 0 || cursor == 1 {
                assert_eq!(
                    harness.text_focus_count(),
                    1,
                    "stop {cursor} is a field stop — it holds the text \
                     focus (the detail's controls are not stops)"
                );
            } else {
                let label = harness
                    .driver
                    .focused_label()
                    .unwrap_or_else(|| panic!("a stop holds focus after the hop"));
                let expected = if cursor == 2 {
                    "Pause through the typed date"
                } else {
                    "Cancel pause"
                };
                assert_eq!(
                    label.as_str(),
                    expected,
                    "the walk landed on the mapped stop {cursor}"
                );
            }
        }

        // One Shift+Tab walks backwards.
        step_shift_tab(harness);
        let (armed, extent, cursor) = mask_facts(harness);
        assert!(armed && extent == 4, "the armed walk extent holds");
        if cursor == 0 || cursor == 1 {
            assert_eq!(
                harness.text_focus_count(),
                1,
                "the backwards hop landed on the field stop {cursor}"
            );
        } else {
            let label = harness
                .driver
                .focused_label()
                .unwrap_or_else(|| panic!("a stop holds focus after the backwards hop"));
            let expected = if cursor == 2 {
                "Pause through the typed date"
            } else {
                "Cancel pause"
            };
            assert_eq!(
                label.as_str(),
                expected,
                "the backwards hop landed on the mapped stop {cursor}"
            );
        }
    });
}

/// `us4_s2` (operator ruling 2026-12-21, #2154 — the fielded-popover
/// type rule's fourth member, #2157): while the capture dialog holds,
/// NO key resolves against the surface beneath it. The menu chord that
/// today resolves over the armed dialog's insert chain (the field's
/// monopoly claims only unmodified printables — `[ViInsert, Global]`
/// retains every Global row) must be inert: nothing mounts, the dialog
/// keeps the keyboard, and its own Escape dismissal still closes it.
#[test]
fn us4_s2_the_menu_chord_over_the_armed_capture_is_inert() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The keyboard open (the sibling recipe): the chord arms the
        // dialog and the focus seam seats the field.
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_capture_open());

        // The beneath-facing chord: inert under the mask.
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "the menu chord never resolves over the armed capture \
             dialog (the CaptureDialog total mask truncates the chain \
             — the #2154 ruling)"
        );
        assert!(
            harness.handle.window().get_capture_open(),
            "the dialog stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);

        // The dialog's own dismissal grammar is untouched.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_capture_open(),
            "bare Escape still discards the armed capture dialog"
        );
    });
}

/// `us4_s2` (#2157, the raw-Tab face): the raw Tab pair over the armed
/// capture dialog is the dialog's MASK WALK (the contained clamp, the
/// setter/quota idiom) — however many bare hops, focus never leaves
/// the dialog's own two stops (the field, the capture-target toggle),
/// and the beneath-facing Space after the walk never reaches the
/// surface underneath: no engine command drains, the dialog still
/// holds, the view never flips. Today the dialog arms NO mask and no
/// walk arm: the first hop lands on the capture-target toggle and the
/// second walks OUT of the dialog into the key root and the view
/// beneath (the #668 record) — the beneath-facing stroke then reaches
/// the beneath surface and kills the armed dialog (the measured RED:
/// the Space closed the open dialog). The beneath KEYMAP verbs cannot
/// resolve beneath capture (the flow holds the mode at Insert — the
/// D20 disengage pull is flowless-only), so the leak's face is the
/// focus walk, not a resolved verb.
#[test]
fn us4_s2_bare_space_after_a_raw_tab_over_the_armed_capture_never_completes_the_beneath_task() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The measurement's recipe: the walk cursor seats on the last
        // Today row (a task — the plain journey fixture), the keyboard
        // open arms the dialog, five raw hops must stay inside the
        // dialog's own stops.
        harness.press(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_capture_open());
        for hop in 1..=5 {
            step_tab(harness);
            let on_dialog_stop = harness.text_focus_count() == 1
                || harness.driver.focused_label().as_deref() == Some("Capture target");
            assert!(
                on_dialog_stop,
                "raw hop {hop} never leaves the armed capture dialog's \
                 own stops (the mask walk contains the Tab pair — the \
                 #2154 ruling)"
            );
        }

        // The beneath-facing stroke: inert under the mask.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Space").expect("Space parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_capture_open(),
            "the dialog still holds (the bare Space never reached the \
             view beneath it)"
        );
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the bare Space never completes the walk-seated task \
             beneath the open capture dialog"
        );
    });
}

/// `us4_s2` (#2157, the raw-Tab Return twin): the same walk over a
/// walk-seated habit row — however many bare hops, focus stays inside
/// the dialog's own stops, and the beneath-facing Return never opens
/// the beneath habit editor: no engine command drains, the view never
/// flips. The mapped walk's fifth hop seats the capture-target
/// picker's field, so the Return reaches the dialog's OWN picker —
/// its accept grammar opens the flyout over the armed dialog and the
/// dialog stays armed (the #2154 rule's own-keys face; the pre-#2282
/// text pinned the defect-era field landing, where the field's accept
/// grammar closed the dialog).
#[test]
fn us4_s2_bare_return_after_a_raw_tab_over_the_armed_capture_never_opens_the_beneath_editor() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The measurement's recipe: the walk cursor seats on the habit
        // row, the keyboard open arms the dialog, five raw hops must
        // stay inside the dialog's own stops.
        harness.press(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_capture_open());
        for hop in 1..=5 {
            step_tab(harness);
            let on_dialog_stop = harness.text_focus_count() == 1
                || harness.driver.focused_label().as_deref() == Some("Capture target");
            assert!(
                on_dialog_stop,
                "raw hop {hop} never leaves the armed capture dialog's \
                 own stops (the mask walk contains the Tab pair — the \
                 #2154 ruling)"
            );
        }

        // The beneath-facing stroke: the mapped walk's fifth hop seats
        // the capture-target picker's field, so the Return reaches the
        // DIALOG's OWN picker — its accept grammar opens the flyout
        // over the armed dialog (the #2154 rule: only the popover's
        // own keys work; the nested-child face us3_s1 pins) — and the
        // beneath editor never opens (the view never flips), no
        // command drains.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the bare Return never opens the walk-seated habit's \
             editor beneath the open capture dialog"
        );
        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::DropdownFacts>();
        assert!(
            facts.get_open()
                && facts.get_consumer() == taskboard_ui_slint::DropdownConsumer::CaptureTarget,
            "the dialog's own picker took the Return (the capture-target \
             flyout is open over the armed dialog) — the walk stayed \
             inside; the beneath editor never opened"
        );
        assert!(
            harness.handle.window().get_capture_open(),
            "the dialog stays armed under its own picker's flyout (the \
             setter twin's shape) — the beneath editor never opened"
        );
    });
}

/// `us4_s2` (the stage-A record of the CHORD ROUTES over armed
/// independent popovers — the stage-3 review's sweep revision, the
/// journey oracle that refuted the original sweep's quota claim):
/// the resolution walks the mask-truncated chain (`visible_chain`,
/// D11/D12), so the two armed popovers split. This journey pins the
/// QUOTA face; the setter face is the sibling journey's.
///
/// The habit QUOTA arms a TOTAL mask (`ContextId::HabitQuota` is in
/// every preset's masks list; the visible chain truncates to
/// `[HabitQuota]`) — the Global-bound menu and undo-picker chords
/// CANNOT resolve over it: the quota is keyboard-exclusive with
/// every chord-opened host (the pair table's `ExclusiveByMask` rows;
/// the pointer route is underlay-exclusive the same way). These
/// outcomes are the mask law, not a takeover gap — chunk B3 does not
/// flip them.
#[test]
fn us4_s2_the_quota_mask_blocks_the_chords() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // Arm the quota (the card's quota-phrase affordance), then
        // NEITHER Global chord resolves — no menu, no picker, the
        // quota stays armed and owns the keyboard.
        let quota_point = point_of(harness, "0/2");
        harness.driver.click_at(quota_point.0, quota_point.1);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_quota_open());
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "the menu chord never resolves over the armed quota (the \
             total mask truncates the chain below HabitQuota)"
        );
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+e").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !undo_picker_open(harness),
            "the undo-picker chord never resolves over the armed \
             quota (the same mask truncation)"
        );
        assert!(harness.handle.window().get_habits_quota_open());
        // The quota's own dismissal (its mask head's Escape binding).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_habits_quota_open());
    });
}

/// `us4_s2` (UX plan §4 US-4/S2 — the SETTER legs re-pinned to the
/// mask face by the 2026-12-21 #2111 option-B ruling, the PAUSE legs
/// by the #2150 option-1 ruling of the same day): the timer SETTER
/// arms the `TimerSetter` total mask and the habit PAUSE EDITOR the
/// `HabitPause` total mask, so the Global-bound menu and undo-picker
/// chords are INERT over both — nothing mounts, the armed surface
/// keeps the keyboard, and bare Escape dismisses it first (the
/// quota's `us4_s2_the_quota_mask_blocks_the_chords` shape).
#[test]
fn us4_s2_chord_takeover_closes_armed_vm_modal() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The menu chord over the armed setter: INERT under the mask
        // (the #2111 option-B ruling) — nothing mounts, the panel keeps
        // the keyboard, and Escape dismisses the panel itself.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "the menu chord never resolves over the armed setter (the \
             TimerSetter total mask truncates the chain — the #2111 \
             option-B ruling)"
        );
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "the setter stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "bare Escape dismisses the armed setter (the doorway arm)"
        );

        // The undo-picker chord over a re-armed setter: the same
        // inertness shape.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+e").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !undo_picker_open(harness),
            "the undo-picker chord never resolves over the armed \
             setter (the same total-mask truncation)"
        );
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "the setter stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "bare Escape dismisses the armed setter (the doorway arm)"
        );

        // The armed PAUSE EDITOR arms the `HabitPause` total mask (the
        // #2150 option-1 ruling — the setter's shape): both chords are
        // INERT over it — nothing mounts, the editor keeps the
        // keyboard, and bare Escape dismisses the editor first (the
        // quota's `us4_s2_the_quota_mask_blocks_the_chords` shape).
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_pause_open());
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "the menu chord never resolves over the armed pause editor \
             (the HabitPause total mask truncates the chain — the \
             #2150 option-1 ruling)"
        );
        assert!(
            harness.handle.window().get_habits_pause_open(),
            "the editor stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "bare Escape dismisses the armed pause editor (the doorway \
             arm)"
        );

        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_pause_open());
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+e").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !undo_picker_open(harness),
            "the undo-picker chord never resolves over the armed \
             pause editor (the same total-mask truncation)"
        );
        assert!(
            harness.handle.window().get_habits_pause_open(),
            "the editor stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "bare Escape dismisses the armed pause editor (the doorway \
             arm)"
        );
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2154 — the fielded-popover
/// type rule; Decision 55 names the date editors among the known
/// declared-head members awaiting their masks): the menu chord is
/// INERT over the ARMED due editor (the field phase — the picker is
/// default-open on entry, round-3 D10, and the field holds focus):
/// nothing mounts, the editor keeps the keyboard, nothing dispatches.
/// Today the editor arms NO mask — the chain is
/// `[DatePicker, ViInsert, Global]` in every phase and the chord
/// resolves on Global, opening the menu STACKED over the armed
/// editor — the leak this leg flips (#2158).
#[test]
fn us4_s2_the_menu_chord_over_the_armed_due_editor_is_inert() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        // Open the due editor (the "Edit due date" affordance): the
        // picker is default-open on entry and the FIELD holds focus —
        // the F11 field phase.
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the picker is default-open"
        );

        // The Global menu chord over the armed editor: INERT under
        // the mask — nothing mounts, the editor keeps the keyboard.
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "the menu chord never resolves over the armed due editor \
             (the DateEditor total mask truncates the chain — the \
             #2154 ruling)"
        );
        assert!(
            harness.handle.window().get_task_model().due_open,
            "the editor stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2154; Decision 55): the menu
/// chord twin over the WALKED date editor — the field→grid hand-over
/// (the Down-in-field step) arms the grid phase and the chord is
/// inert there too. Today the chain stays `[DatePicker, ViInsert,
/// Global]` in the walked phase as well (the D20 flip-back guards
/// hold Insert while the flow holds, and `Global` is unmasked), so
/// the chord still resolves — the leak this leg flips (#2158).
#[test]
fn us4_s2_the_menu_chord_over_the_walked_date_editor_is_inert() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // The field→grid hand-over (the walked phase).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid(),
            "the grid phase holds"
        );

        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "the menu chord never resolves over the walked date \
             editor (the DateEditor total mask truncates the chain — \
             the #2154 ruling)"
        );
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().due_open && window.get_task_model().date_picker_open,
                "the editor unit stays armed (the chord did not close it)"
            );
        }
        harness.assert_commands(&[]);
    });
}

/// US-4/S2 (operator ruling 2026-12-21, #2154; Decision 55): the
/// beneath-key letter's guard leg — bare Space over the WALKED date
/// editor never completes the beneath task. Green today for the
/// chain-shape reason the #2158 plan measures (the D20 flip-back
/// guards hold the Insert chain shape while the flow holds, so the
/// detail's verbs never join the chain) and green after the mask
/// lands (the stroke starves behind the truncation); the pin holds
/// the type rule's letter against future chain regressions. A
/// no-regression claim by construction — NOT a RED leg.
#[test]
fn us4_s2_bare_space_over_the_walked_date_editor_never_completes_the_beneath_task() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // Into the grid phase (the walked editor).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid(),
            "the grid phase holds"
        );

        // The beneath-facing stroke: inert — nothing dispatches, the
        // editor unit stays armed.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Space").expect("Space parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().due_open && window.get_task_model().date_picker_open,
                "the bare Space never completes the beneath task: the \
                 editor unit stays armed"
            );
        }
    });
}

/// `us4_s3` (Decision 28, #1990 — the history dialog joins the B3b
/// settle family; the SETTER leg re-pinned to the mask face by the
/// 2026-12-21 #2111 option-B ruling, the PAUSE leg by the #2150
/// option-1 ruling): the habit-history chord is INERT over both armed
/// surfaces (the `TimerSetter` / `HabitPause` total masks truncate
/// the chain — nothing mounts, the armed surface keeps the keyboard,
/// Escape dismisses it first). The pause leg's raw Tab stroke STAYS:
/// the walked-off-fields posture is the stronger pin — the chord is
/// inert in both phases under the mask.
#[test]
fn us4_s3_habit_history_takeover_closes_armed_popovers() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The setter leg: arm the subject (the habit row's log click —
        // the #1711 shape), then open the setter over it (its open
        // seam clears no subject). The setup's own dispatch (the log
        // click routes `LogHabit`) is consumed first, so the drained
        // lane below proves the CHORD dispatched nothing. The chord is
        // INERT under the mask (the #2111 option-B ruling).
        harness.handle.window().invoke_habits_log_clicked(0);
        harness.driver.advance_time(0);
        let _setup_dispatch = harness.engine.drain();
        open_setter(harness);
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+i").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habit_history_open(),
            "the history chord never resolves over the armed setter \
             (the TimerSetter total mask truncates the chain — the \
             #2111 option-B ruling)"
        );
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "the setter stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "bare Escape dismisses the armed setter (the doorway arm)"
        );

        // The pause leg: the pause opener arms the subject itself
        // (the seam seeds focused_habit); the raw Tab stroke STAYS
        // (the walked-off-fields posture is the stronger pin) and the
        // chord is INERT in both phases under the `HabitPause` mask
        // (the #2150 option-1 ruling) — the history dialog never
        // mounts, the editor keeps the keyboard, and bare Escape
        // dismisses the editor (the doorway arm).
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_pause_open(),
            "the pause editor armed"
        );
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+i").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habit_history_open(),
            "the history chord never resolves over the armed pause \
             editor (the HabitPause total mask truncates the chain — \
             the #2150 option-1 ruling)"
        );
        assert!(
            harness.handle.window().get_habits_pause_open(),
            "the editor stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "bare Escape dismisses the armed pause editor (the doorway \
             arm)"
        );
        assert!(!harness.handle.window().get_habit_history_open());
    });
}

/// `us4_s6` (#1905, Decision 1): the track-entries opener settles the
/// armed timer-setter before the modal mounts (clause 4,
/// closes-the-other). The funnel tier the `TimerSetter` total mask
/// cannot see: the direct route (`dispatch_action` — the automation
/// seam) carries the Today task-row `Ctrl+Shift+i` redirect
/// (`HabitHistory` flipped to `TaskTrackEntries`) straight past the
/// mask into the `TrackEntriesOpen` landing arm, so the arm itself
/// must run `settle_sibling_popovers` — the modal mounts over Today
/// with the setter disarmed (exactly one `TimeField`-hosting parent).
#[test]
fn us4_s6_track_entries_open_over_the_armed_setter_settles_it() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        // Seat the Today walk cursor on the fixture's overdue task row
        // (the batch2b `us1_s1` shape): the walk seats BEFORE the
        // arming — the setter's FocusScope consumes walk arrows while
        // it holds.
        harness.handle.dispatch_action(ActionId::NavFirstItem);
        harness.driver.advance_time(0);
        open_setter(harness);
        // The direct route the mask never sees: the Today redirect
        // flips the chord's id to `TaskTrackEntries` (the walk subject
        // is the task) and the `TrackEntriesOpen` arm mounts the modal.
        harness.handle.dispatch_action(ActionId::HabitHistory);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the modal mounts over Today (the redirect's direct face)"
        );
        assert!(
            harness.handle.window().get_task_model().track_entries_open,
            "the track-entries modal mounted over the armed setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the landing arm settles the armed setter before the modal \
             mounts (clause 4, closes-the-other) — at most one \
             TimeField-hosting parent mounted at once"
        );
        harness.assert_commands(&[]);
    });
}

/// `us4_s7` (#1905, decisions 16/17, the ruled option 1 — the
/// view-binding belt): the timer-setter is born on Today (its only
/// openers are the Today view's header affordances), so a root swap
/// away from Today disarms it on the same reconciliation pass —
/// decision 16's "coming back to Today shows it closed". The direct
/// route (`dispatch_action`) is the face the total mask cannot see:
/// opening the task (`TaskEdit` → `Activate` → `activate_focused`
/// swaps the root to `TaskDetail`) while the setter is armed used to
/// leave `timer-unit` mounted over the new view — the issue's path-2
/// witness.
#[test]
fn us4_s7_view_change_disarms_the_today_bound_setter() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        // Seat the Today walk cursor on the fixture's overdue task row
        // (the batch2b `us1_s1` shape), then arm the setter over it.
        harness.handle.dispatch_action(ActionId::NavFirstItem);
        harness.driver.advance_time(0);
        open_setter(harness);
        // Leave Today by the task-open class: the root swap runs ONE
        // pass (`replace_root`'s `RefreshNow` → `refresh_forced`).
        harness.handle.dispatch_action(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::TaskDetail,
            "the task opened (the root swapped to TaskDetail)"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the view-binding belt disarms the Today-born setter on \
             the root swap (decisions 16/17)"
        );
        // Decision 16's return leg: coming back to Today shows it
        // CLOSED (the flag dropped, not hidden).
        harness.handle.dispatch_action(ActionId::ViewToday);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "back on Today"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the return to Today shows the setter closed (the flag \
             was dropped, not hidden)"
        );
        harness.assert_commands(&[]);
    });
}

/// `us4_s8` (#2234, decisions 16/17 — the view-binding belt's quota
/// leg): the habit-quota popover is born on Today (the row-phrase
/// affordance exists only in the Today view), so leaving Today — by
/// the flip-class route AND by the task-open class — disarms it on
/// the same reconciliation pass, and the return to Today shows it
/// closed. On the un-edited tree it rode every root swap still
/// armed — the popover over Board is the defect witness.
#[test]
fn us4_s8_view_change_disarms_the_armed_habit_quota_popover() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        // Arm the quota through the row-phrase SEAM (the us4_s1
        // idiom) and pin the exclusive armed state.
        harness.handle.window().invoke_habits_quota_edit_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: true,
                pause: false
            },
            "the quota popover armed alone"
        );
        // Leave Today by the flip-class route (the direct route the
        // mask cannot see): the root swap runs ONE pass.
        harness.handle.dispatch_action(ActionId::NavFocusBoard);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Board,
            "the flip left Today"
        );
        assert!(
            !harness.handle.window().get_habits_quota_open(),
            "the view-binding belt disarms the Today-born quota \
             popover on the root swap (decisions 16/17)"
        );
        // Decision 16's return leg: coming back to Today shows it
        // closed.
        harness.handle.dispatch_action(ActionId::ViewToday);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_quota_open(),
            "the return to Today shows the quota popover closed"
        );
        // Re-arm, then leave by the task-open class: the quota dies
        // with the root swap to TaskDetail, and neither sibling arms.
        harness.handle.window().invoke_habits_quota_edit_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: true,
                pause: false
            },
            "the quota re-armed on Today"
        );
        harness.handle.dispatch_action(ActionId::NavFirstItem);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::TaskDetail,
            "the task opened (the root swapped to TaskDetail)"
        );
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: false
            },
            "the task-open class disarms the quota too; no sibling arms"
        );
        harness.assert_commands(&[]);
    });
}

/// `us4_s9` (#2234, decisions 16/17 — the view-binding belt's pause
/// leg): the habit-pause editor is born on Today (the row-affordance
/// exists only in the Today view) and its on-anchor pins the panel to
/// a Today habits section, so on the un-edited tree the armed editor
/// rendered over the WRONG view after a root swap — the stale-anchor
/// witness decision 17 names. The belt disarms it on the same pass,
/// and the return to Today shows it closed.
#[test]
fn us4_s9_view_change_disarms_the_armed_habit_pause_editor() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        // Arm the pause editor through the row-affordance SEAM (the
        // us4_s3 pause-leg idiom) and pin the exclusive armed state.
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: true
            },
            "the pause editor armed alone"
        );
        // Leave Today by the flip-class route: the root swap runs ONE
        // pass.
        harness.handle.dispatch_action(ActionId::NavFocusBoard);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Board,
            "the flip left Today"
        );
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "the view-binding belt disarms the Today-born pause \
             editor on the root swap (decisions 16/17) — the \
             stale-anchor panel no longer renders over the wrong view"
        );
        // Decision 16's return leg: coming back to Today shows it
        // closed.
        harness.handle.dispatch_action(ActionId::ViewToday);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "the return to Today shows the pause editor closed"
        );
        // Re-arm, then leave by the task-open class: the editor dies
        // with the root swap to TaskDetail, and neither sibling arms.
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: true
            },
            "the pause editor re-armed on Today"
        );
        harness.handle.dispatch_action(ActionId::NavFirstItem);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::TaskDetail,
            "the task opened (the root swapped to TaskDetail)"
        );
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: false
            },
            "the task-open class disarms the editor too; no sibling arms"
        );
        harness.assert_commands(&[]);
    });
}

/// The "Calendar grid" scope's realized window-space origin and size
/// (the picker panel's rect: the grid scope is the picker's root).
fn picker_grid_origin(harness: &Harness) -> (f32, f32) {
    let grid = harness
        .driver
        .find_by_label("Calendar grid")
        .expect("the picker's grid scope mounts while the picker is open");
    let origin = grid.absolute_position();
    (origin.x, origin.y)
}

/// The reading-order index of the grid's first blank cell (the
/// model's flat grid and the mounted `day-cell` repetition share the
/// order).
fn first_blank_cell(harness: &Harness) -> Option<usize> {
    harness
        .handle
        .window()
        .get_task_model()
        .date_grid
        .iter()
        .flat_map(|row| row.iter().collect::<Vec<_>>())
        .position(|cell| cell.blank)
}

/// The scheduled editor with a junk buffer and its default-open
/// picker — the mount the dead-space legs address (the due editor's
/// picker sits below the detail's field rows; this one lies over
/// them). Returns the harness seeded.
fn scheduled_editor_with_junk(harness: &mut Harness) {
    harness.press(ActionId::NavFocusDown);
    harness.press(ActionId::NavFocusDown);
    harness.press(ActionId::NavNextView);
    harness.press(ActionId::NavNextView);
    harness.driver.click_by_label("Edit start date");
    harness.driver.advance_time(0);
    harness.type_text("soon");
    let window = harness.handle.window();
    assert!(
        window.get_task_model().scheduled_open && window.get_task_model().date_picker_open,
        "the scheduled editor arms with its default-open picker"
    );
    assert_eq!(
        window.get_task_model().scheduled_text,
        "soon",
        "the junk buffer is typed"
    );
    assert!(
        harness.engine.drain().is_empty(),
        "typing junk dispatches nothing"
    );
}

/// The armed-with-junk oracle after a press inside the picker's dead
/// space: the child closes, the editor and its buffer stay, nothing
/// dispatches.
fn assert_child_only_closed(harness: &mut Harness) {
    harness.driver.advance_time(0);
    {
        let window = harness.handle.window();
        assert!(
            !window.get_task_model().date_picker_open,
            "the dead-space click closes the child"
        );
        assert!(
            window.get_task_model().scheduled_open,
            "a click INSIDE the picker never settles the editor"
        );
        assert_eq!(
            window.get_task_model().scheduled_text,
            "soon",
            "the junk buffer survives — it is not click-away"
        );
    }
    assert!(
        harness.engine.drain().is_empty(),
        "closing the child dispatches nothing"
    );
}

/// `us1_s3`, the child's own dead space (the C-4(a) ladder, M3b B2a —
/// the stage-3 review's find): a press on the picker panel's padding
/// falls through the no-underlay child to the editor host's layers and
/// closes ONLY the child. (With the grid scope's click-to-focus on, the
/// same press moved focus into the grid and the field's `focus-lost`
/// settled the editor — junk discarded under a click inside the picker.)
#[test]
fn us1_s3_picker_padding_click_closes_only_the_picker() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        scheduled_editor_with_junk(harness);
        let (x, y) = picker_grid_origin(harness);
        harness.driver.click_at(x + 2.0, y + 2.0);
        assert_child_only_closed(harness);
    });
}

/// `us1_s3`, the blank-cell leg of the same ladder: a blank grid cell
/// mounts no live touch area, so the press is the picker's dead space —
/// it closes ONLY the child and leaves the junk buffer armed.
#[test]
fn us1_s3_blank_cell_click_closes_only_the_picker() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        scheduled_editor_with_junk(harness);
        let index = first_blank_cell(harness).expect("the grid mounts blank cells");
        let cells = harness.driver.find_all_by_id("DatePicker::day-cell");
        let point = support::driver::centre(
            cells
                .get(index)
                .unwrap_or_else(|| panic!("day cell {index} mounts")),
        );
        harness.driver.click_at(point.0, point.1);
        assert_child_only_closed(harness);
    });
}

// -- US-1: the dead band's right-button half (Decision 26.6, #1902) ----
//
// The anchored-host legs run on the menu fixture: the US-5 harness
// computes a dead-band point PROVEN strictly inside
// `AnchoredOverlayHost::deadspace` (`us5_s2`'s absorb leg). The track
// fixture's candidate strip (beside the Calendar toggle) IS inside the
// band: the entries host's width law lifts the panel to the form row's
// preferred width (absorbed through toggle.right+10; the underlay
// starts at the panel's right edge — #2022's overflow mechanism did
// not reproduce). The red that failed the original track-fixture
// guard leg was #2023's root cause — the track form face's collapsed
// height seed: the form face's height mirror lacked the init seed its
// list-face twin carries (5db87ff18), so the panel stayed at the
// degenerate space-1 height until the seed landed and EVERY band
// click resolved the underlay ladder (not a one-off stale route).
// With the seed the strip is in-band and absorbs on the mount's
// first evaluation; the legs "staying out of the quirk's window" is
// moot (there is no quirk). The menu fixture keeps the point
// derivable from realized facts. The child-panel legs run on the
// editor pair: the picker's padding corner is the proven fall-through
// point (`us1_s3_picker_padding_click`), and with the quick-list
// grandchild open the same corner is the #1822 knob's dead space.

/// `us1_s2` (US-1/S2, AC-2 — Decision 26.6's guard leg, #1902): with
/// NO child open, a right-button DOWN on the parent's dead band is
/// absorbed — the `child-open` guard keeps the route inert and nothing
/// dismisses (the childless default stays byte-identical). The
/// child-panel face of the same leg: the grandchild dead-space layer
/// is structurally ABSENT without a grandchild (the knob's
/// conditional), so the same right press on the picker's padding falls
/// through to the parent's layers and closes ONLY the picker — the
/// no-underlay law, unchanged under the right hand (the editor and its
/// junk buffer stay armed).
#[test]
fn us1_s2_right_press_with_no_child_open_is_inert() {
    // 1. The anchored host (the menu pair): the childless dead band
    //    absorbs — the menu stays armed at root level.
    run_us5_journey(|harness| {
        open_board_card_context_menu(harness, 650.0, 200.0);
        assert_eq!(
            menu_active_group(harness),
            -1,
            "typed precondition: no child (fly-out) open"
        );
        let (dx, dy) = root_deadspace_point(harness);
        harness.driver.right_press_at(dx, dy);
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness),
            "the childless band's right press never dismisses the menu"
        );
        assert_eq!(
            menu_active_group(harness),
            -1,
            "the guard kept the route inert at root level"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "an absorbed press dispatches nothing"
        );
    });

    // 2. The child panel: no grandchild, no layer — the press falls
    //    through and resolves child-first at the parent.
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        scheduled_editor_with_junk(&mut *harness);
        let (x, y) = picker_grid_origin(harness);
        harness.driver.right_press_at(x + 2.0, y + 2.0);
        assert_child_only_closed(&mut *harness);
    });
}

/// `us1_s3` (US-1/S3, R-1 — the contrast twin, Decision 26.6, #1902):
/// a right-button DOWN on the scrim — outside the parent panel, on the
/// host's dismissal underlay — keeps resolving the host's OWN
/// dismissal seam: the whole menu closes (unchanged law; the band's
/// child-only route must not blur the scrim's whole-overlay
/// resolution).
#[test]
fn us1_s3_right_press_on_scrim_dismisses_the_whole_overlay() {
    run_us5_journey(|harness| {
        open_board_card_context_menu(harness, 650.0, 200.0);
        harness.driver.right_press_at(10.0, 450.0);
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "the scrim's right press resolves the whole overlay (R-1)"
        );
    });
}

/// `us1_s1` (US-1/S1, AC-1 — the ruled route, Decision 26.6, #1902):
/// a right-button DOWN on the parent's dead band fires the C-4(a)
/// child-first route — ONLY the child closes, the parent stays open
/// and armed. One leg per host family (the acceptance's per-host
/// legs): the anchored host (the menu pair — the band's route is
/// `menu-level-back()`) and the child panel (the editor pair's picker
/// with its quick-list grandchild — the #1822 knob's dead space).
#[test]
fn us1_s1_right_press_on_parent_dead_band_closes_only_child() {
    // 1. The anchored host: the band's right press closes only the
    //    fly-out (level-back); the menu stays armed.
    run_us5_journey(|harness| {
        open_board_card_context_menu(harness, 650.0, 200.0);
        harness.driver.click_by_label("Labels");
        harness.driver.advance_time(0);
        let labels_group = menu_active_group(harness);
        assert!(labels_group >= 0, "typed precondition: the fly-out is open");
        assert_disjoint_flyout(harness);
        let (dx, dy) = root_deadspace_point(harness);
        harness.driver.right_press_at(dx, dy);
        harness.driver.advance_time(0);
        assert_eq!(
            menu_active_group(harness),
            -1,
            "the band's right press closes ONLY the fly-out (level-back)"
        );
        assert!(
            menu_open(harness),
            "the parent stays open and armed: the right press never \
             resolved the menu's own dismissal"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "closing the child dispatches nothing"
        );
    });

    // 2. The child panel: the grandchild knob's dead space — the
    //    right press on the picker's padding closes only the quick
    //    list; the picker and the editor stay armed.
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "typed precondition: the picker child default-opens"
        );
        // Record the padding corner before the grandchild mounts
        // (#1023) — the proven fall-through point, and with the knob
        // armed the same corner is the picker's own dead space.
        let (x, y) = picker_grid_origin(harness);
        harness.driver.click_by_label("Quick times");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::TimeFieldFacts>()
                .get_open(),
            "typed precondition: the quick-list grandchild is open"
        );
        harness.driver.right_press_at(x + 2.0, y + 2.0);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window
                    .global::<taskboard_ui_slint::TimeFieldFacts>()
                    .get_open(),
                "the band's right press closes ONLY the grandchild"
            );
            assert!(
                window.get_task_model().date_picker_open,
                "the picker survives its grandchild's dismissal"
            );
            assert!(window.get_task_model().due_open, "the editor stays armed");
        }
        assert!(
            harness.engine.drain().is_empty(),
            "closing the grandchild dispatches nothing"
        );
    });
}

/// `us1_s4` (US-1/S4, R-2/AC-3 — the pairing pin, Decision 26.6,
/// #1902): the LEFT click on the dead band keeps its C-4(a) routing —
/// closes only the child — and the same pixels answer the right press
/// with the same outcome (both hands, one lesson: the pairing the fix
/// exists for).
#[test]
fn us1_s4_left_click_on_dead_band_unchanged() {
    run_us5_journey(|harness| {
        open_board_card_context_menu(harness, 650.0, 200.0);
        harness.driver.click_by_label("Labels");
        harness.driver.advance_time(0);
        let labels_group = menu_active_group(harness);
        assert!(labels_group >= 0, "typed precondition: the fly-out is open");

        // The LEFT click: the C-4(a) law, unchanged.
        let (dx, dy) = root_deadspace_point(harness);
        harness.driver.click_at(dx, dy);
        harness.driver.advance_time(0);
        assert_eq!(
            menu_active_group(harness),
            -1,
            "the left click keeps closing only the fly-out (R-2)"
        );
        assert!(
            menu_open(harness),
            "the parent stays armed under the left click"
        );

        // The same pixels, the right hand: the fly-out re-opens, the
        // right press answers with the left hand's outcome.
        harness.driver.click_by_label("Labels");
        harness.driver.advance_time(0);
        assert_eq!(
            menu_active_group(harness),
            labels_group,
            "typed precondition: the fly-out is re-opened"
        );
        harness.driver.right_press_at(dx, dy);
        harness.driver.advance_time(0);
        assert_eq!(
            menu_active_group(harness),
            -1,
            "the right press answers with the left hand's outcome"
        );
        assert!(
            menu_open(harness),
            "the parent stays armed under both hands"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "either hand's child dismissal dispatches nothing"
        );
    });
}

// -- US-1/S5-S7: the modal dialog's dead-band right press (Decision
// 54, #2021 — the #1823 knob's two-handed twin) -----------------------

/// The track-entries modal face over Today (#1711's centered mount,
/// the batch2b typed recipe): ensure Today, walk onto the first task
/// row, dispatch `HabitHistory` — the #1638 subject-aware flip routes
/// it as `TaskTrackEntries` and the centered `ModalDialogHost` mounts
/// (the host gate excludes task-detail, so the face is this one).
fn run_modal_face_journey(job: impl FnOnce(&mut Harness) + Send + 'static) {
    let (_fx, state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let settings = taskboard_ui_slint::UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..taskboard_ui_slint::UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.driver.advance_time(0);
        if harness.handle.window().get_current_view() != taskboard_ui_slint::View::Today {
            harness.handle.dispatch_action(ActionId::ViewToday);
            harness.driver.advance_time(0);
        }
        harness.handle.dispatch_action(ActionId::NavFirstItem);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::HabitHistory);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                window.get_current_view() == taskboard_ui_slint::View::Today,
                "typed precondition: the modal face mounts over Today"
            );
            assert!(
                window.get_task_model().track_entries_open,
                "typed precondition: the entries overlay mounted over Today"
            );
        }
        job(harness);
    });
}

/// Top-right padding corner of the mounted modal host's realized
/// panel, recorded after the settle pass (the fresh-mount layout
/// delivery: a clock tick plus a parked hover — the menu fixture's
/// recorded idiom): strictly inside `ModalDialogHost::deadspace`, in
/// the padding band above the title row, covered by no interactive
/// child.
fn modal_panel_deadspace_point(harness: &mut Harness) -> (f32, f32) {
    harness.driver.advance_time(0);
    harness.driver.hover_at(1.0, 99_999.0);
    harness.driver.advance_time(0);
    let panels = harness.driver.find_all_by_id("ModalDialogHost::panel");
    assert_eq!(
        panels.len(),
        1,
        "typed precondition: exactly one modal host is mounted"
    );
    let panel = panels.first().expect("the modal panel is mounted");
    let pos = panel.absolute_position();
    let size = panel.size();
    assert!(
        size.width > 0.0 && size.height > 0.0,
        "the modal panel's rect is realized"
    );
    (pos.x + size.width - 4.0, pos.y + 4.0)
}

/// `us1_s6` (US-1/S6, AC-2 — Decision 54's guard leg, #2021): with NO
/// child open, a right-button DOWN on the modal dialog's dead space is
/// absorbed — the `child-open` guard keeps the route inert and nothing
/// dismisses (the childless default stays byte-identical). The
/// positive control on the same journey: the SCRIM's right press
/// still resolves the whole dialog (R-1's modal edition) — the host
/// was live, so the band's inertness is the guard, not a dead band.
#[test]
fn us1_s6_right_press_on_modal_dead_band_with_no_child_is_inert() {
    // 1. The capture dialog: a draft armed, dropdown closed — the
    //    band's right press closes nothing and dispatches nothing (a
    //    wrong accept-route would dispatch CaptureTask).
    let (state, _board_a, _board_b, _idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey(state, move |harness| {
        let pts = open_capture_recording_points(harness);
        harness.type_text("inert draft");
        harness.driver.advance_time(0);
        assert!(
            !dropdown_open(harness),
            "typed precondition: no child (dropdown) open"
        );
        harness
            .driver
            .right_press_at(pts.deadspace.0, pts.deadspace.1);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_capture_open(),
            "the childless band's right press never dismisses the dialog"
        );
        assert!(
            !dropdown_open(harness),
            "nothing opened and nothing closed under the guard"
        );
        harness.assert_commands(&[]);
    });

    // 2. The track-entries modal face: the childless band absorbs,
    //    then the scrim's right press resolves the whole dialog. The
    //    band leg is a FULL right click (press+release): the bare
    //    press would leave the pointer grabbed by the band's
    //    TouchArea and starve the scrim control's own press (the M3b
    //    B2d grab mechanic).
    run_modal_face_journey(|harness| {
        let (dx, dy) = modal_panel_deadspace_point(harness);
        harness.driver.right_click_at(dx, dy);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().track_entries_open,
                "the childless band's right press never dismisses the dialog"
            );
            assert!(
                !window.get_track_form_open(),
                "nothing opened and nothing closed under the guard"
            );
            assert!(
                !window.get_track_form_grid_open(),
                "the guard kept the route inert"
            );
        }
        assert!(
            harness.engine.drain().is_empty(),
            "an absorbed press dispatches nothing"
        );

        // The positive control: the scrim's right press resolves the
        // dialog (the confirm-kind `dismissed` → the adapter funnel).
        harness.driver.right_click_at(6.0, 6.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().track_entries_open,
            "the scrim's right press resolves the whole dialog (R-1)"
        );
    });
}

/// The modal face with the form and the grid child open (the typed
/// preconditions), returning the dead-band corner recorded BEFORE the
/// grid mounts (#1023) — the grid anchors below the date row and can
/// never cover the top-right padding band.
fn track_modal_with_grid_open(harness: &mut Harness) -> (f32, f32) {
    harness.driver.click_by_label("Add time entry");
    harness.driver.advance_time(0);
    assert!(
        harness.handle.window().get_track_form_open(),
        "typed precondition: the form is open"
    );
    let (dx, dy) = modal_panel_deadspace_point(harness);
    harness.driver.click_by_label("Calendar");
    harness.driver.advance_time(0);
    harness.driver.advance_time(0);
    assert!(
        harness.handle.window().get_track_form_grid_open(),
        "typed precondition: the grid child is open"
    );
    (dx, dy)
}

/// `us1_s5` (US-1/S5, AC-1 — the ruled route, Decision 54, #2021): a
/// right-button DOWN on the modal dialog's dead band fires the C-4(a)
/// child-first route — ONLY the child closes, the dialog stays open
/// and armed. One leg per modal mount (the acceptance's per-mount
/// legs): the capture dialog's target dropdown and the track-entries
/// centered modal's grid child.
#[test]
fn us1_s5_right_press_on_modal_dead_band_closes_only_child() {
    // 1. The capture dialog: the dropdown open — the band's right
    //    press closes ONLY the dropdown (the draft NOT committed).
    let (state, _board_a, _board_b, _idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey(state, move |harness| {
        let pts = open_capture_recording_points(harness);
        harness.type_text("right band draft");
        harness.driver.advance_time(0);
        click_capture_target_toggle(harness, &pts);
        assert!(
            dropdown_open(harness),
            "typed precondition: the dropdown is open"
        );
        harness
            .driver
            .right_press_at(pts.deadspace.0, pts.deadspace.1);
        assert_only_capture_dropdown_closed(harness, "modal dead-band right press");
    });

    // 2. The track-entries modal face: the grid child open — the
    //    band's right press closes ONLY the grid (form and overlay
    //    stay armed).
    run_modal_face_journey(|harness| {
        let (dx, dy) = track_modal_with_grid_open(harness);
        harness.driver.right_press_at(dx, dy);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_track_form_grid_open(),
                "the band's right press closes ONLY the grid child"
            );
            assert!(
                window.get_track_form_open(),
                "the form survives the grid's dismissal"
            );
            assert!(
                window.get_task_model().track_entries_open,
                "the dialog stays open and armed"
            );
        }
        assert!(
            harness.engine.drain().is_empty(),
            "closing the child dispatches nothing"
        );
    });
}

/// `us1_s7` (US-1/S7, AC-3 — the pairing pin, Decision 54, #2021):
/// the LEFT click on the modal dead band keeps its C-4(a) routing —
/// closes only the child — and the same pixels answer the right press
/// with the same outcome (both hands, one lesson). The track-modal
/// face had no dead-band pin at all; this is its first.
#[test]
fn us1_s7_modal_dead_band_answers_both_hands() {
    run_modal_face_journey(|harness| {
        let (dx, dy) = track_modal_with_grid_open(harness);

        // The LEFT click: the C-4(a) law, unchanged.
        harness.driver.click_at(dx, dy);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_track_form_grid_open(),
            "the left click keeps closing only the grid (R-2)"
        );
        assert!(
            harness.handle.window().get_track_form_open(),
            "the form stays armed under the left click"
        );

        // The grid re-opens; the right press answers with the left
        // hand's outcome.
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_track_form_grid_open(),
            "typed precondition: the grid is re-opened"
        );
        harness.driver.right_press_at(dx, dy);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_track_form_grid_open(),
            "the right press answers with the left hand's outcome"
        );
        assert!(
            harness.handle.window().get_track_form_open(),
            "the form stays armed under both hands"
        );
        assert!(
            harness.handle.window().get_task_model().track_entries_open,
            "the dialog stays armed under both hands"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "either hand's child dismissal dispatches nothing"
        );
    });
}

/// The walk mask with the nested picker open (#1829, the operator's
/// 2026-12-07 ruling — flipped from the stage-3 review's degenerate
/// pin, #1254): the mask is armed by the `EditDate` flow alone (the
/// adapter's site table) and the editor unit declares TWO stops while
/// the picker is open — the host's `walk-stops` binding (stop 0 the
/// field, stop 1 the grid). The facts follow the phase: the cursor
/// re-publishes to the stop that took focus (the mask-walk-facts
/// host-owned law, the track-entries rows' per-stop idiom).
#[test]
fn us1_the_editor_unit_declares_two_walk_stops_with_the_picker_open() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        let facts = |harness: &Harness| {
            let mask = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::MaskWalkFacts>();
            (mask.get_armed(), mask.get_extent(), mask.get_cursor())
        };
        let grid_holds_focus = |harness: &Harness| {
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid()
        };
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the picker is default-open"
        );
        assert!(!grid_holds_focus(harness), "the field phase");
        assert_eq!(
            facts(harness),
            (true, 2, 0),
            "the field phase: armed, two stops, the field's cursor"
        );
        // The phase step back: the grid takes focus (the Down-in-field
        // hand-over), the editor and its picker stay.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        assert!(grid_holds_focus(harness), "the grid phase");
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().due_open && window.get_task_model().date_picker_open,
                "the hand-over keeps the editor unit open"
            );
        }
        assert_eq!(
            facts(harness),
            (true, 2, 1),
            "the grid phase: armed, two stops, the grid's cursor"
        );
        harness.assert_commands(&[]);
    });
}

/// #1829 rule 1 (the operator's 2026-12-07 ruling): Tab from the date
/// field with the picker open walks INTO the unit — the grid takes
/// focus, and the typed buffer is kept intact: the editor and its
/// picker stay armed and nothing dispatches.
#[test]
fn us1_tab_walks_from_the_date_field_into_the_open_picker_grid() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the picker is default-open"
        );
        harness.type_text("2");
        harness.driver.advance_time(0);
        let buffer_before = harness
            .handle
            .window()
            .get_task_model()
            .due_text
            .to_string();

        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Tab").expect("Tab"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid(),
            "the grid took focus"
        );
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().due_open && window.get_task_model().date_picker_open,
                "the walk keeps the editor unit armed"
            );
            assert_eq!(
                window.get_task_model().due_text.as_str(),
                buffer_before.as_str(),
                "the typed buffer survives the hand-over"
            );
        }
        harness.assert_commands(&[]);
        let mask = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::MaskWalkFacts>();
        assert_eq!(
            (mask.get_armed(), mask.get_extent(), mask.get_cursor()),
            (true, 2, 1),
            "the mask facts followed the walk onto the grid stop"
        );
    });
}

/// #1829 rule 3 (the operator's 2026-12-07 ruling): Shift+Tab from the
/// grid walks back to the date text field and the picker STAYS open —
/// the buffer intact, nothing dispatches.
#[test]
fn us1_shift_tab_walks_from_the_grid_back_to_the_field() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.type_text("2");
        harness.driver.advance_time(0);
        let buffer_before = harness
            .handle
            .window()
            .get_task_model()
            .due_text
            .to_string();
        // Into the grid phase via the Down-in-field hand-over (the
        // phase-step machinery the ruling builds on).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid(),
            "the grid phase holds"
        );

        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Shift+Tab").expect("Shift+Tab"));
        harness.driver.advance_time(0);
        assert!(
            !harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid(),
            "the field holds focus again"
        );
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().due_open && window.get_task_model().date_picker_open,
                "the picker stays open through the backwards step"
            );
            assert_eq!(
                window.get_task_model().due_text.as_str(),
                buffer_before.as_str(),
                "the typed buffer survives the return"
            );
        }
        harness.assert_commands(&[]);
        let mask = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::MaskWalkFacts>();
        assert_eq!(
            (mask.get_armed(), mask.get_extent(), mask.get_cursor()),
            (true, 2, 0),
            "the mask facts followed the walk back onto the field stop"
        );
    });
}

/// #1829 rule 2 (the operator's 2026-12-07 ruling): Tab from the
/// grid's last stop closes the picker and moves focus OUT of the
/// editor unit — no wrap inside the unit — and the walk-away settles
/// through the one commit/discard funnel (the D-3 walk-away letter:
/// the parseable seeded buffer commits).
#[test]
fn us1_tab_from_the_grid_settles_and_exits_the_editor_unit() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // Into the grid phase; the seeded buffer is the parseable
        // field value.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);

        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Tab").expect("Tab"));
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().date_picker_open,
                "the picker closed with the unit"
            );
            assert!(
                !window.get_task_model().due_open,
                "the editor settled — the unit is gone, no wrap inside it"
            );
        }
        assert!(
            !harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid(),
            "no unit stop holds focus"
        );
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Edit start date"),
            "the traversal landed on the unit's NEXT outside stop (the \
                scheduled field follows the editor unit)"
        );
        // The parseable seeded buffer committed through the funnel.
        let settled = vec![taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 1, 31))),
                ..taskboard_domain::TaskChanges::default()
            },
        }];
        harness.assert_commands(settled.as_slice());
    });
}

/// #1829 rule 4 (the operator's 2026-12-07 ruling): Shift+Tab from the
/// field with the picker open keeps today's semantics — the editor
/// settles (the field's focus loss funnel: the parseable seeded buffer
/// commits) and focus moves backwards.
#[test]
fn us1_shift_tab_from_the_field_settles_backwards() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);

        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Shift+Tab").expect("Shift+Tab"));
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().date_picker_open,
                "the picker closed with the settled editor"
            );
            assert!(!window.get_task_model().due_open, "the editor settled");
        }
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Edit due date"),
            "the settle routing lands focus on the unit's opener — the \
                backwards move (today's semantics, the pre-#1829 pin)"
        );
        let settled = vec![taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 1, 31))),
                ..taskboard_domain::TaskChanges::default()
            },
        }];
        harness.assert_commands(settled.as_slice());
    });
}

/// #1829's field parity (the issue names the due/scheduled editor
/// pair): the scheduled unit walks the same two stops — the mask arms
/// for the scheduled editor too (`FocusSeam::ScheduledEditor` in the
/// site table), and the junk buffer survives both directions.
#[test]
fn us1_the_scheduled_editor_unit_walks_two_stops_too() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        let facts = |harness: &Harness| {
            let mask = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::MaskWalkFacts>();
            (mask.get_armed(), mask.get_extent(), mask.get_cursor())
        };
        let grid_holds_focus = |harness: &Harness| {
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid()
        };
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit start date");
        harness.driver.advance_time(0);
        harness.type_text("soon");
        harness.driver.advance_time(0);
        assert_eq!(
            facts(harness),
            (true, 2, 0),
            "the scheduled unit arms the mask with two stops"
        );

        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Tab").expect("Tab"));
        harness.driver.advance_time(0);
        assert!(grid_holds_focus(harness), "the grid took focus");
        assert_eq!(
            harness
                .handle
                .window()
                .get_task_model()
                .scheduled_text
                .as_str(),
            "soon",
            "the junk buffer survives the forwards step"
        );
        assert_eq!(facts(harness), (true, 2, 1), "the grid stop's cursor");

        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Shift+Tab").expect("Shift+Tab"));
        harness.driver.advance_time(0);
        assert!(!grid_holds_focus(harness), "the field holds focus again");
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().scheduled_open && window.get_task_model().date_picker_open,
                "the picker stays open through the backwards step"
            );
            assert_eq!(
                window.get_task_model().scheduled_text.as_str(),
                "soon",
                "the junk buffer survives the return"
            );
        }
        harness.assert_commands(&[]);
    });
}

/// #1829's ruled loop composed with the grid's own arrow grammar:
/// the ruled Shift+Tab return hands the field back WITHOUT firing a
/// settle — a latch left riding (a picker-panel click grab whose
/// funnel never fired; the keyboard path arms nothing since #1854
/// narrowed the per-key entry set away) would swallow the NEXT
/// genuine settle (the drop funnel's recorded hazard,
/// `drop_date_picker`). The return clears any stale latch: the
/// following Shift+Tab settles (rule 4), commits the picker-edited
/// buffer through the one funnel, and moves focus backwards off the
/// unit.
#[test]
fn us1_the_ruled_walk_back_clears_the_grid_latch_for_the_next_settle() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        let grid_holds_focus = |harness: &Harness| {
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid()
        };
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // Into the grid phase; one arrow steps the selection — the
        // buffer follows the picker's live sync onto the moved date
        // (the keyboard path arms nothing: #1854).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Left").expect("Left"));
        harness.driver.advance_time(0);
        // Rule 3: back to the field, the picker stays open.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Shift+Tab").expect("Shift+Tab"));
        harness.driver.advance_time(0);
        assert!(
            !grid_holds_focus(harness),
            "the field holds focus again after the return"
        );
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the picker stays open through the return"
        );
        // Rule 4: the editor settles — the stale latch must not
        // swallow it — and focus moves backwards off the unit.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Shift+Tab").expect("Shift+Tab"));
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().date_picker_open,
                "the picker closed with the settled editor"
            );
            assert!(!window.get_task_model().due_open, "the editor settled");
        }
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Edit due date"),
            "the settle routing lands focus on the unit's opener — the \
                backwards move (today's semantics, rule 4's letter)"
        );
        // The picker-edited buffer committed through the funnel: the
        // arrow's live-synced bare date (the seeded buffer stays
        // date-only — the picker's time is None), so the bare-date
        // DayEnd mint applies (#1764).
        let settled = vec![taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 1, 30))),
                ..taskboard_domain::TaskChanges::default()
            },
        }];
        harness.assert_commands(settled.as_slice());
    });
}

/// #1854 shape 2 (the Grid-Enter rider): the picker's Return is the
/// phase hand-over, never a commit — the field takes focus back and
/// the picker stays open. A latch armed on that stroke's entry rides
/// the programmatic hand-over — a focus GAIN fires no settle funnel —
/// and the NEXT genuine settle (the field's Shift+Tab, the ruled
/// cell 4's native fall-through into the focus-loss funnel) is
/// swallowed once: the first settle attempt silently does nothing.
/// With no stale latch riding (#1854), the same Shift+Tab settles:
/// the seeded buffer (Commit syncs nothing) commits through the one
/// funnel.
#[test]
fn us1_grid_enter_leaves_no_stale_latch_for_the_next_settle() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // Into the grid phase.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        // Grid-Enter: the phase hand-over — the field takes focus
        // back, the picker stays open, nothing dispatches (the
        // task_editors Grid-Enter pin's idiom).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return"));
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().date_picker_open,
                "the hand-over keeps the picker open"
            );
            assert!(
                window.get_task_model().date_field_focus,
                "the hand-over flagged the field"
            );
        }
        harness.assert_commands(&[]);
        // The genuine settle: the field's Shift+Tab falls through to
        // the native traversal, and the field's focus-loss funnel
        // settles the editor — no stale latch may swallow it.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Shift+Tab").expect("Shift+Tab"));
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(!window.get_task_model().due_open, "the editor settled");
            assert!(
                !window.get_task_model().date_picker_open,
                "the picker closed with the settled editor"
            );
        }
        // The seeded buffer, no cursor move: the bare-date DayEnd mint
        // applies (#1764), the same instant the grid-exit pin derives
        // for the same strokes without the arrow.
        let settled = vec![taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 1, 31))),
                ..taskboard_domain::TaskChanges::default()
            },
        }];
        harness.assert_commands(settled.as_slice());
    });
}

/// #1854 shape 1 (the surviving grid-arrow arm): the grid's arrow
/// keys move no focus — the grid already holds it — so a latch armed
/// for them at the stroke's entry survives every grid-phase exit that
/// runs through neither consuming funnel, and the next genuine settle
/// (the click's field focus loss funnelling into `settle_date_editor`;
/// the typed stand-in invokes the funnel directly — the suite's
/// `us2_s1` idiom, the funnel needs no focus precondition) is
/// swallowed once. With the keyboard path arming nothing (#1854), the
/// same funnel call settles: the arrow's live-synced buffer commits
/// through the one funnel.
#[test]
fn us1_grid_arrows_leave_no_stale_latch_for_the_next_settle() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // Into the grid phase; the arrow steps the selection and the
        // buffer follows the picker's live sync onto the moved date.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Left").expect("Left"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().due_text.as_str(),
            "2030-01-30",
            "the arrow's live sync moved the buffer onto the stepped date"
        );
        // The genuine settle the issue names: the field's focus loss
        // funnels into `settle_date_editor` (no drop intervenes).
        harness.handle.window().invoke_date_editor_focus_lost();
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(!window.get_task_model().due_open, "the editor settled");
            assert!(
                !window.get_task_model().date_picker_open,
                "the picker closed with the settled editor"
            );
        }
        // The arrow's live-synced bare date commits through the funnel
        // — the same instant the composed pin derives for the same
        // strokes (the seeded buffer stays date-only, so the bare-date
        // DayEnd mint applies, #1764).
        let settled = vec![taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 1, 30))),
                ..taskboard_domain::TaskChanges::default()
            },
        }];
        harness.assert_commands(settled.as_slice());
    });
}

/// The r4 D24 click-grab guard's surviving home (#1854): the picker
/// panel's own click codes land on the `task-date-picker-key` seam,
/// whose grab arms the one-shot settle-steal latch exactly as before
/// (the same guard, the same instant in the click sequence) — the
/// panel interaction's focus move must not settle the armed editor
/// around the click. The seam-armed latch consumes the following
/// funnel call once: the editor and its picker stay open and nothing
/// dispatches.
#[test]
fn us1_the_picker_key_click_seam_still_guards_the_settle_funnel() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // The picker panel's own click code (month-prev; the seam
        // path — the keyboard route lands on the same function).
        harness.handle.window().invoke_task_date_picker_key(4);
        harness.driver.advance_time(0);
        // The click grab's focus move fires the field's focus-loss
        // funnel: the seam-armed latch consumes the skip once.
        harness.handle.window().invoke_date_editor_focus_lost();
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().due_open,
                "the click grab's skip never settles the flow"
            );
            assert!(
                window.get_task_model().date_picker_open,
                "the picker stays open through the skip"
            );
        }
        harness.assert_commands(&[]);
    });
}

/// #2045 (the D-3.4 toggle arm's stale shape, the reopen click): the
/// close click's grab consumed the close arm — the designed path — and
/// the REOPEN click lands on the already-focused button: its grab
/// moves no focus, so no funnel runs and an arm set there strands.
/// The stranded one-shot latch swallowed the NEXT genuine settle once
/// (the editor stayed open, nothing dispatched). With the arm gated on
/// the field's click-time focus (#2045: the funnel's only click-path
/// entry is the field's own focus loss, so an arm whose grab fires no
/// funnel is a pure stale-maker), the reopen click arms nothing and
/// the typed buffer commits on the FIRST settle.
#[test]
fn us1_the_toggle_reopen_click_leaves_no_stale_latch_for_the_next_settle() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // The close click: a REAL pointer click — the button's grab
        // takes the field's focus, and the grab's deferred funnel
        // consumes the close arm (the designed D-3.4 path — the
        // editor survives).
        click_field_centre(&mut *harness, "Calendar");
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().date_picker_open,
                "the close click closed the picker"
            );
            assert!(
                window.get_task_model().due_open,
                "the editor survived the close click's grab"
            );
        }
        harness.assert_commands(&[]);
        // The reopen click: the button already holds focus — the grab
        // moves no focus and fires no funnel; an ungated arm would
        // strand here.
        click_field_centre(&mut *harness, "Calendar");
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().date_picker_open,
                "the toggle reopened the picker"
            );
            assert!(window.get_task_model().due_open, "the editor stays armed");
        }
        harness.assert_commands(&[]);
        // The genuine settle: a typed parseable buffer funnelled off
        // the field's focus loss. A stranded latch would swallow it
        // once (the editor stays open, nothing dispatches).
        harness.clear_seeded();
        harness.type_text("2030-03-01");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_date_editor_focus_lost();
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().due_open,
                "the first settle attempt settles the editor"
            );
            assert!(
                !window.get_task_model().date_picker_open,
                "the picker closed with the settled editor"
            );
        }
        let settled = vec![taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 3, 1))),
                ..taskboard_domain::TaskChanges::default()
            },
        }];
        harness.assert_commands(settled.as_slice());
    });
}

/// #2045's over-suppression guard (the D-3.4 guard's real-click pin):
/// the toggle's close click arms the latch exactly when the field held
/// focus at the click — the grab's deferred funnel consumes the skip
/// and the editor survives its own grab (the picker closes, the flow
/// stays). If the facts mirror's init publish ever fails to see the
/// mount autofocus, the gate would suppress this designed arm and this
/// pin REDs. The next funnel entry (the one-shot arm is spent)
/// settles: the seeded buffer commits through the one funnel.
#[test]
fn us1_the_toggle_close_click_still_guards_the_settle_funnel() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // The close click: a REAL pointer click — the button's grab
        // takes the field's focus, so the arm must fire (the gate
        // reads the pre-grab mirror).
        click_field_centre(&mut *harness, "Calendar");
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().date_picker_open,
                "the close click closed the picker"
            );
            assert!(
                window.get_task_model().due_open,
                "the editor survived its own grab — the close arm was not suppressed"
            );
        }
        harness.assert_commands(&[]);
        // The NEXT funnel entry (the one-shot arm is spent) settles:
        // the seeded buffer commits through the one funnel.
        harness.handle.window().invoke_date_editor_focus_lost();
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(!window.get_task_model().due_open, "the editor settled");
            assert!(
                !window.get_task_model().date_picker_open,
                "the picker closed with the settled editor"
            );
        }
        let settled = vec![taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 1, 31))),
                ..taskboard_domain::TaskChanges::default()
            },
        }];
        harness.assert_commands(settled.as_slice());
    });
}

/// #2045 (the round-5 F8 chevron arm's stale shape): after the ruled
/// Tab walk the grid holds focus — the quick-times chevron's open
/// click grabs focus from the grid, so no funnel runs (the funnel's
/// only click-path entry is the date field's own focus loss) and an
/// arm set there strands. The stranded latch swallowed the NEXT
/// genuine settle once. With the arm gated on the field's click-time
/// focus (#2045), the open click arms nothing and the seeded buffer
/// commits on the first settle (the grid-exit pin's mint).
#[test]
fn us1_the_quick_chevron_open_after_the_walk_leaves_no_stale_latch_for_the_next_settle() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // The ruled walk: the field hands focus to the grid (the
        // walk's own arm is consumed by the hand-over's funnel).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Tab").expect("Tab"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid(),
            "the grid holds focus"
        );
        // The chevron's open click: the grab moves grid→chevron; the
        // date field is unfocused, so no funnel runs — an ungated arm
        // would strand here.
        click_field_centre(&mut *harness, "Quick times");
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::TimeFieldFacts>()
                .get_open(),
            "the chevron opened the quick list"
        );
        harness.assert_commands(&[]);
        // The genuine settle: no stranded latch may swallow it.
        harness.handle.window().invoke_date_editor_focus_lost();
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().due_open,
                "the first settle attempt settles the editor"
            );
            assert!(
                !window.get_task_model().date_picker_open,
                "the picker closed with the settled editor"
            );
        }
        // The seeded buffer, untouched: the bare-date DayEnd mint
        // applies (#1764).
        let settled = vec![taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 1, 31))),
                ..taskboard_domain::TaskChanges::default()
            },
        }];
        harness.assert_commands(settled.as_slice());
    });
}

/// #2045's same-law extension (the r4 D24 picker-key click seam): a
/// month button's click from the grid grabs grid→button, so no funnel
/// runs, and an ungated arm at the seam strands — the identical stale
/// shape the toggle and the chevron carry. With the arm gated on the
/// field's click-time focus, the month click arms nothing and the
/// first settle commits through the one funnel (the month nav's
/// picker-source live sync has moved the buffer onto the stepped
/// month — the committed instant is the moved selection's).
#[test]
fn us1_the_month_click_from_the_grid_leaves_no_stale_latch_for_the_next_settle() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        // The ruled walk: the field hands focus to the grid (the
        // walk's own arm is consumed by the hand-over's funnel).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Tab").expect("Tab"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid(),
            "the grid holds focus"
        );
        // The month click through the picker's own button: the grab
        // moves grid→button and the seam arms — ungated, a pure
        // stale-maker (no funnel can run).
        click_field_centre(&mut *harness, "Previous month");
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().date_picker_open,
                "the month nav keeps the picker open"
            );
            assert!(window.get_task_model().due_open, "the editor stays armed");
        }
        harness.assert_commands(&[]);
        // The genuine settle: no stranded latch may swallow it.
        harness.handle.window().invoke_date_editor_focus_lost();
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().due_open,
                "the first settle attempt settles the editor"
            );
            assert!(
                !window.get_task_model().date_picker_open,
                "the picker closed with the settled editor"
            );
        }
        // The month nav's live sync moved the selection with the view
        // (`PrevMonth` = `move_months(-1)`, then the picker-source
        // buffer re-render — the day follows the month: the seeded
        // 2030-01-31 selection steps onto 2029-12-31). The settle
        // commits the moved buffer: the bare-date DayEnd mint applies
        // (#1764) — the same live-sync idiom the grid-arrows pin
        // asserts.
        let settled = vec![taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2029, 12, 31))),
                ..taskboard_domain::TaskChanges::default()
            },
        }];
        harness.assert_commands(settled.as_slice());
    });
}

/// `us4_s2`, chunk B3b (the operator's ruling Q28(a): NO exceptions —
/// every independent overlay opener closes any armed VM modal): the
/// REMAINING Global-bound openers — the command palette, the export
/// dialog, and the flow chords (quick capture, the focus overlay, the
/// review walk) — all resolve over the mask-less setter and pause
/// editor, and each closes the armed popover BEFORE its own surface
/// mounts (`ExclusiveByAdapter` — no stack). Each leg re-arms the
/// victim, fires the opener, asserts the victim closed with the
/// opener's surface up, then dismisses the opener's surface so the
/// next leg starts clean.
#[test]
#[allow(clippy::too_many_lines)]
fn us4_s2_the_remaining_global_openers_close_the_armed_vm_modal() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    // The focus overlay mounts only over enabled focus settings (the
    // batch3b fixture's gate — `models.rs` mirrors the flow live only
    // when the timing exists), so the fixture carries them.
    let timing = taskboard_domain::focus::FocusTiming::try_new(
        chrono::TimeDelta::minutes(25),
        chrono::TimeDelta::minutes(5),
        chrono::TimeDelta::minutes(15),
        4,
    )
    .expect("positive timings");
    state.settings = taskboard_domain::SettingsSnapshot {
        focus_enabled: true,
        focus: Some(timing),
        ..taskboard_domain::SettingsSnapshot::default()
    };
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let escape = taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses");

        // The palette chord over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.handle.dispatch_action(ActionId::PaletteSearch);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_palette_open(),
            "the palette chord resolves over the mask-less setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the OpenPalette arm closes the armed setter before the \
             palette mounts (ExclusiveByAdapter — no stack)"
        );
        harness.stroke(escape);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_palette_open());

        // The export dialog over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.handle.dispatch_action(ActionId::ExportDialogOpen);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_export_dialog_mounted(),
            "the export dialog mounts"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the ExportDialogOpen arm closes the armed setter before \
             the dialog mounts (ExclusiveByAdapter — no stack)"
        );
        harness.handle.dispatch_action(ActionId::ExportDialogClose);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_export_dialog_mounted());

        // The quick-capture chord over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_capture_open(),
            "the capture chord resolves over the mask-less setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the BeginCapture arm closes the armed setter before the \
             capture overlay mounts (ExclusiveByAdapter — no stack)"
        );
        harness.stroke(escape);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_capture_open());

        // The focus-overlay toggle over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_focus_overlay_open(),
            "the focus toggle resolves over the mask-less setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the ToggleFocusMode open arm closes the armed setter \
             before the overlay mounts (ExclusiveByAdapter — no stack)"
        );
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_focus_overlay_open());

        // The review-walk chord over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.handle.dispatch_action(ActionId::ReviewOpen);
        harness.driver.advance_time(0);
        assert!(
            walk_open(harness),
            "the review chord resolves over the mask-less setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the OpenReviewWalk arm closes the armed setter before the \
             walk mounts (ExclusiveByAdapter — no stack)"
        );
        harness.stroke(escape);
        harness.driver.advance_time(0);
        assert!(!walk_open(harness));

        // The same five openers over the armed PAUSE EDITOR (the
        // setter's mask-less shape — the pair table's combined row).
        for opener in ["palette", "export", "capture", "focus", "review"] {
            harness.handle.window().invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            assert!(harness.handle.window().get_habits_pause_open());
            match opener {
                "palette" => {
                    harness.handle.dispatch_action(ActionId::PaletteSearch);
                    harness.driver.advance_time(0);
                    assert!(
                        harness.handle.window().get_palette_open()
                            && !harness.handle.window().get_habits_pause_open(),
                        "the palette opener closes the armed pause editor"
                    );
                    harness.stroke(escape);
                    harness.driver.advance_time(0);
                    assert!(!harness.handle.window().get_palette_open());
                }
                "export" => {
                    harness.handle.dispatch_action(ActionId::ExportDialogOpen);
                    harness.driver.advance_time(0);
                    assert!(
                        harness.handle.window().get_export_dialog_mounted()
                            && !harness.handle.window().get_habits_pause_open(),
                        "the export opener closes the armed pause editor"
                    );
                    harness.handle.dispatch_action(ActionId::ExportDialogClose);
                    harness.driver.advance_time(0);
                    assert!(!harness.handle.window().get_export_dialog_mounted());
                }
                "capture" => {
                    harness.handle.dispatch_action(ActionId::CaptureQuick);
                    harness.driver.advance_time(0);
                    assert!(
                        harness.handle.window().get_capture_open()
                            && !harness.handle.window().get_habits_pause_open(),
                        "the capture opener closes the armed pause editor"
                    );
                    harness.stroke(escape);
                    harness.driver.advance_time(0);
                    assert!(!harness.handle.window().get_capture_open());
                }
                "focus" => {
                    harness.handle.dispatch_action(ActionId::FocusModeToggle);
                    harness.driver.advance_time(0);
                    assert!(
                        harness.handle.window().get_focus_overlay_open()
                            && !harness.handle.window().get_habits_pause_open(),
                        "the focus opener closes the armed pause editor"
                    );
                    harness.handle.dispatch_action(ActionId::FocusModeToggle);
                    harness.driver.advance_time(0);
                    assert!(!harness.handle.window().get_focus_overlay_open());
                }
                _ => {
                    harness.handle.dispatch_action(ActionId::ReviewOpen);
                    harness.driver.advance_time(0);
                    assert!(
                        walk_open(harness) && !harness.handle.window().get_habits_pause_open(),
                        "the review-walk opener closes the armed pause editor"
                    );
                    harness.stroke(escape);
                    harness.driver.advance_time(0);
                    assert!(!walk_open(harness));
                }
            }
        }
        assert!(!harness.handle.window().get_habits_pause_open());
    });
}

/// Arms the enabled-focus settings onto a journey state (the
/// `us4_s2` fixture staging, parameterized for the #2114 focus-note
/// leg — the duplication gate's helper): the focus overlay mounts
/// live only over enabled focus settings (the batch3b fixture's gate
/// — `models.rs` mirrors the flow live only when the timing exists).
fn with_enabled_focus(
    mut state: taskboard_domain::AppState,
    timing: taskboard_domain::focus::FocusTiming,
) -> taskboard_domain::AppState {
    state.settings = taskboard_domain::SettingsSnapshot {
        focus_enabled: true,
        focus: Some(timing),
        ..taskboard_domain::SettingsSnapshot::default()
    };
    state
}

/// (#2114, site 2): the focus note's rapid-fire commit repaints the
/// field empty — the accept seam clears the shared buffer and KEEPS
/// the overlay open, and the painted note must follow the clear (the
/// duplicate-capture hazard: the next keystroke re-captures the first
/// note verbatim). The typing is the real pointer path (the painted
/// buffer is the user's), but the commit is driven through the
/// window's accept seam: the focus-mode grammar owns Return
/// (`MenuInvoke` — the switcher's start stroke, `keymap/presets.rs`),
/// so a Return never reaches the note field's `accepted` while the
/// overlay holds — the same journey idiom as the capture commits'
/// `invoke_capture_accepted` (the model half of the funnel is the
/// seam's own).
#[test]
fn the_focus_note_commit_repaints_the_field_empty() {
    let (_fx, state) = fixture::journey_state();
    let timing = taskboard_domain::focus::FocusTiming::try_new(
        chrono::TimeDelta::minutes(25),
        chrono::TimeDelta::minutes(5),
        chrono::TimeDelta::minutes(15),
        4,
    )
    .expect("positive timings");
    let state = with_enabled_focus(state, timing);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_focus_overlay_open());

        let field = harness
            .driver
            .find_by_label("Note")
            .filter(support::driver::Element::is_text_input)
            .expect("the focus note field is addressable");
        assert_eq!(
            field.value().as_deref(),
            Some(""),
            "a fresh note paints empty"
        );

        let (x, y) = support::driver::centre(&field);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        harness.type_text("buy milk");
        harness.driver.advance_time(0);
        assert_eq!(
            field.value().as_deref(),
            Some("buy milk"),
            "the typed draft paints"
        );

        harness.handle.window().invoke_focus_note_accepted();
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [taskboard_domain::StateCommand::CaptureTask { title, board: None }] => {
                assert_eq!(title.as_str(), "buy milk");
            }
            other => panic!("the note commit routed one inbox capture, got {other:?}"),
        }
        assert!(
            harness.handle.window().get_focus_overlay_open(),
            "the commit keeps the overlay open"
        );

        // THE FACE: the seam cleared the buffer; the field must follow.
        assert_eq!(
            field.value().as_deref(),
            Some(""),
            "the note commit repaints the field empty"
        );

        harness.type_text("x");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_focus_note_accepted();
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [taskboard_domain::StateCommand::CaptureTask { title, board: None }] => {
                assert_eq!(
                    title.as_str(),
                    "x",
                    "the second commit captures only the new note"
                );
            }
            other => panic!("the second commit routed one capture, got {other:?}"),
        }
    });
}

/// The `us4_s4` legs' flyout arming: the target-free `BoardSelect`
/// dispatch (`router.rs`'s `OpenBoardBarFlyout` route — the `press`
/// binding is Board-scoped) arms the request-driven switcher flyout
/// over the facts; the three facts asserted here are the
/// `dropdown-host` mount gate's whole truth (`app-window.slint`).
fn arm_switcher_flyout(harness: &mut Harness) {
    harness.handle.dispatch_action(ActionId::BoardSelect);
    harness.driver.advance_time(0);
    let window = harness.handle.window();
    assert!(
        window
            .global::<taskboard_ui_slint::DropdownFacts>()
            .get_open()
            && window
                .global::<taskboard_ui_slint::BoardBarFacts>()
                .get_switcher_request()
            && window
                .global::<taskboard_ui_slint::BoardBarFacts>()
                .get_open(),
        "the target-free BoardSelect route arms the switcher flyout"
    );
}

/// The `us4_s4` oracle: the three facts the window-level
/// `dropdown-host` mount gate reads (`DropdownFacts.open`, the
/// switcher request, the bar's open fact) all read false once the
/// takeover host is up — the complete painted-and-hit-tested truth,
/// and the decline arms' complete keyboard truth.
fn assert_flyout_closed_by_takeover(harness: &Harness, what: &str) {
    let window = harness.handle.window();
    assert!(
        !window
            .global::<taskboard_ui_slint::DropdownFacts>()
            .get_open(),
        "{what}: the dropdown fact closes before the host mounts"
    );
    assert!(
        !window
            .global::<taskboard_ui_slint::BoardBarFacts>()
            .get_switcher_request(),
        "{what}: the switcher request closes before the host mounts"
    );
    assert!(
        !window
            .global::<taskboard_ui_slint::BoardBarFacts>()
            .get_open(),
        "{what}: the board-bar fact closes before the host mounts"
    );
}

/// The `us4_s4` leg teardown: Escape strokes until the mounted host's
/// bit reads false (the stale tree's first stroke lands on the armed
/// flyout's ladder — the defect's key-stealing face — the next on the
/// host). Bounded: the takeover closes the flyout first, so a settled
/// tree needs one stroke.
fn escape_until_closed(
    harness: &mut Harness,
    escape: taskboard_ui_slint::keymap::Stroke,
    open: impl Fn(&Harness) -> bool,
    what: &str,
) {
    for _ in 0..4 {
        if !open(harness) {
            return;
        }
        harness.stroke(escape);
        harness.driver.advance_time(0);
    }
    assert!(!open(harness), "{what}: Escape closes the mounted host");
}

/// `us4_s4` (the UX plan's US-4 takeover law extended to the
/// view-level dropdown flyout, #1911): the flyout armed by the
/// target-free `BoardSelect` route is a window-level host mounted
/// AFTER every `ModalDialogHost` (the #813 z-order law), gated on
/// nothing but its facts — so a modal opener that leaves the facts
/// armed leaves the flyout painted, hit-tested, and key-eating above
/// the newly mounted modal. Every Global-chord modal opener closes
/// the whole family through the settle's `keep: None` half BEFORE its
/// host mounts: once the modal's mount bit reads true,
/// `DropdownFacts.open`, `BoardBarFacts.switcher_request`, and
/// `BoardBarFacts.open` all read false, and the open dispatched no
/// command. `BeginCapture` runs LAST: its post-close keyboard state is
/// out of this journey's scope.
#[test]
#[allow(clippy::too_many_lines)]
fn us4_s4_modal_takeover_closes_view_level_dropdown_flyout() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    // The focus overlay mounts only over enabled focus settings (the
    // batch3b fixture's gate — `models.rs` mirrors the flow live only
    // when the timing exists), so the fixture carries them.
    let timing = taskboard_domain::focus::FocusTiming::try_new(
        chrono::TimeDelta::minutes(25),
        chrono::TimeDelta::minutes(5),
        chrono::TimeDelta::minutes(15),
        4,
    )
    .expect("positive timings");
    state.settings = taskboard_domain::SettingsSnapshot {
        focus_enabled: true,
        focus: Some(timing),
        ..taskboard_domain::SettingsSnapshot::default()
    };
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let escape = taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses");

        // The menu chord over the armed flyout (OpenMenu).
        arm_switcher_flyout(harness);
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(menu_open(harness), "the menu mounts over the flyout");
        assert_flyout_closed_by_takeover(harness, "the OpenMenu takeover");
        harness.assert_commands(&[]);
        escape_until_closed(harness, escape, menu_open, "the menu");

        // The undo-picker chord over a re-armed flyout
        // (UndoBranchesOpen).
        arm_switcher_flyout(harness);
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+e").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            undo_picker_open(harness),
            "the undo picker mounts over the flyout"
        );
        assert_flyout_closed_by_takeover(harness, "the UndoBranchesOpen takeover");
        harness.assert_commands(&[]);
        escape_until_closed(harness, escape, undo_picker_open, "the undo picker");

        // The palette over a re-armed flyout (OpenPalette).
        arm_switcher_flyout(harness);
        harness.handle.dispatch_action(ActionId::PaletteSearch);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_palette_open(),
            "the palette mounts over the flyout"
        );
        assert_flyout_closed_by_takeover(harness, "the OpenPalette takeover");
        harness.assert_commands(&[]);
        escape_until_closed(
            harness,
            escape,
            |h| h.handle.window().get_palette_open(),
            "the palette",
        );

        // The export dialog over a re-armed flyout (ExportDialogOpen).
        arm_switcher_flyout(harness);
        harness.handle.dispatch_action(ActionId::ExportDialogOpen);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_export_dialog_mounted(),
            "the export dialog mounts over the flyout"
        );
        assert_flyout_closed_by_takeover(harness, "the ExportDialogOpen takeover");
        harness.assert_commands(&[]);
        escape_until_closed(
            harness,
            escape,
            |h| h.handle.window().get_export_dialog_mounted(),
            "the export dialog",
        );

        // The focus overlay over a re-armed flyout (ToggleFocusMode's
        // open leg — the seeded focus settings do the work).
        arm_switcher_flyout(harness);
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_focus_overlay_open(),
            "the focus overlay mounts over the flyout"
        );
        assert_flyout_closed_by_takeover(harness, "the ToggleFocusMode takeover");
        harness.assert_commands(&[]);
        escape_until_closed(
            harness,
            escape,
            |h| h.handle.window().get_focus_overlay_open(),
            "the focus overlay",
        );

        // The review walk over a re-armed flyout (OpenReviewWalk).
        arm_switcher_flyout(harness);
        harness.handle.dispatch_action(ActionId::ReviewOpen);
        harness.driver.advance_time(0);
        assert!(walk_open(harness), "the review walk mounts over the flyout");
        assert_flyout_closed_by_takeover(harness, "the OpenReviewWalk takeover");
        harness.assert_commands(&[]);
        escape_until_closed(harness, escape, walk_open, "the review walk");

        // The quick-capture chord over a re-armed flyout
        // (BeginCapture) — LAST: its post-close keyboard state is out
        // of this journey's scope.
        arm_switcher_flyout(harness);
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_capture_open(),
            "the capture overlay mounts over the flyout"
        );
        assert_flyout_closed_by_takeover(harness, "the BeginCapture takeover");
        harness.assert_commands(&[]);
        escape_until_closed(
            harness,
            escape,
            |h| h.handle.window().get_capture_open(),
            "the capture overlay",
        );
    });
}

// -- US-4/S5: the view-bound row-menu chord's takeover (#1916) --------

/// The `us4_s5` legs' shared chord application: one raw stroke plus
/// the settle pass. Each leg's takeover oracle stays its own — this
/// helper only repeats the mechanics, never an assertion.
fn us4_s5_stroke_row_menu_chord(harness: &mut Harness) {
    harness.stroke(
        taskboard_ui_slint::keymap::stroke::parse("Shift+F10").expect("the row-menu chord parses"),
    );
    harness.driver.advance_time(0);
}

/// The `us4_s5` takeover legs' shared teardown: bare Escape reaches
/// the mounted menu's own `[Menu]` scope and closes it — the
/// taken-over popover is already closed by the settle (the at-rest
/// posture every takeover leg leaves behind).
fn us4_s5_escape_closes_menu(harness: &mut Harness) {
    harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
    harness.driver.advance_time(0);
    assert!(
        !menu_open(harness),
        "bare Escape reaches the menu's own scope and closes it"
    );
}

/// `us4_s5` (the UX plan's US-4 takeover law extended to the
/// view-bound row-menu chord, #1916; the SETTER legs re-pinned to the
/// mask face by the 2026-12-21 #2111 option-B ruling): `Shift+F10` is
/// bound at `ContextId::Board` and `ContextId::Today`. Over the armed
/// timer-setter the chord is now INERT (the `TimerSetter` total mask
/// truncates the chain — nothing mounts, the panel keeps the
/// keyboard, Escape dismisses it first); over the habits-pause editor
/// and the switcher flyout the chord still resolves, and its route
/// (`open_row_menu_keyboard`) remains the one context-menu opener
/// that carries no settle: the armed popover stays painted under
/// the mounting `menu-host` (the co-open the stacking law forbids —
/// ONE INDEPENDENT OVERLAY AT A TIME, CLOSES-THE-OTHER everywhere,
/// Q28(a): NO exceptions). Every takeover leg asserts the menu
/// mounted AND the taken-over surface closed, and the open
/// dispatched no command. The typed refusal arm settles nothing
/// (nothing mounts — leg 7, a fresh subjectless walk) and the
/// pointer right-click routes are exclusive by the light-dismiss
/// grammar alone (the armed popover's underlay/strips absorb the
/// opener's first click — leg 6, GREEN on both sides of the fix).
#[test]
#[allow(clippy::too_many_lines)]
fn us4_s5_row_menu_chord_takeover_closes_armed_popovers() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // Leg 1 — the armed setter under the task-subject menu. The
        // walk seats BEFORE the arming: the setter's FocusScope
        // consumes the walk's arrow strokes while armed. The chord is
        // INERT under the mask (the #2111 option-B ruling): nothing
        // mounts, the panel keeps the keyboard, Escape dismisses it.
        harness.press(ActionId::NavFocusDown);
        harness.driver.advance_time(0);
        open_setter(harness);
        us4_s5_stroke_row_menu_chord(harness);
        assert!(
            !menu_open(harness),
            "the row-menu chord never resolves over the armed setter \
             (the TimerSetter total mask truncates the chain — the \
             #2111 option-B ruling)"
        );
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "the setter stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "bare Escape dismisses the armed setter (the doorway arm)"
        );

        // Leg 2 — the re-armed setter, the habit-subject posture: the
        // walk steps to the habit row (the `us7_s2` posture). The same
        // inertness shape — the habit menu page the old leg pinned
        // never mounts under the mask, so its bare-entries witness
        // retired with the takeover face it described.
        harness.press(ActionId::NavFocusDown);
        harness.driver.advance_time(0);
        open_setter(harness);
        us4_s5_stroke_row_menu_chord(harness);
        assert!(
            !menu_open(harness),
            "the row-menu chord never resolves over the re-armed \
             setter (the same total-mask truncation)"
        );
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "the setter stays armed (the chord did not close it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "bare Escape dismisses the re-armed setter (the doorway arm)"
        );

        // Leg 3 — the armed pause editor arms the `HabitPause` total
        // mask (the #2150 option-1 ruling): BOTH halves of the chord
        // face re-pin INERT — the insert-phase declination already
        // read inert, and the after-Tab resolution is masked now too
        // (the walk arm contains the Tab; the row-menu chord never
        // resolves). The editor keeps the keyboard and bare Escape
        // dismisses it (the doorway arm).
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_pause_open(),
            "the pause editor armed"
        );
        us4_s5_stroke_row_menu_chord(harness);
        assert!(
            !menu_open(harness) && harness.handle.window().get_habits_pause_open(),
            "the insert-phase gate declines the view-bound chord (the \
             D20 pull holds the insert chain)"
        );
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        us4_s5_stroke_row_menu_chord(harness);
        assert!(
            !menu_open(harness),
            "the chord never resolves after the walk either (the \
             HabitPause total mask truncates the chain — the #2150 \
             option-1 ruling)"
        );
        assert!(
            harness.handle.window().get_habits_pause_open(),
            "the editor stays armed (neither stroke closed it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "bare Escape dismisses the armed pause editor (the \
             doorway arm)"
        );
        assert!(!menu_open(harness));

        // Leg 4 — the view flip is masked too (the #2111 option-B
        // ruling): the flip half re-pins with the RAW Standard flip
        // stroke — `press` would panic at the masked hint lookup (the
        // binding is gone from the truncated chain) — and the stroke
        // leaves the view unchanged; the row-menu chord stays inert
        // over the armed panel.
        harness.press(ActionId::NavFocusDown);
        harness.driver.advance_time(0);
        open_setter(harness);
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+PageDown")
                .expect("the flip stroke parses"),
        );
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the raw flip stroke leaves the view unchanged (the view \
             flip is masked too)"
        );
        us4_s5_stroke_row_menu_chord(harness);
        assert!(
            !menu_open(harness),
            "the row-menu chord never resolves over the armed setter \
             on the unchanged view (the same total-mask truncation)"
        );
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "the setter stays armed (neither stroke closed it)"
        );
        harness.assert_commands(&[]);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "bare Escape dismisses the armed setter (the doorway arm)"
        );

        // Leg 5 — the route's own #1911 face: the chord resolves over
        // the armed switcher flyout too, and the settle's `keep: None`
        // dropdown half must close the pair the route used to leave
        // half-stale behind the inline class-fact clear. (The seat is
        // the NEXT cycle step since the #2111 option-B re-pin: leg 4's
        // masked flip no longer leaves Board, so the leg steps
        // Today→Board itself — Shift+F10 is Board-bound, the route's
        // own context.)
        harness.press(ActionId::NavNextView);
        harness.driver.advance_time(0);
        arm_switcher_flyout(harness);
        us4_s5_stroke_row_menu_chord(harness);
        assert!(
            menu_open(harness),
            "the row-menu chord resolves over the armed flyout (the \
             walk survives the view round trip)"
        );
        assert_flyout_closed_by_takeover(harness, "the row-menu chord's takeover");
        us4_s5_escape_closes_menu(harness);
        // Back to Today for leg 6 (the setter's header button is
        // Today-only; leg 4's masked flip no longer performs the round
        // trip this leg used to inherit).
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);

        // Leg 6 — the pointer grammar pin (GREEN on both sides): the
        // armed popover's underlay/strips absorb the opener's first
        // click, so the pointer routes can never co-open and need no
        // settle. The row point is recorded BEFORE the arming (never
        // element-query under a mounted overlay, #1023; the pause
        // editor's push-down moves the rows).
        let row_point = point_of(harness, "task-1");
        open_setter(harness);
        harness.driver.right_click_at(row_point.0, row_point.1);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open() && !menu_open(harness),
            "the setter's underlay absorbs the right click (no menu in \
             that stroke — the pointer routes' exclusivity)"
        );
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_pause_open(),
            "the pause editor armed for the pointer twin"
        );
        harness.driver.right_click_at(row_point.0, row_point.1);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_pause_open() && !menu_open(harness),
            "the pause editor's light-dismiss strip absorbs the right \
             click (no menu in that stroke)"
        );
    });

    // Leg 7 — the refusal stays inert (GREEN on both sides, a fresh
    // subjectless walk): the typed refusal closes NOTHING — no settle
    // runs past the refusal resolutions (nothing mounts, so nothing
    // is taken over); under the #2111 option-B mask the chord is
    // doubly inert — the truncated chain resolves nothing at all.
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        open_setter(harness);
        us4_s5_stroke_row_menu_chord(harness);
        assert!(
            !menu_open(harness) && harness.handle.window().get_timer_setter_open(),
            "the subjectless typed refusal closes nothing (the armed \
             setter survives the refused chord)"
        );
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the setter's own Escape still closes it after the refusal"
        );
    });
}

// -- US-5: menu fly-out C-4(a) root dead space (M3b B2e, pair P5) -----

fn menu_active_group(harness: &Harness) -> i32 {
    crate::journeys_support::keyboard(harness).get_menu_active_group()
}

/// Top-right padding of `quick-bar-row` inside `menu-host`'s root panel:
/// strictly inside `AnchoredOverlayHost::deadspace` and strictly above
/// every quick-bar `IconButton` (8 px top padding) and `flick` (`MenuRow`).
fn root_deadspace_point(harness: &Harness) -> (f32, f32) {
    let kb = crate::journeys_support::keyboard(harness);
    assert!(
        kb.get_menu_quick_bar().row_count() > 0,
        "typed precondition: quick-bar-row mounts so root dead space is exposed"
    );
    let panel = crate::journeys_support::facts(harness);
    let (panel_x, panel_y, width, height) = (
        panel.get_x(),
        panel.get_y(),
        panel.get_width(),
        panel.get_height(),
    );
    assert!(
        width > 0.0 && height > 0.0,
        "root menu panel facts are realized"
    );
    (panel_x + width - 4.0, panel_y + 4.0)
}

/// Asserts that a non-compact fly-out is disjoint of the root panel
/// with zero overlap, on EITHER side (`#1917`'s resolution: the fly-out
/// prefers the panel's left and flips to its right only when the left
/// candidate falls under the window margin; the side itself is pinned
/// side-specifically — `us5_s3` pins the right flip near the left
/// edge, `us5_s4` pins the hamburger's left placement).
fn assert_disjoint_flyout(harness: &Harness) {
    let f = crate::journeys_support::facts(harness);
    assert!(
        f.get_flyout_width() > 0.0,
        "non-compact fly-out panel facts are realized"
    );
    assert!(
        f.get_flyout_x() >= f.get_x() + f.get_width()
            || f.get_flyout_x() + f.get_flyout_width() <= f.get_x(),
        "fly-out is disjoint of the root panel with zero overlap (either side)"
    );
}

/// Runs a US-5 journey on the enriched golden fixture with `task0` due
/// at `fixture::PINNED_NOW` and the UI render clock frozen to the same
/// instant (zero wall-clock reads; the same card appears on both Board
/// segment 1 and Today view deterministically).
fn run_us5_journey(job: impl FnOnce(&mut Harness) + Send + 'static) {
    let (fixture, mut state) = fixture::golden_state_enriched_at(fixture::PINNED_NOW);
    if let Some(task) = state.tasks.get_mut(&fixture.task0) {
        task.duedate = Some(fixture::PINNED_NOW);
    }
    let settings = taskboard_ui_slint::UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..taskboard_ui_slint::UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.driver.advance_time(0);
        job(harness);
    });
}

fn open_board_card_context_menu(harness: &mut Harness, x: f32, y: f32) {
    harness.handle.dispatch_action(ActionId::NavFocusBoard);
    harness.driver.advance_time(0);
    harness
        .handle
        .window()
        .invoke_board_bar_segment_activated(1);
    harness.driver.advance_time(0);
    harness
        .handle
        .window()
        .invoke_board_task_context_requested(0, 0, x, y);
    harness.driver.advance_time(0);
    assert!(menu_open(harness), "board card context menu opens");
    assert_eq!(menu_active_group(harness), -1, "opens at root level");
}

fn click_root_deadspace_and_expect(
    harness: &mut Harness,
    expected_group: i32,
    expected_selected: Option<i32>,
    context: &str,
) {
    let (dx, dy) = root_deadspace_point(harness);
    harness.driver.click_at(dx, dy);
    harness.driver.advance_time(0);
    assert!(
        menu_open(harness),
        "{context}: root menu stays open after root dead-space click"
    );
    assert_eq!(
        menu_active_group(harness),
        expected_group,
        "{context}: menu-active-group matches expected C-4(a) state"
    );
    if let Some(row) = expected_selected {
        assert_eq!(
            crate::journeys_support::keyboard(harness).get_menu_selected_index(),
            row,
            "{context}: root cursor restores on the parent row after level-back"
        );
    }
    harness.assert_commands(&[]);
}

fn dismiss_menu_outside(harness: &mut Harness, context: &str) {
    harness.driver.click_at(10.0, 450.0);
    harness.driver.advance_time(0);
    assert!(
        !menu_open(harness),
        "{context}: outside click off both panels dismisses the whole menu"
    );
}

fn verify_us5_hamburger_coexistence(harness: &mut Harness) {
    harness.handle.dispatch_action(ActionId::AppMenu);
    harness.driver.advance_time(0);
    assert!(menu_open(harness), "hamburger menu opens");
    harness.driver.click_by_label("View & navigation");
    harness.driver.advance_time(0);
    let view_group = menu_active_group(harness);
    assert!(
        view_group >= 0,
        "hamburger MenuGroup projects into menu-active-group"
    );
    assert!(
        crate::journeys_support::facts(harness).get_flyout_width() > 0.0,
        "hamburger fly-out mounts"
    );
    harness.driver.click_by_label("Help");
    harness.driver.advance_time(0);
    assert!(
        menu_active_group(harness) >= 0 && menu_active_group(harness) != view_group,
        "barless full-bleed root rows hit above deadspace and switch submenu"
    );
    dismiss_menu_outside(harness, "hamburger two-tier menu");
}

/// `us5_s1` (US-5/S1, M3b B2e, C-4(a) law): while a non-compact submenu
/// fly-out is open, clicking root-panel dead space closes ONLY the
/// fly-out (level-back), keeping the root menu open with the cursor
/// restored on the parent row and zero commands; root rows and fly-out
/// leaves still hit-test above `deadspace`, and outside clicks still
/// dismiss the whole menu.
#[test]
fn us5_s1_menu_root_deadspace_level_back() {
    run_us5_journey(|harness| {
        // 1. Board card context menu + Labels fly-out.
        open_board_card_context_menu(harness, 650.0, 200.0);
        harness.driver.click_by_label("Labels");
        harness.driver.advance_time(0);
        let labels_group = menu_active_group(harness);
        assert!(labels_group >= 0, "Labels fly-out opens");
        assert_disjoint_flyout(harness);
        click_root_deadspace_and_expect(harness, -1, Some(labels_group), "Board Labels");

        // 2. Root-row hit-test order + fly-out leaf + second submenu.
        harness.driver.click_by_label("Reminders");
        harness.driver.advance_time(0);
        let reminders_group = menu_active_group(harness);
        assert!(
            reminders_group >= 0 && reminders_group != labels_group,
            "Reminders fly-out opens on a distinct group index"
        );
        harness.driver.click_by_label("Labels");
        harness.driver.advance_time(0);
        assert_eq!(
            menu_active_group(harness),
            labels_group,
            "enabled root row hits above deadspace and switches submenu"
        );
        let f = crate::journeys_support::facts(harness);
        harness.driver.click_at(
            f.get_flyout_x() + f.get_flyout_width() / 2.0,
            f.get_flyout_y() + 18.0,
        );
        harness.driver.advance_time(0);
        let cmds = harness.engine.drain();
        assert!(
            cmds.iter().any(|c| matches!(
                c,
                taskboard_domain::StateCommand::AssignLabel { .. }
                    | taskboard_domain::StateCommand::UnassignLabel { .. }
            )),
            "fly-out leaf row still hits above menu-host and dispatches label toggle"
        );
        assert!(
            menu_open(harness) && menu_active_group(harness) == labels_group,
            "Labels toggle keeps menu and fly-out open"
        );
        click_root_deadspace_and_expect(
            harness,
            -1,
            Some(labels_group),
            "Board Labels after toggle",
        );
        dismiss_menu_outside(harness, "Board context menu");

        // 3. Today view card context menu leg (UX plan §2 Today cell).
        harness.handle.dispatch_action(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_today_row_context_requested(0, 0, 650.0, 200.0);
        harness.driver.advance_time(0);
        assert!(menu_open(harness), "Today card context menu opens");
        harness.driver.click_by_label("Reminders");
        harness.driver.advance_time(0);
        let today_reminders_group = menu_active_group(harness);
        assert!(today_reminders_group >= 0, "Today Reminders fly-out opens");
        assert_disjoint_flyout(harness);
        click_root_deadspace_and_expect(
            harness,
            -1,
            Some(today_reminders_group),
            "Today Reminders",
        );
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(!menu_open(harness), "Escape closes Today root menu");

        // 4. Hamburger menu (`MenuGroup`) coexistence leg.
        verify_us5_hamburger_coexistence(harness);
    });
}

/// `us5_s2` (US-5/S2, M3b B2e, C-4(a) law): root-panel dead space
/// absorbs silently both at root level (`menu-active-group == -1`,
/// never invoking `menu-level-back()` which would close the menu) and
/// in compact replace mode (`< 720 px`, where no separate fly-out
/// mounts and `"Back"` / Escape steps back).
#[test]
fn us5_s2_menu_root_deadspace_absorbs_at_root_level() {
    // 1. Non-compact root level (`menu-active-group == -1`).
    run_us5_journey(|harness| {
        open_board_card_context_menu(harness, 650.0, 200.0);
        click_root_deadspace_and_expect(harness, -1, None, "non-compact root level");

        // 2. Compact replace mode (`600x800` -> `Breakpoint::Compact`).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(!menu_open(harness));
        harness.driver.set_window_size(600, 800);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::Responsive>()
                .get_current_breakpoint(),
            taskboard_ui_slint::Breakpoint::Compact,
            "600x800 resolves to Breakpoint::Compact"
        );
        open_board_card_context_menu(harness, 400.0, 200.0);
        harness.driver.click_by_label("Labels");
        harness.driver.advance_time(0);
        let group = menu_active_group(harness);
        assert!(group >= 0, "compact replaced Labels submenu opens");

        click_root_deadspace_and_expect(harness, group, None, "compact replace mode");

        harness.driver.click_by_label("Back");
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness) && menu_active_group(harness) == -1,
            "explicit Back row still steps back in compact mode"
        );
        assert_eq!(
            crate::journeys_support::keyboard(harness).get_menu_selected_index(),
            group,
            "explicit Back row restores root cursor on parent row"
        );
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(!menu_open(harness));
    });
}

/// `us5_s3` (US-5/S3, `#1917`): a pointer-anchored card context menu
/// opened in the window's LEFT half flips the non-compact fly-out to
/// the root panel's RIGHT — the left candidate (`panel.x - space-1 -
/// flyout.width`) falls under the window margin and the right candidate
/// fits, so the fly-out must never clamp onto the left window margin
/// over the panel. The C-4(a) root dead-space route is re-pinned under
/// the flipped geometry (the dead-space point clears the flipped
/// fly-out).
#[test]
fn us5_s3_flyout_flips_right_of_root_panel_near_left_edge() {
    run_us5_journey(|harness| {
        open_board_card_context_menu(harness, 300.0, 300.0);
        harness.driver.click_by_label("Labels");
        harness.driver.advance_time(0);
        let labels_group = menu_active_group(harness);
        assert!(labels_group >= 0, "Labels fly-out opens");
        let f = crate::journeys_support::facts(harness);
        assert!(
            f.get_flyout_x() >= f.get_x() + f.get_width(),
            "fly-out flips to the root panel's right near the left edge"
        );
        assert_disjoint_flyout(harness);
        click_root_deadspace_and_expect(harness, -1, Some(labels_group), "Board Labels flipped");
        dismiss_menu_outside(harness, "Board context menu flipped");
    });
}

/// `us5_s4` (US-5/S4, `#1917` contrast pin): the hamburger's
/// right-aligned root panel always keeps the fly-out strictly on its
/// LEFT — the invariant's left preference, the flip never fires there
/// (the pixel-level pin is the byte-identical `action-menu` golden
/// trio).
#[test]
fn us5_s4_hamburger_flyout_keeps_left_placement() {
    run_us5_journey(|harness| {
        harness.handle.dispatch_action(ActionId::AppMenu);
        harness.driver.advance_time(0);
        assert!(menu_open(harness), "hamburger menu opens");
        harness.driver.click_by_label("View & navigation");
        harness.driver.advance_time(0);
        assert!(
            menu_active_group(harness) >= 0,
            "hamburger MenuGroup projects into menu-active-group"
        );
        let f = crate::journeys_support::facts(harness);
        assert!(f.get_flyout_width() > 0.0, "hamburger fly-out mounts");
        assert!(
            f.get_flyout_x() + f.get_flyout_width() <= f.get_x(),
            "hamburger fly-out stays strictly left of the root panel"
        );
        dismiss_menu_outside(harness, "hamburger fly-out contrast pin");
    });
}

// -- US-4: the palette habit commit settles the armed popovers (#2006) -

/// The `us4_s6`/`us4_s7` family oracle (#2006): clause 4's three
/// independent popovers all read disarmed — the complete family truth
/// behind every leg below (the habit-history dialog's own mount bit is
/// each leg's separate positive assert).
fn assert_family_disarmed(harness: &Harness, what: &str) {
    let window = harness.handle.window();
    assert!(
        !window.get_timer_setter_open(),
        "{what}: the timer setter stays disarmed"
    );
    assert!(
        !window.get_habits_quota_open(),
        "{what}: the habit quota stays disarmed"
    );
    assert!(
        !window.get_habits_pause_open(),
        "{what}: the habit pause editor stays disarmed"
    );
}

/// The `us4_s6` setter arm through its live route: the habit row's log
/// click (the #1711 subject seed, the `us4_s3` shape) then the header
/// button's real open.
fn arm_setter_over_log_click(harness: &mut Harness) {
    harness.handle.window().invoke_habits_log_clicked(0);
    harness.driver.advance_time(0);
    open_setter(harness);
}

/// The `us4_s6` commit's typed precondition: the "water" query's
/// single hit (the fixture's only "water" entity) put the habit row
/// under the palette cursor — the shape the Return and `NavShowTask`
/// commits ride.
fn assert_cursor_on_habit_row(harness: &Harness) {
    let index = us7_habit_row_index(harness, "water");
    assert_eq!(
        harness.handle.window().get_palette_selected_index(),
        i32::try_from(index).expect("row index"),
        "the ranking put the habit row under the palette cursor"
    );
}

/// The seam commit (`on_palette_row_activated`) on the query's habit
/// row — the id-exact route the two `us4_s6`/`us4_s7` commits ride.
fn commit_habit_row_by_seam(harness: &mut Harness) {
    let row = us7_habit_row_index(harness, "water");
    harness
        .handle
        .window()
        .invoke_palette_row_activated(i32::try_from(row).expect("row index"));
    harness.driver.advance_time(0);
}

/// `us4_s6` (#2006 — clause 4's universal sentence extended to the
/// palette route): the palette's habit commit is an INDEPENDENT
/// OPENER — the habit-history dialog mounts ALONE. Leg a arms the
/// setter first and pins the palette's own `OpenPalette` settle live
/// (the takeover that makes the co-open unreachable); then the three
/// commit routes — the row seam, the Return invoke, the `NavShowTask`
/// interpret arm — each mount the dialog with the family disarmed.
/// The commit funnel itself (`settle_palette_target`) has NO
/// behavioural test by design: the manufactured co-open (a family
/// member armed under a held palette) is impossible and
/// self-defeating (the plan's reachability record), so the funnel is
/// the inventory scan's structural pin and these legs pin the routes'
/// live exclusivity end-to-end.
#[test]
fn us4_s6_palette_habit_commit_mounts_the_dialog_alone() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let escape = taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses");

        // Leg a — the row seam (`on_palette_row_activated`): the
        // setter armed through its real route closes when the palette
        // opens (the `OpenPalette` takeover, pinned live here), the
        // row click mounts the dialog alone, and Escape closes the
        // dialog.
        arm_setter_over_log_click(harness);
        us7_open_palette(harness, "water");
        assert!(
            harness.handle.window().get_palette_open(),
            "the palette opened over the armed tree"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the OpenPalette takeover closes the armed setter before \
             the palette mounts"
        );
        commit_habit_row_by_seam(harness);
        assert!(
            harness.handle.window().get_habit_history_open(),
            "the seam commit mounts the history dialog"
        );
        assert_family_disarmed(harness, "the seam commit");
        harness.stroke(escape);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habit_history_open(),
            "bare Escape reaches the dialog's own scope and closes it"
        );

        // Leg b — the Return invoke (`apply_palette_invoke`): the
        // cursor rides the habit row, the Return stroke commits, the
        // dialog mounts with the family disarmed.
        arm_setter_over_log_click(harness);
        us7_open_palette(harness, "water");
        assert_cursor_on_habit_row(harness);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habit_history_open(),
            "the Return commit mounts the history dialog"
        );
        assert_family_disarmed(harness, "the Return commit");

        // Leg c — the `NavShowTask` interpret arm: the dispatch
        // commits the cursor's target, the dialog mounts, the palette
        // flow ends, and the family stays disarmed.
        us7_open_palette(harness, "water");
        assert_cursor_on_habit_row(harness);
        harness.handle.dispatch_action(ActionId::NavShowTask);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habit_history_open(),
            "the NavShowTask commit mounts the history dialog"
        );
        assert!(
            !harness.handle.window().get_palette_open(),
            "the commit ended the palette flow"
        );
        assert_family_disarmed(harness, "the NavShowTask commit");
    });
}

/// `us4_s7` (#2006 — the reachability pins that keep clause 4's
/// palette-route row honest): while the palette holds, the family's
/// arming routes are all blocked. The palette's mask chain
/// (`[Palette, ViInsert, Global]`, `surfaces.rs`) carries no
/// Today/Board binding, so every popover chord starves unresolved;
/// the quota's own total mask blocks the palette chord itself; and
/// the modal host's window-filling scrim eats the pointer before it
/// can arm the setter. These are the settle's defensive arms' live
/// basis — the manufactured co-open no harness carrier can produce.
#[test]
fn us4_s7_palette_holds_block_the_family_arming_routes() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The chords starve: every Today/Board-bound popover chord
        // dies unresolved over the held palette — the palette
        // survives, the family never arms, and the commit still lands
        // after the storm (the seam route, by row index).
        us7_open_palette(harness, "water");
        assert!(
            harness.handle.window().get_palette_open(),
            "the palette opened for the chord storm"
        );
        for chord in [
            "Ctrl+Shift+y",
            "Ctrl+Alt+q",
            "Ctrl+Shift+g",
            "Ctrl+Shift+h",
            "Ctrl+Shift+i",
        ] {
            harness.stroke(taskboard_ui_slint::keymap::stroke::parse(chord).expect("chord parses"));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_palette_open(),
                "{chord} starves: the held palette survives"
            );
            assert_family_disarmed(harness, chord);
        }
        commit_habit_row_by_seam(harness);
        assert!(
            harness.handle.window().get_habit_history_open(),
            "the commit still lands after the starved chords"
        );
        assert_family_disarmed(harness, "the post-storm commit");
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habit_history_open(),
            "bare Escape reaches the dialog's own scope and closes it"
        );

        // The quota mask blocks the palette chord itself: the REAL
        // `Ctrl+Shift+f` stroke (never the dispatched action —
        // dispatching bypasses chord resolution and would sail
        // through the mask) resolves over the armed quota's total
        // mask to nothing, and the quota keeps the keyboard.
        let quota_point = point_of(harness, "0/2");
        harness.driver.click_at(quota_point.0, quota_point.1);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_quota_open(),
            "the quota-phrase click armed the quota"
        );
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+f").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_palette_open(),
            "the palette chord never resolves over the armed quota \
             (the total mask truncates the chain below HabitQuota)"
        );
        assert!(
            harness.handle.window().get_habits_quota_open(),
            "the quota keeps the keyboard"
        );
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_quota_open(),
            "the quota's mask head owns Escape and closes it"
        );

        // The scrim eats the pointer: the setter button's point,
        // captured BEFORE any overlay (#1023), lands on the modal
        // host's window-filling scrim while the palette holds — the
        // palette dismisses and the setter never arms.
        let setter_point = point_of(harness, "Set a timer");
        us7_open_palette(harness, "water");
        assert!(
            harness.handle.window().get_palette_open(),
            "the palette opened for the scrim leg"
        );
        harness.driver.click_at(setter_point.0, setter_point.1);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_palette_open(),
            "the modal scrim's click dismisses the palette"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the pointer never arms the setter through the scrim"
        );
    });
}

/// `us4_s5`, the scrim's walked-stop variant (#2065 row 4): the
/// seam-side dismissal (`timer-setter-dismiss-requested` — the host
/// underlay's scrim click's route) dismisses WHILE a walked-to
/// activation stop holds focus. The seam's close path is the one
/// funnel-less dismissal left on this surface: the Escape arm rides
/// `disarm_timer_setter`'s settle (#2090), the commit seam runs its
/// own (#2044), and the scrim seam carried an inline handback pair
/// with NO reset — the walked stop's census count would stick and
/// defer every later bare Return/Space. The row replaces the inline
/// pair with the funnel, whose reset this leg pins (the walked-stop
/// staging is `us4_s1_escape_from_a_walked_stop_rebaselines_the_census`'s).
#[test]
fn us4_s5_setter_scrim_dismissal_rebaselines_the_census() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());

        // The walk reaches the commit stop — an activation-census
        // member, so the count climbs.
        tab_to(harness, "Set timer");
        assert_eq!(
            harness.activation_focus_count(),
            1,
            "the walked-to commit is the one counted stop"
        );

        // The scrim dismissal (the seam invoke — the underlay click's
        // route) dismisses it with the stop focused.
        harness
            .handle
            .window()
            .invoke_timer_setter_dismiss_requested();
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the scrim dismissal dismissed the setter"
        );

        // The funnel's settle re-baselined both counts: the activation
        // count did NOT stick at 1 (the unmount fired no loss event —
        // only the reset could clear it), and the text count stayed
        // re-baselined with it.
        assert_eq!(
            harness.activation_focus_count(),
            0,
            "the scrim seam's funnel re-baselined the activation count"
        );
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the scrim seam's funnel re-baselined the text count"
        );

        // The keyboard survived: the menu chord resolves right after
        // the scrim dismissal (the #1821 face).
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness),
            "the menu chord resolves right after the scrim dismissal"
        );
    });
}
