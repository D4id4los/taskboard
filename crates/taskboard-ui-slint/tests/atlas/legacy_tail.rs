// SPDX-License-Identifier: AGPL-3.0-only

//! The legacy-tail remount (issue #2008, the deferral tail of
//! Decision 26.11 / #1879): the sidecar-less legacy golden stems
//! re-mounted in the atlas binary at their committed axes, so every
//! committed PNG of the tail gains its `.geometry.toml` geometry
//! sidecar and the analyzer's geometry invariants (the C1 host-edge
//! re-grade, G1/G2/G3) report over the whole legacy corpus for the
//! first time. Pixel ownership does not move (the wave-1 D3 law): the
//! legacy corpus binary (`golden_visuals`) keeps capturing and
//! comparing these PNGs; this member adds the geometry half and
//! pixel-compares the same frames on every atlas run — the comparator
//! plus `verify_sidecar_against_capture`'s byte-identity make any
//! drift fail loudly.
//!
//! The staging law (the wave-1 §9 law, applied from the start): every
//! walk-in, fixture mint and bespoke staged mount is the shared
//! legacy staging's definition (`support::legacy_walks`) consumed by
//! BOTH binaries — only the tails genuinely differ. The board/today/
//! task-view scale-extreme leftovers ride the primary matrix's
//! verbatim metas (`primary.rs`); the `AppWindow` families ride custom
//! heads over the shared walks plus the shared tail
//! (`mount_app_window_cell` / `finish_app_window_cell`); the
//! icon-probe family rides the catalogue's probe-window mechanism
//! (the stage-before-show head, the shared tail). Sub-minimum stems
//! (12 at plan time) record `reachable = false` honestly under the
//! `AsComputed` law (the pairs assertion in `harness_selftest`).
//!
//! The settle law: ONE hook per capture job (the pairs assertion pins
//! each cell's hook against its capture fn's table entry), so the
//! populated-today cells (the today sections' extent-report pipeline
//! is live behind them — the journey staging settled the same facts
//! loop) run their own job under `TodayFacts`; everything else is
//! `Trivial`, none of the tail runs an extent-report pipeline beyond
//! today's.

use std::sync::Arc;

use arc_swap::ArcSwap;
use slint::ComponentHandle as _;
use slint::Model as _;
use taskboard_ui_slint::UiHandle;
use taskboard_ui_slint::actions::ActionId;

use crate::common::{self, Cell, SurfaceMeta, cell};
use crate::primary::{
    BOARD_META, BOARD_STATE, TASK_VIEW_META, TASK_VIEW_STATE, TODAY_META, TODAY_STATE,
};
use crate::settle_hooks::SettleHook::{TodayFacts, Trivial};
use crate::support;
use crate::support::driver::{JourneyDriver as _, SlintDriver};

include!(concat!(env!("OUT_DIR"), "/icon_probe.rs"));

/// The manifest `fixture` strings — the committed rows' provenance,
/// verbatim (`tests/goldens/manifest.toml`), so a regen of a tail cell
/// re-renders its manifest row byte-identically.
const ENRICHED_FIXTURE: &str = "golden_state_enriched_at(PINNED_NOW)";
const OVERDUE_FIXTURE: &str = "today_overdue_enriched_at(PINNED_NOW)";
const EMPTY_FIXTURE: &str = "empty_board_state()";
const OVERFLOW_FIXTURE: &str = "golden_state_with_stacks(8)";
const TRACK_ENTRIES_FIXTURE: &str =
    "golden_state_enriched_at + two closed fixed-instant entries on the walked-into task";
const NOTIFICATION_FIXTURE: &str =
    "golden_state_enriched_at + deliver_task_notification + add_alarm";
const HABITS_FIXTURE: &str = "golden_state_enriched_at + two daily habits (one at quota)";
const FOCUS_FIXTURE: &str = "golden_state_enriched_at + FocusTiming settings";
const CASCADE_FIXTURE: &str = "golden_state_enriched_at + a board bound through nextcloud";
const SETTINGS_HALF_FIXTURE: &str =
    "golden_state_enriched_at + bound Deck connection + the divergence general fixture";
const SETTINGS_LIGHT_FIXTURE: &str =
    "golden_state_enriched_at(PINNED_NOW) + the divergence general fixture";
const REVIEW_LEDGER_FIXTURE: &str =
    "golden_state_at + add_completed_task x3 + one rated Day journal";
const REVIEW_EMPTY_FIXTURE: &str = "golden_state; tracking + reflection entries cleared";
const ICON_PROBE_FIXTURE: &str = "icon_probe.slint composition (27 vendored assets)";

/// The edge cells' fixture string: the committed rows record the
/// staged multiplier verbatim (`… wall-edge = 0.5x` / `… = 3x` — the
/// `f64` `Display` form, so 3.0 renders `3`).
fn icon_probe_edge_fixture(scale: f64) -> String {
    format!("icon_probe.slint composition, wall-edge = {scale}x")
}

/// The manifest `state` strings of the tail — the committed rows'
/// provenance, verbatim.
const BOARD_EMPTY_STATE: &str = "board view; zero stacks, the EmptyState alignment";
const TODAY_EMPTY_STATE: &str = "today view; zero rows, the no-tasks posture";
const REVIEW_EMPTY_STATE: &str = "review view; empty tier (both sections folded)";
const REVIEW_EMPTY_LIGHT_STATE: &str = "review view; empty tier; the light palette (#1437 D7 subset; dark twin: review-empty-1.0-1000)";
const SEARCH_PALETTE_EMPTY_STATE: &str = "search palette open; typed query with zero hits";
const BOARD_OVERFLOW_STATE: &str = "board view; 8 stacks overflowing horizontally at 1000px, horizontal scrollbar strip visible (#1365, W-16)";
const BOARD_MOVE_STATE: &str =
    "board view; the move flow armed, insertion indicator at the aimed gap";
