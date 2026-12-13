// SPDX-License-Identifier: AGPL-3.0-only

//! Plan-next-day planner, editor Alt/Emacs keymap, box/walk verbs, calendar toggle, dropdown/flyout placement, and segmented/slider/ring keyboard journeys.

use crate::journeys_support::{
    board_facts, click_field_centre, connector_row, no_rows, open_setter, open_walk, options,
    press_preset, raw_key, refresh_with, remote_row, settle_auto_lists, state_board, tab_to,
    walk_fixture_state, walk_open, walk_stage,
};
use crate::support;
use chrono::TimeDelta;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::actions::{ActionId, ContextId};
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{UiSettings, View};

/// Walks the settings surface Tab-by-Tab, pressing Return on each
/// stop, until the selector's flyout opens — the walk reaches the
/// field (a real walk stop), and Return on it opens. The facts'
/// `field-focused` mirror is unusable here (the backend fires no
/// `changed` hook on a bound out property — the recorded negative),
/// so the OPEN state itself is the walk's success fact. The bound is
/// Real-pointer-clicks the first remote row's local-board picker (the
/// element query is the address).
fn click_selector_field(driver: &mut SlintDriver) {
    // The backend's element traversal after a view swap is racy (the
    // recorded limitation): retry the query across a few clock turns
    // before giving up.
    let mut row = None;
    for _ in 0..20 {
        driver.advance_time(0);
        let found = driver.find_all_by_id("SettingsView::remote-picker");
        if let Some(first) = found.into_iter().next() {
            row = Some(first);
            break;
        }
    }
    let row = row.expect("a remote row's picker renders");
    let pos = row.absolute_position();
    let size = row.size();
    // The field's middle. The pointer move seeds the cursor position
    // first (the grab probe's dispatch shape — press lands where the
    // move said).
    let x = pos.x + size.width * 0.5;
    let y = pos.y + size.height / 2.0;
    driver.hover_at(x, y);
    driver.advance_time(0);
    driver.click_at(x, y);
    driver.advance_time(30);
}

// ---- #622: the plan-next-day surface's journeys ------------------------

/// J-P1 — the opener routes to the planner and Escape restores the
/// exact return view (the J3 shape): open from the board, Escape back
/// onto the board, re-open, and the toggle closes.
#[test]
fn planner_open_closes_and_toggles() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        assert_eq!(harness.handle.window().get_current_view(), View::Board);

        harness.press(ActionId::ViewPlanNextDay);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::PlanNextDay,
            "the opener opened the planner"
        );
        assert_eq!(
            harness.chain(),
            vec![
                ContextId::PlanNextDay,
                ContextId::ViNormal,
                ContextId::Global,
            ],
            "the planner context heads the chain"
        );

        // Escape (the planner-context binding) restores the exact
        // return view.
        harness.stroke(parse("Escape").expect("Escape"));
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "Escape restored the exact previous view"
        );

        // Re-open, then the toggle: a second opener dispatch closes.
        harness.press(ActionId::ViewPlanNextDay);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::PlanNextDay
        );
        harness.press(ActionId::ViewPlanNextDay);
        assert_eq!(harness.handle.window().get_current_view(), View::Board);
    });
}

/// J-P2 — cycle exclusion: with the planner open the next/prev-view
/// verbs change nothing; from the return view the full cycle never
/// lands on the planner (the J4 shape).
#[test]
fn the_view_cycle_never_passes_through_the_planner() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewPlanNextDay);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::PlanNextDay
        );
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavPrevView);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::PlanNextDay,
            "the cycle verbs are inert while the planner is open"
        );
        harness.press(ActionId::ViewPlanNextDay);

        // A full cycle walk from the board: the planner is never a
        // member.
        for expected in [
            View::StackDetail,
            View::TaskDetail,
            View::Review,
            View::Today,
            View::Board,
        ] {
            harness.press(ActionId::NavNextView);
            assert_eq!(harness.handle.window().get_current_view(), expected);
        }
    });
}

/// J-P3 — the placement: pick a pool row, type the time-of-day and an
/// effort, commit — ONE `UpdateTask` with both masks reaches the
/// boundary; the row moves to the placed pane; `AppUndo` routes the
/// undo step.
#[test]
#[allow(clippy::too_many_lines)] // the placement journey's ceremony
fn the_placement_routes_one_mask_and_undo_returns_it() {
    // The clock pinned (docs/testing_strategy.org §6.2): the pass's
    // next-day window and the expected instant derive from the one
    // `now`, so neither side can straddle a day boundary the other
    // does not see.
    let now = fixture::PINNED_NOW;
    let (fixture, state) = fixture::golden_state_at(now);
    let task0 = fixture.task0;
    let title = state.tasks.get(&task0).expect("fixture task").title.clone();
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            clock: Some(now),
            ..UiSettings::default()
        },
        move |harness| {
            harness.driver.set_window_size(1000, 900);
            harness.press(ActionId::ViewPlanNextDay);
            harness.driver.advance_time(0);

            // The pool renders the candidate: pick task0 (the
            // row affordance's addressable label).
            let row = harness
                .driver
                .find_by_label(&format!("Place {title}"))
                .unwrap_or_else(|| panic!("task0's pool row is mounted"));
            row.invoke_default_action();
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_plan_model().placing,
                "the placement form armed"
            );

            // Type the time-of-day and the optional effort, commit.
            click_field_centre(&mut *harness, "Time");
            harness.type_text("09:30");
            click_field_centre(&mut *harness, "Effort (optional)");
            harness.type_text("30");
            harness.stroke(parse("Return").expect("Return"));
            harness.driver.advance_time(0);

            // The one honest write: both masks in one command (the
            // window derives from the same pinned instant the mount
            // froze — no clock read on either side).
            let day_start = (
                taskboard_domain::SettingsSnapshot::default().day_start_time,
                UiSettings::default().boot_offset,
            );
            let (next_start, _) =
                taskboard_domain::days::next_day_window(now, day_start.0, day_start.1);
            let date = next_start.date_naive();
            let time = chrono::NaiveTime::from_hms_opt(9, 30, 0).expect("09:30");
            let expected_instant = taskboard_domain::DayCalendar {
                day_start_time: day_start.0,
                offset: day_start.1,
            }
            .instant(date, time);
            match harness.engine.drain().as_slice() {
                [StateCommand::UpdateTask { id, changes }] => {
                    assert_eq!(*id, task0, "the addressed row");
                    assert_eq!(changes.scheduled, Some(Some(expected_instant)));
                    assert_eq!(
                        changes.effort,
                        Some(Some(
                            taskboard_domain::Effort::parse_text_form("30").expect("30 parses")
                        ))
                    );
                }
                other => panic!("one placement write, got {other:?}"),
            }

            // The fake engine folds the write in (fixture
            // continuity): the row moved to the placed pane; the pool
            // shrank.
            harness.engine.settle(&harness.handle);
            let plan = harness.handle.window().get_plan_model();
            assert_eq!(plan.boxes.row_count(), 1, "the box rendered");
            assert_eq!(plan.pool.row_count(), 2, "the pool shrank");
            assert!(!plan.placing, "the form disarmed on commit");

            // The undo arm: AppUndo routes the engine's undo verb (the
            // engine semantics are the undo suite's own contract).
            harness.press(ActionId::AppUndo);
            match harness.engine.drain().as_slice() {
                [StateCommand::Undo] => {}
                other => panic!("one undo step, got {other:?}"),
            }
        },
    );
}

