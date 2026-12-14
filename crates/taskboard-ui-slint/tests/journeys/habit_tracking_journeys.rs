// SPDX-License-Identifier: AGPL-3.0-only

//! The habit time tracking journeys (the 2026-11-24 habit-tracking UX
//! journey plan's §8-nominated evidence file): US-30's row play
//! control, US-31's menu row + chord parity, US-32's running display.
//! Assertion discipline is the journeys suite's: typed commands at the
//! fake-engine boundary, never text oracles (the elapsed chip is
//! asserted structurally — a non-empty derived phrase rides the row
//! model, its wording is the stage-3 walkthrough's).

use crate::support;

use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use slint::ComponentHandle as _;
use slint::Model as _;
use taskboard_domain::{AppState, HabitTimeEntry, StateCommand};
use taskboard_ui_slint::KeyboardState;
use taskboard_ui_slint::actions::ActionId;

fn keyboard(harness: &Harness) -> KeyboardState<'_> {
    harness.handle.window().global::<KeyboardState>()
}

/// The journeys' habit fixture (the habit-family file's twin): one
/// live daily habit (quota 2) on the fixture board.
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

/// Seeds an open habit time entry (the running timer) on `habit`.
pub(crate) fn state_open_entry(state: &mut AppState, habit: taskboard_domain::HabitId) {
    let now = chrono::Utc::now();
    let entry = HabitTimeEntry {
        id: taskboard_domain::ids::HabitTimeEntryId::from_uuid(uuid::Uuid::now_v7()),
        habit,
        habit_title: "water".to_owned(),
        start: now - chrono::TimeDelta::try_minutes(5).unwrap(),
        end: None,
        created_at: now - chrono::TimeDelta::try_minutes(5).unwrap(),
        updated_at: now - chrono::TimeDelta::try_minutes(5).unwrap(),
        by: None,
        start_stamp: None,
        end_stamp: None,
    };
    state.habits.time_log.insert(entry.id, entry);
}

/// US-30/S1 (W-1, AC-1): pressing the row's play control routes the
/// exact `StateCommand::StartHabitTracking` over the row (the dead
/// affordance's repair — the control is live).
#[test]
fn us30_s1_play_control_routes_habit_track_toggle() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_track_asked(0);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::StartHabitTracking { .. }] => {}
            other => panic!("the play control routes StartHabitTracking, got {other:?}"),
        }
    });
}

/// US-31/S1 (W-2, AC-2): the habit context menu carries the tracking
/// row, and activating the same route dispatches exactly what the play
/// control dispatches (click ≡ menu — one semantics, one seam).
#[test]
fn us31_s1_menu_row_routes_the_same_toggle() {
    let (_fixture, mut state) = fixture::journey_state();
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
        assert!(
            actions.contains(&"habit.track-toggle".to_owned()),
            "the tracking row renders in {actions:?}"
        );
        // The menu's rows route `ActionId`s (W-2: no new seam) — the
        // same route the play control speaks dispatches the same
        // command over the armed subject.
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::HabitTrackToggle);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::StartHabitTracking { .. }] => {}
            other => panic!("the menu row routes the same toggle, got {other:?}"),
        }
    });
}

/// US-31/S2 (W-3, AC-1): the chord over the walk's landing routes the
/// same toggle — the keyboard path mints the one-shot habit subject
/// exactly as the row seam does (the skip chord's shape).
#[test]
fn us31_s2_chord_routes_the_same_toggle() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        // The walk enters the habits section's row (the last Today
        // section) — no pointer fact, the keyboard path alone.
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::HabitTrackToggle);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::StartHabitTracking { .. }] => {}
            other => panic!("the chord routes the same toggle, got {other:?}"),
        }
    });
}

/// US-31/S3 (W-1, AC-3 of US-30): with this habit's open entry
/// running, the same toggle routes `StopHabitTracking` — the state
/// half lives in the router arm, the idempotent `NoOps` own the rest.
#[test]
fn us31_s3_toggle_stop_dispatches_stop() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    state_open_entry(&mut state, habit);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_habits_track_asked(0);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::StopHabitTracking { .. }] => {}
            other => panic!("the toggle routes StopHabitTracking, got {other:?}"),
        }
    });
}

