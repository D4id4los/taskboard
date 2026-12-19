// SPDX-License-Identifier: AGPL-3.0-only

//! Batch 2b keymap and history polish journeys (`#1638`, `#1711`,
//! `#1712`, `#1724`, `#1360`): step-ID-nominated evidence for
//! `.artifacts/plans/2026-12-02-batch2b-keymap-history-polish-ux-plan.md`.

use crate::support;

use slint::{ComponentHandle as _, Model as _};
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use taskboard_domain::{
    AppState, HabitId, HabitTarget, NonZeroCount, TimeEntry, TimeEntryId, TimeEntryKind,
};
use taskboard_ui_slint::actions::{ActionId, ContextId};
use taskboard_ui_slint::keymap::stroke::{self, Stroke};
use taskboard_ui_slint::keymap::{Keymap, Preset, RawKeymap};
use taskboard_ui_slint::{HabitAnchorFacts, UiSettings, View};

fn parse(spelling: &str) -> Stroke {
    stroke::parse(spelling).unwrap_or_else(|e| panic!("{spelling} parses: {e}"))
}

fn seed_closed_entry(state: &mut AppState, task: taskboard_domain::TaskId) {
    let start = fixture::PINNED_NOW - chrono::Duration::hours(2);
    let end = fixture::PINNED_NOW - chrono::Duration::hours(1);
    let entry_id = TimeEntryId::from_uuid(uuid::Uuid::from_u128(0xB2B0_0001));
    let task_title = state
        .tasks
        .get(&task)
        .map_or_else(String::new, |t| t.title.clone());
    state.tracking.entries.insert(
        entry_id,
        TimeEntry {
            id: entry_id,
            task,
            task_title,
            start,
            end: Some(end),
            created_at: start,
            updated_at: end,
            kind: TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        },
    );
}

fn today_task_journey(kiosk: bool, verify: impl FnOnce(&mut Harness, usize) + Send + 'static) {
    let (fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    seed_closed_entry(&mut state, fx.task1);
    let expected_entries = state
        .tracking
        .entries
        .values()
        .filter(|entry| entry.task == fx.task1)
        .count();
    assert!(
        expected_entries >= 1,
        "fixture must contain at least the seeded closed time entry"
    );
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        kiosk,
        ..UiSettings::default()
    };
    support::harness::run_journey_no_escape_with_settings(state, settings, move |harness| {
        harness.driver.advance_time(0);
        if harness.handle.window().get_current_view() != View::Today {
            harness.handle.dispatch_action(ActionId::ViewToday);
            harness.driver.advance_time(0);
        }
        // Move the Today walk cursor onto the first item (the overdue task row).
        harness.handle.dispatch_action(ActionId::NavFirstItem);
        harness.driver.advance_time(0);
        verify(harness, expected_entries);
    });
}

