# [Plan] Golden-coverage chunk C — the task-view mid-scale short cell, the settings enabled-buttons golden, the walked-subject law (#1837, #2032, #2098)

- **Date**: 2026-12-22
- **Kind**: stage-1 plan for one chunk (three low-effort golden-corpus
  issues, one branch `test/golden-coverage-chunk-c-2026-12-22`, one PR).
  Test-corpus work: one new atlas cell, one new atlas custom-head cell,
  the layout analyzer's height-axis re-grade, one typed invariant pin +
  the law's documentation. **No production code changes** — every diff
  lives under `crates/taskboard-ui-slint/tests/`,
  `scripts/layout_review.py`, `docs/testing_strategy.org`, and the
  PNG/sidecar/manifest files the harness regen writes.
- **Origin**: the golden-coverage batch plan
  (`.artifacts/plans/2026-12-20-golden-coverage-batch-plan.md`, on
  `main`) §15 schedules exactly these three issues as chunk C; its §1.1
  (corpus mechanics), §4 (the look-wrong STOP rule), §5 (the golden
  ledger), §6 (UX coverage) and §7 (mutation accept-list) are the law
  this chunk inherits. Issues: #1837 (residual), #2032 (the Decision-53
  vehicle), #2098 (the walked-subject law's remaining half). All three
  are `p3`/`testing`/`effort:low`/`scope:existing`.
- **Verdict per issue**:

| Issue | Verdict | Class | Look-ruling status |
|---|---|---|---|
| #1837 | PLANNED — both residuals (a) the `task-view-1.5-700` cell and (b) the analyzer height re-grade | pure addition + a latent analyzer guard | n/a — the cell is an additional axis of the ruled task-view face; the guard changes no committed grade (measured, §5) |
| #2032 | PLANNED — `settings-enabled-1.0-1000`, a new committed golden | pure addition | RULED — operator ruling 2026-12-19 Decision 53, option a (`.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`, Decisions 47–59): a committed settings golden with ENABLED normal buttons |
| #2098 | PLANNED — the law lands as a doc comment + a typed invariant pin + a docs pointer | test + docs addition | n/a — no pixel changes |

  No issue is NEEDS-DESIGN. Both new cells are pure additions (no
  committed PNG changes), so the PR carries no re-baseline; it is
  nevertheless **MERGE-HELD** under the golden-changing-PR law (§8) for
  the operator's render review of the two new cells.

## 1. Premises (all measured on this tree — `origin/main` @ `666e0ac3d`, branch `test/golden-coverage-chunk-c-2026-12-22`, worktree `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-golden-coverage-chunk-c-2026-12-22`)

### 1.1 Corpus mechanics (batch §1.1 re-verified, plus the regen-date fact)

- Two capture binaries over the one committed set
  `crates/taskboard-ui-slint/tests/goldens/` (115 PNGs committed): the
  journey binary (`--test journey_suites`) captures through
  `capture_golden` with no sidecar; the atlas binary
  (`--test atlas_suites`) captures through
  `common::per_cell_capture` / the custom heads
  (`tests/atlas/common.rs:114-168`, `:205-256`) with PNG + manifest
  upsert + `<stem>.geometry.toml` sidecar, and the sidecar
  byte-identity pin per run (`common.rs:308-321`). Regen fails by
  design (`assert_regen_marker` / `common.rs:104-107`).
