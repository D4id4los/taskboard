// SPDX-License-Identifier: AGPL-3.0-only

//! Headless-renderer regression journeys for the Slint 1.18.1 repeater
//! double-refresh hazard (#1751, live bug families L1–L4):
//!
//! When one callback turn executes two `models::push` passes before the
//! next frame's `Repeater::ensure_updated`, Pass 1 dirtying an enclosing
//! struct scalar (e.g. clearing `BoardModel.stack_create_open`) causes
//! Slint 1.18.1's `RepeaterTracker::row_changed` in Pass 2 to mark the
//! repeated instance `Dirty` without setting `is_dirty`, stranding the
//! rendered repeater slot on stale UI until a later unrelated pass.
//!
//! Each journey renders real frames through the headless software
//! renderer and inspects the mounted Slint tree (not only the Rust
//! `VecModel`, which already carries the new data even while the
//! repeater instance is stranded).

use crate::support;

use support::driver::JourneyDriver as _;
use support::fixture;
use taskboard_domain::entities::{BoardAuthors, StackAuthors};
use taskboard_domain::{
    AppState, Board, BoardClocks, BoardId, Color, Stack, StackClocks, StackId, StateCommand,
};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke;

/// Builds a two-board state where both boards have the exact same stack
/// count (2 stacks each) and distinct titles so switching boards diffs
/// `models.columns` purely via in-place `set_row_data(0..2)` with zero
/// inserts or removes — the exact shape where L2/L3 drops every column
/// update if `BoardModel` was dirtied in an earlier pass of the same
/// turn.
fn two_equal_stack_boards_state() -> AppState {
    let (_fixture, mut state) = fixture::golden_state();
    // Rename the first board and its two stacks to distinct fixture
    // titles so the a11y tree unambiguously distinguishes Board 1 from
    // Board 2.
    let first_board = *state.boards.keys().next().expect("fixture board");
    if let Some(board_a) = state.boards.get_mut(&first_board) {
        "board-alpha".clone_into(&mut board_a.title);
    }
    let mut stacks_a: Vec<StackId> = state
        .stacks
        .values()
        .filter(|s| s.board == first_board)
        .map(|s| s.id)
        .collect();
    stacks_a.sort_by_key(|id| state.stacks[id].order);
    "alpha-one".clone_into(&mut state.stacks.get_mut(&stacks_a[0]).expect("stack 0").title);
    "alpha-two".clone_into(&mut state.stacks.get_mut(&stacks_a[1]).expect("stack 1").title);

    // Add a second board with 2 stacks (same count as Board 1).
    // High-bit UUID guarantees Board B sorts strictly after Board A's
    // `Uuid::now_v7()` id regardless of wall clock.
    let epoch = BoardClocks::epoch();
    let second_board = BoardId::from_uuid(uuid::Uuid::from_u128(
        0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_B0A2_0002,
    ));
    state.boards.insert(
        second_board,
        Board {
            id: second_board,
            remote: None,
            title: "board-beta".to_owned(),
            color: Color::new(""),
            archived: false,
            deleted: false,
            clocks: BoardClocks {
                title: epoch,
                color: epoch,
                archived: epoch,
                deleted: epoch,
            },
            authors: BoardAuthors::default(),
            remote_seen: None,
        },
    );
    let stack_clocks = StackClocks {
        title: epoch,
        order: epoch,
        deleted: epoch,
    };
    for (idx, title) in [(0_i64, "beta-one"), (1_i64, "beta-two")] {
        let sid = StackId::from_uuid(uuid::Uuid::from_u128(
            0x57AC_B000 + u128::try_from(idx).expect("non-negative"),
        ));
        state.stacks.insert(
            sid,
            Stack {
                id: sid,
                remote: None,
                board: second_board,
                title: title.to_owned(),
                order: idx,
                archived: false,
                deleted: false,
                clocks: stack_clocks,
                authors: StackAuthors::default(),
                remote_seen: None,
            },
        );
    }
    state
}

/// Journey 1 (L1 — `Resolve::SettleThenRun` on Board): with
/// `Flow::CreateStack` open (`BoardModel.stack_create_open = true`),
/// invoking `TaskCreate` once must coalesce into a single push pass so
/// the inline task-create `TextField` mounts on the FIRST action and
/// typing + Return dispatches `CreateTask`.
#[test]
fn l1_settle_then_run_mounts_task_create_field_on_first_action() {
    let (fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // Initial frame so the board's `for` repeater is materialized.
        let _ = harness.driver.snapshot();

        harness.press(ActionId::StackCreate);
        harness.driver.advance_time(0);
        let _ = harness.driver.snapshot();
        assert!(
            harness.handle.window().get_board_model().stack_create_open,
            "Flow::CreateStack is open before TaskCreate"
        );

        // One `TaskCreate` dispatch settles `CreateStack` and arms
        // `Flow::Create` on the first column (`Resolve::SettleThenRun`).
        harness.handle.dispatch_action(ActionId::TaskCreate);
        harness.driver.advance_time(0);
        let _ = harness.driver.snapshot();

        assert!(
            harness.driver.find_by_label("New task title").is_some(),
            "inline task-create TextField must mount on the first TaskCreate action"
        );
        harness.type_text("L1 created task");
        harness
            .driver
            .press_stroke(stroke::parse("Return").expect("Return"));
        harness.driver.advance_time(0);

        match harness.engine.drain().as_slice() {
            [StateCommand::CreateTask { stack, title, .. }] => {
                assert_eq!(*stack, fixture.stack_a, "task targets the selected stack");
                assert_eq!(title, "L1 created task");
            }
            other => panic!("expected one CreateTask command, got {other:?}"),
        }
    });
}

