// SPDX-License-Identifier: AGPL-3.0-only

//! The structural/data inventory suites, grouped into one binary
//! (#1070, plan §3.1): pure source- and data-shape assertions with no
//! platform init (no `driver::run` call), so any grouping is
//! behavior-neutral — merged to stop each member paying a full slint
//! link as a standalone binary. Members are verbatim moves living
//! under `tests/inventory/` (the `include_str!` depth adjusted).

// The bench fixture module, declared once at the binary root so the
// member's bare `use support::…` paths resolve to this module ahead of
// the extern crate (edition-2024 uniform paths) and only one copy of
// the fixture is instantiated. Members consume it via `crate::support`.
#[path = "../benches/support/mod.rs"]
mod support;

#[path = "inventory/alarm_window_structural.rs"]
mod alarm_window_structural;
#[path = "inventory/backend_naming_inventory.rs"]
mod backend_naming_inventory;
#[path = "inventory/bench_fixture_contract.rs"]
mod bench_fixture_contract;
#[path = "inventory/clip_slot_census.rs"]
mod clip_slot_census;
#[path = "inventory/colour_assembly_structural.rs"]
mod colour_assembly_structural;
#[path = "inventory/colour_seed_shapes.rs"]
mod colour_seed_shapes;
#[path = "inventory/fielded_popover_mask_census.rs"]
mod fielded_popover_mask_census;
#[path = "inventory/icon_mapping.rs"]
mod icon_mapping;
#[path = "inventory/inventory_common.rs"]
mod inventory_common;
#[path = "inventory/keymap_snapshots.rs"]
mod keymap_snapshots;
#[path = "inventory/mask_walk_idiom_census.rs"]
mod mask_walk_idiom_census;
#[path = "inventory/menu_key_scope_inventory.rs"]
mod menu_key_scope_inventory;
#[path = "inventory/overlay_host_stacking_inventory.rs"]
mod overlay_host_stacking_inventory;
#[path = "inventory/repeater_refresh_guard.rs"]
mod repeater_refresh_guard;
#[path = "inventory/seam_inventory.rs"]
mod seam_inventory;
#[path = "inventory/settings_mirror_channel_census.rs"]
mod settings_mirror_channel_census;
#[path = "inventory/severing_census.rs"]
mod severing_census;
#[path = "inventory/source_scan.rs"]
mod source_scan;
#[path = "inventory/ui_purity_inventory.rs"]
mod ui_purity_inventory;
#[path = "inventory/view_mount_inventory.rs"]
mod view_mount_inventory;
#[path = "inventory/widget_policy_inventory.rs"]
mod widget_policy_inventory;
