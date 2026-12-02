// SPDX-License-Identifier: AGPL-3.0-only

//! Round-2 action roundup, lifecycle/delete/kiosk-delete, stack move/rename/commit, task-view stop-inventory walk, insert engagement, scroll actions, and menu curation journeys.

use crate::journeys_support::{
    click_field_centre, current_view, keyboard, local_midnight, press_preset,
};
use crate::support;
use chrono::TimeDelta;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::{StateCommand, TaskId};
use taskboard_ui_slint::actions::{ActionId, ContextId};
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{UiSettings, View};

// ---- round 2 (D16–D21): the action round-up journeys --------------------

fn menu_rows(harness: &Harness) -> Vec<taskboard_ui_slint::MenuEntryModel> {
    let entries = keyboard(harness).get_menu_entries();
    (0..entries.row_count())
        .map(|i| entries.row_data(i).expect("row"))
        .collect()
}

fn menu_actions(harness: &Harness) -> Vec<String> {
    menu_rows(harness)
        .into_iter()
        .map(|r| r.action.to_string())
        .collect()
}

/// The dispatch (c) contract, journey-level: every preset's move flow
/// cancels through Escape with zero commands drained; emacs' board-view
/// C-g is the cancel alternate (and inert outside a move), and its
/// `Ctrl+g Ctrl+/` sequence still resolves over the task-detail chain
/// (the resolver-level pin's echo at the window boundary).
#[test]
fn move_cancel_routes_through_escape_and_emacs_c_g() {
    for (preset, name) in [
        (taskboard_ui_slint::keymap::Preset::Standard, "standard"),
        (taskboard_ui_slint::keymap::Preset::Emacs, "emacs"),
        (taskboard_ui_slint::keymap::Preset::Vi, "vi"),
    ] {
        let (fixture, state) = fixture::golden_state();
        support::harness::run_journey_with_settings(
            state,
            UiSettings {
                keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
                keymap_preset: preset,
                ..UiSettings::default()
            },
            move |harness| {
                harness.handle.window().invoke_board_task_clicked(0, 0);
                press_preset(&mut *harness, preset, ActionId::TaskMove);
                assert!(
                    harness.handle.window().get_flow_hint_model().visible,
                    "{name}: the move flow is visible"
                );
                assert!(
                    harness.handle.window().get_board_model().move_target >= 0,
                    "{name}: the move target highlights"
                );
                harness.stroke(parse("Escape").expect("Escape"));
                assert!(
                    !harness.handle.window().get_flow_hint_model().visible,
                    "{name}: Escape ends the flow"
                );
                harness.assert_commands(&[]);

                // Extra pin (emacs): the board-view C-g is inert
                // outside a move and cancels inside one.
                if preset == taskboard_ui_slint::keymap::Preset::Emacs {
                    harness.stroke(parse("Ctrl+g").expect("Ctrl+g"));
                    harness.assert_commands(&[]);
                    press_preset(&mut *harness, preset, ActionId::TaskMove);
                    harness.stroke(parse("Ctrl+g").expect("Ctrl+g"));
                    assert!(
                        !harness.handle.window().get_flow_hint_model().visible,
                        "the lone C-g cancels the move"
                    );
                    harness.assert_commands(&[]);
                }
                let _ = fixture;
            },
        );
    }
}

/// Round-3 D28 — the emacs double-C-g convention, end to end: from
/// the today chain (where the lone C-g never resolves), a live move
/// flow is cancelled by `C-g C-g` — the first C-g parks as the
/// pending prefix (the status signal), the second dispatches the
/// cancel; nothing moves and the flow is gone.
#[test]
fn emacs_double_c_g_cancels_from_the_today_chain() {
    let (_fixture, state, _walked) = fixture::today_overdue_state();
    let preset = taskboard_ui_slint::keymap::Preset::Emacs;
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
            keymap_preset: preset,
            ..UiSettings::default()
        },
        move |harness| {
            harness.stroke(parse("Ctrl+T").expect("Ctrl+T"));
            press_preset(&mut *harness, preset, ActionId::NavFocusDown); // seed a today row
            press_preset(&mut *harness, preset, ActionId::TaskMove);
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_flow_hint_model().visible,
                "the move flow armed"
            );

            // The convention: the first C-g parks (the prefix-abort
            // status signal rides the pending feedback), the second
            // cancels.
            harness.stroke(parse("Ctrl+g").expect("Ctrl+g"));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_flow_hint_model().visible,
                "the lone C-g is only a pending prefix here"
            );
            harness.stroke(parse("Ctrl+g").expect("Ctrl+g"));
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_flow_hint_model().visible,
                "C-g C-g cancelled the move"
            );
            harness.assert_commands(&[]);
        },
    );
}

/// The dispatch (d) contract: the stack walk wraps at both ends and
/// lands focus on the new stack's first task.
#[test]
fn the_stack_walk_wraps_at_both_ends() {
    let (fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // Select the last stack first (the wrap-back check needs a
        // real end): the header click is the established seam.
        harness.handle.window().invoke_board_header_activated(1);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            1,
            "the header click selected stack b"
        );
        harness.press(ActionId::StackNext);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            0,
            "next at the last stack wraps to the first"
        );
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 0)),
            "focus lands on the wrapped stack's first task"
        );
        harness.press(ActionId::StackPrev);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            1,
            "previous from the first stack wraps to the last"
        );
        harness.assert_commands(&[]);
        let _ = fixture;
    });
}

/// The dispatch (e)/(f) contract: board create via the keyboard and
/// via the board-bar menu click ≡ key; board delete and stack delete
/// drain the exact typed commands; reopen routes the inverted done
/// flag and is a no-op dispatch on an open task.
#[test]
fn the_lifecycle_verbs_drain_their_exact_commands() {
    let (fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // Board create via the keyboard binding.
        harness.press(ActionId::BoardCreate);
        assert!(
            harness.handle.window().get_board_create_open(),
            "the board field opened"
        );
        harness.type_text("second");
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[StateCommand::CreateBoard {
            title: "second".to_owned(),
            color: taskboard_domain::Color::new(taskboard_domain::entities::DEFAULT_BOARD_COLOR),
        }]);
        harness.engine.settle(&harness.handle);

        // Stack delete via the keyboard binding (UX R-2 D-2):
        // the first stroke arms — the armed fact holds, zero
        // commands; the repeat stroke commits the exact verb.
        harness.press(ActionId::StackDelete);
        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_board_model().delete_armed_stack >= 0,
            "the armed strip fact holds after the arm stroke"
        );
        harness.press(ActionId::StackDelete);
        harness.assert_commands(&[StateCommand::DeleteStack {
            id: fixture.stack_a,
        }]);
        harness.engine.settle(&harness.handle);

        // Reopen: focus a card, complete it, then invert it.
        harness.handle.window().invoke_board_task_clicked(0, 1);
        harness.driver.advance_time(0);
        harness.press(ActionId::TaskComplete);
        harness.assert_commands(&[StateCommand::SetTaskDone {
            id: fixture.task1,
            done: true,
        }]);
        harness.engine.settle(&harness.handle);
        harness.press(ActionId::TaskReopen);
        harness.assert_commands(&[StateCommand::SetTaskDone {
            id: fixture.task1,
            done: false,
        }]);
        harness.engine.settle(&harness.handle);
        // An open task absorbs the verb (NoTarget at the router).
        harness.press(ActionId::TaskReopen);
        harness.assert_commands(&[]);

        // Board delete via the keyboard binding (UX R-2 D-2):
        // the arm stroke dispatches nothing; the repeat commits
        // the exact verb (matched structurally — the fixture does
        // not expose the board id).
        harness.press(ActionId::BoardDelete);
        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_board_delete_armed(),
            "the board strip fact holds after the arm stroke"
        );
        harness.press(ActionId::BoardDelete);
        let drained = harness.engine.drain();
        assert_eq!(drained.len(), 1);
        assert!(
            matches!(drained[0], StateCommand::DeleteBoard { .. }),
            "board.delete drains DeleteBoard"
        );
    });
}

