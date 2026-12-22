// SPDX-License-Identifier: AGPL-3.0-only

//! Importance/priority/urgency pickers and dropdowns, label manage/create/edit/delete/color, board color, board-select flyout, and keymap parity shortcut journeys.

use crate::journeys_support::{
    bar_facts, click_field_centre, keyboard, label_journey_mount, label_journey_state,
    model_snapshot, press_preset, right_click_by_label, state_board, today_section_counts,
};
use crate::support;
use chrono::TimeDelta;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{DriverOptions, JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{UiSettings, View};

// -- the UX R-3 remediation journeys (US-13/14/15, #788/#789) --------
// The step-token gate rows for the amended task-editing plan (the
// remediation-era stories carry REQUIRED gate rows, stage-1 plan
// D-9). Each test drives one step through the real window seams and
// asserts typed outcomes only.

/// US-13/S1: the importance row's edit affordance opens the picker —
/// the model's open flag rides the adapter-owned state, the sibling
/// urgency flag stays closed (the exclusivity).
#[test]
fn us13_s1_the_importance_edit_affordance_opens_the_picker() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_task_importance_edit_asked();
        harness.driver.advance_time(0);
        assert!(window.get_task_model().importance_open);
        assert!(!window.get_task_model().urgency_open);
    });
}

/// US-13/S2: picking a level commits the exact `UpdateTask` mask
/// (`Some(Some(level))`, every sibling mask `None`) and closes the
/// picker.
#[test]
fn us13_s2_the_slot_pick_commits_the_exact_mask() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_task_importance_edit_asked();
        harness.driver.advance_time(0);
        window.invoke_priority_slot_clicked(4);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert_eq!(drained.len(), 1);
        assert!(matches!(
            &drained[0],
            taskboard_domain::StateCommand::UpdateTask {
                changes: taskboard_domain::TaskChanges {
                    importance: Some(Some(taskboard_domain::Importance::High)),
                    ..
                },
                ..
            }
        ));
        assert!(!window.get_task_model().importance_open);
    });
}

/// US-13/S3: the `unset` slot commits `Some(None)` — the CLI's `none`
/// twin (the parity contract).
#[test]
fn us13_s3_the_unset_slot_commits_the_clear_twin() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_task_urgency_edit_asked();
        harness.driver.advance_time(0);
        window.invoke_priority_slot_clicked(0);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::UpdateTask {
                changes: taskboard_domain::TaskChanges {
                    urgency: Some(None),
                    ..
                },
                ..
            }]
        ));
    });
}

// US-6 (J5 R-5, round-9 chunk 15): the detail's priority pickers
// ARE dropdowns — the shared widget class with the de-sited mount.

/// US-6/S1: the edit intent opens the widget's flyout and a pick
/// commits the exact `UpdateTask` importance mask — the flow-table
/// oracle, now through the widget (D-9).
#[test]
fn us6_s1_the_importance_dropdown_pick_commits_the_exact_mask() {
    let (_fx, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = Harness::mount(SlintDriver::default(), state);
            label_journey_mount(&mut harness);
            let window = harness.handle.window();
            window.invoke_task_importance_edit_asked();
            harness.driver.advance_time(0);
            let facts = window.global::<taskboard_ui_slint::DropdownFacts>();
            assert!(facts.get_open(), "the flyout opened");
            assert_eq!(
                facts.get_consumer(),
                taskboard_ui_slint::DropdownConsumer::TaskImportance,
                "the open instance named its consumer kind"
            );
            // The ladder picks vocabulary row 4 (High): the anchor is
            // the current value, so walk to the top, then down to 4.
            for _ in 0..5 {
                harness.driver.press_stroke(parse("Up").unwrap());
            }
            for _ in 0..4 {
                harness.driver.press_stroke(parse("Down").unwrap());
            }
            harness.driver.press_stroke(parse("Return").unwrap());
            harness.driver.advance_time(0);
            let drained = harness.engine.drain();
            assert_eq!(drained.len(), 1);
            assert!(matches!(
                &drained[0],
                taskboard_domain::StateCommand::UpdateTask {
                    changes: taskboard_domain::TaskChanges {
                        importance: Some(Some(taskboard_domain::Importance::High)),
                        ..
                    },
                    ..
                }
            ));
            assert!(
                !window.get_task_model().importance_open,
                "the commit closed the picker"
            );
            assert!(!facts.get_open(), "the flyout unmounted");
        },
    );
}

/// US-6/S2: Escape closes the open picker through the widget's
/// dismissal seam (the decline arm hands the stroke to the field) and
/// dispatches nothing — the focus restore's deep assertions stay
/// `us1_s1_picker_close_restores_the_invoking_field`'s (unchanged
/// oracle; one behavior, one test).
#[test]
fn us6_s2_escape_closes_the_dropdown_without_dispatching() {
    let (_fx, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = Harness::mount(SlintDriver::default(), state);
            label_journey_mount(&mut harness);
            let window = harness.handle.window();
            window.invoke_task_importance_edit_asked();
            harness.driver.advance_time(0);
            let facts = window.global::<taskboard_ui_slint::DropdownFacts>();
            assert!(facts.get_open());
            harness.driver.press_stroke(parse("Escape").unwrap());
            harness.driver.advance_time(0);
            assert!(
                !window.get_task_model().importance_open,
                "the picker closed"
            );
            assert!(!facts.get_open(), "the flyout unmounted");
            assert!(
                harness.engine.drain().is_empty(),
                "Escape dismisses without dispatching"
            );
        },
    );
}