/// US-1/S1 (`#1711`, `#1638`): pressing `Ctrl+Shift+i` (`HabitHistory`)
/// over a focused task row on Today (desktop) opens the task's
/// `TrackEntries` overlay directly over Today with that task's entries
/// populated — without navigating to `TaskDetail`. On kiosk it refuses.
#[test]
fn us1_s1_today_task_history_opens() {
    today_task_journey(false, |harness, expected_entries| {
        assert_eq!(harness.handle.window().get_current_view(), View::Today);
        assert!(!harness.handle.window().get_task_model().track_entries_open);

        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert_eq!(
            window.get_current_view(),
            View::Today,
            "TrackEntries must mount directly over Today without switching to TaskDetail"
        );
        let model = window.get_task_model();
        assert!(
            model.track_entries_open,
            "Ctrl+Shift+i over a Today task row opens TrackEntries"
        );
        assert_eq!(
            model.track_entries.row_count(),
            expected_entries,
            "TrackEntries mounted over Today must populate the focused task's entries"
        );
        assert!(
            !model.track_entries_total.is_empty(),
            "TrackEntries mounted over Today must populate the task's tracked total"
        );
    });

    // Kiosk gate (US-1 AC-3): inert on kiosk.
    today_task_journey(true, |harness, _expected_entries| {
        assert_eq!(harness.handle.window().get_current_view(), View::Today);
        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert_eq!(window.get_current_view(), View::Today);
        assert!(
            !window.get_task_model().track_entries_open,
            "Ctrl+Shift+i on a Today task row must not mount TrackEntries on kiosk"
        );
    });

    // Subject-aware both ways + sticky `focused_habit` regression (#1711):
    // clicking a habit row button on Today sets `adapter.focused_habit`, and
    // walking back onto a task row must still open `TrackEntries` (not stale
    // `HabitHistory`), while walking onto the habit row opens `HabitHistory`.
    let (fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    seed_closed_entry(&mut state, fx.task1);
    seed_habit_with_target(
        &mut state,
        HabitTarget::PerWeek(NonZeroCount::new(3).expect("non-zero")),
    );
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_no_escape_with_settings(state, settings, move |harness| {
        harness.driver.advance_time(0);
        if harness.handle.window().get_current_view() != View::Today {
            harness.handle.dispatch_action(ActionId::ViewToday);
            harness.driver.advance_time(0);
        }
        // Trigger a habit row action to arm `adapter.focused_habit`, then walk
        // onto the first Today item (task row).
        harness.handle.window().invoke_habits_log_clicked(0);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavFirstItem);
        harness.driver.advance_time(0);

        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().track_entries_open,
            "Ctrl+Shift+i over a Today task row must open TrackEntries even after a habit button click"
        );
        assert!(
            !harness.handle.window().get_habit_history_open(),
            "stale focused_habit must not hijack Ctrl+Shift+i on a Today task row"
        );

        // Dismiss back to Today, walk onto the habit row, and confirm
        // `Ctrl+Shift+i` opens `HabitHistory` (not `TrackEntries`).
        harness.stroke(parse("Escape"));
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);

        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habit_history_open(),
            "Ctrl+Shift+i over a Today habit row must open HabitHistory"
        );
        assert!(
            !harness.handle.window().get_task_model().track_entries_open,
            "Ctrl+Shift+i over a Today habit row must not open TrackEntries"
        );
    });
}

/// US-1/S2 (`#1711`, `#1638`): dismissing `TrackEntries` mounted over
/// Today via `Escape` or outside-scrim dismiss closes the overlay cleanly
/// back to Today with walk focus preserved on the task row.
#[test]
fn us1_s2_today_task_history_dismisses() {
    today_task_journey(false, |harness, _expected_entries| {
        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().track_entries_open);

        harness.stroke(parse("Escape"));
        harness.driver.advance_time(0);

        {
            let window = harness.handle.window();
            assert_eq!(
                window.get_current_view(),
                View::Today,
                "dismissing TrackEntries returns cleanly to Today"
            );
            assert!(
                !window.get_task_model().track_entries_open,
                "Escape dismisses the TrackEntries modal over Today"
            );
        }

        // Focus preserved on the Today task row: pressing `Ctrl+Shift+i`
        // again reopens `TrackEntries`, and the dismiss seam closes it.
        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().track_entries_open,
            "walk focus on the Today task row must survive Escape dismissal"
        );

        harness
            .handle
            .window()
            .invoke_track_entries_dismiss_requested();
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert_eq!(window.get_current_view(), View::Today);
        assert!(
            !window.get_task_model().track_entries_open,
            "dismiss callback closes the TrackEntries modal back to Today"
        );
    });
}

fn seed_habit_with_target(state: &mut AppState, target: HabitTarget) {
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = taskboard_domain::habit::Habit {
        id: HabitId::from_uuid(uuid::Uuid::from_u128(0xB2B0_1712)),
        board,
        title: "Stretch".into(),
        description: String::new(),
        target,
        order: 0,
        anchor_time: None,
        anchor_day: None,
        scheduled_days: None,
        reminder: None,
        clocks: taskboard_domain::habit::HabitClocks::all(fixture::PINNED_NOW),
        continued_from: None,
        deleted: false,
        by: None,
        paused_until: None,
        pause_span: None,
    };
    state.habits.habits.insert(habit.id, habit);
}

