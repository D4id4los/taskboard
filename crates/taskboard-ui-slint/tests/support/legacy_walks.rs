// SPDX-License-Identifier: AGPL-3.0-only

//! The wave-1 legacy surfaces' shared capture staging (Decision 26.11,
//! #1879): the walk-ins, the settings `UiSettings` fixtures (the
//! quiet connector mint and the #2017 divergence composition), the
//! settings request-lane dance, and the alarm-window head as ONE
//! definition consumed by both golden binaries — the journeys'
//! `golden_visuals` (the pixel half, gap compare-or-regen tail) and
//! the atlas' `legacy_remount` (the geometry half,
//! `verify_sidecar_against_capture` tail). Extracted from the
//! near-verbatim member copies after the `SonarCloud` new-code
//! duplication gate flagged them (19% > 3%): the walk-ins, typed
//! preconditions, fixture mints and dance were byte-equal between the
//! two tiers, and only the tails genuinely differ (the chunk-11 plan
//! D3's pixel-ownership law).
//!
//! Naming law: no fn here starts with `capture_` — that prefix is
//! the atlas settle table's bijective subject
//! (`settle_hooks.rs` / the structural guard), and these are staging
//! helpers, not capture jobs.

use crate::support::driver::{JourneyDriver as _, SlintDriver};
use crate::support::fixture;
use slint::ComponentHandle as _;
use slint::Model as _;
use taskboard_ui_slint::UiHandle;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::View;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::Stroke;

/// The search-palette capture's typed query (the journeys' idiom,
/// the staging both tiers share).
const PALETTE_QUERY: &str = "task";

/// The alarm window's content-sized stem width: the legacy capture's
/// mid breakpoint (capture parameter 1000) leaves the window at its
/// default realized width — 351 px, not the 1000 axis (the #1390
/// law). A cell at this width must NOT force the window size; the
/// sibling breakpoint cells do.
pub const ALARM_CONTENT_WIDTH: u32 = 351;

/// The alarm window's forced height (the legacy capture's breakpoint
/// staging; the committed PNGs and manifest rows record 64).
pub const ALARM_FORCED_HEIGHT: f32 = 64.0;

/// The two-tier action-menu walk-in (the journeys' idiom): open the
/// app menu, walk the cursor to the FIRST submenu-parent row (its
/// index is runtime data), invoke it, and gate on the typed
/// preconditions — the second tier open, the submenu model mounted.
pub fn open_action_menu_tier(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::AppMenu);
    driver.advance_time(0);
    // Walk the cursor to the first submenu-parent row
    // (the journeys' two-tier idiom), then invoke it.
    let entries = handle
        .window()
        .global::<taskboard_ui_slint::KeyboardState>()
        .get_menu_entries();
    let parent = (0..entries.row_count())
        .find(|i| entries.row_data(*i).is_some_and(|row| row.submenu))
        .expect("the root page carries a submenu parent");
    for _ in 0..parent {
        handle.dispatch_action(ActionId::MenuNext);
    }
    handle.dispatch_action(ActionId::MenuInvoke);
    driver.advance_time(0);
    let keyboard = handle
        .window()
        .global::<taskboard_ui_slint::KeyboardState>();
    assert!(
        keyboard.get_menu_open() && keyboard.get_menu_active_group() >= 0,
        "typed precondition: the menu's second tier is open"
    );
    assert!(
        keyboard.get_menu_submenu_entries().row_count() > 0,
        "typed precondition: the submenu model is mounted"
    );
}

/// The search-palette walk-in (the journeys' idiom): open the
/// palette, type [`PALETTE_QUERY`] through the `press_stroke` seam,
/// and gate on the typed preconditions — the palette open with the
/// roster hits mounted.
pub fn open_search_palette(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::PaletteSearch);
    driver.advance_time(0);
    assert!(
        handle.window().get_palette_open(),
        "typed precondition: the palette is open"
    );
    for ch in PALETTE_QUERY.chars() {
        driver.press_stroke(Stroke {
            key: ch,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
        });
    }
    driver.advance_time(0);
    assert!(
        handle.window().get_palette_model().row_count() > 0,
        "typed precondition: the query hits the roster"
    );
}

