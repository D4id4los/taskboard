// SPDX-License-Identifier: AGPL-3.0-only

//! The pause picker's span journeys (the time-storage unification
//! round's UX plan US-3/US-5/US-6: the picker's STARTS field (W-7, the
//! ruled Q5-A layout), the badge's typed posture legs (W-5, Q2-A/R-8),
//! and the pause undo legs (W-6)). Assertion discipline is the
//! journeys suite's: terminal state + the typed commands that reached
//! the fake-engine boundary; the pushed field mirrors and the row
//! model's typed posture are the display oracles — never label text.
//! The render clock is frozen (`UiSettings::clock`), so every
//! clock-derived seed and expectation derives from the pin.

use crate::support;

use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use slint::Model as _;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::HabitPausePosture;
use taskboard_ui_slint::UiSettings;

/// The fixture habit (the habit-family journeys' shape, quota 2, daily).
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
        clocks: taskboard_domain::habit::HabitClocks::all(fixture::PINNED_NOW),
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

/// Seeds a stored pause span (the migration's backfilled shape: both
/// the span and the engine-derived through-date stand) — the span
/// resolution follows the harness calendar over the pin.
fn seed_pause_span(
    state: &mut AppState,
    habit: taskboard_domain::HabitId,
    from: chrono::DateTime<chrono::Utc>,
    through: chrono::NaiveDate,
) {
    let day = fixture::harness_calendar();
    let span = taskboard_domain::habit::PauseSpan {
        from,
        until: day.day_first_instant(
            through
                .succ_opt()
                .expect("the day after the through-date is representable"),
        ),
    };
    let row = state.habits.habits.get_mut(&habit).expect("fixture habit");
    row.pause_span = Some(span);
    row.paused_until = Some(through);
}

/// The picker journeys' mount (the habit-family recipe): the Today
/// default view, one live habit, the frozen render clock. The job
/// receives the habit's id for seed assertions.
fn pause_journey(
    seed: impl FnOnce(&mut AppState, taskboard_domain::HabitId) + Send + 'static,
    job: impl FnOnce(&mut Harness, taskboard_domain::HabitId) + Send + 'static,
) {
    let (_fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    seed(&mut state, habit);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_no_escape_with_settings(state, settings, move |harness| {
        harness.driver.advance_time(0);
        job(harness, habit);
    });
}

/// The pin's running day under the harness calendar (the seeds' and
/// expectations' shared date vocabulary — never the wall clock).
fn pinned_today() -> chrono::NaiveDate {
    fixture::harness_calendar().today(fixture::PINNED_NOW)
}

/// The window-open instant of a fixture date (the span resolution's
/// `day_first_instant` vocabulary).
fn day_open(date: chrono::NaiveDate) -> chrono::DateTime<chrono::Utc> {
    fixture::harness_calendar().day_first_instant(date)
}

/// US-5/S1 (W-7, AC-1): the pause editor opens with the STARTS field
/// defaulting to today — the ruled Q3 default, seeded from the
/// adapter's published calendar (the injected clock seam), never the
/// wall clock.
#[test]
fn us5_s1_pause_editor_opens_with_today_default() {
    pause_journey(
        |_state, _habit| {},
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            assert!(window.get_habits_pause_open(), "the editor mounted");
            assert_eq!(
                window.get_habits_pause_start_text(),
                pinned_today().to_string(),
                "the start field seeds today's date"
            );
        },
    );
}

/// US-5/S2 (W-7): the editor shows BOTH fields' pushed halves — the
/// populated STARTS seed and the THROUGH half (unseeded on a fresh
/// open, today's posture) — and nothing dispatches on open. The ruled
/// visible labels (operator ruling 2026-12-16, the Decision 15
/// amendment) assert as a11y-tree presence: the lead-in and the two
/// field captions mount with the editor — structural presence over
/// the accessible names, never copy equality.
#[test]
fn us5_s2_picker_shows_start_and_through_fields() {
    pause_journey(
        |_state, _habit| {},
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            assert!(
                !window.get_habits_pause_start_text().is_empty(),
                "the starts field carries a seed"
            );
            assert!(
                window.get_habits_pause_through_text().is_empty(),
                "the through field starts unseeded (the fresh-open posture)"
            );
            let lead = support::driver::find_by_label_on(window, "Pause habit");
            assert!(lead.is_some(), "the editor's lead-in label mounts");
            let from = support::driver::find_by_label_on(window, "from:");
            assert!(from.is_some(), "the start field's caption mounts");
            let to = support::driver::find_by_label_on(window, "to:");
            assert!(to.is_some(), "the through field's caption mounts");
            assert!(
                harness.engine.drain().is_empty(),
                "the open dispatched nothing"
            );
        },
    );
}

