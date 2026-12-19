// SPDX-License-Identifier: AGPL-3.0-only

//! The habit target-board reassign journeys (#1766, chunk 4 — the
//! Board row in the habit edit form): step-ID-nominated evidence for
//! `.artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md`
//! §8 (US-1…US-4's GUI steps; US-3/S3 is the CLI's, chunk 5's W-6).
//! Typed/structural assertions only — the board-name mapping is the
//! Tier-1 projection's (`presentation::habit_edit_board_projection`
//! tests); the kiosk posture needs no journey (the editor is
//! structurally unmountable on kiosk, `adapter/interpret.rs` — the
//! existing kiosk refusal journeys pin it unmodified).

use crate::support;

use slint::{ComponentHandle as _, Model as _};
use support::driver::JourneyDriver as _;
use support::fixture;

use crate::journeys_support::weekly_habit_on;
use taskboard_domain::{AppState, BoardId, StateCommand};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::{
    DropdownConsumer, DropdownFacts, HabitBoardCurrentStatus, UiSettings, View,
};

fn pinned_settings() -> UiSettings {
    UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    }
}

/// The multi-board seed: the shared `two_board_state_pinned()` fixture
/// (boards A and B live, canonical order) plus the habit on board A.
/// Returns `(state, board_a, board_b, board_b_index)` — the picker
/// index board B's row answers (no Inbox row in this picker).
fn two_board_with_habit() -> (AppState, BoardId, BoardId, i32) {
    let (mut state, board_a, board_b, board_b_capture_idx) =
        crate::journeys_support::two_board_state_pinned();
    weekly_habit_on(&mut state, board_a);
    (state, board_a, board_b, board_b_capture_idx - 1)
}

/// Archives the named board in the seed (the sync fold's arrival —
/// the `us52_s3` replace pattern's mutation half).
fn with_board_archived(mut initial: AppState, board: BoardId) -> AppState {
    if let Some(row) = initial.boards.get_mut(&board) {
        row.archived = true;
    }
    initial
}

/// The archived-current seed (US-3/S2): the habit's board A archived
/// and a third live board C added, so two boards stay live. The habit
/// is invisible on Today once its board archives (the row source
/// aggregates live boards only), so the reachable channel is the
/// `us52_s3` replace pattern: the journey opens the editor over the
/// live habit first and `replace_state`s this state in.
fn archived_current_twin(initial: AppState, board_a: BoardId) -> AppState {
    let mut twin = with_board_archived(initial, board_a);
    let board_c = BoardId::from_uuid(uuid::Uuid::from_u128(0xB3A1_0003));
    let mut third = twin.boards[&board_a].clone();
    third.id = board_c;
    third.archived = false;
    "Gamma Board".clone_into(&mut third.title);
    twin.boards.insert(board_c, third);
    twin
}

/// Opens the habit editor over the fixture habit (the row-activation
/// focus fact + the typed opener — the `us5_s2` channel).
fn open_habit_editor(h: &mut support::harness::Harness) {
    h.driver.advance_time(0);
    let window = h.handle.window();
    window.invoke_habits_row_activated(0);
    h.driver.advance_time(0);
    h.handle.dispatch_action(ActionId::HabitEdit);
    h.driver.advance_time(0);
    assert_eq!(window.get_current_view(), View::TaskDetail);
}

/// The move-save arm the atomic-save journeys share (`us1_s4` /
/// `us4_s1` — the Sonar new-code dedupe, one helper many arms):
/// stages the board pick plus a 07:30 anchor-time edit, then saves.
/// The assertions stay per-test (one behavior, one test).
fn save_pick_with_time_edit(h: &mut support::harness::Harness, board_b_idx: i32) {
    let window = h.handle.window();
    window.invoke_habit_edit_board_picked(board_b_idx);
    window.invoke_habit_time_edited("07:30".into());
    h.driver.advance_time(0);
    window.invoke_habit_save_clicked();
    h.driver.advance_time(0);
}

