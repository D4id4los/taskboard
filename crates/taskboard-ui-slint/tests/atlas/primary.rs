// SPDX-License-Identifier: AGPL-3.0-only

//! The atlas primary matrix (#1411 chunk 2): the 34 Tier P + Tier H
//! cells (dispatch plan §2.1) as comparator-governed goldens with
//! `.geometry.toml` sidecars. One ordered job per cell — mount, view
//! escape, window push, settle, snapshot, dump — so pixels and
//! geometry describe the same settled frame (§2.3's law; a dump taken
//! mid-settle poisons the sidecar undetectably while the PNG looks
//! fine).
//!
//! The cell list is the explicit reachable sub-grid as data (the
//! chunk plan D-7): the (600, 1.5) and (600, 2.0) pairs are absent by
//! construction — the #1462 lesson enforced structurally, never by a
//! nested `for` over the cartesian product. The reachability
//! arithmetic itself is re-proven per committed cell by
//! `harness_selftest::every_atlas_primary_cell_commits_a_reachable_
//! sidecar_pair`.
//!
//! Fixtures are the corpus's own, verbatim (the golden tier's
//! ASCII-only law); every capture rides the clock pin and the zone
//! pin (dispatch plan §2.7). The regen protocol is the corpus's:
//! `TASKBOARD_REGEN_GOLDENS=1` rewrites the PNGs, upserts the
//! manifest rows, writes the sidecars — and fails afterwards, so a
//! regen run can never pass.
//!
//! Per-binary duplication note (the chunk plan D-5): the
//! `#[path = "support/mod.rs"]` pattern means this member keeps its
//! own `scale_settings` / `pin_utc_zone` / regen-marker copies of the
//! corpus's helpers; the corpus binary stays untouched (a non-goal of
//! this chunk).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use arc_swap::ArcSwap;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;

use crate::settle_hooks::{
    self,
    SettleHook::{self, TodayFacts, Trivial},
};
use crate::support;
use crate::support::atlas_dump::AtlasElement;
use crate::support::atlas_dump::Axes;
use crate::support::driver::{DriverOptions, JourneyDriver as _, SlintDriver};
use crate::support::fixture;
use crate::support::golden_compare::{self, Rgba8Image};
use crate::support::health::{detached_audio, detached_health};

/// One atlas cell: the stem and the capture axes (the chunk plan §3
/// table as data), the settle hook the capture runs before snapshot
/// AND dump, and the manifest `state` provenance string. The hook and
/// the axes' reachability agree with the settle table and the §3
/// arithmetic respectively — both pinned per committed cell by the
/// corpus assertion in `harness_selftest`.
pub(super) struct Cell {
    pub name: &'static str,
    pub scale: f64,
    pub width: u32,
    pub height: u32,
    pub hook: SettleHook,
    pub state: &'static str,
}

/// The cell-table mint: one place owns the field order and types of
/// the §3 grid, and each entry reads positionally — the absent pairs
/// visible as absent entries.
const fn cell(
    name: &'static str,
    scale: f64,
    width: u32,
    height: u32,
    hook: SettleHook,
    state: &'static str,
) -> Cell {
    Cell {
        name,
        scale,
        width,
        height,
        hook,
        state,
    }
}

/// The per-surface capture facts: the manifest's fixture-constructor
/// string (the corpus's verbatim), the typed view escape dispatches in
/// walk order, and the fixture mount itself (never a `current-view`
/// poke — the corpus's dispatch-action law).
struct SurfaceMeta {
    fixture: &'static str,
    escape: &'static [ActionId],
    mount: fn() -> taskboard_domain::AppState,
}

/// The manifest `state` strings, matching the corpus's existing
/// entries verbatim where a stem already has one (the chunk plan D-1's
/// attach path): the matrix cells carry the matrix provenance, the
/// four base-scale-sweep cells keep their #1462 sweep provenance.
const BOARD_STATE: &str = "board view; two stacks, label chips + recur + reminder badges, degraded sync, second board in the bar, running-timer chip";
const BOARD_SWEEP_STATE: &str = "board view; the base-scale sweep (#1462; enriched base)";
const TODAY_STATE: &str = "today view; overdue rows per board, tracked-time chip, enriched base";
const TODAY_SWEEP_STATE: &str = "today view; the base-scale sweep (#1462; enriched base)";
const TASK_VIEW_STATE: &str = "task detail; header/summary/description regions (enriched base; 2026-11-26 #1435 vertical space-2 editor inset)";

const BOARD_META: SurfaceMeta = SurfaceMeta {
    fixture: "golden_state_enriched_at(PINNED_NOW)",
    escape: &[ActionId::NavFocusBoard],
    mount: mount_enriched_board,
};