- **The regen-date law (the one-cell-job pattern's reason)**: the regen
  path (`common::write_cell`, `common.rs:277-300`) re-renders and
  rewrites the sidecar with the per-RUN minted capture date
  (`minted_capture_date`, `common.rs:351-353` = today). A regen run
  filtered to a capture job rewrites EVERY cell of that job, so any
  committed sibling in the job gets its `capture` header date-bumped.
  Measured: all 15 committed `task-view-*` atlas sidecars carry the
  single batch landing date `2026-12-14` (one whole-table regen), while
  `habit-edit-1.0-1000` carries `2026-12-21` — chunk A landed its cells
  as one-job-per-cell and the targeted regen touched exactly one cell.
  **Therefore every new cell in this chunk rides its OWN one-cell
  capture job** (the chunk-A #1961 pattern), and the targeted regen
  (§7) touches exactly the new cell's files. `git status --short
  crates/taskboard-ui-slint/tests/goldens/` must list exactly the four
  new corpus files plus `manifest.toml`.
- Manifest bijection: `the_manifest_bijects_with_the_golden_corpus`
  (`golden_visuals.rs`) and the corpus re-encode
  (`the_committed_corpus_reencodes_byte_identical`) must stay green.
- The atlas structural obligations per new capture fn: a `SETTLE_HOOKS`
  row (`tests/atlas/settle_hooks.rs:40-67`, bijectively enforced) and a
  `(capture fn, CELLS)` pair row in the matching corpus assertion
  (`tests/atlas/harness_selftest.rs:215-306`).

### 1.2 The oracle, BEFORE (measured 2026-12-22 on this tree)

`python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry`:

```
analyzed 115 goldens: 3086 findings
  A1: 1175
  A2: 697
  T1: 552
  M1: 17
  C1: 22
  I1: 59
  G1: 24
  G2: 537
  G3: 3
```

Per grade (`--out` parse): accept-as-legacy 1791, fix-now **1**
(the C1 `labels-submenu-1.0-1000`), fix-later 1294. The C1 22 split:
21 accept-as-legacy (thumb / chrome-speck / host-edge / width
fixture-noise causes), 1 fix-now. **The width re-grade's height twin is
latent**: no committed C1 grade is decided by the height axis (the one
fix-now sits at height/scale = 900 ≥ 400; the 21 accept-as-legacy flip
through other causes), so landing the guard changes NO committed grade.

### 1.3 #1837 — the residual, scope-decided

- **Residual (a), confirmed open**: `task-view-1.5-700` is absent
  (`tests/goldens/` has no such stem; `TASK_VIEW_CELLS` at
  `tests/atlas/primary.rs:136-151` fixes Tier H at scales {0.5, 1.0}).
  REACHABLE: width 1000/1.5 ≈ 666.7 ≥ 480, height 700/1.5 ≈ 466.7 ≥
  400 (the manifest header's law; `app-window.slint:207-208` min
  480/400 px × base-scale). The issue's own comment names it "one cell
  in the atlas's own convention".
- **Residual (b), confirmed open**: the C1 fixture-noise re-grade in
  `scripts/layout_review.py` (`grade_for`, :1545-1613) re-grades ONLY
  the width axis (`design_width < MIN_INTERACTIVE_LOGICAL_PX` = 480;
  `grade_for` at `scripts/layout_review.py:1545`, the C1 severing
  branch :1576-1596); no height guard exists. Chunk 4's `--geometry`
  mode landed without
  it, so this chunk is the issue's remaining vehicle.
- **Scope decision: BOTH belong in this chunk.** Justification:
  1. Both residuals are the same tracking issue's named remainder, and
     both are effort-low sized; splitting them off to a second dispatch
     round for a few lines of analyzer guard is ceremony.
  2. (b) is analyzer tooling (the corpus's own oracle), not product
     code — the "no production code" discipline this chunk inherits
     governs `crates/*`; the issue's own proposed direction names the
     analyzer guard as one of its two dispositions.
  3. (b) is **latent on today's corpus** (§1.2): it changes no
     committed grade, cannot perturb the oracle line or any stage-3
     check, and is load-bearing the moment a future capture commits a
     sub-minimum-height window — exactly the #1836 situation the width
     guard documents.
  4. (a) and (b) are one theme: the reachable-only law — the cell ADDS
     a reachable sample the grid missed; the guard stops unreachable
     samples from ever grading as product defects.
- **The explicit non-goal (kept off the chunk)**: the legacy
  `task-view-*-500` journey row stays committed untouched — its mixed
  reachability (`task-view-0.5-500` reachable at logical height 1000;
  `task-view-1.5-500` at ≈333 and `task-view-3.0-500` at ≈167
  unreachable) is the issue's wider subject, and the chunk-2 landing
  note on the issue already ruled the row "stays committed but is NOT
  extended". With (b) landed, the unreachable members' potential
  severing-class C1 findings disposition as fixture noise at the
  grading layer — the issue's own alternative disposition — and the
  closing comment names this so nothing silently drops (§10).
- **The cell's capture shape is the one-cell job, NOT a
  `TASK_VIEW_CELLS` row** (§1.1's regen-date law): a row in the
  15-cell table would make the only available regen filter (the matrix
  job's test name) rewrite all 15 sidecars and date-bump 14 committed
  ones. The issue comment's "the settle table and corpus assertion need
  no change" assumed the shared job; the one-cell job needs one
  `SETTLE_HOOKS` row and one pair row instead — the chunk-A #1961
  precedent (`capture_habit_edit_readonly_cell` + `HABIT_EDIT_READONLY_CELLS`).

### 1.4 #2032 — the enabled-buttons staging, verified to the gate level

- **The committed staging is busy + invalid-draft** (verified on the
  committed `settings-1.0-1000.png`, not just the issue's text): the
  status line renders the busy outcome ("Working…" — the blue dot +
  `SettingsOutcome::Busy` tone, `settings-view.slint:976-982`), and
  every normal TextButton in frame is disabled and borderless:
  `Sign in` (y≈450), the connection card's `Remove` (y≈507), the
  files-board row actions `Switch to Sync via this Connection` /
  `Sync via this Connection` / `Restore` (y≈632/694), `Disconnect`
  (y≈836).
- **The mechanism, traced**: the committed staging rides
  `settings_request_dance` (`tests/support/legacy_walks.rs:256-304`).
  Its refresh click (`invoke_settings_refresh_clicked`) sets
  `pending = Some(ListRemote)` and the busy outcome
  (`adapter/settings.rs:1787-1822`); the reply the dance answers is the
  FIRST queued `ListRemoteBoards` — a settings-visit auto-list, whose
  oneshot belongs to the `auto_listings` lane, NOT to the parked
  `replies` lane — so `drain_setting_replies` finds the refresh's own
  reply still empty, `pending` never clears (`settings.rs:190-215`
  clears it only when the parked reply settles), and `busy` stays true
  into the snapshot. `SettingsModel.busy` disables every settings op
  (`settings.rs:814-819`; the view gates: connection-card `Remove`
  `settings-view.slint:1272`, files-board row action `:1440`,
  `Restore` `:1450`, `Disconnect` `:1450`-arm — all
  `!SettingsModel.busy`-gated). `Sign in` additionally needs
  `save-enabled` (`settings-view.slint:1219`), which is
  `pending.is_none() && draft_valid(&draft)`
  (`adapter/settings_vm.rs:172-174`); the committed draft is empty
  (the PNG shows the three placeholders — server
  `https://cloud.example.com`, username `alice`, password
  `paste the app password` — `settings-view.slint:1178-1205`), so it
  stays false even with the pending cleared.
- **The enabled law being pinned** (the Decision-53 subject): the
  normal TextButton's ALWAYS-ON rest border
  (`ui/widgets/text-button.slint:77-118` — enabled rest paints
  `Theme.border`, disabled keeps the borderless R-1 posture; label ink
  `Theme.text-primary` enabled vs `Theme.text-secondary` disabled,
  `:125`). On today's `main` the border law is landed
  (`183560ec1`, an ancestor of `origin/main`), so an enabled normal
  button is a bordered, primary-ink button — the committed corpus pins
  that paint on NO settings frame (the cascade-overlay golden's row
  actions stay disabled there too). Note: `Next differing ›`
  (`settings-view.slint:1040`) is `TextButtonSize.compact` — a
  different size class, outside the normal-button law's subject; it
  may render its own posture in both cells.
- **The recipe's staging (§3.2)**: the same settings furniture with
  NOTHING in flight (no manual refresh click at all — auto-lists ride
  the `auto_listings` lane and never set `pending`,
  `adapter/replies.rs:183-231`, `:518-560`) and a VALID draft staged
  through the typed `settings-field-edited` seam (indices 1=server,
  2=username, 3=password, `adapter/settings.rs:1293-1312`; every edit
  calls `push_settings`, so `save-enabled` updates live). The typed
  preconditions (the D-3 law) assert `!busy` and `save-enabled` BEFORE
  the snapshot, so a staging that drifts fails loudly instead of
  pinning another all-disabled frame.
- The new cell is an ADDITION at a NEW stem
  (`settings-enabled-1.0-1000`); `settings-1.0-{600,1000,1500}` and
  `settings-light-1.0-1000` stay byte-untouched. The atlas custom-head
  style (the settings mount needs the requests lane + the divergence
  `UiSettings`, exactly `capture_settings_cells`,
  `tests/atlas/legacy_remount.rs:324-356`).

### 1.5 #2098 — the law's remaining half

- The retarget landed (PR #2107, commit `241c328b1`): the track-entries
  mint computes its subject with `state_first_task`
  (`golden_visuals.rs:1615`) and asserts a typed row-count precondition
  (the doc comment at `:1599-1604` already cites "#1971, the #2098
  law"). The helper (`golden_visuals.rs:2780-2795`) has five call
  sites — the track-entries mint, `stage_daily_series_on_first_task`
  (`:2760`), the two labels stagings (`:2835`, `:2905`).
- The premise, re-verified: the enriched fixture's dev stack carries
  the fixed low UUID `0xC001` and its board `0xD001`
  (`tests/support/fixture.rs:823` / `:819`), sorting before every
  `uuid::now_v7()`
  id, so `state_first_task` resolves to the dev board's long-title
  task while `fx.task0` is the main board's first task — "the walk's
  subject" and "`fx.task0`" are different tasks.
- **Law home decided (mechanical over prose)**:
  1. **The doc comment ON `state_first_task`** — the single sanctioned
     subject resolver; every walk-subject author must visit it (or
     copy a call site that cites it). The comment carries the WHY (the
     fixed-UUID ordering), the law (compute the subject here, never
     mint on `fx.task0`, for any `NavFirstItem` walk), the typed
     precondition obligation, and the citations (#1971, #2098).
  2. **A typed invariant pin test** — the premise as a failing test:
     `state_first_task(&enriched) != fx.task0` (plus the lowest
     `StackId` is the dev stack), so a fixture change that silently
     flips the premise fails the suite and forces re-derivation
     instead of re-corrupting a golden. This is the DESIRED law (the
     fixture's fixed UUIDs are the constant), not a
     `currently_pins` debt marker.
  3. **One paragraph in `docs/testing_strategy.org` §7** (the UI
     tiers section, beside Tier 3's golden-corpus rules) — the
     discoverability pointer to the helper and the pin, for authors
     who start from the docs.
  - Rejected alternatives: a new fixture constructor that hides
    `Fx` (proliferates a second fixture path; `state_first_task`
    already is the one resolver), and re-plumbing `capture_golden`
    with a mandatory verify hook (a wide refactor of every journey
    capture — far over effort:low). "No production code" holds: the
    diff is `tests/journeys/golden_visuals.rs` +
    `docs/testing_strategy.org`.

### 1.6 Sibling overlap and sequencing (measured 2026-12-22)

- **PR #2170** (`chore/ui-probes-dir-2026-12-21`, OPEN, queued):
  moves the 47 compiled probes to `crates/taskboard-ui-slint/probes/`,
  edits `build.rs`, `tests/atlas/catalogue.rs` (an `include_str!` path
  only), `tests/inventory/severing_census.rs`,
  `tests/probes/icon_probe_tests.rs`, `ui/views/today-view.slint`
  (a COMMENT-only hunk — zero pixel effect),
  `scripts/check_slint_tokens.py`, and three docs files including
  `docs/testing_strategy.org`. **Verdict: no pixel-affecting overlap;
  the only shared file with this chunk's predicted diff is
  `docs/testing_strategy.org` (different sections)**. Stage 2's step 0
  (`git fetch origin --prune && git rebase origin/main`) absorbs it
  when it lands; if a same-section conflict appears, resolve in
  #2170's favour and re-apply this chunk's paragraph. None of this
  chunk's corpus/test files (`primary.rs`, `legacy_remount.rs`,
  `settle_hooks.rs`, `harness_selftest.rs`, `support/legacy_walks.rs`,
  `golden_visuals.rs`, `scripts/layout_review.py`, the goldens) is in
  #2170's diff.
- **The brief's "PR #2146" does not exist** — GraphQL resolves no PR
  2146. The habit-edit goldens' re-baseline is owned by OPEN **issue**
  #2146 (the seven unlabeled checkboxes; `needs-design` — the
  operator's label-form ruling), and PR #2103 (which LANDED
  `habit-edit-1.0-1000` / `habit-edit-readonly-1.0-1000`) merged
  2026-12-21T13:37Z. This chunk touches neither file — no overlap
  either way. Reported as a brief correction in the final report.
- **Known flake**: `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  (#1888) — if it fails: comment the observation on the flaky-test
  issue, re-run once, NEVER change the test.

### 1.7 Mutation accept-list

`grep` of every file this chunk touches against
`scripts/mutation-accepted.txt` (290 rows): zero hits — no
`layout_review`, no `tests/atlas` / `tests/journeys` /
`tests/support` paths, no corpus paths. No accept-list pins apply; the
chunk touches no `src/` production file, and agents never edit
`scripts/mutation-accepted.txt`. No `cargo mutants` anywhere (AGENTS
§10, operator ruling 2026-12-16).

### 1.8 UX coverage

A golden capture adds no user-visible capability (the AGENTS §7
exemption; test coverage of existing screens is `scope:existing`) — no
new UX journey plan is written. The applicable existing UX journey
plans, with this session's gate runs (`scripts/ux-coverage.sh <plan>
--gate`, a SHELL script — recorded exit codes and lines; stage 3
re-runs both as a drift check and expects these exact lines):

| Surface | UX journey plan | Gate line | Exit |
|---|---|---|---|
| settings connections / sign-in (#2032) | `.artifacts/plans/2026-11-14-settings-connections-ux-plan.md` | checks: 73, FOUND: 55, MISSING: 1, AMBIGUOUS: 0, BOUND: 17, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0 | 1 |
| task detail / task-view face (#1837) | `.artifacts/plans/2026-11-14-task-editing-ux-plan.md` | checks: 105, FOUND: 53, MISSING: 17, AMBIGUOUS: 34, BOUND: 1, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0 | 1 |

(Exit-column correction, stage 3 2026-12-22: the originally recorded `0`
was impossible with these lines — `--gate` returns 1 whenever
MISSING + AMBIGUOUS + INVENTORY-MISS + UNNOMINATED is nonzero
(`scripts/ux-coverage.sh`, unchanged since #1727, 2026-12-02), and both
plans carry standing MISSING/AMBIGUOUS rows. The LINES are the drift
oracle — they re-measured identical at review; the gate's exit 1 flags
those plans' standing debt, not chunk-caused drift.)

(#2098 and the analyzer guard are engine/harness-side; no surface, no
plan.)

## 2. Branch / PR

One branch, one PR: `test/golden-coverage-chunk-c-2026-12-22`, cut off
`origin/main` @ `666e0ac3d`, worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-golden-coverage-chunk-c-2026-12-22`.
The PR is **MERGE-HELD**: it adds two committed goldens, so the
operator reviews the rendered cells before merge (§8's body format).

## 3. The work (exact recipes)

### 3.1 #1837(a) — the `task-view-1.5-700` atlas cell

- **Files**: `tests/atlas/primary.rs` — a one-cell table
  `TASK_VIEW_MID_SHORT_CELLS` (the `task_view_cells!` macro, one row:
  `("task-view-1.5-700", 1.5, 1000, 700)` — `Trivial` settle,
  `TASK_VIEW_STATE` verbatim), the capture fn
  `capture_task_view_mid_short_cell` (the
  `capture_task_view_cells` body shape: one
  `common::per_cell_capture` over the shared `TASK_VIEW_META`), and
  the `#[test] fn the_task_view_mid_short_atlas_cell_holds()` through
  `common::run_capture_job`. A doc comment on the new table names the
  one-cell-job reason (§1.1's regen-date law) and cites the chunk-A
  #1961 precedent. `tests/atlas/settle_hooks.rs` — the
  `("capture_task_view_mid_short_cell", SettleHook::Trivial)` row.
  `tests/atlas/harness_selftest.rs` — the pair row
  `("capture_task_view_mid_short_cell",
  crate::primary::TASK_VIEW_MID_SHORT_CELLS)` in
  `every_atlas_primary_cell_commits_a_reachable_sidecar_pair`
  (the `PinnedTrue` list — the cell is reachable by construction).
- **The capture itself needs no new code**: `TASK_VIEW_META`'s walk
  (`NavFocusBoard → NavFirstItem → TaskEdit` over
  `mount_enriched_board`) and the trivial settle are the shared
  definitions; the cell only adds the axes.
- **Regen + verify (the targeted spelling, ONE run)**:

```sh
TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites the_task_view_mid_short_atlas_cell_holds
# expected: FAILS with the atlas regen marker after writing the cell's files
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites
# expected: green — the whole atlas corpus compares + sidecar-bijects
```

- **Eyeball** `task-view-1.5-700.png` against its twins
  (`task-view-1.0-700`, `task-view-1.5-900`): the task detail header /
  summary / description regions at the mid-scale short window, nothing
  clipped, no sliver. **STOP rule** (batch §4): any wrong-looking face
  → do not commit the golden, do not fix rendering, file/comment the
  finding, ship the clean captures.

### 3.2 #2032 — the `settings-enabled-1.0-1000` cell

- **Files**: `tests/support/legacy_walks.rs` — the new
  `settings_rest_dance(driver, handle, requests_rx)` helper beside
  `settings_request_dance` (the settings staging stays one-home, the
  D-2 law), with its doc naming the difference: nothing in flight, the
  settings-visit auto-lists answered empty, no outcome line. It also
  hosts the two typed precondition asserts' facts (busy/save-enabled)
  or returns the handle for the caller to assert — stage 2 picks the
  shape that keeps the asserts at the capture site (the D-3 law keeps
  preconditions visible where the snapshot is taken).
  `tests/atlas/legacy_remount.rs` — the one-cell table
  `SETTINGS_ENABLED_CELLS` (`remount_cells!`: `settings-enabled-1.0-1000`,
  1000×900, the new state string), the capture fn
  `capture_settings_enabled_cell` (the `capture_settings_cells` mount
  shape + the rest dance + the draft staging + the typed preconditions
  + `common::finish_app_window_cell`), the
  `#[test] fn the_settings_enabled_atlas_cell_holds()`, and — if the
  two settings jobs' shared ~20-line mount block would trip the
  SonarCloud new-code duplication gate — the extracted private
  `mount_settings_ui(driver, scale, &mut requests_rx) -> UiHandle`
  consumed by BOTH settings jobs (the chunk-3 D-2 law: one definition;
  cite it in the helper's doc comment).
  `tests/atlas/settle_hooks.rs` — the
  `("capture_settings_enabled_cell", SettleHook::Trivial)` row.
  `tests/atlas/harness_selftest.rs` — the pair row in
  `every_atlas_remount_cell_commits_a_sidecar_pair` (the
  `ReachableLaw::AsComputed` list — reachability 1000×900 at scale 1.0
  re-proven by arithmetic).
- **The staging, step by step** (the capture fn's body):
  1. Mint `support::legacy_walks::bound_deck_enriched_state()` and
     mount with `settings_divergence_ui(scale 1.0)` — the settings
     staging's ONE fixture definition (committed corpus posture,
     #2017) — with the requests lane's receiving half kept.
  2. `support::legacy_walks::drain_mount_auto_listings(&mut rx)` +
     `handle.drain_auto_listings()` (the dance's opening half).
  3. `handle.dispatch_action(ActionId::AppSettings)`; one
     `driver.advance_time(0)`; typed precondition:
     `get_current_view() == View::Settings`.
  4. Answer-and-drain loop: while
     `Ok(UiRequest::ListRemoteBoards { reply, .. }) = rx.try_recv()`,
     `reply.send(Ok(Vec::new()))`; then `handle.drain_auto_listings()`
     and one more `advance_time(0)`. NO manual refresh click — nothing
     ever enters the `pending` machine, so `busy` stays false (the
     auto-list lane never sets it, §1.4).
  5. Stage the valid draft through the typed seam —
     `handle.window().invoke_settings_field_edited(1, "https://deck.example")`,
     `(2, "alice")`, `(3, "app-password")` (indices per
     `adapter/settings.rs:1293-1312`; values ASCII, distinct from the
     placeholders so the painted-typed-text difference is visible in
     the PNG) — then one `advance_time(0)` (an event-delivery tick,
     never a sleep; the post-mount model-push paint is #2118-fixed on
     `main`).
  6. Typed preconditions BEFORE the window push (the D-3 order):
     `!SettingsModel.get_busy()` and
     `SettingsModel.get_save_enabled()` — a drifted staging fails
     loudly instead of pinning another all-disabled frame.
  7. `common::finish_app_window_cell(driver, &handle, cell,
     SETTINGS_FIXTURE_VERBATIM, capture_date, regen)` — the shared
     tail (window push, trivial settle, renderer-presence assert, dump
     on the same settled frame, compare-or-regen, sidecar
     byte-identity).
- **Manifest**: fixture string = the settings mint's committed form
  verbatim (`"golden_state_enriched_at + bound Deck connection + the
  divergence general fixture"` — same mint); state string names the
  posture, e.g. `"settings view; the rest posture — no op in flight, a
  valid sign-in draft; connection cards + board roster rows with
  enabled actions"`.
- **Regen + verify**: the §3.1 two-command protocol with
  `the_settings_enabled_atlas_cell_holds` as the filter.
- **Eyeball** `settings-enabled-1.0-1000.png` against the committed
  `settings-1.0-1000.png`: same furniture minus the "Working…" line;
  `Sign in`, `Remove`, the files-board row actions, `Disconnect`
  render ENABLED — bordered, primary-ink (the Decision-53 subject);
  the three fields paint typed text, no validity error lines. **STOP
  rule** as in §3.1.

### 3.3 #1837(b) — the analyzer's height-axis fixture-noise re-grade

TDD: the pins first (red), then the guard (green).

- **`scripts/layout_review.py`**:
  1. New constant beside `MIN_INTERACTIVE_LOGICAL_PX = 480.0`
     (:329): `MIN_INTERACTIVE_LOGICAL_HEIGHT_PX = 400.0`, commented
     with the source (`app-window.slint:207-208` min-height 400 px ×
     base-scale; the manifest header's height law) and the #1462
     sibling citation.
  2. `grade_for(finding, golden, design_width=None)` grows
     `design_height: float | None = None`; in the C1 severing branch,
     after the width guard, the height twin: a real clip at/above
     `SEVERING_EXTENT_PX` inside a sub-minimum design-logical HEIGHT
     window (`design_height < MIN_INTERACTIVE_LOGICAL_HEIGHT_PX`)
     grades `accept-as-legacy` — the fixture's geometry, not the
     product's (the width guard's own doc rationale applies verbatim;
     the comment names #1837).
  3. Plumbing: `run()` computes
     `design_height = float(axes["height"]) / scale` beside
     `design_width` (:1659) and forwards it through `analyze_golden`
     and `apply_host_edge_regrades` (whose `grade_for` call at :1502
     must carry it too, keeping the #1836 width-forward symmetry).
  4. Self-test pins (mirroring the width pins at :2610-2668):
     - The run-level height twin: the same real-flush-panel fixture
       graded via `_geometry_fixture` + `run()` under axes
       `{scale 1.0, width 1000, height 900}` → `fix-now`, and under
       `{scale 1.0, width 1000, height 300}` → `accept-as-legacy`;
       the cell name chosen so its trailing-pair parse does NOT decide
       either grade (the manifest axes are the only height source —
       the pin proves the height guard is the deciding input).
     - The unit-level `grade_for` seam pin (the #1836 seam pin's
       twin): with the manifest-derived width reachable, the height
       input flips the grade; without it (None), the width-reachable
       clip still grades `fix-now` (documents the seam).
- **Evidence**: `python3 -B scripts/layout_review.py --self-test`
  green; the corpus run's per-class line unchanged from §1.2's BEFORE
  (the guard is latent); the two new cells' findings land in the
  advisory families only (§5).

### 3.4 #2098 — the walked-subject law

- `tests/journeys/golden_visuals.rs`:
  1. Upgrade `state_first_task`'s doc comment (:2780) into the law
     (§1.5's content: the fixed-UUID ordering premise with the
     `fixture.rs` citation, the never-mint-on-`fx.task0` rule for any
     `NavFirstItem` walk, the typed-precondition obligation, the
     #1971 victim citation and #2098).
  2. New test `the_enriched_fixture_walk_lands_off_task0` (near the
     helper): mount `fixture::golden_state_enriched_at(PINNED_NOW)`,
     assert `state_first_task(&state) != fx.task0` and that the
     lowest live `StackId` is the dev stack (`0xC001`) — the premise
     pinned; a fixture change that flips it fails loudly here, never
     as a re-corrupted golden.
- `docs/testing_strategy.org` §7: one short paragraph after Tier 3's
  golden-visuals bullet — the walked-subject law in two sentences +
  the pointer to `state_first_task` and the pin test. Nothing else in
  the doc moves.

## 4. The look-wrong STOP rule (binding on both stages)

Batch §4 verbatim in force: a golden pins pixels — if any newly
captured face LOOKS wrong (a defect, a mis-render, a broken layout, a
sliver, a wrong colour, clipped content), the implementer STOPS: does
not commit that golden, does not fix the rendering (a coverage chunk
never fixes rendering), files/posts the question for the operator (a
`backlog:` issue or a comment on the owning issue), and reports it.
Expected-clean faces: the task detail at the mid-scale short axes (the
ruled face, already pinned at five sibling axes) and the settings rest
posture (the ruled furniture, operator-approved via the Decision-53
ruling's own analysis of the committed staging).

## 5. Golden ledger (every file added or changed under `tests/goldens/`)

| File | Issue | Action | Cause |
|---|---|---|---|
| `task-view-1.5-700.png` | #1837 | ADD | the mid-scale short cell (the 1.5 row's reachable height-700 sample) |
| `task-view-1.5-700.geometry.toml` | #1837 | ADD | its sidecar (reachable = true, written by the regen) |
| `settings-enabled-1.0-1000.png` | #2032 | ADD | the settings rest posture — enabled normal TextButtons (Decision 53) |
| `settings-enabled-1.0-1000.geometry.toml` | #2032 | ADD | its sidecar |
| `manifest.toml` | #1837 + #2032 | 2 rows upserted | harness regen (harness-generated entries) |

Nothing else under `tests/goldens/` changes — no committed PNG is
re-baselined, no uninvolved sidecar's `capture` date moves (the
one-cell-job pattern, §1.1). `git status --short
crates/taskboard-ui-slint/tests/goldens/` must list exactly the four
new files plus `manifest.toml`.

Code/test/doc files: `tests/atlas/primary.rs`,
`tests/atlas/legacy_remount.rs`, `tests/atlas/settle_hooks.rs`,
`tests/atlas/harness_selftest.rs`, `tests/support/legacy_walks.rs`,
`tests/journeys/golden_visuals.rs`, `scripts/layout_review.py`,
`docs/testing_strategy.org`. No production file. No
`scripts/mutation-accepted.txt` edit (§1.7).

## 6. The oracle: BEFORE and predicted AFTER

- **BEFORE** (measured on this tree, §1.2): 115 goldens, 3086
  findings — A1 1175, A2 697, T1 552, M1 17, C1 22, I1 59, G1 24, G2
  537, G3 3; per grade 1791 accept-as-legacy / 1 fix-now / 1294
  fix-later.
- **Predicted AFTER**: 117 goldens. The height guard is latent — the
  115 committed cells' grades are UNCHANGED, per class. The two new
  cells add findings only in the advisory families (A1/A2/T1/G1/G2/G3,
  I1 if any); **no new C1 finding of any class on the new cells** (C1
  stays 22 total, fix-now stays 1). A C1 finding on a new cell is a
  STOP-rule matter (§4), not a grade to record. Stage 2 records the
  measured AFTER line per class in the report and the commit bodies;
  stage 3 re-measures and expects the recorded line.

## 7. The regen spelling (binding, #2171 + batch §3.1's stage-3 note)

Only the TARGETED per-test spelling, one run per capture job:

```sh
TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites <capture-job-test-name>
```

The full-binary spelling fails fast at the first regen marker and
date-bumps uninvolved sidecars — never used. Reviewers NEVER run a
`TASKBOARD_REGEN_GOLDENS=1` command (it writes files); the reviewer's
compare path is the unfiltered binary run.

## 8. The MERGE-HELD class and the PR body format

Golden-changing PR → **merge-HELD** for the operator's render review
(never merged on green; the dispatcher carries the hold). PR body
requirements:

- Per new cell: an **AFTER link** (the committed PNG on the PR's head
  branch — `https://github.com/D4id4los/taskboard/blob/<head-sha>/crates/taskboard-ui-slint/tests/goldens/<stem>.png`)
  and the cell's **recipe** (fixture + staging + axes, two sentences).
- Per cell a plain-words render description, with the contrast twin
  linked in place of a BEFORE: `settings-enabled-1.0-1000` vs the
  committed `settings-1.0-1000.png` (same furniture; the status line's
  "Working…" replaced by no outcome line; `Sign in` / `Remove` / the
  files-board actions / `Disconnect` bordered + primary ink instead of
  dim borderless; the three fields painting typed text) and
  `task-view-1.5-700` vs `task-view-1.0-700.png` / `task-view-1.5-900.png`
  (the same task detail at the mid-scale short window).
- The gate lines, the layout-review BEFORE/AFTER delta, and the
  look-ruling provenance (Decision 53 for the settings cell; the atlas
  chunk-2 reachable-only law for the task-view cell).
- A first line stating: **MERGE-HELD — awaiting the operator's render
  review of the two new goldens.**

## 9. Commit plan

Every commit standalone (rebase-merge hygiene), `<type>(<module>):`
subjects per the tree's golden-capture convention (`test(ui): …`,
`docs(plan): …`), bodies carrying the recorded evidence:

1. `docs(plan): golden-coverage chunk C (#1837 #2032 #2098)` — this
   document.
2. `test(ui): the task-view mid-scale short cell and the height-axis fixture-noise re-grade (#1837)` —
   §3.1 + §3.3; body: `Closes #1837`, the reachability arithmetic, the
   self-test + oracle evidence, the legacy-row non-goal statement.
3. `test(ui): the settings rest-posture golden with enabled normal TextButtons (#2032)` —
   §3.2; body: `Closes #2032`, the Decision-53 citation, the busy /
   save-enabled mechanism with `file:line`, the gate lines.
4. `test(ui): the walked-subject law pinned at state_first_task (#2098)` —
   §3.4; body: `Closes #2098`, the pin's premise and the docs pointer.

(No separate whole-corpus commit: no encoder-byte drift is expected;
if the regen surfaced one, it would be its own commit per the drift
law.)

## 10. Issue-closure statements (for the dispatcher, at merge)

- **#1837** — closes with the merge. Closing comment names all three
  residuals: the mid-scale short cell landed (`task-view-1.5-700`,
  reachable 667×467 logical); the analyzer's height-axis re-grade
  landed (latent on the committed corpus, pins included); the legacy
  `task-view-*-500` row stays committed unextended per the chunk-2
  landing note, its unreachable members (1.5/3.0 at logical heights
  ≈333/≈167) dispositioned as fixture noise by the new guard — the
  issue's proposed direction's second horn — so no re-file is needed.
- **#2032** — closes with the merge: the committed settings golden
  with enabled normal TextButtons exists
  (`settings-enabled-1.0-1000`, the Decision-53 option-a vehicle), the
  staging recipe recorded in the commit body and the PR.
- **#2098** — closes with the merge: the law lives on
  `state_first_task`'s doc comment + the typed invariant pin
  (`the_enriched_fixture_walk_lands_off_task0`) + the
  `docs/testing_strategy.org` §7 pointer; the #1971 retarget (PR
  #2107) was the concrete half, already landed.
- **#2175 / #2176** (filed by this planning stage) stay open — they
  are out-of-scope observations this chunk deliberately does not carry
  (the alarm-task-rule pair row; the analyzer self-test in CI).

## 11. Gates (the exact sentences the stage prompts carry)

- The targeted regen: `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh
  cargo nextest run -p taskboard-ui-slint --test atlas_suites
  <capture-job-test-name>` — ONE run per new capture job, expected to
  FAIL with the regen marker after writing.
- The compare path: `scripts/memory-gate.sh cargo nextest run -p
  taskboard-ui-slint --test atlas_suites` and `--test journey_suites`
  (green = byte-identity re-encode, sidecar bijections, manifest
  bijection, comparator holds).
- The analyzer: `python3 -B scripts/layout_review.py --self-test`
  (green) and `python3 -B scripts/layout_review.py
  crates/taskboard-ui-slint/tests/goldens --geometry` before and after
  (record the per-class delta).
- The corpus diff check: `git status --short
  crates/taskboard-ui-slint/tests/goldens/` lists exactly the four new
  files plus `manifest.toml`.
- The UI crate: `scripts/memory-gate.sh cargo nextest run -p
  taskboard-ui-slint`; the full suite ONLY as
  `scripts/run-quality-gates.sh cargo nextest run --workspace` (the
  argument form — never the wrapper bare, #2086); flock deferral per
  `docs/agent_dispatch.org` §2 when contended.
- The UX drift check (stage 3): `scripts/ux-coverage.sh <plan> --gate`
  for the two plans in §1.8, expecting the recorded lines and exit 0.
- The known flake sentence: `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  (#1888) — comment the observation on the flaky-test issue, re-run
  once, never change the test.
- NEVER `cargo mutants`; never `--no-verify`; every cargo invocation
  through `scripts/memory-gate.sh`.

## 12. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for golden-coverage chunk C ("#1837 residual + #2032 enabled-buttons golden + #2098 walked-subject law", branch test/golden-coverage-chunk-c-2026-12-22) in the taskboard repo, working in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-golden-coverage-chunk-c-2026-12-22. Recreate the worktree on that branch if missing (worktree-doctor from the main checkout first; if the branch's PR landed, create test/golden-coverage-chunk-c-2026-12-22-v2 per AGENTS §8 — never git worktree add <path> main).

LONG-COMMAND DISCIPLINE (binding — full law: docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity, so long silent commands kill working agents. (1) The coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle. (2) Any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. (3) Flock deferral: when a gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate. (4) Stage 3's scope ends at PR-open; you do NOT push and do NOT watch CI. (5) Every cargo invocation routes through scripts/memory-gate.sh <command> — never a bare cargo, never --no-verify on hooks. The full suite runs ONLY as: scripts/run-quality-gates.sh cargo nextest run --workspace (the argument form — never the wrapper bare, #2086). (6) NEVER cargo mutants (operator ruling 2026-12-16, AGENTS §10). Free-disk floor: df --output=avail -BG / | tail -1 must stay >= 120 GiB — a UI-crate test build costs 15–25 GiB on this cold branch; stop and report if a build would breach it. The branch target dir is COLD: run only the probes you need (--no-run builds of atlas_suites), never the workspace suite by hand.

0. git fetch origin --prune && git rebase origin/main (PR #2170 may have landed: probes moved to crates/taskboard-ui-slint/probes/, a docs/testing_strategy.org hunk — resolve any same-section conflict in #2170's favour and re-apply your paragraph). Re-measure the oracle BEFORE line: python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry (expect: 115 goldens, A1 1175, A2 697, T1 552, M1 17, C1 22, I1 59, G1 24, G2 537, G3 3 — record what you measure).
1. Read AGENTS.md, the plan (.artifacts/plans/2026-12-22-golden-coverage-chunk-c-plan.md — §1 premises, §3 recipes, §4 STOP rule, §5 ledger, §7 regen spelling), docs/testing_strategy.org §6.1-6.2 + §7, and the seams you extend: tests/atlas/primary.rs (TASK_VIEW_CELLS, TASK_VIEW_META, the task_view_cells! macro), tests/atlas/legacy_remount.rs (capture_settings_cells — the settings custom head), tests/support/legacy_walks.rs (bound_deck_enriched_state, settings_divergence_ui, settings_request_dance, drain_mount_auto_listings), tests/atlas/settle_hooks.rs + harness_selftest.rs (the bijection guards), tests/journeys/golden_visuals.rs (state_first_task at :2780), scripts/layout_review.py (grade_for :1545, run() :1639, the self-test width pins :2610-2668), ui/views/settings-view.slint (the busy gates :1272/:1440/:1450, Sign in :1218), src/adapter/settings_vm.rs:172 (save_enabled), src/settings_form.rs (draft_valid).
2. Implement exactly per the plan §3, ONE standalone test(ui) commit per issue in the plan §9 order (subjects verbatim; Closes #N bodies with the recorded evidence):
   - #1837: the one-cell atlas job (table TASK_VIEW_MID_SHORT_CELLS + capture_task_view_mid_short_cell + the_task_view_mid_short_atlas_cell_holds in primary.rs; SETTLE_HOOKS row; pair row in every_atlas_primary_cell_commits_a_reachable_sidecar_pair) AND the analyzer height guard (pins FIRST — python3 -B scripts/layout_review.py --self-test must be red on the new pins before the guard lands, green after; the guard is latent: the corpus per-class line must not move). ONE commit for the issue.
   - #2032: settings_rest_dance in support/legacy_walks.rs (no refresh click; answer-and-drain every queued ListRemoteBoards empty; nothing sets pending), the one-cell custom-head job in legacy_remount.rs (SETTINGS_ENABLED_CELLS + capture_settings_enabled_cell + the_settings_enabled_atlas_cell_holds; the shared settings mount block extracted only if the duplication gate would flag it — cite the chunk-3 D-2 law), the typed draft staging via invoke_settings_field_edited(1,"https://deck.example")/(2,"alice")/(3,"app-password") + one advance_time(0), typed preconditions BEFORE the snapshot: !SettingsModel.get_busy() && SettingsModel.get_save_enabled(). SETTLE_HOOKS row + pair row in every_atlas_remount_cell_commits_a_sidecar_pair.
   - #2098: the law doc comment on state_first_task + the pin test the_enriched_fixture_walk_lands_off_task0 (asserts state_first_task != fx.task0 and the lowest live StackId is the dev stack 0xC001) + the one-paragraph pointer in docs/testing_strategy.org §7.
3. Regen per the plan §7 TARGETED spelling, ONE run per job (expected FAIL with the marker):
   TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites the_task_view_mid_short_atlas_cell_holds
   TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites the_settings_enabled_atlas_cell_holds
   NEVER the full-binary spelling (fails fast at the first marker, date-bumps uninvolved sidecars). Eyeball BOTH new PNGs against their contrast twins (task-view-1.0-700 / task-view-1.5-900; settings-1.0-1000) BEFORE committing.
4. STOP RULE (binding, batch §4): if any captured face LOOKS wrong — a defect, a sliver, a wrong colour, clipped content — do NOT commit that golden, do NOT fix any rendering (a coverage chunk never fixes rendering), file or comment a backlog: GitHub issue naming the cell and the suspected defect (AGENTS §7 standing authorization), and ship the clean captures only.
5. Verify: python3 -B scripts/layout_review.py --self-test (green); the compare paths scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites and --test journey_suites (green); git status --short crates/taskboard-ui-slint/tests/goldens/ lists EXACTLY task-view-1.5-700.png, task-view-1.5-700.geometry.toml, settings-enabled-1.0-1000.png, settings-enabled-1.0-1000.geometry.toml, manifest.toml — anything else (a date-bumped sidecar) is a finding: fix the capture-job shape, never hand-edit a sidecar. Post-oracle: python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry — record the AFTER line per class (predict: the 115 committed cells' grades unchanged, the two new cells advisory-band findings only, C1 stays 22 / fix-now stays 1). Then scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint, then scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per item 3). Known flake: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — comment the observation on the flaky-test issue, re-run once, NEVER change the test.
6. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment autonomously for any out-of-scope finding; list the numbers in your report.

Report: per-gate results, the regen diff list, the BEFORE/AFTER oracle lines, any STOP-rule finding, any deviation from the plan and why.
```

## 13. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for golden-coverage chunk C (branch test/golden-coverage-chunk-c-2026-12-22). The PR this chunk ships is MERGE-HELD class — you open it and mark the hold; the dispatcher owns the CI watch and the merge hold.

LONG-COMMAND DISCIPLINE (binding — full law: docs/agent_dispatch.org §2): (1) the coverage trio NEVER runs locally — CI's Code Coverage job is the oracle. (2) Anything expected over ~5 minutes runs backgrounded with short polls; commit all landed work BEFORE any wait. (3) Flock deferral: when a gate lock is contended and no other useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate. (4) YOUR SCOPE ENDS AT PR-OPEN: push, open the PR, report — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, at-merge issue closures, AND THIS PR'S MERGE HOLD. (5) Every cargo invocation routes through scripts/memory-gate.sh <command>; the full suite ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace (the argument form — never the wrapper bare, #2086). (6) NEVER cargo mutants. Never --no-verify. NEVER run a TASKBOARD_REGEN_GOLDENS=1 command as a reviewer (it writes files — the compare paths are your oracle). Right test binary per command: --test atlas_suites / --test journey_suites under -p taskboard-ui-slint.

1. Read AGENTS.md, the plan (.artifacts/plans/2026-12-22-golden-coverage-chunk-c-plan.md), and the stage-2 report with its evidence block (do not re-run what it proves unless you doubt a specific result — then re-run that one thing). Rebase: git fetch origin --prune && git rebase origin/main (PR #2170 may have landed; the rebase dance: drop already-merged duplicates, resolve only real conflicts; --force-with-lease push if history rewrote), then review git diff origin/main...HEAD against the plan's acceptance.
2. Functional focus — the invariants that could silently break: (a) diff shape: ONLY tests/atlas/{primary,legacy_remount,settle_hooks,harness_selftest}.rs, tests/support/legacy_walks.rs, tests/journeys/golden_visuals.rs, scripts/layout_review.py, docs/testing_strategy.org, tests/goldens/{task-view-1.5-700.png,task-view-1.5-700.geometry.toml,settings-enabled-1.0-1000.png,settings-enabled-1.0-1000.geometry.toml,manifest.toml} — any production file, any other corpus file, or any date-bumped uninvolved sidecar is a finding; (b) each new capture asserts its TYPED precondition BEFORE the snapshot (the settings cell: !busy && save-enabled; a walk-in that landed elsewhere must fail loudly, never pixel-compare clean after a regen); (c) every new capture fn has its SETTLE_HOOKS row and its pair row (the bijection guards pass); (d) the ONE-CELL-JOB shape holds — the new cells ride their own capture jobs so a targeted regen cannot date-bump committed sidecars (the plan §1.1 law); (e) the analyzer guard is the width guard's exact height twin: latent (the committed grades unchanged — re-run python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry and compare per class against the plan §6 BEFORE line + stage 2's recorded AFTER), pins present and green (python3 -B scripts/layout_review.py --self-test), design_height plumbed through apply_host_edge_regrades too; (f) the #2098 pin asserts the DESIRED law (state_first_task != fx.task0) — never a currently_pins debt marker; no test weakened, no text assertions, no sleeps, the frozen clock + zone pin intact in every new capture; (g) the settings staging NEVER clicks refresh (nothing enters the pending machine) and stages the draft through the typed field-edited seam only.
3. Re-run the compare paths: scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites --test journey_suites (green = the committed set matches what the walks render today, the re-encode byte-identity, the sidecar + manifest bijections). Then scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per item 3). Any failure is a finding — fix on the branch (amend/reword, never duplicate-subject fixups).
4. UX drift check: scripts/ux-coverage.sh .artifacts/plans/2026-11-14-settings-connections-ux-plan.md --gate and scripts/ux-coverage.sh .artifacts/plans/2026-11-14-task-editing-ux-plan.md --gate (SHELL scripts; expect the plan §1.8 recorded lines and exit 0 — this chunk adds no user-visible capability, the lines must not move).
5. Ship: push the branch, open the PR to main with gh (title: "test(ui): golden-coverage chunk C — the mid-scale short cell, the settings enabled-buttons golden, the walked-subject law (#1837, #2032, #2098)"; body EXACTLY per the plan §8: first line "MERGE-HELD — awaiting the operator's render review of the two new goldens.", per-cell AFTER links + recipes + plain-words render descriptions with the contrast twins linked, the gate lines, the layout-review BEFORE/AFTER delta, the look-ruling provenance: Decision 53 for the settings cell, the atlas chunk-2 reachable-only law for the task-view cell). Your scope ends at PR-open: do NOT watch checks, do NOT merge, never touch main.
6. Backlog issues: open/comment autonomously for any out-of-scope finding; list the numbers (#2175/#2176 already exist from planning — comment, do not duplicate).
7. Teardown is the DISPATCHER's (agent_dispatch §2) — you only report the worktree path.

Report: verdict, findings (functional + review), what you fixed, PR URL, the worktree path. Never merge; never touch main.
```

## 14. Completion bookkeeping

- At-merge closures (the dispatcher): #1837, #2032, #2098 close with
  the merge (§10's statements). #2175/#2176 stay open (filed by this
  planning stage; the stage-3 agent comments, never duplicates).
- **Deliberately not dispatched here**: the legacy `task-view-*-500`
  row re-shape (the chunk-2 landing note's explicit non-goal;
  dispositioned by the height guard); light twins of either new cell
  (no issue asks); geometry sidecars for the remaining legacy families
  (#2008 owns that tail); the CI step for the analyzer self-test
  (#2176).
- Risk notes: the settings cell's row set rides the committed
  staging's fixture (the `Restore` row's deterministic presence is
  proven by the committed golden's byte-stability); the task-view
  cell's walk depends on the corpus idiom's ordering — a future
  fixture change fails the typed preconditions loudly rather than
  mis-capturing (the D-3 law holding). The analyzer guard must never
  see a non-`--geometry`-only consumer change: the flag-less path
  grades through the same `grade_for`, and the latent guard changes
  nothing there either (both paths share the re-grade).

## 15. Operator questions

None. Every decision this plan made is covered by a recorded ruling or
a measured fact: the #2032 look is Decision 53 (option a); the #1837
scope split is the issue's own proposed direction plus the measured
latency of the guard; the #2098 law home is the mechanical-vs-prose
preference the dispatch brief itself stated. The one brief correction
(no PR #2146 exists; the habit-edit re-baseline is owned by OPEN issue
#2146 behind a needs-design ruling) is reported to the dispatcher, not
an open question.
