# App-Window Re-Exports the Date-Picker Facts Global — Chunk Plan (#1816)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-app-window-exports-date-picker-facts`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-app-window-exports-date-picker-facts`
  (off `origin/main` at `1d9fecd30`)
- **Issue:** `#1816` (`backlog:` — this chunk closes it)
- **Origin:** the M3b overlay-stacking stage-A sweep; the UX plan's
  US-1/S1 row and its stage-2 erratum alias in
  `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
  §8 (the `test-alias:` block at `:490`). Normative for this chunk:
  the issue text as corrected in §3 below.
- **Size:** S — one export token in `ui/app-window.slint` plus one
  journey test. Estimated diff: one within-line insertion + ~30 test
  lines.
- **Decision gate:** **PLANNED.** This is a DX/observability change
  with zero user-visible effect: the exported global already exists,
  is consumed by the production mounts, and re-exporting widens only
  the generated Rust module's API. No pixel, no logic, no state
  changes (semantics argued from this tree in §2). The UX journey law
  does not apply (no new or changed user-visible capability — an
  export token; `docs/ux_planning.org`'s user-visible-verb test
  fails), so no UX journey plan section and no `ux-coverage.sh` gate
  for this chunk.

---

## 1. The change

`crates/taskboard-ui-slint/ui/app-window.slint` line 101 — insert
`DatePickerFacts, ` immediately after `MenuPanelFacts, ` in the
re-export list. The line stays a single line (house style; no line
count change). The whole line after the edit, paste-ready:

```slint
export { Theme, Typography, Semantic, Responsive, TooltipState, MenuPanelFacts, DatePickerFacts, StatusPanelFacts, StatusPanelData, StatusPanelPosture, StatusAudioPosture, SettingsScrollFacts, SettingsRoamingFacts, SettingsBoardFacts, SettingsFacts, DragState, FocusScrollHint, FocusFacts, MaskWalkFacts, ScrollPageHint, EditingFacts, EditorScope, TaskViewWalkFacts, TrackPanelFacts, TrackPanelWalkFacts, DropdownConsumer, DropdownFacts, DropdownLadder, PriorityPickerFacts, TimeFieldFacts, TodayAnchorFacts, TimerSetterFacts, HabitPauseFacts, HabitQuotaFacts, HabitAnchorFacts, TodayViewport, TodayClipFacts, TodayLayoutFacts, TryRefocus }
```

Placement rationale: `DatePickerFacts` rides the same import line as
`MenuPanelFacts` (`app-window.slint:86`, both from `menu-facts.slint`),
so the token sits with its source family. Nothing else in the file
changes; the block's existing comment (`app-window.slint:99-100` —
"Re-export the globals so the generated Rust module exposes them")
already states the reason and stays verbatim.

## 2. Why a re-export is behaviour-neutral (Slint semantics, from this tree)

- `ui/app-window.slint` is the compilation ENTRY
  (`crates/taskboard-ui-slint/build.rs`, `compile_app_window` —
  `slint_build::compile_with_config("ui/app-window.slint", …)`), and
  `src/lib.rs:18` does `slint::include_modules!()`. Slint's export
  rule: only names exported **from the entry file** appear in the
  generated Rust module. `export { X }` therefore widens the module's
  API and nothing else — it adds generated accessor types; it does
  not re-parse, re-instantiate, or re-initialize anything.
- A Slint `global` is a singleton **per compilation**. The
  `DatePickerFacts` instance the production mounts already read and
  write (writers `ui/views/task-view.slint:1250-1263` + call sites
  `:1291-1321,1356-1360`; reader `ui/app-window.slint:1287-1290`, the
  M1 editor-unit host bindings) is the same instance the new export
  exposes — there is no "second instance" mechanism in the language.
- In-tree proof that export + internal consumption share one
  instance: every sibling facts global is BOTH re-exported (line 101)
  AND consumed internally, and journeys drive both sides through the
  one generated module — `TimerSetterFacts` is set by a journey and
  the window's own mount re-places against it
  (`tests/journeys/task_detail_card_and_overlay_journeys.rs:1426`
  sets, the host reads), `MenuPanelFacts` is written by the window's
  mirrors and read by journeys
  (`tests/journeys/journeys_support.rs:50-54`), `HabitPauseFacts` is
  asserted by journeys
  (`tests/journeys/habit_surface_journeys.rs:518,585`). If `export`
  minted a fresh instance, those journeys would have failed long ago.
  The `ExportRefusalLabels` re-export (`app-window.slint:28-30`) is
  the documented precedent: "the journey corpus's structural pin
  reads the table over the compiled module" — the same single table
  the window renders.
- Initialization is unaffected: the global's `in-out` properties
  default to 0 per its declaration (`menu-facts.slint:30-35`) at
  component creation, export or no export. The M1/M2 mounts observe
  identical values before and after this change.

## 3. Verified premises & corrections to the issue text

All anchors re-opened on this worktree's HEAD `1d9fecd30` =
`origin/main`.

| Claim | Anchor (read this session) |
|---|---|
| The facts re-export block sits at `app-window.slint:101` (comment `:99-100`) | `ui/app-window.slint:99-101` |
| `DatePickerFacts` imported, not re-exported | imported `app-window.slint:86` (with `MenuPanelFacts`, `HabitPauseFacts`, `HabitQuotaFacts`); absent from the `:101` list |
| Declaration: `anchor-x/y/width/height`, all `in-out <length>`, default 0 | `ui/menu-facts.slint:30-35` |
| Production writers: click-time push + keep-alive mirrors | `task-view.slint:1250-1263` (`push-due-anchor`/`push-scheduled-anchor`), mirrors `:1291-1321`, the due cell's `edit-asked()` push `:1356-1360` |
| Production reader: the M1 editor-unit host binds the facts | `app-window.slint:1287-1290` |
| `taskboard_ui_slint::DatePickerFacts` does not exist | entry-file export rule (§2, `build.rs` `compile_app_window`, `src/lib.rs:18`); the only Rust route today is the om probe's own module (§3 rows below) |
| The om probe route (test-alias) | `tests/overlay_migration_probe.slint:15,19` (local `import` + `export { DueDayModel, DatePickerFacts }`), probe reads `tests/probes/overlay_migration_probe_tests.rs:208,677` |
| The probe REPLAYS the real push by hand | `overlay_migration_probe_tests.rs:205-216` — "the click-time push (the real handler's writes, replayed)" via `facts.set_anchor_x(...)` on a reconstructed fixture, not the real `AppWindow` |
| `picker-anchor-*` does not exist and must not | `menu-facts.slint:21-29` (the M3b B2a re-anchor law: "no picker-anchor facts ride this global"), pinned structurally by `tests/inventory/overlay_host_stacking_inventory.rs:832-838` |
| Journeys read sibling facts globals on the real `AppWindow` | `task_editors_and_today_journeys.rs:800-811` (`TimeFieldFacts`, same file as the new test), `habit_surface_journeys.rs:518`, `task_detail_card_and_overlay_journeys.rs:1426`, `habit_board_reassign_journeys.rs:155`, `batch2b_keymap_history_polish_journeys.rs:308` |
| The due-editor walk + click seam the new test reuses | `task_editors_and_today_journeys.rs:880-886` (`NavFocusDown` ×2, `NavNextView` ×2, `click_by_label("Edit due date")`, `advance_time(0)`, `date_picker_open` guard) |
| Journeys are modules of the `journey_suites` test target | `tests/journey_suites.rs:140-141` |
| Accept-list: no `.slint` pins; the only taskboard-ui-slint pins are `src/presentation.rs` text constants | `scripts/mutation-accepted.txt` (`:49-64` and the rest of its taskboard-ui-slint block) |

**Corrections to the issue text** (also posted as a comment on
`#1816`):

