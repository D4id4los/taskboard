// SPDX-License-Identifier: AGPL-3.0-only

//! Reminder rule rows/legs, refresh resilience, flyout/tooltip dismissal, command palette search/jump, and switcher journeys.

use crate::journeys_support::{facts, keyboard, state_habit, tooltip_state};
use crate::support;
use chrono::TimeDelta;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::{AppState, StateCommand, TaskId};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{UiSettings, View};

/// The rule-list journey leg (chunk 6, D12/D13): the task detail's
/// composition renders the subject task's rules (rows + the derived
/// hint) and its seams dispatch the exact typed commands — preset add,
/// custom add, absorbed parse miss, row remove resolved through the id
/// tables. Rows-render and hint-presence are asserted here at the
/// composition's live mount (the component-level read folded in — one
/// behavior, one test).
/// The at/in grammar legs (r4 D30/D6, T8): "in 2h" dispatches the
/// At(In) shape — the command carries the duration, the planner stamps
/// the instant; "at 17:00" dispatches the At(At) shape with a concrete
/// instant (the host-local seam resolved it — a typed instant arrived,
/// which is the structural fact); bare garbage and a non-positive
/// in-magnitude are the absorbed misses (D12).
fn at_in_legs(harness: &mut Harness, task1: TaskId) {
    harness
        .handle
        .window()
        .invoke_rule_add_custom_accepted("in 2h".into());
    harness.assert_commands(&[StateCommand::AddReminderRule {
        task: task1,
        offset: taskboard_domain::ReminderOffset::at_due(),
        at: Some(taskboard_domain::AdhocWhen::In(
            TimeDelta::try_hours(2).expect("2h"),
        )),
        insistence: taskboard_domain::Insistence::Normal,
    }]);
    harness
        .handle
        .window()
        .invoke_rule_add_custom_accepted("at 17:00".into());
    let commands = harness.engine.drain();
    let [
        StateCommand::AddReminderRule {
            at: Some(taskboard_domain::AdhocWhen::At(_)),
            ..
        },
    ] = commands[..]
    else {
        panic!("expected one AddReminderRule at Some(At(_)), got {commands:?}");
    };
    harness
        .handle
        .window()
        .invoke_rule_add_custom_accepted("soon".into());
    harness
        .handle
        .window()
        .invoke_rule_add_custom_accepted("in -10m".into());
    harness.assert_commands(&[]);
}

/// T9 (r4 D30/D31a, F25): the rows per kind and the un-mute
/// round-trip. An At row renders the countdown + fixed fire time
/// (structural shape, not label text) and survives a one-second
/// repaint (the seconds-surface term is active); an unarmed
/// `DueOffset` row presents the needs-a-due-date state and its jump affordance
/// opens the due editor (`Flow::EditDate { field: Due }`); mute shows
/// the muted indicator and un-mute dispatches the mute-clearing
/// command over the subject.
#[test]
fn rule_rows_present_per_kind_and_unmute_round_trips() {
    let (fixture, mut state) = fixture::journey_state();
    let task1 = fixture.task1;
    // The subject is undated in this journey (the F25 class): an At
    // rule and an unarmed DueOffset rule live side by side.
    let live = state.tasks.get_mut(&task1).expect("task");
    live.duedate = None;
    let at_instant = chrono::DateTime::from_timestamp(chrono::Utc::now().timestamp() + 7_200, 0)
        .expect("whole second");
    let at_rule = taskboard_domain::ReminderRule {
        insistence: taskboard_domain::Insistence::Normal,
        id: taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(11)),
        task: task1,
        kind: taskboard_domain::ReminderKind::At(
            taskboard_domain::AtInstant::whole_second(at_instant).expect("whole-second"),
        ),
        created_at: taskboard_domain::BoardClocks::epoch(),
        updated_at: taskboard_domain::BoardClocks::epoch(),
        by: None,
    };
    let unarmed_rule = taskboard_domain::ReminderRule {
        insistence: taskboard_domain::Insistence::Normal,
        id: taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(12)),
        task: task1,
        kind: taskboard_domain::ReminderKind::DueOffset(
            taskboard_domain::ReminderOffset::before(TimeDelta::try_minutes(-10).expect("-10m"))
                .expect("legal offset"),
        ),
        created_at: taskboard_domain::BoardClocks::epoch(),
        updated_at: taskboard_domain::BoardClocks::epoch(),
        by: None,
    };
    state.reminders.muted.insert(task1);
    state.reminders.rules.insert(at_rule.id, at_rule.clone());
    state.reminders.rules.insert(unarmed_rule.id, unarmed_rule);

    support::harness::run_journey(state.clone(), move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);

        let task_model = harness.handle.window().get_task_model();
        // Mute is visible where it bites (D31a — the ranked cause
        // of "never fires" made visible).
        assert!(
            task_model.rules_muted,
            "the muted indicator rides the model"
        );
        assert_eq!(task_model.rules.row_count(), 2, "one row per rule");
        // The At row: armed, the countdown + fixed fire time shape.
        let at_row = task_model.rules.row_data(0).expect("row 0");
        assert!(at_row.armed, "an At row is armed regardless of due date");
        assert!(
            at_row.before.starts_with("in "),
            "the countdown line is the d/h/m/s shape"
        );
        assert_eq!(
            at_row.before.split(' ').count(),
            5,
            "in <d>d <h>h <m>m <s>s — five tokens"
        );
        assert!(
            at_row.detail.starts_with("@ "),
            "the fixed local fire time carries the @ prefix shape"
        );
        // The unarmed offset row: the explicit state + the jump
        // affordance's derived bit.
        let unarmed_row = task_model.rules.row_data(1).expect("row 1");
        assert!(
            !unarmed_row.armed,
            "a due-less offset row derives not-armed in the projection"
        );

        // The countdown is a seconds surface: a one-second repaint
        // re-projects the row (and never panics).
        harness.driver.advance_time(1_000);
        let task_model = harness.handle.window().get_task_model();
        assert_eq!(
            task_model.rules.row_count(),
            2,
            "the rows survive the repaint"
        );
        let at_row = task_model.rules.row_data(0).expect("row 0 after repaint");
        assert!(
            at_row.before.starts_with("in "),
            "the countdown re-projected"
        );

        // The jump affordance opens the due editor for the subject
        // (the existing due-edit seam).
        harness
            .handle
            .window()
            .invoke_task_rule_jump_to_due_clicked();
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().due_open,
            "the jump affordance opens the due editor"
        );

        // Un-mute dispatches the mute-clearing command over the
        // subject (D31a).
        harness.handle.window().invoke_task_rule_unmute_clicked();
        harness.assert_commands(&[StateCommand::SetTaskRemindersMuted {
            task: task1,
            muted: false,
        }]);
    });
}

