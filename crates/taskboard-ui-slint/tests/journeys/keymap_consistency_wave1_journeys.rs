// SPDX-License-Identifier: AGPL-3.0-only

//! The keymap-consistency wave-1 journeys (the UX journey plan's
//! step-ID-nominated evidence file): each test rides a re-keyed or
//! added keymap row through the real mount and asserts the typed
//! dispatch outcome — the chord moved, the verb stayed. The
//! resolved-binding contracts (stroke → action per preset chain) are
//! the keymap contract suite's layer; this file is the window-level
//! ride-along the wiring rows name.

use crate::habit_surface_journeys::state_habit;
use crate::habit_tracking_journeys::state_open_entry;
use crate::journeys_support::seed_daily_recur;
use crate::small_gated_journeys::{mount_task_detail, past_due};
use crate::support;
use crate::walk_planner_support as planner_support;

use slint::{ComponentHandle as _, Model as _};
use support::driver::JourneyDriver as _;
use support::fixture;
use support::focus_journey::JourneyHarness;
use support::harness::Harness;

use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::Preset;
use taskboard_ui_slint::keymap::stroke::{self, Stroke};

fn parse(spelling: &str) -> Stroke {
    stroke::parse(spelling).unwrap_or_else(|e| panic!("{spelling} parses: {e}"))
}

/// Presses a stroke sequence one press at a time (the resolver
/// composes multi-stroke sequences across successive deliveries).
fn press_seq(harness: &mut JourneyHarness, spellings: &[&str]) {
    for spelling in spellings {
        harness.stroke(parse(spelling));
    }
}

/// Mounts a frozen-clock Today journey with one live habit focused via
/// `NavLastItem`, then runs `verify`.
fn today_habit_journey(verify: impl FnOnce(&mut Harness) + Send + 'static) {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_no_escape_with_settings(state, settings, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        verify(harness);
    });
}

/// Runs one `TaskDetail` leg over a recurring task (optionally
/// pre-paused), delivers `chord`, and invokes `verify`.
fn series_detail_leg(
    paused: bool,
    chord: &'static str,
    verify: impl FnOnce(&mut Harness) + Send + 'static,
) {
    let (fx, mut state) = fixture::golden_state();
    seed_daily_recur(&mut state, fx.task0);
    if paused {
        let rule = state
            .tasks
            .get_mut(&fx.task0)
            .and_then(|t| t.recur.as_mut())
            .expect("seeded head rule");
        rule.paused_until =
            Some(chrono::NaiveDate::from_ymd_opt(2026, 10, 25).expect("fixture date"));
    }
    support::harness::run_journey(state, move |harness| {
        mount_task_detail(harness);
        harness.stroke(parse(chord));
        harness.driver.advance_time(0);
        verify(harness);
    });
}

/// Mounts an emacs-preset board journey over `golden_state` (after an
/// optional caller-supplied mutation), then runs `body`.
fn emacs_board_journey<T: Send + 'static>(
    prepare: impl FnOnce(&fixture::Fixture, &mut AppState) -> T,
    body: impl FnOnce(&mut JourneyHarness, T) + Send + 'static,
) {
    let (fx, mut state) = fixture::golden_state();
    let extra = prepare(&fx, &mut state);
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: true,
        },
        move |_driver| {
            let mut harness = JourneyHarness::mount(state, Preset::Emacs);
            body(&mut harness, extra);
        },
    );
}

/// US-35/S1 (W-5, #1629 — the plan's nominated
/// `us35_s1_series_pause_resume_new_spellings`): a recurring task's
/// detail resolves the pair in two legs: `Ctrl+Shift+y` arms the pause
/// editor over an active series, and `Ctrl+Shift+w` routes the resume
/// (`PauseSeries { until: None }`) over a paused one — pause/resume
/// uniform with the habit trio, the opposite-verb cross-map gone.
#[test]
fn us35_s1_series_pause_resume_new_spellings() {
    series_detail_leg(false, "Ctrl+Shift+y", |harness| {
        assert!(
            harness.handle.window().get_task_model().recur_pause_open,
            "the pause chord opens the pause editor"
        );
    });
    series_detail_leg(true, "Ctrl+Shift+w", |harness| {
        let commands = harness.engine.drain();
        assert_eq!(
            commands.len(),
            1,
            "the resume chord emits one command, got {commands:?}"
        );
        assert!(
            matches!(commands[0], StateCommand::PauseSeries { until: None, .. }),
            "expected PauseSeries {{ until: None }}, got {:?}",
            commands[0]
        );
    });
}

