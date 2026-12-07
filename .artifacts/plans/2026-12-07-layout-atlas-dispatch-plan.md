# Layout Atlas (#1411) — Design & Dispatch Plan & Agent Prompts

- **Date**: 2026-12-07
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 5 chunks of the layout atlas:
  a committed, deterministic atlas of every surface across the layout
  axes (widths 600/1000/1500, base scales, height variants), each cell
  a golden PNG **plus a machine-readable element-geometry sidecar**,
  indexed through the #1140 manifest. Testing-only infrastructure; no
  code in this commit.
- **Origin**: issue #1411 (the committed atlas; its two comments carry
  the #1462 scale-axis semantics and the 2026-11-30 triage), the
  operator decision of 2026-11-25
  (`.artifacts/reports/2026-11-25-recurring-review-agents-evaluation-report.md`
  §10 item 4), and the current-state facts recorded in §1 below (every
  fact carries a `file:line` citation read on branch
  `plan/exp-1411-layout-atlas-high` at origin/main `473eb900`).
- **Status**: **PARTIALLY READY** — chunk 1 (the geometry harness) is
  dispatchable now: its shape is independent of the open operator
  questions. Chunks 2–5 are gated on the operator's answers to **Q1
  (cell budget)** and **Q2 (sidecar gate posture)** in §2; chunk 5 is
  additionally gated on **Q3 (review-template amendment)**. No UX
  journey plan: every chunk is test infrastructure; no user-visible
  surface changes (the AGENTS §7 UX-journey mandate does not trigger).

## 1. Current state — recorded facts (all read at 473eb900)

### 1.1 The golden harness

- **Where the goldens live**:
  `crates/taskboard-ui-slint/tests/goldens/` — 79 committed PNGs +
  `manifest.toml` (3.8 MB total on disk). The golden tier's tests are
  members of the merged journey binary
  (`crates/taskboard-ui-slint/tests/journey_suites.rs:60-61` declares
  `golden_visuals`; the binary runs with `headless_renderer: true`,
  `journey_suites.rs:22`).