#[test]
fn the_rule_list_journeys_reach_the_boundary() {
    let (fixture, mut state) = fixture::journey_state();
    let task1 = fixture.task1;
    // Two rules on the focused task, distinct offsets; ids ascend with
    // insertion order so the row table is deterministic.
    let rule1 = taskboard_domain::ReminderRule {
        insistence: taskboard_domain::Insistence::Normal,
        id: taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(11)),
        task: task1,
        kind: taskboard_domain::ReminderKind::DueOffset(taskboard_domain::ReminderOffset::at_due()),
        created_at: taskboard_domain::BoardClocks::epoch(),
        updated_at: taskboard_domain::BoardClocks::epoch(),
        by: None,
    };
    let rule2 = taskboard_domain::ReminderRule {
        insistence: taskboard_domain::Insistence::Normal,
        id: taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(12)),
        task: task1,
        kind: taskboard_domain::ReminderKind::DueOffset(
            taskboard_domain::ReminderOffset::before(TimeDelta::try_minutes(-10).expect("-10m"))
                .expect("legal offset"),
        ),
        created_at: taskboard_domain::BoardClocks::epoch(),
        updated_at: taskboard_domain::BoardClocks::epoch(),
        by: None,
    };
    state.reminders.rules.insert(rule1.id, rule1);
    state.reminders.rules.insert(rule2.id, rule2.clone());

    support::harness::run_journey(state.clone(), move |harness| {
        // Walk to task1's detail: two item steps land on (0, 1) —
        // the fixture's second task — then two view steps.
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        assert_eq!(harness.emphasized_card(), Some((0, 1)));
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);
        harness.assert_commands(&[]);

        // The composition rendered from state: two rows in rule-id
        // order and the derived-fact hint present.
        let task_model = harness.handle.window().get_task_model();
        assert_eq!(task_model.rules.row_count(), 2, "one row per rule");
        assert_eq!(
            task_model.rules.row_data(0).expect("row 0").before,
            "0s",
            "the canonical text form"
        );
        assert_eq!(task_model.rules.row_data(1).expect("row 1").before, "10m");
        assert!(
            !task_model.rules_hint.is_empty(),
            "a rule set presents the derived hint"
        );
        assert_eq!(task_model.rule_presets.row_count(), 4, "the preset chips");

        // Preset add (chip 0 = 5m) routes the exact typed command.
        harness.handle.window().invoke_rule_add_preset_clicked(0);
        harness.assert_commands(&[StateCommand::AddReminderRule {
            task: task1,
            offset: taskboard_domain::ReminderOffset::before(
                TimeDelta::try_minutes(-5).expect("-5m"),
            )
            .expect("legal offset"),
            at: None,
            insistence: taskboard_domain::Insistence::Normal,
        }]);

        // A custom entry parses at the adapter ("45m").
        harness
            .handle
            .window()
            .invoke_rule_add_custom_accepted("45m".into());
        harness.assert_commands(&[StateCommand::AddReminderRule {
            task: task1,
            offset: taskboard_domain::ReminderOffset::before(
                TimeDelta::try_minutes(-45).expect("-45m"),
            )
            .expect("legal offset"),
            at: None,
            insistence: taskboard_domain::Insistence::Normal,
        }]);

        at_in_legs(&mut *harness, task1);

        // Row remove resolves the index through the id tables.
        harness.handle.window().invoke_task_rule_remove_clicked(1);
        harness.assert_commands(&[StateCommand::RemoveReminderRule { rule: rule2.id }]);

        // A stale row index (past the table) absorbs.
        harness.handle.window().invoke_task_rule_remove_clicked(9);
        harness.assert_commands(&[]);
    });
}

