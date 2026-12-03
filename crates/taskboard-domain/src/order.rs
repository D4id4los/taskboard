// SPDX-License-Identifier: MIT OR Apache-2.0
//! The canonical order-key minting family (#1351, re-homed from the UI's
//! `view_state`): the ONE home for "where does an inserted row land".
//! Every function here is pure over [`AppState`] — no IO, no clock, no
//! presentation types — so the UI crate re-exports them and both the
//! interactive layer and the CLI speak one mint. The move-aim grammar
//! (ruling 39a, 2026-12-03, #1695 + #1355): EVERY aim is a gap — the
//! mints build [`StateCommand::MoveTasksToGap`] and the engine resolves
//! the splice over the canonical row source, so a dense target, an
//! interior cross-stack slot and a gap 0 land exactly where the UI
//! paints them (the B3 end-arm law this supersedes is retired). The
//! semantics are pinned by the `#[cfg(test)]` block below (the
//! aim-command shapes, the full→excluded gap translation, the stack
//! append); the engine-side splice law lives in the `command.rs` pins.
//! (Ruling 39a deleted `slot_order` and `multi_move_commands` with
//! their local pins — `slot_order`'s two end-arm pins and the
//! multi-move splice/fallback pins plus both proptests. Their law
//! re-homes: the aim-command shapes pin below, and the splice,
//! dense-renumber, gap 0, absorb and no-op edges pin at the engine
//! resolution in `command.rs` — the splice proptest's
//! collision-freedom is subsumed by the dense renumber.)

use crate::entities::{Board, Stack};
use crate::ids::{BoardId, StackId, TaskId};
use crate::messages::StateCommand;
use crate::state::AppState;

/// The canonical append position in `stack`: max canonical order + 1.
#[must_use]
pub fn append_order(state: &AppState, stack: StackId) -> i64 {
    state
        .tasks_in_stack(stack)
        .last()
        .map_or(0, |t| t.order + 1)
}

/// The UI's painted gap translated into the engine's moved-set-excluded
/// grammar (ruling 39a): the board paints gap zones over the FULL
/// sequence (the dragged card still in it), while
/// [`StateCommand::MoveTasksToGap`] indexes the sequence WITHOUT the
/// moved set — every live member currently above the painted slot
/// leaves a −1 shift when it departs, and `None` (no gap armed) is the
/// excluded append slot. A single-member set reduces to the mover's
/// own-edge law: both own gaps translate to the mover's exclusion
/// position, whose splice is the identity the engine no-ops.
fn excluded_gap(
    state: &AppState,
    members: &[TaskId],
    target: StackId,
    gap: Option<usize>,
) -> usize {
    let rows = state.tasks_in_stack(target);
    let set: std::collections::BTreeSet<TaskId> = members.iter().copied().collect();
    let remaining = rows.iter().filter(|t| !set.contains(&t.id)).count();
    match gap {
        None => remaining,
        Some(painted) => {
            let above = painted.min(rows.len());
            let departing = rows[..above].iter().filter(|t| set.contains(&t.id)).count();
            painted.saturating_sub(departing).min(remaining)
        }
    }
}

/// The one move-aim mint (B3 2026-11-24 #1247's one-construction-site
/// law, carried onto the unified gap grammar by ruling 39a): the
/// keyboard confirm and the pointer drop both build their command
/// HERE, so command equivalence is by construction. Same-stack and
/// cross-stack alike mint [`StateCommand::MoveTasksToGap`] at the
/// translated gap (`None` = the append gap) — every aim is a gap.
#[must_use]
pub fn move_aim_command(
    state: &AppState,
    task: TaskId,
    target: StackId,
    gap: Option<usize>,
) -> StateCommand {
    move_set_aim_command(state, &[task], target, gap)
}

/// The multi-member move-aim mint (ruling 39a, US-72): the
/// multi-selection drop builds ONE [`StateCommand::MoveTasksToGap`]
/// for the whole set — `members` in the caller's anchor order (the
/// payload order governs the engine's splice), the same translated
/// gap + append default as [`move_aim_command`], which delegates here.
#[must_use]
pub fn move_set_aim_command(
    state: &AppState,
    members: &[TaskId],
    target: StackId,
    gap: Option<usize>,
) -> StateCommand {
    StateCommand::MoveTasksToGap {
        tasks: members.to_vec(),
        stack: target,
        gap: excluded_gap(state, members, target, gap),
    }
}