1. **`picker-anchor-*` is a misnomer carried from the M2-era
   design.** `DatePickerFacts` carries `anchor-x/y/width/height`
   (`menu-facts.slint:31-34`); the M3b B2a re-anchor deliberately
   retired the picker-anchor half ("no picker-anchor facts ride this
   global", `menu-facts.slint:29`), and an inventory test pins the
   absence (`overlay_host_stacking_inventory.rs:832-838`). What the
   export exposes is the picker's **anchor facts** (the keep-alive
   rect), not `picker-anchor-*` properties.
2. **The export list is at line 101, not ~98** (`app-window.slint:99-101`).
3. **The rider's two guesses are already satisfied:**
   `HabitAnchorFacts` (`views/task-view.slint:73`) and
   `TodayAnchorFacts` (`ui/today-anchor.slint:13`) are both in the
   `:101` list. `DatePickerFacts` was the one remaining
   production-consumed facts global outside it.

## 4. The audit rider (V3) — every `export global` under `ui/`, verdicts

45 `export global` declarations under `crates/taskboard-ui-slint/ui/`
(git grep). 39 are re-exported from the entry (list `:101`, plus
`ExportRefusalLabels` `:30`, `SettingsModel` `:74`, `BoardBarFacts`
`:103`, `SettingsBoardCopy` `:104`) or declared `export global` in the
entry file itself (`KeyboardState` `:133`, `UiStatus` `:171` — the
adapter reads `UiStatus` at `src/adapter/mod.rs:1553` and
`src/adapter/settings.rs:340`). The complete not-re-exported set,
with verdicts:

| Global | Declared | Rust reader today | Verdict |
|---|---|---|---|
| `DatePickerFacts` | `menu-facts.slint:30` | none — om probe only (probe-local export) | **Export in this chunk.** Production-consumed (writers + reader in §3) — the only facts global a journey cannot read on the real window; the US-1/S1 liveness pin wants exactly that (§5). |
| `HabitCaptionFacts` | `views/task-view.slint:56` | probe only (`tests/task_detail_fit_probe.slint:15` local export; `tests/probes/task_detail_fit_probe_tests.rs:184`) | Out of scope (b). The declaration's own comment: "No production consumer; the probe is the only reader" — the probe route works; no journey wants it on the real window. |
| `TrackRectFacts` | `widgets/task-card.slint:46` | probe only (`tests/task_card_hover_probe.slint:14`; `tests/probes/task_card_hover_probe_tests.rs:45,112`) | Out of scope (b). Same deliberately probe-scoped seam. |
| `OverlayMenuWidth` | `widgets/anchored-overlay.slint:106` | none (pure layout helper; internal `.slint` calls at `app-window.slint:1409` etc.) | Out of scope (b). Not a facts/observability family; no Rust consumer wants it. |
| `SettingsPublishCopy` | `views/settings-view.slint:645` | none (display-copy table; internal `.slint` reads at `app-window.slint:2799`, `settings-view.slint:1524-1528`) | Out of scope (b). UI copy, not a facts/anchor global — outside the rider's observability surface. |
| `TwoColumnBreakpoint` | build-generated (`build.rs` `write_breakpoint_bridge`, `:268`) | none (the Rust oracle is `EXPANSIVE_MIN_WIDTH` in `src/responsive.rs`; `theme.slint:134` consumes the global) | Out of scope (b). A build-time config bridge, not a facts family. |

**Rider verdict: making the observability surface uniform needs
exactly one token — no second token, no new facts, no new seams.**
`DatePickerFacts` is the only (a)-class gap (test code wants it, §5);
the rest are (b) no-consumer probe-internal or non-facts globals with
their deliberate scope documented at their declarations. **No new
`backlog:` issues are filed** — the audit closes the rider instead
(each out-of-scope row above already carries its rationale at
`file:line` in this plan, the permalink-bearing artefact).

## 5. The test (V4): one journey liveness pin, RED-first

