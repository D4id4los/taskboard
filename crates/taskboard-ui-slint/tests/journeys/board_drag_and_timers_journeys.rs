// SPDX-License-Identifier: AGPL-3.0-only

//! Pointer drag/slop/cancel, kiosk rotation, stack/title create and click-out, timers form and placement, journal ledger, break rules, and timer setter popover journeys.

use crate::journeys_support::{
    current_view, journal_ledger_state, keyboard, open_setter, rotation_settings, tab_to,
    today_section_counts,
};
use crate::support;
use chrono::TimeDelta;
use chrono::TimeZone as _;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{DriverOptions, JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::StateCommand;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{FieldValidity, View};

// -- the pointer drag-to-move journeys (r2 chunk-8, T-6..T-10) ----------

/// The drag journeys' geometry helper: the accessible button whose
/// label addresses the column (the header; the column list carries
/// the same label — the `is_accessible_button` disambiguator).
fn column_header(harness: &Harness, title: &str) -> (f32, f32) {
    let button = harness
        .driver
        .find_all_by_label(title)
        .into_iter()
        .find(support::driver::Element::is_accessible_button)
        .unwrap_or_else(|| panic!("the {title:?} header button is present"));
    let pos = button.absolute_position();
    let size = button.size();
    (pos.x + size.width / 2.0, pos.y + size.height / 2.0)
}

/// The drag flow's model surface (r2 D-D): the ghost's open flag, the
/// ghost card's snapshot title, and the target highlight index.
fn drag_surface(harness: &Harness) -> (bool, String, i32) {
    let window = harness.handle.window();
    let ghost = window
        .global::<taskboard_ui_slint::DragState>()
        .get_ghost_model();
    (
        window.get_board_drag_open(),
        ghost.title.to_string(),
        window.get_board_model().move_target,
    )
}

/// The D-F acceptance (b): press-hold-drag past the slop lifts the
/// ghost (the source card dims), moving over another column
/// highlights it, and the release dispatches **the same
/// `MoveTasksToGap`** the keyboard flow confirms — two mounts, one
/// fixture shape, one literal expected command (ruling 39a's command
/// shape; the landing is byte-identical to the retired append mint).
#[test]
fn the_pointer_drag_drops_the_keyboard_move_command() {
    let (fixture, state) = fixture::golden_state();
    let task0 = state
        .tasks
        .values()
        .find(|task| task.title == "task-0")
        .map(|task| task.id)
        .expect("the fixture's first task");
    let expected = StateCommand::MoveTasksToGap {
        tasks: vec![task0],
        stack: fixture.stack_b,
        gap: 1,
    };

    // The drag path.
    let (drag_state, expected_drag) = (state.clone(), expected.clone());
    support::harness::run_journey(drag_state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let (cx, cy) = support::driver::centre(&card);
        harness.driver.press_at(cx, cy);
        let (hx, hy) = column_header(&*harness, "b");
        // The arming move is consumed by the StartDrag hand-off;
        // the next move is the first DragMove the DropAreas see.
        harness.driver.drag_move_to(hx, hy);
        harness.driver.drag_move_to(hx, hy);
        harness.driver.advance_time(0);
        let (open, ghost_title, target) = drag_surface(&*harness);
        assert!(open, "the drag is on the model surface");
        assert_eq!(ghost_title, "task-0", "the ghost carries the snapshot");
        assert_eq!(target, 1, "the hovered column highlights");
        let source_dimmed = harness
            .handle
            .window()
            .get_board_model()
            .stacks
            .row_data(0)
            .expect("column")
            .tasks
            .row_data(0)
            .expect("card")
            .dragging_source;
        assert!(source_dimmed, "the source card carries the dim bit");
        harness.driver.release_at(hx, hy);
        harness.driver.advance_time(0);
        harness.assert_commands(&[expected_drag]);
        assert!(
            !harness.handle.window().get_board_drag_open(),
            "the drop closes the ghost"
        );
    });

    // The keyboard path: the same transition, the same literal command.
    let expected_kb = expected;
    support::harness::run_journey(state, move |harness| {
        harness.handle.window().invoke_board_task_clicked(0, 0);
        harness.press(ActionId::TaskMove);
        // UX-R8 D-1: three slot strokes walk to stack b's
        // after-last gap — whose slot order IS the append (the
        // drag leg's command, unchanged).
        harness.stroke(parse("Down").expect("Down"));
        harness.stroke(parse("Down").expect("Down"));
        harness.stroke(parse("Down").expect("Down"));
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[expected_kb]);
    });
}

/// R3-F4 (D1) — the ghost is card-sized: arming a drag captures the
/// source card's rendered size into `DragState` before the ghost's
/// first frame, so the ghost `TaskCard` mounts at the card's geometry —
/// never the window fill. Structural: the globals against the live
/// card element; no pixel assertions.
#[test]
fn the_drag_ghost_carries_the_source_cards_size() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let (cx, cy) = support::driver::centre(&card);
        let card_size = card.size();
        harness.driver.press_at(cx, cy);
        let (hx, hy) = column_header(&*harness, "b");
        harness.driver.drag_move_to(hx, hy);
        harness.driver.drag_move_to(hx, hy);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_board_drag_open(),
            "the drag is on the model surface"
        );
        let drag = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::DragState>();
        let (gw, gh) = (drag.get_ghost_width(), drag.get_ghost_height());
        assert!(
            gw > 0.0 && gh > 0.0,
            "the captured size is set before the ghost's first frame, got {gw}x{gh}"
        );
        assert_eq!(gw, card_size.width, "the ghost width is the card's");
        assert_eq!(gh, card_size.height, "the ghost height is the card's");
        harness.driver.release_at(hx, hy);
        harness.driver.advance_time(0);
    });
}

/// The (d) acceptance: a background refresh mid-drag re-derives the
/// ghost flag, the ghost snapshot, and the highlight from the flow —
/// they survive — and the release still dispatches (T-7).
#[test]
fn the_drag_surface_survives_interleaved_refreshes() {
    let (fixture, state) = fixture::golden_state();
    let task0 = state
        .tasks
        .values()
        .find(|task| task.title == "task-0")
        .map(|task| task.id)
        .expect("the fixture's first task");
    // The mid-drag engine snapshot: the SAME fixture (stable ids —
    // the dragged task must survive) plus a new task in stack b.
    let mut changed = state.clone();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let (cx, cy) = support::driver::centre(&card);
        harness.driver.press_at(cx, cy);
        let (hx, hy) = column_header(&*harness, "b");
        harness.driver.drag_move_to(hx, hy);
        harness.driver.drag_move_to(hx, hy);
        harness.driver.advance_time(0);

        // A concurrent engine change (the width journey's shape).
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
                order: 0,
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
        let (open, ghost_title, target) = drag_surface(&*harness);
        assert!(open, "the refresh keeps the drag open");
        assert_eq!(ghost_title, "task-0", "the ghost snapshot re-derives");
        assert_eq!(target, 1, "the highlight re-derives");
        harness.driver.release_at(hx, hy);
        harness.driver.advance_time(0);
        // The column-level release is the append aim: the mid-drag
        // insert left stack b holding two rows, so the append gap is 2
        // (the retired mint's absolute order read 1 — the same
        // canonical landing, the removed collision-by-tie luck).
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![task0],
            stack: fixture.stack_b,
            gap: 2,
        }]);
    });
}

/// The (c) acceptance, arm 1: a release outside any column (over the
/// toolbar) cancels — no dispatch, the ghost closes (T-8a).
#[test]
fn a_release_outside_any_column_cancels_the_drag() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let (cx, cy) = support::driver::centre(&card);
        harness.driver.press_at(cx, cy);
        harness.driver.drag_move_to(500.0, 12.0);
        harness.driver.drag_move_to(500.0, 12.0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_board_drag_open(),
            "the drag opened over the dead zone"
        );
        harness.driver.release_at(500.0, 12.0);
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_board_drag_open(),
            "the cancel closes the ghost"
        );
        assert_eq!(
            harness.handle.window().get_board_model().move_target,
            -1,
            "no highlight survives"
        );
    });
}

