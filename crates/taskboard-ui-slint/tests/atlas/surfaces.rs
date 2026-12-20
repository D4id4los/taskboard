// SPDX-License-Identifier: AGPL-3.0-only

//! The atlas Tier S surface completions (#1411 chunk 3): the four
//! no-golden surfaces — the status panel, the export dialog, the
//! habit-history overlay, the stack-detail view — each at the regular
//! reference cell (scale 1.0, width 1000, height 900; design-logical
//! 1000×900, reachable by the manifest header's arithmetic) with a
//! `.geometry.toml` sidecar.
//!
//! Every surface opens the way a user does — typed action dispatches
//! through the adapter, never a `current-view` poke — and each job
//! gates its capture on a TYPED precondition after the walk-in and
//! before the window push (the chunk plan D-3): the dialog surfaces'
//! preconditions are the mount facts (`get_export_dialog_mounted` /
//! `get_habit_history_open`), the view surfaces' are the view enum.
//! The precondition is what keeps a cell honest — a walk-in that
//! landed on the wrong surface would otherwise pixel-compare clean
//! after regen.
//!
//! Host chrome rows (the dialog host, the scrim, the buttons) appear
//! in the export/habit sidecars — expected, not noise (dispatch plan
//! §6 trap). The capture pipeline is the shared `common` definition;
//! the regen protocol and the clock/zone pins ride with it.

use std::sync::Arc;

use arc_swap::ArcSwap;
use taskboard_ui_slint::UiHandle;
use taskboard_ui_slint::View;
use taskboard_ui_slint::actions::ActionId;

use crate::common::{self, Cell, SurfaceMeta};
use crate::settle_hooks::SettleHook::Trivial;
use crate::support;
use crate::support::driver::{DriverOptions, JourneyDriver as _, SlintDriver};
use crate::support::fixture;

/// The status panel's manifest `state` string (the provenance the
/// manifest row records).
const STATUS_PANEL_STATE: &str =
    "status panel; the pushed diagnostics view, documented default facts";
/// The export dialog's manifest `state` string.
const EXPORT_DIALOG_STATE: &str = "export dialog; the modal host defaults over the enriched board";
/// The habit-history overlay's manifest `state` string.
const HABIT_HISTORY_STATE: &str = "habit history; the history overlay over today's habit at quota";
/// The stack-detail view's manifest `state` string.
const STACK_VIEW_STATE: &str = "stack detail; the first-stack subject over the enriched base";

/// Typed precondition (the D-3 law): the status panel is the pushed
/// view — the view enum is the typed outcome.
fn verify_status_view(handle: &UiHandle) {
    assert_eq!(
        handle.window().get_current_view(),
        View::Status,
        "the status-panel walk-in lands on the pushed status view"
    );
}

/// Typed precondition: the export dialog's host-mounted mount fact.
fn verify_export_dialog_mounted(handle: &UiHandle) {
    assert!(
        handle.window().get_export_dialog_mounted(),
        "the export-dialog walk-in mounts the modal host"
    );
}

/// Typed precondition: the habit-history overlay's mount fact — the
/// guard that keeps the cell honest on the view-dependent chord (the
/// Today `HabitHistory` binding flips to `TaskTrackEntries` without a
/// habit walk subject, `src/adapter/sync.rs`).
fn verify_habit_history_open(handle: &UiHandle) {
    assert!(
        handle.window().get_habit_history_open(),
        "the habit-history walk-in opens the overlay (the walk cursor sits on a habit row)"
    );
}

/// Typed precondition: the `NavNextView` cycle's stack-detail stop —
/// the step arm resolves the first stack as subject even without
/// focus (`src/view_state.rs`).
fn verify_stack_view(handle: &UiHandle) {
    assert_eq!(
        handle.window().get_current_view(),
        View::StackDetail,
        "the view cycle lands on stack detail"
    );
}

/// The today fixture plus one habit carried to its quota — the
/// habit-history cell's mount. A probe-local mint: the corpus's
/// `wave2_habits_state` is private to the golden-visuals binary and
/// the corpus stays untouched (the chunk plan D-3); this copy of the
/// habit/event fixture shape is named with its reason per the
/// duplication-gate law.
fn mount_today_with_habit_at_quota() -> taskboard_domain::AppState {
    use taskboard_domain::habit::{Habit, HabitClocks};
    use taskboard_domain::{HabitId, NonZeroCount};

    let mut state = fixture::today_overdue_enriched_at(fixture::PINNED_NOW);
    let board = state
        .boards
        .keys()
        .next()
        .copied()
        .expect("the fixture board");
    let habit = Habit {
        id: HabitId::from_uuid(uuid::Uuid::from_u128(u128::try_from(0xB000).unwrap_or(0))),
        board,
        title: "hydrate".to_owned(),
        description: String::new(),
        target: taskboard_domain::HabitTarget::PerDay(NonZeroCount::new(1).expect("quota >= 1")),
        order: 0,
        anchor_time: None,
        anchor_day: None,
        scheduled_days: None,
        reminder: None,
        clocks: HabitClocks::all(fixture::PINNED_NOW),
        continued_from: None,
        deleted: false,
        paused_until: None,
        by: None,
        pause_span: None,
    };
    let id = habit.id;
    state.habits.habits.insert(id, habit);
    fixture::seed_completions(
        &mut state,
        id,
        fixture::PINNED_NOW,
        fixture::PINNED_NOW.date_naive(),
        1,
    );
    state
}

