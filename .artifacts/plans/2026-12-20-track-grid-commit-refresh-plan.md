# Track Grid Commit Rung's Forced Refresh — Implementation Plan (#1903)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-track-grid-commit-refresh`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-track-grid-commit-refresh`
- **Issues:** `#1903` (closes it at merge)
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` — this
  chunk is a latent-defect fix inside US-2's already-accepted close semantics
  (the grid closes only itself and its mirror drops with the child — US-2/S2's
  dismissal column, plan `:386`; W-2's pinned seams, plan `:442`). It adds NO
  verb, badge, view, or setting: the grid's Commit rung and its `Cancelled`
  close half already exist in the accepted wiring (the N2/D4 shapes); the fix
  makes one unreachable arm's close behave like the two reachable twins the
  plan's US-2 steps already rule. The accepted UX plan is not edited; the gate
  needs **no new row** (extra code-side tests never trip the gate — it resolves
  plan nominations → code). **Gate baseline on the UNCHANGED tree** (run
  2026-12-20, this worktree): `bash scripts/ux-coverage.sh
  .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate
  --root .` → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`, exit 0. Stage 3 re-runs the
  same command and requires the same MISSING: 0.
- **Origin:** issue `#1903` (M3b-B2b review finding, review of the PR for
  #1254/#1823, 2026-12-13); round plan
  `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-plan.md` §B2b.
- **Worktree HEAD at planning:** `a33b4aaa4` = `origin/main` tip (branch
  created off it; every `file:line` below was opened and read on this HEAD).

---

## 1. Scope

Exactly the issue's defect: the track grid's `Commit` rung (the
`on_track_form_grid_key` seam's `K::Commit` branch) ends the
`EntryDatePicker` level via `close_entry_date_picker` — which emits NO
outcome for a `Cancelled` child exit under the form parent — and then runs
only `apply_outcomes` + `finish_mutation`. Neither drains `retired` nor
pushes `track_form_grid_open`, so the retired `Picker` level's grid mirror
(`track_form_grid_open`) would stay painted until some unrelated event
happens to run a refresh pass. The fix gives the rung the same local
`refresh_forced` tail the toggle close and the grid-dismiss seam carry, and
replaces the rung's stale comment (which claims "its mirror follows the
child" — true only after a refresh pass). Nothing else changes: no `.slint`
file, no view_state contract, no other seam.

## 2. The fix shape — DECIDED: the local `refresh_forced` tail (option a)

Insert one line — `a.refresh_forced(&window);` — after `a.finish_mutation
(&window)` in the `K::Commit` branch (tracking.rs:250-256), before the
`return`, and rewrite the branch's comment (tracking.rs:245-249) to state
the forced pass is the unmount mechanism. The rung then is byte-for-byte
the toggle close's shape (tracking.rs:188-193: close → apply_outcomes →
finish_mutation → **refresh_forced** → return).

Why not option (b) — change `close_entry_date_picker` to yield
`RefreshNow` (view_state.rs:1225-1230):

1. **It would double-refresh two green paths.** The toggle close
   (tracking.rs:189-192) and the grid-dismiss seam (tracking.rs:230-236)
   both run `apply_outcomes` and then their own explicit
   `refresh_forced`. With a `RefreshNow` outcome, `apply_outcomes` runs
   `refresh_forced` internally (refresh.rs:183 → :201-203), so each close
   would run the full pass twice per interaction.
2. **It rewrites a contract whose consumers are correct.**
   `close_entry_date_picker`'s `Vec::new()` for a `Cancelled` exit is the
   parent-consumption rule (`on_child_exit`, view_state.rs:4129-4153 — a
   non-Planner parent ignores `Cancelled`), the same shape every other
   child exit rides. The defect is not the contract; it is the rung
   missing the pass the other two callers add.
3. **The M4 twin shape stays verbatim.** B2b chose the local spelling so
   the grid-dismiss seam's documented shape ("the flag's unmount is the
   forced pass's derive", tracking.rs:233-235) stays the law; option (b)
   would falsify that comment and the toggle close's (tracking.rs:183-187)
   without any gain.

## 3. Verified premises — re-located on this worktree's HEAD (`a33b4aaa4`)

| Claim | Anchor (read this session) |
|---|---|
| The Commit rung's body (close, apply, finish, NO refresh) | `crates/taskboard-ui-slint/src/adapter/seams/tracking.rs:240-276`; the `K::Commit` branch `:250-256`; the stale comment `:245-249` |
| The toggle close's forced pass (the shape to copy) | `tracking.rs:180-221`; the close half `:181-194`, `refresh_forced` at `:192`, mechanism comment `:183-187` |
| The grid-dismiss seam's forced tail | `tracking.rs:227-239`, `refresh_forced` at `:236`, comment `:233-235` |
| `close_entry_date_picker` contract (Cancelled → no outcomes) | `crates/taskboard-ui-slint/src/view_state.rs:1225-1230`; `end_top_flow_with` `:4112-4123` (truncates, extends `self.retired`, calls `on_child_exit`); the parent's Cancelled-ignore `:4129-4153` (`:4151-4153` the `Vec::new()`) |
| `apply_outcomes` refreshes only on `RefreshNow` | `crates/taskboard-ui-slint/src/adapter/refresh.rs:121-247`; the `RefreshNow` arm `:183`, the pass trigger `:201-203` |
| `finish_mutation` never drains | `crates/taskboard-ui-slint/src/adapter/sync.rs:2097-2100` (`sync_view_context` + `sync`); `sync` takes `&self` (`sync.rs:93`) — cannot drain `retired` |
| The drain runs only in the refresh passes | `refresh.rs:509` (in `refresh()`), `refresh.rs:625` (in `refresh_forced()`, `:561+`) |
| The unmount funnel: a retired `Picker` level closes the grid flag | `refresh.rs:1879-1932` — the `Picker` arm `:1909-1914` (`set_track_form_grid_open(false)` `:1913`) |
| The mirror push: `grid_open = picker.is_some()` | `refresh.rs:1574+` (`push_track_form`), `:1691-1693`; `picker()` reads the live chain (`view_state.rs:1178-1184`), so a post-close pass would heal — but no pass runs inside the rung |
| Reachability — only three DatePicker mounts | `crates/taskboard-ui-slint/ui/app-window.slint:1360` (due editor), `:1706` (track task-detail face), `:1850` (track centered-modal face) |
| Reachability — the track mounts forward keys but arm no focus seam | `app-window.slint:1716`/`:1856` (`picker-key → track-form-grid-key`), `:1711`/`:1851` (`grid-focus-on-click: false`), NO `grid-focus-changed` binding on either; the due editor binds it at `:1378` |
| Reachability — clicks never emit code 8 | `crates/taskboard-ui-slint/ui/compositions/date-picker.slint:200` (chevron-left → 4), `:211` (chevron-right → 5), `:238` (steppers → 9/10), day cells → `day-clicked` `:274`; the track mounts run `show-time: false` (`app-window.slint:1712`, `:1852`) so the stepper TimeField is not mounted |
| `Commit` = code 8 | `crates/taskboard-ui-slint/src/due_edit.rs:94` (`from_code`, `:84-99`) |
| The `DatePicker` keymap context arms only via the due editor | `crates/taskboard-ui-slint/src/keyscope.rs:327-328` (`shell.date_picker_grid || inputs.field_phase_head_arms()`); `date_picker_grid` set only by the due seam (`crates/taskboard-ui-slint/src/adapter/seams/due.rs:28-36`, `:29`); `field_phase_head_arms` `keyscope.rs:87-88` reads `picker_field_phase` whose input is the DUE editor's picker (`crates/taskboard-ui-slint/src/adapter/sync.rs:2129-2132`) |
| Even armed, the keyboard Commit lands in the due editor | `Return → PickerCommit` (`crates/taskboard-ui-slint/src/keymap/presets.rs:1096`); `PickerCommit → UiEffect::PickerKey(Commit)` (`crates/taskboard-ui-slint/src/router.rs:2308-2310`); consumed at `crates/taskboard-ui-slint/src/adapter/effects.rs:379` → `apply_picker_key` (`due.rs:393-451`) reads `date_editor_mut()` (`:399`) — with the track form live that is `None`, a stale-stroke return |
| The twins' green pins (must stay green untouched) | `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs:225-338` (`us2_s2_panel_click_reaches_panel_one_click`; toggle-close leg `:295-311`, dead-space dismissal leg `:313-336`), `:340-379` (`us2_s3_grid_day_click_lands_in_form_field`, the direct-seam idiom `:363-366`) |
| Source-text inventory pins (unaffected by the one-line fix) | `crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs:994-1032` (the dismiss seam's child-first order `:999-1018`; the grid-dismiss body's `close_entry_date_picker(` present / `close_track_entries()` absent `:1027-1032`); `crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs:619` (`track_form_grid_key` listed) |
| Goldens | `crates/taskboard-ui-slint/tests/goldens/manifest.toml:73-78` — `track-entries-1.0-1000` = "time-entries overlay; closed rows + armed deletes": no committed golden mounts the track form or the grid. NONE change |
| UX plan's US-2 steps (the cited owner) | `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md:281-299` (US-2 story), `:381-387` (S1/S2/S3 table), `:442` (W-2's pinned seams + journey names) |

