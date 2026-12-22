//! The habit family's journeys (HF1's skip + pause, #955/#958, the
//! journey plan's §6 wiring rows W-1..W-4; HF2's global-undo leg of a
//! logged completion, US-3/S2, and the inline quota popover,
//! US-4/S1-S3, the 2026-11-21 habit-family UX plan's W-5/W-12
//! evidence; HF3's history dialog, streak badge and statistics,
//! W-8/W-9/W-10, US-7/US-8/US-9). Assertion discipline is the
//! journeys suite's: terminal state + the typed commands that reached
//! the fake-engine boundary; labels are addresses, never text oracles.

// SPDX-License-Identifier: AGPL-3.0-only

use crate::support;

use chrono::Datelike as _;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use crate::journeys_support::{
    click_field_centre, current_view, mask_facts, step_shift_tab, step_tab,
};
use slint::ComponentHandle as _;
use slint::Model as _;

use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::KeyboardState;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;

fn keyboard(harness: &Harness) -> KeyboardState<'_> {
    harness.handle.window().global::<KeyboardState>()
}

/// The journeys' habit fixture (the lib fixture's twin): one live
/// daily habit (quota 2) on the fixture board.
fn state_habit(
    state: &mut AppState,
    board: taskboard_domain::BoardId,
) -> taskboard_domain::HabitId {
    let habit = taskboard_domain::habit::Habit {
        id: taskboard_domain::HabitId::from_uuid(uuid::Uuid::now_v7()),
        board,
        title: "water".to_owned(),
        description: String::new(),
        target: taskboard_domain::HabitTarget::PerDay(
            taskboard_domain::NonZeroCount::new(2).unwrap(),
        ),
        order: 0,
        anchor_time: None,
        anchor_day: None,
        scheduled_days: None,
        reminder: None,
        clocks: taskboard_domain::habit::HabitClocks::all(chrono::Utc::now()),
        continued_from: None,
        deleted: false,
        paused_until: None,
        by: None,
        pause_span: None,
    };
    let id = habit.id;
    state.habits.habits.insert(habit.id, habit);
    id
}

/// The habit fixture's paused twin (US-2/S4): the same habit with a
/// standing pause through the far future.
fn state_paused_habit(state: &mut AppState, board: taskboard_domain::BoardId) {
    state_habit(state, board);
    let habit = state.habits.habits.values_mut().next().expect("one habit");
    habit.paused_until = Some(chrono::NaiveDate::from_ymd_opt(2999, 12, 31).expect("valid date"));
}

/// US-1/S1 (W-1): the habit context menu's page carries the Skip row
/// and the pause/resume pair beside the pre-existing verbs — the menu
/// arms the row subject (the open is the arm).
#[test]
fn us1_s1_skip_menu_row_arms_the_subject() {
    let (_fixture, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_context_requested(0, 120.0, 120.0);
        harness.driver.advance_time(0);
        assert!(keyboard(harness).get_menu_open(), "the menu opened");
        let entries = keyboard(harness).get_menu_entries();
        let actions: Vec<String> = (0..entries.row_count())
            .map(|i| entries.row_data(i).expect("row").action.to_string())
            .collect();
        for verb in ["habit.skip", "habit.pause", "habit.resume"] {
            assert!(
                actions.contains(&verb.to_string()),
                "the HF1 row renders: {verb} in {actions:?}"
            );
        }
    });
}

/// US-1/S2 (W-1, AC-1): activating the strip's skip affordance routes
/// the exact `StateCommand::SkipHabit` over the row (the one-shot
/// habit subject).
#[test]
fn us1_s2_skip_dispatches_the_exact_command() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_skip_asked(0);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::SkipHabit { .. }] => {}
            other => panic!("the skip routes the exact command, got {other:?}"),
        }
    });
}

/// US-1/S2 (W-11, the O-8 parity leg): the Today-context chord over
/// the walk's landing routes the same `StateCommand::SkipHabit` — the
/// keyboard path mints the one-shot habit subject exactly as the row
/// seam does (no click or menu fact needed).
#[test]
fn us1_s2_skip_key_routes_over_the_row_subject() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        // The walk enters the habits section's row (the last Today
        // section) — no pointer fact, the keyboard path alone.
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::HabitSkip);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::SkipHabit { .. }] => {}
            other => panic!("the chord routes the exact command, got {other:?}"),
        }
    });
}

/// US-1/S3 (W-2, AC-5): a skipped window renders the typed skip chip
/// on the row (display only — no command).
#[test]
fn us1_s3_row_shows_the_typed_skip_state() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    // Mark the current window skipped in the seed (the engine's
    // typed mark, read back through the projection).
    let habit = *state.habits.habits.keys().next().expect("one habit");
    let calendar = fixture::harness_calendar();
    let today = calendar.today(chrono::Utc::now());
    fixture::seed_skip(
        &mut state,
        habit,
        fixture::at_in_window(&calendar, today),
        today,
    );
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let row = harness
            .handle
            .window()
            .get_habits_model()
            .row_data(0)
            .expect("row");
        assert!(row.skip, "the typed skip state rides the row model");
        let chips: Vec<String> = (0..row.card.decorations.row_count())
            .map(|i| {
                row.card
                    .decorations
                    .row_data(i)
                    .expect("chip")
                    .label
                    .to_string()
            })
            .collect();
        assert!(
            chips.iter().any(|c| c == "skipped"),
            "the skip chip renders: {chips:?}"
        );
    });
}

/// US-2/S1 (W-3, AC-1): the pause editor mounts over the row and the
/// cancel writes nothing (the destructive-role dismissal law — zero
/// commands at the boundary).
#[test]
fn us2_s1_pause_editor_mounts_and_cancels_clean() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(window.get_habits_pause_open(), "the editor mounted");
        window.invoke_habits_pause_cancelled();
        harness.driver.advance_time(0);
        assert!(
            !window.get_habits_pause_open(),
            "the cancel dismissed the editor"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the cancel dispatched nothing"
        );
    });
}

/// US-2/S2 (W-3, AC-1): committing the typed through-date routes the
/// exact `StateCommand::PauseHabit { until: Some(date) }`.
#[test]
fn us2_s2_pause_commit_routes_the_exact_command() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        window.invoke_habits_pause_until_picked("2999-12-31".into());
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [
                StateCommand::PauseHabit {
                    pause: Some(_pause),
                    ..
                },
            ] => {}
            other => panic!("the commit routes the exact command, got {other:?}"),
        }
    });
}

