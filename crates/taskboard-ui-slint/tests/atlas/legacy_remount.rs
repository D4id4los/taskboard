// SPDX-License-Identifier: AGPL-3.0-only

//! The wave-1 legacy remount (Decision 26.11, #1879): the seven
//! highest-value legacy golden families re-mounted in the atlas
//! binary at their committed stems, so every committed PNG of the
//! ruling's named set gains its `.geometry.toml` geometry sidecar and
//! the analyzer's geometry invariants (the C1 host-edge re-grade,
//! G1/G2/G3) report over the legacy corpus's most-used surfaces for
//! the first time.
//!
//! Pixel ownership does not move (the chunk-11 plan D3): the legacy
//! corpus binary (`golden_visuals`) keeps capturing and comparing
//! these PNGs; this member adds the geometry half and pixel-compares
//! the same frames on every atlas run. The comparator plus
//! `verify_sidecar_against_capture`'s byte-identity make any drift —
//! a re-baselined frame the sidecars do not describe — fail loudly.
//!
//! The staging law (the chunk-11 plan D1): the three surfaces whose
//! walk-in is a static action chain ride the shared `per_cell_capture`
//! verbatim; the four whose frame needs runtime data (the menu walk's
//! found parent index), the typed keystroke seam (the palette query),
//! a custom `UiSettings` + request lane (the settings dance), or a
//! second-window head (the alarm window) run custom heads in the
//! catalogue's style and reuse the shared tail
//! (`write_cell` / `assert_cell_matches_committed` /
//! `verify_sidecar_against_capture`). Every cell settles trivially —
//! none of the seven runs an extent-report pipeline — and the settle
//! table carries each capture fn (the §2.6 bijection law).
//!
//! Fixture sharing (the chunk-11 plan D2 — no duplicated fixture
//! source): the review-walk state constructor is `fixture::
//! walk_golden_state` (moved to the shared fixture module; the journey
//! binary consumes the same definition), and the alarm fixture is a
//! composition of existing `fixture::` constructors. The settings
//! bound-Deck mint below is the one named in-member copy — its source
//! is inline in the legacy capture, and extracting it would churn the
//! legacy binary for no behaviour gain. The capture frames themselves
//! are re-declared here as the remount's own work (the walk-in IS the
//! fixture staging, not a fixture constructor).

use std::sync::Arc;

use arc_swap::ArcSwap;
use slint::ComponentHandle as _;
use slint::Model as _;
use taskboard_ui_slint::UiHandle;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::View;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::Stroke;

use crate::common::{self, Cell, SurfaceMeta};
use crate::settle_hooks::SettleHook::Trivial;
use crate::support;
use crate::support::driver::{JourneyDriver as _, SlintDriver};
use crate::support::fixture;
use crate::support::golden_compare::Rgba8Image;

/// The manifest `state` strings — the committed rows' provenance,
/// verbatim (`tests/goldens/manifest.toml`), so a regen of a remount
/// cell re-renders its manifest row byte-identically (the write path
/// never runs in this chunk, but the law holds anyway).
const CAPTURE_OVERLAY_STATE: &str = "capture overlay open over the board";
const PLAN_NEXT_DAY_STATE: &str = "plan-next-day view; pool + placement boxes";
const REVIEW_WALK_STATE: &str = "review walk overlay; guidance + inbox stage rows";
const ACTION_MENU_STATE: &str = "action menu; root panel + invoked group page";
const SEARCH_PALETTE_STATE: &str = "search palette open; typed query with roster hits";
const SETTINGS_STATE: &str = "settings view; connection cards + board roster rows";
const ALARM_WINDOW_STATE: &str = "alarm window; awaiting rows with elapsed phrases";

/// The manifest `fixture` strings, verbatim (the rows' provenance).
const ENRICHED_FIXTURE: &str = "golden_state_enriched_at(PINNED_NOW)";
const REVIEW_WALK_FIXTURE: &str =
    "golden_state_at + cleared pin + Inbox board + carry-scheduled task0";
const SETTINGS_FIXTURE: &str = "golden_state_enriched_at + bound Deck connection";
const ALARM_WINDOW_FIXTURE: &str = "golden_state_enriched_at + add_alarm/deliver_alarm";