**Decision: option (ii) — add ONE journey test.** Option (i) ("the
export's existence is proven by compilation of existing callers")
does not hold: there are NO existing callers of
`taskboard_ui_slint::DatePickerFacts`, so compilation would pin
nothing. The new test is both the compile-level pin (the type must
resolve) and the liveness pin the issue asks for.

- **File:** `crates/taskboard-ui-slint/tests/journeys/task_editors_and_today_journeys.rs`
  (the due-picker journeys' home; module of the `journey_suites`
  target, `tests/journey_suites.rs:140-141`).
- **Name:** `the_due_edit_click_lands_the_picker_anchor_facts`.
- **Arrange:** the boundary journey's opening walk verbatim
  (`:880-886`): `fixture::journey_state()`, task1 due set,
  `NavFocusDown` ×2, `NavNextView` ×2,
  `click_by_label("Edit due date")`, `advance_time(0)`, guard
  `date_picker_open`.
- **Oracle (typed/structural, floor not ceiling):** read
  `harness.handle.window().global::<taskboard_ui_slint::DatePickerFacts>()`
  and assert `get_anchor_width() > 0.0` and `get_anchor_height() >
  0.0` — the realized rect landed, i.e. the production click-time
  push (`task-view.slint:1356-1360`) fired on the REAL `AppWindow`.
  No text, no wall clock (`advance_time(0)` is the deterministic
  settle bump the sibling tests use), no transient intermediates.
- **Why it is not a duplicate:** the keep-alive/placement mechanics
  are pinned by the om probe — but on a RECONSTRUCTED fixture module
  with the push replayed by hand (`overlay_migration_probe_tests.rs:205-216`
  says so verbatim; `om_us2_s2` at `:665-699` injects values it then
  reads back). No test today observes the real window's own writer.
  This test is the only pin of "the real `AppWindow` publishes the
  picker anchor to the global" — the journey-level liveness the
  stage-A sweep could not route. It deliberately does NOT re-pin
  placement (below/never-covers) — that stays the probe's
  lowest-layer pin ("higher layers test routing only", AGENTS §5).
- **RED first:** write the test BEFORE the export token; run
  `scripts/memory-gate.sh cargo check -p taskboard-ui-slint --test
  journey_suites` (cold target dir: background it per the long-command
  discipline) — it fails with an unresolved
  `taskboard_ui_slint::DatePickerFacts` type error. Record the output.
  Then the one-token export (§1); the same command compiles; then
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  the_due_edit_click_lands_the_picker_anchor_facts` is green.
- **Alias route NOT migrated:** moving US-1/S1's evidence off the om
  probe (the `test-alias:` block, UX plan §8 `:490`) would mean
  rewriting probe pins as journey pins — not trivial, not
  behaviour-neutral bookkeeping. Out of scope; the aliases stay
  valid. (No follow-up issue: nothing is broken — the probe pins are
  correct at their layer.)
- **Commit shape:** ONE standalone commit carrying the token and the
  test (a RED-only commit would not build — rebase-merge hygiene,
  AGENTS §8):
  `fix(ui): re-export the date-picker facts global and pin its journey liveness (#1816)`

## 6. Goldens, inventory, duplication, mutations

- **Goldens: NONE may change — STOP rule.** The 175 files under
  `tests/goldens/` render the window's tree; an export token changes
  no element, layout, or paint. If any golden file shows up modified
  after a run, STOP and report — that would mean a premise here is
  wrong, not a re-baseline opportunity.
- **Inventory rows: NONE added or flipped.** The stacking inventory
  pins mounts and pair relations; this chunk adds no mount. The
  `picker-anchor` absence pin (`overlay_host_stacking_inventory.rs:832-838`)
  reads `menu-facts.slint`, untouched here.
- **SonarCloud duplication gate (≤3% new):** the token adds zero
  lines; the journey test's four `harness.press` arrange lines are
  its file's idiomatic walk (every sibling test inlines them — no
  shared helper required; do not introduce one for ~4 lines).
- **Mutations: none.** No `cargo mutants` in stage 2 or 3 (operator
  ruling 2026-12-16); no accept-list entries are created (nothing
  text-producing or unkillable is added).

## 7. Sibling overlap (V5)

- **PR #2051** (`fix/ui-context-menu-flyout-flips-right`, OPEN) edits
  `ui/app-window.slint` at old lines **2253-2272** (hunk
  `@@ -2253,20 +2253,34 @@` — the fly-out x clamp). This chunk's hunk
  is line **101**: **2152 lines apart, no overlap, either rebase
  order is clean.** This chunk's edit does not change the line count,
  so #2051's hunk offsets do not even shift.
- Other open PRs (#2067, #2059, #2050, #2048, #2047): none touches
  `ui/app-window.slint` (`gh pr view <n> --json files` filtered on
  `app-window` — empty for all five).
- Lanes M (`fix/ui-focus-overlay-caption-wrap`) and N
  (`fix/ui-recur-pause-disarm-reset-seam`): both branches currently
  hold ONLY their stage-1 plan files (`git diff origin/main... --stat`:
  one `.artifacts/plans/2026-12-20-*.md` each). Their stage 2 may
  later touch `app-window.slint`, but their subjects (focus-overlay
  caption wrap; recur-pause disarm seams) live in
  compositions/views/adapter — far from `:101`. No coordination
  needed; re-checked at stage 3's rebase.

## 8. Explicit non-goals

- No change to `menu-facts.slint` or any other `.slint` file.
- No property, mount, binding, or adapter change — zero behaviour.
- No new exports beyond the one token (the audit's (b) rows stay
  probe-internal by design, §4).
- No migration of the om-probe alias route or its pins.
- No golden re-baselines; no inventory edits; no accept-list edits.
- No new commands, callbacks, ActionIds, or UI copy.

## 9. Risks / traps

- **The RED leg is a compile failure, not an assert failure** — do
  not "fix" it by importing the global into the probe suite or
  weakening the test; the fix is the export token.
- **The oracle's floor is deliberate**: `width > 0 && height > 0`
  asserts the rect landed realized; asserting exact coordinates would
  couple the test to the driver's default window size (AGENTS §5:
  assert structural facts). Do not strengthen to exact pixels.
- **Gate contention**: this lane's target dir is cold; every cargo
  command routes through `scripts/memory-gate.sh`, anything over ~3
  minutes runs in the background, and the workspace suite runs via
  `scripts/run-quality-gates.sh` (flock). If the lock is held and no
  useful work remains: commit landed work, report "gate deferred:
  lock held by <holder>", end the stage — never block silently.
- **Pre-commit hook on the docs commit** (this plan): docs-only
  staged diff ⇒ the clippy step admits via the gate's `--preflight`
  mode, but the clippy run itself is a cold `--workspace` build in a
  fresh branch target dir — background the commit.

## 10. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for #1816 ("app-window re-exports the date-picker facts global"), branch fix/ui-app-window-exports-date-picker-facts, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-app-window-exports-date-picker-facts.

DISCIPLINE (binding): every cargo invocation routes through scripts/memory-gate.sh <command> run from inside the worktree; anything expected over ~3 minutes runs in the background with useful work between polls; never a bare cargo, never a sleep-loop poller. The coverage trio NEVER runs locally (CI's Code Coverage job is the oracle). Never run cargo mutants (operator ruling 2026-12-16). Your gate is the pre-commit hooks (automatic) plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-wrapped, ~4-6 min — background it). Flock deferral: if the gate lock is held and no useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", and end the stage — never block silently. No push, no PR. Shell exit codes: capture `cmd > log 2>&1; echo exit=$?` without a trailing pipe. Out-of-scope findings become backlog: issues (search first, full label set) — "no push" never means "no issues".

1. Read AGENTS.md, the stage-1 plan .artifacts/plans/2026-12-20-app-window-facts-exports-plan.md (normative: §1 the exact hunk, §4 the audit verdicts, §5 the test), and issue #1816.
2. TDD, RED first: add the journey test the_due_edit_click_lands_the_picker_anchor_facts to crates/taskboard-ui-slint/tests/journeys/task_editors_and_today_journeys.rs exactly per plan §5 (arrange walk verbatim from the_due_picker_journeys_reach_the_boundary's opening, :880-886; typed oracle: DatePickerFacts anchor-width > 0.0 and anchor-height > 0.0 on the real AppWindow after click_by_label("Edit due date"); no text assertions, no sleeps, advance_time(0) settle only). Run scripts/memory-gate.sh cargo check -p taskboard-ui-slint --test journey_suites (background, cold dir) and RECORD the unresolved-type failure as the RED evidence.
3. GREEN: apply the one-token change to ui/app-window.slint:101 exactly as spelled in plan §1 (insert "DatePickerFacts, " after "MenuPanelFacts, "; nothing else). Re-run the check command (background); then scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint the_due_edit_click_lands_the_picker_anchor_facts and record green.
4. Commit BOTH changes as ONE standalone commit: fix(ui): re-export the date-picker facts global and pin its journey liveness (#1816) — with a body citing the RED evidence and the audit rider's closure. The pre-commit hook runs clippy through the memory gate (cold workspace build, minutes — background the commit; if the gate lock is contended past ~10 minutes with the tree otherwise done, leave the work in the tree and report "commit deferred: lock held by <holder>").
5. Fast gate: scripts/run-quality-gates.sh cargo nextest run --workspace (background; flock). GREEN or a recorded deferral is required before reporting.
6. STOP RULE: if any file under crates/taskboard-ui-slint/tests/goldens/ is modified by any run, STOP and report — that falsifies plan §6, do not re-baseline.
7. No push, no PR — shipping is stage 3's task. Report: RED output, GREEN output, gate result (or deferral + holder), the exact diff (git show --stat HEAD), and any backlog issues filed.
```

## 11. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for #1816 ("app-window re-exports the date-picker facts global"), branch fix/ui-app-window-exports-date-picker-facts, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-app-window-exports-date-picker-facts.

DISCIPLINE (binding): every cargo invocation routes through scripts/memory-gate.sh <command>; anything over ~3 minutes runs backgrounded; flock deferral per the law (commit landed work, report "gate deferred: lock held by <holder>", end — never block silently). The coverage trio never runs locally (CI's Code Coverage job is the oracle). Never run cargo mutants (operator ruling 2026-12-16). Your scope ends at PR-open: you do NOT watch CI, do NOT tear down the worktree, do NOT close issues — the dispatcher owns the CI watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. No actions on repositories other than D4id4los/taskboard.

1. Read AGENTS.md, the stage-1 plan .artifacts/plans/2026-12-20-app-window-facts-exports-plan.md (§6 goldens STOP rule, §7 sibling overlap apply to you), and the code-quality mandate: (a) code quality — naming, comment discipline (constraints, not narration), no dead code, test quality per AGENTS §5; (b) SRP — the crate-role boundaries of AGENTS §2; (c) one level of abstraction per function body. Findings are fixed on the branch (amend/reword, never duplicate-subject fixups).
2. Begin by rebasing: git fetch origin --prune; rebase the branch onto origin/main (drop already-merged duplicates per AGENTS §8's rebase dance; resolve only real conflicts; push --force-with-lease if history was rewritten). PR #2051's app-window.slint hunk (:2253-2272) is 2152 lines from this chunk's (:101) — plan §7 — so a clean rebase is expected; any conflict at :101 is a finding.
3. Review the full post-rebase branch diff against the plan's acceptance: EXACTLY two files changed — ui/app-window.slint (one within-line token insertion at :101, line count unchanged, no other edit anywhere in the file) and tests/journeys/task_editors_and_today_journeys.rs (the one new test, walk + typed oracle per §5, no text assertions, no sleeps, no weakening of any existing test). The RED evidence (unresolved DatePickerFacts) and GREEN evidence are in the commit body / stage-2 report.
4. STOP RULE: any modified file under tests/goldens/ is a blocker — report STOP, do not re-baseline.
5. Re-run the fast gate yourself: scripts/run-quality-gates.sh cargo nextest run --workspace (background); any failure is a finding. cargo fmt --all -- --check and cargo clippy --workspace --all-targets -- -D warnings (via scripts/memory-gate.sh) must be clean — no result with warnings or drift.
6. Ship: push the branch, open the PR to main with gh (title: fix(ui): re-export the date-picker facts global and pin its journey liveness (#1816); body: closes #1816, the audit-rider closure, RED/GREEN evidence, the golden-invariance note). Report the PR URL. main is branch-protected — never merge; the user merges on GitHub.
7. Backlog issues: open/comment autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers.
```

## 12. Completion bookkeeping

- `#1816` closes at merge (stage 3's PR body carries `closes #1816`;
  the dispatcher confirms at-merge).
- No ADR/doc amendments: `docs/widget_interactions.org` and the
  architecture docs describe behaviour, not the Rust export surface;
  the export list's own comment (`app-window.slint:99-100`) is the
  in-repo statement of purpose and already covers the new token.
- The M3b UX plan §8 erratum stays as-is (its aliases remain valid;
  §5 deliberately does not migrate them).