/// `us1_s1` (W-3/W-4, US-1/S1): the editor opens with the habit's
/// current board selected — the picker mounts (desktop multi-board),
/// the rows carry the live count, the selected index names the
/// current board, and opening dispatched nothing.
#[test]
fn us1_s1_editor_opens_with_current_board_selected() {
    let (state, board_a, _b, _b_idx) = two_board_with_habit();
    // The current board's row index is its canonical `live_boards`
    // position — computed, never assumed (the fixture's board uuids
    // order B before A).
    let board_a_idx = taskboard_domain::order::live_boards(&state)
        .iter()
        .position(|b| b.id == board_a);
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();

        assert!(window.get_habit_board_picker_mounted());
        assert_eq!(window.get_habit_board_rows().row_count(), 2);
        let board_a_idx =
            i32::try_from(board_a_idx.expect("the current board is live")).expect("fits i32");
        assert_eq!(window.get_habit_board_index(), board_a_idx);
        assert!(
            h.engine.drain().is_empty(),
            "opening the editor dispatches nothing"
        );
    });
}

/// `us1_s2` (W-5, US-1/S2): the row lists LIVE boards only (R-4's
/// typed half — an archived board is absent from the pushed rows) and
/// the dropdown opens through the field's accessible default action,
/// with `DropdownFacts` naming the new consumer.
#[test]
fn us1_s2_board_row_lists_live_boards() {
    let (mut state, board_a, _b, _b_idx) = two_board_with_habit();
    let archived = BoardId::from_uuid(uuid::Uuid::from_u128(0xB3A1_0004));
    let mut dead = state.boards[&board_a].clone();
    dead.id = archived;
    "Archived Board".clone_into(&mut dead.title);
    dead.archived = true;
    state.boards.insert(archived, dead);
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();

        assert_eq!(
            window.get_habit_board_rows().row_count(),
            2,
            "the archived board is not offered (R-4)"
        );

        // The a11y default action needs the field on-screen: the
        // editor mounts at the driver default (1024x640), where the
        // tail row sits below the scroll fold — the viewport opens to
        // the same window shape the operator renders review.
        h.driver.set_window_size(1000, 900);
        h.driver.advance_time(0);
        h.driver.click_by_label("Habit board");
        h.driver.advance_time(0);
        let facts = window.global::<DropdownFacts>();
        assert!(facts.get_open(), "the a11y default action opens the flyout");
        assert_eq!(facts.get_consumer(), DropdownConsumer::HabitEditBoard);
    });
}

/// `us1_s3` (W-1, US-1/S3): a pick stages without dispatching — the
/// getters move to the pick, the engine sees nothing, and a stale
/// out-of-range index is absorbed (the create twin's law).
#[test]
fn us1_s3_pick_stages_without_dispatch() {
    let (state, _a, _b, board_b_idx) = two_board_with_habit();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();

        window.invoke_habit_edit_board_picked(board_b_idx);
        h.driver.advance_time(0);
        assert_eq!(
            window.get_habit_board_index(),
            board_b_idx,
            "the staged pick selects its row"
        );
        assert!(
            h.engine.drain().is_empty(),
            "a pick stages — it never dispatches"
        );

        window.invoke_habit_edit_board_picked(99);
        h.driver.advance_time(0);
        assert_eq!(
            window.get_habit_board_index(),
            board_b_idx,
            "a stale out-of-range index is absorbed"
        );
        assert_eq!(h.engine.drain(), [] as [StateCommand; 0]);
    });
}

/// `us1_s4` (W-2, US-1/S4): pick + a field edit in one save routes ONE
/// sparse `UpdateHabit` — the board leg rides with the other staged
/// edit, the untouched legs stay `None` (the atomic-save law's UI
/// half; the order-append semantics are chunk 1's domain tests — this
/// journey asserts the routed command, never engine outcomes).
#[test]
fn us1_s4_save_moves_habit_and_appends_order() {
    let (state, _a, board_b, board_b_idx) = two_board_with_habit();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);

        save_pick_with_time_edit(h, board_b_idx);

        let anchor_time = chrono::NaiveTime::from_hms_opt(7, 30, 0).unwrap();
        match h.engine.drain().as_slice() {
            [StateCommand::UpdateHabit { changes, .. }] => {
                assert_eq!(changes.board, Some(board_b));
                assert_eq!(changes.anchor_time, Some(Some(anchor_time)));
                assert_eq!(changes.title, None);
                assert_eq!(changes.description, None);
                assert_eq!(changes.target, None);
                assert_eq!(changes.anchor_day, None);
                assert_eq!(changes.scheduled_days, None);
                assert_eq!(changes.reminder, None);
            }
            other => panic!("the save routes one sparse UpdateHabit, got {other:?}"),
        }
        assert_eq!(
            h.handle.window().get_current_view(),
            View::Today,
            "the editor closes on save (the origin-return grammar)"
        );
    });
}

