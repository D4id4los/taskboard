# [Plan] KeymapShell mirror-pull removal oracle (issue #2251) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-23
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for ONE test-only chunk: a removal oracle
  for the `KeymapShell` mirror pulls in
  `crates/taskboard-ui-slint/src/adapter/sync.rs::sync_view_context`.
  No code in this commit (docs only).
- **Origin**: GitHub issue #2251 ("backlog: the KeymapShell mirror
  pulls have no removal oracle — the #2158 B5 bite proved the sync.rs
  pulls untested"; labels testing/p3/effort:low/scope:existing), which
  records the #2158 plan's measured bite finding
  (`.artifacts/plans/2026-12-22-date-editor-key-mask-plan.md` §4, B5,
  lines 545–552). No UX journey plan in origin (test-only chunk).
- **Status**: READY — one chunk, dispatchable now. Nothing gated.
  Deliberately **not** dispatched here: behavioral oracles for the
  heavy-fixture mask pulls (`export_dialog`, `habit_history`,
  `habit_editor`, `cascade_confirm`) and the router-gate pulls
  (`focused_task_*`, `notification_surface`) — they get the structural
  net (census Side A2), not driven tests (decision D3, §2).

## 0. Verdict (measured)

The issue holds for the pulls it was measured on and NARROWS for the
rest. On today's origin/main @ `8a93bf642`: `sync_view_context` makes
**23 `self.shell.*` mirror writes** (`sync.rs:2424–2541`); the
**proven/likely-untested gap set is nine pulls** — the four
flow-shadowed members with no consumer outside the synthetic
chain-EMPTY reads (`track_entries`, `review_walk`, `capture_dialog`,
`date_editor`) and the five members whose only consumer is keyscope's
arming arm (`timer_setter`, `habit_pause`, `habit_create`,
`series_pause`, `export_dialog`). The issue's generalization to the
WHOLE mirror family is **false**: bite 1 (stage 1, 2026-12-23)
removed the `palette` pull and 11 journey tests went RED — the bit
feeds the adapter's Escape/dismiss ladder
(`effects.rs:153,180,238,332,566`), so the ladder-read members
(`palette`, `focus_overlay`, `notification_surface`, `habit_history`,
`habit_quota`, `habit_editor`, `cascade_confirm`) have journey-level
removal oracles by mechanism, `palette` by measurement. The chunk
closes the nine-pull gap with two behavioral funnel tests and nets
all 23 write sites with a two-sided census table (Side A2).

## 1. Premises (measured on origin/main @ 8a93bf642)

All line numbers read on the worktree branch
`test/keymap-shell-pull-removal-oracle-2026-12-23` (cut from
`origin/main @ 8a93bf642`); three-dot diffs only.

### 1.1 The pull inventory (the 23 writes of `sync_view_context`)

`crates/taskboard-ui-slint/src/adapter/sync.rs:2417–2546`. Every write
is `self.shell.<field> = <source>;`:

| # | field | sync.rs | source class | the pull's source |
|---|---|---|---|---|
| 1 | `view` | :2424 | state-derive | `view_state.context()` |
| 2 | `focused_task` | :2425 | state-derive | `view_state.focused_task()` |
| 3 | `focused_stack` | :2426 | state-derive | `view_state.focused_stack(&state)` |
| 4 | `palette` | :2431 | flow-backed | `chain_has_flow(Flow::Palette)` |
| 5 | `focus_overlay` | :2434 | flow-backed | `chain_has_flow(Flow::FocusMode)` |
| 6 | `track_entries` | :2437 | flow-backed | `chain_has_flow(TrackEntries | TrackEntryForm)` |
| 7 | `review_walk` | :2444 | flow-backed | `chain_has_flow(Flow::ReviewWalk)` |
| 8 | `date_editor` | :2450 | flow-backed | `chain_has_flow(Flow::EditDate)` |
| 9 | `notification_surface` | :2461 | adapter-cursor | `notification_cursor.is_some()` |
| 10 | `export_dialog` | :2465 | adapter-VM | `export_vm.is_some()` |
| 11 | `habit_history` | :2469 | state-derive | `view_state.habit_history()` ∩ live habits |
| 12 | `habit_quota` | :2476 | window-flag | `window.get_habits_quota_open()` |
| 13 | `timer_setter` | :2481 | window-flag | `window.get_timer_setter_open()` |
| 14 | `habit_pause` | :2486 | window-flag | `window.get_habits_pause_open()` |
| 15 | `habit_create` | :2491 | window-flag | `window.get_habits_create_open()` |
| 16 | `series_pause` | :2497 | adapter-field | `self.recur_pause_open` |
| 17 | `capture_dialog` | :2502 | flow-backed | `chain_has_flow(Flow::Capture)` |
| 18 | `habit_editor` | :2508 | state-derive | view TaskDetail ∧ `subject_habit()` |
| 19 | `cascade_confirm` | :2516 | adapter-derive | `cascade_overlay_open()` |
| 20 | `focused_task_done` | :2519 | state-derive | focused task's `done` |
| 21 | `focused_task_tracker` | :2526 | state-derive | focused task's `kind` |
| 22 | `focused_task_scheduled` | :2533 | state-derive | focused task's `scheduled` |
| 23 | `focused_task_effort` | :2541 | state-derive | focused task's `effort` |