## 4. Reachability verdict on HEAD — STILL UNREACHABLE (the defect stays latent)

Three independent closures, all verified above:

1. **No click path:** the composition's clicks emit codes 4, 5, 9, 10 only
   (date-picker.slint:200, :211, :238) and day cells use the separate
   `day-clicked` callback (:274); the track mounts run date-only
   (`show-time: false`), so the steppers are not even mounted. Code 8
   originates from no pointer event.
2. **No keyboard arm:** the `DatePicker` keymap context (which owns
   `Return → PickerCommit`, presets.rs:1096) arms only while the DUE
   editor's grid holds focus or the DUE editor's field phase is live —
   both facts are due-editor-scoped (due.rs:29, sync.rs:2129-2132) and
   the flows are XOR with the track form, so while the track grid is open
   the context is disarmed. The track mounts bind no `grid-focus-changed`.
3. **No routed effect:** even if the context were somehow armed, the
   keyboard's `UiEffect::PickerKey` lands in `apply_picker_key`
   (effects.rs:379), which operates on the DUE editor and returns as a
   stale-stroke no-op when the track form is the live flow (due.rs:399).

Consequence: severity stays p3/latent, the suite is green today for the
right reason, no live render changes, and the test must drive the rung at
its seam (see §5) — a journey's pointer/keyboard path cannot reach it.

