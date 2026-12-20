# [Plan] Golden coverage for the armed light swatch, the habit editor, and the track-entries faces — batch plan (#1947, #1961, #1971, #2083)

- **Date**: 2026-12-20
- **Kind**: stage-1 plan for a four-issue golden-coverage batch. Test-corpus
  work only: new capture cells, one fixture retarget, one committed-PNG
  re-baseline. **No production code changes** — every diff under
  `crates/taskboard-ui-slint/tests/` plus the PNG/sidecar/manifest files
  the harness regen writes.
- **Origin**: the four `backlog:` issues, all `p3`/`testing`/`ui`/
  `effort:low`/`scope:existing` — #1947 (light armed swatch), #1961
  (habit editor), #1971 (track-entries list face), #2083 (track-entries
  form face). Authority plans cited per capture below.
- **Verdict per issue**:

| Issue | Verdict | Class | Look-ruling status |
|---|---|---|---|
| #1947 | PLANNED (branch A) | pure addition | RULED — D-6 selection-ink re-point landed with PR #1946 (merged 2026-12-15) |
| #1961 | PLANNED (branch A) | pure addition (×2 cells) | RULED — the render-hold PR #1969 (chunk 4) was merged by the operator 2026-12-16; later editor evolutions #2030/#2039 merged 2026-12-19; no open `needs-design` issue targets the editor |
| #1971 | PLANNED (branch B) | **re-baseline** (1 committed PNG changes) | n/a — pixels currently LIE (empty panel); the corrected face is the ruled list face with rows |
| #2083 | PLANNED (branch B) | pure addition | RULED for the post-#2087 face; **GATED: PR #2087 is OPEN (not merged)** — its fix makes the form-face panel paint fully; captured before it lands, the golden would pin the 4 px sliver (the #2023 defect) |

  No issue is NEEDS-DESIGN. No issue is RESOLVED-on-main (each gap was
  confirmed still real on today's `origin/main`, §1).

## 1. Premise findings (read + probe evidence, all on `origin/main` @ 84d0a47b7)

### 1.1 Corpus mechanics (the shared facts every capture rides)

- Two capture binaries over the one committed set
  `crates/taskboard-ui-slint/tests/goldens/`:
  - **journey binary** (`--test journey_suites`, members under
    `tests/journeys/`): captures through `capture_golden`
    (`tests/journeys/golden_visuals.rs:188-251`) — PNG + manifest
    upsert, **no geometry sidecar**; regen run fails by design
    (`assert_regen_marker`, `golden_visuals.rs:92-97`).
  - **atlas binary** (`--test atlas_suites`, members under
    `tests/atlas/`): captures through `common::per_cell_capture`
    (`tests/atlas/common.rs:114-168`) — PNG + manifest upsert +
    `<stem>.geometry.toml` sidecar, byte-identity re-render pin per
    run (`common.rs:248-261`); regen fails by design
    (`common.rs:104-107`).
- Manifest `tests/goldens/manifest.toml`: harness-generated entries
  (`support::golden_manifest::record`), hand-maintained header only;
  `the_manifest_bijects_with_the_golden_corpus`
  (`golden_visuals.rs:292-314`) verifies it against the file set.
  Every committed PNG re-encodes byte-identically through the harness
  encoder (`the_committed_corpus_reencodes_byte_identical`,
  `golden_visuals.rs:266-289`).
- New atlas cells carry three structural obligations: a `SETTLE_HOOKS`
  row per capture fn (`tests/atlas/settle_hooks.rs:39-58`, enforced
  bijectively), a `(capture fn, CELLS)` pair row in
  `every_atlas_surface_cell_commits_a_reachable_sidecar_pair`
  (`tests/atlas/harness_selftest.rs:230-247`), and reachable axes
  (`width/scale ≥ 480` and `height/scale ≥ 400` — the reference cell
  1.0/1000/900 = design-logical 1000×900 qualifies; the manifest
  header, `manifest.toml:27-41`).
- Determinism law (every capture): the frozen render clock
  (`UiSettings::clock = fixture::PINNED_NOW`, `common.rs:302-312` /
  `golden_visuals.rs:126-136`), the UTC zone pin
  (`golden_visuals.rs:75-77`), ASCII-only titles, bundled fonts, and
  wall-derived caption text either seeded off the pin or absent
  (`docs/testing_strategy.org` §6.1–6.2).

### 1.2 #1947 — the armed light swatch

- **Gap confirmed.** The light corpus (the `#1437 D7` named subset,
  `golden_visuals.rs:1138-1208`) is exactly: `board-light` (1.0/1000,
  0.5/600), `today-light`, `today-two-column-light`, `task-view-light`,
  `settings-light`, `review-empty-light`, `focus-overlay-light`
  (committed file listing + the `capture_light` call sites
  `golden_visuals.rs:1210-1563`). None mounts the shared
  `ColourPickerAssembly`. The only committed golden showing a SELECTED
  swatch is `labels-form-open-1.0-1000` — captured DARK
  (`the_labels_form_open_golden_holds`, `golden_visuals.rs:2872-2922`,
  via `scale_settings(1.0)`), so the light selection ink
  (`Theme.text-primary` dark ink on bright swatch hues after the D-6
  re-point) is pinned by no committed pixel — only by the
  palette-agnostic token-equality probe (`us95_s4`).
- **Look ruled.** PR #1946 (M2c stage 4, the D-6 selection-ink re-point
  `Semantic.focus-ring` → `Theme.text-primary` on the shared assembly)
  merged 2026-12-15. The create form stages with a default armed
  swatch (the D7b golden's own subject, `golden_visuals.rs:2865-2870`).
- **Scene (cheapest, per the issue's own fix direction)**: a light twin
  of the labels-form-open capture — same walk, same fixture, light
  palette. Pure addition via the subset's own `capture_light` helper.
  The issue's alternative (extending the board-strip golden's fixture
  with a board colour) is deliberately NOT taken here: it is a
  re-baseline of an existing scene for extra coverage beyond this
  issue's ask; it stays recorded on #1947 for a future round.

### 1.3 #1961 — the habit editor

- **Gap confirmed.** `grep -n "HabitEdit" golden_visuals.rs` and the
  whole `tests/journeys/` + `tests/atlas/` set: no capture dispatches
  `HabitEdit`; the only committed habit cells are `habit-history-1.0-1000`
  (the history overlay, `tests/atlas/surfaces.rs:189-191`) and the
  `today-habits*` board/today views. The editor's row set (title,
  target, cadence, reminder, anchor, pause, board) has zero pixel
  coverage.
