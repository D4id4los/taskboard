// SPDX-License-Identifier: AGPL-3.0-only

//! Batch 3a-1 target-board pickers, remote board create confirm &
//! `TaskStartToday` journeys (`#813`, `#1314`, `#820`, `#1448`):
//! step-ID-nominated evidence for
//! `.artifacts/plans/2026-12-02-batch3a1-pickers-create-schedule-ux-plan.md`.

use crate::support;

use slint::{ComponentHandle as _, Model as _};
use support::driver::JourneyDriver as _;
use support::fixture;

use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::{DropdownConsumer, DropdownFacts, UiSettings};

fn pinned_settings() -> UiSettings {
    UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    }
}

#[test]
fn us51_s1_capture_default_commits_to_inbox_with_zero_extra_keystrokes() {
    let (state, _board_a, _board_b, _idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), |h| {
        h.driver.advance_time(0);
        h.handle.dispatch_action(ActionId::CaptureQuick);
        h.driver.advance_time(0);

        let win = h.handle.window();
        assert!(win.get_capture_open());
        assert!(win.get_capture_target_is_inbox());
        assert_eq!(win.get_capture_target_index(), 0);
        assert_eq!(win.get_capture_target_rows().row_count(), 3);

        win.invoke_capture_text_edited(slint::SharedString::from("buy milk"));
        win.invoke_capture_accepted();
        h.driver.advance_time(0);

        let cmds = h.engine.drain();
        assert_eq!(cmds.len(), 1);
        assert!(matches!(
            &cmds[0],
            StateCommand::CaptureTask { title, board: None } if title == "buy milk"
        ));
        assert!(
            win.get_capture_open(),
            "capture stays open after non-empty commit"
        );
        assert!(win.get_capture_target_is_inbox());
    });
}

#[test]
fn us51_s2_capture_picker_selects_live_board_and_preserves_draft() {
    let (state, _board_a, board_b, board_b_idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        h.driver.advance_time(0);
        h.handle.dispatch_action(ActionId::CaptureQuick);
        h.driver.advance_time(0);

        let win = h.handle.window();
        assert!(win.get_capture_open());

        // Type a draft before touching the picker; draft must survive picking.
        win.invoke_capture_text_edited(slint::SharedString::from("draft for beta"));

        // Open the capture target dropdown and pick board B.
        let facts = win.global::<DropdownFacts>();
        facts.set_consumer(DropdownConsumer::CaptureTarget);
        facts.set_open(true);
        win.invoke_capture_target_picked(board_b_idx);
        facts.set_open(false);
        h.driver.advance_time(0);

        assert!(
            win.get_capture_open(),
            "picking a target board must not close CaptureOverlay"
        );
        assert!(!win.get_capture_target_is_inbox());
        assert_eq!(win.get_capture_target_index(), board_b_idx);

        // Stale out-of-range index is absorbed without mutating target.
        win.invoke_capture_target_picked(99);
        assert_eq!(win.get_capture_target_index(), board_b_idx);

        // Committing dispatches to board B with the preserved draft.
        win.invoke_capture_accepted();
        h.driver.advance_time(0);
        let cmds = h.engine.drain();
        assert_eq!(cmds.len(), 1);
        assert!(matches!(
            &cmds[0],
            StateCommand::CaptureTask {
                title,
                board: Some(target),
            } if title == "draft for beta" && *target == board_b
        ));
    });
}

#[test]
fn us51_s3_capture_target_stays_sticky_across_commits_and_returns_to_inbox() {
    let (state, _board_a, board_b, board_b_idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        h.driver.advance_time(0);
        h.handle.dispatch_action(ActionId::CaptureQuick);
        h.driver.advance_time(0);

        let win = h.handle.window();
        win.invoke_capture_target_picked(board_b_idx);

        win.invoke_capture_text_edited(slint::SharedString::from("thought one"));
        win.invoke_capture_accepted();
        win.invoke_capture_text_edited(slint::SharedString::from("thought two"));
        win.invoke_capture_accepted();
        h.driver.advance_time(0);

        let cmds = h.engine.drain();
        assert_eq!(cmds.len(), 2);
        assert!(matches!(
            &cmds[0],
            StateCommand::CaptureTask {
                title,
                board: Some(target),
            } if title == "thought one" && *target == board_b
        ));
        assert!(matches!(
            &cmds[1],
            StateCommand::CaptureTask {
                title,
                board: Some(target),
            } if title == "thought two" && *target == board_b
        ));

        // Switching back to index 0 restores Inbox (board: None).
        win.invoke_capture_target_picked(0);
        assert!(win.get_capture_target_is_inbox());
        win.invoke_capture_text_edited(slint::SharedString::from("back to inbox"));
        win.invoke_capture_accepted();
        h.driver.advance_time(0);
        let cmds = h.engine.drain();
        assert_eq!(cmds.len(), 1);
        assert!(matches!(
            &cmds[0],
            StateCommand::CaptureTask {
                title,
                board: None,
            } if title == "back to inbox"
        ));
    });
}