/// US-6/S3: the selector ladder on the detail view — the arrows move
/// the highlight (the `DropdownLadder` seam), Return selects, Escape
/// closes only (the decline arm proves the keys reach the field, D-7).
#[test]
fn us6_s3_the_priority_dropdown_ladder_moves_selects_and_closes() {
    let (_fx, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = Harness::mount(SlintDriver::default(), state);
            label_journey_mount(&mut harness);
            let window = harness.handle.window();
            window.invoke_task_importance_edit_asked();
            harness.driver.advance_time(0);
            let facts = window.global::<taskboard_ui_slint::DropdownFacts>();
            let ladder = window.global::<taskboard_ui_slint::DropdownLadder>();
            assert!(facts.get_open());
            let anchor = facts.get_highlight();
            let nonce = ladder.get_moves();
            harness.driver.press_stroke(parse("Down").unwrap());
            assert_eq!(
                facts.get_highlight(),
                anchor + 1,
                "Down moved the highlight"
            );
            assert!(
                ladder.get_moves() > nonce,
                "every move bumped the ladder's typed counter"
            );
            // Return on the anchor row selects (the vocabulary index
            // is the row index; the unset twin is 0).
            harness.driver.press_stroke(parse("Return").unwrap());
            harness.driver.advance_time(0);
            assert!(!facts.get_open(), "the select closed the flyout");
            assert!(matches!(
                &harness.engine.drain()[..],
                [taskboard_domain::StateCommand::UpdateTask { .. }]
            ));
            // Escape on a fresh open closes only — no selection.
            window.invoke_task_importance_edit_asked();
            harness.driver.advance_time(0);
            assert!(facts.get_open());
            harness.driver.press_stroke(parse("Escape").unwrap());
            harness.driver.advance_time(0);
            assert!(!facts.get_open());
            assert!(harness.engine.drain().is_empty(), "Escape never selects");
        },
    );
}

/// US-6/S4: the urgency field is the mirror twin — its edit intent
/// opens its own consumer kind and its pick commits the urgency mask.
#[test]
fn us6_s4_the_urgency_dropdown_pick_commits_the_urgency_mask() {
    let (_fx, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = Harness::mount(SlintDriver::default(), state);
            label_journey_mount(&mut harness);
            let window = harness.handle.window();
            window.invoke_task_urgency_edit_asked();
            harness.driver.advance_time(0);
            let facts = window.global::<taskboard_ui_slint::DropdownFacts>();
            assert!(facts.get_open());
            assert_eq!(
                facts.get_consumer(),
                taskboard_ui_slint::DropdownConsumer::TaskUrgency,
                "the urgency kind opened, not the importance twin"
            );
            for _ in 0..5 {
                harness.driver.press_stroke(parse("Up").unwrap());
            }
            harness.driver.press_stroke(parse("Return").unwrap());
            harness.driver.advance_time(0);
            assert!(matches!(
                &harness.engine.drain()[..],
                [taskboard_domain::StateCommand::UpdateTask {
                    changes: taskboard_domain::TaskChanges {
                        urgency: Some(None),
                        ..
                    },
                    ..
                }]
            ));
        },
    );
}

/// US-14/S1: `label.manage` opens the labels overlay over the viewed
/// task; the roster renders the board's live labels.
#[test]
fn us14_s1_label_manage_opens_the_overlay_with_the_roster() {
    let (_fx, state, _green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        assert!(window.get_task_model().labels_open);
        assert_eq!(
            window.get_label_overlay_rows().row_count(),
            2,
            "the board's live labels render as roster rows"
        );
    });
}

/// US-14/S2: the roster toggle dispatches the pair by the row's
/// pushed state — the unassigned row's toggle routes `AssignLabel`
/// with the id resolved from the pass's table.
#[test]
fn us14_s2_the_roster_toggle_dispatches_the_pair() {
    let (_fx, state, _green, red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        // Row order is canonical (BTreeMap by id): row 1 is `red`
        // (unassigned) in this fixture's id order.
        window.invoke_labels_overlay_row_toggled(1);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::AssignLabel { label, .. }] if *label == red
        ));
    });
}

/// US-14/S3: the detail chip's × routes `UnassignLabel` over the
/// view's subject (the section always names its subject).
#[test]
fn us14_s3_the_chip_unassign_routes_the_exact_verb() {
    let (fx, state, green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_chip_unassign_clicked(0);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::UnassignLabel { task, label }] if *task == fx.task0 && *label == green
        ));
    });
}

/// US-15/S1: the create form commits `CreateLabel` with the subject
/// board's id, the typed title, and the armed swatch's exact hex.
#[test]
fn us15_s1_the_create_form_commits_createlabel() {
    let (fx, state, _green, _red) = label_journey_state();
    let board = state
        .stacks
        .get(&state.tasks.get(&fx.task0).expect("task").stack)
        .expect("stack")
        .board;
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_add_requested();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_title_edited(slint::SharedString::from("urgent"));
        // The derived palette's blue base (D-5): the ladder is
        // ladder-major [darker, base, lighter], so the base sits at
        // derived index 4 (9x3 grid, base row 1).
        window.invoke_labels_overlay_swatch_clicked(4);
        assert!(window.invoke_labels_overlay_form_commit_requested());
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::CreateLabel { board: b, title, color }]
                if *b == board && title == "urgent" && color.as_str() == "3a70d6"
        ));
    });
}

/// US-15/S2: the edit form commits the sparse `UpdateLabel` — only
/// the changed slot set.
#[test]
fn us15_s2_the_edit_form_commits_the_sparse_mask() {
    let (_fx, state, green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_edit_requested(0);
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_title_edited(slint::SharedString::from("verde"));
        assert!(window.invoke_labels_overlay_form_commit_requested());
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::UpdateLabel {
                id,
                changes: taskboard_domain::LabelChanges {
                    title: Some(_),
                    color: None,
                },
            }] if *id == green
        ));
    });
}

