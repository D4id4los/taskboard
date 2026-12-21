// SPDX-License-Identifier: AGPL-3.0-only

//! The shared atlas cell pipeline (chunk 3's D-2 extraction): the
//! cell data types, the one ordered capture job, and the compare /
//! regen / sidecar helpers that every atlas member consumes. Extracted
//! once from `primary.rs` — bodies byte-identical — so the `SonarCloud`
//! duplication gate sees one definition instead of per-member copies
//! (the chunk-2 lesson: copied helpers failed the >3% new-code gate).
//!
//! The one ordered capture job of the atlas (dispatch plan §2.3):
//! mount under the pinned clock → typed view escape → conditional
//! pass → window push → settle → snapshot (with the renderer-presence
//! assert) → dump on the SAME settled frame → compare-or-regen. The
//! order is load-bearing: settle precedes BOTH the snapshot and the
//! dump (#1336).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use arc_swap::ArcSwap;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;

use crate::settle_hooks::{self, SettleHook};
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
pub(super) const fn cell(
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
/// walk order, the fixture mount itself (never a `current-view` poke —
/// the corpus's dispatch-action law), and the typed precondition the
/// job asserts after the walk-in and BEFORE the window push (the
/// chunk-3 D-3 law: the capture gates on the surface actually being
/// open — a typed model read, never text — so a walk-in that landed
/// somewhere else fails loudly instead of recording the wrong frame).
pub(super) struct SurfaceMeta {
    pub fixture: &'static str,
    pub escape: &'static [ActionId],
    pub mount: fn() -> taskboard_domain::AppState,
    pub verify: fn(&taskboard_ui_slint::UiHandle),
}

/// The chunk-2 surfaces' no-op precondition: their escape chains land
/// on root views whose capture is the chain's own outcome (the
/// primary matrix predates the D-3 precondition law; nothing to
/// gate).
pub(super) fn no_precondition(_: &taskboard_ui_slint::UiHandle) {}

/// The shared matrix-test body: the zone pin, the capture date minted
/// once per test (the chunk plan D-6 — the regen call site mints it,
/// never `atlas_dump`, never per cell), the one-platform driver job,
/// then the regen marker — a regen run can never pass.
pub(super) fn run_capture_job(capture: fn(&mut SlintDriver, &str, bool)) {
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

/// The per-cell work of a surface job (deliberately not a `capture_*`
/// fn so the settle guard's bijection stays 1:1 with the surface
/// jobs): the shared private pipeline from the chunk-2 primary
/// matrix, now the atlas's shared definition.
pub(super) fn per_cell_capture(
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
    driver.advance_time(0); // instantiate conditionals + deliver the walk-in's writes
    // The typed precondition, after the walk-in (and its delivery
    // pass) and before the window push (the D-3 order — the journeys'
    // dispatch → advance → assert shape): the capture refuses to run
    // on a frame that is not the surface it names.
    (surface.verify)(&handle);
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
        write_cell(&png, cell, surface.fixture, &rows, &snapshot, capture_date);
        return;
    }
    assert_cell_matches_committed(&png, &snapshot);
    verify_sidecar_against_capture(cell, &rows);
}

/// The custom-window snapshot head (the catalogue probe's shape,
/// shared with the legacy remount's alarm window — a subject window
/// that does not ride the `AppWindow` mount): snapshot the window off
/// the settled frame, then the renderer-presence assert FIRST
/// (§10/stress §3.5's silent-fallback warning: silence is not
/// success). One definition instead of per-member copies — the
/// chunk-2 lesson; the copied 18-line block failed the >3% new-code
/// duplication gate on the legacy remount (#1879).
pub(super) fn snapshot_with_presence_assert(
    window: &impl slint::ComponentHandle,
    name: &str,
    width: u32,
    height: u32,
) -> Rgba8Image {
    let buffer = window
        .window()
        .take_snapshot()
        .expect("the software renderer captures the window (renderer-presence contract)");
    let snapshot = Rgba8Image::new(buffer.width(), buffer.height(), buffer.as_bytes().to_vec());
    assert_eq!(
        (snapshot.width, snapshot.height),
        (width, height),
        "renderer-presence contract at {name}: the headless software renderer \
         must capture the exact window size"
    );
    snapshot
}

/// The custom `AppWindow` heads' shared mount (the legacy remount's
/// `mount_remount_board` hoisted here under its cell-facing name — the
/// chunk-3 D-2 "extracted once, bodies byte-identical" law: ONE
/// definition instead of a per-member copy that trips the
/// `SonarCloud` duplication gate; #2083's form-face cell consumes the
/// same head): the enriched board under the clock-pinned capture
/// settings, bound to the driver.
pub(super) fn mount_app_window_cell(driver: &mut SlintDriver) -> taskboard_ui_slint::UiHandle {
    let state = Arc::new(ArcSwap::from_pointee(mount_enriched_board()));
    let (commands, _engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&state));
    let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
    let handle = taskboard_ui_slint::mount(
        state,
        dummy_signals(),
        dummy_system(),
        commands,
        requests_tx,
        scale_settings(1.0),
        detached_health(),
        detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    driver.bind(&handle);
    handle
}

/// The custom `AppWindow` heads' shared tail (the legacy remount's
/// `finish_remount_cell` hoisted here under its cell-facing name, the
/// same chunk-3 D-2 law; #2083's form-face cell consumes the same
/// tail): window push, settle, the renderer-presence assert, the dump
/// on the SAME settled frame, compare-or-regen, sidecar byte-identity.
pub(super) fn finish_app_window_cell(
    driver: &mut SlintDriver,
    handle: &taskboard_ui_slint::UiHandle,
    cell: &Cell,
    fixture_name: &str,
    capture_date: &str,
    regen: bool,
) {
    driver.set_window_size(cell.width, cell.height);
    settle_hooks::settle(driver, handle, cell.hook);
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
        write_cell(&png, cell, fixture_name, &rows, &snapshot, capture_date);
        return;
    }
    assert_cell_matches_committed(&png, &snapshot);
    verify_sidecar_against_capture(cell, &rows);
}

