# Legacy golden geometry sidecars (the wave-1 deferral tail) — Plan & Agent Prompts

- **Date**: 2026-12-23
- **Kind**: single-chunk plan — three-stage agent prompts (planning →
  execution → review) for attaching `.geometry.toml` geometry sidecars to
  the 49 remaining sidecar-less legacy golden stems (issue #2008, the
  deferral tail of Decision 26.11 / #1879). Test-harness and
  golden-corpus work only; nothing a user of the app can see. No code in
  this commit.
- **Origin (normative)**: issue #2008 + its count-correction comment;
  Decision 26.11 (#1879) and the wave-1 chunk plan
  `.artifacts/plans/2026-12-18-legacy-golden-geometry-sidecars-plan.md`
  (its §3 D1–D7 decisions and §9 SonarCloud lesson bind this chunk
  verbatim); the atlas harness law
  (`docs/testing_strategy.org` §7 Tier 3, the regen law as amended by
  PR #2273 / #2171).
- **Status**: READY — dispatchable after PR #2273
  (`test/golden-regen-guard-2026-12-22`, all checks green, queued to
  land) merges: stage 2 uses its wrapper
  (`scripts/regen-atlas-goldens.sh`) and its `run_capture_job(job, …)`
  call-site spelling. Nothing else is gated; the deliberately **not**
  dispatched items are #2175, #2274, #2284 and #2105 (§7).

## 0. Measured facts (origin/main `2d9cc285b`, 2026-12-23)

Re-measure everything at stage-2 start; never trust these numbers blind.

### 0.1 The inventory and the exact sidecar-less set (49 stems)

Method (quote it in the stage-2 report, re-run it at stage-2 start):

```sh
cd crates/taskboard-ui-slint/tests/goldens
grep -c '\[\[golden\]\]' manifest.toml          # 118 matches, one in the header comment → 117 rows
ls *.png | wc -l                                # 117
ls *.geometry.toml | wc -l                      # 68
comm -23 <(ls *.png | sed 's/\.png$//' | sort) \
         <(ls *.geometry.toml | sed 's/\.geometry\.toml$//' | sort)   # the sidecar-less set
```

Measured at `2d9cc285b`: **117 manifest rows ↔ 117 PNGs (bijective, zero
diff), 68 sidecars, 0 orphan sidecars, 49 sidecar-less stems.** The
issue body said 48 and its comment corrected to 47 (2026-12-18, at
109 PNGs / 62 sidecars); the corpus has grown since (#2268's plan
already recorded 68/117) — **49 is today's number**. The drift law:
count at stage-2 start; the tail is whatever `comm` prints that day.

The 49 stems, grouped (axes from `manifest.toml`; `reachable` is the
#1462 arithmetic `width/scale ≥ 480 && height/scale ≥ 400`, computed):

| family (cells) | stems | reachable |
|---|---|---|
| scale-extreme leftovers: `board-3.0-{600,1000,1500}`, `today-3.0-{600,1000,1500}`, `task-view-{0.5,1.5,3.0}-500`, `task-view-3.0-900` | 10 | all false (12 unreachable total, see below) |
| single-state AppWindow stems (24): `board-empty`, `today-empty`, `review-empty(+light)`, `search-palette-empty`, `board-overflow`, `board-drag-indicator`, `track-entries`, `today-two-column(+light)`, `today-light`, `board-light-{0.5-600,1.0-1000}`, `today-habits(-kiosk)`, `task-view-light/-focus-cell/-overdue-banner`, `settings-light`, `review-ledger`, `notification`, `kiosk-board/today-0.5-1000`, `settings-0.5-1000` | 24 | 23 true, `notification-3.0-1000` false |
| editor/overlay stems (8): `focus-overlay(+light)`, `due-editor-datepicker`, `recur-editor-modal`, `recur-editor-detach-armed`, `confirm-strip-danger/success`, `settings-account-cascade-overlay` | 8 | all true |
| labels family: `labels-submenu`, `labels-overlay`, `labels-form-open(+light)` | 4 | all true |
| icon-probe: `icon-probe-{0.5,1.0,3.0}-392` | 3 | `0.5` true (784×936), `1.0` false (392×468), `3.0` false (130×156) |

12 stems are sub-minimum (`reachable = false` honest recording; the D5
`ReachableLaw::AsComputed` machinery already exists,
`harness_selftest.rs:322-384`).

Every stem has a live capture site in
`tests/journeys/golden_visuals.rs` (the trap: most stems are minted
programmatically — `light_path` :1133, `kiosk_golden_path` :733,
`wave2_golden_path`, `probe_edge_golden` — so map stems to walks by
reading the capture fns, not by grepping stem literals). Key sites:
`the_settings_golden_holds_at_half_scale` :2533 (settings-0.5),
`the_focused_cell_golden_pins_the_ring` :411 (focus-cell),
`capture_kiosk` :740, `the_notification_golden_holds` :840,
`the_focus_overlay_golden_holds` :1020, `capture_light` :1142 (all
`-light` stems), `the_settings_account_cascade_overlay_golden_holds`
:1380, `the_today_two_column_wide_golden_variant_exists` :685,
`the_track_entries_golden_holds` :1618, `the_board_overflow_scrollbar_golden_holds`
:1772, `the_review_empty_golden_holds` :1810, `the_review_ledger_golden_holds`
:1876, `capture_labels_submenu` :2168, `the_task_view_overdue_banner_golden_holds`
:2717, `the_due_editor_datepicker_golden_holds` :2874,
`the_labels_overlay_golden_holds` :2944, `the_labels_form_open_golden_holds`
:3016, `wave2_habits_state` :3064, `the_today_habits_golden_holds` :3119,
`the_today_habits_kiosk_golden_holds` :3164, `the_recur_editor_modal_golden_holds`
:3217, `the_recur_detach_strip_golden_holds` :3286,
`the_confirm_strip_danger_golden_holds` :3340,
`the_confirm_strip_success_golden_holds` :3386, `the_board_empty_golden_holds`
:3480, `the_today_empty_golden_holds` :3523,
`the_search_palette_empty_golden_holds` :3565,
`the_board_drag_indicator_golden_holds` :3653. The icon-probe stems live
outside golden_visuals: `tests/probes/icon_probe_tests.rs` (`p5_the_probe_golden_holds`
:259, `probe_edge_golden` :303 — the same budget comparator and manifest
upsert as the rest of the corpus).

### 0.2 How the 21 wave-1 sidecars were produced (the mint protocol)

Decision 26.11's wave (`feat/legacy-golden-geometry-sidecars`, landed;
mint commit `257fda2f2`): a new atlas member
(`tests/atlas/legacy_remount.rs`) re-mounts each committed stem in the
atlas binary at its committed axes; the shared pipeline
(`tests/atlas/common.rs`) mounts → walks in → typed precondition →
window push → settle → snapshot (renderer-presence assert) → dump on
the SAME settled frame → compare-or-regen. The mint itself was a
**scoped regen** over the new capture jobs only
(`TASKBOARD_REGEN_GOLDENS=1`), whose `write_cell`
(`common.rs:277-300`) writes PNG + manifest row + sidecar and whose run
then **fails at its marker by design** ("a regen run can never pass",
`common.rs:104-107`).

Can a sidecar be minted WITHOUT re-encoding its PNG? No — `write_cell`
always rewrites all three artefacts. What makes zero-PNG-byte-movement
provable anyway, in three independent layers:

1. **The standing corpus canary** `the_committed_corpus_reencodes_byte_identical`
   (`golden_visuals.rs:234-256`): every committed PNG re-encodes
   byte-identically through the harness encoder (decode+encode only, no
   renderer, no clock) — the committed bytes are a fixed point of the
   encoder, so an encoder-graph move is excluded while the canary is
   green.
2. **The pixel compare**: the remount capture pixel-compares the fresh
   snapshot against the committed PNG (`assert_cell_matches_committed`,
   `common.rs:262-269`) at the corpus budgets (luma/chroma cell grids,
   8/255 — `golden_compare.rs:54-62`) BEFORE any regen is attempted;
   passing compare = the fresh frame is within tolerance of committed.
3. **The mechanical proof**: the wave-1 protocol (its plan §5 task 3,
   mint commit body) — sha256 of every PNG + `manifest.toml` (+ here:
   every existing sidecar) before and after the mint; empty diff = zero
   bytes moved; any drift = restore + STOP-and-diagnose.

**What a byte difference would mean**: NOT encoder drift (excluded by
layer 1) — the freshly rendered frame's pixels differ from the
committed pixels inside the compare's tolerance (a render drift on this
machine or a staging bug in the new walk-in). That is the STOP
condition (§5): the run is abandoned, the tree restored, the frame
diagnosed; if the drift is real and unexplained, the PR does not open —
the corpus hold law applies (operator render review).

The manifest: `support::golden_manifest::record` (`golden_manifest.rs:205-265`)
upserts the matched row in place through `toml_edit` (format- and
order-preserving), so an equal-content upsert re-renders the file
byte-identically — *provided the new cell tables carry the committed
rows' `fixture`/`state` strings verbatim* (the wave-1 precedent:
`legacy_remount.rs:58-79` constants). A manifest diff after the mint
means a provenance string disagreed — fix the string, never the
manifest. The `manifest.toml.lock` regen sidecar is deleted after the
mint (the module doc's leftover rule, `golden_manifest.rs:11-16`).

### 0.3 What the corpus oracle and the guards enforce today

- **Bijection guards**: `the_manifest_bijects_with_the_golden_corpus`
  (`golden_visuals.rs:259-281`) — manifest rows ↔ PNGs, axes vs decoded
  dimensions; `every_sidecar_bijects_with_the_golden_corpus`
  (`harness_selftest.rs:157-164`) — every sidecar stem carries its PNG,
  PNGs without sidecars are the log-not-assert tolerance (this
  tolerance is what let the tail exist); `verify_sidecar_corpus`
  (`atlas_dump.rs:451`) is its typed pure half.
- **Per-cell pair guards**: `every_cell_pair_table_commits_under`
  (`harness_selftest.rs:336-425`) pins per committed cell: settle-hook
  agreement, PNG present, sidecar parses, `name`, axes == cell triple,
  design-logical window computed at the assert site, committed bytes
  re-render byte-identically, reachability per the chosen law. Entry
  points: primary (`:215`), Tier S (`:234`), the wave-1 remount
  (`every_atlas_remount_cell_commits_a_sidecar_pair`, `:276`,
  `AsComputed`).
- **The settle bijection**: `the_settle_hook_table_bijects_with_the_atlas_captures`
  (`harness_selftest.rs:571-579`) — every `fn capture_*` under
  `tests/atlas/` needs exactly one `SETTLE_HOOKS` row
  (`settle_hooks.rs:40-75`); the `capture_` prefix is reserved (the
  #1874 trap: helpers must not start with it).
- **The live byte-identity guard** `verify_sidecar_against_capture`
  (`common.rs:308-321`): every suite run re-dumps the remounted frame
  and re-renders the committed sidecar byte-identically — once a
  sidecar exists, any PNG re-baseline fails loudly until the sidecar is
  re-minted (wave-1 D7).
- **Today's analyzer output** (read-only, no build), quoted with its
  commit:

  ```
  $ python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry
  analyzed 117 goldens: 3153 findings        # at origin/main 2d9cc285b, 2026-12-23
    A1: 1207  A2: 708  T1: 564  M1: 17  C1: 22  Q1: 1  I1: 59  G1: 24  G2: 549  G3: 2
  ```

  Split by sidecar presence (from `--out` findings): the 68 sidecar-ful
  stems carry **all** G findings (G1 24, G2 549, G3 2) and C1 8; the 49
  sidecar-less stems produce **zero** G findings and carry C1 14, A1
  507, A2 313, T1 267, M1 7, I1 59 — pixel-half only. The `--geometry`
  flag's own contract (`layout_review.py --help`): "consume the
  committed `<stem>.geometry.toml` sidecar beside each PNG when
  present: G1/G2/G3 element-rect findings join the pixel catalogue and
  witnessed real-clip C1 runs re-grade host-edge. Goldens without a
  sidecar behave as today." So per family, a sidecar buys: the G
  element-rect invariants (alignment/overflow/gap-ladder at element
  precision) and the host-edge re-grade for the 14 C1 findings on 10
  stems (`board-3.0-1000/1500`, `board-drag-indicator`, `board-empty`,
  `board-overflow`, `confirm-strip-danger/success`, `kiosk-board-0.5`,
  `labels-submenu`, `notification-3.0`); sub-minimum stems additionally
  get honest `reachable = false` metadata the rubric reads.

### 0.4 The post-#2273 regen spelling (this chunk lands after PR #2273)

PR #2273 (#2171) adds the single-job regen guard + wrapper:
`scripts/regen-atlas-goldens.sh <job> [<job>...]` — per job, one gated
nextest run with `TASKBOARD_REGEN_GOLDENS=1 TASKBOARD_REGEN_JOB=<job>`
filtered to that job; the harness refuses any other regen spelling
BEFORE rendering or writing (`regen_job_contract`, `RegenRefusal`;
`run_capture_job(job: &'static str, capture)` — the job literal is the
capture test's own fn name at every call site). Each job's run fails at
its marker by design; the working-tree diff is the review artefact;
follow with an unfiltered compare-only run (no env vars). Raw
`TASKBOARD_REGEN_GOLDENS=1` invocations are FORBIDDEN (the #2146
incident class).

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 (this chunk, the only one) | #2008 whole tail (49 stems) | `test/legacy-golden-geometry-sidecars-2026-12-23` | `tests/atlas/legacy_tail.rs` (new member), `tests/support/legacy_walks.rs` (+ the journey binary rewired), `tests/atlas/settle_hooks.rs`, `tests/atlas/harness_selftest.rs`, `atlas_suites.rs`, +49 new `.geometry.toml`; no PNG bytes, no manifest bytes, no existing sidecar bytes | no UX plan in origin — no surface delta (`docs/ux_planning.org` exemption; the wave-1 plan §"Not user-visible" recorded the same ruling) | L |

**Dependency graph**: gated ONLY on PR #2273 landing (the wrapper +
`run_capture_job(job, …)` spelling; queued to land — stage 2 verifies,
see the prompt's precondition). Independent of #2175, #2274, #2284,
#2105 in behaviour; textual-conflict notes in §7. Default dispatch
order: stage 2 → stage 3 as soon as #2273's merge is visible on
`origin/main`.

**Dispatch mechanics**: one agent session per prompt (2.1 → 2.2 →
stage 3), in the existing worktree
`../taskboard-WT-test-legacy-golden-geometry-sidecars-2026-12-23` on
branch `test/legacy-golden-geometry-sidecars-2026-12-23` (already
created off fetched `origin/main` by the dispatcher; if missing,
recreate per AGENTS §8 with `-b` off the fetched `origin/main` — never
on `main`, never reusing a landed branch name: `…-v2` instead). Any
agent creating or recreating a worktree runs
`scripts/worktree-doctor.sh` from the main checkout first — nonzero
exit stops the chunk. Stage 3 removes the worktree as its final handoff
task (the dispatcher owns teardown verification).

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
   apart; the dispatcher's full §10 suite counts as ONE slot toward the
   ≤3 cap. Bench/measurement worktrees live outside the
   `taskboard-WT-*` glob. Docs-only stages count toward the cap. Any
   real build (>~1 min) and the pre-commit hook's clippy step route
   through `scripts/memory-gate.sh`; the full §10 suite keeps
   `scripts/run-quality-gates.sh` (argument form only). *Mutations
   only in dedicated mutation work* (operator ruling 2026-12-16):
   stage-2 and stage-3 agents never run `cargo mutants`.
   *Two-mode routing*: builds and the hook's clippy step route
   gated-hold; self-capped long runs route `memory-gate.sh --preflight`
   only; never hold the gate lock across a multi-hour run. Gate
   deferral follows item 3.
7. **UI-crate specificity (this chunk's additive law)**: named element
   changes re-mint sidecars, so the stage gate is the WHOLE UI-crate
   suite, never a subset:
   `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`.
0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

## 2. Chunk 1 — the deferral tail (`test/legacy-golden-geometry-sidecars-2026-12-23`)

- **Covers** (normative): issue #2008's full stem set as measured at
  stage-2 start (49 at plan time, §0.1); wave-1 plan §3 D1–D7 (the
  remount member, shared staging, pixel-ownership, scoped-regen mint,
  AsComputed reachability, frame order, live byte-identity) and §9
  (the SonarCloud extraction law) carried over verbatim; the #2171
  regen contract (§0.4). Explicit non-goals: **no PNG byte moves; no
  manifest byte changes; no existing-sidecar changes; no
  `scripts/layout_review.py` edit; no analyzer/grading changes; no
  production (non-test) code changes; no new goldens (no new manifest
  rows); #2175's task-rule pair-guard row NOT here (its own issue);
  #2274's `goldens_dir` dedup NOT here; #2284's doc rule NOT here (a
  comment with this chunk's facts instead); #2105's gallery cell NOT
  here.**
- **Deliverable**: the new atlas member + shared-staging extraction +
  table rows + the 49 minted sidecars, as ONE branch with THREE
  standalone commits (§3 commit plan).
- **Acceptance** (stage 3 reviews against this checklist):
  1. The stage-2-start inventory re-run matches §0.1's method; the
     stage-2 report quotes the day's count.
  2. RED evidence: each new hold test fails naming the missing sidecar
     file (`atlas sidecar … readable`) AFTER the pixel compare on the
     same frame passed — the wave-1 §5 protocol proving the remount
     renders the landed pixels.
  3. The mint's sha256 proof: all 117 PNGs + `manifest.toml` + all 68
     existing sidecars byte-identical before/after (empty diff table in
     the report; restore + STOP on any drift, §5's law).
  4. `git diff origin/main --stat` shows exactly: the new member, the
     suite declaration, `settle_hooks.rs` rows, `harness_selftest.rs`
     pair rows, the `legacy_walks.rs`/`golden_visuals.rs` extraction
     pairing, the plan file, and 49 new `.geometry.toml` files —
     nothing else.
  5. Guards green unchanged: `the_settle_hook_table_bijects_with_the_atlas_captures`,
     `every_sidecar_bijects_with_the_golden_corpus`,
     `every_committed_sidecar_parses_with_typed_fields` (the 49 join
     automatically), `the_manifest_bijects_with_the_golden_corpus`,
     `the_committed_corpus_reencodes_byte_identical`, plus the whole
     UI-crate suite (§1 item 7).
  6. The corpus oracle after-totals quoted with the commit: same
     command as §0.3; the expected direction is MORE findings (the G
     invariants join the 49 stems; the 14 C1 findings re-grade
     host-edge where witnessed) — a DECREASE in total findings needs a
     written explanation in the stage-2 report (it would mean the
     analyzer read fewer goldens, not that the corpus got better).
  7. No text assertions introduced; every new test asserts typed
     outcomes/structure; no sleeps; the settle law holds (every new
     `capture_*` fn has a `SETTLE_HOOKS` row; today's extreme cells
     settle `TodayFacts`, everything else `Trivial` — none of the tail
     runs an extent-report pipeline beyond today's).

### 3.1 The change inventory (stage-2 order)

1. **Commit A — `test(ui): the legacy-tail remount member (#2008)`**
   (TDD, RED first):
   - Extract the tail families' walk-in/staging logic ONCE into
     `tests/support/legacy_walks.rs` (the existing shared staging
     module; the wave-1 §9 law: the journey binary and the atlas member
     both consume the shared definitions; only the capture tails
     differ). Rewire the journey binary's `the_*_golden_holds` fns to
     call the shared walks with their own `capture_golden` tails —
     pixel ownership does not move (D3). This is the SonarCloud
     gate-clean shape: the moved bodies' old copies are deleted in the
     same commit, so the new lines' only twins are other new lines.
   - New member `tests/atlas/legacy_tail.rs`, declared in
     `atlas_suites.rs`: cell tables (the `cell()`/macro mint, one row
     per stem, axes exactly §0.1's; `state`/`fixture` strings = the
     committed manifest rows verbatim) + capture jobs in the wave-1
     shape — the board/today/task-view extremes ride the
     `primary.rs`-verbatim metas (`BOARD_META`/`TODAY_META`/`TASK_VIEW_META`,
     today settling `TodayFacts`); the single-state and editor/overlay
     families ride custom heads over the shared walks + the shared
     tail (`mount_app_window_cell`/`finish_app_window_cell`); the
     icon-probe family rides the catalogue's probe-window mechanism
     (`include!(concat!(env!("OUT_DIR"), "/icon_probe.rs"))`, the
     catalogue's stage-scale-before-show head, `snapshot_with_presence_assert`,
     the shared tail).
   - `settle_hooks.rs`: one `SETTLE_HOOKS` row per new capture fn
     (job fn names unique across the atlas target — the #2171
     leaf-name law).
   - `harness_selftest.rs`: the new tables join the existing
     `every_atlas_remount_cell_commits_a_sidecar_pair` pairs array
     (`ReachableLaw::AsComputed` — 12 sub-minimum stems record
     `false` honestly).
   - Naming law: new capture fns are `capture_<family>_cells` and get
     settle rows; helpers never start with `capture_` (#1874).
2. **Commit B — `chore(goldens): mint the legacy-tail geometry sidecars (#2008)`**:
   the scoped regen via the wrapper, one invocation per new job
   (§0.4's contract; each run fails at its marker — expected), then the
   sha256 proof (before/after over all PNGs + manifest + existing
   sidecars; restore + STOP on drift), delete `manifest.toml.lock` if
   left, then the unfiltered compare-only run (no env vars) green.
   **GREEN**: all new hold tests + the pair assertion + the whole
   UI-crate suite green.
3. **Commit C — if the stage-2 report needs it** — none planned; the
   plan file itself landed in this stage-1 commit. Any correction is
   its own `docs(plan): …` commit per the commit law.

### 3.2 Golden ledger (exact)

| Artefact | expected delta |
|---|---|
| `*.png` | **zero byte moves** (117 files unchanged) |
| `manifest.toml` | **zero byte changes** (upserts re-render identical rows; the `state`/`fixture` strings are verbatim constants) |
| existing `*.geometry.toml` (68) | **zero byte changes** |
| new `*.geometry.toml` | **+49 files** (harness-generated, `capture` = the mint date) |
| everything else | the §3.1 code files only |

**STOP condition**: any PNG byte (or manifest/existing-sidecar byte)
moves during the mint → restore the tree, diagnose the drift (§0.2's
three layers tell you which), and if the drift is a real render change,
STOP the chunk and report: the corpus hold law then applies — the PR is
HELD for the operator's render review, and the chunk report says why.
The plan EXPECTS the additions-only ledger → merge class **on green**
(not held); the hold is the exception path, not the expectation.

### 3.3 Named tests (the chunk's red→green contract)

New hold tests, one per capture job (names follow the family; stage 2
fixes the exact fn names when the job enumeration settles — every name
lands in `SETTLE_HOOKS` and the pairs array):
`the_board_scale_extreme_cells_hold`, `the_today_scale_extreme_cells_hold`,
`the_task_view_extreme_cells_hold`, `the_labels_family_cells_hold`,
`the_editor_overlay_cells_hold`, `the_single_state_cells_hold`,
`the_icon_probe_tail_cells_hold` (or a finer split — one job per
coherent walk-in staging is the wave-1 granularity; 7–16 jobs total is
the expected band). The corpus assertion
`every_atlas_remount_cell_commits_a_sidecar_pair` grows the new pairs.
Existing guards listed in Acceptance item 5 must stay green UNCHANGED —
no weakening of any assertion.

## 4. Stage prompts (paste-ready)

### Prompt 2.1 is THIS stage (done): the plan commit
`docs(plan): the legacy golden geometry sidecars tail chunk (#2008)` —
this file, only `.artifacts/plans/` touched.

### Prompt 2.2 — stage 2 (implementation)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2008 ("the legacy golden geometry sidecars tail", branch test/legacy-golden-geometry-sidecars-2026-12-23) in the taskboard repo. Your worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-legacy-golden-geometry-sidecars-2026-12-23 (recreate per AGENTS §8 with git worktree add -b off the FETCHED origin/main if missing; run scripts/worktree-doctor.sh from the main checkout first — nonzero exit = STOP and report). Every shell command starts with cd into that worktree (the cwd resets every call). Check git rev-parse --abbrev-ref HEAD and git status --short before touching anything. NEVER read or measure code in /home/viktoria/src/taskboard (stale main, stale scripts).

PRECONDITION: PR #2273 (test/golden-regen-guard-2026-12-22, #2171) must be landed: git fetch origin && git log origin/main --oneline | head -30 shows the guard commit (test(ui): the atlas regen's single-job guard), scripts/regen-atlas-goldens.sh exists, and crates/taskboard-ui-slint/tests/atlas/common.rs's run_capture_job takes (job: &'static str, capture). If not landed: STOP and report instead of implementing.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent; your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe, ~4–6 min; background + poll with useful work between polls). (2) Your scope ends at landing: no push, no PR. (3) Any command you expect to exceed ~5 minutes runs backgrounded with short interleaved polls and useful work between polls — and you commit all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage. (4) Every cargo invocation routes through scripts/memory-gate.sh (or scripts/run-quality-gates.sh in argument form for the full suite); never bare cargo; never --no-verify; never the coverage trio; never cargo mutants. (5) The dispatcher verifies your landed state before stage 3.

1. Read AGENTS.md, docs/testing_strategy.org §7 (Tier 3 + the #2182 journey regen law), docs/agent_dispatch.org, the wave-1 origin plan .artifacts/plans/2026-12-18-legacy-golden-geometry-sidecars-plan.md (§3 D1–D7 + §9 are normative for you), and this chunk plan .artifacts/plans/2026-12-23-legacy-golden-geometry-sidecars-plan.md §0–§4.

2. Re-measure the inventory (§0.1's method, quote the day's counts in your report). Fetch the branch if the plan's neighbours landed: the tail set is whatever comm prints today; new sidecar-ful stems that appeared since plan time are REMOVED from your cell tables, new sidecar-less stems ADDED (same laws).

3. Implement §3.1 Commit A exactly, TDD: extract the tail walks ONCE into tests/support/legacy_walks.rs and rewire the journey binary's the_*_golden_holds fns onto the shared walks (their capture_golden tails stay; pixel ownership does not move); new member tests/atlas/legacy_tail.rs; SETTLE_HOOKS rows for every new capture fn; the pairs array of every_atlas_remount_cell_commits_a_sidecar_pair grows (ReachableLaw::AsComputed). HARD RULES: SPDX header AGPL-3.0-only on new test files; no new unsafe (the crate forbids it nowhere but keep it out anyway); no tokio::time::sleep in tests; typed preconditions before window pushes (the D-3 law); cell state/fixture strings = the committed manifest rows verbatim (legacy_remount.rs:58-79 precedent); helpers never named capture_* (#1874); job fn names unique across the atlas target (#2171 leaf law); no text assertions; the 12 sub-minimum stems record reachable=false honestly. RED evidence per hold test: it fails naming the missing sidecar file AFTER the pixel compare passed on the same frame (quote the failure lines). Commit A standalone and green-in-itself EXCEPT the new hold tests' geometry half (the missing sidecars) — that is the RED state the mint commit turns GREEN; the pre-commit hook (fmt+clippy via the memory gate) must pass.

4. Mint §3.1 Commit B: scripts/regen-atlas-goldens.sh <job> for each new job, one invocation per job (each expected to fail at its marker; the wrapper prints this). Before the mint: sha256sum ALL PNGs + manifest.toml + all existing sidecars > /tmp/before.sha. After: sha256sum again > /tmp/after.sha; diff must be EMPTY. Any drift: git restore the drifted files, diagnose per plan §0.2's three layers, and if the drift is a real render change STOP and report (the corpus hold law: the PR would be HELD for the operator's render review — say why in the report). Delete manifest.toml.lock if the mint left one. Then the unfiltered compare-only verify: scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites (no env vars) green, and the whole UI-crate suite scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast green. FORBIDDEN: any raw TASKBOARD_REGEN_GOLDENS=1 spelling; regen of any pre-existing job; editing any sidecar by hand; editing scripts/layout_review.py.

5. Evidence in your report: the inventory counts at start; RED lines per new hold test; the sha256 proof table (file count + empty diff statement); GREEN per-gate results; the corpus oracle totals after the mint, same command as plan §0.3, quoted with the commit sha — expect MORE total findings (the G invariants join the 49 stems; a DECREASE needs a written explanation); git diff origin/main --stat exactly matching Acceptance item 4.

6. No push, no PR — shipping is stage 3's task. Backlog issues: open/comment autonomously on backlog: issues for any out-of-scope finding (AGENTS §7 standing authorization — "no push" never means "no issues"); search first with gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all; report the numbers. If a sidecar's rows look wrong: the guards define truth — the drop rule (rows with neither id nor label are dropped, atlas_dump.rs:57) and the traversal semantics (#2284's three precedents: named elements inside widget definitions surface; named elements in composition definitions surface; named instances under app-window conditional mounts may not) — never hand-edit a sidecar; fix the walk-in or stage the element; escalate genuinely ambiguous cases to the report.

Report: per-gate results, the sha256 proof, the oracle before/after totals, every deviation from the plan and why, issues filed/commented.
```

### Prompt 2.3 — stage 3 (review + ship)

```text
You are the stage-3 REVIEW agent for chunk #2008 ("the legacy golden geometry sidecars tail", branch test/legacy-golden-geometry-sidecars-2026-12-23) in worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-legacy-golden-geometry-sidecars-2026-12-23. Every shell command starts with cd into that worktree. NEVER touch /home/viktoria/src/taskboard or any other taskboard-WT-* directory.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent; your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe, ~4–6 min; background + poll with useful work between polls). (2) Your scope ends at PR-open: you rebase, review, fix, push, open the PR, and report — you do NOT watch CI; the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. (3) Any command you expect to exceed ~5 minutes runs backgrounded with short interleaved polls; commit all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. (4) Every cargo invocation routes through scripts/memory-gate.sh (or scripts/run-quality-gates.sh in argument form); never bare cargo; never --no-verify; never the coverage trio; never cargo mutants.

1. Read AGENTS.md, docs/testing_strategy.org §7, the wave-1 origin plan (.artifacts/plans/2026-12-18-legacy-golden-geometry-sidecars-plan.md §3/§9), and this chunk plan (.artifacts/plans/2026-12-23-legacy-golden-geometry-sidecars-plan.md) — the code-quality mandate below applies to you.

2. Begin by rebasing onto main: git fetch origin --prune; git rebase onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicate commits; resolve only real conflicts); push --force-with-lease if history was rewritten (never plain --force).

3. Review the full branch diff versus the post-rebase base (git diff origin/main...HEAD) against the plan's Acceptance checklist (§2) and these FUNCTIONAL TRAPS, named from the wave-1 precedent: (a) the diff shape — ONLY the §2 Acceptance item 4 files; any PNG or manifest byte in the diff is a BLOCKER (the ledger law; the sha256 proof must be in stage 2's report — re-run it yourself: sha256 both sides of the mint commit's parent tree vs the mint commit tree for the goldens dir); (b) no test weakened — the existing guards green UNCHANGED, no assertion relaxed, no tolerance widened; (c) the extraction is one-definition (the wave-1 §9 SonarCloud lesson) — a verbatim re-declared walk-in in the atlas member is a finding; run the local stand-in python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no counted: line reports more than 0 new lines (quote the exact lines); (d) the settle law — every new capture fn has exactly one SETTLE_HOOKS row; helpers not named capture_*; job names unique; (e) cell tables carry the committed manifest state/fixture strings verbatim; (f) reachable recorded as computed for the 12 sub-minimum stems (12 false at plan time; recount); (g) no text assertions, no sleeps, typed preconditions.

4. Code-quality mandate (verbatim, binding): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.

5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups; every commit standalone and hook-green).

6. Ship: push the branch, open the PR to main with gh. PR title: test(ui): the legacy-tail geometry sidecars (#2008) (adjust the type if the dominant commit is chore(goldens)); body: Closes #2008 only; name #2175/#2274/#2284/#2105 as related, untouched by this PR; paste the ledger table (49 new sidecar files, zero PNG/manifest/existing-sidecar byte moves, sha256-proven), the oracle totals before/after with the commit shas, and the merge-class sentence: expected ON GREEN (additions-only ledger); a held PR only on the §3.2 STOP path. Then STOP — the dispatcher watches CI.

7. Backlog issues: open/comment autonomously for any out-of-scope finding (AGENTS §7 standing authorization); report the numbers.

8. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-test-legacy-golden-geometry-sidecars-2026-12-23 (everything is pushed; the branch target dir under /var/tmp/taskboard-target/ survives; a resuming round starts …-v2, never the landed branch). Confirm via git worktree list that the removed path was the intended one. (If the dispatcher instructs otherwise, the dispatcher owns teardown.)

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the dupscan lines, worktree-removed confirmation. Never merge; never touch main.
```

## 5. Golden ledger & merge class

Stated in full at §3.2/§3.3: **new sidecar files only (+49), zero PNG
byte moves, zero existing sidecar changes, zero manifest changes,
sha256-proven before/after the mint; STOP (and then HOLD for the
operator's render review, the chunk report saying why) on any PNG byte
move.** The plan expects the additions-only ledger, so the expected
merge class is **on green** — no hold, no render sheet (the wave-1
ruling: "the merge-hold render sheet of the GUI chunks does not apply —
no rendered pixel changes; the byte-identity proof is the visual
evidence"). CI's Code Coverage job stays the coverage oracle (never a
local trio run); the SonarCloud duplication gate is the PR's live risk
and is pre-checked with dupscan (stage 3, item 3c).

## 6. Needs a ruling

Does a user see it: **no** — golden-corpus metadata, test harness and
shared test staging only; no verb/badge/view/setting changes (the
`docs/ux_planning.org` exemption; the same ruling recorded for wave 1).
Under the dispatcher's standing authorisation (2026-12-23) the
dispatcher may take the recommended option for this internal-only chunk
and record it on the issue.

1. **The cut.** (a) One chunk, all 49 stems in one PR (recommended);
   (b) two chunks — the 46 AppWindow-class stems first, the 3
   icon-probe stems as a small follow-up (the probe-window remount is a
   different mechanism and cleanly separable); (c) by issue-body family
   groups (~4–5 PRs). **Recommendation: (a).** Reasons: the wave-1
   precedent (21 stems, 7 walk-in shapes) landed as one chunk and one
   PR, reviewed with exactly one iteration (the SonarCloud extraction);
   the .rs review load is one coherent pattern (member + tables +
   settle/pair rows) reviewed once, while the sidecar diff is
   harness-generated and guard-pinned (parse + pair + byte-identity +
   the canary) so a reviewer samples it rather than reads it; the
   append-only central tables (`SETTLE_HOOKS`, the pairs array) are
   textually conflict-prone across sequential PRs, and each extra PR
   pays the full three-stage + CI round (~1 hour wall clock each);
   effort:medium (1–3 chunks) fits one chunk. Cost of (a) stated
   honestly: one PR carrying ~49 generated files (~20–28k TOML lines)
   plus ~1–2k .rs lines — the largest golden-corpus PR so far, but the
   guards carry the truth and CI's rounds are paid once. If the
   operator prefers (b), the icon-probe family splits out with zero
   rework (its cells and jobs are independent).
2. **Sequencing question, named as a plan premise, not re-decided
   here**: this chunk lands AFTER PR #2273 (#2171's regen guard +
   wrapper) — a recorded dispatch-sequencing premise, not a new policy
   question. No ruling requested.
3. **Not rulings, deliberately**: #2284 (the sidecar id-minting doc
   rule) is documentation work with its own issue — this chunk does not
   need it to land first (the mint is machine-owned and guard-verified;
   §0.2/§3.1); #2175 (the task-rule pair-guard row) and #2274 (the
   `goldens_dir` dedup) are their own one-line issues and stay out of
   this chunk's diff.

## 7. Completion bookkeeping

- **Closes**: #2008 (the PR body's `Closes #2008`; the issue's
  remaining-stems list is empty after the mint — stage 2 re-runs §0.1's
  comm and the count is 0).
- **Deliberately not dispatched here**: #2175 (add
  `capture_alarm_window_task_rule_cells`/`ALARM_TASK_RULE_CELLS` to the
  remount pair assertion — a pre-existing one-line gap, its own
  effort:low issue; if it lands first, this chunk's pairs-array edit
  rebases trivially — both are appends to the same array, no semantic
  conflict); #2274 (the duplicated `goldens_dir` helper;
  `harness_selftest.rs:120-122` is untouched by this chunk's edits);
  #2284 (document the id-minting rule; independent, either order —
  this chunk comments its facts there); #2105 (the gallery visual
  oracle; would add its own cell + sidecar — append-only table
  conflicts at most, either order).
- **What opens next**: nothing — the corpus is then fully sidecar'd
  (117/117); the analyzer's geometry mode covers every committed stem;
  future named-element work reads sidecar coverage as a whole-corpus
  fact. The log-not-assert tolerance in
  `every_sidecar_bijects_with_the_golden_corpus` (the sidecar-absent
  count line) could graduate to an assertion only by a later operator
  ruling — deliberately not proposed here (it would reverse the
  recorded tolerance decision; the count line already does its job).