/// US-15/S3: the armed delete — first activation arms (nothing
/// dispatches, the strip's mirror reads the row), Confirm dispatches
/// `DeleteLabel` verbatim (`NotUndoable(RestoreClass)` — the staging
/// is the r2 grammar's requirement).
#[test]
fn us15_s3_the_armed_delete_stages_then_confirms() {
    let (_fx, state, green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_delete_clicked(0);
        harness.driver.advance_time(0);
        assert!(window.get_label_overlay_armed_index() >= 0);
        assert_eq!(harness.engine.drain().len(), 0, "arming dispatches nothing");
        window.invoke_labels_overlay_delete_clicked(window.get_label_overlay_armed_index());
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::DeleteLabel { id }] if *id == green
        ));
    });
}

// -- tag-color UX plan (US-1/W-1, #839): the free-form colour field --

/// US-1/AC-1 (tag-color plan W-1): the field path commits the exact
/// parsed colour — a mixed-case draft mints to the stored lowercase
/// (the domain `Color::parse` normalization) — and the palette path
/// commits the identical payload shape (one vocabulary, both
/// pickers).
#[test]
fn us1_ac1_the_form_commits_the_exact_parsed_colour() {
    let (fx, state, _green, _red) = label_journey_state();
    let board = state
        .stacks
        .get(&state.tasks.get(&fx.task0).expect("task").stack)
        .expect("stack")
        .board;
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_add_requested();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_title_edited(slint::SharedString::from("mint"));
        // The field path: a mixed-case six-hex draft.
        window.invoke_labels_overlay_colour_edited(slint::SharedString::from("31CC7C"));
        assert!(
            window.get_label_overlay_colour_valid(),
            "the six-hex draft is the typed valid echo"
        );
        assert!(window.invoke_labels_overlay_form_commit_requested());
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(
            matches!(
                &drained[..],
                [taskboard_domain::StateCommand::CreateLabel { board: b, title, color }]
                    if *b == board && title == "mint" && color.as_str() == "31cc7c"
            ),
            "the committed payload is the minted (normalized) draft"
        );

        // The palette path commits the same funnel's exact payload
        // shape (AC-1's two-pickers agreement).
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_add_requested();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_title_edited(slint::SharedString::from("sw"));
        // The derived palette's red base (D-5): derived index 7 (base
        // row 2 of the ladder-major 9x3 grid).
        window.invoke_labels_overlay_swatch_clicked(7);
        // AC-4: the field reflects the swatch's exact value.
        harness.driver.advance_time(0);
        assert_eq!(
            window.get_label_overlay_form_colour().as_str(),
            taskboard_ui_slint::presentation::SWATCHES[2],
            "the field's pushed draft is the swatch's exact hex"
        );
        assert!(window.invoke_labels_overlay_form_commit_requested());
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::CreateLabel { title, color, .. }]
                if title == "sw" && color.as_str() == taskboard_ui_slint::presentation::SWATCHES[2]
        ));
    });
}

/// US-1/AC-2 (tag-color plan W-1): an invalid colour draft renders the
/// typed invalid echo (the validity flag down, the preview
/// transparent) and the commit is the typed inert — nothing dispatches,
/// the form stays open.
#[test]
fn us1_ac2_invalid_colour_renders_the_typed_echo_and_commits_nothing() {
    let (_fx, state, _green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_add_requested();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_title_edited(slint::SharedString::from("bad"));
        window.invoke_labels_overlay_colour_edited(slint::SharedString::from("#fff"));
        harness.driver.advance_time(0);
        assert!(
            !window.get_label_overlay_colour_valid(),
            "the invalid draft renders the typed invalid echo"
        );
        assert_eq!(
            window.get_label_overlay_colour_preview(),
            slint::Color::from_argb_u8(0, 0, 0, 0),
            "the preview echo is transparent for an invalid draft"
        );
        assert!(
            !window.invoke_labels_overlay_form_commit_requested(),
            "the commit is the typed inert"
        );
        assert_eq!(harness.engine.drain().len(), 0, "nothing dispatches");
        assert!(window.get_label_overlay_form_open(), "the form stays open");
        // The commit-funnel still refuses after the palette path:
        // an invalid draft cannot sneak in via `swatch-selected`.
        window.invoke_labels_overlay_colour_edited(slint::SharedString::from("zzzzzz"));
        assert!(!window.invoke_labels_overlay_form_commit_requested());
        assert_eq!(harness.engine.drain().len(), 0);
    });
}

// -- tag-color UX plan (US-2/W-2, #839): the roster-only board mount --

/// US-2/AC-1 (tag-color plan W-2): the board menu row — and its
/// Ctrl+L key — opens the labels overlay in roster-only mode over the
/// selected board: the live roster renders and the assignment
/// toggles are absent (the shows-assignment flag down, every row's
/// assigned bit false — structural, the row-set composition).
#[test]
fn us2_ac1_board_menu_opens_the_roster_only_overlay() {
    let (_fx, state, _green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        let window = harness.handle.window();
        assert_eq!(window.get_current_view(), View::Board);
        // The click leg: the menu row routes the same action (click
        // == key — the seam's own grammar).
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        assert!(
            window.get_label_overlay_open(),
            "the roster-only mount opens over the board surface"
        );
        assert_eq!(
            window.get_label_overlay_rows().row_count(),
            2,
            "the board's live roster renders"
        );
        assert!(
            !window.get_label_overlay_shows_assignment(),
            "the roster-only mount shows no assignment toggles"
        );
        for i in 0..2 {
            let row = window.get_label_overlay_rows().row_data(i).expect("row");
            assert!(!row.assigned, "board-mount rows carry no assignment");
        }
        // Escape closes (the ladder's last rung; nothing dispatches).
        harness
            .handle
            .dispatch_action(ActionId::LabelOverlayDismiss);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_label_overlay_open());
        harness.assert_commands(&[]);

        // The key leg: the preset's own Ctrl+L binding in the Board
        // context opens the same mount.
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::LabelManage,
        );
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_label_overlay_open(),
            "the preset key opens the roster-only mount"
        );
    });
}