#[test]
fn us51_s4_capture_escape_and_vanished_board_reset_to_inbox() {
    let (mut state, _board_a, board_b, board_b_idx) =
        crate::journeys_support::two_board_state_pinned();
    let initial = state.clone();
    support::harness::run_journey_no_escape_with_settings(initial, pinned_settings(), move |h| {
        h.driver.advance_time(0);
        h.handle.dispatch_action(ActionId::CaptureQuick);
        h.driver.advance_time(0);

        let win = h.handle.window();
        win.invoke_capture_target_picked(board_b_idx);
        assert!(!win.get_capture_target_is_inbox());

        // Closing via Escape resets target to Inbox on next open.
        h.handle.dispatch_action(ActionId::ModeNormal);
        h.driver.advance_time(0);
        assert!(!win.get_capture_open());

        h.handle.dispatch_action(ActionId::CaptureQuick);
        h.driver.advance_time(0);
        assert!(win.get_capture_open());
        assert!(win.get_capture_target_is_inbox());
        assert_eq!(win.get_capture_target_index(), 0);

        // Pick board B again, then archive board B while capture is open.
        win.invoke_capture_target_picked(board_b_idx);
        assert!(!win.get_capture_target_is_inbox());
        if let Some(b) = state.boards.get_mut(&board_b) {
            b.archived = true;
        }
        h.engine.replace_state(state, &h.handle);
        h.driver.advance_time(0);

        assert!(
            win.get_capture_target_is_inbox(),
            "archived board must fall back to Inbox"
        );
        assert_eq!(win.get_capture_target_index(), 0);

        win.invoke_capture_text_edited(slint::SharedString::from("after archive"));
        win.invoke_capture_accepted();
        h.driver.advance_time(0);
        let cmds = h.engine.drain();
        assert_eq!(cmds.len(), 1);
        assert!(matches!(
            &cmds[0],
            StateCommand::CaptureTask {
                title,
                board: None,
            } if title == "after archive"
        ));
    });
}

/// US-51/S5 (#2114): the capture commit-and-continue repaints the
/// field empty — the committed thought stops masquerading as a pending
/// draft, so the next keystroke captures only the new text (the
/// duplicate-capture hazard's paint half; the model half of the
/// keep-open+clear is pinned by
/// `commit_capture_to_routes_target_board_and_keeps_capture_open`).
#[test]
fn us51_s5_capture_commit_repaints_the_field_empty() {
    let (state, _board_a, board_b, board_b_idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        h.driver.advance_time(0);
        h.handle.dispatch_action(ActionId::CaptureQuick);
        h.driver.advance_time(0);
        assert!(h.handle.window().get_capture_open());
        let field = h
            .driver
            .find_by_label("Capture")
            .filter(support::driver::Element::is_text_input)
            .expect("the capture field is addressable");
        // The fresh-open mount face (site 1's latent face, pinned):
        assert_eq!(
            field.value().as_deref(),
            Some(""),
            "a fresh capture paints empty"
        );

        h.handle.window().invoke_capture_target_picked(board_b_idx);
        let (x, y) = support::driver::centre(&field);
        h.driver.click_at(x, y);
        h.driver.advance_time(0);
        h.type_text("buy milk");
        h.driver.advance_time(0);
        assert_eq!(
            field.value().as_deref(),
            Some("buy milk"),
            "the typed draft paints"
        );

        h.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        h.driver.advance_time(0);
        match h.engine.drain().as_slice() {
            [
                StateCommand::CaptureTask {
                    title,
                    board: Some(target),
                },
            ] => {
                assert_eq!(title.as_str(), "buy milk");
                assert_eq!(*target, board_b);
            }
            other => panic!("the first commit routed one capture, got {other:?}"),
        }
        assert!(
            h.handle.window().get_capture_open(),
            "the commit keeps the overlay open"
        );

        // THE FACE: the model cleared; the field must follow.
        assert_eq!(
            field.value().as_deref(),
            Some(""),
            "the commit-and-continue repaints the field empty"
        );

        // The hazard's typed fact: the next capture carries only the
        // new text.
        h.type_text("x");
        h.driver.advance_time(0);
        h.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        h.driver.advance_time(0);
        match h.engine.drain().as_slice() {
            [
                StateCommand::CaptureTask {
                    title,
                    board: Some(_),
                },
            ] => {
                assert_eq!(
                    title.as_str(),
                    "x",
                    "the second commit captures only the new text"
                );
            }
            other => panic!("the second commit routed one capture, got {other:?}"),
        }
    });
}

