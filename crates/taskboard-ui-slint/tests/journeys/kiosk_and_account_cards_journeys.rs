// SPDX-License-Identifier: AGPL-3.0-only

//! Archived-board roster, kiosk gating (habit/focus/recur/alarm), settings auto-list/backoff/bindings, account cards, and refresh/publish/files card journeys.

use crate::journeys_support::{
    connector_row, identity_row, item_at, items, keyboard, model, no_rows, options, refresh_with,
    remote_row, settle_auto_lists, state_board, state_files_board, state_habit,
};
use crate::support;
use slint::Model as _;
use support::driver::{JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::requests::ConnectionsSnapshot;
use taskboard_ui_slint::{UiSettings, View};

// -- r2 D32/D33/D34, r4 D39: the board-scoped connection surface -----

/// The board bar's pushed model (the roster journeys' facts).
fn bar_model(harness: &Harness) -> taskboard_ui_slint::BoardBarModel {
    harness.handle.window().get_board_bar_model()
}

/// The bar model's rows as a flat vec (the model-facts convention).
fn model_rows(
    model: &slint::ModelRc<taskboard_ui_slint::BoardSegmentModel>,
) -> Vec<taskboard_ui_slint::BoardSegmentModel> {
    (0..model.row_count())
        .filter_map(|i| model.row_data(i))
        .collect()
}

/// UX R-1 D-1 fixture: two live boards plus one archived (the
/// archived board keeps its title "archived one").
fn roster_state() -> (uuid::Uuid, AppState) {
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
    state_board(
        &mut state,
        uuid::uuid!("00000000-0000-0000-0000-000000000003"),
        "archived one",
        None,
    );
    let id =
        taskboard_domain::BoardId::from_uuid(uuid::uuid!("00000000-0000-0000-0000-000000000003"));
    state.boards.get_mut(&id).expect("board").archived = true;
    (uuid::uuid!("00000000-0000-0000-0000-000000000003"), state)
}

/// US-11/S1 (D-6 T3): the roster is a non-empty-archive affordance —
/// with everything live the bar model carries no archived rows, so
/// the indicator never mounts (structural model length, not text).
#[test]
fn us11_s1_roster_absent_while_no_board_is_archived() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        assert_eq!(bar_model(&*harness).archived_rows.row_count(), 0);
    });
}

/// US-11/S2 (D-6 T2): activating a roster row dispatches the exact
/// `StateCommand::SetBoardArchived { archived: false }` — nothing
/// else drains — and the restored board becomes the selected board
/// once the engine's apply lands (the one-shot select consumed at
/// reconcile).
#[test]
fn us11_s2_roster_row_unarchives_and_selects() {
    let (archived_id, state) = roster_state();
    support::harness::run_journey(state.clone(), move |harness| {
        assert_eq!(bar_model(&*harness).archived_rows.row_count(), 1);
        harness
            .handle
            .window()
            .invoke_board_bar_archived_activated(0);
        let drained = harness.engine.drain();
        assert_eq!(drained.len(), 1);
        assert!(matches!(
            &drained[0],
            taskboard_domain::StateCommand::SetBoardArchived {
                archived: false,
                ..
            }
        ));
        let StateCommand::SetBoardArchived { board, .. } = &drained[0] else {
            unreachable!("asserted above")
        };
        assert_eq!(*board, taskboard_domain::BoardId::from_uuid(archived_id));
        // The engine applies; the next refresh consumes the
        // one-shot select — the restored board is the selection.
        harness.engine.settle(&harness.handle);
        let segments = model_rows(&bar_model(&*harness).segments);
        assert_eq!(segments.len(), 3);
        let selected =
            usize::try_from(bar_model(&*harness).selected).expect("a non-negative selection");
        assert_eq!(segments[selected].title, "archived one");
    });
}

/// US-11/S3 (D-6 T2's continuation): the board rejoins the bar's
/// segment set and the roster unmounts again — the archived set is
/// empty, so the indicator's mount law removes it (no dead
/// affordance).
#[test]
fn us11_s3_the_restored_board_rejoins_the_bar_and_the_roster_unmounts() {
    let (_fixture, _state) = fixture::journey_state();
    support::harness::run_journey(roster_state().1, move |harness| {
        harness
            .handle
            .window()
            .invoke_board_bar_archived_activated(0);
        harness.engine.drain();
        harness.engine.settle(&harness.handle);
        let model = bar_model(&*harness);
        let titles: Vec<String> = model_rows(&model.segments)
            .into_iter()
            .map(|s| s.title.to_string())
            .collect();
        assert!(titles.contains(&"archived one".to_owned()));
        assert_eq!(model.archived_rows.row_count(), 0);
    });
}

/// UX R-1 D-2 (D-6 T4, #790): the habit section's kiosk gate is the
/// DISABLED affordance, never absence — the rows render on kiosk AND
/// the editing flag reads disabled; the desktop profile reads enabled.
#[test]
fn the_kiosk_habit_actions_render_disabled_not_absent() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let kiosk = Harness::mount_with_settings(
                SlintDriver::default(),
                state.clone(),
                taskboard_ui_slint::UiSettings {
                    kiosk: true,
                    ..taskboard_ui_slint::UiSettings::default()
                },
            );
            assert_eq!(
                kiosk.handle.window().get_habits_model().row_count(),
                1,
                "the rows render on kiosk"
            );
            assert!(
                !kiosk.handle.window().get_habits_editing_enabled(),
                "the actions render disabled"
            );
            let desktop = Harness::mount(SlintDriver::default(), state);
            assert_eq!(desktop.handle.window().get_habits_model().row_count(), 1);
            assert!(
                desktop.handle.window().get_habits_editing_enabled(),
                "the desktop actions stay enabled"
            );
        },
    );
}

