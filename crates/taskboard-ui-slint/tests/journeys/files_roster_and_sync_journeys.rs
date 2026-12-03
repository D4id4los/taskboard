// SPDX-License-Identifier: AGPL-3.0-only

//! Files roster badges/actions, remove/stop-sync/switch/publish/detach, busy gate, files toggle/reanchor, and account session journeys.

use crate::journeys_support::{
    board_facts, connector_row, identity_row, item_at, items, model, no_rows, options, raw_key,
    refresh_with, remote_row, roster_indexes, settle_auto_lists, standalone_row, state_board,
    state_files_board, two_card_settings,
};
use crate::support;
use slint::ComponentHandle as _;
use support::driver::JourneyDriver;
use support::fixture;
use support::harness::Harness;
use taskboard_domain::{AppState, Board, BoardClocks, BoardId, Color};
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::requests::ConnectionsSnapshot;

// -- the files roster's journeys (round-7 D-7.3; the UX origin
// .artifacts/plans/2026-11-13-r7-files-roster-ux-plan.md's step-token
// naming law: one test per journey step, tokens in the names) --------

/// US-1/S1 — opening the Settings view renders each account card's
/// Files roster section: every card walks the Files row, then its
/// roster rows. Back navigation is the existing escape (the view's
/// own seam, unchanged).
#[test]
fn us1_s1_settings_cards_render_the_files_roster() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);

        let per_card = roster_indexes(&*harness, K::FilesBoard, "files rider");
        assert_eq!(
            per_card.len(),
            2,
            "the roster renders once per Nextcloud account card"
        );
        assert_eq!(
            items(&*harness)
                .iter()
                .filter(|item| item.kind == K::Files)
                .count(),
            2,
            "each card walks its Files row before the roster rows"
        );
    });
}

/// US-1/S2 — the badges and the sort: on the anchor card the
/// files-bound board reads `ThisConnection` (success), an unbound pair
/// sorts `LocalOnly` (neutral) by title, a deck-bound board reads
/// `OtherConnection` (info); the non-anchor card's same boards read
/// `OtherConnection`. The badge TEXT is copy — asserted by the
/// presentation fold's pinned-label test, never here.
#[test]
fn us1_s2_roster_badges_sort_and_tones() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::SettingsBadgeTone;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    let deck = uuid::Uuid::new_v4();
    state_board(&mut state, deck, "deck rider", Some("work"));
    // Inserted after `alpha`, titled to sort before it: the map order
    // must not leak (the (title, id) tiebreak).
    let zeta = uuid::Uuid::new_v4();
    state_board(&mut state, zeta, "alpha", None);
    let alpha = uuid::Uuid::new_v4();
    state_board(&mut state, alpha, "zeta", None);
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);

        let all = items(&*harness);
        let roster: Vec<taskboard_ui_slint::ConnectionItem> = all
            .iter()
            .filter(|item| item.kind == K::FilesBoard)
            .cloned()
            .collect();
        assert_eq!(roster.len(), 8, "four boards × two cards");
        // Card A (the anchor): ThisConnection → LocalOnly ×2 →
        // OtherConnection ×2, the LocalOnly pair in title order.
        let card_a = &roster[..4];
        let titles: Vec<String> = card_a.iter().map(|item| item.title.to_string()).collect();
        assert_eq!(
            titles,
            vec![
                "files rider".to_owned(),
                "alpha".to_owned(),
                "zeta".to_owned(),
                "deck rider".to_owned(),
            ],
            "ThisConnection, then LocalOnly by (title), then OtherConnection — the map order does not leak"
        );
        assert_eq!(card_a[0].badge_tone, SettingsBadgeTone::Success);
        assert_eq!(card_a[1].badge_tone, SettingsBadgeTone::Neutral);
        assert_eq!(card_a[3].badge_tone, SettingsBadgeTone::Info);
        assert!(!card_a[0].archived);
        // Card B (non-anchor): the same boards, but the
        // files-bound board now reads OtherConnection — so the
        // per-card sort re-orders LocalOnly first, and the two
        // OtherConnection rows follow in title order. The badge
        // is channel-relative, the sort per-account (US-1 AC-1).
        let card_b = &roster[4..];
        assert_eq!(card_b[0].badge_tone, SettingsBadgeTone::Neutral);
        assert_eq!(card_b[1].badge_tone, SettingsBadgeTone::Neutral);
        assert_eq!(card_b[2].badge_tone, SettingsBadgeTone::Info);
        assert_eq!(card_b[3].badge_tone, SettingsBadgeTone::Info);
        assert_eq!(card_b[3].title, "files rider");
        assert_eq!(card_b[2].title, "deck rider");
    });
}

/// US-1/S3 — the action postures: the anchor card's rows are enabled
/// with their action labels set; the non-anchor card's rows carry
/// the honest disabled affordance (R-3), and clicking one dispatches
/// nothing (the adapter guard absorbs it).
#[test]
fn us1_s3_disabled_row_action_postures_absorb_click() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    let deck = uuid::Uuid::new_v4();
    state_board(&mut state, deck, "deck rider", Some("work"));
    let loose = uuid::Uuid::new_v4();
    state_board(&mut state, loose, "loose", None);
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let all = items(&*harness);
        let roster: Vec<&taskboard_ui_slint::ConnectionItem> = all
            .iter()
            .filter(|item| item.kind == K::FilesBoard)
            .collect();
        assert_eq!(roster.len(), 6, "three boards × two cards");
        // The anchor card's half (the first occurrence of each
        // board): enabled, action present.
        for row in roster.iter().take(3) {
            assert!(row.action_enabled, "anchor rows are enabled");
            assert!(!row.busy, "no ceremony in flight");
        }
        // The non-anchor card's half: the files-family rows stay
        // disabled (R-3's lane-off posture); the Deck-bound row is
        // the rebind row (the files-sync-status plan US-10, D-11 —
        // a Deck-to-Deck move needs no files lane) and rides
        // enabled.
        for row in roster.iter().skip(3) {
            if row.title == "deck rider" {
                assert!(
                    row.action_enabled,
                    "the rebind row is enabled without the files lane"
                );
            } else {
                assert!(!row.action_enabled, "non-anchor rows are disabled (R-3)");
            }
        }
        // Clicking a disabled row dispatches nothing.
        let disabled_index = items(&*harness)
            .iter()
            .position(|item| item.kind == K::FilesBoard && !item.action_enabled)
            .expect("a disabled row renders");
        window.invoke_settings_files_board_action_clicked(
            i32::try_from(disabled_index).expect("fits"),
        );
        assert!(
            harness.drain_requests().is_empty(),
            "a disabled row's click is absorbed"
        );
    });
}

