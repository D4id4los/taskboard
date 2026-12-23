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
//! Fixture and walk-in sharing (the chunk-11 plan D2 — no duplicated
//! fixture source): the review-walk state constructor is `fixture::
//! walk_golden_state` (moved to the shared fixture module; the journey
//! binary consumes the same definition), the alarm fixture is a
//! composition of existing `fixture::` constructors, and every
//! walk-in, typed precondition set, fixture mint and the settings
//! request dance live ONCE in `support::legacy_walks` — the `SonarCloud`
//! new-code duplication gate flagged this member's verbatim copies of
//! the journey binary's staging (19% > 3%), so both binaries now call
//! the shared definitions and only the tails genuinely differ (the
//! chunk-11 plan D3's pixel-ownership law: the compare-or-regen +
//! sidecar byte-identity tail here, the gap compare-or-regen tail in
//! the journey binary).

use std::sync::Arc;

use arc_swap::ArcSwap;
use slint::ComponentHandle as _;
use taskboard_ui_slint::UiHandle;
use taskboard_ui_slint::View;
use taskboard_ui_slint::actions::ActionId;

use crate::common::{self, Cell, SurfaceMeta};
use crate::settle_hooks::SettleHook::Trivial;
use crate::support;
use crate::support::driver::{JourneyDriver as _, SlintDriver};
use crate::support::fixture;

/// The manifest `state` strings — the committed rows' provenance,
/// verbatim (`tests/goldens/manifest.toml`), so a regen of a remount
/// cell re-renders its manifest row byte-identically (the write path
/// never runs in this chunk, but the law holds anyway).
const CAPTURE_OVERLAY_STATE: &str = "capture overlay open over the board";
const PLAN_NEXT_DAY_STATE: &str = "plan-next-day view; pool + placement boxes";
const REVIEW_WALK_STATE: &str = "review walk overlay; guidance + inbox stage rows";
const ACTION_MENU_STATE: &str = "action menu; root panel + invoked group page";
const SEARCH_PALETTE_STATE: &str = "search palette open; typed query with roster hits";
const SETTINGS_STATE: &str = "settings view; the roam rows' divergence furniture + the banner; connection cards + board roster rows";
const SETTINGS_ENABLED_STATE: &str = "settings view; the rest posture — no op in flight, a valid sign-in draft; connection cards + board roster rows with enabled actions";
const ALARM_WINDOW_STATE: &str = "alarm window; awaiting rows with elapsed phrases";
const ALARM_TASK_RULE_STATE: &str = "alarm window; mixed roster: one task-anchored rule row + one alarm-anchored row (Decision 26.5)";

/// The manifest `fixture` strings, verbatim (the rows' provenance).
const ENRICHED_FIXTURE: &str = "golden_state_enriched_at(PINNED_NOW)";
const REVIEW_WALK_FIXTURE: &str =
    "golden_state_at + cleared pin + Inbox board + carry-scheduled task0";
const SETTINGS_FIXTURE: &str =
    "golden_state_enriched_at + bound Deck connection + the divergence general fixture";
const ALARM_WINDOW_FIXTURE: &str = "golden_state_enriched_at + add_alarm/deliver_alarm";
const ALARM_TASK_RULE_FIXTURE: &str = "golden_state_enriched_at + deliver_alarm_insistent_task_notification + add_alarm/deliver_alarm";

// The alarm window's content-sized width / forced height axes are
// `support::legacy_walks::{ALARM_CONTENT_WIDTH, ALARM_FORCED_HEIGHT}`
// — the shared staging's constants (the legacy capture's #1390 law).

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

/// settings enabled (Decision 53 option a, #2032) — the rest posture
/// at ONE cell: the committed settings furniture with no op in flight
/// and a valid sign-in draft, so every normal `TextButton` renders
/// ENABLED (bordered, primary ink — the always-on rest border law the
/// committed corpus otherwise pins on no settings frame).
///
/// Deliberately a ONE-CELL capture job, not a row in
/// [`SETTINGS_CELLS`] (the chunk-A #1961 pattern, the plan §1.1
/// regen-date law): this job's only regen filter touches exactly the
/// new cell's files, never the three committed settings sidecars.
pub(super) const SETTINGS_ENABLED_CELLS: &[Cell] = remount_cells![(
    "settings-enabled-1.0-1000",
    1000,
    900,
    SETTINGS_ENABLED_STATE
)];

/// alarm-window — the second window at its three committed stems: the
/// content-sized default (351×64) and the two widened breakpoints.
pub(super) const ALARM_WINDOW_CELLS: &[Cell] = remount_cells![
    ("alarm-window-1.0-351", 351, 64, ALARM_WINDOW_STATE),
    ("alarm-window-1.0-600", 600, 64, ALARM_WINDOW_STATE),
    ("alarm-window-1.0-1500", 1500, 64, ALARM_WINDOW_STATE),
];

