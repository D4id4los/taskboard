// SPDX-License-Identifier: AGPL-3.0-only

#[cfg(test)]
mod effort_parity_tests {
    // AC-3 (task-detail-editor UX plan US-3/D-8): the detail row and
    // the walk's placement parse (`commit_plan_place`) share ONE
    // predicate — the domain `Effort::parse_text_form`. The corpus
    // pins the agreement: both fronts accept/reject identically
    // because both call sites route the same function; the journeys
    // us3_s1/us3_s2 carry the funnel's behavioral proof.
    use crate::adapter::parse_effort_row;

    #[test]
    fn us3_s3_the_effort_row_parse_agrees_with_the_walk_parse() {
        for (text, accepted) in [
            ("45", true),
            ("1h30m", true),
            ("2h", true),
            ("90s", true),
            ("0", true),
            ("junk", false),
            ("1x", false),
            ("-5", false),
            ("h", false),
        ] {
            assert_eq!(
                parse_effort_row(text).is_some(),
                accepted,
                "{text}: the row's parse must be the walk's parse"
            );
            assert_eq!(
                parse_effort_row(text).is_some(),
                taskboard_domain::Effort::parse_text_form(text).is_some(),
                "{text}: one predicate, two fronts"
            );
        }
    }
}

#[cfg(test)]
mod menu_label_projection_tests {
    use crate::adapter::*;
    use crate::menu::MenuEntry;

    /// The Labels row's seam mapping (M2b D-12): the Rust tri-state
    /// folds onto the 0/1/2 wire ints, the swatch rides `swatch_hex`
    /// (lenient bodies arrive transparent), and the neutral triple
    /// maps for every registry/parent row — the check mark's
    /// dropdown-class law is untouched.
    #[test]
    fn the_menu_label_seam_maps_check_and_swatch() {
        let rows = vec![
            MenuEntry {
                action: None,
                label: std::borrow::Cow::Owned("green".to_owned()),
                description: "engine-derived",
                enabled: true,
                hint: Vec::new(),
                submenu: None,
                check: Some(crate::menu::LabelCheck::Checked),
                swatch: Some(taskboard_domain::Color::new("31cc7c")),
            },
            MenuEntry {
                action: None,
                label: std::borrow::Cow::Owned("mixed".to_owned()),
                description: "engine-derived",
                enabled: true,
                hint: Vec::new(),
                submenu: None,
                check: Some(crate::menu::LabelCheck::Mixed),
                swatch: Some(taskboard_domain::Color::new("nothex")),
            },
            MenuEntry {
                action: Some(ActionId::TaskDelete),
                label: std::borrow::Cow::Borrowed("Delete"),
                description: "registry",
                enabled: true,
                hint: Vec::new(),
                submenu: None,
                check: None,
                swatch: None,
            },
        ];
        let model = Adapter::menu_model(&rows);
        let checked = model.row_data(0).expect("checked row");
        assert_eq!(checked.check_state, 1);
        assert!(checked.has_swatch);
        assert_ne!(
            checked.swatch,
            slint::Color::from_argb_u8(0, 0, 0, 0),
            "a valid body mints the typed colour"
        );
        let mixed = model.row_data(1).expect("mixed row");
        assert_eq!(mixed.check_state, 2);
        assert!(mixed.has_swatch, "the lenient colour still mounts the slot");
        assert_eq!(
            mixed.swatch,
            slint::Color::from_argb_u8(0, 0, 0, 0),
            "a lenient body arrives transparent (the swatch_hex law)"
        );
        let plain = model.row_data(2).expect("registry row");
        assert_eq!(
            plain.check_state, 0,
            "a registry row maps the neutral check"
        );
        assert!(!plain.has_swatch);
    }

    /// The #1283 pin: an owned (engine-derived) label projects through
    /// the shell model verbatim — structural equality on the
    /// projected value, not text-in-DOM. The borrowed leg keeps
    /// projecting too (the source-compatibility half).
    #[test]
    fn an_owned_label_projects_through_the_shell_model() {
        let rows = vec![
            MenuEntry {
                action: Some(ActionId::HabitLog),
                label: std::borrow::Cow::Owned("Restore habit \u{201c}stretch\u{201d}".to_owned()),
                description: "engine-derived",
                enabled: true,
                hint: Vec::new(),
                submenu: None,
                check: None,
                swatch: None,
            },
            MenuEntry {
                action: Some(ActionId::AppExit),
                label: std::borrow::Cow::Borrowed("Quit taskboard"),
                description: "registry",
                enabled: true,
                hint: Vec::new(),
                submenu: None,
                check: None,
                swatch: None,
            },
        ];
        let model = Adapter::menu_model(&rows);
        assert_eq!(
            model.row_data(0).expect("row 0").label.as_str(),
            "Restore habit \u{201c}stretch\u{201d}",
            "the owned label survives the bridge verbatim"
        );
        assert_eq!(
            model.row_data(1).expect("row 1").label.as_str(),
            "Quit taskboard",
            "the borrowed label projects unchanged"
        );
    }
}