const TRACK_ENTRIES_STATE: &str = "time-entries overlay; closed rows + armed deletes (enriched base; 2026-11-26 #1435 vertical space-2 editor inset)";
const TODAY_TWO_COLUMN_STATE: &str =
    "today view; the two-column grid arm at 1600 (band above, sections left, habits/review right)";
const TODAY_TWO_COLUMN_LIGHT_STATE: &str = "today view; the two-column grid arm at 1600; the light palette (#1437 D7 subset; dark twin: today-two-column-1.0-1600)";
const TODAY_LIGHT_STATE: &str = "today view; overdue rows + tracked chip; the light palette (#1437 D7 subset; dark twin: today-1.0-1000)";
const BOARD_LIGHT_COMPACT_STATE: &str =
    "board view at 0.5/600; the light palette (#1437 D7 subset; dark twin: board-0.5-600)";
const BOARD_LIGHT_STATE: &str =
    "board view; the light palette (#1437 D7 subset; dark twin: board-1.0-1000)";
const HABITS_STATE: &str = "today view; habit rows + streak chips, desktop affordances enabled";
const HABITS_KIOSK_STATE: &str =
    "kiosk rotation today mode; habit rows with the gated (disabled) affordances";
const TASK_VIEW_LIGHT_STATE: &str =
    "task detail; header/summary/description regions; the light palette (#1437 D7 subset)";
const FOCUS_CELL_STATE: &str = "task detail; the D18 focus ring on the due row (enriched base; 2026-11-26 #1435 vertical space-2 editor inset)";
const OVERDUE_BANNER_STATE: &str = "task detail over an overdue task; status-bar overdue banner rows (2026-11-26 #1435 vertical space-2 editor inset)";
const SETTINGS_LIGHT_STATE: &str = "settings view; the roam rows' divergence furniture + the banner; the light palette (#1437 D7 subset; dark twin: settings-1.0-1000)";
const SETTINGS_HALF_STATE: &str = "settings view; the roam rows' divergence furniture + the banner; connection cards + board roster rows";
const REVIEW_LEDGER_STATE: &str = "review view; ledger rows + reflection sections";
const KIOSK_BOARD_STATE: &str = "kiosk rotation; board mode (modes[0]), enriched base";
const KIOSK_TODAY_STATE: &str = "kiosk rotation; today mode after one forced flip (enriched base)";
const NOTIFICATION_STATE: &str =
    "notification surface; one task row + one alarm row (enriched base)";
const LABELS_SUBMENU_STATE: &str =
    "board card context menu; the Labels submenu page open (swatch + tri-state leaves)";
const LABELS_OVERLAY_STATE: &str = "labels overlay open over the task detail; the detail's label chips beneath (2026-11-26 #1435 vertical space-2 editor inset)";
const LABELS_FORM_OPEN_STATE: &str = "labels create form open over the task detail: the enlarged picker pair, the colour×tone grid, the commit pair (2026-11-29 #1598 picker enlargement)";
const LABELS_FORM_OPEN_LIGHT_STATE: &str = "labels create form open over the task detail: the enlarged picker pair, the colour×tone grid, the commit pair; the light palette (#1437 D7 subset; dark twin: labels-form-open-1.0-1000)";
const FOCUS_OVERLAY_STATE: &str = "concentration overlay host-mounted on ModalDialogHost; the visible scrim behind the content-hugging centered panel; work caption + pool + quick note (enriched base; 2026-12-03 Batch 3b #1406 ruling 29b host migration)";
const FOCUS_OVERLAY_LIGHT_STATE: &str = "concentration overlay host-mounted on ModalDialogHost; the visible scrim behind the content-hugging centered panel; work caption + pool + quick note; the light palette (#1437 D7 subset; dark twin: focus-overlay-1.0-1000; 2026-12-03 Batch 3b #1406 ruling 29b host migration)";
const DUE_EDITOR_STATE: &str = "due editor with the date-picker grid open over the task detail (2026-11-26 #1435 vertical space-2 editor inset)";
const RECUR_MODAL_STATE: &str = "recur editor modal over the daily series task; closed pattern picker (2026-11-26 #1435 vertical space-2 editor inset)";
const RECUR_DETACH_STATE: &str = "recur editor modal; the stop-repeating consequence strip armed (2026-11-26 #1435 vertical space-2 editor inset)";
const CONFIRM_DANGER_STATE: &str = "board view; the armed reset ceremony strip (danger tone)";
const CONFIRM_SUCCESS_STATE: &str =
    "board view; the armed reconcile ceremony strip (success tone) with merge counts";
const CASCADE_STATE: &str =
    "settings view; the cascade confirm overlay armed (every affected board listed)";
const ICON_PROBE_STATE: &str = "icon probe window; kinds wall + tone ladder + button box";
const ICON_PROBE_EDGE_STATE: &str = "icon probe window; kinds wall at the scale icon edge";

/// The tail cell rows mint through a macro (the atlas cell-table
/// precedent: `remount_cells!`/`task_view_cells!`): one row per
/// committed stem, the axes and settle hook explicit — never a nested
/// loop.
macro_rules! legacy_tail_cells {
    ($(($name:literal, $scale:literal, $width:literal, $height:literal, $hook:ident, $state:expr)),* $(,)?) => {
        &[$(
            cell($name, $scale, $width, $height, $hook, $state),
        )*]
    };
}

// ---- The scale-extreme leftovers (the primary metas) ----------------