/// The alarm window's content-sized stem width: the legacy capture's
/// mid breakpoint (capture parameter 1000) leaves the window at its
/// default realized width — 351 px, not the 1000 axis (the #1390 law,
/// `golden_visuals.rs:2789-2793`). A cell at this width must NOT force
/// the window size; the sibling breakpoint cells do.
const ALARM_CONTENT_WIDTH: u32 = 351;
/// The alarm window's forced height (the legacy capture's breakpoint
/// staging; the committed PNGs and manifest rows record 64).
const ALARM_FORCED_HEIGHT: f32 = 64.0;

/// The remount cell rows mint through a macro (the atlas cell-table
/// precedent: `task_view_cells!`/`tier_s_cells!`): one row per
/// committed stem, the axes explicit — never a nested loop.
macro_rules! remount_cells {
    ($(($name:literal, $width:literal, $height:literal, $state:expr)),* $(,)?) => {
        &[$(
            common::cell($name, 1.0, $width, $height, Trivial, $state),
        )*]
    };
}

/// capture-overlay — the quick-capture modal over the scrim at the
/// three committed breakpoints.
pub(super) const CAPTURE_OVERLAY_CELLS: &[Cell] = remount_cells![
    ("capture-overlay-1.0-600", 600, 900, CAPTURE_OVERLAY_STATE),
    ("capture-overlay-1.0-1000", 1000, 900, CAPTURE_OVERLAY_STATE),
    ("capture-overlay-1.0-1500", 1500, 900, CAPTURE_OVERLAY_STATE),
];

/// plan-next-day — the pool + placement view at the three committed
/// breakpoints.
pub(super) const PLAN_NEXT_DAY_CELLS: &[Cell] = remount_cells![
    ("plan-next-day-1.0-600", 600, 900, PLAN_NEXT_DAY_STATE),
    ("plan-next-day-1.0-1000", 1000, 900, PLAN_NEXT_DAY_STATE),
    ("plan-next-day-1.0-1500", 1500, 900, PLAN_NEXT_DAY_STATE),
];

/// review-walk — the guided overlay over the deliberate-due fixture at
/// the three committed breakpoints.
pub(super) const REVIEW_WALK_CELLS: &[Cell] = remount_cells![
    ("review-walk-1.0-600", 600, 900, REVIEW_WALK_STATE),
    ("review-walk-1.0-1000", 1000, 900, REVIEW_WALK_STATE),
    ("review-walk-1.0-1500", 1500, 900, REVIEW_WALK_STATE),
];

/// action-menu — the two-tier menu at the three committed breakpoints.
pub(super) const ACTION_MENU_CELLS: &[Cell] = remount_cells![
    ("action-menu-1.0-600", 600, 900, ACTION_MENU_STATE),
    ("action-menu-1.0-1000", 1000, 900, ACTION_MENU_STATE),
    ("action-menu-1.0-1500", 1500, 900, ACTION_MENU_STATE),
];

/// search-palette — the typed-query palette at the three committed
/// breakpoints.
pub(super) const SEARCH_PALETTE_CELLS: &[Cell] = remount_cells![
    ("search-palette-1.0-600", 600, 900, SEARCH_PALETTE_STATE),
    ("search-palette-1.0-1000", 1000, 900, SEARCH_PALETTE_STATE),
    ("search-palette-1.0-1500", 1500, 900, SEARCH_PALETTE_STATE),
];

/// settings — the populated settings view at the three committed
/// breakpoints.
pub(super) const SETTINGS_CELLS: &[Cell] = remount_cells![
    ("settings-1.0-600", 600, 900, SETTINGS_STATE),
    ("settings-1.0-1000", 1000, 900, SETTINGS_STATE),
    ("settings-1.0-1500", 1500, 900, SETTINGS_STATE),
];

/// alarm-window — the second window at its three committed stems: the
/// content-sized default (351×64) and the two widened breakpoints.
pub(super) const ALARM_WINDOW_CELLS: &[Cell] = remount_cells![
    ("alarm-window-1.0-351", 351, 64, ALARM_WINDOW_STATE),
    ("alarm-window-1.0-600", 600, 64, ALARM_WINDOW_STATE),
    ("alarm-window-1.0-1500", 1500, 64, ALARM_WINDOW_STATE),
];

// ---- The three shared-pipeline surfaces -----------------------------