/// US-2/AC-2 (tag-color plan W-2): the roster-only mount's forms
/// commit the exact label commands with the board subject — create
/// (the selected board IS the create subject), the sparse edit, and
/// the staged delete (the #840 armed-identity grammar composing).
#[test]
fn us2_ac2_roster_only_commits_the_exact_label_commands() {
    let (_fx, state, green, red) = label_journey_state();
    let board = state
        .stacks
        .get(&state.tasks.values().next().expect("task").stack)
        .expect("stack")
        .board;
    support::harness::run_journey(state, move |harness| {
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);

        // Create: the roster-only mount's create form.
        window.invoke_labels_overlay_add_requested();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_title_edited(slint::SharedString::from("board-made"));
        // The derived palette's yellow base (D-5): derived index 10
        // (base row 3 of the ladder-major 9x3 grid).
        window.invoke_labels_overlay_swatch_clicked(10);
        assert!(window.invoke_labels_overlay_form_commit_requested());
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::CreateLabel { board: b, title, color }]
                if *b == board && title == "board-made"
                    && color.as_str() == taskboard_ui_slint::presentation::SWATCHES[3]
        ));

        // Edit: the seeded form over the board roster.
        window.invoke_labels_overlay_edit_requested(1);
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_title_edited(slint::SharedString::from("rouge"));
        assert!(window.invoke_labels_overlay_form_commit_requested());
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::UpdateLabel {
                id,
                changes: taskboard_domain::LabelChanges {
                    title: Some(_),
                    color: None,
                },
            }] if *id == red
        ));

        // The staged delete (US-2/S2): arm dispatches nothing, the
        // confirm dispatches the exact DeleteLabel.
        window.invoke_labels_overlay_delete_clicked(0);
        harness.driver.advance_time(0);
        assert!(window.get_label_overlay_armed_index() >= 0);
        assert_eq!(harness.engine.drain().len(), 0, "arming dispatches nothing");
        window.invoke_labels_overlay_delete_clicked(window.get_label_overlay_armed_index());
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::DeleteLabel { id }] if *id == green
        ));
    });
}

/// US-2/AC-3 (tag-color plan W-2): the Escape ladder per the r3
/// grammar over the roster-only mount — the armed delete's Escape
/// disarms first, the next rung closes the overlay (the #840 cleared
/// identity composing; nothing dispatches anywhere).
#[test]
fn us2_ac3_roster_only_escape_ladders() {
    let (_fx, state, _green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_delete_clicked(0);
        harness.driver.advance_time(0);
        assert!(window.get_label_overlay_armed_index() >= 0, "armed");

        // Rung one: the dismissal action disarms the strip.
        harness
            .handle
            .dispatch_action(ActionId::LabelOverlayDismiss);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(window.get_label_overlay_open(), "the overlay stays");
        assert!(
            window.get_label_overlay_armed_index() < 0,
            "the armed strip disarmed"
        );

        // Rung two: the overlay closes.
        harness
            .handle
            .dispatch_action(ActionId::LabelOverlayDismiss);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(!window.get_label_overlay_open());
        harness.assert_commands(&[]);
    });
}

// -- UX remediation chunk 4 (UX R-4 D-1/D-4/D-5, #791/#794/#795) --

/// US-12/S1 (UX R-4 D-1, #791): the opener arms the swatch strip over
/// the selected board — nothing dispatches, the strip mounts with the
/// current color's ring (structural: the open fact + the empty drain).
#[test]
fn us12_s1_board_color_edit_arms_the_swatch_strip() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::BoardColorEdit);
        assert!(
            harness.handle.window().get_board_color_strip_open(),
            "the strip mounts on the opener"
        );
        harness.assert_commands(&[]);
    });
}

/// US-12/S2 (UX R-4 D-1): a swatch click dispatches the exact
/// `SetBoardColor` (the palette's hex — never free text) and closes
/// the strip.
#[test]
fn us12_s2_swatch_pick_commits_setboardcolor_and_closes() {
    let (_fixture, state) = fixture::journey_state();
    let board = state.boards.values().next().expect("fixture board").id;
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::BoardColorEdit);
        // The derived palette's blue base (D-5): derived index 4 (base
        // row 1 of the ladder-major 9x3 grid).
        harness.handle.window().invoke_board_color_picked(4);
        harness.assert_commands(&[StateCommand::SetBoardColor {
            board,
            color: taskboard_domain::Color::new("3a70d6"),
        }]);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "the commit closes the strip"
        );
    });
}

/// US-12/S3 (UX R-4 D-1): the dismissal (outside click's seam)
/// disarms with nothing dispatched; re-arming works (the verb is
/// self-reversing — the recovery path).
#[test]
fn us12_s3_strip_dismissal_dispatches_nothing_and_rearm_works() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.handle.window().invoke_board_color_strip_dismissed();
        harness.assert_commands(&[]);
        assert!(!harness.handle.window().get_board_color_strip_open());
        harness.press(ActionId::BoardColorEdit);
        assert!(harness.handle.window().get_board_color_strip_open());
    });
}

/// US-8/S2 (UX R-4 D-5, #795): on a non-empty board the preset action
/// is the typed no-op — nothing drains (the dispatch-time gate's safe
/// side; the CTA never renders here, but the key could).
#[test]
fn us8_s2_preset_on_nonempty_board_is_the_typed_noop() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::BoardDefaultPreset);
        harness.assert_commands(&[]);
    });
}