/// The (c) acceptance, arm 2: Escape mid-drag cancels through D16's
/// binding with no dispatch, tears the native drag down, and the real
/// release afterwards cannot degrade into a click (T-8b).
#[test]
fn escape_mid_drag_cancels_and_the_release_clicks_nothing() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let (cx, cy) = support::driver::centre(&card);
        harness.driver.press_at(cx, cy);
        let (hx, hy) = column_header(&*harness, "b");
        harness.driver.drag_move_to(hx, hy);
        harness.driver.drag_move_to(hx, hy);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_board_drag_open());
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_board_drag_open(),
            "Escape ends the drag"
        );
        // The real release after the teardown: no spurious click.
        harness.driver.release_at(hx, hy);
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            harness.emphasized_card().is_none(),
            "the post-teardown release selects nothing"
        );
    });
}

/// The (c) acceptance, arm 3: a leaving effect (nav.next-view)
/// mid-drag cancels without dispatch (T-8c).
#[test]
fn a_leaving_effect_mid_drag_cancels_the_drag() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let (cx, cy) = support::driver::centre(&card);
        harness.driver.press_at(cx, cy);
        let (hx, hy) = column_header(&*harness, "b");
        harness.driver.drag_move_to(hx, hy);
        harness.driver.drag_move_to(hx, hy);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_board_drag_open());
        harness.press(ActionId::NavNextView);
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_board_drag_open(),
            "the view switch cancels the drag"
        );
    });
}

/// The D-H slop boundary (T-9): below the 8-px slop a release is a
/// click (the typed selection outcome); past it, the same gesture is
/// a drag whose release on the source column reorders the task to its
/// own stack's end — the keyboard ring's legal move, and still no
/// click.
#[test]
fn the_slop_boundary_separates_clicks_from_drags() {
    // Sub-slop: a click.
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let (cx, cy) = support::driver::centre(&card);
        harness.driver.press_at(cx, cy);
        harness.driver.drag_move_to(cx + 4.0, cy);
        harness.driver.release_at(cx + 4.0, cy);
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 0)),
            "the sub-slop release selected the card"
        );
    });

    // Past the slop: a drag that drops back on the source card.
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let (cx, cy) = support::driver::centre(&card);
        harness.driver.press_at(cx, cy);
        harness.driver.drag_move_to(cx + 20.0, cy);
        harness.driver.drag_move_to(cx + 20.0, cy);
        harness.driver.advance_time(0);
        let (open, _, _) = drag_surface(&*harness);
        assert!(open, "the drag armed past the slop");
        harness.driver.release_at(cx + 20.0, cy);
        harness.driver.advance_time(0);
        // UX-R8 D-2 (US-2/AC-2): the release lands in the card's
        // own gap zone — the in-place no-op dispatches nothing and
        // ends the drag silently (the old grammar appended here;
        // the release back on the card is the no-op by design
        // now). The append path stays pinned by
        // the_pointer_drag_drops_the_keyboard_move_command's
        // column-header release.
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_board_drag_open(),
            "the in-place release ends the drag"
        );
        assert!(
            harness.emphasized_card().is_none(),
            "the dragged release never clicked"
        );
    });
}

/// The T-10 refusal: with a flow already open (the create row), a
/// press-move on a card arms nothing — the `DragArea`s are disabled and
/// the view state refuses — and the open flow's field survives.
#[test]
fn a_drag_never_arms_while_another_flow_holds() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::TaskCreate);
        let create_open = |harness: &Harness| {
            harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("column")
                .create_open
        };
        assert!(create_open(&*harness), "the create row opened");
        let card = harness
            .driver
            .find_by_label("task-0")
            .expect("the first card is addressable");
        let (cx, cy) = support::driver::centre(&card);
        harness.driver.press_at(cx, cy);
        harness.driver.drag_move_to(cx + 20.0, cy);
        harness.driver.drag_move_to(cx + 20.0, cy);
        harness.driver.advance_time(0);
        let (open, _, target) = drag_surface(&*harness);
        assert!(!open, "the busy flow refuses the drag arm");
        assert_eq!(target, -1, "no highlight from the refused arm");
        assert!(create_open(&*harness), "the create row survived");
        harness.assert_commands(&[]);
    });
}

// -- K13: the kiosk ambient rotation (issue #363) ------------------------

/// J-K1 — the rotation flips on the dwell timer with zero input: the
/// declared order seeds the start view, the mock clock fires the
/// flip exactly at the dwell boundary, focus resets each flip, the
/// banner and the sync badge carry over, and the engine's command
/// log stays empty throughout (the no-engine-command end-to-end
/// witness).
#[test]
fn the_kiosk_rotation_flips_modes_on_the_dwell_timer() {
    let (_fixture, state, _walked) = fixture::today_overdue_state();
    support::harness::run_journey_with_settings(state, rotation_settings(), move |harness| {
        assert_eq!(
            current_view(&*harness),
            View::Board,
            "the appliance opens on modes[0]"
        );

        let banner_rows_before = harness.handle.window().get_banner_model().row_count();
        let sync_phase_before = harness.handle.window().get_sync_model().phase;

        harness.driver.advance_time(29_999);
        assert_eq!(
            current_view(&*harness),
            View::Board,
            "one millisecond inside the dwell: no flip"
        );
        harness.driver.advance_time(1);
        assert_eq!(
            current_view(&*harness),
            View::Today,
            "the dwell fires the flip"
        );
        assert_eq!(harness.emphasized_card(), None, "the flip resets focus");

        harness.driver.advance_time(30_000);
        assert_eq!(current_view(&*harness), View::Board, "the cycle wraps");
        assert_eq!(harness.emphasized_card(), None);

        // The carry-over is structural (K13 D6): pinned by
        // assertion across the flips.
        assert_eq!(
            harness.handle.window().get_banner_model().row_count(),
            banner_rows_before,
            "the banner rows are unchanged across flips"
        );
        assert_eq!(
            harness.handle.window().get_sync_model().phase,
            sync_phase_before,
            "the sync badge's phase is unchanged across flips"
        );

        assert_eq!(
            harness.engine.drain(),
            [] as [StateCommand; 0],
            "rotation must never reach the engine"
        );
    });
}

/// J-K2 — the passive reading: in both modes the kiosk gates hold
/// (inbox chip 0, notification surface empty) and the today model is
/// the PINNED board's degeneration — board one's overdue row, not
/// the desktop's cross-board two.
#[test]
fn the_kiosk_today_mode_renders_only_the_pinned_board() {
    let (_fixture, mut state, _walked) = fixture::today_overdue_state();
    // Live and awaiting alarms in the data: the gates must hold
    // against non-empty timer state, not just an empty one.
    let fired_at = chrono::Utc::now() - TimeDelta::minutes(1);
    let fired = fixture::add_alarm(&mut state, "kiosk-alarm", fired_at);
    fixture::deliver_alarm(&mut state, fired, fired_at);
    let _live = fixture::add_alarm(
        &mut state,
        "kiosk-timer",
        chrono::Utc::now() + TimeDelta::hours(1),
    );
    let state = state;
    support::harness::run_journey_with_settings(state, rotation_settings(), move |harness| {
        // Board mode (modes[0]): the gates hold.
        assert_eq!(current_view(&*harness), View::Board);
        assert_eq!(
            harness.handle.window().get_toolbar_inbox_count(),
            0,
            "kiosk is passive: the inbox chip counts to zero"
        );
        assert_eq!(
            harness.handle.window().get_notification_model().row_count(),
            0,
            "kiosk is banner-only: the surface model stays empty"
        );
        // The timers gate (DR-3/3, D-I6): the section, its rows,
        // and the status-bar chip are all forced off model-side.
        assert!(!harness.handle.window().get_timers_visible());
        assert_eq!(harness.handle.window().get_timers_model().row_count(), 0);
        assert_eq!(harness.handle.window().get_timers_awaiting(), 0);
        assert!(!harness.handle.window().get_timers_chip_visible());

        harness.driver.advance_time(30_000);
        assert_eq!(current_view(&*harness), View::Today);
        let counts = today_section_counts(&*harness);
        assert_eq!(
            counts.first().copied(),
            Some(1),
            "the pinned board's one overdue row renders (the desktop \
                 would show two — the filter is the kiosk degeneration)"
        );
        assert_eq!(
            harness.handle.window().get_toolbar_inbox_count(),
            0,
            "the gates hold across the flip"
        );
        assert_eq!(
            harness.handle.window().get_notification_model().row_count(),
            0
        );
        assert!(!harness.handle.window().get_timers_visible());
        assert_eq!(harness.handle.window().get_timers_model().row_count(), 0);
        assert!(!harness.handle.window().get_timers_chip_visible());

        harness.driver.advance_time(30_000);
        assert_eq!(
            current_view(&*harness),
            View::Board,
            "the flip back renders the board"
        );
    });
}

