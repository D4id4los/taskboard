# Plan — The workflow lint's space-hash rule covers the workflow-trigger input descriptions (#2345) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-24
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for ONE chunk: widening the `name-space-hash`
  candidate walk in `scripts/check-workflows.py` to descend the workflow
  trigger subtree and yield `on.workflow_dispatch.inputs.<id>.description`
  and `on.workflow_call.inputs.<id>.description`, plus the fixture suite
  that pins the widening. The scan function stays byte-untouched; no new
  violation code; the composite-action descent lands first (#2342) and is
  byte-untouched here. No code in this commit.
- **Origin**: issue #2345 (backlog, `ci`/`dx`/`p3`/`effort:low`/
  `scope:existing`) — "the space-hash name rule could also cover
  workflow_dispatch/workflow_call input descriptions", filed from the
  #2342 planning stage (its body carries the compose-`'on'`-key fact and
  the two quoted tree hits; both re-measured here, §2 premises 3–5 and
  8). The rule as widened by #2324 (landed `cbdd2f566`, PR #2343) and
  #2342 (in flight as PR #2348, lane commit `09c344abf`; its plan:
  `.artifacts/plans/2026-12-24-workflow-lint-space-hash-action-io-descriptions-plan.md`)
  is the base this chunk extends one branch over — into the WORKFLOW
  branch of the same walk. This chunk is the deliberately excluded
  remainder #2342's plan §10 and PR body name.
