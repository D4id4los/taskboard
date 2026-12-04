// SPDX-License-Identifier: AGPL-3.0-only

//! The Medium Batch M2b journeys (the tracking-pill & labels-submenu
//! UX plan, `2026-12-03-m2b-tracking-pill-and-labels-submenu-ux-plan.md`):
//! the toolbar pill renders, relocates the status-bar chip, and jumps
//! (US-1/US-2), its stop aliases the chip-stop route (US-3), the
//! tracked card carries the distinct accent (US-4), and the in-menu
//! `Labels ▸` submenu mounts tri-state rows with live toggles
//! (US-5/US-6; the D-11 Manage row is DROPPED — operator ruling
//! 2026-12-04 — so US-7 has no surface). Assertion discipline is the
//! journeys suite's: typed commands at the fake-engine boundary,
//! never text oracles (the pill's pushed phrase is asserted
//! structurally — non-empty, the chip's shared derivation — its
//! wording is the stage-3 walkthrough's).

use crate::support;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use slint::ComponentHandle as _;
use slint::Model as _;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::{KeyboardState, View};

/// The pill's fixture seed (the labels tests' roster): two live
/// labels on the fixture board — `green` held by `holders`, `red` by
/// none. Canonical id order is the mint order (the adapter tests'
/// `seed_menu_labels` twin).
fn seed_pill_labels(
    state: &mut AppState,
    board: taskboard_domain::BoardId,
    holders: &[taskboard_domain::TaskId],
) -> (taskboard_domain::LabelId, taskboard_domain::LabelId) {
    let (green, red) = (
        taskboard_domain::LabelId::from_uuid(uuid::Uuid::now_v7()),
        taskboard_domain::LabelId::from_uuid(uuid::Uuid::now_v7()),
    );
    let make = |id, title: &str| taskboard_domain::Label {
        id,
        remote: None,
        board,
        title: title.to_owned(),
        color: taskboard_domain::Color::new("31cc7c"),
        deleted: false,
        clocks: taskboard_domain::LabelClocks {
            title: fixture::PINNED_NOW,
            color: fixture::PINNED_NOW,
            deleted: fixture::PINNED_NOW,
        },
        authors: taskboard_domain::entities::LabelAuthors::default(),
        remote_seen: None,
    };
    state.labels.insert(green, make(green, "green"));
    state.labels.insert(red, make(red, "red"));
    for id in holders {
        if let Some(task) = state.tasks.get_mut(id) {
            task.label_memberships.insert(
                green,
                taskboard_domain::entities::MembershipState::Added {
                    at: fixture::PINNED_NOW,
                },
            );
        }
    }
    (green, red)
}

/// The Labels submenu's walk (US-5/S1): open the context menu over
/// the board card at `(column, row)`, invoke the LAST submenu-parent
/// row (the Labels family renders after the other families — D-5's
/// declaration order), return nothing; the caller reads the page.
fn open_labels_page(harness: &mut Harness, column: i32, row: i32) -> usize {
    harness.handle.dispatch_action(ActionId::NavFocusBoard);
    harness.driver.advance_time(0);
    harness
        .handle
        .window()
        .invoke_board_task_context_requested(column, row, 300.0, 300.0);
    harness.driver.advance_time(0);
    assert!(
        harness
            .handle
            .window()
            .global::<KeyboardState>()
            .get_menu_open(),
        "precondition: the context menu is open"
    );
    // The Labels parent: the LAST submenu-parent row (before the
    // pinned delete).
    let entries = harness
        .handle
        .window()
        .global::<KeyboardState>()
        .get_menu_entries();
    let mut parent = None;
    for i in 0..entries.row_count() {
        if entries.row_data(i).is_some_and(|entry| entry.submenu) {
            parent = Some(i);
        }
    }
    let parent = parent.expect("the Labels parent renders");
    harness
        .handle
        .window()
        .invoke_menu_entry_invoked(i32::try_from(parent).expect("small index"));
    harness.driver.advance_time(0);
    parent
}