/// UX R-2 D-4 (D-7 T9, #787): the account card's Remove arms — zero
/// lane traffic, the armed fact rides the card — and the Confirm
/// sends exactly one `RemoveConnection`; the armed flag cleared
/// before the send means a re-click cannot double-dispatch.
#[test]
fn us2_s1_remove_arms_then_confirm_sends_exact_request_once() {
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        // The arm: the armed fact rides the card, nothing sends.
        window.invoke_settings_remove_clicked(0);
        assert!(
            harness.drain_requests().is_empty(),
            "the arm dispatches nothing"
        );
        assert!(items(&*harness)[0].armed, "the armed fact rides the card");

        // The confirm: exactly one RemoveConnection; the flag
        // cleared (the pre-send clear), the lane busy.
        window.invoke_settings_remove_confirmed(0);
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
        assert!(model(&*harness).get_busy(), "the lane went busy");

        // The re-click cannot re-enter either path.
        window.invoke_settings_remove_confirmed(0);
        assert!(
            harness.drain_requests().is_empty(),
            "no double-dispatch after the pre-send clear"
        );
    });
}

/// UX R-2 D-4 (D-7 T10, #787): the Stop-Sync pair confirm-dispatches
/// exactly once — the confirm re-invoked cannot double-dispatch (the
/// armed flag cleared pre-send; the pending gate). The Disconnect
/// pair's arm/confirm is pinned by
/// `bindings_render_without_a_listing_and_the_listing_enriches_without_duplicates`
/// (updated to the two-step grammar) and the re-confirm guard by T9.
#[test]
fn us2_s2_stop_sync_confirm_dispatches_once() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    let settings = two_card_settings();
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        // Stop-Sync: arm, confirm, re-confirm — one request.
        let row = roster_indexes(&*harness, K::FilesBoard, "files rider")[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        window.invoke_settings_files_action_confirmed(i32::try_from(row).expect("fits"));
        let requests = harness.drain_requests();
        assert!(matches!(
            &requests[..],
            [taskboard_ui_slint::requests::UiRequest::StopBoardFilesSync { .. }]
        ));
        window.invoke_settings_files_action_confirmed(i32::try_from(row).expect("fits"));
        assert!(harness.drain_requests().is_empty(), "no double-dispatch");
        let taskboard_ui_slint::requests::UiRequest::StopBoardFilesSync { reply, .. } =
            requests.into_iter().next().expect("one request")
        else {
            panic!("unreachable");
        };
        reply
            .send(Ok(ConnectionsSnapshot {
                boards: Vec::new(),
                connectors: harness_settings_connectors(),
            }))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
    });
}

/// UX R-2 D-4 (D-7 T11, #787): Cancel disarms; arming item B disarms
/// A; a snapshot refresh killing the armed `ItemAddr` leaves a dead
/// strip that dispatches nothing — every disarm path is
/// dispatch-free.
#[test]
fn cancel_rearm_and_snapshot_refresh_disarm_without_dispatch() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    let settings = two_card_settings();
    support::harness::run_journey_with_settings(state.clone(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        // Cancel disarms.
        let row = roster_indexes(&*harness, K::FilesBoard, "files rider")[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        assert!(items(&*harness)[row].armed);
        window.invoke_settings_files_action_cancelled();
        assert!(
            items(&*harness).iter().all(|item| !item.armed),
            "cancel disarms"
        );
        window.invoke_settings_files_action_confirmed(i32::try_from(row).expect("fits"));
        assert!(
            harness.drain_requests().is_empty(),
            "a disarmed confirm sends nothing"
        );

        // Arming item B disarms A (one armed subject surface-wide).
        window.invoke_settings_remove_clicked(0);
        assert!(items(&*harness)[0].armed);
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        assert!(
            !items(&*harness)[0].armed && items(&*harness)[row].armed,
            "the newer arm displaces the older"
        );
        window.invoke_settings_remove_cancelled();
        assert!(items(&*harness).iter().all(|item| !item.armed));

        // A snapshot refresh killing the armed address leaves a
        // dead strip: arm the roster row, then replace the state
        // so the board vanishes — the pass disarms, the confirm
        // dispatches nothing.
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        assert!(items(&*harness)[row].armed);
        harness
            .engine
            .replace_state(AppState::default(), &harness.handle);
        harness.handle.drain_setting_replies();
        assert!(
            items(&*harness).iter().all(|item| !item.armed),
            "the vanished subject's strip is dead"
        );
        window.invoke_settings_files_action_confirmed(i32::try_from(row).expect("fits"));
        assert!(
            harness.drain_requests().is_empty(),
            "the dead strip dispatches nothing"
        );
    });
}

/// UX R-2 D-4 (D-7 T12, #787): the VM's typed armed fact drives the
/// strip — exactly one row armed surface-wide after an arm, the
/// flag mirrored per row (no label oracle).
#[test]
fn settings_armed_item_renders_strip_flag_only() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    let settings = two_card_settings();
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let armed_count =
            |harness: &Harness| items(harness).iter().filter(|item| item.armed).count();
        assert_eq!(armed_count(&*harness), 0, "nothing armed at mount");
        let row = roster_indexes(&*harness, K::FilesBoard, "files rider")[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        assert_eq!(armed_count(&*harness), 1, "exactly one armed surface-wide");
    });
}

/// US-2/S1 — pressing a `ThisConnection` row's "Stop Sync" action
/// dispatches exactly one `StopBoardFilesSync` carrying the row's
/// board; the row busy marker rides the row; a second click during
/// the pending is absorbed.
#[test]
fn us2_s1_roster_row_action_dispatches_stop_board_files_sync() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let row = roster_indexes(&*harness, K::FilesBoard, "files rider")[0];
        // UX R-2 D-4 (#787): the click arms — the armed fact
        // holds, zero lane traffic; the Confirm sends the exact
        // request once.
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        assert!(
            harness.drain_requests().is_empty(),
            "the arm dispatches nothing"
        );
        assert!(
            items(&*harness)[row].armed,
            "the armed strip fact rides the specific roster row"
        );
        window.invoke_settings_files_action_confirmed(i32::try_from(row).expect("fits"));
        let requests = harness.drain_requests();
        assert!(
            matches!(
                &requests[..],
                [taskboard_ui_slint::requests::UiRequest::StopBoardFilesSync { board, .. }]
                    if board.as_uuid() == files
            ),
            "exactly one stop routed, carrying the row's board"
        );
        assert!(
            items(&*harness)[row].busy,
            "the busy marker rides the specific roster row"
        );
        assert!(
            !items(&*harness)[row].armed,
            "the armed flag cleared before the send"
        );
        // Re-entrancy: the pending absorbs a second click.
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        assert!(
            harness.drain_requests().is_empty(),
            "the in-flight op absorbs further clicks"
        );
    });
}

