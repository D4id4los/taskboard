# [Plan] Chunk #2139 — the atlas dump's element walk (`all_elements_on`) drops its stacked `match_descendants()`

- **Date**: 2026-12-22
- **Kind**: single-chunk plan (three-stage protocol: planning → implementation
  → review), branch `test/driver-all-elements-on-2026-12-22`, one PR, one
  issue (#2139).
- **Origin**: GitHub issue #2139 (filed from the test-support hygiene batch
  planning, `.artifacts/plans/2026-12-21-test-support-hygiene-batch-plan.md`
  §11); the sibling fix landed as PR #2148 / commit `4ba44462e` (#1838); the
  dispatcher's cross-link comment on #2139 promised "the #1838 shape, with
  its own RED/GREEN measurement".
- **Status**: PARTIALLY READY — **the issue's output-equivalence premise is
  refuted** by this planning's vendored-source read (§3): the proposed edit
  is NOT output-identical; it adds every depth-1 element to the atlas dump,
  which changes committed geometry sidecars. Guard (c) as briefed
  (byte-identical corpus) cannot hold for the edit itself. Stage 2 is
  **GATED on the operator's ruling on Q1 (§4)**; both outcome branches are
  fully spelled below. The reading half of this plan is complete and final.

---

## 1. Scope & premise — measured on this tree (origin/main @ 5e54c11ba)

All citations read in this session at
`crates/taskboard-ui-slint/tests/support/driver.rs` unless noted.

### 1a. The three query fns