fn today_habit_anchor_journey(
    target: HabitTarget,
    kiosk: bool,
    tight_viewport: bool,
    verify: impl FnOnce(&mut Harness) + Send + 'static,
) {
    let (_fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    seed_habit_with_target(&mut state, target);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        kiosk,
        ..UiSettings::default()
    };
    support::harness::run_journey_no_escape_with_settings(state, settings, move |harness| {
        if tight_viewport {
            harness
                .handle
                .window()
                .window()
                .set_size(slint::LogicalSize::new(480.0, 400.0));
        }
        harness.driver.advance_time(0);
        if harness.handle.window().get_current_view() != View::Today {
            harness.handle.dispatch_action(ActionId::ViewToday);
            harness.driver.advance_time(0);
        }
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        verify(harness);
    });
}

/// US-2/S1 (`#1712`): `HabitEdit` (`Return`) opens the habit editor with
/// keyboard focus on Title (`0`), never `Snooze` (`5`), and `page` at top.
#[test]
fn us2_s1_habit_edit_focuses_title() {
    let per_week = HabitTarget::PerWeek(NonZeroCount::new(3).expect("non-zero"));
    today_habit_anchor_journey(per_week, false, true, |harness| {
        harness.stroke(parse("Return"));
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert_eq!(window.get_current_view(), View::TaskDetail);
        assert!(window.get_task_model().is_habit);

        let facts = window.global::<HabitAnchorFacts>();
        assert_eq!(
            facts.get_focused_control(),
            0,
            "HabitEdit must focus the Title field (0), never Snooze (5)"
        );
        assert!(
            facts.get_page_viewport_y().abs() < 0.5,
            "HabitEdit Default must keep page scrolled to top, got {}",
            facts.get_page_viewport_y()
        );

        // Cancel returns cleanly to Today.
        window.invoke_habit_editor_cancelled();
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_current_view(), View::Today);
    });
}