const STATUS_PANEL_META: SurfaceMeta = SurfaceMeta {
    fixture: "golden_state_enriched_at(PINNED_NOW)",
    escape: &[ActionId::StatusPanelOpen],
    mount: common::mount_enriched_board,
    verify: verify_status_view,
};

const EXPORT_DIALOG_META: SurfaceMeta = SurfaceMeta {
    fixture: "golden_state_enriched_at(PINNED_NOW)",
    escape: &[ActionId::ExportDialogOpen],
    mount: common::mount_enriched_board,
    verify: verify_export_dialog_mounted,
};

const HABIT_HISTORY_META: SurfaceMeta = SurfaceMeta {
    fixture: "today_overdue_enriched_at(PINNED_NOW) + one habit at quota",
    escape: &[ActionId::NavLastItem, ActionId::HabitHistory],
    mount: mount_today_with_habit_at_quota,
    verify: verify_habit_history_open,
};

const STACK_VIEW_META: SurfaceMeta = SurfaceMeta {
    fixture: "golden_state_enriched_at(PINNED_NOW)",
    // The cycle from the mounted Today default: Today → Board →
    // StackDetail (the `step_view` order) — two presses.
    escape: &[ActionId::NavNextView, ActionId::NavNextView],
    mount: common::mount_enriched_board,
    verify: verify_stack_view,
};

/// The Tier S rows mint through a macro (the `task_view_cells!`
/// precedent): every cell shares the reference axes (1.0 / 1000 /
/// 900) and the trivial settle, and rustfmt explodes a six-argument
/// `cell(..)` call into seven lines — four such calls read as
/// copy-paste (and trip the duplication gate on exactly that). The
/// invocation keeps one row per cell: the grid stays explicit data,
/// not a nested loop.
macro_rules! tier_s_cells {
    ($(($name:literal, $state:expr)),* $(,)?) => {
        &[$(
            common::cell($name, 1.0, 1000, 900, Trivial, $state),
        )*]
    };
}

/// Tier S — status-panel at the regular reference cell.
pub(super) const STATUS_PANEL_CELLS: &[Cell] =
    tier_s_cells![("status-panel-1.0-1000", STATUS_PANEL_STATE)];

/// Tier S — export-dialog at the regular reference cell.
pub(super) const EXPORT_DIALOG_CELLS: &[Cell] =
    tier_s_cells![("export-dialog-1.0-1000", EXPORT_DIALOG_STATE)];

/// Tier S — habit-history at the regular reference cell.
pub(super) const HABIT_HISTORY_CELLS: &[Cell] =
    tier_s_cells![("habit-history-1.0-1000", HABIT_HISTORY_STATE)];

/// Tier S — stack-view at the regular reference cell.
pub(super) const STACK_VIEW_CELLS: &[Cell] =
    tier_s_cells![("stack-view-1.0-1000", STACK_VIEW_STATE)];

/// The status panel's capture job (the settle table's subject: the
/// trivial settle).
fn capture_status_panel_cell(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in STATUS_PANEL_CELLS {
        common::per_cell_capture(driver, cell, &STATUS_PANEL_META, capture_date, regen);
    }
}

/// The export dialog's capture job (the settle table's subject: the
/// trivial settle).
fn capture_export_dialog_cell(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in EXPORT_DIALOG_CELLS {
        common::per_cell_capture(driver, cell, &EXPORT_DIALOG_META, capture_date, regen);
    }
}

/// The habit-history overlay's capture job (the settle table's
/// subject: the trivial settle).
fn capture_habit_history_cell(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in HABIT_HISTORY_CELLS {
        common::per_cell_capture(driver, cell, &HABIT_HISTORY_META, capture_date, regen);
    }
}

/// The stack-detail view's capture job (the settle table's subject:
/// the trivial settle).
fn capture_stack_view_cell(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in STACK_VIEW_CELLS {
        common::per_cell_capture(driver, cell, &STACK_VIEW_META, capture_date, regen);
    }
}

/// The status panel atlas cell holds: capture, comparator-compare (or
/// regenerate), and verify the sidecar against the settled frame.
#[test]
fn the_status_panel_atlas_cell_holds() {
    common::run_capture_job(capture_status_panel_cell);
}

/// The export dialog atlas cell holds.
#[test]
fn the_export_dialog_atlas_cell_holds() {
    common::run_capture_job(capture_export_dialog_cell);
}

/// The habit-history atlas cell holds.
#[test]
fn the_habit_history_atlas_cell_holds() {
    common::run_capture_job(capture_habit_history_cell);
}

/// The stack-view atlas cell holds.
#[test]
fn the_stack_view_atlas_cell_holds() {
    common::run_capture_job(capture_stack_view_cell);
}