/// UX R-2 D-3 (D-7 T8, #786): the habit row's −1 recovery follows
/// chunk 1's editing-enabled grammar — on kiosk it renders disabled,
/// not absent (present in the tree; the typed `editing-enabled` fact
/// is the gate), with desktop parity.
#[test]
fn the_kiosk_habit_undo_affordance_renders_disabled() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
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
            // The habit rows mount with the Today view; jump there.
            kiosk.press(ActionId::ViewToday);
            assert!(
                kiosk
                    .driver
                    .find_by_label("Take one habit log back")
                    .is_some(),
                "the −1 affordance renders on kiosk (visible-gated, not absent)"
            );
            assert!(
                !kiosk.handle.window().get_habits_editing_enabled(),
                "the −1 affordance is gated disabled (the typed grammar)"
            );
            let mut desktop = Harness::mount(SlintDriver::default(), state);
            desktop.press(ActionId::ViewToday);
            assert!(
                desktop
                    .driver
                    .find_by_label("Take one habit log back")
                    .is_some(),
                "the −1 affordance renders on desktop"
            );
            assert!(desktop.handle.window().get_habits_editing_enabled());
        },
    );
}

/// T-41 (#824): the +1's acknowledgement rides the status-notice
/// lane — the command routes AND the typed surplus fact (the logged
/// count delta) arms the notice (both facts, one dispatch).
#[test]
fn a_habit_log_routes_and_sets_the_status_notice() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.handle.window().invoke_habits_log_clicked(0);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::LogHabit { .. }] => {}
            other => panic!("the log reached the boundary, got {other:?}"),
        }
        assert!(
            harness.handle.window().get_notice_visible(),
            "the +1 acknowledgement arms the status notice"
        );
    });
}

/// UX R-1 D-2 (D-6 T5, #790): the focus toggle's menu row greys on
/// kiosk (the `entry_states` layer) and its activation still yields
/// ZERO effects (the dispatch no-op arm stands — layer 3).
#[test]
fn the_kiosk_focus_toggle_row_greys_and_still_no_ops() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(
        state,
        taskboard_ui_slint::UiSettings {
            kiosk: true,
            ..taskboard_ui_slint::UiSettings::default()
        },
        move |harness| {
            harness.handle.window().invoke_toolbar_menu_clicked();
            let entries = keyboard(&*harness).get_menu_entries();
            let focus = (0..entries.row_count())
                .map(|i| entries.row_data(i).expect("row"))
                .find(|row| row.action == "focus.toggle")
                .expect("the focus row renders on kiosk");
            assert!(
                !focus.enabled,
                "the row greys (the visual layer of the three-layer gate)"
            );
            let index = (0..entries.row_count())
                .position(|i| entries.row_data(i).expect("row").action == "focus.toggle")
                .expect("the row's index");
            harness
                .handle
                .window()
                .invoke_menu_entry_invoked(i32::try_from(index).expect("small index"));
            harness.assert_commands(&[]);
        },
    );
}

/// UX R-1 D-2 (D-6 T6, #790): the recur row renders on kiosk — the
/// display halves stay — with its actions' enablement flag false.
#[test]
fn the_kiosk_recur_row_renders_with_disabled_actions() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(
        state,
        taskboard_ui_slint::UiSettings {
            kiosk: true,
            ..taskboard_ui_slint::UiSettings::default()
        },
        move |harness| {
            // The kiosk pin lands on Board (no rotation) — the card
            // grid renders; the card's activation opens the task
            // detail (the desktop double-click journey's path; the
            // activation carries no kiosk refusal).
            let card = harness
                .driver
                .find_by_label("task-0")
                .expect("the first card is addressable");
            let (cx, cy) = support::driver::centre(&card);
            harness.driver.click_at(cx, cy);
            harness.handle.refresh();
            harness.driver.click_at(cx, cy);
            assert_eq!(
                harness.handle.window().get_current_view(),
                View::TaskDetail,
                "the task detail mounts on kiosk"
            );
            let model = harness.handle.window().get_task_model();
            assert!(
                model.series_edit_visible,
                "the recur row renders (the display half stays)"
            );
            assert!(
                !model.series_edit_enabled,
                "the recur actions render disabled"
            );
        },
    );
}

/// UX R-1 D-2 (D-6 T7, #790): the R3.5.3 fence stands — the alarm
/// lanes never mount on kiosk and the timers model stays empty — but
/// the absence is no longer silent: the Today timers host carries the
/// hint flag; the desktop profile reads it false.
#[test]
fn the_kiosk_alarm_fence_stands_with_the_absence_hint() {
    let (_fixture, state) = fixture::journey_state();
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let kiosk = Harness::mount_with_settings(
                SlintDriver::default(),
                state.clone(),
                taskboard_ui_slint::UiSettings {
                    kiosk: true,
                    ..taskboard_ui_slint::UiSettings::default()
                },
            );
            assert!(
                kiosk.handle.window().get_timers_absence_hint(),
                "the fenced surface's absence is signalled"
            );
            assert_eq!(
                kiosk.handle.window().get_timers_model().row_count(),
                0,
                "the fence holds: no reminder rows mount"
            );
            let desktop = Harness::mount(SlintDriver::default(), state);
            assert!(
                !desktop.handle.window().get_timers_absence_hint(),
                "the desktop renders no absence hint"
            );
        },
    );
}

