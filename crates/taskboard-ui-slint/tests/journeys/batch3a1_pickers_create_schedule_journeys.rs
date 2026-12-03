// SPDX-License-Identifier: AGPL-3.0-only

//! Batch 3a-1 target-board pickers, remote board create confirm &
//! `TaskStartToday` journeys (`#813`, `#1314`, `#820`, `#1448`):
//! step-ID-nominated evidence for
//! `.artifacts/plans/2026-12-02-batch3a1-pickers-create-schedule-ux-plan.md`.

use crate::support;

use slint::{ComponentHandle as _, Model as _};
use support::driver::JourneyDriver as _;
use support::fixture;

use taskboard_domain::{AppState, BoardId, StateCommand};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::{DropdownConsumer, DropdownFacts, UiSettings};

fn pinned_settings() -> UiSettings {
    UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    }
}

fn two_board_state() -> (AppState, BoardId, BoardId, i32) {
    let (_fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let board_a = taskboard_domain::order::live_boards(&state)[0].id;
    let board_b = BoardId::from_uuid(uuid::Uuid::from_u128(0xB3A1_0002));
    let mut second = state.boards[&board_a].clone();
    second.id = board_b;
    "Zeta Project".clone_into(&mut second.title);
    state.boards.insert(board_b, second);
    let live = taskboard_domain::order::live_boards(&state);
    let board_b_pos = live
        .iter()
        .position(|b| b.id == board_b)
        .expect("board_b is live");
    let board_b_capture_idx = i32::try_from(board_b_pos + 1).expect("fits i32");
    (state, board_a, board_b, board_b_capture_idx)
}

#[test]
fn us51_s1_capture_default_commits_to_inbox_with_zero_extra_keystrokes() {
    let (state, _board_a, _board_b, _idx) = two_board_state();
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
    let (state, _board_a, board_b, board_b_idx) = two_board_state();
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
    let (state, _board_a, board_b, board_b_idx) = two_board_state();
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
    let (mut state, _board_a, board_b, board_b_idx) = two_board_state();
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