/// UX R-2 D-2 (D-7 T4, #784): the armed strip's Confirm click commits
/// the exact verb the keyboard twin would — click ≡ key at every
/// step (the context-menu delete row routes the same `ActionId` the
/// keymap stroke routes, so the arm via the stroke is the same
/// journey the menu row drives). The arm stroke mounts the strip in
/// the armed column; the driver invokes its Confirm affordance.
#[test]
fn us5_s2_menu_delete_row_arms_and_confirm_click_commits() {
    let (fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // The arm stroke: the armed fact holds, zero commands.
        harness.press(ActionId::StackDelete);
        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_board_model().delete_armed_stack >= 0,
            "the armed strip fact holds"
        );
        // The strip's Confirm affordance routes the exact verb.
        let confirm = harness
            .driver
            .find_by_label("Confirm delete stack")
            .expect("the armed strip mounts at the subject");
        confirm.invoke_default_action();
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::DeleteStack {
            id: fixture.stack_a,
        }]);
        harness.engine.settle(&harness.handle);
    });
}

/// UX R-2 D-2 (D-7 T5, #784): the two-step invoke — the second
/// stroke commits; Escape first cancels and nothing dispatches ever.
#[test]
fn us5_s3_repeat_stroke_confirms_and_escape_cancels() {
    let (fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // Arm, then Escape: the disarm, nothing dispatched.
        harness.press(ActionId::StackDelete);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_board_model().delete_armed_stack < 0,
            "Escape disarms the strip"
        );
        // Arm again, the repeat stroke commits the exact verb.
        harness.press(ActionId::StackDelete);
        harness.press(ActionId::StackDelete);
        harness.assert_commands(&[StateCommand::DeleteStack {
            id: fixture.stack_a,
        }]);
        harness.engine.settle(&harness.handle);
    });
}

/// UX R-2 D-2 (D-7 T6, #784): the kiosk delete stage is
/// visible-gated, not absent — the arm yields the armed fact on
/// kiosk exactly as on desktop (the confirmation rides the delete
/// verbs' existing reachability; no capability change either way).
#[test]
fn the_kiosk_delete_stage_is_visible_gated_not_absent() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut kiosk = Harness::mount_with_settings(
                SlintDriver::default(),
                state.clone(),
                taskboard_ui_slint::UiSettings {
                    kiosk: true,
                    ..taskboard_ui_slint::UiSettings::default()
                },
            );
            kiosk.press(ActionId::StackDelete);
            kiosk.assert_commands(&[]);
            assert!(
                kiosk.handle.window().get_board_model().delete_armed_stack >= 0,
                "the kiosk arm yields the armed fact (visible-gated, not absent)"
            );
            // Desktop parity: the same arm mounts the same fact.
            let mut desktop = Harness::mount(SlintDriver::default(), state);
            desktop.press(ActionId::StackDelete);
            desktop.assert_commands(&[]);
            assert!(
                desktop.handle.window().get_board_model().delete_armed_stack >= 0,
                "the desktop arm yields the armed fact"
            );
        },
    );
}

/// The operator's Dvorak-International role-theft report (issue
/// #855, 2026-11-18; the keymap-parity plan US-2 AC-2 made
/// directional): a bare Alt+, — Alt held, Shift NOT held — dispatches
/// nothing (the pre-fix symmetric partner map let it steal the
/// begin/end moves), while the genuinely-shifted press (the layout's
/// base-glyph path: the `,` glyph with Alt+Shift held) fires the
/// first-item jump, and its `.` mirror fires the last-item jump.
/// Typed outcomes on the headless driver over the emacs preset (the
/// preset whose rows bind `Alt+<` / `Alt+>` — the standard preset
/// binds the Ctrl+Home/Ctrl+End pair).
#[test]
fn the_punctuation_partner_matches_only_the_held_shift() {
    let (_fixture, state) = fixture::golden_state();
    let settings = taskboard_ui_slint::UiSettings {
        keymap: taskboard_ui_slint::keymap::build(&taskboard_ui_slint::keymap::RawKeymap {
            preset: taskboard_ui_slint::keymap::Preset::Emacs,
            overrides: std::collections::BTreeMap::default(),
        })
        .keymap,
        ..taskboard_ui_slint::UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        assert_eq!(
            harness.emphasized_card(),
            None,
            "the board mounts unemphasized"
        );
        // The theft: a bare Alt+, (no Shift) must do nothing at all.
        let bare = taskboard_ui_slint::keymap::Stroke::from_event(',', false, true, false, false)
            .expect("the bare event converts");
        harness.stroke(bare);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.emphasized_card(),
            None,
            "a bare Alt+, dispatches nothing"
        );
        harness.assert_commands(&[]);
        // The operator's shifted press: the `,` glyph under
        // Alt+Shift — the begin move.
        let shifted = taskboard_ui_slint::keymap::Stroke::from_event(',', false, true, true, false)
            .expect("the shifted event converts");
        harness.stroke(shifted);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 0)),
            "Alt+Shift+, lands on the reading order's first card (the M-< route)"
        );
        // The `.` mirror under Alt+Shift — the end move.
        let shifted_end =
            taskboard_ui_slint::keymap::Stroke::from_event('.', false, true, true, false)
                .expect("the shifted event converts");
        harness.stroke(shifted_end);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.emphasized_card(),
            Some((1, 0)),
            "Alt+Shift+. lands on the reading order's last card (the M-> route)"
        );
    });
}

/// The dispatch (g) contract: the first/last jumps land on the far
/// ends of the reading order and are idempotent at the target.
#[test]
fn the_first_last_jumps_land_on_the_far_ends_and_stay() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavLastItem);
        assert_eq!(
            harness.emphasized_card(),
            Some((1, 0)),
            "last lands on the reading order's end"
        );
        harness.press(ActionId::NavLastItem);
        assert_eq!(
            harness.emphasized_card(),
            Some((1, 0)),
            "repeating last is a stay"
        );
        harness.press(ActionId::NavFirstItem);
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 0)),
            "first lands on the reading order's start"
        );
        harness.assert_commands(&[]);
    });
}

/// The stack-move flow: begin highlights the moving stack's slot,
/// cycling wraps over the insertion slots, confirm drains the exact
/// re-normalization set, and Escape mid-flow drains nothing.
#[test]
fn the_stack_move_flow_cycles_and_confirms_minimally() {
    let (fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // Move stack a (selected, slot 0) after stack b (slot 1):
        // highlight the insertion point, confirm, drain the set.
        harness.handle.window().invoke_board_header_activated(0);
        harness.press(ActionId::StackMove);
        assert_eq!(
            harness.handle.window().get_board_model().move_target,
            0,
            "the flow highlights the moving stack's own slot"
        );
        harness.stroke(parse("Down").expect("Down"));
        assert_eq!(
            harness.handle.window().get_board_model().move_target,
            1,
            "the insertion point follows the cycle"
        );
        harness.stroke(parse("Escape").expect("Escape"));
        harness.assert_commands(&[]);
        harness.press(ActionId::StackMove);
        // Two Downs: slot 2 of 0..=2 = "append after the last
        // stack"; the highlight clamps to the last stack.
        harness.stroke(parse("Down").expect("Down"));
        harness.stroke(parse("Down").expect("Down"));
        assert_eq!(
            harness.handle.window().get_board_model().move_target,
            1,
            "the append slot highlights the last stack"
        );
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[
            StateCommand::MoveStack {
                id: fixture.stack_b,
                order: 0,
            },
            StateCommand::MoveStack {
                id: fixture.stack_a,
                order: 1,
            },
        ]);
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            1,
            "stack a now renders at position 1"
        );

        // An in-place confirm dispatches nothing.
        harness.press(ActionId::StackMove);
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[]);
    });
}