/// Round-6 D-6.7 (plan §3 T6+T7) — the mount auto-list: the first
/// settings mount fires exactly one listing per unlisted connector; a
/// rapid remount re-fires nothing while a listing is in flight; a
/// landed listing is never re-listed; a failed listing frees the slot
/// (only that connector re-fires, and the failure lands no outcome);
/// a manual refresh holding the pending machine suppresses the
/// auto-fire for its connector.
#[test]
fn mounting_the_settings_view_auto_lists_each_unlisted_connector_once() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::requests::UiRequest;
    let settings = UiSettings {
        connectors: vec![connector_row("work"), connector_row("home")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        let window = harness.handle.window();
        let requests = harness.drain_requests();
        assert_eq!(requests.len(), 2, "one listing per unlisted connector");

        // Rapid remount: the in-flight slots guard the re-fire.
        window.invoke_settings_view_mounted();
        assert!(
            harness.drain_requests().is_empty(),
            "an in-flight listing is never re-fired"
        );

        // work's listing lands; home's fails (the slot frees, the
        // row stays unlisted, the outcome banner is untouched —
        // background listings are silent).
        for request in requests {
            let UiRequest::ListRemoteBoards { connector, reply } = request else {
                panic!("the mount routes only listings");
            };
            let outcome = if connector == "work" {
                Ok(vec![remote_row(1, "r")])
            } else {
                Err(taskboard_ui_slint::requests::SettingsError::VerifyUnreachable)
            };
            reply.send(outcome).expect("the reply lane is alive");
        }
        harness.handle.drain_auto_listings();
        assert_eq!(
            model(&*harness).get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::None,
            "a failed auto-list is silent"
        );
        item_at(&*harness, K::Remote, "r");

        // The next mount: the failed connector is inside the
        // backoff window (the files-sync-status plan US-3 AC-1) —
        // the backed-off connector's remount re-fires nothing.
        window.invoke_settings_view_mounted();
        assert!(
            harness.drain_requests().is_empty(),
            "the backed-off connector's remount re-fires nothing"
        );

        // The manual refresh overrides the backoff (US-3 AC-2):
        // explicit intent routes the listing.
        window.invoke_settings_refresh_clicked(item_at(&*harness, K::Deck, "home"));
        assert_eq!(harness.drain_requests().len(), 1, "the refresh routed");
        // (the refresh's reply is left in flight here on purpose;
        // the in-flight guard legs below ride it)

        // While that refresh is in flight, the mount suppresses
        // work's auto too (the manual-lane guard), and home's
        // pending machine still guards.
        window.invoke_settings_view_mounted();
        assert!(
            harness.drain_requests().is_empty(),
            "the manual-refresh connector and the in-flight slot both guard"
        );
    });
}

/// US-3 AC-1 (the files-sync-status plan, D-4) — the backoff
/// suppresses the mount auto-list: after a failed auto listing, a
/// remount inside the window routes no new request and the connector
/// card renders the failed truth with the retry posture (unlisted —
/// the refresh affordance stays).
#[test]
fn us3_ac1_backoff_suppresses_the_auto_list() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::requests::UiRequest;
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        let window = harness.handle.window();
        let requests = harness.drain_requests();
        assert_eq!(requests.len(), 1);
        let UiRequest::ListRemoteBoards { reply, .. } = requests.into_iter().next().unwrap() else {
            panic!("the mount routes a listing");
        };
        reply
            .send(Err(
                taskboard_ui_slint::requests::SettingsError::VerifyUnreachable,
            ))
            .expect("the reply lane is alive");
        harness.handle.drain_auto_listings();

        // The remount inside the window: no new request fires.
        window.invoke_settings_view_mounted();
        assert!(
            harness.drain_requests().is_empty(),
            "the backoff suppresses the mount auto-list"
        );
        // The card renders the failed truth with the retry
        // posture: the Deck row is unlisted (the refresh
        // affordance's own seam guards the retry path).
        let deck = item_at(&*harness, K::Deck, "work");
        assert!(
            !model(&*harness)
                .get_connection_items()
                .row_data(deck.try_into().expect("fits"))
                .expect("row")
                .listed,
            "the failed truth renders with the retry posture"
        );
    });
}

/// US-3 AC-2 — the manual refresh overrides the backoff, and the
/// failure re-arms it (typed over the request lane).
#[test]
fn us3_ac2_refresh_overrides_the_backoff() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::requests::UiRequest;
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        let window = harness.handle.window();
        for request in harness.drain_requests() {
            let UiRequest::ListRemoteBoards { reply, .. } = request else {
                panic!("the mount routes a listing");
            };
            reply
                .send(Err(
                    taskboard_ui_slint::requests::SettingsError::VerifyUnreachable,
                ))
                .expect("the reply lane is alive");
        }
        harness.handle.drain_auto_listings();
        window.invoke_settings_view_mounted();
        assert!(harness.drain_requests().is_empty(), "backed off");

        // Explicit intent: the refresh routes over the backoff.
        window.invoke_settings_refresh_clicked(item_at(&*harness, K::Deck, "work"));
        let requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "the refresh routed");
        let UiRequest::ListRemoteBoards { reply, .. } = requests.into_iter().next().unwrap() else {
            panic!("the refresh routes a listing");
        };
        reply
            .send(Err(
                taskboard_ui_slint::requests::SettingsError::VerifyUnreachable,
            ))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        harness.handle.drain_auto_listings();

        // The failure re-armed the backoff: the remount re-fires
        // nothing.
        window.invoke_settings_view_mounted();
        assert!(harness.drain_requests().is_empty(), "re-armed");
    });
}

/// US-6 AC-1 (the files-sync-status plan, D-7) — the Restore
/// affordance mounts on an unbound live roster row and routes the
/// exact `UndoBoardMove` (the ceremony's undo leg is the typed gate
/// app-side); a bound row mounts nothing (the withholding fold's
/// journey leg).
#[test]
fn us6_ac1_restore_mounts_and_dispatches_the_undo_request() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let loose = uuid::Uuid::new_v4();
    state_board(&mut state, loose, "loose", None);
    let deck = uuid::Uuid::new_v4();
    state_board(&mut state, deck, "deck rider", Some("work"));
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let loose_row = items(&*harness)
            .iter()
            .position(|item| item.kind == K::FilesBoard && item.title == "loose")
            .expect("the unbound row renders");
        let deck_row = items(&*harness)
            .iter()
            .position(|item| item.kind == K::FilesBoard && item.title == "deck rider")
            .expect("the bound row renders");
        assert!(
            items(&*harness)[loose_row].restore_offerable,
            "the window's candidate set mounts Restore"
        );
        assert!(
            !items(&*harness)[deck_row].restore_offerable,
            "bound rows withhold"
        );
        window.invoke_settings_files_board_restore_clicked(i32::try_from(loose_row).expect("fits"));
        let requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "the Restore routed");
        assert!(matches!(
            &requests[0],
            taskboard_ui_slint::requests::UiRequest::UndoBoardMove { board, .. }
                if board.as_uuid() == loose
        ));
    });
}