/// J-K3 — the desktop is inert: no rotation in the hand-over, so
/// advancing the mock clock past several would-be dwells flips
/// nothing, dispatches nothing, and the view stays the desktop
/// default.
#[test]
fn the_desktop_mount_never_rotates() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = Harness::mount_no_escape(SlintDriver::default(), state);
            assert_eq!(current_view(&harness), View::Today);
            for _ in 0..3 {
                harness.driver.advance_time(30_000);
                assert_eq!(current_view(&harness), View::Today, "no flips");
            }
            assert_eq!(harness.engine.drain(), [] as [StateCommand; 0]);
        },
    );
}

/// The empty-board create flow is visible (round-3 R5/F10, minimal
/// fix): the empty-board leg renders the same create field the
/// populated legs do, typing lands, and Return creates the stack.
/// The full centered-CTA empty-board page stays chunk 2 (D5).
#[test]
fn the_empty_board_stack_create_flow_opens_a_visible_field() {
    let state = fixture::empty_board_state();
    support::harness::run_journey(state, move |harness| {
        let create_open =
            |harness: &Harness| harness.handle.window().get_board_model().stack_create_open;

        harness.press(ActionId::StackCreate);
        assert!(create_open(&*harness), "the flow arms on the empty board");
        assert!(
            harness.driver.find_by_label("New stack name").is_some(),
            "the empty-board leg renders the create field (F10)"
        );
        harness.type_text("first");
        harness.stroke(parse("Return").expect("Return"));
        assert!(!create_open(&*harness), "the commit closed the flow");
        match harness.engine.drain().as_slice() {
            [StateCommand::CreateStack { title, order, .. }] => {
                assert_eq!(title.as_str(), "first");
                assert_eq!(*order, 0, "the first stack on the empty board");
            }
            other => panic!("the create reached the boundary, got {other:?}"),
        }
    });
}

/// Round-3 F26 — the title re-edit journey: detail entry never arms
/// (plan §6), the closed title's click arms the seeded editor, the
/// commit closes it, and clicking again re-arms — the exact repro
/// that was stuck before. The empty commit closes without dispatch.
#[test]
fn the_title_edits_clicks_arms_and_re_arms() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state.clone(), move |harness| {
        let edit_open = |harness: &Harness| harness.handle.window().get_task_model().edit_open;

        // Entry (the standard preset's Return on the focused
        // card) shows the display: no field, no flow, Normal
        // mode.
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);
        assert!(!edit_open(&*harness), "entry never arms (plan §6)");
        assert!(
            !harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_vi_insert(),
            "entry stays in normal mode"
        );
        harness.assert_commands(&[]);

        // Click the closed title: the field arms, seeded from the
        // display title (click ≡ key, §7.1).
        harness.driver.click_by_label("Edit title");
        harness.driver.advance_time(0);
        assert!(edit_open(&*harness), "the click arms the editor");
        assert_eq!(
            harness.handle.window().get_task_model().initial_text,
            "task-0",
            "the seed mirrors the current title"
        );

        // An empty commit closes without dispatching: backspace
        // past the whole seed (the click path's selection state
        // is not pinned), then Return on the empty buffer.
        for _ in 0..7 {
            harness.stroke(parse("Backspace").expect("Backspace"));
        }
        harness.stroke(parse("Return").expect("Return"));
        assert!(!edit_open(&*harness), "the empty commit closes");
        harness.assert_commands(&[]);

        // The exact F26 repro: clicking again re-arms.
        harness.driver.click_by_label("Edit title");
        harness.driver.advance_time(0);
        assert!(edit_open(&*harness), "the title is always re-armable");

        // A typed commit dispatches and closes.
        harness.type_text("renamed");
        harness.stroke(parse("Return").expect("Return"));
        assert!(!edit_open(&*harness), "the commit closed the editor");
        match harness.engine.drain().as_slice() {
            [StateCommand::UpdateTask { changes, .. }] => {
                assert_eq!(changes.title.as_deref(), Some("renamed"));
            }
            other => panic!("the title commit reached the boundary, got {other:?}"),
        }

        // The geometry pin (plan §6): the field stretches to the
        // detail body's full width — it is no longer nested in
        // the back row's centered column.
        harness.handle.dispatch_action(ActionId::TaskTitleEdit);
        harness.driver.advance_time(0);
        let field = harness
            .driver
            .find_by_label("Task title")
            .expect("the field is mounted");
        assert!(
            field.size().width > 300.0,
            "the field spans the body width, got {:?}",
            field.size()
        );
    });
}

/// Round-3 R1/F7 — the click-out journeys: an empty create flow
/// settles (discards) on a dead-zone click; a typed one commits
/// exactly once, and Return afterwards dispatches nothing (the
/// double-commit guard).
#[test]
fn a_dead_zone_click_settles_the_create_flow() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let create_open = |harness: &Harness| {
            harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("column")
                .create_open
        };

        // Empty buffer: the click-out discards, the mode returns,
        // and New Task works again without a second click.
        harness.press(ActionId::TaskCreate);
        assert!(create_open(&*harness));
        harness.driver.advance_time(0);
        harness.driver.click_at(10.0, 450.0);
        harness.driver.advance_time(0);
        assert!(!create_open(&*harness), "the empty click-out discards");
        assert!(!keyboard(&*harness).get_vi_insert(), "normal mode returns");
        harness.assert_commands(&[]);
        harness.press(ActionId::TaskCreate);
        assert!(create_open(&*harness), "New Task works again");
        harness.driver.click_at(10.0, 450.0);
        harness.assert_commands(&[]);

        // Typed buffer: the click-out commits exactly once, and a
        // Return afterwards dispatches nothing (the teardown
        // focus-lost echo is absorbed).
        harness.press(ActionId::TaskCreate);
        harness.type_text("clicked out");
        harness.driver.click_at(10.0, 450.0);
        harness.driver.advance_time(0);
        assert!(!create_open(&*harness), "the typed click-out commits");
        match harness.engine.drain().as_slice() {
            [StateCommand::CreateTask { title, .. }] => {
                assert_eq!(title.as_str(), "clicked out");
            }
            other => panic!("one create reached the boundary, got {other:?}"),
        }
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[]);
    });
}

/// US-2/S1 (#1543, UX plan W-4): the click-out owns dead space only —
/// a click on the create field itself is the field's own click: the
/// flow stays open and nothing dispatches (the no-fire law; the
/// dead-zone layers sit beneath every aimed surface).
#[test]
fn us2_s1_click_on_the_field_itself_does_not_settle() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let create_open = |harness: &Harness| {
            harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("column")
                .create_open
        };
        harness.press(ActionId::TaskCreate);
        assert!(create_open(&*harness));
        let element = harness
            .driver
            .find_by_label("New task title")
            .expect("the create field is mounted");
        let (x, y) = support::driver::centre(&element);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        assert!(
            create_open(&*harness),
            "the field's own click keeps the flow open"
        );
        harness.assert_commands(&[]);
    });
}

/// US-2/S2 (#1543, UX plan W-3): with no flow open the dead-zone
/// layers are disabled (`enabled: flow-open`) — a dead-space click
/// dispatches nothing and arms nothing (the adapter owns the
/// decision; with no route the settle funnel is never reached).
#[test]
fn us2_s2_flowless_dead_zone_click_dispatches_nothing() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.driver.advance_time(0);
        harness.driver.click_at(10.0, 450.0);
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("column")
                .create_open,
            "no flow armed itself"
        );
    });
}