/// The board matrix's 3.0 row: the extreme-scale leg the primary
/// sub-grid's reachable-by-construction rule deferred (#1462), riding
/// [`BOARD_META`] verbatim.
pub(super) const BOARD_EXTREME_CELLS: &[Cell] = legacy_tail_cells![
    ("board-3.0-600", 3.0, 600, 900, Trivial, BOARD_STATE),
    ("board-3.0-1000", 3.0, 1000, 900, Trivial, BOARD_STATE),
    ("board-3.0-1500", 3.0, 1500, 900, Trivial, BOARD_STATE),
];

/// The today matrix's 3.0 row, riding [`TODAY_META`] verbatim (the
/// populated today sections settle [`TodayFacts`]).
pub(super) const TODAY_EXTREME_CELLS: &[Cell] = legacy_tail_cells![
    ("today-3.0-600", 3.0, 600, 900, TodayFacts, TODAY_STATE),
    ("today-3.0-1000", 3.0, 1000, 900, TodayFacts, TODAY_STATE),
    ("today-3.0-1500", 3.0, 1500, 900, TodayFacts, TODAY_STATE),
];

/// The task-view matrix's leftovers: the height-500 row at the three
/// scales and the 3.0 tall cell, riding [`TASK_VIEW_META`] verbatim
/// (the stem convention carries the implicit width 1000 — the
/// primary's D-2 law).
pub(super) const TASK_VIEW_EXTREME_CELLS: &[Cell] = legacy_tail_cells![
    (
        "task-view-0.5-500",
        0.5,
        1000,
        500,
        Trivial,
        TASK_VIEW_STATE
    ),
    (
        "task-view-1.5-500",
        1.5,
        1000,
        500,
        Trivial,
        TASK_VIEW_STATE
    ),
    (
        "task-view-3.0-500",
        3.0,
        1000,
        500,
        Trivial,
        TASK_VIEW_STATE
    ),
    (
        "task-view-3.0-900",
        3.0,
        1000,
        900,
        Trivial,
        TASK_VIEW_STATE
    ),
];

// ---- The labels family ----------------------------------------------

pub(super) const LABELS_SUBMENU_CELLS: &[Cell] = legacy_tail_cells![(
    "labels-submenu-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    LABELS_SUBMENU_STATE
)];

pub(super) const LABELS_OVERLAY_CELLS: &[Cell] = legacy_tail_cells![(
    "labels-overlay-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    LABELS_OVERLAY_STATE
)];

pub(super) const LABELS_FORM_OPEN_CELLS: &[Cell] = legacy_tail_cells![(
    "labels-form-open-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    LABELS_FORM_OPEN_STATE
)];

pub(super) const LABELS_FORM_OPEN_LIGHT_CELLS: &[Cell] = legacy_tail_cells![(
    "labels-form-open-light-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    LABELS_FORM_OPEN_LIGHT_STATE
)];

// ---- The editor/overlay family ---------------------------------------

pub(super) const FOCUS_OVERLAY_CELLS: &[Cell] = legacy_tail_cells![(
    "focus-overlay-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    FOCUS_OVERLAY_STATE
)];

pub(super) const FOCUS_OVERLAY_LIGHT_CELLS: &[Cell] = legacy_tail_cells![(
    "focus-overlay-light-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    FOCUS_OVERLAY_LIGHT_STATE
)];

pub(super) const DUE_EDITOR_CELLS: &[Cell] = legacy_tail_cells![(
    "due-editor-datepicker-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    DUE_EDITOR_STATE
)];

pub(super) const RECUR_MODAL_CELLS: &[Cell] = legacy_tail_cells![(
    "recur-editor-modal-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    RECUR_MODAL_STATE
)];

pub(super) const RECUR_DETACH_CELLS: &[Cell] = legacy_tail_cells![(
    "recur-editor-detach-armed-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    RECUR_DETACH_STATE
)];

pub(super) const CONFIRM_DANGER_CELLS: &[Cell] = legacy_tail_cells![(
    "confirm-strip-danger-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    CONFIRM_DANGER_STATE
)];

pub(super) const CONFIRM_SUCCESS_CELLS: &[Cell] = legacy_tail_cells![(
    "confirm-strip-success-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    CONFIRM_SUCCESS_STATE
)];

pub(super) const CASCADE_CELLS: &[Cell] = legacy_tail_cells![(
    "settings-account-cascade-overlay-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    CASCADE_STATE
)];

// ---- The single-state family (the trivial-settle cells) -------------

pub(super) const BOARD_EMPTY_CELLS: &[Cell] = legacy_tail_cells![(
    "board-empty-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    BOARD_EMPTY_STATE
)];

pub(super) const TODAY_EMPTY_CELLS: &[Cell] = legacy_tail_cells![(
    "today-empty-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    TODAY_EMPTY_STATE
)];

pub(super) const REVIEW_EMPTY_CELLS: &[Cell] = legacy_tail_cells![(
    "review-empty-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    REVIEW_EMPTY_STATE
)];

pub(super) const REVIEW_EMPTY_LIGHT_CELLS: &[Cell] = legacy_tail_cells![(
    "review-empty-light-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    REVIEW_EMPTY_LIGHT_STATE
)];

pub(super) const SEARCH_PALETTE_EMPTY_CELLS: &[Cell] = legacy_tail_cells![(
    "search-palette-empty-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    SEARCH_PALETTE_EMPTY_STATE
)];

pub(super) const BOARD_OVERFLOW_CELLS: &[Cell] = legacy_tail_cells![(
    "board-overflow-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    BOARD_OVERFLOW_STATE
)];

pub(super) const BOARD_MOVE_CELLS: &[Cell] = legacy_tail_cells![(
    "board-drag-indicator-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    BOARD_MOVE_STATE
)];

pub(super) const TRACK_ENTRIES_CELLS: &[Cell] = legacy_tail_cells![(
    "track-entries-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    TRACK_ENTRIES_STATE
)];