/// US-5 AC-1 (the files-sync-status plan, D-6) — the page's other
/// controls stay enabled while a publish is pending: the wholesale
/// disable flag is absent on the publish path (typed over the model's
/// busy gate), and a Files-board row action stays clickable-enabled.
#[test]
fn us5_ac1_the_page_stays_usable_during_a_publish() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", None);
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        general: taskboard_ui_slint::requests::SettingsSnapshot {
            files_sync_enabled: true,
            files_sync_poll_secs: None,
            files_sync_anchor: Some("work".into()),
            ..taskboard_ui_slint::requests::SettingsSnapshot::default()
        },
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let deck_index = item_at(&*harness, K::Deck, "work");
        window.invoke_settings_publish_picked(deck_index, 0);
        assert!(harness.drain_requests().len() == 1, "the publish routed");
        // The wholesale-disable flag is absent: the model's busy
        // gate is false while the ceremony rides.
        assert!(!model(&*harness).get_busy());
        // The Files roster rows' actions stay enabled (the page's
        // other controls usable).
        assert!(
            items(&*harness)
                .iter()
                .filter(|item| item.kind == K::FilesBoard)
                .all(|item| item.action_enabled),
            "the roster's actions stay enabled during a publish"
        );
    });
}

/// Round-6 D-6.7 (plan §3 T8) — an auto-list reply never touches a
/// concurrently in-flight user op: the pending machine, the busy
/// marker, and the outcome banner survive the background reply's
/// settle (the dedicated-lane motivation).
#[test]
fn a_settled_auto_list_never_touches_a_pending_op() {
    use taskboard_ui_slint::requests::UiRequest;
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        let window = harness.handle.window();

        // The auto-list goes out and is held in flight.
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1);
        let UiRequest::ListRemoteBoards { reply, .. } = requests.remove(0) else {
            panic!("the mount routes a listing");
        };

        // A user op takes the pending machine while it is out.
        window.invoke_settings_field_edited(1, "https://c.example".into());
        window.invoke_settings_field_edited(2, "alice".into());
        window.invoke_settings_field_edited(3, "pw".into());
        window.invoke_settings_save_clicked(
            "https://c.example".into(),
            "alice".into(),
            "pw".into(),
        );
        assert!(model(&*harness).get_busy(), "the save is pending");
        assert_eq!(
            model(&*harness).get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Busy
        );

        // The background listing settles — success or failure, the
        // user op's state is untouched.
        reply
            .send(Err(
                taskboard_ui_slint::requests::SettingsError::VerifyUnreachable,
            ))
            .expect("the reply lane is alive");
        harness.handle.drain_auto_listings();
        assert!(model(&*harness).get_busy(), "the save is still pending");
        assert_eq!(
            model(&*harness).get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Busy,
            "the banner still belongs to the save"
        );
        assert!(
            items(&*harness)
                .iter()
                .all(|item| item.kind != taskboard_ui_slint::ConnectionItemKind::Remote),
            "the failed listing landed no rows"
        );

        // The save's reply (dropped: closed lane) settles through
        // the user-op drain as before.
        drop(harness.drain_requests());
        harness.handle.drain_setting_replies();
        assert!(!model(&*harness).get_busy(), "the save cleared");
    });
}

/// Round-6 D-6.7 (plan §3 T9) — bindings render without a listing:
/// the synthesized Remote row is bound, titled by the local board,
/// and fully actionable (a detach on it routes the typed pair); when
/// the listing then lands, the binding enriches into the listing's
/// row and is NOT duplicated, while an unlisted second binding keeps
/// its synthesized row.
#[test]
fn bindings_render_without_a_listing_and_the_listing_enriches_without_duplicates() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::requests::UiRequest;
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    let away = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", Some("work"));
    state_board(&mut state, away, "away", Some("work"));
    // Distinct remote ids: home's binding is deck 1, away's deck 2.
    state
        .boards
        .get_mut(&taskboard_domain::BoardId::from_uuid(away))
        .and_then(|b| b.remote.as_mut())
        .expect("bound")
        .board = taskboard_domain::RemoteBoardId::deck(2);
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        let window = harness.handle.window();

        // The mount's listing is held in flight: no listing has
        // landed, yet both bindings render.
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1);
        let UiRequest::ListRemoteBoards { reply, .. } = requests.remove(0) else {
            panic!("the mount routes a listing");
        };
        let away_row = item_at(&*harness, K::Remote, "away");
        assert!(
            items(&*harness)[usize::try_from(away_row).expect("fits")].bound,
            "the synthesized row is bound"
        );
        // UX R-2 D-4 (#787): the disconnect click arms; the
        // confirm sends the typed pair once.
        window.invoke_settings_disconnect_clicked(away_row);
        assert!(
            harness.drain_requests().is_empty(),
            "the arm dispatches nothing"
        );
        window.invoke_settings_remove_confirmed(away_row);
        let mut requests = harness.drain_requests();
        assert!(
            matches!(
                &requests[0],
                UiRequest::DetachConnector { board, connector, .. }
                    if board.as_uuid() == away && connector == "work"
            ),
            "the synthesized row is actionable"
        );
        let UiRequest::DetachConnector { reply: detach, .. } = requests.remove(0) else {
            panic!("unreachable");
        };
        // Answer nothing yet — the detach stays in flight only in
        // the user-op lane; complete it via the reply drop path.
        let _ = detach.send(Ok(ConnectionsSnapshot {
            boards: Vec::new(),
            connectors: vec![connector_row("work")],
        }));
        harness.handle.drain_setting_replies();

        // The listing lands containing deck 1 (home's binding) but
        // not deck 2 (away's): the enriched row renders once, the
        // unlisted binding keeps its synthesized row.
        reply
            .send(Ok(vec![remote_row(1, "r-home"), remote_row(9, "r-new")]))
            .expect("the reply lane is alive");
        harness.handle.drain_auto_listings();
        let remote_titles: Vec<String> = items(&*harness)
            .into_iter()
            .filter(|item| item.kind == K::Remote)
            .map(|item| item.title.to_string())
            .collect();
        assert_eq!(
            remote_titles,
            vec!["r-home".to_owned(), "r-new".to_owned(), "away".to_owned()],
            "the listing enriches; the unlisted binding synthesizes; no duplicates"
        );
        let bound = &items(&*harness)
            [usize::try_from(item_at(&*harness, K::Remote, "r-home")).expect("fits")];
        assert!(bound.bound);
        assert_eq!(bound.detail, "home", "the listing enriches the detail");
        assert!(
            !items(&*harness)
                [usize::try_from(item_at(&*harness, K::Remote, "r-new")).expect("fits")]
            .bound
        );
        let synthesized = &items(&*harness)
            [usize::try_from(item_at(&*harness, K::Remote, "away")).expect("fits")];
        assert!(synthesized.bound);
        assert!(synthesized.detail.is_empty(), "no remote title pre-listing");
    });
}