/// The settings captures' fixture mint: the enriched golden state
/// with the first live board bound to a Deck remote (the hermetic
/// bound account — the connection card's populated shape and the
/// cascade fold's affected set alike).
#[must_use]
pub fn bound_deck_enriched_state() -> taskboard_domain::AppState {
    let (_fx, mut state) = fixture::golden_state_enriched_at(fixture::PINNED_NOW);
    let bound = state
        .boards
        .values_mut()
        .find(|board| !board.deleted && !board.archived)
        .expect("a live board");
    bound.remote = Some(taskboard_domain::RemoteBoardBinding {
        board: taskboard_domain::RemoteBoardId::deck(900),
        connector: taskboard_domain::ConnectorId::from("nextcloud"),
    });
    state
}

/// The settings captures' `UiSettings`: the pinned render clock plus
/// the two connector infos the connection cards render.
#[must_use]
pub fn connector_settings() -> UiSettings {
    UiSettings {
        clock: Some(fixture::PINNED_NOW),
        connectors: connector_rows(),
        ..UiSettings::default()
    }
}

/// The connector roster the settings connection cards render (the
/// hermetic nextcloud + legacy pair; a private helper so the
/// assembly is one definition rather than an inline literal that
/// other suites' staging could be read against).
#[must_use]
fn connector_rows() -> Vec<taskboard_ui_slint::requests::ConnectorInfo> {
    ["nextcloud", "legacy"]
        .into_iter()
        .map(|name| taskboard_ui_slint::requests::ConnectorInfo {
            name: name.into(),
            server_url: format!("https://{name}.example"),
            username: "alice".into(),
            backend: taskboard_ui_slint::requests::ConnectorBackend::Nextcloud,
        })
        .collect()
}

/// The settings captures' divergence `general` snapshot (the #701 UI
/// chunk, D-c11): the mockup §3.1 composition mapped onto real keys —
/// `reminders_enabled` both-present/differing (fleet "true" over the
/// local "false"), `day_start_time` both-present/differing (fleet
/// "08:30" over the local "00:00"), `due_soon_days` both-present
/// converged (quiet), and `focus_timing` roaming-only → banner count
/// 2, one sync-active badge, two warning badges + Adopt picks. Both
/// caption halves carry the one producer's Decision-56 display forms;
/// the local literals are exactly what the snapshot's echoed defaults
/// minted pre-#2036, so the corpus renders pixel-identically. The
/// render clock stays the caller's frozen pin (the clock discipline;
/// the goldens embed clock-derived text).
#[must_use]
pub fn divergence_general() -> taskboard_ui_slint::requests::SettingsSnapshot {
    use taskboard_domain::RoamingPosture;
    use taskboard_ui_slint::requests::{RoamingDivergence, SettingsSnapshot};
    let divergence = |posture, fleet: &str, local: &str| RoamingDivergence {
        posture,
        fleet_value: fleet.to_owned(),
        local_value: local.to_owned(),
    };
    SettingsSnapshot {
        roaming: [
            (
                "reminders_enabled",
                RoamingPosture::BothPresent { differs: true },
                "true",
                "false",
            ),
            (
                "day_start_time",
                RoamingPosture::BothPresent { differs: true },
                "08:30",
                "00:00",
            ),
            (
                "due_soon_days",
                RoamingPosture::BothPresent { differs: false },
                "1",
                "1",
            ),
            // The fleet literal carries the one producer's Decision-42
            // human form (roam_value_display); roaming-only renders the
            // fleet badge only, so neither literal is ever painted.
            (
                "focus_timing",
                RoamingPosture::RoamingOnly,
                "25 / 5 / 15 minutes every 4 blocks",
                "25 / 5 / 15 minutes every 4 blocks",
            ),
        ]
        .into_iter()
        .map(|(name, posture, fleet, local)| (name.to_owned(), divergence(posture, fleet, local)))
        .collect(),
        ..SettingsSnapshot::default()
    }
}

/// The settings captures' divergence `UiSettings` (the D-c11 fixture):
/// the connector staging's pinned render clock + roster with the roam
/// rows' posture furniture + the banner mounted, at the caller's
/// scale axis. The ONE definition both golden binaries compose — the
/// journeys' pixel capture and the atlas remount's settings cells
/// (#2017): a settings frame mounted without it reproduces the
/// pre-divergence view and drifts from the committed corpus.
#[must_use]
pub fn settings_divergence_ui(scale: taskboard_ui_slint::UiScale) -> UiSettings {
    UiSettings {
        general: divergence_general(),
        ..UiSettings {
            scale,
            ..connector_settings()
        }
    }
}