/// R2 D10 (§3) — the synthesized double-click journey: two clicks at
/// a card's centre with a refresh (the first click's focus refresh)
/// in between and no mock-clock advance land on the same card
/// instance under the D9 transport, and the second release fires the
/// card's `double-clicked => activated()` wiring — the task-detail
/// view. The window-level click counter runs on the mock clock; the
/// journey never advances it.
#[test]
fn a_double_click_across_a_refresh_opens_the_task_detail() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let pos = card.absolute_position();
        let size = card.size();
        let cx = pos.x + size.width / 2.0;
        let cy = pos.y + size.height / 2.0;

        harness.driver.click_at(cx, cy);
        harness.handle.refresh();
        harness.driver.click_at(cx, cy);

        assert_eq!(
            harness.handle.window().get_current_view(),
            View::TaskDetail,
            "the second release activated the card"
        );
    });
}

/// R2 D11 (§4) — the drag survives refreshes: press, tick, refresh,
/// tick, a concurrent engine change (a new task in the other stack) +
/// refresh, tick, release. Every tick's live width stays on the model,
/// the interleaved passes never disturb the drag (the tables guard
/// still resolves column 0), requests stay empty until release, and
/// the release emits exactly one full-snapshot request with the final
/// width. The `TouchArea` survival itself is the repetition-probe's
/// mechanism; the feel is the Tier-4 item.
#[test]
fn the_drag_survives_interleaved_refreshes_and_engine_changes() {
    let (fixture, state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    support::harness::run_journey(state.clone(), move |harness| {
        let window = harness.handle.window();
        // A deterministic row: 912 rendered px, two shares of 456.
        harness.driver.set_window_size(1000, 800);

        window.invoke_board_stack_width_press(0);
        window.invoke_board_stack_width_drag(0, -20.0);
        assert_eq!(harness.column_width_px(0), 436.0, "first tick");
        harness.handle.refresh();
        window.invoke_board_stack_width_drag(0, -30.0);
        assert_eq!(
            harness.column_width_px(0),
            426.0,
            "the refresh did not disturb the drag (delta stays absolute)"
        );

        // A concurrent engine change: a new task joins stack b.
        let mut changed = state.clone();
        changed.tasks.insert(
            taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7()),
            taskboard_domain::Task {
                id: taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7()),
                remote: None,
                title: "mid-drag".into(),
                description: String::new(),
                duedate: None,
                scheduled: None,
                done: None,
                stack: fixture.stack_b,
                order: 1,
                label_memberships: std::collections::BTreeMap::new(),
                effort: None,
                importance: None,
                urgency: None,
                recur: None,
                kind: taskboard_domain::entities::TaskKind::Standard,

                archived: false,
                deleted: false,
                clocks: taskboard_domain::TaskClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    description: taskboard_domain::BoardClocks::epoch(),
                    duedate: taskboard_domain::BoardClocks::epoch(),
                    scheduled: taskboard_domain::BoardClocks::epoch(),
                    done: taskboard_domain::BoardClocks::epoch(),
                    position: taskboard_domain::BoardClocks::epoch(),

                    effort: taskboard_domain::BoardClocks::epoch(),
                    importance: taskboard_domain::BoardClocks::epoch(),
                    urgency: taskboard_domain::BoardClocks::epoch(),
                    recur: taskboard_domain::BoardClocks::epoch(),
                    kind: taskboard_domain::BoardClocks::epoch(),

                    archived: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::TaskAuthors::default(),
                remote_seen: None,
                remote_baseline: None,
            },
        );
        harness.engine.replace_state(changed, &harness.handle);
        window.invoke_board_stack_width_drag(0, -40.0);
        assert_eq!(
            harness.column_width_px(0),
            416.0,
            "the engine change did not disturb the drag"
        );
        assert!(
            harness.drain_requests().is_empty(),
            "drag ticks never persist (release only)"
        );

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
            vec![(fixture.stack_a, 416), (fixture.stack_b, 496)],
            "the release snapshot carries the materialized row"
        );
    });
}

/// R2 D12 (§5.3) — the mouse parent path syncs: clicking a parent row
/// in the wide (fly-out) presentation pushes `menu-active-group` (the
/// fly-out mounts — F7's "clicking parents does nothing") and the
/// fly-out's leaf click switches the view.
#[test]
fn a_wide_parent_click_opens_the_fly_out_and_its_leaf_switches_the_view() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);

        harness.driver.click_by_label("View & navigation");
        harness.driver.advance_time(0);
        assert!(
            keyboard(&*harness).get_menu_active_group() >= 0,
            "the parent click pushed the active group"
        );
        assert!(
            facts(&*harness).get_flyout_width() > 0.0,
            "the fly-out mounted"
        );

        harness.driver.click_by_label("Next view");
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::StackDetail,
            "the fly-out leaf switched the view"
        );
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the leaf invocation closed the menu"
        );
    });
}

/// R2 D12 (§5.3) — the compact replace page resolves its own index
/// space: the parent click replaces the panel's page, and the leaf
/// click resolves against the DISPLAYED page (pre-fix the click
/// resolved against the root page's vector — the F-B3 mismatch).
#[test]
fn a_compact_parent_click_replaces_the_page_and_its_leaf_resolves_it() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(600, 800);
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);

        harness.driver.click_by_label("View & navigation");
        harness.driver.advance_time(0);
        assert!(
            keyboard(&*harness).get_menu_active_group() >= 0,
            "the parent click pushed the active group"
        );

        // The replaced page's rows are addressable and resolve
        // against the displayed (submenu) page.
        harness.driver.click_by_label("Next view");
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::StackDetail,
            "the replace page's leaf switched the view"
        );
    });
}

