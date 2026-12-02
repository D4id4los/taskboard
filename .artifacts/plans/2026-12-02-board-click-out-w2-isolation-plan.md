# [Plan] Isolate and pin the W-2 board-level dead-zone click-out layer (#1546)

- **Date**: 2026-12-02
- **Issue**: #1546 (`backlog: us3_s1_board_level_click_out_settles_stack_create passes without the W-2 board-level layer — the pre-existing focus-loss dismissal delivers the outcome`)
- **Branch**: `test/ui-board-click-out-w2-isolation`
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-ui-board-click-out-w2-isolation`
- **Kind**: pure test-layer strengthening — **zero production code changes, zero UX changes, zero edits under `ui/` or `src/`**.
- **Origin**: stage-3 review finding on #1543 (`.artifacts/plans/2026-11-27-board-click-out-plan.md`, UX journey plan `.artifacts/plans/2026-11-27-board-click-out-ux-plan.md` wiring row `W-2`).

## 1. Root cause & recorded reality (verified post-#1566 fold)

- **Current test locations** (after #1566 folded `tests/journeys.rs` into `tests/journeys/*.rs`):
  - `a_dead_zone_click_settles_the_create_flow`: `crates/taskboard-ui-slint/tests/journeys/board_drag_and_timers_journeys.rs:726` (tests W-1; already verified non-vacuous — fails when W-1 is disabled).
  - `us2_s1_click_on_the_field_itself_does_not_settle`: `board_drag_and_timers_journeys.rs:780`.
  - `us2_s2_flowless_dead_zone_click_dispatches_nothing`: `board_drag_and_timers_journeys.rs:816`.
  - `us3_s1_board_level_click_out_settles_stack_create`: `board_drag_and_timers_journeys.rs:844`.
- **The two dead-zone layers** (`crates/taskboard-ui-slint/ui/compositions/board-layout.slint`):
  - **W-2** (`board-layout.slint:227-232`): `dead-zone-click-out := TouchArea` (`width: 100%; height: 100%; enabled: root.flow-open; clicked => root.board-dead-zone-clicked();`), declared beside the catch-all `DropArea` at lowest z-order. Always mounted in `BoardLayout`.
  - **W-1** (`board-layout.slint:359-364`): `dead-zone-click-out-viewport := TouchArea`, inside `if (root.stacks.length > 0 && !root.compact-active)` → `columns-row := Flickable`. **Unmounted** whenever `stacks.length == 0` (the empty-board leg).
  - Both layers emit `board-dead-zone-clicked()`, forwarded `BoardLayout` → `BoardView` (`ui/views/board-view.slint:69,239`) → `AppWindow` (`ui/app-window.slint:719,2499`) → `Adapter::on_board_dead_zone_clicked` (`src/adapter/seams/board.rs:622-626`) → `Adapter::settle_flow` (`src/adapter/walk.rs:40-73`) → `ViewState::settle_by_rule` (`src/view_state.rs:4436-4539`).
  - `board-flow-open` is pushed flow-generically at `src/models.rs:2450` (`flow != Flow::None`).
- **Why `us3_s1_board_level_click_out_settles_stack_create` passes without W-2**:
  - `Flow::CreateStack` mounts the empty-board `TextField` (`board-layout.slint:300-307`), whose `focus-lost()` wires `text-flow-focus-lost()`.
  - `on_text_flow_focus_lost` (`src/adapter/seams/task.rs:32-82`) only absorbs the first loss for `Flow::Create { .. } | Flow::None` (`task.rs:68-73`). `Flow::CreateStack` is outside that echo-absorb set.
  - When `click_at(10.0, 450.0)` dispatches `PointerMoved` → `PointerPressed` → `PointerReleased`, `PointerPressed` outside the focused `TextField` drops focus and fires `text-flow-focus-lost`, which settles `Flow::CreateStack` before `PointerReleased` even triggers W-2's `clicked`. `settle_flow` is idempotent on `Flow::None`, so W-2 firing afterward is a no-op.
  - Deleting or setting `enabled: false` on W-2 leaves `us3_s1_board_level_click_out_settles_stack_create` green.
- **UX coverage gate baseline** (verified on this worktree):
  - `scripts/ux-coverage.sh .artifacts/plans/2026-11-27-board-click-out-ux-plan.md --gate` exits 0 (`checks: 19, FOUND: 15, BOUND: 4, MISSING: 0`).

## 2. Design — non-vacuous W-2 isolation at the right two layers

Decision (resolving #1546's `needs-design` oracle question in alignment with AGENTS §5 *"One behavior, one test, lowest layer — higher layers test routing only"*):

1. **Keep `us3_s1_board_level_click_out_settles_stack_create` byte-identical** (and keep the other three click-out journeys byte-identical). It remains the user-visible US-3/S1 acceptance oracle and keeps `ux-coverage.sh` 100% green without altering the accepted UX plan.
2. **Layer 1 — Component probe (`BoardLayout` in isolation; lowest layer)** owns W-2's hit-delivery, flow-gating, and z-order contract completely decoupled from `text-flow-focus-lost`:
   - **New probe file**: `crates/taskboard-ui-slint/tests/board_click_out_probe.slint` (auto-discovered by `build.rs` per #1362 — no `build.rs` edit; `board_empty_stub_probe*` stays untouched as #1461 evidence; `widget_policy_inventory.rs` only scans `ui/`, never `tests/`).
     - Mounts the real `BoardLayout` (`width: 100%; height: 100%`) with `stacks: []` (so W-1 `dead-zone-click-out-viewport` is unmounted and W-2 `dead-zone-click-out` is the sole dead-zone `TouchArea`), exposing `in property <bool> flow-open`, `in property <bool> stack-create-open`, and independent `out property <int>` counters `dead-zone-clicks`, `focus-losses`, and `cta-clicks` wired to `board-dead-zone-clicked`, `text-flow-focus-lost`, and `new-stack-activated`.
     - Because `text-flow-focus-lost` only increments `focus-losses` and never closes `flow-open` or touches `dead-zone-clicks`, observing `dead-zone-clicks` directly isolates W-2 even with `stack-create-open: true` (the exact US-3/S1 layout).
   - **New probe test module**: `crates/taskboard-ui-slint/tests/probes/board_click_out_probe_tests.rs`, registered alphabetically in `crates/taskboard-ui-slint/tests/probe_composition.rs` (reuses the existing `probe_composition` binary — no new test binary).
     - Shared helper `run_probe(flow_open: bool, stack_create_open: bool, job)` sets the properties before `window.show()` + `set_size(1000.0, 900.0)` + `advance_probe_clock(0)` (avoids `#1023` conditional-remount geometry staleness).
     - Shared geometry helper `w2_dead_space_point(window)` asserts structurally that `BoardLayout::dead-zone-click-out` resolves once (`len == 1`) and `BoardLayout::dead-zone-click-out-viewport` is absent (`is_empty()`), then derives `(pos.x + 10.0, pos.y + size.height - 10.0)` (lower-left corner of W-2) and verifies that point lies outside `BoardLayout::new-stack-cta`, `BoardLayout::default-preset-cta`, and (when mounted) `"New stack name"`.
     - Three focused tests (typed counters & geometry only — zero text assertions, zero sleeps):
       1. `w2_fires_dead_zone_clicked_on_empty_board_with_stack_create_open`: `flow_open = true, stack_create_open = true`; `pointer_click_at` on `w2_dead_space_point` → asserts `dead_zone_clicks == 1`. **Turns RED if W-2 is disabled (`enabled: false`), deleted, or unwired.**
       2. `w2_is_silent_when_flow_is_closed`: `flow_open = false, stack_create_open = false`; `pointer_click_at` on `w2_dead_space_point` → asserts `dead_zone_clicks == 0`. **Turns RED if W-2 loses its `enabled: root.flow-open` gate.**
       3. `w2_yields_to_aimed_empty_board_surfaces`: `flow_open = true, stack_create_open = true`; clicks `centre(&cta)` on `BoardLayout::new-stack-cta` → asserts `cta_clicks == 1 && dead_zone_clicks == 0`; clicks `centre(&field)` on `"New stack name"` → asserts `dead_zone_clicks == 0`. **Turns RED if W-2 is moved above the empty-board `VerticalLayout` in z-order.**
3. **Layer 2 — Full-stack routing journey (`AppWindow` → `BoardView` → `BoardLayout`(W-2) → `Adapter::on_board_dead_zone_clicked` → `settle_flow`)**:
   - **Added to**: `crates/taskboard-ui-slint/tests/journeys/board_drag_and_timers_journeys.rs` (immediately after `us3_s1_board_level_click_out_settles_stack_create`).
   - **Test**: `w2_board_level_click_out_settles_non_text_board_flow`:
     - Uses `fixture::empty_board_state()` (1 live board, 0 stacks → W-1 unmounted, only W-2 mounted) at `1000 × 900`.
     - Arms a **non-text** board flow via `harness.handle.dispatch_action(ActionId::BoardDelete)` → `Flow::ConfirmDelete(DeleteTarget::Board(_))`, asserting `window.get_board_delete_armed() == true`, `window.get_board_flow_open() == true`, and no text field mounted (`find_by_label("New stack name").is_none()`). Because no `TextField` exists, `text-flow-focus-lost` **cannot** fire.
     - Reads W-2's post-arm geometry (`find_all_by_id("BoardLayout::dead-zone-click-out")` == 1; `find_all_by_id("BoardLayout::dead-zone-click-out-viewport")` empty) and clicks `(pos.x + 10.0, pos.y + size.height - 10.0)` — strictly inside W-2 and well below the top board-delete strip, `BoardBar`, and centered CTAs.
     - Asserts `!window.get_board_delete_armed()`, `!window.get_board_flow_open()`, and `harness.assert_commands(&[])`.
     - **Turns RED if W-2 is disabled (`enabled: false`) or removed, or if `BoardLayout → BoardView → AppWindow → on_board_dead_zone_clicked → settle_flow` routing breaks.**

## 3. Files Stage 2 will touch

- **Create**: `crates/taskboard-ui-slint/tests/board_click_out_probe.slint` (`// SPDX-License-Identifier: AGPL-3.0-only`)
- **Create**: `crates/taskboard-ui-slint/tests/probes/board_click_out_probe_tests.rs` (`// SPDX-License-Identifier: AGPL-3.0-only`)
- **Edit**: `crates/taskboard-ui-slint/tests/probe_composition.rs` (add `mod board_click_out_probe_tests;` alphabetically)
- **Edit**: `crates/taskboard-ui-slint/tests/journeys/board_drag_and_timers_journeys.rs` (append `w2_board_level_click_out_settles_non_text_board_flow` right after `us3_s1_board_level_click_out_settles_stack_create`; zero edits to existing tests)
- **Untouched (strict invariant)**: all files under `crates/taskboard-ui-slint/ui/` and `crates/taskboard-ui-slint/src/`, `build.rs`, `board_empty_stub_probe*`, `columns_seek_probe*`, `us3_s1_board_level_click_out_settles_stack_create`, `a_dead_zone_click_settles_the_create_flow`, `us2_s1_*`, `us2_s2_*`, and `.artifacts/plans/2026-11-27-board-click-out-ux-plan.md`.

## 4. Mandatory non-vacuity check (Stage 2, scratch-only, never committed)

Before committing the final green state, Stage 2 MUST prove non-vacuity directly against #1546's failure mode:
1. Temporarily change `enabled: root.flow-open;` → `enabled: false;` on `dead-zone-click-out` (`board-layout.slint:230`).
2. Run via `scripts/memory-gate.sh`:
   - `cargo nextest run -p taskboard-ui-slint --test probe_composition board_click_out_probe_tests` → confirm `w2_fires_dead_zone_clicked_on_empty_board_with_stack_create_open` **FAILS RED**.
   - `cargo nextest run -p taskboard-ui-slint --test journey_suites w2_board_level_click_out_settles_non_text_board_flow` → confirm it **FAILS RED** (and note `us3_s1_board_level_click_out_settles_stack_create` still passes via focus-loss, matching #1546).
3. Revert `board-layout.slint` immediately (`git checkout -- crates/taskboard-ui-slint/ui/compositions/board-layout.slint`), confirm `git diff crates/taskboard-ui-slint/ui crates/taskboard-ui-slint/src` is empty, and re-run both test targets → **ALL GREEN**.

## 5. Verification commands & invariants

- Targeted tests (through memory gate):
  ```sh
  scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test probe_composition board_click_out_probe_tests
  scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(board_level_click_out) | test(dead_zone_click)'
  scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test structural
  ```
- UX coverage gate (must remain exit 0, 0 MISSING):
  ```sh
  scripts/ux-coverage.sh .artifacts/plans/2026-11-27-board-click-out-ux-plan.md \
    --root /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-ui-board-click-out-w2-isolation --gate
  ```
- Stage-2 / Stage-3 workspace gate (per `docs/agent_dispatch.org` discipline; flock-deferral applies; never run `cargo llvm-cov` inside a subagent):
  ```sh
  scripts/run-quality-gates.sh cargo nextest run --workspace
  ```
- Invariants:
  1. Zero production or UX changes (`ui/` and `src/` untouched).
  2. Existing click-out journeys (`a_dead_zone_click_settles_the_create_flow`, `us2_s1_*`, `us2_s2_*`, `us3_s1_*`) byte-identical.
  3. No text assertions, no sleeps, no quality ceilings (AGENTS §5).
  4. SPDX `// SPDX-License-Identifier: AGPL-3.0-only` on every new `.rs` and `.slint` file (AGENTS §6).
  5. Standalone commit (`test(ui): isolate W-2 board-level dead-zone click-out in probe and journey (#1546)`), pre-commit hooks unbypassed, no `--no-verify`.