- **Status**: **READY** — dispatchable once the dispatcher records R1 and
  R2 (below) on #2345 under the 2026-12-23 standing authorization
  (internal-only chunk: CI lint only, nothing a user of the app can see)
  AND once #2342 has landed on `main` (the stage-2 entry gate, §1, is
  behavioural and fails closed: anything but the post-#2342 base is a
  STOP). The worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-space-hash-trigger-input-descriptions-2026-12-24`
  (branch
  `ci/workflow-lint-space-hash-trigger-input-descriptions-2026-12-24`,
  cut from fetched `origin/main` = `e43b02e88` = #2340's landing) exists;
  stage 2 continues in it and rebases onto the post-#2342 `origin/main`
  first (§1).

## Needs a ruling

**First, the questions this plan does NOT re-ask.** The #2324 ruling
(dispatcher record on #2324, comment 8016546353) and the #2342 ruling
(dispatcher record on #2342, comment 8018527863) already decided, for
every name-like scalar: the violation shares the existing
`name-space-hash` code, and `_scan_name_scalar` stays byte-untouched
(the widening is only the candidate walk). Both rulings' grounds are
key-set-independent (the hazard is byte-identical for every name-like
scalar; the scan is key-agnostic; the dotted location prefix carries the
triage granularity; #2280's own precedent put job names under the same
code as step names). This chunk applies them; it asks only the two
questions they left open for this branch of the walk.

**R1 — scope: which trigger keys enter the walk?** The issue names both
`on.workflow_dispatch.inputs.<id>.description` (the Run-workflow
dispatch dialog) and `on.workflow_call.inputs.<id>.description` (the
reusable-workflow caller UI). The measured facts: the two descents are
the same shape (a trigger mapping → `inputs:` → per-id entries, §2
premise 2), the descent is one loop over a two-tuple either way (~16
lines), and the tree currently carries ZERO `workflow_call:` triggers at
all (probe: `grep -rn workflow_call .github/workflows/ .github/actions/`
→ no hits) — so the workflow_call half costs nothing today and is purely
preventive.

1. **Both triggers (RECOMMENDED)** — the loop is
   `for event in ("workflow_dispatch", "workflow_call"):` and both
   description key sets yield. Grounds: the issue names both; the hazard
   is byte-identical (a plain ` #` truncates before the dialog or the
   caller UI renders the prose — premise 8); the descent shape is
   identical for both events (premise 2), so the marginal code is one
   tuple element; #2324's R1 rejected the narrow-widening option for
   exactly this reason ("leaves two of the four name-like keys unguarded
   while the scan is already key-agnostic"); and a future `workflow_call`
   input (this repo has none today — the preventive value is the whole
   point) would silently reopen the hole if only `workflow_dispatch`
   entered.
2. **`workflow_dispatch` only** — rejected: leaves the reusable-workflow
   caller surface unguarded while the walk is already event-agnostic;
   the same shape must be re-visited the first time a `workflow_call`
   input appears; saves one tuple element.
3. **Defer `workflow_call` to a future issue** — rejected: there is no
   future decision to make (the shapes are identical); deferring only
   files the same question again.

**R2 — walk shape: does the trigger descent share a helper with
#2342's composite descent, or do the two descents stay separate
one-loop blocks?**

1. **Separate one-loop blocks; #2342's landed descent byte-untouched
   (RECOMMENDED)** — the trigger descent is a new one-loop block in the
   WORKFLOW branch of `_name_candidates`; the composite branch's
   `for section in ("inputs", "outputs")` loop stays byte-identical.
   Grounds: the SonarCloud duplication gate analyses `.rs` only
   (dispatcher rules, "The SonarCloud duplication gate") — Python
   duplication is ungated, so no gate pressure exists; the two descents
   differ in depth and path spelling (composite: section → entry;
   trigger: `on:` → event → `inputs:` → entry — premise 2), so a shared
   helper saves ~6 lines while adding an indirection parameterized over
   two of its three path segments; the one-loop house style is what the
   #2324 and #2342 reviews explicitly kept; and leaving a just-landed
   sibling PR's code byte-untouched makes this chunk's diff purely
   additive in the workflow branch — reviewable at a glance against §4.
2. **Extract a shared nested-descent helper both branches call** (e.g.
   `_iter_nested_input_descriptions(entries_node, prefix)` used by the
   composite loop and the trigger loop) — rejected: it edits #2342's
   landed code for zero gate benefit and ~6 saved lines, churns the
   sibling PR's shape in the same file the day after it merged, and the
   two guards differ anyway (the composite loop guards the section node;
   the trigger loop guards the event node AND the inputs node).

**Does a user see anything?** No — CI lint only (a PR's required
workflow-lint step may reject a workflow file; no app surface changes).

*The dispatcher takes R1-1 and R2-1 (recommended) and records them on
#2345 before dispatching stage 2, or answers otherwise; stage 2
implements exactly the recorded answers and quotes them in its report.*

## 1. Chunk & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #2345 + §2–§6 here (widening the landed #2280/#2324/#2342 rule) | `ci/workflow-lint-space-hash-trigger-input-descriptions-2026-12-24` (exists, cut from fetched `origin/main` = `e43b02e88`) | `scripts/check-workflows.py`: the WORKFLOW branch of `_name_candidates` gains the trigger descent + docstrings + module-docstring bullet, one fixture suite `18-trigger-input-description-space-hash`; `.github/workflows/ci.yml`: one comment block. Explicit non-goals: `_scan_name_scalar` byte-untouched; #2342's composite descent byte-untouched (R2); no new violation code; the ALL PASS print stays computed and byte-identical (no count line touched — #2340's counter); no ci.yml run-block change; no `with:`/`env:`/`author:`/`branding:` scanning; no Rust byte. | no UX plan in origin — CI-only, no user-visible surface | S |

**Dependency graph & ordering — #2342 (PR #2348) lands FIRST; this
chunk is gated on it.** The two chunks touch the same function
(`_name_candidates`) and the same `_self_test` suite region; #2342's
branch (`09c344abf` on top of this lane's base `e43b02e88`) is reviewed
and open, and this chunk's plan is measured against its exact
post-landing tree (§2). Stage 2 of this chunk starts ONLY from a base
that contains #2342's landing.

**Stage-2 entry gate — behavioural, fails closed (spell it exactly).**
Stage 2's first commands, in this order:

1. `cd <worktree> && git rev-parse --abbrev-ref HEAD && git status
   --short` — expect the branch and a clean tree carrying the stage-1
   plan commit.
2. `cd <worktree> && git fetch origin --prune && git rebase origin/main`
   — absorbs EVERYTHING that landed on `main` since this lane was cut,
   #2342's landing included; the branch carries only the docs(plan)
   commit, so the replay is trivial. If `main` has moved further
   (unrelated chunks landed too), the rebase absorbs them the same way
   and the gate below is what decides — the gate is behavioural exactly
   so that arbitrary further movement cannot invalidate it. A real
   conflict (not expected: this branch is one .md file) is resolved for
   that file only; anything else is a STOP.
3. `cd <worktree> && python3 -B scripts/check-workflows.py --self-test;
   echo exit=$?` — must print
   `check-workflows self-test: ALL PASS (17 fixture suites)` with
   exit 0 (the computed count reads 17 on the post-#2342 base —
   planner-verified on a scratch copy of #2342's tree, §2 premise 1).
4. `cd <worktree> && git grep -n 'for section in ("inputs", "outputs")'
   -- scripts/check-workflows.py` — must hit exactly once (the composite
   branch's descent; #2342 landed).

**Anything else is a STOP — report to the dispatcher; do not improvise,
do not rebase again on your own:**
- the self-test FAILs, or prints 16 (15 = #2340/#2323/#2324 lost; 16 =
  #2342 NOT merged yet — the gate exists to catch exactly this), or 18+
  with this chunk absent from `git log` (a sibling suite landed first —
  the dispatcher re-baselines the suite numbering), or 18+ with this
  chunk's subject already in `git log origin/main..HEAD`-contained
  history (this chunk already landed; the dispatcher ends the round);
- the grep misses (#2342 not merged, or its descent was reshaped in
  landing — the dispatcher verifies).

**Dispatch mechanics**: one agent session per prompt, stage 2 → stage 3
(stage 1 is this plan, already landed by stage 1's own commit). Stage
prompts restate the long-command discipline verbatim. The dispatcher
verifies each stage's landed state in the worktree before dispatching
the next (`docs/agent_dispatch.org` §3), owns the CI watch, the
`mergeStateStatus CLEAN` verification, the teardown, and the at-merge
closure of #2345. Worktree/doctor rules per AGENTS §8 and
`docs/agent_dispatch.org` §6 apply unchanged (branch names never reused
after landing; resume rounds take `<branch>-v2`; the dispatcher runs a
current copy of `scripts/worktree-doctor.sh` before recreating a
worktree — planner ran one for this lane at stage-1 commit time, exit 0,
§2 preamble).

## 2. Premises (measured 2026-12-24, this worktree @ `e43b02e88` = `origin/main`, and the #2342 lane @ `09c344abf` = the post-landing shape; no cargo run — every fact by reading, `git grep`, or the pure-Python lint/PyYAML probes)

All `check-workflows.py` line citations are at the #2342 lane's
`09c344abf` — the tree this chunk's stage 2 lands on byte-for-byte (the
lane's two commits sit directly on `e43b02e88` = current `origin/main`,
so a rebase-merge of PR #2348 preserves them and every line number
below). Planner ran, in this worktree:
`python3 -B scripts/check-workflows.py --self-test` →
`check-workflows self-test: ALL PASS (16 fixture suites)`, exit 0, and
`python3 -B scripts/check-workflows.py` →
`workflow lint: clean (8 workflow(s), 3 composite action(s))`, exit 0
(#2342 not yet on this base — 16 suites, the composite descent absent).
Planner ran the post-#2342 shape on a scratch COPY of the lane's script
under `/var/tmp` (never in that lane's tree):
`python3 -I -B /var/tmp/tb2345-probe/lane_copy.py --self-test` →
`check-workflows self-test: ALL PASS (17 fixture suites)`, exit 0.
Planner ran a current copy of `scripts/worktree-doctor.sh`
(`WORKTREE_DOCTOR_ROOT` anchored at the main checkout) → exit 0
(target-dirs 67.4G/200G; disk free 183.0G ≥ 100G floor; free 304G ≥ 25G;
MemAvailable 22417 MiB ≥ 8192 MiB floor; `/tmp` 8% ≤ 80%).

1. **The post-#2342 base is exactly the lane's tree.** `origin/main` =
   `e43b02e88` (#2340's landing — the suite count is COMPUTED:
   `suites = 0` + `run_case`'s `nonlocal suites; suites += 1` at
   `scripts/check-workflows.py:720-728`, the ALL PASS print is
   `print(f"check-workflows self-test: ALL PASS ({suites} fixture
   suites)")` at :1371 — **no count literal exists anymore; adding a
   suite bumps the printed number with no code touch**). #2342's lane
   adds exactly two commits on it (docs plan `6a455527c`, lint widening
   `09c344abf`); its landed shape: the composite branch of
   `_name_candidates` descends `("inputs", "outputs")` (:493-505), suite
   17 `17-action-io-description-space-hash` (:1271-1365), self-test
   prints 17 (scratch-verified above).
2. **The walk's mechanics for the trigger subtree (probe-verified,
   probe A, 2026-12-24).** In the COMPOSE tree (what `_name_candidates`
   walks — not the parsed doc), a bare `on:` key composes as
   `ScalarNode(value='on', tag='tag:yaml.org,2002:bool')` — the bool tag
   is irrelevant to `_mapping_value_node` (:457-464), which matches
   `key_node.value == "on"`; a quoted `"on":` composes to the same
   value with a str tag and matches identically. The trigger mapping's
   children are the event keys; `workflow_dispatch:`/`workflow_call:`
   with a mapping cfg compose to MappingNodes; `workflow_dispatch:` with
   a NULL cfg composes to a ScalarNode; `on: push` (scalar form) and
   `on: [push, …]` (sequence) compose to non-mapping nodes. So the
   descent is: `_mapping_value_node(root, "on")` → isinstance-MappingNode
   guard → `for event in ("workflow_dispatch", "workflow_call")` →
   `_mapping_value_node(on_node, event)` → isinstance-MappingNode guard →
   `_mapping_value_node(event_node, "inputs")` → isinstance-MappingNode
   guard → the same per-id entry walk #2342's descent uses
   (`id_node`/`entry_node` Scalar+Mapping guard →
   `_mapping_value_node(entry_node, "description")`). The guards make
   every degenerate shape (scalar `on:`, list `on:`, null trigger cfg,
   missing `inputs:`, non-mapping entries) a silent skip — probe A
   printed the node types for all five shapes; the scratch GREEN run
   (premise 9) proves no crash on the whole fixture suite.
   `_mapping_value_node` returns the FIRST `on`-valued key, so a file
   carrying both spellings scans the first — such a file is already
   flagged `duplicate-on` by `_check_on_trigger` (:303-305); fixtures
   avoid it (and the probe D-lane variant proved the quoted spelling
   scans identically: same two violations).
3. **The trigger descent is a DIFFERENT walk region from #2342's
   composite descent — no shared candidate, no shared line.** The
   composite branch sits behind `if composite:` with an early `return`
   (:492-509); `lint_workflow` calls
   `_check_name_space_hash(..., composite=False)` (:595) and
   `lint_action` with `composite=True` (:668) — a workflow file never
   executes the composite branch and vice versa. The two descents also
   share zero lookup keys: composite reads the ROOT's
   `inputs:`/`outputs:`; the trigger descent reads `on:` → event →
   `inputs:`. Bite-proof from the scratch run (premise 9): removing
   either trigger event from the NEW loop redds ONLY suite 18 while
   suite 17 stays green; the composite descent is byte-untouched by
   this chunk (R2).
4. **The hazard on the current tree: two trigger input descriptions,
   both QUOTED and safe by construction; zero trips; no fix rides the
   chunk.** Probe B+C (2026-12-24, PyYAML compose over all 8 workflows,
   walking `on:` → event → `inputs:` → per-id `description:` nodes and
   applying the exact `_scan_name_scalar` semantics): **2 candidates
   scanned, 0 hits**. Shapes: `.github/workflows/release.yml:14` —
   `on.workflow_dispatch.inputs.dry_run.description`, style `'"'`,
   single line, raw `'"Build + package + upload artifacts only (no
   Release)"'`; `.github/workflows/mutation-testing.yml:75` —
   `on.workflow_dispatch.inputs.scope.description`, style `'"'`,
   single line, raw `'"Sweep scope (delta needs a baseline ref; the
   first run falls back to complete)"'`. Both quoted → the scan's
   quoted-style skip (:538-539) drops them. The tree carries NO
   `workflow_call:` trigger at all (grep: no hits in
   `.github/workflows/` or `.github/actions/`) — the workflow_call half
   of R1-1 is purely preventive. **Consequence: no fix rides this
   chunk** — the tree needs nothing quoted or moved.
5. **The hazard class itself is live (probe D, 2026-12-24).** A
   workflow_dispatch input written as the PLAIN scalar
   `description: Sweep scope (probe + #1671 retry)` composes to
   `ScalarNode(style=None, value='Sweep scope (probe +')` — the tail is
   lost at parse time, before any rule or GitHub dialog reads it; the
   raw slice at the scalar's start mark still carries
   `'Sweep scope (probe + #1671 retry)'` and contains ` #`. The
   widened walk flags it on the description's own line (scratch
   violation, premise 9: `wf.yml:6 [name-space-hash]:
   on.workflow_dispatch.inputs.probe.description: ' #' truncates name
   'Optional probe command (see' (raw: 'Optional probe command (see
   #1671 for the contract)')`). This is the #2245 class the rule
   family exists for, one branch over from #2342's.
6. **The trigger input keys are accepted workflow schema context, and
   nothing reads inside a trigger cfg.** `WORKFLOW_TOP_LEVEL_KEYS`
   (:59-71) contains `name`, `run-name`, `on`, `True` (the PyYAML 1.1
   bare-`on:` note, :64), `permissions`, `env`, `defaults`,
   `concurrency`, `jobs` — no new unknown-key risk from any fixture
   spelled with `name:`/`on:`/`jobs:` only. `KNOWN_EVENTS` (:73-108)
   contains `workflow_call` and `workflow_dispatch` — no
   `unknown-on-event`. `_check_on_trigger` (:300-369) validates only
   the event SET, the mapping non-emptiness, `schedule:`'s cron list,
   and that each non-null cfg is a dict (:356-363) — **it never reads
   inside a trigger cfg mapping**, so `inputs:` shapes of any kind
   (descriptions, `required:`, `default:`, `type:`, `options:`) emit
   no violation there. Job- and step-level rules are avoided by the
   house minimal job (`jobs:` with one `j:` having `runs-on:` +
   `steps:` with a single `run:` step — `JOB_KEYS` :111-134,
   `WORKFLOW_STEP_KEYS` :136-150, shell required only for composite
   steps :447-449). `lint_action`'s rules for the composite boundary
   fixture are the suite-17 shapes (unknown-action-top-level-key,
   invalid-action-runs, missing-steps, composite shell, the composite
   descent) — all avoided by the proven-clean fixture text.
7. **False-positive edges carry over unchanged — mechanically, and
   scratch-proven at the trigger level.** The same
   `_scan_name_scalar` (:525-549) classifies every candidate
   regardless of which walk region yielded it, so #2280/#2324/#2342's
   probed edges apply to the trigger descriptions with zero
   modification: quoted (`"…"`) → skip; block (`|`/`>`) → skip;
   empty value (`description: #hashtag`) → skip; plain single-line
   with ` #` → FLAG on that line; plain multi-line with the ` #` on a
   continuation line → FLAG on that line (raw slice from column 0);
   plain `${{ }}` expressions are NOT exempt → FLAG (suite 10 pins the
   same at step level). The scratch bite matrix exercised the
   skip-list directly (premise 9 B4/B5/B6: dropping the quoted, block,
   or empty skip redds suite 18's negatives alongside 16/17/10's).
8. **What the walk must NOT yield — the neighbouring keys.** Only the
   `description:` key under each trigger input entry is a candidate:
   `required:`, `default:`, `type:`, `options:` never yield (they are
   machine data, not display prose; same ruling as #2342's premise 7
   for `default:`/`value:`). The suite's non-candidate negative file
   carries trailing comments on `default:` and a populated
   `type: choice` + `options:` block — if the walk wrongly yielded any
   of them, each would flag and the exact-Counter would fail (the
   negative's teeth; structural, no dedicated bite cycle — matching
   #2342's precedent of not biting defensive shape guards). Composite
   action descriptions likewise never yield from THIS descent (R2:
   different branch, different files); suite 18's composite boundary
   fixture stays clean and emits nothing (scratch-proven).
9. **The fixture suite is exact-Counter-clean and the whole proof
   matrix ran on scratch copies (probe E, 2026-12-24).** Planner built
   `/var/tmp/tb2345-probe/scratch_red.py` (lane script + suite 18
   only) and `/var/tmp/tb2345-probe/scratch_green.py` (+ the §3
   descent) and ran `python3 -I -B <scratch> --self-test`:
   - RED: exit 1,
     `check-workflows self-test FAIL: 18-trigger-input-description-space-hash: expected [(('.github/workflows/trigger-desc-space-hash.yml', 'name-space-hash'), 2)], got [] (details: [])`;
   - GREEN: exit 0, `check-workflows self-test: ALL PASS (18 fixture
     suites)` — **suites 1–17 all stayed green** (no other failure
     line), so no existing expectation churns under the widened walk;
   - bites B1–B6 (§6): B1 (emission literal renamed) redds 10, 16, 17
     AND 18; B2 (`"workflow_dispatch"` dropped from the tuple) redds
     ONLY 18 with one tuple missing; B3 (`"workflow_call"` dropped)
     redds ONLY 18 with the other tuple missing; B4/B5/B6 (quoted /
     block / empty skip dropped) redds 18's negatives alongside
     10/16/17's;
   - exact violation rendering (probe on `lint_repo` via the GREEN
     scratch): `.github/workflows/trigger-desc-space-hash.yml:6
     [name-space-hash]: on.workflow_dispatch.inputs.probe.description:
     ' #' truncates name 'Optional probe command (see' (raw: 'Optional
     probe command (see #1671 for the contract)')` and `:12 …
     on.workflow_call.inputs.scope.description: ' #' truncates name
     'Sweep scope (probe +' (raw: 'Sweep scope (probe + #1671 retry)')`
     — the location prefix is the house root-relative dotted path
     `on.<event>.inputs.<id>.description`, `Violation.format()`
     (:181-187) unchanged;
   - the #2342 implementer's fixture lessons, re-demonstrated on the
     scratch: an action-only fixture repo trips the repo-wide
     `no-workflows` (`(('.github/workflows', 'no-workflows'), 1)`) —
     suite 18's positives file is a WORKFLOW, so the fixture repo
     always has a workflow and the violation cannot fire; a `uses:` of
     a local action absent from the fixture set trips
     `missing-local-uses` (:251-297) — no fixture carries any `uses:`
     at all (all steps are `run:` steps);
   - the quoted-`"on":` spelling variant scans identically (2
     violations, no `duplicate-on` with a single spelling present).
10. **The ci.yml and docstring surfaces this chunk edits are exactly
    three comment/doc regions + one suite block.** Module-docstring
    bullet :30-36 (currently names `#2280`, `#2324`, `#2342` and the
    candidate key list ending at the composite input/output
    descriptions); `_name_candidates`' docstring out-of-scope sentence
    :484-486 (currently: "``with:``/``env:`` values and the
    workflow-trigger input descriptions
    (``on.workflow_dispatch``/``on.workflow_call``) stay out of scope
    (#2345)." — the documented TODO this chunk resolves);
    `_check_name_space_hash`'s docstring :555-566; ci.yml lint-step
    comment :181-188 (the space-hash bullet at :186-188 ends with
    `an action name/description, or an action input/output
    description (#2280, #2324, #2342).`), run block :190-192
    byte-identical. Suite 18 inserts after suite 17 (ends :1365),
    immediately before the `if failures:` block (:1367).
11. **Chunk class**: code (a Python walk widening + fixtures) → the
    full three-stage protocol (`docs/agent_dispatch.org` §7: "Feature
    chunks (any code) always get the full protocol"; compression is
    reserved for tiny docs-only chunks). Size S: ~16 added lines in the
    walk + 3 docstring regions + the module-docstring bullet + one
    ci.yml comment block + one ~90-line fixture suite; **no count line
    touched** (the count is computed since #2340, premise 1). Stage 3
    carries real verification value (the bite matrix and the
    no-massaged-expectations check, §6).
12. **Already filed, do not re-file**: #2280 (the rule's origin),
    #2323/#2324/#2340 (landed siblings), #2342 (the sibling chunk this
    one is gated on — its plan §10 and PR body name #2345 as the
    deliberately excluded remainder; that remainder is THIS chunk).
    This plan opens NO new backlog issue: every out-of-scope idea met
    on the way (a shared descent helper — R2's rejected alternative;
    scanning `with:`/`env:`/`author:`/`branding:`) is a rejected
    ruling alternative or a recorded scope boundary of the
    #2280/#2324 rulings, not a discovered defect (the #2340 plan §10
    precedent: rejected alternatives are not filed).

## 3. The widened walk's contract (§2 premises are binding; do not re-derive)

One widened walk, one violation code, zero new codes, zero count-line
touch.

- **Scope (per R1's and R2's recorded answers — options 1 and 1)**: the
  WORKFLOW branch of `_name_candidates` gains, immediately before the
  `jobs:` walk (after the composite branch's `return`, :509-510), ONE
  loop over the two trigger events:

  ```python
  on_node = _mapping_value_node(root, "on")
  if isinstance(on_node, yaml.MappingNode):
      for event in ("workflow_dispatch", "workflow_call"):
          event_node = _mapping_value_node(on_node, event)
          if not isinstance(event_node, yaml.MappingNode):
              continue  # absent, null, or a non-mapping trigger: nothing to descend
          inputs_node = _mapping_value_node(event_node, "inputs")
          if not isinstance(inputs_node, yaml.MappingNode):
              continue  # trigger without inputs: nothing to descend
          for id_node, entry_node in inputs_node.value:
              if not (
                  isinstance(id_node, yaml.ScalarNode)
                  and isinstance(entry_node, yaml.MappingNode)
              ):
                  continue  # exotic key / non-mapping entry cannot carry a description
              description_node = _mapping_value_node(entry_node, "description")
              if description_node is not None:
                  yield f"on.{event}.inputs.{id_node.value}.description", description_node
  ```

  Each yielded with the house location = the root-relative dotted path
  `on.<event>.inputs.<id>.description` (the same house style as
  `jobs.<id>.steps[<i>]` and #2342's `inputs.<id>.description` — the
  `on.` segment is what disambiguates it from the composite spelling).
  The generator's internal order is free (the harness compares
  `Counter((path, code))`, order-insensitive). Nothing else joins: not
  `with:`/`env:` values, not `author:`/`branding:`, not
  `required:`/`default:`/`type:`/`options:` (premise 8), not the
  composite branch's own inputs/outputs descent (#2342, byte-untouched
  per R2), not `schedule:`/`push:`/any other trigger's internals (only
  the two events in the tuple).
- **Detection**: unchanged. The same `_scan_name_scalar` (:525-549)
  classifies every candidate; **that function stays byte-untouched** —
  the widening is only the candidate set.
- **Code**: shared `name-space-hash` (no new emission site; the literal
  at :582 is the only emitter) — per the #2324/#2342 rulings, applied
  not re-asked.
- **Violations**: one per candidate with a hit (the first ` #`),
  `Violation.line` set as today; a violation reads e.g.
  `wf.yml:6 [name-space-hash]: on.workflow_dispatch.inputs.probe.description: ' #'
  truncates name 'Optional probe command (see' (raw: 'Optional probe
  command (see #1671 for the contract)')` (scratch-rendered, premise 9)
  — the dotted path is the location prefix, so triage granularity needs
  no second code.
- **Docstrings moved with the code** (comments state constraints): the
  `_name_candidates` docstring's out-of-scope sentence (:484-486) is
  replaced — the trigger input descriptions are now candidates;
  `with:`/`env:` values remain out of scope; the composite
  `inputs.`/`outputs.` clause stays (#2342's); the candidate list
  gains the trigger descriptions. `_check_name_space_hash`'s docstring
  (:555-566) and the module-docstring bullet (:30-36) gain the trigger
  input descriptions + `#2345`.
- **Count**: NOT touched — the ALL PASS print is computed from
  `run_case` since #2340 (:720-728, :1371); adding suite 18 moves the
  printed number to 18 by itself.
- **Compose failures**: silent return (:570-573) — unchanged
  (`yaml-error`/`duplicate-key` already reported the file).

## 4. The whole allowed diff

1. `scripts/check-workflows.py`:
   - the module docstring's #2280/#2324/#2342 bullet (:30-36) now names
     the workflow-trigger input descriptions + `#2345`;
   - `_name_candidates` (:476-523) + its docstring: the WORKFLOW-branch
     trigger descent (§3), inserted immediately before the `jobs:` walk
     (:510); the docstring's out-of-scope sentence (:484-486) replaced
     per §3; the composite branch (:492-509) byte-untouched (R2);
   - `_check_name_space_hash` docstring (:555-566): the trigger input
     descriptions + `#2345`;
   - `_self_test`: ONE new suite `18-trigger-input-description-space-hash`
     (§5), inserted after suite 17 (ends :1365), immediately before the
     `if failures:` block (:1367); the suite comment cites #2345;
   - **NOT touched**: `_scan_name_scalar` (:525-549, byte-identical),
     the composite branch's descent (:493-505, byte-identical — R2),
     `_check_name_space_hash`'s emission logic, the ALL PASS print and
     the `suites` counter (:720-728, :1367-1372 — the count stays
     computed), every other rule, the loader, every pre-existing suite
     and expectation.
2. `.github/workflows/ci.yml`: comment-only — the lint step's comment
   (:181-188; the space-hash bullet at :186-188) gains the trigger
   descriptions, e.g.
   `# and a ' #' truncating a step/job/workflow-name/run-name value,`,
   `# an action name/description, an action input/output description,`
   `# or a workflow-trigger input description (#2280, #2324, #2342,`
   `# #2345).`. The `run:` block (:190-192) stays byte-identical.
3. This plan file (already landed by stage 1).

**Non-goals**: no new violation code; no shared descent helper (R2);
no `_scan_name_scalar` byte; no composite-branch byte; no count-line
byte (computed since #2340); no `with:`/`env:`/`author:`/`branding:`
scanning; no ci.yml run-block or job-wiring change; no other lint rule
touched; no Rust byte anywhere (no Cargo.toml/lock/.rs change — the
PR's required Rust checks run on CI unchanged).

## 5. Named tests (self-test suite `18-trigger-input-description-space-hash`)

One new `run_case` in `_self_test`, FOUR files (suite 17's granularity:
its landed shape is 1 clean workflow + 4 action fixtures; this suite
mirrors it with 3 workflow fixtures + 1 clean composite boundary
fixture — the positives file being a workflow keeps the repo-wide
`no-workflows` violation structurally out, premise 9). Asserted code:
the EXISTING `name-space-hash` only — no new code (the
#2324/#2342 rulings). Expected self-test line after this chunk:
`check-workflows self-test: ALL PASS (18 fixture suites)` (computed —
no count line touched). Expected repo lint line (unchanged tree,
premise 4): `workflow lint: clean (8 workflow(s), 3 composite
action(s))`. The suite's comment cites #2345 and names the WALK
(suites 10/16/17 pin the scan's skip-list at step / top-level /
composite-nested level; this suite pins the WORKFLOW branch's descent
into the trigger subtree).

- `.github/workflows/trigger-desc-space-hash.yml` — POSITIVES on both
  triggers: `on:` mapping with `workflow_dispatch:` → `inputs: probe:`
  carrying `description: Optional probe command (see #1671 for the
  contract)` (plain; also `required: false`, `default: probe`) →1, and
  `workflow_call:` → `inputs: scope:` carrying
  `description: Sweep scope (probe + #1671 retry)` (plain; also
  `required: false`, `default: full`) →1; root `name:` clean plain; one
  minimal valid job (`runs-on: ubuntu-latest`, one `- run: echo hi`
  step). Expected: `(path, "name-space-hash")` **×2** — both triggers
  flag through the new descent (scratch-verified, premise 9).
- `.github/workflows/trigger-desc-neg-quoted-empty.yml` — NEGATIVES for
  the shared skip-list at the trigger level: the dispatch input
  description QUOTED containing ` #` (`description: "Packages to
  install (probe + #1671)"` — the release.yml:14 idiom, premise 4) and
  the call input description EMPTY with an inline comment
  (`description: #hashtag`). Expected: **no violations** — quoted and
  empty-value skips carry into the trigger level (scratch B4/B6 bite
  these).
- `.github/workflows/trigger-desc-neg-block-noncandidate.yml` —
  NEGATIVES for the block skip and the non-candidate keys (premise 8):
  the dispatch input description a `>-` BLOCK scalar whose content
  carries ` #1671` and ` #2227` (the install-build-deps idiom), plus
  `required: true`, `type: choice`, and a populated
  `options:` list (`- probe` / `- full`); the call input description
  clean plain with `default: sweep everything # a trailing comment on a
  non-candidate key`. Expected: **no violations** — the block scalar is
  skipped; `required:`/`type:`/`options:`/`default:` never yield (a
  wrong-key yield would flag the trailing comment and fail the
  exact-Counter — the negative's teeth).
- `.github/actions/trigger-desc-neg-composite/action.yml` — the
  #2342-boundary negative: a clean composite action (root `name:`
  plain, root `description:` clean plain, one input with a clean plain
  description + `required: false` + `default: ''`, one composite step
  `shell: bash` + `run: echo hi`). Expected: **no violations** —
  composite descriptions remain #2342's descent's candidates (suite 17
  pins them positively); this file proves the workflow-side widening
  adds nothing on them and no double-reporting exists (scratch-proven:
  the GREEN Counter is exactly the two positives tuples).

Exact fixture texts: stage 2 types them verbatim from this section
(the texts above are the scratch-proven bytes; every YAML content line
that mentions a hash reference is either inside the intended positives,
quoted, block, or a non-candidate key's comment — no accidental ` #`
in any plain candidate). Exact `expected_codes` (the harness compares
`Counter((path, code))` exactly — `run_case`, :722-744):

```python
[
    (".github/workflows/trigger-desc-space-hash.yml", "name-space-hash"),
    (".github/workflows/trigger-desc-space-hash.yml", "name-space-hash"),
]
```

All four fixture shapes were scratch-proven end to end (premise 9).

## 6. Proof protocol (RED-first) and bite inventory

1. **RED** — on the post-#2342 base (the entry gate, §1): land ONLY the
   suite-18 fixture (walk untouched; NO count edit — computed); run
   `python3 -B scripts/check-workflows.py --self-test`; it must FAIL
   with exactly the scratch-measured line (premise 9):
   `check-workflows self-test FAIL: 18-trigger-input-description-space-hash: expected [(('.github/workflows/trigger-desc-space-hash.yml', 'name-space-hash'), 2)], got [] (details: [])`
   — the positives file emits nothing because the walk does not descend
   into the trigger subtree yet. Quote the run (with
   `cmd; echo exit=$?`, no pipes) in the commit body.
2. **GREEN** — widen the walk per §3; `--self-test` prints
   `check-workflows self-test: ALL PASS (18 fixture suites)`;
   `python3 -B scripts/check-workflows.py` is clean over the real tree
   (premise 4: 0 trips). Quote both runs in the commit body.
3. **Bites** (after COMMITTING — each cycle makes ONE temporary edit,
   runs the self-test, captures the FAIL lines, restores with
   `git checkout -- scripts/check-workflows.py`, confirming the next
   cycle starts from the committed state; nothing left behind — final
   `git status` clean, final diff == §4, final self-test ALL PASS 18;
   scratch-measured expectations, premise 9):
   - **B1 (assertion bite)**: rename the emission literal
     `"name-space-hash"` (:582) → `"name-space-hash-x"` → suites 10,
     16, 17 AND 18 FAIL (all four assert the code) — proves suite 18
     asserts the code through its own candidates.
   - **B2 (workflow_dispatch bite)**: drop `"workflow_dispatch"` from
     the event tuple → suite 18 FAILs with ONE tuple missing (the
     scope/call tuple survives); suites 10, 16, 17 stay green — proves
     the NEW workflow-side descent bites while the landed sibling
     suites stay green (the brief's required bite shape).
   - **B3 (workflow_call bite)**: drop `"workflow_call"` from the tuple
     → suite 18 FAILs with the OTHER tuple missing; suites 10, 16, 17
     stay green — proves both arms of the descent are independently
     load-bearing (suite 18's two tuples come from DIFFERENT events).
   - **B4 (quoted skip at the trigger level)**: drop the quoted-style
     skip (:538-539) → suite 18's `trigger-desc-neg-quoted-empty.yml`
     gains a tuple; suites 10/16/17's negatives redden too — proves the
     skip pins across all four key generations.
   - **B5 (block skip at the trigger level)**: drop the block-style
     skip (:536-537) → suite 18's `trigger-desc-neg-block-noncandidate.yml`
     gains a tuple; suites 10/16/17's negatives redden too.
   - **B6 (empty-value skip at the trigger level)**: drop the
     empty-value skip (:540-541) → suite 18's
     `trigger-desc-neg-quoted-empty.yml` gains a tuple; suites
     10/16/17's negatives redden too.
   The descent's three isinstance guards (on-node, event-node,
   inputs-node) and the entry guard are defensive (premise 2:
   probe-verified no-crash on every degenerate shape; the house leaves
   the analogous guards unpinned — #2342's §6 precedent) — no bite for
   them; B2/B3 bite the observable surface, and the non-candidate
   negative bites any wrong-key yield structurally (premise 8).

## 7. Gates (stage 2 re-runs; stage 3 re-runs after the rebase)

- `python3 -B scripts/check-workflows.py --self-test` →
  `check-workflows self-test: ALL PASS (18 fixture suites)`, exit 0
  (computed — the count line itself untouched);
- `python3 -B scripts/check-workflows.py` →
  `workflow lint: clean (8 workflow(s), 3 composite action(s))`,
  exit 0;
- pre-commit hooks on every commit, never `--no-verify`. The hook's
  clippy step **skips by design**: the staged diff carries no
  Rust-relevant path (`.py`/`.yml`/`.md` all fail the
  `\.rs$|Cargo\.(toml|lock)$|\.cargo/` grep,
  `scripts/commit-clippy-mode.sh:72-75`) and this lane's scheme-D
  target dir has never built, so the #2211 skip verdict applies
  (`scripts/commit-clippy-mode.sh:29-39` mode doc, `:119-125` the skip
  emission) — the hook's other steps still run;
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing; uniform gate spelling, mirrors #2280's/#2323's/
  #2324's/#2342's plans' gate sections);
- ShellCheck: **n/a** (no `.sh`/`.githooks` byte); `cargo deny check`:
  **n/a** (no `Cargo.toml`/`Cargo.lock` byte; the widening needs only
  the stdlib and the already-imported PyYAML — no new dependency, the
  lint job provisions python3-yaml as fallback, ci.yml:168-176);
  SonarCloud duplication stand-in (`dupscan.py`): **n/a** for this
  chunk's diff (only `.rs` is analysed; the diff is `.py`/`.yml`/`.md`)
  — no expected counted line either way;
- **the workspace suite is NOT run locally and no coverage trio runs**
  — this chunk has no Rust byte, so CI's Test Execution and Code
  Coverage jobs are the oracle. Rule relied on:
  `docs/agent_dispatch.org` §2 (the coverage trio never runs inside a
  subagent; CI's Code Coverage check is authoritative on the PR) plus
  the house precedent wording —
  `.artifacts/plans/2026-12-23-plan-regen-helper-citation-plan.md`
  §"Gates (a compressed chunk)" (:69-74): "The workspace suite is not
  run locally (no Rust byte); CI's Test Execution job is the oracle",
  and the #2324/#2342 plans §7 (same lane, also Python-only);
- **no `cargo mutants`** — mutations only in dedicated mutation work
  (operator ruling 2026-12-16, AGENTS §10); `cargo mutants --list`
  also n/a (no accept-list coordinates here);
- the PR's own `check` job re-runs the widened rule + self-test against
  the real tree — that green step is the live proof.

## 8. Merge class & completion bookkeeping

**Merge class: internal-only — merged on green** (CI configuration +
Python lint only; nothing a user of the app can see). Stage 3 opens the
PR; the dispatcher watches checks, verifies `mergeStateStatus CLEAN`,
tears the worktree down, and closes #2345 at merge (`Closes #2345` in
the PR body — this chunk's own issue ONLY). Related, untouched, named
as related in the PR body: **#2280** (the rule's origin),
**#2324** (the top-level-key widening — merged), **#2340** (the
computed suite count — merged), **#2342** (the composite input/output
descent — lands first as PR #2348; its PR body and plan §10 name #2345
as the deliberately excluded remainder, and THIS chunk is that remainder
landing). No backlog annotations move; no ADR, no docs/architecture.org
or README amendment (the lint is documented only in its module
docstring and the ci.yml step comment — both updated by this chunk,
§4). The dispatcher records R1's and R2's answers on #2345 before
dispatching stage 2.

## 9. Stage prompts

### Prompt 2 (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for the single chunk of the
workflow-lint space-hash widening dispatch (issue #2345), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-space-hash-trigger-input-descriptions-2026-12-24
(branch ci/workflow-lint-space-hash-trigger-input-descriptions-2026-12-24).
Your shell's cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in
/home/viktoria/src/taskboard (stale checkout, stale scripts). Read
first: .artifacts/templates/stage-digests/implementer.md, AGENTS.md,
docs/agent_dispatch.org (§2 long-command discipline, §6 worktree
hygiene, §7 chunk sizing), then the plan
.artifacts/plans/2026-12-24-workflow-lint-space-hash-trigger-input-descriptions-plan.md
— its premises (§2), contract (§3), allowed diff (§4), named tests
(§5), proof protocol (§6) and gates (§7) are normative. The dispatcher
resolved plan rulings R1 and R2 to: <QUOTE THE DISPATCHER'S RECORD>.
Implement exactly that.

ENTRY GATE (do this FIRST, in this order):
1. git rev-parse --abbrev-ref HEAD && git status --short (expect the
   branch and a clean tree carrying the stage-1 plan commit).
2. git fetch origin --prune && git rebase origin/main (absorbs
   everything that landed on main, #2342's landing included; the
   branch carries only the docs(plan) commit, so the replay is
   trivial; resolve nothing unless a real conflict appears).
3. python3 -B scripts/check-workflows.py --self-test; echo exit=$?
   — must print "check-workflows self-test: ALL PASS (17 fixture
   suites)" with exit 0.
4. git grep -n 'for section in ("inputs", "outputs")' --
   scripts/check-workflows.py — must hit exactly once (#2342's
   composite-branch descent).
Anything else is a STOP: a FAIL, or a count that is not 17 (16 = #2342
NOT merged yet — the gate exists to catch exactly this; 18+ with this
chunk absent from git log = a sibling suite landed first, the
dispatcher re-baselines the numbering; 18+ with this chunk's subject in
the base's history = already landed), or a grep miss. Report to the
dispatcher — do not rebase again on your own, do not improvise.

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
1. The ENTRY GATE above.
2. RED: add ONLY the self-test suite
   18-trigger-input-description-space-hash per plan §5 (four files,
   expected_codes verbatim; suite comment citing #2345; inserted after
   suite 17, before the `if failures:` block). Touch NOTHING else — in
   particular NO count edit (the ALL PASS count is computed since
   #2340; adding the suite moves it to 18 by itself). Run python3 -B
   scripts/check-workflows.py --self-test; echo exit=$? and capture the
   FAIL naming 18-trigger-input-description-space-hash with
   got [] (details: []) — that is the RED evidence, measured by the
   planner as:
   check-workflows self-test FAIL: 18-trigger-input-description-space-hash: expected [(('.github/workflows/trigger-desc-space-hash.yml', 'name-space-hash'), 2)], got [] (details: [])
3. GREEN: widen the walk exactly per plan §3 — the WORKFLOW-branch
   trigger descent (the one loop over ("workflow_dispatch",
   "workflow_call"), inserted immediately before the `jobs:` walk),
   the _name_candidates docstring, the _check_name_space_hash
   docstring, the module-docstring bullet. _scan_name_scalar stays
   BYTE-UNTOUCHED (the skip-list is shared); the COMPOSITE branch's
   inputs/outputs descent stays byte-untouched (R2 — #2342's landed
   code); do not add a new violation code; do not yield
   required:/default:/type:/options: (only description: is the
   candidate key, plan §2 premise 8); do not special-case anything (a
   plain ${{ }} expression containing ' #' IS truncated — it must
   flag, plan §2 premise 7). Re-run --self-test (expect "ALL PASS (18
   fixture suites)") and python3 -B scripts/check-workflows.py (expect
   clean, 8 workflows + 3 actions) — that is the GREEN evidence.
4. The ci.yml comment block per plan §4 item 2 (comment-only; run
   block byte-identical).
5. Gates per plan §7: the two Python commands above plus
   scripts/memory-gate.sh --preflight cargo fmt --all -- --check. The
   commit stages no Rust-relevant path, so the pre-commit hook's
   clippy step skips per #2211 (scripts/commit-clippy-mode.sh:72-75,
   :119-125) — never bypass it.
6. Commit as ONE standalone commit (rebase-merge hygiene):
   ci(lint): the workflow lint's space-hash rule covers the workflow-trigger input descriptions (#2345)
   with a body quoting the RED run and the GREEN runs plus the bite
   inventory (plan §6). Amending beats follow-ups.
7. BITE MATRIX (after the commit, per plan §6 item 3): six cycles,
   each = make ONE temporary edit, run python3 -B
   scripts/check-workflows.py --self-test, capture the FAIL line(s)
   and exit code (`cmd; echo exit=$?`, no pipes), restore with
   git checkout -- scripts/check-workflows.py (safe: everything
   precious is committed):
   B1 rename the emission literal "name-space-hash" at its emission
      site to "name-space-hash-x" (suites 10, 16, 17 AND 18 fail);
   B2 drop "workflow_dispatch" from the event tuple (suite 18 fails
      with ONE tuple missing; 10/16/17 green);
   B3 drop "workflow_call" from the event tuple (suite 18 fails with
      the OTHER tuple missing; 10/16/17 green);
   B4 drop the quoted-style skip (suite 18's trigger-desc-neg-quoted-empty
      gains a tuple; suites 10/16/17's negatives fail too);
   B5 drop the block-style skip (suite 18's
      trigger-desc-neg-block-noncandidate gains a tuple; suites
      10/16/17's negatives fail too);
   B6 drop the empty-value skip (suite 18's trigger-desc-neg-quoted-empty
      gains a tuple; suites 10/16/17's negatives fail too).
   Verify after the last cycle: git status clean, git diff
   origin/main..HEAD == plan §4, self-test ALL PASS 18, exit 0 again.
8. No push, no PR — shipping is stage 3's job. Backlog duty: any
   out-of-scope finding becomes a backlog: issue or a comment on an
   existing one (search first with gh issue list --repo
   D4id4los/taskboard --search "<keywords>" --state all --limit 20),
   report the numbers. Known and already filed — do not re-file:
   #2280, #2323, #2324, #2340, #2342.

Report: the R1/R2 answers you implemented, the entry-gate output (the
count and the grep hit you found), RED output, GREEN output, the six
bite FAIL lines with exit codes, gate results, the exact diff shape vs
plan §4, any deviation with its reason. Your last message before
stopping IS the evidence handoff for stage 3.
```

### Prompt 3 (review + ship) — paste-ready

```text
You are the stage-3 REVIEW agent for the single chunk of the
workflow-lint space-hash widening dispatch (issue #2345), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-space-hash-trigger-input-descriptions-2026-12-24
(branch ci/workflow-lint-space-hash-trigger-input-descriptions-2026-12-24).
Your shell's cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in
/home/viktoria/src/taskboard. Read first:
.artifacts/templates/stage-digests/reviewer.md, AGENTS.md,
docs/agent_dispatch.org, the plan
.artifacts/plans/2026-12-24-workflow-lint-space-hash-trigger-input-descriptions-plan.md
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
checks-watch, mergeStateStatus CLEAN, teardown, and the #2345 closure.

Work in this order:
1. git fetch origin --prune, then rebase the branch onto origin/main
   (AGENTS §8 rebase dance; resolve only real conflicts — #2342's
   landing is expected in the new base; the sequencer replays skip the
   pre-commit hook — re-run the hook-equivalent gates at the rewritten
   tip: scripts/memory-gate.sh --preflight cargo fmt --all -- --check
   and the plan §7 Python gates). If history rewrote, push
   --force-with-lease.
2. Review the full branch diff (git diff origin/main...HEAD after the
   rebase) against the plan: the diff is EXACTLY plan §4
   (check-workflows.py: the module-docstring bullet, the
   WORKFLOW-branch trigger descent + the three docstring regions,
   suite 18; ci.yml: one comment block; the plan file);
   _scan_name_scalar byte-untouched (git diff must show no hunk
   touching lines 525-549's function body); #2342's composite-branch
   descent byte-untouched (no hunk inside lines 492-509); the ALL PASS
   print and the suites counter byte-untouched (no count line — the
   count is computed since #2340); no new violation code (the only
   emitter stays the literal in _check_name_space_hash); no existing
   suite or expectation weakened or edited; the ci.yml change is
   comment-only (run block byte-identical); no text assertions beyond
   the harness's existing (path, code) Counter comparison; no Rust
   byte anywhere.
3. Chunk-specific traps (from plan §2/§3): a re-derivation that edits
   _scan_name_scalar instead of the walk (the widening is ONLY the
   candidate set — the scan is key-agnostic and shared); the descent
   added to the WRONG branch or OUTSIDE the composite/workflow split
   (it must sit in the WORKFLOW branch, immediately before the `jobs:`
   walk — the composite branch returns early at :509; a descent
   reachable from action files is a structural bug); a shared-helper
   refactor of #2342's descent (R2's recorded answer governs — the
   default R2-1 forbids any edit to the composite branch); yielding
   non-description keys (required:/default:/type:/options: must never
   yield — plan §2 premise 8); a location prefix that is not the
   dotted root-relative path (the detail reads
   "on.workflow_dispatch.inputs.<id>.description: ' #' truncates ...",
   plan §2 premise 9); touching the ALL PASS print or the suites
   counter (the count is computed — adding suite 18 must move it to 18
   with zero code on that line); suite 18's expectations massaged to
   fit observed output (they equal plan §5's list verbatim — a
   mismatch is a finding about the walk, resolved by fixing the CODE,
   never the expectation); scope creep into with:/env:/author:/
   branding: or any other trigger's internals.
4. Verify the bite evidence: stage 2's six FAIL outputs match plan §6's
   B1-B6 (B2 and B3 must leave suites 10, 16 and 17 green — that is
   what proves the NEW descent bites rather than the old candidates;
   B1 fails all four code-asserting suites); the committed tree
   contains no -x literal and no deleted-tuple remnant (git grep --
   '-x"' and read the final diff). Spot-verify one bite yourself if any
   doubt.
5. Re-run the §7 gates; any failure is a finding — fix on the branch
   (amend the single commit; no duplicate-subject fixups), re-quote
   evidence.
6. Ship: push the branch, open the PR to main with gh. PR body:
   summary, the RED/GREEN evidence block (stage 2's, verified), the
   six bites, "Closes #2345" (this chunk's own issue ONLY — name
   #2280, #2324, #2340, #2342 as related, untouched by this PR), and a
   pointer to the plan path.
7. Report: verdict, findings (functional + code-quality mandate
   below), what you fixed, PR URL, pushed sha. Do not wait for checks;
   do not remove the worktree.

Code-quality mandate (applies to you): beyond functional review,
evaluate (a) code quality: naming, comment discipline (comments state
constraints, not narration), idiomatic use of the existing PyYAML
compose idiom (_mapping_value_node reuse, the one-loop house style the
#2324/#2342 reviews kept, no new parse machinery), no dead code or
speculative generality, test quality per AGENTS §5 (structural facts,
not text assertions — the harness asserts (path, code) counters only);
(b) the Single Responsibility Principle: the lint's rules stay small,
typed, independently fixture-backed — a walk that reaches beyond
plan §3's scope (non-description keys, the composite branch, other
triggers' internals, with:/env:/author:/branding:) is an SRP
violation; (c) a single level of abstraction per function body: the
walk yields candidates, the scan classifies one scalar, the check
emits violations — never mixed. Findings are fixed on the branch like
any other finding.
```

## 10. Deliberately not dispatched here

- The composite-action input/output descriptions — #2342 (PR #2348,
  lands FIRST; this chunk's entry gate is keyed to it, §1; its landed
  descent is byte-untouched here, R2).
- A shared nested-descent helper across the two branches — R2's
  rejected alternative, not filed (no gate pressure; the #2340 plan §10
  precedent for rejected alternatives).
- Any `with:`/`env:`/`author:`/`branding:` name-like scanning, and any
  restructuring of the lint's other rules — no issue filed (scope
  boundaries of the #2280/#2324 rulings, not discovered defects; the
  same hazard there has no observed incident and no prose idiom
  pressure).
- Any other trigger's internals (`schedule:`, `push:`, `pull_request:`
  config keys) — the two-event tuple is the ruled scope (R1); no issue
  filed (no prose surface: those keys carry branch names and cron
  expressions, not rendered prose).
