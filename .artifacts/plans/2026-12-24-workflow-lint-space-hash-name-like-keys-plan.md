# Plan — The workflow lint's space-hash rule covers the remaining name-like keys (#2324) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-24
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for ONE chunk: widening the `name-space-hash`
  rule in `scripts/check-workflows.py` (the #2280 rule, landed as
  `33e53b3fb`) to the four name-like keys it currently walks past —
  workflow top-level `name:` and `run-name:`, and composite-action
  top-level `name:` and `description:` — plus the fixture suite that
  pins the widening. No code in this commit.
- **Origin**: issue #2324 (backlog, `ci`/`dx`/`p3`/`effort:low`/
  `scope:existing`) — "the space-hash name rule could also cover
  workflow top-level name/run-name and action name/description", filed
  from the #2280 planning stage. The rule as landed:
  `.artifacts/plans/2026-12-23-workflow-lint-step-name-space-hash-plan.md`
  (merged as PR #2329, `main` commit `33e53b3fb`); its §2 premises and
  §3 contract are the base this plan widens. Sibling chunk in flight:
  #2323 (self-test fixture coverage, lands FIRST — §1 and §2 premise 7).
- **Status**: **READY** — dispatchable once the dispatcher resolves R1
  (below) under the 2026-12-23 standing authorization (internal-only
  chunk: CI lint only, nothing a user of the app can see) AND the
  dispatcher has rebased this lane onto an `origin/main` that contains
  #2323's merged commit (the shared-lines contract, §1). Nothing else
  gates; no other chunk is dispatched here.

## Needs a ruling

**R1 — scope policy: which keys enter the rule, and under which
violation code?** The issue names four keys (workflow top-level
`name:` + `run-name:`, action top-level `name:` + `description:`) and
poses the code question itself ("should the widened keys share the
existing `name-space-hash` code or get their own"). The measured facts
(premises 3–5): the repo's own tree carries ZERO violating shapes
today, the three action descriptions are block scalars (the scan skips
them by construction), the eight workflow names are short plain
labels, and `run-name:` is unused in the tree. Nothing existing changes
verdict under any option.

1. **All four keys, shared code `name-space-hash` (RECOMMENDED)** —
   the rule's candidates gain the four top-level keys; violations keep
   the existing code. Grounds: the hazard is byte-identical for every
   name-like scalar (a plain ` #` starts a YAML comment; the parsed
   value silently loses its tail — premise 5's truncation-harm table);
   the scan function is key-agnostic (`scripts/check-workflows.py:501-525`)
   so the widening is purely the candidate walk (~6 lines); #2280's own
   precedent put job names under the same code as step names for
   exactly this reason (dispatcher ruling 24 on #2280); the violation
   detail already carries the key (the location prefix — §3), so a
   second code adds no triage granularity; and a future relaxation
   would live in the walk (which keys yield), not in the code string.
2. **All four keys, new code** (e.g. `name-like-space-hash`) —
   rejected: forks the code inventory (29 → 30 codes) and doubles the
   fixture burden for one behavior; the location prefix distinguishes
   the keys already; #2323's steady state (every code fixture-asserted)
   is preserved under either choice, so the only cost is the new code.
3. **Narrow widening** (workflow `name:` + action `name:` only; leave
   `run-name:`/`description:` out) — rejected: leaves two of the four
   name-like keys unguarded while the scan is already key-agnostic;
   the issue's caveat (prose keys invite idiomatic trailing comments)
   costs nothing today (premise 3: zero plain-scalar prose values in
   the tree; premise 4: the house idiom for prose-with-hash-references
   is the block scalar, which the scan skips), and a truncated
   `run-name:` (the run title) or `description:` (the action's
   user-facing description) is the same silent-wrong-string class as a
   truncated name.

**Does a user see anything?** No — CI lint only (a PR's required
workflow-lint step may reject a workflow file; no app surface changes).

*The dispatcher takes option 1 (recommended) and records it on #2324
before dispatching stage 2, or answers option 2/3; stage 2 implements
exactly the recorded answer and quotes it in its report.*

## 1. Chunk & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #2324 + §2–§6 here (widening the landed #2280 rule) | `ci/workflow-lint-space-hash-name-like-keys-2026-12-24` (exists, cut from fetched `origin/main` = `ae0035efd`) | `scripts/check-workflows.py`: the candidate walk gains the four top-level keys (`_name_candidates` + docstrings + module-docstring bullet), one fixture suite `16-top-level-name-like-space-hash`, the suite-count literal; `.github/workflows/ci.yml`: one comment line. Explicit non-goals: `_scan_name_scalar` byte-untouched; no new violation code; no ci.yml run-block change; no computed suite count (#2340); no input/output-description coverage (#2342). | no UX plan in origin — CI-only, no user-visible surface | S |

**Dependency graph & ordering — #2323 lands FIRST.** The sibling
chunk #2323 (its plan:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-self-test-uncovered-codes-2026-12-24/.artifacts/plans/2026-12-24-workflow-lint-self-test-uncovered-codes-plan.md`,
read-only) adds fixture suites 11–15 to `_self_test` and bumps the
suite-count literal 10 → 15. This chunk stacks after it:

- **Shared lines (the complete list)**: (a) the suite-count literal —
  base position `scripts/check-workflows.py:1027`
  (`print("check-workflows self-test: ALL PASS (10 fixture suites)")`);
  #2323 bumps it to 15, this chunk to 16; (b) the `_self_test` tail
  region — #2323 inserts suites 11–15 after suite 10 (base lines
  953–1021), this chunk inserts suite 16 after the last of #2323's
  suites, immediately before the `if failures:` block at the
  `_self_test` tail (base lines 1023–1028). No other shared line:
  #2323 touches NOTHING outside `_self_test`, and this chunk's other
  edits (module docstring 30–33, `_name_candidates` 473–498,
  `_check_name_space_hash` docstring 528–538, ci.yml comment) sit
  entirely before `_self_test`.
- **Line stability**: because #2323's diff is confined to `_self_test`
  (everything after base line 953), this chunk's cited walk-region line
  numbers (454–558, call sites 567/640) are unchanged on the post-#2323
  base; the plan's base-position citations keep their numbers except
  inside `_self_test`, which this plan cites structurally.
- **Stage 2's entry gate**: stage 2 starts only from a base that
  already contains #2323's commit. Verification is behavioral, robust
  against rebase rewrites: `python3 -B
  scripts/check-workflows.py --self-test` must print
  `check-workflows self-test: ALL PASS (15 fixture suites)`. Anything
  else (10 = #2323 not merged; 16+ = already landed) is a STOP —
  report to the dispatcher.

**Dispatch mechanics**: one agent session per prompt, stage 2 → stage
3 (stage 1 is this plan, already landed). Stage prompts restate the
long-command discipline verbatim. The dispatcher verifies each stage's
landed state in the worktree before dispatching the next
(`docs/agent_dispatch.org` §3), owns the CI watch, the teardown, and
the at-merge closure of #2324. Worktree/doctor rules per AGENTS §8 and
`docs/agent_dispatch.org` §6 apply unchanged (branch names never
reused after landing; resume rounds take `<branch>-v2`; the dispatcher
runs a current copy of `scripts/worktree-doctor.sh` before recreating
a worktree).

## 2. Premises (measured 2026-12-24, `origin/main` @ `ae0035efd`; no cargo run — every fact by reading, `git grep`, or the pure-Python lint/PyYAML probes)

All `check-workflows.py` citations are at `ae0035efd` (= this
worktree's HEAD). Planner ran `python3 -B
scripts/check-workflows.py --self-test` →
`check-workflows self-test: ALL PASS (10 fixture suites)`, exit 0, and
`python3 -B scripts/check-workflows.py` →
`workflow lint: clean (8 workflow(s), 3 composite action(s))`, exit 0.

1. **The landed rule's shape (what this chunk widens).** The scan is
   key-agnostic: `_scan_name_scalar` (`scripts/check-workflows.py:501-525`)
   takes any compose `ScalarNode` + the raw lines; its skip-list is
   non-`ScalarNode` (510–511, aliases and containers), block styles
   `'|'`/`'>'` (512–513, content is literal), quoted styles (514–515,
   no comment can truncate), empty parsed values (516–517, `name:
   #hashtag` — nothing is being truncated); the scan then reads raw
   lines `start_mark.line .. end_mark.line` (first line from
   `start_mark.column`, continuation lines from column 0) and flags
   the first ` #` or a continuation-line leading `#` (518–524). The
   candidate walk `_name_candidates` (473–498) yields ONLY job names +
   step names (workflow branch 486–498; composite branch 481–485), and
   its docstring says so — lines 477–479: "Only step-level and
   job-level names are candidates: ``with:``/``env:`` keys and
   workflow/action top-level name-like keys are out of scope (#2324)."
   — the documented TODO this chunk resolves. The check
   `_check_name_space_hash` (528–558) composes the file (silent return
   on compose failure, 539–545), iterates candidates, and emits one
   `name-space-hash` violation per candidate with a hit
   (551–558; the code literal sits at 554). Call sites:
   `lint_workflow` line 567, `lint_action` line 640 — each behind its
   `_load_yaml_mapping` doc-None guard (564–566 / 637–639), so a file
   whose parse already failed reports `yaml-error`/`duplicate-key`
   only. `Violation.line` + `format()` (177–187) print
   `path:line [code]: detail`.
2. **The four keys are already accepted schema keys.**
   `WORKFLOW_TOP_LEVEL_KEYS` (56–68) contains `name` (58) and
   `run-name` (59); `ACTION_TOP_LEVEL_KEYS` (149–159) contains `name`
   (151) and `description` (153). The structural checks accept them
   today; the widened walk reads the root mapping through the same
   `_mapping_value_node` helper (454–461) — no new parse machinery,
   no new dependency (compose uses the already-imported `yaml`, line 52).
3. **Zero current trips — the widened rule would reject nothing in
   this repository today.** Probe (2026-12-24, `python3 -I -c`
   PyYAML compose over all 11 files, applying the exact
   `_scan_name_scalar` semantics to every root-level
   `name`/`run-name`/`description` node): **0 hits over 14 nodes**.
   Shapes, per file: the 8 workflow top-level `name:` values are
   single-line PLAIN short labels — `Benchmark` (benchmark.yml:1),
   `CI` (ci.yml:1), `Kani` (kani.yml:1), `Lane Watch`
   (lane-watch.yml:1), `Miri` (miri.yml:1), `Mutation Testing`
   (mutation-testing.yml:1), `Nextcloud Integration`
   (nextcloud-integration.yml:1), `Release` (release.yml:1); the 3
   action top-level `name:` values are single-line QUOTED —
   install-apt-packages/action.yml:1, install-build-deps/action.yml:1,
   setup-rust/action.yml:1; the 3 action `description:` values are
   multi-line BLOCK scalars (`>-`, style `'>'`, spanning lines 2–21,
   2–17, 2–11 respectively). `run-name:` appears NOWHERE in the tree
   (`git grep -n 'run-name' -- .github` has exactly one hit: the
   key-set literal, check-workflows.py:59). Multi-line and quoted
   forms were covered: the probe walked compose nodes (so the
   multi-line descriptions were scanned end to end) and applied the
   style skip-list. **Consequence: no fix rides this chunk** — the
   tree needs nothing quoted or moved.
4. **The issue's prose caveat is already answered by the house
   idiom.** The one description carrying issue references is
   install-build-deps/action.yml:2–15 — `(#1536)` glued at line 3
   (legal even as a plain scalar: no space before the hash), ` #1671`
   at line 10 and ` #1671`/` #2227` at line 15 — legal ONLY because
   the block scalar is literal content; as a plain scalar those would
   both truncate the value and trip the rule. So the repo's
   established answer to "prose with hash references" is the block
   scalar, which the widened scan skips by construction; the other
   escapes (quoted scalar, comment moved above the key) are equally
   legal. No plain-scalar prose description exists in the tree
   (premise 3). The rule nonetheless still flags the idiomatic
   trailing-comment shape (`description: X # reason`) on a plain
   scalar — deliberate: intent is not machine-readable (#2245 was
   exactly a "comment" meant as value), and the cost is moving the
   comment above the key, a shape every key already accepts.
5. **False-positive edges carry over unchanged — mechanically.** The
   same `_scan_name_scalar` classifies every candidate regardless of
   which key yielded it, so #2280's probed edges (its plan §2 premise
   4: a ` #` inside a quoted scalar; ` #` at quoted start; glued
   `a#b`; `|`/`>` block scalars; trailing comment after a complete
   quoted value; empty value with an inline comment; next-line
   comments; aliased values — compose resolves an alias to the
   anchored node, PyYAML 6.0.3) apply to each new key with zero
   modification, and so do its two true-positive classes (a plain
   `${{ }}` expression containing ` #`; a ` #` on a continuation line
   of a multi-line plain scalar). Planner probe (2026-12-24) re-verified
   the four new fixture shapes end to end: quoted action `name:` with
   ` #` → ok; empty workflow `name:` with `#hashtag` → ok; block
   `description:` containing ` #1671` → ok; plain workflow
   `name:`/`run-name:` and action `description:` with ` #` → FLAG on
   the exact line of the first ` #`.
6. **Truncation harm per key (what the lost tail displays).** Workflow
   top-level `name:` = the workflow's title in the Actions run list;
   `run-name:` = the individual run's title (defaults to the commit
   subject; the natural home of `${{ }}` interpolation and issue
   references — e.g. a future `run-name: Deploy #123 fix` parses to
   `Deploy`); action `name:` = the action's display/marketplace name;
   action `description:` = the description rendered to the action's
   users. For all four, a plain ` #` means the value GitHub displays
   has silently lost its tail — the #2245 class this rule family
   exists for. Non-goals stay out: `with:`/`env:` values, action
   `author:`/`branding:`, and the input/output description keys (filed
   as backlog #2342, not this chunk).
7. **Ordering & shared lines with #2323** (details in §1): #2323 adds
   suites 11–15 + bumps the count literal 10 → 15 and touches nothing
   outside `_self_test`; this chunk re-bases on it (suite 16 after its
   suite 15; literal 15 → 16) and verifies the base behaviorally (the
   self-test printing `ALL PASS (15 fixture suites)`). #2323's suites
   leave the widened rule untouched: their fixtures' root-level
   name-like values are all clean short labels (`name: NoJobs`,
   `name: Setup`, …), so no expectation of #2323's suites changes
   under the widened walk, and suite 10's four files
   (953–1021) likewise carry clean root `name:`/`description:` values
   — no existing expectation churns.
8. **Chunk class**: code (a Python walk widening + fixtures) → the
   full three-stage protocol (`docs/agent_dispatch.org` §7: "Feature
   chunks (any code) always get the full protocol"; compression is
   reserved for tiny docs-only chunks). Size S: ~6 changed/added lines
   in the walk + 2 docstrings + the module-docstring bullet + one
   ci.yml comment line + one ~75-line fixture suite + the count
   literal. Stage 3 carries real verification value (the bite matrix
   and the no-massaged-expectations check, §6).
9. **Already filed, do not re-file**: #2323 (fixture coverage; the
   sibling chunk), #2340 (the hand-maintained suite count should be
   computed — why this chunk must remember the 15 → 16 bump), #2342
   (input/output `description:` coverage — filed from THIS planning
   stage, 2026-12-24; deliberately not dispatched here).
10. **Upstream drift since the lane was cut (measured at stage 1's
    commit)**: `origin/main` moved from `ae0035efd` to `3f29ad33a`
    (#2331's plan commit `aae5b997b` + its landing `3f29ad33a`). The
    only premise file touched is `.github/workflows/ci.yml` — the
    Shellcheck step's comment (diff `ae0035efd..origin/main`: 8+/4−,
    step at ~149–164); the "Workflow & Composite-Action Lint" step is
    byte-identical, its #2280 bullet merely shifted (base :182 →
    ~:187 on `origin/main`). No conflict with this chunk's §4 ci.yml
    edit (different comment block); stage 3's rebase resolves only
    that context shift. `scripts/check-workflows.py` and
    `.github/actions/` are untouched upstream — every §2 citation
    stands.

## 3. The widened rule's contract (§2 premises are binding; do not re-derive)

One widened walk, one violation code, zero new codes.

- **Scope (per R1's recorded answer — option 1)**: the candidate walk
  gains, in BOTH branches of `_name_candidates` (473–498):
  - workflow branch (`composite=False`): the root mapping's `name:`
    and `run-name:` value nodes, before the jobs walk (order within
    the generator is free — the self-test harness compares
    `Counter((path, code))`, order-insensitive);
  - composite branch (`composite=True`): the root mapping's `name:`
    and `description:` value nodes, before the runs walk.
  Each yielded with the house location = the key name itself
  (`name` / `run-name` / `description`). Nothing else joins: not
  `with:`/`env:` values, not `author:`/`branding:`/`inputs:`/`outputs:`,
  not job-level additions beyond #2280's ruling (job `name:` already
  yielded at 493–495), not the nested input/output descriptions
  (#2342).
- **Detection**: unchanged. The same `_scan_name_scalar` (501–525)
  classifies every candidate; **that function stays byte-untouched**
  — the widening is only the candidate set.
- **Code**: shared `name-space-hash` (no new emission site; the
  literal at 554 is the only emitter).
- **Violations**: one per candidate with a hit (the first ` #`),
  `Violation.line` set as today; a violation reads e.g.
  `wf.yml:2 [name-space-hash]: run-name: ' #' truncates name 'Deploy (probe +'
  (raw: 'Deploy (probe + #1671 retry)')` — the key is the location
  prefix, so triage granularity needs no second code.
- **Docstrings moved with the code** (comments state constraints):
  `_name_candidates`' out-of-scope sentence (477–479) is replaced —
  the four keys are now candidates; `with:`/`env:` and the nested
  input/output descriptions remain out of scope (#2342);
  `_check_name_space_hash`'s docstring (531–538) and the
  module-docstring bullet (30–33) gain the four keys + `#2324`.
- **Compose failures**: silent return (539–545) — unchanged
  (`yaml-error`/`duplicate-key` already reported the file).

## 4. The whole allowed diff

1. `scripts/check-workflows.py`:
   - the module docstring's #2280 bullet (30–33) now names the four
     keys + `#2324`;
   - `_name_candidates` (473–498) + its docstring: the four top-level
     yields (§3);
   - `_check_name_space_hash` docstring (531–538): the four keys +
     `#2324`;
   - `_self_test`: ONE new suite `16-top-level-name-like-space-hash`
     (§5), inserted after #2323's suite 15, immediately before the
     `if failures:` block; the count literal (base :1027, post-#2323
     "15") → `ALL PASS (16 fixture suites)`;
   - **NOT touched**: `_scan_name_scalar` (501–525, byte-identical),
     `_check_name_space_hash`'s emission logic, every other rule, the
     loader, every pre-existing suite and expectation.
2. `.github/workflows/ci.yml`: comment-only — the lint step's comment
   (178–184; the #2280 bullet at 182) gains the widened keys, e.g.
   `# and a ' #' truncating a step/job/workflow-name/run-name value or`
   `# an action name/description (#2280, #2324).`. The `run:` block
   (185–187) stays byte-identical.
3. This plan file (already landed by stage 1).

**Non-goals**: no new violation code; no computed suite count
(backlog #2340); no input/output-description coverage (backlog #2342);
no ci.yml run-block or job-wiring change; no other lint rule touched;
no Rust byte anywhere (no Cargo.toml/lock/.rs change — the PR's
required Rust checks run on CI unchanged).

## 5. Named tests (self-test suite `16-top-level-name-like-space-hash`)

One new `run_case` in `_self_test`, four files (suite 10's granularity
— 4 files). Expected self-test line after this chunk:
`check-workflows self-test: ALL PASS (16 fixture suites)`. Expected
repo lint line (unchanged tree, premise 3):
`workflow lint: clean (8 workflow(s), 3 composite action(s))`. The
suite's comment cites #2324 and names the walk (the scan's skip-list
is pinned at step level by suite 10; this suite pins the WALK).

- `.github/workflows/top-name-space-hash.yml` — root `name:` and
  `run-name:` BOTH carry the #2245 shape
  (`name: Continuous Integration (probe + #1671 retry)`,
  `run-name: Deploy (probe + #1671 retry)`); `on: push`; one minimal
  valid job with a clean `run:` step. Expected:
  `(path, "name-space-hash")` **×2** — both new workflow-side keys
  flag positively.
- `.github/actions/top-name-space-hash-bad/action.yml` — root `name:`
  QUOTED with a ` #` (`'Setup (probe + #1671)'` — the skip-list
  negative for the action-side name) and root `description:` PLAIN
  with a ` #` (`Installs toolchains (probe + #1671 retry)` — the
  positive); one clean composite step (`name: Clean` / `shell: bash` /
  `run: echo hi`). Expected: `(path, "name-space-hash")` **×1**
  (description only — the quoted name proves the quoted skip carries
  to the new candidate set in the same file).
- `.github/actions/top-neg-desc-block/action.yml` — root `name:` clean
  plain (`Setup`); root `description:` a `>-` BLOCK scalar whose
  content carries ` #` references (the install-build-deps
  action.yml:2–15 idiom, premise 4); one clean composite step.
  Expected: **no violations** — the block-scalar skip carries to the
  prose key.
- `.github/workflows/top-neg-empty-name.yml` — root `name: #hashtag`
  (empty value + inline comment); `on: push`; one minimal valid job.
  Expected: **no violations** — the empty-value guard carries to the
  top level.

Exact `expected_codes` (stage 2 types these verbatim; the harness
compares `Counter((path, code))` exactly — `run_case`, 693–713):

```python
[
    (".github/workflows/top-name-space-hash.yml", "name-space-hash"),
    (".github/workflows/top-name-space-hash.yml", "name-space-hash"),
    (".github/actions/top-name-space-hash-bad/action.yml", "name-space-hash"),
]
```

All four fixture shapes were probe-verified against the post-widening
semantics (premise 5). Each new suite comment cites #2324.

## 6. Proof protocol (RED-first) and bite inventory

1. **RED** — on the post-#2323 base (the entry gate, §1): land ONLY
   the suite-16 fixture + the count literal bump (walk untouched); run
   `python3 -B scripts/check-workflows.py --self-test`; it must FAIL
   with e.g. `check-workflows self-test FAIL:
   16-top-level-name-like-space-hash: expected [(…, 'name-space-hash'),
   …], got []` — the positives file emits nothing because the walk
   does not scan top-level keys yet. Quote the run in the commit body.
2. **GREEN** — widen the walk per §3; `--self-test` prints
   `ALL PASS (16 fixture suites)`; `python3 -B
   scripts/check-workflows.py` is clean over the real tree (premise 3:
   0 trips). Quote both runs in the commit body.
3. **Bites** (after COMMITTING — each cycle renames/deletes one thing,
   runs the self-test, captures the FAIL, restores with
   `git checkout -- scripts/check-workflows.py`, confirming the next
   cycle starts from the committed state; nothing left behind — final
   `git status` clean, final diff == §4, final self-test ALL PASS):
   - **B1 (assertion bite)**: rename the emission literal
     `"name-space-hash"` (base :554) → `"name-space-hash-x"` → suites
     10 AND 16 FAIL (both assert the code) — proves suite 16 asserts
     the code through its own candidates.
   - **B2 (workflow-walk bite)**: delete the two top-level workflow
     yields (`name:` + `run-name:`) → suite 16 FAILs with the 2
     workflow tuples missing; suite 10 stays green — proves the
     widened workflow walk is load-bearing.
   - **B3 (action-walk bite)**: delete the two top-level action yields
     (`name:` + `description:`) → suite 16 FAILs with the action tuple
     missing; suite 10 stays green — proves the composite branch's
     widening is load-bearing.
   - **B4 (empty-value guard at top level)**: drop the empty-value
     skip (516–517) → `top-neg-empty-name.yml` gains a violation
     (suite 16 FAILs with an extra tuple; suite 10's negatives redden
     too) — proves the guard now pins at the top level as well.
   - **B5 (quoted skip at top level)**: drop the quoted-style skip
     (514–515) → `top-name-space-hash-bad/action.yml`'s quoted `name:`
     becomes a false violation (suite 16 FAILs with an extra tuple;
     suite 10's negatives redden too) — proves the skip-list pins
     across both key generations.

## 7. Gates (stage 2 re-runs; stage 3 re-runs after the rebase)

- `python3 -B scripts/check-workflows.py --self-test` →
  `check-workflows self-test: ALL PASS (16 fixture suites)`;
- `python3 -B scripts/check-workflows.py` →
  `workflow lint: clean (8 workflow(s), 3 composite action(s))`;
- pre-commit hooks on every commit, never `--no-verify`. The hook's
  clippy step **skips by design**: the staged diff carries no
  Rust-relevant path (`.py`/`.yml`/`.md` all fail the
  `\.rs$|Cargo\.(toml|lock)$|\.cargo/` grep,
  `scripts/commit-clippy-mode.sh:72-75`) and this lane's scheme-D
  target dir has never built, so the #2211 skip verdict applies
  (`scripts/commit-clippy-mode.sh:29-39` mode doc, `:119-125` the skip
  emission) — the hook's other steps (fmt, slint tokens, mockup
  tokens) still run;
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing; uniform gate spelling, mirrors #2280's and
  #2323's plans §7/§6);
- ShellCheck: **n/a** (no `.sh`/`.githooks` byte); `cargo deny check`:
  **n/a** (no `Cargo.toml`/`Cargo.lock` byte; the widening needs only
  the stdlib and the already-imported PyYAML — no new dependency, the
  lint job provisions python3-yaml as fallback, ci.yml:168–176);
- **the workspace suite is NOT run locally and no coverage trio runs**
  — this chunk has no Rust byte, so CI's Test Execution and Code
  Coverage jobs are the oracle. Rule relied on:
  `docs/agent_dispatch.org` §2 (the coverage trio never runs inside a
  subagent; CI's Code Coverage check is authoritative on the PR) plus
  the house precedent wording —
  `.artifacts/plans/2026-12-23-plan-regen-helper-citation-plan.md`
  §"Gates (a compressed chunk)" (lines 69–74): "The workspace suite is
  not run locally (no Rust byte); CI's Test Execution job is the
  oracle", and the #2280 plan §7 (same lane, also Python-only);
- **no `cargo mutants`** — mutations only in dedicated mutation work
  (operator ruling 2026-12-16, AGENTS §10);
- the PR's own `check` job re-runs the widened rule + self-test
  against the real tree — that green step is the live proof.

## 8. Merge class & completion bookkeeping

On green (CI configuration + Python lint only): stage 3 opens the PR;
the dispatcher watches checks, verifies `mergeStateStatus CLEAN`, tears
the worktree down, and closes #2324 at merge (`Closes #2324` in the PR
body — this chunk's own issue only). Related, untouched: #2323 (the
sibling chunk — by then merged), #2340 (computed suite count), #2342
(input/output descriptions). No backlog annotations move; no ADR, no
docs/architecture.org or README amendment (the lint is documented only
in its module docstring and the ci.yml step comment — both updated by
this chunk, §4). The dispatcher records R1's answer on #2324 before
dispatching stage 2.

## 9. Stage prompts

### Prompt 2 (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for the single chunk of the
workflow-lint space-hash widening dispatch (issue #2324), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-space-hash-name-like-keys-2026-12-24
(branch ci/workflow-lint-space-hash-name-like-keys-2026-12-24). Your
shell's cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in
/home/viktoria/src/taskboard (stale checkout, stale scripts). Read
first: .artifacts/templates/stage-digests/implementer.md, AGENTS.md,
docs/agent_dispatch.org (§2 long-command discipline, §6 worktree
hygiene, §7 chunk sizing), then the plan
.artifacts/plans/2026-12-24-workflow-lint-space-hash-name-like-keys-plan.md
— its premises (§2), contract (§3), allowed diff (§4), named tests
(§5), proof protocol (§6) and gates (§7) are normative. The dispatcher
resolved plan ruling R1 to: <QUOTE THE DISPATCHER'S RECORD>. Implement
exactly that.

ORDERING GATE (do this FIRST): the base must already contain #2323's
merged commit (its plan:
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-self-test-uncovered-codes-2026-12-24/.artifacts/plans/2026-12-24-workflow-lint-self-test-uncovered-codes-plan.md
— read-only; never edit that worktree). Verify behaviorally: run
python3 -B scripts/check-workflows.py --self-test
— it must print exactly "check-workflows self-test: ALL PASS (15
fixture suites)". If it prints anything else (10 = #2323 not merged;
16+ = this chunk already landed), STOP and report to the dispatcher —
do not rebase, do not improvise.

Long-command discipline (verbatim, binding): a subagent is killed after
~600s without observable activity. The coverage trio NEVER runs inside
a subagent (CI's Code Coverage job is the oracle). Any command expected
over ~5 minutes runs backgrounded with short interleaved polls, and all
landed work is committed BEFORE any wait. When
scripts/run-quality-gates.sh's flock is contended and no other useful
work remains, never block: commit, report "gate deferred: lock held by
<holder>", end the stage. Every cargo invocation routes through
scripts/memory-gate.sh (this chunk needs only the §7 preflight
spelling). Never --no-verify. Never cargo mutants. No tokio sleeps
anywhere (no Rust changes at all here).

Work TDD, in this order:
1. git rev-parse --abbrev-ref HEAD && git status --short (expect the
   branch and a clean tree carrying the stage-1 plan commit), then the
   ORDERING GATE above.
2. RED: add ONLY the self-test suite 16-top-level-name-like-space-hash
   per plan §5 (four files, expected_codes verbatim) and bump the
   suite-count literal to "ALL PASS (16 fixture suites)". Touch NOTHING
   else. Run python3 -B scripts/check-workflows.py --self-test and
   capture the FAIL naming 16-top-level-name-like-space-hash with
   got [] — that is the RED evidence.
3. GREEN: widen the walk exactly per plan §3 — the four top-level
   yields in _name_candidates (both branches), its docstring, the
   _check_name_space_hash docstring, the module-docstring bullet.
   _scan_name_scalar stays BYTE-UNTOUCHED (the skip-list is shared;
   plan §3). Do not add a new violation code; do not special-case
   anything (a plain ${{ }} expression containing ' #' IS truncated —
   it must flag, plan §2 premise 5). Re-run --self-test (expect
   "ALL PASS (16 fixture suites)") and python3 -B
   scripts/check-workflows.py (expect clean, 8 workflows + 3 actions)
   — that is the GREEN evidence.
4. The ci.yml comment line per plan §4 item 2 (comment-only; run block
   byte-identical).
5. Gates per plan §7: the two Python commands above plus
   scripts/memory-gate.sh --preflight cargo fmt --all -- --check. The
   commit stages no Rust-relevant path, so the pre-commit hook's
   clippy step skips per #2211 (scripts/commit-clippy-mode.sh:72-75,
   :119-125) — never bypass it.
6. Commit as ONE standalone commit (rebase-merge hygiene):
   ci(lint): the workflow lint's space-hash rule covers the workflow name/run-name and action name/description (#2324)
   with a body quoting the RED run and the GREEN runs plus the bite
   inventory (plan §6). Amending beats follow-ups.
7. BITE MATRIX (after the commit, per plan §6 item 3): five cycles,
   each = rename/delete ONE thing, run the self-test, capture the FAIL
   line(s), restore with git checkout -- scripts/check-workflows.py
   (safe: everything precious is committed):
   B1 rename the emission literal "name-space-hash" at its emission
      site to "name-space-hash-x" (suites 10 AND 16 fail);
   B2 delete the two top-level workflow yields (suite 16 fails, 10
      green);
   B3 delete the two top-level action yields (suite 16 fails, 10
      green);
   B4 drop the empty-value skip (suite 16 gains a tuple in
      top-neg-empty-name.yml; suite 10's negatives fail too);
   B5 drop the quoted-style skip (suite 16 gains a tuple for the
      quoted action name; suite 10's negatives fail too).
   Verify after the last cycle: git status clean, git diff
   origin/main..HEAD == plan §4, self-test ALL PASS again.
8. No push, no PR — shipping is stage 3's job. Backlog duty: any
   out-of-scope finding becomes a backlog: issue or a comment on an
   existing one (search first with gh issue list --search), report the
   numbers. Known and already filed — do not re-file: #2323, #2340,
   #2342.

Report: the R1 answer you implemented, the ordering-gate output, RED
output, GREEN output, the five bite FAIL lines, gate results, the
exact diff shape vs plan §4, any deviation with its reason. Your last
message before stopping IS the evidence handoff for stage 3.
```

### Prompt 3 (review + ship) — paste-ready

```text
You are the stage-3 REVIEW agent for the single chunk of the
workflow-lint space-hash widening dispatch (issue #2324), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-space-hash-name-like-keys-2026-12-24
(branch ci/workflow-lint-space-hash-name-like-keys-2026-12-24). Your
shell's cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in
/home/viktoria/src/taskboard. Read first:
.artifacts/templates/stage-digests/reviewer.md, AGENTS.md,
docs/agent_dispatch.org, the plan
.artifacts/plans/2026-12-24-workflow-lint-space-hash-name-like-keys-plan.md
(§2 premises, §3 contract, §4 allowed diff, §5 named tests, §6 proof
protocol + bites, §7 gates), and stage 2's evidence handoff (quoted in
the dispatcher's message to you) — do not re-run what it proves unless
you doubt a specific result; then name the doubt and re-run that one
thing.

Long-command discipline (verbatim, binding): the coverage trio never
runs inside a subagent; any command expected over ~5 minutes runs
backgrounded with landed work committed first; never block on a
contended flock — report "gate deferred" and end the stage; every
cargo invocation routes through scripts/memory-gate.sh (only the §7
preflight spelling applies here); never --no-verify; never cargo
mutants. Your scope ENDS at PR-open: you do NOT watch CI, do NOT tear
the worktree down, do NOT touch main — the dispatcher owns
checks-watch, mergeStateStatus CLEAN, teardown, and the #2324 closure.

Work in this order:
1. git fetch origin --prune, then rebase the branch onto origin/main
   (AGENTS §8 rebase dance; drop already-merged duplicates — #2323's
   commit is expected in the new base — resolve only real conflicts;
   the sequencer replays skip the pre-commit hook — re-run the
   hook-equivalent gates at the rewritten tip:
   scripts/memory-gate.sh --preflight cargo fmt --all -- --check and
   the plan §7 Python gates). If history rewrote, push
   --force-with-lease.
2. Review the full branch diff (git diff origin/main...HEAD after the
   rebase) against the plan: the diff is EXACTLY plan §4
   (check-workflows.py: the docstring bullet, the four yields +
   docstrings, suite 16, the count literal 16; ci.yml: one comment
   line; the plan file); _scan_name_scalar byte-untouched (git diff
   must show no hunk touching lines 501-525's function body); no new
   violation code (the only emitter stays the literal at the
   _check_name_space_hash emission); no existing suite or expectation
   weakened or edited; the ci.yml change is comment-only (run block
   byte-identical); no text assertions beyond the harness's existing
   (path, code) Counter comparison; no Rust byte anywhere.
3. Chunk-specific traps (from plan §2): a re-derivation that edits
   _scan_name_scalar instead of the walk (the widening is ONLY the
   candidate set — the scan is key-agnostic and shared); yields added
   to the WRONG branch (run-name: must be workflow-only, description:
   composite-only — ACTION_TOP_LEVEL_KEYS has no run-name,
   WORKFLOW_TOP_LEVEL_KEYS has no description); a location prefix that
   is not the bare key name (the detail reads "run-name: ' #'
   truncates ..."); suite 16's expectations massaged to fit observed
   output (they equal plan §5's list verbatim — a mismatch is a
   finding about the walk, resolved by fixing the CODE, never the
   expectation); scope creep into with:/env:/author:/branding: or the
   nested input/output descriptions (#2342 owns those).
4. Verify the bite evidence: stage 2's five FAIL lines match plan §6's
   B1-B5 (B2 and B3 must leave suite 10 green — that is what proves
   the NEW candidates bite rather than the old ones); the committed
   tree contains no -x literal and no deleted-yield remnant (git grep
   -- '-x"' and read the final diff). Spot-verify one bite yourself if
   any doubt.
5. Re-run the §7 gates; any failure is a finding — fix on the branch
   (amend the single commit; no duplicate-subject fixups), re-quote
   evidence.
6. Ship: push the branch, open the PR to main with gh. PR body:
   summary, the RED/GREEN evidence block (stage 2's, verified), the
   five bites, "Closes #2324" (this chunk's own issue ONLY — name
   #2323/#2340/#2342 as related, untouched by this PR), and a pointer
   to the plan path.
7. Report: verdict, findings (functional + code-quality mandate
   below), what you fixed, PR URL, pushed sha. Do not wait for checks;
   do not remove the worktree.

Code-quality mandate (applies to you): beyond functional review,
evaluate (a) code quality: naming, comment discipline (comments state
constraints, not narration), idiomatic use of the existing PyYAML
compose idiom (_mapping_value_node reuse, no new parse machinery), no
dead code or speculative generality, test quality per AGENTS §5
(structural facts, not text assertions — the harness asserts (path,
code) counters only); (b) the Single Responsibility Principle: the
lint's rules stay small, typed, independently fixture-backed — a walk
that reaches beyond the four keys of plan §3's scope (with:/env:
values, nested input/output descriptions, author:/branding:) is an SRP
violation; (c) a single level of abstraction per function body: the
walk yields candidates, the scan classifies one scalar, the check
emits violations — never mixed. Findings are fixed on the branch like
any other finding.
```

## 10. Deliberately not dispatched here

- Composite-action input/output `description:` coverage — backlog
  #2342 (filed from this planning stage, 2026-12-24).
- The computed self-test suite count — backlog #2340.
- The self-test fixture coverage for the 16 pre-existing uncovered
  codes — the sibling chunk #2323 (lands first; §1).
- Any restructuring of the lint's other rules, and any `with:`/`env:`/
  `author:`/`branding:` name-like scanning — no issue filed (scope
  boundaries of the #2280/#2324 rulings, not discovered defects; the
  same hazard there has no observed incident and no prose idiom
  pressure).