/// US-3/S1 (#1543, UX plan W-2): the click-out covers the legs
/// outside the columns viewport — on the empty board the armed
/// stack-create flow settles by its own rule (an empty buffer
/// discards, nothing dispatches) when the surrounding dead space is
/// clicked (the board-level layer).
#[test]
fn us3_s1_board_level_click_out_settles_stack_create() {
    let state = fixture::empty_board_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        let create_open =
            |harness: &Harness| harness.handle.window().get_board_model().stack_create_open;
        harness.press(ActionId::StackCreate);
        assert!(create_open(&*harness), "the flow arms on the empty board");
        harness.driver.advance_time(0);
        harness.driver.click_at(10.0, 450.0);
        harness.driver.advance_time(0);
        assert!(
            !create_open(&*harness),
            "the board-level click-out settles the stack-create flow"
        );
        harness.assert_commands(&[]);
    });
}

/// #1546 (UX plan W-2 full-stack routing): on the empty board (W-1
/// unmounted, W-2 sole dead-zone layer), arming a non-text board flow
/// (`ActionId::BoardDelete` → `Flow::ConfirmDelete`) mounts no
/// `TextField`, so `text-flow-focus-lost` cannot fire. Clicking empty
/// board space settles the flow strictly through the W-2 route
/// (`BoardLayout::dead-zone-click-out` → `BoardView` → `AppWindow` →
/// `Adapter::on_board_dead_zone_clicked` → `settle_flow`).
#[test]
fn w2_board_level_click_out_settles_non_text_board_flow() {
    let state = fixture::empty_board_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.handle.dispatch_action(ActionId::BoardDelete);
        harness.driver.advance_time(0);

        assert!(
            harness.handle.window().get_board_delete_armed(),
            "board delete confirmation flow is armed"
        );
        assert!(
            harness.handle.window().get_board_flow_open(),
            "board-flow-open is pushed for non-text flows"
        );
        assert!(
            harness.driver.find_by_label("New stack name").is_none(),
            "no text field is mounted during the non-text board flow"
        );

        let w2 = harness
            .driver
            .find_all_by_id("BoardLayout::dead-zone-click-out");
        assert_eq!(w2.len(), 1, "W-2 mounts exactly once on the empty board");
        let w1 = harness
            .driver
            .find_all_by_id("BoardLayout::dead-zone-click-out-viewport");
        assert!(
            w1.is_empty(),
            "W-1 stays unmounted when the board has no stacks"
        );

        let pos = w2[0].absolute_position();
        let size = w2[0].size();
        assert!(
            size.width > 20.0 && size.height > 20.0,
            "W-2 must have non-trivial geometry ({}x{})",
            size.width,
            size.height
        );
        harness
            .driver
            .click_at(pos.x + 10.0, pos.y + size.height - 10.0);
        harness.driver.advance_time(0);

        assert!(
            !harness.handle.window().get_board_delete_armed(),
            "W-2 click-out settles the armed non-text board flow"
        );
        assert!(
            !harness.handle.window().get_board_flow_open(),
            "board-flow-open clears after W-2 click-out"
        );
        harness.assert_commands(&[]);
    });
}

/// DR-3/3 J-T1 — the desktop create→row→cancel loop: the form's
/// commit dispatches the exact `CreateAdhocAlarm`, the settle makes
/// the row render in the section (the chip lights up with it), and
/// the row's cancel affordance dispatches the exact
/// `CancelAdhocAlarm`, emptying the section by derivation.
#[test]
fn the_timers_form_creates_then_cancels() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        assert_eq!(current_view(&*harness), View::Today);
        assert!(!harness.handle.window().get_timers_chip_visible());
        // Fill the form: click-focus each field (the fields opt
        // out of the mount-time focus grab), type, commit on the
        // timing field's Return.
        let click_field = |harness: &mut Harness, label: &str| {
            let element = harness
                .driver
                .find_by_label(label)
                .unwrap_or_else(|| panic!("the field {label:?} is present"));
            let (x, y) = support::driver::centre(&element);
            harness.driver.click_at(x, y);
        };
        click_field(&mut *harness, "Timer label");
        harness.type_text("Tea");
        click_field(&mut *harness, "Timer timing (in 10m or at 09:30)");
        harness.type_text("in 3m");
        harness.stroke(parse("Return").expect("Return"));
        match harness.engine.drain().as_slice() {
            [StateCommand::CreateAdhocAlarm { label, when, .. }] => {
                assert_eq!(label.as_str(), "Tea");
                assert_eq!(
                    *when,
                    taskboard_domain::AdhocWhen::In(TimeDelta::minutes(3))
                );
            }
            other => panic!("the create reached the boundary, got {other:?}"),
        }

        harness.engine.settle(&harness.handle);
        assert_eq!(harness.handle.window().get_timers_model().row_count(), 1);
        assert!(harness.handle.window().get_timers_chip_visible());

        // The row's cancel affordance.
        harness.driver.click_by_label("Cancel timer");
        match harness.engine.drain().as_slice() {
            [StateCommand::CancelAdhocAlarm { .. }] => {}
            other => panic!("the cancel reached the boundary, got {other:?}"),
        }
        harness.engine.settle(&harness.handle);
        assert_eq!(harness.handle.window().get_timers_model().row_count(), 0);
        assert!(!harness.handle.window().get_timers_chip_visible());
    });
}

/// #1696: the inline timer creation form renders above the Break Rules
/// subsection (directly under the timer rows) rather than below it.
#[test]
fn the_timers_creation_form_renders_above_the_break_rules_subsection() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::ViewToday);
        assert_eq!(current_view(&*harness), View::Today);
        harness.handle.window().invoke_timers_break_create_toggled();
        harness.driver.advance_time(0);

        let timer_label = harness
            .driver
            .find_by_label("Timer label")
            .expect("the timer creation label field is mounted");
        let break_label = harness
            .driver
            .find_by_label("Break rule label")
            .expect("the break-rule creation label field is mounted");
        assert!(
            timer_label.absolute_position().y < break_label.absolute_position().y,
            "the timer creation form (y={}) must render above the Break Rules subsection (y={})",
            timer_label.absolute_position().y,
            break_label.absolute_position().y,
        );
    });
}

/// T-43 (#826): the created timer's acknowledgement rides the
/// status-notice lane — the create routes AND the typed created-
/// occurrence fact (the label plus its target) arms the notice.
#[test]
fn a_created_timer_routes_and_sets_the_status_notice() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        let click_field = |harness: &mut Harness, label: &str| {
            let element = harness
                .driver
                .find_by_label(label)
                .unwrap_or_else(|| panic!("the field {label:?} is present"));
            let (x, y) = support::driver::centre(&element);
            harness.driver.click_at(x, y);
        };
        click_field(&mut *harness, "Timer label");
        harness.type_text("Tea");
        click_field(&mut *harness, "Timer timing (in 10m or at 09:30)");
        harness.type_text("in 3m");
        harness.stroke(parse("Return").expect("Return"));
        match harness.engine.drain().as_slice() {
            [StateCommand::CreateAdhocAlarm { .. }] => {}
            other => panic!("the create reached the boundary, got {other:?}"),
        }
        assert!(
            harness.handle.window().get_notice_visible(),
            "the created-timer acknowledgement arms the status notice"
        );
    });
}