/// US-2/S4 (UX R-4 D-4, #794): the target-free `BoardSelect` stroke
/// opens the switcher flyout; the walk's Return routes the highlighted
/// row's selection (the segment seam's route) and closes with the
/// selection moved; Escape closes with nothing dispatched.
#[test]
fn us2_s4_target_free_board_select_opens_flyout_and_return_selects() {
    let mut state = AppState::default();
    state_board(
        &mut state,
        uuid::uuid!("00000000-0000-0000-0000-000000000001"),
        "live one",
        None,
    );
    state_board(
        &mut state,
        uuid::uuid!("00000000-0000-0000-0000-000000000002"),
        "live two",
        None,
    );
    support::harness::run_journey(state, move |harness| {
        // The bare stroke: the flyout arms (BoardBarFacts.open).
        harness.press(ActionId::BoardSelect);
        assert!(
            bar_facts(&*harness).get_open(),
            "the target-free stroke opened the flyout"
        );
        let before = harness.handle.window().get_board_bar_model().selected;
        // The walk: Down moves the highlight off the anchor.
        harness.stroke(parse("Down").expect("Down"));
        let walked = bar_facts(&*harness).get_highlight();
        assert_ne!(walked, before, "the Down arm moved the walk");
        // Return: the walked row's selection routes and the flyout
        // closes.
        harness.stroke(parse("Return").expect("Return"));
        assert_eq!(
            harness.handle.window().get_board_bar_model().selected,
            walked,
            "the walked row is the selection"
        );
        assert!(!bar_facts(&*harness).get_open(), "Return closed the flyout");
        harness.assert_commands(&[]);
        // Escape closes with nothing dispatched.
        harness.press(ActionId::BoardSelect);
        assert!(bar_facts(&*harness).get_open());
        harness.stroke(parse("Escape").expect("Escape"));
        assert!(!bar_facts(&*harness).get_open(), "Escape closed the flyout");
        harness.assert_commands(&[]);
    });
}

/// US-6/S2 (UX R-4 D-8, #796): the today-row context menu extends with
/// the re-commit row (today-only — the extension composition is
/// pinned adapter-side); this journey drives the action through the
/// today seam's route and pins the exact due write.
#[test]
fn us6_s2_today_row_menu_and_preset_key_recommit() {
    // `today_overdue_state`, not `journey_state` (#843, C2 stage-2
    // diagnosis 2026-11-17): the journey drives the re-commit and then
    // context-requests both the *re-committed* row and a surviving
    // control row. Re-anchored 2026-11-18 (#893, the chunk plan D5 —
    // strengthening, never weakening): under the last-covered-instant
    // mint the re-committed row no longer leaves the matrix — it moves
    // overdue → due-today — so the menu is now asserted on the
    // re-committed row itself (section 1, row 0), not on an unrelated
    // surviving row; the second overdue row stays as the control that
    // proves the matrix geometry.
    let now = fixture::PINNED_NOW;
    let (_fixture, state, _walked) = fixture::today_overdue_state_at(now);
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            clock: Some(now),
            ..UiSettings::default()
        },
        move |harness| {
            // The today surface (the verb binds ContextId::Today only).
            harness.press(ActionId::ViewToday);
            assert_eq!(
                today_section_counts(&*harness),
                vec![2, 0, 0, 0, 0],
                "the two overdue control rows open the matrix"
            );
            // Focus a today row (the click seam: click ≡ key's focus
            // half — section 0 is the overdue section, row 0 the
            // fixture's first overdue task).
            harness.handle.window().invoke_today_row_clicked(0, 0);
            // The preset key route: the exact due write (S1's
            // assertion shape, driven through the today surface's
            // focused row) — pinned structurally to the fixture's own
            // frozen day facts (no wall clock anywhere).
            let before = harness.engine.drain().len();
            harness.press(ActionId::TaskDueToday);
            let drained = harness.engine.drain();
            assert_eq!(drained.len(), before + 1);
            let calendar = fixture::harness_calendar();
            let window =
                taskboard_domain::days::day_window(now, calendar.day_start_time, calendar.offset);
            let stamp = taskboard_domain::days::last_covered_instant(window.1);
            assert!(
                matches!(
                    &drained[before],
                    taskboard_domain::StateCommand::UpdateTask {
                        changes: taskboard_domain::TaskChanges {
                            duedate: Some(Some(stamped)),
                            ..
                        },
                        ..
                    } if *stamped == stamp
                ),
                "the re-commit stamps the day's last covered instant"
            );
            harness.engine.settle(&harness.handle);
            assert_eq!(
                today_section_counts(&*harness),
                vec![1, 0, 1, 0, 0],
                "the re-committed row moved within Today, the control stayed overdue"
            );
            // The today-row context menu carries the re-commit row at
            // its *new* position — section 1 (due-today), row 0 (the
            // today-only extension; the card menus' negative is the
            // adapter composition pin).
            harness
                .handle
                .window()
                .invoke_today_row_context_requested(1, 0, 10.0, 10.0);
            let entries = keyboard(&*harness).get_menu_entries();
            let ids: Vec<String> = (0..entries.row_count())
                .filter_map(|i| entries.row_data(i))
                .map(|row| row.action.to_string())
                .collect();
            assert!(
                ids.iter().any(|id| id == "task.due-today"),
                "the re-committed row's menu offers the re-commit"
            );
            // The control row (overdue section 0, row 0) still
            // resolves its own menu request — the geometry witness.
            harness
                .handle
                .window()
                .invoke_today_row_context_requested(0, 0, 10.0, 10.0);
            let entries = keyboard(&*harness).get_menu_entries();
            let ids: Vec<String> = (0..entries.row_count())
                .filter_map(|i| entries.row_data(i))
                .map(|row| row.action.to_string())
                .collect();
            assert!(
                ids.iter().any(|id| id == "task.due-today"),
                "the control row's menu still resolves"
            );
        },
    );
}