/// J1 (rewired round-5 chunk 8) — the account cards group the
/// connectors by exact identity in config order: header, the Files
/// toggle on the default connector's card only, one Deck row per
/// connector (labelled when the card carries several); the pickers'
/// options are the unbound live boards; mounting dispatches nothing.
#[test]
fn the_account_cards_group_connectors_and_the_options_project_the_state() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    let away = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", None);
    state_board(&mut state, away, "away", Some("work"));
    let settings = UiSettings {
        connectors: vec![
            identity_row("work", "https://x.example", "alice"),
            identity_row("bob", "https://y.example", "bob"),
            identity_row("work-2", "https://x.example", "alice"),
        ],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        let shape: Vec<(K, String, bool)> = items(&*harness)
            .into_iter()
            .map(|item| (item.kind, item.title.to_string(), item.show_title))
            .collect();
        let kinds: Vec<K> = shape.iter().map(|(kind, ..)| *kind).collect();
        assert_eq!(
            kinds,
            vec![
                K::Account,
                K::Files,
                K::FilesBoard,
                K::FilesBoard,
                K::Deck,
                K::Remote,
                K::Deck,
                K::Account,
                K::Files,
                K::FilesBoard,
                K::FilesBoard,
                K::Deck
            ],
            "header, a Files row on EVERY Nextcloud card (round-6 D-6.6) with the
                 card's roster after it (round-7 D-7.3: every live board once per
                 card, LocalOnly sorted first), a Deck row per connector — plus the
                 binding-without-listing Remote row (round-6 D-6.7)"
        );
        // The deck-bound board rides the card's own connector
        // ("work") — the ThisConnection group sorts first (the
        // files-sync-status plan US-10 AC-3's home truth);
        // "home" is the roster's LocalOnly row.
        assert_eq!(
            shape[2].1, "away",
            "the own-card deck binding reads ThisConnection first"
        );
        assert_eq!(shape[3].1, "home", "the roster's LocalOnly row follows");
        assert_eq!(shape[4].1, "work");
        assert_eq!(shape[6].1, "work-2");
        assert!(
            shape[4].2 && shape[6].2,
            "a shared card labels its Deck rows"
        );
        assert!(!shape[11].2, "a single-connector card does not");
        assert!(
            !items(&*harness)[8].files_on,
            "the second card's Files row renders Off (not the anchor)"
        );
        let labels: Vec<String> = options(&*harness)
            .into_iter()
            .map(|row| row.label.to_string())
            .collect();
        assert_eq!(labels, vec!["home".to_owned()], "only unbound boards");
        // The mount auto-list (round-6 D-6.7): every unlisted
        // connector gets exactly one listing request at mount.
        let requests = harness.drain_requests();
        assert_eq!(requests.len(), 3, "one listing per connector");
        assert!(requests.iter().all(|request| matches!(
            request,
            taskboard_ui_slint::requests::UiRequest::ListRemoteBoards { .. }
        )));
        for request in requests {
            if let taskboard_ui_slint::requests::UiRequest::ListRemoteBoards { reply, .. } = request
            {
                reply.send(no_rows()).expect("the reply lane is alive");
            }
        }
        harness.handle.drain_auto_listings();
        assert!(
            items(&*harness)
                .iter()
                .all(|item| item.kind != K::Deck || item.listed),
            "the landed listings mark every Deck row"
        );
    });
}