/// r4 D32 — the two-part countdown: a live timer's row renders the
/// fire instant (the `@` detail line) beside the countdown text, and
/// the insistence rung projects the badge bit — `normal` stays
/// badge-less (D-I9's ladder), `alarm` arms it. The per-second motion
/// is pinned at the unit tier (the seconds-gate tests + `SecondTick`):
/// the journey driver's mock clock moves slint timers, not the wall
/// clock the repaint driver reads, so a "changes across one clock
/// step" pin here would be nondeterministic (recorded deviation from
/// the stage-1 catalogue).
#[test]
fn the_timer_row_renders_the_two_part_countdown_and_the_rung() {
    let (_fixture, mut state) = fixture::journey_state();
    let _tea = fixture::add_alarm(
        &mut state,
        "Tea",
        chrono::Utc::now() + TimeDelta::minutes(5),
    );
    let _wake = fixture::add_alarm_with_rung(
        &mut state,
        "Wake",
        chrono::Utc::now() + TimeDelta::minutes(7),
        taskboard_domain::Insistence::Alarm,
    );
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        let rows = harness.handle.window().get_timers_model();
        assert_eq!(rows.row_count(), 2, "both live timers render");
        let normal = rows.row_data(0).expect("the ordered-first row");
        assert!(
            !normal.fire_time.is_empty(),
            "the fire instant's detail line renders"
        );
        assert!(!normal.countdown.is_empty(), "the countdown text renders");
        assert!(
            !normal.alarm_rung,
            "the normal rung is the silent default — no badge"
        );
        let escalation = rows.row_data(1).expect("the ordered-second row");
        assert!(
            escalation.alarm_rung,
            "the alarm rung projects the badge bit"
        );
        assert!(harness.handle.window().get_timers_chip_visible());
        assert!(
            !harness.handle.window().get_timers_chip().is_empty(),
            "the chip names the nearest fire"
        );
    });
}

/// r4 D-T7 — the insistence picker: the inline form's picker rides
/// the commit seam's third parameter — the alarm rung lands on the
/// captured command verbatim; the default pick is the silent `Normal`
/// rung. Typed commands, never label text.
#[test]
fn the_timers_form_carries_the_insistence_rung() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        let click_field = |harness: &mut Harness, label: &str| {
            let element = harness
                .driver
                .find_by_label(label)
                .unwrap_or_else(|| panic!("the element {label:?} is present"));
            let (x, y) = support::driver::centre(&element);
            harness.driver.click_at(x, y);
        };
        click_field(&mut *harness, "Timer label");
        harness.type_text("Wake");
        click_field(&mut *harness, "Timer timing (in 10m or at 09:30)");
        harness.type_text("in 2m");
        click_field(&mut *harness, "Alarm");
        harness.stroke(parse("Return").expect("Return"));
        match harness.engine.drain().as_slice() {
            [
                StateCommand::CreateAdhocAlarm {
                    label, insistence, ..
                },
            ] => {
                assert_eq!(label.as_str(), "Wake");
                assert_eq!(
                    *insistence,
                    taskboard_domain::Insistence::Alarm,
                    "the alarm rung rides the commit seam"
                );
            }
            other => panic!("the create reached the boundary, got {other:?}"),
        }

        // The default pick is the silent Normal rung (D-I9's
        // ladder): a fresh commit with the picker untouched.
        harness.engine.settle(&harness.handle);
        click_field(&mut *harness, "Timer label");
        harness.type_text("Tea");
        click_field(&mut *harness, "Timer timing (in 10m or at 09:30)");
        harness.type_text("in 2m");
        harness.stroke(parse("Return").expect("Return"));
        match harness.engine.drain().as_slice() {
            [StateCommand::CreateAdhocAlarm { insistence, .. }] => {
                assert_eq!(
                    *insistence,
                    taskboard_domain::Insistence::Normal,
                    "the default rung is the silent base"
                );
            }
            other => panic!("the create reached the boundary, got {other:?}"),
        }
    });
}

// -- T-19 (#802): the invoked disabled menu row sets the notice ----------

/// The doctrine's letter: an invoked disabled row reacts — the
/// status-line notice arms from the row's own registry description
/// (the why-text), nothing routes, and the menu stays open (the
/// invocation was refused, not performed).
#[test]
fn an_invoked_disabled_menu_row_sets_the_status_notice() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state.clone(), move |harness| {
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        let entries = window
            .global::<taskboard_ui_slint::KeyboardState>()
            .get_menu_entries();
        // The first disabled leaf row (the golden state carries
        // at least one — `app.undo` has no journal history to
        // undo). Index-resolved through the pushed model (the D2
        // id-table rule — no text matching).
        let index = (0..entries.row_count())
            .find(|i| {
                entries
                    .row_data(*i)
                    .is_some_and(|row| !row.enabled && !row.action.is_empty())
            })
            .unwrap_or_else(|| panic!("a disabled leaf row renders"));
        let row = entries.row_data(index).expect("the row");
        window.invoke_menu_entry_invoked(i32::try_from(index).expect("small index"));
        harness.driver.advance_time(0);
        assert!(
            window.get_notice_visible(),
            "the status-line notice arms — the click reacted"
        );
        assert!(
            window
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_menu_open(),
            "the menu stays open (the invocation was refused)"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "a disabled invocation routes nothing"
        );
        let _ = row;
    });
}

// -- T-15 (#798): the journal ledger's editor + staged delete ------------

// The ledger fixture (`journal_ledger_state`) lives in
// `journeys_support` (shared with the M3a confirm-strip suite).

/// US-9/S2 (T-15, #798): the ledger row activates into the inline
/// editor seeded from the stored row verbatim.
#[test]
fn us9_s2_the_ledger_row_activates_into_the_editor() {
    let (_id, state) = journal_ledger_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_current_view(), View::Review);
        let window = harness.handle.window();
        assert_eq!(window.get_review_model().reflection_rows.row_count(), 1);

        window.invoke_reflection_row_activated(0);
        harness.driver.advance_time(0);
        assert!(window.get_reflection_editor_open(), "the editor opened");
        assert_eq!(
            window.get_reflection_editor_text_echo().as_str(),
            "steady day",
            "the text echo is the stored row verbatim"
        );
        assert_eq!(window.get_reflection_editor_mood_echo().as_str(), "3");
        assert_eq!(window.get_reflection_editor_energy_echo().as_str(), "");
    });
}

/// US-9/S3 (T-15, #798): the editor commits the EXACT `journal edit`
/// change mask — the masked edit (text, energy set, a flag added; the
/// untouched mood rides `None`) and the accepted no-op (the exact
/// empty mask).
#[test]
fn us9_s3_the_editor_commits_the_exact_change_mask() {
    let (entry_id, state) = journal_ledger_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        let window = harness.handle.window();

        window.invoke_reflection_row_activated(0);
        harness.driver.advance_time(0);

        // The accepted no-op: an untouched editor commits the
        // exact empty mask.
        window.invoke_reflection_editor_committed();
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [
                StateCommand::UpdateReflection {
                    id,
                    text: None,
                    mood: None,
                    energy: None,
                    flags_add,
                    flags_remove,
                },
            ] => {
                assert_eq!(*id, entry_id);
                assert!(flags_add.is_empty() && flags_remove.is_empty());
            }
            other => panic!("the no-op commit routed the empty mask, got {other:?}"),
        }
        harness.engine.settle(&harness.handle);

        // The masked edit: new text, energy set, a flag added —
        // mood untouched (None rides the mask).
        window.invoke_reflection_row_activated(0);
        harness.driver.advance_time(0);
        window.invoke_reflection_editor_text_edited("rough afternoon".into());
        window.invoke_reflection_editor_energy_edited("2".into());
        window.invoke_reflection_editor_flag_toggled(0); // migraine: add
        harness.driver.advance_time(0);
        window.invoke_reflection_editor_committed();
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [
                StateCommand::UpdateReflection {
                    id,
                    text: Some(text),
                    mood: None,
                    energy: Some(Some(energy)),
                    flags_add,
                    flags_remove,
                },
            ] => {
                assert_eq!(*id, entry_id);
                assert_eq!(text.as_str(), "rough afternoon");
                assert_eq!(*energy, 2);
                assert_eq!(
                    flags_add,
                    &std::collections::BTreeSet::from([taskboard_domain::HealthFlag::Migraine])
                );
                assert!(flags_remove.is_empty());
            }
            other => panic!("the edit routed the exact mask, got {other:?}"),
        }
        harness.engine.settle(&harness.handle);
        assert!(
            !window.get_reflection_editor_open(),
            "a committed edit closes the editor"
        );
        assert_eq!(
            window
                .get_review_model()
                .reflection_rows
                .row_data(0)
                .expect("row")
                .text
                .as_str(),
            "rough afternoon",
            "the ledger echoes the committed text"
        );
    });
}