/// US-2/S2 (W-3, the escape leg): a through-date before today is the
/// typed draft refusal — the notice arms, nothing reaches the
/// boundary, and the editor stays open for the correction.
#[test]
fn us2_s2_pause_past_date_refuses_and_stays_open() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        window.invoke_habits_pause_until_picked("2000-01-01".into());
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "the refused draft routes nothing"
        );
        assert!(
            window.get_habits_pause_open(),
            "the editor stays open for the correction"
        );
        assert!(
            window.get_notice_visible(),
            "the typed invalid-pause refusal surfaced"
        );
    });
}

/// US-2/S3 (W-3, AC-4): the resume affordance routes the `None` clear
/// leg (badge hygiene; the `PauseSeries` posture).
#[test]
fn us2_s3_resume_routes_the_none_clear_leg() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_paused_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_resume_asked(0);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::PauseHabit { pause: None, .. }] => {}
            other => panic!("the resume routes the clear leg, got {other:?}"),
        }
    });
}

/// US-2/S4 (W-4, AC-3): a paused habit's row renders the paused badge
/// with the through-date (display only).
#[test]
fn us2_s4_row_shows_the_paused_state() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_paused_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let row = harness
            .handle
            .window()
            .get_habits_model()
            .row_data(0)
            .expect("row");
        assert!(row.paused, "the paused bit rides the row model");
        let chips: Vec<String> = (0..row.card.decorations.row_count())
            .map(|i| {
                row.card
                    .decorations
                    .row_data(i)
                    .expect("chip")
                    .label
                    .to_string()
            })
            .collect();
        assert!(
            chips.iter().any(|c| c.starts_with("paused through")),
            "the paused badge renders the through-date: {chips:?}"
        );
    });
}

/// R-3 (the kiosk gate): the skip/pause/resume rows join the habit
/// menu's greyed set (visible-disabled, never withheld), the pause
/// editor never mounts, and the action dispatch is structurally inert
/// (the H4 editor gate's grammar).
#[test]
fn kiosk_gates_the_hf1_affordances_disabled() {
    let (_fixture, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape_with_settings(
        state,
        taskboard_ui_slint::UiSettings {
            kiosk: true,
            ..taskboard_ui_slint::UiSettings::default()
        },
        move |harness| {
            harness.driver.advance_time(0);
            let window = harness.handle.window();
            // The menu opens (reading is passive) and the HF1 rows grey.
            window.invoke_habits_context_requested(0, 120.0, 120.0);
            harness.driver.advance_time(0);
            let entries = keyboard(harness).get_menu_entries();
            let rows: Vec<_> = (0..entries.row_count())
                .map(|i| entries.row_data(i).expect("row"))
                .collect();
            for action in ["habit.skip", "habit.pause", "habit.resume"] {
                let row = rows
                    .iter()
                    .find(|r| r.action == action)
                    .unwrap_or_else(|| panic!("{action} renders, greyed"));
                assert!(!row.enabled, "{action} greys on kiosk");
            }
            // The action dispatch is structurally inert: the pause
            // editor never mounts, nothing reaches the boundary.
            harness
                .handle
                .dispatch_action(taskboard_ui_slint::actions::ActionId::HabitPause);
            harness.driver.advance_time(0);
            assert!(
                !window.get_habits_pause_open(),
                "the pause editor never mounts on kiosk"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "the kiosk dispatch sends nothing"
            );
        },
    );
}

/// US-3/S2 (R-7, #956): the logged completion reverts through the
/// GLOBAL undo line — the pre-existing `AppUndo` verb routes
/// `StateCommand::Undo` after the log; no parallel undo path exists.
#[test]
fn us3_s2_undo_reverts_the_logged_completion() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_log_clicked(0);
        harness.driver.advance_time(0);
        // The global undo verb (the pre-existing affordance, W-12's
        // changed classification): the same line every other verb
        // undoes through.
        harness.press(ActionId::AppUndo);
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::LogHabit { habit }, StateCommand::Undo]);
    });
}

/// US-4/S1 (AC-1, #961): clicking the row's progress phrase mounts
/// the quota popover seeded AT the current quota, over the phrase as
/// the anchor; the kind phrase is the row's own (locked picker).
#[test]
fn us4_s1_quota_popover_mounts_from_the_row_phrase() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(
            harness.driver.find_by_label("0/2").is_some(),
            "the row renders the clickable progress phrase"
        );
        window.invoke_habits_quota_edit_asked(0);
        harness.driver.advance_time(0);
        assert!(
            window.get_habits_quota_open(),
            "the popover mounted over the phrase"
        );
        assert_eq!(window.get_habits_quota_count(), 2, "seeded at the quota");
        assert!(window.get_habits_quota_valid(), "the seeded draft is valid");
    });
}

/// US-4/S2 (AC-2, #961): the stepper's commit routes the EXISTING
/// `UpdateHabit` with `HabitChanges { target: Some(..) }` — the
/// period kind locked to the stored row's kind (no new command).
#[test]
fn us4_s2_quota_commit_routes_update_habit() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            window.invoke_habits_quota_edit_asked(0);
            window.invoke_habits_quota_stepped(1);
            assert_eq!(window.get_habits_quota_count(), 3, "the rung stepped");
            window.invoke_habits_quota_committed();
        }
        harness.driver.advance_time(0);
        let expected = [StateCommand::UpdateHabit {
            habit,
            changes: taskboard_domain::messages::HabitChanges {
                target: Some(taskboard_domain::HabitTarget::PerDay(
                    taskboard_domain::NonZeroCount::new(3).unwrap(),
                )),
                ..Default::default()
            },
        }];
        harness.assert_commands(&expected);
        assert!(
            !harness.handle.window().get_habits_quota_open(),
            "the popover closed on commit"
        );
    });
}

/// US-4/S2's escape failure (AC-3, #961): a zero draft blocks the
/// commit — the typed invalid-draft state renders, no route fires,
/// the popover stays open (the rungs are the recovery).
#[test]
fn us4_s3_zero_draft_blocks_commit() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_quota_edit_asked(0);
        harness.driver.advance_time(0);
        // 2 → 1 → 0: the floor of the stepper is the invalid draft.
        window.invoke_habits_quota_stepped(-1);
        window.invoke_habits_quota_stepped(-1);
        harness.driver.advance_time(0);
        assert_eq!(window.get_habits_quota_count(), 0);
        assert!(
            !window.get_habits_quota_valid(),
            "the zero draft is the typed invalid state"
        );
        window.invoke_habits_quota_committed();
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "the zero draft never routes"
        );
        assert!(
            window.get_habits_quota_open(),
            "commit blocked keeps the popover open"
        );
        // The escape rung (the host's dismissal funnel): Escape/
        // outside lands the disarm with zero state change.
        window.invoke_habits_quota_dismissed();
        harness.driver.advance_time(0);
        assert!(!window.get_habits_quota_open());
    });
}