/// J-P4 — the reorder: two placed boxes; "Move box later" on the
/// earlier box routes the two honest `UpdateTask` swap writes; two
/// undo steps route back.
#[test]
fn the_reorder_routes_the_two_swap_writes() {
    // The clock pinned (docs/testing_strategy.org §6.2): the seeds
    // and the pass both derive from the one `now`, so "tomorrow" is
    // the same window on both sides of the boundary at any wall time.
    let now = fixture::PINNED_NOW;
    let (fixture, mut state) = fixture::golden_state_at(now);
    let (task0, task1) = (fixture.task0, fixture.task1);
    // Two boxes tomorrow: 09:00 and 11:00 off the frozen next-day
    // window (the default day-start pair makes it the next UTC
    // midnight block).
    let day_start = (
        taskboard_domain::SettingsSnapshot::default().day_start_time,
        UiSettings::default().boot_offset,
    );
    let (next_start, _) = taskboard_domain::days::next_day_window(now, day_start.0, day_start.1);
    let early = next_start + TimeDelta::hours(9);
    let late = next_start + TimeDelta::hours(11);
    state.tasks.get_mut(&task0).expect("task0").scheduled = Some(early);
    state.tasks.get_mut(&task1).expect("task1").scheduled = Some(late);
    let title0 = state.tasks.get(&task0).expect("task0").title.clone();
    let title1 = state.tasks.get(&task1).expect("task1").title.clone();
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            clock: Some(now),
            ..UiSettings::default()
        },
        move |harness| {
            harness.driver.set_window_size(1000, 900);
            harness.press(ActionId::ViewPlanNextDay);
            harness.driver.advance_time(0);

            // Both boxes render, the earlier one first (the day
            // shape's scheduled order).
            assert!(
                harness
                    .driver
                    .find_by_label(&format!("Box {title0}"))
                    .is_some(),
                "the earlier box renders"
            );
            assert_eq!(
                harness.handle.window().get_plan_model().boxes.row_count(),
                2
            );

            // "Move box later" on the earlier box: the two swap
            // writes, instants exchanged, ids preserved.
            let row = harness
                .driver
                .find_by_label("Move box later")
                .unwrap_or_else(|| panic!("the later affordance is mounted"));
            row.invoke_default_action();
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [
                    a @ StateCommand::UpdateTask { .. },
                    b @ StateCommand::UpdateTask { .. },
                ] => {
                    for (command, expected_id, expected_instant) in
                        [(a, task0, late), (b, task1, early)]
                    {
                        let StateCommand::UpdateTask { id, changes } = command else {
                            unreachable!("matched above")
                        };
                        assert_eq!(*id, expected_id, "the swap's ids");
                        assert_eq!(changes.scheduled, Some(Some(expected_instant)));
                    }
                }
                other => panic!("two swap writes, got {other:?}"),
            }

            // The fake engine folds the swap in: the display order
            // flips (the late box now leads, `(scheduled, order, id)`).
            harness.engine.settle(&harness.handle);
            let boxes = harness.handle.window().get_plan_model().boxes;
            assert_eq!(boxes.row_count(), 2);
            assert_eq!(
                boxes.row_data(0).expect("box").card.title.to_string(),
                title1,
                "the late box leads after the swap"
            );

            // The undo arms: two honest steps back.
            harness.press(ActionId::AppUndo);
            harness.press(ActionId::AppUndo);
            let drained = harness.engine.drain();
            assert_eq!(drained.len(), 2, "the swap steps back as two writes");
            assert!(drained.iter().all(|c| matches!(c, StateCommand::Undo)));
        },
    );
}

/// J-P5 — the planner is reachable from every cycle view by its
/// action and escapable everywhere: no dead ends (the walk's reach
/// contract, D-4).
#[test]
fn the_planner_is_reachable_and_escapable_from_every_cycle_view() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // Visit every cycle member; from each, the opener reaches
        // the planner and Escape restores that exact member.
        let members = [
            (ActionId::NavNextView, View::StackDetail),
            (ActionId::NavNextView, View::TaskDetail),
            (ActionId::NavNextView, View::Review),
            (ActionId::NavNextView, View::Today),
            (ActionId::NavNextView, View::Board),
        ];
        for (_, expected) in members {
            harness.press(ActionId::NavNextView);
            assert_eq!(harness.handle.window().get_current_view(), expected);
            harness.press(ActionId::ViewPlanNextDay);
            assert_eq!(
                harness.handle.window().get_current_view(),
                View::PlanNextDay
            );
            harness.stroke(parse("Escape").expect("Escape"));
            assert_eq!(
                harness.handle.window().get_current_view(),
                expected,
                "Escape restored the exact member"
            );
        }
    });
}

/// J-P6 (the kiosk pin's journey half): a kiosk mount never shows the
/// planner and its opener dispatch is structurally inert.
#[test]
fn the_kiosk_mount_never_shows_the_planner() {
    let (_fixture, state) = fixture::golden_state();
    let settings = UiSettings {
        kiosk: true,
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::ViewPlanNextDay);
        assert_ne!(
            harness.handle.window().get_current_view(),
            View::PlanNextDay,
            "the kiosk dispatch is inert"
        );
        assert_eq!(harness.handle.window().get_current_view(), View::Board);
    });
}

// -- the keybinding-coverage chunk's journeys (#1394/#1393/#1257,
//    the keymap-parity plan's US-4/US-5/US-6 amendment) ----------------

/// The `EditingFacts` editor-scope focus count (the multi-line
/// editor's element scope — the description editor's focus seam).
fn editor_focus(harness: &Harness) -> i32 {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::EditingFacts>()
        .get_editor_focus_count()
}

/// The `EditorScope` mirror read (the edit mount's live buffer and
/// cursor byte offset — the field-departure journey's typed oracle):
/// `(buffer, cursor)`.
fn editor_mirror(harness: &Harness) -> (String, i32) {
    let scope = harness
        .handle
        .window()
        .global::<taskboard_ui_slint::EditorScope>();
    let buffer = scope.get_buffer_mirror().to_string();
    let cursor = scope.get_cursor_offset();
    (buffer, cursor)
}

/// Arms the multi-line description editor through `preset`'s own
/// binding table and asserts it holds focus (the US-6 journeys'
/// shared setup — the enter-edit walk is not either journey's
/// subject; the departure strokes are).
fn focus_description_editor(harness: &mut Harness, preset: taskboard_ui_slint::keymap::Preset) {
    press_preset(harness, preset, ActionId::NavFocusDown);
    press_preset(harness, preset, ActionId::TaskEdit);
    press_preset(harness, preset, ActionId::TaskDescriptionEdit);
    harness.driver.advance_time(0);
    assert_eq!(
        editor_focus(harness),
        1,
        "the description editor holds focus"
    );
}

/// US-6/S1 — the field departure (#1257, D3, Standard): from a
/// focused multi-line editor, `Alt+Right` departs the field along the
/// walk without altering its text; the bare caret keys keep their
/// in-field meaning (an edit and its retrace land in the buffer, the
/// focus never moves). Typed oracles: the `EditingFacts` editor focus
/// count and the `EditorScope` buffer/cursor mirror — never rendered
/// text.
#[test]
fn us6_s1_alt_axis_departs_the_field_and_caret_keys_stay_caret() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        focus_description_editor(&mut *harness, taskboard_ui_slint::keymap::Preset::Standard);
        let (seeded, cursor_before) = editor_mirror(&*harness);

        // In-field: the caret keys are the caret's — the editor takes
        // an edit and takes it back (the value restored), the focus
        // never moves, the cursor mirror tracks the caret.
        harness.type_text("x");
        harness.driver.advance_time(0);
        let (grown, cursor_typed) = editor_mirror(&*harness);
        assert_eq!(editor_focus(&*harness), 1, "typing never departs the field");
        assert_eq!(grown, format!("{seeded}x"), "the edit landed");
        assert!(
            cursor_typed > cursor_before,
            "the caret sits after the typed glyph"
        );
        harness.stroke(parse("Backspace").expect("Backspace"));
        harness.driver.advance_time(0);
        let (restored, cursor_after) = editor_mirror(&*harness);
        assert_eq!(editor_focus(&*harness), 1, "Backspace never departs");
        assert_eq!(restored, seeded, "the value is restored");
        assert_eq!(cursor_after, cursor_before, "the caret retraced");
        harness.stroke(parse("Left").expect("Left"));
        harness.driver.advance_time(0);
        let (buffer, _cursor) = editor_mirror(&*harness);
        assert_eq!(editor_focus(&*harness), 1, "Left never departs the field");
        assert_eq!(buffer, seeded, "Left never alters the text");
        harness.stroke(parse("Right").expect("Right"));
        harness.driver.advance_time(0);
        let (buffer, _cursor) = editor_mirror(&*harness);
        assert_eq!(editor_focus(&*harness), 1, "Right never departs the field");
        assert_eq!(buffer, seeded, "Right never alters the text");

        // The departure: Alt+Right resolves the axis (no editor-table
        // entry, no caret behaviour) and the editor is left — the
        // text untouched.
        harness.stroke(parse("Alt+Right").expect("Alt+Right"));
        harness.driver.advance_time(0);
        let (buffer, _cursor) = editor_mirror(&*harness);
        assert_eq!(
            editor_focus(&*harness),
            0,
            "the Alt axis departed the editor"
        );
        assert_eq!(buffer, seeded, "the departure never altered the text");
    });
}

