// SPDX-License-Identifier: AGPL-3.0-only

//! The per-surface settle law (dispatch plan §2.6): every atlas
//! capture fn has exactly one entry naming its settle hook. A surface
//! with an extent-report pipeline settles to quiescence (the
//! `settle_today_facts` contract), everything else settles trivially
//! (`advance_time`(0) + a pass). One table, one place the law lives.
//! Naming law: the `capture_` prefix is reserved for the table's
//! subjects (`settle_guard`'s doc); helper fns under `tests/atlas/`
//! must not start with it.
//!
//! Chunk 2's captures register here by name, and the bijection guard
//! (`harness_selftest::the_settle_hook_table_bijects_with_the_atlas_
//! captures`) keeps the law structural — a capture fn added without a
//! settle entry fails the suite.

use crate::support::driver::SlintDriver;

/// The settle behaviour a capture must run before its snapshot AND
/// its dump (a dump taken mid-settle poisons the sidecar with
/// mid-layout rects while the PNG — taken after — looks fine; #1336's
/// law, dispatch plan §2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleHook {
    /// Quiescence settle over the `TodayClipFacts` tuple — the
    /// `golden_visuals` settle loop (four unchanged passes, 32-pass
    /// deadline), the shared `support::settle` loop — chunk 2's D-5
    /// duplication decision, consolidated by #1873.
    TodayFacts,
    /// No extent-report pipeline: advance the mock clock once and
    /// pass — the `capture_golden` trivial-settle argument (no
    /// populated sections trivially settles).
    Trivial,
}

/// The capture-fn-name → settle-hook table. Keys are the capture
/// functions' names (the repeater refresh guard's allowlist shape),
/// enforced bijectively against the `fn capture_*` definitions under
/// `tests/atlas/` by the structural guard.
pub const SETTLE_HOOKS: &[(&str, SettleHook)] = &[
    ("capture_board_cells", SettleHook::Trivial),
    ("capture_today_cells", SettleHook::TodayFacts),
    ("capture_task_view_cells", SettleHook::Trivial),
    // The task-view mid-scale short cell (#1837): the one-cell job
    // rides the shared task-view walk — no extent-report pipeline;
    // trivial settle.
    ("capture_task_view_mid_short_cell", SettleHook::Trivial),
    ("capture_status_panel_cell", SettleHook::Trivial),
    ("capture_export_dialog_cell", SettleHook::Trivial),
    ("capture_habit_history_cell", SettleHook::Trivial),
    ("capture_stack_view_cell", SettleHook::Trivial),
    // The habit-edit cells (#1961): both postures settle trivially —
    // no extent-report pipeline behind the editor.
    ("capture_habit_edit_cells", SettleHook::Trivial),
    ("capture_habit_edit_readonly_cell", SettleHook::Trivial),
    // The track-entries form face (#2083): the custom head's staging
    // is typed callbacks over the mounted detail — no extent-report
    // pipeline; trivial settle.
    ("capture_track_entries_form_cell", SettleHook::Trivial),
    ("capture_catalogue_cells", SettleHook::Trivial),
    // The wave-1 legacy remount (#1879, chunk 11): all seven surfaces
    // settle trivially — none runs an extent-report pipeline.
    ("capture_capture_overlay_cells", SettleHook::Trivial),
    ("capture_plan_next_day_cells", SettleHook::Trivial),
    ("capture_review_walk_cells", SettleHook::Trivial),
    ("capture_action_menu_cells", SettleHook::Trivial),
    ("capture_search_palette_cells", SettleHook::Trivial),
    ("capture_settings_cells", SettleHook::Trivial),
    // The settings rest posture's cell (#2032): the one-cell job rides
    // the settings staging's typed seams — no extent-report pipeline;
    // trivial settle.
    ("capture_settings_enabled_cell", SettleHook::Trivial),
    ("capture_alarm_window_cells", SettleHook::Trivial),
    ("capture_alarm_window_task_rule_cells", SettleHook::Trivial),
    // The legacy-tail remount (#2008, the deferral tail): ONE hook
    // per job — the populated-today cells (the today sections'
    // extent-report pipeline is live behind them) settle
    // `TodayFacts`; every other tail cell settles trivially.
    ("capture_board_extreme_cells", SettleHook::Trivial),
    ("capture_today_extreme_cells", SettleHook::TodayFacts),
    ("capture_task_view_extreme_cells", SettleHook::Trivial),
    ("capture_labels_family_cells", SettleHook::Trivial),
    ("capture_editor_overlay_cells", SettleHook::Trivial),
    ("capture_single_state_cells", SettleHook::Trivial),
    ("capture_today_populated_cells", SettleHook::TodayFacts),
    ("capture_icon_probe_tail_cells", SettleHook::Trivial),
];

/// The settle dispatcher (the table's law in execution): a
/// `TodayFacts` surface runs the quiescence loop, a `Trivial` surface
/// advances the mock clock once. Called after the window-size push and
/// before BOTH the snapshot and the dump.
pub(super) fn settle(
    driver: &mut SlintDriver,
    handle: &taskboard_ui_slint::UiHandle,
    hook: SettleHook,
) {
    match hook {
        SettleHook::TodayFacts => crate::support::settle::settle_today_facts(driver, handle),
        SettleHook::Trivial => crate::support::settle::settle_trivial(driver),
    }
}