/// The key twin (O-8 parity, W-11): the focused row's
/// `HabitQuotaEdit` key routes the same opener the click routes.
#[test]
fn us4_s1_quota_key_routes_over_the_focused_row() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            window.invoke_habits_row_activated(0);
        }
        harness.driver.advance_time(0);
        harness.press(ActionId::HabitQuotaEdit);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_quota_open(),
            "the key routes the same opener (click ≡ key)"
        );
    });
}

// === The quota popover's keyboard walk (#2102, the #2090 setter
// === walk's twin; the walk-containment law, widget_interactions.org
// === law 4) ==========================================================

/// Opens the quota popover over the fixture row (the family's setup
/// shape: the opener seam) and asserts the mount.
fn open_quota_popover(harness: &mut Harness) {
    harness.driver.advance_time(0);
    harness.handle.window().invoke_habits_quota_edit_asked(0);
    harness.driver.advance_time(0);
    assert!(
        harness.handle.window().get_habits_quota_open(),
        "the popover mounted"
    );
}

/// Opens the popover and asserts the walk's starting posture — the
/// mount grab ON stop 0 and the armed mask reading the panel's own
/// extent. The starting asserts every WALK leg shares (the census
/// legs open without it: their reds must stay independent of the
/// walk fix — the pointer click arms the stepper census regardless).
fn open_quota_popover_on_stop_zero(harness: &mut Harness) {
    open_quota_popover(harness);
    assert_eq!(
        harness.driver.focused_label().as_deref(),
        Some("One quota step fewer"),
        "the mount grab"
    );
    let (armed, extent, cursor) = mask_facts(harness);
    assert!(
        armed && extent == 4 && cursor == 0,
        "the armed host pushed the panel's own extent \
         (armed={armed} extent={extent} cursor={cursor})"
    );
}

/// Walks the three hops from the mount grab onto `Save quota`, every
/// landing asserted (the two commit legs' shared route — they differ
/// only in the commit stroke, so the route is defined once).
fn walk_to_save_quota(harness: &mut Harness) {
    for (stop, label) in [(1, "One quota step more"), (2, "2/day"), (3, "Save quota")] {
        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some(label),
            "the walk landed on stop {stop} ({label:?})"
        );
        assert_eq!(mask_facts(harness).2, stop, "the cursor sat on stop {stop}");
    }
}

/// The walked commit's dispatch shape: exactly the one `UpdateHabit`
/// (the seeded quota 2/day) and the closed popover (the two commit
/// legs' shared terminal assert, defined once).
fn assert_walked_commit(harness: &mut Harness, habit: taskboard_domain::HabitId) {
    let expected = [StateCommand::UpdateHabit {
        habit,
        changes: taskboard_domain::messages::HabitChanges {
            target: Some(taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(2).unwrap(),
            )),
            ..Default::default()
        },
    }];
    harness.assert_commands(&expected);
    assert!(
        !harness.handle.window().get_habits_quota_open(),
        "the popover closed on the walked commit"
    );
}

/// US-4/S1 (#2102): the quota popover's keyboard walk stays inside
/// the panel — the open grabs stop 0 (the minus stepper, the panel's
/// init grab: this composition is born at its final height, so no
/// post-mount height transition ever fires — the plan's §3.8
/// correction), the armed mask reads the
/// panel's own extent (the FOUR declared stops: minus, plus, the
/// kind phrase, Save quota), and bare Tab steps the declared order,
/// wrapping at the list's end INSIDE the popover — never leaking into
/// the window behind. Each landing is asserted to be exactly that
/// stop (the typed label) with the walk cursor following it.
#[test]
fn us4_s1_the_quota_walk_stays_inside_the_popover_and_wraps() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        open_quota_popover_on_stop_zero(harness);
        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("One quota step more"),
            "stop 1 is the plus stepper"
        );
        assert_eq!(mask_facts(harness).2, 1, "the cursor followed onto stop 1");
        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("2/day"),
            "stop 2 is the pushed kind phrase (disabled, still a tab stop)"
        );
        assert_eq!(mask_facts(harness).2, 2, "the cursor followed onto stop 2");
        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Save quota"),
            "stop 3 is the commit"
        );
        assert_eq!(mask_facts(harness).2, 3, "the cursor followed onto stop 3");
        // The list's end wraps back onto stop 0 (4 % 4).
        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("One quota step fewer"),
            "the walk wrapped onto stop 0"
        );
        assert_eq!(mask_facts(harness).2, 0, "the cursor wrapped with the walk");
    });
}

/// US-4/S1's backwards face (#2102): Shift+Tab from the mount grab
/// wraps onto the walk's LAST stop (the commit) and steps back
/// through the kind phrase and the plus onto stop 0 — the arm's
/// shift bit is the direction.
#[test]
fn us4_s1_shift_tab_wraps_the_quota_walk_backwards() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        open_quota_popover_on_stop_zero(harness);
        step_shift_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Save quota"),
            "the backwards walk wrapped onto the commit stop"
        );
        assert_eq!(
            mask_facts(harness).2,
            3,
            "the cursor wrapped to the last stop"
        );
        step_shift_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("2/day"),
            "the backwards walk stepped onto the kind phrase"
        );
        assert_eq!(mask_facts(harness).2, 2, "the cursor stepped back a stop");
        step_shift_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("One quota step more"),
            "the backwards walk stepped onto the plus stepper"
        );
        assert_eq!(mask_facts(harness).2, 1, "the cursor stepped back a stop");
        step_shift_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("One quota step fewer"),
            "the backwards walk landed back on stop 0"
        );
        assert_eq!(mask_facts(harness).2, 0, "the cursor sat back on stop 0");
    });
}

/// US-4/S2 (#2102): the WALKED-to `Save quota` commits on bare
/// Return — the mask head binds no Return, the resolver answers
/// Unhandled, and the focused `TextButton`'s raw-key half activates,
/// routing the exact `UpdateHabit` (the seeded draft, untouched) and
/// closing the popover. The walk itself delivers the focus: three
/// asserted hops, never a seam invoke.
#[test]
fn us4_s2_the_walked_to_save_quota_commits_on_bare_return() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        open_quota_popover_on_stop_zero(harness);
        walk_to_save_quota(harness);
        harness.stroke(parse("Return").expect("return"));
        harness.driver.advance_time(0);
        assert_walked_commit(harness, habit);
    });
}

/// US-4/S2's Space face (#2102): the law treats Return and Space
/// identically over the walked-to commit — the same Unhandled tail
/// reaches the same raw-key half, and bare Space routes the exact
/// `UpdateHabit` and closes.
#[test]
fn us4_s2_the_walked_to_save_quota_commits_on_bare_space() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        open_quota_popover_on_stop_zero(harness);
        walk_to_save_quota(harness);
        harness.stroke(parse("Space").expect("space"));
        harness.driver.advance_time(0);
        assert_walked_commit(harness, habit);
    });
}

