# Plan — Document the atlas sidecar's id-minting rule (#2284)

- **Date**: 2026-12-23
- **Kind**: single-chunk dispatch plan (documentation + optional pinning
  census) for the one work item of backlog issue #2284. The planning
  stage is complete (this document); stage prompts 2 and 3 are
  paste-ready below.
- **Origin**: https://github.com/D4id4los/taskboard/issues/2284
  (filed 2026-12-23 while planning #2282's golden ledger), plus the
  facts derived below from the dumper code and the committed corpus.
  Normative: every `file:line` citation in §Facts was read at
  3b94713b5; the slint sources cited are the registry crates pinned by
  the workspace (`slint = "1.18.1"`, root `Cargo.toml:50`;
  `i-slint-backend-testing = "=1.18.1"`, root `Cargo.toml:59`;
  `tests/pin_guard.rs` asserts the pin equality).
- **Status**: READY. Nothing in this chunk is gated on another merge.
  Deliberately not dispatched here: the synthetic-probe mechanism pin
  (option 2c below) is recommended OUT of the chunk to keep it
  effort:low — if the operator picks option 2 it covers docs + corpus
  census only; the probe pin becomes a follow-up issue.

## The rule (the deliverable's core)

The atlas sidecar rows are minted by
`support::atlas_dump::dump_sorted` (`crates/taskboard-ui-slint/tests/support/atlas_dump.rs:481-489`)
over `support::driver::all_elements_on`
(`crates/taskboard-ui-slint/tests/support/driver.rs:534-543`).
Which named instances surface is the composition of five conditions,
each anchored in code:

1. **The walk sees mounted, clip-visible items only.**
   `all_elements_on` runs the backend's `ElementQuery` traversal over
   the component root — `from_root(..).match_descendants().find_all()`
   at the plan's measurement base 3b94713b5 (driver.rs:536-539);
   #2139 dropped the chained `.match_descendants()` (`from_root`
   already seeds the one descendants match), so the landing tree's
   form is `from_root(..).find_all()` (driver.rs:547-555); the
   traversal skips every item failing
   `ItemRc::is_visible()` (i-slint-backend-testing 1.18.1
   `search_api.rs:375-379`), which is a **clip-intersection test**
   (i-slint-core 1.18.1 `item_tree.rs:410-419`), not a read of the
   `visible` property. Consequences: an `if cond:` mount whose
   condition is false contributes no items at all; `visible: false`
   compiles to a zero-size Clip wrapper (i-slint-compiler 1.18.1
   `passes/visible.rs`), so its subtree fails the intersection;
   a zero-**opacity** element still passes — opacity is not
   visibility (corpus proof: `TooltipPanel::caption` rows at
   `opacity = 0.000`, `widget-catalogue-1.0-1000.geometry.toml`).

2. **The id is the qualified element id of the DECLARING component.**
   `mint_row` reads `element.id()` (atlas_dump.rs:495-511), the
   backend's `ElementHandle::id()` (search_api.rs:505-516): slot 0 of
   the compiler's per-element debug info. The compiler mints it at
   parse time as `<EnclosingComponent>::<markup-name>` — the component
   whose source **text** contains the declaration, never the
   instantiated component and never a runtime path
   (i-slint-compiler 1.18.1 `object_tree.rs:618-625` prefix + `:1699`
   unqualified seed; the backend doc example at `search_api.rs:482-495`).
   So an anonymous `CaptureOverlay { .. }` instance inside AppWindow's
   capture mount rows only the elements declared inside `component
   CaptureOverlay` (`CaptureOverlay::capture-field`,
   `ui/compositions/capture-overlay.slint:45`), and the host's own
   internals row as `ModalDialogHost::body`
   (`ui/widgets/modal-dialog-host.slint:316`). The label is the
   element's `accessible-label` (driver.rs:171-173); the role renders
   `"none"` when absent and never gates a row (driver.rs:219-226;
   role-string contract pinned at driver.rs:934-946).