/// The mount's auto-listing drain: every queued auto-list answered
/// empty. The dance's opening half, and the cascade-overlay capture's
/// whole lane share (its staging diverges after the settings view
/// opens — the arm is its own subject).
pub fn drain_mount_auto_listings(
    requests_rx: &mut tokio::sync::mpsc::Receiver<taskboard_ui_slint::requests::UiRequest>,
) {
    while let Ok(request) = requests_rx.try_recv() {
        let taskboard_ui_slint::requests::UiRequest::ListRemoteBoards { reply, .. } = request
        else {
            panic!("the mount routed only auto-lists");
        };
        reply.send(Ok(Vec::new())).expect("the reply lane is alive");
    }
}

/// The settings request-lane dance (the component journeys'
/// `settings_fixture` shape): the mount's auto-listings answered
/// empty and drained, the settings view opened and gated on its typed
/// precondition, then the Deck connector's refresh answered with one
/// bound + one free remote row and the replies drained. The caller
/// owns the mount and the lane's halves (the two binaries stage
/// different plumbing around the same protocol) and passes the
/// receiving half in; the dispatch → advance → assert order is the
/// journeys' walk shape and is load-bearing.
pub fn settings_request_dance(
    driver: &mut SlintDriver,
    handle: &UiHandle,
    requests_rx: &mut tokio::sync::mpsc::Receiver<taskboard_ui_slint::requests::UiRequest>,
) {
    drain_mount_auto_listings(requests_rx);
    handle.drain_auto_listings();
    handle.dispatch_action(ActionId::AppSettings);
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_current_view(),
        View::Settings,
        "typed precondition: the settings view is mounted"
    );
    // The Deck connector's refresh, answered with one bound and one
    // free remote row (the connection card's populated state).
    let items = handle
        .window()
        .global::<taskboard_ui_slint::SettingsModel>()
        .get_connection_items();
    let deck = (0..items.row_count())
        .find(|&i| {
            items.row_data(i).is_some_and(|item| {
                item.kind == taskboard_ui_slint::ConnectionItemKind::Deck
                    && item.title == "nextcloud"
            })
        })
        .expect("the connector's Deck row renders");
    handle
        .window()
        .invoke_settings_refresh_clicked(i32::try_from(deck).expect("the row index fits"));
    let Ok(taskboard_ui_slint::requests::UiRequest::ListRemoteBoards { reply, .. }) =
        requests_rx.try_recv()
    else {
        panic!("the refresh routed a listing");
    };
    let remote_rows = [("server board", 900_u64)]
        .into_iter()
        .map(|(title, id)| taskboard_ui_slint::requests::RemoteBoardRow {
            remote_id: taskboard_domain::RemoteBoardId::deck(id),
            title: title.to_owned(),
        })
        .collect();
    reply
        .send(Ok(remote_rows))
        .expect("the reply lane is alive");
    handle.drain_setting_replies();
    driver.advance_time(0);
}

/// The settings rest posture's dance (#2032, Decision 53 option a):
/// the settings-visit staging with NOTHING in flight — the mount's
/// auto-listings answered empty and drained, the settings view opened
/// and gated on its typed precondition, then every request the visit
/// itself queues answered empty and drained. No refresh click: nothing
/// ever enters the `pending` machine (the auto-list lane never sets
/// it), so `busy` stays false and the view's normal `TextButton`s render
/// ENABLED — the posture the enabled-buttons golden pins. Contrast
/// [`settings_request_dance`], whose refresh click parks `pending` and
/// disables them into the snapshot. The caller owns the mount and the
/// lane's halves, and asserts the typed preconditions at the capture
/// site (the D-3 law keeps them visible where the snapshot is taken).
pub fn settings_rest_dance(
    driver: &mut SlintDriver,
    handle: &UiHandle,
    requests_rx: &mut tokio::sync::mpsc::Receiver<taskboard_ui_slint::requests::UiRequest>,
) {
    drain_mount_auto_listings(requests_rx);
    handle.drain_auto_listings();
    handle.dispatch_action(ActionId::AppSettings);
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_current_view(),
        View::Settings,
        "typed precondition: the settings view is mounted"
    );
    // The settings visit's own auto-list requests: the same
    // answer-empty drain as the mount's (one definition — the shared
    // helper's law), then the drain pass and a delivery tick.
    drain_mount_auto_listings(requests_rx);
    handle.drain_auto_listings();
    driver.advance_time(0);
}