/// The canonical append position on `board`: the board's live stacks'
/// max order + 1 (#304's "sensible default appended after the existing
/// stacks"); 0 on an empty board.
#[must_use]
pub fn append_stack_order(state: &AppState, board: BoardId) -> i64 {
    state
        .stacks
        .values()
        .filter(|s| s.board == board && !s.deleted)
        .map(|s| s.order)
        .max()
        .map_or(0, |max| max + 1)
}

/// The board's live stacks in display order (D10): `(order, id)`
/// ascending — the domain's own reading of the persisted sort position
/// (the domain owns the concept and the write side; this is the
/// canonical reader over it).
#[must_use]
pub fn stacks_in_board(state: &AppState, board: BoardId) -> Vec<&Stack> {
    let mut stacks: Vec<&Stack> = state
        .stacks
        .values()
        .filter(|s| !s.deleted && s.board == board)
        .collect();
    stacks.sort_by_key(|s| (s.order, s.id));
    stacks
}

/// The live, non-archived boards in canonical order: `state.boards`
/// `BTreeMap` iteration order — board-id ascending, the exact order
/// the CLI's `boards list` renders. The board walk's domain and the
/// seed rule's candidate list.
#[must_use]
pub fn live_boards(state: &AppState) -> Vec<&Board> {
    state
        .boards
        .values()
        .filter(|b| !b.deleted && !b.archived)
        .collect()
}

/// The move ring (chunk 10 D6, the deliberate behavior change): the
/// *flat cross-board* candidate list — every live board's stacks in
/// `(order, id)` order, boards in canonical `BTreeMap` order —
/// wrapping across the board edge. No Inbox special-casing: the Inbox
/// board's stacks appear like any board's.
#[must_use]
pub fn move_ring(state: &AppState) -> Vec<StackId> {
    live_boards(state)
        .into_iter()
        .flat_map(|board| stacks_in_board(state, board.id))
        .map(|stack| stack.id)
        .collect()
}