/// The raw right-click face (#2092): a raw right-button press at a
/// today `TaskCard`'s realized point opens the row's context menu —
/// the ROUTING pin beside the seam twin above. `right_click_by_label`'s
/// `point_of` idiom records the point before any overlay mounts; the
/// menu-mount bit and the root level are the same typed reads the
/// board twin asserts, and one action-id membership fact
/// (`model_snapshot`) pins WHICH menu routed — a root-level
/// `menu_open` bit alone cannot tell the row's context menu from any
/// other root-level menu. The menu's full contents stay the seam
/// journeys' pinned domain.
#[test]
fn the_raw_right_click_opens_the_today_row_context_menu() {
    let (_fixture, mut state) = fixture::journey_state();
    // Fixture hygiene (the walk fixtures' `entries.clear()` idiom):
    // `journey_state`'s DR-5/4 substrate holds an OPEN tracking entry
    // on task-1, and the tracked-today strip row it mounts shares the
    // card's a11y label while owning no context menu (it is a
    // PressableRow, not a TaskCard). The journey addresses the TASK
    // CARD, so the strip seed is cleared before the mount — the
    // label's first candidate is then the card's own surface.
    state.tracking.entries.clear();
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        right_click_by_label(&mut *harness, "task-1");
        assert!(
            keyboard(&*harness).get_menu_open(),
            "the raw right-click at the row's point opens the context menu"
        );
        assert_eq!(
            keyboard(&*harness).get_menu_active_group(),
            -1,
            "the menu opens at root level"
        );
        assert!(
            model_snapshot(&*harness)
                .iter()
                .any(|id| id == "task.due-today"),
            "the opened menu is the row's own context menu"
        );
    });
}

// ---- keymap parity (ux-r8 chunk 1; keymap-parity plan §4) --------------

/// Whether the description editor flow is armed on the mounted detail.
fn description_open(harness: &Harness) -> bool {
    harness
        .handle
        .window()
        .get_task_model()
        .description_edit_open
}

/// A detail open over the fixture's first board card, through the
/// preset's own rows (the journeys' shared prelude): focus the first
/// card, activate it into the detail.
fn open_detail_first_card(harness: &mut Harness, preset: taskboard_ui_slint::keymap::Preset) {
    press_preset(harness, preset, ActionId::NavFocusDown);
    press_preset(harness, preset, ActionId::TaskEdit);
    harness.driver.advance_time(0);
    assert_eq!(
        harness.handle.window().get_current_view(),
        View::TaskDetail,
        "the detail is open"
    );
}

/// #893 (the chunk plan D6, the issue's instrumented repro): the
/// today re-commit on the fixture's single overdue row keeps the row
/// *in* Today — it moves within the matrix (overdue → due-today),
/// never out of it. Red under the exclusive-end write (the matrix
/// rebuilt `[0, 0, 0, 0]`: the stamp equalled the window's excluded
/// end), green under the last-covered-instant mint. Typed structural
/// facts only: the drained `UpdateTask` stamp is pinned against the
/// fixture's own frozen day window (the mount clock is frozen at
/// `PINNED_NOW` — no wall clock anywhere), and the section counts are
/// row counts, not phrases.
#[test]
fn us6_s2_recommit_keeps_the_row_in_today() {
    let now = fixture::PINNED_NOW;
    let (_fixture, state) = fixture::journey_state_at(now);
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            clock: Some(now),
            ..UiSettings::default()
        },
        move |harness| {
            harness.press(ActionId::ViewToday);
            assert_eq!(
                today_section_counts(&*harness),
                vec![1, 0, 0, 0, 0],
                "the fixture's single overdue row opens the matrix"
            );
            // Focus the overdue row (section 0, row 0) and re-commit.
            harness.handle.window().invoke_today_row_clicked(0, 0);
            let before = harness.engine.drain().len();
            harness.press(ActionId::TaskDueToday);
            let drained = harness.engine.drain();
            assert_eq!(drained.len(), before + 1);
            // The stamp oracle is the fixture's own day facts: the
            // frozen window's last covered instant, computed through
            // the same domain vocabulary the adapter reads.
            let calendar = fixture::harness_calendar();
            let window =
                taskboard_domain::days::day_window(now, calendar.day_start_time, calendar.offset);
            let stamp = taskboard_domain::days::last_covered_instant(window.1);
            assert!(
                matches!(
                    &drained[before],
                    taskboard_domain::StateCommand::UpdateTask {
                        changes: taskboard_domain::TaskChanges {
                            duedate: Some(Some(stamped)),
                            ..
                        },
                        ..
                    } if *stamped == stamp
                ),
                "the re-commit stamps the day's last covered instant"
            );
            harness.engine.settle(&harness.handle);
            assert_eq!(
                today_section_counts(&*harness),
                vec![0, 0, 1, 0, 0],
                "the row moved within Today (overdue 0, due-today 1), not out of it"
            );
        },
    );
}