/// The alarm-window capture's fixture mint: the enriched state plus
/// one Alarm-rung alarm ("tea is ready") delivered 30 minutes before
/// the pin (the presentation filter's awaiting set).
#[must_use]
pub fn alarm_board_state() -> taskboard_domain::AppState {
    let mut state = fixture::golden_state_enriched_at(fixture::PINNED_NOW).1;
    let fired = fixture::PINNED_NOW - chrono::TimeDelta::try_minutes(30).expect("30 minutes");
    // The Alarm insistence rung: the alarm window's rows are
    // the alarm-insistent awaiting set (the presentation
    // filter), so the fixture mints through the rung variant.
    let alarm = fixture::add_alarm_with_rung(
        &mut state,
        "tea is ready",
        fired,
        taskboard_domain::Insistence::Alarm,
    );
    fixture::deliver_alarm(&mut state, alarm, fired);
    state
}

/// The task-rule alarm-window capture's fixture mint (Decision 26.5,
/// #1893): the tea-alarm roster plus one Alarm-insistent explicit
/// rule on a fresh open task, delivered 45 minutes before the pin —
/// the MIXED roster (one task-anchored row, one alarm-anchored row)
/// the new cell stages. The fold's canonical `(occurrence, reminder)`
/// order puts the task row (the older firing) first.
#[must_use]
pub fn alarm_task_rule_board_state() -> taskboard_domain::AppState {
    let (fx, mut state) = fixture::golden_state_enriched_at(fixture::PINNED_NOW);
    let watched = fixture::add_open_task(&mut state, fx.stack_a, "oil change", 2);
    let due = fixture::PINNED_NOW - chrono::TimeDelta::try_minutes(45).expect("45 minutes");
    fixture::deliver_alarm_insistent_task_notification(&mut state, watched, due);
    let fired = fixture::PINNED_NOW - chrono::TimeDelta::try_minutes(30).expect("30 minutes");
    let alarm = fixture::add_alarm_with_rung(
        &mut state,
        "tea is ready",
        fired,
        taskboard_domain::Insistence::Alarm,
    );
    fixture::deliver_alarm(&mut state, alarm, fired);
    state
}

/// The alarm-window head (the lazily mounted second window): compute
/// the awaiting rows from `state` (gated on the typed precondition —
/// non-empty), instantiate the window, mount the row models with the
/// pinned clock's elapsed phrases, and show it. The caller stages the
/// font-registration mount BEFORE this (the app window's mount
/// registers the bundled fonts the phrases render with) and owns the
/// tail (the snapshot, the compare-or-regen, the sidecar identity).
pub fn stage_alarm_window(state: &taskboard_domain::AppState) -> taskboard_ui_slint::AlarmWindow {
    let defaults = state.settings.reminder_defaults();
    let calendar = state
        .settings
        .day_calendar(taskboard_ui_slint::UiSettings::default().boot_offset);
    let alarm_rows = taskboard_ui_slint::presentation::alarm_window_rows(
        state,
        &defaults,
        calendar,
        fixture::PINNED_NOW,
    );
    assert!(
        !alarm_rows.is_empty(),
        "typed precondition: the alarm has an awaiting row"
    );
    let window = taskboard_ui_slint::AlarmWindow::new()
        .expect("the alarm window instantiates on the testing backend");
    let model: Vec<taskboard_ui_slint::AlarmRowModel> = alarm_rows
        .iter()
        .map(|row| taskboard_ui_slint::AlarmRowModel {
            title: row.title.clone().into(),
            phrase: taskboard_ui_slint::presentation::notification_phrase(
                row.occurrence,
                fixture::PINNED_NOW,
            )
            .into(),
            task_anchored: row.task.is_some(),
        })
        .collect();
    window.set_rows(slint::ModelRc::new(slint::VecModel::from(model)));
    window.show().expect("show on the testing platform");
    window
}

/// The breakpoint staging's window push: force the alarm window's
/// logical size to `width` × [`ALARM_FORCED_HEIGHT`] with the same
/// rows. The content-sized cell never calls this — its realized
/// default IS the stem (the #1390 law). The `u16` round-trip is the
/// logical-size API's exactness pin: the breakpoint axes fit, and
/// u16→f32 is exact.
pub fn force_alarm_window_size(window: &taskboard_ui_slint::AlarmWindow, width: u32) {
    window.window().set_size(slint::LogicalSize::new(
        f32::from(u16::try_from(width).expect("width fits u16")),
        ALARM_FORCED_HEIGHT,
    ));
}