/// The light board cells (the compact and regular light twins).
pub(super) const BOARD_LIGHT_CELLS: &[Cell] = legacy_tail_cells![
    (
        "board-light-0.5-600",
        0.5,
        600,
        900,
        Trivial,
        BOARD_LIGHT_COMPACT_STATE
    ),
    (
        "board-light-1.0-1000",
        1.0,
        1000,
        900,
        Trivial,
        BOARD_LIGHT_STATE
    ),
];

pub(super) const TASK_VIEW_LIGHT_CELLS: &[Cell] = legacy_tail_cells![(
    "task-view-light-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    TASK_VIEW_LIGHT_STATE
)];

pub(super) const FOCUS_CELL_CELLS: &[Cell] = legacy_tail_cells![(
    "task-view-focus-cell-1.0-900",
    1.0,
    1000,
    900,
    Trivial,
    FOCUS_CELL_STATE
)];

pub(super) const OVERDUE_BANNER_CELLS: &[Cell] = legacy_tail_cells![(
    "task-view-overdue-banner-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    OVERDUE_BANNER_STATE
)];

pub(super) const SETTINGS_LIGHT_CELLS: &[Cell] = legacy_tail_cells![(
    "settings-light-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    SETTINGS_LIGHT_STATE
)];

pub(super) const REVIEW_LEDGER_CELLS: &[Cell] = legacy_tail_cells![(
    "review-ledger-1.0-1000",
    1.0,
    1000,
    900,
    Trivial,
    REVIEW_LEDGER_STATE
)];

pub(super) const KIOSK_BOARD_CELLS: &[Cell] = legacy_tail_cells![(
    "kiosk-board-0.5-1000",
    0.5,
    1000,
    900,
    Trivial,
    KIOSK_BOARD_STATE
)];

pub(super) const SETTINGS_HALF_CELLS: &[Cell] = legacy_tail_cells![(
    "settings-0.5-1000",
    0.5,
    1000,
    900,
    Trivial,
    SETTINGS_HALF_STATE
)];

// ---- The populated-today family (the TodayFacts cells) --------------

pub(super) const TODAY_LIGHT_CELLS: &[Cell] = legacy_tail_cells![(
    "today-light-1.0-1000",
    1.0,
    1000,
    900,
    TodayFacts,
    TODAY_LIGHT_STATE
)];

pub(super) const TODAY_TWO_COLUMN_CELLS: &[Cell] = legacy_tail_cells![(
    "today-two-column-1.0-1600",
    1.0,
    1600,
    900,
    TodayFacts,
    TODAY_TWO_COLUMN_STATE
)];

/// The light twin of the two-column arm: its own table so the light
/// mount stages the light palette (the dark loop's settings would pin
/// a dark frame onto the light stem — the mint's recorded drift).
pub(super) const TODAY_TWO_COLUMN_LIGHT_CELLS: &[Cell] = legacy_tail_cells![(
    "today-two-column-light-1.0-1600",
    1.0,
    1600,
    900,
    TodayFacts,
    TODAY_TWO_COLUMN_LIGHT_STATE
)];

pub(super) const HABITS_CELLS: &[Cell] = legacy_tail_cells![(
    "today-habits-1.0-1000",
    1.0,
    1000,
    900,
    TodayFacts,
    HABITS_STATE
)];

pub(super) const HABITS_KIOSK_CELLS: &[Cell] = legacy_tail_cells![(
    "today-habits-kiosk-0.5-1000",
    0.5,
    1000,
    900,
    TodayFacts,
    HABITS_KIOSK_STATE
)];

pub(super) const KIOSK_TODAY_CELLS: &[Cell] = legacy_tail_cells![(
    "kiosk-today-0.5-1000",
    0.5,
    1000,
    900,
    TodayFacts,
    KIOSK_TODAY_STATE
)];

/// The notification surface at the 3.0 detail scale (r4 D11): the
/// today sections behind it are populated (the enriched base), so the
/// cell settles [`TodayFacts`].
pub(super) const NOTIFICATION_CELLS: &[Cell] = legacy_tail_cells![(
    "notification-3.0-1000",
    3.0,
    1000,
    900,
    TodayFacts,
    NOTIFICATION_STATE
)];

// ---- The icon-probe family -------------------------------------------

/// The three probe stems: the 1.0 committed p5 staging (the default
/// edge) and the 0.5/3.0 wall-edge cells (the G2 R5 staging). The
/// window is 392×468 at every scale (the `-392` stem, the #1390 law).
pub(super) const ICON_PROBE_CELLS: &[Cell] = legacy_tail_cells![
    (
        "icon-probe-1.0-392",
        1.0,
        392,
        468,
        Trivial,
        ICON_PROBE_STATE
    ),
    (
        "icon-probe-0.5-392",
        0.5,
        392,
        468,
        Trivial,
        ICON_PROBE_EDGE_STATE
    ),
    (
        "icon-probe-3.0-392",
        3.0,
        392,
        468,
        Trivial,
        ICON_PROBE_EDGE_STATE
    ),
];

// ---- Metas for the static-escape single-state cells ------------------

/// Typed precondition (the D-3 law): the board shows zero stacks.
fn verify_board_empty(handle: &UiHandle) {
    let board = handle.window().get_board_model();
    assert_eq!(
        board.stacks.row_count(),
        0,
        "typed precondition: the board has no stacks"
    );
}

/// Typed precondition: the capture stays on the desktop Today default.
fn verify_today_default(handle: &UiHandle) {
    assert_eq!(
        handle.window().get_current_view(),
        taskboard_ui_slint::View::Today,
        "typed precondition: the today view is mounted"
    );
}

