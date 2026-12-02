// SPDX-License-Identifier: AGPL-3.0-only

//! Back button, context menu, card checkbox, task tooltips, stack create, divider/resize, headers, add-task ghost, anchor card, sidecar warning, and inactive-stack add-task journeys.

use crate::journeys_support::{click_field_centre, keyboard, tooltip_state};
use crate::support;
use chrono::TimeDelta;
use slint::Model as _;
use support::driver::{DriverOptions, JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::StateCommand;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{UiSettings, View};

/// D12 — the task-detail back button: the click equivalent of
/// `nav.focus-board` (§7.1) returns from the task detail to the board.
#[test]
fn the_back_button_returns_to_the_board() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        // Recorded decision (round-3 chunk 1, plan §6 — F26):
        // task.edit never auto-arms; the editor arms via the
        // `task.title-edit` action.
        harness.handle.dispatch_action(ActionId::TaskTitleEdit);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);
        harness.driver.click_by_label("Back to board");
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the back button routed focus_board"
        );
        // Leaving mid-edit commits the buffer first (the D9
        // leaving rule — the back button is an ordinary leaving
        // effect, no special casing).
        let drained = harness.engine.drain();
        assert!(
            matches!(
                drained.as_slice(),
                [StateCommand::UpdateTask { changes, .. }]
                    if changes.title.as_deref() == Some("task-0")
            ),
            "the leaving commit reached the boundary, got {drained:?}"
        );
    });
}

/// D13 — the right-click task context menu: opening focuses the
/// addressed card, the entries are the Task group's flat page (no
/// parents, no Quit), and invoking "Complete task" routes the exact
/// typed command for the card's task and closes the menu.
#[test]
fn the_context_menu_focuses_and_routes_the_card() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        // The fixture's known card: stack a's second task.
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(
            keyboard(&*harness).get_menu_open(),
            "the context request opened the menu"
        );
        assert!(
            keyboard(&*harness).get_menu_pointer_anchored(),
            "the menu is anchored at the pointer"
        );

        // The entries are the curated grammar (UX-R8 chunk-5
        // US-2/AC-3): core rows + the rare families as submenu
        // parents, no Quit. The fixture's plain task withholds
        // Convert ▸ (no habit/series rows apply) — the empty-page
        // cascade.
        let entries = keyboard(&*harness).get_menu_entries();
        let rows: Vec<_> = (0..entries.row_count())
            .map(|i| entries.row_data(i).expect("row"))
            .collect();
        let parents: Vec<_> = rows
            .iter()
            .filter(|r| r.submenu)
            .map(|r| r.label.clone())
            .collect();
        assert_eq!(
            parents,
            ["Reminders", "Timers", "Entries"],
            "the rendered submenu parents (Convert withheld)"
        );
        assert!(rows.iter().all(|r| r.action != "app.exit"), "no Quit");
        assert!(
            rows.iter()
                .skip_while(|r| !r.submenu)
                .all(|r| r.submenu || r.action == "task.delete"),
            "after the first parent only parents and the destructive row follow"
        );
        assert!(
            rows.last().map(|r| r.action.clone()) == Some("task.delete".into()),
            "the destructive row renders last (BF-W-N2)"
        );
        assert!(
            rows.iter().any(|r| r.action == "task.complete"),
            "the card context offers Complete task"
        );

        // Invoke it: the exact typed command at the boundary, menu
        // closed.
        harness.driver.click_by_label("Complete task");
        harness.assert_commands(&[StateCommand::SetTaskDone {
            id: fixture.task1,
            done: true,
        }]);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the invocation closed the menu"
        );
    });
}

/// R3-F1-half (D6) — the task card's done checkbox: a click toggles
/// the addressed card (`SetTaskDone` true, then false on the round
/// trip), the keyboard's focused-task route produces the same command
/// shape (click ≡ key), and the model round-trip flips
/// `TaskCardModel.done` on the next push — no local checked state
/// anywhere.
#[test]
fn the_card_checkbox_toggles_the_addressed_task() {
    let (fixture, state) = fixture::golden_state();
    // The first card of stack "a": the checkbox click addresses it
    // (find_by_label takes the tree's first match).
    let task0 = state
        .tasks
        .values()
        .find(|task| task.stack == fixture.stack_a && task.order == 0)
        .map(|task| task.id)
        .expect("the fixture's first task");
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);

        // Click the first card's checkbox: the toggled-on command.
        harness.driver.click_by_label("Mark task done");
        harness.assert_commands(&[StateCommand::SetTaskDone {
            id: task0,
            done: true,
        }]);
        // The keyboard's focused-task route produces the same
        // command shape (click ≡ key): task.complete on the
        // focused card sends the same toggled-on SetTaskDone.
        harness.handle.window().invoke_board_task_clicked(0, 0);
        harness.press(ActionId::TaskComplete);
        harness.assert_commands(&[StateCommand::SetTaskDone {
            id: task0,
            done: true,
        }]);

        // The engine applies both toggles (one flip): the model
        // round-trip lands done on the next push, the box offers
        // the undone verb, and the click toggles back off.
        harness.engine.settle(&harness.handle);
        let done_bit = harness
            .handle
            .window()
            .get_board_model()
            .stacks
            .row_data(0)
            .expect("column")
            .tasks
            .row_data(0)
            .expect("card")
            .done;
        assert!(done_bit, "the refresh push flipped the model bit");
        harness.driver.click_by_label("Mark task not done");
        harness.assert_commands(&[StateCommand::SetTaskDone {
            id: task0,
            done: false,
        }]);
    });
}

/// R3-F6 (D4, probe P-B1) — right-clicking a stack's bare card
/// surface (an empty stack's body, the space below the last card)
/// opens the pointer-anchored stack context menu and selects the
/// clicked stack — the header seam's body twin. The probe drives a
/// real right-button press (below the last card of a task-less
/// stack), not the seam invocation.
#[test]
fn the_body_right_click_selects_and_opens_the_stack_menu() {
    let (fixture, mut state) = fixture::golden_state();
    // Stack "b" loses its task: its whole card body is bare surface.
    let stack_b = fixture.stack_b;
    state.tasks.retain(|_, task| task.stack != stack_b);
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let header = harness
            .driver
            .find_all_by_label("b")
            .into_iter()
            .find(support::driver::Element::is_accessible_button)
            .expect("the stack-b header button is present");
        let pos = header.absolute_position();
        let size = header.size();
        // Below the header: the empty stack's bare body.
        #[allow(clippy::cast_precision_loss)]
        let bare_y = pos.y + size.height * 3.0;
        harness
            .driver
            .right_press_at(pos.x + size.width / 2.0, bare_y);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());
        assert!(
            keyboard(&*harness).get_menu_pointer_anchored(),
            "the menu anchors at the pointer"
        );
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            1,
            "the right-click selected the clicked stack"
        );
    });
}

