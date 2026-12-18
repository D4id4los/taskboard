# Legacy golden geometry sidecars — chunk 11 plan (Decision 26.11, #1879)

- **Date**: 2026-12-18
- **Kind**: compressed stage-1+2 chunk plan (planner and implementer in
  one session per `docs/agent_dispatch.org` §7). Branch
  `feat/legacy-golden-geometry-sidecars`, worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-legacy-golden-geometry-sidecars`
  (created off `origin/main` d45b6baf7).
- **Origin (normative)**: operator ruling 2026-12-16 Decision 26.11 —
  **Option A: ATTACH geometry sidecars to the highest-value legacy
  golden families first** (overrides the report's option-B
  recommendation; `gh issue view 1879 --comments`). Report section
  Q-1879 (`​.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md:427-446`)
  and dispatch plan `.artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md`
  §1/§12. The ruling is FINAL and is the operator acceptance.
- **Not user-visible**: tooling/golden metadata only — no surface
  delta, no new verb/badge/view/setting (`docs/ux_planning.org`
  exemption). **No UX journey plan is required or written**; the
  dispatch plan's chunk-11 row records "n/a — no surface delta". The
  merge-hold render sheet of the GUI chunks does not apply (no
  rendered pixel changes; the byte-identity proof is the visual
  evidence).

## 1. Current state (recorded, with citations)

Everything below was read in this worktree at plan time (= `origin/main`
d45b6baf7).

### 1.1 The sidecar corpus and the gap

- `crates/taskboard-ui-slint/tests/goldens/`: **109 PNGs, 41
  `.geometry.toml` sidecars**. The 41 sidecar stems are exactly the
  atlas cells: today ×10, board ×10, task-view ×14
  (`tests/atlas/primary.rs:73-151`), widget-catalogue ×3
  (`tests/atlas/catalogue.rs:51-55`), and the four Tier S cells
  (`tests/atlas/surfaces.rs:178-191`).
- **68 PNGs carry no sidecar** — the pre-atlas legacy corpus, captured
  by `tests/journeys/golden_visuals.rs` (3831 lines) and the icon
  probe (`tests/probes/icon_probe_tests.rs`). The gap families:
  task-view/today/board scale-extreme leftovers (3.0, 500-height),
  the seven wave-1 surfaces, the labels family, and ~30 single-state
  stems (empty/light/kiosk/editor/confirm variants).
- The analyzer degrades per golden: `load_sidecar`
  (`scripts/layout_review.py:410-428`) reads `<stem>.geometry.toml`
  beside the PNG; absent → `(None, None)` = exactly the pre-geometry
  pixel run (additive contract, self-test pinned). Sidecar-backed
  goldens additionally get the C1 host-edge re-grade
  (`apply_host_edge_regrades`, `:1400+`) and the G1/G2/G3 geometry
  invariants (`:1220-1334`). So geometry coverage == sidecar presence
  == atlas-cell presence, and the legacy corpus is invisible to every
  geometry invariant. That is the stake the ruling closes.
- The atlas regen protocol (the sanctioned minting path):
  `TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
  --test atlas_suites` writes PNG + manifest row + sidecar per cell,
  then fails the run (`tests/atlas/common.rs:94-108,189-212`).

### 1.2 The remount machinery (what the atlas already gives)

- The merged atlas binary `tests/atlas_suites.rs` declares members via
  `#[path]` (`atlas_suites.rs:31-42`); the shared pipeline
  `tests/atlas/common.rs` owns the one ordered capture job — mount →
  typed view escape → precondition → window push → settle → snapshot
  (renderer-presence assert) → dump on the SAME settled frame →
  compare-or-regen + sidecar byte-identity (`common.rs:114-168`,
  `verify_sidecar_against_capture` `:220-233`). `Cell`/`cell()` are
  the explicit-grid mint (`common.rs:39-67`); `SurfaceMeta` carries
  fixture/escape/mount/verify (`common.rs:77-82`).
- The catalogue (`tests/atlas/catalogue.rs:84-171`) is the precedent
  for a custom-headed cell: a probe window that does not ride the
  `AppWindow` mount stages its own head, then reuses the shared tail
  (`write_cell` / `assert_cell_matches_committed` /
  `verify_sidecar_against_capture`).