/// US-2/S2 — the typed refusal is the escape surface: a stale
/// stop's `BindRefused` lands in the error fold (the Rejected
/// outcome) and the roster stays intact.
#[test]
fn us2_s2_typed_refusal_surfaces_the_error_fold_roster_intact() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let row = roster_indexes(&*harness, K::FilesBoard, "files rider")[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        window.invoke_settings_files_action_confirmed(i32::try_from(row).expect("fits"));
        let mut requests = harness.drain_requests();
        let taskboard_ui_slint::requests::UiRequest::StopBoardFilesSync { reply, .. } =
            requests.remove(0)
        else {
            panic!("the stop routed");
        };
        reply
            .send(Err(
                taskboard_ui_slint::requests::SettingsError::BindRefused,
            ))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert_eq!(
            model(&*harness).get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Rejected,
            "the typed refusal lands in the error fold"
        );
        assert_eq!(
            roster_indexes(&*harness, K::FilesBoard, "files rider").len(),
            2,
            "the roster stays intact"
        );
        assert!(!model(&*harness).get_busy(), "the gate cleared");
    });
}

/// US-2/S3 — after the unbind lands (state + Ok reply), the row's
/// badge flips to `LocalOnly` and the action re-arms as the publish
/// path: pressing it again dispatches `PublishBoardToFiles`.
#[test]
fn us2_s3_badge_flips_local_only_and_action_rearms() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::SettingsBadgeTone;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let row = roster_indexes(&*harness, K::FilesBoard, "files rider")[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        window.invoke_settings_files_action_confirmed(i32::try_from(row).expect("fits"));
        let mut requests = harness.drain_requests();
        let taskboard_ui_slint::requests::UiRequest::StopBoardFilesSync { reply, .. } =
            requests.remove(0)
        else {
            panic!("the stop routed");
        };
        // The unbind lands engine-side; the fresh snapshot echoes
        // it (the standard refresh discipline — the next truth is
        // the reply, never an optimistic flip).
        let mut next = AppState::default();
        state_board(&mut next, files, "files rider", None);
        harness.engine.replace_state(next, &harness.handle);
        reply
            .send(Ok(ConnectionsSnapshot {
                boards: vec![taskboard_ui_slint::requests::BoardInfo {
                    id: files,
                    name: "files rider".into(),
                    bound_connector: None,
                    bound_channel: None,
                }],
                connectors: harness_settings_connectors(),
            }))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();

        let all = items(&*harness);
        let flipped = all
            .iter()
            .find(|item| item.kind == K::FilesBoard && item.title == "files rider")
            .expect("the row re-renders");
        assert_eq!(flipped.badge_tone, SettingsBadgeTone::Neutral, "LocalOnly");
        assert!(flipped.action_enabled, "the re-armed action is enabled");
        // The re-armed action routes the publish path.
        let index = roster_indexes(&*harness, K::FilesBoard, "files rider")[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(index).expect("fits"));
        assert!(matches!(
            &harness.drain_requests()[..],
            [taskboard_ui_slint::requests::UiRequest::PublishBoardToFiles { board, .. }]
                if board.as_uuid() == files
        ));
    });
}

/// US-7/S1 — the #749 re-verification journey (the files-sync-status
/// plan US-7, D-9): the landed Stop Sync action still stages its
/// armed confirm (the r2 grammar), sends exactly one
/// `StopBoardFilesSync`, and the reply's fresh snapshot re-derives
/// the `LocalOnly` badge — the unbind reaches the roster, the issue's
/// premise holds.
#[test]
fn us7_s1_stop_sync_stages_confirms_once_and_rederives_local_only() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::SettingsBadgeTone;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let row = roster_indexes(&*harness, K::FilesBoard, "files rider")[0];
        // The staged confirm: arm dispatches nothing, the armed
        // fact rides the row; Confirm sends the exact request
        // once and clears the arm before the send.
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        assert!(harness.drain_requests().is_empty(), "the arm sends nothing");
        assert!(items(&*harness)[row].armed, "the armed fact rides the row");
        window.invoke_settings_files_action_confirmed(i32::try_from(row).expect("fits"));
        let mut requests = harness.drain_requests();
        let taskboard_ui_slint::requests::UiRequest::StopBoardFilesSync { reply, .. } =
            requests.remove(0)
        else {
            panic!("the stop routed");
        };
        assert!(
            !items(&*harness)[row].armed,
            "the arm cleared before the send"
        );
        // The unbind lands engine-side; the reply's snapshot
        // echoes it — the next truth is the reply.
        let mut next = AppState::default();
        state_board(&mut next, files, "files rider", None);
        harness.engine.replace_state(next, &harness.handle);
        reply
            .send(Ok(ConnectionsSnapshot {
                boards: vec![taskboard_ui_slint::requests::BoardInfo {
                    id: files,
                    name: "files rider".into(),
                    bound_connector: None,
                    bound_channel: None,
                }],
                connectors: harness_settings_connectors(),
            }))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();

        let all = items(&*harness);
        let flipped = all
            .iter()
            .find(|item| item.kind == K::FilesBoard && item.title == "files rider")
            .expect("the row re-renders");
        assert_eq!(
            flipped.badge_tone,
            SettingsBadgeTone::Neutral,
            "the unbound truth reads LocalOnly"
        );
    });
}