/// `us1_s5` (W-2's reconciliation, US-1 AC-3 — the #1314 law): a
/// staged pick whose board is archived between the pick and the save
/// silently withdraws — the board leg drops, the other staged edits
/// save, and the row re-derives to the current board (one live board
/// left: the picker unmounts, the read-only posture takes over).
#[test]
fn us1_s5_stale_pick_dropped_other_edits_survive() {
    let (state, _a, board_b, board_b_idx) = two_board_with_habit();
    // The STAGED board archives under the open editor — the pick dies,
    // the habit's own board stays live (one live board left).
    let replaced = with_board_archived(state.clone(), board_b);
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();

        window.invoke_habit_edit_board_picked(board_b_idx);
        window.invoke_habit_time_edited("07:30".into());
        h.driver.advance_time(0);

        // Board B archives under the open editor (the us52_s3 replace
        // pattern — the sync fold's arrival). The W-3b display-side
        // self-heal fires on the replace's pass: the dead pick resets
        // and the row re-derives to the current board BEFORE the save.
        h.engine.replace_state(replaced, &h.handle);
        h.driver.advance_time(0);
        assert!(
            !window.get_habit_board_picker_mounted(),
            "one live board left — the read-only posture takes over"
        );
        assert!(
            !window.get_habit_board_label().is_empty(),
            "the label re-derives to the current board (structural; the mapping is Tier 1's)"
        );

        window.invoke_habit_save_clicked();
        h.driver.advance_time(0);

        let anchor_time = chrono::NaiveTime::from_hms_opt(7, 30, 0).unwrap();
        match h.engine.drain().as_slice() {
            [StateCommand::UpdateHabit { changes, .. }] => {
                assert_eq!(
                    changes.board, None,
                    "the dead pick withdraws — the board leg drops"
                );
                assert_eq!(
                    changes.anchor_time,
                    Some(Some(anchor_time)),
                    "the other staged edits survive"
                );
            }
            other => panic!("the save routes one reconciled UpdateHabit, got {other:?}"),
        }
    });
}

/// `us2_s1` (W-4, US-2/S1): the staging precondition as its own typed
/// fact — a pick lands in the draft mirrors without any command.
#[test]
fn us2_s1_stage_never_dispatches() {
    let (state, _a, _b, board_b_idx) = two_board_with_habit();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();

        window.invoke_habit_edit_board_picked(board_b_idx);
        h.driver.advance_time(0);

        assert_eq!(window.get_habit_board_index(), board_b_idx);
        assert!(window.get_habit_board_picker_mounted());
        assert_eq!(h.engine.drain(), [] as [StateCommand; 0]);
    });
}

/// `us2_s2` (W-7, US-2/S2): cancel discards the staged pick with ZERO
/// commands and closes the open flyout (the W-3b no-draft reset's
/// observable) — the #1780 funnel's law over the new leg (raw-Escape
/// parity is enrolled in `modal_dismiss_reachability.rs`).
#[test]
fn us2_s2_cancel_discards_zero_commands() {
    let (state, _a, _b, board_b_idx) = two_board_with_habit();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();

        window.invoke_habit_edit_board_picked(board_b_idx);
        h.driver.advance_time(0);

        // Open the flyout directly (the facts seam — the us52_s3
        // close-law leg's channel).
        let facts = window.global::<DropdownFacts>();
        facts.set_consumer(DropdownConsumer::HabitEditBoard);
        facts.set_open(true);
        h.driver.advance_time(0);

        window.invoke_habit_editor_cancelled();
        h.driver.advance_time(0);

        assert_eq!(
            window.get_current_view(),
            View::Today,
            "cancel closes to the recorded origin"
        );
        assert!(
            h.engine.drain().is_empty(),
            "cancel discards: zero commands over the board leg"
        );
        assert!(!facts.get_open(), "the flyout closes with the draft");
    });
}