/// R3-F10/11/41 (D5) — the empty-board page: the board bar renders on
/// a zero-stack board (its tab is addressable — the strongest
/// structural proof available; F11 pinned by addressing), the
/// New-stack CTA opens the same flow state the keyboard's route arms,
/// and the preset CTA drains the table's `CreateStack` commands in
/// table order with explicit 0..n orders (titles are domain payloads
/// — asserted as command payloads, not presentation text).
#[test]
fn the_empty_board_renders_bar_ctas_and_the_preset() {
    let state = fixture::empty_board_state();
    support::harness::run_journey(state.clone(), move |harness| {
        harness.driver.set_window_size(1000, 900);

        // The bar: the fresh board's one tab is addressable.
        assert!(
            harness.driver.find_by_label("board").is_some(),
            "the empty board's tab is addressable"
        );

        // The New-stack CTA arms the same flow state the `S`
        // binding does; Escape-like settle closes it.
        harness.driver.click_by_label("New stack");
        assert!(
            harness.handle.window().get_board_model().stack_create_open,
            "the CTA opens the stack-create flow"
        );
        harness.stroke(parse("Escape").expect("Escape"));
        harness.assert_commands(&[]);

        // The preset CTA: the table's stacks, explicit orders.
        harness.driver.click_by_label("Create Default Kanban Setup");
        let drained = harness.engine.drain();
        let mut created: Vec<(&str, i64)> = Vec::new();
        for command in &drained {
            if let StateCommand::CreateStack { title, order, .. } = command {
                created.push((title.as_str(), *order));
            }
        }
        assert_eq!(
            created,
            vec![
                ("Backlog", 0),
                ("To Do", 1),
                ("In Progress", 2),
                ("Done", 3)
            ],
            "the preset's stacks, table order, explicit orders"
        );
    });
}

/// R3-F12 (D3) — an Add Task ghost hover arms the generalized
/// tooltip: pending on enter, visible after the delay with a
/// non-empty description (content never asserted), dismissed on
/// leave. The regular leg's ghost is probed; the compact ghost shares
/// the wiring.
#[test]
fn an_add_task_ghost_hover_arms_the_tooltip() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let ghost = harness
            .driver
            .find_by_label("Add task")
            .expect("the add-task ghost is addressable");
        let pos = ghost.absolute_position();
        let size = ghost.size();
        harness
            .driver
            .hover_at(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
        assert!(
            tooltip_state(&*harness).get_pending(),
            "the hover armed the delay"
        );
        harness.driver.advance_time(600);
        assert!(tooltip_state(&*harness).get_visible(), "the delay fired");
        assert_ne!(
            tooltip_state(&*harness).get_description(),
            "",
            "the description slot is populated"
        );
        harness.driver.hover_at(4.0, 4.0);
        assert!(!tooltip_state(&*harness).get_pending());
        assert!(!tooltip_state(&*harness).get_visible());
    });
}

/// r4 D16/D17 (blanket rule a) — the task view's header row and
/// summary elements arm their tooltips on hover: the done checkbox,
/// the tracking button, and the summary value each arm with a
/// populated description and dismiss on leave. Label content is
/// never asserted.
#[test]
fn the_task_view_header_and_summary_elements_arm_their_tooltips() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);

        for label in ["Mark task done", "Start tracking", "Tracked time total"] {
            let element = harness
                .driver
                .find_by_label(label)
                .unwrap_or_else(|| panic!("{label} is addressable"));
            let pos = element.absolute_position();
            let size = element.size();
            harness
                .driver
                .hover_at(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
            assert!(
                tooltip_state(&*harness).get_pending(),
                "{label}'s hover armed the delay"
            );
            harness.driver.advance_time(600);
            assert!(tooltip_state(&*harness).get_visible(), "{label} showed");
            assert_ne!(
                tooltip_state(&*harness).get_description(),
                "",
                "{label}'s description slot is populated"
            );
            harness.driver.hover_at(4.0, 4.0);
            assert!(!tooltip_state(&*harness).get_pending());
            assert!(!tooltip_state(&*harness).get_visible());
        }
    });
}

/// r4 D21 (F26, acceptance e) — the hover sweep over the chunk's new
/// interactive elements: the four closed cells and the preset chips
/// arm the generalized tooltip (label + description, hint keys where
/// bound), hover shows it after the delay, and moving away hides it.
/// Historical note: the field sites were tip-less when this journey
/// was written (the planned `TextField` tip arm died at stage 3 — the
/// inner `TextInput` accepts its own hover moves, so a sibling
/// `TouchArea` never hovers and one above breaks caret handling).
/// The r3-3.1 chunk landed them via the sibling-cell `TippedField`
/// pair instead; see
/// `.artifacts/plans/2026-11-03-taskview-field-tooltips-plan.md` and
/// the origin report §5 for the history — the field sites' tips are
/// now pinned by `every_task_view_field_editor_carries_its_info_tip`
/// below.
#[test]
fn every_task_view_cell_and_chip_carries_its_info_tip() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);

        // The structural inventory: one distinct tip spot per cell
        // trigger and four chip triggers (the settings sweep's
        // distinct-geometry mechanism — the id query reports the
        // touch subtree too).
        let distinct_spots = |harness: &Harness, id: &str| -> usize {
            let mut spots: Vec<(f32, f32)> = harness
                .driver
                .find_all_by_id(id)
                .iter()
                .map(|tip| {
                    let p = tip.absolute_position();
                    (p.x, p.y)
                })
                .collect();
            spots.sort_by(|a, b| a.partial_cmp(b).expect("no NaN positions"));
            spots.dedup();
            spots.len()
        };
        // The W4 absorption: the four closed cells share the
        // widget's touch anatomy — one tip trigger per cell, four
        // distinct spots over the shared id (the address-only
        // rename per the CheckBox precedent), plus the tracked
        // row's hover-only arm.
        assert_eq!(
            distinct_spots(&*harness, "LabeledValueRow::cell-touch"),
            4,
            "exactly one tip trigger per closed cell"
        );
        assert_eq!(
            distinct_spots(&*harness, "LabeledValueRow::value-touch"),
            1,
            "exactly one hover arm at the tracked row"
        );
        // The W5 absorption: the preset chips are `ActionChip`
        // instances (`RuleList::preset-chip`); one chip per offset,
        // four distinct spots (each carries the widget's tip-armed
        // TouchArea — the probe asserts the posture itself).
        assert_eq!(
            distinct_spots(&*harness, "RuleList::preset-chip"),
            4,
            "each preset chip carries its own tip trigger"
        );

        // The functional legs: hover arms the delay and shows the
        // panel with a populated description; moving away hides.
        let cell = |harness: &Harness, label: &str| {
            let element = harness
                .driver
                .find_by_label(label)
                .unwrap_or_else(|| panic!("{label} is addressable"));
            let pos = element.absolute_position();
            let size = element.size();
            (pos.x + size.width / 2.0, pos.y + size.height / 2.0)
        };
        for label in ["Edit title", "Edit due date", "5m"] {
            let (x, y) = cell(&*harness, label);
            harness.driver.hover_at(x, y);
            harness.driver.advance_time(0);
            assert!(
                tooltip_state(&*harness).get_pending(),
                "{label}'s hover armed the delay"
            );
            harness.driver.advance_time(600);
            assert!(tooltip_state(&*harness).get_visible(), "{label} showed");
            assert_ne!(
                tooltip_state(&*harness).get_description(),
                "",
                "{label}'s description slot is populated"
            );
            harness.driver.hover_at(4.0, 4.0);
            harness.driver.advance_time(0);
            assert!(!tooltip_state(&*harness).get_pending());
            assert!(!tooltip_state(&*harness).get_visible());
        }
    });
}