Not in this inventory (different write sites, outside the chunk):
`shell.undo_picker` (written by `KeymapShell::apply`,
`shell.rs:375`), `shell.focused_task_tracking` (synced at dispatch
time per `shell.rs:183–186`), `shell.mode`/`shell.menu` (the effect
apply), `shell.date_picker_grid` (event-mirrored).

### 1.2 The consumer map (who reads the booleans — two consumer sites)

`keyscope::scope_stack` (`crates/taskboard-ui-slint/src/keyscope.rs:301–465`)
reads the flags in a ladder that runs ONLY when the chain walk found
no head (:314–326 walk; :331–430 boolean ladder), plus
`independent_popover_mask_arm` (:201–268) for the quota/setter/pause/
create/series family. The ADAPTER's Escape/dismiss ladder is the
second consumer site — `adapter/effects.rs:221–275` reads
`undo_picker`, `notification_surface`, `palette`, `focus_overlay`,
`habit_history`, `habit_quota`, `habit_editor`, `cascade_confirm` to
route each dismissal rung (plus `:55,153,180,332,566` reading
`shell.palette` in the palette effect arms). Three consequence
classes:

- **Ladder-read members** (`palette`, `focus_overlay`,
  `notification_surface`, `habit_history`, `habit_quota`,
  `habit_editor`, `cascade_confirm`): a dead pull breaks Escape
  dismissal — the journey tier bites (MEASURED for `palette`, bite 1:
  11 journey REDs; the same mechanism reads-established for the
  rest). These have removal oracles; the chunk adds none of them as
  behavioral rows.