/// US-6/S2 — the emacs quartet's departure (#1257, D3): `Alt+f`
/// departs the focused editor the same way (the home-row twin; the
/// chord user never hand-shifts). Typed oracles as S1.
#[test]
fn us6_s2_emacs_alt_f_quartet_departs_the_field() {
    let (_fixture, state) = fixture::golden_state();
    let preset = taskboard_ui_slint::keymap::Preset::Emacs;
    let settings = UiSettings {
        keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
        keymap_preset: preset,
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        focus_description_editor(&mut *harness, preset);
        let (seeded, _cursor) = editor_mirror(&*harness);

        harness.stroke(parse("Alt+f").expect("Alt+f"));
        harness.driver.advance_time(0);
        let (buffer, _cursor) = editor_mirror(&*harness);
        assert_eq!(
            editor_focus(&*harness),
            0,
            "Alt+f departed the editor (emacs)"
        );
        assert_eq!(buffer, seeded, "the departure never altered the text");

        // Re-arm and depart the other way: Alt+b, the left twin.
        press_preset(&mut *harness, preset, ActionId::TaskDescriptionEdit);
        harness.driver.advance_time(0);
        assert_eq!(editor_focus(&*harness), 1, "the editor re-armed");
        harness.stroke(parse("Alt+b").expect("Alt+b"));
        harness.driver.advance_time(0);
        assert_eq!(
            editor_focus(&*harness),
            0,
            "Alt+b departed the editor (emacs)"
        );
    });
}

/// US-4/S1 — the plan-window box family's keyboard journey (#1394,
/// D1): open the planner by chord, commit a placement from the pool
/// (the pool row's AT action mints the placement target; Return
/// commits), then drive the family by its D1 chords — Alt+Down (the
/// departure axis, the planner's Standard vertical) arms the planner
/// cursor, pinned to the boxes pane's head, Shift+Down reorders
/// the cursor'd box later (the cursor-fallback mint supplies the
/// one-shot target exactly as the click seam does), Delete removes
/// it — the swap and unplace writes are the typed oracle.
#[test]
#[allow(clippy::too_many_lines)] // the family's place/commit/reorder/remove legs
fn us4_s1_box_family_keyboard_journey() {
    // The clock pinned (docs/testing_strategy.org §6.2): the seeds
    // and the pass derive from the one `now`.
    let now = fixture::PINNED_NOW;
    let (fixture, mut state) = fixture::golden_state_at(now);
    let (task0, task1) = (fixture.task0, fixture.task1);
    let title0 = state.tasks.get(&task0).expect("task0").title.clone();
    let title1 = state.tasks.get(&task1).expect("task1").title.clone();
    let day_start = (
        taskboard_domain::SettingsSnapshot::default().day_start_time,
        UiSettings::default().boot_offset,
    );
    let (next_start, _) = taskboard_domain::days::next_day_window(now, day_start.0, day_start.1);
    let early = next_start + TimeDelta::hours(9);
    let late = next_start + TimeDelta::hours(11);
    state.tasks.get_mut(&task0).expect("task0").scheduled = Some(early);
    state.tasks.get_mut(&task1).expect("task1").scheduled = Some(late);
    let pool_title = state
        .tasks
        .values()
        .find(|t| t.scheduled.is_none() && !t.deleted)
        .map(|t| t.title.clone())
        .unwrap_or_default();
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            clock: Some(now),
            ..UiSettings::default()
        },
        move |harness| {
            harness.driver.set_window_size(1000, 900);
            harness.press(ActionId::ViewPlanNextDay);
            harness.driver.advance_time(0);
            assert_eq!(
                harness.handle.window().get_current_view(),
                View::PlanNextDay
            );

            // Begin place from the pool (the pool row's AT action —
            // the seam that mints the placement target), commit with
            // Return: ONE placement write, the pool shrinks, the box
            // renders.
            let row = harness
                .driver
                .find_by_label(&format!("Place {pool_title}"))
                .unwrap_or_else(|| panic!("the pool row is mounted"));
            row.invoke_default_action();
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_plan_model().placing,
                "the placement form armed"
            );
            click_field_centre(&mut *harness, "Time");
            harness.type_text("13:00");
            harness.stroke(parse("Return").expect("Return"));
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [StateCommand::UpdateTask { changes, .. }] => {
                    assert!(
                        matches!(changes.scheduled, Some(Some(_))),
                        "the placement write schedules the box"
                    );
                }
                other => panic!("one placement write, got {other:?}"),
            }
            harness.engine.settle(&harness.handle);
            assert_eq!(
                harness.handle.window().get_plan_model().boxes.row_count(),
                3,
                "the committed box joined the surface"
            );

            // The reorder, by chord (#1394's D1 path): Alt+Down (the
            // departure axis — the planner's only Standard vertical)
            // arms the planner cursor (US-15's K4 walk), pinned to the
            // pane's head below; Shift+Down resolves the D1 spelling
            // and the cursor fallback mints the one-shot box target
            // exactly as the click seam does; the two honest swap
            // writes follow, and the fake engine folds them into a
            // flipped display order.
            harness.stroke(parse("Alt+Down").expect("Alt+Down"));
            harness.driver.advance_time(0);
            harness.stroke(parse("Alt+Down").expect("Alt+Down"));
            harness.driver.advance_time(0);
            // The commit seam may have left the cursor armed, so the
            // walk is pinned to the pane head the clamping way: two
            // Alt+Ups hold row 0 from any landing (the walk never
            // wraps).
            for _ in 0..2 {
                harness.stroke(parse("Alt+Up").expect("Alt+Up"));
                harness.driver.advance_time(0);
            }
            let boxes = harness.handle.window().get_plan_model().boxes;
            assert!(
                boxes.row_data(0).expect("box").cursor,
                "the cursor pinned at the boxes pane's head"
            );
            harness.stroke(parse("Shift+Down").expect("Shift+Down"));
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [
                    StateCommand::UpdateTask { id: a, .. },
                    StateCommand::UpdateTask { id: b, .. },
                ] => {
                    assert_eq!(
                        (*a, *b),
                        (task0, task1),
                        "the swap's two honest writes, ids preserved"
                    );
                }
                other => panic!("two swap writes, got {other:?}"),
            }
            harness.engine.settle(&harness.handle);
            let boxes = harness.handle.window().get_plan_model().boxes;
            assert_eq!(
                boxes.row_data(0).expect("box").card.title.to_string(),
                title1,
                "the late box leads after the reorder"
            );
            assert_eq!(
                boxes.row_data(1).expect("box").card.title.to_string(),
                title0,
            );

            // The removal, by chord: the cursor still lands the
            // swapped-away task0 (the swap never retires it), so
            // Delete resolves the D1 spelling, the same fallback mints
            // the target, and one honest unplace write follows (the
            // scheduled mask cleared); the box leaves the surface.
            harness.stroke(parse("Delete").expect("Delete"));
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [StateCommand::UpdateTask { id, changes }] => {
                    assert_eq!(*id, task0, "the cursor'd box is the removal's target");
                    assert_eq!(changes.scheduled, Some(None), "the unplace mask");
                }
                other => panic!("one unplace write, got {other:?}"),
            }
            harness.engine.settle(&harness.handle);
            assert_eq!(
                harness.handle.window().get_plan_model().boxes.row_count(),
                2,
                "the removed box left the surface"
            );
        },
    );
}