/// US-4/S1 (#2102, #2065's quota row by necessity): Escape from a
/// focused census member (the plus stepper, armed by the pointer
/// click) closes the popover AND re-baselines the activation census —
/// the panel's unmount fires no loss event, so only the disarm
/// settle's reset could clear the count; a stuck count would defer
/// EVERY later bare Return/Space. The keyboard survived: the menu
/// chord resolves right after (the #1821 face, the m3b twin's
/// assert).
#[test]
fn us4_s1_escape_from_a_walked_stop_rebaselines_the_census() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        open_quota_popover(harness);
        // The census member takes focus by pointer (the established
        // census-arm helper); the click also steps the draft (+1) —
        // the census counts the focus either way.
        click_field_centre(harness, "One quota step more");
        assert_eq!(
            harness.activation_focus_count(),
            1,
            "the focused stepper is the one counted stop"
        );
        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_quota_open(),
            "the Escape closed the popover"
        );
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
        harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
        harness.driver.advance_time(0);
        assert!(
            keyboard(harness).get_menu_open(),
            "the menu chord resolves right after the walked-stop Escape"
        );
    });
}

/// US-4/S2's close face (#2102): the COMMIT close re-baselines the
/// census too — the seam drops the flag with the stepper focused and
/// the commit funnel's settle (the #2044 setter shape) resets the
/// count the unmount could not. The commit route itself is covered
/// by `us4_s2_quota_commit_routes_update_habit`; this leg's behavior
/// is the close's settle.
#[test]
fn us4_s2_commit_close_rebaselines_the_census() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        open_quota_popover(harness);
        click_field_centre(harness, "One quota step more");
        assert_eq!(
            harness.activation_focus_count(),
            1,
            "the focused stepper is the one counted stop"
        );
        harness.handle.window().invoke_habits_quota_committed();
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_quota_open(),
            "the commit closed the popover"
        );
        assert_eq!(
            harness.activation_focus_count(),
            0,
            "the commit close's settle re-baselined the activation count"
        );
    });
}

/// US-4/S2's inert-phrase face (#2102, the #2111 class pinned): from
/// the walked kind-phrase stop (a DISABLED `TextButton`), bare Return
/// and bare Space do NOTHING — the `HabitQuota` head leaves both
/// unbound (the `habit_quota` truncation arm in `keyscope.rs` cuts the
/// chain before the Today rows), the resolver answers Unhandled, and
/// the button's raw-key half accepts without clicking (its gate is
/// false). The popover stays open, the engine drains nothing, the view
/// identity is unchanged, and focus sits still on the phrase stop.
#[test]
fn us4_s2_the_disabled_phrase_stop_swallows_bare_return_and_space() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        open_quota_popover_on_stop_zero(harness);
        step_tab(harness);
        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("2/day"),
            "the walk landed on the kind phrase (stop 2)"
        );
        let view_before = current_view(harness);
        harness.stroke(parse("Return").expect("return"));
        harness.driver.advance_time(0);
        harness.stroke(parse("Space").expect("space"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_habits_quota_open(),
            "the popover stays open over the inert phrase strokes"
        );
        assert_eq!(
            current_view(harness),
            view_before,
            "the view identity is unchanged beneath the popover"
        );
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("2/day"),
            "focus is still on the kind phrase stop"
        );
        assert_eq!(mask_facts(harness).2, 2, "the walk cursor did not move");
    });
}

/// US-4/S2's stepper face (#2102): the walked steppers are fully
/// keyboard-operable — bare Return on stop 0 steps the draft DOWN and
/// bare Space on stop 1 steps it back UP, through the `IconButton`'s
/// raw-key half (the resolver never binds the strokes here). The
/// popover stays open and the engine drains nothing — stepping edits
/// the ADAPTER-side draft; only `Save quota` routes the command.
#[test]
fn us4_s2_return_on_a_stepper_steps_the_count() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        open_quota_popover_on_stop_zero(harness);
        assert_eq!(
            harness.handle.window().get_habits_quota_count(),
            2,
            "the fixture opened the popover on the row's quota 2"
        );
        harness.stroke(parse("Return").expect("return"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_habits_quota_count(),
            1,
            "bare Return on the minus stepper stepped the draft down"
        );
        assert!(
            harness.handle.window().get_habits_quota_open(),
            "the popover stays open over the draft edit"
        );
        harness.assert_commands(&[]);
        step_tab(harness);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("One quota step more"),
            "the walk landed on the plus stepper"
        );
        harness.stroke(parse("Space").expect("space"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_habits_quota_count(),
            2,
            "bare Space on the plus stepper stepped the draft back up"
        );
        assert!(
            harness.handle.window().get_habits_quota_open(),
            "the popover stays open"
        );
        harness.assert_commands(&[]);
    });
}

/// US-4/S3's keyboard face (#2102): at the ZERO draft the walked-to
/// `Save quota` stop stays a stop and swallows bare Return and Space —
/// per stroke the engine drains nothing, the view identity is
/// unchanged, the popover stays open, and focus and the walk cursor
/// sit still on the Save stop. The draft is driven to 0 through the
/// stepper KEYS (the walked steppers' pinned raw-key half), never a
/// seam invoke — the whole leg is the keyboard's own route.
#[test]
fn us4_s3_the_zero_draft_save_stop_swallows_bare_return_and_space() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        open_quota_popover_on_stop_zero(harness);
        // 2 → 1 → 0: bare Return on stop 0 twice (the stepper keys'
        // own route, pinned by the stepper leg above).
        harness.stroke(parse("Return").expect("return"));
        harness.driver.advance_time(0);
        harness.stroke(parse("Return").expect("return"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_habits_quota_count(),
            0,
            "the stepper keys drove the draft to the invalid face"
        );
        assert!(
            !harness.handle.window().get_habits_quota_valid(),
            "the zero draft is the typed invalid state"
        );
        // The walk to stop 3 over the invalid face: three asserted
        // hops (the ladder is unchanged — the extent stays 4; the
        // kind phrase is the row's own, pushed at open).
        for (stop, label) in [(1, "One quota step more"), (2, "2/day"), (3, "Save quota")] {
            step_tab(harness);
            assert_eq!(
                harness.driver.focused_label().as_deref(),
                Some(label),
                "the walk landed on stop {stop} ({label:?})"
            );
            assert_eq!(mask_facts(harness).2, stop, "the cursor sat on stop {stop}");
        }
        let view_before = current_view(harness);
        for key in ["Return", "Space"] {
            harness.stroke(parse(key).expect("key parses"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[]);
            assert!(
                harness.handle.window().get_habits_quota_open(),
                "{key} at the zero-draft Save stop keeps the popover open"
            );
            assert_eq!(
                current_view(harness),
                view_before,
                "{key} at the zero-draft Save stop leaves the view identity"
            );
            assert_eq!(
                harness.driver.focused_label().as_deref(),
                Some("Save quota"),
                "{key} at the zero-draft Save stop leaves focus on the stop"
            );
            assert_eq!(
                mask_facts(harness).2,
                3,
                "{key} at the zero-draft Save stop leaves the cursor"
            );
        }
    });
}