- **Axes enumeration**: `golden_visuals.rs:63-67` — `BREAKPOINTS =
  [600, 1000, 1500]`, `SCALES = [0.5, 3.0]`, `HEIGHT = 900` (board +
  today matrices); the #1462 base-scale sweep `BASE_SCALES = [1.5,
  2.0]` at width 1000 (`golden_visuals.rs:328-330`); the task-view
  scale×height matrix `TASK_VIEW_SCALES = [0.5, 1.5, 3.0]` ×
  `TASK_VIEW_HEIGHTS = [900, 500]` at fixed width 1000
  (`golden_visuals.rs:930-936`).
- **Regen convention**: `TASKBOARD_REGEN_GOLDENS=1 cargo nextest run
  -p taskboard-ui-slint --test journey_suites` rewrites the PNGs and
  **fails afterwards** (`assert_regen_marker`,
  `golden_visuals.rs:86-97`) so a regen run can never be mistaken for
  a pass. CI never sets the variable; the PR's PNG diff is the review
  artefact (`golden_visuals.rs:36-46`).
- **Manifest (#1140)**: `tests/goldens/manifest.toml` — one
  `[[golden]]` entry per PNG, upserted by the regen pass
  (`support/golden_manifest.rs:205-229`, `record` with a
  `manifest.toml.lock` create-new spin lock). Verified against the
  file set by `the_manifest_bijects_with_the_golden_corpus`
  (`golden_visuals.rs:292-314`): bijective PNG ⇄ entry, axes match the
  decoded dimensions. The corpus re-encode test
  (`the_committed_corpus_reencodes_byte_identical`,
  `golden_visuals.rs:266-289`) pins the G1 deterministic PNG encoder
  (`support/golden_compare.rs:231-249`); an encoder-graph version bump
  forces a whole-corpus regen commit.
- **Comparison budgets**: `support/golden_compare.rs:58,64` —
  `MAX_CELL_DIFF = 8` and `MAX_CHROMA_CELL_DIFF = 8` (of 255), on a
  scale-aware box-averaged cell grid (`CELL_TARGET_PX = 24`,
  `MIN_GRID = 8`, `golden_compare.rs:50-52`). The corpus is
  byte-deterministic on this host; CI runners measure up to 3
  cross-machine luma levels (`golden_compare.rs:36-41`) — 8 stands.
  Budgets are never tuned per golden and never widened to admit a
  failure (`golden_compare.rs:44-47`).
- **Axis semantics (#1462, recorded)**: the manifest's hand-maintained
  header (`tests/goldens/manifest.toml:7-25`) and the sweep comment
  (`golden_visuals.rs:316-330`): `scale` is the app's OWN base-scale
  (`[ui] scale` → `Theme.base-scale`); the testing platform's scale
  factor is 1, so PNG px are physical px; the design-logical window a
  capture exercises is `width/scale × height/scale`. The 3.0 row
  (logical 200/333/500) samples sub-minimum, unreachable windows — the
  analyzer re-grades their clip findings as fixture noise. The
  1.5/2.0 cells are the base-scale sweep at reachable widths. **No new
  3.0-width cells** are added by the atlas (decision D6).
- **Current coverage gaps** (from the manifest, all 79 entries
  enumerated): the populated board and today views have NO 1.0-scale
  row at all (only 0.5/1.5/2.0/3.0); task detail has no width axis
  (height×scale only, width pinned 1000); stack view, habit-history
  view, and the export dialog have zero goldens; the notification
  surface exists only at 3.0. This is exactly the "15 of 18 surfaces
  have a single image" shape the issue's Why section cites.

### 1.2 The driver's element-geometry API (exists — no new backend work)

- `tests/support/driver.rs` — the churn-isolation seam, the only file
  naming `i_slint_backend_testing` (`driver.rs:3-6`):
  - `set_window_size` (`driver.rs:333-340`) sets the window in
    logical px (platform scale factor 1 → also physical) and pumps
    the mock clock so the breakpoint width-push handler lands — this
    drives `Responsive.current-breakpoint`.
  - `Element::size()` (`driver.rs:166-168`) and
    `Element::absolute_position()` (`driver.rs:180-182`) return
    logical geometry in window space.
  - `find_by_label` / `find_all_by_label` (`driver.rs:351-380`) and
    `find_all_by_id` (`driver.rs:358-373`) enumerate elements; the
    latter dedupes traversal duplicates by geometry identity
    (`dedupe_instances`, `driver.rs:462-478`).
  - `snapshot()` (`driver.rs:342-349`) renders via the software
    renderer; `run(options, job)` (`driver.rs:548+`) owns the
    process-global one-platform dispatch (jobs serialize onto the
    driver thread).
- **Known defect found while reading (filed as #1838)**:
  `find_all_by_id` (`driver.rs:361-363`) chains
  `.match_descendants()` after `ElementQuery::from_root`, which
  already pushes a descendants instruction
  (`i-slint-backend-testing-1.18.1/search_api.rs:235-237,416-421`) —
  the redundant instruction multiplies ancestor-path visits and is
  why `dedupe_instances` exists. Chunk 1 fixes it.
- **Backend enumeration semantics** (pinned `i-slint-backend-testing
  = "1.18.1"`, `docs/testing_strategy.org` §7 pin discipline;
  `tests/pin_guard.rs` asserts the pin): `ElementQuery::from_root`
  traverses every visible element of the component tree including
  attached popups, **skipping invisible items**
  (`search_api.rs:374-377`) — so a tree walk at a settled frame
  enumerates exactly what renders. `ElementHandle` exposes `id()`
  (qualified `Component::name`), `type_name()`, `accessible_role()`,
  `accessible_label()`, `accessible_description()`,
  `accessible_checked()`, `accessible_enabled()`, `size()`,
  `absolute_position()` (`search_api.rs:505-902`). Element debug info
  is compiled in by `build.rs` (`build.rs:226-233`,
  `.with_debug_info(true)`) — the traversal is silent-free only
  because of this.
- **Repeater/virtualisation law**: element queries **stale-read on
  freshly materialized repeater subtrees** (`driver.rs:454-461`, the
  #1023 law); the today sections' geometry tests read the
  `TodayClipFacts` root seam instead of element queries, and the
  capture settle loop polls the facts tuple to quiescence
  (`settle_today_facts`, `golden_visuals.rs:165-185`, the #1336
  fix). The atlas inherits both: dumps are taken after the same
  settle, and today-family cells additionally record the clip-facts
  tuple in the sidecar header.
- **Stale comments the issue names**:
  `tests/journeys/usability_components.rs:7` and `:420` still claim
  "no element-geometry API exists on the testing backend (plan
  §1.7)" — false since the geometry API landed. Chunk 1 rewrites both
  comment blocks.

### 1.3 The capture discipline (what makes a cell deterministic)

`capture_golden` (`golden_visuals.rs:188-253`) is the shared
capture: mount with `UiSettings.clock = Some(fixture::PINNED_NOW)`
(frozen render clock, `golden_visuals.rs:126-136`), run the
capture-specific frame steps, `advance_time(0)` to instantiate
conditionals, `set_window_size(width, HEIGHT)`, settle the today
facts, assert the **renderer-presence contract** (snapshot dims ==
window dims, `golden_visuals.rs:229-235`), then regen-or-compare.
The fixture constructors are ASCII-only and pinned to `PINNED_NOW`
(`tests/support/fixture.rs:543,558,648,948`; the ASCII law,
`fixture.rs:8-9`); `pin_utc_zone()` (`golden_visuals.rs:75-77`)
freezes the process zone. The sidecar inherits all of it: geometry is
computed by the same deterministic layout + bundled fonts
(`golden_visuals.rs:24-26`), so it is deterministic by construction.

### 1.4 The consumers the atlas feeds

- **The offline analyzer** `scripts/layout_review.py` (advisory-only,
  #1313): reads `manifest.toml` (`layout_review.py:293-298`), runs
  pixel invariants A1/A2/T1/M1/C1/Q1/I1 over each PNG, grades per
  `grade_for` (`layout_review.py:1010-1061`), self-tested by
  `layout_review.py --self-test`. **Known defect found while reading
  (filed as #1836)**: `design_logical_width`
  (`layout_review.py:994-1007`) parses the FILENAME's trailing number
  as the width — for the `task-view-<scale>-<height>` family the
  trailing number is the height (`golden_visuals.rs:938-943`), so
  `task-view-1.5-500` grades as a sub-minimum logical width (500/1.5
  = 333 < 480) and real clips on reachable windows are silently
  downgraded to accept-as-legacy. Chunk 5 fixes it by reading the
  manifest's `axes.width` directly.
- **The recurring design review**
  (`.artifacts/templates/reviews/ui-ux-design-review.md`): §5.A's
  coverage preflight tabulates every surface state against the layout
  axes marking cells `seen`/`single`/`missing` — today it can judge
  alignment/spacing/size only where an image exists and only at pixel
  precision; the atlas gives it a complete cell index plus exact
  geometry.

### 1.5 Build/CI mechanics that constrain the chunks

- New files under `tests/` invalidate `build.rs` wholesale — it
  watches the `tests/` directory recursively
  (`build.rs:209-213`, the #1781 cost) and recompiles the app window
  + ~70 probes. Each chunk that adds files pays ONE such recompile
  cycle; the chunk should land its files in few commits, not dribble
  edits.
- New `tests/<stem>.slint` probe files are auto-discovered
  (`build.rs:43-48,70-91`) — no build.rs edit; a probe must not set
  explicit `width:`/`height:` when it hosts constraint measurement
  (`docs/ui_testing_instrumentation.org` §1 Tier 2, step 5); a
  fixed-canvas specimen sheet may set them.
- The pre-commit hook runs fmt + slint-token lint + clippy through
  the memory gate (`.githooks/pre-commit`); docs-only commits admit
  via `--preflight` (`.githooks/pre-commit:59-64`).
- `the_manifest_bijects_with_the_golden_corpus` and the re-encode
  test both scan `tests/goldens/` **non-recursively for `*.png`**
  (`golden_visuals.rs:270-273,296-299`) — a `geometry/` subdirectory
  of sidecars is invisible to both and needs its own bijection test
  (chunk 2 adds it).

## 2. Decisions & operator questions

### 2.1 Decisions recorded here (binding; deviations need a recorded reason)

- **D1 — Corpus layering (disjoint, no churn)**: the atlas is a NEW
  set of cells; each atlas cell is golden PNG + geometry sidecar from
  its first commit. The existing 79 goldens are **not** touched, not
  re-captured, and gain no sidecars in this round (the analyzer keeps
  pixel classes for them). Backfilling sidecars for high-value
  existing cells is a follow-up wave (§7 bookkeeping). Rationale:
  touching 55 passing golden tests to add a dump step is churn with
  regression risk on the byte-deterministic corpus; disjoint cells
  keep every chunk surgical.
- **D2 — Sidecar home and format**: one sidecar per atlas cell at
  `tests/goldens/geometry/<stem>.toml` (a subdirectory keeps the PR
  diff PNG-scannable; both structural corpus tests scan `*.png`
  non-recursively — §1.5). Format: TOML, harness-generated, one
  header table (`window = { width, height, scale }`, plus
  `today_clip_facts` on today-family cells) and `[[element]]` rows:
  `role`, `label`, optional `id` (qualified), `type`, and the logical
  rect `x, y, w, h` (f32, fixed 2-decimal rendering, parsed back and
  compared exactly). TOML matches the house's manifest/findings
  conventions and `toml_edit` is already a dev-dependency
  (`crates/taskboard-ui-slint/Cargo.toml:62`).
- **D3 — Element population rule**: at the settled frame, the dump
  walks the whole visible tree and records every element whose
  `accessible_label()` OR qualified `id()` is `Some` (the issue's
  rule), carrying role, label, id, type name, and the logical rect.
  Traversal duplicates are collapsed by the existing geometry-key
  dedupe (`driver.rs:462-478`). Invisible items never appear (the
  backend skips them, §1.2); un-materialized virtualised rows never
  appear — today-family cells carry the `TodayClipFacts` tuple in
  the header instead, and the manifest `state` note names the fixture
  rows so a reviewer can interpret counts.
- **D4 — Sidecar comparison is part of the cell's compare**: a cell's
  test compares PNG (existing budgets) AND sidecar (exact structural
  compare after parse; a drift fails with a regenerate message). On
  regen, PNG + sidecar + manifest upsert are written as one unit
  under the existing `manifest.toml.lock` (one capture, one lock).
  This is the *gate* posture — see Q2 for the operator confirmation.
- **D5 — Cell tiers** (the concrete catalogue; "full" variant,
  ~30 cells — the lean variant Q1 trades down to ~18):
  - **Tier A — primary views, fill the missing reachable rows**
    (~10 cells): board 1.0×{600,1000,1500} (the populated board has
    NO 1.0 row — §1.1), today (overdue) 1.0×{600,1000,1500},
    task-view 1.0 width row {600,1000,1500} at height 900 plus the
    height variant `task-view-1.0` at 1000×500. All reachable
    (design-logical = width/1.0 ≥ 480).
  - **Tier B — secondary views, sampled** (~6): settings-0.5-1000,
    review-ledger-0.5-1000, plan-next-day-0.5-1000 (each family's
    one 0.5 axis cell), stack-1.0-1000 and habit-history-1.0-1000
    (**first-ever goldens** for both surfaces), review-walk is
    already width-covered (no new cell).
  - **Tier C — overlays, sampled** (~10): a 0.5-1000 axis cell per
    reflow-critical overlay family missing it (capture-overlay,
    search-palette, action-menu, labels-overlay, recur-editor-modal,
    due-editor-datepicker, track-entries, focus-overlay), plus
    notification-1.0-1000 (the surface's first non-3.0 cell) and
    export-dialog-1.0-1000 (**first-ever golden**).
  - **Tier D — the widget catalogue** (~4): a new fixed-canvas probe
    `tests/atlas_catalogue_probe.slint` mounting the widget ladder
    (text/icon buttons, fields, chips, strips, rows, badges, status
    dots, toggle/segmented, slider, stat bars, kbd hint, tooltip)
    captured at scale {0.5, 1.0, 2.0, 3.0} at its content size — a
    specimen sheet, not an interactive window, so the sub-minimum
    law does not apply (it makes no interactive-minimum claim).
    This also retires #1809's ToggleStrip coverage gap.
  - **Naming**: `<surface>-<scale>-<width>` per the corpus
    convention; the task-view family's historical suffix semantics
    flip (its suffix is the height, `golden_visuals.rs:938-943`), so
    atlas task-view width cells carry an explicit `w` tag
    (`task-view-1.0-w600`) — disambiguation documented in the atlas
    module header and a manifest-header note (the manifest axes
    remain the truth; #1390's rendered-width law applies where a
    surface clamps its own width, as the alarm window already does,
    `golden_visuals.rs:2651-2672`).
- **D6 — No new 3.0-width cells for interactive surfaces**: the 3.0
  row samples sub-minimum design-logical windows (#1462) whose
  findings are fixture noise; the atlas adds no new such cells (the
  existing ones stay; Tier D's fixed-canvas catalogue is the only
  3.0 addition). New scale cells ride 1.0 (missing rows) and 0.5
  (sampled axis) — both always reachable.
- **D7 — Atlas tests join the existing binary**: new test files are
  members of `journey_suites.rs` (one `#[path]` declaration each, 6
  lines) — zero new test binaries (the issue's "one atlas binary"
  cost law; linking is the workspace's dominant compile cost).
  nextest's process-per-test model makes wall time scale with cell
  count regardless of grouping.
- **D8 — Atlas test names all start `the_atlas_`** for nextest
  filterability; the regen spelling is
  `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run
  -p taskboard-ui-slint --test journey_suites -E 'test(the_atlas_)'`
  (fails afterwards per the regen protocol).
- **D9 — Analyzer consumption (chunk 5)**: where a sidecar exists,
  the geometry-derived facts REPLACE the pixel-estimated A1/A2/M1
  findings for that golden (exact ladder/grid checks over rects
  instead of pixel projections); C1/T1/Q1/I1 stay pixel-based; the
  findings schema gains a `source = "geometry"|"pixels"` field.
  `layout_review.py --self-test` pins both the new geometry path and
  the #1836 manifest-axes fix. The findings.toml consumers (the
  recurring review runs) read additively — a new field, no removal.