/// R2 D13 (§6.3) — a visible tooltip does not survive a view switch:
/// the interpret leaving block dismisses the trigger, so the pending
/// or visible tip is gone after `nav.next-view` (the anchor unmounted).
#[test]
fn a_visible_tooltip_does_not_survive_a_view_switch() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        // Hover a card through its a11y geometry, let the delay
        // fire.
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let pos = card.absolute_position();
        let size = card.size();
        let mut armed = false;
        let mut y = pos.y + 2.0;
        while y < pos.y + size.height - 2.0 {
            harness.driver.hover_at(pos.x + size.width / 2.0, y);
            harness.driver.advance_time(0);
            if tooltip_state(&*harness).get_pending() {
                armed = true;
                break;
            }
            y += 4.0;
        }
        assert!(armed, "the card hover armed the trigger");
        harness.driver.advance_time(600);
        assert!(
            tooltip_state(&*harness).get_visible(),
            "the tip went visible"
        );

        harness.press(ActionId::NavNextView);
        harness.driver.advance_time(0);
        let tooltip = tooltip_state(&*harness);
        assert!(
            !tooltip.get_visible() && !tooltip.get_pending() && !tooltip.get_placed(),
            "the view switch dismissed the tooltip"
        );
    });
}

/// R2 D13 (§6.3) — a menu-row click unhovers: the pending tip armed by
/// hovering a row is cleared by clicking a (parent) row; the submenu
/// opening itself is the D12 journey's assertion.
#[test]
fn a_menu_row_click_unhovers_the_tooltip() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);

        // The existing row-hover scan pattern: arm the trigger on
        // some enabled row.
        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::MenuPanelFacts>();
        let (px, pw) = (facts.get_x(), facts.get_width());
        let (py, ph) = (facts.get_y(), facts.get_height());
        let mut armed = false;
        let mut y = py + 8.0;
        while y < py + ph - 8.0 {
            harness.driver.hover_at(px + pw / 2.0, y);
            harness.driver.advance_time(0);
            if tooltip_state(&*harness).get_pending() {
                armed = true;
                break;
            }
            y += 6.0;
        }
        assert!(armed, "a row hover armed the tooltip");

        harness.driver.click_by_label("View & navigation");
        harness.driver.advance_time(0);
        let tooltip = tooltip_state(&*harness);
        assert!(
            !tooltip.get_pending() && !tooltip.get_visible(),
            "the row click unhovered the tooltip"
        );
    });
}

/// R2 D14 (§7) — the tooltip width includes the hint row, relation
/// only (no font metrics): the same caption with a two-keycap hint is
/// wider than without; the absurd-caption case keeps the window cap;
/// a keys-less hover is not widened by an empty model.
#[test]
fn the_tooltip_width_includes_the_hint_row_and_keeps_the_cap() {
    use slint::{ModelRc, SharedString, VecModel};
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);

        // (a) Short caption, no keys → w1; same caption plus a
        //     two-keycap hint → wider.
        tooltip_state(&*harness).invoke_hover(
            "short".into(),
            "".into(),
            ModelRc::default(),
            500.0,
            300.0,
            32.0,
            32.0,
        );
        harness.driver.advance_time(600);
        harness.driver.advance_time(0);
        let plain = tooltip_state(&*harness).get_tip_width();
        assert!(plain > 0.0, "the tip measured its width");
        tooltip_state(&*harness).invoke_unhover();

        let keys = ModelRc::new(VecModel::from(vec![
            SharedString::from("Ctrl"),
            SharedString::from("K"),
        ]));
        tooltip_state(&*harness).invoke_hover(
            "short".into(),
            "".into(),
            keys,
            500.0,
            300.0,
            32.0,
            32.0,
        );
        harness.driver.advance_time(600);
        harness.driver.advance_time(0);
        let hinted = tooltip_state(&*harness).get_tip_width();
        assert!(
            hinted > plain,
            "the hint row widens the tip: {hinted} vs {plain}"
        );
        tooltip_state(&*harness).invoke_unhover();

        // (b) The absurd caption keeps the window cap.
        tooltip_state(&*harness).invoke_hover(
                "an absurdly long tooltip label that cannot possibly fit a 1000 px window without wrapping somewhere long long long"
                    .into(),
                "".into(),
                ModelRc::default(),
                500.0,
                300.0,
                32.0,
                32.0,
            );
        harness.driver.advance_time(600);
        harness.driver.advance_time(0);
        assert!(
            tooltip_state(&*harness).get_tip_width() <= 1000.0 * 0.6 + 0.5,
            "the cap holds: {}",
            tooltip_state(&*harness).get_tip_width()
        );
        tooltip_state(&*harness).invoke_unhover();

        // (c) A keys-less hover is not widened by an empty model:
        //     the width returns to the caption term.
        tooltip_state(&*harness).invoke_hover(
            "short".into(),
            "".into(),
            ModelRc::default(),
            500.0,
            300.0,
            32.0,
            32.0,
        );
        harness.driver.advance_time(600);
        harness.driver.advance_time(0);
        assert_eq!(
            tooltip_state(&*harness).get_tip_width(),
            plain,
            "the keys-less width matches the plain caption term"
        );
        tooltip_state(&*harness).invoke_unhover();
    });
}