/// J2 (rewired round-5 chunk 8) — Refresh lists the connector's remote
/// boards; the rows render their binding from the STATE (through this
/// connector only); picking an unbound local board routes exactly one
/// explicit `AttachConnector` carrying the remote id; the Ok reply
/// clears the gate; a `BindRefused` reply lands `Rejected` with
/// non-empty status text (structure, never strings).
#[test]
fn a_refresh_lists_remotes_and_a_pick_binds_explicitly() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    let away = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", None);
    // `state_board` binds remote id 1.
    state_board(&mut state, away, "away", Some("work"));
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state.clone(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        refresh_with(
            &*harness,
            "work",
            vec![remote_row(1, "r-away"), remote_row(2, "r-new")],
        );
        assert!(
            !model(&*harness).get_busy(),
            "the listing reply cleared the gate"
        );

        let bound = &items(&*harness)
            [usize::try_from(item_at(&*harness, K::Remote, "r-away")).expect("fits")];
        assert!(bound.bound, "remote 1 renders bound from the state");
        assert_eq!(bound.detail, "away");
        let unbound_index = item_at(&*harness, K::Remote, "r-new");
        assert!(!items(&*harness)[usize::try_from(unbound_index).expect("fits")].bound);

        window.invoke_settings_remote_bind_picked(unbound_index, 0);
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "exactly one attach routed");
        assert!(matches!(
            &requests[0],
            taskboard_ui_slint::requests::UiRequest::AttachConnector {
                board, connector, remote, ..
            } if board.as_uuid() == home && connector == "work" && *remote == taskboard_domain::RemoteBoardId::deck(2)
        ));
        assert!(model(&*harness).get_busy(), "the gate is busy mid-flight");
        assert!(
            items(&*harness)[usize::try_from(unbound_index).expect("fits")].busy,
            "the ceremony rides the picked remote row"
        );

        let taskboard_ui_slint::requests::UiRequest::AttachConnector { reply, .. } =
            requests.remove(0)
        else {
            panic!("the attach routed");
        };
        reply
            .send(Ok(ConnectionsSnapshot {
                boards: Vec::new(),
                connectors: vec![connector_row("work")],
            }))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert!(
            !model(&*harness).get_busy(),
            "the gate cleared with the reply"
        );
        assert_eq!(
            model(&*harness).get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Ok,
        );

        window.invoke_settings_remote_bind_picked(unbound_index, 0);
        let mut requests = harness.drain_requests();
        let taskboard_ui_slint::requests::UiRequest::AttachConnector { reply, .. } =
            requests.remove(0)
        else {
            panic!("the second attach routed");
        };
        let _ = reply.send(Err(
            taskboard_ui_slint::requests::SettingsError::BindRefused,
        ));
        harness.handle.drain_setting_replies();
        assert_eq!(
            model(&*harness).get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Rejected,
            "the bind refusal is Rejected"
        );
        assert!(
            !model(&*harness).get_status_text().is_empty(),
            "the refusal sentence is visible"
        );

        // A stale item or option index is absorbed silently.
        window.invoke_settings_remote_bind_picked(unbound_index, 9);
        window.invoke_settings_remote_bind_picked(99, 0);
        assert!(
            harness.drain_requests().is_empty(),
            "stale picks route nothing"
        );
    });
}

/// JP (round-6 D-6.9, #699) — the Deck card's publish picker: picking
/// an unbound local board routes exactly one explicit `PublishBoard`
/// carrying the (connector, board) pair and spins the Deck row's busy
/// marker; the Ok reply clears the gate; stale picks route nothing
/// (dispatch-level routing only — the unbound-only filter is the
/// model's existing behaviour, exercised by the listing journeys).
#[test]
fn a_deck_publish_pick_routes_publish_board() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", None);
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let deck_index = item_at(&*harness, K::Deck, "work");
        window.invoke_settings_publish_picked(deck_index, 0);
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "exactly one publish routed");
        assert!(matches!(
            &requests[0],
            taskboard_ui_slint::requests::UiRequest::PublishBoard {
                board, connector, ..
            } if board.as_uuid() == home && connector == "work"
        ));
        // The page-usable guard (US-5 AC-1): the publish family
        // does not take the wholesale disable — the addressed
        // card's phase badge carries the ceremony instead.
        assert!(
            !model(&*harness).get_busy(),
            "the page stays usable mid-publish"
        );
        let deck_row = &items(&*harness)[usize::try_from(deck_index).expect("fits")];
        assert!(deck_row.busy, "the ceremony rides the Deck row");
        assert_eq!(
            deck_row.pending_phase,
            taskboard_ui_slint::SettingsPublishPhase::Publishing,
            "the card renders the ceremony phase"
        );

        let taskboard_ui_slint::requests::UiRequest::PublishBoard { reply, .. } =
            requests.remove(0)
        else {
            panic!("the publish routed");
        };
        reply
            .send(Ok(ConnectionsSnapshot {
                boards: Vec::new(),
                connectors: vec![connector_row("work")],
            }))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert!(
            !model(&*harness).get_busy(),
            "the gate cleared with the reply"
        );
        assert_eq!(
            items(&*harness)[usize::try_from(deck_index).expect("fits")].pending_phase,
            taskboard_ui_slint::SettingsPublishPhase::None,
            "the terminal phase clears with the reply (US-5 AC-2)"
        );
        assert_eq!(
            model(&*harness).get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Ok,
        );

        // A stale item or option index is absorbed silently.
        let deck_index = item_at(&*harness, K::Deck, "work");
        window.invoke_settings_publish_picked(deck_index, 9);
        window.invoke_settings_publish_picked(99, 0);
        assert!(
            harness.drain_requests().is_empty(),
            "stale picks route nothing"
        );
    });
}

/// JP-F (re-authored round-7 D-7.3, W-3) — the Files section is the
/// per-account roster: every live board renders once, titled by the
/// LOCAL board, rows derived from the engine's bindings every pass.
/// (Round-6's files-bound-only posture was the picker-era eligibility
/// set; the roster's broader visibility — archived boards included,
/// flagged — is US-1 AC-2, covered by the `us1_s2`/`us1_s3` journeys and
/// the presentation fold tests.)
#[test]
fn the_files_card_lists_files_bound_boards() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let files_board = uuid::Uuid::new_v4();
    let deck_board = uuid::Uuid::new_v4();
    state_files_board(&mut state, files_board, "files rider");
    state_board(&mut state, deck_board, "deck rider", Some("work"));
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);

        let shape: Vec<(K, String)> = items(&*harness)
            .into_iter()
            .map(|item| (item.kind, item.title.to_string()))
            .collect();
        let board_rows: Vec<&(K, String)> = shape
            .iter()
            .filter(|(kind, _)| *kind == K::FilesBoard)
            .collect();
        assert_eq!(
            board_rows,
            vec![
                &(K::FilesBoard, "deck rider".to_owned()),
                &(K::FilesBoard, "files rider".to_owned()),
            ],
            "every live board renders once, titled by the local board"
        );
    });
}

// -- the account-removal cascade (the #700 dispatch plan chunk 2; the
//    UX origin is the plan's Part B §4: the ruled Q1 = B overlay) -----