/// Chunk r3-3.1 — the five field sites (title/description editors,
/// due/scheduled editors, the custom reminder offset) carry their
/// `TippedField` info tips (issue #590; plan
/// `.artifacts/plans/2026-11-03-taskview-field-tooltips-plan.md` §3).
/// The custom-offset square is always mounted (exactly one in the
/// closed view); each open editor adds exactly one distinct square —
/// never zero, never duplicated. Per site the square trails the
/// field as a sibling layout cell (tip.x ≥ field.x + field.width —
/// the mechanism pin: a square inside or over the field's rect would
/// reintroduce the r4 caret infeasibility; see the origin report
/// `2026-11-03-ui-r4-taskview-focus-stage3-report.md` §5). The
/// functional legs ride the settings sweep's grammar: hover arms the
/// delay, the mock clock's 600 ms shows the panel with a populated
/// description slot (content never asserted), moving away hides —
/// except at the two date-editor sites, where the test currently
/// pins the picker overlay's hover precedence instead (see the leg
/// comment below for the mechanism and the tripwire).
#[test]
#[allow(clippy::too_many_lines)] // the five site legs are the contract's length
fn every_task_view_field_editor_carries_its_info_tip() {
    let sites: [(&str, &str); 5] = [
        ("Edit title", "Task title"),
        ("Edit description", "Description"),
        ("Edit due date", "Due date entry"),
        ("Edit start date", "Start date entry"),
        // The offset field is always mounted; no cell opens it.
        ("", "Custom reminder offset"),
    ];

    // The closed view: exactly the always-mounted offset square.
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);
        // The offset square rides TippedField; the description's
        // square is the manual edit-mount composition's own
        // (round-5 chunk 2, D-MLE-8) — both count.
        let mut spots: Vec<(f32, f32)> = harness
            .driver
            .find_all_by_id("TippedField::help-tip")
            .iter()
            .chain(
                harness
                    .driver
                    .find_all_by_id("TaskView::description-help-tip")
                    .iter(),
            )
            .map(|tip| {
                let p = tip.absolute_position();
                (p.x, p.y)
            })
            .collect();
        spots.sort_by(|a, b| a.partial_cmp(b).expect("no NaN positions"));
        spots.dedup();
        assert_eq!(
            spots.len(),
            1,
            "the closed view carries only the offset square"
        );
    });

    for (cell, field_label) in sites {
        let (_fixture, state) = fixture::golden_state();
        support::harness::run_journey(state, move |harness| {
            harness.driver.set_window_size(1000, 900);
            harness.press(ActionId::NavFocusDown);
            harness.press(ActionId::TaskEdit);
            harness.driver.advance_time(0);
            if !cell.is_empty() {
                harness.driver.click_by_label(cell);
                harness.driver.advance_time(0);
            }
            // The offset square rides TippedField; the
            // description site's square is the manual edit-mount
            // composition's own (round-5 chunk 2, D-MLE-8).
            let mut tips = harness.driver.find_all_by_id("TippedField::help-tip");
            tips.extend(
                harness
                    .driver
                    .find_all_by_id("TaskView::description-help-tip"),
            );
            assert_eq!(
                tips.len(),
                if cell.is_empty() { 1 } else { 2 },
                "{field_label}: the open site adds exactly one square to the offset's"
            );

            // The mechanism pin: the site's square pairs with the
            // field it annotates — a labelled element sharing the
            // square's row that the square trails (tip.x ≥ field
            // right edge — the square never sits inside or over
            // the field's rect, the caret-guard geometry). The
            // label lookup is a set, not a single: a section
            // caption can share the field's label (the
            // description's caption does), and only the real pair
            // satisfies the relation.
            let fields = harness.driver.find_all_by_label(field_label);
            let mut pairs: Vec<_> = Vec::new();
            for tip in &tips {
                let tpos = tip.absolute_position();
                let tsize = tip.size();
                for field in &fields {
                    let fpos = field.absolute_position();
                    let fsize = field.size();
                    let same_row = tpos.y + tsize.height > fpos.y && tpos.y < fpos.y + fsize.height;
                    if same_row && tpos.x >= fpos.x + fsize.width {
                        pairs.push((tip, field));
                    }
                }
            }
            assert_eq!(
                pairs.len(),
                1,
                "{field_label}: exactly one square trails the field in its row"
            );
            let (tip, _) = pairs.remove(0);

            // The functional legs. The three non-picker sites ride
            // the settings sweep's grammar: hover arms, the delay
            // shows, the description slot is populated, away
            // hides. The two date-editor sites currently pin a
            // limitation instead: the adapter's typing-first
            // default-open mounts the window-level picker overlay
            // for the editor's whole life, and its dismissal
            // layer (r4 D2) sits on top of everything — any click
            // settles the editor (r4 D24), so no click path
            // hovers the tip while the editor is open. The help
            // still reaches AT users via the field's
            // accessible-description; reworking the overlay is
            // r4-surface territory, not this chunk's. The pin
            // asserts the precedence as the live contract — a
            // future change that frees the hover flips the first
            // assertion red, which is the intended tripwire.
            let picker_leg = cell == "Edit due date" || cell == "Edit start date";
            let (x, y) = support::driver::centre(tip);
            harness.driver.hover_at(x, y);
            if picker_leg {
                assert!(
                    !tooltip_state(&*harness).get_pending(),
                    "{field_label}: the picker overlay's dismissal layer outranks the tip hover"
                );
                harness.driver.hover_at(4.0, 4.0);
            } else {
                assert!(
                    tooltip_state(&*harness).get_pending(),
                    "{field_label}'s hover armed the delay"
                );
                harness.driver.advance_time(600);
                assert!(
                    tooltip_state(&*harness).get_visible(),
                    "{field_label} showed"
                );
                assert_ne!(
                    tooltip_state(&*harness).get_description(),
                    "",
                    "{field_label}'s description slot is populated"
                );
                harness.driver.hover_at(4.0, 4.0);
                harness.driver.advance_time(0);
                assert!(!tooltip_state(&*harness).get_pending());
                assert!(!tooltip_state(&*harness).get_visible());
            }
        });
    }
}