## 5. Named tests — one behaviour, one test, lowest layer

**NEW (the red):** `us2_s4_grid_commit_key_drops_the_grid` in
`crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`,
immediately after `us2_s3` (insert at `:380`).

- **Layer:** the journey harness's real-window mount with a DIRECT seam
  invocation — `harness.handle.window().invoke_track_form_grid_key(8)` —
  the exact idiom `us2_s3` established for the day click
  (m3b_overlay_stacking_journeys.rs:363-366), whose cell click is the same
  unreachable-through-the-pointer shape. This is the lowest layer that can
  observe the defect: the rung is a closure installed on the mounted
  window (`install_tracking_seams`, tracking.rs:240-276); the view_state
  layer is correct (§2, decision 3) and a unit test there would pin the
  contract, not the bug. No new imports or helpers (the file's header and
  `us2_s3`'s recipe cover everything).
- **Recipe:** `us2_s3`'s verbatim mount (golden_state → NavFocusDown →
  TaskEdit → "Time entries" click → `invoke_track_form_add_requested` →
  "Calendar" click → assert `get_track_form_grid_open()`), then
  `invoke_track_form_grid_key(8)` + `advance_time(0)`, then the typed
  oracle: `!window.get_track_form_grid_open()` (the grid-mirror fact —
  a window property read, never label/status/log text), plus the two
  structural scope facts of the same single behaviour (the close-half's
  is-a-child-rung shape, exactly `us2_s2`'s dead-space trio
  :318-336): `window.get_track_form_open()` stays true and
  `harness.engine.drain().is_empty()` (the close dispatches nothing).
