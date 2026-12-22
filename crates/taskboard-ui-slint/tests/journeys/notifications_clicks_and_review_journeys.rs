// SPDX-License-Identifier: AGPL-3.0-only

//! Tracking chip/badge, notification/alarm rows, right-click outside, body/ghost clicks, tooltip survival, tracker kind, review surface, entries overlay, and bar dropdown journeys.

use crate::journeys_support::{
    bar_facts, click_field_centre, current_view, journal_ledger_state, keyboard, local_midnight,
    press_preset, raw_key, rotation_settings, state_board, tooltip_state,
};
use crate::support;
use chrono::TimeDelta;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{DriverOptions, JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::{
    AppState, Rating, ReflectionAttributes, ReflectionEntry, ReflectionId, ReviewCadence,
    StateCommand, TaskId,
};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{UiSettings, View};

// -- DR-5/4: the tracking affordances (issue #489) -----------------------

/// DR-5/4 — the chip: the open entry names itself (title snapshot +
/// elapsed) on desktop WITH the stop affordance, whose click routes
/// the exact payload-free `StopTracking`; a closed-only state hides
/// the chip. The kiosk leg pins D-T16's gate: the display STAYS (the
/// appliance shows what is being worked on), the action empties — a
/// hidden chip on kiosk is the stage-3 blocking finding.
#[test]
fn the_tracking_chip_renders_and_the_kiosk_gate_empties_only_the_action() {
    let (_fixture, state) = fixture::golden_state();
    // The seeded entry (D-TU12) is the chip's input; a closed-only
    // variant for the hidden leg.
    let mut closed_only = state.clone();
    closed_only.tracking.entries.clear();
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            // Desktop: chip + action visible, text present (presence,
            // never content — AGENTS §5).
            let mut harness = Harness::mount(SlintDriver::default(), state);
            assert!(harness.handle.window().get_tracking_chip_visible());
            assert!(harness.handle.window().get_tracking_chip_action_visible());
            assert!(
                !harness.handle.window().get_tracking_chip().is_empty(),
                "the chip names the open entry"
            );

            // The stop affordance routes the exact command (the seam
            // invoked directly — the testing backend exposes no a11y
            // node for a TouchArea control, so a labelled click cannot
            // address it; the gate's render arm is the `if` over the
            // property pinned below).
            harness.handle.window().invoke_tracking_chip_stop_clicked();
            harness.assert_commands(&[taskboard_domain::StateCommand::StopTracking]);

            // Closed-only: no chip, no action.
            drop(harness);
            let harness = Harness::mount(SlintDriver::default(), closed_only);
            assert!(!harness.handle.window().get_tracking_chip_visible());
            assert!(!harness.handle.window().get_tracking_chip_action_visible());

            // Kiosk: the display STAYS, the action empties.
            drop(harness);
            let (_fixture, kiosk_state) = fixture::golden_state();
            let harness = Harness::mount_with_settings(
                SlintDriver::default(),
                kiosk_state,
                taskboard_ui_slint::UiSettings {
                    kiosk: true,
                    ..taskboard_ui_slint::UiSettings::default()
                },
            );
            assert!(
                harness.handle.window().get_tracking_chip_visible(),
                "the kiosk appliance still shows what is being worked on"
            );
            assert!(
                !harness.handle.window().get_tracking_chip().is_empty(),
                "the kiosk chip carries the title and elapsed"
            );
            assert!(
                !harness.handle.window().get_tracking_chip_action_visible(),
                "the gate empties the action, not the display"
            );
        },
    );
}

/// DR-5/4 (D-TU3) — the badge rides the decorations slot: exactly one
/// card on the board carries the tracking decoration, the open
/// entry's card; the ghost and compact collapsing ride the existing
/// slot semantics, never re-derived here.
#[test]
fn the_tracking_badge_rides_only_the_open_entrys_card() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        let board = harness.handle.window().get_board_model();
        let mut badged: Vec<(usize, usize)> = Vec::new();
        for column in 0..board.stacks.row_count() {
            let tasks = board.stacks.row_data(column).expect("column").tasks;
            for row in 0..tasks.row_count() {
                let card = tasks.row_data(row).expect("card");
                let mut decorations = Vec::new();
                for index in 0..card.decorations.row_count() {
                    decorations.push(card.decorations.row_data(index).expect("decoration"));
                }
                if decorations.iter().any(|decoration| {
                    decoration.kind == taskboard_ui_slint::DecorationKind::Tracking
                }) {
                    badged.push((column, row));
                }
            }
        }
        assert_eq!(
            badged,
            vec![(0, 1)],
            "exactly the open entry's card badges (stack a, order 1)"
        );
    });
}

/// DR-5/4 (D-TU7) — the notification Start Task seam: exactly one
/// command leaves the UI, the exact `StartTracking { task }` — the
/// implicit dismissal lives planner-side, so a `DismissReminder`
/// alongside would be the blocking duplicate. A stale index and an
/// alarm row degrade to zero commands.
#[test]
fn the_notification_start_task_dispatches_exactly_one_command() {
    let (fixture, mut state) = fixture::golden_state();
    let due = chrono::Utc::now() - TimeDelta::minutes(5);
    fixture::deliver_task_notification(&mut state, fixture.task1, due);
    support::harness::run_journey(state, move |harness| {
        let window = harness.handle.window();

        // The task row renders the affordance (the anchor table).
        let rows = window.get_notification_model();
        assert_eq!(rows.row_count(), 1);
        assert!(rows.row_data(0).expect("row").can_track_start);

        // The seam dispatches exactly one command.
        window.invoke_notification_track_start_clicked(0);
        harness.assert_commands(&[taskboard_domain::StateCommand::StartTracking {
            task: fixture.task1,
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
        }]);

        // A stale index degrades to a no-op.
        harness
            .handle
            .window()
            .invoke_notification_track_start_clicked(999);
        harness.assert_commands(&[]);
    });
}