/// Typed precondition (the D-3 law; #1971): the walked-into detail
/// carries exactly the two minted closed rows.
fn verify_track_entries_mounted(handle: &UiHandle) {
    assert_eq!(
        handle.window().get_task_model().track_entries.row_count(),
        2,
        "typed precondition: the walked-into task's detail mounts the two minted entries"
    );
}

/// The empty board fixture mount (the R4a staging; `fixture::`
/// constructor verbatim).
fn empty_board_mount() -> taskboard_domain::AppState {
    support::fixture::empty_board_state()
}

/// The overflow fixture mount (the #1365 W-16 staging: 8 stacks).
fn overflow_board_mount() -> taskboard_domain::AppState {
    support::fixture::golden_state_with_stacks(8).1
}

const BOARD_EMPTY_META: SurfaceMeta = SurfaceMeta {
    fixture: EMPTY_FIXTURE,
    escape: &[ActionId::NavFocusBoard],
    mount: empty_board_mount,
    verify: verify_board_empty,
};

const TODAY_EMPTY_META: SurfaceMeta = SurfaceMeta {
    fixture: EMPTY_FIXTURE,
    escape: &[],
    mount: empty_board_mount,
    verify: verify_today_default,
};

const BOARD_OVERFLOW_META: SurfaceMeta = SurfaceMeta {
    fixture: OVERFLOW_FIXTURE,
    escape: &[ActionId::NavFocusBoard],
    mount: overflow_board_mount,
    verify: common::no_precondition,
};

const BOARD_MOVE_META: SurfaceMeta = SurfaceMeta {
    fixture: ENRICHED_FIXTURE,
    escape: &[
        ActionId::NavFocusBoard,
        ActionId::NavFirstItem,
        ActionId::TaskMove,
        ActionId::TaskMoveDown,
    ],
    mount: common::mount_enriched_board,
    verify: support::legacy_walks::assert_move_flow_armed,
};

const TRACK_ENTRIES_META: SurfaceMeta = SurfaceMeta {
    fixture: TRACK_ENTRIES_FIXTURE,
    escape: &[
        ActionId::NavFocusBoard,
        ActionId::NavFirstItem,
        ActionId::TaskEdit,
        ActionId::TaskTrackEntries,
    ],
    mount: support::legacy_walks::track_entries_overlay_state,
    verify: verify_track_entries_mounted,
};

const NOTIFICATION_META: SurfaceMeta = SurfaceMeta {
    fixture: NOTIFICATION_FIXTURE,
    escape: &[],
    mount: support::legacy_walks::notification_surface_state,
    verify: common::no_precondition,
};

// ---- The capture jobs -------------------------------------------------

/// The board scale-extreme leftovers hold: the 3.0 row at the three
/// committed breakpoints.
#[test]
fn the_board_scale_extreme_cells_hold() {
    common::run_capture_job(
        "the_board_scale_extreme_cells_hold",
        capture_board_extreme_cells,
    );
}

/// The today scale-extreme leftovers hold: the 3.0 row at the three
/// committed breakpoints (the settled `TodayFacts` frame).
#[test]
fn the_today_scale_extreme_cells_hold() {
    common::run_capture_job(
        "the_today_scale_extreme_cells_hold",
        capture_today_extreme_cells,
    );
}

/// The task-view matrix leftovers hold: the height-500 row at the
/// three scales and the 3.0 tall cell.
#[test]
fn the_task_view_extreme_cells_hold() {
    common::run_capture_job(
        "the_task_view_extreme_cells_hold",
        capture_task_view_extreme_cells,
    );
}

/// The labels family cells hold: the context-menu page, the overlay,
/// and the create form (dark + light).
#[test]
fn the_labels_family_cells_hold() {
    common::run_capture_job("the_labels_family_cells_hold", capture_labels_family_cells);
}

/// The editor/overlay family cells hold: the focus overlay (dark +
/// light), the due editor, the recur editor (closed + detach-armed),
/// the confirm strips, and the cascade overlay.
#[test]
fn the_editor_overlay_cells_hold() {
    common::run_capture_job(
        "the_editor_overlay_cells_hold",
        capture_editor_overlay_cells,
    );
}

/// The single-state cells hold (the trivial-settle tail): the empty
/// postures, the overflow scrollbar, the armed move flow, the entries
/// overlay, the light board/task/settings twins, the focus ring, the
/// overdue banner, the ledger review, the kiosk board mode, and the
/// kiosk-scale settings cell.
#[test]
fn the_single_state_cells_hold() {
    common::run_capture_job("the_single_state_cells_hold", capture_single_state_cells);
}

/// The populated-today cells hold (the `TodayFacts` tail): the light
/// today twin, the two-column arm (dark + light), the habit rows
/// (desktop + kiosk), the kiosk today mode, and the notification
/// surface.
#[test]
fn the_today_populated_cells_hold() {
    common::run_capture_job(
        "the_today_populated_cells_hold",
        capture_today_populated_cells,
    );
}

/// The icon-probe tail cells hold: the kinds wall at the three
/// committed edges.
#[test]
fn the_icon_probe_tail_cells_hold() {
    common::run_capture_job(
        "the_icon_probe_tail_cells_hold",
        capture_icon_probe_tail_cells,
    );
}

fn capture_board_extreme_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in BOARD_EXTREME_CELLS {
        common::per_cell_capture(driver, cell, &BOARD_META, capture_date, regen);
    }
}

fn capture_today_extreme_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in TODAY_EXTREME_CELLS {
        common::per_cell_capture(driver, cell, &TODAY_META, capture_date, regen);
    }
}

fn capture_task_view_extreme_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in TASK_VIEW_EXTREME_CELLS {
        common::per_cell_capture(driver, cell, &TASK_VIEW_META, capture_date, regen);
    }
}