/// US-5/S3 (W-7): staging a future start dispatches nothing — the
/// draft stages in the adapter mirror only.
#[test]
fn us5_s3_future_start_stages_without_dispatch() {
    pause_journey(
        |_state, _habit| {},
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            let future = (pinned_today() + chrono::Duration::days(7)).to_string();
            window.invoke_habits_pause_start_edited(future.clone().into());
            harness.driver.advance_time(0);
            assert_eq!(
                window.get_habits_pause_start_text(),
                future,
                "the staged start rides the mirror"
            );
            assert!(
                window.get_habits_pause_open(),
                "the editor stays open while staging"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "the stage dispatched nothing"
            );
        },
    );
}

/// US-5/S4 (W-7, AC-2): committing plans the SCHEDULED span — the
/// exact `PlannedPause` instants resolve through the adapter's
/// calendar (`day_first_instant`), the staged start verbatim.
#[test]
fn us5_s4_commit_plans_the_scheduled_span() {
    pause_journey(
        |_state, _habit| {},
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            let start = pinned_today() + chrono::Duration::days(7);
            let through = pinned_today() + chrono::Duration::days(9);
            window.invoke_habits_pause_start_edited(start.to_string().into());
            window.invoke_habits_pause_until_picked(through.to_string().into());
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [
                    StateCommand::PauseHabit {
                        pause: Some(pause), ..
                    },
                ] => {
                    assert_eq!(
                        pause.from,
                        day_open(start),
                        "the span's start resolves through the calendar"
                    );
                    assert_eq!(
                        pause.until,
                        day_open(through.succ_opt().expect("the day after the through-date")),
                        "the span's end is the morning after the through-day"
                    );
                }
                other => panic!("the commit routes the exact span, got {other:?}"),
            }
        },
    );
}

/// US-3/S2 (W-5, AC-1): a freshly minted (active) pause's badge
/// carries the ACTIVE posture — the row model's typed field, never
/// label text.
#[test]
fn us3_s2_badge_carries_span_start() {
    pause_journey(
        |state, habit| {
            let through = pinned_today() + chrono::Duration::days(2);
            seed_pause_span(state, habit, day_open(pinned_today()), through);
        },
        |harness, _habit| {
            harness.driver.advance_time(0);
            let row = harness
                .handle
                .window()
                .get_habits_model()
                .row_data(0)
                .expect("row");
            assert!(
                row.paused,
                "the standing pause renders the paused bit (containment)"
            );
            assert_eq!(
                row.pause_posture,
                HabitPausePosture::Active,
                "the span inside now renders the active posture"
            );
        },
    );
}

/// US-5/S5 (W-5, AC-2): a scheduled pause renders the SCHEDULED
/// posture before it fires — and nothing is excused yet (the paused
/// bit stays down; the containment read).
#[test]
fn us5_s5_scheduled_badge_renders() {
    pause_journey(
        |state, habit| {
            let start = pinned_today() + chrono::Duration::days(7);
            let through = start + chrono::Duration::days(2);
            seed_pause_span(state, habit, day_open(start), through);
        },
        |harness, _habit| {
            harness.driver.advance_time(0);
            let row = harness
                .handle
                .window()
                .get_habits_model()
                .row_data(0)
                .expect("row");
            assert_eq!(
                row.pause_posture,
                HabitPausePosture::Scheduled,
                "the future span renders the scheduled posture"
            );
            assert!(
                !row.paused,
                "a scheduled pause excuses nothing yet (containment)"
            );
        },
    );
}