/// US-5/S1 — the review walk's stage-verb journey (#1393, D2): the
/// walk's chords route the stage grammar — Right steps the armed
/// File-to picker's target (the commit's `MoveTask` names it), the
/// planner mnemonic lands the embedded planner, Alt+Left steps the
/// stage back, Alt+a arms the abort and Escape dismisses it. Typed
/// oracles only: the walk model's stage kind, filing/abort bits, and
/// the boundary's `MoveTask`.
#[test]
fn us5_s1_walk_stage_verbs_journey() {
    let (fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        open_walk(&mut *harness);
        assert!(walk_open(&*harness), "the walk opened");
        // Entry → Inbox (the dispatched Advance — the stage verbs
        // under test are the chords below).
        walk_step_action(&mut *harness, ActionId::ReviewWalkAdvance);
        assert_eq!(walk_stage(&*harness), 0, "the walk is at Inbox");

        // Arm the File-to picker; Right steps the armed target to the
        // second candidate; the commit names it.
        walk_step_action(&mut *harness, ActionId::ReviewInboxFile);
        assert!(
            harness.handle.window().get_walk_model().filing,
            "the File-to picker armed"
        );
        harness.stroke(parse("Right").expect("Right"));
        harness.driver.advance_time(0);
        walk_step_action(&mut *harness, ActionId::ReviewFileCommit);
        let drained = harness.engine.drain();
        match &drained[..] {
            [StateCommand::MoveTask { stack, .. }] => {
                assert_eq!(
                    *stack, fixture.stack_b,
                    "Right stepped the armed target to the second candidate"
                );
            }
            other => panic!("the picker commit filed the walked row, got {other:?}"),
        }
        harness.engine.settle(&harness.handle);

        // The planner mnemonic lands the embedded planner; Alt+Left
        // steps the stage back; the walk never closed.
        walk_step_action(&mut *harness, ActionId::ReviewWalkAdvance);
        harness.stroke(parse("Ctrl+Shift+p").expect("Ctrl+Shift+p"));
        harness.driver.advance_time(0);
        assert_eq!(
            walk_stage(&*harness),
            3,
            "the planner is the walk's own stage"
        );
        harness.stroke(parse("Alt+Left").expect("Alt+Left"));
        harness.driver.advance_time(0);
        assert!(walk_open(&*harness), "the walk stays open beneath");
        assert_eq!(walk_stage(&*harness), 1, "Alt+Left stepped the stage back");

        // Alt+a arms the abort (never a silent step-back); Escape
        // dismisses the armed confirm.
        harness.stroke(parse("Alt+a").expect("Alt+a"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_walk_model().abort_confirm,
            "Alt+a armed the abort"
        );
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_walk_model().abort_confirm,
            "Escape dismissed the armed abort"
        );
    });
}

/// One dispatched walk verb plus its settle tick (the picker's
/// arm/commit seams — the verbs without stage-verb chords).
fn walk_step_action(harness: &mut Harness, action: ActionId) {
    harness.handle.dispatch_action(action);
    harness.driver.advance_time(0);
}

// -- round-5 chunk 3: the anchored flyouts (F8/F9/F10/F14, D6) ----------

/// The quick-list flyout's realized facts, flattened for the journey
/// assertions: `(open, panel-x, panel-y, anchor-x, anchor-y,
/// anchor-height, anchor-width)` (the global handle borrows the
/// window; the tuple crosses the borrow out). The site key retired
/// with the site-keyed window host (M3b B2c): the open field's
/// identity is pinned structurally, against the owning field's
/// realized rect (the anchor IS the field's rect).
fn quick_list_facts(
    window: &taskboard_ui_slint::AppWindow,
) -> (bool, f32, f32, f32, f32, f32, f32) {
    let facts = window.global::<taskboard_ui_slint::TimeFieldFacts>();
    (
        facts.get_open(),
        facts.get_panel_x(),
        facts.get_panel_y(),
        facts.get_anchor_x(),
        facts.get_anchor_y(),
        facts.get_anchor_height(),
        facts.get_anchor_width(),
    )
}

/// The anchor-is-the-open-field pin (M3b B2c's structural
/// replacement of the retired site asserts): the class facts carry
/// the OPEN field's realized rect — the anchor's origin matches the
/// field's absolute origin within a pixel (the widget's click-time
/// push), and the anchor spans at least the field's a11y rect (the
/// anchor covers the whole row: field + steppers + chevron).
fn assert_anchor_is_the_field(
    harness: &Harness,
    label: &str,
    (anchor_x, anchor_y, anchor_w, anchor_h): (f32, f32, f32, f32),
    what: &str,
) {
    let field = harness
        .driver
        .find_by_label(label)
        .unwrap_or_else(|| panic!("the {what} field renders"));
    let pos = field.absolute_position();
    let size = field.size();
    assert!(
        (pos.x - anchor_x).abs() < 1.0
            && (pos.y - anchor_y).abs() < 1.0
            && anchor_w >= size.width
            && anchor_h >= size.height,
        "the quick list's anchor is the {what} field's rect: anchor \
         ({anchor_x}, {anchor_y}, {anchor_w}x{anchor_h}) vs field \
         ({}, {}, {}x{})",
        pos.x,
        pos.y,
        size.width,
        size.height,
    );
}

/// Round-5 F8's calendar-toggle seam (D-3.4 seam 2): the calendar
/// button's click grab must not settle the armed editor — the toggle
/// opens the picker over the typed buffer, the flow stays armed, and
/// the field keeps focus (the default-open contract).
#[test]
fn the_calendar_toggle_keeps_the_armed_editor_and_refocuses_the_field() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        // Close the picker again: the toggle's close arm sets the
        // latch too (the button's grab must not settle here).
        harness.handle.window().invoke_task_date_picker_toggled();
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().date_picker_open,
            "the toggle's close arm closes the picker"
        );

        // Type a parseable buffer, then toggle the calendar open:
        // the flow survives the button's click grab, the buffer is
        // untouched, and the field keeps focus.
        harness.clear_seeded();
        harness.type_text("2030-03-01");
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        let model = harness.handle.window().get_task_model();
        assert!(
            model.date_picker_open,
            "the toggle opened the picker over the armed editor"
        );
        assert!(model.due_open, "the armed editor survived the toggle");
        assert_eq!(
            model.due_text, "2030-03-01",
            "the toggle never settled the typed buffer"
        );
        assert!(
            model.date_field_focus,
            "the field keeps focus on the default open"
        );
    });
}

/// Round-5 F14: with no live boards, the settings picker renders the
/// visible empty state — the field is non-interactive (a click opens
/// nothing, the lane stays empty) and the consumer's caption renders.
#[test]
fn the_empty_board_list_renders_the_disabled_picker_with_its_caption() {
    let state = AppState::default();
    // A connector without boards: the picker's rows project the
    // state's live boards — none exist.
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state.clone(), settings, move |harness| {
        harness.driver.set_window_size(1000, 1400);
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        refresh_with(&*harness, "work", vec![remote_row(1, "r")]);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        let copy = window.global::<taskboard_ui_slint::SettingsBoardCopy>();
        assert!(
            options(&*harness).is_empty(),
            "the zero-board state projects no rows"
        );

        // The field click opens nothing (the disabled state).
        click_selector_field(&mut harness.driver);
        harness.driver.advance_time(0);
        let facts = window.global::<taskboard_ui_slint::DropdownFacts>();
        assert!(
            !facts.get_open(),
            "the empty picker's field click opens nothing"
        );
        assert!(
            harness.drain_requests().is_empty(),
            "the empty state dispatched nothing"
        );

        // The caption renders (the address lookup — the copy
        // constant is the element's a11y label, never asserted).
        assert!(
            harness
                .driver
                .find_by_label(&copy.get_empty_hint())
                .is_some(),
            "the empty state's caption renders"
        );
    });
}