- **Flow-shadowed members** (`track_entries`, `review_walk`,
  `capture_dialog`, `date_editor`): the declared `FlowTag` head
  shadows the boolean in EVERY real state (keyscope.rs:314–326; the
  `date_editor` arm's own comment says so at :358–367), the boolean's
  only unique consumers are the chain-EMPTY synthetic reads
  (`KeymapShell::chain`, `shell.rs:204–217` — the pinned
  `flow_table_tests` first-frame hint projection), and NEITHER
  effects.rs nor keyscope's boolean ladder is read anywhere else —
  **the gap set's first half** (origin-measured for `date_editor`:
  the #2158 B5 bite, plan §4 :545–552).
- **Self-healing / adapter-VM, keyscope-only members** (`timer_setter`,
  `habit_pause`, `habit_create`, `series_pause`, `export_dialog`):
  the boolean IS the production arming source
  (`independent_popover_mask_arm` for the first four, keyscope's
  dialog arm at :375–385 for `export_dialog`), but no ladder arm
  reads the bit — their dismissal routes ride their own window seams,
  not the shell — **the gap set's second half**
  (origin-measured per the issue for the #2150/#2154 pulls on the
  #2158 branch; `export_dialog` is read-established into the set by
  the same consumer criterion).

The remaining members (`focused_task_*` — the router `DispatchCtx`
gates via `shell.rs:272–276`, exercised by the verb journeys; the
non-bool `view`/`focused_task`/`focused_stack` — the keyscope tail
and the router's ctx, exercised by the view/journey tiers): their
consumers are live in the journey/probe tiers; the census net (§2 D3)
covers their write sites structurally, and stage 2's absence ledger
(§4 item 7) does not need to bite them.

### 1.3 The existing-oracle map (why the gap is total)

Every existing oracle constructs its `KeymapShell` directly or scans
declaration-side source; none scans or drives `sync.rs`:

- `tests/inventory/fielded_popover_mask_census.rs` — Side A scans
  `shell.rs`'s struct (:162–184) and proves the consumer half by
  arming flags DIRECTLY (`shell_with`, :298–327, feeding
  `scope_stack`, :233–292). Two-sided over shell.rs; blind to
  sync.rs.
- `tests/inventory/overlay_host_stacking_inventory.rs:2083` —
  `the_setter_arms_its_total_mask_so_the_global_chords_starve` scans
  `actions.rs`/`shell.rs`/`keyscope.rs` tokens (:2087–2091). sync.rs
  is not in the file list.
- `tests/inventory/modal_dismiss_reachability.rs:335–407` — sets
  shell flags directly on constructed shells; the journey halves
  assert window PROPERTIES (`get_palette_open()` et al., :751–1240),
  not the shell mirror.
- `src/flow_table_tests.rs` — drives every `(Flow, UiEffect)` pair
  through `interpret` and asserts typed outcomes (post-flow kind +
  commands), never the shell bits.
- The journey tier's `Harness::chain()`
  (`tests/support/harness.rs:214–216` doc) is a RECONSTRUCTION from
  window globals (menu-open/vi-insert/current view) — it does not
  read the shell masks at all, which is why no journey bites.

The #2158 plan's B5 record (`.artifacts/plans/2026-12-22-date-editor-key-mask-plan.md:545–552`)
states this for `date_editor`; §1.4 re-proves it per class on today's
main and extends it to the whole inventory.

### 1.4 Stage-1 bite measurements (remove pull → full UI-crate suite → restore byte-exact)

Method: remove exactly one pull statement in `sync.rs`, run the
UI-crate suite, restore byte-exact (`git checkout --`), verify the
tree clean. Expectation per the issue: ALL GREEN (no oracle exists).
A RED would mean that pull already has an oracle (a finding that
narrows the chunk). Stage-1 budget: the dispatcher's disk ruling
(2026-12-23, mid-stage) capped this stage at ONE full-crate build —
the baseline's — so exactly one bite ran at stage 1 (bite 1, the
flow-backed class representative, measured with the baseline's warm
target dir); the remaining cells are **to be measured at stage 2**,
where each bite run doubles as the member's absence evidence (every
pre-existing test must stay green beside the new test's RED) and is
filtered to the binaries that can observe the member (named below —
§1.2–1.3's consumer map bounds the observer set by read).

- Baseline (clean tree): MEASURED — green: `Summary [ 106.106s] 2839
  tests run: 2839 passed (1 slow), 8 skipped` (run at 04:08 CET;
  cold build preceded it).
- Bite 1 — `palette` (:2431–2433): MEASURED — **HAS AN ORACLE**:
  removing the pull REDs 11 journey tests (all in
  `taskboard-ui-slint::journey_suites`): three
  `m3b_overlay_stacking_journeys` us4 tests (s2/s4/s6/s7), two
  `notifications_clicks_and_review_journeys`, three
  `reminders_menus_and_palette_journeys`,
  `modal_dismiss_reachability_inventory::inventory_modal_surfaces_dismiss_via_raw_strokes_in_every_preset`,
  and `task_detail_card_and_overlay_journeys::om_us1_s2_s3_…`
  (run at 04:13 CET; `error: test run failed` beside 11 FAILs, the
  rest green). MECHANISM: the bit is read far beyond keyscope — the
  adapter's Escape/dismiss ladder consumes it
  (`effects.rs:153,180,238,332,566`), so a dead pull breaks palette
  dismissal and every journey through those paths. **The issue's
  generalization to `palette` does NOT hold on today's main.**
- Bite 2 — `habit_pause` (:2486): TO BE MEASURED AT STAGE 2 (gap-set
  member; the bite doubles as the new test's RED evidence and the
  member's absence evidence — observing binaries per §4 item 7).
- Bite 3 — `series_pause` (:2497): TO BE MEASURED AT STAGE 2 (gap-set
  member; same doubling).
- Bite 4 — `date_editor` (:2450–2452): TO BE MEASURED AT STAGE 2
  (gap-set member; the issue's own #2158-branch measurement — issue
  body, 2026-12-22 — already found no oracle for this pull, and the
  #2158 plan §4 B5 record states it; stage 2 re-proves on main).
- Bite 5 — `export_dialog` (:2465): TO BE MEASURED AT STAGE 2
  (gap-set member; same doubling).
- Bite 6 — `notification_surface` (:2461): NO BITE OWED — the bit is
  ladder-read (`effects.rs:227,322`), so a removal oracle exists by
  the bite-1 mechanism; the census net covers the write site.
- Bite 7 — `focused_task_done` (:2519–2523): NO BITE OWED — the bit
  is the reopen verb's `DispatchCtx` gate (`shell.rs:272`), exercised
  by the roundup/verb journeys; the census net covers the write site.
  (A stage-2 CONFIRMATION bite is owed for exactly one more
  ladder-read member — `habit_quota` (:2476), the family's ancestor —
  to certify that the bite-1 mechanism generalizes beyond `palette`;
  same observer set as bite 2.)

(Stage 1 measured the ladder-class representative (`palette`, bite 1)
and read-established the rest via the consumer map (§1.2); stage 2's
bite protocol measures the gap members as its RED evidence. The
stage-1 commit body carries the baseline counts.)

### 1.5 Clean boundaries (the two open PRs)

PR #2270 (atlas dump element walk + goldens + `driver.rs`) and
PR #2275 (`driver.rs`, `journey_suites.rs`, a new modal-dialog-reach
journey) both touch `tests/support/driver.rs`. This chunk touches
NEITHER PR's file set: its diff is
`src/adapter/tests.rs` + `tests/inventory/fielded_popover_mask_census.rs`
only. Do not pre-apply either PR; no rebase coordination needed
(disjoint files; if a rebase conflict appears anyway, it is a finding).

## 2. Decisions (with reasons)

- **D1 — the oracle observes the pushed mirror at the write, at the
  lowest layer that owns the behavior.** The funnel
  (`sync_view_context`, reached via `interpret`/`finish_mutation`)
  IS the production path for every pull; the router's ActionId
  routing and the window's interaction seams live one layer up and
  are pinned elsewhere. Tests live in `src/adapter/tests.rs`
  (inside `crate::adapter`) because reach is required:
  `Adapter.shell` is `pub(crate)` (`adapter/mod.rs:501`),
  `recur_pause_open` is private (`:739`, visible to the descendant
  test module), `interpret`/`finish_mutation` are
  `pub(in crate::adapter)` (`adapter/interpret.rs:21`,
  `adapter/sync.rs:2370`), and private fields of a struct defined in
  `adapter/mod.rs` are visible to `adapter::tests`. The window is
  mounted headlessly via `crate::mount` on
  `crate::test_platform::on_slint_thread` (`test_platform.rs:199`) —
  the exact pattern `flow_table_tests` uses.
- **D2 — behavioral coverage = the measured/read-established GAP set
  only; every pull that already has a removal oracle gets no new
  test** (one behavior, one test, lowest layer — a funnel test over
  `palette` would duplicate an oracle the journey tier already owns).
  Driven rows (the nine gap pulls, §1.2): test 1 carries the four
  flow-shadowed pulls (`track_entries`, `review_walk`,
  `capture_dialog`, `date_editor` — rows assert the raw bit, the only
  observable that bites, since the chain walk shadows the bit in real
  states); test 2 carries the five keyscope-only pulls
  (`timer_setter`, `habit_pause`, `habit_create`, `series_pause`,
  `export_dialog` — rows assert both halves: arm → bit true, drop →
  next pass → bit false; the drop half is the family's phantom-mask
  contract, `sync.rs:2474–2502` comments). NOT driven (their removal
  oracles exist — ladder reads per §1.2, journey-tier bites): the
  seven ladder-read members, the four `focused_task_*` router gates,
  and the three non-bool mirrors. They ride the census net.
- **D3 — one structural census test nets ALL 23 writes** (Side A2 in
  `fielded_popover_mask_census.rs`, the census that already owns the
  flags' classification). Two-sided like the census demands (its
  module doc cites the #2082 lesson): the found set of
  `self.shell.<ident> =` writes inside the `sync_view_context` body
  span must equal the classified table — a write removed REDs (the
  removal oracle for every pull, including the un-driven ones), a
  write added without a row REDs (the added-later net), a row whose
  write moved elsewhere REDs (stale row). This is the issue's
  primary proposal ("a table of tokens asserted present in
  sync_view_context's body"), upgraded from token-count to a
  span-bounded bijection so a pull moved to another function still
  REDs.
- **D4 — why hybrid, not table-only**: the table cannot see a dead
  funnel (if `sync_view_context` stopped being called, every token
  stays present); the driven tests die with it. Why hybrid, not
  behavioral-only: driving the fourteen non-gap pulls needs
  subject/cascade/VM fixtures for members whose oracles already
  exist, and the table covers their removal bite mechanically. The
  two shapes are strongest on complementary halves (the tests observe
  the mirror; the table guarantees totality).
- **D5 — the census table carries the 23 field names** (sorted,
  `const SYNC_MIRROR_WRITES: &[&str]`), the write-scan keys on the
  blanked source (comments never vote — `source_scan::Blanked`), and
  the scan is line-based (`self.shell.` prefix + ` = ` with `==`
  excluded), matching `keymap_shell_bools`'s style
  (census :162–184). The exact sorted rows (stage 2 copies, never
  re-derives): `capture_dialog`, `cascade_confirm`, `date_editor`,
  `export_dialog`, `focus_overlay`, `focused_stack`, `focused_task`,
  `focused_task_done`, `focused_task_effort`,
  `focused_task_scheduled`, `focused_task_tracker`, `habit_create`,
  `habit_editor`, `habit_history`, `habit_pause`, `habit_quota`,
  `notification_surface`, `palette`, `review_walk`, `series_pause`,
  `timer_setter`, `track_entries`, `view`.
- **D6 — naming** (binding, unique in their binaries — verified by
  grep, no substring hits on `mirrors_each_flow_backed`,
  `self_healing_popover_pulls`, `side_a2` anywhere in `crates/`):
  1. `sync_view_context_mirrors_each_flow_backed_surface_into_its_shell_bit`
     (lib unit-test binary, `src/adapter/tests.rs`)
  2. `the_self_healing_popover_pulls_mirror_their_flags_through_the_mutation_pass`
     (lib unit-test binary, `src/adapter/tests.rs`)
  3. `fielded_popover_census_side_a2_classifies_every_sync_view_context_write`
     (the `structural` integration target — the census is a module of
     `tests/structural.rs`, `structural.rs:37-38`)
- **D7 — drive mechanics per row** (the plan names them so stage 2
  does not re-derive):
  - Test 1 rows (flow-shadowed): `adapter.interpret(&window,
    UiEffect::X)` with `X` = `TrackEntriesOpen`, `OpenReviewWalk`,
    `BeginDateEdit { field: DateField::Due }`, `BeginCapture`; assert
    the bit true; then the close the flow table names for the kind
    (take the close variant from `flow_table_tests.rs`'s EK rows) and
    assert the bit false. If a close is not expressible at interpret
    level, the row records the deviation and asserts the armed half
    only (the armed half is the removal bite; the close arms are the
    flow table's jurisdiction).
  - The `BeginDateEdit` row's setup imitates
    `flow_table_tests.rs`: the effect opens the Due flow straight
    from `FK::None` (the `row(FK::None, E::BeginDateEdit, …)` row,
    flow_table_tests.rs:1027) but needs a task's view_state context —
    the `arm_due` pattern (:2282–2291: `view_state.reconcile` over
    the mounted state, then the fixture's task id) shows the setup;
    the `fixture()`/`rig` helpers (:2760 mount_task_detail and the
    rig builder) are the pattern to imitate, not copy (the
    duplication gate counts near-verbatim twins against UNCHANGED
    code — write the smaller rig this chunk needs).
  - Test 2 rows (keyscope-only): set the source, run
    `adapter.finish_mutation(&window)`, assert the bit true; drop the
    source, `finish_mutation` again, assert false. Sources: window
    properties for `timer_setter`/`habit_pause`/`habit_create`
    (`set_timer_setter_open`/`set_habits_pause_open`/
    `set_habits_create_open`); the adapter's own
    `adapter.recur_pause_open` bool for `series_pause` (private
    field, visible to the descendant test module); the production
    effect pair for `export_dialog` —
    `interpret(&window, UiEffect::ExportDialogOpen)` arms the VM
    (`interpret.rs:1158`, `ExportVm::seeded`) and
    `interpret(&window, UiEffect::ExportDialogClose)` drops it (the
    row asserts the bit after each and, for the close half, runs one
    `finish_mutation` when the close arm alone does not re-run the
    funnel).
  - One mount per test (`crate::mount` on `on_slint_thread`),
    sequential rows, each row leaving the state it found.
- **D8 — zero production bytes.** The chunk's diff is two test files.
  If stage 2 finds a production byte is needed, that is a finding
  (report + backlog issue), not the chunk.

## 3. The diff (allowed file set — nothing else)

1. `crates/taskboard-ui-slint/src/adapter/tests.rs` — append one
   `#[cfg(test)]` inner module (`shell_mirror_pull_oracle_tests`)
   holding tests 1–2 (D6) with their imports. SPDX header already in
   the file (AGPL-3.0-only, UI crate). No `mod.rs` edit (the module
   exists at `adapter/mod.rs:1910`).
2. `crates/taskboard-ui-slint/tests/inventory/fielded_popover_mask_census.rs`
   — append Side A2: the `SYNC_MIRROR_WRITES` table (23 rows, D5),
   the span-bounded write scan, test 3 (D6), and a module-doc
   paragraph declaring Side A2's mission (the write-half net).

Nothing else: no production file, no golden, no sidecar, no driver,
no journey file, no docs amendment (the census module doc paragraph
is part of file 2).

## 4. Proof protocol (TDD for a removal-oracle chunk)

The chunk's deliverable IS the bite, so the RED-first protocol takes
the bite form. Order matters: the tests are written first and must be
GREEN on the untouched tree (the pulls exist); each bite then proves
the oracle dies with its pull.

1. Write the three tests (D6/D7). Run the UI-crate suite:
   `scripts/run-quality-gates.sh cargo nextest run -p
   taskboard-ui-slint --no-fail-fast` → GREEN (quote the tail; this
   run is the tree's GREEN evidence).
2. **Bite 1** — remove the `date_editor` pull (sync.rs:2450–2452, the
   whole statement, one throwaway edit). Quote the RED from a
   filtered run (nextest filters
   `sync_view_context_mirrors_each_flow_backed` +
   `fielded_popover_census_side_a2` — the full suite already gave the
   tree's GREEN; the bites prove presence, stage 1's full-suite bite
   proved the palette class). EXPECTED RED (quote both):
   - `sync_view_context_mirrors_each_flow_backed_surface_into_its_shell_bit`
     (the date_editor row: bit stayed false)
   - `fielded_popover_census_side_a2_classifies_every_sync_view_context_write`
     (the bijection: found ≠ classified)
   AND every pre-existing test GREEN (the #2158 B5 absence claim
   re-proven on main beside the new teeth). Restore byte-exact
   (`git checkout --
   crates/taskboard-ui-slint/src/adapter/sync.rs`), `git status
   --short` must show only the two chunk files.
3. **Bite 2** — remove the `habit_pause` pull (sync.rs:2486). EXPECTED
   RED (filtered run):
   `the_self_healing_popover_pulls_mirror_their_flags_through_the_mutation_pass`
   (the habit_pause row: the bit did not follow the flag) + test 3;
   pre-existing tests green. Restore.
4. **Bite 3** — remove the `series_pause` pull (sync.rs:2497).
   EXPECTED RED (filtered run): the same test (the series_pause row)
   + test 3. Restore.
5. Final GREEN: the restored tree's full UI-crate suite green again
   (the gates' run, §5).
6. Bite-proof ledger (which single revert re-reddens which test):
   - revert sync.rs:2437–2443 (track_entries) / :2444–2446
     (review_walk) / :2450–2452 (date_editor) / :2502–2504
     (capture_dialog) → test 1 RED (its row) AND test 3 RED
   - revert :2465 (export_dialog) / :2481 (timer_setter) /
     :2486 (habit_pause) / :2491 (habit_create) / :2497
     (series_pause) → test 2 RED (its row) AND test 3 RED
   - revert ANY of the 23 writes → test 3 RED (the bijection)
7. The absence ledger (stage 2 completes it — the dispatcher's disk
   ruling 2026-12-23 capped stage 1 at one full-crate build): for
   each gap member and the one ladder-class confirmation, remove the
   pull, run a FILTERED suite (nextest filters on the observing
   binaries: the lib unit-test binary + the `structural` target),
   and record BOTH halves in the commit body: the new test's RED
   (the tooth) AND every pre-existing test green (the member's
   absence evidence on that tree). Restore byte-exact after each.
   Members: `habit_pause` (:2486), `series_pause` (:2497),
   `date_editor` (:2450–2452), `export_dialog` (:2465),
   `habit_quota` (:2476 — the ladder-class confirmation bite: expect
   PRE-EXISTING journey REDs beside no new-test RED, certifying the
   bite-1 mechanism generalizes).
8. The commit body quotes each RED run's failing lines and the GREEN
   tail (rebase-merge hygiene: the commit stands alone).

## 5. Gates and the lowest layer

- Lowest layer that proves the change: the lib test binary's
  in-crate funnel tests (tests 1–2) — they drive
  `interpret`/`finish_mutation` directly, one layer above the pull.
  The census (test 3) is the integration-tier net; the consumer half
  stays where it is (census Side A's `scope_stack` truth, unchanged).
- Stage 2's gate (per the dispatch discipline): the pre-commit hooks
  (clippy through the memory gate) + the whole UI-crate suite through
  the wrapper (the command in §4.1) + `scripts/memory-gate.sh
  --preflight cargo fmt --all -- --check` and `scripts/memory-gate.sh
  --preflight cargo deny check`. Doc tests: no doc change; the
  dispatcher's suite owns them.
- Every cargo invocation goes through `scripts/memory-gate.sh`
  (or the `run-quality-gates.sh` argument form for suites). No bare
  cargo. No coverage trio locally. No `cargo mutants` (§11).

## 6. Golden ledger (measured expectation)

- **Expectation: ZERO golden changes.** No `.png`, no
  `.geometry.toml` sidecar, no atlas corpus delta, no named elements
  added/removed/renamed (the chunk adds no UI markup), no golden
  manifest row. Cause: the diff is two Rust test files.
- Proof: `git diff origin/main...HEAD --stat --
  crates/taskboard-ui-slint/tests/goldens` is empty AND the golden/
  atlas suites inside the UI-crate run are green. The corpus oracle
  (`scripts/layout_review.py ... --geometry`) is not run — no
  sidecar changed.
- **No `TASKBOARD_REGEN_GOLDENS=1` command may be run in any stage.**

## 7. UX journey citation

None — nothing a user can see. The chunk adds tests only; no verb,
badge, view, or setting changes. `scripts/ux-coverage.sh` is not
applicable (no UX journey plan in origin; no surface delta).

## 8. Merge class

**On green.** Internal-only test chunk: no golden re-baseline (nothing
for the operator's render review), no keyboard-interaction change
(nothing for the keyboard review). Handoff = PR open + required
checks green; the user merges on GitHub.

## 9. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2251 ("KeymapShell mirror-pull removal oracle", issue #2251), branch test/keymap-shell-pull-removal-oracle-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-keymap-shell-pull-removal-oracle-2026-12-23.

BINDING RULES (restated; they bind you, not just the plan):
- THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-keymap-shell-pull-removal-oracle-2026-12-23 && `. Check `git rev-parse --abbrev-ref HEAD` and `git status --short` before you touch anything. Never read or measure code in /home/viktoria/src/taskboard (stale main).
- EVERY cargo invocation goes through scripts/memory-gate.sh <command> (or scripts/run-quality-gates.sh <cmd> for the suite — argument form only, never bare). The full workspace suite ONLY as `scripts/run-quality-gates.sh cargo nextest run --workspace`. Never the coverage trio. Never `cargo mutants`. Non-compiling commands (fmt check, cargo deny) run in preflight mode: `scripts/memory-gate.sh --preflight <cmd>`.
- Commands over ~3 minutes run in the background; no foreground sleep of 25 s or more (a subagent is killed after ~600 s without observable activity); commit all landed work BEFORE any wait; if the gate lock is contended and no useful work remains, report "gate deferred: lock held by <holder>" and end the stage.
- BACKGROUND HYGIENE: stop only background commands YOU started, by the task id or PID your own tool call returned. NEVER kill by a command pattern — the dispatcher's tbdisp-* landing chains and other agents' commands run on this box.
- Never `--no-verify` on a commit. Never push, never open a PR.
- No `TASKBOARD_REGEN_GOLDENS=1` command — ever, in any form.
- Read before Write. A throwaway edit is restored byte-exact; after each bite `git status --short` must show only the two chunk files.

WORK (the plan is .artifacts/plans/2026-12-23-keymap-shell-pull-removal-oracle-dispatch-plan.md — read §2 decisions, §3 file set, §4 proof protocol, §6/§7/§8 first):
1. Read AGENTS.md, your stage digest (.artifacts/templates/stage-digests/implementer.md), docs/testing_strategy.org §9, the plan, and the seams: crates/taskboard-ui-slint/src/adapter/sync.rs:2417-2546 (the 23 pulls), src/keyscope.rs:301-465 (the consumer ladder), src/shell.rs:43-217 (KeymapShell + the synthetic chain), tests/inventory/fielded_popover_mask_census.rs (Side A + shell_with + blanked/body helpers), src/flow_table_tests.rs (the interpret-drive pattern), src/adapter/tests.rs + src/adapter/mod.rs:1910 (the test module you extend), src/test_platform.rs:199 (on_slint_thread).
2. TDD, bite form (plan §4): write the three tests FIRST (names in plan D6, drives in D7, homes in §3), get them GREEN on the untouched tree through the UI-crate suite, THEN run the bite ledger: bites 1-3 (date_editor / habit_pause / series_pause — single-statement throwaway removals in sync.rs; quote each RED with its failing test names AND the pre-existing-tests-green half; restore byte-exact and verify `git status --short` after each) AND the absence ledger (plan §4 item 7: export_dialog + the habit_quota ladder-class confirmation — each bite's run is FILTERED to the observing binaries named in plan §1.4 and records BOTH halves). The commit body quotes every RED run and the final GREEN tail. NOTE: the stage-1 bite of `palette` (11 journey REDs, plan §1.4 bite 1) is the reason NO behavioral rows exist for the ladder-read members — do not add rows for palette, focus_overlay, notification_surface, habit_history, habit_quota, habit_editor, or cascade_confirm.
3. Allowed diff: ONLY crates/taskboard-ui-slint/src/adapter/tests.rs and crates/taskboard-ui-slint/tests/inventory/fielded_popover_mask_census.rs (plan §3). ZERO production bytes (plan D8): if you believe one is needed, STOP that thread, report it as a finding, and file a backlog issue instead — the chunk stays tests-only.
4. Boundaries: PRs #2270/#2275 touch tests/support/driver.rs, tests/support/atlas_dump.rs, tests/journey_suites.rs and goldens — none of those files may appear in your diff. No golden or sidecar change of any kind (plan §6); no named-element change.
5. Gates before you report: pre-commit hooks green on your commit (clippy runs through the memory gate inside the hook); `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` green (background it, do useful work between polls — the run is the §4 GREEN evidence); `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and `scripts/memory-gate.sh --preflight cargo deny check` green. Commit exactly one commit: `test(ui): the sync.rs mirror pulls get a removal oracle (#2251)`.
6. Duplication scan before you report: `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"` — pass iff exit 0 AND no `counted:` line reports more than 0 new lines. Quote the exact lines in your report. (Watch: your new mount/handover helper must not near-verbatim-copy the unchanged handover blocks in src/test_platform.rs or src/keymap_adapter_tests.rs; the census write-scan loop must stay structurally distinct from the file's unchanged Side B mount-scan loop.)
7. Backlog duty: any out-of-scope finding becomes a `backlog:` issue the moment you find it (search first; full label set; existing labels only). Report the numbers.

REPORT (your last message IS the report): per-gate results with counts, the three bite REDs quoted (test names + failing-row messages), the GREEN tail quoted, the dupscan lines, any deviation from the plan and why, issue numbers filed or commented, times from `date`.
```

## 10. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2251 ("KeymapShell mirror-pull removal oracle", branch test/keymap-shell-pull-removal-oracle-2026-12-23), worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-keymap-shell-pull-removal-oracle-2026-12-23.

BINDING RULES (restated):
- THE CWD TRAP: start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-keymap-shell-pull-removal-oracle-2026-12-23 && `. Check `git rev-parse --abbrev-ref HEAD` and `git status --short` first. Never read or measure code in /home/viktoria/src/taskboard.
- Every cargo call goes through scripts/memory-gate.sh; suite runs only as `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` (backgrounded, useful work between polls). You run NO local workspace suite — the dispatcher owns it between landing and ship. No coverage trio. No `cargo mutants`. No `TASKBOARD_REGEN_GOLDENS=1` command.
- Long-command discipline: >~5 min commands run backgrounded; no foreground sleep ≥ 25 s; commit all landed work before any wait; flock deferral: if the gate lock is held and no useful work remains, report "gate deferred: lock held by <holder>" and end the stage.
- BACKGROUND HYGIENE: stop only background commands YOU started, by task id or PID; never kill by pattern (tbdisp-* chains run here).
- Your scope ends at PR-open: push, open the PR, report. The dispatcher owns CI watch, merge-state verification, teardown, and at-merge issue closures. Never merge; never touch main. Never `--no-verify`. Never push without the PR step's --force-with-lease spelling.

WORK:
1. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (drop already-merged duplicates; resolve only real conflicts; push --force-with-lease if history moved). Then review the full branch diff versus the post-rebase base against the plan (.artifacts/plans/2026-12-23-keymap-shell-pull-removal-oracle-dispatch-plan.md §3/§4/§6) + AGENTS rules + the code-quality mandate below.
2. Functional traps (this chunk's specific invariants):
   - The diff shape is LAW: exactly two files changed (src/adapter/tests.rs, tests/inventory/fielded_popover_mask_census.rs) and ZERO production bytes — `git diff origin/main...HEAD --stat -- crates/taskboard-ui-slint/src/adapter/sync.rs crates/taskboard-ui-slint/src/shell.rs crates/taskboard-ui-slint/src/keyscope.rs` must be EMPTY. Any production byte is a blocker finding.
   - The census table must hold exactly the 23 writes of sync_view_context (plan §1.1). Recount from sync.rs:2424-2541; a missing or extra row is a finding (both sides of the bijection must hold).
   - The three test names are binding (plan D6); verify each is unique in its binary and that no existing test was weakened (the diff on the census file must only ADD; Side A/Side B unchanged).
   - Spot-check the oracle is live: ONE bite (remove the date_editor pull, sync.rs:2450-2452 — the gap-class representative; NOT palette, whose pull reddens pre-existing journeys per plan §1.4 bite 1), run a filtered UI-crate run, confirm tests 1 and 3 RED with the plan §4.2 names and pre-existing tests green, restore byte-exact, confirm the tree clean. Quote the RED.
   - The commit body must carry the RED/GREEN evidence (rebase-merge hygiene); a missing evidence block is a finding — fix by amend, never a duplicate-subject fixup.
3. Code-quality mandate (verbatim, applies to you): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Gates you re-run: the pre-commit hooks (automatic on your commits), the UI-crate suite (backgrounded), `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and `scripts/memory-gate.sh --preflight cargo deny check`. The duplication scan: `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"` — pass iff exit 0 AND no `counted:` line reports more than 0 new lines; quote the exact lines.
5. Fix every finding on the branch (amend/reword into the chunk's commit — no duplicate-subject fixups).
6. Ship: push the branch (git push origin <branch>, or --force-with-lease after your rebase), open the PR to main with gh. PR body: `Closes #2251` (the chunk's own issue — no other close keyword; name related work "related, untouched by this PR": the #2158 plan's B5 finding). The merge class is ON GREEN (plan §8 — no render or keyboard review hold). Do NOT watch CI: report the URL and stop.
7. Backlog duty: any out-of-scope finding becomes a `backlog:` issue (search first; full label set; existing labels only). Report the numbers.

REPORT (your last message IS the report): verdict, findings (functional + mandate), what you fixed, the spot-check RED quote, PR URL, dupscan lines, issues filed or commented, times from `date`.
```

## 11. Mutation hand-off note (a note only — nobody runs mutants)

A dedicated mutation chunk (not this one — stage-2/3 agents never run
`cargo mutants`, operator ruling 2026-12-16) could later verify the
census bijection kills mutants on the `sync_view_context` writes
(deleting a `self.shell.X = ...` line should be killed by test 3, and
— for the nine driven gap rows — by test 1 or 2). Pair `--file
crates/taskboard-ui-slint/src/adapter/sync.rs` with an unanchored
`--re` per docs/testing_strategy.org §13. This plan's §4 bite ledger
is the hand-off's input; no mutation work is scheduled here.

## 12. Needs a ruling

**Does this chunk change anything a user can see? No — the diff is
tests-only; no verb, badge, view, setting, or pixel changes.**

Ruling question — which oracle shape lands (the operator's standing
authorisation of 2026-12-23 lets the DISPATCHER take the recommended
option for an internal-only chunk and record it on the issue; this
chunk is internal-only, and the question reverses nothing recorded —
the issue itself proposes both shapes without choosing):

1. **Hybrid (RECOMMENDED)** — the two behavioral funnel tests (the
   four flow-shadowed gap rows + the five keyscope-only gap rows)
   PLUS the census Side A2 bijection netting all 23 writes. Reasons:
   the tests observe the pushed mirror through the production funnel
   and die with a dead funnel, on exactly the nine pulls whose gap
   the issue (as narrowed by §1.2) still names; the table guarantees
   totality over every pull including those whose oracles already
   exist elsewhere; both halves of the mirror→consumer path end up
   pinned (tests = write half, existing census Side A = consumer
   half). Cost: ~3 tests, 2 files, still effort:low.
2. Census Side A2 only — the issue's primary proposal. Smallest diff
   (one file, one test), total net, but blind to a dead funnel and
   observes no mirror.
3. Behavioral tests only — strongest observation on the nine driven
   rows, but the fourteen un-driven pulls stay off-net and the
   funnel-death blind spot stays open.

No other ruling is needed: scope (the 23-write inventory, the
nine-pull gap set per §1.2), homes, names, gates, golden ledger, and
merge class are decided in §2–§8 with recorded reasons.
