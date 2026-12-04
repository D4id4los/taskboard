// SPDX-License-Identifier: AGPL-3.0-only

//! The M3a journeys (the 2026-12-03 accepted UX journey plan's §8
//! evidence file):
//! - US-81 (#1777 + #1463, ruling 44b): the window-level board-delete
//!   & redo `ConfirmStrip` mounts in `AppWindow` chrome below the
//!   Toolbar on every view — arming `Flow::ConfirmBoardDeleteRedo`
//!   from `Today`, `Review`, or `TaskDetail` (branch pick or bare
//!   `AppRedo`) shows the Confirm/Cancel affordances immediately;
//!   Confirm dispatches the exact consented command once, Cancel and
//!   raw `Escape` disarm with zero commands and keep the active view.
//! - US-82/S3 (ruling 44b): the migrated `ConfirmStrip` consumers
//!   route their exact existing commands on Confirm and disarm with
//!   zero commands on Cancel across the three visual anatomies
//!   (inline icon — review journal delete; framed icon destructive —
//!   labels delete; framed icon non-destructive — habits restore).
//!   The presentation tones, the dynamic min-height, and the
//!   `ConfirmButtonStyle.text` busy gate are the `small_widget_probe`'s
//!   tier (`us82_s1`/`us82_s2`); the settings/status text strips'
//!   seams stay covered by the files-roster suite.
//! - US-84/S2 (ruling 45b): the `TaskView` conditional `if` mounts
//!   preserve the task-detail keyboard control ladder (the focus
//!   posture, the F2 title walk, the series chords).

use crate::journeys_support::{label_journey_mount, label_journey_state};
use crate::support;
use crate::undo_picker_journeys_support::{PickerHarness, picker_journey};

use support::driver::JourneyDriver as _;
use support::fixture;

use slint::ComponentHandle as _;
use slint::Model as _;
use taskboard_domain::ids::{BoardId, HabitId, JournalId};
use taskboard_domain::{
    AppState, RedoConsent, RedoDeleteTarget, StateCommand, UndoLabel, UndoView,
};
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::View;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke;

/// The undo history with one `DeleteBoard` branch child (the
/// branch-picker's consent row) and no redo head — the targeted
/// arming leg's fixture.
fn state_with_delete_branch() -> (AppState, BoardId, JournalId) {
    let (_fx, mut state) = fixture::two_board_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let branch_id = JournalId::from_uuid(uuid::Uuid::from_u128(0x4d33_0001));
    state.undo = UndoView {
        can_undo: true,
        can_redo: true,
        head_label: Some("Edit task".into()),
        total_recent: 1,
        recent: vec![UndoLabel {
            id: branch_id,
            label: "Edit task".into(),
            payload: Some("alpha".into()),
            redo_delete: None,
            not_undoable: None,
        }],
        branch_children: vec![UndoLabel {
            id: branch_id,
            label: "Delete board".into(),
            payload: Some("Board 1".into()),
            redo_delete: Some(board),
            not_undoable: None,
        }],
        redo_delete: None,
    };
    (state, board, branch_id)
}

/// The undo history with a `DeleteBoard` redo head (the bare
/// `AppRedo` arming leg's fixture).
fn state_with_redo_head() -> (AppState, BoardId, JournalId) {
    let (_fx, mut state) = fixture::two_board_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let entry = JournalId::from_uuid(uuid::Uuid::from_u128(0x4d33_0002));
    state.undo = UndoView {
        can_undo: true,
        can_redo: true,
        head_label: Some("Delete board".into()),
        total_recent: 1,
        recent: vec![UndoLabel {
            id: entry,
            label: "Delete board".into(),
            payload: Some("Board 1".into()),
            redo_delete: Some(board),
            not_undoable: None,
        }],
        branch_children: vec![],
        redo_delete: Some(RedoDeleteTarget { entry, board }),
    };
    (state, board, entry)
}

/// Steps the `NavNextView` cycle until the target view is active
/// (bounded — the cycle wraps, so the bound is the full cycle twice;
/// the mount's initial root is harness-dependent, the loop is not).
fn navigate_to(harness: &mut PickerHarness, target: View) {
    for _ in 0..10 {
        if harness.handle.window().get_current_view() == target {
            return;
        }
        harness.dispatch(ActionId::NavNextView);
    }
    panic!("the view cycle never reached {target:?}");
}