// -- cross-surface friction UX plan US-1 (#753): the empty-model
// -- guard's mount fact. The guard is landed code (round-5 F14/D6's
// -- conversion, kept by chunk-5's grammar) — this journey is the
// -- proof-of-presence, not a fix: on a zero-row model the flyout
// -- never mounts, through every open path the rig can fire.

/// US-1/S1 (AC-1): the zero-board dropdown's open gesture mounts
/// nothing — `DropdownFacts.open` stays false (the typed mount
/// fact) and the lane stays empty (the guard is a typed no-op, not
/// an absorbed error). AC-2 (the populated path opens as today) is
/// the round-5 flyout matrix standing.
#[test]
fn us1_ac1_zero_row_open_mounts_nothing() {
    let state = AppState::default();
    // A connector without boards: the picker's rows project the
    // state's live boards — none exist.
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state.clone(), settings, move |harness| {
        harness.driver.set_window_size(1000, 1400);
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        refresh_with(&*harness, "work", vec![remote_row(1, "r")]);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(
            options(&*harness).is_empty(),
            "the zero-board state projects no rows"
        );

        // Open path 1: the field click (the disabled TouchArea —
        // unreachable by construction at zero rows).
        click_selector_field(&mut harness.driver);
        harness.driver.advance_time(0);
        let facts = window.global::<taskboard_ui_slint::DropdownFacts>();
        assert!(!facts.get_open(), "the field click mounts no flyout");

        // Open path 2: the adapter-side keyboard route (the
        // switcher effect's own `rows > 0` gate — the effect
        // never flips the flag at zero rows).
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::BoardSelect);
        harness.driver.advance_time(0);
        assert!(
            !window
                .global::<taskboard_ui_slint::DropdownFacts>()
                .get_open(),
            "the keyboard open route mounts no flyout"
        );
        assert!(
            !window
                .global::<taskboard_ui_slint::BoardBarFacts>()
                .get_open(),
            "the switcher facts stay closed"
        );
        assert!(
            harness.drain_requests().is_empty(),
            "the guard dispatched nothing"
        );
    });
}

/// Round-5 D6's per-site matrix, dropdown site 0 (the settings board
/// picker): the flyout mounts window-level below the anchor, the
/// ladder still moves through the decline arm, and an outside click
/// dismisses only the flyout.
#[test]
fn the_settings_picker_flyout_mounts_below_its_anchor_and_dismisses() {
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    let away = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", None);
    state_board(&mut state, away, "away", None);
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        harness.driver.advance_time(0);
        refresh_with(&*harness, "work", vec![remote_row(2, "r")]);
        harness.driver.advance_time(0);
        let window = harness.handle.window();

        // Open via the field click — the proven coordinate seam
        // (the a11y default action alone is racy right after the
        // view swap).
        click_selector_field(&mut harness.driver);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        {
            let facts = window.global::<taskboard_ui_slint::DropdownFacts>();
            assert!(facts.get_open(), "the field click opens the flyout");
            assert!(
                facts.get_panel_y() >= facts.get_anchor_y() + facts.get_anchor_height(),
                "the flyout mounts below its anchor"
            );
        }

        // The ladder still moves (the decline arm hands the stroke
        // to the field; the lane stays empty).
        let anchor = board_facts(&*harness).get_highlight();
        raw_key(&*harness, slint::platform::Key::DownArrow);
        harness.driver.advance_time(0);
        assert_eq!(
            board_facts(&*harness).get_highlight(),
            anchor + 1,
            "Down moves the ladder"
        );
        assert!(
            harness.drain_requests().is_empty(),
            "the arrow dispatched nothing"
        );

        // Outside click: a real coordinate click onto another
        // control's spot — the window-level underlay receives it
        // and dismisses only the flyout (the Back button stays
        // untouched).
        let back = harness
            .driver
            .find_by_label("Back")
            .expect("the Back button renders");
        let (x, y) = support::driver::centre(&back);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        assert!(
            !window
                .global::<taskboard_ui_slint::DropdownFacts>()
                .get_open(),
            "the outside click dismissed the flyout"
        );
    });
}

/// Round-5 D6's per-site matrix, dropdown site 1 (the board-bar
/// switcher): same grammar over the bar's dropdown mode.
#[test]
fn the_board_bar_flyout_mounts_below_its_anchor_and_dismisses() {
    let mut state = AppState::default();
    let boards: Vec<_> = (0..9)
        .map(|i| (uuid::Uuid::new_v4(), format!("board-{i}")))
        .collect();
    for (id, title) in &boards {
        state_board(&mut state, *id, title, None);
    }
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.driver.advance_time(0);

        let mut field = None;
        for _ in 0..20 {
            harness.driver.advance_time(0);
            let found = harness.driver.find_all_by_id("BoardBar::bar-dd");
            if let Some(first) = found.into_iter().next() {
                field = Some(first);
                break;
            }
        }
        let field = field.expect("the bar dropdown renders past the budget");
        let pos = field.absolute_position();
        let size = field.size();
        let (x, y) = (pos.x + size.width / 2.0, pos.y + size.height / 2.0);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        {
            let facts = window.global::<taskboard_ui_slint::DropdownFacts>();
            assert!(facts.get_open(), "the field click opens the flyout");
            assert!(
                facts.get_panel_y() >= facts.get_anchor_y() + facts.get_anchor_height(),
                "the flyout mounts below its anchor"
            );
        }

        // Outside click onto the status bar's spot dismisses only
        // the flyout.
        let stop = harness
            .driver
            .find_by_label("Boards")
            .expect("the bar's a11y container renders");
        let (bx, by) = support::driver::centre(&stop);
        harness.driver.click_at(bx, by + 200.0);
        harness.driver.advance_time(0);
        assert!(
            !window
                .global::<taskboard_ui_slint::DropdownFacts>()
                .get_open(),
            "the outside click dismissed the flyout"
        );
        assert!(
            harness.drain_requests().is_empty(),
            "the dismissal selected nothing"
        );
    });
}

/// Round-5 D6's per-site matrix, time-field site 1 (the timer
/// setter's combobox): the quick list opens under its field, the
/// setter stays open, and an outside click dismisses only the list.
#[test]
fn the_setter_quick_list_takes_the_flip_leg_and_dismisses() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        // A short window puts the setter's combobox genuinely low,
        // so the quick list takes the flip leg (round-9 W1: the
        // anchor facts mirror at click time now — the old pass
        // rode the #954 race, which positioned the popover low by
        // accident; the flip premise is made true by the viewport,
        // not by the race).
        harness.driver.set_window_size(1000, 400);
        // The setter's header button lives in the today view's
        // section (the harness's mount escape routes to Board).
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_setter(&mut *harness);
        assert!(harness.handle.window().get_timer_setter_open());

        harness
            .driver
            .find_by_label("Quick times")
            .expect("the setter's chevron renders")
            .invoke_default_action();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        {
            let facts = window.global::<taskboard_ui_slint::TimeFieldFacts>();
            assert!(facts.get_open(), "the chevron opened the quick list");
            assert_anchor_is_the_field(
                harness,
                "Custom time",
                (
                    facts.get_anchor_x(),
                    facts.get_anchor_y(),
                    facts.get_anchor_width(),
                    facts.get_anchor_height(),
                ),
                "setter custom-time",
            );
            // The short window's combobox sits low in the popover,
            // so the list takes the clamp/flip
            // grammar's flip leg: above the anchor, inside the
            // window.
            assert!(
                facts.get_panel_y() <= facts.get_anchor_y(),
                "the low anchor flips the panel above (py={:?} ay={:?} ah={:?})",
                facts.get_panel_y(),
                facts.get_anchor_y(),
                facts.get_anchor_height()
            );
            assert!(facts.get_panel_y() >= 0.0, "the panel stays in the window");
        }
        assert!(
            window.get_timer_setter_open(),
            "the setter stays open under the quick list"
        );
        let slots = window.get_timer_setter_time_slots();
        assert_eq!(
            slots.row_count(),
            96,
            "the open seeds the full quarter-hour grid"
        );

        // Outside click at the window corner dismisses only the
        // quick list — the popover stays.
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        assert!(
            !window
                .global::<taskboard_ui_slint::TimeFieldFacts>()
                .get_open(),
            "the outside click dismissed the quick list"
        );
        assert!(
            window.get_timer_setter_open(),
            "the setter survived the quick list's dismissal"
        );
    });
}

