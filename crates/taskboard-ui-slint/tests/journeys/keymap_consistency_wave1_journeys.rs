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

// -- US-43: the emacs mechanical repairs (#1628/#1633/#1634, W-12) ----

use support::focus_journey::{JourneyHarness, golden_state_journey};

use taskboard_ui_slint::keymap::Preset;

/// US-43/S1 (#1628): the emacs board chain no longer opens the
/// board-create flow on `C-c Ctrl+b` — the sequence was
/// SequenceDrawn-identical to the mute's Global row, and the Board
/// row won, so presses opened new boards over armed banners. With
/// board-create moved to `C-c N`, the freed chord routes the mute
/// verb (typed `NoTarget` while no banner row holds the one-shot
/// target — the mute's keyboard reach is the contract suite's
/// `the_emacs_bundle_rows_resolve_after_the_wave1_re_keys` pin; the
/// banner surface's row-focus prerequisite is unchanged surface
/// behavior).
#[test]
fn us43_s1_mute_chord_reachable_from_board() {
    golden_state_journey(|state| {
        let preset = Preset::Emacs;
        let mut harness = JourneyHarness::mount(state, preset);
        press_seq(&mut harness, &["Ctrl+c", "Ctrl+b"]);
        harness.advance();
        assert!(
            !harness.handle.window().get_board_create_open(),
            "the shadowed chord no longer opens the board-create flow"
        );
        harness.assert_commands(&[]);
    });
}

/// Presses a two-stroke sequence stroke by stroke (the driver's
/// delivery is per-press; the resolver composes the sequence).
fn press_seq(harness: &mut JourneyHarness, spellings: &[&str]) {
    for spelling in spellings {
        harness.stroke(parse(spelling));
    }
}

/// US-43/S2 (#1628 — the plan's nominated
/// `us43_s2_board_create_moves_to_c_c_N`): the bare-shift twin `C-c N`
/// carries board-create in the emacs board chain (the create flow
/// arms; the old shadowed chord is freed for the bell).
#[test]
// The uppercase N is the UX journey plan's nominated step token
// (us43_s2_board_create_moves_to_c_c_N, W-12) — the stroke itself is
// the bare-shift `N`; the non-snake-case allowance is the token's.
#[allow(non_snake_case)]
fn us43_s2_board_create_moves_to_c_c_N() {
    golden_state_journey(|state| {
        let preset = Preset::Emacs;
        let mut harness = JourneyHarness::mount(state, preset);
        press_seq(&mut harness, &["Ctrl+c", "N"]);
        harness.advance();
        assert!(
            harness.handle.window().get_board_create_open(),
            "C-c N arms the board-create flow"
        );
    });
}

/// US-43/S3 (#1633): the emacs board chain reopens a completed
/// focused task with the plain `Ctrl+Space` — the same spelling the
/// preset already binds at Today and `TaskDetail` (the lone divergent
/// `C-c Ctrl+Space` spelling is gone).
#[test]
fn us43_s3_reopen_chord_unified_at_board() {
    golden_state_journey(|state| {
        let preset = Preset::Emacs;
        let mut harness = JourneyHarness::mount(state, preset);
        harness.press_preset(preset, ActionId::NavFocusDown);
        harness.advance();
        harness.press_preset(preset, ActionId::TaskComplete);
        harness.advance();
        harness.engine.settle(&harness.handle);
        harness.stroke(parse("Ctrl+Space"));
        harness.advance();
        let drained = harness.engine.drain();
        assert!(
            matches!(
                drained.as_slice(),
                [taskboard_domain::StateCommand::SetTaskDone { done: false, .. }]
            ),
            "Ctrl+Space reopens the done subject, got {drained:?}"
        );
    });
}

/// US-43/S4 (#1634): the emacs due editor takes the shifted-twin
/// `C-c Ctrl+D` at the detail — the old `C-c Ctrl+d` was
/// SequenceDrawn-identical to `BoardDelete`'s Board row (a
/// second-stroke contradiction across sibling chains).
#[test]
fn us43_s4_due_edit_shifted_twin_spelling() {
    golden_state_journey(|state| {
        let preset = Preset::Emacs;
        let mut harness = JourneyHarness::mount(state, preset);
        harness.press_preset(preset, ActionId::NavFocusDown);
        harness.advance();
        harness.press_preset(preset, ActionId::TaskEdit);
        harness.advance();
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::TaskDetail,
            "the detail is open"
        );
        press_seq(&mut harness, &["Ctrl+c", "Ctrl+D"]);
        harness.advance();
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "C-c Ctrl+D arms the due editor's picker"
        );
    });
}

