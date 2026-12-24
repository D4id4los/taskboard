# Plan — The workflow lint's space-hash rule covers composite-action input and output descriptions (#2342) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-24
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for ONE chunk: widening the `name-space-hash`
  candidate walk in `scripts/check-workflows.py` to descend a composite
  action's `inputs:`/`outputs:` mappings and yield the nested
  `inputs.<id>.description` / `outputs.<id>.description` values, plus the
  fixture suite that pins the widening. The scan function stays
  byte-untouched; no new violation code. No code in this commit.
- **Origin**: issue #2342 (backlog, `ci`/`dx`/`p3`/`effort:low`/
  `scope:existing`) — "the space-hash name rule could also cover
  composite-action input/output descriptions", filed from the #2324
  planning stage. The rule as widened by #2324 (landed on `main` as
  `cbdd2f566`, PR #2343; its plan:
  `.artifacts/plans/2026-12-24-workflow-lint-space-hash-name-like-keys-plan.md`)
  is the base this chunk extends one level deeper. Sibling chunk in
  flight: #2340 (a computed self-test suite count; its plan is not on
  `main` yet — §1 spells both orders).
- **Status**: **READY** — dispatchable once the dispatcher records R1
  (below) on #2342 under the 2026-12-23 standing authorization
  (internal-only chunk: CI lint only, nothing a user of the app can
  see). Nothing else gates; no other chunk is dispatched here. The
  worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-space-hash-action-io-descriptions-2026-12-24`
  (branch `ci/workflow-lint-space-hash-action-io-descriptions-2026-12-24`,
  cut from fetched `origin/main` = `cbdd2f566`) already exists; stage 2
  continues in it.

## Needs a ruling

**R1 — scope policy: which keys enter the rule, and under which
violation code?** First, the question the dispatcher posed: **the
#2324 ruling already decides the POLICY but not the SCOPE.** The
ruling (recorded by the dispatcher on #2324, comment 8016546353, under
the 2026-12-23 standing authorization) took option 1 there — all four
remaining name-like keys under the existing `name-space-hash` code —
on four grounds that are key-set-independent: (1) the hazard is
byte-identical for every name-like scalar (a plain ` #` starts a YAML
comment; the parsed value silently loses its tail); (2) the scan is
key-agnostic, so the widening is the candidate walk alone;
(3) #2280's own ruling put job names under the same code as step
names; (4) the violation's location prefix already names the key, so a
second code adds no triage granularity. Every ground applies one level
deeper unchanged. But the ruling's scope enumerated exactly the four
top-level keys and explicitly left the nested input/output descriptions
out, filed as #2342 — the landed `_name_candidates` docstring still
says so (`scripts/check-workflows.py:482-484`) — so the extension is an
application of the recorded policy to the key set #2342 names, not an
already-ruled case. The dispatcher records the answer on #2342 before
dispatching stage 2.

1. **Composite `inputs:`/`outputs:` descent, shared code
   `name-space-hash` (RECOMMENDED)** — the composite branch of the
   candidate walk descends into `inputs:`/`outputs:` mappings
   (isinstance-guarded, skipping non-mapping entries) and yields
   `inputs.<id>.description` / `outputs.<id>.description`; violations
   keep the existing code; `_scan_name_scalar` stays byte-untouched.
   This is #2342's own suggested shape. Grounds: the hazard is
   byte-identical for the nested descriptions — they are exactly what
   GitHub renders to the action's users (the picker and the generated
   README), and the probe (premise 8) shows a plain description losing
   its tail before any rule reads it; the scan is key-agnostic
   (`scripts/check-workflows.py:509-533`), so the widening is purely
   the walk (~10 lines); the dotted location prefix
   `inputs.<id>.description` is MORE specific than the top-level
   `description:` prefix #2324 kept under the same code, so a second
   code adds no triage granularity; #2323's steady state (every code
   fixture-asserted) is preserved — no new code, and suite 17 asserts
   the existing code at the nested level; the repository's own tree
   carries ZERO violating shapes (premise 4), so no fix rides the
   chunk; and the descent is composite-branch-only because root-level
   `inputs:`/`outputs:` are composite-only schema keys (premise 3).
2. **Same coverage, new code** (e.g. `description-space-hash`) —
   rejected: forks the code inventory for one behavior; the #2324
   ruling rejected the same fork for the four top-level keys on
   exactly these grounds; the dotted location prefix carries the
   granularity; a new code would also add a fixture-burden row to the
   #2323 steady state for zero diagnostic gain.
3. **Widen further to the workflow-trigger input descriptions**
   (`on.workflow_dispatch.inputs.<id>.description` and
   `on.workflow_call.inputs.<id>.description`) in the same chunk —
   rejected: #2342 scopes composite actions; the descent path is the
   workflow branch's `on:` subtree (a different walk region and call
   site); the two trigger input descriptions present in the tree are
   QUOTED and safe by construction (`.github/workflows/release.yml:14`,
   `.github/workflows/mutation-testing.yml:75` — premise 9), so
   nothing is fixed today by including them; filed as backlog **#2345**
   (from this planning stage) so it is not lost.

**Does a user see anything?** No — CI lint only (a PR's required
workflow-lint step may reject an action manifest; no app surface
changes).

*The dispatcher takes option 1 (recommended) and records it on #2342
before dispatching stage 2, or answers option 2/3; stage 2 implements
exactly the recorded answer and quotes it in its report.*