/// Journey 2a (L2 — leaving `Flow::CreateStack` via keyboard
/// `BoardNext` between equal-stack-count boards): Board 2's stack
/// titles must appear in the mounted tree on the FIRST `BoardNext`
/// action instead of stranding Board 1's columns visually.
#[test]
fn l2_board_next_while_create_stack_open_renders_target_board_on_first_action() {
    let state = two_equal_stack_boards_state();
    support::harness::run_journey(state, move |harness| {
        let _ = harness.driver.snapshot();
        assert!(
            harness.driver.find_by_label("alpha-one").is_some(),
            "Board 1 stack alpha-one is mounted initially"
        );

        harness.press(ActionId::StackCreate);
        harness.driver.advance_time(0);
        let _ = harness.driver.snapshot();
        assert!(
            harness.handle.window().get_board_model().stack_create_open,
            "Flow::CreateStack is open on Board 1"
        );

        // One BoardNext settles CreateStack and switches to Board 2.
        harness.handle.dispatch_action(ActionId::BoardNext);
        harness.driver.advance_time(0);
        let _ = harness.driver.snapshot();

        assert!(
            harness.driver.find_by_label("beta-one").is_some(),
            "Board 2 stack beta-one must render on the first BoardNext"
        );
        assert!(
            harness.driver.find_by_label("beta-two").is_some(),
            "Board 2 stack beta-two must render on the first BoardNext"
        );
        assert!(
            harness.driver.find_by_label("alpha-one").is_none(),
            "Board 1 stack alpha-one must not remain stranded"
        );
    });
}

/// Journey 2b (L3 — leaving `Flow::CreateStack` via pointer board-bar
/// segment click between equal-stack-count boards): clicking Board 2's
/// board-bar tab once must render Board 2's columns on the FIRST click.
#[test]
fn l3_board_bar_click_while_create_stack_open_renders_target_board_on_first_click() {
    let state = two_equal_stack_boards_state();
    support::harness::run_journey(state, move |harness| {
        let _ = harness.driver.snapshot();
        assert!(
            harness.driver.find_by_label("alpha-one").is_some(),
            "Board 1 stack alpha-one is mounted initially"
        );

        harness.press(ActionId::StackCreate);
        harness.driver.advance_time(0);
        let _ = harness.driver.snapshot();
        assert!(
            harness.handle.window().get_board_model().stack_create_open,
            "Flow::CreateStack is open on Board 1"
        );

        // One pointer click on Board 2's segment settles CreateStack
        // via `settle_pointer_conflict` and selects Board 2.
        let tab = harness
            .driver
            .find_by_label("board-beta")
            .expect("Board 2 segment tab is mounted in the board bar");
        let (x, y) = support::driver::centre(&tab);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        let _ = harness.driver.snapshot();

        assert!(
            harness.driver.find_by_label("beta-one").is_some(),
            "Board 2 stack beta-one must render on the first board-bar click"
        );
        assert!(
            harness.driver.find_by_label("beta-two").is_some(),
            "Board 2 stack beta-two must render on the first board-bar click"
        );
        assert!(
            harness.driver.find_by_label("alpha-one").is_none(),
            "Board 1 stack alpha-one must not remain stranded"
        );
    });
}

/// Journey 3 (L4 — `on_board_add_task_activated` with open
/// `Flow::CreateStack`): clicking Stack B's "Add task" ghost once must
/// coalesce `settle_pointer_conflict` + `route(TaskCreate)` into a
/// single pass so Stack B's inline create `TextField` mounts on the
/// FIRST click and typing + Return dispatches `CreateTask` on Stack B.
#[test]
fn l4_add_task_click_while_create_stack_open_mounts_field_on_first_click() {
    let (fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        let _ = harness.driver.snapshot();

        harness.press(ActionId::StackCreate);
        harness.driver.advance_time(0);
        let _ = harness.driver.snapshot();
        assert!(
            harness.handle.window().get_board_model().stack_create_open,
            "Flow::CreateStack is open before clicking Add task"
        );

        let ghosts = harness.driver.find_all_by_label("Add task");
        assert!(
            ghosts.len() >= 2,
            "both stacks mount an Add task ghost, found {}",
            ghosts.len()
        );
        ghosts[1].invoke_default_action();
        harness.driver.advance_time(0);
        let _ = harness.driver.snapshot();

        assert!(
            harness.driver.find_by_label("New task title").is_some(),
            "Stack B inline create TextField must mount on the first Add task click"
        );
        harness.type_text("L4 created task");
        harness
            .driver
            .press_stroke(stroke::parse("Return").expect("Return"));
        harness.driver.advance_time(0);

        match harness.engine.drain().as_slice() {
            [StateCommand::CreateTask { stack, title, .. }] => {
                assert_eq!(*stack, fixture.stack_b, "task targets Stack B");
                assert_eq!(title, "L4 created task");
            }
            other => panic!("expected one CreateTask command on Stack B, got {other:?}"),
        }
    });
}