/// US-8/S1 — the adoption phase per row (the files-sync-status plan
/// US-8, D-8): the files watch's per-board states fold 1:1 onto the
/// roster rows — a mid-move board renders its phase, a board absent
/// from the map renders the settled truth.
#[test]
fn us8_s1_the_row_carries_the_adoption_phase_from_the_watch() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::presentation::{FilesBoardAdoption, FilesBoardState, FilesSyncChip};
    let mut state = AppState::default();
    let moved = uuid::Uuid::new_v4();
    let settled = uuid::Uuid::new_v4();
    let files_id = uuid::Uuid::now_v7();
    state_files_board_with_identity(&mut state, moved, "moving rider", files_id);
    state_files_board_with_identity(&mut state, settled, "settled rider", uuid::Uuid::now_v7());
    let chip = FilesSyncChip {
        board_states: std::collections::BTreeMap::from([(
            files_id,
            FilesBoardState {
                adoption: FilesBoardAdoption::Adopting,
                ..FilesBoardState::default()
            },
        )]),
        ..FilesSyncChip::default()
    };
    support::harness::run_journey_with_files_sync(
        state.clone(),
        two_card_settings(),
        chip,
        move |harness| {
            let again = state.clone();

            harness.press(ActionId::AppSettings);
            settle_auto_lists(&*harness, no_rows);
            // The drain (the loop's timer may have consumed the send
            // first — either path applies the same map); the re-push
            // re-folds the roster rows over it.
            let drained = harness.handle.drain_files_sync();
            assert!(drained, "the seeded chip drains");
            harness.engine.replace_state(again, &harness.handle);
            harness.driver.advance_time(30);
            let phase_of = |title: &str| {
                let all = items(&*harness);
                all.iter()
                    .find(|item| item.kind == K::FilesBoard && item.title == title)
                    .expect("the row renders")
                    .adoption_phase
            };
            assert!(
                matches!(
                    phase_of("moving rider"),
                    taskboard_ui_slint::SettingsAdoptionPhase::Adopting
                ),
                "the map's board carries its phase"
            );
            assert!(
                matches!(
                    phase_of("settled rider"),
                    taskboard_ui_slint::SettingsAdoptionPhase::None
                ),
                "a board absent from the map renders the settled truth"
            );
        },
    );
}

/// US-9/S1 — the publish picker anchors at the Deck card (the
/// files-sync-status plan US-9, D-10): opening the card's picker
/// mounts the window-level flyout at site 1 — the observation facts
/// name the Deck row as the active item with the field's geometry —
/// and Escape declines the ladder and closes.
#[test]
fn us9_s1_the_picker_opens_anchored_at_the_deck_card_and_escapes() {
    // The single-card posture (the remote-picker journey's proven
    // coordinate seam): two unbound boards feed the picker's options.
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    let away = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", None);
    state_board(&mut state, away, "away", None);
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        refresh_with(&*harness, "work", vec![remote_row(2, "r")]);
        harness.driver.advance_time(0);

        // Real-pointer click on the Deck card's publish picker
        // (the element query is the address; the traversal races
        // right after the refresh — retry across clock turns).
        let mut target = None;
        for _ in 0..20 {
            harness.driver.advance_time(0);
            if let Some(found) = harness
                .driver
                .find_all_by_id("SettingsView::deck-publish-picker")
                .into_iter()
                .next()
            {
                target = Some(found);
                break;
            }
        }
        let picker = target.expect("the Deck card's picker renders");
        let pos = picker.absolute_position();
        let size = picker.size();
        let x = pos.x + size.width * 0.5;
        let y = pos.y + size.height / 2.0;
        harness.driver.hover_at(x, y);
        harness.driver.advance_time(0);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(30);
        let facts = board_facts(&*harness);
        let deck_rows: Vec<i32> = items(&*harness)
            .iter()
            .enumerate()
            .filter(|(_, item)| item.kind == taskboard_ui_slint::ConnectionItemKind::Deck)
            .map(|(index, _)| i32::try_from(index).expect("fits"))
            .collect();
        assert!(!deck_rows.is_empty(), "the Deck rows render");
        assert!(facts.get_open(), "the flyout opens");
        assert!(
            deck_rows.contains(&facts.get_active_item()),
            "the anchor names a Deck card's row (site 1)"
        );
        // The dismissal contract: Escape declines and closes.
        raw_key(&*harness, slint::platform::Key::Escape);
        harness.driver.advance_time(10);
        assert!(
            !board_facts(&*harness).get_open(),
            "Escape closes the flyout"
        );
    });
}

/// US-10/S1 — the rebind row (the files-sync-status plan US-10,
/// D-11): a Deck-bound board riding card A's connector renders under
/// card B with the actionable rebind affordance enabled without the
/// files lane (B holds no anchor); clicking it dispatches exactly
/// one `MoveBoardToDeck` targeting card B's connector, while the
/// own-card row keeps the Deck→Files switch; a stale index absorbs.
#[test]
fn us10_s1_rebind_row_dispatches_move_board_to_deck_at_the_foreign_card() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let deck = uuid::Uuid::new_v4();
    state_board(&mut state, deck, "deck rider", Some("a"));
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let rows = roster_indexes(&*harness, K::FilesBoard, "deck rider");
        assert_eq!(rows.len(), 2, "the roster renders once per card");
        // The foreign card's row: enabled though B's files lane
        // is off (the rebind needs no files lane).
        let foreign = rows[1];
        assert!(
            items(&*harness)[foreign].action_enabled,
            "the rebind row is enabled without the files lane"
        );
        window.invoke_settings_files_board_action_clicked(i32::try_from(foreign).expect("fits"));
        let requests = harness.drain_requests();
        assert!(
            matches!(
                &requests[..],
                [taskboard_ui_slint::requests::UiRequest::MoveBoardToDeck {
                    board,
                    target_connector,
                    ..
                }] if board.as_uuid() == deck && target_connector == "b"
            ),
            "the foreign card's click routes the rebind onto its connector"
        );
        // The busy grammar rides the Files row (the move family's
        // existing marker; card B's Files row, not card A's).
        let busy_files = items(&*harness)
            .iter()
            .filter(|item| item.kind == K::Files && item.busy)
            .count();
        assert_eq!(busy_files, 1, "exactly the target card's Files row is busy");
        // The in-flight rebind absorbs further clicks (the one
        // pending machine); the own card's switch dispatch is
        // US-3/S1's journey, not this one's.
        let own = rows[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(own).expect("fits"));
        assert!(
            harness.drain_requests().is_empty(),
            "the pending absorbs the second click"
        );
        assert!(
            items(&*harness)[own].action_enabled,
            "the own card's switch stays enabled under its anchor"
        );
    });
}