## 1. Chunk & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #2342 + §2–§6 here (widening the landed #2280/#2324 rule) | `ci/workflow-lint-space-hash-action-io-descriptions-2026-12-24` (exists, cut from fetched `origin/main` = `cbdd2f566`) | `scripts/check-workflows.py`: the composite branch of `_name_candidates` gains the `inputs:`/`outputs:` descent + docstrings + module-docstring bullet, one fixture suite `17-action-io-description-space-hash`, the suite-count literal; `.github/workflows/ci.yml`: one comment block. Explicit non-goals: `_scan_name_scalar` byte-untouched; no new violation code; no ci.yml run-block change; no computed suite count (#2340); no workflow-trigger input descriptions (#2345); no `with:`/`env:`/`author:`/`branding:` scanning. | no UX plan in origin — CI-only, no user-visible surface | S |

**Dependency graph & ordering — recommendation: THIS chunk lands
FIRST, before #2340.** The sibling chunk #2340 (computed suite count;
its planner is running in another lane; its plan is not on `main` yet)
and this chunk share exactly one line — the suite-count print at
`scripts/check-workflows.py:1255` — and suite insertion in the same
region of `_self_test`. Both orders work; both are spelled:

- **(a) #2340 lands first**: the success line is COMPUTED from the
  suite list, so this chunk adds suite 17 and touches NO count
  literal — the printed number moves to 17 by itself; at rebase time
  stage 3 resolves only the shared-region context shift.
- **(b) this chunk lands first (RECOMMENDED)**: stage 2 hand-bumps the
  literal `16` → `17` (`scripts/check-workflows.py:1255`); #2340 then
  lands whenever it lands and replaces the literal with a computed
  count that inherently reads 17 — its diff is the computation itself,
  so a 17-suite base costs it nothing beyond the trivial one-line
  rebase.

Why (b): this chunk is dispatchable NOW — its base `cbdd2f566` is
current `origin/main`, while #2340's plan is not even on `main` yet,
so deferring on #2340 stalls a ready chunk for no gain; the hand-bump
is one literal; and the order mirrors the house precedent (#2323's
fixture-coverage chunk landed first, then #2324's widening bumped the
literal 15 → 16).

**Entry gate for stage 2 — behavioural, works in BOTH orders.** Stage
2's first actions:

1. `python3 -B scripts/check-workflows.py --self-test` must exit 0 and
   print its single success line containing `ALL PASS` and the suite
   count **16**. This holds in both orders: with the literal still
   hand-maintained (the current base, :1255) it prints
   `check-workflows self-test: ALL PASS (16 fixture suites)`; if #2340
   has landed first, its computed count still reads 16 — this chunk's
   suite 17 does not exist yet.
2. `grep -n "ALL PASS" scripts/check-workflows.py` decides the bump:
   if the success line is a hand-maintained literal, stage 2 bumps it
   to 17; if it is computed (no literal remains), stage 2 leaves it
   untouched.