/// Round-5 D6's per-site matrix, the track-form's start and end
/// fields (side-by-side in one row, so they share an anchor y and
/// differ in x — M3b B2c: the per-field identity rides the anchor
/// facts matching the OPEN field's rect, the composition's quick-open
/// bits selecting the content): each field opens its own full-grid
/// list, each panel mounts under its own anchor's x, and the
/// dismissal leaves the form open. (The clamp/flip leg is journeyed
/// at the timer-setter site — the track form's row layout cannot
/// produce a low anchor.)
/// The quick-list placement law (the W4 re-baseline): the panel never
/// overlaps the anchor field — below with the space-1 gap, or flipped
/// above with the gap.
fn assert_quick_list_placement_law(panel_y: f32, anchor_y: f32, anchor_h: f32) {
    let below = panel_y >= anchor_y + anchor_h;
    let above = panel_y <= anchor_y - 4.0;
    assert!(
        below || above,
        "the panel is placed by the law, non-overlapping: \
         panel-y={panel_y:?} anchor-y={anchor_y:?} anchor-h={anchor_h:?}",
    );
}

/// Invokes the `index`th quick-times chevron in the track form (the
/// two fields mount side-by-side; the a11y order is the form order).
fn open_track_field_chevron(harness: &Harness, index: usize) {
    let chevrons = harness.driver.find_all_by_label("Quick times");
    assert!(
        chevrons.len() >= 2,
        "the track form mounts both time fields"
    );
    chevrons
        .into_iter()
        .nth(index)
        .expect("the field's chevron renders")
        .invoke_default_action();
}
#[test]
fn the_track_form_quick_lists_open_per_field_and_dismiss() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::NavFocusDown,
        );
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::TaskEdit,
        );
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().track_entries_open);
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_track_form_open());
        // The start field (site 2): opens its own list seeded
        // unfiltered, placed by the placement law — below the
        // anchor when the anchor-to-status span fits, else flipped
        // above with the gap (the recorded W4 re-baseline: the
        // entries panel anchors off the widget-encapsulated
        // tracked-row button, whose realized position sits deeper
        // in the default-size window, so this fixture's field
        // takes the flip leg where the old partial-layout snapshot
        // took the below leg).
        open_track_field_chevron(&*harness, 0);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        {
            let (open, panel_x, panel_y, anchor_x, anchor_y, anchor_h, anchor_w) =
                quick_list_facts(harness.handle.window());
            assert!(open, "the start chevron opened the list");
            assert_anchor_is_the_field(
                harness,
                "Start",
                (anchor_x, anchor_y, anchor_w, anchor_h),
                "track-form start",
            );
            assert_quick_list_placement_law(panel_y, anchor_y, anchor_h);
            assert!(
                (panel_x - anchor_x).abs() < 1.0,
                "the start panel aligns with its own anchor (panel-x={panel_x:?} anchor-x={anchor_x:?})",
            );
        }
        assert_eq!(
            harness
                .handle
                .window()
                .get_track_form_start_slots()
                .row_count(),
            96,
            "the start list seeds the full grid"
        );
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        assert!(
            !quick_list_facts(harness.handle.window()).0,
            "the outside click dismissed the start list"
        );
        assert!(
            harness.handle.window().get_track_form_open(),
            "the form survived the dismissal"
        );

        // The end field: the same grammar, its own list — same anchor
        // y, a different anchor x, so the anchor-is-the-field pin
        // proves the facts follow THIS field's rect (the per-field
        // open bits select the content).
        open_track_field_chevron(&*harness, 1);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        {
            let (open, panel_x, panel_y, anchor_x, anchor_y, anchor_h, anchor_w) =
                quick_list_facts(harness.handle.window());
            assert!(open, "the end chevron opened the list");
            assert_anchor_is_the_field(
                harness,
                "End",
                (anchor_x, anchor_y, anchor_w, anchor_h),
                "track-form end",
            );
            assert!(
                (panel_x - anchor_x).abs() < 1.0,
                "the end panel aligns with its own anchor (panel-x={panel_x:?} anchor-x={anchor_x:?})",
            );
            assert_quick_list_placement_law(panel_y, anchor_y, anchor_h);
        }
        assert_eq!(
            harness
                .handle
                .window()
                .get_track_form_end_slots()
                .row_count(),
            96,
            "the end list seeds the full grid"
        );
    });
}

/// Delivers a raw pointer click to the `index`th quick-times chevron
/// in the track form (real hit-testing — unlike `invoke_default_action`,
/// a stray underlay above the panel swallows this click).
fn click_track_field_chevron(harness: &mut Harness, index: usize) {
    let (cx, cy) = {
        let chevrons = harness.driver.find_all_by_label("Quick times");
        assert!(
            chevrons.len() >= 2,
            "the track form mounts both time fields"
        );
        let chevron = chevrons
            .into_iter()
            .nth(index)
            .expect("the field's chevron renders");
        support::driver::centre(&chevron)
    };
    harness.driver.click_at(cx, cy);
}

/// The no-underlay world's one-click law over the track form (M3b
/// B2c, the ruled C-4 face's P3 instance): with the start field's
/// list open, a raw pointer click on the END field's chevron reaches
/// it in ONE click — the end list opens and the composition's XOR
/// closes the start's (the stage-A two-click path through the
/// window-level flyout's underlay is retired: no second underlay sits
/// between the panel's own controls and the pointer any more).
#[test]
fn the_track_form_sibling_field_opens_one_click_under_an_open_list() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::NavFocusDown,
        );
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::TaskEdit,
        );
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().track_entries_open);
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_track_form_open());

        // The start list open over the form.
        click_track_field_chevron(&mut *harness, 0);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            quick_list_facts(harness.handle.window()).0,
            "the start chevron opened the list"
        );

        // ONE raw pointer click on the end field's chevron: the end
        // list opens (its anchor is the end field's rect) and only
        // the start's list closed (the composition's XOR — one list
        // over the form at a time).
        let dead_point = {
            let cal = harness
                .driver
                .find_by_label("Calendar")
                .expect("the calendar toggle mounts");
            let pos = cal.absolute_position();
            let size = cal.size();
            (pos.x + size.width + 6.0, pos.y + size.height / 2.0)
        };
        click_track_field_chevron(&mut *harness, 1);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        {
            let (open, _panel_x, _panel_y, anchor_x, anchor_y, anchor_h, anchor_w) =
                quick_list_facts(harness.handle.window());
            assert!(
                open,
                "the end chevron opened its list in one click (the \
                 no-underlay law — the open list's panel swallows \
                 nothing)"
            );
            assert_anchor_is_the_field(
                harness,
                "End",
                (anchor_x, anchor_y, anchor_w, anchor_h),
                "track-form end",
            );
        }

        // ONE raw pointer click back on the start field's chevron:
        // switching back must re-open start immediately (the XOR
        // cleared start's widget-local toggle when end opened; a
        // stale `open = true` would toggle start to false and close
        // everything instead).
        click_track_field_chevron(&mut *harness, 0);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        {
            let (open, _panel_x, _panel_y, anchor_x, anchor_y, anchor_h, anchor_w) =
                quick_list_facts(harness.handle.window());
            assert!(
                open,
                "switching back to the start chevron opens the start list \
                 in one click (the sibling XOR cleared start's toggle)"
            );
            assert_anchor_is_the_field(
                harness,
                "Start",
                (anchor_x, anchor_y, anchor_w, anchor_h),
                "track-form start",
            );
        }

        // Dead-space click on the track panel (C-4(a)): closes ONLY
        // the quick list — the form and entries overlay stay open.
        harness.driver.click_at(dead_point.0, dead_point.1);
        harness.driver.advance_time(0);
        assert!(
            !quick_list_facts(harness.handle.window()).0,
            "a dead-space click on the track panel closes the open quick list"
        );
        assert!(
            harness.handle.window().get_track_form_open(),
            "the track form survives the quick list's dead-space dismissal"
        );
    });
}

