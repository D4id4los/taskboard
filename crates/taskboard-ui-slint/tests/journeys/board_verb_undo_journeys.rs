// SPDX-License-Identifier: AGPL-3.0-only

//! The board-verb undo journeys (wave-1, #357/#980 — the accepted UX
//! journey plan's §6 wiring rows W-1…W-6): the four board verbs
//! compose with the pre-existing global undo reflex
//! (`ActionId::AppUndo` → `StateCommand::Undo`) and its toast rows —
//! the rows are generic (`UndoView`-driven); the wave's delta is that
//! the board verbs' heads now classify as undoable, so the
//! composition works. Assertion discipline is the journeys suite's:
//! terminal state in the presented model + the typed commands at the
//! fake-engine boundary + the typed window facts (the strips'
//! `RecoveryFacts` flags — the caption text is never an oracle).

use crate::journeys_support::state_habit;
use crate::support;

use slint::Model as _;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use taskboard_domain::ids::{BoardId, HabitId, LabelId};
use taskboard_domain::{CommandError, RedoConsent, StateCommand};
use taskboard_ui_slint::actions::ActionId;

/// Mounts the two-board fixture on the board view (the ceremonies
/// harness's opener: the delete/archive verbs act on the selected
/// board — routed, never preset-bound).
fn board_journey(
    state: taskboard_domain::AppState,
    body: impl FnOnce(&mut Harness) + Send + 'static,
) {
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::NavFocusBoard);
        harness.driver.advance_time(0);
        body(harness);
    });
}

/// The fixture's selected board (board one — the seed, the canonical
/// order's head).
fn selected_board(harness: &Harness) -> BoardId {
    *harness
        .engine
        .snapshot()
        .boards
        .keys()
        .next()
        .expect("fixture board")
}

/// Commits a rename over the selected board through the real dispatch
/// path (the registry verb opens the seeded editor; the field's
/// committed seam is the Enter twin — click ≡ key at every step).
fn commit_rename(harness: &mut Harness, title: &str) {
    harness.handle.dispatch_action(ActionId::BoardRename);
    harness.driver.advance_time(0);
    harness
        .handle
        .window()
        .invoke_board_rename_field_committed(title.into());
    harness.driver.advance_time(0);
}

/// US-1/S1 (W-3, AC-1): a board-verb commit routes the exact verb and
/// the undo line's head is the board verb — the toast row is the
/// generic `UndoView` affordance (`can_undo` reads true after the
/// settle; the row labels are presentation, never asserted).
#[test]
fn us1_s1_board_verb_commit_offers_undo() {
    let (_fixture, state) = fixture::two_board_state();
    board_journey(state, |harness| {
        let board = selected_board(harness);
        commit_rename(harness, "renamed");
        harness.assert_commands(&[StateCommand::RenameBoard {
            board,
            title: "renamed".into(),
        }]);
        harness.engine.settle(&harness.handle);
        assert!(
            harness.engine.snapshot().undo.can_undo,
            "the board verb's commit arms the undo reflex"
        );
    });
}

/// US-1/S2 (W-3, AC-1): the global undo reflex restores the board
/// row's affected field to its pre-verb value — a mis-click on a board
/// verb costs the same as a task edit.
#[test]
fn us1_s2_board_rename_undo_restores_field() {
    let (_fixture, state) = fixture::two_board_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let before = state.boards[&board].title.clone();
    board_journey(state, move |harness| {
        let board = selected_board(harness);
        commit_rename(harness, "renamed");
        harness.engine.settle(&harness.handle);
        harness.press(ActionId::AppUndo);
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::Undo]);
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.engine.snapshot().boards[&board].title,
            before,
            "the undo restored the board row's title"
        );
    });
}

/// US-1/S3 (W-4): the global redo reflex replays the verb (the same
/// forward command, fresh continuity in the engine; the fake replays
/// the face's `after` half) — undo/redo is symmetric on a board verb.
#[test]
fn us1_s3_board_verb_redo_replays() {
    let (_fixture, state) = fixture::two_board_state();
    board_journey(state, move |harness| {
        let board = selected_board(harness);
        commit_rename(harness, "renamed");
        harness.engine.settle(&harness.handle);
        harness.press(ActionId::AppUndo);
        harness.driver.advance_time(0);
        harness.engine.settle(&harness.handle);
        harness.press(ActionId::AppRedo);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(
            matches!(
                &drained[..],
                [StateCommand::Redo {
                    consent: RedoConsent::None
                }]
            ),
            "the redo reflex routes the bare engine verb: {drained:?}"
        );
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.engine.snapshot().boards[&board].title,
            "renamed",
            "the redo replayed the rename"
        );
    });
}