/// alarm-window task-rule (Decision 26.5, #1893) — the mixed roster
/// at ONE content-sized cell (the #1390 law: the realized default IS
/// the stem; no breakpoint pair — the wave-1 audit's stems are
/// unchanged).
pub(super) const ALARM_TASK_RULE_CELLS: &[Cell] = remount_cells![(
    "alarm-window-task-rule-1.0-351",
    351,
    100,
    ALARM_TASK_RULE_STATE
),];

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
    common::run_capture_job(
        "the_capture_overlay_remount_cells_hold",
        capture_capture_overlay_cells,
    );
}

/// The plan-next-day remount cells hold.
#[test]
fn the_plan_next_day_remount_cells_hold() {
    common::run_capture_job(
        "the_plan_next_day_remount_cells_hold",
        capture_plan_next_day_cells,
    );
}

/// The review-walk remount cells hold.
#[test]
fn the_review_walk_remount_cells_hold() {
    common::run_capture_job(
        "the_review_walk_remount_cells_hold",
        capture_review_walk_cells,
    );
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
//
// The custom heads' shared mount and tail (`mount_remount_board` /
// `finish_remount_cell`) are hoisted to `common` under their
// cell-facing names `mount_app_window_cell` / `finish_app_window_cell`
// (#2083 — the chunk-3 D-2 "extracted once, bodies byte-identical"
// law); this member consumes the moved definitions.

/// The action-menu remount cells hold (the settle table's subject: the
/// trivial settle).
#[test]
fn the_action_menu_remount_cells_hold() {
    common::run_capture_job(
        "the_action_menu_remount_cells_hold",
        capture_action_menu_cells,
    );
}

/// The search-palette remount cells hold.
#[test]
fn the_search_palette_remount_cells_hold() {
    common::run_capture_job(
        "the_search_palette_remount_cells_hold",
        capture_search_palette_cells,
    );
}

/// The settings remount cells hold.
#[test]
fn the_settings_remount_cells_hold() {
    common::run_capture_job("the_settings_remount_cells_hold", capture_settings_cells);
}

/// The settings rest posture's cell holds (Decision 53, #2032: the
/// enabled normal `TextButton`s — the enabled-buttons golden).
#[test]
fn the_settings_enabled_atlas_cell_holds() {
    common::run_capture_job(
        "the_settings_enabled_atlas_cell_holds",
        capture_settings_enabled_cell,
    );
}

/// The alarm-window remount cells hold.
#[test]
fn the_alarm_window_remount_cells_hold() {
    common::run_capture_job(
        "the_alarm_window_remount_cells_hold",
        capture_alarm_window_cells,
    );
}

/// The two settings jobs' shared mount (the chunk-3 D-2 law — ONE
/// definition, extracted as the second consumer landed instead of
/// after the `SonarCloud` duplication gate flagged the verbatim copy):
/// the bound-Deck fixture mint, the divergence `UiSettings` (#2017's
/// ONE definition) at the caller's scale axis, and the request lane's
/// receiving half handed back so the caller runs its own dance (the
/// populated staging's `settings_request_dance` vs the rest posture's
/// `settings_rest_dance`).
pub(super) fn mount_settings_ui(
    driver: &mut SlintDriver,
    scale: f64,
) -> (
    taskboard_ui_slint::UiHandle,
    tokio::sync::mpsc::Receiver<taskboard_ui_slint::requests::UiRequest>,
) {
    let state = Arc::new(ArcSwap::from_pointee(
        support::legacy_walks::bound_deck_enriched_state(),
    ));
    let (commands, _engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&state));
    let (requests_tx, requests_rx) = tokio::sync::mpsc::channel(16);
    let handle = taskboard_ui_slint::mount(
        Arc::clone(&state),
        common::dummy_signals(),
        common::dummy_system(),
        commands,
        requests_tx,
        support::legacy_walks::settings_divergence_ui(
            taskboard_ui_slint::UiScale::new(scale).expect("valid"),
        ),
        support::health::detached_health(),
        support::health::detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    driver.bind(&handle);
    (handle, requests_rx)
}

/// The action-menu surface's capture job: the two-tier walk-in (the
/// shared legacy staging's `open_action_menu_tier` — the parent index
/// is runtime data, hence a custom head), then the shared tail.
fn capture_action_menu_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in ACTION_MENU_CELLS {
        let handle = common::mount_app_window_cell(driver);
        support::legacy_walks::open_action_menu_tier(driver, &handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
}

/// The search-palette surface's capture job: the palette opens and the
/// query is typed through the `press_stroke` seam (the shared legacy
/// staging's `open_search_palette`), then the shared tail.
fn capture_search_palette_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in SEARCH_PALETTE_CELLS {
        let handle = common::mount_app_window_cell(driver);
        support::legacy_walks::open_search_palette(driver, &handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
}

/// The settings surface's capture job: the shared settings mount
/// (`mount_settings_ui` — the chunk-3 D-2 one-definition law), the
/// request-lane dance (the mount's auto-listings answered empty, the
/// Deck refresh answered with one bound + one free row) — then the
/// shared tail.
fn capture_settings_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in SETTINGS_CELLS {
        let (handle, mut requests_rx) = mount_settings_ui(driver, cell.scale);
        support::legacy_walks::settings_request_dance(driver, &handle, &mut requests_rx);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            SETTINGS_FIXTURE,
            capture_date,
            regen,
        );
    }
}

/// The settings rest posture's capture job (#2032, Decision 53 option
/// a): the shared settings mount, the rest dance (NOTHING in flight —
/// no refresh click, so `pending` never parks and `busy` stays false;
/// the auto-list lane never sets it), a valid sign-in draft staged
/// through the typed field-edited seam (indices 1 = server,
/// 2 = username, 3 = password — the adapter's field ladder), the typed
/// preconditions BEFORE the window push (the D-3 order: a drifted
/// staging fails loudly instead of pinning another all-disabled
/// frame), then the shared tail.
fn capture_settings_enabled_cell(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in SETTINGS_ENABLED_CELLS {
        let (handle, mut requests_rx) = mount_settings_ui(driver, cell.scale);
        support::legacy_walks::settings_rest_dance(driver, &handle, &mut requests_rx);
        // The valid sign-in draft: values ASCII and distinct from the
        // placeholders, so the painted-typed-text difference is visible
        // in the capture. One advance tick delivers the writes (an
        // event-delivery tick, never a sleep; every edit pushes the
        // settings facts, so save-enabled updates live).
        let window = handle.window();
        window.invoke_settings_field_edited(1, "https://deck.example".into());
        window.invoke_settings_field_edited(2, "alice".into());
        window.invoke_settings_field_edited(3, "app-password".into());
        driver.advance_time(0);
        let settings = window.global::<taskboard_ui_slint::SettingsModel>();
        assert!(
            !settings.get_busy(),
            "typed precondition: no settings op is in flight (busy stays clear)"
        );
        assert!(
            settings.get_save_enabled(),
            "typed precondition: the staged draft enables save"
        );
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            SETTINGS_FIXTURE,
            capture_date,
            regen,
        );
    }
}

