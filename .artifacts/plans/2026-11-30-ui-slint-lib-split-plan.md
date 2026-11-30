# Plan: split `taskboard-ui-slint/src/lib.rs` (issue #1357)

Date: 2026-11-30 · Branch: `refactor/ui-slint-lib-split` · One PR.
Design origin: `.artifacts/reports/2026-11-24-ui-slint-architecture-review-report.md`
§3 F-4/F-10 (accepted). Pure mechanical moves; no behaviour change.

## Current shape (main @ b3159a9a, 5 059 lines)

- `1–70`: header, module decls, imports
- `73–271`: `UiSettings`, errors, `UiHandle`, `AlarmLanes`, cfg(test) impl
- `283–843`: `mount`, tooltip machinery, alarm lanes, repaint driver, `SecondTick`
- `845–891`: inline `mod second_tick_tests`
- `896–1513`: `run_alarm_pass`, the W-2 drag seam, `install_alarm_callbacks`,
  `impl UiHandle`, `run`/`quit`
- `1514–5059`: six inline test modules (`mount_tests`, `first_frame_tests`,
  `font_smoke_tests`, `keymap_adapter_tests`, `view_component_tests`,
  `repetition_probe_tests`) — ~75 % of the file

## Moves (one commit each)

### Commit 1 — test modules out (`refactor(ui): move the in-file test modules of lib.rs to sibling files (#1357)`)

All seven inline test modules (the issue's six plus the sandwiched
`second_tick_tests`) move to `#[cfg(test)]`-gated sibling files following the
existing `flow_table_tests.rs` pattern: file body dedented one level, SPDX
header prepended, body otherwise byte-identical. `lib.rs` gains
`#[cfg(test)] mod <name>;` decls.

Visibility / import adjustments (mechanical, the issue allows `use` fixes):
- `use super::mount_tests::handover` (first_frame_tests) and
  `use super::view_component_tests::route_action` (keymap_adapter_tests,
  repetition_probe_tests) → `use crate::…` (the modules become root
  siblings; the existing `pub(super)` markers already reach the whole
  crate from root children).
- Everything else keeps `use super::*` — still the crate root after the
  move.
- `run_alarm_pass`, `TOOLTIP_DELAY_MS`, `SecondTick`, `handle.alarm`,
  `AlarmLanes` fields stay reachable: root-private items are visible to
  root descendants, which the sibling test modules remain.

### Commit 2 — timers out (`refactor(ui): extract the timer machinery into timers.rs (#1357)`)

To `src/timers.rs` (new, AGPL header, `pub(crate) mod timers;` — non-test
sibling):
- `TooltipHost` trait + the `AppWindow`/`AlarmWindow` impls (lib 423–466)
- `install_tooltip_driver`, `install_tooltip_delay`, `install_alarm_tooltip`,
  `place_tooltip`, `TOOLTIP_DELAY_MS` (468–570)
- `start_repaint_driver` (644–820), `SecondTick` (822–842)

Visibility: `install_tooltip_delay`, `install_alarm_tooltip`,
`start_repaint_driver`, `SecondTick`, `crossed` widen to `pub(crate)`;
`TOOLTIP_DELAY_MS` is already `pub` — re-exported from `lib.rs`
(`pub use timers::TOOLTIP_DELAY_MS;`) so the crate surface is unchanged.
`second_tick_tests.rs` gains `use crate::timers::SecondTick;`.
`AlarmLanes`/fields stay in root (root-private, visible to children).

### Commit 3 — alarms out (`refactor(ui): extract the alarm pass into alarms.rs (#1357)`)

To `src/alarms.rs` (new, AGPL header, `pub(crate) mod alarms;`):
- `request_attention` (602–611)
- `run_alarm_pass` (893–966)
- the W-2 drag seam: `DragApply`, `CompositorMoveUnsupported`,
  `AlarmPlacementSink`, `DragArm`, `DragApplier`, `wayland_session`,
  `AlarmWindowSink` (968–1165)
- `install_alarm_callbacks` (1174–1246)

Visibility: `run_alarm_pass`, `request_attention`, `wayland_session`,
`AlarmWindowSink` widen to `pub(crate)`; all `pub` items re-exported from
`lib.rs` (`pub use alarms::{DragApply, DragArm, AlarmPlacementSink,
CompositorMoveUnsupported, DragApplier, install_alarm_callbacks};`) so the
public surface is unchanged. `mount_tests.rs` gains
`use crate::alarms::run_alarm_pass;` (a `use` adjustment only).

### Optional item 3 (`#[doc(hidden)]` extension trait for the `drain_*` seams)

Attempted only if it stays purely mechanical; expected outcome: skipped —
moving ~15 inherent `pub` methods behind a trait changes method resolution
and would not be a pure move. Decision recorded in the final report.

## Expected end state

`lib.rs` ≈ 700–780 lines: header, decls, `UiSettings`/errors/`UiHandle`,
`mount`, `install_alarm_lanes`, `observe_current_monitor_rect`,
`impl UiHandle`, `run`/`event_loop_running`/`quit`. Zero inline test modules.

## Gates

Per commit: pre-commit hooks (fmt+clippy via memory gate) +
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint`.
Then `scripts/run-quality-gates.sh cargo nextest run --workspace`
in the background + poll (flock deferral per docs/agent_dispatch.org §2).
Full §10 suite and llvm-cov stay with the dispatcher/CI.

## Verification (stage 3)

- `cargo nextest list -p taskboard-ui-slint` before/after — name sets equal.
- `cargo doc` builds; re-exported items document under the crate root as
  before.
- `git diff` reviewed for anything beyond moves, `use` fixes, visibility
  widening, and SPDX headers.
