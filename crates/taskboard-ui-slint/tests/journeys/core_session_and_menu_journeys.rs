// SPDX-License-Identifier: AGPL-3.0-only

//! Ten-step keyboard session, board switching, two-tier menu, undo rows, and view graph journeys.

use crate::journeys_support::{facts, keyboard, model_snapshot};
use crate::support;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::JourneyDriver;
use support::fixture;
use support::guard::Verb;
use support::harness::Harness;
use taskboard_domain::StateCommand;
use taskboard_ui_slint::View;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;

/// §7.3 — the ten core verbs in one continuous session (one
/// continuous journey; per-step asserts inside — the length is the
/// contract's, not sprawl).
#[allow(clippy::too_many_lines)]
#[test]
fn the_ten_step_keyboard_session() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        // -- step 1: launch → the board view owns focus --------------

        assert_eq!(harness.handle.window().get_current_view(), View::Board);
        assert_eq!(harness.board_shape(), vec![2, 1], "one column per stack");
        assert!(
            harness.driver.find_by_label("Board").is_some(),
            "the board region is addressable"
        );
        // Focus *selection* seeds on the first walk step (the model
        // seam starts unfocused); ownership asserted from step 2 on.
        harness.assert_commands(&[]);

        // -- step 2: navigate items and views ------------------------
        harness.press(ActionId::NavFocusDown);
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 0)),
            "the first walk step lands on the first card"
        );
        harness.press(ActionId::NavFocusDown);
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 1)),
            "the second task of the first stack takes the emphasis"
        );
        harness.press(ActionId::NavFocusUp);
        assert_eq!(harness.emphasized_card(), Some((0, 0)));
        harness.assert_commands(&[]); // navigation dispatches nothing

        harness.press(ActionId::NavNextView);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::StackDetail
        );
        harness.press(ActionId::NavNextView);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);
        harness.press(ActionId::NavNextView);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Review,
            "the view cycle crosses the review surface (#214) before wrapping"
        );
        harness.press(ActionId::NavNextView);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Today,
            "the view cycle wraps through Today (chunk 10 D2)"
        );
        harness.press(ActionId::NavNextView);
        assert_eq!(harness.handle.window().get_current_view(), View::Board);
        harness.press(ActionId::NavPrevView);
        harness.press(ActionId::NavPrevView);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Review,
            "the backwards wrap crosses the review surface (#214)"
        );
        harness.press(ActionId::NavPrevView);
        assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);
        harness.press(ActionId::NavPrevView);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::StackDetail
        );
        harness.press(ActionId::NavPrevView);
        assert_eq!(harness.handle.window().get_current_view(), View::Board);
        harness.assert_commands(&[]);

        // -- step 3: task.create — one-character title (the guard
        //    convention: create counts N + x + Return against ≤ 3) --
        let create_row = |harness: &Harness, column: usize| {
            harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(column)
                .expect("column")
                .create_open
        };
        harness.guard.begin(Verb::Create);
        harness.press(ActionId::TaskCreate);
        assert!(create_row(&*harness, 0), "the create row opened in stack a");
        harness.assert_commands(&[]);
        harness.type_text("x");
        harness.stroke(parse("Return").expect("Return"));
        harness.guard.end(Verb::Create);
        assert!(!create_row(&*harness, 0), "the commit closed the row");
        harness.assert_commands(&[StateCommand::CreateTask {
            title: "x".into(),
            stack: fixture.stack_a,
            order: 2,
        }]);
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.board_shape(),
            vec![3, 1],
            "the created task joined stack a"
        );

        // -- step 4: task.edit — the created card is ALREADY the
        //    focused card (UX-R8 chunk-5 US-5's create-focus
        //    handoff landed on top of this journey's original
        //    NavNextItem walk — the walk steps are superseded; the
        //    emphasis assertion is the same oracle), open the
        //    detail, type over the selected title, save (R1's risk
        //    case: the title field's keyboard reachability) ------
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 2)),
            "the created task takes the emphasis"
        );
        harness.guard.begin(Verb::Edit);
        harness.press(ActionId::TaskEdit);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::TaskDetail,
            "task.edit opens the detail (focus ownership)"
        );
        // Recorded decision (round-3 chunk 1, plan §6 — F26):
        // task.edit never auto-arms the title; the editor arms
        // via the bound `task.title-edit` action (F2 in the
        // standard preset).
        harness.press(ActionId::TaskTitleEdit);
        harness.type_text("y");
        harness.stroke(parse("Return").expect("Return"));
        harness.guard.end(Verb::Edit);
        // The created task's id only exists once the fake applied the
        // create; the edit's command is matched structurally (exact
        // variant + typed title) and its id carries steps 5–7.
        let drained = harness.engine.drain();
        let created = match drained.as_slice() {
            [StateCommand::UpdateTask { id, changes }] if changes.title.as_deref() == Some("y") => {
                Some(*id)
            }
            other => panic!("the title edit reached the boundary, got {other:?}"),
        };
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.handle.window().get_task_model().title,
            "y",
            "the detail model reflects the retitled task"
        );
        let created = created.expect("the edit command carried the created task's id");

        // -- step 5: task.complete (the standard preset binds Space in
        //    the Board context; the keyboard path back is focus-board)
        harness.press(ActionId::NavFocusBoard);
        assert_eq!(harness.handle.window().get_current_view(), View::Board);
        harness.guard.begin(Verb::Complete);
        harness.press(ActionId::TaskComplete);
        harness.guard.end(Verb::Complete);
        harness.assert_commands(&[StateCommand::SetTaskDone {
            id: created,
            done: true,
        }]);
        harness.engine.settle(&harness.handle);

        // -- step 6: task.move — begin, slot-walk, confirm -----------
        // UX-R8 D-1: the walk is slot-shaped. Armed at the task's
        // own gap+1 in stack a (3 tasks → gaps 0..3, armed at 3);
        // two Down strokes walk to stack b's after-last gap —
        // whose slot order IS the append (last.order + 1 = 1).
        harness.guard.begin(Verb::Move);
        harness.press(ActionId::TaskMove);
        assert!(
            harness.handle.window().get_flow_hint_model().visible,
            "the flow hint shows while moving"
        );
        harness.stroke(parse("Down").expect("Down"));
        harness.stroke(parse("Down").expect("Down"));
        assert_eq!(
            harness.handle.window().get_board_model().move_target,
            1,
            "the second stack highlights as the target"
        );
        harness.stroke(parse("Return").expect("Return"));
        harness.guard.end(Verb::Move);
        assert!(
            !harness.handle.window().get_flow_hint_model().visible,
            "the confirm ends the flow hint"
        );
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![created],
            stack: fixture.stack_b,
            gap: 1,
        }]);
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.board_shape(),
            vec![2, 2],
            "the created task joined stack b"
        );

        // -- step 7: task.delete — the confirmation-free flow ---------
        harness.press(ActionId::TaskDelete);
        harness.assert_commands(&[StateCommand::DeleteTask { id: created }]);
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.board_shape(),
            vec![2, 1],
            "the view reconciles off the deleted subject"
        );
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the session stays on the board"
        );

        // -- step 8: app.menu — open, cursor walk to the last row
        //    (Quit is pinned last by the curation), invoke: the
        //    keyboard re-dispatch path closes the menu and fires
        //    the exit effect (counter seam).
        harness.guard.begin(Verb::MenuInvoke);
        harness.press(ActionId::AppMenu);
        macro_rules! keyboard_state {
            () => {
                harness
                    .handle
                    .window()
                    .global::<taskboard_ui_slint::KeyboardState>()
            };
        }
        assert!(keyboard_state!().get_menu_open(), "app.menu opens the menu");
        assert_eq!(keyboard_state!().get_menu_selected_index(), 0);
        let rows = keyboard_state!().get_menu_entries().row_count();
        assert!(rows > 1, "the curated root page offers multiple rows");
        for _ in 1..rows {
            harness.press(ActionId::MenuNext);
        }
        assert_eq!(
            keyboard_state!().get_menu_selected_index(),
            i32::try_from(rows - 1).unwrap_or(i32::MAX),
            "the cursor reaches the pinned-last Quit row"
        );
        assert_eq!(
            keyboard_state!()
                .get_menu_entries()
                .row_data(rows - 1)
                .expect("row")
                .action,
            "app.exit",
            "Quit is the last row"
        );
        harness.press(ActionId::MenuInvoke);
        harness.guard.end(Verb::MenuInvoke);
        assert!(
            !keyboard_state!().get_menu_open(),
            "the invoke closed the menu"
        );
        assert_eq!(
            harness.handle.quit_requests(),
            1,
            "the re-dispatched Quit fired the exit effect"
        );
        harness.assert_commands(&[]);

        // -- step 9: read the sync status indicator -------------------
        //    Typed model read (the badge's label text is data, never
        //    an assertion target).
        let sync = harness.handle.window().get_sync_model();
        assert_eq!(sync.phase, taskboard_ui_slint::SyncPhaseUi::Offline);
        assert_eq!(sync.pending, 2, "the fixture's pending ops render");

        // -- step 10: app.exit — the typed quit outcome (the second
        //    quit of the session; step 8's menu invoke was the
        //    first) -----------------------------------------------
        harness.press(ActionId::AppExit);
        assert_eq!(
            harness.handle.quit_requests(),
            2,
            "the exit effect fired once per quit (menu + direct)"
        );
        harness.assert_commands(&[]);

        // -- T7: the §9.2 verdict over the session's counts -----------
        for (verb, count) in harness.guard.recorded() {
            tracing::info!(?verb, count, "keypress count");
        }
        assert_eq!(
            support::guard::verdict(harness.guard.recorded()),
            [],
            "no §9.2 ceiling exceeded"
        );
    });
}