/// The files-bound fixture with a pinned files identity (US-8/S1):
/// the adoption map keys on the board's own domain uuid.
fn state_files_board_with_identity(
    state: &mut AppState,
    id: uuid::Uuid,
    title: &str,
    files_identity: uuid::Uuid,
) {
    use taskboard_domain::{ConnectorId, RemoteBoardBinding, RemoteBoardId};
    let id = BoardId::from_uuid(id);
    state.boards.insert(
        id,
        Board {
            id,
            remote: Some(RemoteBoardBinding {
                board: RemoteBoardId::files(files_identity),
                connector: ConnectorId::from("files-sync"),
            }),
            title: title.to_owned(),
            color: Color::new(""),
            archived: false,
            deleted: false,
            clocks: BoardClocks {
                title: BoardClocks::epoch(),
                color: BoardClocks::epoch(),
                archived: BoardClocks::epoch(),
                deleted: BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        },
    );
}

/// The two-card identity rows, echoed back in the replies (the
/// connector half re-renders the rows from the reply, r2 D32).
fn harness_settings_connectors() -> Vec<taskboard_ui_slint::requests::ConnectorInfo> {
    vec![
        identity_row("a", "https://x.example", "alice"),
        identity_row("b", "https://y.example", "bob"),
    ]
}

/// US-3/S1 — pressing a deck-bound row's switch action dispatches
/// `MoveBoardToFiles` verbatim (no new ceremony parameters); the
/// busy marker rides the Files row (the move ceremony's existing
/// grammar); a stale row index absorbs.
#[test]
fn us3_s1_switch_action_dispatches_move_board_to_files() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let deck = uuid::Uuid::new_v4();
    // The board rides the anchor card's own connector (the own-card
    // switch; a foreign-card Deck row is US-10's rebind row).
    state_board(&mut state, deck, "deck rider", Some("a"));
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let row = roster_indexes(&*harness, K::FilesBoard, "deck rider")[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        let requests = harness.drain_requests();
        assert!(
            matches!(
                &requests[..],
                [taskboard_ui_slint::requests::UiRequest::MoveBoardToFiles { board, .. }]
                    if board.as_uuid() == deck
            ),
            "the switch routes the move ceremony verbatim"
        );
        // The move's busy marker rides the Files row (D9: the
        // existing grammar stands; the row itself carries no dot).
        let files_row = items(&*harness)
            .iter()
            .position(|item| item.kind == K::Files)
            .expect("the Files row renders");
        assert!(
            items(&*harness)[files_row].busy,
            "the ceremony rides the Files row"
        );
        // A stale index absorbs silently.
        window.invoke_settings_files_board_action_clicked(99);
        assert!(
            harness.drain_requests().is_empty(),
            "a stale row index routes nothing"
        );
    });
}

/// US-3/S2 — after the move lands, the badge flips to
/// `ThisConnection` on the anchor card.
#[test]
fn us3_s2_badge_flips_this_connection_after_move() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::SettingsBadgeTone;
    let mut state = AppState::default();
    let deck = uuid::Uuid::new_v4();
    state_board(&mut state, deck, "deck rider", Some("work"));
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);

        let mut next = AppState::default();
        state_files_board(&mut next, deck, "deck rider");
        harness.engine.replace_state(next, &harness.handle);
        let all = items(&*harness);
        let flipped = all
            .iter()
            .find(|item| item.kind == K::FilesBoard && item.title == "deck rider")
            .expect("the row re-renders");
        assert_eq!(
            flipped.badge_tone,
            SettingsBadgeTone::Success,
            "ThisConnection after the move"
        );
    });
}

/// US-4/S1 — pressing a local-only row's publish action dispatches
/// `PublishBoardToFiles` carrying the row's board.
#[test]
fn us4_s1_publish_action_dispatches_publish_board_to_files() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let loose = uuid::Uuid::new_v4();
    state_board(&mut state, loose, "loose", None);
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let row = roster_indexes(&*harness, K::FilesBoard, "loose")[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        let requests = harness.drain_requests();
        assert!(
            matches!(
                &requests[..],
                [taskboard_ui_slint::requests::UiRequest::PublishBoardToFiles { board, .. }]
                    if board.as_uuid() == loose
            ),
            "exactly one publish routed, carrying the row's board"
        );
    });
}

/// US-4/S2 — the publish guard's typed refusal is the escape
/// surface: a stale deck-bound mis-target's `BindRefused` lands in
/// the error fold with the roster intact.
#[test]
fn us4_s2_publish_refusal_surfaces_the_error_fold() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let loose = uuid::Uuid::new_v4();
    state_board(&mut state, loose, "loose", None);
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let row = roster_indexes(&*harness, K::FilesBoard, "loose")[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        let mut requests = harness.drain_requests();
        let taskboard_ui_slint::requests::UiRequest::PublishBoardToFiles { reply, .. } =
            requests.remove(0)
        else {
            panic!("the publish routed");
        };
        reply
            .send(Err(
                taskboard_ui_slint::requests::SettingsError::BindRefused,
            ))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert_eq!(
            model(&*harness).get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Rejected,
            "the typed refusal lands in the error fold"
        );
        assert_eq!(
            roster_indexes(&*harness, K::FilesBoard, "loose").len(),
            2,
            "the roster stays intact"
        );
    });
}

/// US-4/S3 — after the publish lands, the badge flips to
/// `ThisConnection` (board truth; the files lane re-derives its board
/// set next cycle — no UI machinery pretends otherwise).
#[test]
fn us4_s3_badge_flips_this_connection_after_publish() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    use taskboard_ui_slint::SettingsBadgeTone;
    let mut state = AppState::default();
    let loose = uuid::Uuid::new_v4();
    state_board(&mut state, loose, "loose", None);
    support::harness::run_journey_with_settings(state, two_card_settings(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();

        let row = roster_indexes(&*harness, K::FilesBoard, "loose")[0];
        window.invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        let mut requests = harness.drain_requests();
        let taskboard_ui_slint::requests::UiRequest::PublishBoardToFiles { reply, .. } =
            requests.remove(0)
        else {
            panic!("the publish routed");
        };
        let mut next = AppState::default();
        state_files_board(&mut next, loose, "loose");
        harness.engine.replace_state(next, &harness.handle);
        reply
            .send(Ok(ConnectionsSnapshot {
                boards: vec![taskboard_ui_slint::requests::BoardInfo {
                    id: loose,
                    name: "loose".into(),
                    bound_connector: Some("files-sync".into()),
                    bound_channel: Some(taskboard_ui_slint::requests::BoardChannel::Files),
                }],
                connectors: harness_settings_connectors(),
            }))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        let all = items(&*harness);
        let flipped = all
            .iter()
            .find(|item| item.kind == K::FilesBoard && item.title == "loose")
            .expect("the row re-renders");
        assert_eq!(flipped.badge_tone, SettingsBadgeTone::Success);
        assert_eq!(
            model(&*harness).get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Ok,
        );
    });
}