/// US-35/S2 (W-5's companion step): the habit side of the trio does
/// not move — `Ctrl+Shift+y` over a focused habit row at Today still
/// arms the habit pause editor (pause = y in both row kinds).
#[test]
fn us35_s2_habit_pause_chord_unchanged_at_today() {
    today_habit_journey(|harness| {
        harness.stroke(parse("Ctrl+Shift+y"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_pause_open(),
            "the habit pause chord arms the habit pause editor"
        );
    });
}

// -- US-33: tracking is one toggle (#1625/#1626, W-1..W-3) -------------

/// US-33/S1 (W-1 — the plan's nominated
/// `us33_s1_habit_toggle_chord_routes_the_subject_toggle`): the task
/// toggle's chord over a focused HABIT row flips the habit's tracking
/// — the subject-aware dispatch routes `HabitTrackToggle` (the
/// retired `Ctrl+F10` row's verb survives through the shared chord).
/// Two legs over the deterministic fixtures (the chord's dispatch
/// reads the open-entry fact about the exact target): idle →
/// `StartHabitTracking`, running → `StopHabitTracking`.
#[test]
fn us33_s1_habit_toggle_chord_routes_the_subject_toggle() {
    today_habit_journey(|harness| {
        harness.stroke(parse("Ctrl+F9"));
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(
            matches!(
                drained.as_slice(),
                [StateCommand::StartHabitTracking { .. }]
            ),
            "the toggle chord starts the focused habit's tracker, got {drained:?}"
        );
    });

    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    state_open_entry(&mut state, habit);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_no_escape_with_settings(state, settings, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.stroke(parse("Ctrl+F9"));
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        let [StateCommand::StopHabitTracking { habit: stopped }] = &drained[..] else {
            panic!("the same chord stops the running habit tracker, got {drained:?}");
        };
        assert_eq!(stopped, &habit, "the stop targeted the walk focus");
    });
}

/// US-33/S2 (W-2 — the plan's nominated
/// `us33_s2_task_toggle_chord_routes_both_halves`): the toggle chord
/// over a focused task card still routes both halves (start-if-idle,
/// stop-if-running) — the retirement removes the dedicated twins, the
/// toggle keeps their verbs.
#[test]
fn us33_s2_task_toggle_chord_routes_both_halves() {
    let (_fx, state) = fixture::golden_state();
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: true,
        },
        move |_driver| {
            let mut harness = JourneyHarness::mount(state, Preset::Standard);
            harness.press_preset(Preset::Standard, ActionId::NavFocusDown);
            harness.advance();
            harness.stroke(parse("Ctrl+F9"));
            harness.advance();
            let drained = harness.engine.drain();
            let [StateCommand::StartTracking { task, .. }] = &drained[..] else {
                panic!("the toggle chord starts over the walked card, got {drained:?}");
            };
            let walked = harness
                .engine
                .snapshot()
                .tasks
                .get(task)
                .expect("tracked")
                .title
                .clone();
            assert_eq!(walked, "task-0", "the toggle targeted the walk focus");
            harness.engine.settle(&harness.handle);
            harness.stroke(parse("Ctrl+F9"));
            harness.advance();
            let drained = harness.engine.drain();
            assert!(
                matches!(drained.as_slice(), [StateCommand::StopTracking]),
                "the same chord stops the running tracker, got {drained:?}"
            );
        },
    );
}