/// US-2/S2 (`#1712`): `HabitScheduleEdit` (`Ctrl+Alt+d`) opens the habit
/// editor focused on and scrolled to the Schedule section:
/// - `PerWeek` -> `weekday-strip` (1)
/// - `PerMonth` -> `Anchor day of month` (2)
/// - `PerDay` -> `Anchor time` fallback (3)
///
/// On kiosk it stays inert.
#[test]
fn us2_s2_habit_schedule_edit_focuses_and_scrolls() {
    let cases = [
        (
            HabitTarget::PerWeek(NonZeroCount::new(3).expect("non-zero")),
            1,
            "PerWeek schedule edit must focus weekday-strip (1)",
        ),
        (
            HabitTarget::PerMonth(NonZeroCount::new(2).expect("non-zero")),
            2,
            "PerMonth schedule edit must focus Anchor day of month (2)",
        ),
        (
            HabitTarget::PerDay(NonZeroCount::new(2).expect("non-zero")),
            3,
            "PerDay schedule edit must fall back to Anchor time (3)",
        ),
    ];

    for (target, expected_control, msg) in cases {
        today_habit_anchor_journey(target, false, true, move |harness| {
            harness.stroke(parse("Ctrl+Alt+d"));
            harness.driver.advance_time(0);

            let window = harness.handle.window();
            assert_eq!(window.get_current_view(), View::TaskDetail);
            assert!(window.get_task_model().is_habit);

            let facts = window.global::<HabitAnchorFacts>();
            assert_eq!(facts.get_focused_control(), expected_control, "{msg}");
            assert!(
                facts.get_page_viewport_y() < 0.0,
                "Schedule edit at tight 480x400 viewport must scroll page down, got {}",
                facts.get_page_viewport_y()
            );

            window.invoke_habit_editor_cancelled();
            harness.driver.advance_time(0);
            assert_eq!(harness.handle.window().get_current_view(), View::Today);
        });
    }

    // Kiosk gate (US-2 AC-4): inert on kiosk.
    let per_week = HabitTarget::PerWeek(NonZeroCount::new(3).expect("non-zero"));
    today_habit_anchor_journey(per_week, true, false, |harness| {
        harness.stroke(parse("Ctrl+Alt+d"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Today,
            "HabitScheduleEdit must be inert on kiosk"
        );
    });
}

/// US-2/S3 (`#1712`): `HabitReminderEdit` (`Ctrl+Alt+e`) opens the habit
/// editor focused on `mode-strip` (`4`) and scrolled to the Reminder
/// section. On kiosk it stays inert.
#[test]
fn us2_s3_habit_reminder_edit_focuses_and_scrolls() {
    let per_week = HabitTarget::PerWeek(NonZeroCount::new(3).expect("non-zero"));
    today_habit_anchor_journey(per_week, false, true, |harness| {
        harness.stroke(parse("Ctrl+Alt+e"));
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert_eq!(window.get_current_view(), View::TaskDetail);
        assert!(window.get_task_model().is_habit);

        let facts = window.global::<HabitAnchorFacts>();
        assert_eq!(
            facts.get_focused_control(),
            4,
            "HabitReminderEdit must focus reminder mode-strip (4)"
        );
        assert!(
            facts.get_page_viewport_y() < 0.0,
            "Reminder edit at tight 480x400 viewport must scroll page down, got {}",
            facts.get_page_viewport_y()
        );

        window.invoke_habit_editor_cancelled();
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_current_view(), View::Today);
    });

    // Kiosk gate (US-2 AC-4): inert on kiosk.
    let per_week = HabitTarget::PerWeek(NonZeroCount::new(3).expect("non-zero"));
    today_habit_anchor_journey(per_week, true, false, |harness| {
        harness.stroke(parse("Ctrl+Alt+e"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Today,
            "HabitReminderEdit must be inert on kiosk"
        );
    });
}

/// US-3/S1 (`#1724`): `Keymap::first_binding_display` filters shadowed and
/// strict-prefix-trapped candidates, Standard advertises `Alt+1`, Emacs
/// advertises `Ctrl+x Ctrl+b` (dead `Alt+Left` dropped in both), and Vi
/// keeps its unshadowed `Alt+Left`.
#[test]
fn us3_s1_shadow_aware_hints_and_nav_focus_board() {
    let today_chain = [ContextId::Today, ContextId::ViNormal, ContextId::Global];
    let board_chain = [ContextId::Board, ContextId::ViNormal, ContextId::Global];

    // Standard: `Alt+1` (dead `Alt+Left` removed).
    let standard = Keymap::from_preset(Preset::Standard);
    assert_eq!(
        standard.first_binding_display(ActionId::NavFocusBoard, &today_chain),
        Some(vec!["Alt+1".to_owned()])
    );
    assert_eq!(
        standard.first_binding_display(ActionId::NavFocusBoard, &board_chain),
        Some(vec!["Alt+1".to_owned()])
    );
    assert_ne!(
        standard.resolve(&board_chain, &[parse("Alt+Left")]),
        Some(ActionId::NavFocusBoard)
    );

    // Emacs: `Ctrl+x Ctrl+b` (dead `Alt+Left` removed), and `AppRedo`'s
    // `Ctrl+g Ctrl+/` is filtered in `Board` where lone `Ctrl+g` traps it.
    let emacs = Keymap::from_preset(Preset::Emacs);
    assert_eq!(
        emacs.first_binding_display(ActionId::NavFocusBoard, &today_chain),
        Some(vec!["Ctrl+x".to_owned(), "Ctrl+b".to_owned()])
    );
    assert_eq!(
        emacs.first_binding_display(ActionId::NavFocusBoard, &board_chain),
        Some(vec!["Ctrl+x".to_owned(), "Ctrl+b".to_owned()])
    );
    assert_eq!(
        emacs.first_binding_display(ActionId::AppRedo, &board_chain),
        None
    );

    // Vi: retains unshadowed `Alt+Left` in `Global`.
    let vi = Keymap::from_preset(Preset::Vi);
    assert_eq!(
        vi.resolve(&today_chain, &[parse("Alt+Left")]),
        Some(ActionId::NavFocusBoard)
    );
    assert_eq!(
        vi.first_binding_display(
            ActionId::NavFocusBoard,
            &[ContextId::Today, ContextId::Global]
        ),
        Some(vec!["Alt+Left".to_owned()])
    );

    // User override where a lower-context binding is shadowed skips the
    // shadowed chord and returns the resolvable fallback (or `None`).
    let mut raw = RawKeymap {
        preset: Preset::Standard,
        overrides: std::collections::BTreeMap::new(),
    };
    raw.overrides.insert(
        ActionId::NavFocusBoard.id().to_owned(),
        vec![vec!["Alt+Left".to_owned()], vec!["Alt+8".to_owned()]],
    );
    let compiled = taskboard_ui_slint::keymap::build(&raw).keymap;
    assert_eq!(
        compiled.first_binding_display(ActionId::NavFocusBoard, &board_chain),
        Some(vec!["Alt+8".to_owned()])
    );

    // Mounted `AppWindow` projects Emacs's `Ctrl+x Ctrl+b` into `nav-back-hint`.
    let (_fx, state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        keymap: emacs,
        ..UiSettings::default()
    };
    support::harness::run_journey_no_escape_with_settings(state, settings, |harness| {
        harness.driver.advance_time(0);
        let hint = harness.handle.window().get_nav_back_hint();
        let projected: Vec<String> = (0..hint.row_count())
            .filter_map(|i| hint.row_data(i).map(|s| s.to_string()))
            .collect();
        assert_eq!(
            projected,
            vec!["Ctrl+x".to_owned(), "Ctrl+b".to_owned()],
            "Emacs mounted nav-back-hint must project Ctrl+x Ctrl+b, never dead Alt+Left"
        );
    });
}

fn alarm_test_rows() -> Vec<taskboard_ui_slint::presentation::AlarmRow> {
    use taskboard_domain::{AdhocAlarmId, ReminderRef};
    use taskboard_ui_slint::presentation::AlarmRow;

    let a0 = AdhocAlarmId::from_uuid(uuid::Uuid::from_u128(0x1360_0001));
    let a1 = AdhocAlarmId::from_uuid(uuid::Uuid::from_u128(0x1360_0002));
    vec![
        AlarmRow {
            alarm: Some(a0),
            task: None,
            reminder: ReminderRef::Adhoc(a0),
            occurrence: fixture::PINNED_NOW,
            title: "first".into(),
        },
        AlarmRow {
            alarm: Some(a1),
            task: None,
            reminder: ReminderRef::Adhoc(a1),
            occurrence: fixture::PINNED_NOW,
            title: "second".into(),
        },
    ]
}

fn mount_alarm_window(
    rows: Vec<taskboard_ui_slint::presentation::AlarmRow>,
    keymap: &Keymap,
) -> (
    taskboard_ui_slint::AlarmWindow,
    tokio::sync::mpsc::Receiver<taskboard_domain::StateCommand>,
) {
    let window = taskboard_ui_slint::AlarmWindow::new().expect("AlarmWindow instantiates");
    let (tx, rx) = tokio::sync::mpsc::channel::<taskboard_domain::StateCommand>(16);
    let model: Vec<taskboard_ui_slint::AlarmRowModel> = rows
        .iter()
        .map(|row| taskboard_ui_slint::AlarmRowModel {
            title: row.title.clone().into(),
            phrase: "now".into(),
            task_anchored: row.task.is_some(),
        })
        .collect();
    let shared_rows = std::rc::Rc::new(std::cell::RefCell::new(rows));
    let snooze_lane = std::rc::Rc::new(std::cell::Cell::new(
        taskboard_ui_slint::presentation::ALARM_WINDOW_SNOOZE,
    ));
    taskboard_ui_slint::install_alarm_callbacks(&window, &tx, &shared_rows, keymap, &snooze_lane);
    window.set_rows(slint::ModelRc::new(slint::VecModel::from(model)));
    window.show().expect("show");
    support::driver::advance_probe_clock(0);
    (window, rx)
}

fn run_alarm_window_default_leg() {
    use slint::platform::{Key, WindowEvent};

    let default_rows = alarm_test_rows();
    let expected_a0 = default_rows[0].alarm.expect("the alarm-anchored row's id");
    let expected_a1 = default_rows[1].alarm.expect("the alarm-anchored row's id");
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let (window, mut rx) =
                mount_alarm_window(default_rows, &Keymap::from_preset(Preset::Standard));
            assert_eq!(window.get_selected_row(), 0);

            window.window().dispatch_event(WindowEvent::KeyPressed {
                text: Key::DownArrow.into(),
            });
            assert_eq!(window.get_selected_row(), 1, "DownArrow advances selection");

            assert_alarm_dismiss(&window, &mut rx, "d", expected_a1);

            window.window().dispatch_event(WindowEvent::KeyPressed {
                text: Key::UpArrow.into(),
            });
            assert_eq!(window.get_selected_row(), 0, "UpArrow moves selection up");

            assert_alarm_snooze_and_cancel(&window, &mut rx, "s", "c", expected_a0);

            window
                .window()
                .dispatch_event(WindowEvent::KeyPressed { text: "x".into() });
            assert!(rx.try_recv().is_err(), "unbound key must emit no command");

            window.window().dispatch_event(WindowEvent::KeyPressed {
                text: Key::Escape.into(),
            });
            support::driver::advance_probe_clock(0);
            assert!(!window.window().is_visible(), "Escape hides AlarmWindow");
            assert!(rx.try_recv().is_err(), "Escape commits nothing");
        },
    );
}