3. **Identity is exact geometry: coincident elements collapse,
   first in walk order wins.** `dedupe_instances` keeps the first
   element per exact `(x, y, w, h)` float-bit key and drops later
   equals (driver.rs:567-583 at 3b94713b5; :585-599 after #2139);
   the dump accepts this — "genuinely coincident elements collapse
   with them — accepted, never re-widened" (atlas_dump.rs:471-479 at
   3b94713b5). The committed corpus carries the invariant: **zero
   duplicate rect bits across all 68 sidecars** (4894 rows, measured
   2026-12-23 at 3b94713b5; 4955 rows, re-measured 2026-12-23 at
   6f22b7743 — see the re-verification note below).

4. **A candidate with neither id nor label is dropped before the
   write.** atlas_dump.rs:481-489's filter; the write-side rule and
   the on-disk typed failure are documented at atlas_dump.rs:55-58 and
   :92-95. An anonymous full-window wrapper therefore leaves no row
   AND — by rule 3 — takes every later-walked named element sharing
   its exact rect with it.

5. **Which mounts are live is a property of the cell's staged
   state.** The atlas cell tables + typed preconditions
   (`tests/atlas/*.rs`) decide rule 1 per cell; sidecar population is
   cell-relative, never global.

**The issue's three observations, explained:**

- `ModalDialogHost::body` (role `none`) surfaces: rule 2 — declared in
  `component ModalDialogHost` (widgets/modal-dialog-host.slint:316);
  it rows in exactly the 14 sidecars whose cells mount a
  ModalDialogHost-based dialog (capture-overlay ×3, export-dialog,
  habit-history, review-walk ×3, search-palette ×3, widget-catalogue
  ×3 — counted 2026-12-23). Role strings never gate rows.
- `CaptureOverlay::capture-field` surfaces: rule 2 again (declared in
  `component CaptureOverlay`), mounted only in the capture cells.
- `AppWindow::capture-host` / `AppWindow::capture-unit` /
  `AppWindow::labels-panel-detail` surface in NO sidecar, for two
  different reasons: `capture-unit`/`capture-host` are **provably
  mounted** in the capture-overlay cells (the typed precondition
  asserts `get_capture_open()`, tests/atlas/legacy_remount.rs:182-187)
  and still absent — the overlay mount stack
  (`if (root.capture-open): capture-unit := Rectangle { width: 100%;
  height: 100% .. capture-host := ModalDialogHost { .. } }`,
  ui/app-window.slint:2391-2396) puts named full-window wrappers at
  rect (0, 0, 1000, 900), where rule 3's first-wins collapse hands
  the rect to an earlier-walked element. At the plan's measurement
  base 3b94713b5 that winner was an anonymous wrapper and rule 4
  dropped the row: **no row in the whole corpus carried a full-window
  rect** (measured then). After #2139's landing the earlier-walked
  winner is the root-declared `AppWindow::key-root` focus scope
  (ui/app-window.slint:768), which carries an id and rows: the corpus
  now carries 37 full-window rows, all `AppWindow::key-root`
  (re-measured at 6f22b7743), and the later-walked
  `capture-unit`/`capture-host` still vanish with the rect.
  `labels-panel-detail` (ui/app-window.slint:1963) sits inside the
  labels overlay's conditional mount
  (ui/app-window.slint:1943-1946); **no atlas cell opens the labels
  overlay**, so rule 1 keeps it out. (The wrapper-level explanation of
  rule 5's first loser is an inference from these corpus facts plus the
  code-anchored first-wins law — the winner of a coincident rect is not
  observable from sidecars alone; the probe pin in §Needs a ruling
  option 2c would make it directly observable on a fixture.)

**Corpus-verified predictions beyond the issue's three** (all checked
2026-12-23 over the whole corpus at 3b94713b5):

- P1: 29 of the 68 conditional-mount named elements in `ui/` surface
  in the corpus — every one of them mounted in some cell's staged
  state and declared in a sub-component (`TaskView::habit-body`,
  `PlanNextDayView::pool-pane`, `Toolbar::inbox-chip`,
  `StatusBar::tracking-chip-badge`, `MenuRow::check-glyph`, …).
  Conditional heads DO row when mounted — the declaring component
  being the window root is what matters for the mount-stack cases.
- P2: the other 39 never row — each either unmounted in every cell
  (`AppWindow::board-delete-banner`, `RecurEditor::every-field`,
  `SearchPalette::overflow-caption`, …) or a mounted AppWindow-level
  overlay wrapper under rule 3+4 (`AppWindow::capture-unit`,
  `AppWindow::capture-host`, `AppWindow::menu-host` — the action-menu
  cells' sidecars row the menu's CONTENT (`MenuRow::…`) but never the
  window-level host).