3. Anything else — a FAIL, or a count that is not 16 (15 = the base
   lost #2323/#2324; 17+ = this chunk already landed on this branch) —
   is a STOP: report to the dispatcher; do not rebase, do not
   improvise.

**Dispatch mechanics**: one agent session per prompt, stage 2 → stage
3 (stage 1 is this plan, already landed). Stage prompts restate the
long-command discipline verbatim. The dispatcher verifies each stage's
landed state in the worktree before dispatching the next
(`docs/agent_dispatch.org` §3), owns the CI watch, the teardown, and
the at-merge closure of #2342. Worktree/doctor rules per AGENTS §8 and
`docs/agent_dispatch.org` §6 apply unchanged (branch names never
reused after landing; resume rounds take `<branch>-v2`; the dispatcher
runs a current copy of `scripts/worktree-doctor.sh` before recreating
a worktree).

## 2. Premises (measured 2026-12-24, `origin/main` @ `cbdd2f566`; no cargo run — every fact by reading, `git grep`, or the pure-Python lint/PyYAML probes)

All `check-workflows.py` citations are at `cbdd2f566` (= this
worktree's HEAD = current `origin/main`). Planner ran
`python3 -B scripts/check-workflows.py --self-test` →
`check-workflows self-test: ALL PASS (16 fixture suites)`, exit 0, and
`python3 -B scripts/check-workflows.py` →
`workflow lint: clean (8 workflow(s), 3 composite action(s))`, exit 0.

1. **The lane's base already contains #2323 and #2324.** `main` carries
   #2324's widening at `cbdd2f566` (the #2324 closure comment names the
   merged head; `git log --oneline -3`: `cbdd2f566` ci(lint) #2324,
   `cc365be88` docs(plan) #2324, `805e24250` test(ci) #2323). The
   self-test therefore has 16 suites (the last, suite 16, is #2324's
   `16-top-level-name-like-space-hash`, `scripts/check-workflows.py:1193-1249`)
   and the count literal is hand-maintained at
   `scripts/check-workflows.py:1255`:
   `print("check-workflows self-test: ALL PASS (16 fixture suites)")`,
   inside `_self_test` whose failure block starts at :1251.
2. **The landed rule's shape (what this chunk widens).** The candidate
   walk `_name_candidates` (:475-506) runs over the compose node tree;
   its top-level yields are one loop over a branch-selected key tuple —
   `for key in ("name", "description") if composite else
   ("name", "run-name")` (:485) — the #2324 review's presentational
   note; the composite branch (:489-493) then yields step names under
   `runs.steps[<i>]` via `_iter_step_name_nodes` (:466-472); the
   workflow branch (:494-506) yields job names and step names under
   `jobs.<id>` / `jobs.<id>.steps[<i>]`. Its docstring (:476-484)
   documents the nested input/output descriptions as OUT of scope
   citing #2342 (:482-484) — the documented TODO this chunk resolves.
   The scan `_scan_name_scalar` (:509-533) is key-agnostic: it takes
   any compose `ScalarNode` + the raw lines; its skip-list is
   non-`ScalarNode` (:518-519), block styles `'|'`/`'>'` (:520-521,
   content is literal), quoted styles (:522-523, no comment can
   truncate), empty parsed values (:524-525, `name: #hashtag` —
   nothing is being truncated); plain scalars carry `style = None`
   (PyYAML compose; probe-verified) and pass the guards; the scan then
   reads raw lines `start_mark.line .. end_mark.line` (first line from
   `start_mark.column`, continuation lines from column 0) and flags
   the first ` #` or a continuation-line leading `#` (:526-533). The
   check `_check_name_space_hash` (:536-569) composes the file (silent
   return on compose failure, :550-554 — `yaml-error`/`duplicate-key`
   already reported the file), iterates candidates, and emits one
   `name-space-hash` violation per candidate with a hit (:558-568;
   the code literal at :565, the detail
   `f"{location}: ' #' truncates name {node.value!r} (raw: {raw!r})"`
   at :566, `Violation.line` at :567). Call sites: `lint_workflow`
   :578 (`composite=False`), `lint_action` :651 (`composite=True`),
   each behind its `_load_yaml_mapping` doc-None guard, so a file
   whose parse already failed reports `yaml-error`/`duplicate-key`
   only. `Violation.format()` (:181-187) prints
   `path:line [code]: detail`.
3. **The nested keys are composite-only schema context.**
   `ACTION_TOP_LEVEL_KEYS` (:151-161) contains `inputs` (:155) and
   `outputs` (:156); `WORKFLOW_TOP_LEVEL_KEYS` (:56-67) contains
   NEITHER — a workflow file with a root-level `inputs:` already
   emits `unknown-top-level-key` (:580-586, emission :583). So the
   descent belongs in the composite branch only; the workflow branch
   gains nothing. `lint_action` (:645-676) validates only the
   top-level key set (:653-657), the `runs:` mapping (:659-664), and
   composite steps (:666-674) — **nothing validates inside
   `inputs:`/`outputs:`**, so fixture files may carry arbitrary
   input-entry shapes (non-mapping entries, expression-free defaults)
   without emitting any other violation — the exact-Counter harness
   stays satisfiable.
4. **Zero current trips — the widened rule would reject nothing in
   this repository today.** Probe (2026-12-24, `python3 -I -c` PyYAML
   compose over all three actions, applying the exact
   `_scan_name_scalar` semantics to every nested `description:` node):
   **0 hits over 5 candidates**. Shapes, per file: install-apt-packages
   `inputs.packages.description` block scalar `>-` (:23-25) and
   `inputs.probe.description` block scalar `>-` (:27-31);
   install-build-deps `inputs.extra-packages.description` block scalar
   `>-` (:19-21); setup-rust `inputs.components.description` quoted
   (:13) and `inputs.targets.description` quoted (:17) — the
   dispatcher's grep confirmed ("quoted single-line and block scalars")
   and the probe re-measured with line ranges and styles. **No action
   in the tree has an `outputs:` section at all** (probe: all three
   sections absent). **Consequence: no fix rides this chunk** — the
   tree needs nothing quoted or moved.
5. **The house idiom for prose-with-hash-references is the block
   scalar — skipped by construction.** install-build-deps's
   input description carries ` #` references only inside the block
   scalar (`Optional space-separated apt packages...` — the top-level
   description at :2-15 carries `#1536`, ` #1671`, `#2227`, all literal
   block content); install-apt-packages's `probe` description
   (:27-31) embeds `2>/dev/null` inside the block. The quoted idiom
   (setup-rust :13, :17) is equally skipped. The rule still flags the
   idiomatic trailing-comment shape on a PLAIN nested description
   (`description: X # reason`) — deliberate, exactly as #2324's
   premise 4 ruled for the top-level description: intent is not
   machine-readable, and the escapes (block scalar, quoted scalar,
   comment above the key) cost nothing.
6. **False-positive edges carry over unchanged — mechanically, and
   probe-verified at the nested level.** The same
   `_scan_name_scalar` classifies every candidate regardless of which
   key yielded it, so #2280/#2324's probed edges apply to the nested
   descriptions with zero modification. Planner probe (2026-12-24,
   `python3 -I -c`, the proposed descent + exact scan semantics, ten
   shapes): plain single-line input description carrying ` #` → FLAG
   on the description's line; plain multi-line input description with
   the ` #` on a continuation line → FLAG on that continuation line
   (the raw slice starts at column 0, per :526-533); quoted input
   description containing ` #` → skip; block (`>-`) input description
   carrying `#1671` → skip; empty value (`description: #hashtag`) →
   skip; plain `${{ format("v{0} #1", github.ref) }}` description →
   FLAG (expressions are not exempt — suite 10 pins the same at step
   level, `scripts/check-workflows.py:979-980`); `default:` carrying a
   trailing comment → NOT a candidate, no flag; a non-mapping input
   entry (`broken: just a string`) → skipped, no crash; `inputs:` null
   → no candidates, no crash; output description plain with ` #` →
   FLAG (`outputs.<id>.description`).
7. **What the walk must NOT yield — the default-value edge.** Only the
   `description:` key under each input/output entry is a candidate:
   `required:`, `default:`, `deprecationMessage:`, `type:`,
   `options:` (inputs) and `value:` (outputs) never yield. Probe
   `default-not-yielded`: an input with
   `default: echo hi # a trailing comment on a non-candidate key` and
   an output with `value: echo hi # ...` emit nothing — a `default:`
   is machine data, not display prose, and GitHub's own rendering of
   defaults is not the truncated-prose class. A description that
   happens to USE an expression is yielded and flags if it carries a
   plain ` #` (premise 6) — no special-casing, same as suite 10's
   step-name expression precedent.
8. **Truncation harm + direct probe evidence of the class.** The
   nested descriptions are what GitHub displays (input descriptions in
   the action picker; input and output descriptions in the generated
   action README). A plain ` #` means the displayed text has silently
   lost its tail. Direct probe: a trigger input description written as
   the plain scalar `Sweep scope (probe + #1671)` parses to
   `'Sweep scope (probe +'` — the tail is lost before any rule reads
   it; the same parse behaviour applies to composite nested
   descriptions (identical plain-scalar mechanics). This is the
   #2245 class the rule family exists for.
9. **The workflow-trigger input descriptions are a DIFFERENT key set,
   filed, not dispatched here.** The tree carries exactly two, both
   quoted and safe: `.github/workflows/release.yml:14` and
   `.github/workflows/mutation-testing.yml:75`. Filed as backlog
   **#2345** from this planning stage (searched first — no existing
   issue covered them). The `on:` key composes with the raw key value
   `'on'` despite its bool tag (probe: `(key.value, key.tag) ==
   ('on', 'tag:yaml.org,2002:bool')`), so a future descent there is
   mechanical — recorded on #2345, not acted on here.
10. **Location prefix needs no change.** The house dotted-path style
    already carries nested locations (`jobs.<id>.steps[<i>]` :506,
    `runs.steps[<i>]` :492); the new candidates yield
    `inputs.<id>.description` / `outputs.<id>.description`, the detail
    at :566 interpolates the location verbatim, and
    `Violation.line`/`format()` (:181-187) are unchanged — a violation
    reads e.g.
    `action.yml:5 [name-space-hash]: inputs.probe.description: ' #'
    truncates name 'Optional probe command (see' (raw: 'Optional probe
    command (see #1671 for the contract)')`. The walk's existing
    defensive guards have house precedent that is NOT fixture-pinned:
    `_iter_step_name_nodes`'s SequenceNode guard (:467) and the job-id
    ScalarNode guard (:498-499) — the new descent's section/entry
    isinstance guards follow the same pattern (premises 6 documents
    their probe-verified no-crash behaviour).
11. **Ordering & shared line with #2340** (details in §1): the count
    literal :1255 is the ONLY shared line; this chunk's other edits
    (module docstring :30-35, `_name_candidates` :475-506,
    `_check_name_space_hash` docstring :539-549, ci.yml comment
    :183-187) sit entirely before `_self_test`, and suite 17 inserts
    after suite 16 (:1249) immediately before the `if failures:` block
    (:1251). #2340's diff is the computation of that same literal —
    whichever chunk lands second rebases over a one-line region.
12. **Chunk class**: code (a Python walk widening + fixtures) → the
    full three-stage protocol (`docs/agent_dispatch.org` §7: "Feature
    chunks (any code) always get the full protocol"; compression is
    reserved for tiny docs-only chunks). Size S: ~10-14 changed/added
    lines in the walk + 3 docstring regions + the module-docstring
    bullet + one ci.yml comment block + one ~95-line fixture suite +
    the count literal. Stage 3 carries real verification value (the
    bite matrix and the no-massaged-expectations check, §6).
13. **Already filed, do not re-file**: #2340 (computed suite count;
    sibling chunk in flight), #2345 (workflow-trigger input
    descriptions; filed from THIS planning stage, 2026-12-24 —
    includes the compose-`'on'`-key fact and the two quoted tree
    hits), #2323 and #2324 (landed).