/// The chunk-7 board leg (design §3.8, one behaviour, one test): the
/// keyboard walk over the canonical board order with no wrap, the
/// second board's stacks re-rendered, the toolbar title switched,
/// nothing dispatched at any step (the dumb-client pin), and a
/// compact leg — the strip hidden, keyboard switching remains.
#[test]
fn board_switching_walks_boards_by_keyboard() {
    let (_fixture, state) = fixture::two_board_state();
    support::harness::run_journey(state, move |harness| {
        assert_eq!(harness.handle.window().get_current_view(), View::Board);
        assert_eq!(harness.board_shape(), vec![2, 1], "board one's stacks");
        assert_eq!(
            harness.handle.window().get_toolbar_title(),
            "board one",
            "the seed is the lowest live board"
        );
        harness.assert_commands(&[]);

        harness.press(ActionId::BoardNext);
        assert_eq!(
            harness.board_shape(),
            vec![1],
            "the second board's stacks re-rendered"
        );
        assert_eq!(harness.handle.window().get_toolbar_title(), "board two");
        harness.assert_commands(&[]);

        harness.press(ActionId::BoardNext);
        assert_eq!(harness.board_shape(), vec![1], "the last end holds");
        assert_eq!(harness.handle.window().get_toolbar_title(), "board two");

        harness.press(ActionId::BoardPrevious);
        assert_eq!(harness.board_shape(), vec![2, 1], "back to board one");
        assert_eq!(harness.handle.window().get_toolbar_title(), "board one");
        harness.assert_commands(&[]);

        // The compact leg (R9/kiosk): at 600 px the strip is
        // hidden and the keyboard walk still switches boards.
        harness.driver.set_window_size(600, 800);
        assert!(
            harness.handle.window().get_compact_active(),
            "600 px is the compact breakpoint"
        );
        harness.press(ActionId::BoardNext);
        assert_eq!(
            harness.board_shape(),
            vec![1],
            "keyboard switching works while the strip is hidden"
        );
        harness.assert_commands(&[]);
    });
}