| fn | lines | chain | verdict |
|---|---|---|---|
| `SlintDriver::find_all_by_id` | :437-456 | `from_root(&window).match_id(id).find_all()` | already post-#1838 (no stack); `dedupe_instances` + exact-id filter |
| `find_all_by_id_on` (free fn, probes) | :517-527 | `from_root(component).match_id(id).find_all()` | **no stacked instruction** — nothing to fix |
| `all_elements_on` (free fn, the atlas dump's walk) | :534-543 | `from_root(component).match_descendants().find_all()` | **the target**: the stacked second `MatchDescendants` |

`dedupe_instances` sits at :567-583 (geometry-bits key, first occurrence
kept via `HashSet::insert` in a `filter`), doc comment :545-566.
`all_elements_on`'s doc comment :529-533 claims "Every visible element in
the component's tree" — **already false today at depth 1** (§3).

### 1b. The `all_elements_on` caller census (grep over `crates/`, this tree)

1. `tests/support/atlas_dump.rs:482` — `dump_sorted`, the ONLY row producer
   for the atlas corpus (`.iter().map(mint_row).filter(not anonymous).collect()`
   then `rows.sort_by(row_order)` at :482-488).
2. `tests/support/driver.rs:916` — the harness selftest
   `driver_selftest_walk_yields_qualified_ids_and_labels` (:884-929);
   consumes via order-insensitive `any()` predicates only (:917-926).

No other callers (grep `all_elements_on` returns exactly these plus the
definition and a doc-comment mention at :878). Consequences: **walk order
is unobservable** (`dump_sorted` sorts at :487; the selftest uses `any()`),
so the only real equivalence risk is the output SET.

### 1c. The corpus compare path (the guard's oracle)

`dump_sorted(handle.window())` per atlas cell
(`tests/atlas/common.rs:251`), then `verify_sidecar_against_capture`
(`tests/atlas/common.rs:282-301`): re-render the sidecar from the fresh
rows — substituting the committed `capture` date, the one clock-derived
byte — and assert **byte-identity** with the committed file. The regen
spelling is scoped to the binary (`tests/atlas_suites.rs:6-9`):
`TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
--test atlas_suites`. The corpus: 67 `*.geometry.toml` sidecars + PNGs +
`manifest.toml` (`tests/goldens/`, committed). Capture dates are per-regen
provenance — 5 distinct dates across the 67 files today.

### 1d. The #2148 precedents this plan reuses

- Structural pin: `the_slintdriver_id_query_is_single_descendants`
  (driver.rs:1076-1106) — marker-with-trailing-`{` + brace-balanced body
  scan, asserts no `.match_descendants()` in the extracted span.
- Behavioural characterization pin:
  `find_all_by_id_reports_one_entry_per_instance` (driver.rs:1022-1062).
- The "raw-census instrument" was a **throwaway** (`dbg!` snippet in the
  behavioural test, measured, removed, zero residue verified — PR #2148
  body and batch plan §5c). There is **no committed census instrument to
  reuse**; the #2139 measurement recreates the throwaway shape (§5a).
- `tests/support/` compiles into six test binaries; the pins run per
  binary (PR #2148 review note). The recipes below use `--test atlas_suites`
  (one binary, self-contained: `tests/atlas_suites.rs:24-25` includes
  `support/mod.rs`, which declares `pub mod driver` at :13).

## 2. Decisions, each with its recorded reason

**D1 — The exact edit (branch (a) only): drop `.match_descendants()` from
`all_elements_on`; `dedupe_instances` STAYS.**
The chain becomes `ElementQuery::from_root(component).find_all()…`
(driver.rs:536-538, delete line :537). Reason for keeping dedupe: with one
`MatchDescendants`, the raw walk yields each element handle exactly once
(§3), so dedupe's surviving role is the **coincident-geometry collapse**
(atlas_dump.rs:476-479: "genuinely coincident elements collapse with them
— accepted, never re-widened (#373's lesson)") and the geometry-identity
belt for the id queries. Removing it would ALSO change the corpus (distinct
geometry-equal elements would double-row) and abandon the #373 identity
contract. #1838 kept it for the same reason (batch plan §5b, Hunk 2).

**D2 — `find_all_by_id_on` is NOT in scope.**
Read at :517-527: its chain carries no `.match_descendants()`; it has been
in the single-instruction shape since #373 (batch plan §1's verification).
The issue names only `all_elements_on`; there is nothing to edit, so the
scope question resolves itself — recorded here so stage 2 does not "fix"
it.

**D3 — The output-equivalence premise is REFUTED; see §3.** The edit's
correctness therefore rests on Q1's ruling, not on identity.

**D4 — The doc-comment correction rides the edit (branch (a)) or stands
alone (branch (b)).** Two sites, corrected once for both queries:
- `dedupe_instances` doc (driver.rs:545-566): today's text is stale on two
  counts — "the multiplicity it **once** masked" is wrong while
  `all_elements_on` still feeds it per-ancestor duplicates, and "the **id
  query's** own stacked descendants instruction" attributes the mechanism
  to the id query only, while `all_elements_on` carries the identical
  stacked instruction. Post-fix wording: both queries were single-stacked
  until #1838/#2139; the helper's surviving job is the coincident-instance
  collapse; the per-position walk yields each depth ≥ 1 element once (the
  stacked spelling yielded depth-1 nodes ZERO times — the precise §3
  statement replaces the loose "yields each element once").
- `dump_sorted` doc (atlas_dump.rs:469-479): "the dump sees the mounted,
  visible tree exactly" is false today (depth-1 omitted — §3); post-fix it
  becomes true and "collapses the traversal's per-ancestor duplicates"
  becomes stale (only the coincident collapse survives). Branch (b)
  wording: state the depth-1 omission and its stacked-spelling cause as
  current behaviour, pointing at #2139.

**D5 — Sibling overlap: NONE.** Verdict with command output in §7.

**D6 — Mutation accept-list: the touched file carries zero pinned rows**
(`grep -n "tests/support/driver.rs" scripts/mutation-accepted.txt` → no
match; `grep -c "taskboard-ui-slint/tests"` → 0). The dispatcher
renumbers nothing at landing. See §8.

**D7 — Class facts: test-support only; no UX journey plan owed.** §9.

## 3. The output-equivalence argument — REFUTED (the depth-1 finding)

The issue claims "first-occurrence pre-order in both spellings", and the
dispatch brief asked this plan to prove it or name it a finding. **It does
not hold; it is a finding.** Proof from the vendored sources
(`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`):

1. `ElementQuery::from_root` seeds `query_stack: vec![MatchDescendants]`
   (`i-slint-backend-testing-1.18.1/search_api.rs:235-237,416-421`).
2. `match_recursively` (`search_api.rs:169-217`) emits an element ONLY when
   the instruction stack is empty (`:175-177`). A `MatchDescendants`
   instruction never emits the current element; it walks
   `visit_descendants_impl` (`:349-392`), which is a **full recursive
   pre-order walk** of the subtree (`i-slint-core-1.18.1/item_tree.rs:
   980-1016`; the per-child recursion at `:994`), expanding each visited
   item into its `ElementHandle`s (`search_api.rs:330-336,383-389`).
3. Stacked `[MD, MD]` (today): emissions = { e : depth(e) ≥ 2 }, each once
   per strict ancestor (depth−1 times). **A depth-1 node is never emitted**:
   it is visited only as the outer walk's `d` and the MD branch never
   emits the element it stands on. The first-occurrence order of the raw
   sequence is strict pre-order restricted to depth ≥ 2.
4. Single `[MD]` (proposed): every node at depth ≥ 1 emitted exactly once,
   strict pre-order.
5. Therefore the single spelling **adds every depth-1 element** to the
   output. Order being unobservable (§1b), the delta is a pure SET delta.

AppWindow's depth-1 inventory (`ui/app-window.slint`, top-level
declarations): `key-root := FocusScope` (:768, always mounted, visible,
source id → qualified `AppWindow::key-root`), and the conditionals
`track-unit := Rectangle` (:1621, 100%×100%), `track-modal-unit :=
Rectangle` (:1777, 100%×100%), `board-color-host := AnchoredOverlayHost`
(:2079). `ElementHandle::id()` returns the qualified source id
(`search_api.rs:505-516`), so each becomes a **non-anonymous dump row**;
FocusScope items do produce handles (FocusScope rows exist in committed
sidecars at depth ≥ 2).

Corpus corroboration that depth-1 is excluded today: `key-root` appears in
**none** of the 67 sidecars, while its depth-2 children `AppWindow::toolbar`
(:777) and `AppWindow::status` (:1197) are present in them. A scan of all
committed rows for full-window rects carrying id/label finds **0**, so a
first-occurrence shadow-flip (a depth-1 node geometry-equal to a later
labelled node, dropped by dedupe) has no committed candidate — the
expected corpus delta is pure row addition. (The census, §5a, and the
corpus compare remain the empirical oracles; any LOSS of a committed row
in the post-fix diff is a STOP even under branch (a).)

The same depth-1 edge exists in the landed #1838 fix
(`[MD, MD, MatchId]` also never emitted depth-1 id-matches) — unobservable
because no caller queries a depth-1 id. Noted on #2139 (comment
7937443861), no action owed.

## 4. Operator question Q1 (GATES stage 2)

The dispatch brief expected no ruling ("a mechanical test-support
change"); the refuted premise overturns that. Per the brief this is
written as a numbered question with options and a recommendation — it is
NOT decided here.

**Q1: May the atlas geometry sidecars be re-baselined (row additions only)
as the accepted outcome of dropping the stacked `match_descendants()` from
`all_elements_on`?**

- **Option (a) — proceed WITH the corpus extension (RECOMMENDED).** Land
  the edit; the re-baseline rides the SAME commit as the behaviour change
  (AGENTS §8 golden law); PNGs stay byte-identical (the renderer path is
  untouched — zero pixel change); only `*.geometry.toml` rows are added
  (plus each rewritten file's `capture` line bumped to the regen date —
  the regen protocol's own provenance byte, `atlas_dump.rs:129-131`).
  Rationale: the depth-1 omission is an accident of the stacked spelling,
  not a designed contract — the dump claims "every visible element" and
  silently misses the keyboard focus scope and every top-level overlay
  host today. The fix makes the dump match its own doc.
- **Option (b) — stand down the edit; land the prose corrections only.**
  The corpus stays frozen; `dedupe_instances`' and `dump_sorted`'s docs
  state the true mechanism and the depth-1 omission (D4 branch-(b)
  wording); the redundant O(depth × nodes) walk stays, recorded as
  accepted debt on #2139 (issue stays open). No pin lands (it would stay
  RED by design).

Post the ruling on #2139; the dispatcher holds stage 2 until it lands.

## 5. Guards & measurements (exact recipes; expected results)

### 5a. The census (throwaway, NEVER committed — the #1838 §5c precedent)

In `driver_selftest_walk_yields_qualified_ids_and_labels`
(driver.rs:884-929), after the mount, temporarily measure BOTH spellings:

```rust
// THROWAWAY census — remove before staging (git diff must be empty of it)
for (label, raw) in [("stacked", ElementQuery::from_root(&handle.window())
        .match_descendants().find_all()),
     ("single", ElementQuery::from_root(&handle.window()).find_all())] {
    let mut census = std::collections::BTreeMap::<(String, [u32; 4]), usize>::new();
    for h in &raw {
        let p = h.absolute_position();
        let s = h.size();
        *census.entry((h.id().unwrap_or_default().to_string(),
            [p.x.to_bits(), p.y.to_bits(), s.width.to_bits(), s.height.to_bits()]))
            .or_default() += 1;
    }
    let multi: Vec<_> = census.iter().filter(|(_, n)| **n > 1)
        .map(|(k, n)| (k.0.clone(), *n)).collect();
    eprintln!("census {label}: raw={} tuples={} multi={multi:?} key-root={}",
        raw.len(), census.len(),
        census.keys().any(|(id, _)| id == "AppWindow::key-root"));
}
```

Run (background + polls; expected minutes on a warm target dir):

```sh
scripts/memory-gate.sh cargo test -p taskboard-ui-slint --test atlas_suites \
  driver_selftest_walk_yields_qualified_ids_and_labels -- --nocapture
```

- BEFORE the edit: `stacked` shows `multi` entries with count > 1 (the
  per-ancestor multiplicity, live on this tree) and `key-root=false`;
  `single` shows all counts == 1 and `key-root=true` — the depth-1 delta
  observed, not assumed.
- AFTER the edit: the landed path is the `single` spelling — all counts
  == 1 (`key-root=true`). Record both observations in the commit body.
- Remove the instrument; restore the file byte-identically
  (`git diff crates/taskboard-ui-slint/tests/support/driver.rs` shows only
  the intended hunks). Never `git checkout -- <file>` over live work —
  reverse the hunk deliberately and re-verify.

### 5b. The structural pin (branch (a); RED-first)

New test in driver.rs's `#[cfg(test)] mod tests` (:717), same shape as
`the_slintdriver_id_query_is_single_descendants` (:1076-1106):

- Name: `the_all_elements_query_is_single_descendants`.
- Marker: `"pub fn all_elements_on<C: slint::ComponentHandle>(component: &C) -> Vec<Element> {"` (unique in the file; trailing ` {` keeps it off the doc
  mentions), brace-balanced body scan, assert the span contains no
  `.match_descendants()`, message: "the all-elements query's chain carries
  no stacked descendants match (from_root already matches all
  descendants)".
- Doc comment: cite #2139, the depth-1 finding (§3), and the twin pin's
  law; note the self-scan precedent (file-read only, no platform init).

**RED on the un-edited tree** (the body at :534-543 contains
`.match_descendants()` at :537):

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites \
  the_all_elements_query_is_single_descendants
# expect: FAIL — "the all-elements query's chain carries no stacked
#         descendants match (from_root already matches all descendants)"
```

**GREEN after the edit** (same command, expect PASS).

### 5c. The corpus guard (compare path is the oracle)

- Branch (b): `git status --short crates/taskboard-ui-slint/tests/goldens/`
  must be EMPTY after the full suite. Any sidecar diff = STOP.
- Branch (a): the atlas compare is EXPECTED to fail on row additions
  between the edit and the re-baseline; the re-baseline then rides the
  edit's commit. Post-re-baseline, `git status --short … goldens/` after
  the full-suite run must show exactly the re-baselined sidecars and
  nothing further (the suite's compare path rewrites nothing). Review the
  sidecar diff: **additions only** (each new row must be a depth-1
  element of the dumped component — e.g. `AppWindow::key-root`) + the
  `capture` line bump; **any deleted or geometry-changed committed row is
  a STOP** (shadow-flip or worse: restore, report). PNGs must show NO
  diff lines. If the atlas suite runs flaky: never fix it here — comment
  the observation on issue #1888 and re-run once.
- **CORRECTION (stage 2, 2026-12-23, dispatcher-sanctioned): the
  full-binary regen spelling needs `--no-fail-fast`.** Measured on this
  chunk: in `TASKBOARD_REGEN_GOLDENS=1` mode every capture test
  re-records its cells and then deliberately fails ("atlas cells
  regenerated — review the PNG + sidecar diff before landing",
  `tests/atlas/common.rs:104`); nextest's fail-fast then cancels the
  queue (~0.35 s in) and the cells owned by tests that sort after the
  first failing job are never reached — here the seven cells of
  `tests/atlas/surfaces.rs`, whose module sorts last
  (`catalogue` < `harness_selftest` < `legacy_remount` < `primary` <
  `settle_hooks` < `surfaces`); three full-binary re-runs produced
  byte-identical coverage (61/68 sidecars, the same seven unreached).
  This is #2171's mechanism; the working full-corpus spelling is the
  same command with `--no-fail-fast` appended (one run reaches all 69
  tests; already-regenerated cells rewrite byte-identically modulo the
  capture byte). The #2171-recorded per-test alternative stays valid.
  The compare-mode suite is the decisive oracle afterwards: every cell
  must compare equal and `git status` must show exactly the
  re-baselined sidecars.

### 5d. The dedupe/doc corrections — D4, riding the edit (a) or alone (b).

## 6. Tests this plan names (no test weakened)

- NEW (branch (a)): `the_all_elements_query_is_single_descendants`
  (structural pin, RED-first, §5b).
- UNCHANGED and must stay green:
  `the_slintdriver_id_query_is_single_descendants`,
  `find_all_by_id_reports_one_entry_per_instance`,
  `driver_selftest_walk_yields_qualified_ids_and_labels` (its `any()`
  predicates hold under both spellings; under (a) the walk only gains
  rows).
- The census is a throwaway instrument, never a committed test (§5a); no
  committed test pins today's depth-1 omission (the "no pins of today's
  behaviour" rule, AGENTS §5).

## 7. Sibling overlap verdict (measured)

Commands run this session:

```
git diff --stat origin/main...test/golden-coverage-chunk-c-2026-12-22 -- crates/taskboard-ui-slint/tests/support/
  → tests/support/legacy_walks.rs | 34 +++++  (NEW file only; driver.rs untouched)
git diff --stat origin/main...refactor/ui-panel-owned-walk-idiom-2026-12-22 -- crates/taskboard-ui-slint/tests/support/
  → (empty; the branch's entire diff is its plan doc, +563 lines)
gh pr view 2177 --json files
  → plan doc, habit goldens (2 PNG + 2 sidecar), habit_surface_journeys.rs,
    ui/views/task-view.slint — no tests/support/ path
```

**Verdict: no sibling touches `tests/support/driver.rs`; the byte-parallel
edit risk is nil.** Note only: golden-coverage-chunk-c ADDS new corpus
files (independent; no overlap with this chunk's sidecar set — its added
sidecars are net-new files, and this chunk's re-baseline under (a) rewrites
only files present on this branch's tree).

## 8. Mutation accept-list hand-off

`grep -n "tests/support/driver.rs" scripts/mutation-accepted.txt` → **no
match** (exit 1); `grep -c "taskboard-ui-slint/tests"` → **0**. The
touched file carries no pinned rows; the dispatcher renumbers nothing at
landing. (Agents never edit that file; recorded for the dispatcher per the
brief.)

## 9. Class facts

- **Test-support only**: the edit touches `tests/support/driver.rs` (+ the
  two doc sites) and, under (a), committed test goldens. No production
  file, no `.slint` change, no user-visible capability → **no UX journey
  plan is owed** (docs/ux_planning.org activation law; the chunk's only
  "surface" is the test corpus).
- **Merge class**: under (a) test-support + test-golden sidecar
  additions, zero pixel change → **merges on green, never held**. Under
  (b) docs-only → merges on green.
- **Zero golden bytes (branch b) / zero PNG bytes (branch a)**; zero
  keymap snapshots in every branch.

## 10. Commit plan

- Stage 1 (this session): ONE commit at the end —
  `docs(plan): drop the stacked match_descendants from all_elements_on (#2139)`
  carrying `.artifacts/plans/2026-12-22-driver-all-elements-on-plan.md`.
  Docs-only; the pre-commit hook runs `scripts/memory-gate.sh --preflight`
  → a cold-workspace clippy (~6.4 GiB, several minutes, no exclusive
  lock) because this branch's target dir is empty. Gate on
  `grep MemAvailable /proc/meminfo` ≥ 16000000 kB before committing (poll
  in the background at 60 s if lower); run the commit in the background
  with polls; commit ONCE; never `--no-verify`.
- Stage 2, branch (a): ONE standalone commit —
  `test(ui): the atlas dump's element walk drops its stacked descendants match (#2139)`
  — body carries: the §3 finding + the Q1 ruling reference, the census
  numbers (both spellings, before/after), the RED→GREEN pin evidence, the
  re-baseline inventory (sidecars touched, additions-only + capture bumps,
  PNGs byte-identical), `Closes #2139`. The re-baseline rides the SAME
  commit (AGENTS §8). Commit hygiene for rebase merges: the commit must
  build and pass the fast gate standalone.
- Stage 2, branch (b): ONE commit —
  `docs(ui): the element-query docs state the true multiplicity mechanism and the depth-1 omission (#2139)`
  — prose only (driver.rs:545-566, atlas_dump.rs:469-479), no pin, no
  edit, corpus untouched. #2139 stays OPEN (commented, not closed).

## 11. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2139 ("driver.rs
all_elements_on drops its stacked match_descendants"), branch
test/driver-all-elements-on-2026-12-22, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-driver-all-elements-on-2026-12-22.

THE CWD TRAP: the Bash tool resets its working directory between calls.
EVERY command starts with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-driver-all-elements-on-2026-12-22 && …`.
Never run git or cargo in /home/viktoria/src/taskboard (the main checkout).

PRECONDITION: the operator's Q1 ruling is posted on issue #2139 (the
dispatcher relays it in the dispatch message: BRANCH-A or BRANCH-B). If
no ruling is present, STOP and report instead of implementing.

RESOURCES: the dispatcher has pre-warmed this branch's target dir
(scripts/target-dir-for-branch.sh; the UI-crate test build costs 15-25
GiB cold). Verify `df --output=avail -BG / | tail -1` >= 120 GiB and
`grep MemAvailable /proc/meminfo` >= 16000000 kB before any cargo run;
if lower, wait (background poll every 60 s) — report instead of forcing.

BINDING DISCIPLINE (restated verbatim from the dispatch law):
- Long-command discipline: a subagent is killed after ~600s without
  observable activity. Any command expected to exceed ~5 minutes runs
  backgrounded (run_in_background) with short interleaved polls and
  useful work between polls; commit all landed work BEFORE any wait.
  Flock deferral: if scripts/run-quality-gates.sh's lock is held
  (--status shows a holder) and no useful work remains, commit, report
  "gate deferred: lock held by <holder>", end the stage.
- EVERY cargo invocation goes through `scripts/memory-gate.sh <command>`.
  The full suite ONLY as
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (the argument form — never the wrapper bare, #2086), backgrounded.
- Never `cargo mutants` (operator ruling 2026-12-16). Never `--no-verify`.
  No push, no PR — shipping is stage 3's last task. Never merge to main.
- Never `git checkout -- <file>` over live work; reverse hunks
  deliberately and re-verify with git diff.
- Flaky tests are never fixed: comment the observation on issue #1888 and
  re-run once.
- Out-of-scope findings become `backlog:` issues the moment they are
  found (AGENTS §7 standing authorization; search `gh issue list
  --search` first; full uniform label set at filing: backlog + >=1
  category + p1/p2/p3 + effort:low|medium|high + scope:existing|new).
  Report the numbers.

READ FIRST: AGENTS.md; the stage-1 plan
.artifacts/plans/2026-12-22-driver-all-elements-on-plan.md (§2 decisions,
§3 finding, §5 recipes, §10 commit plan); issue #2139 including the
stage-1 finding comment 7937443861 and the Q1 ruling.

BRANCH-A (ruling: corpus extension accepted):
1. Write the structural pin `the_all_elements_query_is_single_descendants`
   in driver.rs's `#[cfg(test)] mod tests` (plan §5b; same shape as the
   twin pin at driver.rs:1076-1106). RED evidence first:
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test atlas_suites the_all_elements_query_is_single_descendants
   → expect FAIL with the pin's assertion message. Record verbatim.
2. Drop `.match_descendants()` from `all_elements_on` (driver.rs:537).
   Nothing else in the fn changes; `dedupe_instances` stays.
3. Run the throwaway census (plan §5a) inside
   driver_selftest_walk_yields_qualified_ids_and_labels: record raw
   counts, multi tuples, key-root presence for BOTH spellings; expect
   the landed path all-==1 with key-root=true. Remove the instrument;
   verify git diff shows only the pin + the one-line edit.
4. GREEN evidence: the pin's command again → PASS. The neighbours stay
   green under one filtered run:
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test atlas_suites the_all_elements_query_is_single_descendants
   the_slintdriver_id_query_is_single_descendants
   find_all_by_id_reports_one_entry_per_instance
   driver_selftest_walk_yields_qualified_ids_and_labels
   → expect 4 passed per binary including atlas_suites.
5. Re-baseline the geometry sidecars (the corpus's sanctioned protocol,
   atlas_suites.rs:6-9 — the ONLY TASKBOARD_REGEN_GOLDENS=1 command this
   chunk may run, per the ruling):
   TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run
   -p taskboard-ui-slint --test atlas_suites --no-fail-fast
   (background + polls; stage-2 correction, see §5c: without
   --no-fail-fast the regen-mode capture tests' deliberate failures
   cancel the queue and the surfaces.rs cells are never reached,
   #2171's mechanism — measured 2026-12-23)
   Then review the diff: ONLY *.geometry.toml modified; additions-only
   rows (each a depth-1 element of the dumped component, e.g.
   AppWindow::key-root) + capture-line bumps; NO PNG diff lines; NO
   deleted/geometry-changed committed row (a deletion is a STOP: restore,
   report, do not re-baseline). Expected shape: all AppWindow-derived
   sidecars gain key-root (+ mounted conditional hosts where the cell
   opens them); manifest.toml unchanged.
6. Full suite (background + polls):
   scripts/run-quality-gates.sh cargo nextest run --workspace → green;
   then `git status --short crates/taskboard-ui-slint/tests/goldens/`
   shows exactly the re-baselined sidecars and nothing further.
7. Commit ONCE (plan §10 branch-(a) subject; body carries the census
   numbers, RED→GREEN evidence, re-baseline inventory, `Closes #2139`).
   Before git commit: grep MemAvailable /proc/meminfo >= 16000000 kB
   (background-poll at 60 s if lower). Re-read the diff for errors
   BEFORE committing. Never --no-verify.

BRANCH-B (ruling: corpus stays frozen):
1. No pin, no edit, no census commit. Optionally run the §5a census as
   report-only evidence (throwaway, removed, git diff clean).
2. Land the prose corrections only (plan §10 branch-(b) subject): the
   dedupe_instances doc (driver.rs:545-566) — both-queries attribution,
   "once" fixed, the precise depth-1 statement; the dump_sorted doc
   (atlas_dump.rs:469-479) — the depth-1 omission stated as current
   behaviour with the #2139 pointer. No taskboard-ui-slint behaviour
   change; `TASKBOARD_REGEN_GOLDENS=1` is FORBIDDEN in this branch.
3. Gates: pre-commit hooks (automatic) + the full suite ONLY via
   scripts/run-quality-gates.sh cargo nextest run --workspace
   (background + polls) → green; goldens git status EMPTY.
4. Commit ONCE; #2139 stays OPEN.

REPORT: per-gate results, the census numbers, RED→GREEN evidence
(branch A), the corpus diff shape (branch A) or the empty-goldens proof
(branch B), any deviation from the plan and why, backlog issue numbers.
```

## 12. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2139, branch
test/driver-all-elements-on-2026-12-22, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-driver-all-elements-on-2026-12-22.

THE CWD TRAP: the Bash tool resets its working directory between calls.
EVERY command starts with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-driver-all-elements-on-2026-12-22 && …`.
Never run git or cargo in /home/viktoria/src/taskboard (the main checkout).

BINDING DISCIPLINE: identical to stage 2's block above (long commands
backgrounded with polls; every cargo invocation through
scripts/memory-gate.sh; the full suite ONLY as
scripts/run-quality-gates.sh cargo nextest run --workspace; never
cargo mutants; never --no-verify; no TASKBOARD_REGEN_GOLDENS=1 run in
review unless re-recording a stage-2 evidence gap byte-identically;
flaky tests → comment on #1888 and re-run once; out-of-scope findings →
backlog issues with the full uniform label set; your scope ENDS at
PR-open — the dispatcher owns CI watch, teardown, and issue closures).

1. Begin by rebasing onto main: git fetch origin --prune; rebase the
   branch onto origin/main (drop already-merged duplicates; resolve only
   real conflicts); push --force-with-lease if history was rewritten.
2. Read AGENTS.md, the stage-1 plan
   (.artifacts/plans/2026-12-22-driver-all-elements-on-plan.md), issue
   #2139 with the finding comment and the Q1 ruling. Review the full
   branch diff versus the post-rebase base against §2's decisions and
   §5's acceptance evidence.
3. Functional focus (this chunk's traps): the ONE-line query edit is
   exactly one line (driver.rs:537) — nothing else in the fn moved;
   dedupe_instances stays on all three query fns; find_all_by_id_on is
   UNTOUCHED (D2); the new pin's marker matches the fn's exact signature
   and its span-scan is brace-balanced; the census instrument left ZERO
   residue in the landed diff; under branch (a) the corpus diff is
   additions-only + capture bumps with zero PNG bytes and zero deleted
   committed rows, and the re-baseline rides the SAME commit as the edit;
   under branch (b) goldens are byte-untouched and no pin landed.
4. Code-quality mandate: naming and comment discipline (comments state
   constraints, not narration); no dead code or speculative generality;
   test quality per AGENTS §5 (no text assertions, no sleeps, no pins of
   today's behaviour); SRP per AGENTS §2 (all files are test-support);
   single level of abstraction per function body.
5. Re-run the gates: the fast gate per the discipline + the full suite
   (argument form); any failure is a finding, fixed on the branch
   (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh (body: the plan's
   §10 commit story, the Q1 ruling reference, evidence, Closes #2139
   under branch (a); under branch (b) "Refs #2139" — the issue stays
   open). Post a follow-up comment on #2139 with the PR permalink for
   the plan file. Then STOP — report the PR URL.
7. Teardown is the DISPATCHER's (worktree removal, checks watch,
   at-merge closures) — do not remove the worktree.

REPORT: verdict, findings (functional + mandate), what you fixed, PR URL,
green-checks confirmation at open, worktree-left-in-place confirmation.
```

## 13. Operator questions

**Q1 (§4)** — whether the geometry-sidecar corpus may be extended
(row additions + capture bumps, zero PNG bytes) as the accepted outcome of
the edit (recommended), or the corpus stays frozen and only the prose
corrections land. Written as a numbered ruling question; not decided by
this plan. No other operator question arose.

## 14. Deviations from the dispatch brief, with reasons

1. **"Reuse the #1838 raw-census instrument" — impossible as stated.**
   The instrument was a throwaway, never committed (PR #2148 body:
   "instrument never committed — verified zero residue"). The plan
   recreates its shape as a stage-2 throwaway step (§5a) with exact
   expected observations. Reason: measured fact, not judgement.
2. **"Output provably identical / no operator ruling expected" —
   refuted.** §3 proves the depth-1 delta; Q1 (§4) is now a numbered
   ruling question with a recommendation, and stage 2 is gated on it.
   Reason: the brief's own alternative ("if it does not [hold], that is a
   finding — plan the measurement … and name the STOP rule").
3. **The corpus guard's STOP rule is retained but re-scoped**: under
   branch (a) the delta is the accepted deliverable, so the STOP applies
   to *deletions/geometry changes of committed rows* (the shadow-flip and
   worse cases) and to any diff beyond sidecar files; under branch (b)
   the briefed rule holds verbatim (any sidecar diff = STOP). Reason:
   the issue's letter ("never a re-baseline") meets the finding; only the
   operator can accept an extension (Q1).
4. **`TASKBOARD_REGEN_GOLDENS=1` ban is conditional.** The brief banned it
   premised on "nothing is re-baselined". Under branch (a) the re-baseline
   IS the deliverable and the regen spelling is the corpus's own
   sanctioned protocol (atlas_suites.rs:6-9); under branch (b) the ban
   holds verbatim. Recorded here and in the stage-2 prompt.
5. The plan is PARTIALLY READY (gated) instead of READY. Reason: §3.