/// Arms the board-delete redo confirmation from the branch picker on
/// the current view.
fn arm_via_branch_pick(harness: &mut PickerHarness, branch: JournalId) {
    harness.dispatch(ActionId::AppUndoBranches);
    harness
        .handle
        .window()
        .invoke_undo_branch_picked(branch.as_uuid().to_string().into());
    harness.advance();
}

/// US-81/S1 (AC-1, #1777): arming the board-delete redo on `Today`,
/// `Review`, or `TaskDetail` mounts the window-level strip immediately —
/// both affordances resolve in the accessibility tree with non-zero
/// realized boxes (the element-tree oracle the pre-lift tree lacks:
/// the strip lived inside the unmounted `BoardView`).
#[test]
fn us81_s1_board_delete_redo_strip_mounts_on_today_review_and_task_detail() {
    for view in [View::TaskDetail, View::Review, View::Today] {
        picker_journey(move || {
            let (state, _board, branch) = state_with_delete_branch();
            let mut harness = PickerHarness::mount(state, UiSettings::default());
            navigate_to(&mut harness, view);
            assert_eq!(harness.handle.window().get_current_view(), view);
            arm_via_branch_pick(&mut harness, branch);
            assert!(harness.handle.window().get_board_delete_armed());
            assert_eq!(
                harness.engine.drain(),
                Vec::<StateCommand>::new(),
                "arming dispatches zero commands"
            );
            let confirm = harness
                .driver
                .find_by_label("Confirm delete board")
                .expect("the confirm affordance mounts on the active view");
            let cancel = harness
                .driver
                .find_by_label("Cancel delete board")
                .expect("the cancel affordance mounts on the active view");
            assert!(
                confirm.size().width > 0.0 && confirm.size().height > 0.0,
                "the confirm affordance realizes a non-zero box"
            );
            assert!(
                cancel.size().width > 0.0 && cancel.size().height > 0.0,
                "the cancel affordance realizes a non-zero box"
            );
        });
    }

    // The bare `AppRedo` twin (the redo head's consent grammar) on
    // Today.
    picker_journey(|| {
        let (state, _board, _entry) = state_with_redo_head();
        let mut harness = PickerHarness::mount(state, UiSettings::default());
        navigate_to(&mut harness, View::Today);
        assert_eq!(harness.handle.window().get_current_view(), View::Today);
        harness.dispatch(ActionId::AppRedo);
        assert!(harness.handle.window().get_board_delete_armed());
        assert!(
            harness
                .driver
                .find_by_label("Confirm delete board")
                .is_some(),
            "the bare-redo arm mounts the window-level strip too"
        );
        assert_eq!(harness.engine.drain(), Vec::<StateCommand>::new());
    });
}