#[test]
fn us52_s1_habit_create_single_board_hides_picker_and_uses_d4_default() {
    let (_fx, state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let sole_board = taskboard_domain::order::live_boards(&state)[0].id;
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        h.driver.advance_time(0);
        let win = h.handle.window();
        win.invoke_habits_create_asked();
        h.driver.advance_time(0);

        assert!(win.get_habits_create_open());
        assert!(
            !win.get_habits_create_board_picker_mounted(),
            "single-board desktop must not mount the board picker row"
        );

        let committed = win.invoke_habits_create_confirmed(
            slint::SharedString::from("Hydrate"),
            slint::SharedString::from("2"),
            0,
        );
        assert!(committed);
        h.driver.advance_time(0);

        let cmds = h.engine.drain();
        assert_eq!(cmds.len(), 1);
        assert!(matches!(
            &cmds[0],
            StateCommand::CreateHabit { board, title, .. }
                if *board == sole_board && title == "Hydrate"
        ));
    });
}

#[test]
fn us52_s2_habit_create_multi_board_picker_commits_to_picked_board() {
    let (state, _board_a, board_b, board_b_capture_idx) =
        crate::journeys_support::two_board_state_pinned();
    // Habit picker has no Inbox row, so its index is capture_idx - 1.
    let board_b_habit_idx = board_b_capture_idx - 1;
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        h.driver.advance_time(0);
        let win = h.handle.window();
        win.invoke_habits_create_asked();
        h.driver.advance_time(0);

        assert!(win.get_habits_create_open());
        assert!(win.get_habits_create_board_picker_mounted());
        assert_eq!(win.get_habits_create_board_index(), 0);
        assert_eq!(win.get_habits_create_board_rows().row_count(), 2);

        win.invoke_habits_create_board_picked(board_b_habit_idx);
        h.driver.advance_time(0);
        assert_eq!(win.get_habits_create_board_index(), board_b_habit_idx);

        // Stale out-of-range index is absorbed.
        win.invoke_habits_create_board_picked(99);
        assert_eq!(win.get_habits_create_board_index(), board_b_habit_idx);

        let committed = win.invoke_habits_create_confirmed(
            slint::SharedString::from("Stretch"),
            slint::SharedString::from("1"),
            0,
        );
        assert!(committed);
        h.driver.advance_time(0);

        let cmds = h.engine.drain();
        assert_eq!(cmds.len(), 1);
        assert!(matches!(
            &cmds[0],
            StateCommand::CreateHabit { board, title, .. }
                if *board == board_b && title == "Stretch"
        ));

        // Next open resets the picker back to index 0 (D-4 default).
        win.invoke_habits_create_asked();
        h.driver.advance_time(0);
        assert_eq!(win.get_habits_create_board_index(), 0);
    });
}

#[test]
fn us52_s3_habit_create_escape_and_vanished_board_revalidate() {
    let (mut state, _board_a, board_b, board_b_capture_idx) =
        crate::journeys_support::two_board_state_pinned();
    let board_b_habit_idx = board_b_capture_idx - 1;
    let initial = state.clone();
    support::harness::run_journey_no_escape_with_settings(initial, pinned_settings(), move |h| {
        h.driver.advance_time(0);
        let win = h.handle.window();
        win.invoke_habits_create_asked();
        h.driver.advance_time(0);
        win.invoke_habits_create_board_picked(board_b_habit_idx);
        h.driver.advance_time(0);

        // Open the habit-create board dropdown, then cancel form: dropdown closes too.
        let facts = win.global::<DropdownFacts>();
        facts.set_consumer(DropdownConsumer::HabitCreateBoard);
        facts.set_open(true);
        win.invoke_habits_create_cancelled();
        h.driver.advance_time(0);
        assert!(!win.get_habits_create_open());
        assert!(!facts.get_open());

        // Re-open, pick board B, then archive board B: picker falls back and hides (1 live board).
        win.invoke_habits_create_asked();
        h.driver.advance_time(0);
        win.invoke_habits_create_board_picked(board_b_habit_idx);
        h.driver.advance_time(0);

        if let Some(b) = state.boards.get_mut(&board_b) {
            b.archived = true;
        }
        h.engine.replace_state(state, &h.handle);
        h.driver.advance_time(0);

        assert!(!win.get_habits_create_board_picker_mounted());
        assert_eq!(win.get_habits_create_board_index(), 0);
        assert_eq!(h.engine.drain(), [] as [taskboard_domain::StateCommand; 0]);
    });
}