/// Typed precondition (the D-3 law): the capture overlay is open.
fn verify_capture_overlay_open(handle: &UiHandle) {
    assert!(
        handle.window().get_capture_open(),
        "the capture-overlay walk-in opens the quick-capture overlay"
    );
}

/// Typed precondition: the walk-in lands on the plan view.
fn verify_plan_view(handle: &UiHandle) {
    assert_eq!(
        handle.window().get_current_view(),
        View::PlanNextDay,
        "the plan-next-day walk-in lands on the plan view"
    );
}

/// Typed precondition: the review walk overlay is open.
fn verify_review_walk_open(handle: &UiHandle) {
    assert!(
        handle.window().get_walk_model().open,
        "the review walk-in opens the walk overlay"
    );
}

const CAPTURE_OVERLAY_META: SurfaceMeta = SurfaceMeta {
    fixture: ENRICHED_FIXTURE,
    escape: &[ActionId::CaptureQuick],
    mount: common::mount_enriched_board,
    verify: verify_capture_overlay_open,
};

const PLAN_NEXT_DAY_META: SurfaceMeta = SurfaceMeta {
    fixture: ENRICHED_FIXTURE,
    escape: &[ActionId::ViewPlanNextDay],
    mount: common::mount_enriched_board,
    verify: verify_plan_view,
};

const REVIEW_WALK_META: SurfaceMeta = SurfaceMeta {
    fixture: REVIEW_WALK_FIXTURE,
    escape: &[ActionId::ReviewOpen],
    mount: fixture::walk_golden_state,
    verify: verify_review_walk_open,
};

/// The capture-overlay remount cells hold (the settle table's subject:
/// the trivial settle).
#[test]
fn the_capture_overlay_remount_cells_hold() {
    common::run_capture_job(capture_capture_overlay_cells);
}

/// The plan-next-day remount cells hold.
#[test]
fn the_plan_next_day_remount_cells_hold() {
    common::run_capture_job(capture_plan_next_day_cells);
}

/// The review-walk remount cells hold.
#[test]
fn the_review_walk_remount_cells_hold() {
    common::run_capture_job(capture_review_walk_cells);
}

/// The capture-overlay surface's capture job.
fn capture_capture_overlay_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in CAPTURE_OVERLAY_CELLS {
        common::per_cell_capture(driver, cell, &CAPTURE_OVERLAY_META, capture_date, regen);
    }
}

/// The plan-next-day surface's capture job.
fn capture_plan_next_day_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in PLAN_NEXT_DAY_CELLS {
        common::per_cell_capture(driver, cell, &PLAN_NEXT_DAY_META, capture_date, regen);
    }
}

/// The review-walk surface's capture job.
fn capture_review_walk_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in REVIEW_WALK_CELLS {
        common::per_cell_capture(driver, cell, &REVIEW_WALK_META, capture_date, regen);
    }
}

// ---- The custom heads (the catalogue's shape) -----------------------

/// The custom `AppWindow` heads' shared mount: the enriched board under
/// the clock-pinned capture settings, bound to the driver.
fn mount_remount_board(driver: &mut SlintDriver) -> UiHandle {
    let state = Arc::new(ArcSwap::from_pointee(common::mount_enriched_board()));
    let (commands, _engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&state));
    let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
    let handle = taskboard_ui_slint::mount(
        state,
        common::dummy_signals(),
        common::dummy_system(),
        commands,
        requests_tx,
        common::scale_settings(1.0),
        support::health::detached_health(),
        support::health::detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    driver.bind(&handle);
    handle
}

/// The custom heads' shared tail (the catalogue's shape — one
/// definition): window push, settle, the renderer-presence assert,
/// the dump on the SAME settled frame, compare-or-regen, sidecar
/// byte-identity.
fn finish_remount_cell(
    driver: &mut SlintDriver,
    handle: &UiHandle,
    cell: &Cell,
    fixture_name: &str,
    capture_date: &str,
    regen: bool,
) {
    driver.set_window_size(cell.width, cell.height);
    crate::settle_hooks::settle(driver, handle, cell.hook);
    let snapshot = driver.snapshot();
    assert_eq!(
        (snapshot.width, snapshot.height),
        (cell.width, cell.height),
        "renderer-presence contract at {}: the headless software renderer \
         must capture the exact window size",
        cell.name
    );
    let rows = support::atlas_dump::dump_sorted(handle.window());
    let png = common::goldens_dir().join(format!("{}.png", cell.name));
    if regen {
        common::write_cell(&png, cell, fixture_name, &rows, &snapshot, capture_date);
        return;
    }
    common::assert_cell_matches_committed(&png, &snapshot);
    common::verify_sidecar_against_capture(cell, &rows);
}