/// US-32/S1 (W-4/W-5, AC-1): with an open habit entry, the row's
/// `track_state` is `RunningHere` and the elapsed chip derives from
/// the open entry's start (display derives at read — structural
/// assertion, never chip-wording text).
#[test]
fn us32_s1_running_chip_derives_from_open_entry() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    state_open_entry(&mut state, habit);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        let row = window.get_habits_model().row_data(0).expect("row");
        assert!(
            row.card.track_state == taskboard_ui_slint::TrackCardState::RunningHere,
            "the fold reports RunningHere while the entry is open"
        );
        // The elapsed chip mounts with a derived (non-empty) phrase.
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
            chips.iter().any(|label| !label.is_empty()) && chips.len() >= 2,
            "the elapsed chip derives from the open entry, chips {chips:?}"
        );
        let _ = habit;
    });
}

/// Mounts `state` on Today with the headless renderer and delivers a
/// single physical click at the center of the habit row's track button
/// addressed by `button_label`, returning the drained engine commands.
fn click_habit_track_button(state: AppState, button_label: &'static str) -> Vec<StateCommand> {
    let commands = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = std::sync::Arc::clone(&commands);
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: true,
        },
        move |driver| {
            let mut harness = Harness::mount_on_driver_no_escape_with_settings(
                std::mem::take(driver),
                state,
                taskboard_ui_slint::UiSettings::default(),
            );
            harness.driver.set_window_size(1000, 800);
            let _ = harness.driver.snapshot();
            harness.driver.advance_time(0);

            let log_box = harness
                .driver
                .find_by_label("Log habit +1")
                .expect("habit row log checkbox is mounted");
            let (_, log_y) = support::driver::centre(&log_box);
            let track_btn = harness
                .driver
                .find_all_by_label(button_label)
                .into_iter()
                .find(|el| (support::driver::centre(el).1 - log_y).abs() < 24.0)
                .unwrap_or_else(|| {
                    panic!("habit row track button is mounted with label {button_label:?}")
                });
            let (tx, ty) = support::driver::centre(&track_btn);

            harness.driver.click_at(tx, ty);
            let _ = harness.driver.snapshot();
            harness.driver.advance_time(0);
            *captured.lock().expect("lock") = harness.engine.drain();
        },
    );
    commands.lock().expect("lock").clone()
}

/// #1701: a single physical click on an untracked habit row's track
/// button must dispatch `StartHabitTracking` on the FIRST click (not
/// be swallowed by a `FocusScope` declared after `track-hit`), and a
/// single click while running must dispatch `StopHabitTracking`.
#[test]
fn single_physical_click_on_habit_track_button_starts_and_stops_tracking() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    match click_habit_track_button(state, "Track habit").as_slice() {
        [StateCommand::StartHabitTracking { habit: started }] => {
            assert_eq!(*started, habit);
        }
        other => panic!(
            "first physical click on untracked habit track button must dispatch StartHabitTracking, got {other:?}"
        ),
    }

    let (_fixture, mut running_state) = fixture::journey_state();
    let board = *running_state.boards.keys().next().expect("fixture board");
    let running_habit = state_habit(&mut running_state, board);
    state_open_entry(&mut running_state, running_habit);
    match click_habit_track_button(running_state, "Stop tracking habit").as_slice() {
        [StateCommand::StopHabitTracking { habit: stopped }] => {
            assert_eq!(*stopped, running_habit);
        }
        other => panic!(
            "single physical click on running habit track button must dispatch StopHabitTracking, got {other:?}"
        ),
    }
}

/// Applies the Today-view habit-subject action translation the adapter
/// performs on a focused habit row (`translate_for_subject` plus the
/// wave-1 subject-aware `TaskTrackToggle` / `TaskDelete` flips).
fn habit_today_effective_action(resolved: ActionId) -> ActionId {
    match resolved {
        ActionId::TaskComplete => ActionId::HabitLog,
        ActionId::TaskTrackToggle => ActionId::HabitTrackToggle,
        ActionId::TaskDelete => ActionId::HabitRemove,
        other => other,
    }
}