/// DR-5/4 (D-TU7) — the anchor table at the seam: an alarm-anchored
/// row never offers Start Task and its seam dispatches nothing.
#[test]
fn the_alarm_row_never_offers_start_task() {
    let (_fixture, mut state) = fixture::golden_state();
    let fired_at = chrono::Utc::now() - TimeDelta::minutes(1);
    let alarm = fixture::add_alarm(&mut state, "tea", fired_at);
    fixture::deliver_alarm(&mut state, alarm, fired_at);
    support::harness::run_journey(state, move |harness| {
        let rows = harness.handle.window().get_notification_model();
        assert_eq!(rows.row_count(), 1, "the awaiting alarm renders");
        assert!(
            !rows.row_data(0).expect("row").can_track_start,
            "an Adhoc row never renders Start Task"
        );
        drop(rows);
        harness
            .handle
            .window()
            .invoke_notification_track_start_clicked(0);
        harness.assert_commands(&[]);
    });
}

/// DR-5/4 (D-TU6) — the detail button carries exactly one verb per
/// subject: Start for the untracked subject, Stop for the subject
/// holding the open entry (no done-gate in the UI — R-8 is the
/// engine's).
#[test]
fn the_detail_button_carries_one_verb_per_subject() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // The first card (task-0, untracked): Start only.
        harness.press(ActionId::NavFirstItem);
        harness.press(ActionId::TaskEdit);
        let model = harness.handle.window().get_task_model();
        assert!(model.can_track_start && !model.can_track_stop);

        // The tracked subject: Stop only.
        harness.press(ActionId::NavFocusBoard);
        harness.press(ActionId::NavFocusDown);
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 1)),
            "the walk reaches the tracked card"
        );
        harness.press(ActionId::TaskEdit);
        let model = harness.handle.window().get_task_model();
        assert!(!model.can_track_start && model.can_track_stop);
    });
}

/// DR-3/3 — the awaiting pointer: a delivered (fired ∧ ¬dismissed)
/// alarm renders exactly one surface row (Cancel, no Mark Done) and
/// counts in the section's pointer badge; the dismissal removes both
/// by derivation.
#[test]
fn the_awaiting_alarm_renders_then_dismisses() {
    let (_fixture, mut state) = fixture::golden_state();
    let fired_at = chrono::Utc::now() - TimeDelta::minutes(1);
    let alarm = fixture::add_alarm(&mut state, "tea", fired_at);
    fixture::deliver_alarm(&mut state, alarm, fired_at);
    let state = state;
    support::harness::run_journey(state, move |harness| {
        assert_eq!(
            harness.handle.window().get_notification_model().row_count(),
            1
        );
        assert_eq!(harness.handle.window().get_timers_awaiting(), 1);
        // Awaiting rows stay out of the active section (one
        // source of truth — D-I7).
        assert_eq!(harness.handle.window().get_timers_model().row_count(), 0);
        // The alarm row grew the Cancel affordance (D-P11).
        assert!(harness.driver.find_by_label("Cancel timer").is_some());

        harness.driver.click_by_label("Dismiss notification");
        match harness.engine.drain().as_slice() {
            [
                StateCommand::DismissReminder {
                    reminder,
                    occurrence,
                },
            ] => {
                assert_eq!(*reminder, taskboard_domain::ReminderRef::Adhoc(alarm));
                assert_eq!(*occurrence, fired_at);
            }
            other => panic!("the dismissal reached the boundary, got {other:?}"),
        }
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.handle.window().get_notification_model().row_count(),
            0
        );
        assert_eq!(harness.handle.window().get_timers_awaiting(), 0);
        assert!(harness.driver.find_by_label("Cancel timer").is_none());
    });
}

/// DR-3/3 — the row-template repair must not shrink the task side: a
/// task-anchored awaiting row keeps all four task-shaped affordances
/// (Done, Snooze, Mute — plus Dismiss) and grows no Cancel.
#[test]
fn a_task_notification_row_keeps_all_four_buttons() {
    let (golden, mut state) = fixture::golden_state();
    let due = chrono::Utc::now() - TimeDelta::minutes(5);
    fixture::deliver_task_notification(&mut state, golden.task1, due);
    let state = state;
    support::harness::run_journey(state, move |harness| {
        assert_eq!(
            harness.handle.window().get_notification_model().row_count(),
            1
        );
        let row = harness
            .handle
            .window()
            .get_notification_model()
            .row_data(0)
            .expect("the surface's single row");
        assert!(row.can_done);
        assert!(row.can_mute);
        assert!(!row.can_cancel);
        assert!(harness.driver.find_by_label("Mark task done").is_some());
        assert!(harness.driver.find_by_label("Mute reminders").is_some());
        assert!(harness.driver.find_by_label("Cancel timer").is_none());
    });
}

// ---- R4-F6 (r4 design D2): a right-click outside an open overlay
// closes it — every full-window dismissal layer carries the same
// right-down arm the left-click `clicked` seam already has.

/// The menu layer: a right-press off the panel dismisses, typed via
/// `KeyboardState.menu-open` (the outside-left-click journey's twin).
#[test]
fn a_right_press_outside_dismisses_the_menu() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());
        harness.driver.right_press_at(10.0, 450.0);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the right-down closed the menu"
        );
    });
}

/// The palette layer: the typed `palette-open` bit falls on a
/// right-press in the corner (the centered panel never reaches it).
#[test]
fn a_right_press_outside_dismisses_the_palette() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::PaletteSearch);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_palette_open());
        harness.driver.right_press_at(990.0, 890.0);
        assert!(
            !harness.handle.window().get_palette_open(),
            "the right-down closed the palette"
        );
    });
}

/// The capture layer: the typed `capture-open` bit falls on a
/// right-press in the corner (the centered modal never reaches it).
#[test]
fn a_right_press_outside_dismisses_the_capture_overlay() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_capture_open());
        harness.driver.right_press_at(990.0, 890.0);
        assert!(
            !harness.handle.window().get_capture_open(),
            "the right-down closed the capture overlay"
        );
    });
}

/// The date-picker layer: the typed `date-picker-open` bit falls on a
/// right-press far from the anchored panel.
#[test]
fn a_right_press_outside_dismisses_the_date_picker() {
    let (fixture, mut state) = fixture::journey_state();
    let due = local_midnight(2030, 1, 30);
    state
        .tasks
        .get_mut(&fixture.task0)
        .expect("fixture task")
        .duedate = Some(due);
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        harness.driver.set_window_size(1000, 900);
        harness.driver.right_press_at(990.0, 890.0);
        assert!(
            !harness.handle.window().get_task_model().date_picker_open,
            "the right-down closed the picker"
        );
    });
}