/// J3 (rewired round-5 chunk 8) — Disconnect moves onto the bound
/// remote row: the lane carries the typed `(board, connector)` pair,
/// the busy marker rides that row, and the Ok reply clears it. An
/// unbound row's Disconnect seam is absorbed silently.
#[test]
fn disconnect_routes_detach_from_the_bound_remote_row() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", Some("work"));
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        refresh_with(
            &*harness,
            "work",
            vec![remote_row(1, "r-home"), remote_row(2, "r-free")],
        );

        window.invoke_settings_disconnect_clicked(item_at(&*harness, K::Remote, "r-free"));
        assert!(harness.drain_requests().is_empty(), "unbound, no detach");

        let bound = item_at(&*harness, K::Remote, "r-home");
        // UX R-2 D-4 (#787): the click arms; the confirm routes.
        window.invoke_settings_disconnect_clicked(bound);
        assert!(
            harness.drain_requests().is_empty(),
            "the arm dispatches nothing"
        );
        window.invoke_settings_remove_confirmed(bound);
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "exactly one detach routed");
        assert!(matches!(
            &requests[0],
            taskboard_ui_slint::requests::UiRequest::DetachConnector {
                board, connector, ..
            } if board.as_uuid() == home && connector == "work"
        ));
        assert!(model(&*harness).get_busy());
        assert!(
            items(&*harness)[usize::try_from(bound).expect("fits")].busy,
            "the ceremony rides the bound row"
        );
        let taskboard_ui_slint::requests::UiRequest::DetachConnector { reply, .. } =
            requests.remove(0)
        else {
            panic!("the detach routed");
        };
        let _ = reply.send(Ok(ConnectionsSnapshot {
            boards: Vec::new(),
            connectors: vec![connector_row("work")],
        }));
        harness.handle.drain_setting_replies();
        assert!(!model(&*harness).get_busy(), "the gate cleared");
    });
}

/// J4 — the busy gate (r2 D34): with an attach pending, Sign in lands a
/// visible Rejected, and Refresh/Create/Remove/a second pick route
/// nothing (one op at a time); the reply clears the marker
/// (reply-driven — no clock).
#[test]
fn the_busy_gate_holds_one_op_and_the_reply_clears_the_row_marker() {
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
        refresh_with(&*harness, "work", vec![remote_row(5, "r")]);
        let remote = item_at(&*harness, K::Remote, "r");

        window.invoke_settings_remote_bind_picked(remote, 0);
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1);
        assert!(model(&*harness).get_busy());
        assert_eq!(model(&*harness).get_busy_target(), "work");
        assert!(
            items(&*harness)[usize::try_from(item_at(&*harness, K::Deck, "work")).expect("fits")]
                .busy,
            "the owning Deck row carries the busy flag"
        );

        window.invoke_settings_save_clicked(
            "https://x.example".into(),
            "alice".into(),
            "pw".into(),
        );
        assert_eq!(
            model(&*harness).get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Rejected
        );
        window.invoke_settings_refresh_clicked(item_at(&*harness, K::Deck, "work"));
        window.invoke_settings_create_clicked(remote);
        window.invoke_settings_remove_clicked(0);
        window.invoke_settings_remote_bind_picked(remote, 0);
        assert!(
            harness.drain_requests().is_empty(),
            "the pending gate routed nothing"
        );

        let taskboard_ui_slint::requests::UiRequest::AttachConnector { reply, .. } =
            requests.remove(0)
        else {
            panic!("the attach routed");
        };
        let _ = reply.send(Ok(ConnectionsSnapshot {
            boards: Vec::new(),
            connectors: vec![connector_row("work")],
        }));
        harness.handle.drain_setting_replies();
        assert!(!model(&*harness).get_busy(), "the gate cleared");
        assert!(
            items(&*harness).iter().all(|item| !item.busy),
            "every busy flag cleared with the reply"
        );
    });
}

/// r4 D39 §2.3's staleness rule, kept for the pickers: a board created
/// after install renders in the options on the next pass, and a board
/// that becomes bound leaves them (state-derived by construction).
#[test]
fn the_picker_options_follow_the_state() {
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", None);
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        let mut next = AppState::default();
        let late = uuid::Uuid::new_v4();
        state_board(&mut next, late, "late", None);
        state_board(&mut next, home, "home", Some("work"));
        harness.engine.replace_state(next, &harness.handle);
        harness.handle.drain_setting_replies();
        let titles: Vec<String> = options(&*harness)
            .into_iter()
            .map(|row| row.label.to_string())
            .collect();
        assert_eq!(titles, vec!["late".to_owned()], "{titles:?}");
    });
}

/// D-8.5 — Create local board routes one `CreateLocalBoard` for the
/// row's `(connector, remote)`; the session completes when the app's
/// writes land in the state (the fake engine's swap) — the row renders
/// bound to the new board.
#[test]
fn create_local_board_routes_and_the_row_renders_bound() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        refresh_with(&*harness, "work", vec![remote_row(1, "shared")]);
        let row = item_at(&*harness, K::Remote, "shared");
        window.invoke_settings_create_clicked(row);
        assert!(
            harness.drain_requests().is_empty(),
            "first click arms the 1-step confirm strip without dispatching (#820)"
        );
        window.invoke_settings_remove_confirmed(row);
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1);
        let taskboard_ui_slint::requests::UiRequest::CreateLocalBoard {
            connector,
            remote,
            reply,
        } = requests.remove(0)
        else {
            panic!("the create routes CreateLocalBoard");
        };
        assert_eq!(
            (connector.as_str(), remote),
            ("work", taskboard_domain::RemoteBoardId::deck(1))
        );

        // The app half: CreateBoard + BindBoard landed.
        let mut next = AppState::default();
        let created = uuid::Uuid::new_v4();
        state_board(&mut next, created, "shared", Some("work"));
        harness.engine.replace_state(next, &harness.handle);
        let _ = reply.send(Ok(ConnectionsSnapshot {
            boards: Vec::new(),
            connectors: vec![connector_row("work")],
        }));
        harness.handle.drain_setting_replies();
        let item = &items(&*harness)
            [usize::try_from(item_at(&*harness, K::Remote, "shared")).expect("fits")];
        assert!(item.bound, "the created board is bound to the remote");
        assert_eq!(item.detail, "shared");
        window.invoke_settings_create_clicked(row);
        assert!(
            harness.drain_requests().is_empty(),
            "a bound row creates nothing"
        );
    });
}