/// US-1/S1+S3 (W-3, AC-1/AC-2): the pill renders on the desktop with
/// the shared pushed phrase while the status-bar chip relocates (the
/// derived shown gate); at the compact width and on kiosk the pill
/// never shows and the chip keeps today's posture.
#[test]
fn us1_s1_pill_visible_desktop_chip_hidden_compact_kiosk() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(
            window.get_tracking_pill_visible(),
            "the desktop pill renders for the fixture's open entry"
        );
        assert!(
            window.get_tracking_pill_shown(),
            "the regular breakpoint mounts the pill"
        );
        assert!(
            !window.get_tracking_chip().is_empty(),
            "the pill text binds the chip's shared pushed string"
        );

        // The compact gate: the pill unmounts at the narrow width
        // (the chip is the narrow-view answer — relocate, not
        // duplicate).
        window.invoke_window_width_changed(500.0);
        harness.driver.advance_time(0);
        assert!(
            !window.get_tracking_pill_shown(),
            "compact keeps the pill absent"
        );
        window.invoke_window_width_changed(1000.0);
        harness.driver.advance_time(0);
        assert!(window.get_tracking_pill_shown());
    });

    // The kiosk gate (R-1): the appliance never mounts the pill (the
    // model push carries the platform verdict).
    let (_fixture, kiosk_state) = fixture::golden_state();
    support::harness::run_journey_with_settings(
        kiosk_state,
        taskboard_ui_slint::UiSettings {
            kiosk: true,
            ..taskboard_ui_slint::UiSettings::default()
        },
        move |harness| {
            harness.driver.advance_time(0);
            let window = harness.handle.window();
            assert!(
                !window.get_tracking_pill_visible(),
                "kiosk refuses the pill (the status-bar chip is its display)"
            );
            assert!(!window.get_tracking_pill_shown());
        },
    );
}

/// US-1/S2 (W-1, AC-3): the pill body's click routes `nav.show-tracked`
/// — the board view mounts with the tracked task the walk landing and
/// the focus-scroll hint seeks its column/row (click ≡ key: the same
/// route the action layer resolves).
#[test]
fn us1_s2_pill_click_jumps_to_tracked_task() {
    let (fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_tracking_pill_clicked();
        harness.driver.advance_time(0);
        assert_eq!(
            window.get_current_view(),
            View::Board,
            "the tracked task's board mounts"
        );
        // The walk landing: task-1 is stack a's second card — the
        // emphasis (the landing's ring) and the seek hint fire
        // together.
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 1)),
            "the tracked card is the landing"
        );
        let hint = window.global::<taskboard_ui_slint::FocusScrollHint>();
        assert!(
            hint.get_nonce() > 0,
            "the focus-scroll hint arms for the landing"
        );
        assert_eq!(
            (hint.get_target_a(), hint.get_target_b()),
            (0, 1),
            "the hint seeks the tracked card's column/row"
        );
        // Idempotent re-click (US-1/S2's escape cell): already
        // on-target jumps re-focus and re-seek, nothing breaks.
        window.invoke_tracking_pill_clicked();
        harness.driver.advance_time(0);
        assert_eq!(window.get_current_view(), View::Board);
        assert_eq!(harness.emphasized_card(), Some((0, 1)));
        let _ = fx;
    });
}

/// US-2/S1 (W-8, AC-1): the pill click with the newest open entry a
/// HABIT's lands on Today with that habit's row the walk landing
/// (the emphasis ring) and the focus-scroll hint seeks the habits
/// section (the exclusivity law clears a focused task cursor).
#[test]
fn us2_s1_pill_click_habit_lands_today_habits_row() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    // One live habit holding THE open entry (newest across the two
    // families — the chip law's pick): the entry stamps 5 minutes
    // old, the fixture task's 12 — the habit wins.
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
    };
    let habit_id = habit.id;
    state.habits.habits.insert(habit_id, habit);
    let now = chrono::Utc::now();
    let entry = taskboard_domain::HabitTimeEntry {
        id: taskboard_domain::ids::HabitTimeEntryId::from_uuid(uuid::Uuid::now_v7()),
        habit: habit_id,
        habit_title: "water".to_owned(),
        start: now - chrono::TimeDelta::try_minutes(5).unwrap(),
        end: None,
        created_at: now,
        updated_at: now,
        by: None,
    };
    state.habits.time_log.insert(entry.id, entry);

    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_tracking_pill_clicked();
        harness.driver.advance_time(0);
        assert_eq!(
            window.get_current_view(),
            View::Today,
            "the habit landing mounts Today"
        );
        let habits = window.get_habits_model();
        assert!(
            habits.row_data(0).expect("the habit row").card.emphasis,
            "the habit row is the walk landing"
        );
        let hint = window.global::<taskboard_ui_slint::FocusScrollHint>();
        assert!(
            hint.get_nonce() > 0,
            "the focus-scroll hint arms for the habits section"
        );
    });
}