/// The guard half of D2: the dismissal layer eats the right-press —
/// the menu closes AND no context menu opens behind it (the layer is
/// hit-tested before every context seam beneath it). The press lands
/// on stack a's bare body (well below the cards, and left of the
/// right-aligned menu panel, which keeps absorbing its own hits).
#[test]
fn a_right_press_on_the_bare_board_closes_the_menu_and_opens_nothing() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let header = harness
            .driver
            .find_all_by_label("a")
            .into_iter()
            .find(support::driver::Element::is_accessible_button)
            .expect("the stack-a header button is present");
        let pos = header.absolute_position();
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());
        #[allow(clippy::cast_precision_loss)]
        let bare_x = pos.x + 10.0;
        harness.driver.right_press_at(bare_x, 700.0);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the layer's right-down closed the menu"
        );
        assert!(
            !keyboard(&*harness).get_menu_pointer_anchored(),
            "no context menu opened behind the dismissal"
        );
    });
}

// ---- R4-F7 (r4 design D3): a left-click on a column's bare body
// selects the stack — the body seam's left-click twin of the header.

/// The empty stack: a left-click on its bare body selects it — the
/// exact state the header journey pins (selected stack moved to the
/// clicked column).
#[test]
fn a_body_left_click_on_an_empty_stack_selects_it() {
    let (fixture, mut state) = fixture::golden_state();
    let stack_b = fixture.stack_b;
    state.tasks.retain(|_, task| task.stack != stack_b);
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 800);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            -1,
            "a fresh mount pushes no selection"
        );
        let header = harness
            .driver
            .find_all_by_label("b")
            .into_iter()
            .find(support::driver::Element::is_accessible_button)
            .expect("the stack-b header button is present");
        let pos = header.absolute_position();
        let size = header.size();
        #[allow(clippy::cast_precision_loss)]
        let (x, y) = (pos.x + size.width / 2.0, pos.y + size.height * 3.0);
        harness.driver.click_at(x, y);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            1,
            "the body click selected stack b"
        );
    });
}

/// The populated stack: a click below the last card (the pass-through
/// region) selects the stack and focuses its first card.
#[test]
fn a_body_left_click_below_the_last_card_selects_and_focuses() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 800);
        let header = harness
            .driver
            .find_all_by_label("b")
            .into_iter()
            .find(support::driver::Element::is_accessible_button)
            .expect("the stack-b header button is present");
        let pos = header.absolute_position();
        #[allow(clippy::cast_precision_loss)]
        let (x, y) = (pos.x + 10.0, pos.y + 250.0);
        harness.driver.click_at(x, y);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            1,
            "the below-last-card click selected stack b"
        );
        assert_eq!(
            harness.emphasized_card(),
            Some((1, 0)),
            "the stack's first card is focused"
        );
    });
}

// ---- R4-F8 (r4 design D4): one physical click on a column's
// Add-task ghost opens the create field in THAT column and selects it
// — the targeting carried by the effect payload, not by selection
// ordering. The journeys below are the F8 harness: physical
// press+release delivery (`click_at`), never the a11y seam.

fn ghost_centre(harness: &Harness, index: usize) -> (f32, f32) {
    let ghost = harness
        .driver
        .find_all_by_label("Add task")
        .into_iter()
        .nth(index)
        .expect("the column's ghost is present");
    let pos = ghost.absolute_position();
    let size = ghost.size();
    #[allow(clippy::cast_precision_loss)]
    (pos.x + size.width / 2.0, pos.y + size.height / 2.0)
}

/// (a/b) Under `Flow::None`, one physical click on a non-active
/// column's ghost opens the create row in that column and moves the
/// selection there — one click, not two.
#[test]
fn one_ghost_click_opens_the_create_field_in_the_clicked_column() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 800);
        let (x, y) = ghost_centre(&*harness, 1);
        harness.driver.click_at(x, y);
        let stacks = harness.handle.window().get_board_model().stacks;
        assert!(
            stacks.row_data(1).expect("column b").create_open,
            "one click opened the create row in stack b"
        );
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            1,
            "the clicked column is selected"
        );
    });
}

/// (c) Under a foreign flow (a stack rename armed on stack a), the
/// ghost click settles the flow and opens in the clicked column —
/// settle-then-run with no eaten click.
#[test]
fn a_ghost_click_under_a_foreign_flow_settles_and_opens_in_the_clicked_column() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 800);
        // Arm the foreign flow on stack a (the keyboard route).
        harness
            .driver
            .find_all_by_label("a")
            .into_iter()
            .find(support::driver::Element::is_accessible_button)
            .expect("stack a's header")
            .invoke_default_action();
        harness.press(ActionId::StackRename);
        harness.driver.advance_time(0);
        let stacks = harness.handle.window().get_board_model().stacks;
        assert!(
            stacks.row_data(0).expect("column a").rename_open,
            "the rename flow is armed on stack a"
        );
        let (x, y) = ghost_centre(&*harness, 1);
        harness.driver.click_at(x, y);
        let stacks = harness.handle.window().get_board_model().stacks;
        assert!(
            !stacks.row_data(0).expect("column a").rename_open,
            "the foreign flow settled"
        );
        assert!(
            stacks.row_data(1).expect("column b").create_open,
            "the create row opened in the clicked column"
        );
    });
}

/// (d) With another column's create field open and focused, the ghost
/// click settles that flow and opens the clicked column's field.
#[test]
fn a_ghost_click_replaces_another_columns_open_create_field() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 800);
        harness
            .driver
            .find_all_by_label("a")
            .into_iter()
            .find(support::driver::Element::is_accessible_button)
            .expect("stack a's header")
            .invoke_default_action();
        harness.press(ActionId::TaskCreate);
        harness.driver.advance_time(0);
        let stacks = harness.handle.window().get_board_model().stacks;
        assert!(stacks.row_data(0).expect("column a").create_open);
        let (x, y) = ghost_centre(&*harness, 1);
        harness.driver.click_at(x, y);
        let stacks = harness.handle.window().get_board_model().stacks;
        assert!(
            !stacks.row_data(0).expect("column a").create_open,
            "the old create flow settled"
        );
        assert!(
            stacks.row_data(1).expect("column b").create_open,
            "the clicked column's field opened"
        );
    });
}