/// `us3_s1` (W-3, US-3/S1): the single-board read-only posture — the
/// picker unmounts (zero rows), and a save attempt with nothing staged
/// dispatches nothing (the empty-changeset gate; the only reachable
/// "no board change" oracle).
#[test]
fn us3_s1_single_board_renders_read_only_label() {
    let (_fx, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    weekly_habit_on(&mut state, board);
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();

        assert!(
            !window.get_habit_board_picker_mounted(),
            "one live board — no dropdown (US-3/S1)"
        );
        assert_eq!(
            window.get_habit_board_rows().row_count(),
            0,
            "the read-only posture is the disabled field with zero rows"
        );
        assert!(
            !window.get_habit_board_label().is_empty(),
            "the row names the current board (structural; the mapping is Tier 1's)"
        );

        window.invoke_habit_save_clicked();
        h.driver.advance_time(0);
        assert!(
            h.engine.drain().is_empty(),
            "nothing staged — no board change (or anything else) dispatches"
        );
        assert_eq!(window.get_current_view(), View::TaskDetail);
    });
}

/// `us3_s2` (W-3, US-3/S2): the archived-current posture — the picker
/// mounts with the live two, NO row is selected (an index-0 fallback
/// would highlight a wrong board), and saving without a pick leaves
/// the board untouched (the untouched leg).
#[test]
fn us3_s2_archived_current_shown_read_only_until_picked() {
    let (state, board_a, _b, _b_idx) = two_board_with_habit();
    let replaced = archived_current_twin(state.clone(), board_a);
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();

        // Board A archives under the open editor; board C joins live.
        h.engine.replace_state(replaced, &h.handle);
        h.driver.advance_time(0);

        assert!(window.get_habit_board_picker_mounted());
        let rows = window.get_habit_board_rows();
        assert_eq!(rows.row_count(), 2, "the live two offer");
        for i in 0..rows.row_count() {
            let row = rows.row_data(i).expect("row");
            assert!(
                !row.selected,
                "no live row is selected — the archived current board holds nothing"
            );
        }
        assert!(
            !window.get_habit_board_label().is_empty(),
            "the row names the archived board (structural; the mapping is Tier 1's)"
        );

        window.invoke_habit_save_clicked();
        h.driver.advance_time(0);
        assert!(
            h.engine.drain().is_empty(),
            "nothing staged — the board stays as-is"
        );
        assert_eq!(window.get_current_view(), View::TaskDetail);
    });
}

/// `us4_s1` (W-2, US-4/S1): a move mixed with a field edit is ONE
/// command carrying both legs — the one-command-one-undo-step law's
/// UI half (the journal atomicity is chunk 1's
/// `update_habit_board_atomic_with_field_edits`; cited, not duplicated).
#[test]
fn us4_s1_move_is_one_atomic_undo_step() {
    let (state, _a, _b, board_b_idx) = two_board_with_habit();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);

        save_pick_with_time_edit(h, board_b_idx);

        let cmds = h.engine.drain();
        assert_eq!(cmds.len(), 1, "one save, one command, one undo step");
        assert!(matches!(
            &cmds[0],
            StateCommand::UpdateHabit { changes, .. }
                if changes.board.is_some() && changes.anchor_time.is_some()
        ));
    });
}

/// `us4_s2` (W-8, US-4/S2): the global undo routes `StateCommand::Undo`
/// over the move (the W-8 routing pin; the restore semantics stay
/// chunk 1's `undo_of_a_move_restores_board_and_order` — cited, not
/// duplicated).
#[test]
fn us4_s2_undo_restores_board_and_order() {
    let (state, _a, _b, board_b_idx) = two_board_with_habit();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();
        window.invoke_habit_edit_board_picked(board_b_idx);
        window.invoke_habit_save_clicked();
        h.driver.advance_time(0);
        assert_eq!(h.engine.drain().len(), 1, "the move save precedes");

        h.handle.dispatch_action(ActionId::AppUndo);
        h.driver.advance_time(0);
        let cmds = h.engine.drain();
        assert_eq!(cmds.len(), 1);
        assert!(matches!(cmds[0], StateCommand::Undo));
    });
}

