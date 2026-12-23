# Plan — Pin the atlas id-minting rule's winner-selection on a synthetic fixture (#2299)

- **Date**: 2026-12-23
- **Kind**: single-chunk dispatch plan (one test-support fixture + one
  harness self-test; no production change) for backlog issue #2299.
  The planning stage is complete (this document); stage prompts 2 and
  3 are paste-ready below.
- **Origin**: https://github.com/D4id4los/taskboard/issues/2299 (filed
  2026-12-23 by the #2284 planning stage as the follow-up probe pin),
  the #2284 rule plan
  (`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-atlas-sidecar-id-minting-rule-2026-12-23/.artifacts/plans/2026-12-23-atlas-sidecar-id-minting-rule-plan.md`
  — its §The rule is the rule text this test pins), #1838 (the
  dedupe/identity precedent — the id query's stacked
  `match_descendants` removal), #1411 (the atlas origin). Normative:
  every `file:line` citation below was read in this lane at
  `c36dc8e27` (branch `test/atlas-id-minting-winner-fixture-2026-12-23`,
  fresh off `origin/main`, zero commits at planning start); the
  registry citations are the workspace-pinned slint 1.18.1 sources
  (`slint = "1.18.1"`, `i-slint-backend-testing = "=1.18.1"`, pinned by
  root `Cargo.toml` and asserted by `tests/pin_guard.rs`).
- **Status**: READY — dispatchable, but implementation starts
  strictly AFTER #2284's PR has merged (the test pins the rule that
  PR documents; see §Sequencing). This plan was written against
  `origin/main` at `c36dc8e27`, reading #2284's plan for the rule
  text; stage 2's first step verifies the rule document is in its
  base tree and STOPs otherwise.

## The measured gap

The atlas sidecar's id-minting rule (#2284) states five conditions;
its rule 3 is the geometry-collapse law: *"Identity is exact
geometry: coincident elements collapse, first in walk order wins"*
(`dedupe_instances` keeps the first element per exact
`(x, y, w, h)` float-bit key and drops later equals —
`crates/taskboard-ui-slint/tests/support/driver.rs:585-601`, the
`seen.insert(key)` filter; the dump accepts this verbatim: *"genuinely
coincident elements collapse with them — accepted, never re-widened"*,
`crates/taskboard-ui-slint/tests/support/atlas_dump.rs:486-490`).

Which element WON each collapsed rect is not observable from any
committed artefact:

- The dump pipeline is walk → mint → anonymous-drop → sort
  (`atlas_dump.rs:492-500`): `all_elements_on`
  (`driver.rs:547-555`) feeds `mint_row` (`atlas_dump.rs:506-522`).
  The dedupe runs BEFORE the mint, so a collapsed loser leaves no
  trace — the sidecar shows only the survivor's row.