/// (e) Ctrl+O is unchanged: with no selection the field opens in the
/// first stack; with a selection, in the selected stack.
#[test]
fn task_create_without_a_click_targets_the_selection_chain() {
    let (fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = Harness::mount(SlintDriver::default(), state);
            harness.driver.set_window_size(1000, 800);
            // No selection: the first stack.
            harness.press(ActionId::TaskCreate);
            let stacks = harness.handle.window().get_board_model().stacks;
            assert!(
                stacks.row_data(0).expect("column a").create_open,
                "no selection falls through to the first stack"
            );
            // A fresh mount, selection on stack b: the selected stack.
            let (_fixture, state) = fixture::golden_state();
            let mut harness = Harness::mount(SlintDriver::default(), state);
            harness.driver.set_window_size(1000, 800);
            harness
                .driver
                .find_all_by_label("b")
                .into_iter()
                .find(support::driver::Element::is_accessible_button)
                .expect("stack b's header")
                .invoke_default_action();
            harness.press(ActionId::TaskCreate);
            let stacks = harness.handle.window().get_board_model().stacks;
            assert!(
                stacks.row_data(1).expect("column b").create_open,
                "the selected stack wins"
            );
            let _ = fixture;
        },
    );
}

// -- r4 chunk 4 (D14): the dismiss journeys ------------------------------
//
// The structural walk pins the routing table; these five pin the
// user-facing transitions through the real seams (hover scan, delay
// fire, the production dispatch paths).

/// The F14 repro verbatim: hover a task card, let the delay fire, then
/// activate the focused card into the task view — the tooltip is gone.
/// (Pre-fix: the ghost tip rode the board→task transition.)
#[test]
fn a_tooltip_does_not_survive_activating_the_hovered_task() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        // Arm on the first card (the established hover-scan
        // pattern), and seed the card focus the activation needs.
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let pos = card.absolute_position();
        let size = card.size();
        let mut armed = false;
        let mut y = pos.y + 2.0;
        while y < pos.y + size.height - 2.0 {
            harness.driver.hover_at(pos.x + size.width / 2.0, y);
            harness.driver.advance_time(0);
            if tooltip_state(&*harness).get_pending() {
                armed = true;
                break;
            }
            y += 4.0;
        }
        assert!(armed, "the card hover armed the trigger");
        harness.driver.advance_time(600);
        assert!(
            tooltip_state(&*harness).get_visible(),
            "the tip went visible"
        );

        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        assert_eq!(
            current_view(&*harness),
            View::TaskDetail,
            "the activation mounted the task view"
        );
        let tooltip = tooltip_state(&*harness);
        assert!(
            !tooltip.get_visible() && !tooltip.get_pending() && !tooltip.get_placed(),
            "the activation dismissed the tooltip"
        );
    });
}

/// The inbox jump: a visible tip does not survive `ViewInbox` — the
/// `OpenInbox` effect was missing from the old leaving set entirely.
#[test]
fn a_tooltip_does_not_survive_the_inbox_jump() {
    let (fixture, mut state) = fixture::two_board_state();
    // The Inbox board: the jump's target (the exact-title adoption).
    if let Some(board) = state.boards.get_mut(&fixture.board_two) {
        board.title = "Inbox".to_owned();
    }
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let pos = card.absolute_position();
        let size = card.size();
        harness
            .driver
            .hover_at(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
        harness.driver.advance_time(600);
        assert!(
            tooltip_state(&*harness).get_visible(),
            "the tip went visible"
        );

        // ViewInbox is bound in no preset (the D19 record): the
        // mouse path is the toolbar's inbox chip — a bare
        // TouchArea, so the coordinate click seam drives it.
        let chip = harness
            .driver
            .find_by_label("Go to inbox")
            .expect("the inbox chip is addressable");
        let cpos = chip.absolute_position();
        let csize = chip.size();
        harness
            .driver
            .click_at(cpos.x + csize.width / 2.0, cpos.y + csize.height / 2.0);
        harness.driver.advance_time(0);
        assert_eq!(
            current_view(&*harness),
            View::StackDetail,
            "the inbox jump mounted the stack detail"
        );
        let tooltip = tooltip_state(&*harness);
        assert!(
            !tooltip.get_visible() && !tooltip.get_pending() && !tooltip.get_placed(),
            "the inbox jump dismissed the tooltip"
        );
    });
}

/// The palette invoke: a visible tip armed on the board does not
/// survive the palette's Return-jump across boards —
/// `apply_palette_invoke` lands in the choke point through
/// `InvokeSelected` (the tooltip is armed via the state global: the
/// palette row's own hover geometry is not this journey's seam).
#[test]
fn a_tooltip_does_not_survive_the_palette_invoke() {
    let (fixture, mut state) = fixture::two_board_state();
    let id = TaskId::from_uuid(uuid::Uuid::now_v7());
    let mut needle = state.tasks.values().next().expect("fixture task").clone();
    needle.id = id;
    needle.stack = fixture.stack_c;
    needle.order = 5;
    needle.title = "zebra needle".to_owned();
    state.tasks.insert(id, needle);

    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        // Arm a visible tip while the board view is mounted.
        tooltip_state(&*harness).invoke_hover(
            "armed".into(),
            "".into(),
            slint::ModelRc::default(),
            500.0,
            300.0,
            32.0,
            32.0,
        );
        harness.driver.advance_time(600);
        assert!(
            tooltip_state(&*harness).get_visible(),
            "the tip went visible"
        );

        // The palette round-trip: one unique cross-board hit,
        // Return jumps (the `menu.invoke` → `InvokeSelected` →
        // `apply_palette_invoke` path).
        harness.press(ActionId::PaletteSearch);
        harness.type_text("zebra needle");
        harness.stroke(parse("Return").expect("return"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_board_bar_model().selected,
            1,
            "the jump selected board two"
        );
        let tooltip = tooltip_state(&*harness);
        assert!(
            !tooltip.get_visible() && !tooltip.get_pending() && !tooltip.get_placed(),
            "the palette invoke dismissed the tooltip"
        );
    });
}