/// The compare path's pixel half: the committed PNG decodes and
/// matches the snapshot at the corpus's budgets (the comparator
/// governs every atlas cell — dispatch plan §2.4). Shared by the
/// `AppWindow` pipeline and the catalogue probe's job.
pub(super) fn assert_cell_matches_committed(png: &Path, snapshot: &Rgba8Image) {
    let bytes = std::fs::read(png)
        .unwrap_or_else(|error| panic!("atlas cell {} readable: {error}", png.display()));
    let committed: Rgba8Image =
        golden_compare::decode_png(&bytes).expect("the committed atlas cell decodes as RGBA8");
    golden_compare::matches(&committed, snapshot)
        .unwrap_or_else(|error| panic!("atlas cell {} drifted: {error}", png.display()));
}

/// The regen path (the corpus's protocol): encode + write the PNG,
/// upsert the manifest row, render + write the sidecar. The encoder is
/// deterministic, so re-recording an unchanged attached cell rewrites
/// the same bytes (the chunk plan D-1's safety). The fixture string is
/// the manifest's provenance — the surface metas carry theirs, the
/// catalogue probe carries its own.
pub(super) fn write_cell(
    png: &Path,
    cell: &Cell,
    fixture: &str,
    rows: &[AtlasElement],
    snapshot: &Rgba8Image,
    capture_date: &str,
) {
    let bytes = golden_compare::encode_png(snapshot).expect("encodes");
    std::fs::create_dir_all(png.parent().expect("the goldens dir exists")).expect("dir");
    std::fs::write(png, bytes).expect("writes");
    support::golden_manifest::record(&support::golden_manifest::GoldenEntry {
        name: cell.name.to_owned(),
        fixture: fixture.to_owned(),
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
pub(super) fn verify_sidecar_against_capture(cell: &Cell, rows: &[AtlasElement]) {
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
pub(super) fn axes_of(cell: &Cell) -> Axes {
    Axes {
        scale: cell.scale as f32,
        width: cell.width,
        height: cell.height,
    }
}

pub(super) fn sidecar_path(name: &str) -> PathBuf {
    goldens_dir().join(format!("{name}.geometry.toml"))
}

pub(super) fn goldens_dir() -> PathBuf {
    PathBuf::from(format!("{}/tests/goldens", env!("CARGO_MANIFEST_DIR")))
}

pub(super) fn regen_requested() -> bool {
    std::env::var_os("TASKBOARD_REGEN_GOLDENS").is_some_and(|v| v == "1")
}

/// The capture date, minted once per regen call site (the chunk plan
/// D-6: never inside `atlas_dump` — its doc law — never per cell).
/// Deliberately NOT named `capture_*`: the settle guard reserves that
/// prefix for the capture-fn table's subjects (the guard's doc states
/// the law; `the_settle_guard_pins_the_synthetic_module` pins the
/// exemption).
pub(super) fn minted_capture_date() -> String {
    chrono::Utc::now().date_naive().to_string()
}

/// The golden tier's zone pin (r4 D28): due/scheduled phrases render
/// the device-local wall-clock, and a golden PNG is compared on
/// machines in any zone — the capture pins the process to UTC
/// (cargo-nextest runs each test as its own process, so the set
/// cannot race the lib's lazy `Local`).
pub(super) fn pin_utc_zone() {
    unsafe { std::env::set_var("TZ", "UTC") };
}

pub(super) fn scale_settings(scale: f64) -> UiSettings {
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

pub(super) fn dummy_signals() -> tokio::sync::broadcast::Receiver<taskboard_domain::EngineSignal> {
    let (_tx, rx) = tokio::sync::broadcast::channel(4);
    rx
}

pub(super) fn dummy_system() -> tokio::sync::broadcast::Receiver<taskboard_domain::SystemEvent> {
    let (_tx, rx) = tokio::sync::broadcast::channel(4);
    rx
}

/// The corpus's enriched-board fixture mount (the golden tier's
/// verbatim, shared by the board and task-view metas).
pub(super) fn mount_enriched_board() -> taskboard_domain::AppState {
    fixture::golden_state_enriched_at(fixture::PINNED_NOW).1
}

/// The corpus's overdue-today fixture mount (the golden tier's
/// verbatim).
pub(super) fn mount_overdue_today() -> taskboard_domain::AppState {
    fixture::today_overdue_enriched_at(fixture::PINNED_NOW)
}