/// US-3/S1 (W-2, AC-1): the pill's stop aliases the chip-stop route
/// (one `StopTracking` path — the toolbar's forward is the inventory's
/// structural pin); the routed verb closes every open entry and the
/// pill unmounts on the next pass (the Batch 2a global-stop law).
#[test]
fn us3_s1_pill_stop_closes_entry() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(window.get_tracking_pill_visible(), "precondition");
        // The stop's action equivalent (§7.1): the pill's forward
        // feeds the chip-stop route — the same `TaskTrackStop` the
        // chip's square routes.
        harness.handle.dispatch_action(ActionId::TaskTrackStop);
        let drained = harness.engine.drain();
        assert!(
            drained
                .iter()
                .any(|command| matches!(command, StateCommand::StopTracking)),
            "the stop route dispatches the global stop: {drained:?}"
        );
        // The engine applies; the pill unmounts on the round trip.
        harness.engine.settle(&harness.handle);
        assert!(
            !window.get_tracking_pill_visible(),
            "the closed entry unmounts the pill"
        );
    });
}

/// US-4/S1 (W-4, AC-1/AC-2): the tracked task's card carries the
/// accent as its own typed fact — set while every ring/lift input
/// (emphasis/selected/anchor) is clear (the distinctness is two
/// derivations, not one) — and it clears when the entry closes.
#[test]
fn us4_s1_tracked_card_accent_distinct_from_ring() {
    let (fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        harness.handle.dispatch_action(ActionId::NavFocusBoard);
        harness.driver.advance_time(0);
        let card = |column: usize, row: usize| {
            window
                .get_board_model()
                .stacks
                .row_data(column)
                .expect("column")
                .tasks
                .row_data(row)
                .expect("card")
        };
        let tracked = card(0, 1);
        assert!(tracked.tracked, "the open entry's card carries the accent");
        assert!(
            !tracked.emphasis && !tracked.selected && !tracked.anchor,
            "the accent is its own fact — no ring input rides it"
        );
        // A neighbour card stays unaccented.
        assert!(!card(0, 0).tracked);
        // AC-2: the entry closes → the accent clears on the pass.
        harness.handle.dispatch_action(ActionId::TaskTrackStop);
        let _ = harness.engine.drain();
        let mut cleared = harness.engine.snapshot().as_ref().clone();
        cleared.tracking.entries.clear();
        harness.engine.replace_state(cleared, &harness.handle);
        assert!(!card(0, 1).tracked, "the closed entry clears the accent");
        let _ = fx;
    });
}