/// US-36/S4 (#1630, W-6's `HabitLog` slice): the moved log chord
/// `Ctrl+Alt+l` routes the exact `LogHabit` over the focused habit
/// row in every preset — the mnemonic survives, the chord joins the
/// ratified `Ctrl+Alt` secondary-opener family, and the double-booked
/// `Ctrl+Shift+l` (`LabelManage`'s sibling-view chord) frees at Today.
#[test]
fn us36_s4_habit_log_chord_moves_to_ctrl_alt_l() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    run_today(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.driver.press_stroke(parse("Ctrl+Alt+l"));
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::LogHabit { .. }] => {}
            other => panic!("the moved log chord routes over the focused row, got {other:?}"),
        }
    });
}

// -- US-42: the planner's vertical half (#1635, W-11) ------------------

use crate::walk_planner_support as planner_support;

use slint::Model as _;

/// The planner journeys' fixture: a placed box plus the unplaced pool
/// (the US-15 planner fixture's shape).
fn planner_fixture() -> taskboard_domain::AppState {
    let (fx, mut state) = fixture::golden_state();
    let _box_task = planner_support::place_stack_b_box(&mut state, fx.stack_b);
    state
}

/// The plan model's cursor bits: `(boxes, pool)` armed flags.
fn plan_cursor_bits(window: &taskboard_ui_slint::AppWindow) -> (Vec<bool>, Vec<bool>) {
    let model = window.get_plan_model();
    let boxes: Vec<bool> = (0..model.boxes.row_count())
        .map(|i| model.boxes.row_data(i).expect("row").cursor)
        .collect();
    let pool: Vec<bool> = (0..model.pool.row_count())
        .map(|i| model.pool.row_data(i).expect("row").cursor)
        .collect();
    (boxes, pool)
}

/// US-42/S1 (#1635 — the plan's nominated
/// `us42_s1_planner_verticals_step_the_cursor`): at `PlanNextDay` the
/// standard preset's bare `Up`/`Down` arm and step the K4 cursor over
/// the focused pane's rows — the interpretation table's existing
/// reading, now keymap-reachable (the parity gap closed).
#[test]
fn us42_s1_planner_verticals_step_the_cursor() {
    let state = planner_fixture();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1200, 900);
        harness.handle.dispatch_action(ActionId::ViewPlanNextDay);
        harness.driver.advance_time(0);
        harness.stroke(parse("Down"));
        harness.driver.advance_time(0);
        assert_eq!(
            plan_cursor_bits(harness.handle.window()),
            (vec![true], vec![false, false]),
            "Down arms the boxes pane's first row"
        );
        harness.stroke(parse("Up"));
        harness.driver.advance_time(0);
        assert_eq!(
            plan_cursor_bits(harness.handle.window()),
            (vec![true], vec![false, false]),
            "Up clamps at the first row (no wrap)"
        );
    });
}

/// US-42/S2 (#1635): the emacs preset's `C-n`/`C-p` walk the planner
/// cursor identically — the same home-row vertical grammar the
/// preset binds in the other view contexts.
#[test]
fn us42_s2_emacs_home_row_verticals_walk_the_planner() {
    let state = planner_fixture();
    let preset = Preset::Emacs;
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: true,
        },
        move |_driver| {
            let mut harness = JourneyHarness::mount(state, preset);
            harness.handle.dispatch_action(ActionId::ViewPlanNextDay);
            harness.advance();
            press_seq(&mut harness, &["Ctrl+n"]);
            harness.advance();
            assert_eq!(
                plan_cursor_bits(harness.handle.window()),
                (vec![true], vec![false, false]),
                "C-n arms the boxes pane's first row"
            );
            press_seq(&mut harness, &["Ctrl+p"]);
            harness.advance();
            assert_eq!(
                plan_cursor_bits(harness.handle.window()),
                (vec![true], vec![false, false]),
                "C-p clamps at the first row (no wrap)"
            );
        },
    );
}