## 3. The widened walk's contract (§2 premises are binding; do not re-derive)

One widened walk, one violation code, zero new codes.

- **Scope (per R1's recorded answer — option 1)**: the COMPOSITE
  branch of `_name_candidates` (:489-493) gains, before the steps
  walk, a descent over the two section keys — spelled as one loop over
  `("inputs", "outputs")`, the same one-loop house style the #2324
  review kept for the top-level yields:

  ```python
  for section in ("inputs", "outputs"):
      section_node = _mapping_value_node(root, section)
      if not isinstance(section_node, yaml.MappingNode):
          continue  # absent, null, or a non-mapping section: nothing to descend
      for id_node, entry_node in section_node.value:
          if not (isinstance(id_node, yaml.ScalarNode)
                  and isinstance(entry_node, yaml.MappingNode)):
              continue  # exotic compose key / non-mapping entry cannot carry a description
          description_node = _mapping_value_node(entry_node, "description")
          if description_node is not None:
              yield f"{section}.{id_node.value}.description", description_node
  ```

  Each yielded with the house location = the dotted path
  (`inputs.<id>.description` / `outputs.<id>.description`). The
  generator's internal order is free (the harness compares
  `Counter((path, code))`, order-insensitive). Nothing else joins:
  not `with:`/`env:` values, not `author:`/`branding:`, not
  `required:`/`default:`/`deprecationMessage:`/`type:`/`options:`/
  `value:` (premise 7), not the workflow branch (premise 3), not the
  trigger-level input descriptions (#2345).
- **Detection**: unchanged. The same `_scan_name_scalar` (:509-533)
  classifies every candidate; **that function stays byte-untouched** —
  the widening is only the candidate set.
- **Code**: shared `name-space-hash` (no new emission site; the
  literal at :565 is the only emitter).
- **Violations**: one per candidate with a hit (the first ` #`),
  `Violation.line` set as today; a violation reads e.g.
  `action.yml:5 [name-space-hash]: inputs.probe.description: ' #'
  truncates name 'Optional probe command (see' (raw: 'Optional probe
  command (see #1671 for the contract)')` — the dotted path is the
  location prefix, so triage granularity needs no second code
  (premise 10).
- **Docstrings moved with the code** (comments state constraints):
  `_name_candidates`' out-of-scope sentence (:482-484) is replaced —
  the nested input/output descriptions are now candidates;
  `with:`/`env:` values and the workflow-trigger input descriptions
  (`on.workflow_dispatch`/`on.workflow_call`) remain out of scope
  (#2345); `_check_name_space_hash`'s docstring (:539-549) and the
  module-docstring bullet (:30-35) gain the nested descriptions +
  `#2342`.
- **Compose failures**: silent return (:550-554) — unchanged
  (`yaml-error`/`duplicate-key` already reported the file).

## 4. The whole allowed diff

1. `scripts/check-workflows.py`:
   - the module docstring's #2280/#2324 bullet (:30-35) now names the
     nested input/output descriptions + `#2342`;
   - `_name_candidates` (:475-506) + its docstring: the composite-
     branch descent (§3);
   - `_check_name_space_hash` docstring (:539-549): the nested
     descriptions + `#2342`;
   - `_self_test`: ONE new suite `17-action-io-description-space-hash`
     (§5), inserted after suite 16 (ends :1249), immediately before
     the `if failures:` block (:1251); the count literal (:1255) →
     `ALL PASS (17 fixture suites)` (order (b) of §1; order (a)
     leaves it untouched);
   - **NOT touched**: `_scan_name_scalar` (:509-533, byte-identical),
     `_check_name_space_hash`'s emission logic, every other rule, the
     loader, every pre-existing suite and expectation.
2. `.github/workflows/ci.yml`: comment-only — the lint step's comment
   (:183-189; the #2280/#2324 bullet at :186-187) gains the nested
   descriptions, e.g.
   `# and a ' #' truncating a step/job/workflow-name/run-name value,`
   `# an action name/description, or an action input/output`
   `# description (#2280, #2324, #2342).`. The `run:` block (:190-192)
   stays byte-identical.
3. This plan file (already landed by stage 1).

**Non-goals**: no new violation code; no computed suite count (backlog
#2340); no workflow-trigger input descriptions (backlog #2345); no
`with:`/`env:`/`author:`/`branding:` scanning; no ci.yml run-block or
job-wiring change; no other lint rule touched; no Rust byte anywhere
(no Cargo.toml/lock/.rs change — the PR's required Rust checks run on
CI unchanged).

## 5. Named tests (self-test suite `17-action-io-description-space-hash`)

One new `run_case` in `_self_test`, four files (suite 16's
granularity — 4 files). Asserted code: the EXISTING
`name-space-hash` only — no new code (R1 option 1). Expected
self-test line after this chunk (order (b)):
`check-workflows self-test: ALL PASS (17 fixture suites)` (order (a):
the computed line reads 17 the same way). Expected repo lint line
(unchanged tree, premise 4):
`workflow lint: clean (8 workflow(s), 3 composite action(s))`. The
suite's comment cites #2342 and names the WALK (suites 10 and 16 pin
the scan's skip-list at step and top level; this suite pins the walk's
descent into `inputs:`/`outputs:`).

- `.github/actions/io-desc-space-hash-bad/action.yml` — POSITIVES on
  both sides: `inputs.probe.description` PLAIN carrying
  `Optional probe command (see #1671 for the contract)` (→1) and
  `outputs.channel.description` PLAIN carrying
  `The resolved channel (probe + #1671 retry)` (→1); top-level
  `name:` quoted and `description:` plain-clean; `required: false` +
  `default: ''` present; `outputs.channel.value` a clean
  `${{ steps.pinned.outputs.channel }}`; one clean composite step
  (`id: pinned`, `shell: bash`, `run: echo hi`). Expected:
  `(path, "name-space-hash")` **×2** — both nested sides flag
  positively through the new descent.
- `.github/actions/io-desc-neg-quoted-empty/action.yml` — NEGATIVES
  for the shared skip-list at the nested level: one input description
  QUOTED containing ` #`
  (`'Components to install (e.g. "rustfmt, clippy") (probe + #1671)'`
  — the setup-rust idiom, premise 5) and one input with an EMPTY
  description + inline comment (`description: #hashtag`). Expected:
  **no violations** — quoted and empty-value skips carry into the
  nested level (the same file proves both guards).
- `.github/actions/io-desc-neg-block/action.yml` — NEGATIVE for the
  block skip at the nested level: `inputs.probe.description` a `>-`
  block scalar whose content carries ` #1671` (the
  install-build-deps idiom, premise 5); top-level description also a
  block scalar. Expected: **no violations**.
- `.github/actions/io-desc-default-not-scanned/action.yml` — NEGATIVE
  for the non-candidate keys (premise 7): an input with
  `default: echo hi # a trailing comment on a non-candidate key` and
  an output with `value: echo hi # a trailing comment on a
  non-candidate key`, both descriptions clean plain. Expected:
  **no violations** — only `description:` is the candidate key; if
  the walk wrongly yielded `default:`/`value:`, each trailing comment
  would flag and the suite would fail with extra tuples.

Exact `expected_codes` (stage 2 types these verbatim; the harness
compares `Counter((path, code))` exactly — `run_case`,
:704-724):

```python
[
    (".github/actions/io-desc-space-hash-bad/action.yml", "name-space-hash"),
    (".github/actions/io-desc-space-hash-bad/action.yml", "name-space-hash"),
]
```

All four fixture shapes were probe-verified against the post-widening
semantics (premises 6-7). Each new suite comment cites #2342. The
fixture paths sit under `.github/actions/` (the composite branch) —
`run_case` pre-creates both directories (:709-716).

## 6. Proof protocol (RED-first) and bite inventory

1. **RED** — on the base (the entry gate, §1): land ONLY the suite-17
   fixture + the count literal bump (walk untouched; order (a) leaves
   the literal alone); run `python3 -B
   scripts/check-workflows.py --self-test`; it must FAIL naming
   `17-action-io-description-space-hash` with `got []` — the positives
   file emits nothing because the walk does not descend into
   `inputs:`/`outputs:` yet. Quote the run in the commit body.
2. **GREEN** — widen the walk per §3; `--self-test` prints the
   17-suite ALL PASS line; `python3 -B scripts/check-workflows.py` is
   clean over the real tree (premise 4: 0 trips). Quote both runs in
   the commit body.
3. **Bites** (after COMMITTING — each cycle renames/deletes one thing,
   runs the self-test, captures the FAIL, restores with
   `git checkout -- scripts/check-workflows.py`, confirming the next
   cycle starts from the committed state; nothing left behind — final
   `git status` clean, final diff == §4, final self-test ALL PASS):
   - **B1 (assertion bite)**: rename the emission literal
     `"name-space-hash"` (:565) → `"name-space-hash-x"` → suites 10,
     16 AND 17 FAIL (all three assert the code) — proves suite 17
     asserts the code through its own candidates.
   - **B2 (inputs bite)**: delete the `"inputs"` descent (the loop
     body's inputs iteration) → suite 17 FAILs with one of its two
     tuples missing; suites 10 and 16 stay green — proves the inputs
     descent is load-bearing.
   - **B3 (outputs bite)**: delete the `"outputs"` descent → suite 17
     FAILs with the other tuple missing; suites 10 and 16 stay green —
     proves the outputs descent is load-bearing and independently
     bitten (suite 17's two tuples come from DIFFERENT sections).
   - **B4 (quoted skip at the nested level)**: drop the quoted-style
     skip (:522-523) → suite 17's `io-desc-neg-quoted-empty` gains a
     tuple; suites 10 and 16's negatives redden too — proves the skip
     pins across all three key generations.
   - **B5 (block skip at the nested level)**: drop the block-style
     skip (:520-521) → suite 17's `io-desc-neg-block` gains a tuple;
     suites 10 and 16's negatives redden too.
   - **B6 (empty-value skip at the nested level)**: drop the
     empty-value skip (:524-525) → suite 17's
     `io-desc-neg-quoted-empty` gains a tuple; suites 10 and 16's
     negatives redden too.
   The descent's section/entry isinstance guards are defensive
   (premise 6: probe-verified no-crash; premise 10: the house leaves
   the analogous :467/:498-499 guards unpinned) — no bite for them;
   B2/B3 bite the observable surface.

## 7. Gates (stage 2 re-runs; stage 3 re-runs after the rebase)

- `python3 -B scripts/check-workflows.py --self-test` → the ALL PASS
  line with **17** fixture suites;
- `python3 -B scripts/check-workflows.py` →
  `workflow lint: clean (8 workflow(s), 3 composite action(s))`;
- pre-commit hooks on every commit, never `--no-verify`. The hook's
  clippy step **skips by design**: the staged diff carries no
  Rust-relevant path (`.py`/`.yml`/`.md` all fail the
  `\.rs$|Cargo\.(toml|lock)$|\.cargo/` grep,
  `scripts/commit-clippy-mode.sh:72-75`) and this lane's scheme-D
  target dir has never built, so the #2211 skip verdict applies
  (`scripts/commit-clippy-mode.sh:29-39` mode doc, `:119-125` the skip
  emission) — the hook's other steps still run;
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing; uniform gate spelling, mirrors #2280's, #2323's
  and #2324's plans' gate sections);
- ShellCheck: **n/a** (no `.sh`/`.githooks` byte); `cargo deny check`:
  **n/a** (no `Cargo.toml`/`Cargo.lock` byte; the widening needs only
  the stdlib and the already-imported PyYAML — no new dependency, the
  lint job provisions python3-yaml as fallback,
  `.github/workflows/ci.yml:168-176`);
- **the workspace suite is NOT run locally and no coverage trio runs**
  — this chunk has no Rust byte, so CI's Test Execution and Code
  Coverage jobs are the oracle. Rule relied on:
  `docs/agent_dispatch.org` §2 (the coverage trio never runs inside a
  subagent; CI's Code Coverage check is authoritative on the PR) plus
  the house precedent wording —
  `.artifacts/plans/2026-12-23-plan-regen-helper-citation-plan.md`
  §"Gates (a compressed chunk)" (:69-74): "The workspace suite is not
  run locally (no Rust byte); CI's Test Execution job is the oracle",
  and the #2324 plan §7 (same lane, also Python-only);
- **no `cargo mutants`** — mutations only in dedicated mutation work
  (operator ruling 2026-12-16, AGENTS §10);
- the PR's own `check` job re-runs the widened rule + self-test
  against the real tree — that green step is the live proof.

## 8. Merge class & completion bookkeeping

On green (CI configuration + Python lint only): stage 3 opens the PR;
the dispatcher watches checks, verifies `mergeStateStatus CLEAN`, tears
the worktree down, and closes #2342 at merge (`Closes #2342` in the PR
body — this chunk's own issue only). Related, untouched, named in the
PR body: #2340 (computed suite count — sibling chunk in flight),
#2345 (workflow-trigger input descriptions — filed from this planning
stage). No backlog annotations move; no ADR, no docs/architecture.org
or README amendment (the lint is documented only in its module
docstring and the ci.yml step comment — both updated by this chunk,
§4). The dispatcher records R1's answer on #2342 before dispatching
stage 2.

## 9. Stage prompts

### Prompt 2 (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for the single chunk of the
workflow-lint space-hash widening dispatch (issue #2342), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-space-hash-action-io-descriptions-2026-12-24
(branch ci/workflow-lint-space-hash-action-io-descriptions-2026-12-24).
Your shell's cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in
/home/viktoria/src/taskboard (stale checkout, stale scripts). Read
first: .artifacts/templates/stage-digests/implementer.md, AGENTS.md,
docs/agent_dispatch.org (§2 long-command discipline, §6 worktree
hygiene, §7 chunk sizing), then the plan
.artifacts/plans/2026-12-24-workflow-lint-space-hash-action-io-descriptions-plan.md
— its premises (§2), contract (§3), allowed diff (§4), named tests
(§5), proof protocol (§6) and gates (§7) are normative. The dispatcher
resolved plan ruling R1 to: <QUOTE THE DISPATCHER'S RECORD>. Implement
exactly that.

ENTRY GATE (do this FIRST): run
python3 -B scripts/check-workflows.py --self-test
— it must exit 0 and print its success line containing "ALL PASS" and
16 (both possible bases: the hand-maintained literal
"check-workflows self-test: ALL PASS (16 fixture suites)", or #2340's
computed count which also reads 16 before this chunk's suite 17
exists). Then grep -n "ALL PASS" scripts/check-workflows.py: if the
success line is a hand-maintained literal, this chunk hand-bumps it to
17; if it is computed (no literal), leave it untouched. Anything else
(a FAIL, or a count that is not 16 — 15 = the base lost #2323/#2324;
17+ = this chunk already landed) is a STOP: report to the dispatcher —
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
   ENTRY GATE above.
2. RED: add ONLY the self-test suite
   17-action-io-description-space-hash per plan §5 (four files,
   expected_codes verbatim) and, if the count literal is
   hand-maintained, bump it to "ALL PASS (17 fixture suites)". Touch
   NOTHING else. Run python3 -B scripts/check-workflows.py --self-test
   and capture the FAIL naming 17-action-io-description-space-hash
   with got [] — that is the RED evidence.
3. GREEN: widen the walk exactly per plan §3 — the composite-branch
   descent over ("inputs", "outputs") in _name_candidates, its
   docstring, the _check_name_space_hash docstring, the
   module-docstring bullet. _scan_name_scalar stays BYTE-UNTOUCHED
   (the skip-list is shared; plan §3). Do not add a new violation
   code; do not yield required:/default:/deprecationMessage:/type:/
   options:/value: (only description: is the candidate key, plan §2
   premise 7); do not touch the workflow branch; do not special-case
   anything (a plain ${{ }} expression containing ' #' IS truncated —
   it must flag, plan §2 premise 6). Re-run --self-test (expect the
   17-suite ALL PASS line) and python3 -B scripts/check-workflows.py
   (expect clean, 8 workflows + 3 actions) — that is the GREEN
   evidence.
4. The ci.yml comment block per plan §4 item 2 (comment-only; run
   block byte-identical).
5. Gates per plan §7: the two Python commands above plus
   scripts/memory-gate.sh --preflight cargo fmt --all -- --check. The
   commit stages no Rust-relevant path, so the pre-commit hook's
   clippy step skips per #2211 (scripts/commit-clippy-mode.sh:72-75,
   :119-125) — never bypass it.
6. Commit as ONE standalone commit (rebase-merge hygiene):
   ci(lint): the workflow lint's space-hash rule covers the composite-action input/output descriptions (#2342)
   with a body quoting the RED run and the GREEN runs plus the bite
   inventory (plan §6). Amending beats follow-ups.
7. BITE MATRIX (after the commit, per plan §6 item 3): six cycles,
   each = rename/delete ONE thing, run the self-test, capture the FAIL
   line(s), restore with git checkout -- scripts/check-workflows.py
   (safe: everything precious is committed):
   B1 rename the emission literal "name-space-hash" at its emission
      site to "name-space-hash-x" (suites 10, 16 AND 17 fail);
   B2 delete the "inputs" descent (suite 17 fails with one tuple
      missing, 10 and 16 green);
   B3 delete the "outputs" descent (suite 17 fails with the other
      tuple missing, 10 and 16 green);
   B4 drop the quoted-style skip (suite 17's io-desc-neg-quoted-empty
      gains a tuple; suites 10/16's negatives fail too);
   B5 drop the block-style skip (suite 17's io-desc-neg-block gains a
      tuple; suites 10/16's negatives fail too);
   B6 drop the empty-value skip (suite 17's io-desc-neg-quoted-empty
      gains a tuple; suites 10/16's negatives fail too).
   Verify after the last cycle: git status clean, git diff
   origin/main..HEAD == plan §4, self-test ALL PASS again.
8. No push, no PR — shipping is stage 3's job. Backlog duty: any
   out-of-scope finding becomes a backlog: issue or a comment on an
   existing one (search first with gh issue list --search), report the
   numbers. Known and already filed — do not re-file: #2340, #2345.

Report: the R1 answer you implemented, the entry-gate output (which
base you found: literal or computed), RED output, GREEN output, the
six bite FAIL lines, gate results, the exact diff shape vs plan §4,
any deviation with its reason. Your last message before stopping IS
the evidence handoff for stage 3.
```

### Prompt 3 (review + ship) — paste-ready

```text
You are the stage-3 REVIEW agent for the single chunk of the
workflow-lint space-hash widening dispatch (issue #2342), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-space-hash-action-io-descriptions-2026-12-24
(branch ci/workflow-lint-space-hash-action-io-descriptions-2026-12-24).
Your shell's cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in
/home/viktoria/src/taskboard. Read first:
.artifacts/templates/stage-digests/reviewer.md, AGENTS.md,
docs/agent_dispatch.org, the plan
.artifacts/plans/2026-12-24-workflow-lint-space-hash-action-io-descriptions-plan.md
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
checks-watch, mergeStateStatus CLEAN, teardown, and the #2342 closure.

Work in this order:
1. git fetch origin --prune, then rebase the branch onto origin/main
   (AGENTS §8 rebase dance; drop already-merged duplicates — a #2340
   landing is expected in the new base and owns the count literal;
   resolve only real conflicts; the sequencer replays skip the
   pre-commit hook — re-run the hook-equivalent gates at the rewritten
   tip: scripts/memory-gate.sh --preflight cargo fmt --all -- --check
   and the plan §7 Python gates). If history rewrote, push
   --force-with-lease.
2. Review the full branch diff (git diff origin/main...HEAD after the
   rebase) against the plan: the diff is EXACTLY plan §4
   (check-workflows.py: the docstring bullet, the composite-branch
   descent + docstrings, suite 17, the count literal if
   hand-maintained; ci.yml: one comment block; the plan file);
   _scan_name_scalar byte-untouched (git diff must show no hunk
   touching lines 509-533's function body); no new violation code (the
   only emitter stays the literal in _check_name_space_hash); no
   existing suite or expectation weakened or edited; the ci.yml change
   is comment-only (run block byte-identical); no text assertions
   beyond the harness's existing (path, code) Counter comparison; no
   Rust byte anywhere.
3. Chunk-specific traps (from plan §2): a re-derivation that edits
   _scan_name_scalar instead of the walk (the widening is ONLY the
   candidate set — the scan is key-agnostic and shared); the descent
   added to the WRONG branch (it must sit in the composite branch —
   WORKFLOW_TOP_LEVEL_KEYS has no inputs/outputs, a workflow root
   inputs: already flags unknown-top-level-key, plan §2 premise 3);
   yielding non-description keys (required:/default:/
   deprecationMessage:/type:/options:/value: must never yield —
   plan §2 premise 7); a location prefix that is not the dotted path
   (the detail reads "inputs.<id>.description: ' #' truncates ...",
   plan §2 premise 10); suite 17's expectations massaged to fit
   observed output (they equal plan §5's list verbatim — a mismatch is
   a finding about the walk, resolved by fixing the CODE, never the
   expectation); scope creep into on.workflow_dispatch/on.workflow_call
   input descriptions (#2345 owns those) or with:/env:/author:/
   branding:.
4. Verify the bite evidence: stage 2's six FAIL lines match plan §6's
   B1-B6 (B2 and B3 must leave suites 10 and 16 green — that is what
   proves the NEW descent bites rather than the old candidates; B1
   fails all three suites); the committed tree contains no -x literal
   and no deleted-descent remnant (git grep -- '-x"' and read the
   final diff). Spot-verify one bite yourself if any doubt.
5. Re-run the §7 gates; any failure is a finding — fix on the branch
   (amend the single commit; no duplicate-subject fixups), re-quote
   evidence.
6. Ship: push the branch, open the PR to main with gh. PR body:
   summary, the RED/GREEN evidence block (stage 2's, verified), the
   six bites, "Closes #2342" (this chunk's own issue ONLY — name
   #2340 and #2345 as related, untouched by this PR), and a pointer
   to the plan path.
7. Report: verdict, findings (functional + code-quality mandate
   below), what you fixed, PR URL, pushed sha. Do not wait for checks;
   do not remove the worktree.

Code-quality mandate (applies to you): beyond functional review,
evaluate (a) code quality: naming, comment discipline (comments state
constraints, not narration), idiomatic use of the existing PyYAML
compose idiom (_mapping_value_node reuse, the one-loop house style the
#2324 review kept, no new parse machinery), no dead code or
speculative generality, test quality per AGENTS §5 (structural facts,
not text assertions — the harness asserts (path, code) counters only);
(b) the Single Responsibility Principle: the lint's rules stay small,
typed, independently fixture-backed — a walk that reaches beyond
plan §3's scope (non-description keys, the workflow branch, the
trigger-level inputs of #2345, with:/env:/author:/branding:) is an SRP
violation; (c) a single level of abstraction per function body: the
walk yields candidates, the scan classifies one scalar, the check
emits violations — never mixed. Findings are fixed on the branch like
any other finding.
```

## 10. Deliberately not dispatched here

- The workflow-trigger input descriptions
  (`on.workflow_dispatch.inputs.<id>.description` /
  `on.workflow_call.inputs.<id>.description`) — backlog **#2345**
  (filed from this planning stage, 2026-12-24, with the two quoted
  tree hits and the compose-`'on'`-key fact).
- The computed self-test suite count — backlog **#2340** (sibling
  chunk in flight; §1 spells both orders).
- Any `with:`/`env:`/`author:`/`branding:` name-like scanning, and any
  restructuring of the lint's other rules — no issue filed (scope
  boundaries of the #2280/#2324 rulings, not discovered defects; the
  same hazard there has no observed incident and no prose idiom
  pressure).