// RETIRED (J3 R-3, 2026-11-19, round 9 chunk 9):
// `us1_s1_emacs_motion_rows_step_the_walks` asserted the detail's *subject*
// walk — retired by the census-dated round-8 D-2 supersession
// (docs/ux-surface-census.org `nav.item_walk`, SUPERSEDED 2026-11-19); the
// replacement journey — the control walk pinned with the subject —
// lands in the nominated evidence file `focus_law_journeys.rs`
// (::us1_s1_taskdetail_directional_rows_walk_the_ladder_subject_pinned).
/// US-1/AC-2 (keymap-parity plan W-1) — the Settings field walk: all
/// four emacs chords resolve over the settings chain and step the
/// control walk with zero commands (the walk is view-internal; the
/// traversal mechanics' own layer is the walk unit tests and the
/// focus-coverage suite — one behaviour, one test, lowest layer).
#[test]
fn us1_ac2_settings_control_walk_rows_step() {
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
            press_preset(&mut *harness, preset, ActionId::AppSettings);
            harness.driver.advance_time(0);
            assert_eq!(
                harness.handle.window().get_current_view(),
                View::Settings,
                "the settings surface is open"
            );
            // The retune (J3 US-1, round 9 chunk 9): emacs' four
            // directional chords carry the settings walk (C-f/C-b
            // read left/right, C-n/C-p down/up — all the control
            // walk at Settings).
            for action in [
                ActionId::NavFocusRight,
                ActionId::NavFocusRight,
                ActionId::NavFocusLeft,
                ActionId::NavFocusLeft,
                ActionId::NavFocusDown,
                ActionId::NavFocusUp,
            ] {
                press_preset(&mut *harness, preset, action);
                harness.driver.advance_time(0);
            }
            assert_eq!(
                harness.handle.window().get_current_view(),
                View::Settings,
                "the walk stays on the settings surface"
            );
            harness.assert_commands(&[]);
        },
    );
}

// RETIRED (J3 R-3, 2026-11-19, round 9 chunk 9):
// `us2_s1_menu_first_last_matches_the_key_route` asserted the detail's
// first/last subject jumps — retired with the subject walk (the same
// census-dated supersession; the board's first/last jump journeys remain).
/// US-3/S1 (keymap-parity plan W-3) — the due/scheduled shortcuts arm
/// the editor exactly like the row affordance: the same funnel state
/// (armed window, seeded buffer — empty for the fixture's dateless
/// task, the §8 invariant's honest arm) from both fronts, and Escape
/// settles per the existing ladder.
#[test]
fn us3_s1_due_shortcut_arms_the_editor_like_the_row() {
    let (_fixture, state) = fixture::golden_state();
    let preset = taskboard_ui_slint::keymap::Preset::Standard;
    support::harness::run_journey_with_settings(
        state.clone(),
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
            keymap_preset: preset,
            ..UiSettings::default()
        },
        move |harness| {
            open_detail_first_card(&mut *harness, preset);

            // The key front: F5 arms the due editor; the buffer is
            // seeded with the field's current value (empty — the task
            // is dateless).
            press_preset(&mut *harness, preset, ActionId::TaskDueEdit);
            harness.driver.advance_time(0);
            let model = harness.handle.window().get_task_model();
            assert!(model.due_open, "F5 arms the due editor");
            let seeded = model.due_text.to_string();
            // The default-open picker phase (round-3 D10): Escape steps
            // back to the armed field first, the second Escape is the
            // clean close (the r4 D25 ladder).
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_task_model().due_open,
                "Escape settles the editor"
            );

            // The pointer front: the row affordance's funnel state is
            // byte-identical (one Adapter method, both fronts).
            harness.driver.click_by_label("Edit due date");
            harness.driver.advance_time(0);
            let model = harness.handle.window().get_task_model();
            assert!(model.due_open, "the row affordance arms the editor");
            assert_eq!(
                model.due_text.to_string(),
                seeded,
                "the seeded buffer is the funnel's, identical from both fronts"
            );
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);

            // The scheduled twin: F6 arms the start-date editor, the
            // same funnel over the other field.
            press_preset(&mut *harness, preset, ActionId::TaskScheduledEdit);
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_task_model().scheduled_open,
                "F6 arms the scheduled editor"
            );
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_task_model().scheduled_open,
                "Escape settles the scheduled editor"
            );
            harness.assert_commands(&[]);
        },
    );
}

/// US-3/S2 (keymap-parity plan W-3) — the description shortcut arms
/// the editor like the field's affordance: the `EditDescription` flow
/// state from both fronts, the TEXT settle rule unchanged (Escape
/// discards).
#[test]
fn us3_s2_description_shortcut_arms_the_editor() {
    let (_fixture, state) = fixture::golden_state();
    let preset = taskboard_ui_slint::keymap::Preset::Standard;
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
            keymap_preset: preset,
            ..UiSettings::default()
        },
        move |harness| {
            open_detail_first_card(&mut *harness, preset);

            // The key front: F7 arms the description editor.
            press_preset(&mut *harness, preset, ActionId::TaskDescriptionEdit);
            harness.driver.advance_time(0);
            assert!(
                description_open(&*harness),
                "F7 arms the description editor"
            );
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            assert!(
                !description_open(&*harness),
                "Escape discards (the TEXT settle rule)"
            );

            // The pointer front: the field's own affordance arms the
            // identical flow.
            harness.driver.click_by_label("Edit description");
            harness.driver.advance_time(0);
            assert!(
                description_open(&*harness),
                "the affordance arms the same editor"
            );
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[]);
        },
    );
}