/// The dispatch (h) contract: right-clicking a stack header opens the
/// pointer-anchored menu with exactly the stack context's ids, every
/// bound row hinted, and an invocation routes against the clicked
/// object (Widen stack steps the width request).
#[test]
fn the_header_right_click_opens_the_stack_menu_and_routes() {
    let (fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness
            .handle
            .window()
            .invoke_board_header_context_requested(1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());
        assert!(keyboard(&*harness).get_menu_pointer_anchored());
        let rows = menu_rows(&*harness);
        assert!(rows.iter().all(|r| !r.submenu), "flat: no parents");
        assert!(
            !menu_actions(&*harness).contains(&"app.exit".to_owned()),
            "no Quit"
        );
        for action in [
            "task.create",
            "stack.move",
            "stack.rename",
            "stack.wider",
            "stack.narrower",
            "stack.delete",
        ] {
            assert!(
                menu_actions(&*harness).contains(&action.to_owned()),
                "the stack menu offers {action}"
            );
        }
        for row in &rows {
            let keymap = UiSettings::default().keymap;
            if let Some(id) = taskboard_ui_slint::actions::ActionId::from_id(row.action.as_str()) {
                let bound = keymap
                    .first_binding_display(
                        id,
                        &[
                            taskboard_ui_slint::actions::ContextId::Board,
                            taskboard_ui_slint::actions::ContextId::Global,
                        ],
                    )
                    .is_some();
                if bound {
                    assert!(row.hint.row_count() > 0, "{} renders a hint", row.action);
                }
            }
        }

        // Invoking Widen stack routes the width verb (no command,
        // a width request over the request lane).
        harness.driver.click_by_label("Widen stack");
        harness.assert_commands(&[]);
        let requests = harness.drain_requests();
        assert!(
            requests.iter().any(|r| matches!(
                r,
                taskboard_ui_slint::requests::UiRequest::StackWidthsChanged { .. }
            )),
            "the width verb stepped the persist request"
        );
        assert!(!keyboard(&*harness).get_menu_open());
        // The clicked stack was selected first: the moved selection
        // addresses stack b on the next verb.
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            1,
            "right-click selected the clicked column"
        );
        let _ = fixture;
    });
}

/// Right-clicking a board-bar segment selects that board and opens
/// the board context menu (the recorded heavier-than-card semantics).
#[test]
fn the_segment_right_click_selects_and_opens_the_board_menu() {
    let (_fixture, state) = fixture::two_board_state();
    support::harness::run_journey(state, move |harness| {
        harness
            .handle
            .window()
            .invoke_board_segment_context_requested(1, 200.0, 200.0);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());
        for action in [
            "task.create",
            "stack.create",
            "board.create",
            "board.rename",
            "board.delete",
        ] {
            assert!(
                menu_actions(&*harness).contains(&action.to_owned()),
                "the board menu offers {action}"
            );
        }
        assert!(
            !menu_actions(&*harness).contains(&"app.exit".to_owned()),
            "no Quit"
        );
        // Right-click selected the clicked board (the board bar's
        // selected index follows).
        assert_eq!(
            harness.handle.window().get_board_bar_model().selected,
            1,
            "the clicked segment is now the selected board"
        );
    });
}

/// The rename flows: the header menu's Rename stack opens the seeded
/// field inside the locked header; commit drains the exact command;
/// Escape discards. Board rename opens the window-level slot seeded
/// from the current title.
#[test]
fn the_rename_flows_seed_commit_and_discard() {
    let (fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // Stack rename via the header menu.
        harness
            .handle
            .window()
            .invoke_board_header_context_requested(0, 300.0, 300.0);
        harness.driver.click_by_label("Rename stack");
        harness.driver.advance_time(0);
        let stacks = harness.handle.window().get_board_model().stacks;
        let column = stacks.row_data(0).expect("column");
        assert!(column.rename_open, "the header field opened");
        assert_eq!(column.initial_title, "a", "the buffer seeded");
        // The seeded title starts selected (the task-editor
        // convention): typing replaces it wholesale.
        harness.type_text("renamed");
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[StateCommand::RenameStack {
            id: fixture.stack_a,
            new_title: "renamed".to_owned(),
        }]);
        harness.engine.settle(&harness.handle);

        // Board rename via the board menu: seeded, Escape discards.
        harness
            .handle
            .window()
            .invoke_board_segment_context_requested(0, 200.0, 200.0);
        harness.driver.click_by_label("Rename board");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_board_rename_open());
        assert_eq!(
            harness.handle.window().get_board_flow_initial(),
            "board",
            "seeded from the current title"
        );
        harness.stroke(parse("Escape").expect("Escape"));
        harness.assert_commands(&[]);
        assert!(!harness.handle.window().get_board_rename_open());
    });
}

/// R2 D23 — the checkmark commit affordance: clicking it dispatches
/// exactly what Return dispatches (click ≡ key at the observed
/// boundary, §7.1), and it stays inert on an empty buffer.
#[test]
fn the_commit_affordance_click_equals_return_on_the_title_field() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        // Into the title editor: the field mounts focused with its
        // seed selected.
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        // Recorded decision (round-3 chunk 1, plan §6 — F26):
        // task.edit never auto-arms; the editor arms via the
        // `task.title-edit` action.
        harness.handle.dispatch_action(ActionId::TaskTitleEdit);

        // (a) The click path: type a fresh title, invoke Commit.
        harness.type_text("clicked");
        harness.driver.click_by_label("Commit");
        let clicked = harness.engine.drain();
        assert!(
            matches!(&clicked[..], [StateCommand::UpdateTask { changes, .. }]
                    if changes.title.as_deref() == Some("clicked")),
            "the click route dispatched the title commit, got {clicked:?}"
        );

        // (b) The key path: the same buffer through Return produces
        // the identical command (equality is the pin). The editor
        // re-opens from the board, focus still on the same task.
        harness.press(ActionId::NavFocusBoard);
        harness.press(ActionId::TaskEdit);
        // Recorded decision (round-3 chunk 1, plan §6 — F26):
        // task.edit never auto-arms; the editor arms via the
        // `task.title-edit` action.
        harness.handle.dispatch_action(ActionId::TaskTitleEdit);
        harness.type_text("clicked");
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(clicked.as_slice());
    });
}

/// R2 D23 — the affordance renders only while a non-empty buffer
/// holds focus: an emptied field offers no Commit element and the
/// check seam cannot fire (nothing dispatched).
#[test]
fn the_commit_affordance_is_inert_on_an_empty_buffer() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        // Recorded decision (round-3 chunk 1, plan §6 — F26):
        // task.edit never auto-arms; the editor arms via the
        // `task.title-edit` action.
        harness.handle.dispatch_action(ActionId::TaskTitleEdit);
        harness.driver.advance_time(0);
        assert!(
            harness.driver.find_by_label("Commit").is_some(),
            "a populated focused field offers the affordance"
        );

        // Empty the seeded selection: the affordance unmounts.
        harness.stroke(parse("Backspace").expect("Backspace"));
        harness.driver.advance_time(0);
        assert!(
            harness.driver.find_by_label("Commit").is_none(),
            "an empty buffer hides the affordance"
        );
        harness.assert_commands(&[]);
    });
}

/// R2 D23 — the create-row sites share the primitive: the stack
/// create field's `Commit` click lands the same `CreateStack` command the
/// Return path produces (one widget, one seam — second data point).
#[test]
fn the_commit_affordance_click_equals_return_on_the_stack_create_row() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::StackCreate);
        harness.type_text("s");
        harness.driver.click_by_label("Commit");
        match harness.engine.drain().as_slice() {
            [StateCommand::CreateStack { title, order, .. }] => {
                assert_eq!(title.as_str(), "s");
                assert_eq!(*order, 2, "the same command shape as Return");
            }
            other => panic!("the click route's command reached the boundary, got {other:?}"),
        }
    });
}