/// US-4/S1's per-stop close face (#2102): Escape closes the popover
/// from EVERY walked stop — each stop reached by Tab hops from the
/// mount grab, the popover re-opened for the next stop — and every
/// close re-baselines the keyboard census (the activation and text
/// counts to 0) with the menu chord resolving right after (the #1821
/// face). One shared disarm funnel; the loop proves it at every stop
/// the walk can hold. (`Ctrl+g` is a DIFFERENT story per preset —
/// pinned by [`us4_s1_ctrl_g_is_inert_at_every_walked_stop_under_the_standard_preset`].)
#[test]
fn us4_s1_escape_closes_from_every_walked_stop() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        for hops in 0..4 {
            open_quota_popover_on_stop_zero(harness);
            for _ in 0..hops {
                step_tab(harness);
            }
            assert_eq!(
                mask_facts(harness).2,
                hops,
                "the walk cursor sits on stop {hops} before the Escape close"
            );
            harness.stroke(parse("Escape").expect("escape parses"));
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_habits_quota_open(),
                "Escape closed the popover from stop {hops}"
            );
            assert_eq!(
                harness.activation_focus_count(),
                0,
                "Escape from stop {hops} re-baselined the activation count"
            );
            assert_eq!(
                harness.text_focus_count(),
                0,
                "Escape from stop {hops} re-baselined the text count"
            );
            harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
            harness.driver.advance_time(0);
            assert!(
                keyboard(harness).get_menu_open(),
                "the menu chord resolves after the Escape close from stop {hops}"
            );
            // The menu's own dismissal (its head binds
            // MenuDismiss ← Escape, presets.rs `Menu` rows) so the next
            // cycle starts clean — no flag up, no modal head over the
            // walk.
            harness.stroke(parse("Escape").expect("escape parses"));
            harness.driver.advance_time(0);
            assert!(
                !keyboard(harness).get_menu_open(),
                "the menu dismissed for the next stop's cycle"
            );
        }
    });
}

/// US-4/S1's Ctrl+g face under the DEFAULT preset (#2102, pinned after
/// the leg originally asserting a per-stop Ctrl+g close CAUGHT THE
/// BODY'S CLAIM WRONG): `ContextId::HabitQuota` binds `MenuDismiss` ←
/// `Ctrl+g` in the EMACS preset only (`EMACS_MODAL_DISMISS_ROWS`;
/// `MODAL_DISMISS_ROWS` — all presets — binds raw Escape). In the
/// standard preset the quota chain `[HabitQuota, ViInsert, Global]`
/// binds NO Ctrl+g row at all, so a raw Ctrl+g at any walked stop dies
/// inertly: the popover stays open, the engine drains nothing, and
/// focus and the walk cursor sit still. The dismissal preset's own
/// Ctrl+g half is enforced by `modal_dismiss_reachability`'s
/// Emacs-only probe. (The journeys harness runs the standard preset.)
#[test]
fn us4_s1_ctrl_g_is_inert_at_every_walked_stop_under_the_standard_preset() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        for hops in 0..4 {
            open_quota_popover_on_stop_zero(harness);
            for _ in 0..hops {
                step_tab(harness);
            }
            assert_eq!(
                mask_facts(harness).2,
                hops,
                "the walk cursor sits on stop {hops} before the Ctrl+g stroke"
            );
            harness.stroke(parse("Ctrl+g").expect("ctrl+g parses"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[]);
            assert!(
                harness.handle.window().get_habits_quota_open(),
                "Ctrl+g at stop {hops} leaves the popover open (unbound in \
                 the standard preset's quota chain)"
            );
            assert_eq!(
                harness.driver.focused_label().as_deref(),
                Some(stop_label(hops)),
                "Ctrl+g at stop {hops} leaves focus on the stop"
            );
            assert_eq!(
                mask_facts(harness).2,
                hops,
                "Ctrl+g at stop {hops} leaves the cursor"
            );
            // Close through the dismissal seam so the next cycle
            // starts clean (the leg's behavior is the Ctrl+g
            // inertness, not the close).
            harness.handle.window().invoke_habits_quota_dismissed();
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_habits_quota_open(),
                "the dismissal seam closed the popover for the next stop"
            );
        }
    });
}

/// The walked stop's expected focus address by cursor index (the
/// ladder's contract: minus, plus, the row's kind phrase, Save quota).
fn stop_label(stop: i32) -> &'static str {
    match stop {
        0 => "One quota step fewer",
        1 => "One quota step more",
        2 => "2/day",
        _ => "Save quota",
    }
}

/// The create form's target picker radio stop (US-1/S3): the label
/// addresses the container's shared string too, so the radio is
/// picked by role — the element carrying the checked bit and the
/// pick's default action (the AT ≡ pick seam).
fn segment_radio(harness: &Harness, label: &str) -> support::driver::Element {
    harness
        .driver
        .find_all_by_label(label)
        .into_iter()
        .find(support::driver::Element::is_radio_button)
        .expect("the segmented stop is addressable")
}

/// The stop's checked bit — the typed selected fact (the element
/// read, not the r2 model fallback; backend-testing 1.18 exposes the
/// read).
fn segment_checked(harness: &Harness, label: &str) -> bool {
    segment_radio(harness, label).is_checked()
}

/// US-1/S2 (W-1, the r7 create plan's retro bound-test): the title
/// draft echoes in the field's text model — a form-local edit that
/// dispatches nothing — and Return commits the draft as the exact
/// `CreateHabit` (the title field's commit seam, the create-row
/// precedent).
#[test]
fn us1_s2_create_title_draft_echoes_and_commits_on_return() {
    let (_fixture, state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_create_asked();
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_create_open(),
            "the form armed"
        );
        harness.assert_commands(&[]);

        // The title field: the a11y label is the address; the value
        // (never the label) is the echo oracle.
        let field = harness
            .driver
            .find_by_label("Habit title")
            .filter(support::driver::Element::is_text_input)
            .expect("the armed form's title field is addressable");
        let (x, y) = support::driver::centre(&field);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        harness.type_text("Chamomile");
        harness.driver.advance_time(0);
        assert_eq!(
            field.value().as_deref(),
            Some("Chamomile"),
            "the draft echoes in the field's text model"
        );
        harness.assert_commands(&[]);

        // Return commits: the exact command over the section's board,
        // the default quota and target arming (the untouched fields).
        harness.stroke(parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [
                StateCommand::CreateHabit {
                    board: created_board,
                    title,
                    target,
                },
            ] => {
                assert_eq!(created_board, &board, "the section's board");
                assert_eq!(title, "Chamomile");
                assert_eq!(
                    target,
                    &taskboard_domain::HabitTarget::PerDay(
                        taskboard_domain::NonZeroCount::new(1).unwrap(),
                    ),
                    "the untouched quota and target arm their defaults"
                );
            }
            other => panic!("Return commits the draft, got {other:?}"),
        }
        assert!(
            !harness.handle.window().get_habits_create_open(),
            "the commit disarms the form"
        );
    });
}