- The settle law (`tests/atlas/settle_hooks.rs:39-48`): every `fn
  capture_*` under `tests/atlas/` bijects with the `SETTLE_HOOKS`
  table, enforced by
  `harness_selftest::the_settle_hook_table_bijects_with_the_atlas_captures`
  (`harness_selftest.rs:469-477`; extractor `:409-423` — string/comment
  mentions are invisible, so helper fns must simply not be named
  `capture_*`).
- The corpus assertions (`harness_selftest.rs:215-328`):
  `every_atlas_primary_cell_commits_a_reachable_sidecar_pair` and the
  Tier S sibling share `every_cell_pair_table_commits`, which per cell
  pins: hook agreement, PNG present, sidecar parses, `name`, axes ==
  cell triple, design-logical window computed HERE, committed bytes
  re-render byte-identically. It currently pins `sidecar.reachable ==
  true`.
- The orphan backstop `verify_sidecar_corpus`
  (`tests/support/atlas_dump.rs:449-460`): a sidecar stem without a
  PNG is the typed failure; PNGs without sidecars are the tolerated
  non-atlas state (`every_sidecar_bijects_with_the_golden_corpus`,
  `harness_selftest.rs:157-164`, log-not-assert).
- The corpus re-encode pin (`golden_visuals.rs:267-289`): every
  committed PNG re-encodes byte-identically through the harness
  encoder — a regen over unchanged pixels cannot change PNG bytes
  without an encoder-graph move, which is its own deliberate commit.

### 1.3 The wave-1 surfaces' capture shapes (the remount's raw material)

Read in `golden_visuals.rs`; each family captures at scale 1.0, height
900, the frozen clock (`fixture::PINNED_NOW` via `scale_settings`),
under the zone pin:

| family | stems | mount/fixture | walk-in frame | typed precondition | capture fn |
|---|---|---|---|---|---|
| capture-overlay | -1.0-{600,1000,1500} | enriched board | `CaptureQuick` | `get_capture_open` | `:2014-2037` |
| plan-next-day | -1.0-{600,1000,1500} | enriched board | `ViewPlanNextDay` | view == `PlanNextDay` | `:2242-2266` |
| review-walk | -1.0-{600,1000,1500} | `walk_golden_state()` (`:2305-2406`, private) | `ReviewOpen` | `get_walk_model().open` | `:2410-2433` |
| action-menu | -1.0-{600,1000,1500} | enriched board | `AppMenu` + dynamic submenu walk (`MenuNext` × found index, `MenuInvoke`) | `menu_open && menu_active_group >= 0 && submenu rows > 0` | `:2074-2118` |
| search-palette | -1.0-{600,1000,1500} | enriched board | `PaletteSearch` + `press_stroke` "task" | `palette_open && palette rows > 0` | `:2471-2527` |
| settings | -1.0-{600,1000,1500} | enriched + bound Deck binding (`:2568-2577`), custom `UiSettings` with connectors (`:2581-2593`), request-lane dance (auto-listings answered `:2607-2615`, refresh answered `:2625-2653`) | `AppSettings` | view == `Settings` | `:2567-2674` |
| alarm-window | -1.0-{351,600,1500} | enriched + `add_alarm_with_rung`(Alarm) + `deliver_alarm` (`:2714-2726`); **second window**: throwaway AppWindow mount rides the font registration, `AlarmWindow::new()` is the subject (`:2728-2771`) | none (direct head) | `alarm_window_rows` non-empty | `:2714-2816` |

