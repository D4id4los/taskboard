// SPDX-License-Identifier: AGPL-3.0-only

//! The per-surface settle law (dispatch plan §2.6): every atlas
//! capture fn has exactly one entry naming its settle hook. A surface
//! with an extent-report pipeline settles to quiescence (the
//! `settle_today_facts` contract), everything else settles trivially
//! (`advance_time`(0) + a pass). One table, one place the law lives.
//!
//! Chunk 2's captures register here by name, and the bijection guard
//! (`harness_selftest::the_settle_hook_table_bijects_with_the_atlas_
//! captures`) keeps the law structural — a capture fn added without a
//! settle entry fails the suite.

use crate::support::driver::{JourneyDriver as _, SlintDriver};
use slint::ComponentHandle as _;

/// The settle behaviour a capture must run before its snapshot AND
/// its dump (a dump taken mid-settle poisons the sidecar with
/// mid-layout rects while the PNG — taken after — looks fine; #1336's
/// law, dispatch plan §2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleHook {
    /// Quiescence settle over the `TodayClipFacts` tuple — the
    /// `golden_visuals` settle loop (four unchanged passes, 32-pass
    /// deadline), implemented here as the shared atlas copy in chunk 2
    /// (the per-binary duplication is the `#[path]`-declared members'
    /// known cost, recorded as the chunk plan D-5).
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
    ("capture_alarm_window_cells", SettleHook::Trivial),
    ("capture_alarm_window_task_rule_cells", SettleHook::Trivial),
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
        SettleHook::TodayFacts => settle_today_facts(driver, handle),
        SettleHook::Trivial => driver.advance_time(0),
    }
}

/// The `TodayClipFacts` halves as one tuple — the quiescence
/// comparison's unit (a report landing changes either half).
pub(super) fn today_clip_facts(handle: &taskboard_ui_slint::UiHandle) -> [f32; 8] {
    let facts = handle
        .window()
        .global::<taskboard_ui_slint::TodayClipFacts>();
    [
        facts.get_e0(),
        facts.get_h0(),
        facts.get_e1(),
        facts.get_h1(),
        facts.get_e2(),
        facts.get_h2(),
        facts.get_e3(),
        facts.get_h3(),
    ]
}

/// The today sections' extent-report settle loop (the golden's and
/// the extent-law pin's shared oracle driver): advance on the mock
/// clock until the facts tuple holds unchanged across four
/// consecutive passes (two proved too tight under load, where an
/// in-flight report lands one pass later) or a 32-pass deadline.
pub(super) fn settle_today_facts(driver: &mut SlintDriver, handle: &taskboard_ui_slint::UiHandle) {
    let mut previous = today_clip_facts(handle);
    let mut stable = 0;
    for _ in 0..32 {
        driver.advance_time(0);
        let current = today_clip_facts(handle);
        // Exact comparison is the point: the facts change only when a
        // report or a push lands, never by float noise (the quiescence
        // contract — a changed bit means work is still in flight).
        #[allow(clippy::float_cmp)]
        if current == previous {
            stable += 1;
        } else {
            stable = 0;
        }
        previous = current;
        if stable >= 4 {
            break;
        }
    }
}