/// US-1/S3 (W-1, the r7 create plan's retro bound-test): picking a
/// target variant moves the control's typed selected fact (exactly
/// one checked stop) and dispatches nothing; bare Escape disarms and
/// discards the draft (the alternative-flow leg).
#[test]
fn us1_s3_create_target_pick_shows_via_selected_index() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_create_asked();
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_create_open(),
            "the form armed"
        );

        assert!(segment_checked(harness, "Per day"), "the default selects");
        assert!(
            !segment_checked(harness, "Per week") && !segment_checked(harness, "Per month"),
            "exactly one stop is selected"
        );

        segment_radio(harness, "Per week").invoke_default_action();
        harness.driver.advance_time(0);
        assert!(
            segment_checked(harness, "Per week"),
            "the pick shows via the checked stop"
        );
        assert!(
            !segment_checked(harness, "Per day") && !segment_checked(harness, "Per month"),
            "the selection moved off the default"
        );
        harness.assert_commands(&[]);

        // The alternative-flow leg: Escape disarms, the draft is
        // discarded, the boundary stays silent.
        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_create_open(),
            "Escape disarmed the form"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the pick and the disarm dispatched nothing"
        );
    });
}

/// The journeys' settings: the render clock frozen at the fixture's
/// pinned instant (the clock law's committed-artifact anchor — the
/// `habits_journey` twin), the desktop posture.
fn pinned_settings(kiosk: bool) -> UiSettings {
    UiSettings {
        kiosk,
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    }
}

/// The journeys' habit fixture: one live daily habit (quota 2) with
/// a log over the past days — a met window two days back, a missed
/// one three days back (both grace-closed for a daily kind), the
/// current window pending.
fn state_habit_with_history(state: &mut AppState) -> taskboard_domain::HabitId {
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = taskboard_domain::habit::Habit {
        id: taskboard_domain::HabitId::from_uuid(uuid::Uuid::now_v7()),
        board,
        title: "water".to_owned(),
        description: String::new(),
        target: taskboard_domain::HabitTarget::PerDay(
            taskboard_domain::NonZeroCount::new(2).unwrap(),
        ),
        order: 0,
        anchor_time: None,
        anchor_day: None,
        paused_until: None,
        scheduled_days: None,
        reminder: None,
        clocks: taskboard_domain::habit::HabitClocks::all(fixture::PINNED_NOW),
        continued_from: None,
        deleted: false,
        by: None,
        pause_span: None,
    };
    let id = habit.id;
    let calendar = fixture::harness_calendar();
    let today = fixture::PINNED_NOW.date_naive();
    let put = |state: &mut AppState, window: chrono::NaiveDate, count: u32| {
        // A 0-count window has no events in the event grammar — only
        // met windows seed.
        if count > 0 {
            fixture::seed_completions(
                state,
                id,
                fixture::at_in_window(&calendar, window),
                window,
                count,
            );
        }
    };
    let met = today - chrono::Duration::days(2);
    let missed = today - chrono::Duration::days(3);
    put(state, met, 2);
    put(state, missed, 0);
    // An October row: the pager's back edge lives in a prior month.
    put(
        state,
        chrono::NaiveDate::from_ymd_opt(2026, 10, 30).expect("date"),
        2,
    );
    state.habits.habits.insert(id, habit);
    id
}

/// Opens the habit context menu and walks to the History row (the
/// menu's rank-245 `habit.history` entry), then invokes it.
fn open_history_from_menu(harness: &mut Harness) {
    let window = harness.handle.window();
    window.invoke_habits_context_requested(0, 120.0, 120.0);
    harness.driver.advance_time(0);
    assert!(keyboard(harness).get_menu_open(), "the menu opened");
    let entries = keyboard(harness).get_menu_entries();
    let history_index = (0..entries.row_count())
        .find(|i| entries.row_data(*i).expect("row").action.as_str() == "habit.history")
        .expect("the History row renders on the habit page");
    for _ in 0..history_index {
        harness.handle.dispatch_action(ActionId::MenuNext);
    }
    harness.handle.dispatch_action(ActionId::MenuInvoke);
    harness.driver.advance_time(0);
}

/// US-7/S1 (AC-1): the context menu's History row mounts the
/// read-role dialog — the month grid model carries the visible
/// month's typed cells, and nothing ever reached the command
/// boundary (the projection is zero-command per US-7/S2–S4).
#[test]
fn us7_s1_history_dialog_mounts_from_the_menu() {
    let (_fx, mut state) = fixture::golden_state();
    state_habit_with_history(&mut state);
    support::harness::run_journey_no_escape_with_settings(
        state,
        pinned_settings(false),
        move |harness| {
            harness.driver.advance_time(0);
            open_history_from_menu(harness);
            let window = harness.handle.window();
            assert!(
                window.get_habit_history_open(),
                "the history dialog mounted from the menu row"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "the mount dispatches nothing (pure projection)"
            );
            // The grid model: the visible (current) month's daily
            // windows, typed.
            let model = window.get_habit_history();
            assert!(
                model.cells.row_count() >= 28,
                "a month's daily windows render as cells"
            );
        },
    );
}