/// Chunk 9 (design D15) — the palette journey: open with the empty
/// query floor, type a needle across boards (cursor walk + overflow
/// count), prove the anchor's absence structurally (a live matching
/// anchor missing from the row counts is the filter's proof), jump to
/// a unique hit (board + focus retarget), and close on Escape without
/// dispatching anything to the engine.
#[test]
fn the_palette_searches_and_jumps_across_boards() {
    let (fixture, mut state) = fixture::two_board_state();
    // Board one's first stack: the decoy + the anchor ride there.
    let stack_a = state
        .stacks
        .values()
        .find(|stack| stack.board == fixture.board_one)
        .expect("board one stack")
        .id;
    let plant =
        |state: &mut AppState, stack: taskboard_domain::StackId, order: i64, title: &str| {
            let id = TaskId::from_uuid(uuid::Uuid::now_v7());
            let mut task = state.tasks.values().next().expect("fixture task").clone();
            task.id = id;
            task.stack = stack;
            task.order = order;
            task.title = title.to_owned();
            state.tasks.insert(id, task);
        };
    // The unique needle lives on board two (the jump crosses boards);
    // order 5 puts it at canonical row 1 of stack "c".
    plant(&mut state, fixture.stack_c, 5, "zebra needle");
    plant(&mut state, stack_a, 5, "zebra decoy");
    plant(&mut state, stack_a, 6, taskboard_domain::ANCHOR_CARD_TITLE);
    for n in 0..9 {
        plant(
            &mut state,
            fixture.stack_c,
            10 + n,
            &format!("zebra extra {n}"),
        );
    }

    support::harness::run_journey(state, move |harness| {
        macro_rules! window {
            () => {
                harness.handle.window()
            };
        }

        // Open: the empty-query floor, end to end.
        harness.press(ActionId::PaletteSearch);
        assert!(window!().get_palette_open(), "the palette opened");
        assert_eq!(window!().get_palette_model().row_count(), 0);
        assert_eq!(window!().get_palette_overflow(), 0);
        harness.assert_commands(&[]);

        // "zeb" matches the needle, the decoy, and nine extras —
        // eleven candidates. The cap keeps 8; the overflow counts
        // the real remainder (the anchor does not match this
        // query, so nothing is filtered here).
        harness.type_text("zeb");
        assert_eq!(window!().get_palette_model().row_count(), 8);
        assert_eq!(window!().get_palette_overflow(), 3);

        // The cursor ring-walks: Down lands on row 1.
        harness.stroke(parse("Down").expect("down"));
        assert_eq!(window!().get_palette_selected_index(), 1);

        // Escape closes without effect: the view, the board, and
        // the engine boundary are untouched.
        harness.stroke(parse("Escape").expect("escape"));
        assert!(!window!().get_palette_open(), "Escape closed");
        assert_eq!(window!().get_current_view(), View::Board);
        harness.assert_commands(&[]);

        // The anchor proof: the anchor task is live and its title
        // matches "taskboard" as a subsequence — an unfiltered
        // count of 1 would be a visible row; zero rows IS the
        // presentation-side filter.
        harness.press(ActionId::PaletteSearch);
        assert!(window!().get_palette_open());
        harness.type_text("taskboard");
        assert_eq!(
            window!().get_palette_model().row_count(),
            0,
            "the matching anchor is filtered from the palette rows"
        );
        assert_eq!(window!().get_palette_overflow(), 0);
        harness.stroke(parse("Escape").expect("escape"));
        assert!(!window!().get_palette_open());

        // The jump: a query only the needle matches, Return
        // activates — the view retargets to board two and the
        // needle's card renders emphasized (canonical row 1 of
        // the single stack).
        harness.press(ActionId::PaletteSearch);
        harness.type_text("zebra needle");
        assert_eq!(window!().get_palette_model().row_count(), 1);
        harness.stroke(parse("Return").expect("return"));
        assert!(!window!().get_palette_open(), "the jump ends the flow");
        assert_eq!(window!().get_current_view(), View::Board);
        assert_eq!(
            window!().get_board_bar_model().selected,
            1,
            "the jump selected board two"
        );
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 1)),
            "the needle's card is emphasized"
        );
    });
}
/// Round-3 D23 (R3-F35) — the show-task repro journey: open the
/// palette **from Today**, query a task that lives **on another
/// board**, Return. The board view mounts on the task's board, the
/// task's stack is selected, the card is emphasized (the pre-fix bug
/// left the board's first stack selected and the view unchanged), and
/// the `FocusScrollHint` global arms with the task's column/row so
/// the column `ListView` seeks. Sibling: activation from Settings.
#[test]
fn a_palette_activation_shows_the_task() {
    let (fixture, mut state) = fixture::two_board_state();
    let id = TaskId::from_uuid(uuid::Uuid::now_v7());
    let mut needle = state.tasks.values().next().expect("fixture task").clone();
    needle.id = id;
    needle.stack = fixture.stack_c;
    needle.order = 5;
    needle.title = "zebra needle".to_owned();
    state.tasks.insert(id, needle);

    support::harness::run_journey(state, move |harness| {
        macro_rules! window {
            () => {
                harness.handle.window()
            };
        }

        // From Today: the source view is part of the repro.
        harness.stroke(parse("Ctrl+T").expect("ctrl t"));
        assert_eq!(window!().get_current_view(), View::Today);

        // The palette round-trip: one unique hit, Return shows it.
        harness.press(ActionId::PaletteSearch);
        assert!(window!().get_palette_open());
        harness.type_text("zebra needle");
        assert_eq!(window!().get_palette_model().row_count(), 1);
        let before = window!()
            .global::<taskboard_ui_slint::FocusScrollHint>()
            .get_nonce();
        harness.stroke(parse("Return").expect("return"));

        assert!(!window!().get_palette_open(), "the jump ends the flow");
        assert_eq!(window!().get_current_view(), View::Board);
        assert_eq!(
            window!().get_board_bar_model().selected,
            1,
            "the task's board (board two) is selected"
        );
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 1)),
            "the needle's card is focused in its stack"
        );
        let hint = window!().global::<taskboard_ui_slint::FocusScrollHint>();
        assert!(
            hint.get_nonce() > before,
            "the retarget armed the scroll hint"
        );
        assert_eq!(
            (hint.get_target_a(), hint.get_target_b()),
            (0, 1),
            "column 0, canonical row 1 of the task's stack"
        );

        // From Settings: one semantics, no per-source branching —
        // the activation still mounts the board view on the
        // task's home.
        harness.press(ActionId::AppSettings);
        assert_eq!(window!().get_current_view(), View::Settings);
        harness.press(ActionId::PaletteSearch);
        harness.type_text("zebra needle");
        harness.stroke(parse("Return").expect("return"));
        assert_eq!(
            window!().get_current_view(),
            View::Board,
            "the view is always the task's home board"
        );
        assert_eq!(
            window!().get_board_bar_model().selected,
            1,
            "board two stayed selected"
        );
    });
}