/// US-5/S6 (W-5): the posture keys on containment AT the frozen now —
/// a span whose start lies before the pin renders active, one after
/// renders scheduled (the flank pair over `fixture::PINNED_NOW`).
#[test]
fn us5_s6_badge_flips_active_at_start() {
    let mount = |from: chrono::NaiveDate| {
        pause_journey(
            move |state, habit| {
                let through = from + chrono::Duration::days(2);
                seed_pause_span(state, habit, day_open(from), through);
            },
            move |harness, _habit| {
                harness.driver.advance_time(0);
                let row = harness
                    .handle
                    .window()
                    .get_habits_model()
                    .row_data(0)
                    .expect("row");
                if from <= pinned_today() {
                    assert_eq!(
                        row.pause_posture,
                        HabitPausePosture::Active,
                        "the started span renders active at the pin"
                    );
                } else {
                    assert_eq!(
                        row.pause_posture,
                        HabitPausePosture::Scheduled,
                        "the future span renders scheduled at the pin"
                    );
                }
            },
        );
    };
    // The flank pair: one span already begun, one beginning later.
    mount(pinned_today() - chrono::Duration::days(1));
    mount(pinned_today() + chrono::Duration::days(1));
}

/// US-6/S1 (W-7, AC-1): the editor opens over a standing pause with
/// BOTH fields populated from the stored span (the start and the
/// derived through-date).
#[test]
fn us6_s1_editor_shows_current_span() {
    pause_journey(
        |state, habit| {
            let through = pinned_today() + chrono::Duration::days(2);
            seed_pause_span(state, habit, day_open(pinned_today()), through);
        },
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            assert_eq!(
                window.get_habits_pause_start_text(),
                pinned_today().to_string(),
                "the start field shows the stored span's start date"
            );
            assert_eq!(
                window.get_habits_pause_through_text(),
                (pinned_today() + chrono::Duration::days(2)).to_string(),
                "the through field shows the derived through-date"
            );
        },
    );
}

/// US-6/S2 (W-7): extending the end of an ACTIVE pause re-plans the
/// span with the stored start (the aged start rides the edit law) and
/// the new through-day — the exact command. The stored start is AGED
/// (three days back — the real active pause's shape): the seeded field
/// carries a past date, and the commit stays legal through the engine's
/// D-e5 unchanged-start exception (`validate_pause`'s
/// `stored_from_matches` — the domain suite's
/// `pause_extend_with_unchanged_aged_start_passes` owns the engine
/// half; this journey owns the picker's routing half).
#[test]
fn us6_s2_extend_end_re_derives() {
    pause_journey(
        |state, habit| {
            let aged = pinned_today() - chrono::Duration::days(3);
            let through = pinned_today() + chrono::Duration::days(2);
            seed_pause_span(state, habit, day_open(aged), through);
        },
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            let new_through = pinned_today() + chrono::Duration::days(5);
            window.invoke_habits_pause_until_picked(new_through.to_string().into());
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [
                    StateCommand::PauseHabit {
                        pause: Some(pause), ..
                    },
                ] => {
                    assert_eq!(
                        pause.from,
                        day_open(pinned_today() - chrono::Duration::days(3)),
                        "the aged stored start rides the edit unchanged"
                    );
                    assert_eq!(
                        pause.until,
                        day_open(
                            new_through
                                .succ_opt()
                                .expect("the day after the through-date")
                        ),
                        "the extension resolves the new through-day"
                    );
                }
                other => panic!("the extension routes the exact span, got {other:?}"),
            }
        },
    );
}

/// US-6/S3 (W-7): moving a SCHEDULED pause's start re-plans the span
/// with the new start (no stats effect — it never covered anything).
#[test]
fn us6_s3_scheduled_start_moves() {
    pause_journey(
        |state, habit| {
            let start = pinned_today() + chrono::Duration::days(7);
            let through = start + chrono::Duration::days(2);
            seed_pause_span(state, habit, day_open(start), through);
        },
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            let moved = pinned_today() + chrono::Duration::days(10);
            window.invoke_habits_pause_start_edited(moved.to_string().into());
            let through = pinned_today() + chrono::Duration::days(12);
            window.invoke_habits_pause_until_picked(through.to_string().into());
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [
                    StateCommand::PauseHabit {
                        pause: Some(pause), ..
                    },
                ] => {
                    assert_eq!(
                        pause.from,
                        day_open(moved),
                        "the moved start resolves verbatim"
                    );
                }
                other => panic!("the move routes the exact span, got {other:?}"),
            }
        },
    );
}