- P3: all distinct ids in the corpus match
  `^[A-Z][A-Za-z0-9]*::[a-z][a-z0-9-]*$` (CamelCase component ::
  kebab-case element) — rule 2's minting shape; zero unqualified ids
  (163/163 at 3b94713b5; 164/164 re-measured at 6f22b7743 — the added
  id is `AppWindow::key-root`, see P5).
- P4: the widget-catalogue probe declares ZERO named instances
  (`grep -c ':=' probes/widget_catalogue_probe.slint` = 0; re-checked
  at 6f22b7743); its three sidecars carry only widget-internal ids —
  anonymous whole-widget instances contribute no row of their own but
  never mask their subtree's distinct-rect rows.
- P5: at 3b94713b5 `AppWindow::status` and `AppWindow::toolbar` were
  the ONLY AppWindow-declared ids in the corpus (ui/app-window.slint:1197,
  :777) — named instances with non-coincident rects
  ((0, 877, 1000, 23) and (0, 0, 1000, 64)) row even though declared
  in the root component; root-declaration alone is not a bar, unique
  geometry is the requirement. After #2139's landing the corpus adds
  the root-declared `AppWindow::key-root` (61 sidecars, 37 of them
  the full-window rect — see the three-observations block above): the
  law is confirmed with a third instance, and the refined reading is
  "wins its rect" — unique geometry OR first-walked among coincident.

