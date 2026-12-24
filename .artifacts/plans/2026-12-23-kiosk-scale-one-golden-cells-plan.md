# [Plan] #2307 — the three kiosk views gain their scale-1.0 golden cells

- **Date**: 2026-12-23
- **Kind**: chunk plan — three-stage agent execution (planning →
  implementation → review) for ONE chunk: the journeys golden corpus
  gains a scale-1.0 cell for each of `kiosk-board`, `kiosk-today`,
  `today-habits-kiosk`, plus the corpus census that floors them. No
  code in this commit (docs only).
- **Origin**: D4id4los/taskboard#2307 (labels `p3` `testing` `backlog`
  `effort:low` `scope:existing`; no comments as of 2026-12-23 08:11
  CET), motivated by the #2288 ruling recorded on that issue
  (2026-12-23, dispatcher, under the operator's standing
  authorisation): below manifest scale 1.0 the layout analyzer's Q1
  ink check records an honest skip note instead of judging, with the
  boundary pinned to manifest scale (R2). Premises measured on this
  lane's base `origin/main` @ `761d4dfce` (verified current at plan
  time — `git rev-parse origin/main` returned
  `761d4dfceae06957fcd808f0539c6a348f79cc5d`).
- **Status**: READY — dispatchable now. Independent of #2288/#2289,
  #2209, #2265, #2281 (§8: disjoint file sets; this chunk touches no
  `scripts/` file and no `ui/` file). Nothing to pre-apply.

## 1. Measured premises (origin/main @ 761d4dfce, all read or run this session)

1. **The issue's count premise holds exactly.** The corpus
   (`crates/taskboard-ui-slint/tests/goldens/`) holds 117 PNGs, of
   which 19 carry the `-0.5-` scale axis (`ls … | grep -- '-0\.5-'`):
   board ×3, board-light, icon-probe, kiosk-board, kiosk-today,
   settings, task-view ×6, today ×3, today-habits-kiosk,
   widget-catalogue. Exactly three stems have **no** scale-1.0 cell:
   `kiosk-board-0.5-1000`, `kiosk-today-0.5-1000`,
   `today-habits-kiosk-0.5-1000` (per-stem `ls <stem>-1.0-*.png`
   count = 0; every other 0.5 stem counts ≥ 1). 19 − 3 = 16, as the
   issue says. The issue re-verified the same set at `534ef4988`;
   it still holds at this lane's newer base `761d4dfce`.