/// US-6/S4 (W-6): cancelling a SCHEDULED pause routes the `None`
/// clear leg and the badge clears with the span (the countdown
/// simply never fires).
#[test]
fn us6_s4_cancel_clears_the_triple() {
    pause_journey(
        |state, habit| {
            let start = pinned_today() + chrono::Duration::days(7);
            let through = start + chrono::Duration::days(2);
            seed_pause_span(state, habit, day_open(start), through);
        },
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_resume_asked(0);
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [StateCommand::PauseHabit { pause: None, .. }] => {}
                other => panic!("the cancel routes the clear leg, got {other:?}"),
            }
            // The apply's continuity (the fake's settle): the triple
            // clears and the badge posture drops to none.
            harness.engine.settle(&harness.handle);
            let row = harness
                .handle
                .window()
                .get_habits_model()
                .row_data(0)
                .expect("row");
            assert_eq!(
                row.pause_posture,
                HabitPausePosture::None,
                "the cancelled pause clears the badge"
            );
            assert!(!row.paused, "the paused bit clears with the span");
        },
    );
}

/// US-6/S5 (W-6): undoing a pause cancel restores the previous
/// posture exactly (the pre-image face; the restore SEMANTICS are the
/// domain undo suite's).
#[test]
fn us6_s5_undo_restores_the_posture() {
    pause_journey(
        |state, habit| {
            let through = pinned_today() + chrono::Duration::days(2);
            seed_pause_span(state, habit, day_open(pinned_today()), through);
        },
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_resume_asked(0);
            harness.driver.advance_time(0);
            harness.engine.settle(&harness.handle);
            let row = harness
                .handle
                .window()
                .get_habits_model()
                .row_data(0)
                .expect("row");
            assert_eq!(
                row.pause_posture,
                HabitPausePosture::None,
                "precondition: the cancel applied"
            );
            drop(row);
            harness
                .handle
                .dispatch_action(taskboard_ui_slint::actions::ActionId::AppUndo);
            harness.driver.advance_time(0);
            harness.engine.settle(&harness.handle);
            let row = harness
                .handle
                .window()
                .get_habits_model()
                .row_data(0)
                .expect("row");
            assert_eq!(
                row.pause_posture,
                HabitPausePosture::Active,
                "the undo restored the active posture"
            );
        },
    );
}

/// C4-4's legacy law: a date-only pause (every pre-span row) keeps
/// today's posture with NO since half — the typed posture stays None
/// while the paused bit renders (the fallback law at `habit.rs`).
#[test]
fn the_legacy_date_pause_keeps_todays_posture() {
    pause_journey(
        |state, habit| {
            let row = state.habits.habits.get_mut(&habit).expect("fixture habit");
            row.paused_until = Some(pinned_today() + chrono::Duration::days(2));
        },
        |harness, _habit| {
            harness.driver.advance_time(0);
            let row = harness
                .handle
                .window()
                .get_habits_model()
                .row_data(0)
                .expect("row");
            assert!(row.paused, "the legacy date law renders the paused bit");
            assert_eq!(
                row.pause_posture,
                HabitPausePosture::None,
                "no span means no since half (today's posture)"
            );
        },
    );
}

/// C4-3's prevention choice: committing a start before today refuses
/// typed at the picker — the notice arms, the editor stays open with
/// the draft intact, nothing dispatches (the engine's
/// `PauseStartInThePast` remains the authority).
#[test]
fn the_past_start_commit_refuses_and_holds_the_editor_open() {
    pause_journey(
        |_state, _habit| {},
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            window.invoke_habits_pause_start_edited("2000-01-01".into());
            let through = pinned_today() + chrono::Duration::days(2);
            window.invoke_habits_pause_until_picked(through.to_string().into());
            harness.driver.advance_time(0);
            assert!(
                harness.engine.drain().is_empty(),
                "the refused draft routes nothing"
            );
            assert!(
                window.get_habits_pause_open(),
                "the editor stays open with the draft intact"
            );
            assert!(
                window.get_notice_visible(),
                "the typed past-start refusal surfaced"
            );
        },
    );
}