/// US-33/S3 (W-3 — the plan's nominated
/// `us33_s3_vi_O_returns_to_stack_create`): with the vi preset's
/// `TaskTrackStop` card rows retired, bare `O` at the board chain
/// falls through to `ViNormal` and arms the stack-create flow (the
/// #1625 misfire is gone) — and drains no tracking command.
#[test]
// The uppercase O is the UX journey plan's nominated step token
// (us33_s3_vi_O_returns_to_stack_create, W-3) — the stroke itself is
// the bare-shift `O`; the non-snake-case allowance is the token's.
#[allow(non_snake_case)]
fn us33_s3_vi_O_returns_to_stack_create() {
    let (_fx, state) = fixture::golden_state();
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: true,
        },
        move |_driver| {
            let mut harness = JourneyHarness::mount(state, Preset::Vi);
            harness.stroke(parse("O"));
            harness.advance();
            assert!(
                harness.handle.window().get_board_model().stack_create_open,
                "O arms the stack-create flow at the board"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "O dispatches no tracking (or any) command"
            );
        },
    );
}

// -- US-34: history is one verb (#1638, W-4) ---------------------------

/// US-34/S1: the unified chord over a focused habit row at Today
/// mounts the heatmap + statistics dialog (the `HabitHistory` route —
/// subject resolution through the walk cursor); nothing dispatches.
#[test]
fn us34_s1_habit_history_chord_mounts_the_heatmap() {
    today_habit_journey(|harness| {
        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habit_history_open(),
            "the history chord mounts the heatmap dialog"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the history opener is a view intent — zero commands"
        );
    });
}

/// US-34/S2 (W-4 — the plan's nominated
/// `us34_s2_history_chord_opens_the_entries_overlay`): the new
/// `TaskDetail` row carries the history chord to the task subject —
/// `Ctrl+Shift+i` opens the time-entries overlay (the verb's task
/// projection).
#[test]
fn us34_s2_history_chord_opens_the_entries_overlay() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        mount_task_detail(harness);
        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().track_entries_open,
            "the history chord opens the entries overlay at the detail"
        );
    });
}

/// US-34/S3: the emacs preset's detail resolves the same chord, and
/// the preserved alternate (`C-c e`) keeps working beside it.
#[test]
fn us34_s3_emacs_history_chord_and_alternate() {
    let (_fx, state) = fixture::golden_state();
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: true,
        },
        move |_driver| {
            let mut harness = JourneyHarness::mount(state, Preset::Emacs);
            harness.press_preset(Preset::Emacs, ActionId::NavFocusDown);
            harness.advance();
            harness.press_preset(Preset::Emacs, ActionId::TaskEdit);
            harness.advance();
            assert_eq!(
                harness.handle.window().get_current_view(),
                taskboard_ui_slint::View::TaskDetail,
                "the detail is open"
            );
            harness.stroke(parse("Ctrl+Shift+i"));
            harness.advance();
            assert!(
                harness.handle.window().get_task_model().track_entries_open,
                "the unified chord opens the overlay in emacs too"
            );
            harness.stroke(parse("Escape"));
            harness.advance();
            assert!(
                !harness.handle.window().get_task_model().track_entries_open,
                "Escape dismisses the overlay (the ladder row)"
            );
            press_seq(&mut harness, &["Ctrl+c", "e"]);
            harness.advance();
            assert!(
                harness.handle.window().get_task_model().track_entries_open,
                "the kept C-c e alternate still opens the overlay"
            );
        },
    );
}

// -- US-37: delete everywhere it is offered (#1631/#1632) --------------