const TODAY_META: SurfaceMeta = SurfaceMeta {
    fixture: "today_overdue_enriched_at(PINNED_NOW)",
    escape: &[],
    mount: mount_overdue_today,
};

const TASK_VIEW_META: SurfaceMeta = SurfaceMeta {
    fixture: "golden_state_enriched_at(PINNED_NOW)",
    escape: &[
        ActionId::NavFocusBoard,
        ActionId::NavFirstItem,
        ActionId::TaskEdit,
    ],
    mount: mount_enriched_board,
};

fn mount_enriched_board() -> taskboard_domain::AppState {
    fixture::golden_state_enriched_at(fixture::PINNED_NOW).1
}

fn mount_overdue_today() -> taskboard_domain::AppState {
    fixture::today_overdue_enriched_at(fixture::PINNED_NOW)
}

/// Tier P — board, the reachable sub-grid at height 900 (the chunk
/// plan §3; heights are design-logical 1800/900/600/450, all ≥ 400).
pub(super) const BOARD_CELLS: &[Cell] = &[
    cell("board-0.5-600", 0.5, 600, 900, Trivial, BOARD_STATE),
    cell("board-0.5-1000", 0.5, 1000, 900, Trivial, BOARD_STATE),
    cell("board-0.5-1500", 0.5, 1500, 900, Trivial, BOARD_STATE),
    cell("board-1.0-600", 1.0, 600, 900, Trivial, BOARD_STATE),
    cell("board-1.0-1000", 1.0, 1000, 900, Trivial, BOARD_STATE),
    cell("board-1.0-1500", 1.0, 1500, 900, Trivial, BOARD_STATE),
    cell("board-1.5-1000", 1.5, 1000, 900, Trivial, BOARD_SWEEP_STATE),
    cell("board-1.5-1500", 1.5, 1500, 900, Trivial, BOARD_STATE),
    cell("board-2.0-1000", 2.0, 1000, 900, Trivial, BOARD_SWEEP_STATE),
    cell("board-2.0-1500", 2.0, 1500, 900, Trivial, BOARD_STATE),
];

/// Tier P — today, the same reachable sub-grid; the default view, the
/// `TodayFacts` quiescence settle.
pub(super) const TODAY_CELLS: &[Cell] = &[
    cell("today-0.5-600", 0.5, 600, 900, TodayFacts, TODAY_STATE),
    cell("today-0.5-1000", 0.5, 1000, 900, TodayFacts, TODAY_STATE),
    cell("today-0.5-1500", 0.5, 1500, 900, TodayFacts, TODAY_STATE),
    cell("today-1.0-600", 1.0, 600, 900, TodayFacts, TODAY_STATE),
    cell("today-1.0-1000", 1.0, 1000, 900, TodayFacts, TODAY_STATE),
    cell("today-1.0-1500", 1.0, 1500, 900, TodayFacts, TODAY_STATE),
    cell(
        "today-1.5-1000",
        1.5,
        1000,
        900,
        TodayFacts,
        TODAY_SWEEP_STATE,
    ),
    cell("today-1.5-1500", 1.5, 1500, 900, TodayFacts, TODAY_STATE),
    cell(
        "today-2.0-1000",
        2.0,
        1000,
        900,
        TodayFacts,
        TODAY_SWEEP_STATE,
    ),
    cell("today-2.0-1500", 2.0, 1500, 900, TodayFacts, TODAY_STATE),
];

/// Tier P — task-view at height 900 plus Tier H — the short variant at
/// height 700 (design-logical 1400/700 at scales {0.5, 1.0}, sampled
/// where reachable). The stem convention (the chunk plan D-2): the
/// legacy `task-view-<scale>-<height>` form carries the implicit
/// width 1000; the width-carrying `task-view-<scale>-<width>-<height>`
/// form addresses every other width. The walk-in is the corpus's
/// three-dispatch idiom.
pub(super) const TASK_VIEW_CELLS: &[Cell] = &[
    cell(
        "task-view-0.5-900",
        0.5,
        1000,
        900,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-1.0-900",
        1.0,
        1000,
        900,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-1.5-900",
        1.5,
        1000,
        900,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-2.0-900",
        2.0,
        1000,
        900,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-0.5-600-900",
        0.5,
        600,
        900,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-0.5-1500-900",
        0.5,
        1500,
        900,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-1.0-600-900",
        1.0,
        600,
        900,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-1.0-1500-900",
        1.0,
        1500,
        900,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-1.5-1500-900",
        1.5,
        1500,
        900,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-2.0-1500-900",
        2.0,
        1500,
        900,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-0.5-700",
        0.5,
        1000,
        700,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-0.5-600-700",
        0.5,
        600,
        700,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-1.0-700",
        1.0,
        1000,
        700,
        Trivial,
        TASK_VIEW_STATE,
    ),
    cell(
        "task-view-1.0-600-700",
        1.0,
        600,
        700,
        Trivial,
        TASK_VIEW_STATE,
    ),
];

