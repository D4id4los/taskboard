# Fold `tests/journeys.rs` monolith into `journey_suites` — Chunk Plan (#1566)

- **Date**: 2026-12-02
- **Kind**: Stage-1 (planning) artefact for issue #1566 ("fold the 24.7k-line
  `tests/journeys.rs` monolith into the merged `journey_suites` binary —
  per-suite module split"). No code in the planning commit.
- **Origin issue**: `D4id4los/taskboard#1566` (`p3`, `refactoring`, `testing`;
  filed from `.artifacts/plans/2026-11-28-test-harness-journeys-plan.md` §1 R2).
- **UX journey plan**: `n/a — no surface delta` (pure test-harness structural
  refactor; zero production `src/` or `.slint` changes; preserves all 22
  existing UX journey plans' `scripts/ux-coverage.sh` verdicts verbatim).
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-ui-split-journeys-monolith`
- **Branch**: `refactor/ui-split-journeys-monolith` (branched from
  `origin/main` `386cbdbc`).
- **Landing dependency**: **Wait for PR #1752** (`fix/ui-bugs-hover-activation-chips`)
  to merge before starting Stage 2, then rebase `refactor/ui-split-journeys-monolith`
  onto the updated `origin/main` so there are zero merge conflicts. PR #1752's
  exact diff in `tests/journeys.rs` (+106 lines, +2 tests) is already accounted
  for in §2 and §3 below.

---

## 1. Recorded reality (inspected 2026-12-02 at `origin/main` `386cbdbc`)

1. **`crates/taskboard-ui-slint/tests/journeys.rs`**:
   - **25,148 lines** (1.04 MB), standalone integration test binary
     auto-discovered by Cargo (`crates/taskboard-ui-slint/Cargo.toml` carries
     no `[[test]]` declarations).
   - Contains **427** `#[test]` functions (zero `#[tokio::test]`, zero
     `proptest!`, zero macro-generated tests), plus `mod support;` whose
     `#[cfg(test)]` self-tests add **27** tests (`support/driver.rs`: 4,
     `support/fake_engine.rs`: 3, `support/golden_compare.rs`: 11,
     `support/golden_manifest.rs`: 3, `support/guard.rs`: 6) → **454** tests
     reported when running `--test journeys` standalone (444 on 2026-11-28
     before recent additions).
   - Declares `pub(crate) const HEADLESS_RENDERER: bool = true;` (`L19`).
2. **Process-isolation & platform-mode audit (zero separate-process need)**:
   - Every single test in `tests/journeys.rs` runs with
     `headless_renderer: true` — either via `support::harness::run_journey*`
     (which reads `crate::HEADLESS_RENDERER`) or via explicit
     `DriverOptions { headless_renderer: ... }`. Six sites use literal `true`
     (`L18256`, `L20276`, `L20332`, `L20365`, `L20416`) or bare
     `HEADLESS_RENDERER` (`L25003`, `L25113`), plus 1 literal `true` site in
     PR #1752 (`clicking_add_task_on_an_inactive_stack_opens_create_on_the_first_click`).
     All normalize cleanly to `crate::HEADLESS_RENDERER`.
   - Zero `headless_renderer: false` sites.
   - Zero `std::env` / `set_var` / `remove_var` / `OnceLock` / `static` /
     `unsafe` usage anywhere in `tests/journeys.rs`.
   - `advance_time` uses Slint's testing-backend mock clock inside
     `driver::run`'s single serialized worker thread — already used across 20+
     existing `tests/journeys/*.rs` members in `journey_suites`.
   - **Conclusion**: **100% of `tests/journeys.rs` folds directly into
     `tests/journey_suites.rs`**. No sibling binary is needed.
3. **`crates/taskboard-ui-slint/tests/journey_suites.rs`**:
   - Already declares `#[path = "support/mod.rs"] mod support;` (`L15–16`) and
     `pub(crate) const HEADLESS_RENDERER: bool = true;` (`L22`), hosting 32
     `tests/journeys/*.rs` modules (29 test modules + 3 `*_support.rs` modules)
     and 1 `tests/inventory/modal_dismiss_reachability.rs` module.
   - Currently runs **507** member tests + **27** `support` self-tests = **534**
     tests.
4. **SonarCloud pre-flight audit (critical catch)**:
   - `sonar-project.properties` sets `sonar.sources=crates` (so `tests/` files
     are analyzed as source code; only `**/benches/support/**` is CPD-excluded).
   - Splitting one file into 17 new files causes Git/SonarCloud to treat all
     lines in the new files as **new code** on the PR (subject to **0 new
     issues** and **≤ 3.0% duplicated lines**).
   - Queried SonarCloud directly on
     `D4id4los_taskboard:crates/taskboard-ui-slint/tests/journeys.rs`:
     - **Duplications**: only 3 tiny blocks (41 lines total = **0.16%**). As
       long as shared helpers live once in `journeys_support.rs` (zero helper
       copy-paste across split files) and per-file `use` blocks stay minimal,
       new-code duplication will stay well below 3%.
     - **Security hotspots**: 0.
     - **Open issues**: **EXACTLY ONE** — `AaG2cpw4kL7yTWvgnNpV`,
       `rust:S3776` (CRITICAL) at `L19647`
       (`fn the_picker_shares_chords_while_the_field_keeps_printables`,
       cognitive complexity **35 > 30**). Moving it verbatim into a new file
       would fail the PR's SonarCloud quality gate. Fix in §3.3 (extract the
       inline `cursor_index` closure into a private helper with zero behavioral
       or assertion change).