fn assert_alarm_dismiss(
    window: &taskboard_ui_slint::AlarmWindow,
    rx: &mut tokio::sync::mpsc::Receiver<taskboard_domain::StateCommand>,
    key: &str,
    expected: taskboard_domain::AdhocAlarmId,
) {
    use slint::platform::WindowEvent;
    use taskboard_domain::{ReminderRef, StateCommand};

    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: key.into() });
    assert!(matches!(
        rx.try_recv(),
        Ok(StateCommand::DismissReminder {
            reminder: ReminderRef::Adhoc(id),
            ..
        }) if id == expected
    ));
}

fn assert_alarm_snooze_and_cancel(
    window: &taskboard_ui_slint::AlarmWindow,
    rx: &mut tokio::sync::mpsc::Receiver<taskboard_domain::StateCommand>,
    snooze_key: &str,
    cancel_key: &str,
    expected: taskboard_domain::AdhocAlarmId,
) {
    use slint::platform::WindowEvent;
    use taskboard_domain::{ReminderRef, StateCommand};

    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: snooze_key.into(),
    });
    assert!(matches!(
        rx.try_recv(),
        Ok(StateCommand::SnoozeReminder {
            reminder: ReminderRef::Adhoc(id),
            ..
        }) if id == expected
    ));

    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: cancel_key.into(),
    });
    assert!(matches!(
        rx.try_recv(),
        Ok(StateCommand::CancelAdhocAlarm { alarm }) if alarm == expected
    ));
}