/// The action-menu remount cells hold (the settle table's subject: the
/// trivial settle).
#[test]
fn the_action_menu_remount_cells_hold() {
    common::run_capture_job(capture_action_menu_cells);
}

/// The search-palette remount cells hold.
#[test]
fn the_search_palette_remount_cells_hold() {
    common::run_capture_job(capture_search_palette_cells);
}

/// The settings remount cells hold.
#[test]
fn the_settings_remount_cells_hold() {
    common::run_capture_job(capture_settings_cells);
}

/// The alarm-window remount cells hold.
#[test]
fn the_alarm_window_remount_cells_hold() {
    common::run_capture_job(capture_alarm_window_cells);
}

/// The action-menu surface's capture job: the two-tier walk-in (the
/// journeys' idiom — the cursor walks to the FIRST submenu-parent row
/// and invokes it; the parent index is runtime data, hence a custom
/// head), then the shared tail.
fn capture_action_menu_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in ACTION_MENU_CELLS {
        let handle = mount_remount_board(driver);
        handle.dispatch_action(ActionId::AppMenu);
        driver.advance_time(0);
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
        finish_remount_cell(driver, &handle, cell, ENRICHED_FIXTURE, capture_date, regen);
    }
}

/// The search-palette surface's capture job: the palette opens and the
/// query is typed through the `press_stroke` seam (the journeys'
/// typing idiom), then the shared tail.
fn capture_search_palette_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in SEARCH_PALETTE_CELLS {
        let handle = mount_remount_board(driver);
        handle.dispatch_action(ActionId::PaletteSearch);
        driver.advance_time(0);
        assert!(
            handle.window().get_palette_open(),
            "typed precondition: the palette is open"
        );
        for ch in "task".chars() {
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
        finish_remount_cell(driver, &handle, cell, ENRICHED_FIXTURE, capture_date, regen);
    }
}

/// The settings surface's capture job: the bound-Deck fixture, the
/// connector-carrying `UiSettings`, and the request-lane dance (the
/// mount's auto-listings answered empty, the Deck refresh answered
/// with one bound + one free row), then the shared tail. The dance is
/// the legacy capture's staging verbatim (`golden_visuals.rs:2567-2674`).
#[allow(clippy::too_many_lines)] // the request/reply dance is the capture's body
fn capture_settings_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in SETTINGS_CELLS {
        // The settings fixture mint (the chunk-11 plan D2's named
        // in-member copy: the legacy mint is inline in its capture;
        // the first live board binds to a Deck remote).
        let mut state = common::mount_enriched_board();
        let bound = state
            .boards
            .values_mut()
            .find(|board| !board.deleted && !board.archived)
            .expect("a live board");
        bound.remote = Some(taskboard_domain::RemoteBoardBinding {
            board: taskboard_domain::RemoteBoardId::deck(900),
            connector: taskboard_domain::ConnectorId::from("nextcloud"),
        });
        let state = Arc::new(ArcSwap::from_pointee(state));
        let (commands, _engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&state));
        let (requests_tx, mut requests_rx) = tokio::sync::mpsc::channel(16);
        let settings = UiSettings {
            clock: Some(fixture::PINNED_NOW),
            connectors: ["nextcloud", "legacy"]
                .into_iter()
                .map(|name| taskboard_ui_slint::requests::ConnectorInfo {
                    name: name.into(),
                    server_url: format!("https://{name}.example"),
                    username: "alice".into(),
                    backend: taskboard_ui_slint::requests::ConnectorBackend::Nextcloud,
                })
                .collect(),
            ..UiSettings::default()
        };
        let handle = taskboard_ui_slint::mount(
            Arc::clone(&state),
            common::dummy_signals(),
            common::dummy_system(),
            commands,
            requests_tx,
            settings,
            support::health::detached_health(),
            support::health::detached_audio(),
            None,
        )
        .expect("mount succeeds on the testing backend");
        driver.bind(&handle);
        // The mount's auto-listings: answered empty, lane drained.
        while let Ok(request) = requests_rx.try_recv() {
            let taskboard_ui_slint::requests::UiRequest::ListRemoteBoards { reply, .. } = request
            else {
                panic!("the mount routed only auto-lists");
            };
            reply.send(Ok(Vec::new())).expect("the reply lane is alive");
        }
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
        finish_remount_cell(driver, &handle, cell, SETTINGS_FIXTURE, capture_date, regen);
    }
}