/// Chunk r3-3.1 — the caret-guard companion: hovering the offset
/// field's tip square mid-edit leaves the caret and the keyboard
/// surface intact (issue #590's original infeasibility must not
/// re-enter). The typed buffer survives the hover round-trip and
/// commits whole; the insert-mask fact still reads true (focus never
/// left the field). Typed outcomes + structural facts only.
#[test]
fn a_field_tip_hover_leaves_the_caret_intact() {
    let (fixture, state) = fixture::golden_state();
    let task0 = fixture.task0;
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        click_field_centre(&mut *harness, "Custom reminder offset");
        harness.type_text("45");

        let tip = harness
            .driver
            .find_all_by_id("TippedField::help-tip")
            .into_iter()
            .next()
            .expect("the offset square is mounted");
        let (x, y) = support::driver::centre(&tip);
        harness.driver.hover_at(x, y);
        assert!(
            tooltip_state(&*harness).get_pending(),
            "the hover armed the delay"
        );
        harness.driver.advance_time(600);
        assert!(
            tooltip_state(&*harness).get_visible(),
            "the tip shows mid-edit"
        );

        harness.type_text("m");
        harness.stroke(parse("Return").expect("return"));
        match harness.engine.drain().as_slice() {
            [StateCommand::AddReminderRule { task, offset, .. }] => {
                assert_eq!(*task, task0, "the subject's rule");
                assert_eq!(
                    *offset,
                    taskboard_domain::ReminderOffset::before(
                        TimeDelta::try_minutes(-45).expect("-45m")
                    )
                    .expect("legal offset")
                );
            }
            other => panic!("the full typed content committed, got {other:?}"),
        }
        assert!(
            keyboard(&*harness).get_vi_insert(),
            "the field's focus masks the chain"
        );
    });
}

/// D22 — the compact add-stack affordance: at the compact width the
/// relocated trailing button opens the same stack-create flow (the
/// click equivalent of stack.create, §7.1).
#[test]
fn the_compact_add_stack_affordance_opens_the_flow() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(600, 800);
        assert!(harness.handle.window().get_compact_active());
        harness.driver.click_by_label("New stack");
        assert!(
            harness.handle.window().get_board_model().stack_create_open,
            "the compact button opens the stack-create flow"
        );
    });
}

/// G8/G9 — the stack-create flow has a visible surface, and the
/// on-board New-stack button is the click equivalent of the `S` key
/// (usability pass D7, dispatch issue 6): both routes open the same
/// flow state and land the same typed command at the boundary.
#[test]
fn stack_create_has_a_visible_click_equal_flow() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state.clone(), move |harness| {
        let create_open =
            |harness: &Harness| harness.handle.window().get_board_model().stack_create_open;

        // (a) The keyboard route: `S` opens the flow's field.
        harness.press(ActionId::StackCreate);
        assert!(create_open(&*harness), "the flow's field is visible");
        harness.assert_commands(&[]);
        harness.type_text("s");
        harness.stroke(parse("Return").expect("Return"));
        assert!(!create_open(&*harness), "the commit closed the flow");
        match harness.engine.drain().as_slice() {
            [StateCommand::CreateStack { title, order, .. }] => {
                assert_eq!(title.as_str(), "s");
                assert_eq!(*order, 2, "append after the fixture's two stacks");
            }
            other => panic!("the create-stack command reached the boundary, got {other:?}"),
        }

        // (b) The click route: the on-board button opens the same
        // flow state and the same commit path fires — click ≡ key
        // at the observed boundary (§7.1).
        harness.driver.click_by_label("New stack");
        assert!(create_open(&*harness), "the button opens the same flow");
        harness.type_text("s");
        harness.stroke(parse("Return").expect("Return"));
        match harness.engine.drain().as_slice() {
            [StateCommand::CreateStack { title, order, .. }] => {
                assert_eq!(title.as_str(), "s");
                assert_eq!(*order, 2, "the same command shape");
            }
            other => panic!("the click route's command reached the boundary, got {other:?}"),
        }
    });
}

/// R4 D6 (dispatch acceptance (a)/(e)) — a divider between two of
/// four columns redistributes space between exactly those two: every
/// non-adjacent column's edge is bit-stable while the dragged boundary
/// moves.
#[test]
fn divider_drag_moves_exactly_two_neighbouring_columns() {
    let (stacks, state) = fixture::golden_state_with_stacks(4);
    support::harness::run_journey(state, move |harness| {
        let window = harness.handle.window();
        // A deterministic row: 1000 − the chrome (2·space-3 side
        // padding + four space-3 gaps + the 40 px affordance) =
        // 888 rendered px, four equal shares of 222 at scale 1.
        harness.driver.set_window_size(1000, 800);
        for column in 0..4 {
            assert_eq!(
                harness.column_width_px(column),
                222.0,
                "the four columns seed at equal shares"
            );
        }

        // Drag the middle boundary (between columns 1 and 2) by
        // +100: column 1 takes +δ, column 2 −δ, columns 0 and 3
        // never move (the non-adjacent isolation, four columns).
        window.invoke_board_stack_width_press(1);
        window.invoke_board_stack_width_drag(1, 100.0);
        window.invoke_board_stack_width_release(1);
        assert_eq!(
            harness.column_width_px(0),
            222.0,
            "the left far column is bit-stable"
        );
        assert_eq!(
            harness.column_width_px(3),
            222.0,
            "the right far column is bit-stable"
        );
        assert_eq!(harness.column_width_px(1), 322.0);
        assert_eq!(harness.column_width_px(2), 122.0);

        // The released row re-resolves stably: a fresh refresh
        // does not move any edge.
        harness.handle.refresh();
        assert_eq!(harness.column_width_px(0), 222.0);
        assert_eq!(harness.column_width_px(1), 322.0);
        assert_eq!(harness.column_width_px(2), 122.0);
        assert_eq!(harness.column_width_px(3), 222.0);
        let _ = stacks;
    });
}