/// US-37/S1 (W-7 — the plan's nominated
/// `us37_s1_detail_delete_rows_resolve`): the task detail gains each
/// preset's own delete spelling — standard `Delete`, emacs `Ctrl+d`
/// (the preset's Board/Today delete spelling), vi `D` (vim
/// delete-to-end; the recorded bare-`d` shadow keeps `d d` a
/// due-editor misfire at the detail) — and each routes the exact
/// `DeleteTask` over the viewed subject.
#[test]
fn us37_s1_detail_delete_rows_resolve() {
    let legs = [
        (Preset::Standard, "Delete"),
        (Preset::Emacs, "Ctrl+d"),
        (Preset::Vi, "D"),
    ];
    for (preset, chord) in legs {
        let (_fx, state) = fixture::golden_state();
        support::driver::run(
            support::driver::DriverOptions {
                headless_renderer: true,
            },
            move |_driver| {
                let mut harness = JourneyHarness::mount(state, preset);
                harness.press_preset(preset, ActionId::NavFocusDown);
                harness.advance();
                harness.press_preset(preset, ActionId::TaskEdit);
                harness.advance();
                assert_eq!(
                    harness.handle.window().get_current_view(),
                    taskboard_ui_slint::View::TaskDetail,
                    "{preset:?}: the detail is open"
                );
                harness.stroke(parse(chord));
                harness.advance();
                let drained = harness.engine.drain();
                assert!(
                    matches!(drained.as_slice(), [StateCommand::DeleteTask { .. }]),
                    "{preset:?}: the {chord} delete chord routes DeleteTask, got {drained:?}"
                );
            },
        );
    }
}

/// US-37/S2 (W-8 — the plan's nominated
/// `us37_s2_today_delete_is_subject_aware`): the Today delete chord
/// arms the staged habit remove over a habit walk landing (the
/// subject-aware dispatch — no `DeleteTask` ever drains), the armed
/// confirm enables inside the same subject's menu, and the confirm
/// routes the tombstone. The task-path leg proves the byte-identical
/// task subject: a task landing under the same chord routes
/// `DeleteTask` exactly as before the wave.
#[test]
fn us37_s2_today_delete_is_subject_aware() {
    let (_fx, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.stroke(parse("Delete"));
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "the habit-subject delete stages the remove — nothing reaches the boundary"
        );
        // The armed confirm enables inside the same subject's menu
        // (the keyboard arm shares the menu arm's staging flag), and
        // the confirm routes the tombstone over the walk-armed
        // subject.
        harness
            .handle
            .window()
            .invoke_habits_context_requested(0, 120.0, 120.0);
        harness.driver.advance_time(0);
        let entries = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::KeyboardState>()
            .get_menu_entries();
        let find = |action: &str| {
            (0..entries.row_count())
                .map(|i| entries.row_data(i).expect("row"))
                .find(|r| r.action == action)
                .unwrap_or_else(|| panic!("{action} renders"))
        };
        assert!(
            find("habit.remove-confirm").enabled,
            "the keyboard arm enables the staged confirm"
        );
        harness.handle.dispatch_action(ActionId::HabitRemoveConfirm);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(
            matches!(drained.as_slice(), [StateCommand::DeleteHabit { .. }]),
            "the confirm routes the tombstone, got {drained:?}"
        );
    });
}

/// US-37/S2's task-path leg: over a task walk landing the Today
/// delete chord keeps its pre-wave reading — the exact `DeleteTask`
/// over the focused task (byte-identical task path).
#[test]
fn us37_s2_task_delete_stays_byte_identical_at_today() {
    let (fx, mut state) = fixture::golden_state();
    // A due-today task mounts a Today row the walk can land on (the
    // detail-focus fixture's seeding).
    state
        .tasks
        .get_mut(&fx.task0)
        .expect("fixture task")
        .duedate = Some(fixture::PINNED_NOW);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ViewToday);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.stroke(parse("Delete"));
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        let [StateCommand::DeleteTask { id, .. }] = &drained[..] else {
            panic!("the task-subject delete routes DeleteTask unchanged, got {drained:?}");
        };
        assert_eq!(id, &fx.task0, "the delete targeted the walk focus");
    });
}

// -- US-38: the habit editor's keyboard openers (#1632, W-9) -----------