/// US-9/S4 (T-15, #798): the staged delete — the arm stroke dispatches
/// nothing; the strip's Confirm routes the exact `DeleteReflection`
/// (the row tombstones and leaves the live ledger).
#[test]
fn us9_s4_the_staged_delete_confirms_the_tombstone() {
    let (entry_id, state) = journal_ledger_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert_eq!(window.get_review_model().reflection_rows.row_count(), 1);

        window.invoke_reflection_remove_clicked(0);
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "arming dispatches nothing"
        );
        assert!(
            window
                .get_review_model()
                .reflection_rows
                .row_data(0)
                .expect("row")
                .armed,
            "the armed row renders its strip flag"
        );
        window.invoke_reflection_remove_confirmed(0);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::DeleteReflection { id }] => assert_eq!(*id, entry_id),
            other => panic!("the confirm reached the boundary, got {other:?}"),
        }
        harness.engine.settle(&harness.handle);
        assert_eq!(
            window.get_review_model().reflection_rows.row_count(),
            0,
            "the tombstoned row leaves the live ledger"
        );
    });
}

/// US-9/S6 (#2114, site 3): activating a stored journal row paints the
/// stored text in the editor's field — the a11y value seam reads the
/// paint; the model half (the echo == the stored row verbatim) is
/// already pinned by `us9_s2`. The window is sized before the row
/// activation (the geometry journeys' idiom): the a11y traversal
/// visits visible items only, so the editor's field below the ledger
/// must sit inside the window to be addressable.
#[test]
fn us9_s6_the_stored_journal_text_paints_in_the_editor_field() {
    let (_id, state) = journal_ledger_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_reflection_row_activated(0);
        harness.driver.advance_time(0);
        assert!(window.get_reflection_editor_open(), "the editor opened");
        let field = harness
            .driver
            .find_by_label("Journal entry text (empty = clear)")
            .filter(support::driver::Element::is_text_input)
            .expect("the editor's text field is addressable");
        assert_eq!(
            field.value().as_deref(),
            Some("steady day"),
            "the stored text paints in the editor's field"
        );
    });
}

// -- T-14 (#797): the break-rule roster in the timers composition --------

// -- T-14 (#797): the break-rule roster in the timers composition --------

/// US-9/S2 (T-14, #797): the roster renders the rule facts from the
/// stored row — label, alarm-rung bit, canonical threshold phrase,
/// roaming board.
#[test]
fn us9_s2_the_break_rule_roster_renders_the_rule_facts() {
    let (_fixture, mut state) = fixture::golden_state();
    let board = state
        .boards
        .keys()
        .next()
        .copied()
        .expect("the fixture board");
    let _ = fixture::add_break_rule(
        &mut state,
        board,
        "Tea break",
        chrono::TimeDelta::minutes(90),
        taskboard_domain::Insistence::Alarm,
    );
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        let model = harness.handle.window().get_break_rules_model();
        assert_eq!(model.row_count(), 1);
        let row = model.row_data(0).expect("the roster row");
        assert_eq!(row.label.as_str(), "Tea break");
        assert_eq!(row.threshold.as_str(), "1h30m", "the mint's text form");
        assert!(row.alarm_rung, "the rung rides verbatim");
    });
}

/// US-9/S3 (T-14, #797): the create form commits the exact
/// `CreateBreakRule` over the section's host board; a threshold parse
/// miss keeps the field text and routes nothing (the rule-add seam's
/// return convention).
#[test]
fn us9_s3_the_create_form_commits_the_exact_break_rule() {
    let (_fixture, state) = fixture::golden_state();
    let board = state
        .boards
        .keys()
        .next()
        .copied()
        .expect("the fixture board");
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);

        harness.driver.click_by_label("Add break rule");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_break_create_open(),
            "the form opened"
        );

        // The parse-miss arm: the flavour renders, nothing routes.
        let click_field = |harness: &mut Harness, label: &str| {
            let element = harness
                .driver
                .find_by_label(label)
                .unwrap_or_else(|| panic!("the field {label:?} is present"));
            let (x, y) = support::driver::centre(&element);
            harness.driver.click_at(x, y);
        };
        click_field(&mut *harness, "Break rule label");
        harness.type_text("Tea break");
        harness
            .handle
            .window()
            .invoke_timers_break_threshold_edited("nonsense".into());
        harness.driver.advance_time(0);
        click_field(&mut *harness, "Work threshold (e.g. 90m or 1h30m)");
        harness.type_text("nonsense");
        harness.stroke(parse("Return").expect("Return"));
        assert!(
            harness.engine.drain().is_empty(),
            "a threshold parse miss routes nothing"
        );
        assert!(
            harness.handle.window().get_break_threshold_validity() == FieldValidity::Invalid,
            "the miss renders the invalid flavour"
        );

        // The valid commit.
        harness
            .handle
            .window()
            .invoke_timers_break_threshold_edited("90m".into());
        harness.driver.advance_time(0);
        click_field(&mut *harness, "Work threshold (e.g. 90m or 1h30m)");
        harness.type_text("90m");
        harness.stroke(parse("Return").expect("Return"));
        match harness.engine.drain().as_slice() {
            [
                StateCommand::CreateBreakRule {
                    board: rule_board,
                    label,
                    threshold,
                    insistence,
                },
            ] => {
                assert_eq!(*rule_board, Some(board), "the rule roams the host board");
                assert_eq!(label.as_str(), "Tea break");
                assert_eq!(threshold.as_duration(), TimeDelta::minutes(90));
                assert_eq!(*insistence, taskboard_domain::Insistence::Normal);
            }
            other => panic!("the create reached the boundary, got {other:?}"),
        }
        harness.engine.settle(&harness.handle);
        assert!(
            !harness.handle.window().get_break_create_open(),
            "a valid commit closes the form"
        );
    });
}

/// #1335: on the board-free Today view the break-rule create draft
/// mints into the FIRST live board in canonical order (the D-4 law's
/// default — Today has no selected board to inherit; the picker is
/// #1314's territory).
#[test]
fn us9_s5_the_break_rule_create_defaults_to_the_first_live_board() {
    let (_fixture, mut state) = fixture::golden_state();
    let fixture_board = *state.boards.keys().next().expect("the fixture board");
    // A second live board whose id sorts BEFORE the fixture board's —
    // the canonical-first pick must win over every other live board.
    let earlier = taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(1));
    assert!(earlier < fixture_board, "the crafted id sorts first");
    state.boards.insert(earlier, fixture::board(earlier));
    let expected = earlier;
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.click_by_label("Add break rule");
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_timers_break_threshold_edited("90m".into());
        let element = harness
            .driver
            .find_by_label("Break rule label")
            .unwrap_or_else(|| panic!("the label field is present"));
        let (x, y) = support::driver::centre(&element);
        harness.driver.click_at(x, y);
        harness.type_text("Tea break");
        let element = harness
            .driver
            .find_by_label("Work threshold (e.g. 90m or 1h30m)")
            .unwrap_or_else(|| panic!("the threshold field is present"));
        let (x, y) = support::driver::centre(&element);
        harness.driver.click_at(x, y);
        harness.type_text("90m");
        harness.stroke(parse("Return").expect("Return"));
        match harness.engine.drain().as_slice() {
            [StateCommand::CreateBreakRule { board, .. }] => {
                assert_eq!(
                    *board,
                    Some(expected),
                    "the draft roams the canonical-first live board"
                );
            }
            other => panic!("the create reached the boundary, got {other:?}"),
        }
    });
}