/// US-7/S2 (AC-1/AC-2): the grid cells color by the typed state —
/// the met, missed, and pending windows classify per the walk's
/// semantics; the D-H12 class never surfaces as a miss on the
/// current-kind grid.
#[test]
fn us7_s2_history_grid_renders_the_typed_window_states() {
    use taskboard_ui_slint::HabitCellState as S;
    let (_fx, mut state) = fixture::golden_state();
    state_habit_with_history(&mut state);
    support::harness::run_journey_no_escape_with_settings(
        state,
        pinned_settings(false),
        move |harness| {
            harness.driver.advance_time(0);
            open_history_from_menu(harness);
            let window = harness.handle.window();
            assert!(window.get_habit_history_open());
            let model = window.get_habit_history();
            let today = fixture::PINNED_NOW.date_naive();
            let met_day = (today - chrono::Duration::days(2)).day().to_string();
            let missed_day = (today - chrono::Duration::days(3)).day().to_string();
            let today_label = today.day().to_string();
            let mut saw_met = false;
            let mut saw_missed = false;
            let mut saw_pending = false;
            for index in 0..model.cells.row_count() {
                let cell = model.cells.row_data(index).expect("cell");
                match cell.state {
                    S::Met if cell.label.as_str() == met_day => {
                        assert_eq!(cell.count, 2);
                        saw_met = true;
                    }
                    S::Missed if cell.label.as_str() == missed_day => {
                        assert_eq!(cell.count, 0);
                        saw_missed = true;
                    }
                    S::Pending if cell.label.as_str() == today_label => {
                        saw_pending = true;
                    }
                    _ => {}
                }
            }
            assert!(saw_met, "the met window renders typed");
            assert!(
                saw_missed,
                "the grace-closed unmet window renders as the miss class"
            );
            assert!(saw_pending, "the current window renders pending");
        },
    );
}

/// US-7/S3 (AC-4): the pager clamps at the log's edges — back is
/// gated by the earliest row's month, forward by the current month;
/// no wrap, and the dialog stays open (pure display navigation).
#[test]
fn us7_s3_pager_clamps_at_the_edges() {
    let (_fx, mut state) = fixture::golden_state();
    state_habit_with_history(&mut state);
    support::harness::run_journey_no_escape_with_settings(
        state,
        pinned_settings(false),
        move |harness| {
            harness.driver.advance_time(0);
            open_history_from_menu(harness);
            let window = harness.handle.window();
            assert!(window.get_habit_history_open());
            let model = window.get_habit_history();
            // Current month: back possible (two rows behind), forward
            // impossible.
            assert!(model.can_page_back, "the rows' months page back");
            assert!(!model.can_page_forward, "the current month clamps forward");
            // Forward past the clamp is refused: the dialog holds, the
            // model's month label unchanged (the label is an address —
            // the clamp is the typed fact).
            window.invoke_habit_history_month_flipped(1);
            harness.driver.advance_time(0);
            assert!(
                window.get_habit_history_open(),
                "the clamp keeps the dialog"
            );
            // Back flips to the previous month and arms the forward side.
            window.invoke_habit_history_month_flipped(-1);
            harness.driver.advance_time(0);
            let flipped = window.get_habit_history();
            assert!(flipped.can_page_forward, "the previous month arms forward");
        },
    );
}

/// US-7/S4 (AC-3): the read-role close leaves zero state change —
/// the dialog unmounts, nothing dispatched, the engine untouched.
#[test]
fn us7_s4_close_leaves_zero_state_change() {
    let (_fx, mut state) = fixture::golden_state();
    state_habit_with_history(&mut state);
    support::harness::run_journey_no_escape_with_settings(
        state,
        pinned_settings(false),
        move |harness| {
            harness.driver.advance_time(0);
            open_history_from_menu(harness);
            let window = harness.handle.window();
            assert!(window.get_habit_history_open());
            let before = harness.engine.drain();
            window.invoke_habit_history_close_requested();
            harness.driver.advance_time(0);
            assert!(
                !window.get_habit_history_open(),
                "the read-role close unmounts the dialog"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "the close dispatches nothing (zero state change)"
            );
            assert!(
                before.is_empty(),
                "the whole journey stayed projection-only"
            );
        },
    );
}

/// US-8/S1 (AC-1): the row renders the streak badge — the typed
/// streak value rides the decoration row (the Badge base widget's
/// model); the emoji slot is gone (the label is the value; the
/// wording is judged at walkthrough, never asserted).
#[test]
fn us8_s1_row_renders_the_streak_badge() {
    let (_fx, mut state) = fixture::golden_state();
    let id = state_habit_with_history(&mut state);
    // Give the current window a met count so the streak is >= 1.
    let calendar = fixture::harness_calendar();
    let today = fixture::PINNED_NOW.date_naive();
    fixture::seed_completions(
        &mut state,
        id,
        fixture::at_in_window(&calendar, today),
        today,
        2,
    );
    support::harness::run_journey_no_escape_with_settings(
        state,
        pinned_settings(false),
        move |harness| {
            harness.driver.advance_time(0);
            let row = harness
                .handle
                .window()
                .get_habits_model()
                .row_data(0)
                .expect("row");
            let mut decorations = Vec::new();
            for index in 0..row.card.decorations.row_count() {
                decorations.push(row.card.decorations.row_data(index).expect("decoration"));
            }
            let streaks: Vec<_> = decorations
                .iter()
                .filter(|d| d.label.as_str().chars().all(|c| c.is_ascii_digit()))
                .collect();
            assert_eq!(
                streaks.len(),
                1,
                "exactly one streak badge rides the row, got {decorations:?}"
            );
            let parsed: u32 = streaks[0].label.as_str().parse().expect("the streak value");
            assert!(
                parsed >= 1,
                "the badge carries the typed streak value (the met today + the met window back)"
            );
            assert!(
                decorations
                    .iter()
                    .all(|d| !d.label.as_str().contains('\u{1F525}')),
                "the emoji slot is retired"
            );
        },
    );
}

/// US-9/S1 (AC-1/AC-3): the statistics section renders the domain
/// fns' typed values — the populated history carries the met/
/// scheduled pair and the best streak; the empty twin carries the
/// typed empty state, never a 0 %.
#[test]
fn us9_s1_statistics_render_the_typed_values() {
    let (_fx, mut state) = fixture::golden_state();
    state_habit_with_history(&mut state);
    support::harness::run_journey_no_escape_with_settings(
        state,
        pinned_settings(false),
        move |harness| {
            harness.driver.advance_time(0);
            open_history_from_menu(harness);
            let section = harness.handle.window().get_habit_history().stats;
            assert!(
                !section.adherence_empty,
                "the populated history is not the empty state"
            );
            assert!(section.adherence_met >= 1, "the met window counts");
            assert!(section.adherence_scheduled >= section.adherence_met);
            assert_eq!(section.best_streak, 1, "the met run back of the pendings");
        },
    );
}