- **D10 — Issue hygiene**: #1838 is fixed in chunk 1, #1836 in
  chunk 5, #1809 (ToggleStrip) is retired by Tier D; the dispatcher
  closes each at its chunk's merge. #1797 (focus-overlay pixel
  budget pressure) is out of scope — the atlas adds a 0.5 cell to
  that family but does not touch the existing 1.0 golden or its
  budget.

### 2.2 Operator questions (numbered; chunks 2–5 wait on Q1/Q2)

1. **Q1 — Cell budget (cost)**: dispatch the **full** catalogue
   (~30 new cells: §2.1 D5) or the **lean** one (~18: Tier A's ten
   1.0-row cells, the three first-ever goldens (stack, habit-history,
   export), notification-1.0-1000, and Tier D at 1.0 only)? Cost
   delta: ~12 extra cells ≈ +1.5 MB committed PNGs and one extra
   mount+render per cell per CI run, in exchange for the 0.5-scale
   overlay row and the catalogue's scale extremes. **Recommended:
   full** — the atlas exists to answer layout questions across the
   axes; the lean set leaves the overlay 0.5 row (where the analyzer's
   2-px physical-quantization floor bites hardest, `layout_review.py:91-94`)
   uncovered.
2. **Q2 — Sidecar gate posture (workflow cost)**: confirm the atlas
   cells **gate in CI** — geometry drift fails the cell and the fix
   is a reviewed regen commit, exactly like pixel goldens today
   (decision D4). Geometry compare is stricter than pixels for
   layout questions (a 1 px shift invisible to the 8/255 cell budget
   trips geometry), so intentional layout tweaks will fail atlas
   cells *more often* than pixel cells — that is the feature, but it
   is a standing workflow cost on every layout-touching PR. The
   alternative is review-only cells (no compare): zero workflow cost,
   but the atlas rots precisely when a review needs it, and
   review-only committed artefacts have no force keeping them
   current. **Recommended: gate** (D4 as written).
3. **Q3 — Recurring-review template amendment (process)**: may chunk
   5 amend `.artifacts/templates/reviews/ui-ux-design-review.md`
   §5.A to read the atlas manifest + geometry sidecars as the
   preflight's exact-geometry source (a small method note naming the
   sidecar path)? The template is executed in place by the
   unattended runs; the dispatcher coordinates the edit with the
   queue (never edit while a run is queued — the template's own
   header rule). **Recommended: amend**, as part of chunk 5's docs.