/// D2/P1 — the outside-click dismissal layer: a click off the panel
/// closes the menu (before the layer existed it did nothing), and a
/// stolen hamburger click — the full-window layer covers the toolbar —
/// converges on the same full close. The layer's z-order is pinned by
/// this behavior, not by comments.
#[test]
fn an_outside_click_dismisses_the_menu() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // A fixed geometry: the hamburger button occupies the
        // toolbar's right edge (x 952–984, y 16–48 at 1000 px).
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0); // instantiate the layer
        assert!(keyboard(&*harness).get_menu_open());
        // Off-panel: the window's left edge, mid-height.
        harness.driver.click_at(10.0, 450.0);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "an outside click dismisses"
        );

        // The stolen hamburger click: the layer covers the toolbar,
        // so the click dismisses instead of re-toggling.
        harness.handle.window().invoke_toolbar_menu_clicked();
        harness.driver.advance_time(0); // instantiate the layer
        assert!(keyboard(&*harness).get_menu_open());
        harness.driver.click_at(968.0, 32.0);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "a click over the hamburger while open is a dismissal, not a re-open"
        );
    });
}

/// D6 — the two-tier menu in both presentation modes: a parent row's
/// invocation opens the group's page (fly-out at regular width — its
/// facts land beside the root panel's; replace + a "Back" address at
/// compact width), `menu.next` walks the submenu, a leaf invocation
/// routes and closes, and Escape walks back level by level.
#[test]
#[allow(clippy::too_many_lines)] // the two-mode walk is the contract's length
fn the_two_tier_menu_navigates_levels_in_both_modes() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // Walk the cursor to the first submenu-parent row (the
        // quick rows precede the parents on the root page).
        let open_at_parent = |harness: &mut Harness| {
            harness.press(ActionId::AppMenu);
            let parent_index = (0..{
                let entries = keyboard(harness).get_menu_entries();
                entries.row_count()
            })
                .find(|i| {
                    keyboard(harness)
                        .get_menu_entries()
                        .row_data(*i)
                        .expect("row")
                        .submenu
                })
                .expect("the root page carries submenu parents");
            for _ in 0..parent_index {
                harness.press(ActionId::MenuNext);
            }
            harness.press(ActionId::MenuInvoke);
            assert!(
                keyboard(harness).get_menu_active_group() >= 0,
                "the parent invocation opened the group's page"
            );
            assert!(
                keyboard(harness).get_menu_submenu_entries().row_count() > 0,
                "the submenu model is mounted"
            );
        };

        // -- regular/expansive: the fly-out beside the root panel --
        harness.driver.set_window_size(1000, 900);
        open_at_parent(&mut *harness);
        assert!(
            facts(&*harness).get_flyout_width() > 0.0,
            "the fly-out panel is mounted"
        );
        assert!(
            facts(&*harness).get_flyout_x() + facts(&*harness).get_flyout_width()
                <= facts(&*harness).get_x(),
            "the fly-out sits left of the root panel, clear of it"
        );
        assert!(
            facts(&*harness).get_flyout_x() >= 8.0,
            "the fly-out stays inside the window"
        );
        // `menu.next` walks the submenu; invoking the first leaf
        // (task.create over the board chain) routes and closes.
        harness.press(ActionId::MenuInvoke);
        assert!(
            harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("col")
                .create_open,
            "the leaf invocation routed (the create row opened)"
        );
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the leaf invocation closed the menu"
        );
        harness.stroke(parse("Escape").expect("Escape")); // discard the flow

        // Escape walks back level by level.
        open_at_parent(&mut *harness);
        harness.stroke(parse("Escape").expect("Escape"));
        assert!(
            keyboard(&*harness).get_menu_open()
                && keyboard(&*harness).get_menu_active_group() == -1,
            "Escape at a submenu returns to the root page"
        );
        harness.stroke(parse("Escape").expect("Escape"));
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "Escape at the root closes"
        );

        // -- compact: replace mode with the Back address --
        harness.driver.set_window_size(600, 800);
        open_at_parent(&mut *harness);
        // Compact replaces: the Back row (chrome above the list)
        // exists only in this mode.
        harness.driver.click_by_label("Back");
        assert!(
            keyboard(&*harness).get_menu_open()
                && keyboard(&*harness).get_menu_active_group() == -1,
            "the back row returned to the root page"
        );
        // The replaced page's rows dispatch: the root cursor was
        // preserved on the parent row, so re-entering is one
        // invoke; the second invoke fires the submenu's first leaf
        // (task.create over the board chain).
        harness.press(ActionId::MenuInvoke);
        assert!(
            keyboard(&*harness).get_menu_active_group() >= 0,
            "re-entered"
        );
        harness.press(ActionId::MenuInvoke);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the compact leaf invocation closed the menu"
        );
        assert!(
            harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("col")
                .create_open,
            "the compact leaf invocation routed"
        );
    });
}