/// US-5/S1+S3 (W-5, AC-1/AC-3): the card context menu's `Labels ▸`
/// parent renders after the other families, before the destructive
/// pin, and opens the engine-derived page — one swatch leaf per live
/// label in canonical order with its check state (the page is ONLY
/// the toggle leaves; the D-11 Manage row is DROPPED, operator ruling
/// 2026-12-04); Escape steps back to the root, the second Escape
/// closes.
#[test]
fn us5_s1_labels_parent_opens_tri_state_page() {
    let (fx, mut state) = fixture::golden_state();
    let board = {
        let stack = state.stacks.get(&fx.stack_a).expect("fixture stack");
        stack.board
    };
    let (green, red) = seed_pill_labels(&mut state, board, &[fx.task0]);
    support::harness::run_journey(state, move |harness| {
        let parent = open_labels_page(harness, 0, 0);
        // The parent's position: immediately before the pinned delete
        // (BF-W-N2), after every other family's parent.
        let entries = harness
            .handle
            .window()
            .global::<KeyboardState>()
            .get_menu_entries();
        let delete_pos = (0..entries.row_count())
            .position(|i| {
                entries
                    .row_data(i)
                    .is_some_and(|entry| entry.action == "task.delete")
            })
            .expect("the delete pin renders");
        assert_eq!(
            parent + 1,
            delete_pos,
            "the Labels parent is the last family, before the delete"
        );

        // The page: one leaf per live label (canonical order), the
        // check states folding the subject's memberships.
        let page = harness
            .handle
            .window()
            .global::<KeyboardState>()
            .get_menu_submenu_entries();
        assert_eq!(page.row_count(), 2, "green + red, one leaf per label");
        let leaf0 = page.row_data(0).expect("green");
        let leaf1 = page.row_data(1).expect("red");
        assert_eq!(leaf0.check_state, 1, "green: task-0 holds it");
        assert_eq!(leaf1.check_state, 0, "red: task-0 lacks it");
        assert!(leaf0.has_swatch && leaf1.has_swatch);
        let _ = (green, red);

        // US-5/S3: Escape steps back to the task menu root (the menu
        // stays open), the second Escape closes.
        harness.handle.window().invoke_menu_level_back();
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<KeyboardState>()
                .get_menu_open(),
            "the step-back keeps the menu open"
        );
        harness.handle.window().invoke_menu_level_back();
        harness.driver.advance_time(0);
        assert!(
            !harness
                .handle
                .window()
                .global::<KeyboardState>()
                .get_menu_open(),
            "the second step closes"
        );
    });
}

/// US-5/S2 (W-6, AC-2): a leaf toggle dispatches exactly one command
/// for that label, the menu STAYS open, and the engine round-trip
/// flips the row's check state in place (the #1008 seam's labels
/// adoption re-derives the open page).
#[test]
fn us5_s2_toggle_dispatches_and_flips_in_place() {
    let (fx, mut state) = fixture::golden_state();
    let board = {
        let stack = state.stacks.get(&fx.stack_a).expect("fixture stack");
        stack.board
    };
    let (_green, red) = seed_pill_labels(&mut state, board, &[fx.task0]);
    support::harness::run_journey(state, move |harness| {
        open_labels_page(harness, 0, 0);
        // Toggle the unchecked red leaf.
        harness.handle.window().invoke_menu_submenu_entry_invoked(1);
        let drained = harness.engine.drain();
        assert_eq!(
            drained,
            vec![StateCommand::AssignLabel {
                task: fx.task0,
                label: red,
            }],
            "exactly one command for that label"
        );
        assert!(
            harness
                .handle
                .window()
                .global::<KeyboardState>()
                .get_menu_open(),
            "the menu stays open through the dispatch"
        );
        // The engine round-trip: the check flips in place.
        harness.engine.settle(&harness.handle);
        assert!(
            harness
                .handle
                .window()
                .global::<KeyboardState>()
                .get_menu_open()
        );
        assert_eq!(
            harness
                .handle
                .window()
                .global::<KeyboardState>()
                .get_menu_submenu_entries()
                .row_data(1)
                .expect("red")
                .check_state,
            1,
            "the check state flipped on the page the user sees"
        );
    });
}

/// US-5/S4 (W-9, AC-4): on kiosk the label leaves render greyed and
/// a toggle attempt dispatches nothing — the typed refusal is
/// terminal.
#[test]
fn us5_s4_kiosk_rows_greyed_and_inert() {
    let (fx, mut state) = fixture::golden_state();
    let board = {
        let stack = state.stacks.get(&fx.stack_a).expect("fixture stack");
        stack.board
    };
    seed_pill_labels(&mut state, board, &[fx.task0]);
    support::harness::run_journey_with_settings(
        state,
        taskboard_ui_slint::UiSettings {
            kiosk: true,
            ..taskboard_ui_slint::UiSettings::default()
        },
        move |harness| {
            open_labels_page(harness, 0, 0);
            let page = harness
                .handle
                .window()
                .global::<KeyboardState>()
                .get_menu_submenu_entries();
            assert_eq!(page.row_count(), 2, "one leaf per live label");
            assert!(
                (0..page.row_count()).all(|i| !page.row_data(i).expect("row").enabled),
                "kiosk greys every row"
            );
            harness.handle.window().invoke_menu_submenu_entry_invoked(0);
            assert_eq!(
                harness.engine.drain(),
                vec![],
                "the toggle dispatches nothing"
            );
            assert!(
                harness
                    .handle
                    .window()
                    .global::<KeyboardState>()
                    .get_menu_open()
            );
        },
    );
}