/// Lifecycle cleanup on the track form (M3b B2c): retiring the form
/// back to the entries list while a quick list is open unmounts the
/// `TimeField`s inside `if (root.form-open)` while the parent
/// `TrackEntriesPanel` stays mounted on the entries list. The
/// composition's `start-quick-open` / `end-quick-open` bits must drop
/// with `form-open` so `QuickListFlyout` never stays stuck painted over
/// the list or leaks into the next form open.
#[test]
fn the_track_form_retirement_unmounts_an_open_quick_list() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::NavFocusDown,
        );
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::TaskEdit,
        );
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().track_entries_open);
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_track_form_open());

        // Open the start field's quick list via real pointer click.
        click_track_field_chevron(&mut *harness, 0);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            quick_list_facts(harness.handle.window()).0,
            "the start chevron opened the list"
        );
        assert!(
            !harness
                .driver
                .find_all_by_id("QuickListFlyout::flyout-row")
                .is_empty(),
            "the quick-list flyout rows mount while open"
        );

        // Retire the form level back to the entries list while the
        // quick list is open (`retire_levels` clears
        // `TimeFieldFacts.open` and `track-form-open` drops to false
        // in the same pass, unmounting the `TimeField`s before their
        // `changed fact-open` watcher can run).
        harness
            .handle
            .dispatch_action(ActionId::TaskTrackEntryDismiss);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_track_form_open(),
            "retiring the form returned the panel to the entries list"
        );
        assert!(
            harness.handle.window().get_task_model().track_entries_open,
            "the parent entries overlay stayed mounted"
        );
        assert!(
            !quick_list_facts(harness.handle.window()).0,
            "retire_levels cleared TimeFieldFacts.open"
        );
        assert!(
            harness
                .driver
                .find_all_by_id("QuickListFlyout::flyout-row")
                .is_empty(),
            "retiring the track form unmounts the open QuickListFlyout \
             (never leaves start-quick-open stuck true over the entries list)"
        );

        // Re-opening the form must start clean (no stale quick list).
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness
                .driver
                .find_all_by_id("QuickListFlyout::flyout-row")
                .is_empty(),
            "re-opening the track form starts with the quick list closed"
        );
    });
}

/// The timer setter's C-4(a) dead-space ladder (M3b B2c): with the
/// setter's quick list open, a click on the setter panel's own dead
/// space closes ONLY the quick list (the host's routed knob; the
/// setter stays open); a subsequent outside click closes the setter.
#[test]
fn the_setter_deadspace_click_closes_only_the_quick_list() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_setter(&mut *harness);
        assert!(harness.handle.window().get_timer_setter_open());

        // Capture a dead-space point INSIDE the setter panel (the
        // non-button region labelled "Set a timer" — NOT the Today
        // header opener button that shares the label — after the
        // layout settle pass). Assert the point genuinely lies inside
        // the panel by clicking it with the quick list closed: panel
        // dead space absorbs and leaves the setter open (an underlay
        // point would close the setter).
        harness.driver.advance_time(0);
        harness.driver.hover_at(1.0, 99_999.0);
        harness.driver.advance_time(0);
        let dead_point = {
            let panel = harness
                .driver
                .find_all_by_label("Set a timer")
                .into_iter()
                .find(|e| !e.is_accessible_button())
                .expect("the setter panel region mounts");
            let pos = panel.absolute_position();
            let size = panel.size();
            assert!(
                size.width > 100.0 && size.height > 100.0,
                "the setter panel region laid out ({size:?})"
            );
            (pos.x + size.width - 4.0, pos.y + 4.0)
        };
        harness.driver.click_at(dead_point.0, dead_point.1);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "dead_point lies inside the setter panel (absorbs when no \
             child is open, never hits the underlay)"
        );

        harness
            .driver
            .find_by_label("Quick times")
            .expect("the setter's chevron renders")
            .invoke_default_action();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            quick_list_facts(harness.handle.window()).0,
            "the setter's chevron opened the quick list"
        );

        // Dead-space click inside the setter panel: closes ONLY the
        // quick list (the setter stays open).
        harness.driver.click_at(dead_point.0, dead_point.1);
        harness.driver.advance_time(0);
        assert!(
            !quick_list_facts(harness.handle.window()).0,
            "a dead-space click on the setter panel closes the quick list"
        );
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "the setter survives the quick list's dead-space dismissal"
        );

        // Outside click now closes the setter itself.
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the outside click closes the setter once its child is gone"
        );
    });
}

/// A dead-space point on the mounted `DatePicker` panel: the caption
/// midpoint between Previous month and Next month (non-interactive
/// `RoleText`, sits above the `TimeField` and above the quick list),
/// asserted to lie strictly inside the picker's Calendar grid rect.
fn picker_dead_space_point(harness: &Harness) -> (f32, f32) {
    let grid = harness
        .driver
        .find_by_label("Calendar grid")
        .expect("calendar grid renders");
    let g_pos = grid.absolute_position();
    let g_size = grid.size();
    let prev = harness
        .driver
        .find_by_label("Previous month")
        .expect("previous month button renders");
    let next = harness
        .driver
        .find_by_label("Next month")
        .expect("next month button renders");
    let p_pos = prev.absolute_position();
    let p_size = prev.size();
    let n_pos = next.absolute_position();
    let pt = (
        (p_pos.x + p_size.width + n_pos.x) / 2.0,
        p_pos.y + p_size.height / 2.0,
    );
    assert!(
        pt.0 >= g_pos.x
            && pt.0 <= g_pos.x + g_size.width
            && pt.1 >= g_pos.y
            && pt.1 <= g_pos.y + g_size.height,
        "picker_dead_point {pt:?} lies inside the picker panel"
    );
    pt
}

/// The editor unit's depth-three C-4(a) ladder on the live `AppWindow`
/// (M3b B2c, #1822): editor host → picker child → quick-list
/// grandchild. A click on the picker panel's dead space closes ONLY
/// the quick list (the picker's #1822 grandchild knob — never closes
/// the picker and never settles the editor). Outside clicks on the
/// grandparent host's underlay step down one level per click: quick
/// list → picker → editor settle.
#[test]
fn the_editor_grandchild_quick_list_ladder_closes_topmost_only() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().due_open);
        assert!(harness.handle.window().get_task_model().date_picker_open);

        let picker_dead_point = picker_dead_space_point(harness);

        // Open the picker's quick-list grandchild.
        harness.driver.click_by_label("Quick times");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            quick_list_facts(harness.handle.window()).0,
            "the picker's chevron opened the quick-list grandchild"
        );
        assert!(harness.handle.window().get_task_model().date_picker_open);
        assert!(harness.handle.window().get_task_model().due_open);

        // Click on the PICKER's dead space (#1822): closes ONLY the
        // quick-list grandchild; both picker and editor survive.
        harness
            .driver
            .click_at(picker_dead_point.0, picker_dead_point.1);
        harness.driver.advance_time(0);
        assert!(
            !quick_list_facts(harness.handle.window()).0,
            "a picker dead-space click closes the quick-list grandchild"
        );
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the picker survives the grandchild's dead-space dismissal (#1822)"
        );
        assert!(
            harness.handle.window().get_task_model().due_open,
            "the editor survives the grandchild's dead-space dismissal"
        );

        // Second click on the SAME picker dead-space point now that
        // the grandchild is gone: the conditional #1822 deadspace
        // layer unmounted, so the click falls through to the
        // grandparent's underlay and closes ONLY the picker (the
        // editor stays armed).
        harness
            .driver
            .click_at(picker_dead_point.0, picker_dead_point.1);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().date_picker_open,
            "with the grandchild closed, the second picker dead-space \
             click falls through and closes the picker"
        );
        assert!(
            harness.handle.window().get_task_model().due_open,
            "the editor stays armed after the picker closes"
        );

        // Re-open picker + quick list and step down the full 3-level
        // outside-click ladder: quick list → picker → editor settle.
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        harness.driver.click_by_label("Quick times");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(quick_list_facts(harness.handle.window()).0);

        // Outside click 1: closes ONLY the quick list.
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        assert!(
            !quick_list_facts(harness.handle.window()).0,
            "outside click 1 closes the quick list"
        );
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "outside click 1 leaves the picker open"
        );
        assert!(
            harness.handle.window().get_task_model().due_open,
            "outside click 1 leaves the editor open"
        );

        // Outside click 2: closes ONLY the picker.
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().date_picker_open,
            "outside click 2 closes the picker"
        );
        assert!(
            harness.handle.window().get_task_model().due_open,
            "outside click 2 leaves the editor open"
        );

        // Outside click 3: settles the editor.
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "outside click 3 settles the editor"
        );
    });
}