/// The round-8 B4 small-inventory seam pins (#1429, #1478, #1328,
/// #1449): typed seam-level outcomes at the lowest layer — the
/// adapter's effect/seam tier — never text oracles. A child module of
/// `adapter` so the #1478 direct construction can reach
/// `route_menu_action` (the arm-time dead subject is not reachable
/// through today's live-only menu openers).
#[cfg(test)]
mod ui_small_inventory_tests {
    use crate::KeyboardState;
    use crate::actions::ActionId;
    use crate::adapter::*;
    use crate::router::UiEffect;
    use crate::test_platform::on_slint_thread;
    use crate::{UiHandle, UiSettings, mount};
    use std::sync::Arc;
    use taskboard_domain::{
        AppState, Board, BoardClocks, Color, HabitClocks, HabitId, HabitTarget, NonZeroCount,
        Stack, StackClocks, StackId, Task, TaskClocks, TaskId,
    };
    use tokio::sync::{broadcast, mpsc};

    // -- fixture -------------------------------------------------------------

    fn fixture_board(id: taskboard_domain::BoardId) -> Board {
        let now = BoardClocks::epoch();
        Board {
            id,
            remote: None,
            title: "fixture board".to_owned(),
            color: Color::new(""),
            archived: false,
            deleted: false,
            clocks: BoardClocks {
                title: now,
                color: now,
                archived: now,
                deleted: now,
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        }
    }

    fn fixture_habit(board: taskboard_domain::BoardId) -> taskboard_domain::habit::Habit {
        taskboard_domain::habit::Habit {
            id: HabitId::from_uuid(uuid::Uuid::now_v7()),
            board,
            title: "water".to_owned(),
            description: String::new(),
            target: HabitTarget::PerDay(NonZeroCount::new(2).unwrap()),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: HabitClocks::all(chrono::Utc::now()),
            continued_from: None,
            deleted: false,
            by: None,
            paused_until: None,
            pause_span: None,
        }
    }

    /// One board, one stack, one titled task, one live habit — the
    /// smallest state every pin in this file can read.
    fn fixture() -> (AppState, TaskId, HabitId) {
        let board_id = taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7());
        let stack_id = StackId::from_uuid(uuid::Uuid::now_v7());
        let task_id = TaskId::from_uuid(uuid::Uuid::now_v7());
        let now = BoardClocks::epoch();
        let mut state = AppState::default();
        state.boards.insert(board_id, fixture_board(board_id));
        let stack = Stack {
            id: stack_id,
            remote: None,
            board: board_id,
            title: "stack".to_owned(),
            order: 0,
            archived: false,
            deleted: false,
            clocks: StackClocks {
                title: now,
                order: now,
                deleted: now,
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: None,
        };
        state.stacks.insert(stack_id, stack);
        let task = Task {
            id: task_id,
            remote: None,
            label_memberships: BTreeMap::new(),
            title: "fixture task".to_owned(),
            description: String::new(),
            duedate: Some(chrono::Utc::now() - chrono::TimeDelta::try_hours(2).unwrap()),
            scheduled: None,
            done: None,
            stack: stack_id,
            order: 0,
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: TaskClocks {
                title: now,
                description: now,
                duedate: now,
                scheduled: now,
                done: now,
                position: now,
                effort: now,
                importance: now,
                urgency: now,
                recur: now,
                kind: now,
                archived: now,
                deleted: now,
            },
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        };
        state.tasks.insert(task_id, task);
        let habit = fixture_habit(board_id);
        let habit_id = habit.id;
        state.habits.habits.insert(habit_id, habit);
        (state, task_id, habit_id)
    }

    // -- rig -----------------------------------------------------------------

    struct Rig {
        handle: UiHandle,
        _commands_rx: mpsc::Receiver<taskboard_domain::StateCommand>,
    }

    fn rig(state: AppState) -> Rig {
        let (commands_tx, commands_rx) = mpsc::channel(64);
        let (requests_tx, _requests_rx) = mpsc::channel(16);
        let (_system_tx, system_rx) = broadcast::channel(16);
        let (_signals_tx, signals_rx) = broadcast::channel(16);
        let (_health_tx, health) =
            tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
        let handle = mount(
            Arc::new(arc_swap::ArcSwap::from_pointee(state)),
            signals_rx,
            system_rx,
            commands_tx,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        Rig {
            handle,
            _commands_rx: commands_rx,
        }
    }

    impl Rig {
        fn adapter(&self) -> std::rc::Rc<std::cell::RefCell<crate::adapter::Adapter>> {
            self.handle.test_adapter()
        }

        /// Routes one action through the adapter's dispatch seam (the
        /// src tests' `route_action` pattern).
        fn route(&self, action: ActionId) {
            self.adapter()
                .borrow_mut()
                .route(self.handle.window(), action);
        }
    }

    // -- #1429: the right-click seam seats the focus-first discipline -------

    /// The habit row's right-click is the row activation's twin: the walk
    /// cursor seats (`focused_habit` mints, the exclusivity law clears a
    /// prior task landing) and the menu opens only past the landed focus.
    #[test]
    fn habit_context_seats_the_focus_and_opens_the_menu() {
        on_slint_thread(|| {
            let (state, _task, habit) = fixture();
            let rig = rig(state);
            // The exclusivity precondition: a task landing holds the walk
            // (the walk's first row on Today is the fixture task — tasks
            // lead, habits follow).
            rig.route(ActionId::NavNextItem);
            assert!(
                rig.adapter().borrow().view_state.focused_task().is_some(),
                "precondition: the task landing holds the cursor"
            );

            rig.handle
                .window()
                .invoke_habits_context_requested(0, 120.0, 120.0);

            let adapter = rig.adapter();
            let a = adapter.borrow();
            assert_eq!(
                a.test_focused_habit(),
                Some(habit),
                "the right-click mints the habit focus fact"
            );
            assert!(
                a.view_state.focused_task().is_none(),
                "the exclusivity law clears the task cursor (#1429)"
            );
            assert!(
                rig.handle
                    .window()
                    .global::<KeyboardState>()
                    .get_menu_open(),
                "the menu opens past the landed focus"
            );
        });
    }

    /// A stale right-click index is absorbed: no menu, no panic, no focus
    /// mint (the notification-row guard shape the left-click seam uses).
    #[test]
    fn habit_context_at_a_stale_index_absorbs_silently() {
        on_slint_thread(|| {
            let (state, _task, _habit) = fixture();
            let rig = rig(state);
            rig.handle
                .window()
                .invoke_habits_context_requested(9, 120.0, 120.0);
            let adapter = rig.adapter();
            let a = adapter.borrow();
            assert_eq!(
                a.test_focused_habit(),
                None,
                "a stale index never mints the focus fact"
            );
            assert!(
                !rig.handle
                    .window()
                    .global::<KeyboardState>()
                    .get_menu_open(),
                "no focus landed, no menu opens"
            );
        });
    }

    // -- #1478: the refused quota route disarms the restored focus ----------

    /// The quota menu route over an arm-time dead subject refuses (the
    /// typed notice lane), and the route's dispatch-scoped disarm now
    /// covers the survivor: the restored pre-close `focused_habit` dies
    /// with the refusal instead of outrunning it. The refusal path is
    /// constructed directly at the `route_menu_action` tier (the arm-time
    /// dead subject — no walkthrough through today's live-only openers can
    /// produce it).
    #[test]
    fn a_refused_quota_route_clears_the_restored_focus() {
        on_slint_thread(|| {
            let (state, _task, habit) = fixture();
            let rig = rig(state);
            // The row click seats the focus fact (the menu routes restore
            // exactly this capture).
            rig.handle.window().invoke_habits_row_activated(0);
            assert_eq!(
                rig.adapter().borrow().test_focused_habit(),
                Some(habit),
                "precondition: the row click seated the focus fact"
            );

            // The subject dies before the quota route (the arm-time dead
            // subject).
            let mut dead = rig.handle.test_state().load_full().as_ref().clone();
            let row = dead.habits.habits.get_mut(&habit).expect("fixture row");
            row.deleted = true;
            rig.handle.test_state().store(Arc::new(dead));

            // The quota menu route: the close leg restores the captured
            // focus, then the dispatch refuses on the dead subject.
            {
                let adapter_rc = rig.adapter();
                let mut a = adapter_rc.borrow_mut();
                a.route_menu_action(rig.handle.window(), ActionId::HabitQuotaEdit);
            }

            let adapter = rig.adapter();
            let a = adapter.borrow();
            assert!(
                !rig.handle
                    .window()
                    .global::<KeyboardState>()
                    .get_menu_open(),
                "the route closes the menu"
            );
            assert!(a.test_notice_armed(), "the refusal surfaces typed");
            assert_eq!(
                a.test_focused_habit(),
                None,
                "the refusal disarms the restored focus (#1478)"
            );
        });
    }

    // -- #1328: the MenuBack root-close leg honours the reset law -----------

    /// The Escape ladder's final close resets the page models exactly like
    /// `apply_close_menu` — `menu_entries`/`root_entries`/`menu_chain`/
    /// `menu_kind`/`menu_subject`/`quick_bar_entries` never survive the
    /// close.
    #[test]
    fn the_menu_back_root_close_resets_the_page_models() {
        on_slint_thread(|| {
            let (state, _task, _habit) = fixture();
            let rig = rig(state);
            // The main menu open (the root page's chain and entries mount).
            rig.route(ActionId::AppMenu);
            assert!(
                rig.handle
                    .window()
                    .global::<KeyboardState>()
                    .get_menu_open(),
                "the menu opened"
            );
            assert!(
                !rig.adapter().borrow().test_menu_models_reset(),
                "precondition: an open menu holds page models"
            );

            // The ladder's close leg: MenuBack at the root.
            rig.adapter()
                .borrow_mut()
                .apply_effect_for_test(rig.handle.window(), UiEffect::MenuBack);

            assert!(
                !rig.handle
                    .window()
                    .global::<KeyboardState>()
                    .get_menu_open(),
                "the close closed"
            );
            assert!(
                rig.adapter().borrow().test_menu_models_reset(),
                "the close leg resets every page model (#1328)"
            );
        });
    }

    // -- #1315: the habit card's hint-keys ride the keymap projection -------

    /// The habit row card's tooltip hint-keys equal the keymap's
    /// first-binding projection for the row's edit verb over the visible
    /// chain — the task-card grammar's structural oracle (the rendered
    /// model is compared against the projection's own output, never label
    /// prose). Red pre-fix: the card model hardcoded the empty list.
    #[test]
    fn the_habit_card_hint_keys_match_the_keymap_projection() {
        on_slint_thread(|| {
            use slint::Model as _;
            let (state, _task, _habit) = fixture();
            let rig = rig(state);
            let chain = rig.adapter().borrow().shell.chain();
            let keymap = crate::keymap::Keymap::from_preset(crate::keymap::Preset::Standard);
            let projected: Vec<slint::SharedString> = keymap
                .first_binding_display(ActionId::HabitEdit, &chain)
                .unwrap_or_default()
                .iter()
                .map(|stroke| slint::SharedString::from(stroke.as_str()))
                .collect();

            let model = rig.handle.window().get_habits_model();
            let row = model.row_data(0).expect("the fixture habit row renders");
            let rendered: Vec<slint::SharedString> = (0..row.hint_keys.row_count())
                .filter_map(|i| row.hint_keys.row_data(i))
                .collect();
            assert_eq!(
                rendered, projected,
                "#1315: the habit card's hint-keys are the keymap projection"
            );

            // #1734: every per-control hint slot on `HabitCardModel`
            // resolves in the visible Today chain (with focused-habit
            // translation) to that control's OWN action.
            let check_slot = |model: &slint::ModelRc<slint::SharedString>, expected: ActionId| {
                let strokes: Vec<crate::keymap::Stroke> = (0..model.row_count())
                    .filter_map(|i| model.row_data(i))
                    .map(|s| crate::keymap::stroke::parse(s.as_str()).expect("valid stroke"))
                    .collect();
                assert!(
                    !strokes.is_empty(),
                    "#1734: {expected:?} hint slot must be non-empty"
                );
                let resolved = keymap.resolve(&chain, &strokes).map(|id| match id {
                    ActionId::TaskComplete => ActionId::HabitLog,
                    ActionId::TaskTrackToggle => ActionId::HabitTrackToggle,
                    other => other,
                });
                assert_eq!(
                    resolved,
                    Some(expected),
                    "#1734: projected hint must resolve to {expected:?}"
                );
            };
            check_slot(&row.hint_keys, ActionId::HabitEdit);
            check_slot(&row.log_hint_keys, ActionId::HabitLog);
            check_slot(&row.track_hint_keys, ActionId::HabitTrackToggle);
        });
    }

    // -- #1449: the task variant titles the open task -----------------------

    /// The `TaskDetail` task variant's toolbar title is the open task's
    /// STORED title — the habit arm's shape one arm over; the board's
    /// title never answers for the detail root (the fixture renames the
    /// board so the two oracles cannot collide).
    #[test]
    fn the_task_variant_titles_the_open_task() {
        on_slint_thread(|| {
            let (state, task, _habit) = fixture();
            let rig = rig(state);
            // The detail mounts over the fixture task (the walk lands, the
            // activation opens the detail root).
            rig.route(ActionId::NavNextItem);
            rig.route(ActionId::TaskEdit);
            assert_eq!(
                rig.handle.window().get_current_view(),
                crate::View::TaskDetail,
                "precondition: the task detail root mounts"
            );
            let stored = rig
                .handle
                .test_state()
                .load()
                .tasks
                .get(&task)
                .map(|t| t.title.clone())
                .expect("fixture task");
            assert_eq!(
                rig.handle.window().get_toolbar_title(),
                stored.as_str(),
                "the toolbar title is the open task's stored title (#1449)"
            );
        });
    }

    // -- #1467: the one-shot dies at every root-view landing --------------

    /// The quota opener's mint is the one sanctioned survivor (#1303) —
    /// but only until a root-view landing: the #1467 hygiene retires
    /// the one-shot at the effect pass's identity diff (the same
    /// enumerate-once tail that dismisses the tooltip and resets the
    /// editing facts), so a click fact minted on Today can never
    /// answer a later dispatch on another root view. The quota
    /// popover itself never changes the view identity, so the
    /// survivor survives its own dispatch (the quota journeys pin
    /// that half).
    #[test]
    fn the_root_view_landing_clears_the_habit_focus_one_shot() {
        on_slint_thread(|| {
            let (state, _task, _habit) = fixture();
            let rig = rig(state);
            // The mint: the quota opener's seam (the sanctioned
            // survivor's path — the fixture's single habit at row 0).
            rig.handle.window().invoke_habits_quota_edit_asked(0);
            assert!(
                rig.adapter().borrow().test_focused_habit().is_some(),
                "precondition: the opener's mint holds"
            );
            // The landing: a root-view flip away from Today.
            rig.route(ActionId::NavNextView);
            assert_eq!(
                rig.adapter().borrow().test_focused_habit(),
                None,
                "the landing retires the one-shot (#1467)"
            );
        });
    }

    // -- #1008: named menu re-projection seam ------------------------------

    fn menu_snapshot(model: &slint::ModelRc<crate::MenuEntryModel>) -> Vec<(String, bool)> {
        (0..model.row_count())
            .filter_map(|i| model.row_data(i))
            .map(|row| (row.action.to_string(), row.enabled))
            .collect()
    }

    /// T1 (#1008): calling `reproject_open_menu` while no menu is open
    /// is a pure no-op — menu models stay reset and the menu stays closed.
    #[test]
    fn reproject_seam_no_ops_while_the_menu_is_closed() {
        on_slint_thread(|| {
            let (state, _task, _habit) = fixture();
            let rig = rig(state);
            let kb = rig.handle.window().global::<KeyboardState>();
            assert!(!kb.get_menu_open(), "precondition: menu starts closed");
            rig.adapter()
                .borrow_mut()
                .reproject_open_menu(rig.handle.window());
            assert!(
                !kb.get_menu_open(),
                "re-projection never opens a closed menu"
            );
            assert!(
                rig.adapter().borrow().test_menu_models_reset(),
                "menu models stay reset on a closed-menu no-op"
            );
        });
    }

    /// T2 (#1008): the D-1 built-once pin stands for non-adopting object
    /// menus — a task-subject menu's projected `(action, enabled)` rows
    /// are untouched by `reproject_open_menu`.
    #[test]
    fn reproject_seam_no_ops_on_a_task_subject_menu() {
        on_slint_thread(|| {
            let (state, task, _habit) = fixture();
            let rig = rig(state);
            let kb = rig.handle.window().global::<KeyboardState>();
            rig.adapter().borrow_mut().open_task_context_menu(
                rig.handle.window(),
                300.0,
                300.0,
                &[],
                Some(crate::presentation::RowSubject::Task(task)),
            );
            assert!(
                kb.get_menu_open(),
                "precondition: task context menu is open"
            );
            let before = menu_snapshot(&kb.get_menu_entries());
            assert!(!before.is_empty(), "precondition: task menu has entries");
            rig.adapter()
                .borrow_mut()
                .reproject_open_menu(rig.handle.window());
            let after = menu_snapshot(&kb.get_menu_entries());
            assert!(kb.get_menu_open(), "task context menu stays open");
            assert_eq!(
                after, before,
                "non-adopting task object menu keeps its built-once projection"
            );
        });
    }

    /// T3 (#1008): an adopting habit armed-flow flip re-projects in
    /// place at the kept anchor, and a second direct `reproject_open_menu`
    /// call is idempotent.
    #[test]
    fn reproject_seam_flips_the_habit_page_at_the_kept_anchor() {
        on_slint_thread(|| {
            let (state, _task, _habit) = fixture();
            let rig = rig(state);
            let kb = rig.handle.window().global::<KeyboardState>();
            rig.handle
                .window()
                .invoke_habits_context_requested(0, 120.0, 120.0);
            assert!(kb.get_menu_open(), "precondition: habit menu is open");
            let anchored = kb.get_menu_pointer_anchored();
            let x = kb.get_menu_pointer_x();
            let y = kb.get_menu_pointer_y();

            rig.route(ActionId::HabitRemove);

            assert!(kb.get_menu_open(), "armed remove keeps the habit menu open");
            assert_eq!(
                kb.get_menu_pointer_anchored(),
                anchored,
                "pointer anchor mode is preserved"
            );
            assert_eq!(
                (kb.get_menu_pointer_x(), kb.get_menu_pointer_y()),
                (x, y),
                "pointer anchor coordinates are preserved"
            );
            let armed_rows = menu_snapshot(&kb.get_menu_entries());
            assert!(
                armed_rows
                    .iter()
                    .any(|(action, enabled)| action == "habit.remove-cancel" && *enabled),
                "cancel row appears enabled on the armed page"
            );
            assert!(
                armed_rows
                    .iter()
                    .any(|(action, enabled)| action == "habit.remove-confirm" && *enabled),
                "confirm row flips enabled on the armed page"
            );
            assert!(
                armed_rows
                    .iter()
                    .any(|(action, enabled)| action == "habit.remove" && !*enabled),
                "arm row greys once armed"
            );

            rig.adapter()
                .borrow_mut()
                .reproject_open_menu(rig.handle.window());
            let after = menu_snapshot(&kb.get_menu_entries());
            assert_eq!(
                after, armed_rows,
                "a second re-projection is idempotent (not additive)"
            );
        });
    }

    /// T4 (#1008): when a 3-row armed submenu shrinks back to 2 rows on
    /// cancel with the cursor on the last row, `reproject_open_menu`
    /// clamps `selected` strictly below the shrunk row count.
    #[test]
    fn reproject_seam_clamps_the_cursor_when_the_armed_page_shrinks() {
        on_slint_thread(|| {
            let (state, _task, _habit) = fixture();
            let rig = rig(state);
            let kb = rig.handle.window().global::<KeyboardState>();
            rig.handle
                .window()
                .invoke_habits_context_requested(0, 120.0, 120.0);
            let convert_idx = rig
                .adapter()
                .borrow()
                .root_entries
                .iter()
                .position(|entry| entry.submenu.is_some())
                .expect("habit menu has the Convert submenu parent row");
            for _ in 0..convert_idx {
                rig.route(ActionId::MenuNext);
            }
            rig.route(ActionId::MenuInvoke);
            rig.route(ActionId::HabitConvertArm);
            let armed_len = kb.get_menu_submenu_entries().row_count();
            assert!(
                armed_len >= 2,
                "precondition: armed Convert submenu has at least 2 rows"
            );
            // Step the cursor onto the last row (habit.convert-cancel).
            let current = usize::try_from(kb.get_menu_selected_index())
                .expect("menu selected index is non-negative");
            for _ in current..(armed_len - 1) {
                rig.route(ActionId::MenuNext);
            }
            assert_eq!(
                usize::try_from(kb.get_menu_selected_index())
                    .expect("menu selected index is non-negative"),
                armed_len - 1,
                "precondition: cursor sits on the last row of the armed submenu"
            );

            rig.route(ActionId::HabitConvertCancel);
            let shrunk_len = kb.get_menu_submenu_entries().row_count();
            assert!(
                shrunk_len < armed_len,
                "precondition: disarmed Convert submenu shrinks (armed={armed_len}, shrunk={shrunk_len})"
            );
            let clamped = usize::try_from(kb.get_menu_selected_index())
                .expect("menu selected index is non-negative");
            assert!(
                clamped < shrunk_len,
                "cursor must clamp strictly inside the shrunk submenu page"
            );
        });
    }

    // -- US-57: the restart marker's verdict fold (#819) -----------------

    /// A rig variant whose request lane stays drainable (the fold
    /// test arms the lane directly; the send leg needs a live inbox).
    struct SettingsRig {
        handle: UiHandle,
        requests_tx: mpsc::Sender<crate::requests::UiRequest>,
        requests_rx: mpsc::Receiver<crate::requests::UiRequest>,
    }

    fn settings_rig() -> SettingsRig {
        let (commands_tx, _commands_rx) = mpsc::channel(64);
        let (requests_tx, requests_rx) = mpsc::channel(16);
        let (_system_tx, system_rx) = broadcast::channel(16);
        let (_signals_tx, signals_rx) = broadcast::channel(16);
        let (_health_tx, health) =
            tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
        let (state, _task, _habit) = fixture();
        let handle = mount(
            Arc::new(arc_swap::ArcSwap::from_pointee(state)),
            signals_rx,
            system_rx,
            commands_tx,
            requests_tx.clone(),
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        SettingsRig {
            handle,
            requests_tx,
            requests_rx,
        }
    }

    /// The settle's verdict fold (US-57, #819): an `OnRestart` key in
    /// the reply's own `applies` map arms the marker, a `Live` key
    /// never does, a non-Ok fold never arms, and the next send
    /// disarms (one outstanding edit's fact). The state fixture rides
    /// `fixture_state` (the module's habit/task fixture).
    #[test]
    fn the_settings_restart_marker_follows_the_registry_verdict() {
        use crate::adapter::replies::{PendingKind, PendingReply};
        use crate::requests::{Field, SettingsSnapshot, UiRequest};

        fn snapshot_with(key: &str, on_restart: bool) -> SettingsSnapshot {
            let mut snapshot = SettingsSnapshot::default();
            snapshot.applies.insert(
                key.to_owned(),
                if on_restart {
                    crate::requests::ApplySemantics::on_restart("fixture")
                } else {
                    crate::requests::ApplySemantics::live()
                },
            );
            snapshot
        }

        on_slint_thread(|| {
            let rig = settings_rig();
            let window = rig.handle.window();

            // The OnRestart key stamps.
            {
                let adapter_rc = rig.handle.test_adapter();
                let mut adapter = adapter_rc.borrow_mut();
                let (tx, rx) = tokio::sync::oneshot::channel();
                tx.send(Ok(snapshot_with("reminders.sink", true)))
                    .expect("the reply lane is alive");
                adapter.settings.pending = Some(PendingKind::General(Field::ReminderSink));
                adapter.settings.replies = vec![PendingReply::Snapshot(rx)];
                adapter.drain_setting_replies(window);
                assert!(
                    adapter.settings.restart_pending,
                    "an OnRestart key arms the marker"
                );
            }
            // A Live key never stamps.
            {
                let adapter_rc = rig.handle.test_adapter();
                let mut adapter = adapter_rc.borrow_mut();
                let (tx, rx) = tokio::sync::oneshot::channel();
                tx.send(Ok(snapshot_with("reminders.tick_secs", false)))
                    .expect("the reply lane is alive");
                adapter.settings.pending = Some(PendingKind::General(Field::TickSecs));
                adapter.settings.replies = vec![PendingReply::Snapshot(rx)];
                adapter.drain_setting_replies(window);
                assert!(
                    !adapter.settings.restart_pending,
                    "a Live key never arms the marker"
                );
            }
            // A non-Ok fold never stamps (and clears an armed one).
            {
                let adapter_rc = rig.handle.test_adapter();
                let mut adapter = adapter_rc.borrow_mut();
                adapter.settings.restart_pending = true;
                let (tx, rx) = tokio::sync::oneshot::channel();
                tx.send(Err(crate::requests::SettingsError::PersistRejected))
                    .expect("the reply lane is alive");
                adapter.settings.pending = Some(PendingKind::General(Field::ReminderSink));
                adapter.settings.replies = vec![PendingReply::Snapshot(rx)];
                adapter.drain_setting_replies(window);
                assert!(
                    !adapter.settings.restart_pending,
                    "a non-Ok fold never arms the marker"
                );
            }
            // The next send disarms.
            {
                let adapter_rc = rig.handle.test_adapter();
                let mut adapter = adapter_rc.borrow_mut();
                adapter.settings.restart_pending = true;
                let (tx, rx) = tokio::sync::oneshot::channel();
                adapter
                    .settings
                    .send(
                        &rig.requests_tx,
                        UiRequest::SetRemindersEnabled {
                            enabled: false,
                            reply: tx,
                        },
                        PendingKind::General(Field::RemindersEnabled),
                        PendingReply::Snapshot(rx),
                        "",
                    )
                    .then_some(())
                    .expect("the lane accepted the send");
                assert!(
                    !adapter.settings.restart_pending,
                    "the next send clears the marker"
                );
            }
            let _ = &rig.requests_rx; // the lane stays drainable by construction
        });
    }

    /// The posture fold's totality (the #701 UI chunk, D-c2): every
    /// variant maps its structural class — local-only and
    /// both-present-converged render the quiet class (no badge text,
    /// no pick), roaming-only the sync-active fleet badge,
    /// both-present-differing the warning badge with the fleet
    /// caption and the Adopt pick — and a MISSING map entry renders
    /// the quiet class (the defensive arm). The vec is total over the
    /// roam-set order; the kiosk gate folds all-quiet (D-c9). Typed
    /// facts only: tone variants and presence bools, never text.
    #[test]
    fn the_posture_fold_maps_every_variant_structurally() {
        use crate::requests::RoamingDivergence;
        use taskboard_domain::RoamingPosture;

        let mut vm = crate::adapter::settings_vm::SettingsVm::default();
        let divergence = |posture| RoamingDivergence {
            posture,
            fleet_value: "7".to_owned(),
            local_value: "7".to_owned(),
        };
        vm.snapshot.roaming.insert(
            "day_start_time".to_owned(),
            divergence(RoamingPosture::LocalOnly),
        );
        vm.snapshot.roaming.insert(
            "reminders_enabled".to_owned(),
            divergence(RoamingPosture::RoamingOnly),
        );
        vm.snapshot.roaming.insert(
            "due_soon_days".to_owned(),
            divergence(RoamingPosture::BothPresent { differs: false }),
        );
        vm.snapshot.roaming.insert(
            "upcoming_days".to_owned(),
            divergence(RoamingPosture::BothPresent { differs: true }),
        );
        // `review_window_short_days` stays MISSING: the defensive
        // quiet arm. Every other name too (the map is partial here).

        let rows = crate::adapter::settings::roaming_row_facts(&vm, false);
        assert_eq!(
            rows.len(),
            taskboard_domain::ROAMING_SETTING_NAMES.len(),
            "the fold is total over the roam set"
        );
        let index_of = |name: &str| {
            taskboard_domain::ROAMING_SETTING_NAMES
                .iter()
                .position(|n| *n == name)
                .expect("the name is in the pinned roam set")
        };
        let quiet = |row: &crate::RoamingRowFacts| row.badge_text.is_empty() && !row.adopt_visible;
        // Local-only: quiet.
        assert!(quiet(&rows[index_of("day_start_time")]));
        // Roaming-only: the sync-active fleet badge, no pick.
        let row = &rows[index_of("reminders_enabled")];
        assert_eq!(row.badge_tone, crate::Tone::SyncActive);
        assert!(!row.badge_text.is_empty(), "the fleet badge renders");
        assert!(!row.adopt_visible, "roaming-only carries no pick");
        // Both-present converged: quiet (the Q3 provisional reading).
        assert!(quiet(&rows[index_of("due_soon_days")]));
        // Both-present differing: the warning badge + the pick.
        let row = &rows[index_of("upcoming_days")];
        assert_eq!(row.badge_tone, crate::Tone::Warning);
        assert!(!row.badge_text.is_empty(), "the divergence badge renders");
        assert!(!row.fleet_text.is_empty(), "the fleet caption renders");
        assert!(row.adopt_visible, "the Adopt pick renders");
        // The missing entry: the defensive quiet arm.
        assert!(quiet(&rows[index_of("review_window_short_days")]));

        // The kiosk gate (D-c9): all-quiet, total, regardless of the
        // map's contents.
        let rows = crate::adapter::settings::roaming_row_facts(&vm, true);
        assert_eq!(rows.len(), taskboard_domain::ROAMING_SETTING_NAMES.len());
        assert!(rows.iter().all(quiet), "the kiosk folds every row quiet");
    }
}

#[cfg(test)]
mod shell_mirror_pull_oracle_tests {
    //! The `sync_view_context` mirror-pull removal oracle (issue
    //! #2251): the funnel is the production path that pushes every
    //! `self.shell` mirror, so the tests drive `interpret` /
    //! `finish_mutation` one layer above the writes and assert the
    //! pushed bit. The driven rows are the nine gap pulls — the four
    //! flow-shadowed members (the declared `FlowTag` head shadows the
    //! boolean in keyscope's ladder, so the raw bit is the only
    //! observable that bites) and the five keyscope-only members (the
    //! bit IS the arming source; arm → pull → drop → next pull is the
    //! family's phantom-mask contract). The ladder-read members have
    //! journey-tier removal oracles (the #2251 plan's measured
    //! `palette` bite) and the census's Side A2 nets all 23 write
    //! sites — no rows here for either.

    use crate::UiHandle;
    use crate::router::{Mode, UiEffect, WalkIntent};
    use crate::test_platform::on_slint_thread;
    use crate::view_state::DateField;
    use std::sync::Arc;
    use taskboard_domain::{AppState, StateCommand};
    use tokio::sync::mpsc;

    /// One mounted window over `state` (the lib tests' null-platform
    /// handover): the command lane's receiver goes with the caller so
    /// dispatched commands drain instead of warning.
    fn mounted(state: AppState) -> (UiHandle, mpsc::Receiver<StateCommand>) {
        let (_system_tx, system_rx) = tokio::sync::broadcast::channel(16);
        let (_signals_tx, signals_rx) = tokio::sync::broadcast::channel(16);
        let (commands_tx, commands_rx) = mpsc::channel(64);
        let (requests_tx, _requests_rx) = mpsc::channel(16);
        let (_health_tx, health) =
            tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
        let handle = crate::mount(
            Arc::new(arc_swap::ArcSwap::from_pointee(state)),
            signals_rx,
            system_rx,
            commands_tx,
            requests_tx,
            crate::UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        (handle, commands_rx)
    }

    #[test]
    fn sync_view_context_mirrors_each_flow_backed_surface_into_its_shell_bit() {
        on_slint_thread(|| {
            let state = crate::view_component_tests::fixture_state();
            let task = *state.tasks.keys().next().expect("the fixture seeds a task");
            let (handle, _commands_rx) = mounted(state);
            crate::view_component_tests::open_task_detail(&handle, task);
            let adapter = handle.test_adapter();

            // The capture dialog (#2157): SetMode(Normal) is the kept
            // close (the flow table's own Capture pair row).
            adapter
                .borrow_mut()
                .interpret(handle.window(), UiEffect::BeginCapture);
            assert!(
                adapter.borrow().shell.capture_dialog,
                "the armed Capture flow must pull its shell bit true"
            );
            adapter
                .borrow_mut()
                .interpret(handle.window(), UiEffect::SetMode(Mode::Normal));
            assert!(
                !adapter.borrow().shell.capture_dialog,
                "the closed Capture flow must pull its shell bit false"
            );

            // The time-entries overlay (r4 chunk 10, D-TS2): opens
            // over the viewed subject, the dismissal ladder's list
            // rung closes.
            adapter
                .borrow_mut()
                .interpret(handle.window(), UiEffect::TrackEntriesOpen);
            assert!(
                adapter.borrow().shell.track_entries,
                "the armed TrackEntries flow must pull its shell bit true"
            );
            adapter
                .borrow_mut()
                .interpret(handle.window(), UiEffect::TrackEntryDismiss);
            assert!(
                !adapter.borrow().shell.track_entries,
                "the closed TrackEntries flow must pull its shell bit false"
            );

            // The review walk (DR-7 chunk 3, #638): opens at the
            // Entry stage, whose Escape rung is the silent exit.
            adapter
                .borrow_mut()
                .interpret(handle.window(), UiEffect::OpenReviewWalk);
            assert!(
                adapter.borrow().shell.review_walk,
                "the armed ReviewWalk flow must pull its shell bit true"
            );
            adapter
                .borrow_mut()
                .interpret(handle.window(), UiEffect::ReviewWalk(WalkIntent::Back));
            assert!(
                !adapter.borrow().shell.review_walk,
                "the exited ReviewWalk flow must pull its shell bit false"
            );

            // The due editor (#2158): arms over the viewed task's
            // context with the picker default-open (round-3 D10), so
            // the mask must survive the picker's own dismissal (the
            // production toggle seam — the calendar button) and only
            // the editor's Escape closes: with the picker taken,
            // SetMode(Normal) is the no-picker clean close (the flow
            // table's own Due pair row).
            adapter.borrow_mut().interpret(
                handle.window(),
                UiEffect::BeginDateEdit {
                    field: DateField::Due,
                },
            );
            assert!(
                adapter.borrow().shell.date_editor,
                "the armed EditDate flow must pull its shell bit true"
            );
            handle.window().invoke_task_date_picker_toggled();
            assert!(
                adapter.borrow().shell.date_editor,
                "the picker's dismissal alone must keep the editor's \
                 shell bit true (the flow arms the mask, not the picker)"
            );
            adapter
                .borrow_mut()
                .interpret(handle.window(), UiEffect::SetMode(Mode::Normal));
            assert!(
                !adapter.borrow().shell.date_editor,
                "the closed EditDate flow must pull its shell bit false"
            );
        });
    }

    #[test]
    fn the_self_healing_popover_pulls_mirror_their_flags_through_the_mutation_pass() {
        on_slint_thread(|| {
            let (handle, _commands_rx) = mounted(AppState::default());
            let adapter = handle.test_adapter();
            let window = handle.window();

            // The self-healing contract (each pull's own comment in
            // sync.rs): no explicit drop — the next mutation pass
            // after a close reads the dropped source. Every row: arm
            // the source, one pass, the bit is true; drop it, one
            // pass, false.

            window.set_timer_setter_open(true);
            adapter.borrow_mut().finish_mutation(window);
            assert!(
                adapter.borrow().shell.timer_setter,
                "the open timer setter must pull its shell bit true"
            );
            window.set_timer_setter_open(false);
            adapter.borrow_mut().finish_mutation(window);
            assert!(
                !adapter.borrow().shell.timer_setter,
                "the closed timer setter must pull its shell bit false"
            );

            window.set_habits_pause_open(true);
            adapter.borrow_mut().finish_mutation(window);
            assert!(
                adapter.borrow().shell.habit_pause,
                "the open pause editor must pull its shell bit true"
            );
            window.set_habits_pause_open(false);
            adapter.borrow_mut().finish_mutation(window);
            assert!(
                !adapter.borrow().shell.habit_pause,
                "the closed pause editor must pull its shell bit false"
            );

            window.set_habits_create_open(true);
            adapter.borrow_mut().finish_mutation(window);
            assert!(
                adapter.borrow().shell.habit_create,
                "the open create form must pull its shell bit true"
            );
            window.set_habits_create_open(false);
            adapter.borrow_mut().finish_mutation(window);
            assert!(
                !adapter.borrow().shell.habit_create,
                "the closed create form must pull its shell bit false"
            );

            // The series pause editor (#2154): the source is the
            // adapter's OWN field (no window getter exists — the
            // fielded-popover type rule); the private field is
            // visible to this descendant module.
            adapter.borrow_mut().recur_pause_open = true;
            adapter.borrow_mut().finish_mutation(window);
            assert!(
                adapter.borrow().shell.series_pause,
                "the armed recur pause must pull its shell bit true"
            );
            adapter.borrow_mut().recur_pause_open = false;
            adapter.borrow_mut().finish_mutation(window);
            assert!(
                !adapter.borrow().shell.series_pause,
                "the disarmed recur pause must pull its shell bit false"
            );

            // The export dialog (the J2 export plan W-1): the
            // production effect pair arms and drops the adapter-owned
            // VM.
            adapter
                .borrow_mut()
                .interpret(window, UiEffect::ExportDialogOpen);
            assert!(
                adapter.borrow().shell.export_dialog,
                "the seeded export VM must pull its shell bit true"
            );
            adapter
                .borrow_mut()
                .interpret(window, UiEffect::ExportDialogClose);
            assert!(
                !adapter.borrow().shell.export_dialog,
                "the closed export VM must pull its shell bit false"
            );
        });
    }
}