fn capture_labels_family_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    // The submenu page: the two-tier context-menu walk over the
    // enriched board.
    for cell in LABELS_SUBMENU_CELLS {
        let handle = common::mount_app_window_cell(driver);
        support::legacy_walks::open_labels_submenu_page(driver, &handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The overlay: the staged-due detail with the labels overlay open.
    for cell in LABELS_OVERLAY_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::staged_due_enriched_state(),
        ));
        let handle =
            support::legacy_walks::mount_golden(driver, state, common::scale_settings(1.0));
        support::legacy_walks::open_labels_overlay(driver, &handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The create form: dark and light twins over the identical walk
    // (the palette is the twins' only divergence).
    for cell in LABELS_FORM_OPEN_CELLS {
        let handle = common::mount_app_window_cell(driver);
        support::legacy_walks::stage_labels_form_open(driver, &handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    for cell in LABELS_FORM_OPEN_LIGHT_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(common::mount_enriched_board()));
        let handle = support::legacy_walks::mount_golden(
            driver,
            state,
            support::legacy_walks::light_settings(1.0),
        );
        support::legacy_walks::stage_labels_form_open(driver, &handle);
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

fn capture_editor_overlay_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    // The focus overlay: the focus-timing fixture, the toggle walk;
    // dark and light twins.
    for cell in FOCUS_OVERLAY_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::focus_enriched_state(),
        ));
        let handle =
            support::legacy_walks::mount_golden(driver, state, common::scale_settings(1.0));
        handle.dispatch_action(ActionId::FocusModeToggle);
        driver.advance_time(0);
        common::finish_app_window_cell(driver, &handle, cell, FOCUS_FIXTURE, capture_date, regen);
    }
    for cell in FOCUS_OVERLAY_LIGHT_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::focus_enriched_state(),
        ));
        let handle = support::legacy_walks::mount_golden(
            driver,
            state,
            support::legacy_walks::light_settings(1.0),
        );
        handle.dispatch_action(ActionId::FocusModeToggle);
        driver.advance_time(0);
        common::finish_app_window_cell(driver, &handle, cell, FOCUS_FIXTURE, capture_date, regen);
    }
    // The due editor with the picker grid open (the staged-due mint).
    for cell in DUE_EDITOR_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::staged_due_enriched_state(),
        ));
        let handle =
            support::legacy_walks::mount_golden(driver, state, common::scale_settings(1.0));
        support::legacy_walks::open_due_editor_picker(driver, &handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The recur editor (closed + detach-armed) over the staged series.
    for cell in RECUR_MODAL_CELLS {
        let handle = mount_recurring_board(driver);
        support::legacy_walks::open_recur_editor(driver, &handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    for cell in RECUR_DETACH_CELLS {
        let handle = mount_recurring_board(driver);
        support::legacy_walks::arm_recur_detach_strip(driver, &handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The armed reset strip (the danger tone).
    for cell in CONFIRM_DANGER_CELLS {
        let handle = common::mount_app_window_cell(driver);
        support::legacy_walks::arm_reset_letter(driver, &handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The armed reconcile strip (the success tone): the bespoke
    // preview-lane staging.
    for cell in CONFIRM_SUCCESS_CELLS {
        let handle = support::legacy_walks::stage_reconcile_letter(driver);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The cascade confirm overlay (the bound account's Remove arm).
    for cell in CASCADE_CELLS {
        let handle = support::legacy_walks::stage_cascade_overlay_arm(driver);
        common::finish_app_window_cell(driver, &handle, cell, CASCADE_FIXTURE, capture_date, regen);
    }
}

/// The recur staging's mount: the enriched board with the daily
/// series staged on the walk's landing row (the shared mint's
/// determinism law).
fn mount_recurring_board(driver: &mut SlintDriver) -> UiHandle {
    let mut staged = common::mount_enriched_board();
    support::legacy_walks::stage_daily_series_on_first_task(&mut staged);
    let state = Arc::new(ArcSwap::from_pointee(staged));
    support::legacy_walks::mount_golden(driver, state, common::scale_settings(1.0))
}

fn capture_single_state_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    run_single_state_metas(driver, capture_date, regen);
    run_review_state_cells(driver, capture_date, regen);
    run_light_surface_cells(driver, capture_date, regen);
    run_detail_cells(driver, capture_date, regen);
    run_staged_cells(driver, capture_date, regen);
}

fn run_single_state_metas(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    // The static-escape cells ride the shared per-cell pipeline.
    for cell in BOARD_EMPTY_CELLS {
        common::per_cell_capture(driver, cell, &BOARD_EMPTY_META, capture_date, regen);
    }
    for cell in TODAY_EMPTY_CELLS {
        common::per_cell_capture(driver, cell, &TODAY_EMPTY_META, capture_date, regen);
    }
    for cell in BOARD_OVERFLOW_CELLS {
        common::per_cell_capture(driver, cell, &BOARD_OVERFLOW_META, capture_date, regen);
    }
    for cell in BOARD_MOVE_CELLS {
        common::per_cell_capture(driver, cell, &BOARD_MOVE_META, capture_date, regen);
    }
    for cell in TRACK_ENTRIES_CELLS {
        common::per_cell_capture(driver, cell, &TRACK_ENTRIES_META, capture_date, regen);
    }
}

fn run_review_state_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    // The empty review tier (dark + light twins).
    // The empty review tier (dark + light twins).
    for cell in REVIEW_EMPTY_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::review_empty_state(),
        ));
        let handle =
            support::legacy_walks::mount_golden(driver, state, common::scale_settings(1.0));
        support::legacy_walks::enter_review(&handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            REVIEW_EMPTY_FIXTURE,
            capture_date,
            regen,
        );
    }
    for cell in REVIEW_EMPTY_LIGHT_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::review_empty_state(),
        ));
        let handle = support::legacy_walks::mount_golden(
            driver,
            state,
            support::legacy_walks::light_settings(1.0),
        );
        support::legacy_walks::enter_review(&handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            REVIEW_EMPTY_FIXTURE,
            capture_date,
            regen,
        );
    }
}

