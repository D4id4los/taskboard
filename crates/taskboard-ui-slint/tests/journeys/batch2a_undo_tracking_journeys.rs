// SPDX-License-Identifier: AGPL-3.0-only

//! Batch 2a undo & tracking polish UX journeys (the 2026-12-02 accepted UX
//! journey plan's §6/§8-nominated evidence file):
//! - US-50 (#1693): `ContextId::UndoPicker` masking + raw `Escape` / Emacs
//!   `Ctrl+g` dismissal on `ModalDialogHost { scrim: false }`.
//! - US-51 (#1657): clicking or keyboard-invoking a `DeleteBoard` branch row
//!   arms `Flow::ConfirmBoardDeleteRedo` (targeted) and confirming dispatches
//!   consented `StateCommand::RedoTo`.
//! - US-52 (#812): `NotUndoable` rows project `undoable == false` and refuse
//!   clicks/invokes; engine-derived `total_recent` drives the window caption.
//! - US-53 (#1379): status-bar tracking chip shows running habits (desktop
//!   with stop action, kiosk without) and `StopTracking` closes them.
//! - US-54 (#1700): `LogHabit` closes that habit's own open time entry.

use crate::support;
use crate::undo_picker_journeys_support::{PickerHarness, picker_journey};

use support::driver::JourneyDriver as _;
use support::fixture;

use slint::Model as _;
use taskboard_domain::ids::{BoardId, HabitId, HabitTimeEntryId, JournalId};
use taskboard_domain::{
    AppState, HabitTimeEntry, NotUndoableReason, RedoConsent, StateCommand, UndoLabel, UndoView,
};
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::{Keymap, Preset, stroke};

fn seed_habit(state: &mut AppState, board: BoardId) -> HabitId {
    let id = HabitId::from_uuid(uuid::Uuid::from_u128(0x5053_0001));
    let now = chrono::Utc::now();
    state.habits.habits.insert(
        id,
        taskboard_domain::habit::Habit {
            id,
            board,
            title: "Stretch".to_owned(),
            description: String::new(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(1).expect("valid quota"),
            ),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: taskboard_domain::habit::HabitClocks::all(now),
            continued_from: None,
            deleted: false,
            paused_until: None,
            by: None,
            pause_span: None,
        },
    );
    id
}

fn seed_open_habit_entry(state: &mut AppState, habit: HabitId) -> HabitTimeEntryId {
    let id = HabitTimeEntryId::from_uuid(uuid::Uuid::from_u128(0x5053_0010));
    let start = chrono::Utc::now() - chrono::TimeDelta::try_minutes(5).expect("valid delta");
    state.habits.time_log.insert(
        id,
        HabitTimeEntry {
            id,
            habit,
            habit_title: "Stretch".to_owned(),
            start,
            end: None,
            created_at: start,
            updated_at: start,
            by: None,
            start_stamp: None,
            end_stamp: None,
        },
    );
    id
}

fn picker_state_with_delete_branch() -> (AppState, BoardId, JournalId, JournalId) {
    let (_fx, mut state) = fixture::two_board_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let recent_id = JournalId::from_uuid(uuid::Uuid::from_u128(0x5051_0001));
    let delete_branch_id = JournalId::from_uuid(uuid::Uuid::from_u128(0x5051_0002));
    state.undo = UndoView {
        can_undo: true,
        can_redo: true,
        head_label: Some("Edit task".into()),
        total_recent: 1,
        recent: vec![UndoLabel {
            id: recent_id,
            label: "Edit task".into(),
            payload: Some("alpha".into()),
            redo_delete: None,
            not_undoable: None,
        }],
        branch_children: vec![UndoLabel {
            id: delete_branch_id,
            label: "Delete board".into(),
            payload: Some("Board 1".into()),
            redo_delete: Some(board),
            not_undoable: None,
        }],
        redo_delete: None,
    };
    (state, board, recent_id, delete_branch_id)
}