- **RED reason on the unchanged tree:** the rung runs
  `apply_outcomes(&[])` (no outcome → no pass, refresh.rs:201-203) +
  `finish_mutation` (no drain, sync.rs:2097-2100), so the retired
  `Picker` level is never drained and `track_form_grid_open` stays `true`
  — the first assert fails with the grid-mirror fact true. This is the
  desired-semantics red, not a currently-pins tolerance: nothing is
  weakened, and the test keeps asserting the desired shape after the fix.
- **GREEN mechanism after the fix:** the added `refresh_forced` runs the
  full pass, whose `retire_levels` drains the level and closes the flag
  (refresh.rs:625 → :1909-1914).

**PINS (must stay green, untouched, names unchanged):**

| Test | Home | What it pins |
|---|---|---|
| `us2_s2_panel_click_reaches_panel_one_click` | `tests/journeys/m3b_overlay_stacking_journeys.rs:225-338` | the toggle close's forced pass (one-click close + re-open, `:295-311`) and the grid-dismiss seam (dead-space closes only the grid, `:313-336`) |
| `us2_s3_grid_day_click_lands_in_form_field` | same, `:340-379` | the day-click close (the `Completed` exit's unmount) |
| the overlay-host stacking inventory's tracking block | `tests/inventory/overlay_host_stacking_inventory.rs:994-1032` | source-text facts on the dismiss seams (child-first order; the grid-dismiss body's shape) |
| `us2_s1_grid_toggle_mounts_inside_panel_field` + `om_us1_s1_track_form_grid_opens_without_form_growth` | `tests/journeys/task_detail_card_and_overlay_journeys.rs` (per the UX plan's W-2 row, `:442`) | the grid mount inside the panel host |

The suite also carries the view_state-level `arm_child_for_test` pins for
`Flow::EntryDatePicker` (view_state.rs:9499-9568) — the contract tests;
the fix touches none of them.

## 6. Goldens

NONE re-baselined. The rung is unreachable through the live UI (§4), so no
live render changes today; the fix only makes an already-ruled close
shape consistent in a path no golden captures (the only track golden,
`track-entries-1.0-1000`, mounts the overlay with closed rows and the
form/grid shut — manifest.toml:73-78). No PNG, no `manifest.toml`, no
`.geometry.toml` change. Stage 3 verifies: `git status` clean of
`tests/goldens/` and a green golden suite run inside the full gate.

## 7. Tasks — commits in order

1. **`docs(plan): the track grid's Commit rung carries the forced refresh pass (#1903)`**
   — this file, before any code.
2. **`fix(ui): the track grid's Commit rung carries the forced refresh pass (#1903)`**
   — ONE atomic commit carrying the test-first pair (the house precedent:
   the red is demonstrated uncommitted; the commit carries the green final
   state only — a red-only commit would strand a failing suite at that
   SHA):
   - TDD red: write `us2_s4_grid_commit_key_drops_the_grid` (§5) into
     `tests/journeys/m3b_overlay_stacking_journeys.rs` after `us2_s3`;
     run `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
     us2_s4_grid_commit_key_drops_the_grid` → 1 FAILED (the grid-mirror
     fact true). Do not commit the red.
   - The fix: in
     `crates/taskboard-ui-slint/src/adapter/seams/tracking.rs:250-256`,
     insert `a.refresh_forced(&window);` after `a.finish_mutation(&window);`
     and rewrite the branch comment (`:245-249`) to name the forced pass
     as the unmount mechanism (the toggle close's comment shape,
     `:183-187`). Nothing else in the file changes.
   - Green: the same nextest spelling → 1 passed; then the twins:
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
     us2_s2_panel_click_reaches_panel_one_click` and `… us2_s3_grid_day
     _click_lands_in_form_field` → green; then the inventory targets:
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
     --test overlay_host_stacking_inventory --test seam_inventory` →
     green. Then `scripts/memory-gate.sh cargo fmt --all` and commit
     (hooks run clippy automatically; never `--no-verify`).
3. **`docs(ui): the grid Commit rung's forced pass in the stacking annex`**
   — ONLY if `docs/widget_interactions.org`'s child-ladder section names
   the commit rung's close shape; check by reading it first. If it does
   not mention the rung, SKIP this task (do not invent doc surface).

## 8. Gates (stage 2 handoff; stage 3 re-verifies)

Every cargo invocation through `scripts/memory-gate.sh`; the FULL suite
ONLY as `scripts/run-quality-gates.sh cargo nextest run --workspace`
(background + poll; flock-safe). No coverage trio locally (CI's Code
Coverage job is the oracle); never `cargo mutants` (a `--list` listing is
allowed; no runs). Handoff block: fmt check, clippy `-D warnings`, full
nextest, `cargo test --doc --workspace`, `cargo deny check`,
`python3 scripts/check_slint_tokens.py` (unchanged — no `.slint` edit),
and `bash scripts/ux-coverage.sh
.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
--gate --root .` (exit 0, MISSING: 0 — §header's baseline).

## 9. Acceptance checklist (stage 3)

- [ ] The diff touches exactly two files:
      `crates/taskboard-ui-slint/src/adapter/seams/tracking.rs` (one added
      line + comment rewrite in the `K::Commit` branch) and
      `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
      (one new test after `us2_s3`). No `.slint` file, no view_state.rs,
      no goldens, no manifest.
- [ ] `close_entry_date_picker` (view_state.rs:1225-1230) is untouched —
      the contract change (option b) was rejected (§2).
- [ ] The toggle close (tracking.rs:192) and the grid-dismiss tail
      (tracking.rs:236) are untouched; `us2_s2` and `us2_s3` green.
- [ ] No test weakened or deleted; the new test asserts the desired
      semantics (no `currently_pins` name), typed oracles only (window
      property reads + `engine.drain()`), no text assertions.
- [ ] Goldens: none re-baselined (`git status` clean under
      `tests/goldens/`).
- [ ] Full gate green (`scripts/run-quality-gates.sh cargo nextest run
      --workspace` + fmt/clippy/doc/deny/tokens), UX gate exit 0 with
      MISSING: 0.
- [ ] Commit subjects/bodies match §7; every commit stands alone.

## 10. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #1903 "backlog: the
track grid's Commit rung closes the picker with no refresh pass — the
grid mirror would stay painted if the rung were ever armed". The accepted
plan is committed on your branch:
.artifacts/plans/2026-12-20-track-grid-commit-refresh-plan.md — read it
FIRST (it carries every verified premise and the full rationale), then
AGENTS.md. You implement exactly the plan; no scope growth.

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-track-grid-commit-refresh
Branch:   fix/ui-track-grid-commit-refresh  (already checked out; never
create, move, lock or delete the worktree; never touch the main checkout
/home/viktoria/src/taskboard or another worktree)

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's `run_in_background`, polled with short checks
  and useful work between polls; no sleep-loop pollers. Commit all landed
  work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>`
  (full suites only through `scripts/run-quality-gates.sh cargo nextest
  run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose
  no-argument mode appends the coverage trio); never a bare cargo
  command, never `--no-verify`. Set
  CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-track-grid-commit-refresh
  explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh
  cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background +
  poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle).
  Never run `cargo mutants` (a `--list` listing is allowed; no runs) —
  mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in
  D4id4los/taskboard the moment they are found (search first:
  `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`;
  comment on the existing issue instead of duplicating). Every NEW issue
  gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7):
  `backlog` + one or more category labels (`architecture`, `refactoring`,
  `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`,
  `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`,
  `observability`, `scaling`, `design`, `chore`) + exactly one of
  `p1`/`p2`/`p3` + exactly one of
  `effort:low`/`effort:medium`/`effort:high` + exactly one of
  `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary
  plus a permalink to the originating plan/report under `.artifacts/`.
  Use existing labels only; never act on another repository. Report the
  issue numbers.

THE WORK (plan §5 and §7 task 2; TDD-first):

1. RED. In
   crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs,
   immediately after `us2_s3_grid_day_click_lands_in_form_field` (ends
   line 379), add `us2_s4_grid_commit_key_drops_the_grid`: us2_s3's
   verbatim mount recipe (fixture::golden_state; press_preset NavFocusDown;
   press_preset TaskEdit; click_by_label "Time entries";
   invoke_track_form_add_requested; click_by_label "Calendar"; assert
   get_track_form_grid_open()), then
   `harness.handle.window().invoke_track_form_grid_key(8);` +
   advance_time(0), then assert `!get_track_form_grid_open()` (the
   grid-mirror fact), `get_track_form_open()` stays true, and
   `harness.engine.drain().is_empty()`. No new imports. Run
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   us2_s4_grid_commit_key_drops_the_grid` → expect exactly 1 FAILED (the
   grid-mirror assert). Do NOT commit the red.
2. GREEN. In
   crates/taskboard-ui-slint/src/adapter/seams/tracking.rs, the
   `K::Commit` branch of `on_track_form_grid_key` (lines 250-256): insert
   `a.refresh_forced(&window);` after `a.finish_mutation(&window);`,
   before the `return`. Rewrite the branch's comment (lines 245-249) to
   name the forced pass as the unmount mechanism (mirror the toggle
   close's comment shape, lines 183-187). Touch NOTHING else in the file.
3. Re-run the new test → 1 passed. Then the twins:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   us2_s2_panel_click_reaches_panel_one_click` and
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   us2_s3_grid_day_click_lands_in_form_field` → green; then
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test overlay_host_stacking_inventory --test seam_inventory` → green.
4. `scripts/memory-gate.sh cargo fmt --all`, then commit ONE commit:
   `fix(ui): the track grid's Commit rung carries the forced refresh pass
   (#1903)` with a body naming the mechanism (the rung emitted no outcome
   and finish_mutation never drains — the forced pass is what unmounts
   the grid, the toggle close's twin shape). Never `--no-verify`.
5. Full gate: `scripts/run-quality-gates.sh cargo nextest run
   --workspace` (background + poll). Plus `scripts/memory-gate.sh cargo
   fmt --all -- --check`, `scripts/memory-gate.sh cargo clippy
   --workspace --all-targets -- -D warnings`,
   `scripts/memory-gate.sh cargo test --doc --workspace`,
   `scripts/memory-gate.sh cargo deny check`, and
   `python3 scripts/check_slint_tokens.py`.

TRAPS (the invariants that could silently break — each is plan §3-§6):
- The toggle close's forced pass (tracking.rs:192) and the grid-dismiss
  seam's tail (tracking.rs:236) must stay byte-identical; us2_s2 and
  us2_s3 must stay green untouched.
- close_entry_date_picker (view_state.rs:1225-1230) is UNTOUCHED — the
  contract change was rejected (plan §2); if you find yourself editing
  view_state.rs or any .slint file, you have left scope: stop and report.
- No test weakened, renamed, or deleted; the new test asserts desired
  semantics with typed oracles (window property reads + engine.drain()),
  never text.
- No golden re-baseline: tests/goldens/ stays untouched (plan §6).
- The rung is UNREACHABLE through the live UI (plan §4) — do not "fix"
  reachability (no grid-focus-changed binding on the track mounts, no
  keymap change); that is out of scope and would be a new capability
  needing a UX ruling.

HANDOFF: commit(s) landed on the branch, gates green (or "gate deferred:
lock held by <holder>" after committing), worktree left in place, NO
push, NO pull request, NO issue actions beyond the standing-backlog rule.
Report: the commit sha(s), the red→green evidence (the failing assert and
the passing run), the gate outputs, and any backlog: issue numbers.
```

## 11. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #1903 "backlog: the
track grid's Commit rung closes the picker with no refresh pass — the
grid mirror would stay painted if the rung were ever armed". The accepted
plan is committed on the branch:
.artifacts/plans/2026-12-20-track-grid-commit-refresh-plan.md — read it
FIRST, then AGENTS.md. You review the landed implementation against the
plan; you do not redesign it.

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-track-grid-commit-refresh
Branch:   fix/ui-track-grid-commit-refresh  (already checked out; never
create, move, lock or delete the worktree; never touch the main checkout
/home/viktoria/src/taskboard or another worktree)

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's `run_in_background`, polled with short checks
  and useful work between polls; no sleep-loop pollers. Commit all landed
  work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>`
  (full suites only through `scripts/run-quality-gates.sh cargo nextest
  run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose
  no-argument mode appends the coverage trio); never a bare cargo
  command, never `--no-verify`. Set
  CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-track-grid-commit-refresh
  explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh
  cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background +
  poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle).
  Never run `cargo mutants` (a `--list` listing is allowed; no runs) —
  mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in
  D4id4los/taskboard the moment they are found (search first:
  `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`;
  comment on the existing issue instead of duplicating). Every NEW issue
  gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7):
  `backlog` + one or more category labels (`architecture`, `refactoring`,
  `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`,
  `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`,
  `observability`, `scaling`, `design`, `chore`) + exactly one of
  `p1`/`p2`/`p3` + exactly one of
  `effort:low`/`effort:medium`/`effort:high` + exactly one of
  `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary
  plus a permalink to the originating plan/report under `.artifacts/`.
  Use existing labels only; never act on another repository. Report the
  issue numbers.

REVIEW (the plan §9 checklist is your rubric; verify each item from the
worktree, not from the plan's claims):
- The diff is exactly: one added `a.refresh_forced(&window);` + comment
  rewrite in the `K::Commit` branch of
  crates/taskboard-ui-slint/src/adapter/seams/tracking.rs (the branch was
  lines 250-256 pre-change), and one new test
  us2_s4_grid_commit_key_drops_the_grid after us2_s3 in
  crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs.
- close_entry_date_picker (view_state.rs:1225-1230) untouched; no .slint
  change; tests/goldens/ untouched (git status proves it).
- The toggle close (tracking.rs forced pass) and the grid-dismiss tail
  unchanged; us2_s2 and us2_s3 green.
- No test weakened or deleted; typed oracles only, no text assertions.
- Re-run: `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  us2_s4_grid_commit_key_drops_the_grid` (green), the two twins, the two
  inventory targets, then the FULL suite as `scripts/run-quality-gates.sh
  cargo nextest run --workspace` (background + poll) and the rest of the
  handoff block (fmt check, clippy -D warnings, cargo test --doc
  --workspace, cargo deny check, python3 scripts/check_slint_tokens.py),
  plus the UX gate: `bash scripts/ux-coverage.sh
  .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
  --gate --root .` → exit 0, MISSING: 0 (the plan header's baseline).
- Fix anything you find ON the branch (small review fixes amend or add a
  commit with a proper subject; never weaken the new test to pass).

HANDOFF — your scope ends at PR-open: `git push -u origin
fix/ui-track-grid-commit-refresh`, open the PR to `main` with `gh` (title
`fix(ui): the track grid's Commit rung carries the forced refresh pass
(#1903)`, body = summary + a 'Render review' section stating exactly what
a human will experience differently (before → after — expected: nothing
today, the rung is unreachable; the fix makes a latent arm consistent
with the toggle close and the dismissal, so no live render changes until
the rung is ever armed) + test evidence (the new test's red→green, the
twins and inventory green, the full gate) + `Closes #1903`), then STOP —
do not watch checks, do not merge, do not comment on or close issues, do
not remove the worktree; the dispatcher owns all of that.
Report: the PR URL, the review findings (or "clean"), the gate outputs,
and any backlog: issue numbers.
```