/// R2 D24 — a parse-missed custom offset still dispatches nothing
/// (the D12 absorb) but now resets the buffer: the field reads empty
/// afterwards, so it never looks stuck. The buffer is typed through
/// the real path — the field focused, the entry committed by Return —
/// because the seam's `false` return is what drives the
/// composition's own clear. A parse hit routes `ReminderRuleAdd`
/// unchanged (the regression pin).
#[test]
fn a_parse_missed_custom_offset_clears_its_buffer() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);
        harness.driver.advance_time(0);

        let field = |harness: &Harness| {
            harness
                .driver
                .find_by_label("Custom reminder offset")
                .expect("the custom-offset field is mounted")
        };
        // A pointer click is the field's focus seam (no AT default
        // action on a text input, and nothing auto-focuses it).
        let focus = |harness: &mut Harness| {
            let field = field(harness);
            let pos = field.absolute_position();
            let size = field.size();
            harness
                .driver
                .click_at(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
        };
        assert_eq!(
            field(&*harness).value().as_deref(),
            Some(""),
            "the field mounts empty"
        );

        // A parse miss: nothing at the boundary, buffer reset.
        focus(&mut *harness);
        harness.type_text("soon");
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[]);
        assert_eq!(
            field(&*harness).value().as_deref(),
            Some(""),
            "the reject reset the buffer"
        );

        // A parse hit routes unchanged.
        focus(&mut *harness);
        harness.type_text("45m");
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[StateCommand::AddReminderRule {
            task: fixture.task1,
            offset: taskboard_domain::ReminderOffset::before(
                TimeDelta::try_minutes(-45).expect("-45m"),
            )
            .expect("legal offset"),
            at: None,
            insistence: taskboard_domain::Insistence::Normal,
        }]);
    });
}

// ---- r4 chunk 6 (D18): the activation stops + the walk ------------------

/// The task view's walk-stop fact, read back through the generated
/// global.
fn walk_stop(harness: &Harness) -> i32 {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::TaskViewWalkFacts>()
        .get_stop_id()
}

/// Presses one control-walk step through the preset's own row: the
/// retune (J3 US-1, round 9 chunk 9) re-pointed emacs' C-f onto
/// nav.focus-right (the same control walk in the non-board view
/// contexts); the other presets keep the Tab row.
fn press_control_next(harness: &mut Harness, preset: taskboard_ui_slint::keymap::Preset) {
    let step = match preset {
        taskboard_ui_slint::keymap::Preset::Emacs => ActionId::NavFocusRight,
        _ => ActionId::NavNextControl,
    };
    press_preset(harness, preset, step);
}

/// Walks `steps` control steps, returning the stop fact observed after
/// each (the reading-order inventory).
fn walk_steps(harness: &mut Harness, steps: usize) -> Vec<i32> {
    let mut observed = Vec::with_capacity(steps);
    for _ in 0..steps {
        if harness.chain().contains(&ContextId::ViInsert) {
            // An engaged field masks the view context: the walk
            // stroke is the native Tab (unbound in the insert chain).
            harness.stroke(parse("Tab").expect("tab"));
        } else {
            press_preset(
                harness,
                taskboard_ui_slint::keymap::Preset::Standard,
                ActionId::NavNextControl,
            );
        }
        harness.driver.advance_time(0);
        observed.push(walk_stop(harness));
    }
    observed
}

/// r4 D18 (F12, acceptance a) — the structural stop inventory: the
/// activation stops report their ids in reading order under repeated
/// control walk, the non-stop interactables (header `IconButton`s, the
/// custom-offset field) occupy exactly one step without a report, and
/// the walk wraps; the open-editor branches replace their cell with
/// the field (one stop, no double report).
#[test]
fn the_task_view_stop_inventory_walks_in_reading_order() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state.clone(), move |harness| {
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::NavFocusDown,
        );
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::TaskEdit,
        );
        harness.driver.advance_time(0);
        assert_eq!(walk_stop(&*harness), 0, "no stop report before the walk");

        // The reading-order prefix: back (unreported), done, title,
        // tracking (unreported), due, scheduled, chips, the
        // custom-offset field (unreported), description. The wrap
        // then cycles through the window chrome (unreported stops)
        // and re-enters at the done box — the wrap pin.
        // The entries affordance (r4 chunk 10, D-TS8) joins the
        // unreported stops (the tracking verbs' precedent): it
        // sits after the scheduled cell, so the stale-repeat
        // window carries one more 6 before the rules rows. The
        // add-repeat affordance (round-7 D-7.1) joins them the
        // same way. The priority rows' edit affordances and the
        // labels section's add affordance (UX R-3 D-1/D-2, #788/
        // #789) join them too: three more unreported steps, the
        // rule rows and everything below shift a step each.
        let observed = walk_steps(&mut *harness, 48);
        assert_eq!(
            &observed[..17],
            &[0, 2, 3, 3, 5, 6, 6, 6, 6, 6, 6, 6, 90, 91, 92, 93, 93],
            "the reading-order inventory"
        );
        assert_eq!(
            observed[17], 11,
            "the description stop follows the rule rows"
        );
        // Structural: past the description stop, the walk cycles
        // through the unreported chrome and re-enters at the done
        // box (stop 2) — the re-entry index shifts with the
        // unreported-stop count, so the pin searches for it
        // instead of fixing an index.
        let reentry = observed[18..]
            .iter()
            .position(|stop| *stop == 2)
            .map(|offset| 18 + offset);
        assert!(
            reentry.is_some(),
            "the walk re-enters at the done box after the chrome"
        );

        // The open-title branch: the field replaces the cell —
        // one stop, no report, and the later cells keep their
        // order.
        harness.driver.click_by_label("Edit title");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().edit_open,
            "the editor is armed for the open-branch leg"
        );
        // The field is the cell's one stop: the walk's first
        // stroke settles the armed editor (the background settle
        // rule) and the focus-origin restore (US-1/W-1 AC-3, the
        // census row 14) lands in the title cell — the walk
        // resumes at the restored origin (the recorded
        // re-baseline: the old stale key-root repeat window
        // [2, 2, …] pinned today's behavior; the restore is the
        // desired semantics).
        let observed = walk_steps(&mut *harness, 8);
        assert_eq!(
            &observed[..7],
            &[3, 3, 5, 6, 6, 6, 6],
            "the settle restores into the title cell and the walk reads on"
        );
        // The leg ends where the baseline ended — at the title
        // cell — so the downstream branches keep their entry
        // state (the walk resumes from the origin).
        let mut guard = 0;
        while walk_stop(&*harness) != 3 && guard < 24 {
            walk_steps(&mut *harness, 1);
            guard += 1;
        }
        assert_eq!(
            walk_stop(&*harness),
            3,
            "the leg ends at the restored origin"
        );

        // The open-due branch: the DueEditor replaces the cell.
        harness.stroke(parse("Escape").expect("escape"));
        harness.driver.advance_time(0);
        // Walk back to the due cell and open it.
        let mut guard = 0;
        while walk_stop(&*harness) != 5 && guard < 20 {
            press_preset(
                &mut *harness,
                taskboard_ui_slint::keymap::Preset::Standard,
                ActionId::NavNextControl,
            );
            harness.driver.advance_time(0);
            guard += 1;
        }
        assert_eq!(walk_stop(&*harness), 5, "the walk reached the due cell");
        harness
            .driver
            .find_by_label("Edit due date")
            .expect("the due cell is present")
            .invoke_default_action();
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().due_open,
            "the due editor is armed for the open-branch leg"
        );
        // The editor's field is the cell's one stop: under the
        // engaged field the walk stroke is the native Tab (the
        // insert chain leaves it unbound); the editor's own
        // affordances occupy the steps between it and the next
        // reported cell — the scheduled cell.
        let mut guard = 0;
        while walk_stop(&*harness) != 6 && guard < 12 {
            harness.stroke(parse("Tab").expect("tab"));
            harness.driver.advance_time(0);
            guard += 1;
        }
        assert_eq!(
            walk_stop(&*harness),
            6,
            "the scheduled cell follows the editor"
        );
    });
}