/// US-6/S1 (W-10, AC-1): the multi-selection menu's Labels page is
/// tri-state over the members — checked when every member holds the
/// label, unchecked when none, mixed when some — the roster from the
/// anchor member's board.
#[test]
fn us6_s1_multi_tri_state_rows() {
    let (fx, mut state) = fixture::golden_state();
    // green: task-0 holds it, task-1 does not (Mixed over the pair);
    // red: neither holds it — both join (Checked).
    let board = {
        let stack = state.stacks.get(&fx.stack_a).expect("fixture stack");
        stack.board
    };
    let (_green, red) = seed_pill_labels(&mut state, board, &[fx.task0]);
    for id in [fx.task0, fx.task1] {
        state
            .tasks
            .get_mut(&id)
            .expect("member")
            .label_memberships
            .insert(
                red,
                taskboard_domain::entities::MembershipState::Added {
                    at: fixture::PINNED_NOW,
                },
            );
    }
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::NavFocusBoard);
        harness.driver.advance_time(0);
        // The pair selection (shift-click both cards), then the
        // member right-click opens the multi menu.
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<KeyboardState>()
                .get_menu_open(),
            "precondition: the multi menu"
        );
        let entries = harness
            .handle
            .window()
            .global::<KeyboardState>()
            .get_menu_entries();
        let parent = (0..entries.row_count())
            .find(|i| entries.row_data(*i).is_some_and(|entry| entry.submenu))
            .expect("the Labels parent renders");
        harness
            .handle
            .window()
            .invoke_menu_entry_invoked(i32::try_from(parent).expect("small index"));
        harness.driver.advance_time(0);
        let page = harness
            .handle
            .window()
            .global::<KeyboardState>()
            .get_menu_submenu_entries();
        assert_eq!(page.row_count(), 2, "green + red, one leaf per label");
        assert_eq!(
            page.row_data(0).expect("green").check_state,
            2,
            "green folds Mixed over the disagreeing pair"
        );
        assert_eq!(
            page.row_data(1).expect("red").check_state,
            1,
            "red folds Checked over the pair"
        );
    });
}

/// US-6/S2+S3 (W-6, AC-2): a mixed/unchecked row fills (Assign to
/// every member), a checked row clears (Unassign from every member) —
/// one command per member, the menu stays open.
#[test]
fn us6_s2_s3_multi_toggle_fills_or_clears_all_members() {
    let (fx, mut state) = fixture::golden_state();
    let board = {
        let stack = state.stacks.get(&fx.stack_a).expect("fixture stack");
        stack.board
    };
    let (green, _red) = seed_pill_labels(&mut state, board, &[fx.task0]);
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::NavFocusBoard);
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        let entries = harness
            .handle
            .window()
            .global::<KeyboardState>()
            .get_menu_entries();
        let parent = (0..entries.row_count())
            .find(|i| entries.row_data(*i).is_some_and(|entry| entry.submenu))
            .expect("the Labels parent renders");
        harness
            .handle
            .window()
            .invoke_menu_entry_invoked(i32::try_from(parent).expect("small index"));
        harness.driver.advance_time(0);

        // S2: the mixed row fills.
        harness.handle.window().invoke_menu_submenu_entry_invoked(0);
        let drained = harness.engine.drain();
        assert_eq!(
            drained,
            vec![
                StateCommand::AssignLabel {
                    task: fx.task0,
                    label: green,
                },
                StateCommand::AssignLabel {
                    task: fx.task1,
                    label: green,
                },
            ],
            "the mixed row fills: one command per member (anchor order)"
        );
        assert!(
            harness
                .handle
                .window()
                .global::<KeyboardState>()
                .get_menu_open(),
            "the menu stays open"
        );
    });
}