/// US-38/S1 (W-9 — the plan's nominated
/// `us38_s1_schedule_opener_chord_resolves`): `Ctrl+Alt+d` over a
/// focused habit row mounts the habit editor variant (the opener is
/// a view intent — zero commands; the schedule row is the editor's
/// kind-gated row).
#[test]
fn us38_s1_schedule_opener_chord_resolves() {
    today_habit_journey(|harness| {
        harness.stroke(parse("Ctrl+Alt+d"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::TaskDetail,
            "the opener mounts the habit editor variant"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the opener is a view intent — zero commands"
        );
    });
}

/// US-38/S2: `Ctrl+Alt+e` over a focused habit row mounts the habit
/// editor variant identically (the reminder section's opener).
#[test]
fn us38_s2_reminder_opener_chord_resolves() {
    today_habit_journey(|harness| {
        harness.stroke(parse("Ctrl+Alt+e"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::TaskDetail,
            "the opener mounts the habit editor variant"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the opener is a view intent — zero commands"
        );
    });
}

// -- US-39: the inbox view jump (#1636, W-10) ---------------------------

/// Mounts the two-board fixture with board two titled "Inbox" (the
/// jump's exact-title target) under `preset`, then runs `body`.
fn inbox_jump_journey(preset: Preset, body: impl FnOnce(&mut JourneyHarness) + Send + 'static) {
    let (fixture, mut state) = fixture::two_board_state();
    if let Some(board) = state.boards.get_mut(&fixture.board_two) {
        "Inbox".clone_into(&mut board.title);
    }
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: true,
        },
        move |_driver| {
            let mut harness = JourneyHarness::mount(state, preset);
            harness.driver.set_window_size(1000, 900);
            body(&mut harness);
        },
    );
}

/// US-39/S1 (W-10 — the plan's nominated
/// `us39_s1_inbox_chord_opens_inbox`): the new Global chord
/// `Ctrl+Shift+v` jumps to the inbox (the existing `OpenInbox` route
/// mounts the inbox board's first stack) — standard and vi legs (the
/// chordless verb was the defect).
#[test]
fn us39_s1_inbox_chord_opens_inbox() {
    for preset in [Preset::Standard, Preset::Vi] {
        inbox_jump_journey(preset, move |harness| {
            harness.stroke(parse("Ctrl+Shift+v"));
            harness.advance();
            assert_eq!(
                harness.handle.window().get_current_view(),
                taskboard_ui_slint::View::StackDetail,
                "{preset:?}: the inbox chord mounts the inbox stack"
            );
        });
    }
}

/// US-39/S2: the emacs preset's `C-c v` — the bare second stroke
/// beside review's `C-c Ctrl+v` (the `Ctrl+Shift+v` spelling folds
/// onto emacs' `Ctrl+v` scroll and would be dead on arrival).
#[test]
fn us39_s2_emacs_inbox_chord_opens_inbox() {
    inbox_jump_journey(Preset::Emacs, |harness| {
        press_seq(harness, &["Ctrl+c", "v"]);
        harness.advance();
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::StackDetail,
            "the C-c v chord mounts the inbox stack"
        );
    });
}

// -- US-43: the emacs mechanical repairs (#1628/#1633/#1634, W-12) ----

/// US-43/S1 (#1628): with an overdue reminder banner armed on the
/// emacs Board view, `C-c Ctrl+b` now routes `ReminderMute` (muting
/// the armed task's reminders) instead of opening board-create — the
/// old Board row was sequence-identical to `ReminderMute`'s Global
/// row and shadowed it on the main surface.
#[test]
fn us43_s1_mute_chord_reachable_from_board() {
    emacs_board_journey(
        |fx, state| {
            state
                .tasks
                .get_mut(&fx.task1)
                .expect("fixture task")
                .duedate = Some(past_due());
            fx.task1
        },
        |harness, task1| {
            harness.handle.window().invoke_banner_row_activated(0);
            harness.advance();
            press_seq(harness, &["Ctrl+c", "Ctrl+b"]);
            harness.advance();
            assert!(
                !harness.handle.window().get_board_create_open(),
                "the freed chord no longer opens the board-create flow"
            );
            harness.assert_commands(&[StateCommand::SetTaskRemindersMuted {
                task: task1,
                muted: true,
            }]);
        },
    );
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
    emacs_board_journey(
        |_, _| (),
        |harness, ()| {
            press_seq(harness, &["Ctrl+c", "N"]);
            harness.advance();
            assert!(
                harness.handle.window().get_board_create_open(),
                "C-c N arms the board-create flow"
            );
        },
    );
}