// ---- round 5 chunk 4 (F19): the segmented and slider keyboard paths ------

/// F19a — a focused segment activates on bare Return and Space, once
/// per stroke, through the same `picked` seam pointer and AT use; a
/// disabled segment swallows the stroke.
#[test]
fn segments_activate_on_return_and_space() {
    use taskboard_ui_slint::keymap::Preset;
    use taskboard_ui_slint::requests::UiRequest;
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        harness.driver.set_window_size(1000, 6000);

        tab_to(&mut *harness, "Standalone");
        harness.stroke(parse("Return").expect("Return"));
        harness.driver.advance_time(0);
        assert!(
            harness.drain_requests().is_empty(),
            "a disabled segment swallows the pick"
        );

        tab_to(&mut *harness, "Emacs");
        harness.stroke(parse("Return").expect("Return"));
        harness.driver.advance_time(0);
        let requests = harness.drain_requests();
        assert!(
            matches!(
                requests.as_slice(),
                [UiRequest::SetKeymapPreset {
                    preset: Preset::Emacs,
                    ..
                }]
            ),
            "Return picks the focused segment exactly once: {requests:?}"
        );
        // Settle the busy machine: a dropped reply ends the op.
        drop(requests);
        harness.handle.drain_setting_replies();

        tab_to(&mut *harness, "Vi");
        harness.stroke(parse("Space").expect("Space"));
        harness.driver.advance_time(0);
        let requests = harness.drain_requests();
        assert!(
            matches!(
                requests.as_slice(),
                [UiRequest::SetKeymapPreset {
                    preset: Preset::Vi,
                    ..
                }]
            ),
            "Space picks the focused segment exactly once: {requests:?}"
        );
    });
}

/// F19b — the slider steps from the keyboard with the r4 D38
/// ceremony: strokes preview widget-internally (no request, no theme
/// move), the release commits once, a stray release commits nothing,
/// and Tab-ing away mid-gesture commits once.
#[test]
#[allow(clippy::too_many_lines)] // the stroke ladder is one flat walk
fn the_slider_steps_from_the_keyboard_and_commits_on_release() {
    use taskboard_ui_slint::requests::UiRequest;
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        harness.driver.set_window_size(1000, 6000);
        let scale = |harness: &Harness| {
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::Theme>()
                .get_base_scale()
        };
        let committed = |requests: &[UiRequest]| -> Vec<f64> {
            requests
                .iter()
                .filter_map(|request| match request {
                    UiRequest::SetScale { scale, .. } => Some(*scale),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(scale(&*harness), 1.0);

        tab_to(&mut *harness, "Scale slider");
        let right = parse("Right").expect("Right");
        for _ in 0..2 {
            harness.stroke(right);
            harness.driver.advance_time(0);
        }
        assert!(
            harness.drain_requests().is_empty(),
            "no request mid-gesture"
        );
        assert_eq!(scale(&*harness), 1.0, "the theme holds until release");

        harness.driver.release_stroke(right);
        harness.driver.advance_time(0);
        let requests = harness.drain_requests();
        let scales = committed(&requests);
        assert_eq!(scales.len(), 1, "one commit per gesture: {requests:?}");
        assert!((scales[0] - 1.2).abs() < 1e-3, "two ticks up");
        for request in requests {
            if let UiRequest::SetScale { reply, .. } = request {
                reply.send(Ok(())).expect("the reply lane is alive");
            }
        }
        harness.handle.drain_setting_replies();

        harness.driver.release_stroke(right);
        harness.driver.advance_time(0);
        assert!(
            committed(&harness.drain_requests()).is_empty(),
            "a release without a stroke commits nothing"
        );

        harness.stroke(parse("Left").expect("Left"));
        harness.driver.advance_time(0);
        harness.stroke(parse("Tab").expect("Tab"));
        harness.driver.advance_time(0);
        let requests = harness.drain_requests();
        let scales = committed(&requests);
        assert_eq!(scales.len(), 1, "focus loss commits the pending gesture");
        assert!((scales[0] - 1.1).abs() < 1e-3, "one tick down from 1.2");
        for request in requests {
            if let UiRequest::SetScale { reply, .. } = request {
                reply.send(Ok(())).expect("the reply lane is alive");
            }
        }
        harness.handle.drain_setting_replies();

        // A refused commit reverts the thumb; the next gesture
        // steps from the reverted value, not the refused one.
        tab_to(&mut *harness, "Scale slider");
        harness.stroke(right);
        harness.driver.advance_time(0);
        harness.driver.release_stroke(right);
        harness.driver.advance_time(0);
        for request in harness.drain_requests() {
            if let UiRequest::SetScale { reply, .. } = request {
                reply
                    .send(Err(
                        taskboard_ui_slint::requests::SettingsError::StoreFailed,
                    ))
                    .expect("the reply lane is alive");
            }
        }
        harness.handle.drain_setting_replies();
        harness.driver.advance_time(0);
        let left = parse("Left").expect("Left");
        harness.stroke(left);
        harness.driver.advance_time(0);
        harness.driver.release_stroke(left);
        harness.driver.advance_time(0);
        let scales = committed(&harness.drain_requests());
        assert_eq!(scales.len(), 1, "one commit per gesture");
        assert!(
            (scales[0] - 1.0).abs() < 1e-3,
            "one tick down from the reverted 1.1, got {}",
            scales[0]
        );
    });
}

/// The ring-coloured pixel count inside `rect` (a channel delta < 24
/// from `Semantic.focus-ring` counts as ring ink).
fn ring_ink(harness: &mut Harness, rect: (f32, f32, f32, f32)) -> u32 {
    let ring = harness
        .handle
        .window()
        .global::<taskboard_ui_slint::Semantic>()
        .get_focus_ring();
    let image = harness.driver.snapshot();
    let (x, y, width, height) = rect;
    let mut count = 0;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // UI px
    for row in (y as u32)..((y + height) as u32).min(image.height) {
        for col in (x as u32)..((x + width) as u32).min(image.width) {
            let i = (row as usize * image.width as usize + col as usize) * 4;
            let near = [ring.red(), ring.green(), ring.blue()]
                .iter()
                .zip(&image.data[i..i + 3])
                .all(|(a, b)| a.abs_diff(*b) < 24);
            if near {
                count += 1;
            }
        }
    }
    count
}

/// F19 "visibly focused" — a focused segment, the slider, and Sign in
/// each carry ring ink, and strictly more than the same rect once the
/// walk moves on (a floor-vs-floor comparison, never a ceiling).
#[test]
fn focused_settings_controls_render_the_ring() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        harness.driver.set_window_size(1000, 6000);
        harness.driver.advance_time(0);
        for label in ["Emacs", "Scale slider", "Sign in"] {
            tab_to(&mut *harness, label);
            let rect = harness.driver.focused_rect().expect("a stop holds focus");
            let focused = ring_ink(&mut *harness, rect);
            harness.stroke(parse("Tab").expect("tab"));
            harness.driver.advance_time(0);
            let unfocused = ring_ink(&mut *harness, rect);
            assert!(
                focused >= 40 && focused > unfocused,
                "{label}: focused ring ink {focused} vs unfocused {unfocused}"
            );
        }
    });
}
