// SPDX-License-Identifier: AGPL-3.0-only

//! The toolbar activation-key yield journeys (Decision 26.7, #1926;
//! UX journey plan `.artifacts/plans/2026-12-17-rulings-wave-1-
//! activation-key-yield-ux-plan.md`, US-1's four steps): the view
//! chain yields bare Return/Space to a focused toolbar view-switcher
//! segment (the segment's `RadioStop` raw-key half picks the view),
//! and keeps every chain verb when no segment holds focus.
//! Step-ID-named per the plan's §4 table.
//!
//! Assertion discipline: typed outcomes only — the picked `View`,
//! the boundary's `StateCommand` set, and the focused element's a11y
//! identity. No label or status text is ever matched (the `tab_to`
//! walk's label argument is the a11y ADDRESS the walk itself needs,
//! the established `tab_to` contract). Clock discipline: the
//! picked-view and completion assertions are wall-free (`golden_state`
//! fixtures + `advance_time(0)` delivery passes only, no sleeps); the
//! habit-editor leg's fixture rides the pinned clock because the
//! Today viewport's walk contents are date-derived
//! (`docs/testing_strategy.org` §6.1, tool 6).

use crate::journeys_support::tab_to;
use crate::support;

use support::driver::{Element, JourneyDriver as _};
use support::fixture;
use support::harness::{Harness, run_journey, run_journey_with_settings};
use taskboard_domain::{AppState, HabitId, HabitTarget, NonZeroCount};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{UiSettings, View};

/// The toolbar switcher's segment stop for `label` (the a11y address;
/// caption and card label twins never carry the radio role).
fn switcher_segment(harness: &Harness, label: &str) -> Element {
    harness
        .driver
        .find_all_by_label(label)
        .into_iter()
        .find(support::driver::Element::is_radio_button)
        .unwrap_or_else(|| panic!("the {label:?} switcher segment's radio stop renders"))
}

/// Seeds one live habit (`order: 0`, no anchor) on the fixture's
/// first board — the batch2b US-2 recipe: with the pinned clock the
/// Today walk's `NavLastItem` lands on the habit, so `Return`'s
/// `HabitEdit` resolves it as the subject (the batch2b seeder's
/// verbatim shape, the proven walk anchor).
fn seed_habit(state: &mut AppState) {
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = taskboard_domain::habit::Habit {
        id: HabitId::from_uuid(uuid::Uuid::from_u128(0x1926_1207)),
        board,
        title: "Stretch".into(),
        description: String::new(),
        target: HabitTarget::PerWeek(NonZeroCount::new(3).expect("non-zero")),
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

/// US-1/S1 (W-4, display only): Tab reaches the Board segment — the
/// `RadioStop` tab stop gains slint focus (the focus ring's input)
/// and dispatches nothing.
#[test]
fn us1_s1_tab_focuses_the_board_segment() {
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the mount escapes to the board"
        );
        assert_eq!(
            switcher_segment(harness, "Board").accessible_enabled(),
            Some(true),
            "the Board segment is enabled"
        );
        tab_to(harness, "Board");
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Board"),
            "the Tab walk lands on the Board segment"
        );
        assert!(
            switcher_segment(harness, "Board").is_radio_button(),
            "the focused stop is the segment's radio stop"
        );
        harness.assert_commands(&[]);
        assert!(
            harness.drain_requests().is_empty(),
            "the focus walk dispatches nothing"
        );
    });
}

/// US-1/S4 (W-3, R-1): with NO segment focused, the chain verbs keep
/// their strokes exactly — Return on Today opens the habit editor
/// (typed: the `TaskDetail` view over a habit), Space on Board with a
/// walked card completes it (typed: `SetTaskDone` at the boundary).
/// The negative arm of the yield: the consult must never deflect a
/// stroke when the switcher publishes no focus.
#[test]
fn us1_s4_chain_verbs_fire_when_no_stop_is_focused() {
    // The Return leg: the pinned-clock habit fixture — the Today
    // walk's contents are date-derived (§6.1 tool 6); the assertion
    // itself is a typed view + model read, wall-free.
    let (_fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    seed_habit(&mut state);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    run_journey_with_settings(state, settings, move |harness| {
        if harness.handle.window().get_current_view() != View::Today {
            harness.handle.dispatch_action(ActionId::ViewToday);
            harness.driver.advance_time(0);
        }
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.stroke(parse("Return").expect("the stroke parses"));
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert_eq!(
            window.get_current_view(),
            View::TaskDetail,
            "with no segment focused, Return keeps the chain's HabitEdit verb"
        );
        assert!(
            window.get_task_model().is_habit,
            "the editor opened over the habit subject"
        );
        harness.assert_commands(&[]);
    });

    // The Space leg: wall-free end to end (the completion boundary is
    // clock-independent).
    let (fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the mount escapes to the board"
        );
        harness.handle.window().invoke_board_task_clicked(0, 1);
        harness.driver.advance_time(0);
        harness.stroke(parse("Space").expect("the stroke parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[taskboard_domain::StateCommand::SetTaskDone {
            id: fixture.task1,
            done: true,
        }]);
    });
}

/// US-1/S2 (W-1, AC-1): Return on the focused Board segment picks the
/// Board view (the segment's raw-key half fires `activated()` through
/// the yielded capture) — and the chain's `HabitEdit` verb does NOT
/// fire: the habit editor never mounts (the negative pin rides the
/// typed pick: `TaskDetail` would be the editor's view).
#[test]
fn us1_s2_return_picks_the_focused_board_segment() {
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        if harness.handle.window().get_current_view() != View::Today {
            harness.handle.dispatch_action(ActionId::ViewToday);
            harness.driver.advance_time(0);
        }
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Today,
            "the leg rides the Today chain (its Return binding is the wall)"
        );
        tab_to(harness, "Board");
        harness.stroke(parse("Return").expect("the stroke parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "Return on the focused Board segment picks the Board view"
        );
        harness.assert_commands(&[]);
        assert!(
            harness.drain_requests().is_empty(),
            "the pick routes no request"
        );
    });
}

/// US-1/S3 (W-2, AC-2): Space on the focused Today segment picks the
/// Today view — and the chain's `TaskComplete` does NOT fire: the
/// walked board card's done state never toggles (the negative pin:
/// the completion command must be absent from the boundary).
#[test]
fn us1_s3_space_picks_the_focused_today_segment() {
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the leg rides the Board chain (its Space binding is the wall)"
        );
        harness.handle.window().invoke_board_task_clicked(0, 1);
        harness.driver.advance_time(0);
        tab_to(harness, "Today");
        harness.stroke(parse("Space").expect("the stroke parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Today,
            "Space on the focused Today segment picks the Today view"
        );
        harness.assert_commands(&[]);
    });
}