/// The bound-account cascade fixture: two live boards bound through
/// `work` and one unbound local board — the overlay must name exactly
/// the two bound boards (Q1a: every affected board; the unbound one
/// never listed).
fn cascade_state() -> AppState {
    let mut state = AppState::default();
    let first = uuid::Uuid::new_v4();
    let second = uuid::Uuid::new_v4();
    let loose = uuid::Uuid::new_v4();
    state_board(&mut state, first, "deck rider", Some("work"));
    state_board(&mut state, second, "second rider", Some("work"));
    state_board(&mut state, loose, "loose", None);
    state
}

fn cascade_settings() -> UiSettings {
    UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    }
}

/// US-1/S2: Remove on a bound account arms — zero dispatches — and
/// opens the destructive-confirm overlay listing EVERY affected board
/// (the unbound board never listed; Q1a), the initial focus riding the
/// dismiss-role Cancel (the abort-confirm precedent). Structural
/// asserts only: the mount bit, the typed model's row set, the focus
/// address (the a11y label as the element's address — the
/// `focus_stop` idiom).
#[test]
fn us1_s2_remove_on_a_bound_account_opens_the_cascade_overlay() {
    use slint::ComponentHandle as _;
    support::harness::run_journey_with_settings(
        cascade_state(),
        cascade_settings(),
        move |harness| {
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&*harness, no_rows);
            {
                // The window handle borrows the harness — the driver's
                // mutable calls below wait for this scope to end.
                let window = harness.handle.window();
                let facts = window.global::<taskboard_ui_slint::SettingsFacts>();
                assert!(!facts.get_cascade_open(), "closed before the arm");

                // The arm: nothing dispatches; the overlay mounts.
                window.invoke_settings_remove_clicked(0);
                assert!(
                    harness.drain_requests().is_empty(),
                    "the arm dispatches nothing"
                );
                assert!(items(&*harness)[0].armed, "the armed fact rides the card");
                assert!(
                    facts.get_cascade_open(),
                    "the bound account mounts the overlay"
                );

                // EVERY affected board, no cap, no elision (Q1a): the
                // two bound boards' rows, never the unbound one. The
                // BTreeMap's uuid order is fixture-random, so the rows
                // sort before the comparison (set equality,
                // deterministically).
                let model = facts.get_cascade_model();
                let mut rows: Vec<(String, String)> = (0..model.boards.row_count())
                    .filter_map(|i| model.boards.row_data(i))
                    .map(|row| (row.title.to_string(), row.connector.to_string()))
                    .collect();
                rows.sort();
                assert_eq!(
                    rows,
                    vec![
                        ("deck rider".to_owned(), "work".to_owned()),
                        ("second rider".to_owned(), "work".to_owned()),
                    ],
                    "the overlay lists exactly the affected boards"
                );
            }

            // The mount focus rides the dismiss-role Cancel.
            harness.driver.advance_time(0);
            assert_eq!(
                harness.driver.focused_label().as_deref(),
                Some("Cancel"),
                "the initial focus is the dismiss-role Cancel"
            );
        },
    );
}

/// US-1/S3 (W-3): the overlay's Confirm routes the armed subject's
/// existing seam — exactly one `RemoveConnection`, the armed flag
/// cleared pre-send, the lane busy, the overlay closed; a re-click
/// cannot re-dispatch (the `us2_s1` grammar on a bound fixture).
#[test]
fn us1_s3_confirm_routes_one_remove_for_a_bound_account() {
    use slint::ComponentHandle as _;
    use support::driver::JourneyDriver as _;
    support::harness::run_journey_with_settings(
        cascade_state(),
        cascade_settings(),
        move |harness| {
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&*harness, no_rows);
            {
                // The window handle borrows the harness — the driver's
                // mutable calls below wait for this scope to end.
                let window = harness.handle.window();
                let facts = window.global::<taskboard_ui_slint::SettingsFacts>();
                assert!(!facts.get_cascade_open(), "closed before the arm");
                window.invoke_settings_remove_clicked(0);
                assert!(facts.get_cascade_open(), "the overlay mounts");
            }
            // The clock pass instantiates the overlay's conditional
            // mount (the buttons become addressable).
            harness.driver.advance_time(0);
            {
                let confirm = harness
                    .driver
                    .find_by_label("Confirm remove")
                    .expect("the overlay's confirm button mounts");
                confirm.invoke_default_action();
            }
            harness.driver.advance_time(0);
            {
                let window = harness.handle.window();
                let facts = window.global::<taskboard_ui_slint::SettingsFacts>();

                let requests = harness.drain_requests();
                assert!(
                    matches!(
                        &requests[..],
                        [taskboard_ui_slint::requests::UiRequest::RemoveConnection { name, .. }]
                            if name == "work"
                    ),
                    "exactly one remove routed"
                );
                assert!(
                    !items(&*harness)[0].armed,
                    "the flag cleared before the send"
                );
                assert!(
                    !facts.get_cascade_open(),
                    "the overlay closed with the confirm"
                );
                assert!(model(&*harness).get_busy(), "the lane went busy");

                // The re-click cannot re-enter either path (the stale
                // absorb).
                window.invoke_settings_remove_confirmed(0);
                assert!(
                    harness.drain_requests().is_empty(),
                    "no double-dispatch after the pre-send clear"
                );

                // The Confirm-then-dismiss race (the dispatch-plan
                // trap d): a dismissal landing after the pre-send
                // clear — scrim click, Escape, or a late Cancel —
                // routes the cancel funnel, which dispatches nothing
                // by construction. Pinned explicitly: still exactly
                // one request, still closed.
                window.invoke_settings_remove_cancelled();
                assert!(
                    harness.drain_requests().is_empty(),
                    "the post-confirm dismissal dispatches nothing"
                );
                assert!(
                    !facts.get_cascade_open(),
                    "the post-confirm dismissal leaves the overlay closed"
                );
            }
        },
    );
}

