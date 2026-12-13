# Atlas primary matrix (chunk 2) — Plan

- **Date**: 2026-12-13
- **Kind**: stage-1 implementation plan for chunk 2 of the layout atlas
  dispatch (`.artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md`
  §5 — normative for scope; §2.1 Tier P + Tier H — normative cell list;
  §2.2/§2.4/§2.6/§2.7 — normative format, comparator, settle, clock
  laws). Branch `test/atlas-primary-matrix`, worktree
  `../taskboard-WT-test-atlas-primary-matrix`, base `origin/main`
  b581f33a (chunk 1 landed: `tests/atlas/`, `tests/support/atlas_dump.rs`,
  `tests/atlas_suites.rs`, the chunk-1 plan
  `.artifacts/plans/2026-12-12-atlas-harness-plan.md`).
- **No UX journey plan**: pure test infrastructure (dispatch plan §1.6,
  AGENTS §7 exemption — already ruled in the dispatch round).
- **Deliverable summary**: the 34 Tier P + Tier H cells as comparator
  governed goldens with `.geometry.toml` sidecars, the settle-hook
  table filled, the reachability + bijection corpus assertions, and
  the manifest header's atlas paragraph. **22 PNG files are new**; the
  other 12 cells attach sidecars to already-committed goldens (§3,
  deviation D-1).

All citations below were read on this branch at b581f33a. Paths are
relative to `crates/taskboard-ui-slint/` unless prefixed; `tests/` is
`crates/taskboard-ui-slint/tests/`.

## 1. Current state (recorded, with citations)

- **Atlas binary**: `tests/atlas_suites.rs` declares `mod support`
  once via `#[path = "support/mod.rs"]` (`atlas_suites.rs:21-22`),
  `HEADLESS_RENDERER: true` (`:28`), and the two chunk-1 members
  `atlas/harness_selftest.rs` and `atlas/settle_hooks.rs`
  (`:30-33`). Chunk 2 adds `atlas/primary.rs` as a third member the
  same way.
- **Settle-hook table**: `tests/atlas/settle_hooks.rs` defines
  `SettleHook { TodayFacts, Trivial }` (`:19-29`) and an empty
  `SETTLE_HOOKS` table (`:35-37`, the comment names chunk 2 as the
  filler). The structural bijection guard
  (`harness_selftest::the_settle_hook_table_bijects_with_the_atlas_
  captures`, `harness_selftest.rs:316-324`) scans `fn capture_*`
  definitions under `tests/atlas/*.rs` — every capture fn chunk 2
  defines must have exactly one table entry or the suite fails.
  Chunk 1's comment at `settle_hooks.rs:22-24` pre-commits the move:
  the `TodayFacts` settle loop is implemented here in chunk 2.