- **Look ruled.** The chunk-4 plan §8 Q-1
  (`.artifacts/plans/2026-12-14-habit-board-move-chunk4-ui-plan.md:674-685`)
  made the golden decision non-blocking, default "no committed golden",
  deferred to the operator's render review. That review resolved: PR
  #1969 (chunk 4, `feat/ui-habit-board-edit-row`) carried an explicit
  "**MERGE-HELD: awaiting the operator's render review**" body, and the
  operator (`D4id4los`) merged it 2026-12-16 02:40 — under the house
  law (main is branch-protected; the user performs merges) the merge of
  a render-hold PR *is* the render approval. The operator's own
  2026-12-15 comment on #1961 records the scratch-render cells the
  review judged and the exact capture recipe a golden should reuse.
  Since then the editor's board row evolved through #2030 (picker
  follows the active-board rule, merged 2026-12-19) and #2039 (deleted
  board "(deleted)" suffix, merged 2026-12-19) — both operator-merged;
  `gh issue list --label needs-design --state open` holds nothing
  against the editor. The editor's look on today's `origin/main` is the
  ruled look.
- **Scene (two cells, per the issue)**: the multi-board desktop editor
  (picker mounted) and the read-only single-board posture (the label).
  Both are atlas Tier-S reference cells (scale 1.0, 1000×900, with
  sidecars) — the issue's own "Tier-S reference-cell golden … plus
  their geometry sidecars" wording, and the atlas is where sidecars
  live.
- **Dispatch (pure actions — the habit-history precedent)**: the atlas
  `SurfaceMeta.escape` is `&'static [ActionId]`
  (`tests/atlas/common.rs:77-82`), and the editor opens without any
  window invoke: `NavLastItem` puts the walk cursor on the habit row
  (today rows order *tasks then habits*, `view_state.rs:2529-2537`, so
  the habit is last), then `HabitEdit` resolves its subject through the
  walk cursor (`habit_edit_subject`, `adapter/effects.rs:970-993`) —
  the `[ActionId::NavLastItem, ActionId::HabitHistory]` escape of the
  habit-history cell (`tests/atlas/surfaces.rs:150-155`) proves the
  walk reaches the habit row. Typed preconditions (the D-3 law,
  `common.rs:69-76`): `get_current_view() == View::TaskDetail` plus
  `get_habit_board_picker_mounted()` (multi-board cell) /
  `!get_habit_board_picker_mounted()` + non-empty
  `get_habit_board_label()` (read-only cell) — the same typed facts the
  reassign journeys assert
  (`tests/journeys/habit_board_reassign_journeys.rs:108-121, 344-374`).
- **Fixtures (probe-local mints, the `mount_today_with_habit_at_quota`
  naming precedent, `surfaces.rs:89-134`)**:
  - multi-board: `fixture::today_overdue_enriched_at(PINNED_NOW)` is
    already two-board (main + dev, `fixture.rs:1030-1057`) — add one
    weekly habit on `taskboard_domain::order::live_boards(&state)[0]`
    (the `weekly_habit_on` shape, `journeys_support.rs:806-830`; the
    atlas binary cannot import `journeys_support`, hence the
    probe-local copy with its reason named).
  - read-only: `fixture::golden_state()` (single board, no due dates →
    today rows = the habit only) + the same weekly-habit mint — the
    `us3_s1` seed shape (`habit_board_reassign_journeys.rs:344-348`).
- **Determinism**: the editor at rest renders no wall-derived text
  (empty anchor/reminder fields, no cadence phrases); the render clock
  is pinned by `common::scale_settings` regardless.

### 1.4 #1971 — the empty track-entries list golden

- **The committed state**: `track-entries-1.0-1000.png` renders an
  EMPTY tracked panel. Its manifest row
  (`tests/goldens/manifest.toml:73-77`) claims fixture "golden_state_
  enriched_at + two closed fixed-instant entries" and state
  "time-entries overlay; closed rows + armed deletes" — the note does
  not match the pixels.
- **Why (a harness/fixture mismatch, NOT a stale note)**: the capture
  walk (`the_track_entries_golden_holds`,
  `golden_visuals.rs:1578-1701`) mints the two closed entries on
  `fx.task0` (`golden_visuals.rs:1592-1612`, `task: fx.task0`,
  `task_title: "task-0"`), but walks `NavFocusBoard → NavFirstItem →
  TaskEdit → TaskTrackEntries` (`golden_visuals.rs:1654-1657`) — and
  that walk lands on the dev board's long-title task, which has no
  entries: `NavFirstItem` → `jump_focus` (`view_state.rs:2514-2550`)
  resolves the first edge of the focused board's domain, and with the
  enriched fixture the fixed-UUID dev board/stack (`0xD001`/`0xC001`,
  `fixture.rs:819-830`) sort before every `now_v7` id. The labels-overlay
  capture corroborates the walk's subject: it stages its due date on
  `state_first_task` ("the fixture's first task") so the detail
  renders populated (`golden_visuals.rs:2821-2826`, helper at
  `golden_visuals.rs:2696-2712` — min stack id = `0xC001`, its first
  card = the long-title task).
- **Physical evidence the regen reproduces the empty panel**: the
  committed PNG's md5 is `2b7f558eec27c58b479bf5641532fd32` — exactly
  the md5 #1971's chunk-4 regen recorded for both the committed file
  and its regen (the issue body). The walk on today's main produces the
  committed (empty) bytes.
- **PR class: RE-BASELINE.** The fix retargets the mint onto the task
  the walk lands on (computed with `state_first_task`, so it cannot
  drift again) and regenerates the one cell — the committed pixels
  change from an empty panel to two closed rows + armed deletes + the
  footer add affordance. That is an operator render-review matter: the
  PR is HELD. The manifest note becomes true again by the same regen
  (the `GoldenMeta` strings are supplied by the capture site,
  `golden_visuals.rs:1677-1686`); the fixture string is updated to name
  the retargeted subject.

### 1.5 #2083 — the track-entries FORM face

