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
//! pin (dispatch plan §2.7). The regen protocol is the corpus's,
//! under the #2171 single-job contract: regenerate exactly one
//! capture job per run — `scripts/regen-atlas-goldens.sh <job>` is
//! the citable spelling (it sets `TASKBOARD_REGEN_GOLDENS=1` and
//! `TASKBOARD_REGEN_JOB=<job>`; the harness refuses every other
//! spelling before it renders) — which rewrites that job's PNGs,
//! upserts the manifest rows, writes the sidecars, and fails
//! afterwards, so a regen run can never pass. The red-at-the-marker
//! run plus the PNG + sidecar diff review is the expected shape
//! (`docs/testing_strategy.org` §7 Tier 3).
//!
//! The capture pipeline lives in `common.rs` (chunk 3's D-2
//! extraction — one definition, every atlas member a consumer).

use taskboard_ui_slint::actions::ActionId;

use crate::common::Cell;
use crate::common::{self, SurfaceMeta, cell};
use crate::settle_hooks::SettleHook::{TodayFacts, Trivial};
use crate::support::driver::SlintDriver;

/// The manifest `state` strings, matching the corpus's existing
/// entries verbatim where a stem already has one (the chunk plan D-1's
/// attach path): the matrix cells carry the matrix provenance, the
/// four base-scale-sweep cells keep their #1462 sweep provenance.
pub(super) const BOARD_STATE: &str = "board view; two stacks, label chips + recur + reminder badges, degraded sync, second board in the bar, running-timer chip";
const BOARD_SWEEP_STATE: &str = "board view; the base-scale sweep (#1462; enriched base)";
pub(super) const TODAY_STATE: &str =
    "today view; overdue rows per board, tracked-time chip, enriched base";
const TODAY_SWEEP_STATE: &str = "today view; the base-scale sweep (#1462; enriched base)";
pub(super) const TASK_VIEW_STATE: &str = "task detail; header/summary/description regions (enriched base; 2026-11-26 #1435 vertical space-2 editor inset)";

pub(super) const BOARD_META: SurfaceMeta = SurfaceMeta {
    fixture: "golden_state_enriched_at(PINNED_NOW)",
    escape: &[ActionId::NavFocusBoard],
    mount: common::mount_enriched_board,
    verify: common::no_precondition,
};

pub(super) const TODAY_META: SurfaceMeta = SurfaceMeta {
    fixture: "today_overdue_enriched_at(PINNED_NOW)",
    escape: &[],
    mount: common::mount_overdue_today,
    verify: common::no_precondition,
};

pub(super) const TASK_VIEW_META: SurfaceMeta = SurfaceMeta {
    fixture: "golden_state_enriched_at(PINNED_NOW)",
    escape: &[
        ActionId::NavFocusBoard,
        ActionId::NavFirstItem,
        ActionId::TaskEdit,
    ],
    mount: common::mount_enriched_board,
    verify: common::no_precondition,
};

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
/// The task-view rows mint through a macro: every cell shares the
/// trivial settle and the task-view state string, and rustfmt explodes
/// a six-argument `cell(..)` call into seven lines — fourteen such
/// calls read as 104 lines of copy-paste (and trip the duplication
/// gate on exactly that). The invocation keeps one row per cell: the
/// grid stays explicit data (the chunk plan D-7), not a nested loop.
macro_rules! task_view_cells {
    ($(($name:literal, $scale:literal, $width:literal, $height:literal)),* $(,)?) => {
        &[$(
            cell($name, $scale, $width, $height, Trivial, TASK_VIEW_STATE),
        )*]
    };
}

pub(super) const TASK_VIEW_CELLS: &[Cell] = task_view_cells![
    ("task-view-0.5-900", 0.5, 1000, 900),
    ("task-view-1.0-900", 1.0, 1000, 900),
    ("task-view-1.5-900", 1.5, 1000, 900),
    ("task-view-2.0-900", 2.0, 1000, 900),
    ("task-view-0.5-600-900", 0.5, 600, 900),
    ("task-view-0.5-1500-900", 0.5, 1500, 900),
    ("task-view-1.0-600-900", 1.0, 600, 900),
    ("task-view-1.0-1500-900", 1.0, 1500, 900),
    ("task-view-1.5-1500-900", 1.5, 1500, 900),
    ("task-view-2.0-1500-900", 2.0, 1500, 900),
    ("task-view-0.5-700", 0.5, 1000, 700),
    ("task-view-0.5-600-700", 0.5, 600, 700),
    ("task-view-1.0-700", 1.0, 1000, 700),
    ("task-view-1.0-600-700", 1.0, 600, 700),
];