- **Sidecar module**: `tests/support/atlas_dump.rs` carries the whole
  row/dump/parse/verify contract — `Axes` (`:29-33`), the 3-place
  float formatter (`:104-109`), `render_sidecar` (`:128-176`),
  `window_of` / `is_reachable` (the #1462 law, `:179-193`),
  `write_sidecar` (`:202-204`), `read_sidecar`/`parse_sidecar`
  (`:212-250`), `dump_sorted` (the only row producer, `:474-482`),
  and `verify_sidecar_corpus` (orphan-sidecar failure, `:444-455`;
  its doc at `:437-439` records that the assertion *tightens in
  chunk 2* — §6 of this plan is that tightening).
- **Corpus tests today** (`harness_selftest.rs`):
  `every_sidecar_bijects_with_the_golden_corpus` (`:155-162`, logs
  the PNG-without-sidecar count instead of asserting — the pre-chunk-2
  tolerance) and `every_committed_sidecar_parses_with_typed_fields`
  (`:170-198`, vacuously green while no sidecars exist).
- **The corpus the chunk grows**: 80 goldens in
  `tests/goldens/manifest.toml` (79 `[[golden]]` entries + the
  `icon-probe` family; 80 PNG stems counted at plan time). The Tier
  P overlaps (existing stems that ARE Tier P cells):
  `board-0.5-{600,1000,1500}`, `board-1.5-1000`, `board-2.0-1000`;
  `today-0.5-{600,1000,1500}`, `today-1.5-1000`, `today-2.0-1000`;
  `task-view-0.5-900`, `task-view-1.5-900` (the legacy task-view stem
  is `task-view-<scale>-<height>` at the implicit width 1000 —
  `golden_visuals.rs:951-957`).
- **The capture shape to mirror**: `capture_golden`
  (`golden_visuals.rs:180-240`) — mount under
  `UiSettings { scale, clock: Some(fixture::PINNED_NOW) }`
  (`:126-137`), bind, frame, `advance_time(0)` to instantiate
  conditionals, `set_window_size(width, HEIGHT)`, settle
  (`settle_today_facts`, `:160-178` — four unchanged
  `TodayClipFacts` reads, 32-pass deadline), snapshot with the
  renderer-presence assert, then regen (write PNG + manifest upsert)
  or compare. The regen marker law: the run *fails after write*
  (`assert_regen_marker`, `:86-97`). The zone pin `pin_utc_zone`
  (`:69-77`) rides every capture.
- **Fixtures (verbatim, no new text)**: board/task-view ride
  `fixture::golden_state_enriched_at(fixture::PINNED_NOW)`
  (`golden_visuals.rs:398-401`, `:1007-1009`); today rides
  `fixture::today_overdue_enriched_at(fixture::PINNED_NOW)`
  (`:344-348`; `fixture.rs:948`). `PINNED_NOW` is the const
  2026-11-06T12:00Z (`fixture.rs:543-551`). View escapes: board =
  `ActionId::NavFocusBoard` (`:403-407`); task-view = the three
  dispatches `NavFocusBoard`, `NavFirstItem`, `TaskEdit`
  (`golden_visuals.rs:1013-1016`); today = the desktop default view,
  no dispatch.
- **Manifest upsert**: `support::golden_manifest::record` under the
  `manifest.toml.lock` spin lock — the only shared-file writer; the
  sidecar writer needs no lock (per-cell files, `atlas_dump.rs:196-198`).

## 2. Decisions (recorded, each with its reason)

- **D-1 (deviation): 22 new PNGs, not 34.** The dispatch plan §5
  deliverable says "34 new PNG + 34 new `.geometry.toml`" and its
  acceptance repeats "exactly 34 new PNGs". Reality: 12 of the 34
  Tier P cells ALREADY exist as committed goldens (board 0.5 row +
  1.5/2.0 at width 1000; today same; task-view 0.5-900/1.5-900) —
  `manifest.toml` names enumerated at plan time (§1). Re-capturing
  them under a second stem would duplicate pixels and double-count
  the corpus; skipping them would leave Tier P holes in the sidecar
  family. **Decision**: the atlas suite captures all 34 cells
  uniformly; for an already-committed stem the compare path verifies
  the existing PNG through the comparator (bit-identical pixels —
  same fixture, same pins, same encoder) and the regen path rewrites
  the same bytes (the encoder is deterministic,
  `golden_compare.rs:232-249`'s drift law), while the sidecar is
  written on both paths. Net new files: **22 PNG + 34 sidecars**;
  12 existing goldens gain a sidecar sibling. This is a file-count
  correction, not a scope change — the dispatch plan's cell list and
  every other acceptance criterion stand.
- **D-2: task-view stem convention.** The legacy task-view stem
  carries `(scale, height)` with width implicit 1000
  (`golden_visuals.rs:951-957`), which cannot address the atlas's
  width variants without colliding. **Decision**: atlas task-view
  cells reuse the legacy form `task-view-<scale>-<height>` when
  width = 1000 (keeping `task-view-0.5-900`/`task-view-1.5-900`
  exactly as committed, and naming the new width-1000 cells
  `task-view-1.0-900`, `task-view-2.0-900`, `task-view-0.5-700`,
  `task-view-1.0-700` consistently), and use the width-carrying form
  `task-view-<scale>-<width>-<height>` otherwise. Board/today use
  the corpus's `board-<scale>-<width>` form throughout (height is
  fixed per tier and recorded in the manifest row + sidecar `axes`).
  The #1390 law (the stem carries the realized axes) holds: every
  stem's axes are unambiguous given the convention, and the corpus
  assertion (§6) pins stem ↔ axes bijection so no silent collision
  can land.
- **D-3: Tier H widths.** The dispatch plan §2.1 fixes Tier H at
  height 700, scales {0.5, 1.0}, 4 cells — i.e. two widths, unnamed.
  **Decision**: widths {600, 1000} (compact + regular). Reason: the
  regular band is the legacy height-matrix width (the short variant
  is directly comparable to `task-view-<scale>-900` at the same
  width), and compact is the band where vertical space pressure
  differs most; expansive would duplicate the tall row's
  ample-space case. Reachability: 700/0.5 = 1400 ≥ 400;
  700/1.0 = 700 ≥ 400; widths 600/0.5 = 1200, 1000/1.0 = 1000 —
  all ≥ 480.
- **D-4: sidecar re-render pin on the compare path.** For every
  atlas cell, the compare path additionally re-renders the sidecar
  from the freshly dumped rows — substituting the *committed*
  sidecar's `capture` date, the one clock-derived byte — and asserts
  byte-identity with the committed file. This is the atlas's own
  per-cell determinism pin (the dispatch plan §2.2 determinism
  contract), live on every suite run instead of only at regen.
- **D-5: settle loop lives in `settle_hooks.rs`, duplicated across
  binaries.** `settle_today_facts` + `today_clip_facts` move into
  `tests/atlas/settle_hooks.rs` (as chunk 1's comment pre-commits,
  `settle_hooks.rs:22-24`). `golden_visuals.rs` keeps its own copy:
  the `#[path = "support/mod.rs"]` pattern means the two test
  binaries share `support/`, not member modules, and touching the
  corpus binary is out of this chunk's scope (dispatch plan §5
  non-goals). The duplication is the existing per-binary pattern's
  known cost, recorded here rather than silently grown.