/// R4 D7/decision 6 (dispatch acceptance (c), the add half) — a board
/// with partial stored widths rebalances when a stack joins: the
/// absent entries seed at the equal share and the row re-fits
/// proportionally over all columns, without any gesture.
#[test]
fn stored_widths_rebalance_when_a_stack_joins() {
    let (stacks, state) = fixture::golden_state_with_stacks(3);
    let board = *state.boards.keys().next().expect("fixture board");
    // The device-local overlay carries only the first stack's
    // width — the other two are absent entries (a downlevel
    // config, or a stack created after the last snapshot).
    let settings = taskboard_ui_slint::UiSettings {
        stack_widths: std::collections::BTreeMap::from([(
            board.as_uuid(),
            std::collections::BTreeMap::from([(stacks[0].as_uuid(), 500u32)]),
        )]),
        ..taskboard_ui_slint::UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.driver.set_window_size(1000, 800);

        // The row (900 rendered px) re-fits over the stored basis
        // and the two equal-share seeds: every column positive, at
        // or above its content minimum, summing to the row; the
        // stored column narrows and the newcomers land near the
        // average share (± the fit's rounding).
        let widths: Vec<f32> = (0..3).map(|c| harness.column_width_px(c)).collect();
        let total: f32 = widths.iter().sum();
        for width in &widths {
            assert!(*width >= 120.0, "every column ≥ its minimum, got {width}");
        }
        assert!((total - 900.0).abs() <= 2.0, "the row fills: {total}");
        assert!(widths[0] < 500.0, "the stored basis gave up slack");
        assert!(
            (widths[1] - widths[2]).abs() <= 2.0,
            "the two absent-seeded columns land together"
        );
        assert!(
            harness.drain_requests().is_empty(),
            "a passive rebalance never persists"
        );
    });
}

/// Round-1 chunk 2 (D18, T-10), adapted to the r4 pair model (D8) —
/// the keyboard resize journey: wider steps the focused column against
/// its neighbour (which seesaws), narrowing clamps at the content
/// minimum with the neighbour absorbing the rest, and every step's
/// full-snapshot request reaches the lane typed (exactly the
/// `StackWidthsChanged` payloads; the materialized overlay persists
/// both columns — the lane's full-snapshot contract).
#[test]
fn keyboard_resize_steps_clamps_and_requests_persistence() {
    let (fixture, state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    support::harness::run_journey(state, move |harness| {
        // A deterministic row: 1000 − the chrome (2·space-3 side
        // padding + two space-3 gaps + the 40 px affordance) = 912
        // rendered px, two equal shares of 456 at scale 1.
        harness.driver.set_window_size(1000, 800);
        assert_eq!(harness.column_width_px(0), 456.0, "equal-share seed");
        assert_eq!(harness.column_width_px(1), 456.0, "equal-share seed");

        // One full-snapshot request per key press, drained per
        // step; the materialized overlay carries both columns, so
        // the matcher is order-insensitive (BTreeMap key order).
        let expect_snapshot =
            |harness: &Harness, expected: [(taskboard_domain::StackId, u32); 2]| {
                let requests = harness.drain_requests();
                assert_eq!(requests.len(), 1, "one request per key press");
                let taskboard_ui_slint::requests::UiRequest::StackWidthsChanged {
                    board: payload_board,
                    widths,
                } = &requests[0]
                else {
                    panic!("the typed snapshot reached the lane");
                };
                assert_eq!(payload_board, &board);
                let mut got = widths.clone();
                got.sort_by_key(|(stack, _)| *stack);
                let mut want = expected.to_vec();
                want.sort_by_key(|(stack, _)| *stack);
                assert_eq!(got, want, "the typed snapshot carries the row");
            };

        harness.press(ActionId::StackWider);
        assert_eq!(
            harness.column_width_px(0),
            488.0,
            "the first step takes 32 from the neighbour (scale 1)"
        );
        assert_eq!(harness.column_width_px(1), 424.0, "the neighbour seesaws");
        expect_snapshot(&*harness, [(fixture.stack_a, 488), (fixture.stack_b, 424)]);

        harness.press(ActionId::StackNarrower);
        assert_eq!(harness.column_width_px(0), 456.0, "back to the share");
        assert_eq!(harness.column_width_px(1), 456.0);
        expect_snapshot(&*harness, [(fixture.stack_a, 456), (fixture.stack_b, 456)]);

        // Narrowing clamps at the content minimum (120 for the
        // short fixture titles) and keeps reporting the clamped
        // snapshot; the neighbour absorbs the rest of the row.
        for step in 1..=12u32 {
            harness.press(ActionId::StackNarrower);
            let width = 456u32
                .saturating_sub(32 * step)
                .max(taskboard_ui_slint::widths::STACK_WIDTH_READABILITY_MIN_PX);
            // px values, far below f32's mantissa reach.
            #[allow(clippy::cast_precision_loss)]
            let expected_px = width as f32;
            assert_eq!(harness.column_width_px(0), expected_px);
            #[allow(clippy::cast_precision_loss)]
            let neighbour = (912 - width) as f32;
            assert_eq!(harness.column_width_px(1), neighbour);
            expect_snapshot(
                &*harness,
                [(fixture.stack_a, width), (fixture.stack_b, 912 - width)],
            );
        }
    });
}
/// Round-1 chunk 2 (D17, T-11), adapted to the r4 divider model —
/// the mouse drag journey: press materializes the row and captures the
/// boundary, drag re-renders live (the pair at the boundary moves,
/// clamped at both content minimums), a stale column index is
/// absorbed, and exactly one request lands on release carrying both
/// columns.
#[test]
fn drag_seam_resizes_live_and_persists_on_release() {
    let (fixture, state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    support::harness::run_journey(state, move |harness| {
        let window = harness.handle.window();
        // A deterministic row: 912 rendered px, two shares of 456.
        harness.driver.set_window_size(1000, 800);

        window.invoke_board_stack_width_press(0);
        window.invoke_board_stack_width_drag(0, -50.0);
        assert_eq!(
            harness.column_width_px(0),
            406.0,
            "the left column re-rendered live at base + delta"
        );
        assert_eq!(
            harness.column_width_px(1),
            506.0,
            "the right neighbour takes exactly −δ"
        );
        assert!(
            harness.drain_requests().is_empty(),
            "drag ticks never persist (release only)"
        );

        // A stale index (tables moved between press and tick) is
        // absorbed silently.
        window.invoke_board_stack_width_drag(9, 500.0);
        assert_eq!(harness.column_width_px(0), 406.0, "stale tick ignored");

        window.invoke_board_stack_width_release(0);
        let requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "exactly one request on release");
        let taskboard_ui_slint::requests::UiRequest::StackWidthsChanged {
            board: payload_board,
            widths,
        } = &requests[0]
        else {
            panic!("the typed snapshot reached the lane");
        };
        assert_eq!(payload_board, &board);
        let mut got = widths.clone();
        got.sort_by_key(|(stack, _)| *stack);
        assert_eq!(
            got,
            vec![(fixture.stack_a, 406), (fixture.stack_b, 506)],
            "the release snapshot carries both boundary columns"
        );

        // Release without a press is inert (no request).
        window.invoke_board_stack_width_release(0);
        assert!(harness.drain_requests().is_empty());
    });
}

/// Round-1 chunk 2 (D16, T-12), adapted to the r4 explicit-width row
/// (chunk-2 plan §5) — a never-resized board pushes positive
/// equal-share widths on every column (the rendered image of the old
/// stretch-equal distribution; the −1.0 sentinel is gone) and
/// refreshes alone never emit a persistence request.
#[test]
fn never_resized_board_pushes_positive_widths_and_no_requests() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // A deterministic row: 912 rendered px over two columns.
        harness.driver.set_window_size(1000, 800);
        let board_model = harness.handle.window().get_board_model();
        let count = board_model.stacks.row_count();
        assert!(count >= 2);
        for column in 0..count {
            let width = harness.column_width_px(column);
            assert!(width > 0.0, "column {column} pushes a positive width");
            assert_eq!(
                width, 456.0,
                "every column carries its equal share of the row"
            );
        }
        harness.handle.refresh();
        harness.handle.refresh();
        assert!(
            harness.drain_requests().is_empty(),
            "refreshes alone never persist"
        );
    });
}