/// D4/P2/P2b — the panel is bounded on all four edges at every window
/// size, and the narrow fallback engages at 320 px (the panel spans
/// the window minus the space-2 margins). Structural reads of the
/// `MenuPanelFacts` rendering facts.
#[test]
fn the_menu_panel_stays_inside_the_window_at_every_size() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        for (width, height) in [(1000u32, 800u32), (600, 800), (320, 400)] {
            harness.driver.set_window_size(width, height);
            harness.press(ActionId::AppMenu);
            harness.driver.advance_time(0);
            assert!(
                harness
                    .handle
                    .window()
                    .global::<taskboard_ui_slint::KeyboardState>()
                    .get_menu_open()
            );
            let (x, w) = (facts(&*harness).get_x(), facts(&*harness).get_width());
            let margin = 8.0; // Theme.space-2 at scale 1
            #[allow(clippy::cast_precision_loss)]
            let (win_w, win_h) = (width as f32, height as f32);
            assert!(
                x >= margin && x + w <= win_w - margin,
                "panel [{x}, {}] inside [{margin}, {}] at {width}x{height}",
                x + w,
                win_w - margin,
            );
            let y = facts(&*harness).get_y();
            let h = facts(&*harness).get_height();
            assert!(
                y >= margin && y + h <= win_h - margin,
                "panel vertically inside at {width}x{height}: y={y} h={h}"
            );
            if width == 320 {
                assert_eq!(
                    w, 304.0,
                    "the narrow fallback spans the window minus margins"
                );
            }
            harness.stroke(parse("Escape").expect("Escape"));
            assert!(
                !harness
                    .handle
                    .window()
                    .global::<taskboard_ui_slint::KeyboardState>()
                    .get_menu_open()
            );
        }
    });
}