/// The series picker's twin (W-7): the recur editor's STARTS field
/// stages the same way and the commit routes the exact `PauseSeries`
/// span over the viewed subject.
#[test]
fn the_series_picker_routes_the_staged_start() {
    let (fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let task = fx.task0;
    let recur = taskboard_domain::RecurRule {
        series: taskboard_domain::SeriesId::from_uuid(uuid::Uuid::now_v7()),
        anchor: pinned_today(),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::EveryDays::new(1).expect("1 is a valid interval"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    };
    let mut row = state.tasks.get(&task).expect("fixture task").clone();
    row.recur = Some(recur);
    state.tasks.insert(task, row);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        // The task-detail mount (the entries-overlay golden cell's
        // capture idiom, minus the overlay open).
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFirstItem);
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::TaskEdit);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_task_recur_pause_asked();
        harness.driver.advance_time(0);
        assert!(
            window.get_task_model().recur_pause_open,
            "the editor mounted"
        );
        // The ruled visible labels (operator ruling 2026-12-16, the
        // Decision 15 amendment): the series picker's lead-in uses the
        // noun the surface already speaks ("Pause series" — the row's
        // own affordance and the registry label), the captions mirror
        // the habit picker's. A11y-tree presence, never copy equality.
        let lead = support::driver::find_by_label_on(window, "Pause series");
        assert!(lead.is_some(), "the series editor's lead-in label mounts");
        let from = support::driver::find_by_label_on(window, "from:");
        assert!(from.is_some(), "the start field's caption mounts");
        let to = support::driver::find_by_label_on(window, "to:");
        assert!(to.is_some(), "the through field's caption mounts");
        let start = pinned_today() + chrono::Duration::days(7);
        let through = pinned_today() + chrono::Duration::days(9);
        window.invoke_task_recur_pause_start_edited(start.to_string().into());
        window.invoke_task_recur_pause_accepted(through.to_string().into());
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [
                StateCommand::PauseSeries {
                    pause: Some(pause), ..
                },
            ] => {
                assert_eq!(
                    pause.from,
                    day_open(start),
                    "the series span's start resolves through the calendar"
                );
            }
            other => panic!("the series commit routes the exact span, got {other:?}"),
        }
    });
}

/// The series picker's through-date draft gate (#1973, the habit
/// twin's US-2/S2 posture): committing a through-date before today
/// refuses typed at the picker — the notice arms, the editor stays
/// open with the draft intact, nothing dispatches. The gap this
/// closes: the accept used to close the editor and route
/// `PauseSeries` into the fire-and-forget command lane, where the
/// engine's `InvalidPauseSpan` refusal was never seen.
#[test]
fn the_series_pause_past_through_refuses_and_holds_the_editor_open() {
    let (fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let task = fx.task0;
    let recur = taskboard_domain::RecurRule {
        series: taskboard_domain::SeriesId::from_uuid(uuid::Uuid::now_v7()),
        anchor: pinned_today(),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::EveryDays::new(1).expect("1 is a valid interval"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    };
    let mut row = state.tasks.get(&task).expect("fixture task").clone();
    row.recur = Some(recur);
    state.tasks.insert(task, row);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        // The task-detail mount (the staged-start leg's recipe).
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFirstItem);
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::TaskEdit);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            window.invoke_task_recur_pause_asked();
            harness.driver.advance_time(0);
            assert!(
                window.get_task_model().recur_pause_open,
                "the editor mounted"
            );
            // The STARTS field stays untouched (the empty field plans
            // today); the typed through-date is yesterday.
            let through = pinned_today() - chrono::Duration::days(1);
            window.invoke_task_recur_pause_accepted(through.to_string().into());
            harness.driver.advance_time(0);
        }
        harness.assert_commands(&[]);
        let window = harness.handle.window();
        assert!(
            window.get_task_model().recur_pause_open,
            "the editor stays open with the draft intact"
        );
        assert!(
            window.get_notice_visible(),
            "the typed past-through refusal surfaced"
        );
    });
}