/// US-43/S3 (#1633): the emacs board chain reopens a completed
/// focused task with the plain `Ctrl+Space` — the same spelling the
/// preset already binds at Today and `TaskDetail` (the lone divergent
/// `C-c Ctrl+Space` spelling is gone).
#[test]
fn us43_s3_reopen_chord_unified_at_board() {
    emacs_board_journey(
        |_, _| (),
        |harness, ()| {
            harness.press_preset(Preset::Emacs, ActionId::NavFocusDown);
            harness.advance();
            harness.press_preset(Preset::Emacs, ActionId::TaskComplete);
            harness.advance();
            harness.engine.settle(&harness.handle);
            harness.stroke(parse("Ctrl+Space"));
            harness.advance();
            let drained = harness.engine.drain();
            assert!(
                matches!(
                    drained.as_slice(),
                    [StateCommand::SetTaskDone { done: false, .. }]
                ),
                "Ctrl+Space reopens the done subject, got {drained:?}"
            );
        },
    );
}

/// US-43/S4 (#1634): the emacs due editor takes the shifted-twin
/// `C-c Ctrl+D` at the detail — the old `C-c Ctrl+d` was
/// sequence-identical to `BoardDelete`'s Board row (a second-stroke
/// contradiction across sibling chains).
#[test]
fn us43_s4_due_edit_shifted_twin_spelling() {
    emacs_board_journey(
        |_, _| (),
        |harness, ()| {
            harness.press_preset(Preset::Emacs, ActionId::NavFocusDown);
            harness.advance();
            harness.press_preset(Preset::Emacs, ActionId::TaskEdit);
            harness.advance();
            assert_eq!(
                harness.handle.window().get_current_view(),
                taskboard_ui_slint::View::TaskDetail,
                "the detail is open"
            );
            press_seq(harness, &["Ctrl+c", "Ctrl+D"]);
            harness.advance();
            assert!(
                harness.handle.window().get_task_model().date_picker_open,
                "C-c Ctrl+D arms the due editor's picker"
            );
        },
    );
}