fn settings_with_one_connector() -> UiSettings {
    UiSettings {
        clock: Some(fixture::PINNED_NOW),
        connectors: vec![crate::journeys_support::connector_row("work")],
        ..UiSettings::default()
    }
}

fn seed_unbound_remote(h: &mut support::harness::Harness, remote_id: u64, title: &str) -> i32 {
    use crate::journeys_support::{item_at, no_rows, refresh_with, remote_row, settle_auto_lists};
    use taskboard_ui_slint::ConnectionItemKind;

    h.press(ActionId::AppSettings);
    settle_auto_lists(&*h, no_rows);
    refresh_with(&*h, "work", vec![remote_row(remote_id, title)]);
    item_at(&*h, ConnectionItemKind::Remote, title)
}

fn armed_row(h: &support::harness::Harness, row: i32) -> taskboard_ui_slint::ConnectionItem {
    let items = crate::journeys_support::items(h);
    items[usize::try_from(row).expect("non-negative")].clone()
}

#[test]
fn us53_s1_settings_create_local_copy_arms_strip_without_dispatching() {
    support::harness::run_journey_with_settings(
        AppState::default(),
        settings_with_one_connector(),
        |h| {
            let row = seed_unbound_remote(h, 7, "Team Shared");
            let win = h.handle.window();
            win.invoke_settings_create_clicked(row);
            h.driver.advance_time(0);

            assert_eq!(h.drain_requests().len(), 0);
            assert!(
                armed_row(h, row).armed,
                "first click must arm the 1-step confirm strip"
            );
        },
    );
}

#[test]
fn us53_s2_settings_create_confirm_dispatches_create_local_board() {
    use taskboard_ui_slint::requests::UiRequest;

    support::harness::run_journey_with_settings(
        AppState::default(),
        settings_with_one_connector(),
        |h| {
            let row = seed_unbound_remote(h, 9, "Release Board");
            let win = h.handle.window();
            win.invoke_settings_create_clicked(row);
            h.driver.advance_time(0);
            assert_eq!(h.drain_requests().len(), 0);

            win.invoke_settings_remove_confirmed(row);
            h.driver.advance_time(0);
            let mut reqs = h.drain_requests();
            assert_eq!(reqs.len(), 1);
            let UiRequest::CreateLocalBoard {
                connector,
                remote,
                reply,
            } = reqs.remove(0)
            else {
                panic!("confirm must dispatch CreateLocalBoard");
            };
            assert_eq!(connector, "work");
            assert_eq!(remote, taskboard_domain::RemoteBoardId::deck(9));
            drop(reply);

            assert!(
                !armed_row(h, row).armed,
                "armed flag clears before dispatch"
            );
        },
    );
}

#[test]
fn us53_s3_settings_create_cancel_and_displacement_disarm_cleanly() {
    support::harness::run_journey_with_settings(
        AppState::default(),
        settings_with_one_connector(),
        |h| {
            let row = seed_unbound_remote(h, 11, "Ops");
            let win = h.handle.window();
            win.invoke_settings_create_clicked(row);
            h.driver.advance_time(0);

            win.invoke_settings_remove_cancelled();
            h.driver.advance_time(0);
            h.handle.drain_setting_replies();
            assert_eq!(h.drain_requests().len(), 0);
            assert!(!armed_row(h, row).armed, "Cancel must disarm cleanly");

            // Stale confirm index disarms with zero requests.
            win.invoke_settings_create_clicked(row);
            win.invoke_settings_remove_confirmed(99);
            h.driver.advance_time(0);
            h.handle.drain_setting_replies();
            assert_eq!(h.drain_requests().len(), 0);
            assert!(!armed_row(h, row).armed);
        },
    );
}