/// US-9/S4 (T-14, #797): the staged remove — the arm stroke dispatches
/// nothing (the strip is the only verb that routes) and the strip's
/// Confirm dispatches the exact `DeleteBreakRule` over the armed
/// subject.
#[test]
fn us9_s4_the_staged_remove_confirms_the_exact_delete() {
    let (_fixture, mut state) = fixture::golden_state();
    let board = state
        .boards
        .keys()
        .next()
        .copied()
        .expect("the fixture board");
    let rule_id = fixture::add_break_rule(
        &mut state,
        board,
        "Tea break",
        chrono::TimeDelta::minutes(90),
        taskboard_domain::Insistence::Normal,
    );
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        assert_eq!(
            harness.handle.window().get_break_rules_model().row_count(),
            1
        );

        harness.driver.click_by_label("Remove break rule");
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "arming dispatches nothing"
        );
        assert!(
            harness
                .handle
                .window()
                .get_break_rules_model()
                .row_data(0)
                .expect("row")
                .armed,
            "the armed row renders its strip flag"
        );
        harness.driver.click_by_label("Confirm remove rule");
        match harness.engine.drain().as_slice() {
            [StateCommand::DeleteBreakRule { id }] => {
                assert_eq!(*id, rule_id, "the armed subject's exact delete");
            }
            other => panic!("the confirm reached the boundary, got {other:?}"),
        }
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.handle.window().get_break_rules_model().row_count(),
            0,
            "the removal empties the roster by derivation"
        );
    });
}

// -- r4 D33: the timers mouse setter (F13) --------------------------------

/// Which mounted surface a scoped click addresses. The
/// ordered-fixture discipline (#1324): popovers mount **last** in the
/// tree, so a popover-scoped lookup takes the *last* match and an
/// inline-scoped lookup the *first*. The discipline lives here — the
/// one shared address — not per-helper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mount {
    /// An already-mounted surface (the first match).
    Inline,
    /// A popover mounted over it (the last match).
    Popover,
}

/// The scoped segment click: the radio-role element is the address (a
/// label can echo on non-button elements whose default action is
/// inert). Under `debug_assertions` a scoped lookup that still
/// resolves to more matches than the known inline+popover pair panics
/// with a structural message (role + count, never UI text) — future
/// shared-label ambiguities surface at the click site instead of as a
/// wrong-element mystery.
fn click_segment_scoped(harness: &mut Harness, label: &str, mount: Mount) {
    let mut matches: Vec<_> = harness
        .driver
        .find_all_by_label(label)
        .into_iter()
        .filter(support::driver::Element::is_radio_button)
        .collect();
    assert!(
        !(cfg!(debug_assertions) && matches.len() > 2),
        "ambiguous segment click: {} radio-button matches for {label:?} (the inline+popover pair is the most the ordered fixture allows)",
        matches.len()
    );
    let element = match mount {
        Mount::Inline => matches.into_iter().next(),
        Mount::Popover => matches.pop(),
    };
    element
        .unwrap_or_else(|| panic!("the {mount:?} {label} segment is present"))
        .invoke_default_action();
    harness.driver.advance_time(0);
}

/// The segment click (the toolbar journey's idiom): the radio-role
/// element is the address — a label can echo on non-button elements
/// whose default action is inert.
fn click_segment(harness: &mut Harness, label: &str) {
    click_segment_scoped(harness, label, Mount::Inline);
}

/// The popover's segment click: the "Alarm"/"Normal" labels are
/// shared with the timers view's inline form, and the popover mounts
/// last in the tree — the ordered-fixture discipline
/// (`click_segment_scoped`'s doc carries it). Shared with the m3b
/// overlay module's commit-close legs (#2044) — the one definition of
/// the discipline.
pub(crate) fn click_popover_segment(harness: &mut Harness, label: &str) {
    click_segment_scoped(harness, label, Mount::Popover);
}

/// The popover's label-field click: the addressed role is the editable
/// (`TextInput`) — the label string also echoes on static Text nodes,
/// which are not the address. The popover mounts last in the tree, so
/// the *last* match is the popover's (the ordered-fixture discipline,
/// `open_setter`'s doc). Shared with the m3b overlay module's
/// commit-close legs (#2044) — the one definition of the discipline.
pub(crate) fn click_popover_label(harness: &mut Harness) {
    // The addressed role is the editable (TextInput): the label string
    // also echoes on static Text nodes, which are not the address.
    let mut matches: Vec<_> = harness
        .driver
        .find_all_by_label("Timer label")
        .into_iter()
        .filter(support::driver::Element::is_text_input)
        .collect();
    // The known pair is the inline form's field + the popover's (the
    // ordered fixture); a third editable match is ambiguity — surfaced
    // structurally, debug-mode only (#1324).
    assert!(
        !(cfg!(debug_assertions) && matches.len() > 2),
        "ambiguous popover label click: {} text-input matches for the label field (the inline+popover pair is the most the ordered fixture allows)",
        matches.len()
    );
    let element = matches.pop().expect("the popover's label field is mounted");
    let (x, y) = support::driver::centre(&element);
    harness.driver.click_at(x, y);
}

/// r4 D33 acceptance (b) — the parity contract: a timer created via
/// the popover (open → preset → label → commit) and one created via
/// the typed text form with the equivalent grammar dispatch the
/// `PartialEq`-equal `CreateAdhocAlarm` — same `AdhocWhen`, same
/// insistence. One parser, one seam, proven.
#[test]
fn the_setter_and_the_text_form_hit_the_same_commit_seam() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);

        // The popover leg: open, quick-fill the 5m preset (never
        // auto-commit, D-T6), label, commit.
        open_setter(&mut *harness);
        click_popover_segment(&mut *harness, "5m");
        click_popover_label(&mut *harness);
        harness.type_text("Tea");
        harness.driver.click_by_label("Set timer");
        harness.driver.advance_time(0);
        let popover_command = {
            let drained = harness.engine.drain();
            assert_eq!(
                drained.len(),
                1,
                "the popover dispatched exactly the create"
            );
            drained.into_iter().next().expect("one command")
        };
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "a successful commit closes the popover"
        );
        harness.engine.settle(&harness.handle);

        // The text-form leg: the same grammar typed, committed on
        // the timing field's Return.
        let click_field = |harness: &mut Harness, label: &str| {
            let element = harness
                .driver
                .find_by_label(label)
                .unwrap_or_else(|| panic!("the field {label:?} is present"));
            let (x, y) = support::driver::centre(&element);
            harness.driver.click_at(x, y);
        };
        click_field(&mut *harness, "Timer label");
        harness.type_text("Tea");
        click_field(&mut *harness, "Timer timing (in 10m or at 09:30)");
        harness.type_text("in 5m");
        harness.stroke(parse("Return").expect("Return"));
        let form_command = {
            let drained = harness.engine.drain();
            assert_eq!(drained.len(), 1, "the form dispatched exactly the create");
            drained.into_iter().next().expect("one command")
        };
        assert_eq!(
            popover_command, form_command,
            "popover ≡ text form ≡ same command (the one-parser contract)"
        );
    });
}

/// r4 D-T4 — the custom row's grammar: a picked time plus an explicit
/// Tomorrow composes `at <RFC-3339>` and commits as `At(instant)` at
/// the picked time of the next day — the one parser between the
/// composition and the engine (typed match, never label text).
#[test]
fn the_setter_composes_the_custom_row_grammar() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state.clone(), move |harness| {
        // Single-read capture (D-3/R3): `today` is this test's only
        // clock read; the expected `At` instant derives from it.
        // Residual (accepted, R2/R3): the adapter's
        // `recompose_timer_setter` keeps its own `Utc::now()` read
        // feeding `compose_timer_at` — a local midnight falling
        // between this capture and the compose is the accepted
        // millisecond-wide window.
        let today = chrono::Local::now().date_naive();

        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_setter(&mut *harness);
        // The stepper's seed-on-step (r4 D23): one `+` from the
        // unset state composes 00:15 — the pushed mirror moves off
        // the `--:--` sentinel and the fire caption renders. The
        // seam seeds the *stepped* value; seeding the pre-step
        // anchor left the display frozen while the composition
        // moved (the TimeField's re-seed contract).
        harness.driver.click_by_label("Step time forward");
        harness.driver.advance_time(0);
        assert_ne!(
            harness.handle.window().get_timer_setter_time_text(),
            "--:--",
            "the stepper seeds the display with the stepped value"
        );
        assert!(
            !harness
                .handle
                .window()
                .get_timer_setter_fire_time()
                .is_empty(),
            "the stepped composition renders its fire instant"
        );
        // A fresh draft for the custom-row leg below: Escape
        // clears the setter-local state with the panel.
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        open_setter(&mut *harness);
        // The custom row: click-focus the time field, type the
        // lenient digits, pick Tomorrow.
        let time_field = harness
            .driver
            .find_by_label("Custom time")
            .expect("the custom time field is mounted");
        let (x, y) = support::driver::centre(&time_field);
        harness.driver.click_at(x, y);
        harness.type_text("09:30");
        harness.driver.advance_time(0);
        click_popover_segment(&mut *harness, "Tomorrow");
        assert!(
            !harness
                .handle
                .window()
                .get_timer_setter_fire_time()
                .is_empty(),
            "the composed fire instant's caption renders"
        );
        click_popover_label(&mut *harness);
        harness.type_text("Standup");
        harness.driver.click_by_label("Set timer");
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::CreateAdhocAlarm { when, .. }] => {
                let tomorrow = (today + chrono::TimeDelta::try_days(1).expect("one day"))
                    .and_hms_opt(9, 30, 0)
                    .expect("09:30");
                let expected = chrono::Local
                    .from_local_datetime(&tomorrow)
                    .single()
                    .expect("resolves")
                    .with_timezone(&chrono::Utc);
                assert_eq!(
                    *when,
                    taskboard_domain::AdhocWhen::At(expected),
                    "the explicit day choice is honored — no roll"
                );
            }
            other => panic!("the create reached the boundary, got {other:?}"),
        }
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the commit closed the popover"
        );
    });
}