/// The board atlas cells hold across the primary matrix: every board
/// cell captures, comparator-compares (or regenerates), and verifies
/// its sidecar against the settled frame.
#[test]
fn the_board_atlas_cells_hold_across_the_primary_matrix() {
    run_capture_job(capture_board_cells);
}

/// The today atlas cells hold across the primary matrix (the settled
/// `TodayFacts` frame on every cell).
#[test]
fn the_today_atlas_cells_hold_across_the_primary_matrix() {
    run_capture_job(capture_today_cells);
}

/// The task-view atlas cells hold across the scale × width × height
/// matrix (Tier P + the Tier H short row — one surface, both tiers).
#[test]
fn the_task_view_atlas_cells_hold_across_the_scale_width_height_matrix() {
    run_capture_job(capture_task_view_cells);
}

/// The shared matrix-test body: the zone pin, the capture date minted
/// once per test (the chunk plan D-6 — the regen call site mints it,
/// never `atlas_dump`, never per cell), the one-platform driver job,
/// then the regen marker — a regen run can never pass.
fn run_capture_job(capture: fn(&mut SlintDriver, &str, bool)) {
    pin_utc_zone();
    let regen = regen_requested();
    let capture_date = minted_capture_date();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver| capture(driver, &capture_date, regen),
    );
    assert!(
        !regen,
        "atlas cells regenerated — review the PNG + sidecar diff before landing"
    );
}

/// The board surface's capture job (the settle table's subject: the
/// trivial settle). The per-cell work is the shared private pipeline,
/// deliberately not a `capture_*` fn so the settle guard's bijection
/// stays 1:1 with the three surface jobs.
fn capture_board_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in BOARD_CELLS {
        per_cell_capture(driver, cell, &BOARD_META, capture_date, regen);
    }
}

/// The today surface's capture job (the settle table's subject: the
/// `TodayFacts` quiescence settle).
fn capture_today_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in TODAY_CELLS {
        per_cell_capture(driver, cell, &TODAY_META, capture_date, regen);
    }
}

/// The task-view surface's capture job (Tier P + Tier H cells; the
/// trivial settle).
fn capture_task_view_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in TASK_VIEW_CELLS {
        per_cell_capture(driver, cell, &TASK_VIEW_META, capture_date, regen);
    }
}

/// The one ordered capture job of the atlas (the chunk plan §5): mount
/// under the pinned clock → typed view escape → conditional pass →
/// window push → settle → snapshot (with the renderer-presence
/// assert) → dump on the SAME settled frame → compare-or-regen. The
/// order is load-bearing: settle precedes BOTH the snapshot and the
/// dump (#1336).
fn per_cell_capture(
    driver: &mut SlintDriver,
    cell: &Cell,
    surface: &SurfaceMeta,
    capture_date: &str,
    regen: bool,
) {
    let state = Arc::new(ArcSwap::from_pointee((surface.mount)()));
    let (commands, _engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&state));
    let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
    let handle = taskboard_ui_slint::mount(
        state,
        dummy_signals(),
        dummy_system(),
        commands,
        requests_tx,
        scale_settings(cell.scale),
        detached_health(),
        detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    driver.bind(&handle);
    for action in surface.escape {
        handle.dispatch_action(*action);
    }
    driver.advance_time(0); // instantiate conditionals
    driver.set_window_size(cell.width, cell.height);
    settle_hooks::settle(driver, &handle, cell.hook);

    // The renderer-presence assertion FIRST (§10/stress §3.5's
    // silent-fallback warning): silence is not success.
    let snapshot = driver.snapshot();
    assert_eq!(
        (snapshot.width, snapshot.height),
        (cell.width, cell.height),
        "renderer-presence contract at {}: the headless software renderer \
         must capture the exact window size",
        cell.name
    );

    let rows = support::atlas_dump::dump_sorted(handle.window());
    let png = goldens_dir().join(format!("{}.png", cell.name));
    if regen {
        write_cell(&png, cell, surface, &rows, &snapshot, capture_date);
        return;
    }
    let bytes = std::fs::read(&png)
        .unwrap_or_else(|error| panic!("atlas cell {} readable: {error}", png.display()));
    let committed: Rgba8Image =
        golden_compare::decode_png(&bytes).expect("the committed atlas cell decodes as RGBA8");
    golden_compare::matches(&committed, &snapshot)
        .unwrap_or_else(|error| panic!("atlas cell {} drifted: {error}", png.display()));
    verify_sidecar_against_capture(cell, &rows);
}