fn run_light_surface_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    // The empty-results palette: the typed no-hit staging.
    for cell in SEARCH_PALETTE_EMPTY_CELLS {
        let handle = support::legacy_walks::stage_search_palette_empty(driver);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The light board cells (the NavFocusBoard escape at each light
    // breakpoint).
    for cell in BOARD_LIGHT_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(common::mount_enriched_board()));
        let handle = support::legacy_walks::mount_golden(
            driver,
            state,
            support::legacy_walks::light_settings(cell.scale),
        );
        handle.dispatch_action(ActionId::NavFocusBoard);
        driver.advance_time(0);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The light task detail (the walked-into detail, unfocused).
    for cell in TASK_VIEW_LIGHT_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(common::mount_enriched_board()));
        let handle = support::legacy_walks::mount_golden(
            driver,
            state,
            support::legacy_walks::light_settings(1.0),
        );
        handle.dispatch_action(ActionId::NavFocusBoard);
        handle.dispatch_action(ActionId::NavFirstItem);
        handle.dispatch_action(ActionId::TaskEdit);
        driver.advance_time(0);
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

fn run_detail_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    // The focused cell (the D18 ring): the control walk's five Tab
    // steps ride AFTER the window push (the committed staging's
    // order).
    for cell in FOCUS_CELL_CELLS {
        let handle = common::mount_app_window_cell(driver);
        handle.dispatch_action(ActionId::NavFocusBoard);
        handle.dispatch_action(ActionId::NavFirstItem);
        handle.dispatch_action(ActionId::TaskEdit);
        driver.advance_time(0);
        driver.set_window_size(cell.width, cell.height);
        for _ in 0..5 {
            driver.press_stroke(
                taskboard_ui_slint::keymap::stroke::parse("Tab").expect("tab parses"),
            );
            driver.advance_time(1);
        }
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The overdue banner over the walked-into overdue task.
    for cell in OVERDUE_BANNER_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(common::mount_overdue_today()));
        let handle =
            support::legacy_walks::mount_golden(driver, state, common::scale_settings(1.0));
        support::legacy_walks::open_overdue_banner_detail(driver, &handle);
        common::finish_app_window_cell(driver, &handle, cell, OVERDUE_FIXTURE, capture_date, regen);
    }
    // The light settings twin: the divergence furniture over the
    // light palette (the settings visit's own staging; the dark
    // corpus's dance is the settings-0.5 cell below).
    for cell in SETTINGS_LIGHT_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(common::mount_enriched_board()));
        let settings = taskboard_ui_slint::UiSettings {
            general: support::legacy_walks::divergence_general(),
            ..support::legacy_walks::light_settings(1.0)
        };
        let handle = support::legacy_walks::mount_golden(driver, state, settings);
        handle.dispatch_action(ActionId::AppSettings);
        driver.advance_time(0);
        assert_eq!(
            handle.window().get_current_view(),
            taskboard_ui_slint::View::Settings,
            "typed precondition: the settings view is mounted"
        );
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            SETTINGS_LIGHT_FIXTURE,
            capture_date,
            regen,
        );
    }
}

fn run_staged_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    // The populated ledger review.
    for cell in REVIEW_LEDGER_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::review_ledger_state(),
        ));
        let handle =
            support::legacy_walks::mount_golden(driver, state, common::scale_settings(1.0));
        support::legacy_walks::enter_review(&handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            REVIEW_LEDGER_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The kiosk board mode: the rotation's modes[0], no dwell.
    for cell in KIOSK_BOARD_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::kiosk_mode_state("board"),
        ));
        let handle = support::legacy_walks::mount_golden(
            driver,
            state,
            support::legacy_walks::kiosk_rotation_settings(support::legacy_walks::KIOSK_SCALE),
        );
        driver.advance_time(0);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            ENRICHED_FIXTURE,
            capture_date,
            regen,
        );
    }
    // The kiosk-scale settings cell (#701 D-c11): the wave-1 settings
    // mount at the caller's scale axis, then the request dance.
    for cell in SETTINGS_HALF_CELLS {
        let (handle, mut requests_rx) =
            crate::legacy_remount::mount_settings_ui(driver, cell.scale);
        support::legacy_walks::settings_request_dance(driver, &handle, &mut requests_rx);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            SETTINGS_HALF_FIXTURE,
            capture_date,
            regen,
        );
    }
}