- **Gap confirmed.** The only committed track-entries golden captures
  the LIST face (`track-entries-1.0-1000.png`). No capture, no sidecar,
  no atlas cell covers the form face (`Flow::TrackEntryForm` — the
  surface whose dead band #2023 is about).
- **GATE (binding)**: PR #2087 (`fix/ui-dead-band-first-click-route`,
  the #2023 fix: "the track form face seeds its height at init") is
  **OPEN, `mergedAt: null`** (`gh pr view 2087` on 2026-12-20; its diff:
  `ui/compositions/track-entries.slint` +15, the stacking journeys, its
  plan md — no committed goldens moved). Before it lands the form-face
  panel paints a 4 px sliver over the dead space; a golden captured
  before the merge would pin the defect. **Chunk B's implementation
  starts only after #2087 is on `origin/main`**; chunk B is its own
  later branch, cut at that moment.
- **Look ruled (post-#2087)**: the seeded-height face is #2087's own
  deliverable, itself a held-PR render-review matter — which is exactly
  why the capture waits for the merge and why chunk B's PR is held for
  the operator's eyeball of the new cell alongside the re-baseline.
- **Dispatch (the custom-head pattern — no action opens the form)**:
  `TaskTrackEntries` opens the overlay (`actions.rs:520-523`), but the
  form face opens only through the footer affordance's
  `track-form-add-requested` callback (`app-window.slint:3541`; the
  journeys' opener, `m3b_overlay_stacking_journeys.rs:235-238`) — no
  `ActionId` routes it, so the shared `per_cell_capture` (escape =
  `&[ActionId]`) cannot express the walk-in. The atlas's own precedent
  for "frame needs runtime data": a **custom head** reusing the shared
  tail (`tests/atlas/legacy_remount.rs:248-302` —
  `mount_remount_board` + `finish_remount_cell`). The hoist: move those
  two helpers verbatim into `tests/atlas/common.rs` (the chunk-3 D-2
  "extracted once, bodies byte-identical" law) and consume them from
  both `legacy_remount.rs` and the new cell — one definition, no
  duplication-gate copy.
- **Fields populated (the issue's ask) and determinism**: the form
  mounts with empty buffers (`level_state.rs:296-305`); the push renders
  the buffers verbatim (`refresh.rs:1654-1656`) and an EMPTY date would
  resolve to real `today` (`parse_track_form`,
  `presentation.rs:2806-2825`; `refresh.rs:1618` reads
  `chrono::Local::now()`) — so the capture populates ALL THREE fields
  through the typed window callbacks before the snapshot:
  `invoke_track_form_date_edited("2026-03-15".into())`,
  `invoke_track_form_start_edited("13:00".into())`,
  `invoke_track_form_end_edited("14:30".into())` (callbacks at
  `app-window.slint:3542-3553`). Populated-valid fields keep every
  rendered byte off the wall clock; the calendar grid **stays closed**
  (its `today` highlight is a real-wall-clock pixel,
  `refresh.rs:1650-1652`). Typed precondition:
  `get_track_form_open()` (the journeys' own assert,
  `m3b_overlay_stacking_journeys.rs:238`).
- **Cell**: `track-entries-form-1.0-1000` (Tier-S reference axes, PNG +
  sidecar). `layout_review.py --geometry` before/after is the delta
  oracle (#2083's own acceptance wording).

## 2. Branch / PR split and cut order

| Chunk | Branch | Worktree | Issues | Class | PR |
|---|---|---|---|---|---|
| A | `test/ui-golden-coverage-batch` (this branch) | `../taskboard-WT-test-ui-golden-coverage-batch` | #1947, #1961 | pure additions, ruled looks | NOT held |
| B | `test/ui-track-entries-goldens` (cut later) | `../taskboard-WT-test-ui-track-entries-goldens` | #1971, #2083 | one re-baseline + one new face | **HELD** for the operator's render review |

- **Why split**: chunk B is doubly gated — on PR #2087's merge (the
  form face must capture the fixed face) and on an operator render
  review (the re-baseline). Chunk A is cut-able today and reviewable on
  its own; holding it behind #2087 would delay clean additions for no
  coupling. Both track-entries artefacts share chunk B's single held PR
  so the operator reviews the surface's corrected list face and its new
  form face in one sitting, and only one held PR touches the surface.
- **File overlap**: none between chunks (chunk A: the light capture in
  `golden_visuals.rs` + the atlas Tier-S additions in
  `tests/atlas/surfaces.rs`; chunk B: the mint retarget in
  `golden_visuals.rs` + one atlas custom-head cell + the hoisted
  helpers in `tests/atlas/common.rs`). The shared
  `tests/goldens/manifest.toml` receives separate, non-conflicting row
  regions; chunk B rebases onto `origin/main` after #2087 lands anyway.
- **Cut order**: A now; B after `gh pr view 2087 --json mergedAt`
  reports a timestamp (verify from the main checkout; the worktree is
  created per AGENTS §8 with the explicit fetched start point).

## 3. The captures (exact recipes)

### 3.1 Chunk A — #1947: `labels-form-open-light-1.0-1000`

- **Scene**: fixture `golden_state_enriched_at(PINNED_NOW)`, LIGHT
  palette, scale 1.0, window 1000×900. The labels create form open over
  the enriched task's detail — the enlarged picker pair, the
  colour×tone grid, the preview echo, the commit pair, with the create
  form's default swatch armed (the light selection ink cell).
- **Dispatch**: the dark twin's walk verbatim
  (`golden_visuals.rs:2885-2905`): `NavFocusBoard` → `NavFirstItem` →
  `TaskEdit` → typed assert `View::TaskDetail` → `LabelManage` → typed
  assert `get_task_model().labels_open` →
  `invoke_labels_overlay_add_requested()` → typed assert
  `get_label_overlay_form_open()`.
- **Test**: `the_labels_form_open_light_golden_holds` in
  `tests/journeys/golden_visuals.rs`, through the subset's
  `capture_light` helper (`golden_visuals.rs:1175-1208`) — settings
  `light_settings(1.0)`, path via `light_path` =
  `tests/goldens/labels-form-open-light-1.0-1000.png`. No sidecar (the
  light subset's convention — geometry sidecars are atlas-owned).
- **Manifest entry** (upserted by the regen; the subset's note
  convention): fixture `"golden_state_enriched_at(PINNED_NOW)"`, state
  `"labels create form open over the task detail: the enlarged picker pair, the colour×tone grid, the commit pair; the light palette (#1437 D7 subset; dark twin: labels-form-open-1.0-1000)"`,
  axes `{ scale = 1.0, width = 1000, height = 900 }`.
- **Regen + verify commands** (the designed protocol; the gate lock may
  wait — background anything expected over ~5 min and poll):

```sh
TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites
# expected: the run FAILS with the regen marker after rewriting
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites
```

> **Regen spelling note (stage-3 record, 2026-12-20 — chunk A's landed
> deviation):** the full-binary regen spelling above is unusable as
> written on today's nextest — the run fails fast at the FIRST regen
> marker (every capture test ends by asserting `!regen`), cancelling
> the remaining tests, so a run never reaches cells that sort after
> the first marker; it only rewrites already-committed cells
> byte-identically. The spelling that works (what chunk A used, and
> what chunk B should use for §3.3/§3.4 alike): the SAME env var, gate,
> and binary with a TARGETED per-test filter, one run per new capture —
> e.g. `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest
> run -p taskboard-ui-slint --test journey_suites
> the_labels_form_open_light_golden_holds` (atlas: the capture job's
> `#[test]` name, a substring matching all its cells). The regen
> marker still fires per run and the corpus files are written only by
> the harness — nothing is hand-edited; the unfiltered compare run
> then proves the whole corpus consistent (byte-identity re-encode,
> sidecar bijections, manifest bijection).

> **Regeneration record (2026-12-21):** §3.2's two cells were captured
> before PR #2118 (the text field paints post-mount model pushes,
> #2100/#2106) landed on `main`; the fix makes the habit editor paint
> its stored values on open, so the originally captured bytes pinned
> the obsolete placeholder-on-open face. Both cells were regenerated
> on the post-#2118 tree (`145b3b6fa`) with this section's targeted
> spelling (`test(the_habit_edit_atlas_cell_holds)` and the readonly
> twin) and folded into the #1961 commit: the title field now paints
> the stored "long run" and the quota field the stored "2" (the two
> placeholder entries left the sidecars); the approved
> `labels-form-open-light-1.0-1000.png` (#1947) is byte-identical.

### 3.2 Chunk A — #1961: `habit-edit-1.0-1000` + `habit-edit-readonly-1.0-1000`

- **Scene**: two atlas Tier-S reference cells (scale 1.0, 1000×900,
  dark palette — the corpus default; a light twin is not in the
  issue's ask):
  - `habit-edit-1.0-1000`: the habit editor over the weekly habit,
    multi-board desktop posture — the picker mounted, the Board row
    with the current board selected (the ruled look the operator
    approved through PR #1969's merge).
  - `habit-edit-readonly-1.0-1000`: the same editor in the
    single-board posture — the picker unmounted, the read-only board
    label row.
- **Dispatch**: escape `&[ActionId::NavLastItem, ActionId::HabitEdit]`
  (§1.3). Mounts (probe-local, named-reason copies of the
  `weekly_habit_on` shape): multi-board = `today_overdue_enriched_at`
  + habit on `live_boards()[0]`; read-only = `golden_state()` + habit.
- **Typed preconditions** (D-3): both assert
  `get_current_view() == View::TaskDetail`; the multi-board cell adds
  `get_habit_board_picker_mounted()`; the read-only cell adds
  `!get_habit_board_picker_mounted()` and
  `!get_habit_board_label().is_empty()`.
- **Files**: `tests/atlas/surfaces.rs` — the cell tables (the
  `tier_s_cells!` macro), the mounts, the verify fns, one capture job
  per cell (`capture_habit_edit_cells`, `capture_habit_edit_readonly_cell`),
  the `#[test]` holders; plus the three structural registrations:
  `SETTLE_HOOKS` rows (Trivial ×2, `settle_hooks.rs:39-58`) and the two
  pair rows in `every_atlas_surface_cell_commits_a_reachable_sidecar_pair`
  (`harness_selftest.rs:230-247`).
- **Sidecars**: `tests/goldens/habit-edit-1.0-1000.geometry.toml` and
  `habit-edit-readonly-1.0-1000.geometry.toml` (written by the regen;
  byte-identity-pinned per run, `common.rs:248-261`).
- **Manifest entries**:
  - `habit-edit-1.0-1000`: fixture
    `"today_overdue_enriched_at(PINNED_NOW) + one weekly habit on the first live board"`,
    state `"habit editor; the multi-board desktop posture — the Board row's picker mounted, current board selected"`.
  - `habit-edit-readonly-1.0-1000`: fixture
    `"golden_state() + one weekly habit"`, state
    `"habit editor; the single-board read-only posture — the picker unmounted, the board label"`.
- **Regen + verify commands**:

```sh
TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites
# expected: the run FAILS with the atlas regen marker after rewriting
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites
```

### 3.3 Chunk B — #1971: re-baseline `track-entries-1.0-1000`

- **Change** (in `tests/journeys/golden_visuals.rs`,
  `the_track_entries_golden_holds`): retarget the mint from
  `fx.task0`/`"task-0"` to the walked-into task, computed —
  `let walked = state_first_task(&state);` with `task: walked` and
  `task_title` read from that task — so the mint cannot drift from the
  walk again (the #2098 law). Add the typed precondition after the
  `TaskTrackEntries` dispatch: the detail's track-entries rows model
  counts exactly 2 (`get_task_model().track_entries.row_count() == 2`
  — the same `get_task_model()` seam the labels captures use).
- **Regen**: the journey-binary protocol (§3.1's two commands). The
  committed `track-entries-1.0-1000.png` changes from the empty panel
  to two closed rows + armed deletes + the footer (fixed instants
  2026-03-15 13:00→14:30 and 22:30→2026-03-16 00:30 — all bytes
  wall-clock independent, unchanged from the current mint).
- **Manifest**: the regen re-upserts the row; update the fixture string
  at the capture site to
  `"golden_state_enriched_at + two closed fixed-instant entries on the walked-into task"`;
  the state string stays as committed (it becomes true).

### 3.4 Chunk B — #2083: `track-entries-form-1.0-1000`

- **Scene**: the track-entries FORM face (the add form) over the
  enriched task's detail — Date field populated `2026-03-15`, start
  `13:00`, end `14:30`, all validity neutral/valid, grid closed, the
  seeded-height panel painting fully (post-#2087). Scale 1.0,
  1000×900, dark palette.
- **Dispatch** (custom head, §1.5): mount enriched board
  (`common::mount_enriched_board`) → walk into the detail
  (`NavFocusBoard` → `NavFirstItem` → `TaskEdit` — the corpus idiom) →
  `TaskTrackEntries` → `invoke_track_form_add_requested()` → the three
  typed field-edit invokes → typed assert `get_track_form_open()` →
  window push → settle → snapshot → dump → shared tail.

> **Staging-order note (stage-3 record, 2026-12-20 — chunk B's landed
> refinement):** the dispatch line above names the three typed
> field-edit invokes without their order relative to the form face's
> mount render pass, and the order matters: the two field kinds paint
> staged text through OPPOSITE seams. The date `TextField` paints
> `initial-text` once at its mount (`ui/widgets/text-field.slint:167`;
> no `changed initial-text` re-seed exists), so its constant must
> stage PRE-mount; the `TimeField`s paint through the
> `changed time-text` push re-seed
> (`ui/widgets/time-field.slint:243-246`), and no change event fires
> for a mount-time value, so their constants must stage POST-mount.
> The landed recipe stages the date, runs one `advance_time(0)` (the
> mount pass), stages the two times, runs one more advance —
> deterministic (both advances are event-delivery ticks, never
> sleeps), documented at the capture site and in the #2083 commit
> body, and it touches no rendering code. The underlying widget
> behaviour is filed as #2106 (shared root cause with #2100).
- **Files**: `tests/atlas/common.rs` gains the two hoisted helpers
  (verbatim from `legacy_remount.rs:252-302`, renamed
  `mount_app_window_cell` / `finish_app_window_cell`; `legacy_remount.rs`
  consumes the moved definitions — zero body changes);
  `tests/atlas/surfaces.rs` gains the cell table, the capture fn
  (`capture_track_entries_form_cell`, Trivial settle), its
  `SETTLE_HOOKS` row, its pair row in the Tier-S selftest, and the
  `#[test]` holder.
- **Sidecar**: `tests/goldens/track-entries-form-1.0-1000.geometry.toml`.
- **Manifest entry**: fixture
  `"golden_state_enriched_at(PINNED_NOW)"`, state
  `"track-entries form face; the add form populated (2026-03-15 / 13:00 / 14:30), grid closed"`,
  axes `{ scale = 1.0, width = 1000, height = 900 }`.
- **Geometry oracle** (#2083's own acceptance wording): run
  `layout_review.py --geometry` BEFORE the capture (the pre-cell
  baseline) and AFTER, and record the delta lines for the new stem in
  the stage report and the commit body:

```sh
python3 scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry
# advisory only — it never gates; record the new cell's findings, never "fix" them here
```

## 4. The look-wrong STOP rule (binding on both chunks)

A golden pins pixels. **If any newly captured face LOOKS wrong — a
defect, a mis-render, an obviously broken layout, a sliver, a wrong
colour, clipped content — the implementer STOPS**: does not commit that
golden, does not "fix" the rendering (this is a coverage chunk; a
rendering fix is out of scope by definition), files/posts the question
for the operator (a `backlog:` issue or a comment on the owning issue,
per AGENTS §7's standing authorization), and reports it. The affected
capture moves to operator render review; the chunk ships the captures
that are clean. This rule is what keeps a coverage PR from freezing a
mistake. (Chunk A's expected-clean faces: the light swatch per the
merged #1946 look, the habit editor per the #1969-approved renders.
Chunk B's: the rows-bearing list face per the ruled overlay, the
form face per #2087's approved fix.)

## 5. Golden ledger (every file added or changed under `tests/goldens/`)

| File | Chunk | Action | Cause |
|---|---|---|---|
| `labels-form-open-light-1.0-1000.png` | A | ADD | #1947 — the light selection ink on the armed swatch |
| `habit-edit-1.0-1000.png` | A | ADD | #1961 — the editor, multi-board posture |
| `habit-edit-1.0-1000.geometry.toml` | A | ADD | #1961 — its Tier-S sidecar |
| `habit-edit-readonly-1.0-1000.png` | A | ADD | #1961 — the editor, read-only posture |
| `habit-edit-readonly-1.0-1000.geometry.toml` | A | ADD | #1961 — its Tier-S sidecar |
| `manifest.toml` | A | 3 rows upserted | harness regen (harness-generated entries) |
| `track-entries-1.0-1000.png` | B | **RE-BASELINE** | #1971 — the walk's subject now has the minted closed rows |
| `track-entries-form-1.0-1000.png` | B | ADD | #2083 — the form face, post-#2087 |
| `track-entries-form-1.0-1000.geometry.toml` | B | ADD | #2083 — its Tier-S sidecar |
| `manifest.toml` | B | 1 row upserted + 1 fixture string updated | harness regen |

Code/test files: chunk A touches `tests/journeys/golden_visuals.rs`
(one new test), `tests/atlas/surfaces.rs`, `tests/atlas/settle_hooks.rs`,
`tests/atlas/harness_selftest.rs`; chunk B touches
`tests/journeys/golden_visuals.rs` (mint retarget + precondition),
`tests/atlas/common.rs` (the hoist), `tests/atlas/surfaces.rs`,
`tests/atlas/settle_hooks.rs`, `tests/atlas/harness_selftest.rs`.
Nothing else. No production file changes. No
`scripts/mutation-accepted.txt` edits (never edited by agents).

## 6. UX coverage

Adding test coverage of existing screens is **not** a new or changed
user-visible capability — no new UX journey plan is needed and none is
written. The applicable existing UX journey plans (the surfaces this
batch pins), with this session's gate runs of
`scripts/ux-coverage.sh <plan> --gate` (recorded exit codes):

| Surface | UX journey plan | Gate line | Exit |
|---|---|---|---|
| labels form / colour picker (#1947) | `.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md` | checks: 21, FOUND: 20, MISSING: 0, AMBIGUOUS: 0, BOUND: 1, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0 | 0 |
| habit editor (#1961) | `.artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md` | checks: 29, FOUND: 29, MISSING: 0, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0 | 0 |
| track entries (#1971, #2083) | `.artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md` | checks: 66, FOUND: 62, MISSING: 0, AMBIGUOUS: 0, BOUND: 4, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0 | 0 |

All three pass (exit 0, zero MISSING). Stage 3 re-runs the same three
as a drift check. The #2083 authority plan
(`.artifacts/plans/2026-12-20-dead-band-first-click-route-plan.md` §6-§7)
is an implementation plan, not a UX journey plan; it lands with PR
#2087.

## 7. Mutation accept-list

`grep scripts/mutation-accepted.txt` for every file this batch touches:
`golden_visuals` 0 hits; `tests/atlas` 0 hits; `track-entries.slint` 0
hits; all 78 `taskboard-ui-slint` entries are `crates/taskboard-ui-slint/src`
production paths. **None** — no accept-list pins apply (the chunk
touches only test files and committed corpus binaries; tests are not
mutation targets, and stage-2/stage-3 agents never run `cargo mutants`
anyway — AGENTS §10, operator ruling 2026-12-16).

## 8. Sibling overlap and cut order

- **PR #2087** (held; `ui/compositions/track-entries.slint` +
  `tests/journeys/m3b_overlay_stacking_journeys.rs` + its plan md):
  gates chunk B's start. No file overlap with either chunk, but the
  form-face PIXELS depend on its merge. Chunk B also rebases onto the
  post-#2087 `origin/main` at cut time.
- **PR #2081** (held; board nav-rail inset → board golden
  re-baselines): no overlap — this batch touches no board golden.
  Either chunk may proceed regardless of #2081's state; a rebase onto a
  post-#2081 main would NOT change this batch's cells (none captures
  the board nav rail region... note: the habit editor cells capture the
  Today-escaped detail and the form cell the overlay — none includes
  board-view chrome except the track-entries cells' dimmed backdrop;
  if #2081's board pixels were visible in a track-entries cell's
  backdrop, chunk B's rebase-after-merge ordering absorbs it).
- **Other in-flight chunks** (`fix/ui-context-menu-takeover-settle` /
  #2096, `test/ui-low-tier-pins` / #2097, the `adapter/effects.rs` /
  `sync.rs` seam chunks and their journey files): do not touch the
  corpus. The corpus files this plan edits have no other claimant.
- **Order**: A immediately; B only after #2087 is merged (verified with
  `gh pr view 2087 --json state,mergedAt` from the main checkout).

## 9. Commit shape

One standalone `test(ui): …` commit per issue, each building and
passing hooks on its own (rebase-merge hygiene, AGENTS §8), each with
`Closes #N` in its body and the recorded evidence (gate lines,
`layout_review` output for the cell, the md5/pixel statement for the
re-baseline):

1. `test(ui): the armed swatch's light-palette golden (#1947)` — branch A
2. `test(ui): habit-editor golden cells with geometry sidecars (#1961)` — branch A
3. `test(ui): the track-entries list golden lands on its walked-into task (#1971)` — branch B (re-baseline cause stated in the body)
4. `test(ui): the track-entries form-face golden cell (#2083)` — branch B

Plus branch A's pre-existing `docs(plan)` commit (this document). Regens
that touch ONLY encoder bytes (none expected here) would be their own
whole-corpus commit per the drift law (`golden_visuals.rs:266-289`) —
not the case for any planned capture.

## 10. Known flake rule

`it_restore_cli::us6_s2_nondelete_target_refuses_typed` (taskboard-app;
flaky-test family issue #1888): if it fails, comment the observation on
the flaky-test issue and re-run — **never change the test**, never fix
it opportunistically inside this batch.

## 11. Stage-2 prompt — chunk A (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk A of the golden-coverage batch ("#1947 light armed swatch + #1961 habit-editor cells", branch test/ui-golden-coverage-batch) in the taskboard repo at /home/viktoria/src/taskboard, working in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-ui-golden-coverage-batch. Recreate the worktree on that branch if missing (scripts/worktree-doctor.sh first, from the main checkout; if the branch's PR landed, create test/ui-golden-coverage-batch-v2 per AGENTS §8 — never git worktree add <path> main).

LONG-COMMAND DISCIPLINE (binding — full law: docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity, so long silent commands kill working agents. (1) The coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle. (2) Any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. (3) Flock deferral: when a gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate. (4) Stage 3's scope ends at PR-open; you do NOT push and do NOT watch CI. (5) Every cargo invocation routes through scripts/memory-gate.sh <command> — never a bare cargo, never --no-verify on hooks. The full suite runs ONLY as: scripts/run-quality-gates.sh cargo nextest run --workspace (the argument form — never the wrapper bare, whose default block runs the coverage trio, #2086). (6) NEVER cargo mutants — mutations only in dedicated mutation work (operator ruling 2026-12-16, AGENTS §10). Name the right test binary for every command: the journey corpus is --test journey_suites, the atlas corpus is --test atlas_suites (both under -p taskboard-ui-slint).

1. Read AGENTS.md, this plan (.artifacts/plans/2026-12-20-golden-coverage-batch-plan.md §1-§5, §10), docs/testing_strategy.org §6.1-6.2 + §7 Tier 3, and the corpus seams: crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs (capture_golden, capture_light, light_path, the_labels_form_open_golden_holds at :2872), tests/atlas/common.rs (SurfaceMeta, per_cell_capture, scale_settings), tests/atlas/surfaces.rs (tier_s_cells!, the verify-fn pattern, mount_today_with_habit_at_quota's named-copy precedent), tests/atlas/settle_hooks.rs (SETTLE_HOOKS bijection), tests/atlas/harness_selftest.rs (every_atlas_surface_cell_commits_a_reachable_sidecar_pair), and tests/journeys/habit_board_reassign_journeys.rs (the typed facts: get_habit_board_picker_mounted / get_habit_board_label / View::TaskDetail).
2. Implement exactly per the plan §3.1-3.2: (a) the_labels_form_open_light_golden_holds in golden_visuals.rs via capture_light — the dark twin's walk verbatim, typed preconditions included; (b) the two atlas Tier-S cells habit-edit-1.0-1000 and habit-edit-readonly-1.0-1000 with escape &[ActionId::NavLastItem, ActionId::HabitEdit], probe-local habit mounts (name the duplication reason per the mount_today_with_habit_at_quota precedent), typed preconditions per the plan, Trivial SETTLE_HOOKS rows, and selftest pair rows. Commit ONE standalone test(ui) commit per issue (Closes #1947 / Closes #1961 in the bodies).
3. Regenerate per the plan's exact commands: TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites (expected: FAILS with the regen marker after rewriting) and the same for --test atlas_suites. Eyeball EVERY new PNG (labels-form-open-light, habit-edit, habit-edit-readonly) against its ruled look BEFORE committing it.
4. STOP RULE (binding): if any captured face LOOKS wrong — a defect, a sliver, a wrong colour, clipped content — do NOT commit that golden, do NOT "fix" any rendering (this is a coverage chunk; a rendering fix is out of scope), file or comment a backlog: GitHub issue naming the cell and the suspected defect (AGENTS §7 standing authorization — issues are never blocked by no-push rules), and ship the clean captures only.
5. Verify: re-run both binaries without the regen var (green), then the whole UI crate: scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint (background + poll if long). Then scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll with useful work between polls; flock deferral per item 3 if contended). Record per-gate results.
6. Layout review: python3 scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry — record the new sidecar cells' finding lines (advisory; never fix findings here) in your report and the commit body.
7. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment autonomously for any out-of-scope finding; list the numbers in your report.

Report: per-gate results, the regen's PNG/sidecar/manifest diff list, the layout_review lines, any STOP-rule finding, any deviation from the plan and why.
```

## 12. Stage-3 prompt — chunk A (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk A of the golden-coverage batch (branch test/ui-golden-coverage-batch).

LONG-COMMAND DISCIPLINE (binding — full law: docs/agent_dispatch.org §2): (1) the coverage trio NEVER runs locally — CI's Code Coverage job is the oracle. (2) Any command expected over ~5 minutes runs backgrounded with short interleaved polls; commit all landed work BEFORE any wait. (3) Flock deferral: when a gate lock is contended and no other useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate. (4) YOUR SCOPE ENDS AT PR-OPEN: push, open the PR, report — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. (5) Every cargo invocation routes through scripts/memory-gate.sh <command>; the full suite runs ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace (the argument form — never the wrapper bare, whose default block runs the coverage trio, #2086). (6) NEVER cargo mutants. Never --no-verify. Name the right test binary for every command (--test journey_suites / --test atlas_suites under -p taskboard-ui-slint).

1. Read AGENTS.md, the plan (.artifacts/plans/2026-12-20-golden-coverage-batch-plan.md), and the stage-2 report; then rebase onto origin/main (git fetch origin --prune; rebase; resolve only real conflicts) and review the full post-rebase branch diff (git diff origin/main...HEAD) against the plan's acceptance.
2. Functional focus — the invariants that could silently break: (a) the diff touches ONLY tests/goldens/* (PNGs, sidecars, manifest), tests/journeys/golden_visuals.rs, tests/atlas/{surfaces,settle_hooks,harness_selftest}.rs — any production file is a finding; (b) each new capture asserts its TYPED precondition BEFORE the snapshot (a walk-in that landed on the wrong surface must fail loudly, never pixel-compare clean after a regen); (c) every new capture fn has its SETTLE_HOOKS row and its selftest pair row (the bijection guards must pass); (d) the manifest rows' fixture/state strings match the plan §3 verbatim; (e) NO test weakened, NO text assertions (typed getters and model counts only), NO sleeps, the frozen-clock + zone-pin law intact in every new capture; (f) the committed PNGs are exactly the plan §5 ledger's additions — nothing else in tests/goldens/ changed, no re-baseline slipped into chunk A; (g) every capture's clock rides UiSettings::clock = fixture::PINNED_NOW and the UTC zone pin (§6.2's committed-artifact law).
3. Re-run: TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites and ... --test atlas_suites in a THROWAWAY check is FORBIDDEN (a regen run writes files — do not run it; instead verify the compare paths): scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites --test atlas_suites (green = the committed set matches what the walks render today, the re-encode byte-identity, and the manifest bijection). Then scripts/run-quality-gates.sh cargo nextest run --workspace. Any failure is a finding — fix on the branch (amend/reword, never duplicate-subject fixups).
4. Re-run the three UX gates from the plan §6 (scripts/ux-coverage.sh <plan> --gate) and record counts + exit codes as a drift check. This plan adds no user-visible capability — there is no UX walkthrough obligation beyond the gates.
5. Ship: push the branch, open the PR to main with gh (title from the plan §9 commit shape; body = the per-issue ledger, the gate lines, the layout_review lines, and the look-ruling provenance per capture: #1946 merged for the light ink, #1969 operator-merged for the editor). This PR is NOT merge-held by class — but if stage 2 reported any STOP-rule finding, name the affected capture in the PR body and mark it for the operator. Your scope ends at PR-open: do NOT watch checks, do NOT merge, never touch main.
6. Backlog issues: open/comment autonomously for any out-of-scope finding; list the numbers.
7. Teardown is the DISPATCHER's (agent_dispatch §2) — you only report the worktree path.

Report: verdict, findings (functional + review), what you fixed, PR URL, the worktree path. Never merge; never touch main.
```

## 13. Stage-2 prompt — chunk B (paste-ready; dispatch ONLY after PR #2087 is merged)

```text
You are the stage-2 IMPLEMENTATION agent for chunk B of the golden-coverage batch ("#1971 track-entries list re-baseline + #2083 form-face cell", NEW branch test/ui-track-entries-goldens). PRECONDITION (verify before starting, from the main checkout): gh pr view 2087 --json state,mergedAt reports state MERGED with a timestamp — if not, STOP and report instead of planning (the form face still paints the #2023 sliver; a capture now would pin the defect). Create the worktree per AGENTS §8: git -C /home/viktoria/src/taskboard fetch origin --prune && scripts/worktree-doctor.sh (nonzero exit = a resource floor is breached: STOP and report), then git -C /home/viktoria/src/taskboard worktree add -b test/ui-track-entries-goldens /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-ui-track-entries-goldens origin/main (explicit fetched start point; never <path> main).

LONG-COMMAND DISCIPLINE (binding — full law: docs/agent_dispatch.org §2): (1) The coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle. (2) Any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. (3) Flock deferral: when a gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate. (4) Stage 3's scope ends at PR-open; you do NOT push and do NOT watch CI. (5) Every cargo invocation routes through scripts/memory-gate.sh <command> — never a bare cargo, never --no-verify on hooks. The full suite runs ONLY as: scripts/run-quality-gates.sh cargo nextest run --workspace (the argument form — never the wrapper bare, whose default block runs the coverage trio, #2086). (6) NEVER cargo mutants (operator ruling 2026-12-16). Name the right test binary for every command: --test journey_suites (the list-face re-baseline), --test atlas_suites (the form-face cell), both under -p taskboard-ui-slint.

1. Read AGENTS.md, the plan (.artifacts/plans/2026-12-20-golden-coverage-batch-plan.md — NOTE: read it from THIS chunk's worktree after rebasing the branch onto a main that carries it; if the plan file is absent, take §3.3-3.4, §4, §5, §10 as restated in this prompt and flag the gap in your report), the corpus seams: tests/journeys/golden_visuals.rs (the_track_entries_golden_holds :1578-1701, state_first_task :2696-2712, finish_gap_golden), tests/atlas/legacy_remount.rs (mount_remount_board + finish_remount_cell :252-302 — the custom heads), tests/atlas/common.rs, settle_hooks.rs, harness_selftest.rs, and ui/compositions/track-entries.slint (the form face) + ui/app-window.slint :3541-3555 (the typed invokes).
2. Baseline BEFORE capturing: python3 scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry — record the output as the pre-cell oracle.
3. #1971 first: retarget the mint in the_track_entries_golden_holds onto the walked-into task — let walked = state_first_task(&state); task: walked; task_title from that task — and add the typed precondition get_task_model().track_entries.row_count() == 2 after the TaskTrackEntries dispatch. Update the GoldenMeta fixture string to "golden_state_enriched_at + two closed fixed-instant entries on the walked-into task". Regen: TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites (expected FAIL with the marker). Eyeball the new track-entries-1.0-1000.png: two closed rows, armed deletes, footer add affordance — the ruled list face. Commit: test(ui): the track-entries list golden lands on its walked-into task (#1971) — Closes #1971, the re-baseline cause and the pre/post md5s in the body.
4. #2083 second: hoist mount_remount_board/finish_remount_cell VERBATIM into tests/atlas/common.rs (rename mount_app_window_cell/finish_app_window_cell; legacy_remount.rs consumes the moved definitions — zero body changes; cite the chunk-3 D-2 law in the doc comment). Add the custom-head capture capture_track_entries_form_cell in tests/atlas/surfaces.rs per the plan §3.4: enriched mount, walk NavFocusBoard → NavFirstItem → TaskEdit → TaskTrackEntries, invoke_track_form_add_requested(), the three typed field edits (2026-03-15 / 13:00 / 14:30), typed assert get_track_form_open(), grid CLOSED, then finish_app_window_cell. Register the SETTLE_HOOKS row (Trivial) and the selftest pair row. Regen: TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites (expected FAIL). Eyeball track-entries-form-1.0-1000.png: the fully painted panel, populated fields, no grid. Commit: test(ui): the track-entries form-face golden cell (#2083) — Closes #2083.
5. STOP RULE (binding): if either captured face LOOKS wrong, do NOT commit that golden, do NOT fix any rendering, file/comment a backlog: issue naming the cell, ship the clean capture only.
6. Verify: both binaries without the regen var (green); scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint; then scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per item 3). Post-oracle: python3 scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry — record the delta vs step 2 in your report and the commit body. Known flake: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — comment on the flaky-test issue and re-run; NEVER change that test.
7. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment autonomously; list the numbers.

Report: per-gate results, the exact PNG/sidecar/manifest diffs, the pre/post layout_review delta, any STOP-rule finding, deviations.
```

## 14. Stage-3 prompt — chunk B (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk B of the golden-coverage batch (branch test/ui-track-entries-goldens).

LONG-COMMAND DISCIPLINE (binding — full law: docs/agent_dispatch.org §2): (1) the coverage trio NEVER runs locally. (2) Anything expected over ~5 minutes runs backgrounded with short polls; commit all landed work BEFORE any wait. (3) Flock deferral per the law; the dispatcher runs a deferred gate. (4) YOUR SCOPE ENDS AT PR-OPEN: push, open the PR, report — the dispatcher owns the CI watch, the CLEAN verification, teardown, at-merge closures, AND THIS PR'S MERGE HOLD. (5) Every cargo invocation via scripts/memory-gate.sh <command>; the full suite ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace (argument form — never the wrapper bare, #2086). (6) NEVER cargo mutants. Never --no-verify. Right test binary per command (--test journey_suites / --test atlas_suites, -p taskboard-ui-slint).

1. Read AGENTS.md, the plan, the stage-2 report (with its evidence block — do not re-run what it proves unless you doubt a specific result, then re-run that one thing); rebase onto origin/main (git fetch origin --prune; the rebase dance; --force-with-lease push if history rewrote) and review git diff origin/main...HEAD against the plan's acceptance.
2. Functional focus — the invariants that could silently break: (a) track-entries-1.0-1000.png is the ONLY changed committed PNG, and its cause is exactly the mint retarget (the pre/post md5s in the #1971 commit body; the empty panel → rows panel); (b) the mint is computed via state_first_task — never a hard-coded task id — and the typed precondition guards the walk's subject (a walk-in that landed elsewhere fails loudly); (c) the form-face cell drives the typed invokes, populates ALL THREE fields, keeps the grid CLOSED (the grid's today-highlight is a wall-clock pixel), and asserts get_track_form_open() before the snapshot; (d) the common.rs hoist is body-identical (diff it against its legacy_remount origin — zero behaviour change; legacy_remount compiles against the moved names); (e) SETTLE_HOOKS + selftest pair rows present (the bijection guards pass); (f) diff shape: only tests/goldens/* (2 PNGs, 1 sidecar, manifest) + the five test files; no production file, no mutation-accepted.txt edit; (g) no test weakened; no text assertions; frozen clock + zone pin everywhere.
3. Re-run the compare paths: scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites --test atlas_suites (green = byte-identity re-encode, manifest bijection, comparator holds). NEVER run a TASKBOARD_REGEN_GOLDENS=1 command as a reviewer (it writes files). Then scripts/run-quality-gates.sh cargo nextest run --workspace. Any failure is a finding — fix on the branch.
4. Re-run scripts/ux-coverage.sh on the three plans from the plan §6 (drift check; record counts + exits).
5. Ship: push, open the PR to main (body = the ledger + gates + the pre/post layout_review delta + the statement that this PR is MERGE-HELD: it re-baselines a committed golden and adds the post-#2087 form-face cell — the dispatcher holds it for the operator's render review of both cells). Your scope ends at PR-open.
6. Backlog issues autonomously; list the numbers. Teardown is the dispatcher's.

Report: verdict, findings, fixes, PR URL, worktree path. Never merge; never touch main.
```

## 15. Completion bookkeeping

- At-merge issue closures (the dispatcher): #1947/#1961 close with chunk
  A's merge; #1971/#2083 close with chunk B's merge (the `Closes #N`
  bodies). #2098 (the fixture-targeting law, filed during planning)
  stays open as documentation — chunk B's retarget is its concrete
  half; comment on it at merge time that the retarget landed.
- **Deliberately not dispatched here**: the board-strip-with-colour
  re-baseline option (recorded on #1947, §1.2); any light twins beyond
  the #1437 subset's cadence; geometry sidecars for the remaining
  legacy families (#2008 owns that tail).
- Risk notes: the habit-editor cells' walk (`NavLastItem`) depends on
  today-rows ordering "tasks then habits" (`view_state.rs:2529`) — if a
  future fixture adds a habit-ordering change, the typed preconditions
  fail loudly rather than mis-capture (the D-3 law holding). The
  track-entries-form cell's field texts are capture-site constants —
  no wall-clock byte renders anywhere in it (§1.5).