/// r4 D18 §2 (acceptance d; chunk 7's entry seam) — the cell
/// activation matrix: bare Return/Space on the focused cell activate
/// the cell's own seam under every preset — emacs Return never
/// resolves `task.title-edit` onto the cell, vi Return never
/// `task.edit`-activates and vi Space never completes — and the
/// reservation's prefix discipline holds: an emacs pending prefix
/// aborts on Return and consumes it (the feed-first ordering).
#[test]
#[allow(clippy::too_many_lines)] // the matrix's rows are the contract's length
fn the_focused_cell_activates_on_return_and_space_under_any_preset() {
    let matrix: Vec<(taskboard_ui_slint::keymap::Preset, i32, &'static str)> = vec![
        (taskboard_ui_slint::keymap::Preset::Standard, 3, "Return"),
        (taskboard_ui_slint::keymap::Preset::Standard, 5, "Return"),
        (taskboard_ui_slint::keymap::Preset::Standard, 6, "Return"),
        (taskboard_ui_slint::keymap::Preset::Standard, 11, "Return"),
        (taskboard_ui_slint::keymap::Preset::Standard, 90, "Return"),
        (taskboard_ui_slint::keymap::Preset::Emacs, 5, "Return"),
        (taskboard_ui_slint::keymap::Preset::Emacs, 5, "Space"),
        (taskboard_ui_slint::keymap::Preset::Vi, 5, "Return"),
        (taskboard_ui_slint::keymap::Preset::Vi, 5, "Space"),
    ];
    for (preset, stop, stroke_spelling) in matrix {
        let (fixture, state) = fixture::golden_state();
        let task0 = fixture.task0;
        support::harness::run_journey_with_settings(
            state.clone(),
            UiSettings {
                keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
                keymap_preset: preset,
                ..UiSettings::default()
            },
            move |harness| {
                press_preset(&mut *harness, preset, ActionId::NavFocusDown);
                press_preset(&mut *harness, preset, ActionId::TaskEdit);
                harness.driver.advance_time(0);
                let mut guard = 0;
                while walk_stop(&*harness) != stop && guard < 20 {
                    // The always-on Effort Estimate field (M9) is a
                    // walk-through text stop: under vi landing on it
                    // arms insert, where NavNextControl is deliberately
                    // unbound (typing owns the field). Leave insert and
                    // step on — the field is pass-through for the walk
                    // (chunk 11 owns the effort edit/clear verbs).
                    if harness.chain().starts_with(&[ContextId::ViInsert]) {
                        harness.handle.dispatch_action(ActionId::ModeNormal);
                        harness.driver.advance_time(0);
                    }
                    press_control_next(&mut *harness, preset);
                    harness.driver.advance_time(0);
                    guard += 1;
                }
                assert_eq!(walk_stop(&*harness), stop, "the walk reached the cell");
                harness.stroke(parse(stroke_spelling).expect(stroke_spelling));
                harness.driver.advance_time(0);
                let task_model = harness.handle.window().get_task_model();
                match stop {
                    // The title cell arms the title editor.
                    3 => assert!(task_model.edit_open, "the title editor armed"),
                    // The due cell opens the due editor — under emacs
                    // the two-phase entry seam, under vi neither the
                    // `task.edit` activate nor the done toggle.
                    5 => {
                        assert!(task_model.due_open, "the due editor opened");
                        assert!(!task_model.done, "the done state never moved");
                    }
                    // The scheduled cell opens the start-date editor.
                    6 => assert!(task_model.scheduled_open, "the editor opened"),
                    // The description cell opens the editor.
                    11 => assert!(
                        task_model.description_edit_open,
                        "the description editor opened"
                    ),
                    // A chip adds its preset offset (5m).
                    90 => match harness.engine.drain().as_slice() {
                        [StateCommand::AddReminderRule { task, offset, .. }] => {
                            assert_eq!(*task, task0);
                            assert_eq!(
                                *offset,
                                taskboard_domain::ReminderOffset::before(
                                    TimeDelta::try_minutes(-5).expect("-5m")
                                )
                                .expect("legal offset")
                            );
                        }
                        other => panic!("the chip added its preset, got {other:?}"),
                    },
                    other => panic!("unreachable matrix row {other}"),
                }
            },
        );
    }

    // The done box (stop 2): Return toggles the subject's done state
    // — the checkbox row keeps its own semantics under the
    // reservation.
    let (fixture, state) = fixture::golden_state();
    let task0 = fixture.task0;
    let preset = taskboard_ui_slint::keymap::Preset::Vi;
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
            keymap_preset: preset,
            ..UiSettings::default()
        },
        move |harness| {
            press_preset(&mut *harness, preset, ActionId::NavFocusDown);
            press_preset(&mut *harness, preset, ActionId::TaskEdit);
            harness.driver.advance_time(0);
            let mut guard = 0;
            while walk_stop(&*harness) != 2 && guard < 20 {
                press_control_next(&mut *harness, preset);
                harness.driver.advance_time(0);
                guard += 1;
            }
            harness.stroke(parse("Return").expect("return"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::SetTaskDone {
                id: task0,
                done: true,
            }]);
        },
    );

    // The prefix discipline: an emacs pending prefix (C-x) aborts on
    // Return and consumes it — the cell does not activate, and the
    // next bare Return does.
    let (_fixture, state) = fixture::golden_state();
    let preset = taskboard_ui_slint::keymap::Preset::Emacs;
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
            keymap_preset: preset,
            ..UiSettings::default()
        },
        move |harness| {
            press_preset(&mut *harness, preset, ActionId::NavFocusDown);
            press_preset(&mut *harness, preset, ActionId::TaskEdit);
            harness.driver.advance_time(0);
            let mut guard = 0;
            while walk_stop(&*harness) != 5 && guard < 20 {
                press_control_next(&mut *harness, preset);
                harness.driver.advance_time(0);
                guard += 1;
            }
            harness.stroke(parse("Ctrl+x").expect("Ctrl+x"));
            harness.stroke(parse("Return").expect("return"));
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_task_model().due_open,
                "the pending prefix consumed the Return: no activation"
            );
            harness.stroke(parse("Return").expect("return"));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_task_model().due_open,
                "the bare Return activates the cell"
            );
        },
    );
}

// ---- r4 chunk 6 (D20): the focus-driven insert engagement --------------

/// The edited-facts singleton, read back through the generated global.
fn text_focus(harness: &Harness) -> i32 {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::EditingFacts>()
        .get_text_focus_count()
}