/// US-81/S2 (AC-2/AC-3, #1777): Confirm dispatches the exact
/// consented command once and unmounts the strip (`RedoTo` targeted
/// from the branch pick, `Redo` bare from the redo head); Cancel and
/// raw `Escape` disarm with zero commands and keep `current-view`
/// unchanged (Escape from `TaskDetail` does NOT navigate out of the
/// detail).
#[test]
fn us81_s2_board_delete_redo_strip_confirms_and_cancels_from_non_board_views() {
    // Confirm: targeted branch pick on Today.
    picker_journey(|| {
        let (state, _board, branch) = state_with_delete_branch();
        let mut harness = PickerHarness::mount(state, UiSettings::default());
        navigate_to(&mut harness, View::Today);
        arm_via_branch_pick(&mut harness, branch);
        harness.driver.click_by_label("Confirm delete board");
        harness.advance();
        assert!(!harness.handle.window().get_board_delete_armed());
        assert!(
            harness
                .driver
                .find_by_label("Confirm delete board")
                .is_none(),
            "confirm unmounts the strip"
        );
        assert_eq!(
            harness.engine.drain(),
            vec![StateCommand::RedoTo {
                target: branch,
                consent: RedoConsent::ForEntry(branch),
            }],
        );
    });

    // Confirm: bare redo head on TaskDetail.
    picker_journey(|| {
        let (state, _board, entry) = state_with_redo_head();
        let mut harness = PickerHarness::mount(state, UiSettings::default());
        navigate_to(&mut harness, View::TaskDetail);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);
        harness.dispatch(ActionId::AppRedo);
        assert!(harness.handle.window().get_board_delete_armed());
        harness.driver.click_by_label("Confirm delete board");
        harness.advance();
        assert!(!harness.handle.window().get_board_delete_armed());
        assert_eq!(
            harness.engine.drain(),
            vec![StateCommand::Redo {
                consent: RedoConsent::ForEntry(entry),
            }],
        );
    });

    // Cancel legs: zero commands, disarm, the active view stays.
    for view in [View::Review, View::Today] {
        picker_journey(move || {
            let (state, _board, branch) = state_with_delete_branch();
            let mut harness = PickerHarness::mount(state, UiSettings::default());
            navigate_to(&mut harness, view);
            arm_via_branch_pick(&mut harness, branch);
            harness.driver.click_by_label("Cancel delete board");
            harness.advance();
            assert!(!harness.handle.window().get_board_delete_armed());
            assert!(
                harness
                    .driver
                    .find_by_label("Cancel delete board")
                    .is_none(),
                "cancel unmounts the strip"
            );
            assert_eq!(harness.handle.window().get_current_view(), view);
            assert_eq!(harness.engine.drain(), Vec::<StateCommand>::new());
        });
    }

    // Escape legs: raw Escape disarms in place — zero commands, the
    // view unchanged (TaskDetail is NOT navigated out of).
    for view in [View::TaskDetail, View::Today] {
        picker_journey(move || {
            let (state, _board, branch) = state_with_delete_branch();
            let mut harness = PickerHarness::mount(state, UiSettings::default());
            navigate_to(&mut harness, view);
            arm_via_branch_pick(&mut harness, branch);
            harness.stroke(stroke::parse("Escape").expect("Escape parses"));
            assert!(!harness.handle.window().get_board_delete_armed());
            assert_eq!(harness.handle.window().get_current_view(), view);
            assert_eq!(harness.engine.drain(), Vec::<StateCommand>::new());
        });
    }
}

/// US-82/S3 (ruling 44b): the migrated strips keep their routing —
/// Confirm dispatches the site's exact existing command once, Cancel
/// disarms with zero commands, across the three visual anatomies:
/// inline icon (review journal delete), framed icon destructive
/// (labels delete), framed icon non-destructive (habits restore).
#[test]
fn us82_s3_migrated_confirm_strips_route_confirm_cancel_and_busy_gates() {
    // Inline icon, destructive: the review journal's armed delete.
    // (The journal section sits below the review page's fold; the
    // tall window keeps the ledger and its strip inside the a11y
    // enumeration — the affordances must be on-screen to be
    // clickable.)
    let (entry_id, state) = journal_ledger_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 2600);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert_eq!(window.get_current_view(), View::Review);
        assert_eq!(
            window.get_review_model().reflection_rows.row_count(),
            1,
            "the ledger renders the seeded row"
        );
        window.invoke_reflection_remove_clicked(0);
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "arming dispatches nothing"
        );
        harness.driver.click_by_label("Confirm delete entry");
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::DeleteReflection { id }] => assert_eq!(*id, entry_id),
            other => panic!("the confirm routed the exact command, got {other:?}"),
        }
        window.invoke_reflection_remove_clicked(0);
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Cancel delete entry");
        harness.driver.advance_time(0);
        assert_eq!(
            harness.engine.drain(),
            Vec::<StateCommand>::new(),
            "cancel disarms without dispatching"
        );
    });

    // Framed icon, destructive: the labels overlay's armed delete.
    let (_fx, state, green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_delete_clicked(0);
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "arming dispatches nothing"
        );
        harness.driver.click_by_label("Confirm delete");
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::DeleteLabel { id }] => assert_eq!(*id, green),
            other => panic!("the confirm routed the exact command, got {other:?}"),
        }
        window.invoke_labels_overlay_delete_clicked(0);
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Cancel delete");
        harness.driver.advance_time(0);
        assert_eq!(harness.engine.drain(), Vec::<StateCommand>::new());
    });

    // Framed icon, non-destructive: the deleted-habits roster's
    // armed restore. (The roster section sits below the today page's
    // fold; the tall window keeps the strip inside the a11y
    // enumeration.)
    let (_fx, mut state) = fixture::golden_state();
    let gone = seed_tombstoned_habit(&mut state);
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 2600);
        harness.press(ActionId::NavNextView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavNextView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavNextView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavNextView);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_current_view(), View::Today);
        harness
            .handle
            .window()
            .invoke_habits_habit_restore_requested(0);
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "arming dispatches nothing"
        );
        harness.driver.click_by_label("Confirm restore");
        harness.driver.advance_time(0);
        assert_eq!(
            harness.engine.drain(),
            vec![StateCommand::RestoreHabit { id: gone }],
        );
        harness
            .handle
            .window()
            .invoke_habits_habit_restore_requested(0);
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Cancel restore");
        harness.driver.advance_time(0);
        assert_eq!(harness.engine.drain(), Vec::<StateCommand>::new());
    });
}