2. **These are journeys-tier cells, not atlas cells.** The three
   kiosk PNGs have no `.geometry.toml` sidecar: 117 PNGs vs 68
   sidecars corpus-wide; the atlas sidecar pair-checks are
   table-driven over explicit `(capture fn, CELLS table)` pairs
   (`tests/atlas/harness_selftest.rs:275-314`), so non-atlas families
   are never scanned for sidecars. The kiosk cells live in the
   journeys golden tier: `tests/journeys/golden_visuals.rs`, captured
   through `capture_golden`
   (`golden_visuals.rs:155-218`), indexed in
   `tests/goldens/manifest.toml`. The "atlas reference cell shape"
   the issue names is the **axes shape** scale 1.0 / width 1000 /
   height 900 (manifest header, `manifest.toml:34-38`: "the regular
   reference cell (scale 1.0, width 1000, height 900)") — not the
   atlas harness tier.
3. **The capture sites and their seams** (all in
   `crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs`):
   - `KIOSK_SCALE: f64 = 0.5` and `KIOSK_WIDTH: u32 = 1000` consts
     (`:730-731`); `HEIGHT` is fixed at 900 (`:79`, used by
     `capture_golden`).
   - `kiosk_golden_path(mode, scale, width)` (`:733-738`) formats
     `kiosk-{mode}-{scale:.1}-{width}.png`; `wave2_golden_path`
     (`:2861`) formats `{surface}-{scale:.1}-{width}.png` — both
     already take scale/width as parameters.
   - `kiosk_rotation_settings()` (`:639-656`) layers `kiosk: true` +
     the `KioskRotation` hand-over (Board→Today, 1 s dwell) on
     `scale_settings(KIOSK_SCALE)` (`:138-148`: the frozen render
     clock at `fixture::PINNED_NOW`, the §6.2 discipline).
   - `capture_kiosk(driver, mode, regen)` (`:740-784`) picks the
     fixture per mode ("today" → `today_overdue_enriched_at`; board →
     `golden_state_enriched_at`), forces one dwell step for the
     today flip (`driver.advance_time(1_000)`), and captures at
     `KIOSK_WIDTH` × `HEIGHT` — scale comes from the consts.
   - `the_kiosk_board_golden_holds` (`:788-804`) and
     `the_kiosk_today_golden_holds` (`:808-824`) are the two K13
     capture tests; `the_today_habits_kiosk_golden_holds`
     (`:3163-3211`) captures the habits cell through
     `kiosk_rotation_settings()` + its own `capture_golden` call
     with typed preconditions (rotation landed on Today
     `:3182-3186`, habit rows mounted `:3187-3190`, kiosk disables
     the habit affordances `:3191-3194`) and
     `wave2_habits_state()` (`:3064`) as the fixture.
   - The #1392 fidelity pin
     `the_kiosk_capture_settings_carry_the_kiosk_scale_cell`
     (`:661-673`) asserts the kiosk capture settings carry the
     `KIOSK_SCALE` cell.
4. **Scale 1.0 at width 1000 is capturable today.** The #1462
   reachability arithmetic (manifest header `manifest.toml:14-27`;
   `scripts/layout_review.py:1667`): design-logical window =
   width/scale = 1000/1.0 = 1000 ≥ 480, height 900 ≥ 400 —
   reachable. The kiosk posture renders the SAME board/today views
   with the rotation chrome (fewer elements than the desktop mount);
   the desktop twins `board-1.0-1000`, `today-1.0-1000`,
   `today-habits-1.0-1000` all exist and hold at exactly these axes.
   The typed preconditions are scale-independent (rotation flip,
   model row counts, the `habits_editing_enabled` bit). The PNG
   dimensions are the window size — the 0.5 kiosk PNGs are already
   1000×900 (`PIL` size check this session), so the 1.0 cells land at
   the same dimensions with the tokens at full size.
5. **The manifest law.** `tests/goldens/manifest.toml` is
   harness-generated: the regen path upserts each golden's entry at
   capture time (`support/golden_manifest.rs:205-229`, serialized on
   a `manifest.toml.lock` sidecar — a run that dies mid-write leaves
   the lock behind; delete it and rerun, module docs `:14-16`).
   `the_manifest_bijects_with_the_golden_corpus`
   (`golden_visuals.rs:259-281`) verifies bijection + width/height
   against the PNGs; **the `scale` axis is not PNG-verifiable**
   (`golden_manifest.rs:23-27` — "capture metadata … not
   PNG-derivable"), which is why the #1392 drift was possible and
   why the census in §3 matters. No test pins the corpus count
   (grep this session: no `== 117`, the bijection derives both
   lengths). The kiosk rows sit at `manifest.toml:67-72`
   (kiosk-board), `:97-102` (kiosk-today), `:325-329`
   (today-habits-kiosk), each `axes = { scale = 0.5, width = 1000,
   height = 900 }`.
6. **Why only 0.5 today — the history.**
   - `30bee60a4` (2026-10-26, "test(ui-slint): the kiosk board and
     today mode goldens"): "One matrix cell each (scale 0.5, the
     1000 px mid breakpoint)". The originating plan
     `.artifacts/plans/2026-10-26-kiosk-ambient-view-plan.md` M5
     (`:468-478`): "one matrix cell each — the mid cell, scale from
     the existing matrix". A minimal-first-record choice of ONE cell
     per scene; no recorded reason to forbid other scales.
   - `a099b1ca1` (2026-11-25, the G2 R1-R6 goldens): the habits cell
     follows the same one-cell pattern — its desktop twin
     `today-habits-1.0-1000` AND its kiosk twin
     `today-habits-kiosk-0.5-1000` in one commit; the kiosk twin got
     0.5 by the same convention.
   - `da967e0e5` (2026-11-25, #1392) fixed the capture to render at
     the claimed 0.5 and records the phrase **"0.5 is the corpus's
     kiosk scale of record"** in its commit body, plus the typed pin
     (premise 3). This is the only recorded phrase that reads as a
     0.5 preference — it is a fix rationale for THAT bug (claim vs
     pixels), not a coverage law; §15 Q2 names it as the
     recorded-decision question this chunk extends past.
   - The both-scales precedent exists: `the_settings_golden_holds_at_half_scale`
     (`golden_visuals.rs:2529-2536`): "the operator's render review
     needs 1.0 AND 0.5, and no 0.5 settings cell existed" (#701
     D-c11). The settings family carries both cells today
     (premise 1).
   - **No decision is reversed by keeping the 0.5 cells**: every
     recorded artifact stays; the chunk ADDS a second cell per
     kiosk scene.
7. **The motive — #2288's recorded ruling.** From the #2288 issue
   comments (2026-12-23): **R1** — below manifest scale 1.0, Q1
   records an honest per-golden skip note instead of judging (the
   measured basis: the 19 scale-0.5 goldens hold 631 grouped lines;
   39 clear Q1's gates today, three carrying AA-blend artifacts);
   **R2** — the boundary is the manifest scale, gates unchanged at
   scale ≥ 1.0. Post-#2288, these three views' text token pairs have
   no analyzer-judged pixels at all; `token_tests.rs` still enforces
   every declared pair abstractly — the gap is layout-specific
   regressions (text landing on an unexpected surface). A scale-1.0
   cell per view restores the judged pixel witness. The #2285
   re-measurement (3.91:1 settings readout = a 0.5-scale blend
   artifact) is the recorded failure-mode precedent.
8. **Corpus oracle baseline, measured THIS session** (the binding
   spelling, AGENT-RULES: `python3 -B scripts/layout_review.py
   crates/taskboard-ui-slint/tests/goldens --geometry`, exit 0, run
   at `761d4dfce`): **117 goldens, 3188 findings** — A1 1207, A2 708,
   T1 596, M1 17, C1 22, **Q1 4**, I1 59, G1 24, G2 549, G3 2.
   Zero findings name any kiosk cell today (grep over the output:
   no `kiosk` rows). This matches the #2209 plan's P3 baseline
   (same corpus bytes).
9. **The regen law for this tier.** `scripts/regen-atlas-goldens.sh`
   is ATLAS-ONLY by design (its header: "the journeys tier's
   protocol is whole-corpus PNG-only re-recording (#2182)"). The
   normative journeys-tier protocol is
   `docs/testing_strategy.org` §7 Tier 3, "Journey golden
   regeneration (#2182)": a single surface re-records through the
   **targeted per-test spelling** — `TASKBOARD_REGEN_GOLDENS=1` with
   the capture test's name as the filter on
   `cargo nextest run -p taskboard-ui-slint --test journey_suites
   <capture-test>`, through the memory gate — any regen expected to
   reach more than one capture test carries `--no-fail-fast`; every
   regen run FAILS at its marker by design ("a regen run can never
   pass", `assert_regen_marker` `golden_visuals.rs:104-109`); the
   PNG diff is the review artefact; an unfiltered compare-only run
   verifies the corpus green afterwards. The module doc
   (`golden_visuals.rs:36-47`) carries the same law. This plan cites
   that documented spelling per #2271's citation law; the atlas
   wrapper does NOT apply.
10. **CI wiring**: the analyzer's corpus run is NOT CI — CI runs only
    `python3 -B scripts/layout_review.py --self-test`
    (`.github/workflows/ci.yml:127`, the constructed-case pins).
    New goldens therefore move no analyzer CI minutes; the nextest
    minutes move by exactly the three new capture tests inside the
    existing journey binary run.
11. **Cost, structural** (exact seconds are stage-2 measurements;
    this stage runs no cargo): +3 capture tests in the merged
    `journey_suites` binary, each one mount + settle + one
    software-rendered 1000×900 frame + decode/compare — the same
    class as their existing 0.5 twins. +3 PNGs at 1000×900; the
    size analogs measured this session: the 0.5 kiosk cells are
    12.6 KB / 23.3 KB / 21.7 KB, the 1.0 desktop twins 23.1 KB
    (board) / 54.3 KB (today) / 42.7 KB (today-habits) — budget
    ≈ 40–160 KB total. +3 manifest rows. One new census test
    (corpus-read only: no renderer, no clock, deterministic).
12. **Flaky precedent**: #846 (CLOSED, `flaky-test` +
    `watchlist` + `testing`) recorded a single 2026-11-15 observation
    of `the_kiosk_board_golden_holds` passing in full-suite runs and
    failing alone (renderer-state dependence). The new capture tests
    are the same class of renderer test; if one flakes, the law
    applies unchanged — one issue per distinct test, never an
    opportunistic fix inside this chunk.

## 2. Verdict

The issue is **not** already resolved on `origin/main` @ `761d4dfce`
(premise 1: zero scale-1.0 cells for the three stems), is **not** a
duplicate (searched `kiosk golden scale` and `scale-1.0 golden`,
`--state all`: #2307 is the only issue about this gap; the
neighbours are different deliverables — #2288 analyzer posture,
#1894 atlas-cell text-size audit, #2008 geometry sidecars for legacy
families), and its labels are honest: `scope:existing` (test coverage
of screens that already run), `effort:low` (one test file + three
harness-written PNGs + three harness-upserted manifest rows), `p3`,
`testing`. The proposed direction (scale-1.0 cells, the reference
axes shape, 0.5 cells kept) is confirmed; the tier it lands in is
settled at §3/§15 Q1.

## 3. The change (the whole allowed diff)

Exactly five files. Nothing else — no `ui/` file, no sidecar, no
script, no docs, no analyzer change, no `.slint` file (so no
named-element drift: every existing sidecar and census is untouched).
*(Corrected 2026-12-24 by the pass-2 reconciliation — §18: the file
set widened to seven; `tests/support/legacy_walks.rs` and
`tests/atlas/legacy_tail.rs` joined under shape (a) after #2008
moved the kiosk staging into the shared module.)*

**File 1 — `crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs`**
(test code only):

- **Hunk A — parametrize the settings helper**: `kiosk_rotation_settings()`
  → `kiosk_rotation_settings(scale: f64)`; the body's
  `..scale_settings(KIOSK_SCALE)` becomes `..scale_settings(scale)`
  (`:654`). Callers at the two K13 tests and the habits test pass
  `KIOSK_SCALE` (their cells' claims unchanged).
- **Hunk B — parametrize the capture helper**:
  `capture_kiosk(driver, mode, regen)` →
  `capture_kiosk(driver, mode, scale, regen)`; the `meta.scale`
  field and the `kiosk_golden_path(mode, scale, KIOSK_WIDTH)` call
  take the parameter (`:758`, `:764`, `:781`). Width stays
  `KIOSK_WIDTH` (the reference width; the issue's target axes are
  1.0/1000/900).
- **Hunk C — extend the fidelity pin to both cells**:
  `the_kiosk_capture_settings_carry_the_kiosk_scale_cell`
  (`:661-673`) loops over `[KIOSK_SCALE, 1.0]` asserting the minted
  settings carry the passed scale + the kiosk bit. This is the
  #1392 law generalized to the new cells — without it, a future
  hard-coded `KIOSK_SCALE` inside the helper would silently render
  the 1.0 cells at 0.5 while claiming 1.0 (the exact recorded bug
  shape; Bite C in §4 proves the pin bites).
- **Hunk D — extract the habits capture**: the body of
  `the_today_habits_kiosk_golden_holds` (`:3163-3211`) moves into
  `fn capture_today_habits_kiosk(driver: &mut SlintDriver, scale:
  f64, regen: bool)` (fixture `wave2_habits_state()`, the dwell
  step, the three typed preconditions, the `GoldenMeta` with the
  parent row's fixture/state strings — the settings-family
  precedent `golden_visuals.rs:2544-2546` — and `scale` in
  `meta.scale`/`wave2_golden_path("today-habits-kiosk", scale,
  1000)`). Both the existing test (0.5) and the new test (1.0) become
  thin wrappers calling it. **Extraction, not copy**: an inlined
  second body would share a 12+ line run with the unchanged
  preconditions closure (the SonarCloud trap, §10's prescription).
- **Hunk E — the census test** (new), placed next to the manifest
  bijection test (`:259-281`), named
  **`every_kiosk_golden_family_carries_a_scale_one_or_above_cell`**:
  reads `support::golden_manifest::read_entries()` (typed; no
  renderer, no clock — the same layer as
  `the_committed_corpus_reencodes_byte_identical` `:234-255`);
  groups every entry whose `name` contains `kiosk` by its family
  stem (strip the typed suffix
  `-{scale:.1}-{width}` via `entry.scale`/`entry.width`; an entry
  that does not strip cleanly is its own stem — fail-closed); then
  asserts (i) the census SAW at least one kiosk family (guards a
  vacuous pass if the derivation ever breaks — a floor on the
  census's own witness, not a ceiling) and (ii) **every kiosk family
  has at least one entry with `entry.scale >= 1.0`**. Why `>= 1.0`
  is the law and why it is a floor: #2288 R2 pins Q1's judgment
  boundary AT manifest scale 1.0, so `>= 1.0` is exactly "this
  family's text pairs have analyzer-judged pixels"; a cell at 1.5 or
  2.0 satisfies it (more witness = still true — the AGENTS §5
  litmus: if the corpus got strictly better, the test still passes),
  and nothing forbids additional cells. The census reads no UI text
  and asserts no message text — typed manifest fields and a float
  comparison only. It closes the one axis the bijection cannot
  verify (premise 5: `scale` is not PNG-derivable).
- **Hunk F — the three new capture tests** (thin wrappers, each
  ending `assert_regen_marker()` — the shared helper `:104-109`,
  matching the settings family's spelling):
  `the_kiosk_board_golden_holds_at_scale_one`,
  `the_kiosk_today_golden_holds_at_scale_one` (both delegating to
  `capture_kiosk(driver, <mode>, 1.0, regen)`), and
  `the_today_habits_kiosk_golden_holds_at_scale_one` (delegating to
  `capture_today_habits_kiosk(driver, 1.0, regen)`), placed next to
  their 0.5 twins.

**File 2 — `crates/taskboard-ui-slint/tests/goldens/manifest.toml`**:
three rows APPENDED by the regen path's upsert (never hand-edited;
row order is non-semantic, the bijection ignores it):
`kiosk-board-1.0-1000`, `kiosk-today-1.0-1000`,
`today-habits-kiosk-1.0-1000`, each
`axes = { scale = 1.0, width = 1000, height = 900 }`, the parent
row's `fixture`/`state` strings (harness-copied through `GoldenMeta`).

**Files 3-5 — the three new PNGs** (harness-written by the regen):
`crates/taskboard-ui-slint/tests/goldens/kiosk-board-1.0-1000.png`,
`…/kiosk-today-1.0-1000.png`, `…/today-habits-kiosk-1.0-1000.png`.

Decisions, with reasons:

- **Journeys tier, not atlas tier**: the 0.5 twins and the three new
  cells stay one family per tier (an atlas move would split the
  family or force migrating the 0.5 cells — churn on a held corpus
  for sidecars the pixel witness does not need; Q1 reads raw PNGs +
  manifest axes). §15 Q1 carries this as the ruling question since
  the issue's "atlas reference cell shape" wording is ambiguous.
- **No new harness plumbing**: both path helpers and `capture_golden`
  already take every axis as a parameter (premise 3); the chunk adds
  zero new machinery beyond the census.
- **The pin extension rides this chunk** (Hunk C): landing 1.0 cells
  whose settings fidelity is unpinned would re-open #1392's bug
  class for the new cells.
- **One commit**: the cells and the tests that witness them land
  together (rebase-merge hygiene; the dispatch-plan template's
  golden law — the corpus change rides the same commit as the
  behaviour it witnesses).

Estimated diff size: **S** — one `.rs` file (~+110/−45: census,
parametrizations, extraction, three wrappers), three PNGs, three
manifest rows.

## 4. Proof protocol (TDD)

The RED test is the census. Every cargo call goes through
`scripts/memory-gate.sh`; the full suite through
`scripts/run-quality-gates.sh`; `git status --short` verified clean
of `tests/goldens/` entries after every throwaway restore; never
`--no-verify`; no `TASKBOARD_REGEN_GOLDENS=1` outside §1.9's
documented spelling.

- **RED (the gap, pre-change tree)**: apply Hunk E ONLY (the census
  test), then run the filtered compare-only run:
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test journey_suites every_kiosk_golden_family_carries_a_scale_one_or_above_cell`.
  Expected: **FAIL** naming the three families
  (`kiosk-board`, `kiosk-today`, `today-habits-kiosk`) with their
  scale lists `"[0.5]"`. Quote in the commit body.
- **GREEN-1 (the cells)**: apply Hunks A-D and F; then regenerate
  exactly the three new cells with the documented targeted per-test
  spelling (§1.9, `docs/testing_strategy.org` §7 Tier 3 #2182;
  through the memory gate), one run per capture test —
  `the_kiosk_board_golden_holds_at_scale_one`,
  `the_kiosk_today_golden_holds_at_scale_one`,
  `the_today_habits_kiosk_golden_holds_at_scale_one`. Each run is
  expected to FAIL at its marker (a regen run can never pass); the
  working-tree diff afterwards is exactly three new PNGs + three
  appended manifest rows — any other `tests/goldens/` entry is a
  finding (unchanged cells re-encode byte-identically; neighbours
  are never re-recorded by a targeted run). If a run dies mid-write
  and leaves `manifest.toml.lock` behind, delete the lock and rerun
  (`golden_manifest.rs:14-16`).
- **GREEN-2 (compare-only verify)**: unfiltered-compare runs — the
  three new capture tests filtered, then the census. Expected: all
  **PASS**. Quote.
- **Bite A (the census bites on the scale axis)**: hand-flip the
  committed `kiosk-board-1.0-1000` manifest row's `scale` to `0.5`
  (throwaway — the bijection cannot see it, premise 5), run the
  census filtered. Expected: **FAIL** at that family. Restore
  byte-exact; verify `git status --short`.
- **Bite B (the capture tests bite on the corpus)**: move
  `kiosk-today-1.0-1000.png` out of the corpus (throwaway), run
  `the_kiosk_today_golden_holds_at_scale_one` filtered. Expected:
  **FAIL** ("golden … readable" panic) — and the manifest bijection
  test fails the same way corpus-wide. Restore byte-exact; verify.
- **Bite C (the fidelity pin bites — the #1392 regression class)**:
  throwaway-edit `kiosk_rotation_settings` to ignore its `scale`
  parameter (hard-code `scale_settings(KIOSK_SCALE)`), run the
  extended pin + `the_kiosk_board_golden_holds_at_scale_one`
  filtered. Expected: **BOTH FAIL** (the pin's loop arm at 1.0; the
  capture drifts — the #1392 pre-fix evidence measured luma-cell
  deltas of 61 > 8). Restore byte-exact; verify.
  *(Corrected 2026-12-24 — §18: the bite's target is now the SHARED
  module's `tests/support/legacy_walks.rs::kiosk_rotation_settings`
  (hard-code `pinned_clock_settings(KIOSK_SCALE)` there); the
  journeys-file helper this section originally named no longer
  exists. The bite must redden through the path the 1.0 cells
  actually use.)*
- **Suite gate**: §5's whole-UI-crate run. Quote.

Bite-proofs (which single revert re-reddens which test):

- Removing the chunk's cells (PNGs + manifest rows) re-reddens the
  census (RED is that proof) and the three capture tests.
- A family losing its ≥ 1.0 manifest scale re-reddens only the
  census (Bite A — the axis no other test can see).
- A corrupted/deleted new PNG re-reddens its capture test and the
  bijection (Bite B).
- A settings-fidelity regression re-reddens the extended pin and the
  1.0 capture tests (Bite C).

## 5. Gates

- **Stage-2 handoff gate (the whole UI-crate suite — goldens
  change)**: `scripts/run-quality-gates.sh cargo nextest run -p
  taskboard-ui-slint --no-fail-fast` (background + poll per the
  long-command discipline; commit landed work BEFORE the wait; flock
  deferral with the holder named if contended). The AGENT-RULES
  UI-crate law exists for golden-ledger changes — this chunk is one.
  The pre-commit hooks run automatically on the commit (fmt + clippy
  through the memory gate); never `--no-verify`.
- **Corpus oracle** (no build; runs any time):
  `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
  --geometry` — before AND after, totals quoted with the commit they
  were measured at (§7).
- **Duplication stand-in** (binding, quote the exact lines):
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
  — pass iff exit 0 AND no `counted:` line reports more than 0 new
  lines. The prescribed shape (§10) is expected to pass; if a
  `counted` line fires, reshape per §10's fallback before reporting.
- The coverage trio is never run locally (CI's Code Coverage job is
  the oracle). `cargo mutants` is never run in stage 2/3 (§14).
- No `scripts/ux-coverage.sh` run: no UX journey plan exists for this
  chunk (§9 states why none is required).

## 6. Golden ledger

**Expected golden delta: exactly three NEW PNGs + three appended
manifest rows; zero existing-golden drift.** *(Corrected 2026-12-24
— §18: expectation unchanged on the rebased tree; the three 0.5 PNGs
additionally verified byte-identical to `origin/main` by blob diff at
the reconciliation commit.)* Cause per golden
(the plan's golden-naming law):

- `kiosk-board-1.0-1000.png` — NEW: the kiosk rotation's modes[0]
  board witness at the analyzer-judged scale (the chunk's purpose;
  #2307).
- `kiosk-today-1.0-1000.png` — NEW: the rotation's today mode after
  one dwell step, same purpose.
- `today-habits-kiosk-1.0-1000.png` — NEW: the gated-habit-affordances
  kiosk posture, same purpose.

The 0.5 cells are NOT re-recorded (targeted regens reach only the
three new tests; a touched neighbour is a finding). No sidecar is
added (journeys tier is PNG-only, premise 2). Proof shapes stage 3
re-verifies: `git diff origin/main...HEAD --name-only` lists exactly
the five files of §3, and `git diff origin/main...HEAD --stat --
crates/taskboard-ui-slint/tests/goldens` shows exactly the three PNG
additions + the manifest row additions. **The PR is HELD for the
operator's render review** (AGENT-RULES golden-ledger law; the PNG
diff IS the review artefact — GitHub renders the images).

## 7. Corpus oracle protocol and expectations

Baseline (§1.8, measured at `761d4dfce`): 117 goldens, 3188 findings
(A1 1207, A2 708, T1 596, M1 17, C1 22, Q1 4, I1 59, G1 24, G2 549,
G3 2); zero findings name a kiosk cell.

Stage 2 re-runs the oracle after the cells land and quotes the
after-totals **with the commit they were measured at**, plus the
before/after delta. Structural expectation: 120 goldens; findings
≥ 3188 by exactly the new cells' rows — plausibly zero-to-few (the
desktop twins of the same views hold inside today's totals, and the
kiosk chrome renders fewer elements), but NOT a promise: **Q1 now
JUDGES these three views for the first time** (scale ≥ 1.0 clears
the #2288 R2 boundary), and a first judgment may expose a real row
(a token pair on an unexpected surface). The protocol for every new
finding: name it (golden, region, rule, ratio, grade) in the commit
body and explain it. A real text-token finding is **REPORTED, not
fixed** — fixing UI pixels is out of this chunk's scope; it is filed
as its own `backlog:` issue (search first) with the finding's
coordinates. The oracle is advisory (exit 0 regardless of findings).

## 8. Independence

- **vs #2288 / PR #2289** (the analyzer posture; #2289's head is the
  docs/settings-sync-switch-contrast-remeasure branch): disjoint
  file sets — they touch `scripts/layout_review.py` / report docs,
  this chunk touches `tests/journeys/golden_visuals.rs` +
  `tests/goldens/`. Either landing order leaves the other green;
  neither is pre-applied. If #2288 lands first, this chunk's motive
  is realized on main; if not, the cells are still the pixel witness
  the moment both land.
- **vs the sibling analyzer lanes** (#2209 swatch-guard, #2265
  estimator, #2281 chip-as-line): all touch
  `scripts/layout_review.py`; this chunk does not (§3).
- **vs #2008** (sidecars for legacy families): this chunk adds three
  sidecar-less PNGs inside families #2008 already lists
  ("kiosk-board/today", "today-habits(-kiosk)") — the tail grows by
  three; commented on #2008 (backlog duty), not merged into this
  chunk's scope.

## 9. UX journey law applicability

**None — nothing a user sees.** Test coverage of existing screens
changes no verb, badge, view, or setting a human can perceive or act
on (AGENTS §7's scope rule; the new PNGs are test artefacts and the
`.rs` changes are test code). So no UX journey plan is required,
none is cited, and stage 2's `scripts/ux-coverage.sh <plan> --gate`
question has its answer: the gate has no plan to check for this
chunk — the chunk is exempt as internal test tooling with no surface
delta. (The app's shipped bytes change zero: the diff's runtime
surface is empty.)

## 10. The duplication-gate prescription

The SonarCloud gate counts a new `.rs` block when a 12+ line run
twins UNCHANGED code (identifiers not normalized, literals
normalized). This file is 3700+ lines of capture tests shaped alike —
the classic trap. The prescribed shape keeps every new run either
under 12 lines or twinned only with OTHER NEW lines of the same file:

1. **No copied bodies**: the habits capture is EXTRACTED (Hunk D) and
   `capture_kiosk` is parametrized in place (Hunk B) — the old
   bodies cease to exist, so their former twins are gone.
2. **Thin wrappers** (Hunk F): each new test body is
   `pin_utc_zone(); let regen = regen_requested();
   support::driver::run(DriverOptions { headless_renderer: true },
   move |driver| { <one call with distinct arguments>; });
   assert_regen_marker();` — the maximal run shared with any
   UNCHANGED test breaks at the fn-signature identifier and again at
   the distinct inner call (~8-10 shared lines, under the minimum);
   the `assert_regen_marker()` spelling (not the inline
   `assert!(!regen, "goldens regenerated…")` string) removes the
   string-literal twin the K13 tests carry.
3. **The census test** (Hunk E) is a unique grouping loop — no
   sibling shares it.
4. **Fallback if dupscan flags a `counted` line**: fold the two K13
   wrappers into ONE loop test over a `[(mode, path-stem)]` cell
   table (the `the_base_scale_goldens_hold_across_the_primary_surfaces`
   shape, `golden_visuals.rs:299-315`) — never by weakening or
   touching the unchanged sibling rows (AGENT-RULES: never "fix" a
   count by touching old rows of a held PR).
5. The implementer AND stage 3 run the stand-in and quote it:
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`.

## 11. Acceptance checklist (stage 3 reviews against)

- [ ] `git diff origin/main...HEAD --name-only` = exactly the five
      §3 files (one `.rs`, `manifest.toml`, three PNGs).
      *(Corrected 2026-12-24 — §18: reads "exactly the seven §3
      files": the shared legacy-staging module
      `tests/support/legacy_walks.rs` and the atlas tail's
      `tests/atlas/legacy_tail.rs` joined under shape (a); the
      journeys `.rs`, `manifest.toml` and the three PNGs as before.)*
- [ ] The census test
      `every_kiosk_golden_family_carries_a_scale_one_or_above_cell`
      exists, is the ONLY new coverage law, and its floor is
      `entry.scale >= 1.0` with the non-empty-census guard.
- [ ] The three new capture tests exist with the §3 names; the three
      0.5 tests and every other existing test unchanged in behaviour
      (Hunks A/B touch signatures + call sites only); no test
      weakened, renamed away, or deleted; no text assertions added.
- [ ] The fidelity pin loops `[KIOSK_SCALE, 1.0]` (Hunk C).
- [ ] §4's quoted runs are in the commit body: RED (census failing on
      the three families), the three regen marker failures, GREEN-2,
      Bites A-C, the suite gate.
- [ ] Golden delta exactly §6's three PNGs + three manifest rows;
      neighbours byte-identical; no sidecar; manifest rows
      harness-spelled (never hand-edited prose).
- [ ] Corpus oracle before/after totals quoted with commits; every
      new finding explained; any real token-pair finding filed as its
      own `backlog:` issue (number in the report).
- [ ] Gates: the whole UI-crate suite green (or flock-deferred with
      the holder named); pre-commit hooks green.
- [ ] Duplication stand-in run and quoted (exit 0, no `counted` line
      over 0 new lines).
- [ ] The stage-2 report names every backlog issue filed or
      commented.

## 12. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the #2307
dispatch ("the three kiosk views gain their scale-1.0 golden cells",
branch test/kiosk-scale-one-golden-cells-2026-12-23).

BINDING RULES (restated verbatim — they bind before anything else):
- THE CWD TRAP: your shell resets cwd on EVERY command; every command
  starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-kiosk-scale-one-golden-cells-2026-12-23 && `.
  Check `git rev-parse --abbrev-ref HEAD` and `git status --short`
  before you touch anything. Never read or measure code in
  /home/viktoria/src/taskboard (the main checkout — stale main).
- EVERY cargo invocation goes through `scripts/memory-gate.sh <cmd>`;
  the whole UI-crate suite ONLY as
  `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`.
  NEVER the coverage trio locally. NEVER `cargo mutants`.
- Golden regen: ONLY the documented targeted per-test spelling of
  docs/testing_strategy.org §7 Tier 3 (Journey golden regeneration,
  #2182) — TASKBOARD_REGEN_GOLDENS=1 with the capture test's name as
  the filter on `cargo nextest run -p taskboard-ui-slint --test
  journey_suites <capture-test>`, through the memory gate, one run
  per cell (three runs; each expected to FAIL at its marker). Never
  the flagless whole-binary spelling, never an invented spelling.
- Long-command discipline: a subagent is killed after ~600s without
  observable activity. Any command expected over ~5 minutes runs
  backgrounded with short interleaved polls and useful work between
  polls; commit all landed work BEFORE any wait. If the gate lock is
  contended and no useful work remains: commit, report "gate
  deferred: lock held by <holder>", end the stage — never block.
- Background hygiene: stop ONLY background commands YOU started, by
  the task id or PID your own tool call returned; never kill by
  command pattern (the dispatcher's tbdisp-* chains run here).
- Three-dot diffs only (`git diff origin/main...HEAD`). Read before
  Write; a throwaway edit is restored byte-exact; `git status
  --short` must show only your stage's deliverables. Never
  --no-verify.
- TDD law (AGENTS §5): a failing new test may be a production bug —
  evaluate both sides; never weaken a test; no text assertions; one
  behaviour, lowest layer; no quality ceilings (the census is a
  floor); deterministic by construction.
- No push, no PR. Backlog duty: out-of-scope findings become
  `backlog:` issues (search first with `gh issue list --search`)
  without asking; report numbers.

WORK PLAN (the approved plan is
.artifacts/plans/2026-12-23-kiosk-scale-one-golden-cells-plan.md in
the worktree — read it first, plus AGENTS.md and the issue #2307;
its §3, §4, §5, §6, §7, §10 are normative for you):

1. RED: apply ONLY Hunk E (the census test
   every_kiosk_golden_family_carries_a_scale_one_or_above_cell), run
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites every_kiosk_golden_family_carries_a_scale_one_or_above_cell`,
   QUOTE the failure naming the three families.
2. Apply Hunks A-D and F (parametrized helpers, extended pin,
   extraction, three thin wrappers) — exactly the plan §3 shapes;
   no other file.
3. Regenerate the three cells per the documented targeted spelling
   (one run per new capture test; each FAILS at its marker by
   design — quote the three marker failures). Verify the working-tree
   diff afterwards is EXACTLY three new PNGs + three appended
   manifest rows; any other tests/goldens/ entry is a finding (a
   leftover manifest.toml.lock is deleted and the run repeated).
4. GREEN-2: run the three new capture tests filtered (compare-only),
   then the census — QUOTE all passing.
5. Bites A-C exactly per plan §4, each with the QUOTED failure and
   byte-exact restore (`git status --short` verified between steps).
6. Full gate: `scripts/run-quality-gates.sh cargo nextest run -p
   taskboard-ui-slint --no-fail-fast` (background + poll; commit
   landed work first). If deferred, name the holder and end the
   stage.
7. Corpus oracle before/after: run
   `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry`
   on the finished tree; QUOTE the totals with the commit hash;
   explain every finding delta vs the baseline in the plan §7's
   protocol (baseline recorded there: 117 goldens, 3188 findings @
   761d4dfce). A real text-token finding is REPORTED and filed as
   its own backlog issue, never fixed here.
8. Duplication stand-in (binding, quote the exact lines):
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
   Pass iff exit 0 AND no `counted:` line reports more than 0 new
   lines; if one fires, apply plan §10's fallback shape and rerun.
9. Commit EVERYTHING as ONE standalone commit (rebase-merge hygiene;
   the cells and their tests ride together):
   `test(ui): the kiosk views gain their scale-1.0 golden cells (#2307)`
   with a body carrying the quoted runs (RED, three regen markers,
   GREEN-2, Bites A-C, the suite gate), the corpus oracle
   before/after with commits, and the golden-ledger statement
   (three new PNGs + three manifest rows, neighbours untouched).
   Amend/reword rather than adding fixup commits.
10. `git status --short` clean; report per-gate results, the quoted
    evidence, any deviation from the plan and why, and any issue
    numbers filed or commented.
```

## 13. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk 1 of the #2307 dispatch
(branch test/kiosk-scale-one-golden-cells-2026-12-23).

BINDING RULES (restated verbatim):
- THE CWD TRAP: every command starts with
  `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-kiosk-scale-one-golden-cells-2026-12-23 && `.
  Never read or measure code in /home/viktoria/src/taskboard.
- EVERY cargo invocation goes through `scripts/memory-gate.sh`; the
  whole UI-crate suite ONLY as
  `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`.
  NEVER the coverage trio locally. NEVER `cargo mutants`. Never a
  regen env-var spelling outside docs/testing_strategy.org §7's
  documented journeys-tier protocol (and you should not need one:
  the corpus is already landed).
- Long-command discipline: ~600s inactivity cutoff; background long
  commands with interleaved polls; commit landed work before any
  wait; flock deferral over blocking.
- Background hygiene: stop ONLY background commands YOU started, by
  task id or PID from your own tool call; never by pattern.
- Your scope ENDS AT PR-OPEN: rebase, review, fix, push, open the
  PR, report. The dispatcher owns `gh pr checks --watch`, the
  mergeStateStatus CLEAN verification, teardown, and at-merge issue
  closures. Never merge; never touch main.
- Three-dot diffs only. Never --no-verify. Fixes land as amend/reword
  on the chunk's commit — no duplicate-subject fixups. A plan
  correction is its own `docs(plan): ...` commit.
- Backlog duty without asking (AGENTS §7); report numbers.

REVIEW PROTOCOL:
1. Read AGENTS.md, the approved plan
   (.artifacts/plans/2026-12-23-kiosk-scale-one-golden-cells-plan.md
   — §11 is your acceptance checklist), the issue #2307, and stage
   2's evidence block from the dispatcher. Begin by rebasing onto
   main: `git fetch origin --prune`, rebase the branch onto
   origin/main (drop already-merged duplicates; resolve only real
   conflicts); push `--force-with-lease` ONLY if the rebase rewrote
   history.
2. Review the full post-rebase branch diff against §11. This chunk's
   specific traps: (a) the diff is exactly five files — any sixth
   file, any sidecar, any ui/ or scripts/ or docs/ path is a
   finding; (b) the golden delta is exactly three NEW PNGs + three
   appended manifest rows — a touched neighbour PNG or a re-recorded
   0.5 cell is a finding; (c) the census floor is `>= 1.0` with the
   non-empty guard — a `== 1.0` tightening or a removed guard is a
   scope change; (d) no test weakened; the three 0.5 capture tests
   still capture their own cells; (e) the manifest rows are
   harness-spelled (fixture/state copied from the parent rows,
   axes 1.0/1000/900) — hand-edited prose is a finding; (f) the
   quoted RED/regen/GREEN/Bite runs are in the commit body; (g) the
   PR body carries `Closes #2307` and NOTHING else in closing
   syntax (#2288, #1894, #2008 are related, untouched by this PR).
3. Code-quality mandate: naming and comment discipline (comments
   state constraints, not narration), no dead code or speculative
   generality, test quality per AGENTS §5, single level of
   abstraction per function body. Findings are fixed on the branch.
4. Re-run the gates yourself: the whole UI-crate suite (background +
   poll; commit landed work first; defer with the holder named if
   the lock is contended). Any failure is a finding.
5. Re-run the corpus oracle and compare against stage 2's quoted
   after-totals (same commit) — a delta you cannot explain from the
   rebase is a finding. Re-run the duplication stand-in and quote
   it: `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
   — pass iff exit 0 AND no `counted:` line reports more than 0 new
   lines. Re-run before the PR opens.
6. Ship: push the branch, open the PR to main with `gh`, title
   `test(ui): the kiosk views gain their scale-1.0 golden cells
   (#2307)`, body outline: the chunk summary (three scale-1.0 cells;
   why — #2288 R2's manifest-scale judgment boundary; the 0.5 cells
   kept for the kiosk posture witness), the RED/GREEN + bite
   evidence summary, the corpus oracle before/after totals with the
   commits and the new-findings explanations, the golden-ledger
   statement (§6), the gates, `Closes #2307` ONLY, and the note that
   the PR is HELD for the operator's render review (the PNG diff is
   the review artefact). Then REPORT and STOP — the dispatcher
   watches CI.
7. Backlog issues: file/comment autonomously for out-of-scope
   findings; report numbers.

Report: verdict, findings (functional + mandate), what you fixed,
PR URL, the quoted dupscan lines, worktree state. Never merge;
never touch main.
```

## 14. Mutation hand-off note (a note only — no stage runs it)

Per the operator ruling 2026-12-16, stages 2 and 3 never run
`cargo mutants`; this section is a hand-off note for a dedicated
mutation chunk, not a deliverable. The chunk's new logic is the
census: its kill-power sits in the floor comparison (`scale >= 1.0`)
and the non-empty guard — a mutant flipping the comparison to `> 1.0`
is killed by the new 1.0 cells themselves (they satisfy `>=` but not
`>`); a mutant deleting the guard is killed only if the stem
derivation breaks, which no mutation operator models. The capture
tests and the pin loop are data-driven calls into machinery already
under mutation surface. `cargo mutants --list` (a listing, not a
run) may enumerate `golden_visuals.rs` coordinates for a dedicated
chunk; no mutation work is scheduled by this plan.

## 15. Needs a ruling

**Does a user see anything? No — this chunk changes no app byte: it
adds test goldens (PNG artefacts) and test code; the PR is HELD only
for the operator's render review of those PNGs, not for any UI
change.** The chunk is internal-only (tests), so under the
operator's standing authorisation of 2026-12-23 the dispatcher may
take the recommended options and record them on the issue.

- **Q1 — which tier hosts the new cells?** The issue says "the atlas
  reference cell shape (scale 1.0, width 1000)", which names the
  axes shape but is ambiguous about the harness tier.
  - Option (a) — **journeys golden tier** (RECOMMENDED): three
    PNG-only cells beside their 0.5 twins, captured by the existing
    `capture_kiosk`/`capture_golden` machinery, indexed in
    `manifest.toml`. Reasoning: keeps each kiosk view's family in ONE
    tier (an atlas move splits `kiosk-board` across tiers or forces
    migrating the 0.5 cells — churn on a held corpus); the pixel
    witness Q1 needs is raw PNG + manifest axes (premise 2: the
    analyzer never reads a sidecar for this); zero new harness
    plumbing (premise 3); the atlas harness's sidecar/reachability
    machinery buys nothing here (no element-geometry review is
    requested by #2307).
  - Option (b) — atlas tier: three cells with `.geometry.toml`
    sidecars under the atlas harness's cell tables + reachability
    law. Cost: new capture jobs in the atlas binary, the remount
    harness learning the kiosk rotation, sidecar maintenance — a
    different, larger chunk; the 0.5 twins stay sidecar-less, so the
    family splits anyway unless they migrate too.
- **Q2 — does adding scale-1.0 kiosk cells reverse a recorded
  decision? (named as such)** Commit `da967e0e5` (#1392, 2026-11-25)
  records the phrase "0.5 is the corpus's kiosk scale of record".
  - Option (a) — **add the 1.0 cells, keep the phrase's substance**
    (RECOMMENDED): the phrase was the fix's rationale for THAT bug
    (pixels must match the claimed scale), not a coverage law; the 0.5
    cells REMAIN the kiosk posture's sub-scale record (#1392's fix and
    pin untouched), and #2288's recorded R2 ruling (manifest scale 1.0
    is Q1's judgment boundary) plus the #701 D-c11 precedent ("the
    operator's render review needs 1.0 AND 0.5" — the settings family
    carries both since 2026-11-25) make two recorded scales the
    coherent reading. If the operator reads the phrase as a law
    (kiosk witnesses live at 0.5 only), this chunk is wrong and
    should be stopped.
  - Option (b) — treat "0.5 is the corpus's kiosk scale of record" as
    binding: do not add 1.0 kiosk cells; the post-#2288 analyzer
    blind spot on these three views is accepted and recorded as
    such (close #2307 as won't-fix with that note).

## 16. Completion bookkeeping

- The chunk's own issue #2307 is closed by the PR (`Closes #2307`
  ONLY); the dispatcher owns the closure at merge. #2288 (the
  analyzer posture), #1894 (the atlas text-size audit) and #2008
  (the sidecar tail) are RELATED, untouched by this PR — named as
  related in the body, never in closing syntax.
- Deliberately not dispatched here: light-theme kiosk variants (no
  request; the kiosk 0.5 cells have no light twins either), geometry
  sidecars for the kiosk families (#2008's lane), any
  `scripts/layout_review.py` change (#2288/#2209/#2265/#2281's
  lanes), and any fix for a finding the fresh Q1 judgment exposes
  (filed per §7's protocol, scheduled on its own).
- Backlog duty executed at planning time: a comment on #2008 records
  that this chunk grows the sidecar-less tail by three (the kiosk
  families it already lists), with this plan's permalink.

## 17. Out-of-scope findings (planning pass)

None requiring a new issue at plan time: the searched neighbours
(#2288, #1894, #2008, #846) already carry every adjacent observation
this pass produced. If stage 2's fresh Q1 judgment surfaces a real
token-pair row, §7's protocol files it then.

## 18. Reconciliation addendum — pass 2, "rebase and reconcile" (2026-12-24)

Recorded by the stage-2 reconciliation pass: the first implementation
pass was committed on its lane, and `main` moved 75 commits under it
before the rebase (merge-base `e2e39548a` → `origin/main`
`a16c6954a`). One file conflicts for real:
`tests/journeys/golden_visuals.rs` — `d94712fdd` (#2008, "test(ui):
the legacy-tail remount member") moved the legacy staging definitions
out of the journeys file into the shared module
`tests/support/legacy_walks.rs` under its one-definition law. This
addendum is the plan correction the reconciliation landed; everything
not corrected here stands as written.

**Shape (a) chosen — parametrize in place.**
`legacy_walks::kiosk_rotation_settings()` is parametrized to
`kiosk_rotation_settings(scale: f64)` (its base becomes
`..pinned_clock_settings(scale)`), and every caller names its cell:
the three atlas callers in `tests/atlas/legacy_tail.rs` (`:1159`,
`:1247`, `:1263`) pass `support::legacy_walks::KIOSK_SCALE` (their
0.5 behaviour unchanged), the golden's 0.5 wrappers pass
`KIOSK_SCALE`, and the capture helpers pass their capture scale. Why
(a): it is the module's own idiom (`pinned_clock_settings(scale)`,
`light_settings(scale)` already parametrize by scale) and leaves ONE
spelling of the kiosk composition; shape (b) (a zero-argument wrapper
delegating to a parametrized sibling) would add a second spelling of
the same composition for no reader.

**The six conflict hunks resolved with main's shape winning** (the
definitions stay in `support::legacy_walks`; no file-local
`kiosk_rotation_settings` or local fixture mint resurrected):

1. The definition block takes main's shared-staging pointer comment
   (the file-local fn and its mid-file `Duration`/`KioskMode`/
   `KioskRotation` imports die with it).
2. The fidelity pin keeps the chunk's `[KIOSK_SCALE, 1.0]` loop but
   mints through `support::legacy_walks::kiosk_rotation_settings(scale)`.
3. `capture_kiosk` keeps the chunk's `(driver, mode, scale, regen)`
   signature; the fixture mint is main's shared
   `support::legacy_walks::kiosk_mode_state(mode)` with main's
   comment.
4. Its settings call passes the `scale` parameter.
5. Its golden path keeps the chunk's `(mode, scale, KIOSK_WIDTH)`.
6. The habits 0.5 test stays the chunk's thin wrapper over the
   extracted helper.

Beyond the markers: `capture_today_habits_kiosk` stages through
main's shared definitions —
`support::legacy_walks::habits_golden_state()` (the pre-rebase local
`wave2_habits_state()` does not exist on `main`),
`support::legacy_walks::kiosk_rotation_settings(scale)`, and
`support::legacy_walks::stage_habits_kiosk_posture` (the dwell +
posture gate main extracted) — replacing the helper's pre-rebase
local copies (`wave2_habits_state()` body and inlined posture
closure).

**§18.1 Rebased-tree evidence** (all cargo through
`scripts/memory-gate.sh`; measured at the reconciliation commit
`909db8956` (the reconciled chunk commit; the runs were measured on
its tree, which the evidence-carrying message reword left
byte-identical) on `origin/main` `a16c6954a`):

- Compare-only (no env var), the three new capture tests on the
  rebased tree: `the_kiosk_board_golden_holds_at_scale_one` PASS,
  `the_kiosk_today_golden_holds_at_scale_one` PASS,
  `the_today_habits_kiosk_golden_holds_at_scale_one` PASS — the PNGs
  captured on the old base still hold; NO recapture. Filters:
  `the_kiosk_` 20 tests run: 20 passed (exit 0, includes the 0.5
  cells and the extended pin); `the_today_habits_kiosk_golden_holds`
  2 tests run: 2 passed (exit 0); the census
  `every_kiosk_golden_family_carries_a_scale_one_or_above_cell`
  1 test run: 1 passed (exit 0).
- Bites (each a single throwaway edit restored byte-exact,
  sha256-verified; `git status --short` clean between steps):
  - Bite A (manifest scale flip on `kiosk-board-1.0-1000`): census
    FAIL, exit 100 — `kiosk families without a scale >= 1.0 cell:
    [("kiosk-board", [0.5]), ("kiosk-board-1.0-1000", [0.5])]` (the
    flipped entry isolates as its own stem through the fail-closed
    strip rule).
  - Bite B (`kiosk-today-1.0-1000.png` moved out): the 1.0 capture
    FAIL, exit 100 — `golden …/kiosk-today-1.0-1000.png readable:
    No such file or directory (os error 2)`.
  - Bite C (per the corrected target: the SHARED module's
    `kiosk_rotation_settings` hard-codes
    `pinned_clock_settings(KIOSK_SCALE)`): BOTH FAIL, exit 100 — the
    pin's 1.0 arm (`the kiosk capture renders at the claimed scale
    cell`) and `the_kiosk_board_golden_holds_at_scale_one`
    (`kiosk-board-1.0-1000.png drifted: luma cells differ by
    61 (> 8)`, the #1392 pre-fix delta) — the bite reddens through
    the path the 1.0 cells actually use.
- Suite gate (whole UI-crate run, goldens changed):
  `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` —
  Summary [77.061s] 2885 tests run: 2885 passed, 7 skipped (exit 0),
  including `the_committed_corpus_reencodes_byte_identical` (55.6s):
  every committed PNG re-encodes byte-identically on the rebased
  tree.
- Corpus oracle (`python3 -B scripts/layout_review.py
  crates/taskboard-ui-slint/tests/goldens --geometry`, exit 0; both
  runs at `909db8956`'s tree): **before** (the three new PNGs moved out AND
  the three manifest rows reverted to `origin/main`'s bytes — the
  analyzer tool-errors on a manifest row whose PNG is missing, so
  rows+PNGs move together; restored byte-exact, sha256-verified):
  117 goldens, 3430 findings (A1 1203, A2 708, T1 525, M1 17, C1 22,
  Q1 1, I1 59, G1 31, G2 850, G3 14). **after**: 120 goldens, 3482
  findings (A1 1236, A2 726, T1 525, M1 17, C1 23, Q1 1, I1 59, G1
  31, G2 850, G3 14). Delta +52, exactly the three new cells (same
  per-cell split the first pass measured: kiosk-board 9 = A1 5/A2
  3/C1 1; kiosk-today 23 = A1 15/A2 8; today-habits-kiosk 20 = A1
  13/A2 7) — the corpus's standing alignment classes, advisory
  grades. **Q1 unchanged at 1 in before AND after: the fresh
  scale-1.0 judgment exposed NO text-token finding on any new cell.**
  The one Q1 finding in both runs is pre-existing on `main`'s corpus
  (`habit-history-1.0-1000`; the plan's baseline said Q1 4 at
  `761d4dfce` — `main`'s 75 commits moved the analyzer and the
  corpus under it; not this chunk's delta, not on a kiosk cell).
- Duplication stand-in: `python3 -I -B
  /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10` →
  `changed .rs files: 3; added lines: 153; window: 10 lines; counted
  from 64 tokens`, `exit=0`, NO `counted:` line at all (pass).
- Hook finding (a tooling fact for future rebases):
  `git rebase --continue` does NOT fire the pre-commit hook
  (proven on a throwaway repo: the hook fires for plain commits and
  manual `git commit`, never for the rebase continue). The chunk
  commit therefore ran the hook's Rust steps explicitly on the
  committed tree: `scripts/memory-gate.sh --preflight cargo fmt
  --all -- --check` exit 0, and the hook's exact clippy spelling
  (`scripts/memory-gate.sh -- cargo clippy --workspace --all-targets
  --quiet -- -D warnings`) exit 0.

**Golden ledger on the rebased tree:** the three 0.5 PNGs
(`kiosk-board-0.5-1000`, `kiosk-today-0.5-1000`,
`today-habits-kiosk-0.5-1000`) are byte-identical to `origin/main`
(blob-diff verified); the three 1.0 PNGs and the three appended
manifest rows are the first pass's bytes, re-proven by the
compare-only runs; no sidecar, no `manifest.toml.lock`, no stray
file.

**Out-of-scope finding filed this pass:** backlog issue #2356 — the
atlas habit-probe's doc comment (`tests/atlas/surfaces.rs:133-138`)
still cites the deleted `wave2_habits_state` as the corpus's private
fixture (stale since `d94712fdd`); pre-existing on `main`, not caused
by this chunk, comment-only or shared-fixture adoption left to that
issue.