## 3. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | §1.2, §1.3, D2/D3, D10 (#1838) | `test/atlas-geometry-harness` | `tests/support/geometry_dump.rs` (typed dump model, TOML writer/reader, structural compare), `driver.rs` dump walk + the #1838 redundant-instruction fix, the two stale comments (`usability_components.rs:7,420`). Non-goals: no new goldens, no atlas test module, no manifest changes | n/a — no surface delta (no UX plan in origin) | M |
| 2 | §1.1, D5 Tier A, D8, §2.1 D4 | `test/atlas-primary-view-cells` | `tests/journeys/layout_atlas.rs` member skeleton + the cell-table types; Tier A cells (board/today 1.0 rows, task-view 1.0 width row + height variant) with PNG+sidecar+manifest; the sidecar⇄PNG⇄manifest bijection test; the manifest header's atlas note | n/a — no surface delta | M |
| 3 | D5 Tier B | `test/atlas-secondary-view-cells` | settings/review-ledger/plan-next-day 0.5 cells; first-ever stack-view and habit-history goldens; fixture staging for both | n/a — no surface delta | M |
| 4 | D5 Tiers C+D | `test/atlas-overlay-catalogue-cells` | the eight overlay 0.5 cells, notification-1.0-1000, export-dialog first golden, the `atlas_catalogue_probe.slint` + its four scale cells (#1809 retired here) | n/a — no surface delta | L |
| 5 | §1.4, D9, Q3 | `test/atlas-analyzer-integration` | `layout_review.py`: sidecar-aware geometry findings + `source` field + the #1836 manifest-axes fix; `--self-test` pins for both; docs (testing_strategy.org §7 Tier 3, ui_testing_instrumentation.org, review template per Q3); #1411 closure note | n/a — no surface delta | M |

**Dependency graph**: strictly serial 1 → 2 → 3 → 4 → 5. Chunk 1 is
the vocabulary every later chunk uses (dump model, compare, regen
unit). Chunks 2–4 all append cells to the same atlas module, the same
`tests/goldens/` tree and the same `manifest.toml` (the regen upsert
appends in capture order), so parallel branches would fight over the
manifest and the atlas file — serial only. Chunk 5 consumes the
committed sidecars of chunks 2–4. Default dispatch order: 1, 2, 3, 4,
5, each after the previous PR merges.

**Dispatch mechanics**: one agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); independent chunks may run
concurrently as separate sessions (here: none are independent);
never two agents share a worktree. Every chunk works in
`../taskboard-WT-<branch>` next to the project root
(`/home/viktoria/nextcloud/viktoria/programming/taskboard`, AGENTS
§8), branched off the then-current `main`, no PR ever stacked.
**Branch names are never reused after their PR lands** (AGENTS §8,
issue #415): a resume/second round of a chunk works on
`<branch>-v2` (or re-branches off the fetched `origin/main`), never
on the landed branch — the doctor treats any worktree whose `HEAD`
is fully contained in `origin/main` as disposable. Create worktrees
with `git worktree add -b <branch> ../taskboard-WT-<branch>
origin/main` (explicit fetched start point — never `git worktree
add <path> main`). Disk hygiene (AGENTS §8 worktree lifecycle): any
agent creating or recreating a worktree runs
`scripts/worktree-doctor.sh` from the main checkout first — nonzero
exit (free disk below the floor) stops the chunk; the dispatcher
performs teardown after the PR is green and `mergeStateStatus
CLEAN` (stage 3's scope ends at PR-open).

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage —
added 2026-11-16 from the framework rollout; full law:
`docs/agent_dispatch.org`)*: a subagent is killed after ~600s without
observable activity, so long silent commands kill working agents.

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work between
   polls if needed). The dispatcher runs the full AGENTS §10 suite in
   its own session between stage 2's landing and stage 3's ship; CI's
   Code Coverage check runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, pushes, opens the PR, and reports — it does NOT
   watch CI. The dispatcher owns `gh pr checks --watch`, the
   `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
   closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   *Flock deferral (#879)*: when the gate lock is contended and no
   other useful work remains, never block — commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage;
   the dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage N+1,
   the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable). A stalled
   or quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law (concurrency cap + memory gate)*: at most **3
   concurrent work-performing agents per box**, staggered ≥3 minutes
   apart (cold pre-commit build peaks must not align); the
   **dispatcher's full §10 suite counts as ONE slot toward the ≤3
   cap** (agents + suite runs ≤ 3 total; `run-quality-gates.sh`'s
   flock still serializes suites; the memory gate still guards every
   agent build) — the suite is the heaviest single slot on the box, so
   stagger it ≥3 minutes from any agent start like any other slot. The
   strict **zero-agent free window is reserved for when
   `memory-gate.sh --status` shows pressure** (MemAvailable below the
   floor — the always-on free-window framing was the 2026-11-17 OOM
   report's belt-and-braces rule, demoted to pressure-triggered by
   #1063). Bench/measurement worktrees live outside the
   `taskboard-WT-*` glob. Docs-only stages count toward the cap (their
   commits trigger hook builds). Any real build (>~1 min) and the
   pre-commit hook's clippy step route through `scripts/memory-gate.sh`
   (cross-worktree flock + `MemAvailable` floor, bounded wait,
   `--status`); the full §10 suite keeps
   `scripts/run-quality-gates.sh`. *Two-mode routing*: builds and
   the hook's clippy step route gated-hold; self-capped long runs
   (mutants/miri-style — own job cap + wall-clock cap) route
   `memory-gate.sh --preflight` only; never hold the gate lock across a
   multi-hour run. Gate deferral follows item 3.
   Evidence: the 2026-11-17 global OOM
   (`.artifacts/reports/2026-11-17-oom-incident-concurrency-learning-report.md`);
   full law: `docs/agent_dispatch.org` §2.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

1. **Stage 1 — planning agent**: creates the worktree
   `../taskboard-WT-<branch>` on a new branch off the current
   `main`, writes the TDD-first plan at
   `.artifacts/plans/<today>-<topic>-plan.md` in the house `[Plan]`
   style, resolving every open question with a recorded decision,
   commits it (`docs(plan): …`). No implementation, no push. Origin
   sections marked normative are binding; deviations need a recorded
   reason. Stage 1 runs no cargo commands — every fact comes from
   reading; the pre-commit hook's clippy step routes through the
   memory gate automatically.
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
   apply (fast gate per the discipline above), implements fixes for
   every finding on the branch (amend/reword, never duplicate-subject
   fixups). **Its scope ends at PR-open**: push the branch, open the
   PR to `main` with `gh`, and report the URL — the *dispatcher*
   owns `gh pr checks --watch`, the `mergeStateStatus CLEAN`
   verification (`BEHIND`/`DIRTY` ⇒ rebase, push
   `--force-with-lease`, repeat), **the teardown** — from the project
   root, `git -C /home/viktoria/nextcloud/viktoria/programming/taskboard
   worktree remove --force ../taskboard-WT-<branch>` (absolute anchor
   per AGENTS §8; confirm via `git worktree list`) — and at-merge
   issue closures. The handoff contract remains "PR open + checks
   green + merge state `CLEAN` + worktree removed" so the user's
   merge needs no additional rebase and the chunk leaves no 36–55G
   of build output behind. Reports a verdict. Never merges; never
   touches `main` (`main` is branch-protected — merges happen on
   GitHub by the user, after the required checks pass).

**Code-quality mandate** (stage 3, every chunk — implementation
chunks): beyond functional review, evaluate (a) code quality:
naming, comment discipline (comments state constraints, not
narration), idiomatic use of the approved stack, no dead code or
speculative generality, test quality per AGENTS §5; (b) the Single
Responsibility Principle: the crate-role boundaries of AGENTS §2 are
the SRP line — a boundary violation is an SRP violation; (c) a single
level of abstraction per function body: a function either
orchestrates named operations or works in primitive data, never
mixes. Findings are fixed on the branch like any other finding.

## 4. Chunk 1 — the geometry harness (`test/atlas-geometry-harness`)

- **Covers**: dispatch plan §1.2 (the driver API facts — normative),
  §1.3 (the capture discipline the dump must ride), decisions D2
  (sidecar home/format), D3 (population rule), D10's #1838 fix, and
  the stale-comment rewrites at
  `crates/taskboard-ui-slint/tests/journeys/usability_components.rs:7`
  and `:420`. Explicit non-goals: no new goldens or atlas cells, no
  `layout_atlas.rs` module, no manifest schema change, no analyzer
  work, no changes to `capture_golden`'s pixel path (additive only —
  the existing 79-golden corpus and its 55 tests must not move).
- **Acceptance**: `tests/support/geometry_dump.rs` exists with the
  typed dump model, the TOML writer/reader (round-trip pinned), and
  the structural compare (typed, no text assertions); `driver.rs`
  exposes the settled-frame dump walk (label-or-id population, D3)
  and `find_all_by_id` no longer chains the redundant
  `.match_descendants()` (#1838) with `dedupe_instances` retained;
  the two stale comment blocks state the geometry API exists; the
  new unit tests (named in the stage-1 plan; minimum catalogue:
  round-trip identity, compare fails on a moved rect, compare
  passes on identical dumps, population rule includes a label-less
  element that has a qualified id and excludes bare containers
  with neither) all pass; every existing test in
  `journey_suites`/`probe_pixel`/`structural` still passes
  unmodified; `git diff` shows zero PNG changes.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the layout-atlas dispatch ("the geometry harness", branch test/atlas-geometry-harness) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard.

1. Read AGENTS.md, docs/agent_dispatch.org, then the normative origins: the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1 (current state — every fact there carries a file:line citation), §2.1 decisions D2/D3/D10, and §4.
2. Read the seams you will extend: crates/taskboard-ui-slint/tests/support/driver.rs (the Element surface at lines 145-230; find_all_by_id at 358-373 — the #1838 redundant .match_descendants(); dedupe_instances at 462-478), tests/support/golden_manifest.rs (the lock discipline at 205-229 — your sidecar writer reuses the same lock in chunk 2, so keep the module boundary clean), tests/support/golden_compare.rs (the Rgba8Image currency and the matches() verdict shape — mirror its error style), tests/journeys/usability_components.rs:1-30 and 405-436 (the stale comments to rewrite), and the pinned backend's query API at ~/.cargo/registry/src/*/i-slint-backend-testing-1.18.1/search_api.rs (from_root traversal, ElementHandle id/label/role/size/absolute_position).
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/nextcloud/viktoria/programming/taskboard first (nonzero exit = free disk below the floor: STOP and report instead of planning), then create the worktree with git worktree add -b test/atlas-geometry-harness ../taskboard-WT-test-atlas-geometry-harness origin/main (never without -b and never on main — AGENTS §8).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-atlas-geometry-harness-plan.md: (a) the GeometryDump typed model (header fields, element row fields, exact field names and types — D2 fixes TOML, subdirectory tests/goldens/geometry/, f32 fixed 2-decimal rendering); (b) the driver dump-walk design (population rule D3: accessible_label() OR qualified id() is Some; traversal-duplicate collapse via the existing dedupe; taken only after the capture settle); (c) the structural compare contract (typed, exact after parse; the failure message names the regenerate path); (d) the #1838 fix (remove the redundant .match_descendants(), keep dedupe_instances, state why dedupe stays); (e) the full new-test catalogue with names and assertions; (f) the two stale-comment rewrites. Resolve every open question with a recorded decision; deviations from the dispatch plan need a recorded reason. Remember AGENTS §5: no text assertions (fixture labels are addresses, never asserted text), no sleeps (mock clock only), deterministic by construction.
5. Commit it as: docs(plan): atlas geometry-harness chunk plan. Do not implement; do not push. Stage 1 runs no cargo commands — every fact comes from reading; the pre-commit hook's clippy step routes through the memory gate automatically.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the layout-atlas dispatch ("the geometry harness").

LONG-COMMAND DISCIPLINE (binding, docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity — long silent commands kill working agents. The coverage trio never runs inside a subagent: your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + short polls, useful work between polls; commit all landed work BEFORE any wait). Any command expected over ~5 minutes runs backgrounded. When the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate. Every cargo invocation routes through scripts/memory-gate.sh. No push, no PR.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1/§2.1/§4, and the stage-1 plan (.artifacts/plans/*atlas-geometry-harness*-plan.md) in the worktree ../taskboard-WT-test-atlas-geometry-harness (branch test/atlas-geometry-harness). Recreate the worktree on that branch if missing (scripts/worktree-doctor.sh from the project root first; git worktree add -b test/atlas-geometry-harness ../taskboard-WT-test-atlas-geometry-harness origin/main).
2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene). Hard rules: new .rs files carry // SPDX-License-Identifier: AGPL-3.0-only; no sleeps (mock clock only); no text assertions (labels are addresses — the dump STORES them as data, tests assert structure/geometry); the pixel path of capture_golden and the committed goldens must not move (zero PNG diff); the #1838 fix is behavior-neutral for every existing find_all_by_id consumer (dedupe_instances stays); geometry floats render fixed 2-decimal and compare exactly after parse.
3. Run the fast gate: scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per the discipline above). Also run the focused new tests first during development via scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites <filter>.
4. Bookkeeping: none (no docs/census rows — chunk 5 owns docs). Do NOT touch the backlog issues' closure — the dispatcher owns at-merge closures.
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the layout-atlas dispatch (branch test/atlas-geometry-harness).

LONG-COMMAND DISCIPLINE (binding, docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; commit landed work before any wait; flock deferral — never block on a held lock). Your scope ENDS at PR-open: the dispatcher owns gh pr checks --watch, merge-state verification, teardown, and at-merge issue closures. Every cargo invocation routes through scripts/memory-gate.sh. Never merge; never touch main.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1/§2.1/§4 (the code-quality mandate in §3 applies to you), and the stage-1 plan; then review the full branch diff (git diff main...HEAD) in ../taskboard-WT-test-atlas-geometry-harness after rebasing onto origin/main (git fetch origin --prune; rebase, drop already-merged duplicates; push --force-with-lease if rewritten).
2. Functional focus — chunk-specific traps: (a) ZERO changes under tests/goldens/ (the diff must not touch any PNG or manifest.toml — verify with git diff --stat); (b) the #1838 fix removes exactly the redundant .match_descendants() in SlintDriver::find_all_by_id and nothing else — dedupe_instances survives, and every existing find_all_by_id consumer (grep it) is untouched; (c) the compare is typed and exact after parse — no float epsilon slop, no prose matching (AGENTS §5: no text assertions); (d) the dump walk documents the settle precondition (it must never be called before advance_time(0)/settle — the #1023 stale-read law, driver.rs:454-461); (e) the stale comments at usability_components.rs:7 and :420 now state the geometry API exists and cite the harness module; (f) the new tests follow the named catalogue in the stage-1 plan and none was weakened or dropped.
3. Code-quality mandate (verbatim from §3): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding (amend/reword — no duplicate-subject fixups).
4. Re-run the fast gate yourself (run-quality-gates.sh cargo nextest run --workspace); any failure is a finding.
5. Fix every issue directly on the branch.
6. Ship: push the branch, open the PR to main with gh (Refs #1411, Fixes-notation NOT used — the dispatcher closes issues at merge; mention #1838 in the body as fixed-by), then report the URL. Never merge; never touch main.
7. Backlog issues: open/comment autonomously; list numbers.
8. Do NOT remove the worktree — the dispatcher tears down after checks are green (report the worktree path so the dispatcher can).

Report: verdict, findings (functional + mandate), what you fixed, PR URL.
```