/// US-9/S1's empty twin (AC-3): a habit with no log rows renders the
/// typed empty state — adherence-empty, never a 0 % posture.
#[test]
fn us9_s1_empty_history_renders_the_typed_empty_state() {
    let (_fx, mut state) = fixture::golden_state();
    // The fixture without rows: the habit alone.
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = taskboard_domain::habit::Habit {
        id: taskboard_domain::HabitId::from_uuid(uuid::Uuid::now_v7()),
        board,
        title: "empty".to_owned(),
        description: String::new(),
        target: taskboard_domain::HabitTarget::PerDay(
            taskboard_domain::NonZeroCount::new(1).unwrap(),
        ),
        order: 0,
        anchor_time: None,
        anchor_day: None,
        paused_until: None,
        scheduled_days: None,
        reminder: None,
        clocks: taskboard_domain::habit::HabitClocks::all(fixture::PINNED_NOW),
        continued_from: None,
        deleted: false,
        by: None,
        pause_span: None,
    };
    state.habits.habits.insert(habit.id, habit);
    support::harness::run_journey_no_escape_with_settings(
        state,
        pinned_settings(false),
        move |harness| {
            harness.driver.advance_time(0);
            open_history_from_menu(harness);
            let section = harness.handle.window().get_habit_history().stats;
            assert!(
                section.adherence_empty,
                "the empty history is the typed empty state, never 0 %"
            );
            assert_eq!(section.adherence_met, 0);
            assert_eq!(section.adherence_scheduled, 0);
            assert_eq!(section.best_streak, 0);
        },
    );
}

/// The kiosk gate (R-3): the history dialog is absent on the
/// appliance — the opener dispatch is structurally inert and the
/// mount bit never arms; the badge (W-9) still renders (display
/// only, the D-P13 posture).
#[test]
fn kiosk_history_dialog_is_absent_and_the_badge_renders() {
    let (_fx, mut state) = fixture::golden_state();
    state_habit_with_history(&mut state);
    support::harness::run_journey_no_escape_with_settings(
        state,
        pinned_settings(true),
        move |harness| {
            harness.driver.advance_time(0);
            let window = harness.handle.window();
            // The opener dispatch: structurally inert on kiosk.
            window.invoke_habit_editor_history_clicked();
            harness.driver.advance_time(0);
            assert!(
                !window.get_habit_history_open(),
                "the kiosk never mounts the history dialog (R-3)"
            );
            // The badge renders display-only.
            let row = window.get_habits_model().row_data(0).expect("row");
            let mut decorations = Vec::new();
            for index in 0..row.card.decorations.row_count() {
                decorations.push(row.card.decorations.row_data(index).expect("decoration"));
            }
            assert!(
                decorations
                    .iter()
                    .any(|d| d.label.as_str().chars().all(|c| c.is_ascii_digit())),
                "the streak badge renders on kiosk (display only)"
            );
        },
    );
}

// -- #2065: the create form's closes' and the pause absorb's census ---
// legs. The census counts are the oracle (the #1846 caveat: never
// `focused_label()` on text inputs).

/// US-2/S3's disarm face (#2065 row 2): the create form's Escape arm
/// funnels through `disarm_habit_create` — one path for the Escape
/// arm, the Cancel seam, and the toggle's discard — and the focused
/// title field unmounts firing no loss event, so only the funnel's
/// settle tail could re-baseline the census. The disarm route itself
/// is covered by `us1_s3_create_target_pick_shows_via_selected_index`'s
/// Escape tail; this leg's behavior is the close's settle.
#[test]
fn us2_s3_create_disarm_escape_rebaselines_the_census() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_create_asked();
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_create_open(),
            "the form armed"
        );
        let field = harness
            .driver
            .find_by_label("Habit title")
            .filter(support::driver::Element::is_text_input)
            .expect("the armed form's title field is addressable");
        let (x, y) = support::driver::centre(&field);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the clicked title field is the one counted stop"
        );
        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_create_open(),
            "the Escape disarmed the form"
        );
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the disarm funnel's settle re-baselined the text count"
        );
        // The keyboard survived: the menu chord resolves right after
        // the disarm (the #1821 face).
        harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
        harness.driver.advance_time(0);
        assert!(
            keyboard(harness).get_menu_open(),
            "the menu chord resolves right after the create disarm"
        );
    });
}

/// US-2/S3's commit face (#2065 row 3): the create form's commit close
/// (the `us1_s2` Return route) drops the flag and dispatches with the
/// title field focused — the field unmounts at the outcome pass firing
/// no loss event, so only the commit seam's settle (the #2044
/// placement) could re-baseline the census. The commit's own command
/// is `us1_s2_create_title_draft_echoes_and_commits_on_return`'s pin;
/// this leg's behavior is the close's settle.
#[test]
fn us2_s3_create_commit_close_rebaselines_the_census() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_create_asked();
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_create_open(),
            "the form armed"
        );
        let field = harness
            .driver
            .find_by_label("Habit title")
            .filter(support::driver::Element::is_text_input)
            .expect("the armed form's title field is addressable");
        let (x, y) = support::driver::centre(&field);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the clicked title field is the one counted stop"
        );
        harness.type_text("Chamomile");
        harness.driver.advance_time(0);
        harness.stroke(parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_create_open(),
            "the commit closed the form"
        );
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the commit close's settle re-baselined the text count"
        );
        // The keyboard survived the commit close (the #1821 face).
        harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
        harness.driver.advance_time(0);
        assert!(
            keyboard(harness).get_menu_open(),
            "the menu chord resolves right after the create commit"
        );
    });
}

/// US-2/S1's absorb face (#2065 row 6): the habit's death mid-editor
/// absorbs the armed pause editor on the derive pass — the THROUGH
/// field dies with no loss event, so only the absorb's settle, guarded
/// on the flag flip, could re-baseline the census (an unconditional
/// settle would fire a spurious reset on every subject-less derive
/// pass). The death rides the fake's fold (the reopen legs' sync-fold
/// shape): the remove grammar's confirm reaches the boundary (the
/// `h4_remove` pin) but the fake's ledger applies no `DeleteHabit` arm,
/// so the tombstone applies through the state fold — the derive pass
/// absorbs the dead subject identically, with the editor held open
/// across the death (the context-menu opener route is also unusable:
/// its sibling settle would close the editor through the funnel,
/// pre-empting the absorb under test).
#[test]
fn us2_s1_habit_pause_subject_death_rebaselines_the_census() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(window.get_habits_pause_open(), "the editor mounted");
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the THROUGH field's autofocus opt-in holds the focus"
        );
        // The death: the habit tombstones under the open editor (the
        // remove grammar's apply face — the log outlives).
        let mut changed = harness.engine.snapshot().as_ref().clone();
        changed
            .habits
            .habits
            .get_mut(&habit)
            .expect("fixture habit")
            .deleted = true;
        harness.engine.replace_state(changed, &harness.handle);
        harness.driver.advance_time(0);
        assert!(
            !window.get_habits_pause_open(),
            "the subject death absorbed the editor"
        );
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the absorb's guarded settle re-baselined the text count"
        );
        // The keyboard survived the mid-editor death (the #1821 face).
        harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
        harness.driver.advance_time(0);
        assert!(
            keyboard(harness).get_menu_open(),
            "the menu chord resolves right after the subject death"
        );
    });
}