/// r4 D20 — the Return-never-hijacks matrix (F24, plan §6.C): every
/// preset against the four field sites. A focused text field masks
/// the view context, so the preset-bound Return reaches the field's
/// own commit — never arms a view flow. The emacs column is the F24
/// repro verbatim (Return resolved `task.title-edit` mid-typing).
#[test]
#[allow(clippy::too_many_lines)] // the matrix's four field legs are the contract's length
fn return_never_hijacks_on_a_focused_field_under_any_preset() {
    let presets = [
        (taskboard_ui_slint::keymap::Preset::Standard, "standard"),
        (taskboard_ui_slint::keymap::Preset::Emacs, "emacs"),
        (taskboard_ui_slint::keymap::Preset::Vi, "vi"),
    ];
    for (preset, name) in presets {
        let settings = move || UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
            keymap_preset: preset,
            ..UiSettings::default()
        };

        // -- the custom reminder offset field (the repro verbatim) --
        let (fixture, state) = fixture::golden_state();
        let task0 = fixture.task0;
        support::harness::run_journey_with_settings(state, settings(), move |harness| {
            press_preset(&mut *harness, preset, ActionId::NavFocusDown);
            press_preset(&mut *harness, preset, ActionId::TaskEdit);
            harness.driver.advance_time(0);
            click_field_centre(&mut *harness, "Custom reminder offset");
            harness.type_text("45m");
            harness.stroke(parse("Return").expect("return"));
            match harness.engine.drain().as_slice() {
                [StateCommand::AddReminderRule { task, offset, .. }] => {
                    assert_eq!(*task, task0, "{name}: the subject's rule");
                    assert_eq!(
                        *offset,
                        taskboard_domain::ReminderOffset::before(
                            TimeDelta::try_minutes(-45).expect("-45m")
                        )
                        .expect("legal offset")
                    );
                }
                other => panic!("{name}: the offset committed, got {other:?}"),
            }
            assert!(
                !harness.handle.window().get_task_model().edit_open,
                "{name}: no view flow armed over the field"
            );
            assert!(
                keyboard(&*harness).get_vi_insert(),
                "{name}: the field's focus masks the chain"
            );
        });

        // -- the title field --
        let (_fixture, state) = fixture::golden_state();
        support::harness::run_journey_with_settings(state, settings(), move |harness| {
            press_preset(&mut *harness, preset, ActionId::NavFocusDown);
            press_preset(&mut *harness, preset, ActionId::TaskEdit);
            harness.driver.advance_time(0);
            harness.driver.click_by_label("Edit title");
            harness.driver.advance_time(0);
            harness.type_text("x");
            harness.stroke(parse("Return").expect("return"));
            assert!(
                !harness.handle.window().get_task_model().edit_open,
                "{name}: the commit closed the editor"
            );
            match harness.engine.drain().as_slice() {
                [StateCommand::UpdateTask { changes, .. }] => {
                    assert_eq!(changes.title.as_deref(), Some("x"));
                }
                other => panic!("{name}: the title committed, got {other:?}"),
            }
        });

        // -- the description field --
        let (_fixture, state) = fixture::golden_state();
        support::harness::run_journey_with_settings(state, settings(), move |harness| {
            press_preset(&mut *harness, preset, ActionId::NavFocusDown);
            press_preset(&mut *harness, preset, ActionId::TaskEdit);
            harness.driver.advance_time(0);
            harness.driver.click_by_label("Edit description");
            harness.driver.advance_time(0);
            // D-MLE-6 (the D1 field-level redefinition): plain
            // Return inserts a newline and never commits; the
            // commit seam is Shift+Return.
            harness.type_text("hello");
            harness.stroke(parse("Return").expect("return"));
            harness.driver.advance_time(0);
            assert!(
                harness
                    .handle
                    .window()
                    .get_task_model()
                    .description_edit_open,
                "{name}: plain Return never closed the editor"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "{name}: plain Return dispatched nothing"
            );
            harness.type_text("world");
            harness.stroke(parse("Shift+Return").expect("shift+return"));
            assert!(
                !harness
                    .handle
                    .window()
                    .get_task_model()
                    .description_edit_open,
                "{name}: the commit closed the editor"
            );
            match harness.engine.drain().as_slice() {
                [StateCommand::UpdateTask { changes, .. }] => {
                    assert_eq!(changes.description.as_deref(), Some("hello\nworld"));
                }
                other => panic!("{name}: the description committed, got {other:?}"),
            }
        });

        // -- the today timers' timing field --
        let (_fixture, state) = fixture::golden_state();
        support::harness::run_journey_with_settings(state, settings(), move |harness| {
            press_preset(&mut *harness, preset, ActionId::ViewToday);
            assert_eq!(current_view(&*harness), View::Today);
            click_field_centre(&mut *harness, "Timer label");
            harness.type_text("Tea");
            click_field_centre(&mut *harness, "Timer timing (in 10m or at 09:30)");
            harness.type_text("in 3m");
            harness.stroke(parse("Return").expect("return"));
            match harness.engine.drain().as_slice() {
                [StateCommand::CreateAdhocAlarm { label, when, .. }] => {
                    assert_eq!(label.as_str(), "Tea", "{name}");
                    assert_eq!(
                        *when,
                        taskboard_domain::AdhocWhen::In(TimeDelta::minutes(3)),
                        "{name}"
                    );
                }
                other => panic!("{name}: the timer created, got {other:?}"),
            }
            assert_eq!(
                current_view(&*harness),
                View::Today,
                "{name}: Return never hijacked into a task view"
            );
        });
    }
}

/// r4 D20 — the palette exception (plan §3.5): the palette's own chain
/// branch precedes the mode check, so Return is the jump under every
/// preset — never a field commit, never a hijack.
#[test]
fn the_palette_return_jumps_under_every_preset() {
    for (preset, name) in [
        (taskboard_ui_slint::keymap::Preset::Standard, "standard"),
        (taskboard_ui_slint::keymap::Preset::Emacs, "emacs"),
        (taskboard_ui_slint::keymap::Preset::Vi, "vi"),
    ] {
        let (fixture, mut state) = fixture::two_board_state();
        let id = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut task = state.tasks.values().next().expect("fixture task").clone();
        task.id = id;
        task.stack = fixture.stack_c;
        task.order = 5;
        task.title = "zebra needle".to_owned();
        state.tasks.insert(id, task);
        support::harness::run_journey_with_settings(
            state,
            UiSettings {
                keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
                keymap_preset: preset,
                ..UiSettings::default()
            },
            move |harness| {
                press_preset(&mut *harness, preset, ActionId::PaletteSearch);
                assert!(
                    harness.handle.window().get_palette_open(),
                    "{name}: the palette opened"
                );
                harness.type_text("zebra needle");
                harness.stroke(parse("Return").expect("return"));
                assert!(
                    !harness.handle.window().get_palette_open(),
                    "{name}: the jump closed the palette"
                );
                assert_eq!(
                    harness.handle.window().get_board_bar_model().selected,
                    1,
                    "{name}: the jump selected the needle's board"
                );
                harness.assert_commands(&[]);
            },
        );
    }
}

/// r4 D20 — the focus-engage deltas the per-mount seams could not
/// do: the custom offset field's Space is a space once the field
/// holds focus (vi's `task.complete` never toggles over an engaged
/// field), and the whole engagement rides the click-focus — zero
/// `edited` events involved anywhere.
#[test]
fn focus_alone_engages_and_reserves_the_field_strokes() {
    let (fixture, state) = fixture::golden_state();
    let task0 = fixture.task0;
    let preset = taskboard_ui_slint::keymap::Preset::Vi;
    support::harness::run_journey_with_settings(
        state.clone(),
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
            keymap_preset: preset,
            ..UiSettings::default()
        },
        move |harness| {
            press_preset(&mut *harness, preset, ActionId::NavFocusDown);
            press_preset(&mut *harness, preset, ActionId::TaskEdit);
            harness.driver.advance_time(0);

            // Space over the click-focused field inserts, never
            // toggles the subject's done state.
            click_field_centre(&mut *harness, "Custom reminder offset");
            harness.type_text("4");
            harness.stroke(parse("Space").expect("space"));
            harness.type_text("5m");
            let field = harness
                .driver
                .find_by_label("Custom reminder offset")
                .expect("the field is mounted");
            assert_eq!(
                field.value().as_deref(),
                Some("4 5m"),
                "the Space reached the field's buffer"
            );
            harness.assert_commands(&[]);
            assert!(
                !harness.handle.window().get_task_model().done,
                "the done state never toggled over the field"
            );

            // Return commits (the parse hit), still no done toggle:
            // clear the spaced buffer the way a user retypes.
            for _ in 0..4 {
                harness.stroke(parse("Backspace").expect("backspace"));
            }
            harness.type_text("45m");
            harness.stroke(parse("Return").expect("return"));
            match harness.engine.drain().as_slice() {
                [StateCommand::AddReminderRule { task, .. }] => assert_eq!(*task, task0),
                other => panic!("the offset committed, got {other:?}"),
            }
        },
    );
}