/// The flattened slot enumeration (UX-R8 D-1, US-1/AC-3): every live
/// stack's insertion gaps — stacks in [`move_ring`] order, positions
/// top→bottom within a stack, N+1 slots per stack (a single-task stack
/// offers exactly two). Computed on demand from the live state, never
/// stored — refresh-survival by re-derivation, the ring's existing law.
#[must_use]
pub fn move_slots(state: &AppState) -> Vec<(StackId, usize)> {
    move_ring(state)
        .into_iter()
        .flat_map(|stack| {
            let len = state.tasks_in_stack(stack).len();
            (0..=len).map(move |gap| (stack, gap))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{StackAuthors, StackClocks, Task, TaskAuthors, TaskClocks, TaskKind};
    use crate::ids::BoardId;
    use proptest::prelude::*;
    use std::collections::BTreeMap;

    fn epoch() -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::<chrono::Utc>::UNIX_EPOCH
    }
    fn task(raw: u128, stack: StackId, order: i64) -> Task {
        Task {
            id: TaskId::from(uuid::Uuid::from_u128(raw)),
            remote: None,
            title: format!("task {raw}"),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack,
            order,
            label_memberships: BTreeMap::default(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: TaskClocks {
                title: epoch(),
                description: epoch(),
                duedate: epoch(),
                scheduled: epoch(),
                done: epoch(),
                position: epoch(),
                effort: epoch(),
                importance: epoch(),
                urgency: epoch(),
                recur: epoch(),
                kind: epoch(),
                archived: epoch(),
                deleted: epoch(),
            },
            authors: TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        }
    }

    fn stack(raw: u128, board: BoardId, order: i64) -> crate::entities::Stack {
        crate::entities::Stack {
            id: StackId::from(uuid::Uuid::from_u128(raw)),
            remote: None,
            board,
            title: format!("stack {raw}"),
            order,
            archived: false,
            deleted: false,
            clocks: StackClocks {
                title: epoch(),
                order: epoch(),
                deleted: epoch(),
            },
            authors: StackAuthors::default(),
            remote_seen: None,
        }
    }

    /// A state with one board and `count` live stacks (canonical orders
    /// `0..count`); returns the state and the stack ids in order.
    fn seeded(count: u128) -> (AppState, BoardId, Vec<StackId>) {
        let board = BoardId::from(uuid::Uuid::from_u128(1));
        let mut state = AppState::default();
        let stacks: Vec<StackId> = (0..count)
            .map(|i| {
                let s = stack(10 + i, board, i64::try_from(i).unwrap());
                let id = s.id;
                state.stacks.insert(id, s);
                id
            })
            .collect();
        (state, board, stacks)
    }

    fn push_task(state: &mut AppState, raw: u128, stack: StackId, order: i64) -> TaskId {
        let t = task(raw, stack, order);
        let id = t.id;
        state.tasks.insert(id, t);
        id
    }

    // -- the aim-command shapes (ruling 39a: every aim is a gap) --------

    #[test]
    fn append_order_is_last_order_plus_one() {
        let (mut state, _, stacks) = seeded(2);
        let s0 = stacks[0];
        let s1 = stacks[1];
        push_task(&mut state, 100, s0, 0);
        push_task(&mut state, 101, s0, 1);
        push_task(&mut state, 102, s1, 0);
        assert_eq!(append_order(&state, s0), 2);
        assert_eq!(append_order(&state, s1), 1);
        let empty = StackId::from(uuid::Uuid::now_v7());
        assert_eq!(append_order(&state, empty), 0, "an empty stack appends 0");
    }

    #[test]
    fn move_aim_is_always_a_gap_index_command() {
        // The one-mint law (ruling 39a, #1695 + #1355): same-stack and
        // cross-stack alike mint `MoveTasksToGap` at the translated
        // gap — the B3 split (same-stack `TaskReorder`, cross-stack
        // `MoveTask` end arms) is retired; an interior cross-stack gap
        // now expresses the aim (the #1695 defect's mint half).
        let (mut state, _, stacks) = seeded(2);
        let s0 = stacks[0];
        let s1 = stacks[1];
        let a = push_task(&mut state, 100, s0, 0);
        let b = push_task(&mut state, 101, s0, 1);
        let c = push_task(&mut state, 102, s1, 0);
        // Same-stack: the painted gap translates over the mover — a at
        // position 0 keeps gap 0 (its own top edge) and its own bottom
        // edge (painted 1) translates to the same exclusion slot.
        assert_eq!(
            move_aim_command(&state, a, s0, Some(0)),
            StateCommand::MoveTasksToGap {
                tasks: vec![a],
                stack: s0,
                gap: 0,
            }
        );
        assert_eq!(
            move_aim_command(&state, a, s0, Some(1)),
            StateCommand::MoveTasksToGap {
                tasks: vec![a],
                stack: s0,
                gap: 0,
            },
            "the mover's own bottom edge translates to the identity slot"
        );
        assert_eq!(
            move_aim_command(&state, a, s0, Some(2)),
            StateCommand::MoveTasksToGap {
                tasks: vec![a],
                stack: s0,
                gap: 1,
            },
            "crossing the next row shifts one departure"
        );
        assert_eq!(
            move_aim_command(&state, b, s0, Some(0)),
            StateCommand::MoveTasksToGap {
                tasks: vec![b],
                stack: s0,
                gap: 0,
            },
            "b's painted top gap crosses a — no departure above it"
        );
        assert_eq!(
            move_aim_command(&state, a, s0, None),
            StateCommand::MoveTasksToGap {
                tasks: vec![a],
                stack: s0,
                gap: 1,
            },
            "None is the excluded append slot"
        );
        // Cross-stack: no departure above the painted slot — the gap
        // carries verbatim (an interior aim stays interior).
        assert_eq!(
            move_aim_command(&state, c, s0, Some(0)),
            StateCommand::MoveTasksToGap {
                tasks: vec![c],
                stack: s0,
                gap: 0,
            },
            "cross-stack gap 0 lands before the first row"
        );
        assert_eq!(
            move_aim_command(&state, c, s0, Some(1)),
            StateCommand::MoveTasksToGap {
                tasks: vec![c],
                stack: s0,
                gap: 1,
            },
            "an interior cross-stack gap is the aim, not the append"
        );
        assert_eq!(
            move_aim_command(&state, c, s0, None),
            StateCommand::MoveTasksToGap {
                tasks: vec![c],
                stack: s0,
                gap: 2,
            },
            "None is the target stack's length"
        );
        // The multi-member mint: ONE command for the set, payload in
        // the caller's anchor order, the same translation over the set.
        assert_eq!(
            move_set_aim_command(&state, &[a, b], s1, Some(0)),
            StateCommand::MoveTasksToGap {
                tasks: vec![a, b],
                stack: s1,
                gap: 0,
            }
        );
        assert_eq!(
            move_set_aim_command(&state, &[a, b], s0, None),
            StateCommand::MoveTasksToGap {
                tasks: vec![a, b],
                stack: s0,
                gap: 0,
            },
            "the whole set departing leaves zero remaining"
        );
    }

    // -- the stack append ---------------------------------------------------

    #[test]
    fn append_stack_order_is_max_live_stack_order_plus_one() {
        let (state, board, stacks) = seeded(2);
        let s0 = stacks[0];
        let s1 = stacks[1];
        assert_eq!(append_stack_order(&state, board), 2);
        // A tombstoned stack's order does not count (#304's live fold).
        let mut with_dead = state.clone();
        let dead = stack(99, board, 50);
        with_dead.stacks.insert(
            dead.id,
            crate::entities::Stack {
                deleted: true,
                ..dead
            },
        );
        assert_eq!(
            append_stack_order(&with_dead, board),
            2,
            "a deleted stack does not raise the append position"
        );
        // An empty board appends 0.
        let empty_board = BoardId::from(uuid::Uuid::now_v7());
        assert_eq!(append_stack_order(&state, empty_board), 0);
        let _ = (s0, s1);
    }

    // -- the move-ring reader family (the #1399 re-home) ------------------

    fn board(id: BoardId) -> Board {
        Board {
            id,
            remote: None,
            title: "board".to_owned(),
            color: crate::Color::new(""),
            archived: false,
            deleted: false,
            clocks: crate::entities::BoardClocks {
                title: epoch(),
                color: epoch(),
                archived: epoch(),
                deleted: epoch(),
            },
            authors: crate::entities::BoardAuthors::default(),
            remote_seen: None,
        }
    }

    #[test]
    fn stacks_in_board_filters_and_orders() {
        let b1 = BoardId::from_uuid(uuid::Uuid::from_u128(0x01));
        let b2 = BoardId::from_uuid(uuid::Uuid::from_u128(0x02));
        let mut state = AppState::default();
        state.boards.insert(b1, board(b1));
        // (order, id) order with a tie on order broken by id.
        let s1_id = StackId::from_uuid(uuid::Uuid::from_u128(0x11));
        let s2_id = StackId::from_uuid(uuid::Uuid::from_u128(0x12));
        state.stacks.insert(s2_id, stack(0x12, b1, 1));
        state.stacks.insert(s1_id, stack(0x11, b1, 1));
        let s3 = stack(0x13, b2, 0);
        state.stacks.insert(s3.id, s3);
        let mut deleted = stack(0x13, b1, 2);
        deleted.deleted = true;
        state.stacks.insert(deleted.id, deleted);

        let ordered: Vec<StackId> = stacks_in_board(&state, b1)
            .into_iter()
            .map(|s| s.id)
            .collect();
        let mut expected = vec![s1_id, s2_id];
        expected.sort();
        assert_eq!(ordered, expected, "other boards and tombstones filtered");
    }

    #[test]
    fn live_boards_filters_to_live_boards_in_canonical_order() {
        // Deterministic ids: live low + live high, one deleted and one
        // archived between them; the walk order is board-id ascending
        // (the `boards list` order).
        let low = BoardId::from_uuid(uuid::Uuid::from_u128(0x01));
        let dead = BoardId::from_uuid(uuid::Uuid::from_u128(0x02));
        let archived = BoardId::from_uuid(uuid::Uuid::from_u128(0x03));
        let high = BoardId::from_uuid(uuid::Uuid::from_u128(0x04));
        let mut state = AppState::default();
        state.boards.insert(high, board(high));
        state.boards.insert(archived, {
            let mut b = board(archived);
            b.archived = true;
            b
        });
        state.boards.insert(dead, {
            let mut b = board(dead);
            b.deleted = true;
            b
        });
        state.boards.insert(low, board(low));

        let ids: Vec<BoardId> = live_boards(&state).into_iter().map(|b| b.id).collect();
        assert_eq!(ids, vec![low, high]);
    }

    /// A state with two boards, the first carrying `first` and the
    /// second `second` live stacks in canonical order; returns the
    /// stack ids of each board in `(order, id)` order.
    fn two_board_fixture(first: usize, second: usize) -> (AppState, Vec<StackId>, Vec<StackId>) {
        fn seed(state: &mut AppState, count: usize, base: u128, board: BoardId) -> Vec<StackId> {
            (0..count)
                .map(|i| {
                    let s = stack(
                        base + u128::try_from(i).unwrap(),
                        board,
                        i64::try_from(i).unwrap(),
                    );
                    let id = s.id;
                    state.stacks.insert(id, s);
                    id
                })
                .collect()
        }
        let b0 = BoardId::from(uuid::Uuid::from_u128(0x01));
        let b1 = BoardId::from(uuid::Uuid::from_u128(0x02));
        let mut state = AppState::default();
        state.boards.insert(b0, board(b0));
        state.boards.insert(b1, board(b1));
        let first_ids = seed(&mut state, first, 0x10, b0);
        let second_ids = seed(&mut state, second, 0x20, b1);
        (state, first_ids, second_ids)
    }

    #[test]
    fn the_move_ring_is_the_flat_cross_board_candidate_list() {
        let (state, first, second) = two_board_fixture(2, 2);
        let [s0, s1] = first[..] else { unreachable!() };
        let [t0, t1] = second[..] else { unreachable!() };
        assert_eq!(
            move_ring(&state),
            vec![s0, s1, t0, t1],
            "boards in canonical order, each board's stacks in (order, id)"
        );
    }

    #[test]
    fn a_single_task_stack_enumerates_exactly_two_slots() {
        let (mut state, first, _) = two_board_fixture(2, 0);
        let [s0, s1] = first[..] else { unreachable!() };
        push_task(&mut state, 0x100, s1, 0);
        let _ = s0;
        let s1_slots: Vec<(StackId, usize)> = move_slots(&state)
            .into_iter()
            .filter(|(stack, _)| *stack == s1)
            .collect();
        assert_eq!(
            s1_slots,
            vec![(s1, 0), (s1, 1)],
            "one task, two insertion points: before and after"
        );
    }

    #[test]
    fn the_slot_walk_order_is_stack_canonical_top_to_bottom() {
        let (mut state, first, _) = two_board_fixture(2, 0);
        let [s0, s1] = first[..] else { unreachable!() };
        push_task(&mut state, 0x100, s0, 0);
        push_task(&mut state, 0x101, s0, 1);
        push_task(&mut state, 0x102, s1, 0);
        assert_eq!(
            move_slots(&state),
            vec![(s0, 0), (s0, 1), (s0, 2), (s1, 0), (s1, 1),],
            "stacks in ring order, gaps 0..=len within each"
        );
    }

    proptest! {
        /// `stacks_in_board` equals the reference `(order, id)` sort of
        /// the board's live stacks (test-side model recomputation).
        #[test]
        fn stacks_in_board_matches_reference_sort(orders in prop::collection::vec(0i64..5, 1..6)) {
            let b1 = BoardId::from_uuid(uuid::Uuid::from_u128(0x01));
            let b2 = BoardId::from_uuid(uuid::Uuid::from_u128(0x02));
            let mut state = AppState::default();
            state.boards.insert(b1, board(b1));
            let mut ids = Vec::new();
            for (i, order) in orders.iter().enumerate() {
                let s = stack(
                    0x30 + u128::try_from(i).unwrap(),
                    b1,
                    *order,
                );
                ids.push((s.id, *order));
                state.stacks.insert(s.id, s);
                if i == 0 {
                    let other = stack(0x20, b2, 0);
                    state.stacks.insert(other.id, other);
                }
            }
        let mut expected: Vec<(i64, StackId)> =
            ids.into_iter().map(|(id, order)| (order, id)).collect();
        expected.sort();
        let got: Vec<(i64, StackId)> = stacks_in_board(&state, b1)
            .into_iter()
            .map(|s| (s.order, s.id))
            .collect();
        prop_assert_eq!(got, expected);
        }
    }
}
