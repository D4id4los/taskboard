# Atlas surface completions + widget catalogue — chunk plan (#1411 chunk 3)

- **Date**: 2026-12-13
- **Kind**: stage-1 chunk plan for `test/atlas-surface-completions`
  (dispatch plan `.artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md`
  §2.1 Tier S + widget catalogue — normative — and §6).
- **Origin**: the 2026-12-07 dispatch plan; operator rulings 2026-12-12
  (Q1 no-light, Q2 fix-later, Q3 three-scale catalogue); chunks 1–2
  landed (harness + 34 primary cells; 101 PNGs / 34 sidecars in the
  corpus at plan time).
- **Scope**: the four no-golden Tier S surface cells (status-panel,
  export-dialog, habit-history, stack-view), the widget-catalogue
  probe window + its three-scale cell row {0.5, 1.0, 3.0} (the Q3
  ruling), the breakpoint-variant audit over the seven wave-1
  surfaces. **Non-goals** (unchanged): no light-palette expansion, no
  kiosk additions, no alarm-window placement axes, no Tier P changes,
  no analyzer change, no legacy-golden sidecar attachment (D-8).
- **Split check**: 7 new captures ≪ the ~60 split threshold — one PR,
  branch name stays `test/atlas-surface-completions`.

All `tests/...` paths below are relative to `crates/taskboard-ui-slint/`.

## 0. Lessons from chunks 1–2, carried as binding constraints