## 5. Chunk 2 — primary-view cells (`test/atlas-primary-view-cells`)

- **Covers**: dispatch plan §1.1 (coverage gaps — normative), D1
  (disjoint corpus), D4 (PNG+sidecar+manifest one unit under the
  lock), D5 Tier A (the ~10 primary cells), D6 (no new 3.0 cells),
  D7 (journey_suites member), D8 (naming + regen spelling). Explicit
  non-goals: no secondary/overlay/catalogue cells (chunks 3–4), no
  analyzer work, no changes to the existing 55 golden tests or their
  PNGs, no sidecars for existing goldens (D1).
- **Acceptance**: `tests/journeys/layout_atlas.rs` exists as a
  declared member of `journey_suites.rs` and owns the atlas cell
  table; Tier A cells committed as PNG + `tests/goldens/geometry/
  <stem>.toml` + manifest entries, captured through the shared
  capture discipline (frozen clock, pinned fixtures, settle,
  renderer-presence assertion); new tests (all `the_atlas_`-prefixed)
  cover each cell family plus
  `the_geometry_sidecars_biject_with_the_golden_corpus` (sidecar ⇄
  atlas-PNG stem bijection + window axes matching the manifest
  entry); the manifest header carries the atlas note (D5 naming,
  `w`-tag disambiguation); regen spelling per D8 fails-afterwards;
  existing corpus tests green and untouched; PNG count grows by
  exactly the Tier A cells.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the layout-atlas dispatch ("primary-view cells", branch test/atlas-primary-view-cells) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard.

PRECONDITION: chunk 1's PR is merged (git fetch origin --prune; verify tests/support/geometry_dump.rs is on origin/main) AND the operator answered Q1/Q2 with the full catalogue and the gate posture (the dispatch plan §2.2). If the operator chose lean, dispatch-plan §2.1 D5's Tier C/D lists govern instead — read the operator's ruling comment on issue #1411 and record it. If not satisfied, STOP and report instead of planning.