/// #1734: hovering the habit row's log checkbox and track button arms
/// tooltips whose advertised shortcut keys resolve (under the active
/// preset's Today chain + focused-habit translation) to each control's
/// OWN action — `HabitLog` for the checkbox and `HabitTrackToggle` for
/// the track button (never `HabitEdit` / `Return`).
#[test]
fn habit_row_controls_advertise_hover_hints_that_resolve_to_their_own_actions() {
    use taskboard_ui_slint::TooltipState;
    use taskboard_ui_slint::actions::ContextId;
    use taskboard_ui_slint::keymap::{Keymap, Preset, stroke};

    let today_chain = [ContextId::Today, ContextId::ViNormal, ContextId::Global];

    for preset in [Preset::Standard, Preset::Emacs, Preset::Vi] {
        let (_fixture, mut state) = fixture::journey_state();
        let board = *state.boards.keys().next().expect("fixture board");
        state_habit(&mut state, board);
        let keymap = Keymap::from_preset(preset);

        support::driver::run(
            support::driver::DriverOptions {
                headless_renderer: true,
            },
            move |driver| {
                let mut harness = Harness::mount_on_driver_no_escape_with_settings(
                    std::mem::take(driver),
                    state,
                    taskboard_ui_slint::UiSettings {
                        keymap: keymap.clone(),
                        ..taskboard_ui_slint::UiSettings::default()
                    },
                );
                harness.driver.set_window_size(1000, 800);
                let _ = harness.driver.snapshot();
                harness.driver.advance_time(0);

                let log_box = harness
                    .driver
                    .find_by_label("Log habit +1")
                    .expect("habit row log checkbox is mounted");
                let (lx, ly) = support::driver::centre(&log_box);
                let track_btn = harness
                    .driver
                    .find_all_by_label("Track habit")
                    .into_iter()
                    .find(|el| (support::driver::centre(el).1 - ly).abs() < 24.0)
                    .expect("habit row track button is mounted");
                let (tx, ty) = support::driver::centre(&track_btn);

                let read_resolved_hint = |harness: &Harness, control: &str| -> ActionId {
                    let tip = harness.handle.window().global::<TooltipState>();
                    assert!(
                        tip.get_pending(),
                        "{preset:?}: hovering {control} must arm a tooltip"
                    );
                    let keys_model = tip.get_keys();
                    let raw: Vec<String> = (0..keys_model.row_count())
                        .filter_map(|i| keys_model.row_data(i))
                        .map(|s| s.to_string())
                        .collect();
                    assert!(
                        !raw.is_empty(),
                        "{preset:?}: {control} tooltip must advertise a projected shortcut"
                    );
                    let seq: Vec<_> = raw
                        .iter()
                        .map(|s| {
                            stroke::parse(s).unwrap_or_else(|e| {
                                panic!("{preset:?}: {control} hint token {s:?} must parse: {e:?}")
                            })
                        })
                        .collect();
                    let resolved = keymap.resolve(&today_chain, &seq).unwrap_or_else(|| {
                        panic!("{preset:?}: {control} hint {raw:?} did not resolve in Today chain")
                    });
                    habit_today_effective_action(resolved)
                };

                // (a) Mark-done / log checkbox hover arms tooltip resolving to HabitLog.
                harness.driver.hover_at(lx, ly);
                harness.driver.advance_time(0);
                assert_eq!(
                    read_resolved_hint(&harness, "habit log checkbox"),
                    ActionId::HabitLog,
                    "{preset:?}: log checkbox hint must resolve to HabitLog"
                );

                // Leave before hovering the next control so enter-edges fire cleanly.
                harness.driver.hover_at(1.0, 1.0);
                harness.driver.advance_time(0);

                // (b) Track button hover arms tooltip resolving to HabitTrackToggle.
                harness.driver.hover_at(tx, ty);
                harness.driver.advance_time(0);
                assert_eq!(
                    read_resolved_hint(&harness, "habit track button"),
                    ActionId::HabitTrackToggle,
                    "{preset:?}: track button hint must resolve to HabitTrackToggle"
                );
            },
        );
    }
}