/// D3/F2 — a mouse row invocation routes AND closes: clicking the
/// "Edit task" row over a focused card navigates to the task detail
/// and the menu is closed afterwards — the same observable end state
/// the keyboard invoke path has always had.
#[test]
fn a_mouse_row_invocation_routes_and_closes() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // The curated root page's only enabled dispatching row is
        // the pinned Quit row (the view verbs live behind the
        // submenus) — the typed routing outcome is the exit effect.
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0); // instantiate the menu tree
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_menu_open()
        );

        harness.driver.click_by_label("Quit taskboard");
        assert_eq!(
            harness.handle.quit_requests(),
            1,
            "the routed action dispatched"
        );
        assert!(
            !harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_menu_open(),
            "the mouse invoke closed the menu"
        );
        harness.assert_commands(&[]); // nothing reached the engine
    });
}

/// #1406 — the hosted action menu (the hand-rolled `menu-backdrop` +
/// panel geometry retired onto `AnchoredOverlayHost`): the panel's
/// width law, its anchor, and the dismissal grammar survive the
/// migration. The width cap bounds the panel in `[320, 560]` with the
/// 304 narrow fallback at 320px; a click on the panel's own row
/// routes (the panel's content rides above the host's dismissal
/// layer, never displaced by it); a left-click AND a right-press
/// outside dismiss with zero commands; the fly-out sits left of the
/// root panel's facts with the facts non-zero (the host-mirrored
/// geometry, not the host-local `(0, 0)`), and an outside click in
/// the two-tier state still closes the whole menu.
#[test]
#[allow(clippy::too_many_lines)] // the three-geometry walk is the contract's length
fn action_menu_host_preserves_width_cap_flyout_anchor_and_dismissal() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        #[allow(clippy::cast_precision_loss)]
        for (width, height) in [(1000u32, 900u32), (600, 800), (320, 400)] {
            #[allow(clippy::cast_precision_loss)]
            let (win_w, win_h) = (width as f32, height as f32);
            harness.driver.set_window_size(width, height);
            harness.press(ActionId::AppMenu);
            harness.driver.advance_time(0);
            assert!(keyboard(&*harness).get_menu_open());
            let (x, y, w, h) = (
                facts(&*harness).get_x(),
                facts(&*harness).get_y(),
                facts(&*harness).get_width(),
                facts(&*harness).get_height(),
            );
            if width == 320 {
                assert_eq!(w, 304.0, "the narrow fallback spans minus margins");
            } else {
                assert!(
                    (320.0..=560.0).contains(&w),
                    "the width cap bounds the panel at {width}x{height}: {w}"
                );
            }
            assert!(
                x >= 8.0 && x + w <= win_w - 8.0 && y >= 8.0 && y + h <= win_h - 8.0,
                "the anchored panel stays inside the margins at {width}x{height}: \
                 [{x}, {y}, {}, {}]",
                x + w,
                y + h,
            );

            // The inside leg: the panel's own row receives the click
            // (a dismissal layer above it would zero the counter). At
            // the compact narrow geometry the pinned Quit row sits
            // below the Flickable's fold — the a11y query addresses
            // the visible rows only (the pre-existing scrolled-a11y
            // posture; the keyboard walk scrolls it into view) — so
            // the inside leg runs where the row is addressable.
            if harness.driver.find_by_label("Quit taskboard").is_some() {
                let quits_before = harness.handle.quit_requests();
                harness.driver.click_by_label("Quit taskboard");
                assert_eq!(
                    harness.handle.quit_requests(),
                    quits_before + 1,
                    "the inside click routed the row, not the dismissal"
                );
                assert!(
                    !keyboard(&*harness).get_menu_open(),
                    "the row invocation closed the menu"
                );
                harness.assert_commands(&[]);
            }

            // The outside legs: left-click and right-press dismiss
            // clean (zero commands — the destructive-role law). The
            // skipped inside leg leaves the menu open — settle it
            // first (AppMenu is not a menu-chain binding).
            if keyboard(&*harness).get_menu_open() {
                harness.stroke(parse("Escape").expect("Escape"));
                harness.driver.advance_time(0);
                assert!(!keyboard(&*harness).get_menu_open());
            }
            harness.press(ActionId::AppMenu);
            harness.driver.advance_time(0);
            assert!(keyboard(&*harness).get_menu_open());
            // The outside point: left-edge mid-height on the tall
            // windows, the toolbar band above the panel on the 400px
            // one (the panel top sits at the hamburger's bottom gap).
            #[allow(clippy::cast_precision_loss)]
            let (outside_x, outside_y) = if win_h > 460.0 {
                (10.0, 450.0)
            } else {
                (160.0, 20.0)
            };
            harness.driver.click_at(outside_x, outside_y);
            assert!(
                !keyboard(&*harness).get_menu_open(),
                "a left outside click dismisses at {width}x{height}"
            );
            harness.assert_commands(&[]);

            harness.press(ActionId::AppMenu);
            harness.driver.advance_time(0);
            assert!(keyboard(&*harness).get_menu_open());
            harness.driver.right_press_at(outside_x, outside_y);
            harness.driver.advance_time(0);
            assert!(
                !keyboard(&*harness).get_menu_open(),
                "a right outside press dismisses at {width}x{height}"
            );
            harness.assert_commands(&[]);
        }

        // The fly-out leg (regular/expansive only): walk to the first
        // submenu parent and open the group page.
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::AppMenu);
        let parent_index = (0..{
            let entries = keyboard(&*harness).get_menu_entries();
            entries.row_count()
        })
            .find(|i| {
                keyboard(&*harness)
                    .get_menu_entries()
                    .row_data(*i)
                    .expect("row")
                    .submenu
            })
            .expect("the root page carries submenu parents");
        for _ in 0..parent_index {
            harness.press(ActionId::MenuNext);
        }
        harness.press(ActionId::MenuInvoke);
        harness.driver.advance_time(0);
        assert!(
            keyboard(&*harness).get_menu_active_group() >= 0,
            "the group page opened"
        );
        assert!(
            facts(&*harness).get_flyout_width() > 0.0,
            "the fly-out mounted"
        );
        assert!(facts(&*harness).get_x() > 0.0, "the facts are mirrored");
        assert!(
            facts(&*harness).get_flyout_x() + facts(&*harness).get_flyout_width()
                <= facts(&*harness).get_x(),
            "the fly-out sits left of the root panel"
        );
        // An outside click in the two-tier state closes the whole
        // menu clean.
        harness.driver.click_at(10.0, 450.0);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the outside click closes the two-tier menu"
        );
        harness.assert_commands(&[]);
    });
}