/// A5a S-1 (#1302, D-2): a habit landing and a break-rule roster
/// landing arm the `FocusScrollHint` with their synthetic page slots
/// (4 = the habits section, 5 = the roster subsection) — the same
/// `(target-a, target-b)` convention the task rows speak. Red
/// pre-fix: the habit and roster walk rows pushed no hint at all
/// (the seam resolved `focused_task` only). Typed outcome pins (the
/// globals' nonce/index), never text.
#[test]
fn habit_and_roster_landings_arm_the_hint() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    let _rule = fixture::add_break_rule(
        &mut state,
        board,
        "Tea break",
        chrono::TimeDelta::minutes(90),
        taskboard_domain::Insistence::Alarm,
    );
    support::harness::run_journey(state, move |harness| {
        macro_rules! window {
            () => {
                harness.handle.window()
            };
        }
        macro_rules! hint {
            () => {
                window!().global::<taskboard_ui_slint::FocusScrollHint>()
            };
        }

        harness.stroke(parse("Ctrl+T").expect("ctrl t"));
        assert_eq!(window!().get_current_view(), View::Today);

        // The walk's entry lands on the first today row: the overdue
        // task (section 0, row 0).
        let before = hint!().get_nonce();
        harness.press(ActionId::NavFocusDown);
        assert!(hint!().get_nonce() > before, "the task entry arms the hint");
        assert_eq!(
            (hint!().get_target_a(), hint!().get_target_b()),
            (0, 0),
            "the task landing keeps the (section, row) convention"
        );

        // Onto the habit row: the habits section's synthetic slot 5
        // (the five task sections 0..=4 since #1697).
        let after_task = hint!().get_nonce();
        harness.press(ActionId::NavFocusDown);
        assert!(
            hint!().get_nonce() > after_task,
            "the habit landing arms the hint (dark pre-fix)"
        );
        assert_eq!(
            (hint!().get_target_a(), hint!().get_target_b()),
            (5, 0),
            "the habit landing targets the habits page slot"
        );

        // Onto the roster row: the roster's synthetic slot 6.
        let after_habit = hint!().get_nonce();
        harness.press(ActionId::NavFocusDown);
        assert!(
            hint!().get_nonce() > after_habit,
            "the roster landing arms the hint (dark pre-fix)"
        );
        assert_eq!(
            (hint!().get_target_a(), hint!().get_target_b()),
            (6, 0),
            "the roster landing targets the roster page slot"
        );
    });
}