/// D-8.7 — the listing's typed failures surface through the status
/// line with zero state change: no rows render, no engine command is
/// sent, the gate clears (a dropped reply too — the wedge guard).
#[test]
fn a_failed_listing_surfaces_typed_without_state_change() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, || {
            Err(taskboard_ui_slint::requests::SettingsError::StoreUnsupported)
        });
        let window = harness.handle.window();
        for (err, outcome) in [
            (
                taskboard_ui_slint::requests::SettingsError::NoSecretStored,
                taskboard_ui_slint::SettingsOutcome::Rejected,
            ),
            (
                taskboard_ui_slint::requests::SettingsError::VerifyUnreachable,
                taskboard_ui_slint::SettingsOutcome::Unavailable,
            ),
        ] {
            window.invoke_settings_refresh_clicked(item_at(&*harness, K::Deck, "work"));
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::ListRemoteBoards { reply, .. } =
                requests.remove(0)
            else {
                panic!("the refresh routed");
            };
            let _ = reply.send(Err(err));
            harness.handle.drain_setting_replies();
            assert_eq!(model(&*harness).get_last_outcome(), outcome);
            assert!(!model(&*harness).get_status_text().is_empty());
            assert!(!model(&*harness).get_busy(), "the gate cleared");
            assert!(
                items(&*harness)
                    .iter()
                    .all(|item| item.kind != K::Remote && !item.listed),
                "no remote rows render"
            );
        }
        window.invoke_settings_refresh_clicked(item_at(&*harness, K::Deck, "work"));
        drop(harness.drain_requests());
        harness.handle.drain_setting_replies();
        assert!(!model(&*harness).get_busy(), "a dropped reply never wedges");
        assert!(
            harness.engine.drain().is_empty(),
            "no engine command was sent"
        );
    });
}

/// D-8.6 — the Files toggle renders on the default account's card and
/// commits on pick (`SetFilesSyncEnabled`); the reply's value lands
/// on the row with the app-stated restart fact.
#[test]
fn the_files_toggle_commits_on_pick_and_echoes_the_reply() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let files = || {
            items(&*harness)
                .into_iter()
                .find(|item| item.kind == K::Files)
                .expect("the Files row renders")
        };
        assert!(!files().files_on);
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
        let files_pick = items(&*harness)
            .iter()
            .position(|item| item.kind == K::Files)
            .expect("the Files row renders") as i32;
        harness
            .handle
            .window()
            .invoke_settings_files_picked(files_pick, 0);
        let mut requests = harness.drain_requests();
        let taskboard_ui_slint::requests::UiRequest::SetFilesSyncEnabled {
            enabled,
            anchor,
            reply,
        } = requests.remove(0)
        else {
            panic!("the pick routes SetFilesSyncEnabled");
        };
        assert!(enabled);
        // The commit-on-pick shape (round-6 D-6.6): enabled and the
        // anchor move as one action — an enablement from off names
        // the card's connector explicitly (here the resolved
        // fallback's own name, so the key stays semantically put).
        assert_eq!(anchor.as_deref(), Some("work"));
        let mut applies = std::collections::BTreeMap::new();
        applies.insert(
            "files_sync.enabled".to_owned(),
            taskboard_ui_slint::requests::ApplySemantics::on_restart("boot spawn"),
        );
        let _ = reply.send(Ok(taskboard_ui_slint::requests::SettingsSnapshot {
            files_sync_enabled: true,
            files_sync_poll_secs: None,
            files_sync_anchor: Some("work".into()),
            applies,
            ..taskboard_ui_slint::requests::SettingsSnapshot::default()
        }));
        harness.handle.drain_setting_replies();
        assert!(files().files_on, "the reply's value landed");
        assert!(files().files_restart, "the restart fact renders");
    });
}

/// Round-6 D-6.6/D-6.8 phase 1 — the Files row rides EVERY Nextcloud
/// account card (a standalone card carries none), `files_on` is the
/// per-card truth (enabled ∧ this card holds the resolved anchor —
/// exactly one card renders On), and the Deck rows' backend word is
/// backend-aware ("Deck" vs the bare name).
#[test]
fn the_files_row_rides_every_nextcloud_card_with_per_card_truth() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let settings = UiSettings {
        connectors: vec![
            identity_row("work", "https://a.example", "alice"),
            standalone_row("local", "https://b.example", "bob"),
            identity_row("home", "https://c.example", "carol"),
        ],
        general: taskboard_ui_slint::requests::SettingsSnapshot {
            files_sync_enabled: true,
            files_sync_poll_secs: None,
            files_sync_anchor: Some("work".into()),
            ..taskboard_ui_slint::requests::SettingsSnapshot::default()
        },
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let all = items(&*harness);
        let files_rows: Vec<_> = all
            .iter()
            .enumerate()
            .filter(|(_, item)| item.kind == K::Files)
            .collect();
        assert_eq!(
            files_rows.len(),
            2,
            "two Nextcloud cards, two Files rows; the standalone card carries none"
        );
        assert!(files_rows[0].1.files_on, "the anchor's card renders On");
        assert!(!files_rows[1].1.files_on, "the other card renders Off");
        let deck_words: Vec<_> = all
            .iter()
            .filter(|item| item.kind == K::Deck)
            .map(|item| item.backend_word.to_string())
            .collect();
        assert_eq!(
            deck_words,
            vec!["Deck".to_owned(), String::new(), "Deck".to_owned()],
            "the backend word is app-supplied per connector"
        );
    });
}