/// US-50/S1 (W-1, #1693): opening the undo picker arms `ContextId::UndoPicker`,
/// masking underlying view bindings while allowing cursor walk (`MenuNext` /
/// `MenuPrevious`) and `MenuInvoke` inside the picker.
#[test]
fn us50_s1_undo_picker_arms_context() {
    for (preset, next_key, prev_key) in [
        (Preset::Standard, "Down", "Up"),
        (Preset::Emacs, "Ctrl+n", "Ctrl+p"),
        (Preset::Vi, "j", "k"),
    ] {
        picker_journey(move || {
            let (state, _, _, _) = picker_state_with_delete_branch();
            let settings = UiSettings {
                keymap: Keymap::from_preset(preset),
                ..UiSettings::default()
            };
            let mut harness = PickerHarness::mount(state, settings);
            harness.dispatch(ActionId::AppUndoBranches);
            assert!(harness.open(), "{preset:?}: picker opened");
            assert_eq!(harness.cursor(), 0, "{preset:?}: cursor starts at 0");
            harness.stroke(stroke::parse(next_key).expect("next stroke parses"));
            assert_eq!(harness.cursor(), 1, "{preset:?}: MenuNext advances cursor");
            harness.stroke(stroke::parse(prev_key).expect("prev stroke parses"));
            assert_eq!(harness.cursor(), 0, "{preset:?}: MenuPrevious steps back");
            // Global bindings (e.g. AppExit) are masked by ContextId::UndoPicker.
            assert_eq!(harness.engine.drain(), Vec::<StateCommand>::new());
        });
    }
}

/// US-50/S2 (W-2, #1693): raw `Escape` across Standard, Emacs, and Vi — plus
/// `Ctrl+g` in Emacs — dismisses the undo picker with zero commands dispatched.
#[test]
fn us50_s2_raw_escape_dismisses() {
    for (preset, dismiss_key) in [
        (Preset::Standard, "Escape"),
        (Preset::Emacs, "Escape"),
        (Preset::Emacs, "Ctrl+g"),
        (Preset::Vi, "Escape"),
    ] {
        picker_journey(move || {
            let (_fx, state) = fixture::golden_state();
            let settings = UiSettings {
                keymap: Keymap::from_preset(preset),
                ..UiSettings::default()
            };
            let mut harness = PickerHarness::mount(state, settings);
            harness.dispatch(ActionId::AppUndoBranches);
            assert!(harness.open(), "{preset:?}: picker opened");
            harness.stroke(stroke::parse(dismiss_key).expect("dismiss stroke parses"));
            assert!(
                !harness.open(),
                "{preset:?}: raw {dismiss_key} closes the undo picker"
            );
            assert_eq!(
                harness.engine.drain(),
                Vec::<StateCommand>::new(),
                "{preset:?}: dismissal dispatches zero commands"
            );
        });
    }
}

/// US-51/S1 (W-3, #1657): clicking OR keyboard-invoking a `DeleteBoard` branch
/// row in the undo picker closes the picker and arms the board-delete redo
/// confirmation strip with zero commands dispatched until confirmed.
#[test]
fn us51_s1_branch_delete_arms_consent() {
    // Pointer click path.
    picker_journey(|| {
        let (state, _board, _recent_id, delete_branch_id) = picker_state_with_delete_branch();
        let mut harness = PickerHarness::mount(state, UiSettings::default());
        harness.dispatch(ActionId::AppUndoBranches);
        assert!(harness.open());
        let branch_rows = harness.keyboard().get_undo_picker_branch_rows();
        assert_eq!(branch_rows.row_count(), 1);
        assert!(
            branch_rows.row_data(0).expect("row").needs_consent,
            "DeleteBoard branch row advertises needs_consent"
        );
        harness
            .handle
            .window()
            .invoke_undo_branch_picked(delete_branch_id.as_uuid().to_string().into());
        harness.advance();
        assert!(!harness.open(), "picking branch row closes picker");
        assert!(
            harness.handle.window().get_board_delete_armed(),
            "board-delete redo confirmation strip arms"
        );
        assert_eq!(
            harness.engine.drain(),
            Vec::<StateCommand>::new(),
            "zero commands dispatched before confirmation"
        );
    });

    // Keyboard invoke path (`MenuNext` to branch row + `MenuInvoke`).
    picker_journey(|| {
        let (state, _board, _recent_id, _delete_branch_id) = picker_state_with_delete_branch();
        let mut harness = PickerHarness::mount(state, UiSettings::default());
        harness.dispatch(ActionId::AppUndoBranches);
        // Indices: 0 Undo, 1 Redo, 2 recent[0], 3 branch_children[0].
        for _ in 0..3 {
            harness.stroke(stroke::parse("Down").expect("Down parses"));
        }
        assert_eq!(harness.cursor(), 3);
        harness.stroke(stroke::parse("Return").expect("Return parses"));
        assert!(!harness.open(), "keyboard invoke closes picker");
        assert!(
            harness.handle.window().get_board_delete_armed(),
            "keyboard invoke arms board-delete redo confirmation strip"
        );
        assert_eq!(
            harness.engine.drain(),
            Vec::<StateCommand>::new(),
            "keyboard arm dispatches zero commands"
        );
    });
}