/// The Decision 26.1 rescue seed (#1968): the habit's board A archived
/// with exactly ONE live board (B) left — the exact state the old
/// `options.len() > 1` law refused to offer a move from.
fn rescue_state(board_a: BoardId, state: AppState) -> AppState {
    with_board_archived(state, board_a)
}

/// `us1_s3` (W-1, the wave UX plan's US-1/S3 — Decision 26.1, #1968):
/// the rescue posture offers the dropdown and a pick stages — the row
/// lists ONLY the live alternative (R-2; the archived current board is
/// no option and holds no row), the typed archived flag rides the
/// closed field and clears once the staged live pick names it, and
/// the pick dispatches nothing.
#[test]
fn us1_s3_pick_stages_the_draft() {
    let (state, board_a, _b, _b_idx) = two_board_with_habit();
    let replaced = rescue_state(board_a, state.clone());
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();

        // Board A archives under the open editor; board B stays live
        // (the us52_s3 replace channel — the habit renders nowhere on
        // an archived board, so the editor opens over the live state).
        h.engine.replace_state(replaced, &h.handle);
        h.driver.advance_time(0);

        assert!(
            window.get_habit_board_picker_mounted(),
            "one live board the habit is not in — the dropdown offers (the ruled rule)"
        );
        let rows = window.get_habit_board_rows();
        assert_eq!(
            rows.row_count(),
            1,
            "only the live alternative lists (R-2 — the archived current board is no option)"
        );
        assert!(
            !rows.row_data(0).expect("row").selected,
            "the archived current board holds no row"
        );
        assert_eq!(
            window.get_habit_board_current_status(),
            HabitBoardCurrentStatus::Archived,
            "the closed field carries the archived status (the suffix's typed half)"
        );
        assert!(
            !window.get_habit_board_label().is_empty(),
            "the field names the current board (structural; the mapping is Tier 1's)"
        );

        window.invoke_habit_edit_board_picked(0);
        h.driver.advance_time(0);
        assert_eq!(
            window.get_habit_board_index(),
            0,
            "the staged pick selects the live alternative"
        );
        assert_eq!(
            window.get_habit_board_current_status(),
            HabitBoardCurrentStatus::Live,
            "the staged live pick names the field — the status suffix drops"
        );
        assert!(
            h.engine.drain().is_empty(),
            "a pick stages — it never dispatches"
        );
    });
}

/// `us1_s4` (W-2's journey row, the wave UX plan's US-1/S4 — Decision
/// 26.1, #1968): picking the single live alternative and saving routes
/// ONE sparse `UpdateHabit` carrying the board leg — the habit is
/// re-homed off the dead board and the editor closes.
#[test]
fn us1_s4_save_re_homes_via_update_habit() {
    let (state, board_a, board_b, _b_idx) = two_board_with_habit();
    let replaced = rescue_state(board_a, state.clone());
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        open_habit_editor(h);
        let window = h.handle.window();

        h.engine.replace_state(replaced, &h.handle);
        h.driver.advance_time(0);

        window.invoke_habit_edit_board_picked(0);
        window.invoke_habit_save_clicked();
        h.driver.advance_time(0);

        match h.engine.drain().as_slice() {
            [StateCommand::UpdateHabit { changes, .. }] => {
                assert_eq!(
                    changes.board,
                    Some(board_b),
                    "the save re-homes onto the picked live board"
                );
                assert_eq!(changes.title, None, "the other legs stay untouched");
                assert_eq!(changes.anchor_time, None);
                assert_eq!(changes.description, None);
                assert_eq!(changes.target, None);
                assert_eq!(changes.anchor_day, None);
                assert_eq!(changes.scheduled_days, None);
                assert_eq!(changes.reminder, None);
            }
            other => panic!("the save routes one sparse UpdateHabit, got {other:?}"),
        }
        assert_eq!(
            window.get_current_view(),
            View::Today,
            "the editor closes on save (the origin-return grammar)"
        );
    });
}