/// Round-6 D-6.6 — the pick seam: On a non-anchor card re-anchors to
/// it (the request carries the intended anchor), On the anchor card
/// or any Off leaves the anchor key untouched; a pinned env key
/// absorbs the pick.
#[test]
fn the_files_pick_reanchors_only_when_turning_on_a_non_anchor_card() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let settings = UiSettings {
        connectors: vec![
            identity_row("work", "https://a.example", "alice"),
            identity_row("home", "https://c.example", "carol"),
        ],
        general: taskboard_ui_slint::requests::SettingsSnapshot {
            files_sync_enabled: true,
            files_sync_poll_secs: None,
            files_sync_anchor: Some("work".into()),
            ..taskboard_ui_slint::requests::SettingsSnapshot::default()
        },
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(AppState::default(), settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let files_indices = || -> Vec<usize> {
            items(&*harness)
                .iter()
                .enumerate()
                .filter(|(_, item)| item.kind == K::Files)
                .map(|(index, _)| index)
                .collect()
        };
        let drained = |h: &mut Harness| {
            let mut requests = h.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetFilesSyncEnabled {
                enabled,
                anchor,
                ..
            } = requests.remove(0)
            else {
                panic!("the pick routes SetFilesSyncEnabled");
            };
            // Dropping the reply half settles the pending machine
            // (a dropped reply is a typed failure, not a wedge) —
            // the next pick must not be absorbed as busy.
            drop(requests);
            h.handle.drain_setting_replies();
            (enabled, anchor)
        };

        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
        let (home_pick, work_pick) = (files_indices()[1] as i32, files_indices()[0] as i32);
        harness
            .handle
            .window()
            .invoke_settings_files_picked(home_pick, 0);
        let (enabled, anchor) = drained(&mut *harness);
        assert!(enabled);
        assert_eq!(
            anchor.as_deref(),
            Some("home"),
            "On a non-anchor card re-anchors to it"
        );

        harness
            .handle
            .window()
            .invoke_settings_files_picked(work_pick, 0);
        let (enabled, anchor) = drained(&mut *harness);
        assert!(enabled);
        assert_eq!(anchor, None, "On the anchor card the anchor is untouched");

        harness
            .handle
            .window()
            .invoke_settings_files_picked(home_pick, 1);
        let (enabled, anchor) = drained(&mut *harness);
        assert!(!enabled);
        assert_eq!(anchor, None, "any Off leaves the anchor untouched");
    });
}

/// The D7 session (round-5 chunk 8 acceptance) over the fake lane and
/// engine: sign in (the reply's derived connector renders as a card
/// with its Deck row) → Refresh → rows render → bind an unbound local
/// board explicitly → the binding lands in the state and the row
/// renders it.
#[test]
fn the_account_session_signs_in_lists_and_binds() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", None);
    support::harness::run_journey_with_settings(
        state.clone(),
        UiSettings::default(),
        move |harness| {
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&*harness, no_rows);
            let window = harness.handle.window();
            assert!(items(&*harness).is_empty(), "no accounts yet");

            window.invoke_settings_field_edited(1, "https://c.example".into());
            window.invoke_settings_field_edited(2, "alice".into());
            window.invoke_settings_field_edited(3, "pw".into());
            window.invoke_settings_save_clicked(
                "https://c.example".into(),
                "alice".into(),
                "pw".into(),
            );
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SaveConnection { profile, reply } =
                requests.remove(0)
            else {
                panic!("sign in routes SaveConnection");
            };
            assert!(profile.name.is_empty(), "the app derives the name");
            let derived = identity_row("c-example-alice", "https://c.example", "alice");
            let _ = reply.send(Ok(ConnectionsSnapshot {
                boards: Vec::new(),
                connectors: vec![derived],
            }));
            harness.handle.drain_setting_replies();
            item_at(&*harness, K::Account, "alice @ https://c.example");
            item_at(&*harness, K::Deck, "c-example-alice");

            refresh_with(&*harness, "c-example-alice", vec![remote_row(42, "team")]);
            let row = item_at(&*harness, K::Remote, "team");
            window.invoke_settings_remote_bind_picked(row, 0);
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::AttachConnector {
                board,
                connector,
                remote,
                reply,
            } = requests.remove(0)
            else {
                panic!("the pick routes AttachConnector");
            };
            assert_eq!(board.as_uuid(), home);
            assert_eq!(
                (connector.as_str(), remote),
                ("c-example-alice", taskboard_domain::RemoteBoardId::deck(42))
            );

            // The app half's BindBoard lands in the state.
            let mut next = AppState::default();
            state_board(&mut next, home, "home", Some("c-example-alice"));
            next.boards
                .get_mut(&taskboard_domain::BoardId::from_uuid(home))
                .and_then(|b| b.remote.as_mut())
                .expect("bound")
                .board = taskboard_domain::RemoteBoardId::deck(42);
            harness.engine.replace_state(next, &harness.handle);
            let _ = reply.send(Ok(ConnectionsSnapshot {
                boards: vec![taskboard_ui_slint::requests::BoardInfo {
                    id: home,
                    name: "home".into(),
                    bound_connector: Some("c-example-alice".into()),
                    bound_channel: Some(taskboard_ui_slint::requests::BoardChannel::Deck),
                }],
                connectors: vec![identity_row(
                    "c-example-alice",
                    "https://c.example",
                    "alice",
                )],
            }));
            harness.handle.drain_setting_replies();
            let item = &items(&*harness)
                [usize::try_from(item_at(&*harness, K::Remote, "team")).expect("fits")];
            assert!(item.bound, "the binding renders from the state");
            assert_eq!(item.detail, "home");
            assert!(
                options(&*harness).is_empty(),
                "the bound board left the options"
            );
        },
    );
}

/// J5 — the save click-through (r2 D34, F21): every Save click reacts.
/// An invalid draft lands a typed Rejected with non-empty status text
/// and an empty lane; a valid-but-pending click lands Rejected with
/// the lane untouched; a valid idle click routes (covered by the
/// save-ceremony journey, unchanged).
#[test]
fn every_save_click_produces_a_visible_reaction_and_the_lane_stays_clean() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let model = || window.global::<taskboard_ui_slint::SettingsModel>();

        // Invalid draft (a bad server URL): the click fires
        // *through* the disabled button and the refusal is visible.
        window.invoke_settings_save_clicked("not a url".into(), "alice".into(), "pw".into());
        assert!(harness.drain_requests().is_empty(), "no request routed");
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Rejected,
            "the invalid-draft refusal is visible"
        );
        assert!(
            !model().get_status_text().is_empty(),
            "the status line carries the mapped sentence"
        );

        // Valid draft, but a click while pending: visible
        // Rejected, lane untouched.
        window.invoke_settings_field_edited(1, "https://c.example".into());
        window.invoke_settings_field_edited(2, "alice".into());
        window.invoke_settings_field_edited(3, "pw".into());
        window.invoke_settings_save_clicked(
            "https://c.example".into(),
            "alice".into(),
            "pw".into(),
        );
        assert_eq!(harness.drain_requests().len(), 1, "the idle click routed");
        window.invoke_settings_save_clicked(
            "https://c.example".into(),
            "alice".into(),
            "pw".into(),
        );
        assert!(
            harness.drain_requests().is_empty(),
            "the pending click routed nothing"
        );
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Rejected,
            "the busy-click refusal is visible"
        );
    });
}