/// Commits a board delete through the real consent path (the shared
/// seam of the delete journeys): the registry verb arms the strip, the
/// strip's Confirm commits — click ≡ key at every step.
fn commit_board_delete(harness: &mut Harness) {
    harness.handle.dispatch_action(ActionId::BoardDelete);
    harness.driver.advance_time(0);
    harness
        .handle
        .window()
        .invoke_board_delete_strip_confirmed();
    harness.driver.advance_time(0);
}

/// Seeds the cascade's subjects: two live habits on board one (the
/// shared journeys-support recipe, #2194), two live labels (the
/// fixture's shared seeder), and one tombstoned habit on board two —
/// the fold-must-preserve discriminator, hand-seeded into the roster
/// (the undo-family file's documented idiom). Returns the two
/// board-one habit ids and the green label id.
fn seed_cascade_subjects(
    state: &mut taskboard_domain::AppState,
    fx: &fixture::TwoBoardFixture,
) -> (HabitId, HabitId, LabelId) {
    state_habit(state, fx.board_one);
    state_habit(state, fx.board_one);
    state_habit(state, fx.board_two);
    let board_one_ids: Vec<HabitId> = state
        .habits
        .habits
        .values()
        .filter(|habit| habit.board == fx.board_one)
        .map(|habit| habit.id)
        .collect();
    assert_eq!(board_one_ids.len(), 2, "two live board-one habits seeded");
    let discriminator = {
        let habit = state
            .habits
            .habits
            .values_mut()
            .find(|habit| habit.board == fx.board_two)
            .expect("the board-two habit row");
        habit.deleted = true;
        taskboard_domain::RestoreRow {
            id: habit.id,
            name: habit.title.clone(),
        }
    };
    state.roster.tombstoned_habits = vec![discriminator];
    let (green, _red) = fixture::seed_labels(state, fx.board_one, &[]);
    (board_one_ids[0], board_one_ids[1], green)
}

/// US-2/S1 (W-1, US-3/S1): arming the delete mounts the consent strip
/// with the OD-4 recovery facts as typed flags — the caption carries
/// the undoability fact and the remote non-restoration fact; the arm
/// dispatches nothing.
#[test]
fn us2_s1_delete_arm_renders_consent_with_facts() {
    let (_fixture, state) = fixture::two_board_state();
    board_journey(state, |harness| {
        harness.handle.dispatch_action(ActionId::BoardDelete);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(window.get_board_delete_armed(), "the strip is armed");
        assert!(
            window.get_board_delete_undoable(),
            "the caption carries the undoability fact"
        );
        assert!(
            !window.get_board_delete_remote_restored(),
            "the caption carries the remote non-restoration fact"
        );
        harness
            .engine
            .drain()
            .is_empty()
            .then_some(())
            .expect("arming dispatches nothing");
    });
}

/// US-2/S2 (W-5): the strip's Confirm commits the delete — the exact
/// `DeleteBoard` over the armed board (the cascade and the queued
/// wire intent are the engine's; the presented roster loses the
/// board).
#[test]
fn us2_s2_board_delete_commit_queues_intent() {
    let (_fixture, state) = fixture::two_board_state();
    board_journey(state, |harness| {
        let board = selected_board(harness);
        commit_board_delete(harness);
        harness.assert_commands(&[StateCommand::DeleteBoard { board }]);
        harness.engine.settle(&harness.handle);
        assert!(
            harness.engine.snapshot().boards[&board].deleted,
            "the settle tombstoned the board"
        );
    });
}