/// The ghost: a visible tip on the add-task ghost does not survive
/// the click that opens the create field — the hovered `TouchArea`
/// itself unmounts (the ghost case; the identity tuple does not move).
#[test]
fn a_tooltip_does_not_survive_the_ghost_click() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let ghost = harness
            .driver
            .find_by_label("Add task")
            .expect("the add-task ghost is addressable");
        let pos = ghost.absolute_position();
        let size = ghost.size();
        harness
            .driver
            .hover_at(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
        harness.driver.advance_time(600);
        assert!(
            tooltip_state(&*harness).get_visible(),
            "the tip went visible"
        );

        harness.driver.click_by_label("Add task");
        harness.driver.advance_time(0);
        let tooltip = tooltip_state(&*harness);
        assert!(
            !tooltip.get_visible() && !tooltip.get_pending() && !tooltip.get_placed(),
            "the ghost click dismissed the tooltip"
        );
    });
}

/// The kiosk flip (J-K rider): a visible tip does not survive the
/// rotation's view swap — the flip happens outside `apply_effect`
/// entirely, so it carries its own dismiss.
#[test]
fn a_tooltip_does_not_survive_a_kiosk_flip() {
    let (_fixture, state, _walked) = fixture::today_overdue_state();
    support::harness::run_journey_with_settings(state, rotation_settings(), move |harness| {
        assert_eq!(current_view(&*harness), View::Board);
        // Arm on the first card of the board view.
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let pos = card.absolute_position();
        let size = card.size();
        harness
            .driver
            .hover_at(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
        harness.driver.advance_time(600);
        assert!(
            tooltip_state(&*harness).get_visible(),
            "the tip went visible"
        );

        // The dwell fires the flip (J-K1's boundary: 30 s).
        harness.driver.advance_time(30_000);
        harness.driver.advance_time(0);
        assert_eq!(current_view(&*harness), View::Today, "the flip fired");
        let tooltip = tooltip_state(&*harness);
        assert!(
            !tooltip.get_visible() && !tooltip.get_pending() && !tooltip.get_placed(),
            "the kiosk flip dismissed the tooltip"
        );
    });
}

// ---- the tracker task kind (backlog round 2 chunk 4.2, #492) ---------

/// A tracker fixture: the golden state's task1 kind-marked (the same
/// card the context-menu journey addresses).
fn tracker_journey_state() -> (fixture::Fixture, AppState) {
    let (fixture, mut state) = fixture::journey_state();
    let mut tracker = state.tasks.get(&fixture.task1).expect("task").clone();
    tracker.kind = taskboard_domain::entities::TaskKind::Tracker;
    state.tasks.insert(fixture.task1, tracker);
    (fixture, state)
}

/// U3 — the task-view header checkbox hides for a tracker subject:
/// the detail model's flag passes through the push (the checkbox and
/// its focus/touch scopes mount inside the `if`), and the tracking
/// buttons stay on.
#[test]
fn the_task_view_hides_the_header_checkbox_for_a_tracker() {
    let (_fixture, state) = tracker_journey_state();
    support::harness::run_journey(state, move |harness| {
        // Walk to task1's detail: two item steps, two view steps.
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);
        let model = harness.handle.window().get_task_model();
        assert!(
            !model.can_done,
            "the tracker subject hides the header checkbox"
        );
        assert!(
            !model.done,
            "the tracker is open — the status text stays data-driven"
        );
    });
}

/// U5 — the tracker card's context menu omits the impossible complete
/// verb and offers the kind toggle; invoking the toggle sends the
/// inverted plain kind edit (the context-menu journey's shape).
#[test]
fn the_tracker_context_menu_omits_complete_and_offers_the_toggle() {
    let (fixture, state) = tracker_journey_state();
    support::harness::run_journey(state, move |harness| {
        // The toggle is the Task page's last row: a tall window lets
        // the panel realize every row (the cap is host-pushed).
        harness.driver.set_window_size(1000, 1800);
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());

        let entries = keyboard(&*harness).get_menu_entries();
        let rows: Vec<_> = (0..entries.row_count())
            .map(|i| entries.row_data(i).expect("row"))
            .collect();
        assert!(
            rows.iter().all(|r| r.action != "task.complete"),
            "the tracker's menu omits Complete task"
        );
        assert!(
            rows.iter().any(|r| r.action == "task.reopen"),
            "the reopen no-op stays — only the impossible verb hides"
        );
        assert!(
            rows.iter().any(|r| r.action == "task.toggle-tracker"),
            "the menu offers the kind toggle"
        );

        harness.driver.advance_time(0);
        harness.driver.click_by_label("Toggle tracker");
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                kind: Some(Some(taskboard_domain::entities::TaskKind::Standard)),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the invocation closed the menu"
        );
    });
}

/// U6 — the shared suppression under the kiosk pin: the same pinned
/// the app window renders the tracker card without the done checkbox and
/// the standard card with it — zero kiosk-specific code (D-11).
#[test]
fn the_done_checkbox_seam_is_inert_in_kiosk_mode() {
    let (fixture, mut state) = fixture::golden_state();
    let mut tracker = state.tasks.get(&fixture.task1).expect("task").clone();
    tracker.kind = taskboard_domain::entities::TaskKind::Tracker;
    tracker.done = None;
    state.tasks.insert(fixture.task1, tracker);
    let state = state;
    support::harness::run_journey_with_settings(
        state,
        taskboard_ui_slint::UiSettings {
            kiosk: true,
            ..taskboard_ui_slint::UiSettings::default()
        },
        move |harness| {
            assert_eq!(current_view(&*harness), View::Board);
            // The tracker card's done affordance is gone ambiently; the
            // standard sibling's stays.
            let board = harness.handle.window().get_board_model();
            let mut hidden = 0;
            let mut shown = 0;
            for column in 0..board.stacks.row_count() {
                let tasks = board.stacks.row_data(column).expect("column").tasks;
                for row in 0..tasks.row_count() {
                    if tasks.row_data(row).expect("card").can_done {
                        shown += 1;
                    } else {
                        hidden += 1;
                    }
                }
            }
            assert_eq!(
                (shown, hidden),
                (2, 1),
                "exactly the tracker card hides its done box"
            );
            // Only the realized stack publishes a11y elements: the one
            // visible standard card keeps its checkbox, the tracker's
            // is gone ambiently.
            assert_eq!(
                harness
                    .driver
                    .find_by_label("Mark task done")
                    .iter()
                    .count(),
                1,
                "the visible standard card keeps its checkbox"
            );
        },
    );
}