/// R4 D5/decision 6 (dispatch acceptance (c)) — a window resize
/// distributes the delta proportionally over the stored bases: drag
/// column 0 down to its content minimum, enlarge the window, and every
/// column grows; the resolved row sums to the window minus the chrome
/// (2·space-3 side padding + two space-3 gaps + the 40 px affordance
/// at scale 1 = 88 px — the corrected arithmetic the code now
/// matches).
#[test]
fn window_resize_distributes_delta_proportionally() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        let window = harness.handle.window();
        harness.driver.set_window_size(1000, 800);

        // Drag column 0 to its content minimum (the divider's
        // press materializes; the delta clamps at the pair's
        // minimums).
        window.invoke_board_stack_width_press(0);
        window.invoke_board_stack_width_drag(0, -500.0);
        window.invoke_board_stack_width_release(0);
        assert_eq!(
            harness.column_width_px(0),
            120.0,
            "the dragged column clamps at its content minimum"
        );
        assert_eq!(harness.column_width_px(1), 792.0, "the row still sums");

        // A wider window fills: the delta distributes
        // proportionally over the bases (120/792 of 912).
        harness.driver.set_window_size(1500, 900);
        let w0 = harness.column_width_px(0);
        let w1 = harness.column_width_px(1);
        assert!(w0 > 120.0, "the min-basis column grows too, got {w0}");
        assert!(w1 > 792.0, "the wide column keeps its lead, got {w1}");
        // Σ widths == 1500 − 88 chrome (±1 px of physical
        // rounding).
        let total = w0 + w1;
        assert!(
            (total - 1412.0).abs() <= 1.0,
            "the resolved row fills the window: {total} vs 1412"
        );
    });
}

/// R2 D3 (T-5) — the header is one locked control row regardless of
/// content: a 0-task stack's header measures exactly the D20b constant,
/// identical to its populated neighbour's.
#[test]
fn stack_headers_are_one_control_row_regardless_of_content() {
    let (fixture, mut state) = fixture::golden_state();
    state.tasks.retain(|_, task| task.stack != fixture.stack_b);
    support::harness::run_journey(state, move |harness| {
        assert_eq!(harness.board_shape(), vec![2, 0], "stack b is empty");
        #[allow(clippy::cast_precision_loss)]
        let control_row = (32.0 + 2.0 * 4.0) * 1.0; // space-6 + 2·space-1, scale 1
        for title in ["a", "b"] {
            let header = harness
                .driver
                .find_all_by_label(title)
                .into_iter()
                .find(support::driver::Element::is_accessible_button)
                .unwrap_or_else(|| panic!("stack {title}'s header is addressable"));
            let height = header.size().height;
            assert_eq!(
                height, control_row,
                "stack {title}'s header is one control row"
            );
        }
    });
}

/// R2 D4 (T-10) — the model pushes the *true* selection: a fresh mount
/// carries −1 (no explicit selection), and a header click moves it to
/// the clicked stack's index.
#[test]
fn mount_pushes_no_selection_and_a_header_click_moves_it() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 800);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            -1,
            "a fresh mount pushes no selection"
        );
        let click_header = |harness: &Harness, title: &str| {
            harness
                .driver
                .find_all_by_label(title)
                .into_iter()
                .find(support::driver::Element::is_accessible_button)
                .unwrap_or_else(|| panic!("stack {title}'s header is addressable"))
                .invoke_default_action();
        };
        click_header(&*harness, "a");
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            0,
            "the header click selected stack a"
        );
        click_header(&*harness, "b");
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            1,
            "the header click moved the selection to stack b"
        );
    });
}

/// R2 D5 (T-6), amended by r3 D2 — the add-stack plus glyph is square
/// at the `IconButton` icon-box footprint (space-6 − 2·space-2, the
/// halving the review asked for): the renderer's bounding box of the
/// painted glyph inside the trailing add-column strip measures that
/// square (element ids cannot address the glyph directly — unnamed
/// decoration items merge in the item tree — so this pin reads the
/// pixels, golden-adjacent).
#[test]
fn the_add_stack_glyph_is_square() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 800);
        let header_b = harness
            .driver
            .find_all_by_label("b")
            .into_iter()
            .find(support::driver::Element::is_accessible_button)
            .expect("stack b's header is addressable");
        // The add-col strip starts one space-3 gap after the last
        // column and is space-6 + space-2 wide (scale 1).
        let strip_x0 = header_b.absolute_position().x + header_b.size().width + 12.0;

        let image = harness.driver.snapshot();
        let (mut x_min, mut x_max, mut y_min, mut y_max) = (u32::MAX, 0u32, u32::MAX, 0u32);
        // Scan only the columns row's band: the toolbar and
        // status bar also paint at the window's right edge.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        // px coordinates at scale 1
        let row_y0 = header_b.absolute_position().y as u32;
        let row_y1 = (row_y0 + 600).min(image.height);
        for y in row_y0..row_y1 {
            // 995: inside the board region's focus ring (whose
            // right border also paints at the window edge).
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let (scan_x0, scan_x1) = (strip_x0 as u32, strip_x0 as u32 + 40);
            for x in scan_x0..scan_x1.min(995) {
                let i = (y as usize * image.width as usize + x as usize) * 4;
                let (r, g, b) = (
                    i64::from(image.data[i]),
                    i64::from(image.data[i + 1]),
                    i64::from(image.data[i + 2]),
                );
                let background =
                    (r - 20).abs() <= 12 && (g - 22).abs() <= 12 && (b - 28).abs() <= 12;
                if !background {
                    x_min = x_min.min(x);
                    x_max = x_max.max(x);
                    y_min = y_min.min(y);
                    y_max = y_max.max(y);
                }
            }
        }
        assert!(x_max > x_min, "the glyph paints inside the strip");
        let width = x_max - x_min + 1;
        let height = y_max - y_min + 1;
        assert!(
            (12.0..=20.0).contains(&f64::from(width)) && (12.0..=20.0).contains(&f64::from(height)),
            "the glyph bounding box is the icon-box square, got {width}x{height}"
        );
    });
}
/// R2 D6 (T-7) — the add-stack button carries the stack.create binding
/// hint: non-empty under the standard preset, and (since round 2 fills
/// the D15 gap with `Ctrl+c s`) non-empty under emacs too. Structural
/// presence only — the hint's content is never asserted.
#[test]
fn the_add_stack_button_carries_the_stack_create_hint() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let harness = Harness::mount(SlintDriver::default(), state);
            assert!(
                harness.handle.window().get_stack_create_hint().row_count() > 0,
                "the standard preset binds stack.create"
            );

            let emacs = taskboard_ui_slint::keymap::Keymap::from_preset(
                taskboard_ui_slint::keymap::Preset::Emacs,
            );
            let (_fixture, state) = fixture::golden_state();
            let harness = Harness::mount_with_settings(
                SlintDriver::default(),
                state,
                UiSettings {
                    keymap: emacs,
                    keymap_preset: taskboard_ui_slint::keymap::Preset::Emacs,
                    ..UiSettings::default()
                },
            );
            assert!(
                harness.handle.window().get_stack_create_hint().row_count() > 0,
                "emacs binds stack.create (Ctrl+c s; the D15 gap closed)"
            );
        },
    );
}