/// The task-view mid-scale short cell (#1837): the 1.5 row's height-700
/// sample, the one reachable cell the 14-cell table above misses (width
/// 1000/1.5 ≈ 666.7 ≥ 480, height 700/1.5 ≈ 466.7 ≥ 400 — the manifest
/// header's reachability law, `app-window.slint` min 480/400 px ×
/// base-scale).
///
/// Deliberately a ONE-CELL capture job, not a row in
/// [`TASK_VIEW_CELLS`] (the chunk-A #1961 precedent,
/// `capture_habit_edit_readonly_cell` + `HABIT_EDIT_READONLY_CELLS`):
/// the regen path re-renders EVERY cell of the filtered capture job
/// with the per-run minted capture date, so a regen of the 14-cell
/// matrix job would date-bump 14 committed sidecars; this job's only
/// regen filter touches exactly the new cell's files.
pub(super) const TASK_VIEW_MID_SHORT_CELLS: &[Cell] =
    task_view_cells![("task-view-1.5-700", 1.5, 1000, 700)];

/// The board atlas cells hold across the primary matrix: every board
/// cell captures, comparator-compares (or regenerates), and verifies
/// its sidecar against the settled frame.
#[test]
fn the_board_atlas_cells_hold_across_the_primary_matrix() {
    common::run_capture_job(
        "the_board_atlas_cells_hold_across_the_primary_matrix",
        capture_board_cells,
    );
}

/// The today atlas cells hold across the primary matrix (the settled
/// `TodayFacts` frame on every cell).
#[test]
fn the_today_atlas_cells_hold_across_the_primary_matrix() {
    common::run_capture_job(
        "the_today_atlas_cells_hold_across_the_primary_matrix",
        capture_today_cells,
    );
}

/// The task-view atlas cells hold across the scale × width × height
/// matrix (Tier P + the Tier H short row — one surface, both tiers).
#[test]
fn the_task_view_atlas_cells_hold_across_the_scale_width_height_matrix() {
    common::run_capture_job(
        "the_task_view_atlas_cells_hold_across_the_scale_width_height_matrix",
        capture_task_view_cells,
    );
}

/// The task-view mid-scale short cell holds (#1837): the one-cell job
/// captures, comparator-compares (or regenerates), and verifies its
/// sidecar against the settled frame — the same walk (`TASK_VIEW_META`)
/// at the 1.5 × 1000 × 700 axes.
#[test]
fn the_task_view_mid_short_atlas_cell_holds() {
    common::run_capture_job(
        "the_task_view_mid_short_atlas_cell_holds",
        capture_task_view_mid_short_cell,
    );
}

/// The board surface's capture job (the settle table's subject: the
/// trivial settle).
fn capture_board_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in BOARD_CELLS {
        common::per_cell_capture(driver, cell, &BOARD_META, capture_date, regen);
    }
}

/// The today surface's capture job (the settle table's subject: the
/// `TodayFacts` quiescence settle).
fn capture_today_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in TODAY_CELLS {
        common::per_cell_capture(driver, cell, &TODAY_META, capture_date, regen);
    }
}

/// The task-view surface's capture job (Tier P + Tier H cells; the
/// trivial settle).
fn capture_task_view_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in TASK_VIEW_CELLS {
        common::per_cell_capture(driver, cell, &TASK_VIEW_META, capture_date, regen);
    }
}

/// The mid-scale short cell's own capture job (the one-cell pattern's
/// reason lives on [`TASK_VIEW_MID_SHORT_CELLS`]; the trivial settle).
fn capture_task_view_mid_short_cell(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in TASK_VIEW_MID_SHORT_CELLS {
        common::per_cell_capture(driver, cell, &TASK_VIEW_META, capture_date, regen);
    }
}