/// U7 — a tracker task's notification rows drop the done button (the
/// existing per-row flag, the task-notification journey's twin).
#[test]
fn notification_rows_drop_the_done_button_for_a_tracker() {
    let (golden, mut state) = fixture::golden_state();
    let due = chrono::Utc::now() - TimeDelta::minutes(5);
    fixture::deliver_task_notification(&mut state, golden.task1, due);
    let mut tracker = state.tasks.get(&golden.task1).expect("task").clone();
    tracker.kind = taskboard_domain::entities::TaskKind::Tracker;
    state.tasks.insert(golden.task1, tracker);
    let state = state;
    support::harness::run_journey(state, move |harness| {
        assert_eq!(
            harness.handle.window().get_notification_model().row_count(),
            1
        );
        let row = harness
            .handle
            .window()
            .get_notification_model()
            .row_data(0)
            .expect("the surface's single row");
        assert!(!row.can_done, "the tracker row drops the done button");
        assert!(row.can_mute, "the mute button is untouched");
        assert!(
            row.can_track_start,
            "tracking stays live (the liveness pin)"
        );
    });
}

/// A Day-cadence reflection entry whose stored window opens at
/// `start` (the journeys' seed shape for the reflection sections).
fn seeded_reflection_entry(
    raw: u128,
    start: chrono::DateTime<chrono::Utc>,
    mood: Option<u8>,
) -> ReflectionEntry {
    let mut row = ReflectionEntry {
        id: ReflectionId::from_uuid(uuid::Uuid::from_u128(raw)),
        cadence: ReviewCadence::Day,
        at: start,
        text: format!("entry {raw}"),
        attributes: ReflectionAttributes::default(),
        created_at: start + chrono::TimeDelta::try_hours(25).unwrap(),
        updated_at: start + chrono::TimeDelta::try_hours(25).unwrap(),
        deleted: false,
    };
    row.attributes.mood = mood.map(|m| Rating::try_new(m).unwrap());
    row
}

/// #214 — the review surface journey: the cycle's backwards wrap
/// lands on Review, the ledger model matches the fixture's completed
/// set (structure over text — row counts, emptiness flags, and the
/// dashes as structural absences), and nav.focus-board returns. The
/// rows are read-only (D-8): no activation exists to assert.
#[test]
fn the_review_surface_ledgers_and_returns() {
    let (fixture, mut state) = fixture::golden_state();
    let now = chrono::Utc::now();
    let span = |start: chrono::TimeDelta, secs: i64| {
        (
            now + start,
            now + start + chrono::TimeDelta::try_seconds(secs).unwrap(),
        )
    };
    let _ = fixture::add_completed_task(
        &mut state,
        fixture.stack_a,
        "compared-a",
        now - chrono::TimeDelta::try_hours(2).unwrap(),
        Some(5_400),
        Some(span(chrono::TimeDelta::try_hours(-3).unwrap(), 3_600)),
    );
    let _ = fixture::add_completed_task(
        &mut state,
        fixture.stack_a,
        "untracked-b",
        now - chrono::TimeDelta::try_hours(1).unwrap(),
        Some(600),
        None,
    );
    // The reflection entries (#623 slice B): two live Day entries
    // anchored relative to `now` (the stored window_start lands inside
    // both trailing windows at any wall-clock hour) and one tombstone
    // that must vanish everywhere.
    let reflected = |raw: u128, age: chrono::TimeDelta, mood: Option<u8>| {
        seeded_reflection_entry(raw, now - age, mood)
    };
    let mut newest = reflected(1, chrono::TimeDelta::try_hours(3).unwrap(), Some(4));
    newest
        .attributes
        .flags
        .insert(taskboard_domain::HealthFlag::GoodDay);
    let mut dead = reflected(3, chrono::TimeDelta::try_hours(2).unwrap(), Some(5));
    dead.deleted = true;
    for row in [
        newest,
        reflected(2, chrono::TimeDelta::try_days(3).unwrap(), None),
        dead,
    ] {
        state.reflection.entries.insert(row.id, row);
    }
    support::harness::run_journey(state, move |harness| {
        // Cold start is the board; the backwards wrap crosses
        // Today into Review (#214 D-1).
        harness.press(ActionId::NavPrevView);
        assert_eq!(harness.handle.window().get_current_view(), View::Today);
        harness.press(ActionId::NavPrevView);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Review,
            "the wrap lands on the review surface"
        );
        let model = harness.handle.window().get_review_model();
        assert!(!model.empty, "the fixture completes two tasks");
        assert_eq!(model.rows.row_count(), 2, "the ledger mirrors calibrate");
        let first = model.rows.row_data(0).expect("row 0");
        assert_eq!(first.title, "untracked-b", "newest completion first");
        assert!(!first.estimate.is_empty(), "the estimate side is observed");
        assert!(
            first.actual.is_empty(),
            "an untracked actual is a structural absence"
        );
        let second = model.rows.row_data(1).expect("row 1");
        assert_eq!(second.title, "compared-a");
        assert!(!second.gap.is_empty(), "the settled comparison speaks");
        // The tracking sections (#623 slice A) speak structurally:
        // the planted work span keeps them populated and the strips
        // carry the windows' day counts — the read-only contract
        // below is unaffected.
        assert!(!model.tracking_month.empty);
        assert!(!model.tracking_month.work.is_empty());
        assert_eq!(model.tracking_week.bars.row_count(), 7);
        assert_eq!(model.tracking_month.bars.row_count(), 30);

        // The reflection sections + the entries ledger (#623
        // slice B): populated in both windows, the tombstone gone,
        // the strips full-length.
        assert!(!model.reflection_week.empty);
        assert!(!model.reflection_month.empty);
        assert!(!model.reflection_week.mood.is_empty());
        assert!(!model.reflection_week.per_flag.is_empty());
        assert_eq!(model.reflection_week.bars.row_count(), 7);
        assert_eq!(model.reflection_month.bars.row_count(), 30);
        // Two live seeded rows + the fixture's own review-card pin
        // row (an unrated Day entry for yesterday, #638); the
        // tombstone never surfaces.
        assert_eq!(model.reflection_rows.row_count(), 3);
        let entry = model.reflection_rows.row_data(0).expect("row 0");
        assert!(
            !entry.mood.is_empty(),
            "the newest-first row is the rated one"
        );
        assert!(!entry.day.is_empty());
        assert!(!entry.cadence.is_empty());

        // nav.focus-board returns from everywhere (the walk's
        // contract).
        harness.press(ActionId::NavFocusBoard);
        assert_eq!(harness.handle.window().get_current_view(), View::Board);
        harness.assert_commands(&[]); // a read-only view dispatches nothing
    });
}