/// A5a S-2 (#1302, D-7): the ends hold and the pointer law — a
/// vertical walk into either walk end, a jump idempotent at its
/// target, and a pointer row landing all leave the nonce unchanged
/// (the scroll reacts to a focus landing that changed something,
/// never to a key or a pointer). The pointer half rides the row
/// click seam (a focus write with no hint push by construction).
/// #1320 (D-1320a/b): the planner's walk landings arm the
/// `FocusScrollHint` with the cursor task's `(pane, row)` —
/// `target-a` = the pane (0 = placed boxes, 1 = the pool), `target-b`
/// = the row within the pane. The #622 fixed-page decision is NOT
/// reopened (no paging hint); only the focus-into-view hint is added.
/// Red pre-fix: the `PlanNextDay` arm was the typed inert, so the
/// planner walk armed nothing. Typed outcome pins (nonce + indices).
#[test]
fn planner_walk_landings_arm_the_hint() {
    let now = fixture::PINNED_NOW;
    let (fixture, mut state) = fixture::golden_state_at(now);
    // One placed box (tomorrow 9:00) + two pool rows: the panes both
    // populated, the pool walk has a second row to land on.
    let calendar = fixture::harness_calendar();
    let tomorrow = calendar.today(now).succ_opt().expect("tomorrow");
    let box_instant = calendar.instant(
        tomorrow,
        chrono::NaiveTime::from_hms_opt(9, 0, 0).expect("9:00"),
    );
    let mut boxed = state.tasks.get(&fixture.task0).expect("task").clone();
    boxed.scheduled = Some(box_instant);
    state.tasks.insert(fixture.task0, boxed);

    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            clock: Some(now),
            ..UiSettings::default()
        },
        move |harness| {
            macro_rules! window {
                () => {
                    harness.handle.window()
                };
            }
            macro_rules! hint {
                () => {
                    window!().global::<taskboard_ui_slint::FocusScrollHint>()
                };
            }

            harness.press(ActionId::ViewPlanNextDay);
            harness.driver.advance_time(0);
            assert_eq!(window!().get_current_view(), View::PlanNextDay);

            // The first vertical stroke arms the boxes pane's cursor at
            // row 0 (arm-then-step, US-15).
            let before = hint!().get_nonce();
            harness.handle.dispatch_action(ActionId::NavFocusDown);
            harness.driver.advance_time(0);
            assert!(
                hint!().get_nonce() > before,
                "the boxes-pane landing arms the hint"
            );
            assert_eq!(
                (hint!().get_target_a(), hint!().get_target_b()),
                (0, 0),
                "pane 0 (the placed boxes), its first row"
            );

            // Onto the pool pane: the pane switch, then the arm-then-step
            // stroke adopts the pool's first row.
            harness.handle.dispatch_action(ActionId::NavFocusRight);
            harness.driver.advance_time(0);
            let after_switch = hint!().get_nonce();
            harness.handle.dispatch_action(ActionId::NavFocusDown);
            harness.driver.advance_time(0);
            assert!(
                hint!().get_nonce() > after_switch,
                "the pool-pane landing arms the hint"
            );
            assert_eq!(
                (hint!().get_target_a(), hint!().get_target_b()),
                (1, 0),
                "pane 1 (the pool), its first row"
            );

            // One row down: the same convention, the next pool row.
            let after_first = hint!().get_nonce();
            harness.handle.dispatch_action(ActionId::NavFocusDown);
            harness.driver.advance_time(0);
            assert!(
                hint!().get_nonce() > after_first,
                "the second pool row's landing arms the hint"
            );
            assert_eq!(
                (hint!().get_target_a(), hint!().get_target_b()),
                (1, 1),
                "pane 1, its second row"
            );
        },
    );
}

#[test]
fn walk_ends_and_pointer_landings_rearm_nothing() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    let _rule = fixture::add_break_rule(
        &mut state,
        board,
        "Tea break",
        chrono::TimeDelta::minutes(90),
        taskboard_domain::Insistence::Alarm,
    );
    support::harness::run_journey(state, move |harness| {
        macro_rules! window {
            () => {
                harness.handle.window()
            };
        }
        macro_rules! hint {
            () => {
                window!().global::<taskboard_ui_slint::FocusScrollHint>()
            };
        }

        harness.stroke(parse("Ctrl+T").expect("ctrl t"));
        let before = hint!().get_nonce();

        // The first landing arms once; the top end holds after it.
        harness.press(ActionId::NavFirstItem);
        assert!(hint!().get_nonce() > before, "the first jump arms once");
        let top = hint!().get_nonce();
        harness.press(ActionId::NavFocusUp);
        assert_eq!(hint!().get_nonce(), top, "the top end holds (no wrap)");

        // The last row (the roster) arms once; the bottom end and a
        // repeated jump both hold.
        harness.press(ActionId::NavLastItem);
        assert!(hint!().get_nonce() > top, "the last jump arms once");
        let bottom = hint!().get_nonce();
        harness.press(ActionId::NavFocusDown);
        assert_eq!(
            hint!().get_nonce(),
            bottom,
            "the bottom end holds (no wrap)"
        );
        harness.press(ActionId::NavLastItem);
        assert_eq!(
            hint!().get_nonce(),
            bottom,
            "the jump is idempotent at the target (the generalized              subject guard)"
        );

        // The pointer law: a row click moves the focus to the task
        // row and arms nothing.
        window!().invoke_today_row_clicked(0, 0);
        assert_eq!(
            hint!().get_nonce(),
            bottom,
            "a pointer selection hints nothing"
        );
    });
}