/// The alarm-window surface's capture job: the second-window head (the
/// legacy capture's staging — a throwaway `AppWindow` mount rides the
/// font registration, the `AlarmWindow` is the subject), the #1390
/// stem law (only the breakpoint cells force the window size), and the
/// shared tail over the alarm window's own snapshot.
fn capture_alarm_window_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in ALARM_WINDOW_CELLS {
        run_alarm_window_cell(driver, cell, capture_date, regen);
    }
}

/// One alarm cell's job (deliberately not a `capture_*` fn — the
/// settle guard's bijection keys the per-surface jobs).
fn run_alarm_window_cell(driver: &mut SlintDriver, cell: &Cell, capture_date: &str, regen: bool) {
    // The alarm fixture: the enriched state plus one Alarm-rung alarm
    // delivered 30 minutes before the pin (the presentation filter's
    // awaiting set) — a composition of existing fixture constructors.
    let mut state = common::mount_enriched_board();
    let fired = fixture::PINNED_NOW - chrono::TimeDelta::try_minutes(30).expect("30 minutes");
    let alarm = fixture::add_alarm_with_rung(
        &mut state,
        "tea is ready",
        fired,
        taskboard_domain::Insistence::Alarm,
    );
    fixture::deliver_alarm(&mut state, alarm, fired);
    // The font registration rides the app window's mount.
    let app_state = Arc::new(ArcSwap::from_pointee(common::mount_enriched_board()));
    let (commands, _engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&app_state));
    let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
    let _app = taskboard_ui_slint::mount(
        app_state,
        common::dummy_signals(),
        common::dummy_system(),
        commands,
        requests_tx,
        common::scale_settings(cell.scale),
        support::health::detached_health(),
        support::health::detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    let defaults = state.settings.reminder_defaults();
    let calendar = state
        .settings
        .day_calendar(taskboard_ui_slint::UiSettings::default().boot_offset);
    let alarm_rows = taskboard_ui_slint::presentation::alarm_window_rows(
        &state,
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
        })
        .collect();
    window.set_rows(slint::ModelRc::new(slint::VecModel::from(model)));
    window.show().expect("show on the testing platform");
    // The breakpoint cells widen the content-sized window with the
    // same rows (the forced height is the legacy capture's staging);
    // the content-sized cell opens at the window's default (the #1390
    // law — its stem records the realized 351).
    if cell.width != ALARM_CONTENT_WIDTH {
        #[allow(clippy::cast_precision_loss)] // UI-scale px values
        let width = cell.width as f32;
        window
            .window()
            .set_size(slint::LogicalSize::new(width, ALARM_FORCED_HEIGHT));
    }
    driver.advance_time(0);
    let buffer = window.window().take_snapshot().expect(
        "the software renderer captures the alarm window \
         (renderer-presence contract)",
    );
    let snapshot = Rgba8Image::new(buffer.width(), buffer.height(), buffer.as_bytes().to_vec());
    assert_eq!(
        (snapshot.width, snapshot.height),
        (cell.width, cell.height),
        "renderer-presence contract at {}: the alarm window realizes the \
         committed axes",
        cell.name
    );
    let rows = support::atlas_dump::dump_sorted(&window);
    assert!(
        !rows.is_empty(),
        "alarm cell {} dumps rows over the alarm window",
        cell.name
    );
    let png = common::goldens_dir().join(format!("{}.png", cell.name));
    if regen {
        common::write_cell(
            &png,
            cell,
            ALARM_WINDOW_FIXTURE,
            &rows,
            &snapshot,
            capture_date,
        );
        return;
    }
    common::assert_cell_matches_committed(&png, &snapshot);
    common::verify_sidecar_against_capture(cell, &rows);
}