- The alarm stem law (#1390): the mid capture (param 1000) leaves the
  window at its content-sized default — **351×64 realized** — while
  the breakpoint captures force `set_size(width, 64)`
  (`golden_visuals.rs:2772-2793`). Manifest rows record
  `height = 64` (`tests/goldens/manifest.toml:242-245,338-341,380-383`).
- The manifest rows for all 21 stems carry the exact fixture/state
  strings quoted above (`tests/goldens/manifest.toml:212-417`); the
  upsert (`support/golden_manifest.rs:205-278`) re-renders a matched
  row in place through `toml_edit`, so an equal-content regen should
  be byte-identical — verified by hash anyway (§5, D7).

## 2. The priority list (the ruling's "highest-value first", settled)

**Scope = the seven wave-1 surfaces, every committed stem of each (21
cells → 21 sidecars).** These are exactly the ruling's named set ("the
wave-1 breakpoint overlays") — `surfaces.rs:257-272`
(`WAVE1_BREAKPOINT_STEMS`) enumerates the same seven surfaces as the
wave-1 audit list. Full-family coverage (not only the 600/1500 audit
pair) because the analyzer reads sidecars per PNG stem: covering a
family at two-thirds of its stems leaves the regular-axis goldens
pixel-only and closes the honesty gap only partly. Per-family value:

1. **settings** (600/1000/1500) — the densest form surface (connection
   cards + roster rows); alignment (A2), gap-ladder (G2) and host-edge
   re-grades have the most material here.
2. **search-palette** (600/1000/1500) — the highest-frequency overlay;
   the 600 compact palette is the classic host-edge/overflow risk.
3. **action-menu** (600/1000/1500) — the two-tier fly-out; overlay
   positioning + submenu overflow live at the breakpoints.
4. **review-walk** (600/1000/1500) — the guided overlay; onboarding
   traffic on every fresh device.
5. **plan-next-day** (600/1000/1500) — a full view with drag-target
   placement boxes (geometry-sensitive by construction).
6. **capture-overlay** (600/1000/1500) — the quick-capture modal over
   the scrim.
7. **alarm-window** (351/600/1500) — the second window: the geometry
   invariants get their first non-AppWindow host beyond the catalogue,
   including a sub-minimum (351×64) window whose sidecar honestly
   records `reachable = false` (the #1462 arithmetic, as computed).

## 3. Decisions

- **D1 — the remount is a new atlas member**:
  `tests/atlas/legacy_remount.rs`, declared in `atlas_suites.rs`.
  Three surfaces ride the shared `per_cell_capture` verbatim
  (capture-overlay, plan-next-day, review-walk — static escapes +
  typed preconditions fit `SurfaceMeta` exactly); four run custom
  heads in the catalogue's style (action-menu's dynamic submenu walk,
  search-palette's `press_stroke` typing, settings' connectors +
  request-lane dance, alarm-window's second-window head) and reuse the
  shared tail (`write_cell` / `assert_cell_matches_committed` /
  `verify_sidecar_against_capture`). The settle law holds: seven new
  `capture_*_cells` fns, each with a `SETTLE_HOOKS` entry (all
  `Trivial` — none of the seven runs an extent-report pipeline).
- **D2 — no fixture duplication**: `walk_golden_state` moves from
  `golden_visuals.rs` to `tests/support/fixture.rs` (pub) — the
  shared fixture module both binaries already consume; the journey
  binary calls `fixture::walk_golden_state()`. One definition, two
  consumers (the review trap "no duplicated fixture source"). The
  settings bound-Deck mint stays a small named fn in the member with
  its reason (the mint is inline in the legacy capture; extracting it
  would churn the legacy binary for no behaviour gain), and the alarm
  fixture is composed from existing `fixture::` constructors — no new
  fixture code.
- **D3 — pixel ownership does not move**: the legacy corpus binary
  keeps capturing/comparing the 21 PNGs; the member adds the geometry
  half. Both binaries compare the same stems co-existing (the chunk-2
  precedent: board/today/task-view stems are compared by both sides
  since the atlas took over the mid-scale grids).
- **D4 — the mint path is the sanctioned regen, scoped**: the seven
  new hold-tests run once with `TASKBOARD_REGEN_GOLDENS=1` so
  `write_cell` mints exactly the 21 sidecars (the run fails afterwards
  by design). PNGs and `manifest.toml` are hash-proven byte-identical
  before/after and restored if not — the committed diff of the mint
  commit is the 21 new `.geometry.toml` files and nothing else.
- **D5 — reachability as computed, not pinned true**: the remount
  corpus test needs the 351×64 alarm cell to record
  `reachable = false` (351 < 480 logical — the #1462 minimum). The
  shared body `every_cell_pair_table_commits` gains a reachability-law
  parameter: the existing primary/Tier-S tests keep `== true` (their
  sub-grids are reachable by construction — unchanged semantics), the
  new `every_atlas_remount_cell_commits_a_sidecar_pair` asserts
  `sidecar.reachable == (logical_width >= 480 && logical_height >= 400)`
  computed from the cell axes — the same arithmetic re-proven per
  cell, honest for sub-minimum windows.
- **D6 — the atlas law rules the frame order**: the custom heads
  settle (trivial) after the window push and before BOTH the snapshot
  and the dump (`common.rs` §2.3's load-bearing order), even where the
  legacy capture pumped its last advance before the resize. The
  comparator against the committed PNGs is the arbiter that this
  yields the same settled frame (it did for every chunk-2/3 cell).
- **D7 — sidecar byte-identity is the live guard**: every suite run
  re-dumps the remounted frames and re-renders the committed sidecars
  byte-identically (`verify_sidecar_against_capture`) on top of the
  pixel compare — if a later chunk (e.g. wave chunk 10's button
  border) re-baselines any of these PNGs, the member fails loudly
  until the sidecar is re-minted. Chunk 10 has NOT landed
  (origin/main d45b6baf7 has no textbutton-resting-border commit), so
  no rebase-over is needed today; the dispatcher owns the ordering.

## 4. Named tests (the chunk's red→green contract)

- `the_capture_overlay_remount_cells_hold`,
  `the_plan_next_day_remount_cells_hold`,
  `the_review_walk_remount_cells_hold`,
  `the_action_menu_remount_cells_hold`,
  `the_search_palette_remount_cells_hold`,
  `the_settings_remount_cells_hold`,
  `the_alarm_window_remount_cells_hold` — per family: the shared job
  captures, the committed PNG matches (pixel half, already green at
  the red step), the sidecar re-renders byte-identically (geometry
  half, red until the mint).
- `every_atlas_remount_cell_commits_a_sidecar_pair` (D5) — the
  corpus-level pin over all 21 cells.
- Existing guards that must stay green unchanged:
  `the_settle_hook_table_bijects_with_the_atlas_captures` (new
  entries), `every_sidecar_bijects_with_the_golden_corpus`,
  `every_committed_sidecar_parses_with_typed_fields` (the 21 new
  files join automatically), `the_manifest_bijects_with_the_golden_corpus`,
  `the_committed_corpus_reencodes_byte_identical` (the byte-identity
  canary for the mint).

(No ux-coverage nominations exist for this chunk — no UX journey plan,
no user-visible capability; §"Not user-visible".)

## 5. Tasks (self-standing commits, compile order)

1. **docs(plan)** — this file. No code.
2. **test(ui): the wave-1 remount member** — move `walk_golden_state`
   to `support/fixture.rs`; add the member with the seven cell tables,
   the metas/frame fns, the seven `SETTLE_HOOKS` entries; generalize
   the corpus-assertion body (D5) and add the remount corpus test.
   **RED evidence**: the seven hold tests + the corpus test fail
   naming the missing sidecar files (`atlas sidecar … readable`) —
   after the pixel half already passed on the way there, which is the
   proof the remount renders the landed pixels.
3. **chore(goldens): mint the 21 sidecars** — scoped regen (D4);
   hash-prove all 109 PNGs + `manifest.toml` byte-identical (restore
   on any drift — the canary
   `the_committed_corpus_reencodes_byte_identical` predicts none);
   delete any `manifest.toml.lock` leftover. **GREEN**: all named
   tests pass; the diff is exactly 21 new `.geometry.toml` files.

Acceptance evidence after task 3 (report, nothing lands):
- `git diff origin/main --stat` shows only the member + suite decl +
  settle entries + fixture move + 21 sidecars (+ this plan).
- SHA-256 proof table for PNGs + manifest before/after regen.
- One `scripts/layout_review.py --geometry` findings excerpt showing
  the invariants now reporting over new families (e.g. settings-1.0-600
  / action-menu-1.0-600 / alarm-window-1.0-351 G-finding or a clean
  zero, either is evidence).

## 6. Goldens

- **No PNG changes. No manifest changes.** The only golden-tree delta
  is +21 new `<stem>.geometry.toml` files (§5 task 3). No golden
  re-baseline, no regen of existing cells (the scoped nextest filter
  runs only the seven remount tests). If any hash drifts anyway, that
  is a STOP-and-diagnose, not a silent restore-and-continue.

## 7. Explicit non-goals

- `scripts/layout_review.py` untouched (option B dropped by the
  ruling): no findings-report coverage-split writer, no analyzer edit
  of any kind.
- No invariant/production code change; no `scripts/mutation-accepted.txt`
  edit (no Rust production code changes at all).
- The rest of the legacy corpus stays sidecar-less this wave:
  labels family (submenu/overlay/form-open), icon-probe (probe-tier
  window), focus-overlay(+light), due-editor-datepicker,
  recur-editor-modal/detach-armed, confirm-strips,
  settings-account-cascade-overlay, kiosk-*, the scale-extreme
  leftovers (board-3.0-*, today-3.0-*, task-view-{0.5,1.5,3.0}-500,
  task-view-3.0-900), and the single-state stems (board-empty,
  today-empty, review-empty(+light), search-palette-empty,
  board-overflow, board-drag-indicator, track-entries,
  today-two-column(+light), today-light, today-habits(-kiosk),
  task-view-light/-focus-cell/-overdue-banner, settings-light,
  board-light, focus-overlay-light, review-ledger, notification).
  Candidates for a later wave; not decided here.
- No fixture moves beyond D2; the legacy capture bodies stay as they
  are (the walk-in logic is re-declared in the member as the remount
  itself — that IS the chunk's work, not duplication of fixtures).

## 8. Deviations from the dispatch prompt

- Plan filename dated `2026-12-18` (prompt 11.1 sketched
  `2026-12-17`): the compressed stage runs today; AGENTS §7 dates are
  actual dates.
- Stage-1 and stage-2 run as one session (the dispatch message's
  COMPRESSED instruction); prompt 11.3 (review/push/PR) is not this
  agent's — no push, no PR.

## 9. Post-review deviation (2026-12-19): the staging unified (the
SonarCloud gate)

The required SonarCloud check failed on this chunk's PR (#2010):
`new_duplicated_lines_density` = 19.0% (threshold 3%) — the member
re-implemented the journey binary's capture staging nearly verbatim
(flagged blocks: the action-menu walk-in 25/27 lines, the
search-palette walk 20/20, the settings mint + `UiSettings` 27/27,
the settings request dance 42/42 (all `legacy_remount.rs` ↔
`golden_visuals.rs`), the alarm snapshot head 18/19
(`legacy_remount.rs` ↔ `catalogue.rs`), and the moved
`walk_golden_state`'s hand-built Task literal 25/17
(`fixture.rs` ↔ the sqlite suite's and the journeys' Task-literal
boilerplate)). Two plan statements are thereby superseded:

- **D2's "the settings bound-Deck mint stays a small named fn in the
  member"** — it does not: the mint, the connector `UiSettings`, both
  walk-ins, and the request dance are now ONE definition in the new
  shared module `tests/support/legacy_walks.rs`, consumed by BOTH
  binaries (the journey binary's `golden_visuals` calls the same
  functions; only the capture tails differ, per D3). The cascade
  golden's inline copy of the same mint/settings/drain staging was
  rewired onto the shared definitions for the same reason.
- **§7's "the legacy capture bodies stay as they are (the walk-in
  logic is re-declared in the member)"** — they do not stay: the
  re-declared walk-ins failed the >3% new-code gate, so the walk-in
  logic now lives once in `support::legacy_walks.rs` and the member
  calls it. This mirrors the atlas' own chunk-2 precedent
  (`common.rs`'s module doc).

Also landed in the dedup commit: the custom-window snapshot head is
now `common::snapshot_with_presence_assert` (one definition, the
catalogue and the remount's alarm cell call it), and
`fixture::walk_golden_state` composes through `fixture`'s own mint
helpers (`board`/`stack`/`task`, the `triage_state` idiom) instead of
hand-built struct literals. Goldens untouched: no `.png` and no
`manifest.toml` byte changed (the PR diff still carries only the 21
new `.geometry.toml` sidecars); the remount, catalogue, and
golden-visuals suites re-verified green in normal mode after the
refactor.