/// The entries overlay's keyboard journey (r4 chunk 10, D35/D36
/// blanket rule; stage-3 review): the nonce grabs the panel root, one
/// walk step lands on a row, Return activates it into the seeded edit
/// form, and the Escape ladder steps form → list → closed. The row
/// here is an unreported stop (the tracking verbs' precedent), so the
/// reachability pins ride the observable surfaces (the form flag, the
/// mount flag) — the arm/confirm semantics stay at the flow-table
/// layer.
#[test]
fn the_entries_overlay_walks_rows_and_the_escape_ladder_steps_back() {
    let (fx, mut state) = fixture::golden_state();
    // One closed entry on the walk's focus target: the overlay's row.
    let start = chrono::Utc::now() - chrono::TimeDelta::hours(1);
    let id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
    state.tracking.entries.insert(
        id,
        taskboard_domain::TimeEntry {
            id,
            task: fx.task0,
            task_title: "task-0".to_owned(),
            start,
            end: Some(start + chrono::TimeDelta::minutes(30)),
            created_at: start,
            updated_at: start,
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        },
    );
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
        harness.driver.advance_time(0);
        // Open through the window-level dispatch seam; the
        // affordance's real click path (button → component
        // callback → mount forwarding → this seam) is the
        // through-the-real-mount journey's pin. The second loop
        // turn delivers the deferred nonce bump (the mount pass
        // ran in the first).
        harness.handle.window().invoke_task_track_entries_clicked();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(
            window.get_task_model().track_entries_open,
            "the overlay mounts over the subject"
        );
        assert_eq!(
            window.get_task_model().track_entries.row_count(),
            1,
            "the subject's entry renders a row"
        );
        // The height-transition grab (post-mount) holds the walk
        // root — the fresh-mount init grab does not take (the
        // walk probe's P4/P5 split).
        {
            let walk_facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::TrackPanelWalkFacts>();
            assert!(
                walk_facts.get_panel_root_focused(),
                "the height-transition grab lands on the panel root"
            );
        }
        // Row activation (the inventory's accessible-action
        // idiom): the row's a11y default action IS the
        // row-activated seam. The walk's step count across the
        // window-level mount stays the Tier-4 probe item (the
        // stop itself is structural — the row FocusScope markup
        // above; the control walk's ordering over the overlay is
        // runtime-sensitive and unproven here).
        let start_local = start.with_timezone(&chrono::Local);
        let row_label = start_local.format("%Y-%m-%d %H:%M").to_string();
        assert!(
            !harness.handle.window().get_track_form_open(),
            "the form stays closed before activation"
        );
        harness
            .driver
            .find_by_label(row_label.as_str())
            .expect("the entry row renders under its span label")
            .invoke_default_action();
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_track_form_open(),
            "activating the row opens the seeded edit form"
        );
        // The seed is the entry's own local wall-clock.
        assert_eq!(
            harness.handle.window().get_track_form_start_text(),
            start_local.format("%H:%M").to_string(),
            "the edit seeds the entry's local start"
        );
        // The ladder, level 2: Escape steps the form back to the
        // list — the overlay stays.
        harness.stroke(parse("Escape").expect("escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_track_form_open(),
            "the form steps back"
        );
        assert!(
            harness.handle.window().get_task_model().track_entries_open,
            "the overlay stays through the form's step"
        );
        // The ladder, level 3: Escape closes the overlay.
        harness.stroke(parse("Escape").expect("escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().track_entries_open,
            "the second Escape closes the overlay"
        );
    });
}

/// The entries affordance's real click path (round-5 F1): the
/// "Time entries" button fires the view component's
/// `task-track-entries-clicked`, the window mount forwards it to the
/// window-level seam, and the overlay opens over the subject. The
/// window-level invoke alone is NOT this path — a dead mount
/// forwarding silently no-ops the click (F1), invisible to a
/// window-level journey.
#[test]
fn the_time_entries_affordance_opens_the_overlay_through_the_real_mount() {
    let (fx, mut state) = fixture::golden_state();
    // One closed entry on the subject: the overlay's row pins the
    // open went over fx.task0 (no other task carries entries).
    let start = chrono::Utc::now() - chrono::TimeDelta::hours(1);
    let id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
    state.tracking.entries.insert(
        id,
        taskboard_domain::TimeEntry {
            id,
            task: fx.task0,
            task_title: "task-0".to_owned(),
            start,
            end: Some(start + chrono::TimeDelta::minutes(30)),
            created_at: start,
            updated_at: start,
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        },
    );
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
        harness.driver.advance_time(0);
        // The real click: the button's accessible default action
        // IS the IconButton's `clicked` handler (§7.1's
        // click-equivalence seam — no coordinate arithmetic). The
        // overlay panel shares the label but is unmounted at
        // click time, so the address is unique.
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(
            window.get_task_model().track_entries_open,
            "the overlay mounts over the subject through the real click"
        );
        assert_eq!(
            window.get_task_model().track_entries.row_count(),
            1,
            "the subject's entry renders a row"
        );
        let start_local = start.with_timezone(&chrono::Local);
        let row_label = start_local.format("%Y-%m-%d %H:%M").to_string();
        assert!(
            harness.driver.find_by_label(row_label.as_str()).is_some(),
            "the row is the subject entry's local span"
        );
    });
}