/// r4 D20 — the count lifecycle over the generated global: the
/// publish rides focus (click alone), the A→B transition stays at one
/// through the unspecified handler order, the flow end resets both
/// legs, and the view bindings resolve again after the unmask (the
/// emacs Return re-arms the title — the unmask pin).
#[test]
fn the_editing_facts_count_lifecycle_tracks_focus() {
    let (_fixture, state) = fixture::golden_state();
    let preset = taskboard_ui_slint::keymap::Preset::Emacs;
    support::harness::run_journey_with_settings(
        state.clone(),
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
            keymap_preset: preset,
            ..UiSettings::default()
        },
        move |harness| {
            press_preset(&mut *harness, preset, ActionId::NavFocusDown);
            press_preset(&mut *harness, preset, ActionId::TaskEdit);
            harness.driver.advance_time(0);

            // Gain: the click alone publishes.
            harness.driver.click_by_label("Edit title");
            harness.driver.advance_time(0);
            assert_eq!(text_focus(&*harness), 1, "the focused field published");

            // The empty commit closes the flow: the flow-end reset
            // zeroes the count and the insert mirror.
            for _ in 0..7 {
                harness.stroke(parse("Backspace").expect("backspace"));
            }
            harness.stroke(parse("Return").expect("return"));
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_task_model().edit_open,
                "the empty commit closed the editor"
            );
            assert_eq!(text_focus(&*harness), 0, "the flow end reset the count");
            assert!(
                !keyboard(&*harness).get_vi_insert(),
                "the unmask dropped the insert mirror"
            );

            // Unmask: the view chain resolves again — emacs Return
            // re-arms the title editor (the field re-publishes).
            harness.stroke(parse("Return").expect("return"));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_task_model().edit_open,
                "the unmasked Return resolved the view binding"
            );

            // A→B: the armed title flow settles through Escape, then
            // the due editor's field mounts and publishes — the count
            // tracks each field's own focus, never a stranded state.
            harness.stroke(parse("Escape").expect("escape"));
            harness.driver.advance_time(0);
            harness.driver.click_by_label("Edit due date");
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_task_model().due_open,
                "the due click armed the editor"
            );
            assert!(
                text_focus(&*harness) >= 1,
                "the newly mounted editor field published"
            );

            // Escape settles the flow; the reset seam zeroes again.
            harness.stroke(parse("Escape").expect("escape"));
            harness.driver.advance_time(0);
            assert_eq!(text_focus(&*harness), 0, "the settle reset the count");
        },
    );
}

/// R2 D24 — the preset chips carry the design's padding tokens: each
/// chip's painted width is at least the space-6 floor at scale 1.0
/// (the label no longer touches the chip edges).
#[test]
fn the_preset_chips_hold_their_token_floor() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.advance_time(0);
        // The id query reports each repetition through every
        // ancestor chain; dedup by painted geometry.
        let mut seen: Vec<(f32, f32)> = Vec::new();
        let chips = harness
            .driver
            .find_all_by_id("RuleList::preset-chip")
            .into_iter()
            .filter(|chip| {
                let pos = chip.absolute_position();
                let key = (pos.x, pos.y);
                let fresh = !seen.contains(&key);
                if fresh {
                    seen.push(key);
                }
                fresh
            })
            .collect::<Vec<_>>();
        assert_eq!(chips.len(), 4, "the fixture's four preset chips");
        for chip in chips {
            assert!(
                chip.size().width >= 32.0, // Theme.space-6 at scale 1
                "every chip is at least the space-6 floor, got {}",
                chip.size().width
            );
        }
    });
}

/// R2 D24 — the custom-offset entry stretches into the presets row's
/// leftover: its painted width lands well past the primitive's token
/// floor — where it would sit if the row sized every cell to its
/// preferred width (the stretch default is load-bearing).
#[test]
fn the_custom_offset_field_stretches_into_the_presets_row() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 800);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.advance_time(0);
        let field = harness
            .driver
            .find_by_label("Custom reminder offset")
            .expect("the custom-offset field is mounted");
        assert!(
            field.size().width > 160.0, // the 96 px floor plus the row's leftover
            "the field takes the row's leftover, got {}",
            field.size().width
        );
    });
}

/// Round-3 D25 — the control walk reaches the picker: Tab out of the
/// armed due field lands on the calendar grid (the native traversal —
/// Tab is unbound in the insert chain), the grid's focus seam arms
/// the `DatePicker` context (the pushed mirror reads true), the
/// preset's keys drive the grid (picker.right moves the cursor a
/// day), and Escape still closes the editor cleanly — the context
/// never masks. On close the context disarms (the flow-end belt).
#[test]
fn the_control_walk_reaches_fields_buttons_and_the_picker() {
    let (fixture, mut state) = fixture::journey_state();
    // The walk's subject: one NavNextItem focuses stack "a"'s FIRST
    // task, so the due is seeded there — the picker opens anchored on
    // it (today's fallback would be wall-clock-dependent). January
    // 2030 starts on a Tuesday: one leading blank puts the 30th at
    // flat grid index 30 on every calendar day.
    let due = local_midnight(2030, 1, 30);
    state
        .tasks
        .get_mut(&fixture.task0)
        .expect("fixture task")
        .duedate = Some(due);
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the picker is default-open; the field keeps focus"
        );
        let grid_armed = |harness: &Harness| {
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid()
        };
        assert!(
            !grid_armed(&*harness),
            "the context is disarmed while the field holds focus"
        );

        let cursor_index = |harness: &Harness| -> Option<usize> {
            let grid = harness.handle.window().get_task_model().date_grid;
            let mut flat = 0usize;
            for r in 0..grid.row_count() {
                let row = grid.row_data(r).expect("row");
                for c in 0..row.row_count() {
                    if row.row_data(c).expect("cell").cursor {
                        return Some(flat);
                    }
                    flat += 1;
                }
            }
            None
        };
        // The seeded due is January 30, 2030: one Monday-first
        // leading blank (the month opens on a Tuesday) puts the
        // 30th at flat index 30.
        assert_eq!(cursor_index(&*harness), Some(30), "the due anchors");

        // The walk enters the picker: Down-in-field hands focus
        // to the grid (the chunk-3 focus-on-mount seam) and the
        // focus seam arms the context — the same arming a Tab
        // traversal onto the grid produces.
        harness.stroke(parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        assert!(
            grid_armed(&*harness),
            "the grid took focus and armed the context"
        );

        // The preset's keys drive the grid: picker.right moves
        // the cursor one day (January 2030 stays on-grid).
        harness.press(ActionId::PickerRight);
        harness.driver.advance_time(0);
        assert_eq!(cursor_index(&*harness), Some(31), "one day forward");

        // The context never masks: Escape resolves ModeNormal
        // from ViInsert — the editor's clean close.
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().date_picker_open,
            "the editor closed clean"
        );
        assert!(!grid_armed(&*harness), "the context disarmed with the flow");
        harness.assert_commands(&[]);
    });
}