1. **The `capture_` prefix belongs to the settle table's subjects**
   (#1874): every new capture *job* fn is named `capture_<thing>` and
   gets a `SETTLE_HOOKS` entry; every helper is named so it never
   starts with `capture_` (the `minted_capture_date` precedent,
   `tests/atlas/primary.rs:425-427`).
2. **The SonarCloud duplication gate fails >3% on new code** (chunk 2
   failed at 14.8%): cell tables are written with a one-row-per-cell
   macro (the `task_view_cells!` precedent, `primary.rs:194-217`);
   helpers shared between atlas members are EXTRACTED once into
   `tests/atlas/common.rs` in this chunk's first commit, not copied
   (D-2 below); any helper that must stay a copy is named with its
   reason (the #1873 settle-loop precedent).
3. **Per-cell sidecar byte-identity and the comparator run on every
   suite run** (`primary.rs:384-397`); the regen path always fails
   after writing (`primary.rs:255-259`); no committed golden is ever
   re-baselined; clock discipline per chunk 2 (`PINNED_NOW` +
   `pin_utc_zone`, capture date minted once per test).

## 1. Decisions (every open question resolved)

### D-1 — The Tier S cell table (7 new PNG+sidecar cells, all reachable)

`reachable` arithmetic per the manifest header law: width/scale ≥ 480
AND height/scale ≥ 400 (design-logical). The reference cell is the
corpus's regular default (scale 1.0, width 1000, height 900 →
design-logical 1000×900; reachable).

| stem | scale | width | height | design-logical | reachable | settle hook | entry action chain (typed, in order) | fixture (manifest string) |
|---|---|---|---|---|---|---|---|---|
| `status-panel-1.0-1000` | 1.0 | 1000 | 900 | 1000×900 | true | Trivial | `[StatusPanelOpen]` | `golden_state_enriched_at(PINNED_NOW)` |
| `export-dialog-1.0-1000` | 1.0 | 1000 | 900 | 1000×900 | true | Trivial | `[ExportDialogOpen]` | `golden_state_enriched_at(PINNED_NOW)` |
| `habit-history-1.0-1000` | 1.0 | 1000 | 900 | 1000×900 | true | Trivial | `[NavLastItem, HabitHistory]` (today view, cursor walked onto the habit row) | `today_overdue_enriched_at(PINNED_NOW) + one habit at quota` |
| `stack-view-1.0-1000` | 1.0 | 1000 | 900 | 1000×900 | true | Trivial | `[NavNextView]` presses until `get_current_view() == View::StackDetail` (see D-3) | `golden_state_enriched_at(PINNED_NOW)` |
| `widget-catalogue-0.5-500` | 0.5 | 500 | 700 | 1000×1400 | true | Trivial | probe window (no AppWindow mount) | `widget_catalogue_probe.slint composition (45 exported widget components)` |
| `widget-catalogue-1.0-1000` | 1.0 | 1000 | 1400 | 1000×1400 | true | Trivial | probe window | same |
| `widget-catalogue-3.0-3000` | 3.0 | 3000 | 4200 | 1000×1400 | true | Trivial | probe window | same |

No new captures for any surface that already has a golden (the audit,
§4, found zero gaps). Total chunk arithmetic: 4 Tier S + 3 catalogue =
**7 new PNGs + 7 new `.geometry.toml` sidecars + 7 manifest rows**,
on top of 101 PNGs / 34 sidecars. Catalogue design size is 1000×1400
logical (the probe layout, §3); window px = design × scale, so stems
carry the REALIZED width per the #1390 law
(`widget-catalogue-<scale>-<realized-width>`) and reachability is
constant-true (design-logical never changes).

### D-2 — Shared cell pipeline extracted to `tests/atlas/common.rs` (anti-duplication)

`surfaces.rs` and `catalogue.rs` need the helpers chunk 2 keeps as
`primary.rs` privates (`Cell`/`cell`, `SurfaceMeta`,
`per_cell_capture`, `run_capture_job`, `scale_settings`, `pin_utc_zone`,
`minted_capture_date`, `goldens_dir`, `sidecar_path`, `axes_of`,
`regen_requested`, `write_cell`, `verify_sidecar_against_capture`,
`dummy_signals`, `dummy_system`, the two mount fns). Commit 1
extracts them into `tests/atlas/common.rs` (`pub(super)`) and
`primary.rs` consumes them — no copy, so the duplication gate sees
one definition. This touches chunk-2 code but weakens no test (the
moved bodies are byte-identical; the suite stays green, which IS the
pin). `catalogue.rs` reuses the regen/date/pin/dir helpers but has its
own job body (probe windows do not ride `taskboard_ui_slint::mount`).

### D-3 — Surface walk-ins open the way a user does (typed actions, no current-view pokes)

All three AppWindow surfaces mount via `taskboard_ui_slint::mount`
with the fixture, then dispatch typed actions — the corpus's
dispatch-action law (`driver.rs:88-93`). Each capture asserts a TYPED
precondition after the walk-in, before the window push (typed model
reads — the journeys' precondition shape; never text):

- **status-panel**: `ActionId::StatusPanelOpen` is the action-menu's
  diagnostics entry (`src/actions.rs:1233`,
  `UiEffect::OpenStatusPanel` — `actions.rs:518-521`); precondition
  `get_current_view() == View::Status`.
- **export-dialog**: `ActionId::ExportDialogOpen`
  (`actions.rs:305-308`); the dialog mounts on the `ModalDialogHost`
  confirm-kind host (the swept-order map,
  `overlay_host_stacking_inventory.rs:108-166`); precondition
  `get_export_dialog_mounted() == true`. Defaults ride
  `UiSettings.export` (`src/lib.rs:179-183` `Default` — no seam push).
- **habit-history**: the corpus-proven route — today view, walk the
  cursor onto the habit row (`NavLastItem`,
  `habit_surface_journeys.rs:244` precedent), then
  `ActionId::HabitHistory` (the chord's subject mint requires the
  habit walk subject, `src/adapter/sync.rs:1282-1295`); precondition
  `get_habit_history_open() == true`. The dialog mounts on the
  confirm-kind `ModalDialogHost` (`app-window.slint:2205-2213`).
  Fixture: the corpus's today fixture plus ONE habit seeded to quota
  — a probe-local `habits_at(PINNED_NOW)` minted from the shared
  `fixture.rs` habit/event helpers (`fixture.rs:475-509`), because
  `wave2_habits_state` is private to the corpus binary and the corpus
  stays untouched (chunk 2's non-goal carries). The copy is named
  with its reason comment (lesson 2).
- **stack-view**: the `NavNextView` cycle lands on stack-detail and
  `ViewId::StackDetail`'s step arm resolves the first stack as
  subject even without focus (`src/view_state.rs:2071-2084`); the
  corpus reaches the surface with a `NavNextView` press
  (`board_basics_and_geometry_journeys.rs:1521`). Stage 2 verifies
  the press count against `step_view`'s order at implementation time
  and pins the precondition `get_current_view() == View::StackDetail`
  — the exact press count is an implementation-verified fact, not an
  open design question.

Host chrome rows (dialog host, scrim, buttons) appear in the export/
habit sidecars — expected, not noise (dispatch plan §6 trap).

### D-4 — The widget catalogue probe

- **File**: `tests/widget_catalogue_probe.slint`, auto-discovered by
  `build.rs` phase 2 (every non-demo `tests/*.slint`; `*_demo_probe`
  skipped) — no build.rs edit. Consumed via the
  `include!(concat!(env!("OUT_DIR"), "/widget_catalogue_probe.rs"))`
  pattern (`small_widget_probe_tests.rs:19`).
- **Inventory**: every `export component` under `ui/widgets/*.slint` —
  45 components at plan time (the grep census; the exact list is the
  census test's input, §5 T-1, so a widget added later fails the
  census until the probe grows). Components needing children/models
  to render visibly get minimal two-row demo content defined IN the
  probe (`ListView`, `MenuShell`/`DropdownFlyout`/`QuickListFlyout`
  row models, `ModalDialogHost` child + button model,
  `AnchoredOverlayHost` anchor+child, `ChildOverlayPanel` child,
  `EmptyState` texts, `TooltipPanel`/`InfoTip` texts, `TaskCard` from
  the probe's demo card model). No hand-tuned showcase geometry —
  default state only, laid out in a three-column `VerticalLayout`
  grid under `Theme` spacing tokens; the root has NO fixed width/
  height so the window resize drives layout.
- **Base-scale staging**: the probe root exposes
  `in-out property <float> catalogue-scale <=> Theme.base-scale;`
  (two-way bound to the global) — the icon probe's `wall-edge`
  staging precedent (`icon_probe_tests.rs:316-320`). The test sets it
  BEFORE `show()`.
- **Scales and window sizes**: design 1000×1400 logical at each
  scale; window logical size set per cell via
  `window.window().set_size(LogicalSize)` to design × scale
  (500×700 / 1000×1400 / 3000×4200; platform scale factor 1, so px
  equal). This keeps the design-logical window constant (reachability
  constant-true, D-1) and matches the atlas cells' semantics where
  the design-logical window is what the scale divides.
- **Capture job** (`capture_catalogue_cells`, one test, three cells):
  zone pin → date mint → `driver::run` → per cell: new probe window →
  stage `catalogue-scale` → `set_size` → show → `advance_probe_clock(0)`
  (trivial settle; the settle-table entry exists even though the job
  cannot call `settle_hooks::settle` — no `UiHandle`; the entry is the
  law's record, the probe settle is its execution) →
  `take_snapshot` (renderer-presence assert on the exact staged size)
  → `atlas_dump::dump_sorted(window)` on the SAME settled frame →
  compare-or-regen exactly like `per_cell_capture` (byte-identity pin
  on the non-regen path).
- **Token lint**: the probe passes `scripts/check_slint_tokens.py` by
  construction — Theme tokens only, no literal colours/fonts/px in
  layout bindings (rule 3; proportional/% or token arithmetic only).
  The pre-commit hook enforces it; the plan adds no waivers.
- **Dump shape**: only visible items appear (the walk's law), so a
  popup defaulting closed contributes no rows — correct. Rows with
  neither id nor label are dropped (the anonymous-drop rule), so the
  catalogue's *geometry* rows come from the widgets' own labels/ids;
  the census that pins completeness is source-level (T-1), not a
  row-count assertion.

### D-5 — Settle-hook table entries (the structural guard's both sides)

Five new entries appended to `SETTLE_HOOKS`
(`tests/atlas/settle_hooks.rs:39-43`), all `Trivial` (no new surface
carries an extent-report pipeline; StatusPanelFacts is pushed data,
dialogs are conditional mounts, the probe has no facts seam):

```
("capture_status_panel_cell", Trivial),
("capture_export_dialog_cell", Trivial),
("capture_habit_history_cell", Trivial),
("capture_stack_view_cell", Trivial),
("capture_catalogue_cells", Trivial),
```

The existing bijection guard (`harness_selftest.rs:434-442`) enforces
both sides automatically — a capture fn without an entry fails the
build, a dangling entry fails the build. The corpus assertion
`every_atlas_primary_cell_commits_a_reachable_sidecar_pair` gains a
sibling loop over the new surface/cell tables (§5 T-3).

### D-6 — Manifest

- 7 `[[golden]]` rows upserted by the regen pass — no new manifest
  fields; the sidecar is stem-discoverable (chunk 2's shape).
- The hand-maintained header's atlas paragraph (added in chunk 2)
  gains one sentence: "Chunk 3 completes the atlas tier: the
  no-golden surfaces land at the regular reference cell; the widget
  catalogue rides the probe-window row {0.5, 1.0, 3.0} (the
  #1411 Q3 ruling) at constant design-logical 1000×1400 — reachable
  at every scale."

### D-7 — Clock discipline (chunk 2's law, verbatim)

Every capture rides `UiSettings::clock = Some(fixture::PINNED_NOW)`
(the `scale_settings` body moved to `common.rs` unchanged) and
`pin_utc_zone`; the capture date is minted once per test by
`minted_capture_date` (never per cell, never inside `atlas_dump`).
The probe cells set the clock through the same `scale_settings`-style
settings only where a mount exists; the probe window has no
`UiSettings` — it rides `Theme.base-scale` staging and carries no
clock-derived content (all demo text is static literals, ASCII-only —
the golden tier's text law), so no clock seam is needed there; the
pin set is still applied by the job for uniformity.

### D-8 — No sidecars attached to legacy goldens (recorded deviation-shape decision)

The seven wave-1 breakpoint surfaces carry committed goldens WITHOUT
sidecars; this chunk's audit verifies their presence and adds no
captures (§4: zero gaps found — all 14 variant stems {600, 1500} exist
in the corpus at plan time, verified against `tests/goldens/manifest.toml`).
Attaching sidecars to legacy goldens would mean re-implementing seven
corpus captures inside the atlas binary — out of scope here; the
chunk-1 tolerance (PNGs without sidecars are logged, never asserted,
`harness_selftest.rs:148-163`) stays. Consequence recorded for chunk
4: `--geometry` silently skips the legacy cells. Backlog issue
records this (see the final report).

## 2. Per-surface capture contracts (mount → settle → snapshot → dump → compare/regen)

For the four AppWindow surfaces (identical pipeline, parameterised by
`SurfaceMeta` + `Cell` in `tests/atlas/surfaces.rs`):

1. `run_capture_job` (moved to `common.rs`): zone pin, regen flag,
   date mint, `driver::run(DriverOptions { headless_renderer: crate::HEADLESS_RENDERER })`.
2. Per cell: `mount()` the fixture state (ArcSwap + FakeEngine channel
   + dummy broadcasts) → `taskboard_ui_slint::mount(..., scale_settings(1.0), ..., None)`
   → typed walk-in dispatches (D-3) → TYPED precondition assert →
   `advance_time(0)` (conditionals instantiate) →
   `set_window_size(1000, 900)` → `settle` (Trivial: one
   `advance_time(0)`) → `snapshot` + renderer-presence assert →
   `atlas_dump::dump_sorted` on the same settled frame →
   compare-or-regen + `verify_sidecar_against_capture` (byte-identity).

For the catalogue (D-4's job): same tail (snapshot → dump →
compare/regen + byte-identity pin), probe-specific head.

Regen protocol identical to the corpus's: `TASKBOARD_REGEN_GOLDENS=1
cargo nextest run -p taskboard-ui-slint --test atlas_suites` — writes
PNGs + sidecars + manifest rows, then FAILS (the regen marker law).
No committed golden is re-recorded by this chunk except its own new
cells.

## 3. Commit sequence (each standalone and GREEN; no red commits)

1. **`refactor(test-ui): extract the shared atlas cell pipeline`** —
   `tests/atlas/common.rs` (Cell/cell, SurfaceMeta, per_cell_capture,
   run_capture_job, helpers) + `primary.rs` consumes it. Green by
   suite (the corpus assertion loops still pass over the moved
   tables; `harness_selftest`'s references go through
   `crate::primary::` re-exports or `crate::common::` — no test text
   changes beyond the path). No goldens touched.
2. **`test(atlas): tier S surface cells with geometry sidecars`** —
   `tests/atlas/surfaces.rs` (four SurfaceMetas, four cell tables,
   `capture_*` fns + tests), the five... (four) `SETTLE_HOOKS` entries
   for these, the harness_selftest sibling loop extension, AND the 4
   PNG + 4 sidecar files + 4 manifest rows RECORDED IN THE SAME
   COMMIT (stage 2 runs the regen pass locally before committing —
   the regen run itself fails, which is the protocol; the commit is
   green because the cells compare clean afterwards).
3. **`test(atlas): widget catalogue probe at the three ruled scales`** —
   `tests/widget_catalogue_probe.slint` + `tests/atlas/catalogue.rs`
   + the `capture_catalogue_cells` settle entry + the census guard
   (T-1) + 3 PNG + 3 sidecars + 3 manifest rows, recorded in the same
   commit.
4. **`test(atlas): breakpoint-variant audit table check`** — the audit
   test (§5 T-4), green immediately (zero gaps).
5. **`docs(plan): ...` is commit 0** (this plan), before all of the above.

Each commit builds, passes the pre-commit hooks (fmt, clippy via the
memory gate, token lint), and leaves `cargo nextest run -p
taskboard-ui-slint --test atlas_suites` green.

## 4. The breakpoint-variant audit (result recorded at plan time)

Seven wave-1 surfaces × {600, 1500} at scale 1.0, checked against the
committed corpus (manifest + file set read at plan time):

| surface | `-1.0-600` | `-1.0-1500` | gap |
|---|---|---|---|
| action-menu | present | present | none |
| search-palette | present | present | none |
| capture-overlay | present | present | none |
| review-walk | present | present | none |
| settings | present | present | none |
| plan-next-day | present | present | none |
| alarm-window | present | present | none |

**Zero gaps → zero new captures from the audit** (the dispatch plan's
"unless a gap is found" arm stays dormant). The audit lands as the
table check (T-4) so the invariant is enforced going forward.

## 5. Tests this chunk adds (named; none weakened)

- **T-1 `every_exported_widget_appears_in_the_catalogue_probe`**
  (`catalogue.rs`): source-level two-sided census in the
  `widget_policy_inventory`/settle-guard shape — extract
  `export component <Name>` names from `ui/widgets/*.slint` on the
  filesystem, assert each appears in `widget_catalogue_probe.slint`'s
  source. Label/substring matching here is source addressing (the
  settle guard's own precedent), not a UI-copy text assertion.
- **T-2 `the_widget_catalogue_cells_hold_across_the_three_scales`**
  (`catalogue.rs`): the capture job (D-4). Non-regen path asserts:
  exact staged snapshot size per cell; comparator match;
  sidecar re-renders byte-identically; every catalogue sidecar row
  carries a finite rect and unit opacity; the dump is non-empty and
  sorted. No ceilings.
- **T-3 `every_atlas_surface_cell_commits_a_reachable_sidecar_pair`**
  (`harness_selftest.rs` sibling of the chunk-2 corpus assertion):
  loops the four Tier S cells + the three catalogue cells — PNG
  present, sidecar parses, `reachable == true`, axes equal the cell
  triple, design-logical window computed in the test (never copied),
  committed bytes re-render byte-identically, and each cell's settle
  agrees with its capture fn's table entry.
- **T-4 `every_wave1_surface_commits_its_breakpoint_variants`**
  (`surfaces.rs`): the §4 table as a `const` array; asserts each of
  the 14 stems exists as a committed PNG (file-existence + stem
  facts; no pixel work — the comparator already governs them).
- The four surface capture tests (§2), one per surface table
  (`the_status_panel_atlas_cell_holds...` etc.).

Existing tests: unchanged in semantics; `primary.rs` imports move in
commit 1 (bodies byte-identical).

## 6. Long-command discipline (restated verbatim for the stage prompts)

A subagent is killed after ~600s without observable activity, so long
silent commands kill working agents. The coverage trio never runs
inside a subagent; the gate is the pre-commit hooks plus
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(flock-safe; background + poll with useful work between polls; commit
all landed work BEFORE any wait; on a contended lock with no useful
work left, commit, report "gate deferred: lock held by <holder>", and
end the stage — the dispatcher runs the gate). Any command expected to
exceed ~5 minutes runs backgrounded with short interleaved polls. The
regen capture run is long and silent: background it, commit all code
first. Stage 3's scope ends at PR-open. Every agent cargo invocation
routes through `scripts/memory-gate.sh` (or the quality-gates
wrapper); in this worktree set
`CARGO_TARGET_DIR=/var/tmp/taskboard-target/test-atlas-surface-completions`
for hook-triggered builds.

## 7. Stage 2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the layout atlas ("surface completions + widget catalogue"). Worktree: ../taskboard-WT-test-atlas-surface-completions (branch test/atlas-surface-completions); recreate it on the branch if missing (git worktree add ../taskboard-WT-test-atlas-surface-completions test/atlas-surface-completions — the branch exists; never branch off local main). Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §2.1/§6, and the stage-1 plan .artifacts/plans/2026-12-13-atlas-surface-completions-plan.md (binding; deviations get recorded reasons in your report).

Implement exactly per the plan's commit sequence (5 commits), TDD, every commit standalone and green:
1. Extract tests/atlas/common.rs from primary.rs (bodies byte-identical; suite stays green).
2. Tier S surfaces: tests/atlas/surfaces.rs + settle entries + harness_selftest sibling loop, then run TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint --test atlas_suites (backgrounded, through scripts/memory-gate.sh with CARGO_TARGET_DIR=/var/tmp/taskboard-target/test-atlas-surface-completions) and commit code + recorded PNGs + sidecars + manifest rows TOGETHER (the regen run itself fails — that is the protocol; the commit is green afterwards).
3. Widget catalogue probe: tests/widget_catalogue_probe.slint (Theme tokens only — the token lint is a pre-commit gate) + tests/atlas/catalogue.rs + census guard + the three recorded scale cells in the same commit.
4. Breakpoint audit test (zero gaps expected; if you find a real gap, STOP that test's surface, capture it per the plan's Tier S contract, and record the deviation).

Hard rules: surfaces open the way a user does (typed action chains, typed precondition asserts — never a current-view poke); every new capture fn named capture_* has its SETTLE_HOOKS entry (the structural guard enforces both sides); probe dumps walk the probe window via atlas_dump::dump_sorted and take_snapshot (no AppWindow mount); clock + zone pins on every capture; no fixed px literals in the probe's layout bindings (token arithmetic only); no test weakened; no committed golden other than your own new cells is rewritten.

Gate: scripts/run-quality-gates.sh cargo nextest run --workspace, backgrounded with short polls and useful work between polls; commit all landed work BEFORE the wait; if the lock is contended with no useful work left, commit, report "gate deferred: lock held by <holder>", end the stage. Bookkeeping: none (the dispatcher owns issue closures; stage 3 posts #1809's closing comment). No push, no PR. Backlog issues autonomously for out-of-scope findings; list numbers.

Report: per-gate results, the cells as landed (name + reachability arithmetic), the census count, PNG sizes, any deviation and why.
```

## 8. Stage 3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk 3 of the layout atlas (branch test/atlas-surface-completions). Read AGENTS.md, the dispatch plan §2.1/§6 (the code-quality mandate in its §3 applies to you), and the stage-1 plan; then rebase onto origin/main (git fetch origin --prune; rebase; --force-with-lease push if history rewrote) and review the full branch diff — including the new probe .slint, every new PNG (view each as the artefact it is) and sidecar.

Functional focus — this chunk's traps: (a) dialog surfaces opened via typed actions with typed precondition asserts (a current-view poke or a text assertion is a finding); (b) the catalogue probe is token-clean (no literal colours/fonts/px in layout bindings; no waiver comments); (c) settle-hook entries exist and name live capture fns (both honesty sides of the bijection guard); (d) probe dumps walk the probe window (dump_sorted over the probe window, take_snapshot — no AppWindow mount, no UiHandle seam abuse); (e) the #1390 law holds on every new stem (realized axes: the catalogue stems carry the staged window px); (f) manifest + sidecar + PNG bijection green over the grown corpus; (g) the breakpoint audit's table matches the corpus exactly (no silent captures beyond the plan's tables); (h) commit 1's extraction moved bodies byte-identically (no test semantics changed); (i) the commit history is green-per-commit (no red commits, no duplicate-subject fixups).

Code-quality mandate (dispatch plan §3, verbatim in effect): (a) code quality — naming, comment discipline (constraints, not narration), idiomatic approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) SRP — the AGENTS §2 crate-role boundaries are the SRP line; (c) one level of abstraction per function body.

Re-run the fast gate yourself (scripts/run-quality-gates.sh cargo nextest run --workspace) per the long-command discipline (background + poll; flock deferral — commit landed work first, never block); any failure is a finding. Fix every finding on the branch (amend/reword).

Ship: push the branch, open the PR to main with gh; put #1809's closing reference (the catalogue cells' stems) in the PR body so the dispatcher can close it at merge; report the PR URL — do NOT watch CI (the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN verification, and teardown from the project root). Backlog issues autonomously; list numbers. Never merge; never touch main.
```

## 9. Evidence the stage-2 report must carry

1. Per-gate results (pre-commit hooks per commit; the flock-wrapped
   nextest suite; fmt/clippy/deny if run).
2. The cell table AS LANDED: each of the 7 stems with its
   scale/width/height, design-logical arithmetic, reachability, and
   the typed precondition that gated the capture.
3. The census count (T-1): exported widget components found vs.
   probe instantiations (expected 45/45 at plan time).
4. PNG size table for the 7 cells (the corpus mean ~48 KB does not
   bound the 3.0 catalogue cell — the PR diff is the budget review).
5. The regen run evidence (the run failed after write — the marker
   law held).
6. Any deviation from this plan with its recorded reason.

## 10. Stage-3 traps (beyond §8's list)

- The 3.0 catalogue cell is a 3000×4200 PNG (~12.6 MP) — CI render
  time and repo mass are the known costs of the Q3 ruling; do not
  "optimize" it by shrinking the design size without a recorded
  ruling (the catalogue's per-widget geometry at the corpus's scale
  edge is the cell's purpose, #1460's measurement floor).
- `catalogue-scale <=> Theme.base-scale` must be staged BEFORE
  `show()` — a staged-after-show cell captures a mixed-scale frame
  the comparator then pins wrongly; the renderer-presence assert on
  the exact staged size is the tripwire.
- The habit-history walk-in is view-dependent (the Today chord flips
  to TaskTrackEntries without a habit walk subject,
  `src/adapter/sync.rs:1282-1295`) — the typed precondition
  `get_habit_history_open()` is what keeps the cell honest; a capture
  that snapshots the wrong overlay would still pixel-compare clean
  after regen.
- StatusPanel renders its facts global's defaults — the cell is the
  documented default state (D-3); a stage-2 "helpful" seam push to
  populate richer facts would be an undeclared fixture (deviation).
- Do not attach sidecars to legacy goldens "while you're there"
  (D-8); do not extend the legacy `task-view-*-500` row (#1837).

## 11. Bookkeeping

- #1809 (ToggleStrip has no golden): closed at this chunk's merge —
  stage 3 posts the closing comment citing
  `widget-catalogue-1.0-1000` (ToggleStrip is instantiated in the
  probe); the dispatcher closes at merge.
- Out-of-scope finding recorded as a backlog issue at plan time: the
  legacy goldens (101-PNG corpus minus the atlas tier) carry no
  sidecars, so chunk 4's `--geometry` mode covers atlas cells only
  (D-8) — issue number in the final report.
- No UX journey plan (test infrastructure, the dispatch plan's
  standing exemption); no mockup sheet (no visual option proposed).