**Where the rule lives (recommendation):** ONE normative home — a new
sub-section of `docs/testing_strategy.org` §7 ("UI Testing: Tiers &
Pins"), placed after the Tier 3 entry as "*The layout atlas sidecars
and the id-minting rule (#2284)*", carrying rules 1-5 verbatim with
the `file:line` anchors. The `atlas_dump.rs` module doc
(`crates/taskboard-ui-slint/tests/support/atlas_dump.rs:3-15`) gains a
short cross-reference ("which named instances surface: see
docs/testing_strategy.org §7, the id-minting rule — mount/visibility,
DeclaringComponent::name mint, first-wins geometry dedupe, anonymous
drop; version-bound to slint 1.18.1") so a reader of the dumper finds
the doc and a reader of the doc finds the code. The consumers (every
plan's golden-ledger section — #2282, #2253, #2105, #2008 each deferred
a sidecar question to "measure at stage 2") cite the testing_strategy
section. Rationale for one normative home: two full copies drift; the
testing_strategy section is where the golden tier's other contracts
live (the tier's text law, the regen spellings), and §7 is already the
cited anchor for Slint-bump discipline (pin discipline paragraph,
docs/testing_strategy.org:274-278) — the rule is version-bound the
same way.

## Facts

Derived and verified 2026-12-23 in the lane worktree at 3b94713b5,
no cargo run — corpus work via `python3 -I` over
`crates/taskboard-ui-slint/tests/goldens/*.geometry.toml` (68 files,
4894 rows, 163 distinct ids) plus `git grep` over
`crates/taskboard-ui-slint/ui/`; code facts by reading the worktree's
sources and the pinned registry crates
(`~/.cargo/registry/src/index.crates.io-…/i-slint-{core,compiler,backend-testing}-1.18.1/`).
**Stage-2 re-verification (2026-12-23, at the rebased tip 6f22b7743 =
origin/main acf495dee + this plan):** #2139 and #1938 landed between
the measurement base and dispatch; they rewrote all 68 sidecars (61
gained one row, `AppWindow::key-root`) and dropped the walk's chained
`.match_descendants()` (driver.rs). The ui/ tree is byte-unchanged.
Re-measured: 68 sidecars / 4955 rows / 164 distinct ids; zero
duplicate rect bits (68/68 files clean); id-shape 164/164; the
29/39 conditional-mount census and P1/P2/P4 hold unchanged; the
full-window-rect fact and P5's enumeration moved as detailed above.
All doc anchors were re-derived at the landing tree.
Key measurements: zero duplicate rect bits (68/68 files clean);
zero full-window rows in any sidecar (at 3b94713b5; 37 full-window
rows, all `AppWindow::key-root`, at 6f22b7743); the 29/39
conditional-mount
census (table derived from `git grep -E 'if \(.*\): [a-z][a-z0-9-]* :='`
over `ui/` with enclosing-component resolution, each name checked
against the corpus id set; re-derived unchanged at 6f22b7743); the
id-shape regex check (163/163 at 3b94713b5; 164/164 at 6f22b7743).
The rule was NOT already documented on main at 3b94713b5: the words
"atlas"/"sidecar" appear in `docs/*.org` only in passing
(`docs/testing_strategy.org:270` is the bare-Text probe note);
atlas_dump.rs documents the walk's visible-only note and the drop rule
(:55-58, :92-95, :471-479) and driver.rs documents the dedupe's
mechanism story (:529-566) — but the id-minting conditions a planner
needs are nowhere, which is this chunk's gap.

## Golden-ledger expectation

**Zero golden movement in every option.** No `.slint` markup changes,
no capture re-runs, no PNG or `.geometry.toml` bytes change; the
option-2 census tests read the committed corpus read-only. The PR is
therefore NOT held for the operator's render review (AGENT-RULES
golden-ledger law does not trigger: no golden/sidecar/golden-ledger
bytes change). If a census test ever reddens in a future chunk, that
chunk re-derives the rule and re-baselines goldens in ITS commit —
this chunk's doc states the law, it does not pin bytes.

## 1. Chunk & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | issue #2284 (whole) | `docs/atlas-sidecar-id-minting-rule-2026-12-23` (exists, created from 3b94713b5) | `docs/testing_strategy.org` §7 sub-section + `atlas_dump.rs` doc cross-ref; option 2 adds two corpus census tests in `tests/atlas/harness_selftest.rs`. Non-goals: no markup, no capture, no golden regen, no driver/dumper behaviour change, no probe pin (deferred, see §Needs a ruling) | `no UX plan in origin — internal-only, nothing a user can see` | S |

**Dependency graph**: single chunk, no dependencies. Dispatch order
2 → 3 in this worktree
(`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-atlas-sidecar-id-minting-rule-2026-12-23`).

**Dispatch mechanics**: per the dispatcher's lane (worktree exists,
branch off fetched origin/main at 3b94713b5). Stage 2 continues in
this worktree; if it went missing, recreate per AGENTS §8 with the
explicit fetched start point and `-v2` only if the branch landed.
Stage 3's scope ends at PR-open; the dispatcher owns the CI watch,
teardown, and at-merge issue closures
(`docs/agent_dispatch.org` §2).

**Shared execution model** (binding for every stage — restated per
prompt):

**Long-command discipline** (binding, full law `docs/agent_dispatch.org`
§2): a subagent is killed after ~600s without observable activity.
1. The coverage trio never runs inside a subagent: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work between
   polls if needed). CI's Code Coverage check runs it authoritatively
   on the PR.
2. Stage 3's scope ends at PR-open: it rebases, reviews, fixes,
   pushes, opens the PR, and reports — the dispatcher owns
   `gh pr checks --watch`, `mergeStateStatus CLEAN` verification,
   teardown, and at-merge issue closures.
3. Any command expected over ~5 minutes runs backgrounded with short
   interleaved polls and useful work between polls; commit all landed
   work BEFORE any wait. Flock deferral (#879): when the gate lock is
   contended and no other useful work remains — commit all landed
   work, report "gate deferred: lock held by <holder>", end the stage.
4. Every cargo invocation routes through `scripts/memory-gate.sh`
   (`scripts/run-quality-gates.sh` for the full suite); never bare
   cargo; never the coverage trio; never `cargo mutants` (mutations
   only in dedicated mutation work, operator ruling 2026-12-16).
5. Out-of-scope findings become `backlog:` GitHub issues the moment
   they are discovered (AGENTS §7 standing authorization) — "no push /
   no PR" governs git refs only, never issues.
6. This chunk is UI-crate-visible (option 2 adds UI-crate tests): run
   the WHOLE UI-crate suite, never a subset —
   `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`
   — in addition to the workspace gate before reporting done.

**Evidence & artefact mandate** (stage 3): every factual claim in the
new docs section carries its `file:line` anchor from §Facts of this
plan (re-verified against the merged tree, line numbers may have
shifted); the corpus numbers quoted in the doc state the commit they
were measured at; scratch analysis never lands — the PR diff is
exactly the chunk's artefacts; out-of-scope ideas go to the backlog.

## 2. Chunk 1 — the id-minting rule, documented and pinned
(`docs/atlas-sidecar-id-minting-rule-2026-12-23`)

- **Covers**: issue #2284 whole. Files (option 2, recommended):
  `docs/testing_strategy.org` (one new §7 sub-section),
  `crates/taskboard-ui-slint/tests/support/atlas_dump.rs`
  (module-doc cross-reference only — no code change),
  `crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs` (two
  census tests). Explicit non-goals: no `driver.rs` change, no
  `atlas_dump.rs` code change, no markup, no goldens, no probe pin.
- **Deliverable**: the doc sub-section carrying rules 1-5 with the
  anchors (transcribe from this plan's §The rule — stage 2 re-verifies
  each `file:line` against the branch tree and adjusts line numbers),
  the atlas_dump.rs cross-ref, and — option 2 — the census tests.
- **Acceptance**: (a) the doc section states rules 1-5 and cites the
  three issue observations as examples; (b) option 2: the two new
  tests GREEN, named exactly
  `no_committed_sidecar_carries_duplicate_rect_bits` and
  `every_committed_sidecar_id_is_a_qualified_component_element_pair`;
  (c) zero golden bytes changed (`git diff origin/main...HEAD --
  ':!*.md' 'crates/taskboard-ui-slint/tests/goldens'` empty over
  goldens; docs-only plus the one .rs test file plus the one .rs doc
  file otherwise); (d) gates green per the shared execution model
  item 6; (e) the PR body Closes #2284.

**Census test specs** (option 2; both structural, both GREEN by
construction today — verified 2026-12-23, see §Facts; both read the
committed corpus read-only through the existing
`committed_corpus_stems()` + `read_sidecar` seams, harness_selftest.rs:126-147,
atlas_dump.rs:216-219):

1. `no_committed_sidecar_carries_duplicate_rect_bits` — for every
   committed sidecar, no two `[[element]]` rows share the exact
   `(rect.x, rect.y, rect.w, rect.h)` float-BIT tuple (the rule-3
   first-wins invariant; compares `to_bits()`, not float equality, to
   keep -0.0/+0.0 one value — the same identity `dedupe_instances`
   uses, driver.rs:574-579). This pins the dedupe LAW, not a
   winner-selection choice: any future refinement that keeps named
   elements over anonymous ones changes WHICH rows exist (a reviewed
   golden change) but never produces duplicates, so the test survives
   improvements — it reddens only if the walk or dedupe semantics
   actually change shape.
2. `every_committed_sidecar_id_is_a_qualified_component_element_pair`
   — every non-empty committed id matches
   `^[A-Z][A-Za-z0-9]*::[a-z][a-z0-9-]*$` (the rule-2 minting shape:
   CamelCase component, kebab element, `::` join; 163/163 at
   3b94713b5, 164/164 re-measured at 6f22b7743). This pins the
   mint's SHAPE; a Slint bump that changed the
   qualified-id convention (the pin discipline's bump runbook,
   docs/testing_strategy.org:274-278) reddens here loudly instead of
   silently invalidating the documented rule.

**Prompt 2 (implementation) — paste-ready:**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the atlas
sidecar id-minting-rule chunk (#2284), branch
docs/atlas-sidecar-id-minting-rule-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-atlas-sidecar-id-minting-rule-2026-12-23
(your shell resets cwd every command — start every command with
`cd <worktree> &&`; check `git rev-parse --abbrev-ref HEAD` and
`git status --short` first). Read /var/tmp/tbdisp-verify/AGENT-RULES.md
(binding), then your stage digest
.artifacts/templates/stage-digests/implementer.md, then AGENTS.md and
docs/testing_strategy.org §7, then the plan
.artifacts/plans/2026-12-23-atlas-sidecar-id-minting-rule-plan.md
(§The rule is normative; the dispatcher's ruling on §Needs a ruling is
recorded on issue #2284 — follow the recorded option).

Long-command discipline (verbatim): the coverage trio never runs in a
subagent; your gate is the pre-commit hooks plus
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(flock-safe; background + poll with useful work between polls if
needed; commit all landed work BEFORE any wait; flock deferral #879 —
never block on a held lock, report "gate deferred: lock held by
<holder>" and end the stage). Every cargo invocation routes through
`scripts/memory-gate.sh`; the full suite keeps
`scripts/run-quality-gates.sh`; never bare cargo, never the coverage
trio, never `cargo mutants` (operator ruling 2026-12-16). Because this
chunk touches the UI crate: also run
`scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`.
No push, no PR — shipping is stage 3's last task. Out-of-scope
findings become `backlog:` issues immediately (AGENTS §7 standing
authorization); list the numbers in your report.

Implement exactly per the plan:
1. Re-verify every `file:line` anchor in the plan's §The rule against
   this branch's tree (line numbers may have drifted from 3b94713b5);
   re-run the two corpus measurements with `python3 -I` (duplicate
   rect bits: expect 0/68; id-shape regex: expect 163/163) and quote
   the totals in your report.
2. Write the docs/testing_strategy.org §7 sub-section "The layout
   atlas sidecars and the id-minting rule (#2284)" — rules 1-5 with
   the anchors, the three issue observations as worked examples, the
   slint-1.18.1 version-bound note, and the planner recipe ("to
   predict whether a new named instance rows in a given cell: mounted
   and clip-visible in that cell's staged state → carries an id
   DeclaringComponent::name or an accessible-label → settles at a rect
   no earlier-walked element occupies → row; otherwise no row").
   Org-mode style: match §7's existing tone and wrapped-paragraph
   shape.
3. Add the atlas_dump.rs module-doc cross-reference (doc comments
   only — zero code change; the file's behavior must be untouched).
4. Add the two census tests to
   crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs exactly
   per the plan's census specs: TDD — write the tests first, run them
   through `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test atlas_suites <test-name>` (RED not expected: both are
   GREEN-by-construction characterization pins of corpus invariants;
   if either is RED, STOP — a red census means the rule or the corpus
   moved, re-derive before touching anything). No text assertions;
   assert structure. No golden file changes.
5. Commit: every commit standalone
   (`docs(ui-testing): ...` for the docs+doc-comment commit, 
   `test(atlas): ...` for the census commit — or one coherent commit
   if the hooks prefer; never duplicate subjects, no WIP). Never
   `--no-verify`.
6. Run both gates (workspace + UI-crate suite) and make them green.

Report: per-gate results, the re-measured corpus totals, any anchor
drift you corrected, any deviation and why.
```

**Prompt 3 (review) — paste-ready:**

```text
You are the stage-3 REVIEW agent for chunk 1 of the atlas sidecar
id-minting-rule chunk (#2284), branch
docs/atlas-sidecar-id-minting-rule-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-atlas-sidecar-id-minting-rule-2026-12-23.
Read /var/tmp/tbdisp-verify/AGENT-RULES.md (binding), your stage
digest .artifacts/templates/stage-digests/reviewer.md, AGENTS.md, and
the plan .artifacts/plans/2026-12-23-atlas-sidecar-id-minting-rule-plan.md.
The evidence & artefact mandate applies to you: every factual claim in
the new docs section carries a file:line anchor re-verified against
the merged tree; the corpus numbers state the commit measured at; the
PR diff is exactly the chunk's artefacts; out-of-scope ideas go to the
backlog, not the report.

Begin by rebasing onto main: `git fetch origin --prune`, rebase the
branch onto origin/main (drop already-merged duplicates; resolve only
real conflicts), push `--force-with-lease` if history rewrote. Then
review the full branch diff versus the post-rebase base.

Functional focus (this chunk's specific traps):
- ZERO golden movement is the chunk's hardest invariant: verify
  `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens`
  is empty and no `.slint` file changed. A golden diff here is a
  BLOCKER (the doc must never drift the corpus it documents).
- atlas_dump.rs must carry doc-comment-only changes: diff the code
  between `render_sidecar`/`dump_sorted`/`mint_row` bodies against
  origin/main and confirm byte-identical behaviour (any code change
  is a BLOCKER — the chunk documents, it does not change, the dump).
- The census tests must NOT weaken: no loosened regex, no
  float-equality instead of to_bits(), no "skip files that fail"
  tolerance, no ceiling assertions. A test that tolerates a violation
  is worse than no test.
- The doc's rules must match the plan's §The rule (numbers, anchors,
  examples) — a paraphrase that drops an anchor or softens a condition
  (e.g. omitting "clip-intersection, not the visible property") is a
  finding.
- The docs section is normative for future golden-ledger sections:
  check a reader who never saw this plan can apply the five rules to
  predict a row without running the harness.

Re-run the gates yourself: the pre-commit hooks run on your commits;
`scripts/run-quality-gates.sh cargo nextest run --workspace` and
`scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`
(per the long-command discipline: background + poll, commit landed
work first, flock deferral over blocking). Any failure is a finding.
Fix every finding on the branch (amend/reword — no duplicate-subject
fixups).

Ship: push the branch, open the PR to main with `gh` (body: Closes
#2284; the rule's five sentences quoted so the issue's readers see the
verdict; note the zero-golden-movement fact explicitly so the
dispatcher skips render review), report the URL. Do NOT watch CI —
the dispatcher owns checks, teardown
(`git -C /home/viktoria/src/taskboard worktree remove --force
../taskboard-WT-docs-atlas-sidecar-id-minting-rule-2026-12-23`,
confirmed via `git worktree list`), and at-merge issue closures.
Never merge; never touch main.
```

## 3. Needs a ruling

Does a user see it: **no** — harness documentation and harness tests
only; nothing in the app's UI, workflow, or binaries changes. Per the
operator's standing authorisation (2026-12-23, internal-only chunks),
the dispatcher may take the recommended option and record it on the
issue.

1. **Documentation only** — the testing_strategy.org §7 sub-section +
   atlas_dump.rs doc cross-ref (2 files, one coherent edit). The rule
   is documented but unpinned: a future Slint bump or dumper change
   could silently invalidate it, and the next golden-ledger author
   would rediscover the drift by a failed capture. Compressed run
   eligible (docs/agent_dispatch.org §7: ≤4 files, docs-only).
2. **Documentation + corpus census (RECOMMENDED)** — option 1 plus the
   two harness_selftest.rs census tests (4 files total, still one
   coherent edit set). The rule becomes bite-proof: reverting
   `dedupe_instances`' first-wins or the backend's visibility skip
   re-reddens `no_committed_sidecar_carries_duplicate_rect_bits`, and
   a Slint bump that changes the qualified-id convention reddens
   `every_committed_sidecar_id_is_a_qualified_component_element_pair`
   — the census doubles as the Slint-upgrade tripwire for the rule,
   the same role `tests/pin_guard.rs` plays for the version pins.
   Zero golden movement either way. Full protocol (test code added;
   docs/agent_dispatch.org §7 reserves compressed runs for docs-only
   chunks). Not held for render review.
3. **Documentation + census + probe mechanism pin** — option 2 plus a
   `slint!`-fixture test asserting "a named instance of kind X mints a
   row, of kind Y does not" on a synthetic cell (mount/visibility,
   DeclaringComponent::name, coincidence collapse, anonymous drop —
   the rule 5 winner-selection question becomes directly observable).
   Rejected for THIS chunk: the fixture probe is new test surface in
   a different tier (the slint!-macro probe homes), pushing an
   effort:low chunk into design decisions the issue never asked for;
   filed as the follow-up if the operator wants the winner-selection
   question pinned — backlog issue #2299 (filed by stage 1).

**Recommendation: option 2.** The issue's whole point is that
golden-ledger expectations "cannot be stated without a test run"; the
corpus census is that test run, committed once, forever green unless
the rule actually moves. Option 1 alone leaves the doc unverified
exactly the way the four prior plans' "to be measured at stage 2"
notes arose.

## 4. Merge class & completion bookkeeping

- **Merge class: on green.** No golden movement, so no render-review
  hold; no keyboard interaction changes. The dispatcher merges when
  the PR's required checks are green and `mergeStateStatus` is CLEAN.
- Completion bookkeeping: the PR closes #2284 (Closes #2284 in the
  body). The follow-up probe-pin idea is filed as its own `backlog:`
  issue by stage 1 (see the stage-1 report for the number) and is
  deliberately NOT dispatched here.
- What opens next: future golden-ledger plan sections cite
  `docs/testing_strategy.org` §7's new sub-section instead of writing
  "to be measured at stage 2" for sidecar population questions.