/// The regen path (the corpus's protocol): encode + write the PNG,
/// upsert the manifest row, render + write the sidecar. The encoder is
/// deterministic, so re-recording an unchanged attached cell rewrites
/// the same bytes (the chunk plan D-1's safety).
fn write_cell(
    png: &Path,
    cell: &Cell,
    surface: &SurfaceMeta,
    rows: &[AtlasElement],
    snapshot: &Rgba8Image,
    capture_date: &str,
) {
    let bytes = golden_compare::encode_png(snapshot).expect("encodes");
    std::fs::create_dir_all(png.parent().expect("the goldens dir exists")).expect("dir");
    std::fs::write(png, bytes).expect("writes");
    support::golden_manifest::record(&support::golden_manifest::GoldenEntry {
        name: cell.name.to_owned(),
        fixture: surface.fixture.to_owned(),
        state: cell.state.to_owned(),
        scale: cell.scale,
        width: cell.width,
        height: cell.height,
    });
    let rendered =
        support::atlas_dump::render_sidecar(cell.name, &axes_of(cell), rows, capture_date);
    support::atlas_dump::write_sidecar(&sidecar_path(cell.name), &rendered)
        .expect("the sidecar writes");
}

/// The compare path's per-cell determinism pin (the chunk plan D-4):
/// re-render the sidecar from the freshly dumped rows — substituting
/// the committed sidecar's `capture` date, the one clock-derived byte
/// — and assert byte-identity with the committed file. This is the
/// atlas's own determinism contract, live on every suite run instead
/// of only at regen.
fn verify_sidecar_against_capture(cell: &Cell, rows: &[AtlasElement]) {
    let path = sidecar_path(cell.name);
    let committed = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("atlas sidecar {} readable: {error}", path.display()));
    let parsed = support::atlas_dump::parse_sidecar(&committed)
        .unwrap_or_else(|error| panic!("atlas sidecar {} parses: {error:?}", cell.name));
    let re_rendered =
        support::atlas_dump::render_sidecar(cell.name, &axes_of(cell), rows, &parsed.capture);
    assert_eq!(
        re_rendered, committed,
        "atlas sidecar {} re-renders byte-identically from the settled frame",
        cell.name
    );
}

/// The cell's axis triple for the sidecar contract.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)] // deliberate: f32 is the sidecar's float type
fn axes_of(cell: &Cell) -> Axes {
    Axes {
        scale: cell.scale as f32,
        width: cell.width,
        height: cell.height,
    }
}

fn sidecar_path(name: &str) -> PathBuf {
    goldens_dir().join(format!("{name}.geometry.toml"))
}

fn goldens_dir() -> PathBuf {
    PathBuf::from(format!("{}/tests/goldens", env!("CARGO_MANIFEST_DIR")))
}

fn regen_requested() -> bool {
    std::env::var_os("TASKBOARD_REGEN_GOLDENS").is_some_and(|v| v == "1")
}

/// The capture date, minted once per regen call site (the chunk plan
/// D-6: never inside `atlas_dump` — its doc law — never per cell).
/// Deliberately NOT named `capture_*`: the settle guard reserves that
/// prefix for the capture-fn table's subjects.
fn minted_capture_date() -> String {
    chrono::Utc::now().date_naive().to_string()
}

/// The golden tier's zone pin (r4 D28): due/scheduled phrases render
/// the device-local wall-clock, and a golden PNG is compared on
/// machines in any zone — the capture pins the process to UTC
/// (cargo-nextest runs each test as its own process, so the set
/// cannot race the lib's lazy `Local`).
fn pin_utc_zone() {
    unsafe { std::env::set_var("TZ", "UTC") };
}

fn scale_settings(scale: f64) -> UiSettings {
    UiSettings {
        scale: taskboard_ui_slint::UiScale::new(scale).expect("valid"),
        // The render pass's content clock frozen at the binary's pin
        // (`docs/testing_strategy.org` §6.2): every caller is a
        // clock-exposed golden, so the chip's minute phrase is
        // byte-stable by construction.
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    }
}

fn dummy_signals() -> tokio::sync::broadcast::Receiver<taskboard_domain::EngineSignal> {
    let (_tx, rx) = tokio::sync::broadcast::channel(4);
    rx
}

fn dummy_system() -> tokio::sync::broadcast::Receiver<taskboard_domain::SystemEvent> {
    let (_tx, rx) = tokio::sync::broadcast::channel(4);
    rx
}