/// US-36/S1 (#1627, W-6's `HabitQuotaEdit` / `AppExit` slice): moving
/// `HabitQuotaEdit` off `Ctrl+Shift+q` onto `Ctrl+Alt+q` unshadows Global
/// `AppExit` in the standard Today chain. Over a focused habit row at Today,
/// `Ctrl+Alt+q` opens the quota popover (the moved opener — the popover's
/// Escape/outside dismissal rung is US-4/S3's evidence) and `Ctrl+Shift+q`
/// fires the quit request instead of the popover.
#[test]
fn us36_s1_quit_chord_reachable_from_today() {
    today_habit_journey(|harness| {
        harness.stroke(parse("Ctrl+Alt+q"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_quota_open(),
            "Ctrl+Alt+q opens the habit quota popover over the focused row"
        );
        assert_eq!(
            harness.handle.quit_requests(),
            0,
            "the quota opener does not trigger quit"
        );
        // Raw Escape through the window key doorway (#1744: the HabitQuota
        // mask binds Escape -> MenuDismiss) closes the popover before the
        // quit leg — the same seam us4_s3's pinned rung uses, no bypass.
        harness.stroke(parse("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_quota_open(),
            "raw Escape dismisses the quota popover"
        );

        harness.stroke(parse("Ctrl+Shift+q"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.quit_requests(),
            1,
            "Ctrl+Shift+q reaches Global AppExit from Today"
        );
        assert!(
            !harness.handle.window().get_habits_quota_open(),
            "Ctrl+Shift+q no longer misfires into the quota popover"
        );
        assert_eq!(
            harness.engine.drain(),
            Vec::<StateCommand>::new(),
            "neither view intent nor exit emits a StateCommand"
        );
    });
}

/// Mounts `TaskDetail` over `golden_state` (after an optional fixture
/// mutation), then runs `verify` with the mounted harness and `fx.task0`.
fn standard_detail_journey(
    prepare: impl FnOnce(&fixture::Fixture, &mut AppState),
    verify: impl FnOnce(&mut Harness, taskboard_domain::TaskId) + Send + 'static,
) {
    let (fx, mut state) = fixture::golden_state();
    prepare(&fx, &mut state);
    let task0 = fx.task0;
    support::harness::run_journey(state, move |harness| {
        mount_task_detail(harness);
        verify(harness, task0);
    });
}

/// US-36/S2 (#1627, W-6's `TaskEffortClear` / `AppUndoBranches` slice):
/// moving `TaskEffortClear` off `Ctrl+Shift+e` onto `Ctrl+Shift+x` unshadows
/// Global `AppUndoBranches` in the standard `TaskDetail` chain. Two legs over
/// a task carrying an effort estimate: `Ctrl+Shift+e` mounts the undo-branches
/// picker with zero commands drained (raw Escape on `undo_picker` is tracked
/// out-of-scope in #1709 / OBS-14, so the two legs run independently without
/// faking dismissal), and `Ctrl+Shift+x` clears the estimate
/// (`UpdateTask { effort: Some(None) }`).
#[test]
fn us36_s2_undo_branches_chord_reachable_from_task_detail() {
    let seed_effort = |fx: &fixture::Fixture, state: &mut AppState| {
        state.tasks.get_mut(&fx.task0).expect("fixture task").effort =
            Some(taskboard_domain::Effort::new(1800));
    };

    standard_detail_journey(seed_effort, |harness, _task0| {
        harness.stroke(parse("Ctrl+Shift+e"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_undo_picker_open(),
            "Ctrl+Shift+e reaches Global AppUndoBranches from TaskDetail"
        );
        assert_eq!(
            harness.engine.drain(),
            Vec::<StateCommand>::new(),
            "Ctrl+Shift+e no longer clears the task's effort estimate"
        );
    });

    standard_detail_journey(seed_effort, |harness, task0| {
        harness.stroke(parse("Ctrl+Shift+x"));
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        let [StateCommand::UpdateTask { id, changes }] = &drained[..] else {
            panic!("Ctrl+Shift+x routes UpdateTask to clear effort, got {drained:?}");
        };
        assert_eq!(id, &task0, "the clear targeted the viewed task");
        assert_eq!(
            changes.effort,
            Some(None),
            "Ctrl+Shift+x clears the seeded effort estimate"
        );
    });
}

/// US-36/S3 (#1627, W-6's `SeriesEdit` / `ReviewOpen` slice): moving
/// standard `SeriesEdit` off `Ctrl+Shift+r` onto `Ctrl+Alt+r` unshadows
/// Global `ReviewOpen` in the standard `TaskDetail` chain. At `TaskDetail`,
/// `Ctrl+Shift+r` opens the review walk (and raw Escape backs out cleanly
/// without opening the recurrence editor), and `Ctrl+Alt+r` opens the
/// recurrence editor (dismissal rides the modal host's cancel seam),
/// draining zero commands.
#[test]
fn us36_s3_review_open_chord_reachable_from_task_detail() {
    standard_detail_journey(
        |_, _| (),
        |harness, _task0| {
            harness.stroke(parse("Ctrl+Shift+r"));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_walk_model().open,
                "Ctrl+Shift+r reaches Global ReviewOpen from TaskDetail"
            );
            assert!(
                !harness.handle.window().get_recur_editor_open(),
                "Ctrl+Shift+r no longer misfires into the recurrence editor"
            );
            harness.stroke(parse("Escape"));
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_walk_model().open,
                "Escape backs out of the review walk"
            );

            harness.stroke(parse("Ctrl+Alt+r"));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_recur_editor_open(),
                "Ctrl+Alt+r opens the recurrence editor at TaskDetail"
            );
            assert!(
                !harness.handle.window().get_walk_model().open,
                "Ctrl+Alt+r does not open the review walk"
            );
            assert_eq!(
                harness.engine.drain(),
                Vec::<StateCommand>::new(),
                "neither review walk nor recur editor open emits a StateCommand"
            );
        },
    );
}

/// US-36/S4 (#1630, W-6's `HabitLog` slice): the moved log chord
/// `Ctrl+Alt+l` routes the exact `LogHabit` over the focused habit
/// row in every preset — the mnemonic survives, the chord joins the
/// ratified `Ctrl+Alt` secondary-opener family, and the double-booked
/// `Ctrl+Shift+l` (`LabelManage`'s sibling-view chord) frees at Today.
#[test]
fn us36_s4_habit_log_chord_moves_to_ctrl_alt_l() {
    today_habit_journey(|harness| {
        harness.stroke(parse("Ctrl+Alt+l"));
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(
            matches!(drained.as_slice(), [StateCommand::LogHabit { .. }]),
            "the moved log chord routes over the focused row, got {drained:?}"
        );
    });
}

// -- US-42: the planner's vertical half (#1635, W-11) ------------------

/// Collects the `(boxes, pool)` armed-cursor flags from the plan model.
fn plan_cursor_flags(window: &taskboard_ui_slint::AppWindow) -> (Vec<bool>, Vec<bool>) {
    let model = window.get_plan_model();
    let collect = |rows: &slint::ModelRc<taskboard_ui_slint::PlanRowModel>| {
        rows.iter().map(|row| row.cursor).collect::<Vec<bool>>()
    };
    (collect(&model.boxes), collect(&model.pool))
}

/// Opens `PlanNextDay` under `preset`, switches into the 2-row pool
/// pane with `pane_right`, and verifies that `down` steps row 0 → row 1
/// and `up` genuinely steps back row 1 → row 0.
fn assert_planner_vertical_walk(
    preset: Preset,
    pane_right: &'static str,
    down: &'static str,
    up: &'static str,
) {
    let (fx, mut state) = fixture::golden_state();
    let _box_task = planner_support::place_stack_b_box(&mut state, fx.stack_b);
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: true,
        },
        move |_driver| {
            let mut harness = JourneyHarness::mount(state, preset);
            harness.driver.set_window_size(1200, 900);
            harness.handle.dispatch_action(ActionId::ViewPlanNextDay);
            harness.advance();
            // Switch to the 2-row pool pane so both Down and Up produce
            // distinct cursor positions (proving neither direction is a no-op).
            harness.stroke(parse(pane_right));
            harness.advance();
            harness.stroke(parse(down));
            harness.advance();
            assert_eq!(
                plan_cursor_flags(harness.handle.window()),
                (vec![false], vec![true, false]),
                "{down} arms the pool pane's first row"
            );
            harness.stroke(parse(down));
            harness.advance();
            assert_eq!(
                plan_cursor_flags(harness.handle.window()),
                (vec![false], vec![false, true]),
                "{down} steps to the pool pane's second row"
            );
            harness.stroke(parse(up));
            harness.advance();
            assert_eq!(
                plan_cursor_flags(harness.handle.window()),
                (vec![false], vec![true, false]),
                "{up} steps back to the pool pane's first row"
            );
        },
    );
}

/// US-42/S1 (#1635 — the plan's nominated
/// `us42_s1_planner_verticals_step_the_cursor`): at `PlanNextDay` the
/// standard preset's bare `Up`/`Down` arm and step the K4 cursor over
/// the focused pane's rows — the interpretation table's existing
/// reading, now keymap-reachable (the parity gap closed).
#[test]
fn us42_s1_planner_verticals_step_the_cursor() {
    assert_planner_vertical_walk(Preset::Standard, "Right", "Down", "Up");
}

/// US-42/S2 (#1635): the emacs preset's `C-n`/`C-p` walk the planner
/// cursor identically — the same home-row vertical grammar the
/// preset binds in the other view contexts.
#[test]
fn us42_s2_emacs_home_row_verticals_walk_the_planner() {
    assert_planner_vertical_walk(Preset::Emacs, "Ctrl+f", "Ctrl+n", "Ctrl+p");
}