/// The stack-detail title's geometry law (#1909, operator ruling
/// 2026-12-13): the title box keeps `Theme.space-3` between both of
/// its horizontal edges and the card region's edges, and the title is
/// horizontally centred within the region. The oracle is the settled
/// atlas dump's typed geometry — no text assertions; the glyph-ink
/// half of the law rides the cell's PNG comparator
/// (`the_stack_view_atlas_cell_holds`).
#[test]
fn the_stack_view_title_sits_inset_and_centred() {
    // `Theme.space-3` (12px * base-scale) at the reference cell's
    // scale 1.0 — the both-side inset floor (#1909).
    const TITLE_INSET_PX: f32 = 12.0;
    // The centre law's tolerance: the G2 ladder-tolerance analogue
    // (half a logical px).
    const CENTRE_TOLERANCE_PX: f32 = 0.5;

    // The atlas cell's mount, copied with its reason (the
    // duplication-gate law; the `mount_today_with_habit_at_quota`
    // precedent): `per_cell_capture` is the golden pipeline (PNG
    // compare + sidecar verify) and cannot host a plain geometry
    // assertion, so this test re-plays the stack-view cell's mount
    // and walk-in and asserts the settled dump directly.
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        |driver: &mut SlintDriver| {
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
            // The cell's walk-in (STACK_VIEW_META's escape chain):
            // Today → Board → StackDetail, two presses.
            handle.dispatch_action(ActionId::NavNextView);
            handle.dispatch_action(ActionId::NavNextView);
            driver.advance_time(0); // instantiate conditionals + deliver the walk-in's writes
            driver.set_window_size(1000, 900);
            crate::settle_hooks::settle(driver, &handle, Trivial);

            let rows = support::atlas_dump::dump_sorted(handle.window());
            let regions: Vec<_> = rows
                .iter()
                .filter(|row| row.type_name == "StackView")
                .collect();
            assert_eq!(
                regions.len(),
                1,
                "exactly one StackView region row in the settled dump"
            );
            let region = regions[0];
            // The title is the region-top text row: the RoleText whose
            // top edge coincides with the region's (the sidecar pins
            // both at y 64 at this cell). Exactly one row qualifies —
            // two candidates would mean an ambiguous locator, which
            // must fail loudly, never silently pick.
            #[allow(clippy::float_cmp)]
            // exact: one settled dump pass; the sidecar pins both tops at 64.000
            let titles: Vec<_> = rows
                .iter()
                .filter(|row| {
                    row.type_name == "RoleText" && row.role == "Text" && row.rect.y == region.rect.y
                })
                .collect();
            assert_eq!(
                titles.len(),
                1,
                "exactly one region-top RoleText row to address as the title"
            );
            let title = titles[0];

            let left_gap = title.rect.x - region.rect.x;
            assert!(
                left_gap >= TITLE_INSET_PX,
                "the title box keeps Theme.space-3 on the left of the card (gap {left_gap})",
            );
            let right_gap = (region.rect.x + region.rect.w) - (title.rect.x + title.rect.w);
            assert!(
                right_gap >= TITLE_INSET_PX,
                "the title box keeps Theme.space-3 on the right of the card (gap {right_gap})",
            );
            let centre_offset =
                (title.rect.x + title.rect.w / 2.0) - (region.rect.x + region.rect.w / 2.0);
            assert!(
                centre_offset.abs() <= CENTRE_TOLERANCE_PX,
                "the title box is centred in the card (offset {centre_offset})",
            );
        },
    );
}

// ---- The breakpoint-variant audit (the chunk plan §4) --------------

/// The seven wave-1 surfaces (#1312's list) and their scale-1.0
/// breakpoint variants: the audit's table as data. Zero gaps at plan
/// time — the audit adds no captures; the check keeps the invariant
/// enforced so a variant going missing (or a new wave-1 surface
/// landing without its pair) fails here.
const WAVE1_BREAKPOINT_STEMS: &[&str] = &[
    "action-menu-1.0-600",
    "action-menu-1.0-1500",
    "search-palette-1.0-600",
    "search-palette-1.0-1500",
    "capture-overlay-1.0-600",
    "capture-overlay-1.0-1500",
    "review-walk-1.0-600",
    "review-walk-1.0-1500",
    "settings-1.0-600",
    "settings-1.0-1500",
    "plan-next-day-1.0-600",
    "plan-next-day-1.0-1500",
    "alarm-window-1.0-600",
    "alarm-window-1.0-1500",
];

/// T-4 — every wave-1 surface commits its breakpoint variants (the
/// chunk plan §4's table check): the committed PNG exists for each of
/// the 14 stems. File-existence and stem facts only — no pixel work,
/// the comparator already governs these cells.
#[test]
fn every_wave1_surface_commits_its_breakpoint_variants() {
    let goldens = common::goldens_dir();
    for stem in WAVE1_BREAKPOINT_STEMS {
        let png = goldens.join(format!("{stem}.png"));
        assert!(
            png.is_file(),
            "wave-1 breakpoint variant {stem} is committed"
        );
    }
}
