// SPDX-License-Identifier: AGPL-3.0-only

//! The journey-driver suites, grouped into one binary (#1070, plan §3.1):
//! every member drives journeys through `tests/support/driver.rs` with
//! `headless_renderer: true`, so a merged binary keeps the one-platform
//! invariant (options are per test binary). Members are verbatim moves;
//! the files live under `tests/journeys/` (subdirectories are not
//! auto-discovered as targets).

// The shared harness module, declared exactly once per merged binary:
// `driver.rs`'s platform dispatch runs off process-global `OnceLock`s,
// so a per-member `mod support` copy (each member's old standalone
// preamble) would multiply the platform init and deadlock plain
// `cargo test` on this target. Members consume it via `crate::support`.
#[path = "support/mod.rs"]
mod support;

/// The one-platform mode this merged binary standardizes on: the
/// `support` self-tests read it so their `DriverOptions` agree with
/// the members sharing the process (`driver::run`'s guard asserts one
/// platform per process; see #1016).
pub(crate) const HEADLESS_RENDERER: bool = true;

#[path = "journeys/action_menu_arrow_nav_journeys.rs"]
mod action_menu_arrow_nav_journeys;
#[path = "journeys/action_roundup_and_walk_journeys.rs"]
mod action_roundup_and_walk_journeys;
#[path = "journeys/alarm_window_task_rule_journeys.rs"]
mod alarm_window_task_rule_journeys;
#[path = "journeys/batch2a_undo_tracking_journeys.rs"]
mod batch2a_undo_tracking_journeys;
#[path = "journeys/batch2b_keymap_history_polish_journeys.rs"]
mod batch2b_keymap_history_polish_journeys;
#[path = "journeys/batch3a1_pickers_create_schedule_journeys.rs"]
mod batch3a1_pickers_create_schedule_journeys;
#[path = "journeys/batch3b_alarm_wayland_focus_polish_journeys.rs"]
mod batch3b_alarm_wayland_focus_polish_journeys;
#[path = "journeys/board_basics_and_geometry_journeys.rs"]
mod board_basics_and_geometry_journeys;
#[path = "journeys/board_ceremonies_journeys.rs"]
mod board_ceremonies_journeys;
#[path = "journeys/board_drag_and_timers_journeys.rs"]
mod board_drag_and_timers_journeys;
#[path = "journeys/board_move_journeys.rs"]
mod board_move_journeys;
#[path = "journeys/board_verb_undo_journeys.rs"]
mod board_verb_undo_journeys;
#[path = "journeys/core_session_and_menu_journeys.rs"]
mod core_session_and_menu_journeys;
#[path = "journeys/detail_focus_journeys.rs"]
mod detail_focus_journeys;
#[path = "journeys/detail_shortcuts_journeys.rs"]
mod detail_shortcuts_journeys;
#[path = "journeys/export_journeys.rs"]
mod export_journeys;
#[path = "journeys/files_roster_and_sync_journeys.rs"]
mod files_roster_and_sync_journeys;
#[path = "journeys/focus_coverage.rs"]
mod focus_coverage;
#[path = "journeys/focus_law_journeys.rs"]
mod focus_law_journeys;
#[path = "journeys/focus_restore_and_board_interaction_journeys.rs"]
mod focus_restore_and_board_interaction_journeys;
#[path = "journeys/golden_visuals.rs"]
mod golden_visuals;
#[path = "journeys/habit_board_reassign_journeys.rs"]
mod habit_board_reassign_journeys;
#[path = "journeys/habit_family_journeys.rs"]
mod habit_family_journeys;
#[path = "journeys/habit_surface_journeys.rs"]
mod habit_surface_journeys;
#[path = "journeys/habit_tracking_journeys.rs"]
mod habit_tracking_journeys;
#[path = "journeys/habits_journey.rs"]
mod habits_journey;
#[path = "journeys/journeys_support.rs"]
mod journeys_support;
#[path = "journeys/keymap_case_seam.rs"]
mod keymap_case_seam;
#[path = "journeys/keymap_consistency_wave1_journeys.rs"]
mod keymap_consistency_wave1_journeys;
#[path = "journeys/kiosk_and_account_cards_journeys.rs"]
mod kiosk_and_account_cards_journeys;
#[path = "journeys/labels_and_keymap_parity_journeys.rs"]
mod labels_and_keymap_parity_journeys;
#[path = "journeys/labels_palette_journeys.rs"]
mod labels_palette_journeys;
#[path = "journeys/m1b_audio_posture_and_live_settings_journeys.rs"]
mod m1b_audio_posture_and_live_settings_journeys;
#[path = "journeys/m2b_tracking_pill_and_labels_journeys.rs"]
mod m2b_tracking_pill_and_labels_journeys;
#[path = "journeys/m2c_option_switcher_chrome_journeys.rs"]
mod m2c_option_switcher_chrome_journeys;
#[path = "journeys/m3a_confirm_strip_and_autofocus_journeys.rs"]
mod m3a_confirm_strip_and_autofocus_journeys;
#[path = "journeys/m3b_board_colour_entry_journeys.rs"]
mod m3b_board_colour_entry_journeys;
#[path = "journeys/m3b_overlay_stacking_journeys.rs"]
mod m3b_overlay_stacking_journeys;
#[path = "journeys/m3b_vi_editor_ladder_journeys.rs"]
mod m3b_vi_editor_ladder_journeys;
#[path = "journeys/misc_gated_journeys.rs"]
mod misc_gated_journeys;
#[path = "journeys/modal_dialog_reach_journeys.rs"]
mod modal_dialog_reach_journeys;
#[path = "inventory/modal_dismiss_reachability.rs"]
mod modal_dismiss_reachability_inventory;
#[path = "journeys/notifications_clicks_and_review_journeys.rs"]
mod notifications_clicks_and_review_journeys;
#[path = "journeys/pause_span_journeys.rs"]
mod pause_span_journeys;
#[path = "journeys/planner_and_flyouts_journeys.rs"]
mod planner_and_flyouts_journeys;
#[path = "journeys/reminders_menus_and_palette_journeys.rs"]
mod reminders_menus_and_palette_journeys;
#[path = "journeys/repeater_double_refresh_journeys.rs"]
mod repeater_double_refresh_journeys;
#[path = "journeys/review_walk_journeys.rs"]
mod review_walk_journeys;
#[path = "journeys/roaming_settings_journeys.rs"]
mod roaming_settings_journeys;
#[path = "journeys/schedule_colour_journeys.rs"]
mod schedule_colour_journeys;
#[path = "journeys/settings_general_and_focus_journeys.rs"]
mod settings_general_and_focus_journeys;
#[path = "journeys/settings_surface_journeys.rs"]
mod settings_surface_journeys;
#[path = "journeys/settings_time_constants_journeys.rs"]
mod settings_time_constants_journeys;
#[path = "journeys/small_gated_journeys.rs"]
mod small_gated_journeys;
#[path = "journeys/status_export_journeys_command_journeys.rs"]
mod status_export_journeys_command_journeys;
#[path = "journeys/status_export_journeys_preview_journeys.rs"]
mod status_export_journeys_preview_journeys;
#[path = "journeys/status_export_journeys_support.rs"]
mod status_export_journeys_support;
#[path = "journeys/status_surface_journeys.rs"]
mod status_surface_journeys;
#[path = "journeys/task_detail_card_and_overlay_journeys.rs"]
mod task_detail_card_and_overlay_journeys;
#[path = "journeys/task_editors_and_today_journeys.rs"]
mod task_editors_and_today_journeys;
#[path = "journeys/today_two_column_journeys.rs"]
mod today_two_column_journeys;
#[path = "journeys/today_upcoming_and_collapsible_journeys.rs"]
mod today_upcoming_and_collapsible_journeys;
#[path = "journeys/toolbar_activation_journeys.rs"]
mod toolbar_activation_journeys;
#[path = "journeys/track_entry_reopen_journeys.rs"]
mod track_entry_reopen_journeys;
#[path = "journeys/tracker_journeys.rs"]
mod tracker_journeys;
#[path = "journeys/undo_family_browse_parity_journeys.rs"]
mod undo_family_browse_parity_journeys;
#[path = "journeys/undo_family_restore_clear_surfaces_journeys.rs"]
mod undo_family_restore_clear_surfaces_journeys;
#[path = "journeys/undo_picker_journeys_support.rs"]
mod undo_picker_journeys_support;
#[path = "journeys/undo_ui_branch_picker_journeys.rs"]
mod undo_ui_branch_picker_journeys;

#[path = "journeys/undo_ui_reminder_undo_journeys.rs"]
mod undo_ui_reminder_undo_journeys;
#[path = "journeys/usability_components.rs"]
mod usability_components;
#[path = "journeys/walk_planner_support.rs"]
mod walk_planner_support;
