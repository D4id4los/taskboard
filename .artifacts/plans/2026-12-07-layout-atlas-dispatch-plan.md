# Layout Atlas (#1411) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-07
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 4 chunks of the layout atlas
  (issue #1411): a committed, deterministic render+geometry corpus over
  every UI surface across the layout axes, with a machine-readable
  element-geometry sidecar per cell, indexed through the existing
  golden manifest, and consumed by the offline layout-review analyzer.
  No code in this commit.
- **Origin**: issue #1411 (the committed atlas scope; its comment
  thread carries the #1462 axes-semantics fact and the 2026-11-30
  `needs-design` triage); issue #1462 (the scale-axis semantics —
  CLOSED, its fix landed in the manifest header and the base-scale
  sweep, `tests/goldens/manifest.toml:7-25`); issue #1313 (the
  analyzer this feeds — CLOSED, `scripts/layout_review.py`); issue
  #1140 (the manifest format — CLOSED,
  `tests/support/golden_manifest.rs`); the operator's `needs-design`
  wait conditions from the triage comment (cell matrix, sidecar
  format/home, dump population, analyzer consumption — resolved in
  §2 of this plan, with the user-visible residuals as §8's numbered
  operator questions). **Status gate**: the triage's wait condition
  "#1462's corrected scale-axis semantics" is satisfied (the #1462
  fix landed; the manifest header records the semantics at
  `tests/goldens/manifest.toml:7-25` and the base-scale sweep exists,
  `tests/journeys/golden_visuals.rs:316-392`).
- **Status**: **READY** — all four chunks dispatchable; the
  operator answered §8's questions on 2026-12-12 (see the rulings
  block below; Q3's three-scale catalogue changes chunk 3's cell
  counts). Deliberately **not** dispatched here: the deferred
  text-size-floor audit (#1462's named consumer of the base-scale
  cells — its own future round); analyzer C1/A1/A2 threshold
  recalibration beyond what the geometry sidecar enables (#1674's Q1
  contrast debt owns its family); the full-surface scale sweep for
  every overlay (chunk 3 samples the rest deliberately); the alarm
  window's native placement axes (#1321's own surface).

## Operator rulings (2026-12-12)