/// US-2/S3 (W-5, AC-1): the undo of a committed delete restores the
/// subtree — board, its stacks and its tasks live again with their
/// pre-delete values (the reminder rules and the op retraction are
/// the engine fold's, owned by the domain suite).
#[test]
fn us2_s3_board_delete_undo_restores_subtree() {
    let (_fixture, state) = fixture::two_board_state();
    board_journey(state, |harness| {
        let board = selected_board(harness);
        let (stacks_before, tasks_before) = {
            let snapshot = harness.engine.snapshot();
            let stack_ids: Vec<_> = snapshot
                .stacks
                .values()
                .filter(|s| s.board == board)
                .map(|s| s.id)
                .collect();
            let tasks = snapshot
                .tasks
                .values()
                .filter(|t| stack_ids.contains(&t.stack))
                .count();
            (stack_ids.len(), tasks)
        };
        harness.handle.dispatch_action(ActionId::BoardDelete);
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_board_delete_strip_confirmed();
        harness.driver.advance_time(0);
        harness.engine.settle(&harness.handle);
        harness.press(ActionId::AppUndo);
        harness.driver.advance_time(0);
        harness.engine.settle(&harness.handle);
        let snapshot = harness.engine.snapshot();
        assert!(!snapshot.boards[&board].deleted, "the board is live again");
        let stacks: Vec<_> = snapshot
            .stacks
            .values()
            .filter(|s| s.board == board && !s.deleted)
            .map(|s| s.id)
            .collect();
        assert_eq!(stacks.len(), stacks_before, "the stacks are live again");
        let tasks = snapshot
            .tasks
            .values()
            .filter(|t| stacks.contains(&t.stack) && !t.deleted)
            .count();
        assert_eq!(tasks, tasks_before, "the tasks are live again");
    });
}

/// US-2/S4 (W-6, AC-2): the undo of a *pushed* delete restores the
/// subtree locally with the board unbound (OD-1 — the remote Deck
/// board is never resurrected; the binding clears with the R9c law).
#[test]
fn us2_s4_pushed_delete_undo_restores_unbound() {
    let (_fixture, mut state) = fixture::two_board_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state.boards.get_mut(&board).expect("fixture board").remote =
        Some(taskboard_domain::ids::RemoteBoardBinding {
            connector: taskboard_domain::ids::ConnectorId::from_kebab("journey-connector")
                .expect("a kebab connector name"),
            board: taskboard_domain::ids::RemoteBoardId::deck(0x9002),
        });
    board_journey(state, |harness| {
        let board = selected_board(harness);
        commit_board_delete(harness);
        harness.engine.settle(&harness.handle);
        // The push boundary ran: the delete's ops went out (the fake's
        // continuity seam mirrors the R9c binding clear).
        harness.engine.mark_last_delete_pushed();
        harness.press(ActionId::AppUndo);
        harness.driver.advance_time(0);
        harness.engine.settle(&harness.handle);
        let snapshot = harness.engine.snapshot();
        assert!(!snapshot.boards[&board].deleted, "the board is live again");
        assert!(
            snapshot.boards[&board].remote.is_none(),
            "the restored board is unbound — the remote board is not restored"
        );
    });
}

/// US-2/S5 (W-7, AC-4, OD-3): the redo of an undone delete RE-ARMS the
/// delete consent ceremony — the reflex routes no command and the SAME
/// strip arms over the redo target; the strip's Confirm dispatches the
/// consented redo, the cascade re-runs and the redo pointer advances
/// (the line has no further redo candidate after).
#[test]
fn us2_s5_redo_of_delete_re_arms_confirm() {
    let (_fixture, state) = fixture::two_board_state();
    board_journey(state, |harness| {
        let board = selected_board(harness);
        commit_board_delete(harness);
        harness.engine.settle(&harness.handle);
        harness.press(ActionId::AppUndo);
        harness.driver.advance_time(0);
        harness.engine.settle(&harness.handle);
        let pinned = harness
            .engine
            .snapshot()
            .undo
            .redo_delete
            .expect("the undo published the pinned redo-delete target");
        assert_eq!(pinned.board, board);
        // The redo reflex re-arms: nothing dispatches, the strip mounts.
        harness.press(ActionId::AppRedo);
        harness.driver.advance_time(0);
        harness
            .engine
            .drain()
            .is_empty()
            .then_some(())
            .expect("the re-arm dispatches nothing");
        assert!(
            harness.handle.window().get_board_delete_armed(),
            "the SAME consent strip re-arms"
        );
        // Confirm: the entry-pinned redo dispatches and the cascade re-runs.
        harness
            .handle
            .window()
            .invoke_board_delete_strip_confirmed();
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert_eq!(
            drained,
            vec![StateCommand::Redo {
                consent: RedoConsent::ForEntry(pinned.entry),
            }],
            "the confirm exit routes the entry-pinned redo"
        );
        harness.engine.settle(&harness.handle);
        let snapshot = harness.engine.snapshot();
        assert!(snapshot.boards[&board].deleted, "the cascade re-ran");
        assert!(
            !snapshot.undo.can_redo,
            "the redo pointer advanced (the branch is adopted)"
        );
    });
}