/// US-84/S2 (ruling 45b): the `TaskView` conditional `if` mounts
/// preserve the task-detail keyboard control ladder — the mount is
/// focus-silent (`EditingFacts.text_focus_count == 0`: neither
/// `effort-field`'s explicit opt-out nor `RuleList::custom-field`'s
/// inherited default steals focus), the F2 title walk and its Escape
/// discard run through the explicit-autofocus `title-field`, the rule
/// cursor arms and its Ctrl+Shift+a disarm clears, the Ctrl+Shift+y
/// series pause opens with the pause field focused, and the
/// `RecurEditor` / `ExportDialog` mounts stay focus-silent with a
/// clean zero-command Escape.
#[test]
#[allow(clippy::too_many_lines)] // the three legs are one journey spec's
// evidence (US-84/S2); splitting them would orphan the shared helper reads
fn us84_s2_task_view_if_mounts_preserve_control_ladder_and_chords() {
    let (fx, mut state) = fixture::golden_state();
    let _rule = fixture::add_armed_rule(&mut state, fx.task0, 0x4d33);
    seed_daily_recur(&mut state, fx.task0);
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        // The detail open over the fixture's first board card (the
        // shared mount shape).
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::TaskDetail,
            "the fixture task owns the detail"
        );

        // The mount is focus-silent.
        assert_eq!(
            text_focus(harness),
            0,
            "neither the effort field nor the rule list's custom field steals focus on mount"
        );

        // The F2 title walk: the explicit-autofocus title field takes
        // focus; Escape discards cleanly.
        harness.press(ActionId::TaskTitleEdit);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().edit_open,
            "the title edit arms"
        );
        assert_eq!(
            text_focus(harness),
            1,
            "the title field's autofocus opt-in holds the one focus"
        );
        harness.stroke(stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().edit_open,
            "Escape discards the title edit"
        );
        assert_eq!(text_focus(harness), 0);
        harness.assert_commands(&[]);

        // The rule cursor: the vertical arms at row 0, the disarm
        // chord clears.
        harness.press(ActionId::NavFocusDown);
        harness.driver.advance_time(0);
        assert!(
            rule_row_zero(harness).selected,
            "the arming stroke lands the cursor on row 0"
        );
        harness.stroke(stroke::parse("Ctrl+Shift+a").expect("the disarm chord parses"));
        harness.driver.advance_time(0);
        assert!(
            !rule_row_zero(harness).selected,
            "the disarm chord clears the cursor"
        );
        harness.assert_commands(&[]);

        // The series pause chord: the pause field takes focus on
        // mount (the explicit opt-in — the typed focus-count seam;
        // the P5 record: a conditional mount's focus state is not
        // reliably label-readable, the count is the oracle).
        harness.stroke(stroke::parse("Ctrl+Shift+y").expect("the pause chord parses"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().recur_pause_open,
            "the chord opens the pause editor"
        );
        assert_eq!(
            text_focus(harness),
            1,
            "the pause field's autofocus opt-in holds the focus"
        );
        // The focused field owns the strokes (the insert mask); the
        // pause editor's disarm is the Cancel affordance's seam. (The
        // pause editor's disarm is not a flow end — the D20 reset
        // seams don't run here, so the focused field's unmount leaves
        // the count at its mount value; the recur/export legs below
        // mount from their own fresh journeys to read clean
        // postures.)
        harness.driver.click_by_label("Cancel pause");
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().recur_pause_open,
            "the cancel affordance disarms the pause editor"
        );
        harness.assert_commands(&[]);
    });

    // The recur editor mounts focus-silent; Escape closes with zero
    // commands (the fresh mount reads the clean posture).
    let (fx, mut state) = fixture::golden_state();
    seed_daily_recur(&mut state, fx.task0);
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::SeriesEdit);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_recur_editor_open());
        assert_eq!(
            text_focus(harness),
            0,
            "none of the multi-field TippedFields steals focus on open"
        );
        harness.stroke(stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_recur_editor_open());
        harness.assert_commands(&[]);
    });

    // The export dialog mounts focus-silent; Escape closes with zero
    // commands.
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.handle.dispatch_action(ActionId::ExportDialogOpen);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_export_dialog_mounted());
        assert_eq!(
            text_focus(harness),
            0,
            "none of the filter/destination TippedFields steals focus on open"
        );
        harness.stroke(stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_export_dialog_mounted());
        harness.assert_commands(&[]);
    });
}