/// Undo v1 surfaces (undo/2, ADR 0019) — J-1: the undo rows grey from
/// the published `UndoView`: an empty line renders both rows disabled;
/// a published `can_undo`/`can_redo` view enables them while the menu
/// holds (the models pass rebuilds the greying map on refresh).
#[test]
fn the_undo_rows_grey_from_the_published_undo_view() {
    let (_fixture, mut state) = fixture::golden_state();
    // golden_state carries the default (empty-line) view already; make
    // it explicit, then the live view for the second phase.
    state.undo = taskboard_domain::UndoView::default();
    support::harness::run_journey(state.clone(), move |harness| {
        let mounted_state = state.clone();

        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0); // instantiate the menu tree

        let row_state = |harness: &Harness, action: &str| {
            let entries = keyboard(harness).get_menu_entries();
            (0..entries.row_count())
                .map(|i| entries.row_data(i).expect("row"))
                .find(|row| row.action == action)
                .expect("the row renders on the root page")
                .enabled
        };
        assert!(
            !row_state(&*harness, "app.undo") && !row_state(&*harness, "app.redo"),
            "an empty line greys both rows"
        );

        // The engine publishes a live view; the open menu re-greys.
        // (The published snapshot is the one this test mounted —
        // nothing else has written — so the local clone is it.)
        let mut live = mounted_state;
        live.undo = taskboard_domain::UndoView {
            can_undo: true,
            can_redo: true,
            head_label: None,
            recent: vec![],
            total_recent: 0,
            branch_children: Vec::new(),
            redo_delete: None,
        };
        harness.engine.replace_state(live, &harness.handle);
        harness.driver.advance_time(0);
        assert!(
            row_state(&*harness, "app.undo") && row_state(&*harness, "app.redo"),
            "a live view enables both rows while the menu holds"
        );
        harness.assert_commands(&[]);
    });
}