#[test]
fn us54_s1_task_start_today_stamps_start_and_preserves_duedate() {
    let (_fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    // The focused task carries a FUTURE due date; the start-only verb
    // must leave it untouched.
    let task_id = {
        let entry = state.tasks.values().next().expect("a task").clone();
        entry.id
    };
    let due = fixture::PINNED_NOW + chrono::Duration::days(9);
    let future_day = due;
    state.tasks.get_mut(&task_id).expect("task").duedate = Some(future_day);
    let expected_due = state.tasks[&task_id].duedate;

    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        h.handle.dispatch_action(ActionId::NavFocusBoard);
        h.driver.advance_time(0);
        let win = h.handle.window();

        win.invoke_board_task_context_requested(0, 0, 300.0, 300.0);
        h.driver.advance_time(0);
        let keyboard = win.global::<taskboard_ui_slint::KeyboardState>();
        assert!(keyboard.get_menu_open());
        let rows: Vec<String> = {
            let entries = keyboard.get_menu_entries();
            (0..entries.row_count())
                .map(|i| entries.row_data(i).expect("row").action.to_string())
                .collect()
        };
        let start_pos = rows
            .iter()
            .position(|id| id == "task.start-today")
            .expect("start-today renders in the single task context menu");
        let delete_pos = rows
            .iter()
            .position(|id| id == "task.delete")
            .expect("delete renders in the single task context menu");
        assert!(start_pos < delete_pos, "start-today ahead of delete");

        // Invoke the start-today row through the menu walk.
        win.invoke_menu_entry_invoked(i32::try_from(start_pos).expect("fits i32"));
        h.driver.advance_time(0);

        let drained = h.engine.drain();
        assert_eq!(drained.len(), 1, "exactly one UpdateTask dispatches");
        assert!(
            matches!(
                &drained[0],
                StateCommand::UpdateTask { id, changes }
                    if *id == task_id
                        && changes.scheduled.is_some()
                        && changes.scheduled.as_ref().and_then(|s| s.as_ref()).is_some()
                        && changes.duedate.is_none()
            ),
            "start-today routes the sparse start-only mask"
        );
        // The due date is untouched by the verb itself (the mask's
        // duedate arm is None).
        assert_eq!(expected_due, Some(future_day));
    });
}

#[test]
fn us54_s2_task_start_today_multi_select_preserves_duedates() {
    let (_fx, state) = fixture::golden_state_at(fixture::PINNED_NOW);
    support::harness::run_journey(state, move |harness| {
        // Build the pair selection, then open the context menu.
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        let keyboard = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::KeyboardState>();
        assert!(keyboard.get_menu_open());
        let rows: Vec<String> = {
            let entries = keyboard.get_menu_entries();
            (0..entries.row_count())
                .map(|i| entries.row_data(i).expect("row").action.to_string())
                .collect()
        };
        let start_pos = rows
            .iter()
            .position(|id| id == "task.start-today")
            .expect("start-today renders in TASK_CONTEXT_MULTI");
        let delete_pos = rows
            .iter()
            .position(|id| id == "task.delete")
            .expect("delete last in TASK_CONTEXT_MULTI");
        assert!(start_pos < delete_pos, "destructive delete stays last");

        harness
            .handle
            .window()
            .invoke_menu_entry_invoked(i32::try_from(start_pos).expect("fits i32"));
        let drained = harness.engine.drain();
        assert_eq!(drained.len(), 2, "one start-only UpdateTask per member");
        assert!(
            drained
                .iter()
                .all(|c| matches!(c, StateCommand::UpdateTask { changes, .. }
                    if changes.scheduled.is_some() && changes.duedate.is_none())),
            "every member gets the start-only mask, duedate untouched"
        );
        harness.engine.settle(&harness.handle);
    });
}

#[test]
fn us54_s3_task_start_today_stays_out_of_quick_bar_and_refuses_unfocused() {
    let (_fx, state) = fixture::journey_state_at(fixture::PINNED_NOW);
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        h.handle.dispatch_action(ActionId::NavFocusBoard);
        h.driver.advance_time(0);

        // Unfocused dispatch (before any pointer click fact exists)
        // refuses typed (NoTarget, zero commands).
        h.handle.dispatch_action(ActionId::TaskStartToday);
        h.driver.advance_time(0);
        assert_eq!(h.engine.drain(), [] as [taskboard_domain::StateCommand; 0]);

        let win = h.handle.window();

        // The task context menu's quick bar excludes start-today.
        win.invoke_board_task_context_requested(0, 0, 300.0, 300.0);
        h.driver.advance_time(0);
        let keyboard = win.global::<taskboard_ui_slint::KeyboardState>();
        assert!(keyboard.get_menu_open());
        let bar_ids: Vec<String> = {
            let bar = keyboard.get_menu_quick_bar();
            (0..bar.row_count())
                .map(|i| bar.row_data(i).expect("row").action.to_string())
                .collect()
        };
        assert!(
            !bar_ids.iter().any(|id| id == "task.start-today"),
            "the 4-icon quick bar excludes start-today"
        );
        assert_eq!(h.engine.drain(), [] as [taskboard_domain::StateCommand; 0]);
    });
}