Recorded from the operator's comments on
[`D4id4los/taskboard#1411`](https://github.com/D4id4los/taskboard/issues/1411)
(comment thread, 2026-12-12). These settle §8's questions; the
plan text below states them as decided.

- **Q1 — light-palette tier: no.** The committed #1437 D7 light
  subset stays the palette's atlas representation; Tier P's ten
  primary cells are not additionally captured in light.
- **Q2 — G1 target-size floor's posture: `fix-later`.** The atlas
  lands as measurement infrastructure; the sub-32px debt
  disposition stays with #1460.
- **Q3 — widget catalogue axes: three scales.** The catalogue is
  captured at {0.5, 1.0, 3.0} (+2 cells over this plan's one-cell
  default) — the icon probe already carries the icon-size edges;
  the affected cell counts, chunk-3 deliverables and stage prompts
  below are adjusted accordingly.
- Test-only infrastructure; no UX journey plan required. The plan
  is dispatchable as recorded.

Permalink: https://github.com/D4id4los/taskboard/issues/1411
(Operator rulings comment, 2026-12-12).

## 1. Current state (recorded, with citations)

Everything below was read at plan time on `origin/main` 473eb900.

### 1.1 The golden harness

- **Suites**: the journey/golden binary is
  `crates/taskboard-ui-slint/tests/journey_suites.rs` (one merged
  test binary, `HEADLESS_RENDERER: true` at
  `journey_suites.rs:22`); its golden members live in
  `tests/journeys/golden_visuals.rs` (3708 lines, ~70 `#[test]`
  functions — the full function index was recorded during planning).
  The icon probe's three goldens live in the separate
  `probe_pixel.rs` binary (`tests/probes/icon_probe_tests.rs:263-376`).
  The harness support modules are declared once per binary via
  `#[path = "support/mod.rs"]` (`journey_suites.rs:15-16`,
  `probe_pixel.rs:18-19`) because the driver's platform dispatch runs
  off process-global `OnceLock`s (`tests/support/driver.rs:554-555`).
- **Regen convention**: `TASKBOARD_REGEN_GOLDENS=1` rewrites PNGs and
  upserts `tests/goldens/manifest.toml`, then *fails* the run
  (`golden_visuals.rs:86-97` — `assert_regen_marker`). The PR's PNG
  diff is the review artefact; CI never sets the variable
  (`golden_visuals.rs:36-46` module doc).
- **Comparator**: exact dimensions, then scale-aware box-averaged
  luma + chroma cell grids, budgets `MAX_CELL_DIFF = 8` /
  `MAX_CHROMA_CELL_DIFF = 8` of 255
  (`tests/support/golden_compare.rs:58-64`), recalibration record at
  `:31-47` (CI runners are NOT byte-compatible with the recording
  host; 8 stays until a CI-histogram evidence base exists). The
  corpus re-encode test
  (`golden_visuals.rs:267-289`,
  `the_committed_corpus_reencodes_byte_identical`) pins the encoder
  graph: a `png`/`flate2` version bump forces a whole-corpus regen
  commit (`golden_compare.rs:232-249` drift law).
- **Manifest**: `tests/goldens/manifest.toml` (499 lines, 79
  `[[golden]]` entries + a hand-maintained header). Harness-generated
  via `golden_manifest::record` (upsert under a
  `manifest.toml.lock` spin lock, `golden_manifest.rs:205-229`);
  verified bijectively against the PNG set by
  `the_manifest_bijects_with_the_golden_corpus`
  (`golden_visuals.rs:292-314`). The #1462 semantics header sits at
  `manifest.toml:7-25`: scale = the app's base-scale multiplier;
  design-logical window = width/scale × height/scale; the 1.5/2.0
  cells are the base-scale sweep.
- **Axis enumeration today** (the corpus the atlas generalises):
  `BREAKPOINTS = [600, 1000, 1500]` and `HEIGHT = 900`
  (`golden_visuals.rs:63-67`); board/today matrices ride
  `SCALES = [0.5, 3.0]` (`:65`) plus the #1462 base-scale sweep
  `BASE_SCALES = [1.5, 2.0]` at width 1000
  (`:328-330`); the task-view matrix rides `TASK_VIEW_SCALES =
  [0.5, 1.5, 3.0]` × `TASK_VIEW_HEIGHTS = [900, 500]` at width 1000
  (`:930-936`); the wave-1 overlays ride `finish_gap_golden`/
  `gap_golden_path` at 1.0 × {600, 1000, 1500}
  (`:1850-1884`); the kiosk captures ride `KIOSK_SCALE = 0.5` /
  `KIOSK_WIDTH = 1000` (`:763-764`); the today two-column arm
  captures at width 1600 (`:718-759`). The alarm window captures
  content-sized — the stem carries the *rendered* width (351/600/1500),
  the #1390 law (`:2651-2672`).
- **Settle law**: today captures poll the `TodayClipFacts` global to
  quiescence — four consecutive unchanged reads, bounded 32 passes
  (`golden_visuals.rs:144-185`, the #1336 flake fix). Any new
  surface with an extent-report pipeline needs the same treatment.

### 1.2 The geometry seams (no new API needed)

- `tests/support/driver.rs` is the only file naming
  `i_slint_backend_testing` (`driver.rs:1-7` module doc — the
  churn-isolation seam) (amended 2026-12-21, #1869: the claim held
  under `tests/` only — two `cfg(test)` modules under `src/` named
  the backend directly; they now ride `src/test_platform.rs`'s clock
  seam, and `tests/inventory/backend_naming_inventory.rs` pins the
  crate-wide two-file set.). The `JourneyDriver` trait carries
  `set_window_size` (`:113-115`), `snapshot` (`:116-117`),
  `find_by_label` / `find_all_by_id` / `find_all_by_label`
  (`:118-125`); `Element` wraps `ElementHandle` with `label()`,
  `description()`, `size()` (logical px), `absolute_position()`
  (window coords), and role predicates (`:149-230`).
- The upstream `ElementHandle` additionally exposes `id()` (qualified
  `Component::element-name`), `type_name()`, `bases()`,
  `accessible_role()`, `layout_kind()`, `computed_opacity()`, and the
  full `accessible-*` read family
  (`~/.cargo/registry/src/…/i-slint-backend-testing-1.18.1/search_api.rs:480-902`).
  The driver's `Element` wrapper exposes only a subset — **an atlas
  dump needs `id()`, `type_name()`, and `accessible_role()` added to
  the wrapper** (chunk 1's first commit; three delegation fns, the
  churn-isolation seam keeps holding).
- **The element walk visits only visible items**
  (`search_api.rs:374-377` — `if !item_rc.is_visible() { return
  ControlFlow::Continue(()); }`), so a dump over the walk sees the
  mounted, visible tree exactly — what the pixels show.
- **Stale-read law** (#1023, `driver.rs:36-46` + the dedupe note
  `:454-461`): element-query geometry on freshly materialized
  repeater subtrees may read stale; today-section geometry reads the
  `TodayClipFacts` root seam instead. The atlas dump inherits this
  law per surface (chunk 2/3 trap; backlog #1839 records the
  general-shaped gap).
- The MCP lane's `element_properties`
  (`i-slint-backend-testing-1.18.1/introspection/mod.rs:672-733`) is
  the upstream shape of a full element record (id, type, role, label,
  size, position, opacity) — the atlas sidecar's per-row field list
  mirrors it.

### 1.3 The inventories (what "every surface" means)

- `tests/inventory/` is the structural tier, merged into
  `tests/structural.rs` (`structural.rs:17-46`). Relevant members:
  `overlay_host_stacking_inventory.rs` (the swept window-level host
  mount order — the atlas's overlay enumeration contract,
  `:108-166`), `view_mount_inventory.rs` (every `export component`
  in `ui/views/` + `ui/compositions/` instantiated in the shell),
  `severing_census.rs` (every view root severed + twinned to a
  probe), `widget_policy_inventory.rs` (the markup rule census).
- The UI surface census: 11 `ui/views/*.slint` view roots, 25
  `ui/compositions/*.slint` compositions, 45 `ui/widgets/*.slint`
  widgets, 2 windows (`app-window.slint`, `alarm-window.slint`) —
  enumerated from the `export component` grep at plan time.
- `docs/ux-surface-census.org` and the design review template's
  slice table
  (`.artifacts/templates/reviews/ui-ux-design-review.md:101-110`,
  slices S1–S8 with their golden families) are the review-side
  definition of "every surface" — the atlas's cell matrix is keyed
  to these slices so the recurring review can consume cells directly.

### 1.4 The analyzer (the consumer)

- `scripts/layout_review.py` (1838 lines, advisory-first — D6: "it
  never gates", `layout_review.py:5-10`) reads
  `tests/goldens/manifest.toml` (`:293-299`) and analyzes each PNG's
  pixels for the invariant catalogue A1/A2/T1/M1/C1/Q1/I1
  (`:17-28`). Its only geometry today is *pixel-derived*; the #1462
  fixture-noise re-grade consumes `design_logical_width`
  (`:994-1007`, used at `:1041-1044`).
- **The atlas's sidecar gives the analyzer a second truth source**:
  exact element rects instead of segmented pixel runs. The analyzer
  gains a `--geometry <sidecar>` mode (chunk 4) that (a) re-grades
  its C1 clips against real element bounds (a pixel run touching an
  edge is only a clip if no element legitimately sits there), and
  (b) reports new exact invariants (the 32 px target floor #1460
  recorded; the space-ladder gap check A2 against true element
  gaps) that pixel segmentation cannot answer. Advisory-first
  posture unchanged — no CI wiring, no gate.

### 1.5 The scale/axes facts the atlas builds on (#1462, recorded)

- `scale` is the app's base-scale (`UiSettings.scale` →
  `Theme.base-scale`, `ui/theme.slint:35`); the testing platform's
  scale factor is 1, so PNG px = physical px and design-logical
  window = width/scale (`manifest.toml:7-16`).
- The interactive minimum is `min-width: 480px * base-scale` /
  `min-height: 400px * base-scale` (`ui/app-window.slint:189-190`).
  A cell is **reachable** iff width/scale ≥ 480 AND height/scale ≥ 400.
- Breakpoints are unscaled logical bands: compact < 720, regular
  720–1439, expansive ≥ 1440 (`src/responsive.rs:21-22,41-52`) —
  driven by `set_window_size`'s width push (`driver.rs:333-340`).
- The corpus's 3.0 row samples design-logical 200/333/500 — all
  sub-minimum (the analyzer re-grades their C1s as fixture noise,
  `layout_review.py:1037-1044`). **The atlas must not repeat this**:
  its axis sweep samples reachable cells by construction (§2.1).
- Backlog #1837 records the open twin: the *height* axis semantics
  (height/scale vs the 400 floor) were never re-derived; the
  existing `task-view-*-500` row mixes reachable and unreachable
  cells under one name. The atlas's matrix (§2.1) is reachable-only,
  which supersedes the legacy row shape without re-grading it.

### 1.6 User-visible change check

None. The atlas is test infrastructure and tooling: new goldens, a
new sidecar artefact family, a new analyzer mode. No product source
under `crates/taskboard-ui-slint/src/` or `ui/` changes (the one
product-adjacent edit — the stale "no element-geometry API exists"
comments at `tests/journeys/usability_components.rs:7` and `:420`
— is a test-file comment fix, chunk 1's last commit, per #1411's
"also fix on the way"). **No UX journey plan is required**
(AGENTS §7's exemption: pure test internals). The HTML-mockup-sheet
rule does not trigger (no visual/UX option is proposed to the
operator; §8's questions are corpus-shape decisions, answered in
prose with recorded defaults).

## 2. Atlas design (the decisions, with evidence)

### 2.1 D1 — The cell matrix (triage decision 1)

**Decision**: three tiers, all reachable-only.

- **Tier P (primary views — full matrix)**: board, today,
  task-view. Axes: width ∈ {600, 1000, 1500} × base-scale ∈
  {0.5, 1.0, 1.5, 2.0} — twelve cells per surface at the fixed
  height 900 (design-logical heights 1800/900/600/450, all ≥ 400;
  design-logical widths 1200/600/500/400, 667/333... — every
  (width, scale) pair in this grid is reachable: the minimum
  design-logical width in the grid is 600/2.0 = 300? No — **checked**:
  600/2.0 = 300 < 480. The matrix therefore drops the (600, 2.0)
  cell, and for the same reason (600, 1.5) → 400 < 480. The
  reachable sub-grid at height 900 is:
  - scale 0.5: widths {600, 1000, 1500} (logical 1200/2000/3000)
  - scale 1.0: widths {600, 1000, 1500} (logical 600/1000/1500)
  - scale 1.5: widths {1000, 1500} (logical 667/1000)
  - scale 2.0: widths {1000, 1500} (logical 500/750)
  Ten cells per primary surface, 30 PNG+sidecar cells for Tier P.)
- **Tier H (height variants — task-view only)**: the description
  region's flexible-height behaviour is the one documented
  height-dependent layout (`golden_visuals.rs:931-934`: tall 900
  absorbs, short floors and scrolls). Task-view gains a short
  variant at **height 700** (design-logical 700/scale ≥ 400 for
  scale ≤ 1.75 — sampled at scales {0.5, 1.0} only, where
  reachable): 4 cells. The legacy `task-view-*-500` row stays
  committed but is NOT extended (its mixed reachability is #1837's
  subject; the atlas does not re-grade it).
- **Tier S (sampled — everything else)**: one cell per remaining
  surface at the *regular* reference cell (scale 1.0, width 1000,
  height 900) — the corpus's existing default axis — plus, for the
  surfaces whose behaviour is breakpoint-dependent (action-menu,
  search-palette, capture-overlay, review-walk, settings,
  plan-next-day, alarm-window), the two breakpoint variants
  {600, 1500} at scale 1.0 that wave-1/`#1312` already established
  (kept, not duplicated). Tier S adds no new cells beyond what the
  corpus already carries for these surfaces **except** for the
  surfaces with no golden at all: status-panel (View.status,
  `app-window.slint:982`), export-dialog, habit-history,
  recur-editor (modal has goldens; detach-armed has one),
  stack-view (View.stack-detail, `app-window.slint:922`), and the
  widget-catalogue probe window (below).
- **Widget catalogue**: one probe window composition (a new
  `tests/widget_catalogue_probe.slint`, following the
  `icon_probe.slint` precedent — `probe_pixel.rs` binary) rendering
  every `ui/widgets/*.slint` component in its documented default
  state at scale 1.0, plus — per the operator's 2026-12-12 ruling
  on §8's Q3 — captured at the three-scale row {0.5, 1.0, 3.0}
  (+2 cells; the icon probe already carries the icon-size edges,
  `icon_probe_tests.rs:364-376`). The catalogue's geometry
  questions are per-widget, not per-layout; the per-layout
  behaviour of widgets is what Tier P/S's in-situ cells already
  show — the scale row exists so sub-32px floor measurements
  (#1460's debt, graded fix-later per the Q2 ruling) are taken at
  the corpus's own scale edges. Backlog #1809 (ToggleStrip has no
  golden) is closed by these cells.
- **Kiosk**: the existing two kiosk goldens stay; the atlas adds
  none (kiosk posture is the rotation behaviour, journey-pinned,
  not a layout axis).

Cell-count arithmetic (the committed-set size question, triage
decision 4): Tier P 30 + Tier H 4 + Tier S ~10 new (the no-golden
surfaces) + catalogue 3 ({0.5, 1.0, 3.0} — the 2026-12-12 Q3
ruling) ≈ **47 new PNG+sidecar cells**, on top of
the 79 existing goldens. At the corpus's observed ~48 KB/PNG mean
(3.8 MB / 79), the PNG mass is ~2 MB; the sidecars dominate size
(§2.2).

**Operator ruling Q1 (2026-12-12): no** — Tier P does not carry
the light-palette push (the #1437 D7 subset pattern stays +0
cells); light remains the committed subset it is.

### 2.2 D2 — Sidecar format and home (triage decision 2)

**Decision**: one sidecar per golden, same stem, `.geometry.toml`,
in the same `tests/goldens/` directory.

- `<name>.png` + `<name>.geometry.toml` — e.g.
  `board-1.0-1000.png` + `board-1.0-1000.geometry.toml`. Per-golden
  (not one atlas file) because: (a) the regen path is per-test
  under nextest's process-per-test model — one shared file would
  need the manifest's lock dance for far larger writes
  (`golden_manifest.rs:205-229` is already the precedent for the
  small case; sidecars are 10–100× bigger); (b) a cell's sidecar
  dies with its PNG in review — the PR diff shows both together;
  (c) the analyzer reads per-golden already
  (`layout_review.py:302-306`).
- Format (TOML, mirroring the MCP `element_properties` record,
  `introspection/mod.rs:682-732`):

  ```toml
  # harness-generated; do not edit (the regen pass owns this file)
  name = "board-1.0-1000"
  axes = { scale = 1.0, width = 1000, height = 900 }
  window = { logical-width = 1000.0, logical-height = 900.0 }
  reachable = true            # width/scale >= 480 && height/scale >= 400
  capture = "2026-12-07"      # date only — no clock, no host, no hash

  [[element]]
  id = "BoardLayout::column-body"       # qualified element id, "" if none
  label = "Board"                       # accessible label, "" if none
  role = "button"                       # AccessibleRole name
  type = "TaskCard"                     # type name
  rect = { x = 24.0, y = 64.0, w = 300.0, h = 512.0 }   # logical px
  opacity = 1.0

  [[element]]
  ...
  ```

- **Format illustration carried over from the sibling plan**
  (`plan/exp-1411-layout-atlas-high`, §D2 — the operator asked for
  this concrete description to be kept; the sibling's design
  decisions, e.g. the `tests/goldens/geometry/` subdirectory home,
  are NOT imported): today-family cells additionally carry the
  settle facts in the header, so a reviewer can interpret the
  element counts against the virtualised rows:

  ```toml
  # today-family header extension (the settled TodayClipFacts tuple)
  today_clip_facts = [
      96.00, 128.00,   # section 0: extent, viewport height
      72.00, 128.00,   # section 1
      120.00, 128.00,  # section 2
      64.00, 128.00,   # section 3
  ]
  ```

  Rect floats render fixed-decimal (this plan's 3-place
  convention, §2.2's determinism paragraph below) and parse back
  to exactly the recorded f32.

- **Determinism**: the dump is written sorted by `(id, label, rect)`
  — a stable total order (floats formatted `{:?}`-style via a fixed
  representation; f32 bits serialized as decimal with 3 places,
  the same convention as the manifest's axes). No timestamps beyond
  the date, no host facts, no RNG. A re-run over unchanged pixels
  produces byte-identical TOML — the same determinism contract the
  PNG encoder carries (`golden_compare.rs:232-249`), pinned by the
  same-style re-dump test (chunk 1's test list).
- **Population (triage decision 3)**: every element the walk yields
  carries a row — the walk itself only visits visible items
  (`search_api.rs:374-377`), and both addressing families ride
  along: rows with `label` set come from accessible labels; rows
  with `id` set come from qualified element ids; a row with neither
  is dropped (anonymous geometry like bare layout containers is
  noise for every consumer — the review template's method judges
  *named* things). Explicit allow/deny lists stay out: the census
  counts stay in the inventory tier where they live today.
- **Bijection**: the manifest gains nothing — the sidecar is
  discoverable by stem (`<png stem>.geometry.toml`). A new
  corpus-verification test asserts bijection PNG ↔ sidecar and
  re-parses every sidecar (typed errors, the
  `golden_manifest::verify_corpus` shape, `golden_manifest.rs:172-200`).
  `the_committed_corpus_reencodes_byte_identical` gains a twin:
  `the_committed_sidecars_re_dump_byte_identical` — no, corrected:
  sidecars are not re-derived from PNGs; the twin test is the
  atlas's own capture-set determinism pin, living with the atlas
  suite (chunk 1).

### 2.3 D3 — Where the atlas lives (one binary, the cost decision)

**Decision**: one new merged test binary `tests/atlas_suites.rs`,
members under `tests/atlas/`, `HEADLESS_RENDERER: true`.

- Test-binary linking is the workspace's dominant compile cost
  (#1411's cost note); the corpus already merged its binaries for
  exactly this reason (`journey_suites.rs:3-8` — "#1070, plan §3.1").
  A separate binary also keeps the regen footgun scoped:
  `TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
  --test atlas_suites` regenerates atlas cells only; the golden
  corpus's regen spelling stays as documented
  (`golden_visuals.rs:38-40`).
- The binary declares `mod support;` once (`journey_suites.rs:15-16`
  shape) and carries `HEADLESS_RENDERER: true` so the
  `DriverOptions` one-platform guard holds (`driver.rs:556-561`).
- **capture_settle (#1336)**: every atlas capture that mounts a
  surface with an extent-report pipeline settles before snapshot —
  the `settle_today_facts` pattern (`golden_visuals.rs:165-185`)
  generalizes to a per-surface settle hook table; surfaces without
  one settle trivially (the capture_golden comment's "no populated
  sections trivially settles" argument, `golden_visuals.rs:220-223`).
- **The capture must settle before it is read (#1336's law)**: the
  atlas dump is taken AFTER the settle and the snapshot, in the
  same job, so pixels and geometry describe the same frame.

### 2.4 D4 — Comparator membership (triage decision 4)

**Decision**: atlas cells join the comparator (Tier P and H fully;
Tier S's new no-golden-surface cells too — they are ordinary
goldens once committed). "Review-only" would split the corpus into
two regimes for no benefit: the comparator's budgets are already
scale-aware (`golden_compare.rs:9-30`), the encoder is
deterministic, and the drift law is per-corpus. Consequence: an
atlas cell's drift fails CI exactly like a golden's — the atlas is
not a large unguarded blob. The regen protocol is identical
(explicit, reviewed, fails after write).

### 2.5 D5 — Analyzer consumption (triage decision 4's second half)

**Decision**: chunk 4 adds `--geometry <dir|file>` to
`scripts/layout_review.py`:

- When the sidecar for a golden exists, the analyzer cross-checks
  pixel-derived blocks against element rects: a C1 clip candidate
  whose region intersects an element rect that legitimately
  extends to the edge re-grades from `real-clip` to a new
  `host-edge` classification (typed, joining
  `C1_CLASSIFICATIONS` at `layout_review.py:288`) — the element
  IS the thing at the edge, so the pixel run is not an
  unexplained clip. The D5 rubric's C1 arm grows the
  classification arm (`grade_for`, `layout_review.py:1033-1045`).
- New exact invariants (sidecar-only, reported alongside the pixel
  catalogue): **G1** target-size floor (interactive-role elements
  below 32 logical px — the #1460 recorded debt, now enumerable
  per cell; graded `fix-later` per the operator's 2026-12-12 Q2
  ruling — measurement infrastructure, disposition stays #1460's)
  and **G2** space-ladder gaps (inter-element gaps not
  on the `SPACE_LADDER`, `layout_review.py:45` — exact, replacing
  the pixel-band estimate where sidecars exist).
- Posture unchanged: advisory-first, exit 0 on completed runs
  (`layout_review.py:7-10`), findings are data. A `--geometry`
  run without sidecars behaves exactly as today (the flag is
  additive).
- Determinism of the analyzer's own output is preserved: the
  cross-check reads the committed sidecars, never re-renders.

### 2.6 D6 — The stale-read and seam provenance law

Every sidecar row carries no provenance flag by default; instead
the rule is structural: **a surface whose repeater/conditional
geometry is known stale-prone (#1023 law) must either settle to
quiescence before the dump (the capture_settle hook, §2.3) or
carry its rows from a root seam**. The atlas suite enumerates the
settle hook per surface in one table (the single place the law
lives); the table's keys are the capture functions themselves, so
a new surface without a settle entry fails the suite's own
structural test (the `repeater_refresh_guard.rs` two-sided
honesty shape, `tests/inventory/repeater_refresh_guard.rs:1-15`).
Backlog #1839 carries the general-shaped gap for surfaces where
settle-to-quiescence cannot be proven.

### 2.7 D7 — Determinism & clock discipline

- **Clock**: every atlas fixture is clock-exposed (badges, phrases,
  bars) → the content seam freeze is mandatory:
  `UiSettings::clock = Some(fixture::PINNED_NOW)` and fixtures
  seeded against the pin (`fixture.rs:543-551`,
  `golden_visuals.rs:126-136` — the exact pattern). The zone pin
  (`pin_utc_zone`, `golden_visuals.rs:69-77`) rides every capture.
- **Fonts**: bundled faces, registered by the mount
  (`driver.rs:578-588`, the #1582 constraint).
- **ASCII-only titles** in fixtures (the golden tier's law,
  `golden_visuals.rs:20-22`) — the atlas reuses the existing
  fixtures verbatim; no new fixture text is authored.
- **Pixel determinism**: software renderer, mock clock, no
  animation advancement between settle and capture
  (`golden_visuals.rs:22-27`'s argument, unchanged).
- **The date-only `capture` field** (§2.2) is the one
  clock-derived byte in a sidecar; it changes only when a cell is
  re-recorded, which is already a reviewed diff event.

## 3. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #1411 "What already exists" + §2.2/§2.3 | `test/atlas-harness` | driver `Element` gains `id()`/`type_name()`/`accessible_role()`; the sidecar module (`support/atlas_dump.rs`: walk → typed rows → deterministic TOML); the `tests/atlas_suites.rs` binary shell with the settle-hook table and its structural guard; the two corpus tests (PNG↔sidecar bijection, sidecar parse); the usability_components stale comment fix. Non-goals: no captures yet, no analyzer change | no UX plan (test-infra) | M |
| 2 | §2.1 Tier P + Tier H | `test/atlas-primary-matrix` | the 34 primary cells (board/today 10 each + task-view 10 + task-view short 4) captured with sidecars, manifest-header note for the atlas axes, all comparator-joined. Non-goals: no Tier S surfaces, no widget catalogue, no analyzer change | no UX plan (test-infra) | L |
| 3 | §2.1 Tier S + widget catalogue | `test/atlas-surface-completions` | the no-golden-surface cells (status-panel, export-dialog, habit-history, stack-view), the `widget_catalogue_probe.slint` window + its three-scale cell row {0.5, 1.0, 3.0} (the 2026-12-12 Q3 ruling), the breakpoint-variant audit for the seven wave-1 surfaces (keep/extend per #1312's list), backlog #1809 closed by the catalogue cells. Non-goals: no light-palette expansion (Q1 ruled no), no kiosk additions | no UX plan (test-infra) | M/L |
| 4 | §2.5 | `test/atlas-analyzer-geometry` | `layout_review.py --geometry`: the sidecar reader, the C1 `host-edge` classification + rubric arm, the G1/G2 sidecar invariants, self-test pins, a fresh findings run committed as the round's report artefact. Non-goals: no threshold recalibration, no CI wiring (advisory-first D6 stands) | no UX plan (tooling) | M |

**Dependency graph**: strictly serial 1 → 2 → 3 → 4. Chunk 1 is
the harness everything else consumes (the sidecar module and the
binary shell); chunk 2 is the bulk capture run and proves the
harness on the primary matrices; chunk 3's new surfaces need the
settle-hook pattern proven by chunk 2 and the catalogue probe
extends the probe precedent chunk 2's cells ride; chunk 4 consumes
the committed sidecars of 2+3 and its findings run is only honest
over the full set. No two chunks touch disjoint-file sets (all
four touch `tests/goldens/` and the atlas suite files), so parallel
dispatch would serialize on the same files anyway. Default
dispatch order: 1, 2, 3, 4, each after the previous PR merges.

**Dispatch mechanics**: one agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); never two agents share a
worktree. Every chunk works in `../taskboard-WT-<branch>` next to
the project root (AGENTS §8), branched off the then-current
`origin/main`, no PR ever stacked. **Branch names are never reused
after their PR lands** (AGENTS §8, issue #415): a resume/second
round of a chunk works on `<branch>-v2` (or re-branches off the
fetched `origin/main`), never on the landed branch. Create
worktrees with `git worktree add -b <branch>
../taskboard-WT-<branch> origin/main` (explicit fetched start
point per #1185; never `git worktree add <path> main`). Disk
hygiene (AGENTS §8 worktree lifecycle): any agent creating or
recreating a worktree runs `scripts/worktree-doctor.sh` from the
main checkout first — nonzero exit (a resource floor breached)
stops the chunk; stage 3 removes the worktree as its final handoff
task (the dispatcher owns teardown per the long-command
discipline).

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every
stage — added 2026-11-16 from the framework rollout; full law:
`docs/agent_dispatch.org`)*: a subagent is killed after ~600s
without observable activity, so long silent commands kill working
agents.

1. *The coverage trio never runs inside a subagent*: a stage-2/
   stage-3 agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work
   between polls if needed). The dispatcher runs the full AGENTS
   §10 suite in its own session between stage 2's landing and
   stage 3's ship; CI's Code Coverage check runs it
   authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, pushes, opens the PR, and reports — it does NOT
   watch CI. The dispatcher owns `gh pr checks --watch`, the
   `mergeStateStatus CLEAN` verification, teardown, and at-merge
   issue closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work
   between polls — and the agent commits all landed work BEFORE
   any wait. *Flock deferral (#879)*: when the gate lock is
   contended and no other useful work remains, never block —
   commit all landed work, report "gate deferred: lock held by
   <holder>", and end the stage; the dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage
   N+1, the dispatcher verifies stage N's landed state in the
   worktree (commits present, tree clean, gate evidence
   re-runnable). A stalled or quota-cut stage is completed from
   its landed commits or resumed with a state-check message —
   never re-dispatched blind.
6. *Resource law (concurrency cap + memory gate)*: at most **3
   concurrent work-performing agents per box**, staggered ≥3
   minutes apart (cold pre-commit build peaks must not align); the
   **dispatcher's full §10 suite counts as ONE slot toward the ≤3
   cap** (agents + suite runs ≤ 3 total; `run-quality-gates.sh`'s
   flock still serializes suites; the memory gate still guards
   every agent build) — the suite is the heaviest single slot on
   the box, so stagger it ≥3 minutes from any agent start like any
   other slot. The strict **zero-agent free window is reserved for
   when `memory-gate.sh --status` shows pressure** (MemAvailable
   below the floor). Bench/measurement worktrees live outside the
   `taskboard-WT-*` glob. Docs-only stages count toward the cap
   (their commits trigger hook builds). Any real build (>~1 min)
   and the pre-commit hook's clippy step route through
   `scripts/memory-gate.sh` (cross-worktree flock + `MemAvailable`
   floor, bounded wait, `--status`); the full §10 suite keeps
   `scripts/run-quality-gates.sh`. *Two-mode routing*: builds and
   the hook's clippy step route gated-hold; self-capped long runs
   route `memory-gate.sh --preflight` only; never hold the gate
   lock across a multi-hour run. Gate deferral follows item 3.
   Evidence: the 2026-11-17 global OOM
   (`.artifacts/reports/2026-11-17-oom-incident-concurrency-learning-report.md`);
   full law: `docs/agent_dispatch.org` §2.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the
   moment they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

1. **Stage 1 — planning agent**: creates the worktree
   `../taskboard-WT-<branch>` on a new branch off the current
   `origin/main`, writes the TDD-first plan at
   `.artifacts/plans/<today>-<topic>-plan.md` in the house `[Plan]`
   style, resolving every open question with a recorded decision,
   commits it (`docs(plan): …`). No implementation, no push.
   Origin sections marked normative are binding; deviations need a
   recorded reason.
2. **Stage 2 — implementation agent**: continues in that worktree
   (recreates it on the branch if missing — if the branch or the
   worktree path's PR already landed, create `<branch>-v2` instead
   per AGENTS §8; never `git worktree add <path> main`), executes
   per the approved plan — TDD, every commit standalone
   (rebase-merge hygiene), fast gate green per the long-command
   discipline above (the dispatcher owns the full suite). Does
   **not** push or open a PR. Reports deviations.
3. **Stage 3 — review agent** *(protocol amended 2026-10-18; scope
   narrowed 2026-11-16 per the long-command discipline)*:
   **begins by rebasing onto `main`** — `git fetch origin --prune`,
   rebase the branch onto `origin/main` (AGENTS §8's rebase dance:
   drop already-merged duplicate commits; resolve only real
   conflicts), push `--force-with-lease` if the rebase rewrote
   history — then reviews the entire branch diff versus the
   **post-rebase** base against the chunk's acceptance criteria +
   AGENTS rules **plus the mandate below**, re-runs whatever gates
   apply (fast gate per the discipline above), implements fixes
   for every finding on the branch (amend/reword, never
   duplicate-subject fixups). **Its scope ends at PR-open**: push
   the branch, open the PR to `main` with `gh`, and report the
   URL — the *dispatcher* owns `gh pr checks --watch` (any failing
   check is a finding: the dispatcher sends it back or fixes it),
   the `mergeStateStatus CLEAN` verification (`BEHIND`/`DIRTY` ⇒
   rebase, push `--force-with-lease`, repeat), **the teardown** —
   from the project root, `git -C /home/viktoria/src/taskboard
   worktree remove --force ../taskboard-WT-<branch>` (absolute
   anchor per AGENTS §8; confirm via `git worktree list`) — and
   at-merge issue closures. Reports a verdict. Never merges; never
   touches `main`. (`main` is branch-protected — merges happen on
   GitHub by the user, after the required checks pass.)

**Code-quality mandate** (stage 3, every chunk — these are
implementation/tooling chunks):

- **Implementation chunks — code-quality mandate**: beyond
  functional review, evaluate (a) code quality: naming, comment
  discipline (comments state constraints, not narration), idiomatic
  use of the approved stack, no dead code or speculative
  generality, test quality per AGENTS §5; (b) the Single
  Responsibility Principle: the crate-role boundaries of AGENTS §2
  are the SRP line — a boundary violation is an SRP violation; (c)
  a single level of abstraction per function body: a function
  either orchestrates named operations or works in primitive data,
  never mixes. Findings are fixed on the branch like any other
  finding.

## 4. Chunk 1 — atlas harness (`test/atlas-harness`)

- **Covers**: dispatch plan §1.2 (the driver seam),
  §2.2 (the sidecar format — normative), §2.3 (the binary shape),
  §2.6 (the settle-hook table + structural guard), §2.7 (the clock
  discipline constants). Exact deliverables:
  1. `tests/support/driver.rs`: `Element` gains `id()`,
     `type_name()`, `accessible_role()` (three delegation fns to
     `ElementHandle`; the churn-isolation module doc stays true —
     still the only file naming the backend).
  2. New `tests/support/atlas_dump.rs`: the walk (over the bound
     `UiHandle`'s window, the `ElementQuery::from_root` +
     `match_descendants` shape of `find_all_by_id` at
     `driver.rs:358-373`, dedupe via the geometry-key identity the
     driver already uses at `:462-478`), the typed row
     (`AtlasElement { id, label, role, type_name, rect, opacity }`),
     the anonymous-row drop rule (§2.2: rows with neither id nor
     label are dropped), the deterministic renderer (sorted, fixed
     float representation, the §2.2 header block), and the writer.
  3. New `tests/atlas_suites.rs` binary + `tests/atlas/` member
     dir, `HEADLESS_RENDERER: true`, `mod support` declared once;
     the settle-hook table (per capture fn, §2.6) with its
     two-sided structural guard test (every atlas capture fn has a
     settle entry; every entry names a live capture fn).
  4. Two corpus tests in the atlas binary: PNG↔sidecar bijection
     (over the committed set, typed errors — the
     `verify_corpus` shape) and sidecar parse-verification (every
     committed sidecar parses; fields typed).
  5. `tests/journeys/usability_components.rs:7` and `:420`: the
     stale "no element-geometry API exists on the testing backend"
     comments corrected to name the driver's geometry seam (the
     #1411 "also fix on the way" item).
- **Explicit non-goals**: no atlas captures (the binary ships with
  its guards only), no manifest changes, no analyzer change, no
  fixture changes.
- **Acceptance**: the new driver methods are exercised by a
  harness self-test (a mounted window yields ≥1 row with a
  qualified id and ≥1 row with a label — the driver_boots test's
  shape, `driver.rs:625-686`); the dump over a fixed two-element
  probe window is byte-stable across two runs (the determinism
  pin); the structural settle-guard fails when a capture fn is
  added without a settle entry (prove with a temporary failing
  commit, then revert — the honesty rule's red-path proof);
  `the_manifest_bijects_with_the_golden_corpus` still passes (79
  PNGs, no sidecars yet → the bijection test must tolerate the
  sidecar-absent corpus until chunk 2 lands cells: the test skips
  cells without sidecars and asserts none are half-present — a
  PNG with a sidecar or vice versa is the typed failure).
- **Traps** (stage 3's functional focus):
  - The walk visits only *visible* items (`search_api.rs:374-377`)
    — an element hidden by a closed conditional is correctly
    absent; do not "fix" this.
  - `accessible_role()`/`accessible_label()` return `None` when
    `element_index != 0` (the multi-element ItemRc split,
    `search_api.rs:714-721`) — the row mint must handle the
    `None`-role row (role string `"none"`, not a skip).
  - Float determinism: never `Display`-format f32 (platform-dependent
    shortest-repr); one fixed formatter, tested.
  - The dedupe's identity key is geometry bits
    (`driver.rs:462-478`) — two genuinely coincident elements
    (label text under its button) collapse; the row mint must run
    AFTER dedupe and must not re-widen it (the #373 lesson).
  - `find_all_by_id`'s chain-match filter (`driver.rs:358-373`) —
    reuse the exact-id filter, do not re-derive it.
- **Tests this chunk adds** (named; none weakened): the four above
  plus the driver self-test extension. Touches the existing
  `usability_components.rs` comments only.

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the layout atlas ("atlas harness", branch test/atlas-harness) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, docs/agent_dispatch.org, then the normative origins: the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1.2, §2.2, §2.3, §2.6, §2.7, §4 (this chunk's section), and issue #1411's body (gh issue view 1411 --repo D4id4los/taskboard).
2. Read the seams you will extend: crates/taskboard-ui-slint/tests/support/driver.rs (the Element wrapper at :149-230, the queries at :351-380, the dedupe at :462-478), tests/support/golden_manifest.rs (the typed-error + bijection shape you mirror), tests/support/mod.rs (the module registry), tests/journey_suites.rs and tests/probe_pixel.rs (the merged-binary shapes you copy), tests/journeys/golden_visuals.rs:144-185 (the settle pattern the hook table generalizes), tests/inventory/repeater_refresh_guard.rs (the two-sided honesty shape), tests/journeys/usability_components.rs:7 and :420 (the stale comments).
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/src/taskboard first (nonzero exit = STOP and report instead of planning), then create the worktree with git worktree add -b test/atlas-harness ../taskboard-WT-test-atlas-harness origin/main (never without -b and never on main — AGENTS §8).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-atlas-harness-plan.md: the exact Element method signatures, the AtlasElement row shape and the TOML rendering contract (byte-level: header block, sort order, float representation — with a worked example), the settle-hook table's key type and its structural guard's two sides, the two corpus tests' typed errors, the driver self-test's assertions, and the usability_components comment rewrites. Resolve every open question with a recorded decision; deviations from the dispatch plan need a recorded reason.
5. Commit it as: docs(plan): atlas harness chunk plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the layout atlas ("atlas harness").

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1.2/§2.2/§2.3/§2.6/§2.7/§4, and the stage-1 plan (.artifacts/plans/*atlas-harness*-plan.md) in the worktree ../taskboard-WT-test-atlas-harness (branch test/atlas-harness). Recreate the worktree on that branch if missing.
2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene). Hard rules: SPDX header (AGPL-2.0-only — this is the UI crate: `// SPDX-License-Identifier: AGPL-3.0-only`) on every new .rs file; no sleeps (mock clock only); no text assertions (typed outcomes only — labels are addresses, never matched); the dump's float formatter is one fixed function with a test; the settle-guard's red path is proven once with a temporary failing commit and reverted in the same push-less history (or documented in the plan if you prove it differently); never weaken the existing corpus tests.
3. Run the full gate suite from AGENTS.md §10 and make it green — via scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per the long-command discipline: commit landed work first, never block on a held lock — report "gate deferred: lock held by <holder>" and end the stage if contended with no useful work left). Any expected >5-min command runs backgrounded with short polls and useful work between polls.
4. Bookkeeping: none (the dispatcher owns issue closures). Do NOT touch the manifest, the goldens, or the analyzer.
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, any deviation from the plan and why.
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the layout atlas (branch test/atlas-harness).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1.2/§2.2/§2.3/§2.6/§2.7/§4 (the code-quality mandate in §3 applies to you), and the stage-1 plan; then review the full branch diff (git diff main...HEAD) in ../taskboard-WT-test-atlas-harness.
2. Functional focus — this chunk's specific traps (from the dispatch plan §4): (a) the element walk only visits visible items — a dump that invents hidden-element rows is wrong; (b) accessible reads return None at element_index != 0 — a row-mint that panics or skips on None is wrong (role string "none" is the contract); (c) float determinism — any Display-formatted f32 in the TOML is a finding; (d) the dedupe runs before the row mint and is not re-widened; (e) the exact-id chain-match filter is reused, not re-derived; (f) the bijection test tolerates the sidecar-absent corpus but fails on half-present pairs; (g) driver.rs stays the only file naming i_slint_backend_testing.
3. Code-quality mandate (verbatim from §3 of the dispatch plan): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the full gate suite yourself (AGENTS §10 via scripts/run-quality-gates.sh; the long-command discipline governs: background + poll, flock deferral, commit landed work before any wait); any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, then report the URL — do NOT watch CI (the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, and teardown).
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.
8. Worktree: leave in place — the dispatcher owns teardown (git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-test-atlas-harness after merge-state verification).

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main.
```

## 5. Chunk 2 — primary matrix (`test/atlas-primary-matrix`)

- **Covers**: dispatch plan §2.1 Tier P + Tier H (normative cell
  list), §2.4 (comparator membership), §2.7 (clock discipline).
  Exact deliverables:
  1. `tests/atlas/primary.rs` (new member in the atlas binary):
     the board, today, and task-view capture functions — each
     mounts its existing fixture verbatim
     (`golden_state_enriched_at(PINNED_NOW)` /
     `today_overdue_enriched_at(PINNED_NOW)`, the corpus's own
     fixtures, `golden_visuals.rs:337-392, 975-1004`), applies the
     reachable sub-grid of §2.1 (10 cells board, 10 today, 10
     task-view + 4 task-view short at height 700, scales {0.5,
     1.0} only), settles per the hook table, snapshots, dumps the
     sidecar, and comparator-compares or regens.
  2. 34 new PNG + 34 new `.geometry.toml` under `tests/goldens/`,
     manifest rows upserted by the regen pass (the existing
     `record` path — the manifest gains no new fields; the sidecar
     is stem-discoverable).
  3. The manifest's hand-maintained header gains a short atlas
     paragraph (the axes note: atlas cells are reachable-only;
     `reachable` is recorded per sidecar, not per manifest row).
  4. The today captures ride the settle hook
     (`settle_today_facts`'s quiescence contract — chunk 1's
     table); board/task-view settle trivially but still carry
     their table entries.
- **Explicit non-goals**: no Tier S surfaces (chunk 3), no widget
  catalogue, no light-palette expansion (Q1 ruled no), no legacy
  row re-grading (#1837's subject stays open), no analyzer change.
- **Acceptance**: exactly 34 new PNGs + 34 sidecars, names per the
  §2.2 convention (`board-<scale>-<width>.png` where the axes are
  the capture's actual axes — the #1390 law, `golden_visuals.rs:2668-2672`'s
  precedent); `the_manifest_bijects_with_the_golden_corpus` green
  with the grown corpus; the new bijection test (PNG↔sidecar)
  green; a comparator drift on any atlas cell fails the suite
  (prove by the regen protocol's designed failure — the regen run
  fails after write, the corpus's own law, `golden_visuals.rs:86-97`);
  every cell's `reachable = true` verified by a corpus test
  assertion (the §2.1 sub-grid is enforced in code, not just
  documented).
- **Traps**:
  - The (600, 1.5) and (600, 2.0) cells are NOT in the grid — a
    capture loop that enumerates the full cartesian product
    violates the reachability law (#1462's whole lesson). The
    grid is the explicit list, not a nested for.
  - Task-view's walk-in is three dispatches
    (`NavFocusBoard`, `NavFirstItem`, `TaskEdit`,
    `golden_visuals.rs:999-1001`) — reuse verbatim; the height
    700 variant changes only `set_window_size`'s height.
  - The today settle must complete before BOTH the snapshot and
    the dump — a dump taken mid-settle poisons the sidecar with
    mid-layout rects while the PNG (taken after) looks fine; the
    mismatch is undetectable by the comparator. Settle once,
    snapshot, dump, in that order, in the same job.
  - Regen runs are per-test processes (nextest) writing shared
    dirs — the manifest lock covers `manifest.toml` only; the
    sidecar writer needs no lock (per-cell files, no shared
    append), but the corpus tests must not race a regen run
    (they don't: regen is an explicit local step, CI never sets
    the variable).
  - Cell PNG sizes grow with scale (board at 0.5/1500 vs 2.0/1500):
    the corpus's ~48 KB mean does not bound the new cells; budget
    review happens at PR time (the PNG diff is the artefact).
- **Tests this chunk adds**: the reachability corpus assertion;
  the 34 cells' comparator tests (one matrix test per surface, the
  corpus's own test shape). Touches: `tests/goldens/*` (new
  files), `tests/goldens/manifest.toml` (upserts + header), the
  atlas member file.

**Prompt 5.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the layout atlas ("primary matrix", branch test/atlas-primary-matrix) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, docs/agent_dispatch.org, then the normative origins: the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §2.1 (Tier P + Tier H cell lists — normative), §2.4, §2.7, §5 (this chunk's section), and tests/goldens/manifest.toml:1-25 (the #1462 axes header you extend).
2. Read the seams you will extend: crates/taskboard-ui-slint/tests/atlas/ (chunk 1's harness — the dump, the settle-hook table, the corpus tests), tests/journeys/golden_visuals.rs:63-67 and :316-392 and :926-1046 (the existing matrix shapes and fixtures you mirror), tests/support/fixture.rs:543-551 (PINNED_NOW) and the golden fixtures, tests/goldens/manifest.toml (the corpus you grow).
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/src/taskboard first (nonzero exit = STOP and report), then create the worktree with git worktree add -b test/atlas-primary-matrix ../taskboard-WT-test-atlas-primary-matrix origin/main (never without -b, never on main — AGENTS §8).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-atlas-primary-matrix-plan.md: the exact 34-cell table (surface × scale × width × height, each row's fixture + expected design-logical window + reachability arithmetic shown), the per-surface capture function contracts (mount → settle → snapshot → dump → compare/regen, in that order), the manifest header paragraph text, and the reachability corpus assertion's shape. Resolve every open question with a recorded decision; deviations from the dispatch plan need a recorded reason.
5. Commit it as: docs(plan): atlas primary matrix chunk plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 5.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the layout atlas ("primary matrix").

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §2.1/§2.4/§2.7/§5, and the stage-1 plan in the worktree ../taskboard-WT-test-atlas-primary-matrix (branch test/atlas-primary-matrix). Recreate the worktree on that branch if missing.
2. Implement exactly per the approved plan, TDD, every commit standalone. Hard rules: the cell grid is the plan's explicit reachable list — never a nested for over the full cartesian product; settle → snapshot → dump in that order in the same job (a mid-settle dump poisons the sidecar undetectably); fixtures verbatim from the corpus (no new fixture text, ASCII-only law); clock pin + zone pin on every capture (§2.7); the regen protocol identical to the corpus's (TASKBOARD_REGEN_GOLDENS=1, fails after write); no test weakened.
3. Run the full gate suite from AGENTS.md §10 and make it green — via scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per the long-command discipline — commit landed work first, never block). The regen capture run is long and silent: run it backgrounded with short polls and useful work between polls, and commit all code BEFORE starting the wait.
4. Bookkeeping: none (the dispatcher owns issue closures). Do NOT touch the analyzer or chunk 3's surfaces.
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment autonomously for any out-of-scope finding; list numbers.

Report: per-gate results, the cell table as landed (name + reachable arithmetic), any deviation from the plan and why.
```

**Prompt 5.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the layout atlas (branch test/atlas-primary-matrix).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §2.1/§2.4/§2.7/§5 (the code-quality mandate in §3 applies to you), and the stage-1 plan; then review the full branch diff (git diff main...HEAD) in ../taskboard-WT-test-atlas-primary-matrix — including every new PNG (GitHub renders them; review each as the artefact it is) and every new sidecar.
2. Functional focus — this chunk's specific traps (from the dispatch plan §5): (a) no cell outside the reachable sub-grid (check each name against the arithmetic: width/scale >= 480 AND height/scale >= 400); (b) every capture's job orders settle → snapshot → dump; (c) fixtures are the corpus's verbatim (diff the fixture calls against golden_visuals.rs's); (d) clock + zone pins on every capture; (e) manifest rows biject with both PNGs and sidecars; (f) the regen marker law holds (a regen run cannot pass); (g) the comparator governs the new cells (they are ordinary goldens — §2.4).
3. Code-quality mandate (verbatim from §3 of the dispatch plan): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the full gate suite yourself (AGENTS §10 via scripts/run-quality-gates.sh; the long-command discipline governs); any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, then report the URL — do NOT watch CI (the dispatcher owns the checks watch, merge-state verification, and teardown).
7. Backlog issues: open/comment autonomously for any out-of-scope finding; list numbers.
8. Worktree: leave in place — the dispatcher owns teardown.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main.
```

## 6. Chunk 3 — surface completions + widget catalogue (`test/atlas-surface-completions`)

- **Covers**: dispatch plan §2.1 Tier S (normative), the widget
  catalogue cell row ({0.5, 1.0, 3.0} — the 2026-12-12 Q3
  ruling), the breakpoint-variant audit. Exact deliverables:
  1. `tests/atlas/surfaces.rs` (new member): capture functions for
     status-panel, export-dialog, habit-history, stack-view — the
     no-golden surfaces, each at the regular reference cell
     (1.0/1000/900) with sidecar. Mount paths follow the corpus's
     own patterns (dispatch actions; the export dialog's defaults
     ride `UiSettings.export`, `src/lib.rs:179-183`).
  2. `tests/widget_catalogue_probe.slint` (new probe, following
     `icon_probe.slint`'s precedent — compiled by `build.rs`'s
     probe discovery, `build.rs:44-48`) + `tests/atlas/catalogue.rs`:
     one window instantiating every `ui/widgets/*.slint` component
     in its default state, one capture cell per the three-scale
     row {0.5, 1.0, 3.0} (the 2026-12-12 Q3 ruling) — three
     captures (`widget-catalogue-<scale>-<realized>.png` — the
     #1390 law: the stem carries the realized width), each with
     sidecar. Backlog #1809 closes at these cells' merge.
  3. The breakpoint-variant audit: the seven wave-1 surfaces
     (#1312's list) already carry {600, 1500} variants — the
     audit verifies each has one and adds none missing (a table
     check, not new captures, unless a gap is found; a found gap
     is captured in the same chunk).
- **Explicit non-goals**: no light-palette expansion, no kiosk
  additions, no alarm-window placement axes, no Tier P changes.
- **Acceptance**: the new surfaces' cells comparator-joined with
  sidecars; the catalogue probe compiles under the existing
  `build.rs` discovery (no build.rs edit — the probe lands in
  `tests/*.slint` and is auto-discovered, `severing_census.rs:153`'s
  law); the catalogue cells' manifest rows + sidecars biject
  (three cells, {0.5, 1.0, 3.0}); #1809
  commented with the closing cell reference (the chunk's stage 3
  posts it; the dispatcher closes at merge).
- **Traps**:
  - The status panel is a *view* (`View.status`,
    `app-window.slint:982`) — its capture walks via the action
    menu's entry point, not a direct `current-view` poke (the
    corpus's dispatch-action law, `driver.rs:88-93`).
  - The export dialog and habit-history are host-mounted dialogs —
    the overlay-host stacking inventory
    (`overlay_host_stacking_inventory.rs:108-166`) is the map of
    which host each opens on; the capture must open the surface
    the way a user does (typed actions), and the sidecar will
    include the host's own chrome rows — expected, not noise.
  - The widget catalogue window must instantiate widgets in their
    *documented default* state — no hand-tuned showcase geometry
    (the token lint `check_slint_tokens.py` applies to the new
    .slint file: no literal colours/fonts/px outside theme
    references — the probe reuses `Theme` tokens exactly).
  - Probe windows are separate components (`slint::slint!`-free —
    the `include!(OUT_DIR/<stem>.rs)` pattern,
    `small_widget_probe_tests.rs:19`) — the catalogue rides the
    same build.rs-generated module, and its dump walks the probe
    window, not an `AppWindow` mount (the `find_all_by_id_on` /
    `find_by_label_on` free functions exist for exactly this,
    `driver.rs:434-495`).
  - Every new surface needs its settle-hook entry (chunk 1's
    structural guard fails the build otherwise) — surfaces with
    no extent pipeline carry the trivial settle, but the entry
    exists.
- **Tests this chunk adds**: the four surface cells' comparator
  tests, the catalogue cells' comparator tests (one per ruled
  scale), the breakpoint
  audit's table check.

**Prompt 6.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the layout atlas ("surface completions + widget catalogue", branch test/atlas-surface-completions) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, docs/agent_dispatch.org, then the normative origins: the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §2.1 (Tier S + widget catalogue — normative), §6 (this chunk's section), and issue #1809 (gh issue view 1809 --repo D4id4los/taskboard — the catalogue closes it).
2. Read the seams you will extend: crates/taskboard-ui-slint/tests/atlas/ (chunks 1-2's harness), tests/inventory/overlay_host_stacking_inventory.rs:108-166 (the host-mount map for the dialog surfaces), ui/app-window.slint:922-1004 (the view mounts and their gates), tests/probes/icon_probe_tests.rs:255-376 (the probe-golden precedent), tests/small_widget_probe_tests.rs:19-37 (the include! pattern), scripts/check_slint_tokens.py:1-60 (the lint your new .slint must pass), tests/goldens/manifest.toml (the corpus).
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/src/taskboard first (nonzero exit = STOP and report), then create the worktree with git worktree add -b test/atlas-surface-completions ../taskboard-WT-test-atlas-surface-completions origin/main (never without -b, never on main — AGENTS §8).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-atlas-surface-completions-plan.md: each new surface's capture contract (entry action, host, fixture, settle entry), the catalogue probe's component inventory (every ui/widgets/*.slint component, its default-state instantiation, the window layout that fits them) captured at the three ruled scales {0.5, 1.0, 3.0} — one cell per scale, the 2026-12-12 Q3 ruling, the breakpoint audit's table (surface × {600,1000,1500} → existing golden or gap), and the closing comment for #1809. Resolve every open question with a recorded decision; deviations from the dispatch plan need a recorded reason.
5. Commit it as: docs(plan): atlas surface completions chunk plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 6.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the layout atlas ("surface completions + widget catalogue").

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §2.1/§6, and the stage-1 plan in the worktree ../taskboard-WT-test-atlas-surface-completions (branch test/atlas-surface-completions). Recreate the worktree on that branch if missing.
2. Implement exactly per the approved plan, TDD, every commit standalone. Hard rules: surfaces open the way a user does (typed actions, never current-view pokes); the catalogue probe uses Theme tokens only (the token lint is a pre-commit gate — it will fail the commit otherwise); every new capture has its settle-hook entry (the structural guard fails the build otherwise); probe dumps use the free-function query family (driver.rs:434-495), not an AppWindow mount; clock + zone pins; no test weakened.
3. Run the full gate suite from AGENTS.md §10 and make it green — via scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per the long-command discipline — commit landed work first, never block). Long silent capture runs backgrounded with short polls.
4. Bookkeeping: none (the dispatcher owns issue closures; stage 3 posts #1809's closing comment).
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment autonomously for any out-of-scope finding; list numbers.

Report: per-gate results, the cells as landed, any deviation from the plan and why.
```

**Prompt 6.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the layout atlas (branch test/atlas-surface-completions).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §2.1/§6 (the code-quality mandate in §3 applies to you), and the stage-1 plan; then review the full branch diff (git diff main...HEAD) in ../taskboard-WT-test-atlas-surface-completions — including the new probe .slint, the new PNGs and sidecars.
2. Functional focus — this chunk's specific traps (from the dispatch plan §6): (a) dialog surfaces opened via typed actions (a current-view poke is a finding); (b) the catalogue probe is token-clean (run scripts/check_slint_tokens.py mentally over the diff — the pre-commit hook already did, but confirm no exemption-adjacent spelling); (c) settle-hook entries exist for every new capture (the structural guard is green — but confirm the entries name live capture fns, both honesty sides); (d) probe dumps walk the probe window via the free-function family; (e) the #1390 law holds on every new stem (realized axes, not request axes); (f) manifest + sidecar bijection green; (g) the breakpoint audit's table matches the corpus exactly (no silent captures added beyond the plan's gap list).
3. Code-quality mandate (verbatim from §3 of the dispatch plan): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the full gate suite yourself (AGENTS §10 via scripts/run-quality-gates.sh; the long-command discipline governs); any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, then report the URL — do NOT watch CI (the dispatcher owns the checks watch, merge-state verification, and teardown). Post the #1809 closing comment (the catalogue cells' reference) on the PR body so the dispatcher can close at merge.
7. Backlog issues: open/comment autonomously for any out-of-scope finding; list numbers.
8. Worktree: leave in place — the dispatcher owns teardown.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main.
```

## 7. Chunk 4 — analyzer geometry mode (`test/atlas-analyzer-geometry`)

- **Covers**: dispatch plan §2.5 (normative). Exact deliverables:
  1. `scripts/layout_review.py` gains `--geometry` (a goldens-dir
     flag: consume `<name>.geometry.toml` beside each PNG when
     present; absent sidecars behave as today — additive).
  2. The C1 `host-edge` classification (joins
     `C1_CLASSIFICATIONS`, `layout_review.py:288`) + the rubric
     arm in `grade_for` (`:1033-1045`): a clip candidate whose
     region intersects an element rect reaching the same edge
     classifies `host-edge` → `accept-as-legacy` with a rationale
     naming the element.
  3. New invariants G1 (target-size floor: interactive-role rows
     below 32 logical px) and G2 (space-ladder gaps: gaps between
     sibling-element rects not on `SPACE_LADDER`, `:45`) —
     sidecar-only, reported with the pixel catalogue, each with
     its invariant-tier entry in the docstring catalogue
     (`:17-28`).
  4. `--self-test` pins for the new arms (the constructed-case
     shape, `:1634-1771`).
  5. A fresh committed findings run over the grown corpus:
     `.artifacts/reports/2026-12-07-layout-atlas-findings.md` +
     `.toml` (the `--emit-md` path, `:1808-1816`) — the round's
     evidence artefact and the atlas's first full-consumption
     proof.
- **Explicit non-goals**: no threshold recalibration, no CI
  wiring, no nextest test, no pre-commit hook (advisory-first D6
  stands, `layout_review.py:5-10`); no Rust changes.
- **Acceptance**: `--self-test` green with the new pins; a
  `--geometry` run over the committed corpus exits 0 and emits
  the findings files; the G1/G2 rows and any `host-edge`
  re-grades are enumerable in the report; a run WITHOUT
  `--geometry` produces output byte-identical to the pre-chunk
  tool on the same corpus (the additive contract, pinned by a
  self-test assertion on a constructed corpus).
- **Traps**:
  - The analyzer is a Python tool with its own self-test as its
    only gate — the pre-commit shellcheck step covers scripts/*.sh
    only; Python changes ride the general lint-free review. The
    self-test IS the chunk's test suite; every new arm needs its
    constructed-case pin, both compliant → clean and violating →
    finding (the existing pins' shape).
  - The G1 floor must read *roles*, not heuristics: interactive =
    accessible_role ∈ {button, radio-button, check-box, slider,
    text-input, ...} — the same role vocabulary the driver's
    predicates use (`driver.rs:188-213`). A non-interactive row
    below 32 px is not a finding.
  - `host-edge` must not swallow real clips: the intersection
    test is against element rects that reach the edge *in the
    sidecar* — an element whose rect stops 4 px short is not a
    host-edge witness (the extent law's spirit,
    `layout_review.py:243-249`).
  - Element rects are logical px; the pixel findings are physical
    — the conversion (`logical()`, `:984-991`) already exists;
    the comparison happens in one space, stated in the code.
  - The findings report is a committed artefact: its numbers must
    be reproducible from the committed corpus + sidecars — no
    host-derived input (the determinism law the analyzer already
    carries for pixel runs).
- **Tests this chunk adds**: the self-test pins (≥6 new: G1
  compliant/violating, G2 compliant/violating, host-edge
  witnessed/not-witnessed, additive-contract identity). Touches:
  `scripts/layout_review.py`, the two report artefacts.

**Prompt 7.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 of the layout atlas ("analyzer geometry mode", branch test/atlas-analyzer-geometry) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, docs/agent_dispatch.org, then the normative origins: the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §2.5 (normative) and §7 (this chunk's section), plus scripts/layout_review.py:1-60 (the posture + catalogue) and :239-288 (the C1 classification constants) and :994-1061 (the rubric).
2. Read the seams you will extend: scripts/layout_review.py in full (the run/emit/self-test structure — plan against the real function boundaries), the committed sidecars from chunks 2-3 in tests/goldens/ (their real shape is your input contract — sample several, including an overlay cell with host chrome rows), tests/support/atlas_dump.rs (the row contract you consume).
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/src/taskboard first (nonzero exit = STOP and report), then create the worktree with git worktree add -b test/atlas-analyzer-geometry ../taskboard-WT-test-atlas-analyzer-geometry origin/main (never without -b, never on main — AGENTS §8).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-atlas-analyzer-geometry-plan.md: the --geometry flag contract (input, absence behaviour, the additive identity guarantee), the host-edge intersection rule (exact predicate, which edge, which extent), the G1 role vocabulary and floor, the G2 gap rule (sibling definition, pairing, exclusion of overlapping rects), each self-test pin's constructed case, and the report artefact's regeneration command. Resolve every open question with a recorded decision; deviations from the dispatch plan need a recorded reason.
5. Commit it as: docs(plan): atlas analyzer geometry chunk plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 7.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the layout atlas ("analyzer geometry mode").

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §2.5/§7, and the stage-1 plan in the worktree ../taskboard-WT-test-atlas-analyzer-geometry (branch test/atlas-analyzer-geometry). Recreate the worktree on that branch if missing.
2. Implement exactly per the approved plan, TDD where code is involved (the self-test IS the suite: every arm's pin lands before or with the arm). Hard rules: advisory-first posture unchanged (exit 0 on completed runs, no gate wiring anywhere); the additive contract pinned (a --geometry-less run is byte-identical to the pre-chunk tool on the same corpus); element-vs-pixel conversions in one stated space; the committed findings run is reproducible (no host input). Python: no new dependencies beyond the existing numpy/Pillow/tomllib.
3. Run the applicable gates: scripts/layout_review.py --self-test green; then the fast gate scripts/run-quality-gates.sh cargo nextest run --workspace (the corpus tests must stay green — this chunk touches no Rust, but the suite is the floor) per the long-command discipline (background + poll; flock deferral — commit landed work first, never block).
4. Bookkeeping: generate the committed findings artefacts (.artifacts/reports/2026-12-07-layout-atlas-findings.{md,toml}) via the documented --emit-md path. Do NOT close or annotate issues (the dispatcher owns closures).
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment autonomously for any out-of-scope finding; list numbers.

Report: per-gate results, the findings-run summary (per-invariant counts, host-edge re-grade count), any deviation from the plan and why.
```

**Prompt 7.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 of the layout atlas (branch test/atlas-analyzer-geometry).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §2.5/§7 (the code-quality mandate in §3 applies to you), and the stage-1 plan; then review the full branch diff (git diff main...HEAD) in ../taskboard-WT-test-atlas-analyzer-geometry.
2. Functional focus — this chunk's specific traps (from the dispatch plan §7): (a) no gate wiring appeared anywhere (grep the diff for CI/hook/nextest references to layout_review — advisory-first is binding); (b) the additive contract holds (a --geometry-less run byte-identical to the pre-chunk tool — verify the pin exists and is real); (c) host-edge cannot swallow real clips (the witness element must REACH the edge in the sidecar); (d) G1 reads roles, not heuristics; (e) one stated coordinate space for the cross-check; (f) the committed findings artefact regenerates from the committed corpus (spot-check: re-run the documented command in the worktree and diff against the committed files); (g) every new arm's self-test pin covers both the compliant and the violating case.
3. Code-quality mandate (verbatim from §3 of the dispatch plan): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the applicable gates yourself (the self-test; the fast suite via scripts/run-quality-gates.sh per the long-command discipline); any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, then report the URL — do NOT watch CI (the dispatcher owns the checks watch, merge-state verification, and teardown).
7. Backlog issues: open/comment autonomously for any out-of-scope finding; list numbers.
8. Worktree: leave in place — the dispatcher owns teardown.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main.
```

## 8. Operator questions (RULED 2026-12-12)

All three questions were answered by the operator on 2026-12-12
(see the "Operator rulings (2026-12-12)" block at the top; the
answers are also recorded in place below). No open questions
remain.

1. **Q1 — the light-palette tier**: **RULED: the committed #1437
   D7 light subset stays** the palette's atlas representation;
   Tier P's ten primary cells are not additionally captured in
   light. (The original question — light expansion +10 cells vs.
   the subset — and its recorded argument,
   `golden_visuals.rs:1145-1149`, stands as the rationale.)
2. **Q2 — the G1 target-size floor's posture**: **RULED:
   `fix-later`** — the atlas lands as measurement
   infrastructure; the sub-32px debt disposition stays #1460's
   round.
3. **Q3 — the widget catalogue's axes**: **RULED: the
   three-scale row {0.5, 1.0, 3.0}** (+2 cells over this plan's
   one-cell default; the icon probe already carries the
   icon-size edges, `icon_probe_tests.rs:364-376`). Cell counts,
   chunk 3's deliverables and stage prompts are adjusted to
   three catalogue cells.

## 9. Completion bookkeeping

- **Issues closed at merge** (the dispatcher, per chunk):
  chunk 3's merge closes **#1809** (the catalogue cell is the
  ToggleStrip coverage) and **#1411** itself (chunk 4's merge —
  the atlas complete: the closing comment cites the four PRs and
  the findings report). Chunk 2's merge closes nothing (the corpus
  growth is the deliverable); chunk 1's and chunk 4's merges close
  nothing.
- **Issues annotated, not closed**: #1839 (the stale-read
  provenance gap — chunk 2's stage 3 comments whether the
  settle-hook table satisfied the atlas's needs or the root-seam
  arm remains open); #1837 (the height-axis semantics — the
  atlas's reachable-only matrix supersedes the legacy row *for
  new cells* but the legacy rows stay; the issue stays open for
  the re-grade decision); #1462 stays closed (its sweep is the
  seed chunk 2 extends).
- **Deliberately not dispatched here** (the boundary nobody
  re-derives): the text-size-floor audit (#1462's named consumer
  of the base-scale cells — its own future round, now unblocked
  by chunk 2's cells); analyzer threshold recalibration over the
  geometry truth (#1674 owns Q1's family; any A1/A2 re-tune is
  its own evidence-first round); light-palette expansion (Q1);
  kiosk atlas cells (the rotation is journey-pinned behaviour);
  the alarm window's placement axes (#1321).
- **What opens next**: the recurring ui-ux-design review's layout
  slices can now cite exact element rects (the review template's
  §5-E measured pass upgrades from pixel segmentation to sidecar
  reads — a one-line template edit for the next rotation, not
  dispatched here); the deferred text-size-floor audit is
  unblocked.

## 10. Goldens & tests touched (the plan's own ledger)

- **New goldens**: 34 (chunk 2) + ~5 (chunk 3's surfaces) + 3
  (chunk 3's catalogue, scales {0.5, 1.0, 3.0} — the 2026-12-12
  Q3 ruling) = **~42 new PNG+sidecar cells**, each with
  a cause: the atlas's cell-matrix decision (§2.1). No existing
  golden is re-recorded by this plan; the regen protocol's
  whole-corpus re-encode law (`golden_compare.rs:232-249`) is
  untouched.
- **Existing tests touched**: none weakened. Chunk 1 extends
  `Element` (additive), adds corpus tests, and fixes two stale
  comments; the corpus's own tests
  (`the_manifest_bijects_with_the_golden_corpus`,
  `the_committed_corpus_reencodes_byte_identical`) gain the
  sidecar-aware sibling and keep their semantics.
- **Snapshots**: none (no insta snapshot changes; the inventory
  snapshots are untouched — chunk 1-3 touch no inventory member).