/// r4 D33 §4.2 — the dismissal grammar: the scrim click and Escape
/// close without committing (drafts are setter-local, nothing is
/// dispatched); a successful commit closes; an absorbed miss (the
/// whitespace-empty label, D-P14) keeps the panel open with nothing
/// sent.
#[test]
fn the_setter_dismissal_layers_close_without_committing() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);

        // (a) The scrim click closes — no command.
        open_setter(&mut *harness);
        harness.driver.click_at(600.0, 40.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the outside click dismissed the panel"
        );
        harness.assert_commands(&[]);

        // (b) Escape closes — widget-internal, the action layer
        // never sees it, and still no command. The label click
        // hands the panel the focus a real open flow has.
        open_setter(&mut *harness);
        click_popover_label(&mut *harness);
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "Escape closed the panel"
        );
        harness.assert_commands(&[]);

        // (c) An absorbed miss keeps the panel open: a preset
        // quick-filled, no label — the empty-label absorb (D-P14).
        open_setter(&mut *harness);
        click_segment(&mut *harness, "10m");
        harness.driver.click_by_label("Set timer");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "the miss keeps the panel open"
        );
        harness.assert_commands(&[]);

        // (d) A successful commit closes and dispatches exactly
        // the create.
        click_popover_label(&mut *harness);
        harness.type_text("Tea");
        harness.driver.click_by_label("Set timer");
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the commit closed the panel"
        );
        harness.assert_commands(&[StateCommand::CreateAdhocAlarm {
            label: "Tea".to_owned(),
            when: taskboard_domain::AdhocWhen::In(TimeDelta::minutes(10)),
            insistence: taskboard_domain::Insistence::Normal,
        }]);
    });
}

/// #1306 — the `SegmentedControl` echo pins (structural, round law a):
/// the widget is deliberately stateless (r2 D26/D27), so the caller
/// owns the feedback half — a pick must move the bound index (the
/// adapter-pushed mirrors for day/insistence, the Slint-local in-out
/// for the quick presets). Typed index assertions only; no text pins.
#[test]
fn the_setter_segments_echo_their_picked_selection() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_setter(&mut *harness);

        // T1 — the day row's reply-sourced echo: the seam writes
        // `setter_day_offset` and the derive pass re-pushes it.
        click_popover_segment(&mut *harness, "Tomorrow");
        assert_eq!(
            harness.handle.window().get_timer_setter_day_index(),
            1,
            "the day pick echoes through the adapter's mirror"
        );

        // T2 — the insistence row's echo (also pins D1's
        // refresh_forced conversion: nothing else re-pushed this
        // seam when it was bare_mut).
        click_popover_segment(&mut *harness, "Alarm");
        assert_eq!(
            harness.handle.window().get_timer_setter_insist_index(),
            1,
            "the insistence pick echoes through the adapter's mirror"
        );

        // T3 — the presets row's Slint-local echo (a fill, not an
        // adapter-owned selection, D-T6).
        click_popover_segment(&mut *harness, "25m");
        assert_eq!(
            harness.handle.window().get_timer_setter_preset_index(),
            3,
            "the preset pick echoes through the local in-out"
        );
    });
}

/// #1306 — the wipe/reset pin (T4): the dismissal funnel clears the
/// adapter's mirrors (`clear_timer_setter`), so a fresh open seeds
/// every echoed index at 0; the preset mirror is reseeded by the
/// open seam (D3).
#[test]
fn the_setter_wipe_reseeds_the_echoed_indices() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_setter(&mut *harness);
        click_popover_segment(&mut *harness, "Tomorrow");
        click_popover_segment(&mut *harness, "Alarm");
        click_popover_segment(&mut *harness, "5m");
        assert_eq!(
            harness.handle.window().get_timer_setter_day_index(),
            1,
            "the pre-dismiss picks moved the mirrors"
        );
        assert_eq!(harness.handle.window().get_timer_setter_insist_index(), 1);
        assert_eq!(harness.handle.window().get_timer_setter_preset_index(), 1);

        // Escape rides the dismiss seam — the explicit decline that
        // routes `clear_timer_setter`.
        click_popover_label(&mut *harness);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "Escape closed the panel"
        );

        open_setter(&mut *harness);
        assert_eq!(
            harness.handle.window().get_timer_setter_day_index(),
            0,
            "the wipe reseeded the day echo"
        );
        assert_eq!(
            harness.handle.window().get_timer_setter_insist_index(),
            0,
            "the wipe reseeded the insistence echo"
        );
        assert_eq!(
            harness.handle.window().get_timer_setter_preset_index(),
            0,
            "the fresh open reseeded the preset echo"
        );
    });
}

/// #2090 — the setter's keyboard walk reaches the commit stop, and
/// bare Return on the walked-to commit commits: from the focused
/// label field the bare Tab walk rides the panel's declared order
/// (presets → label → time row → day → insistence → commit), lands on
/// the "Set timer" stop, and its Return fires the one
/// `CreateAdhocAlarm` through the existing seam — the commit row's
/// advertised `Return` hint, realized for the keyboard. Typed
/// outcomes only; keyboard strokes only after the setup clicks.
#[test]
fn the_setter_walk_reaches_the_commit_stop_and_return_commits() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_setter(&mut *harness);
        click_popover_segment(&mut *harness, "5m");
        click_popover_label(&mut *harness);
        harness.type_text("Tea");

        // The walk: bare Tab steps the panel's declared order to the
        // commit stop (the walk's established address contract — the
        // focused accessible label).
        tab_to(&mut *harness, "Set timer");

        // The walked-to commit's bare Return commits and closes.
        harness.stroke(parse("Return").expect("Return"));
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert_eq!(drained.len(), 1, "exactly the create dispatched");
        assert!(
            matches!(drained.as_slice(), [StateCommand::CreateAdhocAlarm { .. }]),
            "the commit dispatched the create, got {drained:?}"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the commit closed the panel"
        );
    });
}

/// #2090 — the walk's segment pick: from the panel's open grab the
/// bare Tab walk reaches the quick-preset segments (every segment a
/// tab stop, the segmented grammar), and bare Return on the walked-to
/// segment picks it — the two-way mirror echoes the index, and a pick
/// is not a commit (the panel stays open). Typed outcomes only.
#[test]
fn the_setter_presets_pick_on_bare_return_from_the_walk() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_setter(&mut *harness);

        // The walk from the panel scope reaches the "5m" segment.
        tab_to(&mut *harness, "5m");

        // Bare Return picks the focused segment.
        harness.stroke(parse("Return").expect("Return"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_timer_setter_preset_index(),
            1,
            "the walked-to segment's Return picked the 5m preset"
        );
        assert!(
            harness.handle.window().get_timer_setter_open(),
            "a pick is not a commit — the panel stays open"
        );
    });
}