/// The `EditingFacts` focus count (the text field's focus seam — the
/// mount posture's observable).
fn text_focus(harness: &support::harness::Harness) -> i32 {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::EditingFacts>()
        .get_text_focus_count()
}

/// A `Daily { every: 2 }` head rule on the fixture task (the recur
/// editor and the pause chord arm against a recurring task).
fn seed_daily_recur(state: &mut AppState, task: taskboard_domain::TaskId) {
    let recur = taskboard_domain::RecurRule {
        series: taskboard_domain::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(42)),
        anchor: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).expect("fixture date"),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::EveryDays::new(2).expect("valid interval"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
    };
    state.tasks.get_mut(&task).expect("fixture task").recur = Some(recur);
}

/// The rule list's first row (the projection the cursor's emphasis
/// reads).
fn rule_row_zero(harness: &support::harness::Harness) -> taskboard_ui_slint::RuleRowModel {
    harness
        .handle
        .window()
        .get_task_model()
        .rules
        .row_data(0)
        .expect("the seeded rule row renders")
}

/// The review journal ledger with exactly one row (the strip leg's
/// fixture; the tombstone-derive is the fold suite's oracle).
fn journal_ledger_state() -> (taskboard_domain::ReflectionId, AppState) {
    let now = chrono::Utc::now();
    let (_fixture, mut state) = fixture::golden_state_at(now);
    state.reflection.entries.clear();
    let attributes = taskboard_domain::ReflectionAttributes {
        mood: taskboard_domain::reflection::Rating::try_new(3).ok(),
        energy: None,
        flags: std::collections::BTreeSet::from([taskboard_domain::HealthFlag::GoodDay]),
        extra_flags: std::collections::BTreeSet::default(),
    };
    let entry_id = fixture::add_reflection(&mut state, "steady day", attributes, now);
    (entry_id, state)
}

/// Seeds one tombstoned habit (the restore strip's roster row).
fn seed_tombstoned_habit(state: &mut AppState) -> HabitId {
    let board = *state.boards.keys().next().expect("fixture board");
    let now = chrono::Utc::now();
    let id = HabitId::from_uuid(uuid::Uuid::now_v7());
    state.habits.habits.insert(
        id,
        taskboard_domain::habit::Habit {
            id,
            board,
            title: "buried-habit".into(),
            description: String::new(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(2).expect("valid quota"),
            ),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: taskboard_domain::habit::HabitClocks::all(now),
            continued_from: None,
            deleted: true,
            by: None,
            paused_until: None,
        },
    );
    state.roster.tombstoned_habits = vec![taskboard_domain::RestoreRow {
        id,
        name: "buried-habit".into(),
    }];
    id
}
