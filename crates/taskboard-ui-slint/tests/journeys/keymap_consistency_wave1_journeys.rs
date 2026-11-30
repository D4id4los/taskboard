// SPDX-License-Identifier: AGPL-3.0-only

//! The keymap-consistency wave-1 journeys (the UX journey plan's
//! step-ID-nominated evidence file): each test rides a re-keyed or
//! added keymap row through the real mount and asserts the typed
//! dispatch outcome — the chord moved, the verb stayed. The
//! resolved-binding contracts (stroke → action per preset chain) are
//! the keymap contract suite's layer; this file is the window-level
//! ride-along the wiring rows name.

use crate::support;

use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use taskboard_domain::habit::HabitClocks;
use taskboard_domain::{AppState, HabitId, NonZeroCount, StateCommand};
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::{self, Stroke};

fn parse(spelling: &str) -> Stroke {
    stroke::parse(spelling).unwrap_or_else(|e| panic!("{spelling} parses: {e}"))
}

/// The journeys' habit fixture row (the habit-surface journeys'
/// recipe): one live daily habit on the fixture board.
fn state_habit(state: &mut AppState, board: taskboard_domain::BoardId) -> HabitId {
    let habit = taskboard_domain::habit::Habit {
        id: HabitId::from_uuid(uuid::Uuid::now_v7()),
        board,
        title: "water".to_owned(),
        description: String::new(),
        target: taskboard_domain::HabitTarget::PerDay(NonZeroCount::new(2).unwrap()),
        order: 0,
        anchor_time: None,
        anchor_day: None,
        scheduled_days: None,
        reminder: None,
        clocks: HabitClocks::all(fixture::PINNED_NOW),
        continued_from: None,
        deleted: false,
        paused_until: None,
        by: None,
    };
    let id = habit.id;
    state.habits.habits.insert(habit.id, habit);
    id
}

/// The habit-surface preamble: the Today posture with the render
/// clock frozen at the fixture's pinned instant (the clock law — the
/// habit fixture anchors its windows there).
fn run_today<R>(
    state: taskboard_domain::AppState,
    job: impl FnOnce(&mut Harness) -> R + Send + 'static,
) -> R
where
    R: Send + 'static,
{
    support::harness::run_journey_no_escape_with_settings(
        state,
        UiSettings {
            clock: Some(fixture::PINNED_NOW),
            ..UiSettings::default()
        },
        job,
    )
}

/// The detail journeys' fixture: a `Daily { every: 2 }` head rule on
/// the fixture task (the recur editor arms against a recurring task).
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

fn mount_task_detail(harness: &mut Harness) {
    harness.press(ActionId::NavFocusDown);
    harness.press(ActionId::TaskEdit);
    harness.driver.advance_time(0);
}

/// US-35/S1 (W-5, #1629 — the plan's nominated
/// `us35_s1_series_pause_resume_new_spellings`): a recurring task's
/// detail resolves the pair in two legs (the US-11 harness shape):
/// `Ctrl+Shift+y` arms the pause editor over an active series, and
/// `Ctrl+Shift+w` routes the resume (`PauseSeries { until: None }`)
/// over a paused one — pause/resume uniform with the habit trio, the
/// opposite-verb cross-map gone.
#[test]
fn us35_s1_series_pause_resume_new_spellings() {
    // The pause leg: the new y spelling arms the pause editor.
    let (fx, mut state) = fixture::golden_state();
    seed_daily_recur(&mut state, fx.task0);
    support::harness::run_journey(state, move |harness| {
        mount_task_detail(harness);
        harness.stroke(parse("Ctrl+Shift+y"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().recur_pause_open,
            "the pause chord opens the pause editor"
        );
    });
    // The resume leg: the vacated w spelling carries the resume.
    let (fx, mut state) = fixture::golden_state();
    seed_daily_recur(&mut state, fx.task0);
    if let Some(task) = state.tasks.get_mut(&fx.task0) {
        let rule = task.recur.as_mut().expect("seeded head rule");
        rule.paused_until =
            Some(chrono::NaiveDate::from_ymd_opt(2026, 10, 25).expect("fixture date"));
    }
    support::harness::run_journey(state, move |harness| {
        mount_task_detail(harness);
        harness.stroke(parse("Ctrl+Shift+w"));
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(
            matches!(
                drained.as_slice(),
                [StateCommand::PauseSeries { until: None, .. }]
            ),
            "the resume chord clears the pause at the boundary, got {drained:?}"
        );
    });
}

/// US-35/S2 (W-5's failure-leg step): the habit side of the trio does
/// not move — `Ctrl+Shift+y` over a focused habit row at Today still
/// arms the habit pause editor (pause = y in both row kinds).
#[test]
fn us35_s2_habit_pause_chord_unchanged_at_today() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    run_today(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.stroke(parse("Ctrl+Shift+y"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_pause_open(),
            "the habit pause chord arms the habit pause editor"
        );
    });
}