/// R2 D7 (T-8) — compact mounts exactly one add-stack entry, inline:
/// at the smallest viewport the regular full-height affordance is
/// absent and a single "New stack" accessible entry exists (the
/// switcher's trailing button); at a regular width the affordance is
/// present.
#[test]
fn compact_mounts_exactly_one_add_stack_entry() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(600, 800);
        assert!(harness.handle.window().get_compact_active());
        assert!(
            harness
                .driver
                .find_all_by_id("BoardLayout::add-col-ghost")
                .is_empty(),
            "the regular add-column unmounts in compact"
        );
        assert_eq!(
            harness.driver.find_all_by_label("New stack").len(),
            1,
            "exactly one compact add-stack entry"
        );

        harness.driver.set_window_size(1000, 800);
        assert!(!harness.handle.window().get_compact_active());
        assert!(
            !harness
                .driver
                .find_all_by_id("BoardLayout::add-col-ghost")
                .is_empty(),
            "the regular add-column is mounted"
        );
    });
}

/// R2 D9 (§2.7 test 3) — the model identity pin: consecutive
/// unchanged refreshes leave the board's model handle untouched (the
/// repetition-probe's no-op path at the transport level), and a title
/// edit still lands through a row update with the handle stable
/// across that refresh (F8/F11's TouchArea-survival mechanism).
#[test]
fn consecutive_refreshes_keep_the_board_model_identity() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        let before = harness.handle.window().get_board_model().stacks;
        harness.handle.refresh();
        harness.handle.refresh();
        assert_eq!(
            before,
            harness.handle.window().get_board_model().stacks,
            "unchanged refreshes keep the model handle"
        );
        // One changed refresh (a retitled card, applied by the
        // fake engine's settle + the commit's refresh) keeps the
        // handle and lands the new title through a row update.
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        // Recorded decision (round-3 chunk 1, plan §6 — F26):
        // task.edit opens the detail display and never auto-arms;
        // the title editor arms via the `task.title-edit` action.
        harness.handle.dispatch_action(ActionId::TaskTitleEdit);
        harness.type_text("z");
        harness.stroke(parse("Return").expect("Return"));
        harness.engine.settle(&harness.handle);
        let after = harness.handle.window().get_board_model().stacks;
        assert_eq!(before, after, "the changed refresh keeps the model handle");
        let title = after
            .row_data(0)
            .expect("column")
            .tasks
            .row_data(0)
            .expect("card")
            .title;
        assert_eq!(title, "z", "the edit landed through the row update");
    });
}

/// R2 D8 (T-9) — the per-column Add Task ghost is the click
/// equivalent of `task.create` anchored to that stack: clicking it
/// selects the stack and opens the create row there; typing + Return
/// lands the exact typed command the keyboard's action produces from
/// the same selection state. Empty stacks are anchored too; the
/// compact ghost addresses the effective-selected stack.
#[test]
fn the_add_task_ghost_is_the_click_equivalent_of_task_create() {
    let (fixture, state) = fixture::journey_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            // (a) The click route: stack b's ghost (document order —
            // a's ghost is first).
            let mut harness = Harness::mount(SlintDriver::default(), state);
            harness.driver.set_window_size(1000, 800);
            let ghosts = harness.driver.find_all_by_label("Add task");
            assert_eq!(ghosts.len(), 2, "one ghost per stack");
            ghosts[1].invoke_default_action();
            assert!(
                harness
                    .handle
                    .window()
                    .get_board_model()
                    .stacks
                    .row_data(1)
                    .expect("column")
                    .create_open,
                "the create row opened in stack b"
            );
            // Recorded decision (2026-10-23-ui-r2-interaction-repairs
            // plan §2.6 residual + §2.7): under the D9 row-diff
            // transport the create field mounts at the next frame's
            // render visit instead of the old wholesale model reset,
            // and the testing backend has no frame pass between this
            // callback and a synthesized keystroke — so the headless
            // journey commits through the same field seam the Return
            // key reaches. The click-opens-the-flow half stays
            // asserted above; the mouse-open→type→Return feel is the
            // Tier-4 manual checklist item.
            harness
                .handle
                .window()
                .invoke_board_create_committed(1, "n".into());
            harness.assert_commands(&[StateCommand::CreateTask {
                title: "n".into(),
                stack: fixture.stack_b,
                order: 1,
            }]);

            // (b) The keyboard route from the same selection state
            // (fresh mount): select stack b via its header, then
            // task.create — the identical command shape.
            let (fixture, state) = fixture::journey_state();
            let mut harness = Harness::mount(SlintDriver::default(), state);
            harness.driver.set_window_size(1000, 800);
            harness
                .driver
                .find_all_by_label("b")
                .into_iter()
                .find(support::driver::Element::is_accessible_button)
                .expect("stack b's header")
                .invoke_default_action();
            harness.press(ActionId::TaskCreate);
            harness.type_text("n");
            harness.stroke(parse("Return").expect("Return"));
            harness.assert_commands(&[StateCommand::CreateTask {
                title: "n".into(),
                stack: fixture.stack_b,
                order: 1,
            }]);

            // (c) The empty-stack variant: stack b has no tasks and
            // its ghost still anchors the flow there.
            let (fixture, mut state) = fixture::golden_state();
            state.tasks.retain(|_, task| task.stack != fixture.stack_b);
            let mut harness = Harness::mount(SlintDriver::default(), state);
            harness.driver.set_window_size(1000, 800);
            let ghosts = harness.driver.find_all_by_label("Add task");
            assert_eq!(ghosts.len(), 2);
            ghosts[1].invoke_default_action();
            // The D9 frame-step residual, as in (a) (recorded
            // decision, 2026-10-23-ui-r2-interaction-repairs plan
            // §2.6): commit through the field seam.
            harness
                .handle
                .window()
                .invoke_board_create_committed(1, "n".into());
            harness.assert_commands(&[StateCommand::CreateTask {
                title: "n".into(),
                stack: fixture.stack_b,
                order: 0,
            }]);

            // (d) The compact variant: the single ghost addresses the
            // effective-selected stack (a at mount).
            let (fixture, state) = fixture::journey_state();
            let mut harness = Harness::mount(SlintDriver::default(), state);
            harness.driver.set_window_size(600, 800);
            let ghosts = harness.driver.find_all_by_label("Add task");
            assert_eq!(ghosts.len(), 1, "the compact column's ghost");
            ghosts[0].invoke_default_action();
            harness.type_text("n");
            harness.stroke(parse("Return").expect("Return"));
            harness.assert_commands(&[StateCommand::CreateTask {
                title: "n".into(),
                stack: fixture.stack_a,
                order: 2,
            }]);
        },
    );
}