/// Undo v1 surfaces (undo/2, ADR 0019) — J-2: invoking the rows sends
/// the target-free engine verbs through the fire-and-forget command
/// boundary (the dumb-client pin at the UI edge).
#[test]
fn invoking_the_undo_rows_sends_the_engine_verbs() {
    let (_fixture, mut state) = fixture::golden_state();
    state.undo = taskboard_domain::UndoView {
        can_undo: true,
        can_redo: true,
        head_label: None,
        recent: vec![],
        total_recent: 0,
        branch_children: Vec::new(),
        redo_delete: None,
    };
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);

        harness.driver.click_by_label("Undo");
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::Undo]);

        // The menu closed on the routed click (the mouse-row
        // contract); reopen for the redo row.
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Redo");
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::Redo {
            consent: taskboard_domain::RedoConsent::None,
        }]);
    });
}

/// F1/D1 — the hamburger is a stateful toggle and every open shows
/// the same entries: open → second click closes → third click opens a
/// model equal to the first open's (row count + per-row action ids,
/// structural).
#[test]
fn the_hamburger_toggles_and_every_open_shows_the_same_entries() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.handle.window().invoke_toolbar_menu_clicked();
        assert!(keyboard(&*harness).get_menu_open(), "the first click opens");
        let first = model_snapshot(&*harness);
        assert!(first.len() > 1, "the populated board offers rows");

        harness.handle.window().invoke_toolbar_menu_clicked();
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the second click closes"
        );

        harness.handle.window().invoke_toolbar_menu_clicked();
        assert!(
            keyboard(&*harness).get_menu_open(),
            "the third click reopens"
        );
        assert_eq!(
            model_snapshot(&*harness),
            first,
            "the second open reproduces the first open's entries"
        );

        // The keyboard path never re-fires while open: Escape
        // (menu.dismiss) closes cleanly after the toggle.
        let opened = keyboard(&*harness).get_menu_open();
        harness.stroke(parse("Escape").expect("Escape"));
        assert!(opened, "the third click left the menu open");
        assert!(!keyboard(&*harness).get_menu_open());
    });
}