fn capture_today_populated_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    // The light today twin.
    for cell in TODAY_LIGHT_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(common::mount_overdue_today()));
        let handle = support::legacy_walks::mount_golden(
            driver,
            state,
            support::legacy_walks::light_settings(1.0),
        );
        common::finish_app_window_cell(driver, &handle, cell, OVERDUE_FIXTURE, capture_date, regen);
    }
    // The two-column grid arm (dark + light twins): the expansive
    // staging, then the settled facts frame; the palette is the
    // twins' only divergence (the light twin's own mount).
    for cell in TODAY_TWO_COLUMN_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(common::mount_overdue_today()));
        let handle =
            support::legacy_walks::mount_golden(driver, state, common::scale_settings(1.0));
        support::legacy_walks::stage_two_column_arm(driver, &handle, cell.width, cell.height);
        common::finish_app_window_cell(driver, &handle, cell, OVERDUE_FIXTURE, capture_date, regen);
    }
    for cell in TODAY_TWO_COLUMN_LIGHT_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(common::mount_overdue_today()));
        let handle = support::legacy_walks::mount_golden(
            driver,
            state,
            support::legacy_walks::light_settings(1.0),
        );
        support::legacy_walks::stage_two_column_arm(driver, &handle, cell.width, cell.height);
        common::finish_app_window_cell(driver, &handle, cell, OVERDUE_FIXTURE, capture_date, regen);
    }
    // The habit rows: the desktop posture (the staging asserts the
    // mounted rows and the enabled affordances).
    for cell in HABITS_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::habits_golden_state(),
        ));
        let handle =
            support::legacy_walks::mount_golden(driver, state, common::scale_settings(1.0));
        driver.advance_time(0);
        assert!(
            handle.window().get_habits_model().row_count() > 0,
            "typed precondition: the habit rows are mounted"
        );
        assert!(
            handle.window().get_habits_editing_enabled(),
            "typed precondition: the desktop posture enables the habit affordances"
        );
        common::finish_app_window_cell(driver, &handle, cell, HABITS_FIXTURE, capture_date, regen);
    }
    // The kiosk habit posture: the gated (disabled) affordances after
    // the flip.
    for cell in HABITS_KIOSK_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::habits_golden_state(),
        ));
        let handle = support::legacy_walks::mount_golden(
            driver,
            state,
            support::legacy_walks::kiosk_rotation_settings(support::legacy_walks::KIOSK_SCALE),
        );
        support::legacy_walks::stage_habits_kiosk_posture(driver, &handle);
        common::finish_app_window_cell(driver, &handle, cell, HABITS_FIXTURE, capture_date, regen);
    }
    // The kiosk today mode: the rotation's today mode after one dwell
    // step (the timer's flip is the only way a mode changes — the
    // capture documents the rotation's output, not a navigation
    // action).
    for cell in KIOSK_TODAY_CELLS {
        let state = Arc::new(ArcSwap::from_pointee(
            support::legacy_walks::kiosk_mode_state("today"),
        ));
        let handle = support::legacy_walks::mount_golden(
            driver,
            state,
            support::legacy_walks::kiosk_rotation_settings(support::legacy_walks::KIOSK_SCALE),
        );
        driver.advance_time(1_000);
        driver.advance_time(0);
        assert_eq!(
            handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "typed precondition: the rotation landed on the today mode"
        );
        common::finish_app_window_cell(driver, &handle, cell, OVERDUE_FIXTURE, capture_date, regen);
    }
    // The notification surface (the populated-today detail scale).
    for cell in NOTIFICATION_CELLS {
        common::per_cell_capture(driver, cell, &NOTIFICATION_META, capture_date, regen);
    }
}

fn capture_icon_probe_tail_cells(_driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in ICON_PROBE_CELLS {
        run_icon_probe_cell(cell, capture_date, regen);
    }
}

/// One icon-probe cell's job: instantiate the probe window ON the
/// driver thread (the platform lives there), stage the wall edge
/// BEFORE show for the edge cells (the G2 R5 staging — a staged
/// after-show cell captures a mixed-scale frame), then the shared
/// tail — snapshot with the renderer-presence assert, dump on the
/// same frame, compare-or-regen with the sidecar byte-identity pin.
/// The probe window does NOT ride the `AppWindow` mount (the
/// catalogue's probe-window mechanism; the window is 392×468 at
/// every staged edge, so no resize push follows the show).
///
/// The probe's dump is EMPTY by the corpus's own drop rule, and that
/// is the honest mint: the composition is a pixel-evidence wall of
/// bare `Rectangle` cells — no accessible roles, no ids, no labels
/// (the catalogue's dump is populated only because its widget
/// imports carry roles inside their definitions) — so every walked
/// row is anonymous and `dump_sorted`'s mint drops it
/// (`atlas_dump.rs`'s drop rule). The sidecar still carries the
/// identity, axes, design-logical window, and the #1462-reachability
/// arithmetic the rubric reads (`icon-probe-1.0/3.0-392` record
/// `reachable = false` honestly), and its existence arms the live
/// byte-identity guard over these three PNGs (the wave-1 D7 law: a
/// silent re-baseline now fails loudly). The guards define the
/// truth: parse, pair, and per-run byte-identity all hold over an
/// empty element list; no row assertion is added here.
#[allow(clippy::float_cmp)] // the table's scale literal is exact
fn run_icon_probe_cell(cell: &Cell, capture_date: &str, regen: bool) {
    let window = IconProbeWindow::new().expect("the probe window instantiates");
    // The edge cells stage the wall edge before show (the committed
    // r5a/r5b staging): the edge is the cell's scale multiplier over
    // the probe's default. The 1.0 cell is the committed p5 staging —
    // no edge staging.
    if cell.scale != 1.0 {
        #[allow(clippy::cast_possible_truncation)] // the staged edge length
        let edge = (cell.scale * f64::from(window.get_wall_edge())) as f32;
        window.set_wall_edge(edge);
    }
    window.show().expect("show on the testing platform");
    // The probes' settle shape (the catalogue's law): the resize
    // handler and the tree instantiation land on their own clock
    // ticks — the two passes execute the Trivial settle before BOTH
    // the snapshot and the dump.
    support::driver::advance_probe_clock(0);
    support::driver::advance_probe_clock(0);

    let snapshot =
        common::snapshot_with_presence_assert(&window, cell.name, cell.width, cell.height);
    let rows = support::atlas_dump::dump_sorted(&window);
    let png = common::goldens_dir().join(format!("{}.png", cell.name));
    let fixture = if cell.scale == 1.0 {
        ICON_PROBE_FIXTURE.to_owned()
    } else {
        icon_probe_edge_fixture(cell.scale)
    };
    if regen {
        common::write_cell(&png, cell, &fixture, &rows, &snapshot, capture_date);
        return;
    }
    common::assert_cell_matches_committed(&png, &snapshot);
    common::verify_sidecar_against_capture(cell, &rows);
}