/// #1694: clicking "Add task" on an INACTIVE stack must open the
/// create flow on the FIRST physical click — never require a first
/// click to activate the stack and a second click to open the field.
#[test]
fn clicking_add_task_on_an_inactive_stack_opens_create_on_the_first_click() {
    let (fixture, state) = fixture::journey_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver| {
            let mut harness = Harness::mount(std::mem::take(driver), state);
            harness.driver.set_window_size(1000, 800);
            let _ = harness.driver.snapshot();
            harness.driver.advance_time(0);

            // Click a task card in stack A so stack A is active and stack B
            // is definitively inactive (matches the operator reproduction).
            let first_title = harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("stack A")
                .tasks
                .row_data(0)
                .expect("stack A first task")
                .title
                .to_string();
            let stack_a_card = harness
                .driver
                .find_by_label(&first_title)
                .expect("stack A's first task card is mounted");
            let (ax, ay) = support::driver::centre(&stack_a_card);
            harness.driver.click_at(ax, ay);
            let _ = harness.driver.snapshot();
            harness.driver.advance_time(0);
            assert_eq!(
                harness.handle.window().get_board_model().selected_stack,
                0,
                "precondition: stack A is active"
            );

            // Click INACTIVE stack B's Add task ghost ONCE.
            let ghosts = harness.driver.find_all_by_label("Add task");
            assert_eq!(ghosts.len(), 2, "one Add task ghost per stack");
            let (gx, gy) = support::driver::centre(&ghosts[1]);
            harness.driver.click_at(gx, gy);
            let _ = harness.driver.snapshot();
            harness.driver.advance_time(10);
            let _ = harness.driver.snapshot();

            let board = harness.handle.window().get_board_model();
            let stack_b = board.stacks.row_data(1).expect("stack B column");
            assert_eq!(board.selected_stack, 1, "stack B selected on first click");
            assert!(
                stack_b.create_open,
                "first click on inactive stack B's Add task must open the create flow"
            );
            assert!(
                harness.driver.find_by_label("New task title").is_some(),
                "New task title field must mount after the first click"
            );
            // The mounted create field must also be focused and ready to
            // accept typing + Return without a second click.
            harness.type_text("one click");
            harness.stroke(parse("Return").expect("Return"));
            harness.assert_commands(&[StateCommand::CreateTask {
                title: "one click".into(),
                stack: fixture.stack_b,
                order: 1,
            }]);
        },
    );
}

/// DDF-5 — the anchor card is hidden from the board's list surfaces:
/// board card counts (and, on the same single pass, the stack-detail
/// cards) exclude the exact-title anchor; a byte-level near-miss stays
/// visible.
#[test]
fn the_anchor_card_is_hidden_from_the_board() {
    let (fixture, mut state) = fixture::golden_state();
    // Clone stack a's first task, retitle it to the exact anchor title,
    // and plant it back into stack a.
    let stack_a = fixture.stack_a;
    let source = state
        .tasks_in_stack(stack_a)
        .first()
        .copied()
        .expect("fixture task")
        .clone();
    let mut anchor = source.clone();
    anchor.id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
    anchor.title = taskboard_domain::ANCHOR_CARD_TITLE.to_owned();
    state.tasks.insert(anchor.id, anchor);
    // The near-miss rides stack a too: same words, trailing space.
    let mut near_miss = source;
    near_miss.id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
    near_miss.title = format!("{} ", taskboard_domain::ANCHOR_CARD_TITLE);
    state.tasks.insert(near_miss.id, near_miss);

    support::harness::run_journey(state, move |harness| {
        assert_eq!(
            harness.board_shape(),
            vec![3, 1],
            "the anchor is filtered; the near-miss and the rest stay"
        );
        let cards = harness.handle.window().get_board_model().stacks;
        let first = cards.row_data(0).expect("stack a");
        let titles: Vec<String> = (0..first.tasks.row_count())
            .map(|row| first.tasks.row_data(row).expect("card").title.to_string())
            .collect();
        assert!(
            !titles
                .iter()
                .any(|title| title == taskboard_domain::ANCHOR_CARD_TITLE),
            "no anchor card in the model"
        );
        assert!(
            titles
                .iter()
                .any(|title| { title == &format!("{} ", taskboard_domain::ANCHOR_CARD_TITLE) }),
            "the near-miss stays visible (byte-exact filtering)"
        );

        // The stack-detail surface (the second half of the same
        // pass): navigate there and count again.
        harness.press(ActionId::NavNextView);
        let stack_model = harness.handle.window().get_stack_model();
        assert_eq!(
            stack_model.tasks.row_count(),
            3,
            "stack detail filters the anchor in the same pass"
        );
        harness.assert_commands(&[]);
    });
}

/// D-S2 — the loud fence on the status bar: a selected-board row
/// carrying `Unreadable` evidence renders a non-empty sidecar warning
/// (typed model read — the caption wording is data, never asserted);
/// a healthy row renders nothing.
#[test]
fn the_sidecar_warning_renders_only_when_the_health_says_so() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state.sync.get_mut(board).expect("sync row").sidecar =
        taskboard_domain::SidecarHealth::Unreadable(
            taskboard_domain::AppDataUnreadable::FormatTooNew { format: 2 },
        );

    support::harness::run_journey(state, move |harness| {
        let sync = harness.handle.window().get_sync_model();
        assert_ne!(
            sync.sidecar_warning, "",
            "the unreadable evidence renders the warning"
        );
        harness.assert_commands(&[]);
    });

    // The healthy baseline: the same fixture without the evidence —
    // absent evidence is the ruled silence.
    let (_fixture, healthy) = fixture::journey_state();
    support::harness::run_journey(healthy.clone(), move |harness| {
        let sync = harness.handle.window().get_sync_model();
        assert_eq!(sync.sidecar_warning, "", "healthy is silent");
        harness.assert_commands(&[]);
    });
}