/// The gate's contrast pin (#1973): a future through-date commits
/// exactly as before — the default-start span (the empty STARTS field
/// plans today) dispatches and the editor closes. Stated as a pin so
/// a future tightening of the gate cannot silently narrow the legal
/// path (green on the unchanged tree by design — it pins today's
/// accept shape, it is not a red demonstration).
#[test]
fn the_series_pause_future_through_still_dispatches_and_closes() {
    let (fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let task = fx.task0;
    let recur = taskboard_domain::RecurRule {
        series: taskboard_domain::SeriesId::from_uuid(uuid::Uuid::now_v7()),
        anchor: pinned_today(),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::EveryDays::new(1).expect("1 is a valid interval"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    };
    let mut row = state.tasks.get(&task).expect("fixture task").clone();
    row.recur = Some(recur);
    state.tasks.insert(task, row);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        // The task-detail mount (the staged-start leg's recipe).
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFirstItem);
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::TaskEdit);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_task_recur_pause_asked();
        harness.driver.advance_time(0);
        assert!(
            window.get_task_model().recur_pause_open,
            "the editor mounted"
        );
        // The STARTS field stays untouched (the empty field plans
        // today); the typed through-date is nine days out.
        let through = pinned_today() + chrono::Duration::days(9);
        window.invoke_task_recur_pause_accepted(through.to_string().into());
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [
                StateCommand::PauseSeries {
                    pause: Some(pause), ..
                },
            ] => {
                assert_eq!(
                    pause.from,
                    day_open(pinned_today()),
                    "the empty STARTS field plans today's window open"
                );
                assert_eq!(
                    pause.until,
                    day_open(through.succ_opt().expect("the day after the through-date")),
                    "the span's end is the morning after the through-day"
                );
            }
            other => panic!("the commit routes the exact span, got {other:?}"),
        }
        // The editor's close lands on the pushed model with the
        // engine's round-trip (the commit seam drops the flag, the
        // apply's refresh pushes it) — settle is the harness's
        // deterministic stand-in for that round-trip (the us6_s4
        // shape).
        harness.engine.settle(&harness.handle);
        let window = harness.handle.window();
        assert!(
            !window.get_task_model().recur_pause_open,
            "the editor closes on accept"
        );
    });
}

/// US-84/S2's disarm leg (#1801): the series pause editor's Cancel
/// seam is a D20 reset site — the fielded editor's unmount fires no
/// loss event, so the disarm tail must reset the editing facts and
/// hand the focus back (the popover-settle law's shape).
#[test]
fn the_series_pause_disarm_resets_the_editing_facts() {
    let (fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let task = fx.task0;
    let recur = taskboard_domain::RecurRule {
        series: taskboard_domain::SeriesId::from_uuid(uuid::Uuid::now_v7()),
        anchor: pinned_today(),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::EveryDays::new(1).expect("1 is a valid interval"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    };
    let mut row = state.tasks.get(&task).expect("fixture task").clone();
    row.recur = Some(recur);
    state.tasks.insert(task, row);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        // The task-detail mount (the entries-overlay golden cell's
        // capture idiom, minus the overlay open).
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFirstItem);
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::TaskEdit);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_task_recur_pause_asked();
        harness.driver.advance_time(0);
        assert!(
            window.get_task_model().recur_pause_open,
            "the editor mounted"
        );
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the pause field's autofocus opt-in holds the focus"
        );
        window.invoke_task_recur_pause_cancelled();
        harness.driver.advance_time(0);
        assert!(
            !window.get_task_model().recur_pause_open,
            "the cancel seam disarms the editor"
        );
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the disarm tail resets the editing facts (#1801)"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "cancel writes nothing (the destructive-role dismissal law)"
        );
    });
}

/// The habit twin (#1801): the pause editor's disarm funnel (one path
/// for the Cancel seam, the Escape arm, and the takeover settle) runs
/// the same D20 reset tail.
#[test]
fn the_habit_pause_disarm_resets_the_editing_facts() {
    pause_journey(
        |_, _| {},
        |harness, _habit| {
            let window = harness.handle.window();
            window.invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            assert!(window.get_habits_pause_open(), "the editor mounted");
            assert_eq!(
                harness.text_focus_count(),
                1,
                "the pause field's autofocus opt-in holds the focus"
            );
            window.invoke_habits_pause_cancelled();
            harness.driver.advance_time(0);
            assert!(
                !window.get_habits_pause_open(),
                "the disarm funnel closes the editor"
            );
            assert_eq!(
                harness.text_focus_count(),
                0,
                "the disarm tail resets the editing facts (#1801)"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "cancel writes nothing (the destructive-role dismissal law)"
            );
        },
    );
}