---

## 2. Exact target module breakdown (16 suite modules + 1 shared helper module)

All 17 new files live under `crates/taskboard-ui-slint/tests/journeys/` and are
verified to have **zero filename collisions** anywhere in the repository
(required by `scripts/ux-coverage.sh`'s `find_evidence` bare-name lookup).
Line ranges below are anchored to `origin/main` `386cbdbc` (`L1..L25148`);
every boundary starts on a clean top-level item/section comment and ends on a
function's closing `}`.

| # | New file (`tests/journeys/<name>.rs`) | Source lines (`386cbdbc`) | Raw lines | Tests (pre-#1752) | PR #1752 delta | Tests (post-#1752) | Thematic scope |
|---|---|---:|---:|---:|---:|---:|---|
| 0 | `journeys_support.rs` | `L1..L99` + 40 shared helpers (§3.1) | ~680 | 0 | 0 | 0 | Shared harness/settings/walk/label helpers consumed by ≥2 split modules |
| 1 | `core_session_and_menu_journeys.rs` | `L100..L1018` | 919 | 10 | 0 | 10 | Ten-step keyboard session, board switching, two-tier menu, undo rows, view graph |
| 2 | `board_basics_and_geometry_journeys.rs` | `L1019..L2504` | 1,486 | 27 | +1 (`L2407`) | 28 | Back button, context menu, card checkbox, task tooltips, stack create, divider/resize, headers, add-task ghost, anchor card, sidecar warning, #1694 inactive-stack add-task |
| 3 | `settings_surface_journeys.rs` | `L2505..L4313` | 1,809 | 27 | 0 | 27 | Settings open/close/save, connector episodes, preset/scale/theme switch, send-reject reverts, scroll anchor, status auto-clear, password eye, validity, slider, infotips |
| 4 | `reminders_menus_and_palette_journeys.rs` | `L4314..L5553` | 1,240 | 16 | 0 | 16 | Reminder rule rows/legs, refresh resilience, flyout/tooltip dismissal, command palette search/jump, switcher |
| 5 | `action_roundup_and_walk_journeys.rs` | `L5554..L7484` | 1,931 | 28 | 0 | 28 | Round-2 action roundup, lifecycle/delete/kiosk-delete, stack move/rename/commit, task-view stop-inventory walk, insert engagement, scroll actions, menu curation |
| 6 | `task_editors_and_today_journeys.rs` | `L7485..L8873` | 1,389 | 19 | 0 | 19 | Due/scheduled editors, steppers, combobox, due picker, description editor, Today/Inbox triage, kiosk mount |
| 7 | `kiosk_and_account_cards_journeys.rs` | `L8874..L10273` | 1,400 | 20 | 0 | 20 | Archived-board roster, kiosk gating (habit/focus/recur/alarm), settings auto-list/backoff/bindings, account cards, refresh/publish/files card |
| 8 | `files_roster_and_sync_journeys.rs` | `L10274..L11934` | 1,661 | 29 | 0 | 29 | Files roster badges/actions, remove/stop-sync/switch/publish/detach, busy gate, files toggle/reanchor, account session |
| 9 | `board_drag_and_timers_journeys.rs` | `L11935..L13878` | 1,944 | 34 | +1 (`L12862`) | 35 | Pointer drag/slop/cancel, kiosk rotation, stack/title create & click-out, timers form + #1696 placement, journal ledger, break rules, timer setter popover |
| 10 | `notifications_clicks_and_review_journeys.rs` | `L13879..L15319` | 1,441 | 31 | 0 | 31 | Tracking chip/badge, notification/alarm rows, right-click outside, body/ghost clicks, tooltip survival, tracker kind, review surface, entries overlay, bar dropdown |
| 11 | `settings_general_and_focus_journeys.rs` | `L15320..L16577` | 1,258 | 23 | 0 | 23 | General settings snapshot/edit/env-lock/busy, focus settings J-F1..J-F9, theme/scale env locks |
| 12 | `planner_and_flyouts_journeys.rs` | `L16578..L18047` | 1,470 | 20 | 0 | 20 | Plan-next-day planner, editor Alt/Emacs keymap, box/walk verbs, calendar toggle, dropdown/flyout placement, segmented/slider/ring keyboard |
| 13 | `review_walk_journeys.rs` | `L18048..L20123` | 2,076 | 38 | 0 | 38 | #638 review walk (37 tests) + picker/vi editor command grammar + account card keyboard session |
| 14 | `labels_and_keymap_parity_journeys.rs` | `L20124..L21464` | 1,341 | 30 | 0 | 30 | Importance/priority/urgency pickers & dropdowns, label manage/create/edit/delete/color, board color, board-select flyout, keymap parity shortcuts |
| 15 | `focus_restore_and_board_interaction_journeys.rs` | `L21465..L22930` | 1,466 | 30 | 0 | 30 | Focus-origin restore, mask clamp, menu focused-open, notification keyboard, armed focus flags, N-4 stamping law, keyboard reorder, gap drop, multi-select, compact dropdown, roster indicator |
| 16 | `task_detail_card_and_overlay_journeys.rs` | `L22931..L25148` | 2,218 | 45 | 0 | 45 | Time/effort/rule/dead-subject/delete-confirm, dwell regrey, schedule/tracking/bar-menu, confirm-strip disarm, overlay migration, habit menu chains, alarm window redesign |
| **Sum** | **17 new files** | **`L1..L25148` (100%)** | **25,148** | **427** | **+2** | **429** | **100% of `tests/journeys.rs` accounted for; 0 dropped** |

### Exact test-count accounting (before == after, zero lost tests)

- **Pre-PR #1752 baseline (`386cbdbc`)**:
  - `tests/journeys.rs`: `427` journey tests + `27` `mod support` self-tests = `454`.
  - `tests/journey_suites.rs`: `507` member tests + `27` `mod support` self-tests = `534`.
  - Combined across both binaries: `934` unique journey/inventory tests (+ `27 × 2 = 54` `support` self-tests, where 27 were duplicate runs of the exact same `tests/support/*.rs` `#[cfg(test)]` functions).
- **Post-PR #1752 baseline (Stage 2 starting point after rebase onto `origin/main`)**:
  - `tests/journeys.rs`: `429` journey tests + `27` `mod support` self-tests = `456`.
  - `tests/journey_suites.rs`: `507` member tests + `27` `mod support` self-tests = `534`.
  - Unique journey/inventory tests: `429 + 507 = 936`.
- **After fold (single `journey_suites` binary; `tests/journeys.rs` deleted)**:
  - `tests/journey_suites.rs`: **`936` member tests + `27` `mod support` self-tests = `963` tests** (exact 1:1 preservation of all `429` folded tests + all `507` existing `journey_suites` tests + `27` deduplicated `support` self-tests; workspace nextest count changes by exactly `-27` duplicate `support::*` test executions and `0` journey tests).
  - Verify before & after with `scripts/memory-gate.sh cargo nextest list -p taskboard-ui-slint --test journey_suites` (and `--test journeys` before deletion) to prove exact set equality of every test function name!

---

## 3. Deduplication, helper placement, and in-place hygiene

### 3.1 `mod support` deduplication & `tests/journeys/journeys_support.rs`

- `tests/journey_suites.rs` already owns the single binary-wide `#[path = "support/mod.rs"] mod support;` and `pub(crate) const HEADLESS_RENDERER: bool = true;`.
- Add `#[path = "journeys/journeys_support.rs"] mod journeys_support;` plus the 16 `#[path = "journeys/<module>.rs"] mod <module>;` declarations (alphabetical) to `tests/journey_suites.rs`.
- Every split module starts with:
  - `// SPDX-License-Identifier: AGPL-3.0-only`
  - Module doc-comment naming its scope
  - `use crate::support;` (and only the specific items it imports from `crate::journeys_support`, `support::*`, `slint::*`, `taskboard_domain::*`, `taskboard_ui_slint::*`).
- Normalize the 6 pre-existing + 1 PR-#1752 `DriverOptions { headless_renderer: true }` / bare `HEADLESS_RENDERER` sites to `crate::HEADLESS_RENDERER`.
- **Shared helpers moving to `tests/journeys/journeys_support.rs`** (40 items, ~638 lines; each marked `pub(crate)` — exact transitive call-graph verified across all 16 modules):
  - **Preamble accessors & date helpers (`L39..L98`)**: `keyboard`, `model_snapshot`, `tooltip_state`, `facts`, `local_wall`, `window_end_utc`, `local_midnight`.
  - **Cross-suite navigation/input (`L5556`, `L6724`, `L8685`, `L17815`)**: `press_preset`, `click_field_centre`, `current_view`, `tab_to`.
  - **Board/connector/settings state & model helpers (`L8878..L9504`, `L10278..L10311`)**: `connector_row`, `state_board`, `state_files_board`, `state_habit`, `options`, `model`, `board_facts`, `bar_facts`, `raw_key`, `items`, `item_at`, `remote_row`, `settle_auto_lists`, `refresh_with`, `identity_row`, `standalone_row`, `two_card_settings`, `roster_indexes`.
  - **Rotation/Today/Timer-setter helpers (`L12378..L12405`, `L13468..L13482`)**: `rotation_settings`, `today_section_counts`, `open_setter`.
  - **Review-walk helpers (`L18052..L18224`)**: `insert_inbox_board_and_stack`, `walk_new_task`, `walk_fixture_state`, `open_walk`, `walk_open`, `walk_stage`.
  - **Label-journey helpers (`L20130..L20192`)**: `label_journey_state`, `label_journey_mount`.
- **Module-local helpers staying private in their home module** (49 items, including `enum Mount` + `click_segment*`/`click_popover*` in `board_drag_and_timers_journeys.rs`, `click_selector_field` moved to its sole caller `planner_and_flyouts_journeys.rs`, `general_snapshot`/`general_harness` in `settings_general_and_focus_journeys.rs`, `focus_facts`/`focused_carries`/`mask_facts`/`notification_harness`/`press_raw`/`detail_flags` in `focus_restore_and_board_interaction_journeys.rs`, `DragRecordingSink`/`DragRecordingSinkHandle` in `task_detail_card_and_overlay_journeys.rs`, etc.).
- Note: `journeys_support.rs` carries NO `#[allow(dead_code)]` — every helper inside it is actively consumed by ≥1 module (and almost all by ≥2).

### 3.2 PR #1752 rebase landing zones

Once PR #1752 merges to `main` and Stage 2 rebases `refactor/ui-split-journeys-monolith` onto `origin/main`:
1. `clicking_add_task_on_an_inactive_stack_opens_create_on_the_first_click` (inserted after `the_add_task_ghost_is_the_click_equivalent_of_task_create`, ~L2407) lands in **`board_basics_and_geometry_journeys.rs`**. Normalize its `headless_renderer: true` to `crate::HEADLESS_RENDERER`.
2. `the_timers_creation_form_renders_above_the_break_rules_subsection` (inserted after `the_timers_form_creates_then_cancels`, ~L12862) lands in **`board_drag_and_timers_journeys.rs`**.

### 3.3 Pre-empting SonarCloud `rust:S3776` on `review_walk_journeys.rs`

In `fn the_picker_shares_chords_while_the_field_keeps_printables` (currently `journeys.rs:19647`, SonarCloud issue `AaG2cpw4kL7yTWvgnNpV`, cognitive complexity 35 > 30):
- Lift the inline nested-loop closure `let cursor_index = |harness: &Harness| -> Option<usize> { ... };` (`L19669..L19682`) into a private module-level helper `fn date_grid_cursor_index(harness: &Harness) -> Option<usize>` in `review_walk_journeys.rs`.
- Keep every single step, preset, stroke, and `assert*` inside `the_picker_shares_chords_while_the_field_keeps_printables` byte-for-byte identical. This reduces cognitive complexity below 20 and avoids a new-code SonarCloud quality-gate failure.

---

## 4. External touchpoints outside `tests/journeys.rs`

### 4.1 Build, nextest, CI, and scripts — ZERO structural changes required

- **`crates/taskboard-ui-slint/Cargo.toml`**: no `[[test]]` declarations (Cargo auto-discovers `tests/*.rs`). Deleting `tests/journeys.rs` removes the `journeys` target cleanly.
- **`.config/nextest.toml`**: only defines `docker-tier` for `test(it_nextcloud_docker)`. Untouched.
- **`.github/workflows/*.yml`**: zero references to `tests/journeys.rs` or `--test journeys`. (`ci.yml` runs `cargo nextest run --workspace --no-tests=warn` and `cargo llvm-cov nextest --all-features --workspace --no-tests=warn --no-report`.) Untouched.
- **`crates/taskboard-ui-slint/tests/inventory/*` & `pin_guard.rs`**: zero references to `journeys.rs`. Untouched.
- **`scripts/ux-coverage.sh`**: untouched — verified `nom_file()` (`L1537–1546`):
  - Bare filename `<module>.rs::<fn>` (no `/`) falls through to `find_evidence "<module>.rs"` and resolves `crates/taskboard-ui-slint/tests/journeys/<module>.rs` deterministically (all 16 filenames are repo-unique).
  - Full root-relative `crates/taskboard-ui-slint/tests/journeys/<module>.rs::<fn>` resolves directly via `${root}/${f}`.
  - **CRITICAL RULE**: NEVER write partial `journeys/<module>.rs::<fn>` (with a `/`, without `crates/taskboard-ui-slint/tests/`) in a §6 Test cell — `nom_file()` treats any `/` as repo-root-relative and will emit `MISSING`! Match each plan's existing spelling style (bare `<module>.rs::<fn>` where the plan wrote `journeys.rs::<fn>`; full `crates/taskboard-ui-slint/tests/journeys/<module>.rs::<fn>` where the plan wrote `crates/taskboard-ui-slint/tests/journeys.rs::<fn>`).

### 4.2 UX journey plans (22 files, 160 executable citations) — MUST update

Because `scripts/ux-coverage.sh` resolves §6 `Test`-column nominations (`exact_nom`, `scoped_nom`, and `test-alias:` file sides) against the filename named in the cell, deleting `tests/journeys.rs` would flip every `journeys.rs::...` nomination to `MISSING` unless updated. Update ONLY the file side (`journeys.rs` → the target `<module>.rs` or `crates/taskboard-ui-slint/tests/journeys/<module>.rs`) across §6 `Test` cells, `bound-test:` lines, and `test-alias:` lines in these **22 UX journey plans** (never alter §2/§4/§7 tables, rulings, or function names):

| Plan file (`.artifacts/plans/<name>`) | Current `--gate` | Citations | Citation style | Target module file(s) |
|---|---|---:|---|---|
| `2026-11-13-r7-files-roster-ux-plan.md` | exit 1 (retro) | 2 | bare | `files_roster_and_sync_journeys.rs` |
| `2026-11-14-board-stack-management-ux-plan.md` | exit 1 (retro) | 15 | bare | `action_roundup_and_walk_journeys.rs`, `board_basics_and_geometry_journeys.rs`, `core_session_and_menu_journeys.rs`, `kiosk_and_account_cards_journeys.rs`, `labels_and_keymap_parity_journeys.rs` |
| `2026-11-14-capture-search-ux-plan.md` | exit 1 (retro) | 4 | bare | `core_session_and_menu_journeys.rs`, `reminders_menus_and_palette_journeys.rs` |
| `2026-11-14-habit-family-ux-plan.md` | exit 1 (retro) | 1 | bare | `kiosk_and_account_cards_journeys.rs` |
| `2026-11-14-settings-connections-ux-plan.md` | exit 1 (retro) | 17 | bare | `files_roster_and_sync_journeys.rs`, `kiosk_and_account_cards_journeys.rs`, `settings_general_and_focus_journeys.rs`, `settings_surface_journeys.rs` |
| `2026-11-14-task-editing-ux-plan.md` | exit 1 (retro) | 9 | bare | `board_basics_and_geometry_journeys.rs`, `board_drag_and_timers_journeys.rs`, `labels_and_keymap_parity_journeys.rs`, `reminders_menus_and_palette_journeys.rs`, `task_editors_and_today_journeys.rs` |
| `2026-11-14-task-lifecycle-ux-plan.md` | **exit 0** | 22 | bare | `action_roundup_and_walk_journeys.rs`, `board_basics_and_geometry_journeys.rs`, `board_drag_and_timers_journeys.rs`, `core_session_and_menu_journeys.rs`, `notifications_clicks_and_review_journeys.rs`, `task_editors_and_today_journeys.rs` |
| `2026-11-14-timers-alarms-ux-plan.md` | exit 1 (retro) | 1 | bare | `kiosk_and_account_cards_journeys.rs` |
| `2026-11-16-board-interaction-ux-plan.md` | exit 1 (retro) | 5 | bare | `focus_restore_and_board_interaction_journeys.rs` |
| `2026-11-16-cross-surface-friction-ux-plan.md` | exit 1 (retro) | 5 | bare | `planner_and_flyouts_journeys.rs`, `task_detail_card_and_overlay_journeys.rs` (note: `us2_ac1_menu_convert_arm_arms_the_row_strip` at L271 is pre-existing `MISSING`; map its file side to `task_detail_card_and_overlay_journeys.rs` without changing the fn name) |
| `2026-11-16-files-sync-status-ux-plan.md` | exit 1 (retro) | 1 | bare | `kiosk_and_account_cards_journeys.rs` |
| `2026-11-16-focus-restoration-ux-plan.md` | exit 1 (retro) | 5 | bare | `focus_restore_and_board_interaction_journeys.rs` |
| `2026-11-16-keymap-parity-ux-plan.md` | **exit 0** | 13 | bare | `action_roundup_and_walk_journeys.rs`, `labels_and_keymap_parity_journeys.rs`, `planner_and_flyouts_journeys.rs` |
| `2026-11-16-tag-color-ux-plan.md` | exit 1 (retro) | 2 | bare | `labels_and_keymap_parity_journeys.rs` |
| `2026-11-16-task-card-controls-ux-plan.md` | exit 1 (retro) | 4 | bare | `task_detail_card_and_overlay_journeys.rs` |
| `2026-11-16-task-detail-editor-ux-plan.md` | exit 1 (retro) | 6 | bare | `task_detail_card_and_overlay_journeys.rs`, `focus_restore_and_board_interaction_journeys.rs` (note: `us1_s1_bare_date_commits_the_window_end` at L313 is pre-existing `MISSING`; map its file side to `focus_restore_and_board_interaction_journeys.rs` without changing the fn name) |
| `2026-11-18-day-review-ux-plan.md` | **exit 0** | 10 | bare | `review_walk_journeys.rs` |
| `2026-11-18-menus-remainder-ux-plan.md` | **exit 0** | 4 | bare + full | L130 `task_detail_card_and_overlay_journeys.rs::us2_s1_the_multi_bar_routes_per_member`; L133 `task_detail_card_and_overlay_journeys.rs::us4_s2`; L135 `labels_and_keymap_parity_journeys.rs::us6_s1..s4`; L154 `crates/taskboard-ui-slint/tests/journeys/task_detail_card_and_overlay_journeys.rs::us2_ac4_escape_ladder_steps_submenu_then_menu` |
| `2026-11-18-widget-framework-ux-plan.md` | **exit 0** | 7 | bare | `task_detail_card_and_overlay_journeys.rs`, `task_editors_and_today_journeys.rs` |
| `2026-11-24-alarm-window-ux-plan.md` | **exit 0** | 3 | bare | `task_detail_card_and_overlay_journeys.rs` |
| `2026-11-27-board-click-out-ux-plan.md` | **exit 0** | 12 | full | `crates/taskboard-ui-slint/tests/journeys/board_drag_and_timers_journeys.rs` (update BOTH §6 L186–189 AND `test-alias:` L203–206 — `ux-coverage.sh` reads the alias's file side from §6!) |
| `2026-11-27-theme-switch-ux-plan.md` | **exit 0** | 12 | full | `crates/taskboard-ui-slint/tests/journeys/settings_surface_journeys.rs`, `crates/taskboard-ui-slint/tests/journeys/settings_general_and_focus_journeys.rs` |

- **Historical non-UX plans** (134 files under `.artifacts/plans/`) and `docs/ux-surface-census.org` (40 historical ledger entries): **leave untouched** (historical point-in-time records; never scanned by `ux-coverage.sh`).

### 4.3 Live docs & cross-test doc comments (6 tiny edits)

- `docs/ux_planning.org:472`: update the integration-test-binary summary to reflect that `journeys.rs` is folded into `journey_suites.rs` (five integration test binaries under `crates/taskboard-ui-slint/tests/` — all journey suites under `journey_suites.rs` / `tests/journeys/`).
- `docs/widget_interactions.org:517`: update `=tests/journeys.rs= =us1_s3=, =us2_s1=` → `=tests/journeys/task_detail_card_and_overlay_journeys.rs= =us1_s3=, =us2_s1=`.
- Four cross-file doc comments in other test files:
  - `crates/taskboard-ui-slint/tests/journeys/board_move_journeys.rs:79` → `action_roundup_and_walk_journeys.rs::the_stack_walk_wraps_at_both_ends`
  - `crates/taskboard-ui-slint/tests/journeys/small_gated_journeys.rs:1167` → `review_walk_journeys.rs`
  - `crates/taskboard-ui-slint/tests/probes/plan_seek_probe_tests.rs:15` → `reminders_menus_and_palette_journeys.rs::planner_walk_landings_arm_the_hint`
  - `crates/taskboard-ui-slint/tests/probes/columns_seek_probe_tests.rs:11` → `reminders_menus_and_palette_journeys.rs`

---

## 5. Preservation invariants (non-negotiable)

1. **Zero lost tests & zero renamed tests**: exact set equality between the test
   function names in `tests/journeys.rs` before the split (427 pre-#1752; 429
   post-#1752) and the new tests added to `tests/journey_suites.rs`.
2. **Zero weakened assertions**: every test body moves verbatim (only
   `support::` → `crate::support::` via `use crate::support;`, shared helpers
   imported via `use crate::journeys_support::...`, the 6+1 `HEADLESS_RENDERER`
   normalizations, and the single complexity-flattening helper extraction in
   `the_picker_shares_chords_while_the_field_keeps_printables`).
3. **One-platform `DriverOptions` invariant**: `tests/journey_suites.rs` keeps
   one `mod support;` and one `pub(crate) const HEADLESS_RENDERER: bool = true;`;
   both plain `cargo test -p taskboard-ui-slint --test journey_suites` AND
   `cargo nextest run -p taskboard-ui-slint --test journey_suites` pass with 0
   failures and 0 skipped.
4. **Zero `ux-coverage.sh` regression**: capture `scripts/ux-coverage.sh <plan> --gate`
   summary lines for all 22 affected UX plans BEFORE deleting `tests/journeys.rs`
   and verify byte-identical `(FOUND, MISSING, AMBIGUOUS, BOUND, INVENTORY-MISS,
   WAIVED, UNNOMINATED, exit_code)` counts AFTER the split (all 8 gate-green
   plans stay exit 0).
5. **Zero production code touched**: zero diffs under `crates/*/src/`, `ui/`,
   `Cargo.toml`, `.config/nextest.toml`, or `.github/workflows/`.
6. **SonarCloud gate green**: zero new issues (`rust:S3776` flattened), ≤ 3%
   duplicated lines on new code (zero duplicated helpers across split files).
7. **`#![forbid(unsafe_code)]` / SPDX headers**: every new `.rs` file carries
   `// SPDX-License-Identifier: AGPL-3.0-only` at line 1 and zero `unsafe`.

---

## 6. Verification commands (Stage 2 & Stage 3; all cargo through memory-gate)

```sh
# 0. Pre-split snapshot (before removing tests/journeys.rs)
scripts/memory-gate.sh cargo nextest list -p taskboard-ui-slint --test journeys --test journey_suites > /var/tmp/journeys-before.txt
# Also snapshot scripts/ux-coverage.sh verdicts for all 22 UX plans before editing.

# 1. Plain cargo test on the merged binary (proves one-platform OnceLock invariant + zero panics)
scripts/memory-gate.sh cargo test -p taskboard-ui-slint --test journey_suites
# Expected: 963 passed; 0 failed (post-#1752; 961 pre-#1752)

# 2. Nextest on taskboard-ui-slint + test-name set equality check
scripts/memory-gate.sh cargo nextest list -p taskboard-ui-slint --test journey_suites > /var/tmp/journeys-after.txt
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint

# 3. UX coverage gate parity across all 22 updated UX plans + script self-test
bash scripts/ux-coverage.sh --self-test
# Compare all 22 plans' ux-coverage.sh summary lines against the pre-split snapshot (must be 0 regressions; all 8 exit-0 plans stay exit 0).

# 4. Full workspace nextest (flock-safe; defer if contended per dispatch discipline)
scripts/run-quality-gates.sh cargo nextest run --workspace
```

---

## 7. Stage 2 (IMPLEMENTATION) prompt (paste verbatim once PR #1752 merges)

You are the STAGE 2 (IMPLEMENTATION) agent for issue #1566 ("fold the 24.7k-line
`tests/journeys.rs` monolith into the merged `journey_suites` binary"), planned
at `.artifacts/plans/2026-12-02-split-journeys-monolith-plan.md` (read it in
full first; §§2–6 are normative, as are `AGENTS.md` §5/§6/§8 and
`docs/testing_strategy.org`). Repo: `D4id4los/taskboard`.

**Discipline (binding — `docs/agent_dispatch.org`; restated verbatim):**
A subagent is killed after ~600s without observable activity. **Long-command discipline**: (1) *The coverage trio never runs inside a subagent*: a stage-2/stage-3 agent's gate is the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe; background + poll with useful work between polls if needed); the dispatcher runs the full AGENTS §10 suite between stage 2's landing and stage 3's ship. *Flock-deferral rule: when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.* (2) *Stage 3's scope ends at PR-open*: push, open the PR, report — the dispatcher owns `gh pr checks --watch`, `mergeStateStatus CLEAN`, teardown, and at-merge issue closures. (3) *Any command expected over ~5 minutes runs backgrounded* with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait. Large scratch under `/var/tmp`, never `/tmp`. (4) **Every agent-launched cargo invocation routes through `scripts/memory-gate.sh`** — nothing bare. (5) *Stage prompts restate this discipline verbatim.* **Never commit with `--no-verify` or any hook bypass.** Never let a test or binary you run touch the user's real taskboard data (isolated config/data dir under `/var/tmp`; the real-home sandbox guard is landed: test helpers plant `TASKBOARD_TEST_SANDBOX`). **The required SonarCloud quality gate fails a PR whose NEW code has more than 3 % duplicated lines.**

**Environment**: worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-ui-split-journeys-monolith`,
branch `refactor/ui-split-journeys-monolith`. Work ONLY inside this worktree, by
absolute path; never touch the main checkout or any other `taskboard-WT-*`
directory.

**Precondition**: confirm PR #1752 (`fix/ui-bugs-hover-activation-chips`) is
merged on `origin/main` (`git fetch origin --prune`). Rebase
`refactor/ui-split-journeys-monolith` onto `origin/main` so `tests/journeys.rs`
includes PR #1752's 2 new tests (`clicking_add_task_on_an_inactive_stack_opens_create_on_the_first_click`
and `the_timers_creation_form_renders_above_the_break_rules_subsection`).

**Deliverables (clean standalone commits, each passing pre-commit hooks):**

1. **Snapshot baseline before editing**: record all test names in
   `--test journeys` and `--test journey_suites` under `/var/tmp/`, and record
   `scripts/ux-coverage.sh <plan> --gate` summary lines for all 22 UX plans in
   plan §4.2.
2. `refactor(ui): fold tests/journeys.rs into journey_suites per-suite modules`:
   - Create `crates/taskboard-ui-slint/tests/journeys/journeys_support.rs` with
     the 40 shared `pub(crate)` helpers listed in plan §3.1 (zero duplicate
     helpers across modules; no `#[allow(dead_code)]`).
   - Split `crates/taskboard-ui-slint/tests/journeys.rs` into the exact 16
     modules in plan §2 under `crates/taskboard-ui-slint/tests/journeys/`,
     placing PR #1752's two tests in their plan §3.2 homes
     (`board_basics_and_geometry_journeys.rs` and
     `board_drag_and_timers_journeys.rs`).
   - Register `journeys_support` and all 16 new modules in
     `crates/taskboard-ui-slint/tests/journey_suites.rs` (alphabetical) and
     delete `crates/taskboard-ui-slint/tests/journeys.rs`.
   - Normalize the 6+1 literal `headless_renderer: true` / bare
     `HEADLESS_RENDERER` sites to `crate::HEADLESS_RENDERER`.
   - In `review_walk_journeys.rs`, extract `cursor_index` out of
     `the_picker_shares_chords_while_the_field_keeps_printables` into a private
     helper `fn date_grid_cursor_index(harness: &Harness) -> Option<usize>`
     (plan §3.3 — pre-empts SonarCloud `rust:S3776` with zero assertion change).
   - Every new `.rs` file begins with `// SPDX-License-Identifier: AGPL-3.0-only`.
3. `docs(plans): re-point UX journey plans and docs to split journey_suites modules`:
   - Update the 160 executable citations across the 22 UX plans in plan §4.2
     (preserving each plan's bare-name vs full-root-relative spelling; never
     use partial `journeys/<mod>.rs` in §6 Test cells).
   - Update `docs/ux_planning.org:472`, `docs/widget_interactions.org:517`, and
     the 4 cross-test doc comments listed in plan §4.3.

**Diff-shape rules (binding)**: zero changes to `crates/*/src/`, `ui/`,
`Cargo.toml`, `.config/nextest.toml`, `.github/workflows/`, or
`scripts/ux-coverage.sh`.

**Verification**:
- `scripts/memory-gate.sh cargo test -p taskboard-ui-slint --test journey_suites`
  → 963 passed, 0 failed (exact set equality of all 429 folded test names).
- `scripts/ux-coverage.sh` on all 22 UX plans → zero regressions vs baseline
  snapshot; all 8 gate-green plans exit 0; `bash scripts/ux-coverage.sh --self-test`
  passes.
- `scripts/run-quality-gates.sh cargo nextest run --workspace` (background +
  poll; follow flock-deferral rule if contended).

Report: commit SHAs, exact before/after test counts and set-equality check,
ux-coverage parity result across all 22 plans, and gate status.

---

## 8. Stage 3 (REVIEW) prompt (paste verbatim)

You are the STAGE 3 (REVIEW) agent for issue #1566 ("fold the 24.7k-line
`tests/journeys.rs` monolith into the merged `journey_suites` binary"), planned
at `.artifacts/plans/2026-12-02-split-journeys-monolith-plan.md` (plan §§2–6
and `AGENTS.md` §5/§6/§8 are your review norms). Repo: `D4id4los/taskboard`.

**Discipline (binding — `docs/agent_dispatch.org`; restated verbatim):**
A subagent is killed after ~600s without observable activity. **Long-command discipline**: (1) *The coverage trio never runs inside a subagent*: a stage-2/stage-3 agent's gate is the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe; background + poll with useful work between polls if needed); the dispatcher runs the full AGENTS §10 suite between stage 2's landing and stage 3's ship. *Flock-deferral rule: when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.* (2) *Stage 3's scope ends at PR-open*: push, open the PR, report — the dispatcher owns `gh pr checks --watch`, `mergeStateStatus CLEAN`, teardown, and at-merge issue closures. (3) *Any command expected over ~5 minutes runs backgrounded* with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait. Large scratch under `/var/tmp`, never `/tmp`. (4) **Every agent-launched cargo invocation routes through `scripts/memory-gate.sh`** — nothing bare. (5) *Stage prompts restate this discipline verbatim.* **Never commit with `--no-verify` or any hook bypass.** Never let a test or binary you run touch the user's real taskboard data (isolated config/data dir under `/var/tmp`; the real-home sandbox guard is landed: test helpers plant `TASKBOARD_TEST_SANDBOX`). **The required SonarCloud quality gate fails a PR whose NEW code has more than 3 % duplicated lines.**

**Environment**: worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-ui-split-journeys-monolith`,
branch `refactor/ui-split-journeys-monolith`, with Stage 2's commits landed.
Work ONLY inside it, by absolute path.

**Review scope**:
1. Mechanically verify **exact test-name set equality**: diff the sorted list of
   `#[test]` function names in `origin/main:crates/taskboard-ui-slint/tests/journeys.rs`
   against the union of the 16 new modules under
   `crates/taskboard-ui-slint/tests/journeys/` — must be 0 dropped, 0 renamed,
   and include both PR #1752 tests.
2. Verify **zero weakened assertions**: confirm every moved test kept its exact
   assertions, including `the_picker_shares_chords_while_the_field_keeps_printables`
   (only `cursor_index` lifted to `date_grid_cursor_index`).
3. Verify **no helper duplication** across the 17 new files (SonarCloud ≤ 3%
   new-code duplication), all `DriverOptions` use `crate::HEADLESS_RENDERER`,
   every new file carries `// SPDX-License-Identifier: AGPL-3.0-only`, and zero
   production files (`crates/*/src/`, `ui/`, `Cargo.toml`) were modified.
4. Verify **`scripts/ux-coverage.sh`** parity across all 22 updated UX plans
   (all 8 gate-green plans exit 0; zero `journeys.rs::` left in any §6 Test
   cell, `bound-test:`, or `test-alias:`) and `bash scripts/ux-coverage.sh --self-test`.
5. Run plain `scripts/memory-gate.sh cargo test -p taskboard-ui-slint --test journey_suites`
   (must pass 100%, 0 failed) and
   `scripts/run-quality-gates.sh cargo nextest run --workspace` (or defer if
   lock contended per discipline).

**Code-quality mandate** (stage 3): beyond functional review, evaluate (a) code
quality: naming, comment discipline (comments state constraints, not narration),
idiomatic use of the approved stack, no dead code or speculative generality,
test quality per AGENTS §5; (b) the Single Responsibility Principle: the
crate-role boundaries of AGENTS §2 are the SRP line — the UI is a presentation
client; (c) a single level of abstraction per function body. Fix any findings
on the branch.

**Handoff**: push `refactor/ui-split-journeys-monolith` and open ONE PR to
`main` (`refactor(ui): fold tests/journeys.rs monolith into journey_suites (#1566)`-style
title; body cites `.artifacts/plans/2026-12-02-split-journeys-monolith-plan.md`
and `Closes #1566`), report the PR URL — and stop. Do not watch checks, do not
merge, do not remove the worktree.