/// US-2/S5 (W-7, AC-4, #1659): the re-armed strip passes the published
/// entry id in `RedoConsent::ForEntry(entry)`, and when a cross-lane
/// action moves the redo head before Confirm lands, the engine refuses
/// typed (`CommandError::RedoTargetMismatch`) without deleting either
/// board and leaves the strip disarmed.
#[test]
fn us2_s5_redo_consent_pins_target_and_refuses_stale_head() {
    let (_fixture, state) = fixture::two_board_state();
    board_journey(state, |harness| {
        let boards: Vec<BoardId> = harness.engine.snapshot().boards.keys().copied().collect();
        let (board_a, board_b) = (boards[0], boards[1]);
        commit_board_delete(harness);
        harness.engine.settle(&harness.handle);
        harness.press(ActionId::AppUndo);
        harness.driver.advance_time(0);
        harness.engine.settle(&harness.handle);
        let pinned = harness
            .engine
            .snapshot()
            .undo
            .redo_delete
            .expect("published redo-delete target");
        assert_eq!(pinned.board, board_a);

        // Arm the redo consent strip.
        harness.press(ActionId::AppRedo);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_board_delete_armed());

        // Cross-lane race: another delete+undo replaces the redo head
        // before the UI receives a publish.
        let newer_entry = harness.engine.replace_redo_head_out_of_band(board_b);

        // User confirms the stale strip: Confirm carries the pinned
        // entry from the armed snapshot.
        harness
            .handle
            .window()
            .invoke_board_delete_strip_confirmed();
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert_eq!(
            drained,
            vec![StateCommand::Redo {
                consent: RedoConsent::ForEntry(pinned.entry),
            }],
            "confirm pins the armed entry id"
        );

        // Engine settles the stale consent: typed mismatch refusal,
        // neither board is deleted, and the strip stays disarmed.
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.engine.last_redo_refusal(),
            Some(&CommandError::RedoTargetMismatch {
                expected: pinned.entry,
                actual: Some(newer_entry),
            }),
            "the engine refuses the stale consent target typed"
        );
        let snapshot = harness.engine.snapshot();
        assert!(!snapshot.boards[&board_a].deleted, "board A stays live");
        assert!(!snapshot.boards[&board_b].deleted, "board B stays live");
        assert!(
            !harness.handle.window().get_board_delete_armed(),
            "the strip is disarmed"
        );
    });
}

/// US-2/S5 (W-7, AC-4, OD-3): the re-armed ceremony's cancel exit —
/// nothing dispatches, the redo entry STAYS on the stack (the pointer
/// advances only on committed commands; a later redo re-arms again).
#[test]
fn us2_s5_redo_cancelled_delete_stays_on_stack() {
    let (_fixture, state) = fixture::two_board_state();
    board_journey(state, |harness| {
        let board = selected_board(harness);
        commit_board_delete(harness);
        harness.engine.settle(&harness.handle);
        harness.press(ActionId::AppUndo);
        harness.driver.advance_time(0);
        harness.engine.settle(&harness.handle);
        harness.press(ActionId::AppRedo);
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_board_delete_strip_cancelled();
        harness.driver.advance_time(0);
        harness
            .engine
            .drain()
            .is_empty()
            .then_some(())
            .expect("the cancel exit dispatches nothing");
        // The disarm is observable: the strip unmounts with the flow.
        assert!(
            !harness.handle.window().get_board_delete_armed(),
            "the cancel exit disarms the consent strip"
        );
        let snapshot = harness.engine.snapshot();
        assert!(!snapshot.boards[&board].deleted, "the board stays live");
        assert!(snapshot.undo.can_redo, "the redo entry stays on the stack");
        // The re-arm → foreign settle cycle (a new flow replaces the
        // armed strip): disarm again, nothing dispatched, the entry
        // still on the stack — a later redo re-arms a third time.
        harness.press(ActionId::AppRedo);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_board_delete_armed(),
            "the redo re-arms after the cancel"
        );
        harness.press(ActionId::BoardCreate);
        harness.driver.advance_time(0);
        harness
            .engine
            .drain()
            .is_empty()
            .then_some(())
            .expect("the foreign settle dispatches nothing");
        assert!(
            !harness.handle.window().get_board_delete_armed(),
            "the foreign settle disarms the re-armed strip"
        );
    });
}