/// Round-3 D22 — the toolbar view switcher journey: the clicks drive
/// the same registry actions the keyboard uses (click ≡ key), the
/// pushed index tracks the mounted view in both directions
/// (reply-sourced), the settings round-trip shows the return view's
/// segment, the compact breakpoint keeps the switcher (it drops the
/// inbox chip, never the switcher), and a live board-create flow is
/// settled by a switcher click (the leaving rule).
#[test]
fn the_switcher_drives_and_tracks_the_view() {
    let (_fixture, state) = fixture::two_board_state();

    support::harness::run_journey(state, move |harness| {
        macro_rules! window {
            () => {
                harness.handle.window()
            };
        }

        #[allow(clippy::items_after_statements)] // the run closure's helper
        fn segment(driver: &SlintDriver, label: &str) -> support::driver::Element {
            driver
                .find_all_by_label(label)
                .into_iter()
                .find(support::driver::Element::is_radio_button)
                .unwrap_or_else(|| panic!("the {label} segment is present"))
        }

        // The pushed index tracks the view from the mount on.
        assert_eq!(window!().get_switcher_index(), 0, "the board branch");

        // Click → action: Today. The segment's radio-button role
        // is the address (the visible text labels echo the same
        // string); AT activation is the click path here.
        segment(&harness.driver, "Today").invoke_default_action();
        assert_eq!(window!().get_current_view(), View::Today);
        harness.driver.advance_time(0);
        assert_eq!(window!().get_switcher_index(), 1, "today lit");

        // Keyboard equivalence: Alt+1 lands where the Board
        // segment click does, and the echo is reply-sourced.
        harness.stroke(parse("Alt+1").expect("alt 1"));
        assert_eq!(window!().get_current_view(), View::Board);
        harness.driver.advance_time(0);
        assert_eq!(window!().get_switcher_index(), 0);

        // Settings round-trip: the segment names the return view.
        harness.press(ActionId::AppSettings);
        assert_eq!(window!().get_current_view(), View::Settings);
        harness.driver.advance_time(0);
        assert_eq!(window!().get_switcher_index(), 0, "return reads board");
        segment(&harness.driver, "Today").invoke_default_action();
        assert_eq!(window!().get_current_view(), View::Today);
        harness.driver.advance_time(0);
        assert_eq!(window!().get_switcher_index(), 1);

        // Compact: the switcher survives the breakpoint that
        // drops the inbox chip.
        harness.driver.set_window_size(600, 400);
        assert!(window!().get_compact_active(), "600 px is compact");
        assert!(
            harness.driver.find_by_label("Today").is_some(),
            "the switcher is mounted in compact"
        );
        segment(&harness.driver, "Board").invoke_default_action();
        assert_eq!(window!().get_current_view(), View::Board);
        harness.driver.advance_time(0);
        assert_eq!(window!().get_switcher_index(), 0);
        harness.driver.set_window_size(1280, 800);

        // A live board-create flow settles under the switcher
        // click (the leaving rule): the field closes, nothing
        // dispatches, the switch happens.
        harness.press(ActionId::BoardCreate);
        harness.driver.advance_time(0);
        assert!(window!().get_board_create_open(), "the flow armed");
        segment(&harness.driver, "Today").invoke_default_action();
        harness.driver.advance_time(0);
        assert!(
            !window!().get_board_create_open(),
            "the leaving settle ended the flow"
        );
        assert_eq!(window!().get_current_view(), View::Today);
        harness.assert_commands(&[]);
    });
}

/// Round-3 D24 (R3-F34) — the palette input row's geometry pin: with
/// zero rows the panel's height is exactly the input row (the field's
/// natural single-line height) plus the panel padding — the
/// full-screen-field regression's pin; with a full cap of rows the
/// panel stays content-sized and clamped above the status bar at the
/// minimum viewport.
#[test]
fn the_palette_input_row_stays_one_line() {
    let (_fixture, mut state) = fixture::two_board_state();
    let stack = *state.stacks.keys().next().expect("fixture stack");
    for n in 0..12 {
        let id = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut task = state.tasks.values().next().expect("fixture task").clone();
        task.id = id;
        task.stack = stack;
        task.order = 10 + n;
        task.title = format!("zebra row {n}");
        state.tasks.insert(id, task);
    }

    support::harness::run_journey(state, move |harness| {
        macro_rules! window {
            () => {
                harness.handle.window()
            };
        }

        #[allow(clippy::items_after_statements)] // the run closure's helper
        fn palette_panel(driver: &SlintDriver) -> support::driver::Element {
            driver
                .find_all_by_id("AppWindow::palette-panel")
                .into_iter()
                .next()
                .expect("the palette panel is mounted")
        }

        harness.press(ActionId::PaletteSearch);
        harness.driver.advance_time(0);
        // Zero rows: the panel is content-sized — the full-window
        // pane regression (the surplus distributing into the
        // field) cannot recur; the input row reads one line.
        let panel = palette_panel(&harness.driver);
        let field = harness
            .driver
            .find_all_by_label("Search")
            .into_iter()
            .next()
            .expect("the query field is addressable");
        let natural = f64::from(field.size().height);
        assert!(
            natural > 0.0 && natural < 100.0,
            "the input row is one line, not a pane"
        );
        let height = f64::from(panel.size().height);
        assert!(
            height < natural * 3.0,
            "the zero-row panel is content-sized ({height}), not a pane"
        );

        // Eight rows: content-driven, clamped above the status
        // bar, even at the minimum viewport.
        harness.type_text("zebra");
        harness.driver.advance_time(0);
        let panel = palette_panel(&harness.driver);
        assert_eq!(window!().get_palette_model().row_count(), 8);
        assert!(
            f64::from(panel.absolute_position().y + panel.size().height)
                <= f64::from(window!().get_status_top()),
            "the panel stays above the status bar"
        );
    });
}