fn run_alarm_window_custom_override_leg() {
    use slint::platform::WindowEvent;

    let custom_rows = alarm_test_rows();
    let expected_a0 = custom_rows[0].alarm.expect("the alarm-anchored row's id");
    let mut raw = RawKeymap {
        preset: Preset::Standard,
        overrides: std::collections::BTreeMap::new(),
    };
    raw.overrides.insert(
        ActionId::AlarmDismiss.id().to_owned(),
        vec![vec!["x".to_owned()]],
    );
    raw.overrides.insert(
        ActionId::AlarmSnooze.id().to_owned(),
        vec![vec!["z".to_owned()]],
    );
    raw.overrides.insert(
        ActionId::AlarmCancel.id().to_owned(),
        vec![vec!["q".to_owned()]],
    );
    let custom_keymap = taskboard_ui_slint::keymap::build(&raw).keymap;

    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let (window, mut rx) = mount_alarm_window(custom_rows, &custom_keymap);

            for old in ["d", "s", "c"] {
                window
                    .window()
                    .dispatch_event(WindowEvent::KeyPressed { text: old.into() });
                assert!(
                    rx.try_recv().is_err(),
                    "replaced default key {old} must not fire under custom override"
                );
            }

            assert_alarm_dismiss(&window, &mut rx, "x", expected_a0);
            assert_alarm_snooze_and_cancel(&window, &mut rx, "z", "q", expected_a0);
        },
    );
}

/// `#1360`: `AlarmWindow` routes every keystroke through `intercept-key` into
/// `Keymap::resolve(&[ContextId::AlarmWindow], &[stroke])`, preserving the
/// default `Up`/`Down`/`d`/`s`/`c`/`Escape` ladder while honoring custom
/// `taskboard.toml` overrides for alarm verbs.
#[test]
fn alarm_window_intercept_key_dispatches_default_and_custom_keymap_overrides() {
    run_alarm_window_default_leg();
    run_alarm_window_custom_override_leg();
}