/// US-1/S3 (W-4): Cancel, Escape, and a scrim click each close the
/// overlay with ZERO dispatches and restore the view's focus (the
/// host's dismissal routing — the adapter's refocus funnel). One
/// round per escape path on the same bound fixture.
#[test]
fn us1_s3_cancel_escape_and_scrim_dismiss_without_dispatching() {
    use slint::ComponentHandle as _;
    use support::driver::JourneyDriver as _;
    use support::harness::focused_carries;
    support::harness::run_journey_with_settings(
        cascade_state(),
        cascade_settings(),
        move |harness| {
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&*harness, no_rows);

            // The open-bit read, fresh per statement (the window
            // handle borrows the harness; the driver's mutable calls
            // never overlap it).
            let armed = |h: &Harness| {
                h.handle
                    .window()
                    .global::<taskboard_ui_slint::SettingsFacts>()
                    .get_cascade_open()
            };

            // (a) The Cancel button (the host's dismiss-role row).
            harness.handle.window().invoke_settings_remove_clicked(0);
            assert!(armed(harness), "armed for the cancel round");
            harness.driver.advance_time(0);
            let cancel = harness
                .driver
                .find_by_label("Cancel")
                .expect("the overlay's cancel button mounts");
            cancel.invoke_default_action();
            harness.driver.advance_time(0);
            assert!(!armed(harness), "the Cancel click closed the overlay");
            assert!(
                harness.drain_requests().is_empty(),
                "the cancel routed nothing"
            );
            assert!(
                focused_carries(harness, "key-root"),
                "the dismissal restored the view's focus"
            );

            // (b) The raw Escape stroke (the host carries no key
            // handlers — the root capture + action layer routes).
            harness.handle.window().invoke_settings_remove_clicked(0);
            assert!(armed(harness), "armed for the escape round");
            let escape = taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape");
            harness.stroke(escape);
            harness.driver.advance_time(0);
            assert!(!armed(harness), "the Escape rung closed the overlay");
            assert!(
                harness.drain_requests().is_empty(),
                "the escape routed nothing"
            );
            assert!(
                focused_carries(harness, "key-root"),
                "the dismissal restored the view's focus"
            );

            // (c) The scrim click (the window corner — the centered
            // panel never reaches it).
            harness.handle.window().invoke_settings_remove_clicked(0);
            assert!(armed(harness), "armed for the scrim round");
            harness.driver.advance_time(0);
            harness.driver.click_at(10.0, 10.0);
            harness.driver.advance_time(0);
            assert!(!armed(harness), "the scrim click dismissed the overlay");
            assert!(
                harness.drain_requests().is_empty(),
                "the scrim routed nothing"
            );
            assert!(
                focused_carries(harness, "key-root"),
                "the dismissal restored the view's focus"
            );
        },
    );
}

/// US-3/S1 (R-3 parity): the kiosk-rendered settings surface mounts
/// the SAME overlay with the SAME affected-board list; nothing sends
/// (no kiosk-specific absence — the armed affordance is desktop
/// parity on kiosk).
#[test]
fn us3_s1_kiosk_remove_opens_the_same_overlay() {
    use slint::ComponentHandle as _;
    let settings = UiSettings {
        kiosk: true,
        ..cascade_settings()
    };
    support::harness::run_journey_with_settings(cascade_state(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let facts = window.global::<taskboard_ui_slint::SettingsFacts>();

        window.invoke_settings_remove_clicked(0);
        assert!(
            harness.drain_requests().is_empty(),
            "the arm dispatches nothing on kiosk"
        );
        assert!(facts.get_cascade_open(), "the same overlay mounts on kiosk");
        let model = facts.get_cascade_model();
        assert_eq!(
            model.boards.row_count(),
            2,
            "the same affected-board list (Q1a)"
        );
    });
}

/// US-1/S3 (the armed grammar's busy law over the overlay): a lane op
/// landing while the overlay holds closes it — the fold's busy law
/// (the pending lane disarms, the armed-strip pass rules) disarms the
/// armed posture, and the mount bit follows. The close dispatches
/// nothing extra; the post-close dismissal funnel stays a no-op; the
/// overlay can therefore never sit open over a busy lane (why the
/// host buttons' row mints `enabled: true` unconditionally).
#[test]
fn us1_s3_a_busy_lane_closes_the_open_overlay() {
    use slint::ComponentHandle as _;
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::requests::UiRequest;
    support::harness::run_journey_with_settings(
        cascade_state(),
        cascade_settings(),
        move |harness| {
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&*harness, no_rows);
            {
                let window = harness.handle.window();
                window.invoke_settings_remove_clicked(0);
                assert!(
                    window
                        .global::<taskboard_ui_slint::SettingsFacts>()
                        .get_cascade_open(),
                    "the overlay mounts"
                );
            }

            // Drive the lane busy while the overlay holds: the Deck
            // row's refresh sends a listing whose reply stays HELD —
            // the pending op keeps the lane busy for the assertions.
            let deck = item_at(&*harness, K::Deck, "work");
            harness
                .handle
                .window()
                .invoke_settings_refresh_clicked(deck);
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1, "one listing routed");
            let UiRequest::ListRemoteBoards { connector, reply } = requests.remove(0) else {
                panic!("the refresh routes ListRemoteBoards");
            };
            assert_eq!(connector, "work", "the listing addresses the row");
            harness.driver.advance_time(0);
            {
                let window = harness.handle.window();
                let facts = window.global::<taskboard_ui_slint::SettingsFacts>();
                assert!(
                    model(&*harness).get_busy(),
                    "the held listing keeps the lane busy"
                );
                assert!(!facts.get_cascade_open(), "the busy law closes the overlay");
                assert!(
                    !items(&*harness)[0].armed,
                    "the busy law disarms the armed posture"
                );

                // The dismissal funnel over the already-closed
                // overlay: still zero dispatches (the cancel grammar
                // is a no-op without the armed subject).
                window.invoke_settings_remove_cancelled();
                assert!(
                    harness.drain_requests().is_empty(),
                    "the close and the late dismissal dispatched nothing"
                );
            }
            reply.send(Ok(Vec::new())).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
        },
    );
}