/// Round-3 D26 — the scroll actions page the focused area: the
/// settings pane pages adapter-side through the two-way facts and
/// clamps at both ends (the end of content IS the save row's
/// reachability), the board column hint arms for the focused column,
/// and the task detail — no container — is a typed no-op.
#[test]
fn scroll_actions_page_the_focused_area() {
    let (_fixture, state) = fixture::two_board_state();

    support::harness::run_journey(state, move |harness| {
        macro_rules! window {
            () => {
                harness.handle.window()
            };
        }
        macro_rules! scroll_hint {
            ($h:expr) => {
                $h.handle
                    .window()
                    .global::<taskboard_ui_slint::ScrollPageHint>()
            };
        }

        // -- settings: pages to the end and clamps at both ends --
        harness.press(ActionId::AppSettings);
        harness.driver.advance_time(0);
        macro_rules! scroll_facts {
            ($h:expr) => {
                $h.handle
                    .window()
                    .global::<taskboard_ui_slint::SettingsScrollFacts>()
            };
        }
        let viewport = scroll_facts!(harness).get_viewport_height();
        let content = scroll_facts!(harness).get_content_height();
        assert!(
            content > viewport,
            "precondition: the settings pane scrolls"
        );
        harness.press(ActionId::ViewScrollDown);
        harness.driver.advance_time(0);
        let after_one = scroll_facts!(harness).get_viewport_y();
        assert!(after_one > 0.0, "one page advanced the pane");

        // Page to the end: the clamp is content − viewport (the
        // save row's reachability), and further pages stay there.
        for _ in 0..20 {
            harness.press(ActionId::ViewScrollDown);
            harness.driver.advance_time(0);
        }
        let max = scroll_facts!(harness).get_viewport_y();
        assert!(
            (max - (content - viewport)).abs() < 1.0,
            "the pane clamped at the end of content"
        );
        harness.press(ActionId::ViewScrollDown);
        harness.driver.advance_time(0);
        assert_eq!(
            scroll_facts!(harness).get_viewport_y(),
            max,
            "the clamp holds"
        );

        // Page up clamps at the top.
        for _ in 0..20 {
            harness.press(ActionId::ViewScrollUp);
            harness.driver.advance_time(0);
        }
        assert_eq!(
            scroll_facts!(harness).get_viewport_y(),
            0.0,
            "the top clamp"
        );

        // -- board: the focused task's column pages --
        harness.press(ActionId::NavFocusBoard);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::ViewScrollDown);
        harness.driver.advance_time(0);
        let h = scroll_hint!(harness);
        assert!(h.get_nonce() > 0, "the focused column's page hint armed");
        assert_eq!(h.get_family(), 1, "the board-column family");
        assert_eq!(h.get_page(), 1, "the down direction");

        // -- task detail: no container, a typed no-op --
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        assert_eq!(window!().get_current_view(), View::TaskDetail);
        let nonce_before = scroll_hint!(harness).get_nonce();
        harness.press(ActionId::ViewScrollDown);
        harness.driver.advance_time(0);
        assert_eq!(
            scroll_hint!(harness).get_nonce(),
            nonce_before,
            "the containerless detail hints nothing"
        );
    });
}

/// Round-3 D27 — the menu curates itself: the `ViewNav` page rides the
/// re-rank (the go-to verbs above the cycle, read off the pushed
/// submenu model by action id — ids are addresses, never label
/// text), the greying flips with state (the move-cancel row is
/// disabled without a flow and enabled when a move flow holds), and
/// the root page's parent rows shrink by the preset-irrelevant Mode
/// group (structural: the parent count over the standard preset).
#[test]
#[allow(clippy::too_many_lines)] // the curation walk is the contract's length
fn the_menu_curates_itself() {
    let (_fixture, state) = fixture::two_board_state();

    support::harness::run_journey(state, move |harness| {
        macro_rules! window {
            () => {
                harness.handle.window()
            };
        }

        harness.press(ActionId::NavFocusDown); // seed a focus
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);

        macro_rules! keyboard {
            () => {
                window!().global::<taskboard_ui_slint::KeyboardState>()
            };
        }
        let find = |model: &slint::ModelRc<taskboard_ui_slint::MenuEntryModel>, action: &str| {
            (0..model.row_count())
                .map(|i| model.row_data(i).expect("row"))
                .find(|row| row.action == action)
                .unwrap_or_else(|| panic!("the {action} row is on the page"))
        };
        // Walk to a parent row and open it (the cursor walks the
        // root page; the first parent is the Task group).
        macro_rules! open_first_parent {
            ($h:expr) => {{
                let opened = loop {
                    let k = keyboard!();
                    let entries = k.get_menu_entries();
                    #[allow(clippy::cast_sign_loss)] // the getter's −1 sentinel
                    let index = k.get_menu_selected_index().max(0) as usize;
                    if let Some(row) = entries.row_data(index) {
                        if row.submenu {
                            break true;
                        }
                    }
                    #[allow(clippy::cast_possible_truncation)] // page-bounded walk
                    #[allow(clippy::cast_possible_wrap)]
                    if i32::try_from(index).is_ok_and(|i| i > 24) {
                        break false;
                    }
                    $h.stroke(parse("Down").expect("Down"));
                    $h.driver.advance_time(0);
                };
                if opened {
                    $h.stroke(parse("Return").expect("Return"));
                    $h.driver.advance_time(0);
                }
                opened
            }};
        }

        // The Mode parent is filtered under the standard preset:
        // five parents ride the root page (D27b).
        let root = keyboard!().get_menu_entries();
        let parents = (0..root.row_count())
            .filter(|i| root.row_data(*i).expect("row").submenu)
            .count();
        assert_eq!(parents, 5, "the Mode parent is filtered (D27b)");

        // The greying flip: without a move flow the Task page's
        // cancel row reads disabled.
        assert!(open_first_parent!(harness), "a parent row opened");
        let task_page = keyboard!().get_menu_submenu_entries();
        assert!(
            !find(&task_page, "task.move.cancel").enabled,
            "the cancel row greys without a flow"
        );
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(!keyboard!().get_menu_open(), "the menu closed");

        // The ViewNav page's order: the go-to verbs above the
        // cycle (D27a). The ViewNav parent is the fourth of the
        // five rendered parents.
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);
        let mut parent_ordinal = 0;
        // The walk budget rides the root page's length (the UF2
        // picker's quick row sits behind the v1 undo/redo pair and
        // shifts the parents down one row).
        for _ in 0..24 {
            let k = keyboard!();
            let entries = k.get_menu_entries();
            #[allow(clippy::cast_sign_loss)] // the getter's −1 sentinel
            let index = k.get_menu_selected_index().max(0) as usize;
            let row = entries.row_data(index).expect("row");
            if row.submenu {
                parent_ordinal += 1;
                if parent_ordinal == 4 {
                    break;
                }
            }
            harness.stroke(parse("Down").expect("Down"));
            harness.driver.advance_time(0);
        }
        assert_eq!(parent_ordinal, 4, "the ViewNav parent is the fourth");
        harness.stroke(parse("Return").expect("Return"));
        harness.driver.advance_time(0);
        let submenu = keyboard!().get_menu_submenu_entries();
        let index = |action: &str| {
            (0..submenu.row_count())
                .map(|i| submenu.row_data(i).expect("row"))
                .position(|row| row.action == action)
                .unwrap_or_else(|| panic!("the {action} row rides the page"))
        };
        assert!(index("view.today") < index("nav.next-view"));
        assert!(index("nav.focus-board") < index("nav.next-view"));
        assert!(index("nav.next-view") < index("nav.next-control"));

        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(!keyboard!().get_menu_open(), "the menu closed");

        // The flip's reachable half: with a live move flow the
        // cancel row reads enabled (the menu-open settle cannot
        // coexist with the flow, so the enabled side rides the
        // entry_states pin at the adapter layer).
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.stroke(parse("M").expect("M")); // task.move
        harness.driver.advance_time(0);
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);
        assert!(open_first_parent!(harness), "a parent row opened");
        let task_page = keyboard!().get_menu_submenu_entries();
        assert!(
            !find(&task_page, "task.move.cancel").enabled,
            "opening the menu settled the flow (F9): the cancel row greys again"
        );
    });
}