- The committed corpus carries zero duplicate rect bits (68/68
  sidecars clean; 4955 rows, 164 distinct ids — re-measured 2026-12-23
  at `1c1c93ea6`, matching the #2284 rule section's census figures):
  no sidecar ever shows two candidates for one rect, so the winner's
  identity is unobservable in every sidecar. (Post-#2139 correction:
  the corpus NO LONGER carries zero full-window rows as this plan's
  first measurement at `3b94713b5` recorded — the fixed walk now
  emits the depth-1 `AppWindow::key-root`, and the corpus's 37
  full-window rows are all that id, exactly as the #2284 rule section
  documents. The unobservability claim stands on the zero-duplicate
  rect-bits census alone: the loser still leaves no trace.)
- No test on `origin/main` pins the winner choice directly. The only
  `dump_sorted` consumers are the atlas cell captures
  (`tests/atlas/{catalogue,common,legacy_remount,surfaces}.rs` —
  capture pipelines, not winner pins) and the byte-stability pin
  (`tests/atlas/harness_selftest.rs:32-112` — asserts stability,
  sortedness, the anonymous-drop rule and metadata riding along,
  never which element won a collapse). Grepping the whole crate's
  tests for `coincident`/`winner`/`first-wins` finds only the dump's
  own doc comment (`atlas_dump.rs:486-490`) and unrelated domain/keymap
  code.

Consequence: a future harness change that flips `dedupe_instances` to
last-wins (or drops it from the walk) would redden NOTHING on
`origin/main` — the corpus is byte-stable under that perturbation
(every multiplicity duplicate the walk produces is the same instance;
see §Bite-proof) — while the documented rule's "first in walk order
wins" silently becomes false. That is the gap this chunk closes.

**STOP-clause verdict**: the clause did NOT fire. No existing test
pins winner-selection directly (evidence above); #2284's two census
tests (not yet merged; they land in this same file) pin the dedupe
LAW (`no_committed_sidecar_carries_duplicate_rect_bits` — survivor
uniqueness, order-independent) and the id SHAPE, deliberately not the
winner CHOICE — its plan filed this chunk as the follow-up.

## The test design

**What is pinned** (one behaviour): the geometry collapse is
first-wins — of two coincident named elements, the FIRST in walk
order wins the rect and the second does not row at all.

**The fixture — two coincident elements.** A new compiled probe
`crates/taskboard-ui-slint/probes/atlas_winner_fixture.slint` (the
probe tier's window shape): a bare `Window` (200×120) holding two
named sibling `Rectangle`s at the exact same rect
(x 30, y 40, w 80, h 60 — explicit px, deterministic), declared
`first-winner` first and `second-loser` second. Nothing else — the
anonymous Window item drops at rule 4, so the fixture's dump has
exactly the winner row. Sketch (stage 2 writes it; SPDX header AGPL —
the UI crate's tier):

```slint
// SPDX-License-Identifier: AGPL-3.0-only
export component AtlasWinnerFixture inherits Window {
    width: 200px;
    height: 120px;

    first-winner := Rectangle { x: 30px; y: 40px; width: 80px; height: 60px; }
    second-loser := Rectangle { x: 30px; y: 40px; width: 80px; height: 60px; }
}
```

**Spelling note (stage-2 landing):** the sketch's literal px spellings
do not survive the pre-commit token lint (rule 3 of
`scripts/check_slint_tokens.py`: no literal px on layout properties
outside `ui/theme.slint`; the lint has no waiver hatch), so stage 2
writes the exact values as `Theme.space-1` arithmetic — `space-1` is
`4px * base-scale`, and this probe stages no scale, so base-scale
stays at its 1.0 default and the realized geometry is exactly the
sketch's (30, 40, 80, 60 / 200×120 logical px). The fixture's
semantics — two named siblings at one exact rect, `first-winner`
declared first — are unchanged.

**Fixture shape — why the probe-tier window and not the inline
`slint::slint!` macro** (the issue's two named options): the
assertion must read WHICH ID won, and ids are only minted where
element debug info exists. `build.rs` compiles every `probes/*.slint`
with `.with_debug_info(true)` (`build.rs:291-299`; the app tree
likewise, `build.rs:222-226`), so the probe's elements carry the
qualified ids `AtlasWinnerFixture::first-winner` /
`AtlasWinnerFixture::second-loser` (backend
`ElementHandle::id()` reads slot 0 of the per-element debug info —
i-slint-backend-testing 1.18.1 `search_api.rs:505-516`). The inline
`slint::slint!` macro route compiles WITHOUT that debug info —
recorded in this very file's T2 doc ("an inline `slint!` macro host
compiles WITHOUT the Slint element debug info the `ElementHandle` API
requires", `tests/atlas/harness_selftest.rs:21-26`; backend
`MISSING_DEBUG_INFO_MESSAGE`, `search_api.rs:62-65`, `id()` then
reads `None`): both candidates would mint `id == ""`, drop at rule 4,
and the winner question would be unanswerable. The probe shape is
therefore the only viable fixture for the winner assertion — this is
a recorded fact, not an open choice.

The probe file MUST live in `probes/`: `probe_layout_split_holds`
(`tests/inventory/severing_census.rs:493`+) fails on any non-demo
`.slint` under `tests/`. It does not disturb the derived-probe census
(`probe_registry` reads `*_window_max_probe` stems only,
`severing_census.rs:161-177`) and defines no `fn capture_*`, so the
settle-hook bijection (`tests/atlas/harness_selftest.rs:672`) is
untouched.

**The test — one harness self-test in
`crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs`** (the
atlas_suites binary). Mount shape = the catalogue probe cell's head
(`tests/atlas/catalogue.rs:86-103`): instantiate ON the driver thread
inside `support::driver::run` (`driver.rs:671`; `DriverOptions {
headless_renderer: crate::HEADLESS_RENDERER }`), `show()`, the
trivial two-pass settle (`support::driver::advance_probe_clock(0)`
twice, `driver.rs:623`; catalogue.rs:102-103), then
`support::atlas_dump::dump_sorted(&fixture)`. The probe module rides
in via the house `include!` (`include!(concat!(env!("OUT_DIR"),
"/atlas_winner_fixture.rs"));` — catalogue.rs:27's pattern).

Name: `the_geometry_collapse_hands_a_coincident_rect_to_the_first_walked_element`.

Structural assertions (ids are the compiler-minted qualified ids —
structural facts; never label text, no ceilings, no text
assertions):

1. **The collapse**: exactly ONE row carries the fixture rect's
   float-bit tuple (`(x, y, w, h).to_bits()` — the same identity
   `dedupe_instances` uses, `driver.rs:592-597`). Filtered on the
   rect, not on the whole dump, so an incidental extra row can never
   blur the pin; the winner row's existence is itself the positive
   control that the walk produced the rect at all.
2. **The winner**: that row's `id == "AtlasWinnerFixture::first-winner"`
   — the first-declared element.
3. **The loser is gone**: no row anywhere in the dump carries
   `"AtlasWinnerFixture::second-loser"` (a dedupe bypass could split
   the pair's rows apart; this catches the id resurfacing anywhere).

**Why the harness self-test is the LOWEST layer that can prove it.**
Below it there is nothing to test: `dedupe_instances` takes
`Vec<Element>` whose `Element` wraps live backend `ItemWeak` handles
(`driver.rs:177-180`; backend `ElementHandle`, `search_api.rs`) —
there is no construction path for those outside a mounted,
debug-info-carrying item tree, so no pure unit test exists. One
layer up, the corpus census (#2284) reads committed sidecars — the
collapse's OUTPUT, where winners are invisible by construction (zero
duplicate rect bits). The mounted minimal fixture is therefore the
lowest layer that produces real elements through the real backend
walk and observes the winner's identity. Layering law (one
behaviour, one test): the census pins the corpus invariant and
survives rule refinements; this test pins the mechanism and the
current winner choice — different oracles, no duplication.

**Walk-order guarantee the test rides** (and pins): the backend query
visits the item tree pre-order, children front-to-back in tree order
— i.e. declaration order for siblings
(`visit_children_item(.., TraversalOrder::BackToFront, ..)`,
i-slint-core 1.18.1 `item_tree.rs:980-1011`, the call at :1011; the
walk's `find_all` = `match_recursively` over the query stack,
`search_api.rs:304-311`; the fixture is flat — one ancestor each —
so no per-ancestor multiplicity muddies "first").

**Deliberately NOT in this chunk** (the issue's remaining suggested
fixture cells, each already pinned elsewhere): a mounted conditional
head rows / an unmounted one never does — pinned cell-relative by
every atlas cell's staged state and the corpus; an anonymous labelled
element rows via its label — pinned by the corpus's labelled rows and
`mint_row`'s label read. The one mechanism that remains unpinned is
the anonymous-winner interaction (rule 4 × rule 3: an anonymous
first-walker masks a later named element at its rect — the
full-window-row absence's explanation); that is a SECOND behaviour,
out of this chunk under one-behaviour-one-test, filed as its own
backlog issue (see the stage-1 report for the number).

## RED/GREEN protocol and the bite-proof

TDD shape for a characterization pin (the #2284 census precedent):

1. Write the fixture + test. Run the targeted test:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites the_geometry_collapse_hands_a_coincident_rect_to_the_first_walked_element`
   → expect **GREEN by construction**. If RED: STOP — either the
   walk/dedupe semantics moved or the fixture mis-shaped (e.g. a
   stale-geometry read); re-derive before touching anything (a new
   failing test may be a production bug — evaluate both).
2. **The bite demonstration** (ruling R2, option A recommended): hand-
   perturb `dedupe_instances` (`driver.rs:585-601`) to keep the LAST
   element per rect-bits key instead of the first (a minimal local
   edit; the perturbation semantics are normative, the exact edit is
   stage 2's). Re-run the same command → expect **RED at assertion 2**
   (the row's id becomes `::second-loser`). Then restore byte-exact
   (`git restore crates/taskboard-ui-slint/tests/support/driver.rs`),
   confirm `git status --short` no longer lists it, re-run → GREEN.
   Quote the RED and GREEN runs in the commit body. This is a hand
   perturbation for bite evidence — NOT `cargo mutants` (that ban
   stands; nothing touches `scripts/mutation-accepted.txt`), bounded
   to one file, never committed.
3. The final tree must show the test GREEN and `driver.rs` at
   `origin/main`'s bytes.

**The bite-proof** (which single production perturbation re-reddens
exactly this test, and what else it touches):

- The perturbation (first-wins → last-wins) can only change output
  where DISTINCT elements share exact rect bits.
- `find_all_by_id` / `find_all_by_id_on` (`driver.rs:450-469`,
  `:530-540`): post-#1838 the id query carries no stacked
  `match_descendants` (`from_root` seeds exactly one, backend
  `search_api.rs:415-421`; the comment at `driver.rs:452-456`), each
  item is visited once, the exact-id filter leaves one element per
  instance, and distinct instances of one component never overlap
  (the dedupe doc's recorded invariant, `driver.rs:557-584`) — their
  outputs are unchanged under the perturbation.
- `all_elements_on` (`driver.rs:547-555`): its stacked
  `.match_descendants()` (kept deliberately — #2139's recorded scope)
  visits each item once per ancestor, but every multiplicity
  duplicate is the SAME instance — same geometry bits, same id, same
  minted row (`mint_row` reads the handle's own facts). The committed
  corpus holds zero coincident-distinct rects, so every sidecar is
  byte-stable under the perturbation. The only observable change
  anywhere in the workspace is the winner swap on the new synthetic
  coincident pair — the new test. **The bite re-reddens exactly this
  test.**
- Second-order bites, named for completeness: removing
  `dedupe_instances` from `all_elements_on` entirely re-reddens
  assertion 1 (two rows at the rect); removing the stacked
  `.match_descendants()` does NOT redden anything here (each element
  visited once, the first-wins collapse still decides — the test is
  deliberately insensitive to #2139's direction).

## Golden-ledger expectation

**EMPTY.** No PNG, no `.geometry.toml`, no `ui/*.slint` byte, no
golden-manifest entry, no capture fn, no cell table. The new
`probes/atlas_winner_fixture.slint` is a compiled probe (build.rs
codegen), not a golden: no atlas cell references it, the committed
corpus is untouched, and `probe_layout_split_holds` +
`probe_registry` + the settle-hook bijection stay green (§The test
design). The PR is NOT held for the operator's render review; no
keyboard interaction changes.

## Allowed diff and gates

**The entire allowed diff**:

1. `crates/taskboard-ui-slint/probes/atlas_winner_fixture.slint` (new)
2. `crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs` (the
   include! + the one test; appended after #2284's census tests —
   no reordering, no edits to existing tests)
3. this plan file

Nothing else: no `driver.rs`, no `atlas_dump.rs`, no `ui/**`, no
`Cargo.toml` (the probe compiles via the existing `probes/`
discovery, `build.rs:49-84`; atlas_suites is already a registered
test target — auto-discovered, no `[[test]]` stanza needed), no
golden bytes.

**Gates** (whole UI-crate suite NOT triggered — no app `.slint` byte
changes, which is the chunk's own hard rule):

- pre-commit hooks on every commit (fmt + clippy through the memory
  gate — the hooks run it themselves);
- the targeted atlas binary:
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites`
  (the whole atlas_suites binary, so #2284's census tests run beside
  the new test and cross-test interference surfaces);
- `cargo fmt --all -- --check` and `cargo deny check` in the gate's
  preflight mode
  (`scripts/memory-gate.sh --preflight cargo fmt --all -- --check`,
  `scripts/memory-gate.sh --preflight cargo deny check`);
- the SonarCloud duplication stand-in before the report and again
  before the PR opens:
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
  — pass iff exit 0 AND no `counted:` line reporting more than 0 new
  lines; quote the exact lines;
- NO local workspace suite (the dispatcher owns it), NEVER the
  coverage trio, NEVER `cargo mutants`.

**To be measured at stage 2** (facts a run establishes; named
commands): the GREEN run, the bite RED/GREEN pair, and the dupscan
lines — each quoted in the stage-2 report and the commit body.

## PR shape

- Title: `test(ui): pin the atlas id-minting winner-selection on a synthetic fixture (#2299)`
- Body: `Closes #2299` ONLY — any other close/fix/resolve keyword
  before a number would link-close the wrong issue; related issues
  (#2284, #1838, #1411, #2139, the new backlog issue) are named as
  "related, untouched by this PR".
- One commit (plus review fixes folded in):
  `test(ui): pin the atlas id-minting winner-selection on a synthetic fixture (#2299)`
  whose body carries the RED/GREEN evidence (GREEN by construction +
  the bite pair) and the fixture-shape rationale one-liner.
- Merge class: test-only, on green — no golden movement (no render
  review), no keyboard changes. The dispatcher merges when required
  checks are green and `mergeStateStatus` is CLEAN.

## UX journey question

**Nothing a user sees**: the chunk adds a test-support probe fixture
and one harness self-test; the app's UI, workflow, and binaries are
byte-untouched (`ui/**` has a zero-byte diff). No UX journey plan
applies (`no UX plan in origin`), no `scripts/ux-coverage.sh` run.

## Sequencing

- **Implementation starts strictly AFTER #2284's PR has merged**: the
  test pins the rule that PR documents into
  `docs/testing_strategy.org` §7, and its two census tests land in
  the SAME file this chunk appends to
  (`tests/atlas/harness_selftest.rs`). Stage 2's FIRST step verifies
  the rule document is in its base tree —
  `git grep -n "id-minting rule" docs/testing_strategy.org` and
  `git grep -n "no_committed_sidecar_carries_duplicate_rect_bits" crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs`
  must both hit — and STOPs and reports otherwise.
- The plan was written against `origin/main` at `c36dc8e27` (which
  does NOT carry #2284's doc — correct at planning time); stage 2
  works from the then-fetched `origin/main` after the merge, rebasing
  this plan's branch if needed (a plan-correction commit is its own
  `docs(plan): ...` commit).
- No other chunk depends on this one; #2139 (the stacked
  `match_descendants` removal) is explicitly NOT depended on — the
  test is insensitive to it (§Bite-proof).

## Stage prompts

### Prompt 2 (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2299 ("pin the
atlas id-minting rule's winner-selection on a synthetic fixture"),
branch test/atlas-id-minting-winner-fixture-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-atlas-id-minting-winner-fixture-2026-12-23
(your shell resets cwd every command — start every command with
`cd <worktree> &&`; check `git rev-parse --abbrev-ref HEAD` and
`git status --short` first). Read /var/tmp/tbdisp-verify/AGENT-RULES.md
(binding), then your stage digest
.artifacts/templates/stage-digests/implementer.md, then AGENTS.md and
docs/testing_strategy.org §7 (the id-minting rule section #2284
landed), then the plan
.artifacts/plans/2026-12-23-atlas-id-minting-winner-fixture-plan.md
(§The test design, §RED/GREEN protocol and the bite-proof, and
§Allowed diff and gates are normative; the dispatcher's rulings on
§Needs a ruling are recorded on issue #2299 — follow the recorded
options).

Long-command discipline (verbatim): the coverage trio never runs in a
subagent; your gate is the pre-commit hooks plus the targeted suite
runs through the gates (flock-safe; background + poll with useful
work between polls if needed; commit all landed work BEFORE any wait;
flock deferral #879 — never block on a held lock, report "gate
deferred: lock held by <holder>" and end the stage). Every cargo
invocation routes through `scripts/memory-gate.sh`
(`scripts/run-quality-gates.sh` only in its argument form for the
full-suite spelling); never bare cargo; never the coverage trio;
never `cargo mutants` (operator ruling 2026-12-16). NO local
workspace suite — the dispatcher owns it. The whole UI-crate suite
(`scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`)
is triggered ONLY if an app `.slint` byte changes — it must NOT in
this chunk; if you find yourself touching `ui/`, STOP and re-read the
plan's allowed diff. No push, no PR — shipping is stage 3's last
task. Out-of-scope findings become `backlog:` issues immediately
(AGENTS §7 standing authorization); list the numbers in your report.

Implement exactly per the plan:
1. SEQUENCING GATE (first step): `git fetch origin --prune`, verify
   #2284's rule document is in your base tree —
   `git grep -n "id-minting rule" docs/testing_strategy.org` and
   `git grep -n "no_committed_sidecar_carries_duplicate_rect_bits"
   crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs` must
   both hit. If either misses, STOP and report — implementation
   starts strictly after #2284's PR merges.
2. Re-verify the plan's `file:line` anchors against the tree (line
   numbers may have drifted from c36dc8e27): driver.rs
   all_elements_on/dedupe_instances, atlas_dump.rs dump_sorted/
   mint_row, harness_selftest.rs:21-26 (the inline-slint! fact),
   catalogue.rs:84-107 (the mount shape), build.rs:291-299, and the
   pinned registry facts (search_api.rs id()/is_visible/query_stack;
   item_tree.rs BackToFront). Correct any drift in a `docs(plan):`
   commit BEFORE the code commit.
3. Add `crates/taskboard-ui-slint/probes/atlas_winner_fixture.slint`
   exactly per the plan's sketch (SPDX AGPL header; two named
   sibling Rectangles at the exact same rect; first-winner declared
   first). It must NOT be a `*_demo_probe.slint` name and must NOT
   land under tests/ (probe_layout_split_holds).
4. Add the include! and the one test
   `the_geometry_collapse_hands_a_coincident_rect_to_the_first_walked_element`
   to crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs,
   appended after #2284's census tests — no reordering, no edits to
   existing tests, structural assertions only (the three assertions
   in the plan's §The test design; ids, rect bits, never label text).
5. TDD per the plan: run the targeted test through
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites the_geometry_collapse_hands_a_coincident_rect_to_the_first_walked_element`
   → expect GREEN by construction (if RED: STOP, re-derive — a new
   failing test may be a production bug). Then the bite
   demonstration: hand-perturb dedupe_instances to last-wins, re-run
   → expect RED at the winner-id assertion, restore driver.rs
   byte-exact (`git restore crates/taskboard-ui-slint/tests/support/driver.rs`),
   re-run → GREEN. Quote all three runs in your report. The
   perturbation is hand evidence, never committed; no cargo mutants,
   nothing touches scripts/mutation-accepted.txt.
6. Run the targeted atlas suite (whole binary) and the preflight
   checks; run the dupscan stand-in and quote its exact lines:
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`.
7. Commit exactly one commit:
   `test(ui): pin the atlas id-minting winner-selection on a synthetic fixture (#2299)`
   whose body carries the RED/GREEN evidence and the fixture-shape
   rationale one-liner. Never `--no-verify`. `git status --short`
   must be empty afterwards.
8. Golden-ledger law: the diff must be exactly the three files in the
   plan's allowed diff. Verify
   `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens crates/taskboard-ui-slint/ui`
   is empty.

Report: per-gate results, the three test runs quoted, any anchor
drift corrected, any deviation and why, backlog issue numbers.
```

### Prompt 3 (review) — paste-ready

```text
You are the stage-3 REVIEW agent for chunk #2299 (branch
test/atlas-id-minting-winner-fixture-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-atlas-id-minting-winner-fixture-2026-12-23).
Read /var/tmp/tbdisp-verify/AGENT-RULES.md (binding), your stage
digest .artifacts/templates/stage-digests/reviewer.md, AGENTS.md, and
the plan .artifacts/plans/2026-12-23-atlas-id-minting-winner-fixture-plan.md.
The evidence & artefact mandate applies to you: every factual claim
in the plan and the commit body carries its file:line anchor
re-verified against the merged tree; scratch never lands — the PR
diff is exactly the chunk's artefacts (the plan's three files);
out-of-scope ideas go to the backlog, not the report.

Begin by rebasing onto main: `git fetch origin --prune`, rebase the
branch onto origin/main (drop already-merged duplicates; resolve only
real conflicts), push `--force-with-lease` if history rewrote. Then
review the full branch diff versus the post-rebase base.

Functional focus (this chunk's specific traps — the invariants that
could silently break):
- ZERO golden movement is the chunk's hardest invariant: verify
  `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens crates/taskboard-ui-slint/ui`
  is empty. Any `ui/**` or golden byte is a BLOCKER.
- driver.rs and atlas_dump.rs must carry ZERO changes in the final
  diff (the bite perturbation must not survive; a code change here
  is a BLOCKER — the chunk pins, it does not change, the dump).
- The test must NOT have been weakened: the winner assertion stays
  exact id equality on the qualified id, the rect filter stays
  float-bit identity (to_bits, not float ==), the loser-absence
  assertion stays, no tolerance added, no ceiling introduced, no
  text assertions. One behaviour, one test: no second test folded in,
  no existing test edited or reordered.
- The fixture is a compiled probe: correct SPDX header
  (AGPL-3.0-only), lives in probes/ (not tests/ — the split census),
  is NOT named *_demo_probe.slint, defines no fn capture_*, and the
  settle-hook bijection and probe_registry census stay green.
- The commit body carries the RED/GREEN evidence (GREEN by
  construction, the bite pair) — a missing bite run is a finding.

Re-run the gates yourself per the plan's gate list: the targeted
atlas suite through the memory gate, the preflight fmt/deny checks,
and the dupscan stand-in (quote the exact lines). Per the
long-command discipline: background + poll, commit landed work
first, flock deferral over blocking; never the coverage trio, never
cargo mutants, no local workspace suite. Any failure is a finding.
Fix every finding on the branch (amend/reword — no duplicate-subject
fixups).

Ship: push the branch, open the PR to main with `gh` (title
`test(ui): pin the atlas id-minting winner-selection on a synthetic fixture (#2299)`;
body: `Closes #2299` ONLY — related issues named as "related,
untouched by this PR"; note the zero-golden-movement fact explicitly
so the dispatcher skips render review), report the URL. Do NOT watch
CI — the dispatcher owns checks, teardown
(`git -C /home/viktoria/src/taskboard worktree remove --force
../taskboard-WT-test-atlas-id-minting-winner-fixture-2026-12-23`,
confirmed via `git worktree list`), and at-merge issue closures.
Never merge; never touch main.
```

## Needs a ruling

Does a user see it: **no** — a test-support probe fixture and one
harness self-test only; nothing in the app's UI, workflow, or
binaries changes. Per the operator's standing authorisation
(2026-12-23, internal-only chunks), the dispatcher may take the
recommended option and record it on the issue.

1. **Test home** — where the winner-selection test lives.
   - Option A (RECOMMENDED): `crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs`
     in the atlas_suites binary, beside the byte-stability pin and
     #2284's census tests. The test pins the atlas harness's own
     dump pipeline (`dump_sorted`/`all_elements_on`/`dedupe_instances`
     live in the harness's support modules) — the self-test file is
     where harness-behaviour pins already live, and the `include!`
     precedent is in the same binary (catalogue.rs:27).
   - Option B: a new probe-tests binary under `tests/probes/` (its
     own auto-discovered target + its own `mod support;`). Splits the
     atlas harness self-tests across binaries; the atlas binary is
     the one whose job runs the dump.
   - Option C: `tests/small_widget_probe_tests.rs` (the probe tier's
     own home). Wrong tier: that binary pins widget contracts, not
     the atlas dump.

2. **Bite evidence protocol** — how the bite-proof is established.
   - Option A (RECOMMENDED): run it — stage 2 hand-perturbs
     `dedupe_instances` to last-wins in the worktree, quotes the RED,
     restores byte-exact, quotes the GREEN (the runs in the commit
     body). The bite stops being a claim; the AGENT-RULES bite-proof
     law ("name which single revert re-reddens which test") is
     satisfied with evidence. Bounded: one file, never committed,
     restored byte-exact, verified by `git status --short`. This is
     hand bite evidence, NOT a `cargo mutants` run — the mutation
     ban (operator ruling 2026-12-16) is untouched and nothing
     touches `scripts/mutation-accepted.txt`.
   - Option B: name-only (the #2284 census precedent — the
     perturbation is named in the plan, never run). Cheaper; the
     bite stays unproven and the commit body carries no RED.

## Completion bookkeeping

- The PR closes #2299. The new backlog issue (the anonymous-winner
  masking pin — see §The test design's boundary note) stays open as
  the recorded follow-up; #2284's deliverable is separate and
  untouched; #2139 stays open (not depended on).
- Deliberately not dispatched here: the issue's remaining suggested
  fixture cells (mounted conditional head rows / unmounted never /
  anonymous labelled element rows via its label — each already
  pinned elsewhere, §The test design) and the anonymous-winner mask
  pin (the new backlog issue).
- What opens next: nothing scheduled — the chunk completes the
  #2284/#2299 rule-pinning pair; future golden-ledger sections cite
  the testing_strategy §7 sub-section and can now cite a direct
  mechanism pin for the collapse's winner choice.