/// US-3/S3 (keymap-parity plan W-3), re-pinned by the wave-1 D-1
/// retirement (keymap wave 1 chunk 2, #1626/#1625): the clock
/// shortcut is the ONE toggle now — `Ctrl+F9` dispatches
/// `StartTracking` over the viewed subject, the second press the
/// payload-free `StopTracking`; from the Today context the toggle's
/// row resolves (the card context) and routes the same commands over
/// the carried focus (the two honest sources: the focus survives the
/// view jump).
#[test]
fn us3_s3_clock_shortcuts_route_the_exact_commands() {
    let (fixture, state) = fixture::golden_state();
    let task0 = fixture.task0;
    let preset = taskboard_ui_slint::keymap::Preset::Standard;
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
            keymap_preset: preset,
            ..UiSettings::default()
        },
        move |harness| {
            open_detail_first_card(&mut *harness, preset);
            press_preset(&mut *harness, preset, ActionId::TaskTrackToggle);
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::StartTracking {
                task: task0,
                kind: taskboard_domain::tracking::TimeEntryKind::Work,
            }]);
            // The toggle's stop half resolves from the projected
            // tracking state — settle the asserted start into the
            // snapshot before the second press (the journey
            // continuity law; us5_s1's pattern).
            harness.engine.settle(&harness.handle);
            press_preset(&mut *harness, preset, ActionId::TaskTrackToggle);
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::StopTracking]);
            harness.engine.settle(&harness.handle);

            // The Today row resolves (the toggle's Today
            // context) and routes the same commands over the carried
            // focus (the two honest sources: the focus survives the
            // view jump).
            press_preset(&mut *harness, preset, ActionId::ViewToday);
            harness.driver.advance_time(0);
            press_preset(&mut *harness, preset, ActionId::TaskTrackToggle);
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::StartTracking {
                task: task0,
                kind: taskboard_domain::tracking::TimeEntryKind::Work,
            }]);
            harness.engine.settle(&harness.handle);
            press_preset(&mut *harness, preset, ActionId::TaskTrackToggle);
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::StopTracking]);
        },
    );
}

/// US-3/S4 (keymap-parity plan W-3) — the rule-add shortcut routes the
/// preset buttons' exact funnel: the button's click and the emacs
/// `C-c C-u` both dispatch `AddReminderRule` over the armed one-shot
/// `when` (click ≡ key at the route); the consumed one-shot is the
/// typed inert (the second key press dispatches nothing).
#[test]
fn us3_s4_rule_add_shortcut_arms_the_funnel() {
    let (fixture, state) = fixture::golden_state();
    let task0 = fixture.task0;
    let preset = taskboard_ui_slint::keymap::Preset::Emacs;
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
            keymap_preset: preset,
            ..UiSettings::default()
        },
        move |harness| {
            open_detail_first_card(&mut *harness, preset);

            // The pointer front arms the one-shot `when` and routes:
            // the exact command over the subject.
            harness.handle.window().invoke_rule_add_preset_clicked(0);
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::AddReminderRule {
                task: task0,
                offset: taskboard_domain::ReminderOffset::before(
                    TimeDelta::try_minutes(-5).expect("-5m"),
                )
                .expect("legal offset"),
                at: None,
                insistence: taskboard_domain::Insistence::Normal,
            }]);

            // The key front routes the same action: with the one-shot
            // consumed it is the typed inert — the dispatch gate is
            // surfaced, not silent (the drain stays empty).
            press_preset(&mut *harness, preset, ActionId::ReminderRuleAdd);
            harness.driver.advance_time(0);
            harness.assert_commands(&[]);
        },
    );
}

// -- #2065: the labels form's two closes' census re-baseline legs -----
// The census counts are the oracle (the #1846 caveat: never
// `focused_label()` on text inputs). Both closes leave the overlay
// open on the roster face (the flow never ends, so the flow-end funnel
// is skipped), and the labels panel's changed-height grab is the
// restore — the D20 reset is the direct call, never a settle.

/// US-1/S1's commit face (#2065 row 9): the form commit closes the form
/// child back to the roster face with the title field focused — the
/// field unmounts firing no loss event and the flow stays open, so
/// only the commit seam's D20 reset could re-baseline the census.
/// The commit's own command is `us15_s1_the_create_form_commits_createlabel`'s
/// pin; this leg's behavior is the close's reset.
#[test]
fn us1_s1_labels_form_commit_close_rebaselines_the_census() {
    let (_fx, state, _green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        harness.handle.window().invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_labels_overlay_add_requested();
        harness.driver.advance_time(0);
        click_field_centre(harness, "Label title");
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the clicked title field is the one counted stop"
        );
        harness
            .handle
            .window()
            .invoke_labels_overlay_title_edited(slint::SharedString::from("urgent"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .invoke_labels_overlay_form_commit_requested(),
            "the typed draft committed"
        );
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().labels_open,
            "the overlay stays open on the roster face"
        );
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the commit close's reset re-baselined the text count"
        );
        // The keyboard survived: the overlay's own Escape (the covered
        // flow-end funnel) closes it and the menu chord resolves on the
        // bare view (the #1821 face) — the chord is masked while the
        // overlay holds, so the excursion runs first.
        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().labels_open,
            "the overlay's Escape closed it"
        );
        harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
        harness.driver.advance_time(0);
        assert!(
            keyboard(harness).get_menu_open(),
            "the menu chord resolves right after the labels commit close"
        );
    });
}

/// US-1/S1's cancel face (#2065 row 10): the form cancel closes the
/// form child back to the roster face with the title field focused —
/// the same unmount law as the commit's, so the cancel seam carries
/// the same direct D20 reset.
#[test]
fn us1_s1_labels_form_cancel_close_rebaselines_the_census() {
    let (_fx, state, _green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        harness.handle.window().invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_labels_overlay_add_requested();
        harness.driver.advance_time(0);
        click_field_centre(harness, "Label title");
        assert_eq!(
            harness.text_focus_count(),
            1,
            "the clicked title field is the one counted stop"
        );
        harness
            .handle
            .window()
            .invoke_labels_overlay_form_cancelled();
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().labels_open,
            "the overlay stays open on the roster face"
        );
        assert_eq!(
            harness.text_focus_count(),
            0,
            "the cancel close's reset re-baselined the text count"
        );
        // The keyboard survived the cancel close: the overlay's own
        // Escape closes it and the menu chord resolves on the bare
        // view (the #1821 face).
        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().labels_open,
            "the overlay's Escape closed it"
        );
        harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
        harness.driver.advance_time(0);
        assert!(
            keyboard(harness).get_menu_open(),
            "the menu chord resolves right after the labels cancel close"
        );
    });
}
