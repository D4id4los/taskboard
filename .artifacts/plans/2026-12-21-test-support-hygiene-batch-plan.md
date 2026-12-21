# [Plan] The test-support hygiene batch — five chunks (#1873, #1874, #1838, #1920, #1989)

- **Date**: 2026-12-21
- **Kind**: per-issue implementation plan for the five-chunk test-support
  hygiene batch (`test/support-hygiene-batch-2026-12-21`): one branch,
  one PR, one standalone commit per issue, each closing its issue.
  Every chunk is test-support/test-prose only — zero production code
  changes. The planner ran NO cargo command (a read-only planning lane;
  another agent held the box's single heavy-command slot); every fact
  below is read from the tree at base `aee8b932f` (= `origin/main`'s
  tip, verified) or from the vendored pinned backend sources under
  `~/.cargo/registry/src/`, with `file:line` per claim. Steps that need
  a build are written as mandatory implementer steps with exact
  commands and expected outcomes.
- **Origin**: GitHub issues #1873, #1874, #1838, #1920, #1989 (the
  stage-1 low-tier testing queue), with the model artefacts each chunk
  cites: `.artifacts/plans/2026-12-13-atlas-primary-matrix-plan.md`
  (D-5's recorded duplication decision — #1873/#1874's origin),
  `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-plan.md`
  §2 (B4, the law docs — #1920's origin),
  `.artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md` §4
  (Decision 27 rows — #1989's origin), and
  `.artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md`
  (#1838's origin). Stencil: the just-landed
  `.artifacts/plans/2026-12-21-ui-dx-batch-plan.md` (same five-issue
  batch shape).
- **Status**: READY — every issue classified (§1), every design read on
  today's tree, every `file:line` anchor verified on this head. **No
  golden byte is expected to move** (§10): the batch changes only test
  support and test prose; each behaviour-carrying chunk's verification
  is the committed corpora re-running green plus the goldens tree
  staying empty. No operator ruling is owed (§16).

## 1. Classification (binding)

| Issue | Class | Reason |
|---|---|---|
| #1873 | **(A)** plan-able — the duplication is real and current | Two verbatim copies of the settle pair exist on this head: `today_clip_facts` at `tests/atlas/settle_hooks.rs:77-91` and `tests/journeys/golden_visuals.rs:144-158`; `settle_today_facts` at `settle_hooks.rs:98-118` and `golden_visuals.rs:165-185`. The bodies (including the doc comments) are byte-identical except visibility (`pub(super)` vs private) — compared side by side this session. The `#[path = "support/mod.rs"]` sharing pattern (`journey_suites.rs:17-19`, `atlas_suites.rs:23-25`) makes the consolidation safe, and the atlas trigger condition ("when the atlas chunk set lands") is met: all atlas chunks shipped (the settle table carries chunk-11's wave-1 rows, `settle_hooks.rs:48-57`). |
| #1874 | **(A)** plan-able — the reservation is stated in exactly ONE place, and not where a reader trips | The law survives only at the renamed helper's own doc (`tests/atlas/common.rs:285-288`, "Deliberately NOT named `capture_*`: the settle guard reserves that prefix…") — the place you find AFTER failing the guard. The guard's own doc (`tests/atlas/harness_selftest.rs:443-445`) and the settle-hooks module doc (`settle_hooks.rs:3-12`) state the bijection but never the prefix reservation, and the synthetic pin (`harness_selftest.rs:565-636`) does not pin the substring-helper exemption. The issue's proposed `minted_capture_date` helper lives at `common.rs:289` (the D-2 extraction moved it from primary.rs), named by runtime string in no scan-visible position. |
| #1838 | **(A)** plan-able — the hazard is verified against the pinned backend source | `SlintDriver::find_all_by_id` is now at `tests/support/driver.rs:422-437` (the issue's `:361-363` predates two landed refactors; noted in a comment on the issue). The premise is confirmed in `i-slint-backend-testing` 1.18.1 (the exact-pinned testing backend, `docs/testing_strategy.org` §7 pin discipline): `ElementQuery::from_root` = `component.root_element().query_descendants()` (`search_api.rs:235-237`), and `query_descendants` seeds `query_stack: vec![MatchDescendants]` (`:416-421`) — the chained `.match_descendants()` (`driver.rs:426`) pushes a second instruction (`:240-242`). In the evaluator (`search_api.rs:164-204`) each `MatchDescendants` re-enumerates descendants, so a node at depth d is matched once per strict ancestor — exactly the ancestor-depth duplication. The in-repo proof the single-instruction shape works: the twin `find_all_by_id_on` (`driver.rs:498-508`) omits the extra call and has run in the virtualisation probes since #373. The same stacked shape exists in `all_elements_on` (`driver.rs:515-524`) — deliberately NOT this chunk (its consumer is the committed geometry-sidecar corpus; filed as **#2139**). |
| #1920 | **(A)** plan-able — all three spots verified stale post-B4 | (1) The inventory module doc (`tests/inventory/overlay_host_stacking_inventory.rs:18-21`) cites the annex as `"Stacked window-level overlay hosts", the stage-A record — the law text lands in chunk B4`; the landed section is titled `The overlay stacking law (#1254 — the ruled contract, M3b stage B landed)` (`docs/widget_interactions.org:467`). The same paragraph's :12-17 parenthetical ("stage B's chunks re-write the rows … until each flip lands") describes the mid-stage-B state; every flip has landed. (2) The `AnchoredInsideOlder` vocabulary bullet (:291-295) ends "the vocabulary entry stands until chunk B4's law text retires it" — the annex retired it (`widget_interactions.org:761-764`: `ReAnchored` and `AnchoredInsideOlder` RETIRE; `ExclusiveByPointerGrammar` has no live rows). (3) The journeys module doc (`tests/journeys/m3b_overlay_stacking_journeys.rs:19-21`) carries the same stale annex citation. The four retired names appear in `RELATION_VOCABULARY` (:780, :781, :788, :789) and nowhere as a `PAIR_TABLE` row relation — grep-verified; only `:808` reads the array. Dropping them passes the bijection test as-is. |
| #1989 | **(A)** plan-able — the overstatement is real; the conclusion survives | The two rows are `overlay_host_stacking_inventory.rs:506-512` (`habits-quota`/`undo-picker`) and `:527-533` (`cascade-confirm`/`undo-picker`), both `ExclusiveByMask`, both basing the verdict on "the picker's only opener is the chord". The picker's second opener is verified live: the registry entry `ActionId::AppUndoBranches` carries `contexts: GLOBAL` + `menu_rank: 50` + `menu_group: None` (`src/actions.rs:1213-1225`), the root-page row builders render registry rows in `menu_rank` order (`src/menu.rs:227-242`, `:272-288`), and the router maps the action to `UiEffect::UndoBranchesOpen` (`src/router.rs:1709`) — the menu's "Undo branches…" row is a real route. The Decision 27 rows word the same shape correctly (`:551-558`, `:569-576`: "…blocks AppUndoBranches (and AppMenu, so the menu row that lists the picker never arms over the dialog); no route exists"). The conclusion holds for quota/cascade: the total mask truncates AppMenu too (the menu can never arm over the armed overlay, so its row is unreachable) and the pointer route is eaten by the quota's underlay / cascade's scrim. |

No class-(B) (already resolved on main) and no class-(D) (duplicate)
verdicts. #1873's and #1874's trigger conditions ("when the atlas chunk
set lands") are met — all atlas chunks are landed on `main` (the
settle table carries the chunk-11 wave, `settle_hooks.rs:48-57`).
**No operator ruling is owed**: every chunk is a mechanical,
evidence-forced change to test code; nothing user-visible is decided
(§16).

## 2. Shared execution model (binding for stage 2 and stage 3)

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org` §2)*: a subagent is killed after
~600s without observable activity, so long silent commands kill
working agents.

1. *The coverage trio never runs inside a subagent*: the stage-2/stage-3
   gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min warm). The dispatcher runs the full AGENTS §10
   suite between stage 2's landing and stage 3's ship; CI's Code
   Coverage check is the authoritative coverage oracle.
2. *Stage 3's scope ends at PR-open*: rebase, review, fix, push, open
   the PR, report — no CI watch. The dispatcher owns
   `gh pr checks --watch`, the `mergeStateStatus CLEAN` verification,
   teardown, and at-merge issue closures.
3. *Any command expected over ~5 minutes runs backgrounded* with short
   interleaved polls and useful work between polls — and all landed
   work commits BEFORE any wait. *Flock deferral (#879)*: when the gate
   lock is contended and no other useful work remains, never block —
   commit all landed work, report "gate deferred: lock held by
   <holder>", and end the stage.
4. *Every cargo invocation routes through the memory gate*: never a
   bare `cargo`; in this worktree every command starts
   `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 && …`
   — the shell's cwd RESETS between commands, and the gate derives the
   per-branch build dir from the CURRENT directory (run from the main
   checkout it silently builds the wrong tree into `./target`; the
   #2084 planning stage paid 6.5 minutes for exactly this). The branch
   target dir is
   `/var/tmp/taskboard-target/test-support-hygiene-batch-2026-12-21`
   (warm state unknown — check with a first incremental build; a cold
   compile costs 7.5–8.5 min inside the gate). Never set
   `CARGO_TARGET_DIR`, never `cargo clean`, never touch another
   branch's build dir.
5. *Mutations only in dedicated mutation work* (operator ruling
   2026-12-16): stage-2 and stage-3 agents never run `cargo mutants`.
   No golden regen (`TASKBOARD_REGEN_GOLDENS=1` writes files); a golden
   diff is a STOP (§10). Never `--no-verify`; never push in stage 2;
   never touch `main`; no actions on any repository other than
   `D4id4los/taskboard`.
6. *Disk guard*: check `df -h / | tail -1` before the first cargo
   command (≥130G required at start) and after each build step (<100G:
   STOP and report the number).
7. *Dispatcher stage-exit verification*: before stage 3, the dispatcher
   verifies stage 2's landed state in the worktree (commits present,
   tree clean, gate evidence re-runnable).
8. *Every stage, every agent*: out-of-scope findings become `backlog:`
   GitHub issues (or comments on existing ones) the moment they are
   discovered, without asking (AGENTS §7 standing authorization) —
   search first, full label set at filing, never create a label.

**Merge class**: merge-on-green (no operator design gate; the batch
touches no production code and no golden corpus — a golden diff at
stage 2/3 is a STOP that voids this class, §10).

**Binary map** (which test binary runs what — needed for every gate
command below): `tests/journeys/*.rs` incl. `golden_visuals.rs` are
MODULES of the `journey_suites` binary (`journey_suites.rs:64,98`);
`tests/atlas/*.rs` are modules of `atlas_suites`
(`atlas_suites.rs:31-45`); `tests/inventory/*.rs` incl.
`overlay_host_stacking_inventory.rs` are modules of the `structural`
binary (`structural.rs:17-33`); `tests/support/` compiles into FOUR
binaries via `#[path = "support/mod.rs"]` (`atlas_suites.rs:23`,
`journey_suites.rs:17`, `probe_pixel.rs`, `probe_composition.rs`) —
so a `#[cfg(test)]` test inside `tests/support/` runs once per
declaring binary (the existing driver selftests already do; a new one
multiplies by four, ~0.5 s each, accepted). Never spell
`--test golden_visuals` — that target does not exist.

## 3. Chunk 1 — #1873: the today settle loop consolidates into one shared support module (`refactor(ui)`)

### 3a. The duplication (read, this head)

Two verbatim copies of the settle pair, byte-identical bodies and doc
comments:

| Fn | Atlas copy | Journeys copy |
|---|---|---|
| `today_clip_facts(&UiHandle) -> [f32; 8]` | `tests/atlas/settle_hooks.rs:77-91` (`pub(super)`) | `tests/journeys/golden_visuals.rs:144-158` (private) |
| `settle_today_facts(&mut SlintDriver, &UiHandle)` | `settle_hooks.rs:98-118` (`pub(super)`) | `golden_visuals.rs:165-185` (private) |

Call sites: `golden_visuals.rs:223` (the golden capture's settle,
inside `capture_golden`), `:633-634` (the extent-law pin's settle +
tuple read); `settle_hooks.rs:70` (the `settle` dispatcher's
`TodayFacts` arm). The atlas dispatcher `settle` (`settle_hooks.rs:64-73`)
is called from `common.rs:147`, `legacy_remount.rs:285`,
`surfaces.rs:303` — those three call sites do NOT change (the
dispatcher keeps its name, signature, and home; only its arms'
bodies re-point).

### 3b. The change

**Hunk 1 — the shared home**: new file
`crates/taskboard-ui-slint/tests/support/settle.rs`
(SPDX header `// SPDX-License-Identifier: AGPL-3.0-only`; the support
module docs' per-binary pattern), plus `pub mod settle;` in
`tests/support/mod.rs` (alphabetical, after `pixel_probe`). Contents,
in order:

1. `pub fn today_clip_facts(handle: &taskboard_ui_slint::UiHandle) -> [f32; 8]`
   — body VERBATIM from `settle_hooks.rs:77-91` (the doc comment too).
2. `pub fn settle_today_facts(driver: &mut SlintDriver, handle: &taskboard_ui_slint::UiHandle)`
   — body VERBATIM from `settle_hooks.rs:98-118` (doc comment +
   the `#[allow(clippy::float_cmp)]` + the quiescence-contract comment:
   four unchanged passes, 32-pass deadline — the law in one place, the
   issue's byte-for-byte requirement).
3. `pub fn settle_trivial(driver: &mut SlintDriver)` — the trivial
   arm's semantics moved NEXT TO the loop (the issue author's comment
   on #1873 requires exactly this: "keep the dispatcher's trivial arm
   semantics next to the loop, not just the loop"):

```rust
/// The trivial settle: advance the mock clock once and pass — the
/// no-extent-report surfaces' settle (the `capture_golden`
/// trivial-settle argument: a surface without an extent-report
/// pipeline cannot observe the pass).
pub fn settle_trivial(driver: &mut SlintDriver) {
    driver.advance_time(0);
}
```

   Imports the module needs:
   `use crate::support::driver::{JourneyDriver as _, SlintDriver};`
   (`advance_time` is a `JourneyDriver` trait method — the same import
   spelling `settle_hooks.rs:14` uses).

**Hunk 2 — `tests/atlas/settle_hooks.rs`**: delete :75-118 (the two
copies). The `settle` dispatcher's arms become
`SettleHook::TodayFacts => crate::support::settle::settle_today_facts(driver, handle)`
and
`SettleHook::Trivial => crate::support::settle::settle_trivial(driver)`.
The `SettleHook::TodayFacts` doc (:23-28) drops the stale half
"implemented here as the shared atlas copy in chunk 2 (the
per-binary duplication is the `#[path]`-declared members' known cost,
recorded as the chunk plan D-5)" and cites the shared home instead
("the shared `support::settle` loop — chunk 2's D-5 duplication
decision, consolidated by #1873"). The file's `use` of
`JourneyDriver`/`SlintDriver` (:14) stays (the dispatcher's signature
still names `SlintDriver`; `JourneyDriver` may become unused by this
hunk — prune it if so, clippy `-D warnings` will say).

**Hunk 3 — `tests/journeys/golden_visuals.rs`**: delete :142-185 (the
two copies, with their doc comments). Repoint the three call sites:
`:223` → `support::settle::settle_today_facts(driver, &handle);`
`:633` → `support::settle::settle_today_facts(driver, &handle);`
`:634` → `let facts = support::settle::today_clip_facts(&handle);`
(the file's `use crate::support;` already exists — every other
support reference in the file spells `support::…`).

**What stays byte-identical in behaviour**: both moved bodies (the
loop constants 4/32, the exact float comparison, the tuple order
e0,h0..e3,h3), the dispatcher's name/signature/call sites, the
`SettleHook` enum, the `SETTLE_HOOKS` table, and the guard. This is a
pure move; no `.slint`, no `src/`, no capture-order change.

### 3c. The pin — a structural census, RED-first

**File**: `tests/atlas/harness_selftest.rs` (the atlas harness's
structural-law home; it already reads member sources via
`CARGO_MANIFEST_DIR` — `atlas_member_sources` :518-538 — and owns the
`defined_fn_names` extractor :486-500, which the census reuses
in-module; never copy the extractor).

**Name**: `the_today_settle_loop_has_one_home`.

**Body**: read
`{CARGO_MANIFEST_DIR}/tests/support/*.rs`,
`{CARGO_MANIFEST_DIR}/tests/journeys/golden_visuals.rs`, and
`{CARGO_MANIFEST_DIR}/tests/atlas/settle_hooks.rs`; run
`defined_fn_names` over each; assert that `settle_today_facts` and
`today_clip_facts` are each DEFINED exactly once across the scanned
set, and that the defining file is under `tests/support/`. Typed
failure naming the found homes (e.g. `the settle loop's single home is
tests/support/; found [settle_hooks.rs, golden_visuals.rs]`). The
extractor is mention-proof (only line-initial `fn ` definitions
extract; call sites and doc comments are invisible —
`harness_selftest.rs:479-485`'s law), so the census cannot false-fail
on prose mentions.

**RED, before the move** (expected — the planner could not run it;
the implementer records the verbatim output): the census fails listing
`settle_hooks.rs` and `golden_visuals.rs` as defining homes.
**GREEN, after**: one home under `tests/support/`.

### 3d. Risk and exposure — the golden-path account (mandatory verification)

The moved loop IS the settle step of both golden corpora: the atlas
today cells (`capture_today_cells`, `SettleHook::TodayFacts`) settle
through it on every atlas run, and the today goldens settle through the
journeys copy. The consolidation is behaviour-neutral only if the move
is byte-identical — the corpora prove it. **Mandatory before
committing**, from the worktree:

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(/golden_visuals/)'
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 && git status --short crates/taskboard-ui-slint/tests/goldens/
```

(Two commands, not one: a single `-E` filter applies to every named
target — combining them would filter the atlas binary down to zero
tests. The atlas run must be the FULL binary: the capture cells are
its compare path.)

Expected: every `capture_today_cells` cell and the `golden_visuals`
corpus test pass on the COMPARE path (regen off — `TASKBOARD_REGEN_GOLDENS`
must be unset), the atlas sidecar corpus assertions
(`every_atlas_*_cell_commits_a_reachable_sidecar_pair`) pass, the
census passes, and the goldens `git status` line prints NOTHING. Any
golden diff is a STOP (§10). Report the account (test counts + the
empty status) in the commit body.

### 3e. Accept-list line deltas

None: `scripts/mutation-accepted.txt` pins production files only
(77 entries in `src/presentation.rs`, the domain crates,
`src/view_state.rs`, storage — grep-verified; zero entries under
`tests/`). This batch touches test files exclusively, so the
dispatcher renumbers nothing.

### 3f. Commit shape

- Subject: `refactor(ui): the today settle loop consolidates into one shared support module (#1873)`
- Body: the two-copy table (§3a), the shared home + the trivial arm's
  move (the issue comment's requirement), the RED→GREEN census
  observation, the golden-path account (§3d), `Closes #1873`.

## 4. Chunk 2 — #1874: the atlas settle guard states the `capture_` prefix reservation and pins the exemption (`test(ui)`)

### 4a. Where the law lives today (read, this head)

The reservation is stated in exactly one place — the renamed helper's
own doc (`tests/atlas/common.rs:285-288`), i.e. where you land AFTER
the guard fails you. The guard's doc (`harness_selftest.rs:443-445`)
and the settle-hooks module doc (`settle_hooks.rs:3-12`) describe the
bijection ("every `fn capture_*` definition has an entry") but never
say that the `capture_` PREFIX is RESERVED. The synthetic pin
(`the_settle_guard_pins_the_synthetic_module`,
`harness_selftest.rs:565-636`) exercises the three typed violations
but not the substring-named-helper acceptance — the `starts_with`
vs `contains` distinction (:471) is unpinned law.

### 4b. The change

**Edit 1 — the guard's doc** (`harness_selftest.rs`, the
`settle_guard` doc comment :443-445): append the reservation sentence,
in the issue's own wording — "The `capture_` name prefix is RESERVED
for the settle-hook table's subjects: any other fn under `tests/atlas/`
must not start with it (the #1874 trap: `capture_date()` failed the
guard until renamed `minted_capture_date` — which is accepted precisely
because the law is `starts_with`, never `contains`)."

**Edit 2 — the settle-hooks module doc** (`settle_hooks.rs:3-12`): one
sentence at the end of the first paragraph — "Naming law: the
`capture_` prefix is reserved for the table's subjects (`settle_guard`'s
doc); helper fns under `tests/atlas/` must not start with it."

**Edit 3 — the exemption pin** (extend
`the_settle_guard_pins_the_synthetic_module`, :565-636): the synthetic
source's `format!` gains one literal line
`fn minted_capture_date() {{}}\n` (inside the string — the test file's
own text keeps it string-literal-wrapped, invisible to the live scan
per the extractor's string-literal law :479-485; and in the synthetic
source the name does not START with `capture_`, so the live bijection
test still passes). New assertions: (a) `defined_fn_names` extracts
`minted_capture_date`; (b) the bijective table (:626-631's shape,
naming only the `capture_*` fns) still returns `Ok` — the
substring-named helper needs NO entry, which IS the law. No new test
fn; the existing pin grows the case.

**Edit 4 — the helper's doc pointer** (`common.rs:287-288`): extend
the existing sentence with "…the capture-fn table's subjects (the
guard's doc states the law; `the_settle_guard_pins_the_synthetic_module`
pins the exemption)". Nothing else in the file changes.

### 4c. The pin (honest classification)

There is **no executable RED-first state**: the doc sentences are
prose, and the new pin assertion is green-by-construction (the guard
already accepts the substring name — that is the law being pinned).
The RED demonstration is the **bite** — a throwaway instrument, never
committed: change the guard's `name.starts_with("capture_")`
(`harness_selftest.rs:471`) to `contains`, run

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites the_settle_guard
```

expected: BOTH `the_settle_guard_pins_the_synthetic_module` (the new
assertion: the substring helper triggers `CaptureWithoutEntry { name:
"minted_capture_date" }`) AND the live
`the_settle_hook_table_bijects_with_the_atlas_captures` fail; restore
the byte-identical line, re-run the filter green, record both
observations in the commit body. **The review check** (in lieu of an
executable pin for the prose): the reservation sentence exists at both
doc homes, the synthetic pin's new assertions exist, and the bite
observations are in the commit body.

### 4d. Risk and exposure

None: prose + a pure-guard test. The atlas suite exercises the guard
on every run (`--test atlas_suites` runs the bijection + corpus
assertions, which read the committed sidecars — no capture reruns
needed for the guard). Targeted gate: the §4c filter (both guard
tests) plus `--test atlas_suites` once before committing. The journey
corpus is untouched by this diff. No golden exposure.

### 4e. Accept-list line deltas

None (§3e — test files only).

### 4f. Commit shape

- Subject: `test(ui): the atlas settle guard states the capture_ prefix reservation and pins the exemption (#1874)`
- Body: the one-place finding (§4a), the four edits, the bite
  observations (both failing tests + the restored green), `Closes #1874`.

## 5. Chunk 3 — #1838: the driver's id query drops its redundant descendants match (`refactor(ui)`)

### 5a. The hazard (verified against the pinned backend source, this session)

`SlintDriver::find_all_by_id` (`tests/support/driver.rs:422-437`)
chains `ElementQuery::from_root(&window).match_descendants().match_id(id)`.
In the exact-pinned backend (1.18.1, `~/.cargo/registry/src/*/i-slint-backend-testing-1.18.1/search_api.rs`):

- `from_root` = `component.root_element().query_descendants()`
  (`search_api.rs:235-237`); `query_descendants` seeds
  `query_stack: vec![ElementQueryInstruction::MatchDescendants]`
  (`:416-421`) — ONE descendants instruction already.
- The chained `.match_descendants()` (`driver.rs:426`) pushes a second
  (`search_api.rs:240-242`).
- The evaluator (`search_api.rs:164-204`) recurses: each
  `MatchDescendants` walks descendants applying the stack tail, so
  with `[MD, MD, MatchId]` a node at depth d is tested once per strict
  ancestor — the ancestor-depth duplication; the `dedupe_instances`
  collapse by `(x, y, w, h)` bits (`driver.rs:542-558`) is what masks
  it today.
- The in-repo proof the single-instruction shape is correct: the twin
  `find_all_by_id_on` (`driver.rs:498-508`) omits the extra call and
  has driven the virtualisation probes since #373.

The behaviour is observably IDENTICAL before and after (dedupe masks
the multiplicity; first-occurrence order is pre-order in both
spellings) — this chunk is a traversal-efficiency fix plus the law
made explicit, and the plan says so honestly rather than inventing a
user-visible defect.

### 5b. The change

**Hunk 1 — the query** (`driver.rs:422-437`): the chain becomes
`ElementQuery::from_root(&window).match_id(id).find_all()`; the
exact-id filter (:430-433) and everything else stay. Update the fn's
inline comment: the chain's law is now stated — "`from_root` already
matches all descendants (one `MatchDescendants` instruction,
backend `search_api.rs`); the stacked second call this fn carried
until #1838 visited every node once per ancestor (the #373 11x
lesson's true mechanism)."

**Hunk 2 — the dedupe doc** (`driver.rs:526-541`): correct the
mechanism attribution per the instrument's observation (§5c): the 11x
multiplicity the comment blames on "`visit_descendants` yields the
same node once per multi-element ancestor" is the query's own stacked
instruction (the backend's per-position walk —
`i-slint-core-1.18.1/item_tree.rs:980-1007` visits each item once per
unique tree position — yields each element once). `dedupe_instances`
STAYS on both id queries (uniformity with the twin; the
geometry-identity belt should a backend change ever reintroduce
multiplicity, and the #1023 stale-read note keeps its home). If the
instrument's post-fix observation contradicts this (raw > deduped
after the fix), the doc keeps the backend-multiplicity claim and the
implementer records the measured numbers instead — evidence decides,
never the plan's prior.

**Hunk 3 — the census pin** (RED-first, in driver.rs's
`#[cfg(test)] mod tests`, :692): new test
`the_slintdriver_id_query_is_single_descendants` — reads
`{CARGO_MANIFEST_DIR}/tests/support/driver.rs`, extracts the
`fn find_all_by_id(&self, id: &str) -> Vec<Element> {` body span
(marker with the trailing ` {` so the trait declaration at :127 —
which ends in `;` — never matches; brace-balanced body scan, the
inventory's `block_after` shape), asserts the span contains no
`.match_descendants()` token. Self-scan of the file's own test mod is
the harness_selftest precedent (its live scan reads its own file).
No platform init, runs in all four declaring binaries at file-read
cost.

**Hunk 4 — the behavioural pin** (the issue's proposed unit test):
`find_all_by_id_reports_one_entry_per_instance` — mounts the
`support::fixture::golden_state()` state through a test-mod-local
mount helper (the driver selftest mount idiom :704-766; the helper
exists so the ~30-line mount block is not pasted a third time — the
SonarCloud new-lines law; leave the two existing selftests as they
are), then stages EXACTLY the board_basics walk
(`board_basics_and_geometry_journeys.rs:388-393`):
`set_window_size(1000, 900)`, `NavFocusDown`, `TaskEdit`,
`advance_time(0)`, asserting the typed view precondition
(`get_current_view() == View::TaskDetail`, the :391 spelling), then:

```rust
let spots: Vec<(f32, f32)> = driver.find_all_by_id("LabeledValueRow::cell-touch")
    .iter().map(|el| { let p = el.absolute_position(); (p.x, p.y) })
    .collect();
assert_eq!(spots.len(), 4, "the id query reports one entry per instance");
```

plus pairwise-distinct positions. The count 4 is the task-detail cell
grammar's pinned fact (`board_basics_and_geometry_journeys.rs:403`
asserts the same 4 through position-deduped spots) — borrowed here as
the fixture's known truth, with a comment saying so; the test's
SUBJECT is the driver (a grammar change to 5 cells fails this test
loudly and is re-derived then). The per-instance contract is what the
journeys actually consume (`board_basics:379-395` builds on
`find_all_by_id` directly), and it is the Slint-upgrade guard the pin
discipline (`docs/testing_strategy.org` §7) wants at the driver:
the census pins the spelling; this pins the output. GREEN by
construction both before and after the fix (dedupe masks) — say so in
the test's doc comment; it is a characterization guard, the census is
the RED-first leg.

### 5c. The instrument (mandatory implementer step, throwaway — never committed)

Before the fix, in the behavioural test only, add a temporary raw
census (driver.rs is the sanctioned file for the backend API — its
header law):

```rust
let raw = ElementQuery::from_root(&driver_window)
    .match_descendants().match_id("LabeledValueRow::cell-touch")
    .find_all().into_iter()
    .filter(|h| h.id().as_deref() == Some("LabeledValueRow::cell-touch"))
    .count();
dbg!(raw, spots.len());
```

run the behavioural filter, record the numbers, remove the instrument,
restore the file byte-identically (`git diff` empty before staging).
Expected: **pre-fix raw > 4** (the depth-multiplicity, live on this
tree); after landing Hunks 1–2, re-run with the instrument once more —
expected **raw == 4 == deduped**, which attributes the multiplicity to
the stacked instruction and settles Hunk 2's doc wording. Record both
observations in the commit body.

### 5d. Risk and exposure

The method's consumers are journeys and probes, NOT the golden capture
path — grep-verified: neither `golden_visuals.rs` nor the atlas
capture path (`common.rs`'s job) calls `find_all_by_id` (the atlas
dump walks `all_elements_on`, untouched — #2139 owns its stacked call).
The behaviour is identical (dedupe), so the exposure is compile-level
plus the consumer families' assertions. Targeted gates:

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(/board_basics|files_roster|action_roundup|m3b_overlay/)'
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites
```

(the atlas run is the cheap belt: the dump path shares
`dedupe_instances`, whose doc this chunk rewrites). No golden
exposure; goldens tree must stay empty.

### 5e. Accept-list line deltas

None (§3e — `tests/support/driver.rs` is not pinned).

### 5f. Commit shape

- Subject: `refactor(ui): the driver's id query drops its redundant descendants match (#1838)`
- Body: the backend-source verification (§5a), the raw-census
  instrument's pre/post numbers, the two pins, the dedupe-doc
  attribution decision, `Closes #1838` — plus a line noting #2139
  (the `all_elements_on` sibling) is filed separately.

## 6. Chunk 4 — #1920: the overlay inventory retires the stage-A relation vocabulary (`test(ui)`)

### 6a. The staleness (read, this head)

The M3b B4 law text is landed (`docs/widget_interactions.org:467`,
section title `The overlay stacking law (#1254 — the ruled contract,
M3b stage B landed)`), and the annex retires the vocabulary
(`:761-764`: `ReAnchored`/`AnchoredInsideOlder` RETIRE — no live rows;
`StackedAccepted` chord rows became `ExclusiveByAdapter`;
`ExclusiveByPointerGrammar` has no live rows). Three test-tree spots
still describe the pre-B4 state (all verified this session):

1. `tests/inventory/overlay_host_stacking_inventory.rs:12-21` — the
   module doc's paragraph: :14-17's parenthetical ("the operator has
   since ruled R-1 … stage B's chunks re-write the rows … until each
   flip lands, this table stays the record of what actually runs")
   describes the mid-stage-B state (every flip has landed), and
   :18-21 cites the annex by its superseded title + "the law text
   lands in chunk B4".
2. Same file, the `PAIR_TABLE` doc's vocabulary bullets: `ReAnchored`
   :285-290, `AnchoredInsideOlder` :291-295 (ending "the vocabulary
   entry stands until chunk B4's law text retires it" — expired),
   `ExclusiveByPointerGrammar` :310-319, `StackedAccepted` :327-335.
3. `tests/journeys/m3b_overlay_stacking_journeys.rs:19-21` — "doc
   annex: `docs/widget_interactions.org` (\"Stacked window-level
   overlay hosts\", the stage-A record — the law text lands in B4)."

The four retired names sit in `RELATION_VOCABULARY` (:780, :781,
:788, :789) and in NO `PAIR_TABLE` row (grep-verified: the array is
read only at :808; every live row's relation is among the remaining
seven).

### 6b. The change

**Edit 1** — the inventory module doc (:12-21): drop the superseded
parenthetical and re-point the annex — "The operator ruled R-1
(2026-12-04, the hybrid) and stage B has landed: the table's rows name
the ruled relations. The law text lives in
`docs/widget_interactions.org` (\"The overlay stacking law\" — the
ruled contract; the stage-A record it supersedes is that section's
provenance)." Keep the "Structural scanning only" paragraph (:23-25)
untouched.

**Edit 2** — the `PAIR_TABLE` doc: delete the four retired vocabulary
bullets (:285-290, :291-295, :310-319, :327-335). The seven surviving
bullets keep their text verbatim.

**Edit 3** — `RELATION_VOCABULARY` (:778-790): `[&str; 11]` →
`[&str; 7]`, dropping `"ReAnchored"`, `"AnchoredInsideOlder"`,
`"ExclusiveByPointerGrammar"`, `"StackedAccepted"`. The bijection test
`the_stacked_pair_truth_table_carries_the_swept_relations` (:792-812)
is the executable guard: it fails if any live row still used a dropped
name — grep says none does, so it stays green, which IS the
retirement's verification.

**Edit 4** — the journeys module doc (:19-21): "doc annex:
`docs/widget_interactions.org` (\"The overlay stacking law\" — the
ruled contract, M3b stage B landed)." The paragraph above (:3-17) is
accurate history in the past tense — untouched.

**Reviewed-and-kept** (stale-LOOKING but accurate as history; do not
touch): :490 ("the original sweep's StackedAccepted claim — the
journey oracle refuted it"), :704-707 (the Decision 28 flip
narrative), :1871 ("This is the flipped stage-A absence scan"), and
the :2072 sentence (B3's settle "converts the setter rows" — describes
the landed derivation). If stage 2 finds another spot, it is a
separate judgement: refresh only sentences that state a PENDING
condition, never history.

### 6c. The pin

Pure prose + a test-constant edit: **no executable RED exists**
(dropping provably-unused vocabulary names cannot fail anything, and
no assertion reads the doc text — the issue verified this by grep and
this planning re-verified it). The executable guard that validates the
retirement is the existing bijection test staying green with the
7-entry array. **The review check**: (a) the four names appear nowhere
in the file except nowhere (grep `"ReAnchored\|AnchoredInsideOlder\|
ExclusiveByPointerGrammar\|StackedAccepted"` over the inventory file
returns only history comments' mentions at :490/:707 — zero array
members, zero doc bullets); (b) the three doc spots cite the landed
annex title; (c) `--test structural` green.

### 6d. Risk and exposure

The `structural` binary is pure source scanning (no platform init, no
goldens). The journeys edit (:19-21) is comment-only in
`m3b_overlay_stacking_journeys.rs` — compile-checked by the workspace
gate; no journey run needed. Targeted gate:

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test structural
```

No golden exposure.

### 6e. Accept-list line deltas

None (§3e).

### 6f. Commit shape

- Subject: `test(ui): the overlay inventory retires the stage-A relation vocabulary (#1920)`
- Body: the three spots + the vocabulary drop (11 → 7, the bijection
  guard as the verification), the reviewed-and-kept list, `Closes #1920`.

## 7. Chunk 5 — #1989: the quota/cascade undo-picker rows state the menu-route truncation (`docs(ui)`)

### 7a. The overstatement (verified live, this head)

The picker has TWO opener routes, and the two older rows claim one:

- The chord: `presets.rs:557` binds `AppUndoBranches` Global (Ctrl+Shift+e).
- The menu row: the registry entry (`src/actions.rs:1213-1225`,
  `menu_rank: 50`, `menu_group: None`, `contexts: GLOBAL`) renders on
  the root menu page via the rank-ordered row builders
  (`src/menu.rs:227-242`, `:272-288`), and dispatching it opens the
  picker (`src/router.rs:1709` → `UiEffect::UndoBranchesOpen`).

The rows' bases (`overlay_host_stacking_inventory.rs:510-511` and
`:531-532`) say "the picker's only opener is the chord, so no route
exists" — imprecise exactly as the issue states. The CONCLUSION
(`ExclusiveByMask`, no co-open route) survives: over an armed quota or
cascade overlay the total mask truncates AppMenu too, so the menu can
never arm and the row that lists the picker is unreachable; the
pointer route is consumed by the quota's underlay / the cascade's
scrim. The Decision 27 rows word this correctly (`:551-558`, `:569-576`).

### 7b. The change

Reword the two basis strings to the Decision 27 precision (the array
is `&[(&str, &str, &str, &str)]` — only the fourth field changes):

- `habits-quota`/`undo-picker` (:506-512): `"the same total-mask
  truncation blocks AppUndoBranches (and AppMenu, so the menu row that
  lists the picker never arms over the armed quota); no route exists"`
- `cascade-confirm`/`undo-picker` (:527-533): `"the same total-mask
  truncation blocks AppUndoBranches (and AppMenu, so the menu row that
  lists the picker never arms over the cascade overlay); no route
  exists"`

("over the armed quota" / "over the cascade overlay" are the surfaces
parallel to Decision 27's "over the dialog".) Nothing else in the
table changes — the export/habit-history rows already carry the
correct wording.

### 7c. The pin

Comment/data prose only: **no executable pin** — the bijection test
asserts a basis is non-empty and its relation is in the vocabulary
(:804-810); it never reads basis content. **The review check**: grep
`only opener is the chord` over the test tree returns nothing; the two
bases match the Decision 27 model's shape; `--test structural` green.

### 7d. Risk and exposure

None: string data in a source-scan inventory; the structural binary
never boots the platform. Targeted gate: the §6d `--test structural`
command (shared with chunk 4 — run once after chunk 5 lands; running
it per chunk is fine and cheap).

### 7e. Accept-list line deltas

None (§3e).

### 7f. Commit shape

- Subject: `docs(ui): the quota and cascade undo-picker rows state the menu-route truncation (#1989)`
- Body: the second opener's evidence (`actions.rs:1213-1225`,
  `menu.rs:227-242`, `router.rs:1709`), why the conclusion survives,
  the Decision 27 model, `Closes #1989`.

## 8. Commit shape (the batch)

Six commits on `test/support-hygiene-batch-2026-12-21`, in this order,
each standalone (rebase-merge hygiene: builds and passes hooks alone):

1. `docs(plan): the test-support hygiene batch (#1873, #1874, #1838, #1920, #1989)` — this plan (the branch's FIRST commit; the planner leaves it uncommitted in the tree).
2. `refactor(ui): the today settle loop consolidates into one shared support module (#1873)` — chunk 1.
3. `test(ui): the atlas settle guard states the capture_ prefix reservation and pins the exemption (#1874)` — chunk 2.
4. `refactor(ui): the driver's id query drops its redundant descendants match (#1838)` — chunk 3.
5. `test(ui): the overlay inventory retires the stage-A relation vocabulary (#1920)` — chunk 4.
6. `docs(ui): the quota and cascade undo-picker rows state the menu-route truncation (#1989)` — chunk 5.

Files touched: `tests/support/settle.rs` (new) + `tests/support/mod.rs`
+ `tests/atlas/settle_hooks.rs` + `tests/journeys/golden_visuals.rs` +
`tests/atlas/harness_selftest.rs` + `tests/atlas/common.rs` (chunk 1–2),
`tests/support/driver.rs` (chunk 3),
`tests/inventory/overlay_host_stacking_inventory.rs` +
`tests/journeys/m3b_overlay_stacking_journeys.rs` (chunks 4–5). The
end-of-batch workspace gate runs AFTER commit 6.

## 9. Gates that apply (and those that do not)

Apply:
- Pre-commit hooks on every commit: `cargo fmt --check`, clippy
  `-D warnings` (through the memory gate), slint lint.
- Stage 2's targeted checks per chunk: chunk 1 — the BOTH-corpora
  commands of §3d (full `--test atlas_suites`, then the golden_visuals
  journey filter) plus the census filter (`--test atlas_suites
  the_today_settle_loop`); chunk 2 — `--test atlas_suites
  the_settle_guard` (the bite) then `--test atlas_suites`; chunk 3 —
  the §5d pair plus the new driver tests' package-wide sweep
  (`cargo nextest run -p taskboard-ui-slint -E 'test(/the_slintdriver_id_query|find_all_by_id_reports/)'`
  — no `--test` restriction: the two tests live in `tests/support/`,
  which compiles into four binaries (atlas_suites, journey_suites,
  probe_pixel, probe_composition), and the sweep must see all four
  copies); chunks 4–5 — `--test structural`.
- The end-of-batch lane gate, ONCE, after the last commit:
  `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM
  THE WORKTREE, then the rest of AGENTS §10 through the same wrappers:
  `scripts/run-quality-gates.sh cargo fmt --all -- --check`,
  `scripts/run-quality-gates.sh cargo clippy --workspace --all-targets -- -D warnings`,
  `scripts/run-quality-gates.sh cargo test --doc --workspace`,
  `scripts/run-quality-gates.sh cargo deny check`.
- Stage 3 re-runs the lane gate itself.

Do NOT apply:
- The coverage trio — CI's Code Coverage job is the oracle (operator
  ruling 2026-12-04); nobody runs it locally.
- `cargo mutants` — banned in stage 2/3 (operator ruling 2026-12-16).
- `scripts/ux-coverage.sh` — no chunk adds a user-visible verb, badge,
  view or setting (test-support consolidation, guard prose, a query
  fix inside the test driver, inventory prose); no UX journey plan
  exists or is required (AGENTS §7; the `#2023`/`#2084` precedents).
- Golden regen — zero golden bytes expected (§10).

## 10. Pixel account

**Zero golden bytes expected for every chunk** (this is a read-based
verdict, not a measured one — the planner ran no build; the implementer
MEASURES it per §3d and reports the account):

- Chunk 1 moves two function bodies byte-identically between test
  binaries; the executed settle semantics are unchanged, so every
  committed PNG and sidecar re-captures identically on the compare
  path. The account is PROVEN by the §3d run (both corpora green +
  `git status --short crates/taskboard-ui-slint/tests/goldens/`
  empty).
- Chunk 2 is prose + a pure-guard test — no capture-path execution
  change.
- Chunk 3 does not touch the golden capture path (grep-verified:
  `golden_visuals.rs` and the atlas capture job call no id query).
- Chunks 4–5 are prose and string constants in source-scan binaries
  that never render.

No golden, sidecar, `manifest.toml`, or atlas frame changes. A golden
diff in any commit is a STOP (report it; never re-baseline; never run
`TASKBOARD_REGEN_GOLDENS=1`). `git status --short
crates/taskboard-ui-slint/tests/goldens/` must be empty at PR-open.

## 11. Non-goals, exclusions, and the deliberately-not-dispatched

- **`all_elements_on`'s stacked `.match_descendants()`**
  (`driver.rs:515-524`) — the same defect class discovered during this
  planning, deliberately NOT chunk 3: its consumer is the committed
  geometry-sidecar corpus (the atlas dump walk), which deserves its own
  measured chunk. **Filed as #2139** during planning; the #1838
  cross-link comment is posted. Stage 2 must not widen chunk 3 to it.
- **The driver's mount-preamble dedup across the two EXISTING
  selftests** (`driver_boots_mounts_and_addresses_the_board`,
  `driver_reads_element_geometry_and_queries_all_instances`) — chunk 3
  adds a test-mod-local mount helper for the NEW test only; rewriting
  the existing two is out of scope (bigger diff, no pin value).
- **The `dedupe_instances` removal** from either id query — kept on
  both (§5b Hunk 2); removing it is #2139-adjacent work only if a
  future measured round wants it.
- **#1838's behavioural test on other multi-instance fixtures**
  (DatePicker day cells, alarm grips) — one fixture pins the contract;
  more copies are duplication, not coverage.
- No `src/` change of any kind, no `.slint` change, no keymap, no
  adapter, no journey semantics, no settings surface, no driver API
  growth (chunk 3's census + behavioural test use the existing seams).

## 12. Sibling lanes (verified 2026-12-21, read-only, against `origin/main` diffs)

| Branch | Overlapping files | This batch's chunks | Hunk overlap |
|---|---|---|---|
| `test/ui-golden-coverage-batch` | `settle_hooks.rs` (+2 SETTLE_HOOKS rows), `harness_selftest.rs` (+2 pair-table entries at :242-250), `golden_visuals.rs` (+64 lines at :1562+, −21 at :2882+) | chunks 1–2 | Disjoint hunks (their table/pair inserts vs my doc + :75-118 deletion + :142-185 deletion); the golden_visuals regions are >1300 lines apart |
| `test/ui-track-entries-goldens` | `common.rs` (+60 at :195+), `settle_hooks.rs` (+3 rows), `harness_selftest.rs` (+3 entries), `golden_visuals.rs` (:1562+), `legacy_remount.rs`, `surfaces.rs` | chunks 1–2 | Disjoint; chunk 2's `common.rs:285-288` doc edit is ~90 lines below their :195+ hunk |
| `fix/dev-tooling-batch-2026-12-21` | `driver.rs` (+11 doc lines at the :137 trait fn), `golden_visuals.rs` (:2393+), `scripts/mutation-accepted.txt` (1 line), `docs/agent_dispatch.org` | chunks 1, 3 | Disjoint (doc-only at :137; my driver edits at :422+/:526+/:692+); NOTE it touches the accept list — irrelevant to this batch (zero pinned files) |
| `fix/rust-small-batch-2026-12-21` | `driver.rs` (module doc :3-9 rewrite) | chunk 3 | Disjoint (module doc vs fn bodies/test mod) |
| `docs/dev-docs-scripts-batch-2026-12-21`, `docs/ux-plan-census-drift-batch-2026-12-21` | none of this batch's files | — | zero |
| `fix/ui-habit-quota-popover-walk` (PR #2117, open) | none of this batch's files | — | zero |

**Rebase expectation** (stated for stage 3): if any sibling lands
first, rebase onto the fetched `origin/main` per AGENTS §8 (the rebase
dance; `--force-with-lease` only). No hunk is expected to conflict —
every overlap is disjoint-by-region — but the SETTLE_HOOKS table and
the pair-table entries are adjacent-context edits: if git conflicts
there, resolve by keeping BOTH sides' inserted rows (the table is
append-ordered). The only ordering hazard is gate-lock contention on
the box (the flock serializes; never bypass it).

## 13. Risks (what could silently break)

- **Chunk 1's "byte-identical" claim is the load-bearing assumption**:
  if the move accidentally reorders the tuple or drifts a constant
  (4 stable passes / 32 deadline), the corpora still pass (both spellings
  settle to the same quiescence) and nothing would catch a WEAKER loop
  — the census pins the home, not the constants. Guard: the move is
  mechanical (cut/paste), the §3d account proves behaviour, and the
  commit body carries the verbatim before/after diff of the moved
  bodies. A reviewer diffs the moved bodies against this plan's §3a
  table.
- **Chunk 1's census reads three fixed paths** — if a sibling lane
  renames `golden_visuals.rs` or moves the atlas members, the census
  fails loudly (file read `.expect()`s). That is the desired
  canary behaviour; the fix is updating the census's path list, never
  weakening it.
- **Chunk 3's behavioural test borrows the task-detail grammar's
  count** (4 cells): a grammar change fails this test even though the
  driver is innocent — acceptable, commented in the test (§5b Hunk 4);
  the failure is loud and self-explanatory, not silent.
- **Chunk 3's instrument could show raw == deduped pre-fix** (i.e. the
  depth-multiplicity not reproducing on this fixture) — then the
  mechanism attribution is WRONG and Hunk 2's doc correction must NOT
  land as prescribed; the implementer records the measurement and keeps
  the existing dedupe doc text (the AGENTS §5 law: a failing assumption
  is investigated, not argued away). The stacked-instruction analysis
  (§5a) is source-read, not runtime-proven — the instrument exists
  precisely to decide this.
- **Chunk 3's tests run in four binaries** — any binary-specific
  assumption (window size, breakpoint) breaks the 4× copies. The
  behavioural test sets its own window size (the board_basics
  staging's `1000×900`) and asserts counts/positions, never
  breakpoint-dependent text.
- **Chunks 4–5 are prose** — the only executable risk is dropping a
  vocabulary name a live row still uses; the bijection test
  (:804-810) catches exactly that at `--test structural`.
- **The known-flake rule**: `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  (#1888) — if it fails in any run, comment on #1888 and re-run; never
  change the test.

## 14. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the test-support hygiene batch (branch test/support-hygiene-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21. Sibling agents work in OTHER worktrees — never touch their paths; never touch the main checkout (/home/viktoria/src/taskboard), never main, never push.

1. Read AGENTS.md, docs/testing_strategy.org (§7 tiers, §9 hard rules, §6.1–6.2 clock discipline), docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-test-support-hygiene-batch-plan.md in the worktree. The worktree already exists on the branch (base aee8b932f = origin/main); recreate it only if missing (git worktree add -b test/support-hygiene-batch-2026-12-21 <path> origin/main off the FETCHED origin/main; never `git worktree add <path> main`); run scripts/worktree-doctor.sh from the main checkout first — nonzero exit means a resource floor is breached: STOP and report.

2. FIRST COMMIT: `docs(plan): the test-support hygiene batch (#1873, #1874, #1838, #1920, #1989)` — commit the plan file (.artifacts/plans/2026-12-21-test-support-hygiene-batch-plan.md) as the branch's first commit, nothing else in it.

3. THE CWD LAW: the shell's cwd RESETS between commands. EVERY cargo (or tree-reading) command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 && …` — no exceptions. The gate derives the per-branch build dir from the CURRENT directory (run from the main checkout it silently builds the wrong tree). Confirm scripts/target-dir-for-branch.sh names /var/tmp/taskboard-target/test-support-hygiene-batch-2026-12-21 before your first gated run. Disk guard: `df -h / | tail -1` before the first cargo command (≥130G) and after each build step (<100G: STOP and report the number).

4. Implement exactly the FIVE chunks of the plan (§3–§7), in the stated commit order (#1873 → #1874 → #1838 → #1920 → #1989), ONE standalone commit per issue (rebase-merge hygiene; subjects and bodies exactly as §3f/§4f/§5f/§6f/§7f prescribe, each with its `Closes #N`). Do not re-derive the designs — the hunks are prescribed. Where the plan marks a step "expected" (the RED observations, the §5c instrument numbers), RUN it and record the verbatim output in the commit body; a deviation needs a recorded reason in the commit body. Chunk 1's TDD order: write the census test FIRST, watch it fail (RED, recording the output), then land the move and the repoints (GREEN), then commit. Chunk 3's order: the §5c throwaway instrument FIRST (record pre-fix numbers, restore byte-identically), then Hunks 1+3 (census RED) → Hunk 1's fix (GREEN) + Hunk 4, re-instrument once (record post-fix numbers), restore byte-identically, commit. Throwaway instruments NEVER land: `git status --short` must show nothing but your six commits' files at handoff.

5. Hard rules: no sleeps; no text assertions on error/log/UI strings (typed outcomes and structural facts only); one behaviour, one test, lowest layer; never weaken a test; a NEW test failing is a production bug candidate FIRST — evaluate both sides before changing anything (the census failures in chunks 1/3 are the designed RED, everything else failing is a STOP-and-diagnose). The SonarCloud duplication gate counts NEW Rust lines: never paste a helper, a mount preamble, or a test leg to make a pin pass — share it (chunk 3's mount helper is prescribed for exactly this).

6. Targeted checks per chunk (§9): every cargo invocation through `scripts/memory-gate.sh <command…>`, foreground, ten-minute timeout, repeat if it times out; never the whole workspace suite per chunk. After the LAST commit run the full lane gate ONCE FROM THE WORKTREE: `scripts/run-quality-gates.sh cargo nextest run --workspace`, then `scripts/run-quality-gates.sh cargo fmt --all -- --check`, `scripts/run-quality-gates.sh cargo clippy --workspace --all-targets -- -D warnings`, `scripts/run-quality-gates.sh cargo test --doc --workspace`, `scripts/run-quality-gates.sh cargo deny check` (background if contended; flock deferral per §2.3 of the plan: when the lock is held and no useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", end the stage). NEVER the coverage trio, never `cargo mutants`, never `TASKBOARD_REGEN_GOLDENS=1`, never `--no-verify`. Zero golden bytes expected (§10): after each capture-path chunk run `git status --short crates/taskboard-ui-slint/tests/goldens/` — a golden diff is a STOP.

7. Watch pipe exit codes (`set -o pipefail`); read nextest's own summary line.

8. Known flake: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — if you see it, comment on #1888; never change the test.

9. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization; #2139 already carries the all_elements_on finding — search before filing) — "no push" never means "no issues"; full label set at filing (queue backlog; one or more category labels; one priority p1/p2/p3; one effort:low/medium/high; one scope:existing/new; existing labels only, never a new one), body = summary + permalink to this plan; list the numbers in your report.

Report: per-commit gate results (nextest summary lines), the recorded RED/instrument observations, any deviation from the plan and why.
```

## 15. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the test-support hygiene batch (branch test/support-hygiene-batch-2026-12-21).

1. Read AGENTS.md, docs/testing_strategy.org §9, docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-test-support-hygiene-batch-plan.md; then begin by rebasing onto main — git fetch origin --prune, rebase the branch onto origin/main (drop already-merged duplicates; resolve only real conflicts; push --force-with-lease if history rewrote; for the SETTLE_HOOKS/pair-table adjacent-context conflicts keep BOTH sides' inserted rows) — then review the full branch diff versus the post-rebase base in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21. THE CWD LAW: every command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 && …`.

2. Functional focus — the invariants that could silently break:
   (a) the landed diff is EXACTLY six commits over the files §8 lists — any `src/` or `.slint` file in the diff is a BLOCKER (this batch is test-only by construction);
   (b) chunk 1: the moved bodies in tests/support/settle.rs are byte-identical to the deleted copies (diff the moved bodies against the plan §3a table — the loop constants 4/32, the exact float comparison, the tuple order e0,h0..e3,h3); the dispatcher's name/signature and its three call sites (common.rs:147, legacy_remount.rs:285, surfaces.rs:303) are untouched; settle_trivial exists and the Trivial arm delegates to it; the census the_today_settle_loop_has_one_home exists and scans all three paths;
   (c) chunk 2: the reservation sentence exists at BOTH doc homes (settle_guard's doc, settle_hooks' module doc); the synthetic pin's minted_capture_date assertions exist; the bite observations are in the commit body; the guard's starts_with check itself is UNCHANGED (a guard-semantics change is a BLOCKER — this chunk only documents and pins it);
   (d) chunk 3: find_all_by_id's chain carries NO .match_descendants(); dedupe_instances is still applied to BOTH id queries and all_elements_on is UNTOUCHED (#2139's scope); the census is span-bounded to the impl body (the trait declaration never matches); the behavioural test asserts the count 4 + distinct positions with the borrowed-grammar comment; the raw-census instrument numbers are in the commit body and NO instrument code remains (grep the diff for ElementQuery uses outside the production chain);
   (e) chunks 4–5: the vocabulary array is 7 entries, the four retired names appear in no array/doc-bullet position (history comments at :490/:707 survive deliberately); the three doc spots cite the landed annex title; the two #1989 bases match the Decision 27 model wording; the reviewed-and-kept spots (:490, :704-707, :1871, :2072) are untouched;
   (f) each commit is standalone with its exact `Closes #N` (five implementation commits, plan's order).

3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. The SonarCloud duplication rule: never copy a helper or a leg sequence — share by call. Findings are fixed on the branch like any other finding.

4. Re-run the gate yourself per the long-command discipline (plan §2 — restate it verbatim; the CWD law included): pre-commit hooks + `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM THE WORKTREE, plus fmt/clippy/doc-tests/deny through the same wrapper; any failure is a finding. Never the coverage trio, never mutants, never a golden regen (zero golden bytes expected — §10; `git status --short crates/taskboard-ui-slint/tests/goldens/` must be empty; a golden diff is a STOP that goes back to the dispatcher).

5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).

6. Ship: push the branch, open the PR to main with gh (body: the five issues, the pixel account, the merge class, the #2139 cross-link), and REPORT — your scope ENDS at PR-open. The dispatcher owns `gh pr checks --watch`, the mergeStateStatus CLEAN verification, teardown (from the main checkout: git -C /home/viktoria/src/taskboard worktree remove --force /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-support-hygiene-batch-2026-12-21 — absolute path; this worktree is NOT next to the project root, so the relative-path spelling does not resolve), and at-merge issue closures. <main is branch-protected: never merge; the user merges on GitHub.>

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main; do not watch CI.
```

## 16. Needs a ruling

None. Every issue classified plan-able with evidence one-sided enough
that no operator decision is required: #1873 (a measured-verbatim
duplication, prescribed consolidation home), #1874 (the law's missing
doc home + a characterization pin), #1838 (the hazard verified against
the pinned backend source; the fix is the issue's own proposal), #1920
(the expiry conditions are met on main), #1989 (the model wording
already exists in the same file). No GUI/UX surface is touched, so the
HTML-mockup law does not trigger.

## 17. Completion bookkeeping

- Each chunk's commit closes exactly its issue (`Closes #N`); the
  dispatcher performs the at-merge closures in the batch's order:
  **#1873, #1874, #1838, #1920, #1989**.
- Filed during planning (already done, not stage-2 work):
  **#2139** — the `all_elements_on` stacked-`match_descendants`
  sibling (backlog, testing, p3, effort:low, scope:existing), and the
  scope-note comment on #1838 linking it.
- **Deliberately not dispatched here**: #2139 (after this batch — it
  wants the #1838 instrument's attribution and a sidecar-corpus
  verification run); the driver selftests' mount-preamble dedup (§11);
  the `dedupe_instances` removal question (rides #2139).
- What opens next: nothing gated on this batch.