- **D-6: capture date minting.** The regen call site mints
  `chrono::Utc::now().date_naive().to_string()` once per test and
  passes it down — never inside `atlas_dump` (its doc law,
  `atlas_dump.rs:124-126`), never per cell recomputed.
- **D-7: the reachability grid is data, not control flow.** The cell
  list is a `const`-shaped slice of `Cell { name, scale, width,
  height, hook }` structs — the explicit reachable list — iterated
  by the per-surface capture fn. No nested `for scale in SCALES for
  width in BREAKPOINTS` over the cartesian product anywhere (the
  (600, 1.5) and (600, 2.0) pairs are absent from the data, which is
  the #1462 lesson enforced structurally; the reachability corpus
  test in §6 additionally proves every landed cell's arithmetic).

## 3. The 34-cell table

All cells height 900 (Tier P) or 700 (Tier H). "Logical window" =
width/scale × height/scale; reachable iff ≥ 480 × ≥ 400
(`app-window.slint` min-width/min-height law, `atlas_dump.rs:19-23`).
"Disposition": **new** = new PNG + sidecar; **attach** = existing
golden gains a sidecar (D-1).

### Tier P — board (`golden_state_enriched_at(PINNED_NOW)`, dispatch `NavFocusBoard`, settle Trivial)

| # | stem | scale | width | logical window | reachable arithmetic | disposition |
|---|------|-------|-------|----------------|----------------------|-------------|
| 1 | board-0.5-600 | 0.5 | 600 | 1200×1800 | 1200≥480, 1800≥400 | attach |
| 2 | board-0.5-1000 | 0.5 | 1000 | 2000×1800 | 2000≥480, 1800≥400 | attach |
| 3 | board-0.5-1500 | 0.5 | 1500 | 3000×1800 | 3000≥480, 1800≥400 | attach |
| 4 | board-1.0-600 | 1.0 | 600 | 600×900 | 600≥480, 900≥400 | new |
| 5 | board-1.0-1000 | 1.0 | 1000 | 1000×900 | 1000≥480, 900≥400 | new |
| 6 | board-1.0-1500 | 1.0 | 1500 | 1500×900 | 1500≥480, 900≥400 | new |
| 7 | board-1.5-1000 | 1.5 | 1000 | 667×600 | 667≥480, 600≥400 | attach |
| 8 | board-1.5-1500 | 1.5 | 1500 | 1000×600 | 1000≥480, 600≥400 | new |
| 9 | board-2.0-1000 | 2.0 | 1000 | 500×450 | 500≥480, 450≥400 | attach |
| 10 | board-2.0-1500 | 2.0 | 1500 | 750×450 | 750≥480, 450≥400 | new |

### Tier P — today (`today_overdue_enriched_at(PINNED_NOW)`, default view, settle TodayFacts)

| # | stem | scale | width | logical window | reachable arithmetic | disposition |
|---|------|-------|-------|----------------|----------------------|-------------|
| 11 | today-0.5-600 | 0.5 | 600 | 1200×1800 | 1200≥480, 1800≥400 | attach |
| 12 | today-0.5-1000 | 0.5 | 1000 | 2000×1800 | 2000≥480, 1800≥400 | attach |
| 13 | today-0.5-1500 | 0.5 | 1500 | 3000×1800 | 3000≥480, 1800≥400 | attach |
| 14 | today-1.0-600 | 1.0 | 600 | 600×900 | 600≥480, 900≥400 | new |
| 15 | today-1.0-1000 | 1.0 | 1000 | 1000×900 | 1000≥480, 900≥400 | new |
| 16 | today-1.0-1500 | 1.0 | 1500 | 1500×900 | 1500≥480, 900≥400 | new |
| 17 | today-1.5-1000 | 1.5 | 1000 | 667×600 | 667≥480, 600≥400 | attach |
| 18 | today-1.5-1500 | 1.5 | 1500 | 1000×600 | 1000≥480, 600≥400 | new |
| 19 | today-2.0-1000 | 2.0 | 1000 | 500×450 | 500≥480, 450≥400 | attach |
| 20 | today-2.0-1500 | 2.0 | 1500 | 750×450 | 750≥480, 450≥400 | new |

### Tier P — task-view (`golden_state_enriched_at(PINNED_NOW)`, walk `NavFocusBoard`→`NavFirstItem`→`TaskEdit`, settle Trivial)

| # | stem | scale | width | height | logical window | reachable arithmetic | disposition |
|---|------|-------|-------|--------|----------------|----------------------|-------------|
| 21 | task-view-0.5-900 | 0.5 | 1000 | 900 | 2000×1800 | 2000≥480, 1800≥400 | attach |
| 22 | task-view-1.0-900 | 1.0 | 1000 | 900 | 1000×900 | 1000≥480, 900≥400 | new |
| 23 | task-view-1.5-900 | 1.5 | 1000 | 900 | 667×600 | 667≥480, 600≥400 | attach |
| 24 | task-view-2.0-900 | 2.0 | 1000 | 900 | 500×450 | 500≥480, 450≥400 | new |
| 25 | task-view-0.5-600-900 | 0.5 | 600 | 900 | 1200×1800 | 1200≥480, 1800≥400 | new |
| 26 | task-view-0.5-1500-900 | 0.5 | 1500 | 900 | 3000×1800 | 3000≥480, 1800≥400 | new |
| 27 | task-view-1.0-600-900 | 1.0 | 600 | 900 | 600×900 | 600≥480, 900≥400 | new |
| 28 | task-view-1.0-1500-900 | 1.0 | 1500 | 900 | 1500×900 | 1500≥480, 900≥400 | new |
| 29 | task-view-1.5-1500-900 | 1.5 | 1500 | 900 | 1000×600 | 1000≥480, 600≥400 | new |
| 30 | task-view-2.0-1500-900 | 2.0 | 1500 | 900 | 750×450 | 750≥480, 450≥400 | new |

### Tier H — task-view short (same fixture + walk; settle Trivial)

| # | stem | scale | width | height | logical window | reachable arithmetic | disposition |
|---|------|-------|-------|--------|----------------|----------------------|-------------|
| 31 | task-view-0.5-700 | 0.5 | 1000 | 700 | 2000×1400 | 2000≥480, 1400≥400 | new |
| 32 | task-view-0.5-600-700 | 0.5 | 600 | 700 | 1200×1400 | 1200≥480, 1400≥400 | new |
| 33 | task-view-1.0-700 | 1.0 | 1000 | 700 | 1000×700 | 1000≥480, 700≥400 | new |
| 34 | task-view-1.0-600-700 | 1.0 | 600 | 700 | 600×700 | 600≥480, 700≥400 | new |

**Totals**: 34 cells; 22 new PNGs; 34 sidecars (12 attached to
existing goldens). The (600, 1.5) and (600, 2.0) pairs appear
nowhere — the absent pairs ARE the reachable-sub-grid enforcement
(D-7).

## 4. The settle-hook table (chunk 2's fill)

```rust
pub const SETTLE_HOOKS: &[(&str, SettleHook)] = &[
    ("capture_board_cells", SettleHook::Trivial),
    ("capture_today_cells", SettleHook::TodayFacts),
    ("capture_task_view_cells", SettleHook::Trivial),
];
```

Exactly three capture fns, one per surface (each iterates its cells
from the shared cell table — the per-cell work is a private helper
the capture fn calls, NOT a `capture_*` fn, so the guard's bijection
stays 1:1). `TodayFacts`'s implementation moves here per D-5:

- `pub(super) fn today_clip_facts(handle) -> [f32; 8]` — the tuple
  read, verbatim from `golden_visuals.rs:147-158`.
- `pub(super) fn settle_today_facts(driver, handle)` — the four-
  unchanged-passes / 32-pass-deadline loop, verbatim from
  `golden_visuals.rs:160-178`.
- `pub(super) fn settle(driver, handle, hook)` — the dispatcher:
  `TodayFacts` → the loop; `Trivial` → `driver.advance_time(0)` +
  one facts-free pass (the "no populated sections trivially settles"
  argument, `golden_visuals.rs:220-223`).

## 5. Capture function contracts (`tests/atlas/primary.rs`)

One file, three public capture fns, one shared private pipeline. Every
capture runs the same ordered job; the order is load-bearing
(a dump taken mid-settle poisons the sidecar with mid-layout rects
while the PNG taken after looks fine — undetectable by the
comparator):

```
mount → (view escape) → advance_time(0) → set_window_size(width, height)
      → settle(hook) → snapshot (+ renderer-presence assert)
      → dump_sorted(window) → [compare | regen]
```

Contract per step, pinned to existing code:

1. **Mount**: `taskboard_ui_slint::mount` with the surface's
   `AppState` fixture (verbatim, §1) under
   `UiSettings { scale: UiScale::new(scale), clock: Some(fixture::PINNED_NOW), ..default }`
   (the `scale_settings` shape, `golden_visuals.rs:126-137`),
   `detached_health()` / `detached_audio()`, `None` overlay host —
   the `capture_golden` mount, `golden_visuals.rs:188-206`.
2. **View escape**: board → `dispatch_action(NavFocusBoard)`;
   task-view → the three walk dispatches; today → none. Typed
   actions only; never a `current-view` poke.
3. **Window push**: `driver.set_window_size(width, height)` — the
   breakpoint/height axes ride here (`driver.rs:333-340` shape).
4. **Settle**: `settle_hooks::settle(driver, &handle, hook)` —
   before BOTH the snapshot and the dump (§4).
5. **Snapshot**: `driver.snapshot()`; assert
   `(snapshot.width, snapshot.height) == (width, height)` (the
   renderer-presence contract, `golden_visuals.rs:226-235`).
6. **Dump**: `support::atlas_dump::dump_sorted(handle.window())` on
   the SAME settled frame.
7. **Compare path** (`TASKBOARD_REGEN_GOLDENS` unset): read the
   committed PNG, decode, `golden_compare::matches` (the atlas cells
   are ordinary goldens — dispatch plan §2.4); then re-render the
   sidecar from the fresh rows with the committed `capture` date and
   assert byte-identity with the committed sidecar file (D-4).
8. **Regen path**: encode + write the PNG (identical bytes for an
   unchanged frame — D-1's safety), `golden_manifest::record` the
   row (`fixture`/`state` strings fixed per surface, matching the
   corpus's existing entries verbatim where a stem already has one),
   render + write the sidecar at `<goldens>/<stem>.geometry.toml`
   with the minted capture date (D-6). The test then ends with the
   regen marker `assert!(!regen_requested(), ...)` — a regen run can
   never pass (`golden_visuals.rs:86-97`'s law, re-implemented
   locally in `primary.rs` with the atlas's own env check so the
   corpus binary stays untouched).

Public API of the member (the only items the suite surfaces):
`the_board_atlas_cells_hold_across_the_primary_matrix`,
`the_today_atlas_cells_hold_across_the_primary_matrix`,
`the_task_view_atlas_cells_hold_across_the_scale_width_height_matrix`
(one `#[test]` per surface — the corpus's own matrix-test shape,
`golden_visuals.rs:388-403`; the task-view test iterates Tier P +
Tier H cells), plus `pub(super) const BOARD_CELLS`, `TODAY_CELLS`,
`TASK_VIEW_CELLS` (the §3 table as data — consumed by the corpus
test in §6). `pin_utc_zone` is re-declared in `primary.rs` (the
per-binary pattern again, D-5's reason).

## 6. New tests (named) — TDD order

1. **First (failing before captures exist)** — in
   `harness_selftest.rs`, extend the corpus tier; in `primary.rs`,
   land the cell-table data + settle entries in the same commit so
   the structural guard sees live fns:
   - `every_atlas_primary_cell_commits_a_reachable_sidecar_pair`:
     for each of the 34 `Cell`s: the PNG and the `.geometry.toml`
     both exist; the sidecar parses; `sidecar.reachable == true`;
     `sidecar.axes` equals the cell's `(scale, width, height)`;
     `sidecar.window` equals the expected logical window (computed,
     not copied); the stem matches the cell's `name`; and the
     re-render-with-committed-date byte-identity of D-4 holds.
     This is the reachability corpus assertion AND the tightened
     bijection (`verify_sidecar_corpus`'s chunk-2 tightening is this
     test enumerating the explicit list; the orphan-sidecar failure
     stays the typed backstop).
   - The existing `every_sidecar_bijects_with_the_golden_corpus`
     keeps its log-not-assert shape for NON-atlas goldens (chunk 3's
     Tier S cells will land the same way); it is not weakened.
2. **Then** the three surface matrix tests (§5) — failing on first
   run against an un-regenerated tree is the TDD red; the regen run
   (backgrounded, per the long-command discipline, all code
   committed first) produces the 22 PNGs + 34 sidecars + manifest
   upserts and the designed post-write failure is the red→green
   boundary. The committed corpus then makes every test green.
3. **Manifest header paragraph** — appended verbatim to the
   hand-maintained header of `tests/goldens/manifest.toml`:

   ```
   # Atlas cells (#1411 chunk 2): the Tier P/H primary-matrix cells
   # are reachable-only by construction — width/scale >= 480 AND
   # height/scale >= 400 (the (600, 1.5) and (600, 2.0) pairs are
   # deliberately absent from the atlas grid). Every atlas cell also
   # carries a sibling `<stem>.geometry.toml` sidecar (the element
   # geometry dump); `reachable` is recorded per sidecar, not per
   # manifest row, and sidecars biject with their PNGs by
   # every_atlas_primary_cell_commits_a_reachable_sidecar_pair.
   ```

## 7. Risks

- **Comparator drift on the 12 attached cells**: they already pass
  as committed goldens; the atlas capture is the same
  fixture/pins/encoder, so the compare is expected bit-stable. If a
  CI-vs-host luma delta appears on a newly attached cell it is the
  comparator's known recalibration domain (`golden_compare.rs:31-47`),
  not this chunk's regression — diagnose, never weaken the budget.
- **Sidecar size on the today cells**: the today view's virtualized
  sections + badges yield the largest row counts; the committed
  sidecars are the review artefact, budgeted at PR time like the
  PNGs (dispatch plan §5 trap).
- **`task-view-<scale>-<width>-<height>` stems are a new naming
  family**: the corpus test pins stem↔axes so a mistyped stem fails
  loudly; the manifest rows record the full axes regardless of stem
  shape.
- **Cold-build cost**: the atlas binary is a new test target already
  compiled by chunk 1; chunk 2 adds one member file — no new binary.
  The regen run is the long step (34 captures, one process per test
  under nextest).
- **Pre-commit hook clippy is cold** on this worktree (~10 min per
  commit) — commits are backgrounded with bounded polls per the
  long-command discipline; all code lands before any wait.

## 8. Out of scope (non-goals, restated)

No Tier S surfaces, no widget catalogue, no light-palette expansion
(Q1 ruled no), no legacy `task-view-*-500` re-grading (#1837), no
analyzer change, no product source under `src/` or `ui/`.

## 9. Estimated diff

- `tests/atlas/primary.rs` — new, ~420 lines (cell data, three
  capture fns, shared pipeline, three tests, regen marker).
- `tests/atlas/settle_hooks.rs` — +~70 lines (table entries, the
  moved settle loop, the `settle` dispatcher).
- `tests/atlas/harness_selftest.rs` — +~90 lines (the corpus
  assertion).
- `tests/goldens/manifest.toml` — header paragraph + upserts for 34
  rows (12 updated, 22 new).
- `tests/goldens/` — 22 new PNGs (~1 MB) + 34 sidecars (tens of KB
  each at the largest).
- Total code: ~600 lines + artefacts.
