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
/// The habit editor's manifest `state` string (the multi-board desktop
/// posture).
const HABIT_EDIT_STATE: &str = "habit editor; the multi-board desktop posture — the Board row's picker mounted, current board selected";
/// The habit editor's read-only posture's manifest `state` string.
const HABIT_EDIT_READONLY_STATE: &str =
    "habit editor; the single-board read-only posture — the picker unmounted, the board label";
/// The track-entries form face's manifest `state` string (#2083).
const TRACK_ENTRIES_FORM_STATE: &str =
    "track-entries form face; the add form populated (2026-03-15 / 13:00 / 14:30), grid closed";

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

/// Typed precondition (the D-3 law): the habit-edit walk-in opened the
/// editor's multi-board desktop posture — the view routes to the
/// detail host and the Board row's picker mounts (the mount bit is
/// pushed only while the editor's draft lives, `adapter/refresh.rs`).
fn verify_habit_edit_multi_board(handle: &UiHandle) {
    assert_eq!(
        handle.window().get_current_view(),
        View::TaskDetail,
        "the habit-edit walk-in routes to the detail host"
    );
    assert!(
        handle.window().get_habit_board_picker_mounted(),
        "the multi-board desktop posture mounts the Board row's picker"
    );
}

/// Typed precondition: the read-only single-board posture — the
/// picker unmounted and the disabled Board row naming the current
/// board (the label is pushed only while the editor's draft lives, so
/// the pair is the editor-open fact; the `us3_s1` typed shape).
fn verify_habit_edit_readonly(handle: &UiHandle) {
    assert_eq!(
        handle.window().get_current_view(),
        View::TaskDetail,
        "the habit-edit walk-in routes to the detail host"
    );
    assert!(
        !handle.window().get_habit_board_picker_mounted(),
        "the single-board posture keeps the picker unmounted"
    );
    assert!(
        !handle.window().get_habit_board_label().is_empty(),
        "the read-only Board row names the current board"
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

/// The probe-local weekly-habit mint (the habit-edit cells' shared
/// seed, #1961): the corpus's `weekly_habit_on` shape
/// (`journeys_support.rs`) copied with its reason — the atlas binary
/// cannot import the journeys' support module, the
/// `mount_today_with_habit_at_quota` precedent. ONE definition for
/// both habit-edit mounts (the duplication-gate law). The id is the
/// fixed atlas-fixture shape (the 0xB000 convention): habit ids never
/// render, and a fixed mint keeps the cell deterministic by
/// construction.
fn mint_weekly_habit(state: &mut taskboard_domain::AppState, board: taskboard_domain::BoardId) {
    use taskboard_domain::habit::{Habit, HabitClocks};
    use taskboard_domain::{HabitId, NonZeroCount};

    let habit = Habit {
        id: HabitId::from_uuid(uuid::Uuid::from_u128(u128::try_from(0xB001).unwrap_or(0))),
        board,
        title: "long run".to_owned(),
        description: String::new(),
        target: taskboard_domain::HabitTarget::PerWeek(NonZeroCount::new(2).expect("quota >= 1")),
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
    state.habits.habits.insert(habit.id, habit);
}

/// The habit-edit cell's mount (#1961, the multi-board desktop
/// posture): the overdue-today fixture is already two-board; the
/// weekly habit lands on the first live board (canonical order), so
/// the Board row's picker mounts with the current board selected.
fn mount_today_with_weekly_habit() -> taskboard_domain::AppState {
    let mut state = fixture::today_overdue_enriched_at(fixture::PINNED_NOW);
    let board = taskboard_domain::order::live_boards(&state)
        .first()
        .copied()
        .expect("the fixture has a live board")
        .id;
    mint_weekly_habit(&mut state, board);
    state
}

/// The read-only habit-edit cell's mount (#1961): the golden fixture
/// (one board, no due dates — today's rows are the habit alone) plus
/// the same weekly-habit mint (the `us3_s1` seed shape).
fn mount_golden_state_with_weekly_habit() -> taskboard_domain::AppState {
    let (_fixture, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    mint_weekly_habit(&mut state, board);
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

const HABIT_EDIT_META: SurfaceMeta = SurfaceMeta {
    fixture: "today_overdue_enriched_at(PINNED_NOW) + one weekly habit on the first live board",
    // The today rows order tasks then habits (`today_rows`), so the
    // walk's last edge lands on the habit; `HabitEdit` resolves its
    // subject through the walk cursor (the habit-history cell's
    // proven walk shape).
    escape: &[ActionId::NavLastItem, ActionId::HabitEdit],
    mount: mount_today_with_weekly_habit,
    verify: verify_habit_edit_multi_board,
};

const HABIT_EDIT_READONLY_META: SurfaceMeta = SurfaceMeta {
    fixture: "golden_state() + one weekly habit",
    // Same walk shape over the single-board fixture (today's rows are
    // the habit only — no due dates), the read-only posture.
    escape: &[ActionId::NavLastItem, ActionId::HabitEdit],
    mount: mount_golden_state_with_weekly_habit,
    verify: verify_habit_edit_readonly,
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

/// Tier S — habit-edit (multi-board posture) at the regular reference
/// cell.
pub(super) const HABIT_EDIT_CELLS: &[Cell] =
    tier_s_cells![("habit-edit-1.0-1000", HABIT_EDIT_STATE)];

/// Tier S — habit-edit (read-only posture) at the regular reference
/// cell.
pub(super) const HABIT_EDIT_READONLY_CELLS: &[Cell] =
    tier_s_cells![("habit-edit-readonly-1.0-1000", HABIT_EDIT_READONLY_STATE)];

/// Tier S — the track-entries form face (#2083) at the regular
/// reference cell.
pub(super) const TRACK_ENTRIES_FORM_CELLS: &[Cell] =
    tier_s_cells![("track-entries-form-1.0-1000", TRACK_ENTRIES_FORM_STATE)];

/// Typed precondition (the D-3 law): the track-entries form walk-in's
/// full landing — the detail view, the entries overlay over it, the
/// add form staged, the calendar grid closed (its today-highlight is a
/// real-wall-clock pixel, so the grid stays shut in the committed
/// frame; #2083).
fn verify_track_entries_form_open(handle: &UiHandle) {
    assert_eq!(
        handle.window().get_current_view(),
        View::TaskDetail,
        "the track-entries walk-in lands on the task detail"
    );
    assert!(
        handle.window().get_task_model().track_entries_open,
        "the walk-in opens the entries overlay over the detail"
    );
    assert!(
        handle.window().get_track_form_open(),
        "the footer affordance stages the add form"
    );
    assert!(
        !handle.window().get_track_form_grid_open(),
        "the calendar grid stays closed in the committed frame"
    );
}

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

/// The habit editor's capture job (#1961, the multi-board posture;
/// the settle table's subject: the trivial settle).
fn capture_habit_edit_cells(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in HABIT_EDIT_CELLS {
        common::per_cell_capture(driver, cell, &HABIT_EDIT_META, capture_date, regen);
    }
}

/// The read-only habit-edit posture's capture job (#1961; the settle
/// table's subject: the trivial settle).
fn capture_habit_edit_readonly_cell(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in HABIT_EDIT_READONLY_CELLS {
        common::per_cell_capture(driver, cell, &HABIT_EDIT_READONLY_META, capture_date, regen);
    }
}

/// The track-entries form face's capture job (#2083; the settle
/// table's subject: the trivial settle). The form opens only through
/// the footer affordance's typed callback — no `ActionId` routes it —
/// so the shared `per_cell_capture` (escape = `&[ActionId]`) cannot
/// express the walk-in: this is a custom head
/// (`common::mount_app_window_cell`) plus the shared tail
/// (`common::finish_app_window_cell`), the legacy remount's
/// catalogue shape over the hoisted helpers.
fn capture_track_entries_form_cell(driver: &mut SlintDriver, capture_date: &str, regen: bool) {
    for cell in TRACK_ENTRIES_FORM_CELLS {
        let handle = common::mount_app_window_cell(driver);
        // The corpus walk idiom into the walked-into task's detail,
        // then the overlay's menu-reachable opener.
        handle.dispatch_action(ActionId::NavFocusBoard);
        handle.dispatch_action(ActionId::NavFirstItem);
        handle.dispatch_action(ActionId::TaskEdit);
        handle.dispatch_action(ActionId::TaskTrackEntries);
        driver.advance_time(0); // instantiate conditionals + deliver the walk-in's writes
        // The form stages with EMPTY buffers, and an empty date would
        // resolve to real `today` — so all three fields stage their
        // capture-site constants before the snapshot: every rendered
        // byte off the wall clock. The calendar grid stays closed
        // (its today-highlight is a real-wall-clock pixel).
        //
        // The two field kinds paint their staged text through
        // OPPOSITE seams, so the staging straddles the form face's
        // render pass: the date `TextField` paints `initial-text`
        // once at its mount (the widget's one-shot init seed), so its
        // constant stages BEFORE the mount; the `TimeField`s paint
        // through the `changed time-text` push re-seed — no change
        // event fires for a mount-time value — so their constants
        // stage AFTER the mount, where the seed `--:--` → constant
        // transition is what repaints them.
        handle.window().invoke_track_form_add_requested();
        handle
            .window()
            .invoke_track_form_date_edited("2026-03-15".into());
        driver.advance_time(0); // the form face mounts; the date paints the staged constant
        handle
            .window()
            .invoke_track_form_start_edited("13:00".into());
        handle.window().invoke_track_form_end_edited("14:30".into());
        driver.advance_time(0); // deliver the staged time buffers
        verify_track_entries_form_open(&handle);
        common::finish_app_window_cell(
            driver,
            &handle,
            cell,
            "golden_state_enriched_at(PINNED_NOW)",
            capture_date,
            regen,
        );
    }
}

/// The status panel atlas cell holds: capture, comparator-compare (or
/// regenerate), and verify the sidecar against the settled frame.
#[test]
fn the_status_panel_atlas_cell_holds() {
    common::run_capture_job(
        "the_status_panel_atlas_cell_holds",
        capture_status_panel_cell,
    );
}

/// The export dialog atlas cell holds.
#[test]
fn the_export_dialog_atlas_cell_holds() {
    common::run_capture_job(
        "the_export_dialog_atlas_cell_holds",
        capture_export_dialog_cell,
    );
}

/// The habit-history atlas cell holds.
#[test]
fn the_habit_history_atlas_cell_holds() {
    common::run_capture_job(
        "the_habit_history_atlas_cell_holds",
        capture_habit_history_cell,
    );
}

/// The stack-view atlas cell holds.
#[test]
fn the_stack_view_atlas_cell_holds() {
    common::run_capture_job("the_stack_view_atlas_cell_holds", capture_stack_view_cell);
}

/// The habit-edit atlas cell holds (#1961, the multi-board posture).
#[test]
fn the_habit_edit_atlas_cell_holds() {
    common::run_capture_job("the_habit_edit_atlas_cell_holds", capture_habit_edit_cells);
}

/// The habit-edit read-only atlas cell holds (#1961).
#[test]
fn the_habit_edit_readonly_atlas_cell_holds() {
    common::run_capture_job(
        "the_habit_edit_readonly_atlas_cell_holds",
        capture_habit_edit_readonly_cell,
    );
}

/// The track-entries form-face atlas cell holds (#2083).
#[test]
fn the_track_entries_form_atlas_cell_holds() {
    common::run_capture_job(
        "the_track_entries_form_atlas_cell_holds",
        capture_track_entries_form_cell,
    );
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