/// §8.1 scriptability — the cold-start view-graph walk (chunk plan
/// §5.2): every view reachable by action, `nav.focus-board` returns
/// from everywhere, the menu and the edit flow's Escape always land
/// in a stable state (no dead ends), and the compact board's stack
/// switcher is keyboard-complete.
#[test]
#[allow(clippy::too_many_lines)] // the walk is the contract's length
fn the_view_graph_walks_from_a_cold_start_without_dead_ends() {
    fn current_view(harness: &Harness) -> View {
        harness.handle.window().get_current_view()
    }
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // Cold start: the board, no selection yet.
        assert_eq!(current_view(&*harness), View::Board);
        assert_eq!(harness.emphasized_card(), None, "no focus at rest");

        // Every view is reachable by action, and nav.focus-board
        // (Alt+1) returns from everywhere.
        harness.press(ActionId::NavNextView);
        assert_eq!(current_view(&*harness), View::StackDetail);
        harness.press(ActionId::NavFocusBoard);
        assert_eq!(current_view(&*harness), View::Board);

        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        assert_eq!(current_view(&*harness), View::TaskDetail);
        harness.press(ActionId::NavFocusBoard);
        assert_eq!(current_view(&*harness), View::Board);

        // The cycle wraps from any starting view (no one-way edges).
        // Review (#214) sits between TaskDetail and Today: the
        // backwards wrap from Board crosses Today first, then
        // Review, then TaskDetail.
        harness.press(ActionId::NavPrevView);
        assert_eq!(current_view(&*harness), View::Today, "wrap backwards");
        harness.press(ActionId::NavPrevView);
        assert_eq!(
            current_view(&*harness),
            View::Review,
            "the wrap's far edge is the review surface"
        );
        harness.press(ActionId::NavPrevView);
        assert_eq!(current_view(&*harness), View::TaskDetail);
        harness.press(ActionId::NavFocusBoard);
        assert_eq!(current_view(&*harness), View::Board);

        // The forward cycle reaches Review the same way: it is
        // read-only (a ledger), so entering it arms no flow and
        // nav.focus-board still returns.
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        assert_eq!(current_view(&*harness), View::Review);
        harness.press(ActionId::NavFocusBoard);
        assert_eq!(current_view(&*harness), View::Board);

        // The menu opens from the board and dismisses cleanly.
        harness.press(ActionId::AppMenu);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_menu_open()
        );
        harness.stroke(parse("Escape").expect("Escape"));
        assert!(
            !harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_menu_open()
        );

        // The create flow's Escape ends the flow back at rest.
        harness.press(ActionId::TaskCreate);
        assert!(
            harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("column")
                .create_open
        );
        harness.stroke(parse("Escape").expect("Escape"));
        assert!(
            !harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("column")
                .create_open,
            "Escape discarded the create flow"
        );

        // The edit flow's Escape leaves a stable TaskDetail (no dead
        // end): focus-board still works afterwards.
        harness.press(ActionId::NavFocusDown); // seed the focus walk
        harness.press(ActionId::TaskEdit);
        assert_eq!(current_view(&*harness), View::TaskDetail);
        harness.stroke(parse("Escape").expect("Escape"));
        assert!(
            !harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_vi_insert(),
            "the discard returned to normal mode"
        );
        harness.press(ActionId::NavFocusBoard);
        assert_eq!(current_view(&*harness), View::Board);
        harness.assert_commands(&[]); // the whole walk dispatched nothing

        // One compact leg (§6.4's keyboard-completeness proof): at
        // 600 px the switcher leads — nav.next-item walks the stacks
        // with selection-follows-focus, wrapping.
        harness.driver.set_window_size(600, 800);
        assert!(
            harness.handle.window().get_compact_active(),
            "600 px is the compact breakpoint"
        );
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            -1,
            "no stack is explicitly selected at mount (compact still renders the first via its effective-selected clamp)"
        );
        // Retreat hands the card focus back to the switcher level
        // (D8's selection-follows-focus entry point).
        harness.press(ActionId::NavFocusUp);
        assert_eq!(harness.emphasized_card(), None, "the switcher leads");
        // From the switcher, Down selects stack a and lands its first
        // task; the next Down walks that stack's cards.
        harness.press(ActionId::NavFocusDown);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            0,
            "the switcher step selects stack a"
        );
        assert_eq!(harness.emphasized_card(), Some((0, 0)));
        harness.press(ActionId::NavFocusDown);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            0,
            "the walk continues inside stack a"
        );
        assert_eq!(harness.emphasized_card(), Some((0, 1)));
        // Retreating past the first card hands focus back to the
        // switcher; the next step from there advances the selection
        // (wrap) to stack b and lands its first task.
        harness.press(ActionId::NavFocusUp);
        harness.press(ActionId::NavFocusUp);
        assert_eq!(harness.emphasized_card(), None, "back at the switcher");
        harness.press(ActionId::NavFocusDown);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            1,
            "the switcher selection advanced (wrapped) to stack b"
        );
        assert_eq!(
            harness.emphasized_card(),
            Some((1, 0)),
            "the emphasis sits on stack b's first card (its own column)"
        );
        // And one more switcher round wraps back to stack a.
        harness.press(ActionId::NavFocusUp);
        harness.press(ActionId::NavFocusDown);
        assert_eq!(
            harness.handle.window().get_board_model().selected_stack,
            0,
            "the switcher walk wraps"
        );
        assert_eq!(harness.emphasized_card(), Some((0, 0)));

        // Back at the regular width, the full board is keyboard-alive.
        harness.driver.set_window_size(1000, 800);
        assert!(!harness.handle.window().get_compact_active());
        harness.press(ActionId::NavFocusDown);
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 1)),
            "the regular full-board walk resumes across columns"
        );
        harness.assert_commands(&[]);
    });
}
