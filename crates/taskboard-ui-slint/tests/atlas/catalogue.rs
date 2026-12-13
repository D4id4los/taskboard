// SPDX-License-Identifier: AGPL-3.0-only

//! The widget-catalogue atlas cells (#1411 chunk 3): the probe window
//! instantiating every exported `ui/widgets/*.slint` component in its
//! documented default state, captured at the three-scale row
//! {0.5, 1.0, 3.0} (the 2026-12-12 Q3 ruling) so per-widget geometry
//! is measurable at the corpus's scale edges (#1460's recorded
//! floor). The probe window does NOT ride the `AppWindow` mount —
//! the head is probe-specific (stage the base-scale before show, push
//! the realized window size, the free-function query family); the
//! tail is the shared `common` pipeline (renderer-presence assert,
//! dump on the same settled frame, compare-or-regen, sidecar
//! byte-identity).
//!
//! The stems carry the REALIZED width (design × scale) per the #1390
//! law; the design-logical window is constant 1000×1400, so
//! reachability is constant-true. The catalogue has no clock-derived
//! content (all demo text is static ASCII literals — the golden
//! tier's text law), so no clock seam is needed; the zone pin and the
//! date mint still ride for uniformity with the atlas law.

use crate::common::{self, Cell};
use crate::settle_hooks::SettleHook::Trivial;
use crate::support;
use crate::support::driver::SlintDriver;
use crate::support::golden_compare::Rgba8Image;

include!(concat!(env!("OUT_DIR"), "/widget_catalogue_probe.rs"));

use slint::ComponentHandle as _;

/// The catalogue's manifest provenance strings.
const CATALOGUE_FIXTURE: &str =
    "widget_catalogue_probe.slint composition (45 exported widget components)";
const CATALOGUE_STATE: &str =
    "widget catalogue probe window; all exported widgets at documented defaults";

/// The catalogue rows mint through a macro (the atlas cell-table
/// precedent): one row per ruled scale, the axes explicit — never a
/// nested loop.
macro_rules! catalogue_cells {
    ($(($name:literal, $scale:literal, $width:literal, $height:literal)),* $(,)?) => {
        &[$(
            common::cell($name, $scale, $width, $height, Trivial, CATALOGUE_STATE),
        )*]
    };
}

/// The three-scale row (the Q3 ruling): stems carry the realized
/// width — design 1000×1400 logical at each scale.
pub(super) const CATALOGUE_CELLS: &[Cell] = catalogue_cells![
    ("widget-catalogue-0.5-500", 0.5, 500, 700),
    ("widget-catalogue-1.0-1000", 1.0, 1000, 1400),
    ("widget-catalogue-3.0-3000", 3.0, 3000, 4200),
];

/// The catalogue capture job (the settle table's subject: the trivial
/// settle — the probe has no facts seam; the entry is the law's
/// record, the two clock passes below are its execution).
fn capture_catalogue_cells(_driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in CATALOGUE_CELLS {
        run_catalogue_cell(cell, capture_date, regen);
    }
}

/// The widget catalogue cells hold across the three ruled scales
/// (T-2): per cell, the exact staged snapshot size, the comparator
/// match, the sidecar byte-identity, and the dump's structural facts
/// — non-empty, sorted, every row a finite rect at a default-state
/// opacity (0 or 1 — the hidden tooltip default is a legitimate row;
/// the assertion below states the law).
#[test]
fn the_widget_catalogue_cells_hold_across_the_three_scales() {
    common::run_capture_job(capture_catalogue_cells);
}