/// The alarm-window surface's capture job: the second-window head (the
/// legacy capture's staging — a throwaway `AppWindow` mount rides the
/// font registration, the `AlarmWindow` is the subject), the #1390
/// stem law (only the breakpoint cells force the window size), and the
/// shared tail over the alarm window's own snapshot.
fn capture_alarm_window_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in ALARM_WINDOW_CELLS {
        let state = support::legacy_walks::alarm_board_state();
        run_alarm_window_cell(
            driver,
            cell,
            capture_date,
            regen,
            &state,
            ALARM_WINDOW_FIXTURE,
        );
    }
}

/// The task-rule surface's capture job (Decision 26.5, #1893): the
/// same alarm-window head and shared tail over the MIXED roster —
/// the new row kind beside the landed one, the operator's merge-hold
/// render's subject.
fn capture_alarm_window_task_rule_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in ALARM_TASK_RULE_CELLS {
        let state = support::legacy_walks::alarm_task_rule_board_state();
        run_alarm_window_cell(
            driver,
            cell,
            capture_date,
            regen,
            &state,
            ALARM_TASK_RULE_FIXTURE,
        );
    }
}

/// The alarm-window task-rule remount cell holds (Decision 26.5,
/// #1893: the new row kind's content-sized cell — the #1390 law).
#[test]
fn the_alarm_window_task_rule_remount_cell_holds() {
    common::run_capture_job(
        "the_alarm_window_task_rule_remount_cell_holds",
        capture_alarm_window_task_rule_cells,
    );
}

/// One alarm cell's job (deliberately not a `capture_*` fn — the
/// settle guard's bijection keys the per-surface jobs). The alarm
/// fixture mints and the window staging are the shared legacy
/// staging's definitions (`support::legacy_walks`); the snapshot head
/// is the atlas' shared custom-window helper (`common`), and the tail
/// is this member's own (the cell write / sidecar byte-identity).
/// `state` and `fixture` select the roster the cell stages (the tea
/// roster vs Decision 26.5's mixed one).
#[allow(clippy::too_many_arguments)]
fn run_alarm_window_cell(
    driver: &mut SlintDriver,
    cell: &Cell,
    capture_date: &str,
    regen: bool,
    state: &taskboard_domain::AppState,
    fixture_note: &str,
) {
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
    let window = support::legacy_walks::stage_alarm_window(state);
    // The breakpoint cells widen the content-sized window with the
    // same rows (the forced height is the legacy capture's staging);
    // the content-sized cell opens at the window's default (the #1390
    // law — its stem records the realized 351).
    if cell.width != support::legacy_walks::ALARM_CONTENT_WIDTH {
        support::legacy_walks::force_alarm_window_size(&window, cell.width);
    }
    driver.advance_time(0);
    let snapshot =
        common::snapshot_with_presence_assert(&window, cell.name, cell.width, cell.height);
    let rows = support::atlas_dump::dump_sorted(&window);
    assert!(
        !rows.is_empty(),
        "alarm cell {} dumps rows over the alarm window",
        cell.name
    );
    let png = common::goldens_dir().join(format!("{}.png", cell.name));
    if regen {
        common::write_cell(&png, cell, fixture_note, &rows, &snapshot, capture_date);
        return;
    }
    common::assert_cell_matches_committed(&png, &snapshot);
    common::verify_sidecar_against_capture(cell, &rows);
}