/// The bar dropdown's modal ladder (r4 D40) under every keymap preset:
/// while the flyout is open, the ladder keys reach the widget — the
/// capture-phase resolver declines them (the shared decline arm) —
/// and the action layer dispatches nothing. The anchor is the viewed
/// board; Escape closes. (The bar probe cannot host this: the decline
/// arm lives on the app window's key-root capture, absent from a
/// standalone probe.)
#[test]
fn the_bar_dropdown_ladder_declines_the_action_layer_under_every_preset() {
    for (preset, name) in [
        (taskboard_ui_slint::keymap::Preset::Standard, "standard"),
        (taskboard_ui_slint::keymap::Preset::Emacs, "emacs"),
        (taskboard_ui_slint::keymap::Preset::Vi, "vi"),
    ] {
        let mut state = AppState::default();
        // Nine boards: past the segment budget (the bar's dropdown-at),
        // so the bar mounts the dropdown switcher.
        let boards: Vec<_> = (0..9)
            .map(|i| (uuid::Uuid::new_v4(), format!("board-{i}")))
            .collect();
        for (id, title) in &boards {
            state_board(&mut state, *id, title, None);
        }
        support::harness::run_journey_with_settings(
            state,
            UiSettings {
                keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
                keymap_preset: preset,
                ..UiSettings::default()
            },
            move |harness| {
                harness.driver.set_window_size(1000, 900);
                harness.driver.advance_time(0);

                // Open via the field click (the click focuses the
                // field — the ladder's home; the element query is the
                // address in dropdown mode, where no segments render).
                let mut field = None;
                for _ in 0..20 {
                    harness.driver.advance_time(0);
                    let found = harness.driver.find_all_by_id("BoardBar::bar-dd");
                    if let Some(first) = found.into_iter().next() {
                        field = Some(first);
                        break;
                    }
                }
                let field = field.expect("{name}: the bar dropdown renders past the budget");
                let pos = field.absolute_position();
                let size = field.size();
                let (x, y) = (pos.x + size.width / 2.0, pos.y + size.height / 2.0);
                harness.driver.hover_at(x, y);
                harness.driver.advance_time(0);
                harness.driver.click_at(x, y);
                harness.driver.advance_time(30);

                assert!(
                    bar_facts(&*harness).get_open(),
                    "{name}: the field click opens"
                );

                // The anchor is the viewed board (segment 0 here — the
                // engine's current board is the first inserted).
                let anchor = bar_facts(&*harness).get_highlight();

                // Down moves the highlight, and the lane stays empty:
                // the capture-phase resolver declined the stroke.
                raw_key(&*harness, slint::platform::Key::DownArrow);
                harness.driver.advance_time(0);
                assert_eq!(
                    bar_facts(&*harness).get_highlight(),
                    anchor + 1,
                    "{name}: Down moves the ladder"
                );
                assert!(
                    harness.drain_requests().is_empty(),
                    "{name}: the arrow dispatched nothing"
                );

                // The C-n spelling shares the arm — the emacs binding
                // must not win the capture race either.
                harness.stroke(parse("Ctrl+n").expect("Ctrl+n parses"));
                harness.driver.advance_time(0);
                assert_eq!(
                    bar_facts(&*harness).get_highlight(),
                    anchor + 2,
                    "{name}: Ctrl+n moves the ladder too"
                );
                assert!(
                    harness.drain_requests().is_empty(),
                    "{name}: the emacs stroke dispatched nothing"
                );

                // Escape closes without selecting; the lane stays
                // empty and the viewed board is unchanged.
                raw_key(&*harness, slint::platform::Key::Escape);
                harness.driver.advance_time(0);
                assert!(!bar_facts(&*harness).get_open(), "{name}: Escape closes");
                assert!(
                    harness.drain_requests().is_empty(),
                    "{name}: closing selected nothing"
                );
            },
        );
    }
}

// -- #2065: the reflection editor's two closes' census legs -----------
// The census counts are the oracle (the #1846 caveat: never
// `focused_label()` on text inputs). The editor is an inline review
// view surface — no flow, no census site, and no height-edge grab on
// the view — so the closes run the settle spelling (reset + handback,
// the view-scope refocus is the restore).

/// US-4/S2's commit face (#2065 row 11): the editor's commit seam
/// clears the drafts and closes the editor with the text field focused
/// — the field unmounts firing no loss event, so only the seam's
/// disarm settle could re-baseline the census. The commit's own mask
/// is `us9_s3_the_editor_commits_the_exact_change_mask`'s pin (the
/// board-drag file's); this leg's behavior is the close's settle.
#[test]
fn us4_s2_reflection_commit_close_rebaselines_the_census() {
    let (_id, state) = journal_ledger_state();
    support::harness::run_journey(state, move |harness| {
        // The window is sized before the row activation (the geometry
        // journeys' idiom, #2114's site-3 leg): the a11y traversal
        // visits visible items only, so the editor's field below the
        // ledger must sit inside the window to be addressable.
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_current_view(), View::Review);
        harness.handle.window().invoke_reflection_row_activated(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_reflection_editor_open(),
            "the editor opened"
        );
        click_field_centre(harness, "Journal entry text (empty = clear)");
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the clicked text field is the one counted stop"
        );
        harness.handle.window().invoke_reflection_editor_committed();
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_reflection_editor_open(),
            "the commit closed the editor"
        );
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the commit close's settle re-baselined the text count"
        );
        // The keyboard survived: the menu chord resolves right after
        // the commit close (the #1821 face).
        harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
        harness.driver.advance_time(0);
        assert!(
            keyboard(harness).get_menu_open(),
            "the menu chord resolves right after the reflection commit close"
        );
    });
}

/// US-4/S2's cancel face (#2065 row 12): the editor's cancel seam
/// discards the drafts and closes the editor with the text field
/// focused — the same unmount law as the commit's, so the cancel seam
/// carries the same disarm settle.
#[test]
fn us4_s2_reflection_cancel_close_rebaselines_the_census() {
    let (_id, state) = journal_ledger_state();
    support::harness::run_journey(state, move |harness| {
        // The window is sized before the row activation (the geometry
        // journeys' idiom, #2114's site-3 leg): the a11y traversal
        // visits visible items only, so the editor's field below the
        // ledger must sit inside the window to be addressable.
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_current_view(), View::Review);
        harness.handle.window().invoke_reflection_row_activated(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_reflection_editor_open(),
            "the editor opened"
        );
        click_field_centre(harness, "Journal entry text (empty = clear)");
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the clicked text field is the one counted stop"
        );
        harness.handle.window().invoke_reflection_editor_cancelled();
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_reflection_editor_open(),
            "the cancel closed the editor"
        );
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the cancel close's settle re-baselined the text count"
        );
        // The keyboard survived the cancel close (the #1821 face).
        harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
        harness.driver.advance_time(0);
        assert!(
            keyboard(harness).get_menu_open(),
            "the menu chord resolves right after the reflection cancel close"
        );
    });
}