/// One catalogue cell's probe-specific job: instantiate the probe
/// window ON the driver thread (the platform lives there), stage the
/// base-scale BEFORE show (a staged-after-show cell captures a
/// mixed-scale frame the comparator would pin wrongly), push the
/// realized size, settle trivially, then the shared tail — snapshot
/// with the renderer-presence assert, dump on the same settled frame,
/// compare-or-regen with the sidecar byte-identity pin.
fn run_catalogue_cell(cell: &Cell, capture_date: &str, regen: bool) {
    let window = WidgetCatalogueProbe::new().expect("the catalogue probe window instantiates");
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)] // the staged base-scale
    let staged_scale = cell.scale as f32;
    window.set_catalogue_scale(staged_scale);
    window.show().expect("show on the testing platform");
    // The authoritative window push: design × scale px (the testing
    // platform's scale factor is 1, so logical == physical).
    #[allow(clippy::cast_precision_loss)] // UI-scale px values
    let (width, height) = (cell.width as f32, cell.height as f32);
    window
        .window()
        .set_size(slint::LogicalSize::new(width, height));
    // The trivial settle, executed (two passes: the resize handler
    // and the tree instantiation land on their own clock ticks —
    // the probes' settle shape).
    support::driver::advance_probe_clock(0);
    support::driver::advance_probe_clock(0);

    let buffer = window.window().take_snapshot().expect(
        "the software renderer captures the catalogue probe \
                 (renderer-presence contract)",
    );
    let snapshot = Rgba8Image::new(buffer.width(), buffer.height(), buffer.as_bytes().to_vec());
    assert_eq!(
        (snapshot.width, snapshot.height),
        (cell.width, cell.height),
        "renderer-presence contract at {}: the headless software renderer \
         must capture the exact staged window size",
        cell.name
    );

    let rows = support::atlas_dump::dump_sorted(&window);
    assert!(
        !rows.is_empty(),
        "catalogue cell {} dumps rows over the instantiated widgets",
        cell.name
    );
    assert!(
        support::atlas_dump::is_sorted_by_sidecar_order(&rows),
        "catalogue cell {} dumps in the sidecar total order",
        cell.name
    );
    for (index, row) in rows.iter().enumerate() {
        assert!(
            row.rect.x.is_finite()
                && row.rect.y.is_finite()
                && row.rect.w.is_finite()
                && row.rect.h.is_finite(),
            "catalogue cell {} row {index} carries a finite rect",
            cell.name
        );
        // The default-state visibility law is two-valued: a row is
        // fully visible (1.0) or a HIDDEN DEFAULT (0.0 — the
        // tooltip's documented closed state). The chunk plan's T-2
        // draft asserted unit opacity for every row, predicting the
        // anonymous-drop rule would remove the hidden tooltip; it
        // does not — Slint's debug info auto-names unnamed
        // instances, so the hidden row survives the mint with its
        // zero opacity. A PARTIAL-opacity row would mean a
        // non-default state leaking into the catalogue, and stays
        // the typed failure.
        #[allow(clippy::float_cmp)] // the default-state contract is exact
        {
            assert!(
                row.opacity == 1.0 || row.opacity == 0.0,
                "catalogue cell {} row {index} renders at a default-state opacity (0 or 1), got {}",
                cell.name,
                row.opacity
            );
        }
    }

    let png = common::goldens_dir().join(format!("{}.png", cell.name));
    if regen {
        common::write_cell(
            &png,
            cell,
            CATALOGUE_FIXTURE,
            &rows,
            &snapshot,
            capture_date,
        );
        return;
    }
    common::assert_cell_matches_committed(&png, &snapshot);
    common::verify_sidecar_against_capture(cell, &rows);
}

/// T-1 — the source-level two-sided census (the settle guard's
/// string-table shape): every `export component` name under
/// `ui/widgets/*.slint` must appear in the probe's source. Source
/// addressing, not a UI-copy assertion — the census pins the probe's
/// completeness so a widget added later fails here until the probe
/// grows.
#[test]
fn every_exported_widget_appears_in_the_catalogue_probe() {
    let widgets_dir =
        std::path::PathBuf::from(format!("{}/ui/widgets", env!("CARGO_MANIFEST_DIR")));
    let mut exported: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(&widgets_dir).expect("the widgets dir is readable") {
        let path = entry.expect("a dir entry").path();
        if path.extension().is_some_and(|ext| ext == "slint") {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{} readable: {error}", path.display()));
            for line in source.lines() {
                let Some(rest) = line.trim().strip_prefix("export component ") else {
                    continue;
                };
                let name: String = rest
                    .chars()
                    .take_while(|ch| ch.is_alphanumeric() || *ch == '_')
                    .collect();
                if !name.is_empty() {
                    exported.push(name);
                }
            }
        }
    }
    assert!(
        !exported.is_empty(),
        "the widget census finds exported components"
    );
    let probe_source = include_str!("../widget_catalogue_probe.slint");
    for name in &exported {
        assert!(
            probe_source.contains(name),
            "the catalogue probe instantiates the exported widget {name}"
        );
    }
}