/// US-2/S6 (#2287, the cascade face): the settled board delete's
/// cascade tombstones enter the deleted sections — the fake's settle
/// folds both roster halves at the cascade's tail (the engine's
/// derive-at-publish continuity), so the deleted board's habits and
/// labels join the restore sections while the unrelated board-two
/// tombstone carries.
#[test]
fn us2_s6_cascade_tombstones_enter_the_deleted_sections() {
    let (fx, mut state) = fixture::two_board_state();
    let (h1, h2, green) = seed_cascade_subjects(&mut state, &fx);
    let discriminator = state.roster.tombstoned_habits[0].id;
    board_journey(state, move |harness| {
        assert_eq!(
            harness
                .handle
                .window()
                .get_habits_deleted_rows()
                .row_count(),
            1,
            "the hand-seeded discriminator renders (the precondition)"
        );
        commit_board_delete(harness);
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        let snapshot = harness.engine.snapshot();
        assert_eq!(
            window.get_habits_deleted_rows().row_count(),
            3,
            "the cascade's tombstones enter the deleted-habits section"
        );
        assert!(window.get_habits_has_deleted(), "the section's flag is set");
        for habit in [h1, h2, discriminator] {
            assert!(
                snapshot
                    .roster
                    .tombstoned_habits
                    .iter()
                    .any(|row| row.id == habit),
                "the roster carries the tombstoned habit {habit:?}"
            );
        }
        assert!(
            snapshot
                .roster
                .tombstoned_labels
                .iter()
                .any(|row| row.id == green),
            "the labels half carries the cascade's green label"
        );
    });
}

/// US-2/S7 (#2287, the undo face): the undo of the folded delete
/// drains the cascade's tombstones — the restored rows leave the
/// deleted-habits section and the labels half, while the unrelated
/// board-two tombstone survives (the stale-present shape the
/// unguarded section would render without the face's fold).
#[test]
fn us2_s7_delete_undo_drains_the_cascade_tombstones() {
    let (fx, mut state) = fixture::two_board_state();
    let (h1, h2, green) = seed_cascade_subjects(&mut state, &fx);
    board_journey(state, move |harness| {
        commit_board_delete(harness);
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .get_habits_deleted_rows()
                .row_count(),
            3,
            "the cascade entered the section (the midpoint — the cascade arm's face)"
        );
        harness.press(ActionId::AppUndo);
        harness.driver.advance_time(0);
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        let snapshot = harness.engine.snapshot();
        assert!(
            !snapshot.habits.habits[&h1].deleted,
            "the undo restored the first cascaded habit"
        );
        assert!(
            !snapshot.habits.habits[&h2].deleted,
            "the undo restored the second cascaded habit"
        );
        assert_eq!(
            window.get_habits_deleted_rows().row_count(),
            1,
            "the section drains to the unrelated tombstone"
        );
        assert!(
            !snapshot
                .roster
                .tombstoned_labels
                .iter()
                .any(|row| row.id == green),
            "the labels half drains the restored label"
        );
    });
}

/// US-2/S8 (#2287, the redo face): the consented redo replay
/// re-tombstones the restored subtree and the cascade's tombstones
/// re-enter the sections — the delete → undo → redo round-trip keeps
/// the fake's published roster derived at every face.
#[test]
fn us2_s8_delete_redo_reenters_the_cascade_tombstones() {
    let (fx, mut state) = fixture::two_board_state();
    let (h1, h2, green) = seed_cascade_subjects(&mut state, &fx);
    board_journey(state, move |harness| {
        commit_board_delete(harness);
        harness.engine.settle(&harness.handle);
        harness.press(ActionId::AppUndo);
        harness.driver.advance_time(0);
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .get_habits_deleted_rows()
                .row_count(),
            1,
            "the drained state before the redo (the midpoint — the undo arm's face)"
        );
        let pinned = harness
            .engine
            .snapshot()
            .undo
            .redo_delete
            .expect("the undo published the redo-delete target");
        harness.press(ActionId::AppRedo);
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_board_delete_strip_confirmed();
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::Redo {
            consent: RedoConsent::ForEntry(pinned.entry),
        }]);
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        let snapshot = harness.engine.snapshot();
        assert!(
            snapshot.habits.habits[&h1].deleted,
            "the redo re-tombstoned the first cascaded habit"
        );
        assert!(
            snapshot.habits.habits[&h2].deleted,
            "the redo re-tombstoned the second cascaded habit"
        );
        assert_eq!(
            window.get_habits_deleted_rows().row_count(),
            3,
            "the cascade's tombstones re-enter the deleted-habits section"
        );
        assert!(
            snapshot
                .roster
                .tombstoned_labels
                .iter()
                .any(|row| row.id == green),
            "the labels half re-enters the cascade's green label"
        );
    });
}