/// US-51/S2 (W-4, #1657): confirming the board-delete redo confirmation strip
/// armed from the undo picker dispatches `StateCommand::RedoTo` with
/// entry-pinned consent (`RedoConsent::ForEntry(target)`).
#[test]
fn us51_s2_confirm_dispatches_consented_redo_to() {
    picker_journey(|| {
        let (state, _board, _recent_id, delete_branch_id) = picker_state_with_delete_branch();
        let mut harness = PickerHarness::mount(state, UiSettings::default());
        harness.dispatch(ActionId::AppUndoBranches);
        harness
            .handle
            .window()
            .invoke_undo_branch_picked(delete_branch_id.as_uuid().to_string().into());
        harness.advance();
        assert!(harness.handle.window().get_board_delete_armed());
        assert_eq!(harness.engine.drain(), Vec::<StateCommand>::new());

        harness
            .handle
            .window()
            .invoke_board_delete_strip_confirmed();
        harness.advance();
        assert!(
            !harness.handle.window().get_board_delete_armed(),
            "confirm disarms the strip"
        );
        assert_eq!(
            harness.engine.drain(),
            vec![StateCommand::RedoTo {
                target: delete_branch_id,
                consent: RedoConsent::ForEntry(delete_branch_id),
            }],
            "confirm dispatches entry-pinned consented RedoTo"
        );
    });
}

/// US-52/S1 (W-5, #812): a `NotUndoable(BoardCeremony)` row projects
/// `undoable == false` and treats both click and keyboard invoke as no-ops.
#[test]
fn us52_s1_not_undoable_row_disabled() {
    picker_journey(|| {
        let (_fx, mut state) = fixture::golden_state();
        let blocked_id = JournalId::from_uuid(uuid::Uuid::from_u128(0x5052_0001));
        let ok_id = JournalId::from_uuid(uuid::Uuid::from_u128(0x5052_0002));
        state.undo = UndoView {
            can_undo: true,
            can_redo: false,
            head_label: Some("Archive board".into()),
            total_recent: 2,
            recent: vec![
                UndoLabel {
                    id: blocked_id,
                    label: "Archive board".into(),
                    payload: Some("Board 1".into()),
                    redo_delete: None,
                    not_undoable: Some(NotUndoableReason::BoardCeremony),
                },
                UndoLabel {
                    id: ok_id,
                    label: "Edit task".into(),
                    payload: Some("alpha".into()),
                    redo_delete: None,
                    not_undoable: None,
                },
            ],
            branch_children: vec![],
            redo_delete: None,
        };
        let mut harness = PickerHarness::mount(state, UiSettings::default());
        harness.dispatch(ActionId::AppUndoBranches);
        let rows = harness.keyboard().get_undo_picker_target_rows();
        assert_eq!(rows.row_count(), 2);
        assert!(
            !rows.row_data(0).expect("row 0").undoable,
            "BoardCeremony row projects undoable == false"
        );
        assert!(
            rows.row_data(1).expect("row 1").undoable,
            "normal row projects undoable == true"
        );

        // Clicking the disabled row is a no-op (picker stays open, zero dispatch).
        harness
            .handle
            .window()
            .invoke_undo_target_picked(blocked_id.as_uuid().to_string().into());
        harness.advance();
        assert!(harness.open(), "disabled row click does not close picker");
        assert_eq!(harness.engine.drain(), Vec::<StateCommand>::new());

        // Keyboard invoking the disabled row (index 2) is also a no-op.
        harness.stroke(stroke::parse("Down").expect("Down"));
        harness.stroke(stroke::parse("Down").expect("Down"));
        assert_eq!(harness.cursor(), 2);
        harness.stroke(stroke::parse("Return").expect("Return"));
        assert!(harness.open(), "disabled row invoke does not close picker");
        assert_eq!(harness.engine.drain(), Vec::<StateCommand>::new());
    });
}