1. Read AGENTS.md, docs/agent_dispatch.org, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1/§2/§5 (normative: D1, D4, D5 Tier A, D6, D7, D8), and issue #1411's comments (the #1462 axis semantics).
2. Read the seams you will extend: crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs (capture_golden 188-253, the sweep test 316-392, the task-view matrix 930-1013 — the walk idiom NavFocusBoard/NavFirstItem/TaskEdit at 997-1001), tests/support/golden_manifest.rs (record/lock 205-229; parse/verify 92-200), tests/support/geometry_dump.rs (chunk 1's deliverable — the dump walk and the sidecar writer you will call), tests/support/fixture.rs (golden_state_enriched_at 648, today_overdue_enriched_at 948, PINNED_NOW 543), and tests/goldens/manifest.toml (the header 1-25 and the existing board/today/task-view entries your cells complement).
3. Run scripts/worktree-doctor.sh from the project root first (nonzero exit = STOP and report), then create the worktree with git worktree add -b test/atlas-primary-view-cells ../taskboard-WT-test-atlas-primary-view-cells origin/main.
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-atlas-primary-view-cells-plan.md: (a) the atlas module skeleton (journey_suites.rs member, the cell-table type: surface, fixture constructor, frame steps, axes, state note); (b) the exact Tier A cell list with names and axes — board-1.0-{600,1000,1500}, today-1.0-{600,1000,1500}, task-view-1.0-w{600,1000,1500} (height 900) + task-view-1.0-w1000-h500, per dispatch D5, using the #1390 law if a surface clamps; (c) per-cell capture recipes (which fixture, which frame steps — board/today need no escape steps beyond the existing tests' patterns; task-view walks NavFocusBoard → NavFirstItem → TaskEdit); (d) the sidecar capture unit (PNG + geometry + manifest record under the manifest lock — chunk 1's writer, wrapped so one regen writes all three); (e) the new-test catalogue (all names the_atlas_-prefixed) including the_atlas_geometry_sidecars_biject_with_the_golden_corpus; (f) the manifest-header note text (atlas naming + the w-tag disambiguation); (g) the regen spelling D8. Every open question gets a recorded decision.
5. Commit it as: docs(plan): atlas primary-view cells chunk plan. Do not implement; do not push. Stage 1 runs no cargo commands.
6. Backlog issues: autonomously; list numbers.

Report: plan path, decisions, risks, estimated diff size (cells, PNG bytes, test count).
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the layout-atlas dispatch ("primary-view cells").

LONG-COMMAND DISCIPLINE (binding, docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity. The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + short polls; commit all landed work BEFORE any wait). The golden REGEN run (TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(the_atlas_)') is a real build+capture run — background it, poll, and commit the landed code first so a stall loses nothing; a regen run FAILS afterwards by design (assert_regen_marker) — that is the protocol, not a bug. When the gate lock is contended and no useful work remains, report "gate deferred: lock held by <holder>" and end the stage. Every cargo invocation routes through scripts/memory-gate.sh. No push, no PR.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1/§2/§5, and the stage-1 plan in ../taskboard-WT-test-atlas-primary-view-cells (branch test/atlas-primary-view-cells). Recreate the worktree on that branch if missing (doctor first; explicit -b + origin/main start point).
2. Implement per the plan: the atlas module member, the Tier A cells (TDD — write the failing tests first, then the regen pass to record the PNGs+sidecars, then verify the compare path passes clean), every commit standalone. Hard rules: pin_utc_zone + UiSettings.clock = PINNED_NOW on every capture (the §6.2 freeze law); renderer-presence assertion before any write (golden_visuals.rs:229-235); the settle loop runs before the dump (today cells); ASCII-only fixture data; zero churn on the existing corpus (git diff must show only additions under tests/goldens/ plus the atlas module + manifest header note); the regen run's manifest upsert leaves existing entries' bytes untouched (toml_edit preserves).
3. Verify the compare path: a clean second run of the atlas tests (no TASKBOARD_REGEN_GOLDENS) must pass — PNG compare within budgets, sidecar compare exact. Record both runs' outcomes in your report.
4. Bookkeeping: none (docs land in chunk 5). Do NOT close #1809 or any other issue.
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: autonomously; list numbers.

Report: per-gate results, the cell list recorded (name → axes), regen+compare run outcomes, deviations.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the layout-atlas dispatch (branch test/atlas-primary-view-cells).

LONG-COMMAND DISCIPLINE (binding, docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; commit landed work before any wait; flock deferral). Your scope ENDS at PR-open. Every cargo invocation routes through scripts/memory-gate.sh. Never merge; never touch main.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1/§2/§5 (the code-quality mandate in §3 applies to you), and the stage-1 plan; then review the full branch diff (git diff main...HEAD) in ../taskboard-WT-test-atlas-primary-view-cells after rebasing onto origin/main (fetch --prune; rebase; --force-with-lease if rewritten).
2. Functional focus — chunk-specific traps: (a) the PNG diff is EXACTLY the Tier A cells — no existing PNG modified (verify byte-identity of the untouched corpus via the re-encode test and git diff --stat); (b) every new cell has all three artefacts (PNG, tests/goldens/geometry/<stem>.toml, manifest entry) with matching axes; (c) the new tests' names all start the_atlas_ and each capture asserts the renderer-presence contract and runs the settle before the dump; (d) the task-view width cells use the w-tag naming and the manifest header documents it; (e) no capture skips pin_utc_zone or the frozen clock; (f) the bijection test actually fails when a sidecar is removed (read the test, not its name); (g) no text assertions on labels (AGENTS §5) — the sidecar STORES labels, tests assert structure.
3. Code-quality mandate (verbatim from §3): beyond functional review, evaluate (a) code quality: naming, comment discipline, idiomatic approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) SRP per AGENTS §2 crate boundaries; (c) single level of abstraction per function body. Findings fixed on the branch (amend/reword, no duplicate-subject fixups).
4. Re-run the fast gate yourself (run-quality-gates.sh cargo nextest run --workspace) AND the atlas compare run (scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(the_atlas_)' WITHOUT the regen variable — it must pass clean); any failure is a finding.
5. Fix every issue directly on the branch.
6. Ship: push the branch, open the PR to main with gh (Refs #1411), report the URL. Never merge; never touch main.
7. Backlog issues: autonomously; list numbers.
8. Do NOT remove the worktree — the dispatcher tears down after green checks (report the worktree path).

Report: verdict, findings, what you fixed, PR URL.
```

## 6. Chunk 3 — secondary views + first goldens (`test/atlas-secondary-view-cells`)

- **Covers**: D5 Tier B (normative): settings-0.5-1000,
  review-ledger-0.5-1000, plan-next-day-0.5-1000, stack-1.0-1000 and
  habit-history-1.0-1000 (both first-ever goldens — their fixtures
  and entry idioms are this chunk's new work). Explicit non-goals:
  no overlay/catalogue cells, no existing-PNG churn, no analyzer
  work.
- **Acceptance**: the six Tier B cells committed as PNG + sidecar +
  manifest entries; the stack and habit-history captures walk into
  their surfaces through typed actions (the existing idiom,
  `golden_visuals.rs:997-1001` pattern) with typed preconditions
  asserted before capture (the `capture_capture_overlay` model,
  `golden_visuals.rs:1902-1905`); new `the_atlas_` tests for each
  family; existing corpus untouched; the #1390 law applied if a
  surface clamps its width (the stem follows the rendered width).

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the layout-atlas dispatch ("secondary views + first goldens", branch test/atlas-secondary-view-cells) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard.

PRECONDITION: chunk 2's PR is merged (verify the Tier A cells and tests/journeys/layout_atlas.rs are on origin/main). If not, STOP and report.

1. Read AGENTS.md, docs/agent_dispatch.org, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1/§2/§6 (normative: D5 Tier B), and the chunk-2 atlas module on origin/main (the cell-table types and capture helpers you reuse).
2. Read the seams: crates/taskboard-ui-slint/ui/views/settings-view.slint, review-view.slint, plan-next-day-view.slint, stack-view.slint, habit-history-view.slint (how each mounts; habit-history opens via ModalDialogHost per app-window.slint:2113-2121; stack-detail via app-window.slint:922); the actions that navigate there (crates/taskboard-ui-slint/src/actions.rs — find the typed ActionIds; do NOT invent new ones); the fixtures (fixture.rs journey_state/golden_state family, add_completed_task 305, harness_calendar 409); the existing review-ledger and plan-next-day captures in golden_visuals.rs (the entry recipes you mirror at 0.5); the window-max probes for stack/settings/habit-history (tests/probes/*_window_max_probe_tests.rs — the sizing facts).
3. Run scripts/worktree-doctor.sh first (nonzero = STOP), then git worktree add -b test/atlas-secondary-view-cells ../taskboard-WT-test-atlas-secondary-view-cells origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-atlas-secondary-view-cells-plan.md: per-cell recipes (fixture constructor, typed navigation steps with preconditions, axes, name), the first-golden staging for stack and habit-history (which state makes each non-degenerate), the test catalogue (the_atlas_ names), the sidecar/manifest unit reuse. Record every open decision.
5. Commit as: docs(plan): atlas secondary-view cells chunk plan. Do not implement; do not push. Stage 1 runs no cargo commands.
6. Backlog issues: autonomously; list numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the layout-atlas dispatch ("secondary views + first goldens").

LONG-COMMAND DISCIPLINE (binding, docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity. The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; commit landed work BEFORE any wait). The golden regen run (TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(the_atlas_)') is backgrounded and FAILS afterwards by design. Flock deferral: never block on a held lock. Every cargo invocation routes through scripts/memory-gate.sh. No push, no PR.

1. Read AGENTS.md, the dispatch plan §1/§2/§6, and the stage-1 plan in ../taskboard-WT-test-atlas-secondary-view-cells (branch test/atlas-secondary-view-cells). Recreate the worktree if missing (doctor first; -b + origin/main).
2. Implement per the plan, TDD, every commit standalone. Hard rules: typed preconditions asserted before every capture (a capture of a surface you failed to open records garbage — assert the open/typed fact first, the capture_capture_overlay model); typed actions only for navigation (handle.dispatch_action — never coordinate arithmetic or hand-staged state, testing_strategy.org §7's #1216 rule); frozen clock + pin_utc_zone + ASCII fixtures; zero churn on the existing corpus; first-goldens follow the #1390 rendered-width naming law.
3. Verify: the regen run records all six cells; a clean compare run passes; the fast gate is green.
4. Bookkeeping: none. Do NOT close issues.
5. No push, no PR — stage 3 ships. Never push to or merge main.
6. Backlog issues: autonomously; list numbers.

Report: per-gate results, cell list, regen+compare outcomes, deviations.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the layout-atlas dispatch (branch test/atlas-secondary-view-cells).

LONG-COMMAND DISCIPLINE (binding, docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace. Your scope ENDS at PR-open. Every cargo invocation routes through scripts/memory-gate.sh. Never merge; never touch main.

1. Read AGENTS.md, the dispatch plan §1/§2/§6 (the code-quality mandate in §3 applies to you), and the stage-1 plan; review the full branch diff (git diff main...HEAD) in ../taskboard-WT-test-atlas-secondary-view-cells after rebasing onto origin/main.
2. Functional focus — chunk-specific traps: (a) the six cells are exactly Tier B — no extras, no existing-PNG churn; (b) each first-golden capture asserts a typed precondition that proves the surface actually mounted (a wrong-navigation capture would silently record a Today-shaped PNG named stack-1.0-1000 — read the assertions, not the names); (c) navigation is typed-action only; (d) 0.5 cells record the true rendered width in the manifest (the #1390 law) and the sidecar header's window axes match the PNG; (e) all new test names the_atlas_-prefixed; none of chunk 1/2's tests weakened.
3. Code-quality mandate (verbatim from §3): (a) code quality — naming, comment discipline, no dead code, test quality per AGENTS §5; (b) SRP per AGENTS §2; (c) single level of abstraction per function body. Findings fixed on the branch.
4. Re-run the fast gate yourself AND the atlas compare run (no regen variable) — both green or findings.
5. Fix every issue directly on the branch.
6. Ship: push, open the PR (Refs #1411), report the URL. Never merge; never touch main.
7. Backlog issues: autonomously; list numbers.
8. Do NOT remove the worktree — the dispatcher tears down (report the path).

Report: verdict, findings, fixes, PR URL.
```

## 7. Chunk 4 — overlays + widget catalogue (`test/atlas-overlay-catalogue-cells`)

- **Covers**: D5 Tiers C+D (normative): the eight overlay 0.5-1000
  cells (capture-overlay, search-palette, action-menu, labels-overlay,
  recur-editor-modal, due-editor-datepicker, track-entries,
  focus-overlay), notification-1.0-1000 (the surface's first
  non-3.0 cell), export-dialog-1.0-1000 (first-ever golden), and the
  `tests/atlas_catalogue_probe.slint` widget catalogue + its four
  scale cells (retires #1809's ToggleStrip gap). Explicit
  non-goals: no overlay-stacking behavior changes (the
  overlay_host_stacking_inventory is untouched), no existing-PNG
  churn, no analyzer work. This chunk is the largest — stage 2 may
  split its commits per family (rebase-merge hygiene), never its
  gates.
- **Acceptance**: all Tier C+D cells committed as PNG + sidecar +
  manifest entries through the existing capture recipes (the wave-1
  `capture_*` helpers' open steps are MIRRORED, not refactored —
  zero churn on `golden_visuals.rs`); the catalogue probe is a new
  `tests/atlas_catalogue_probe.slint` (auto-discovered by build.rs,
  no build.rs edit) with typed root seams for the catalogue rows and
  the sidecar recording the widget ladder's rects; new `the_atlas_`
  tests per family; the stacking inventory's swept counts unchanged
  (the probe is a separate window, not an app-window mount); every
  overlay capture asserts its typed open-precondition first.

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 of the layout-atlas dispatch ("overlays + widget catalogue", branch test/atlas-overlay-catalogue-cells) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard.

PRECONDITION: chunk 3's PR is merged (verify the Tier B cells are on origin/main). If not, STOP and report.

1. Read AGENTS.md, docs/agent_dispatch.org, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1/§2/§7 (normative: D5 Tiers C+D), and issue #1809 (ToggleStrip coverage gap — retired by this chunk).
2. Read the seams: golden_visuals.rs wave-1 capture recipes (capture_capture_overlay 1893, capture_action_menu 1953, capture_labels_submenu 2038, capture_search_palette 2350, capture_settings 2446 — the open steps you MIRROR for the 0.5 cells, never refactor), the wave-2 recipes (due-editor-datepicker, recur-editor-modal, labels-overlay, focus-overlay, track-entries — each with its fixture staging), tests/inventory/overlay_host_stacking_inventory.rs (the SWEPT_ORDER counts you must not disturb — your captures are separate windows/processes, but verify no shared-state assumption breaks), ui/app-window.slint overlay mounts (export-dialog 2051, notification 1125), ui/widgets/ (the widget ladder the catalogue mounts), tests/small_widget_probe.slint + small_widget_probe_tests.rs (the typed-root-seam pattern the catalogue follows), and build.rs probe discovery (43-91).
3. Run scripts/worktree-doctor.sh first (nonzero = STOP), then git worktree add -b test/atlas-overlay-catalogue-cells ../taskboard-WT-test-atlas-overlay-catalogue-cells origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-atlas-overlay-catalogue-cells-plan.md: per-cell recipes (which existing capture's steps are mirrored at 0.5, which fixture, typed precondition); notification-1.0-1000 and export-dialog-1.0-1000 recipes (fixture staging + typed open); the catalogue probe design (which widgets, the typed root seams, the fixed canvas size, why sub-minimum does not apply per D5); the four catalogue scale cells; the test catalogue (the_atlas_ names). Record every decision. NOTE the #1781 cost: this chunk adds a probe .slint + a test member — land them in one commit each, not dribbled edits (each edit under tests/ recompiles all probes).
5. Commit as: docs(plan): atlas overlay+catalogue cells chunk plan. Do not implement; do not push. Stage 1 runs no cargo commands.
6. Backlog issues: autonomously; list numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the layout-atlas dispatch ("overlays + widget catalogue").

LONG-COMMAND DISCIPLINE (binding, docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity. The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; commit landed work BEFORE any wait; this is the L chunk — split commits per family so a stall lands complete families). The golden regen run (TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(the_atlas_)') is backgrounded and FAILS afterwards by design. Flock deferral per the discipline. Every cargo invocation routes through scripts/memory-gate.sh. No push, no PR.

1. Read AGENTS.md, the dispatch plan §1/§2/§7, and the stage-1 plan in ../taskboard-WT-test-atlas-overlay-catalogue-cells (branch test/atlas-overlay-catalogue-cells). Recreate the worktree if missing (doctor first; -b + origin/main).
2. Implement per the plan, TDD, every commit standalone, family by family (overlays → notification → export → catalogue). Hard rules: typed open-precondition asserted before EVERY overlay capture; frozen clock + pin_utc_zone + ASCII fixtures; one overlay open per capture (the sidecar records one host's tree — a multi-open capture is a stacking-contract violation and a garbage cell); zero churn on golden_visuals.rs and the existing corpus; the catalogue probe carries typed root seams (no coordinate arithmetic) and does not hand-roll activation surfaces (the widget-policy inventory's rules apply to ui/ only, but follow the ladder discipline anyway); the probe sets explicit width/height ONLY as the fixed specimen canvas (allowed — it hosts no constraint measurement).
3. Verify: the regen run records all cells; a clean compare run passes; the fast gate is green; the overlay_host_stacking_inventory and widget_policy_inventory tests still pass unchanged.
4. Bookkeeping: none. Do NOT close #1809 (the dispatcher closes at merge; your PR body names it as retired-by).
5. No push, no PR — stage 3 ships. Never push to or merge main.
6. Backlog issues: autonomously; list numbers.

Report: per-gate results, cell list, regen+compare outcomes, deviations.
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 of the layout-atlas dispatch (branch test/atlas-overlay-catalogue-cells).

LONG-COMMAND DISCIPLINE (binding, docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace. Your scope ENDS at PR-open. Every cargo invocation routes through scripts/memory-gate.sh. Never merge; never touch main.

1. Read AGENTS.md, the dispatch plan §1/§2/§7 (the code-quality mandate in §3 applies to you), and the stage-1 plan; review the full branch diff (git diff main...HEAD) in ../taskboard-WT-test-atlas-overlay-catalogue-cells after rebasing onto origin/main.
2. Functional focus — chunk-specific traps: (a) golden_visuals.rs is UNTOUCHED (the wave recipes are mirrored, not refactored — a diff hunk there is a finding); (b) every overlay cell's test asserts its typed open-precondition and opens exactly ONE overlay; (c) the catalogue probe mounts the widget ladder through typed root seams and the sidecar's catalogue rows cover ToggleStrip (read the probe, verify #1809's gap is actually closed); (d) the stacked-host inventories' counts are unchanged (the probe is a separate window; verify no app-window.slint edit sneaks in); (e) all cells have PNG+sidecar+manifest triples with matching axes; (f) the 3.0 catalogue cells are the ONLY new 3.0 cells (D6) and they are fixed-canvas specimens.
3. Code-quality mandate (verbatim from §3): (a) code quality — naming, comment discipline, no dead code, test quality per AGENTS §5; (b) SRP per AGENTS §2; (c) single level of abstraction per function body. Findings fixed on the branch.
4. Re-run the fast gate yourself AND the atlas compare run (no regen variable) — both green or findings.
5. Fix every issue directly on the branch.
6. Ship: push, open the PR (Refs #1411, body names #1809 retired-by), report the URL. Never merge; never touch main.
7. Backlog issues: autonomously; list numbers.
8. Do NOT remove the worktree — the dispatcher tears down (report the path).

Report: verdict, findings, fixes, PR URL.
```

## 8. Chunk 5 — analyzer + review integration (`test/atlas-analyzer-integration`)

- **Covers**: dispatch plan §1.4 (normative), D9 (geometry-source
  findings + `source` field; the #1836 manifest-axes fix), Q3's
  template amendment (if the operator approves), and the docs trio:
  `docs/testing_strategy.org` §7 Tier 3 (the atlas joins the golden
  tier's description), `docs/ui_testing_instrumentation.org` (the
  atlas cell recipe pointer), `docs/testing_strategy.org` §6.2's
  clock table row already covers the freeze (verify, extend only if
  the sidecar needs a sentence). Also the #1411 closure note (posted
  by the dispatcher at merge). Explicit non-goals: no CI workflow
  changes (the analyzer stays advisory — no gate wiring; #1313's
  law), no new Rust code beyond none, no goldens.
- **Deliverable**: the `layout_review.py` changes + `--self-test`
  pins + the docs edits; the entire allowed diff is those files plus
  this plan's bookkeeping notes.
- **Acceptance**: `layout_review.py` reads
  `tests/goldens/geometry/*.toml` when present and emits
  geometry-source A1/A2/M1 findings (exact ladder/grid checks) with
  `source = "geometry"`, pixel findings otherwise; `grade_for`
  consumes `axes.width` from the manifest (the #1836 fix) with a
  self-test pin on a `task-view-1.5-500`-shaped entry proving a
  reachable window no longer downgrades; `--self-test` green with
  the new pins; the docs name the atlas and its regen spelling; the
  review template §5.A amendment lands only if Q3 was approved.

**Prompt 5.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 5 of the layout-atlas dispatch ("analyzer + review integration", branch test/atlas-analyzer-integration) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard.

PRECONDITION: chunk 4's PR is merged (verify the Tier C/D cells and sidecars are on origin/main). If Q3 was approved, note that the review-template edit is in scope; if declined, it is an explicit non-goal. If not satisfied, STOP and report.

1. Read AGENTS.md, docs/agent_dispatch.org, the dispatch plan .artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md §1/§2/§8 (normative: D9), issue #1836 (the design_logical_width defect — this chunk fixes it), and issue #1411 (the closure this chunk prepares).
2. Read the seams: scripts/layout_review.py IN FULL (this chunk's main surface: read_manifest 293, the detectors' region/scale conventions 463-980, design_logical_width 994-1007 — the #1836 defect, grade_for 1010-1061, run 1084-1139, the findings emission, self-test 1401-1778 — the pin style you extend); a committed sidecar under crates/taskboard-ui-slint/tests/goldens/geometry/ (the exact TOML shape your reader parses); docs/testing_strategy.org §7 (Tier 3) and §6.2; docs/ui_testing_instrumentation.org §1; .artifacts/templates/reviews/ui-ux-design-review.md §5.A (the Q3 amendment site).
3. Run scripts/worktree-doctor.sh first (nonzero = STOP), then git worktree add -b test/atlas-analyzer-integration ../taskboard-WT-test-atlas-analyzer-integration origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-atlas-analyzer-integration-plan.md: the sidecar reader; the geometry-derived A1/A2/M1 checks (exact ladder membership over rects at the cell's scale; the tolerance rule — geometry is exact, so off-ladder means off-ladder; state how the 2-px cluster tolerance maps); the findings schema's source field and its self-test pins; the #1836 fix (grade_for/analyze paths take axes from the manifest; keep the filename parse only as fallback for manifest-less callers; the task-view-shaped self-test pin); the docs edits (each file, what changes); the Q3 template amendment text (or its explicit omission). Every decision recorded.
5. Commit as: docs(plan): atlas analyzer-integration chunk plan. Do not implement; do not push. Stage 1 runs no cargo commands. Python changes run via python3 -I (never import from the script's directory).
6. Backlog issues: autonomously; list numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 5.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 5 of the layout-atlas dispatch ("analyzer + review integration").

LONG-COMMAND DISCIPLINE (binding, docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity. The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; commit landed work BEFORE any wait; docs-only commits admit clippy via --preflight). Flock deferral per the discipline. Any real build routes through scripts/memory-gate.sh. No push, no PR.

1. Read AGENTS.md, the dispatch plan §1/§2/§8, and the stage-1 plan in ../taskboard-WT-test-atlas-analyzer-integration (branch test/atlas-analyzer-integration). Recreate the worktree if missing (doctor first; -b + origin/main).
2. Implement per the plan, TDD (extend --self-test FIRST with the new pins — the #1836 task-view pin, a geometry-source finding pin, a source-field pin — then make them pass), every commit standalone. Hard rules: the analyzer stays advisory (exit 0 on completed runs; nonzero only for tool errors — the #1313 law, layout_review.py:5-10); run python via python3 -I; the findings schema grows additively (no field removal — the recurring-review consumers read additively); the committed sidecars are READ-ONLY inputs (never rewrite them from the analyzer); docs changes cite the atlas cells' actual paths and the D8 regen spelling verbatim.
3. Verify: layout_review.py --self-test green; a real analyzer run over the committed corpus (python3 -I scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens) completes and reports geometry-source findings for the atlas cells; the fast gate is green.
4. Bookkeeping: update the docs per the plan; do NOT close #1836/#1411 (the dispatcher closes at merge; the PR body names both fixed-by/prepares).
5. No push, no PR — stage 3 ships. Never push to or merge main.
6. Backlog issues: autonomously; list numbers.

Report: per-gate results, self-test output summary, analyzer run summary, deviations.
```

**Prompt 5.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 5 of the layout-atlas dispatch (branch test/atlas-analyzer-integration).

LONG-COMMAND DISCIPLINE (binding, docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace. Your scope ENDS at PR-open. Every cargo invocation routes through scripts/memory-gate.sh. Never merge; never touch main.

1. Read AGENTS.md, the dispatch plan §1/§2/§8 (the evidence-and-artefact spirit applies: the diff is exactly the analyzer + docs), and the stage-1 plan; review the full branch diff (git diff main...HEAD) in ../taskboard-WT-test-atlas-analyzer-integration after rebasing onto origin/main.
2. Functional focus — chunk-specific traps: (a) the #1836 fix reads axes from the manifest — verify the task-view-shaped self-test pin fails on the OLD code's behavior (read the pin, reason it through) and passes on the new; (b) the analyzer never gates (exit-code law intact) and never writes into tests/goldens/; (c) geometry findings replace pixel A1/A2/M1 ONLY where a sidecar exists — verify the per-golden branch, not a global flip; (d) the findings schema change is additive; (e) the docs' commands/paths are copy-paste correct (the regen spelling D8 verbatim); (f) the Q3 template amendment matches the operator's ruling (present only if approved).
3. Evidence & artefact mandate (the docs/analyzer analogue of §3's code-quality mandate): every factual claim in the docs carries evidence (a path/command a reader can run); experiments reproducible from the plan's method; repo hygiene (no scratch files — the diff is exactly the analyzer + docs); scope discipline (out-of-scope ideas to backlog issues, not the diff).
4. Re-run the fast gate yourself AND layout_review.py --self-test AND one real analyzer run over the committed corpus — all green or findings.
5. Fix every issue directly on the branch.
6. Ship: push, open the PR (Refs #1411, Fixes #1836 — this one IS the fix chunk; the dispatcher still owns the closure), report the URL. Never merge; never touch main.
7. Backlog issues: autonomously; list numbers.
8. Do NOT remove the worktree — the dispatcher tears down (report the path).

Report: verdict, findings, fixes, PR URL.
```

## 9. Completion bookkeeping

- **Issue closures (dispatcher, at each merge)**: chunk 1 → comment
  #1838 (fixed-by) and close; chunk 2 → none (progress comment on
  #1411 with the Tier A cell list); chunk 3 → progress comment on
  #1411; chunk 4 → comment #1809 (retired-by the catalogue cells) and
  close; chunk 5 → close #1836 (fixed-by) and close **#1411** with
  the atlas summary (cell count, sidecar format, regen spelling,
  analyzer consumption).
- **Deliberately not dispatched here**:
  - Backfilling geometry sidecars for the 79 existing goldens (D1's
    follow-up wave — open a `backlog:` issue at chunk-5 merge time if
    the reviews show demand).
  - #1797 (the focus-overlay pixel budget at 7.70/8): untouched — its
    goldens and budgets are the corpus's own; the atlas adds a 0.5
    cell beside it, nothing more.
  - #1592 (tightening the pixel budgets): separate evaluation, out of
    scope.
  - CI wiring for `layout_review.py`: stays advisory per #1313.
  - Any base-scale text-size-floor audit work: the atlas only
    provides the cells the audit will read.
- **What opens next**: once #1411 closes, the recurring
  ui-ux-design review's next baseline/rotation run can consume the
  atlas (per Q3), and the deferred text-size-floor audit
  (#1462's proposed direction) has its base-scale cells.

## 10. Evidence appendix — facts this plan records, with citations

| Fact | Citation |
|---|---|
| Golden axes constants (600/1000/1500; 0.5/3.0; height 900) | `crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs:63-67` |
| Base-scale sweep 1.5/2.0 at width 1000 (#1462) | `golden_visuals.rs:316-330,328` |
| Task-view scale×height matrix at fixed width | `golden_visuals.rs:930-936,938-943` |
| Regen env var + designed post-write failure | `golden_visuals.rs:36-46,86-97` |
| Compare budgets 8/255 luma+chroma, cell grid 24px/8min | `tests/support/golden_compare.rs:50-64` |
| Cross-machine pixel drift ≤3 levels; 8 stands | `golden_compare.rs:36-41` |
| Deterministic PNG encoder contract (G1/#1241) | `golden_compare.rs:231-249` |
| Manifest bijection + axes verification | `golden_visuals.rs:292-314`; `tests/support/golden_manifest.rs:172-200` |
| Manifest regen lock sidecar | `golden_manifest.rs:205-229` |
| Axis semantics header (#1462 recorded truth) | `tests/goldens/manifest.toml:7-25` |
| Driver geometry API (size/absolute_position/labels/ids) | `tests/support/driver.rs:145-230,351-380` |
| Driver one-platform dispatch + renderer snapshot | `driver.rs:342-349,548+`; `journey_suites.rs:22` |
| set_window_size drives breakpoints | `driver.rs:113-115,333-340`; `src/responsive.rs:21-52` |
| Redundant match_descendants (#1838) | `driver.rs:358-373` vs `i-slint-backend-testing-1.18.1/search_api.rs:235-237,416-421` |
| Backend skips invisible items; popups traversed | `search_api.rs:349-392` |
| Element debug info compiled in | `build.rs:226-233` |
| #1023 stale-read law + today facts seam | `driver.rs:454-461`; `golden_visuals.rs:144-185` |
| Frozen-clock capture discipline | `golden_visuals.rs:75-77,126-136,188-253`; `docs/testing_strategy.org` §6.2 |
| Renderer-presence assertion | `golden_visuals.rs:229-235` |
| Stale "no geometry API" comments | `tests/journeys/usability_components.rs:7,420` |
| Analyzer reads manifest; grades; #1836 defect | `scripts/layout_review.py:293-298,994-1007,1010-1061` |
| Analyzer advisory-only law | `layout_review.py:5-10` |
| Corpus coverage gaps (no 1.0 rows; stack/habit-history/export/notification gaps) | `tests/goldens/manifest.toml` (79 entries enumerated in planning) |
| build.rs watches tests/ recursively (#1781 cost) | `build.rs:202-213` |
| Probe auto-discovery | `build.rs:43-91` |
| Pre-commit clippy admission modes | `.githooks/pre-commit:45-73` |
| Pin discipline (backend 1.18.1 exact) | `docs/testing_strategy.org` §7; `tests/pin_guard.rs` |
| Origin issue + triage decisions | GitHub #1411 (body + 2 comments) |