/// US-52/S2 (W-6, #812): `UndoView::total_recent` drives the picker's window
/// caption — non-empty when truncated (`total_recent > recent.len()`) and
/// empty when the full line fits inside the window.
#[test]
fn us52_s2_window_caption_derived() {
    picker_journey(|| {
        let (_fx, mut state) = fixture::golden_state();
        let make_row = |n: u128| UndoLabel {
            id: JournalId::from_uuid(uuid::Uuid::from_u128(0x5052_1000 + n)),
            label: "Edit task".into(),
            payload: None,
            redo_delete: None,
            not_undoable: None,
        };
        // Full line fits (3 of 3) -> empty window caption.
        state.undo = UndoView {
            can_undo: true,
            can_redo: false,
            head_label: Some("Edit task".into()),
            total_recent: 3,
            recent: (0..3).map(make_row).collect(),
            branch_children: vec![],
            redo_delete: None,
        };
        let mut harness = PickerHarness::mount(state.clone(), UiSettings::default());
        harness.dispatch(ActionId::AppUndoBranches);
        assert!(
            harness
                .keyboard()
                .get_undo_picker_window_caption()
                .is_empty(),
            "no truncation suffix when total_recent <= recent.len()"
        );

        // Truncated line (10 of 15) -> engine-derived non-empty window caption.
        state.undo = UndoView {
            can_undo: true,
            can_redo: false,
            head_label: Some("Edit task".into()),
            total_recent: 15,
            recent: (0..10).map(make_row).collect(),
            branch_children: vec![],
            redo_delete: None,
        };
        harness.engine.replace_state(state, &harness.handle);
        harness.advance();
        harness.dispatch(ActionId::AppUndoBranches);
        assert!(
            !harness
                .keyboard()
                .get_undo_picker_window_caption()
                .is_empty(),
            "truncation caption populates when total_recent > recent.len()"
        );
    });
}

/// US-53/S1 (W-7, #1379): starting habit tracking makes the status-bar
/// tracking chip visible (with stop action on desktop; display-only without
/// stop action in kiosk mode).
#[test]
fn us53_s1_habit_tracking_chip_visible() {
    // Desktop: start habit tracking -> chip + stop button visible.
    let (_fx, mut state) = fixture::journey_state();
    state.tracking.entries.clear();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = seed_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_tracking_chip_visible());
        harness.handle.window().invoke_habits_track_asked(0);
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::StartHabitTracking { habit }]);
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_tracking_chip_visible(),
            "status-bar tracking chip mounts for a running habit"
        );
        assert!(
            harness.handle.window().get_tracking_chip_action_visible(),
            "desktop shows the tracking chip stop action"
        );
        assert!(
            !harness.handle.window().get_tracking_chip().is_empty(),
            "tracking chip carries a non-empty derived label"
        );
    });

    // Kiosk: running habit shows the chip without the stop action.
    let (_fx, mut kiosk_state) = fixture::journey_state();
    kiosk_state.tracking.entries.clear();
    let kiosk_board = *kiosk_state.boards.keys().next().expect("fixture board");
    let kiosk_habit = seed_habit(&mut kiosk_state, kiosk_board);
    seed_open_habit_entry(&mut kiosk_state, kiosk_habit);
    picker_journey(move || {
        let settings = UiSettings {
            kiosk: true,
            ..UiSettings::default()
        };
        let mut harness = PickerHarness::mount(kiosk_state, settings);
        harness.advance();
        assert!(
            harness.handle.window().get_tracking_chip_visible(),
            "kiosk displays running habit chip"
        );
        assert!(
            !harness.handle.window().get_tracking_chip_action_visible(),
            "kiosk hides the stop action"
        );
    });
}

/// US-53/S2 (W-8, #1379): clicking the status-bar tracking chip's stop button
/// dispatches `StateCommand::StopTracking`, closing the open habit time entry
/// and hiding the chip.
#[test]
fn us53_s2_stop_closes_habit() {
    let (_fx, mut state) = fixture::journey_state();
    state.tracking.entries.clear();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = seed_habit(&mut state, board);
    let entry_id = seed_open_habit_entry(&mut state, habit);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_tracking_chip_visible());
        harness.handle.window().invoke_tracking_chip_stop_clicked();
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::StopTracking]);
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        assert!(
            harness.engine.snapshot().habits.time_log[&entry_id]
                .end
                .is_some(),
            "StopTracking closed the open habit time entry"
        );
        assert!(
            !harness.handle.window().get_tracking_chip_visible(),
            "tracking chip hides once habit entry closes"
        );
    });
}

/// US-54/S1 (W-9, #1700): logging a habit while its timer is running
/// dispatches `StateCommand::LogHabit`, closing that habit's open time entry
/// and hiding the tracking chip.
#[test]
fn us54_s1_log_habit_closes_own_open_time_entry() {
    let (_fx, mut state) = fixture::journey_state();
    state.tracking.entries.clear();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = seed_habit(&mut state, board);
    let entry_id = seed_open_habit_entry(&mut state, habit);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_tracking_chip_visible());
        harness.handle.window().invoke_habits_log_clicked(0);
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::LogHabit { habit }]);
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        assert!(
            harness.engine.snapshot().habits.time_log[&entry_id]
                .end
                .is_some(),
            "LogHabit closed the habit's own open time entry"
        );
        assert!(
            !harness.handle.window().get_tracking_chip_visible(),
            "tracking chip hides after LogHabit closes the open timer"
        );
    });
}
