# Plan — The workflow lint rejects a space-hash inside a step name (#2280) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-23
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for ONE chunk: a new `name-space-hash` rule in
  `scripts/check-workflows.py` (the #1735 workflow lint) so the
  YAML-comment truncation fixed by hand in #2245/#2279 can never recur
  undetected. No code in this commit.
- **Origin**:
  - Issue #2280 (backlog, `ci`/`dx`/`p3`/`effort:low`/`scope:new`) and the
    operator ruling
    https://github.com/D4id4los/taskboard/issues/2280#issuecomment-7988935001
    (2026-12-23): *"accepted as an improvement. The workflow lint gains a
    rule against a space-hash inside a CI step name, so a name cannot be
    truncated by a YAML comment again."*
  - `.artifacts/plans/2026-12-23-ci-step-names-plan.md` decision D2 (the
    #2245 chunk deferred this rule here); PR #2279 (merged 2026-12-23) is
    the hand fix this rule makes permanent.
- **Status**: **READY** — dispatchable once the dispatcher resolves R1
  (below) under the 2026-12-23 standing authorization (internal-only
  chunk: CI lint only, nothing a user of the app can see). Nothing else
  gates; no other chunk is dispatched here.

## Needs a ruling

**R1 — is the job-level `name:` in the rule's scope?** The operator
ruling's paraphrase says *"inside a CI step name"*; the issue option the
ruling accepted says *"a step **or job** name containing an unquoted
` #` fails the workflow lint"*. The choice changes what CI rejects.

1. **Steps + job names (recommended)** — the rule flags a ` #` in any
   step `name:` (workflow + composite action) AND any job `name:`.
   Grounds: the accepted option's own text covers job names; the YAML
   hazard is byte-identical for a job name (parsed value truncated, UI
   shows the cut); the compose walk already visits every job mapping, so
   the job-name case is ~5 lines; measured today the tree has **zero**
   job-level `name:` keys (126 step-level, 0 job-level — treescan
   2026-12-23), so nothing existing changes verdict.
2. **Steps only** — the literal ruling-comment reading; job names stay
   unguarded (and #2324's widening issue is the future home for any
   extension).

**Does a user see anything?** No — CI lint only (a PR's required
workflow-lint step may reject a workflow file; no app surface changes).

*The dispatcher takes option 1 (recommended) and records it on #2280
before dispatching stage 2, or answers option 2; stage 2 implements
exactly the recorded answer and quotes it in its report.*

## 1. Chunk & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #2280 + ruling; D2 of the #2245 plan | `ci/workflow-lint-step-name-space-hash-2026-12-23` | `scripts/check-workflows.py` (rule + fixture suite), one ci.yml comment line | no UX plan in origin — CI-only | S |

**Dependency graph**: single chunk, no ordering constraints. Worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-step-name-space-hash-2026-12-23`
(exists, branch off `64b12ea4e`; stage 3 rebases onto the then-current
`origin/main` — main moved to `49a9a77b8` on 2026-12-23, two UI-only
commits, premise files verified untouched by
`git diff --stat 64b12ea4e origin/main -- scripts/check-workflows.py .github/workflows/ci.yml .github/actions/`).

**Dispatch mechanics**: one agent session per prompt, stage 1 (this
plan, landed) → stage 2 → stage 3. Stage prompts restate the
long-command discipline verbatim. The dispatcher verifies each stage's
landed state in the worktree before dispatching the next
(`docs/agent_dispatch.org` §3), owns the CI watch, teardown, and the
at-merge closure of #2280.

## 2. Premises (measured 2026-12-23, branch point `64b12ea4e`)

1. **The lint and its rule inventory today.** The lint is
   `scripts/check-workflows.py` (865 lines; `import yaml` at line 48).
   `_load_yaml_mapping` (lines 213-234) parses each file with
   `_UniqueKeySafeLoader`; **every rule reads parsed values only**:
   - `yaml-error` (fixture suite 9), `duplicate-key` (9),
     `root-not-mapping` (lines 226-233, **no fixture**)
   - `unknown-top-level-key` (suite 5), `unknown-action-top-level-key`
     (line 527, **no fixture**)
   - `missing-on` / `unknown-on-event` / `invalid-on` (suite 6),
     `invalid-schedule` (line 329, **no fixture**), `duplicate-on`
     (line 294, **no fixture**)
   - `missing-jobs` / `invalid-jobs` (lines 464-471, **no fixture**),
     `job-not-mapping` (**no fixture**), `unknown-job-key` (suite 5)
   - `invalid-job-uses` / `job-uses-and-steps` (lines 489-503, **no
     fixture**), `missing-runs-on` / `missing-steps` (lines 505-512,
     **no fixture**)
   - `unknown-step-key` (suite 5), `unknown-composite-step-key` (line
     380, **no fixture**), `step-not-mapping` (**no fixture**)
   - `step-missing-uses-or-run` (suites 2, 4), `step-both-uses-and-run`
     (suite 3), `composite-run-missing-shell` (suite 4)
   - `missing-local-uses` (suite 7), `no-workflows` (line 563, **no
     fixture**).
   Mechanical count: 26 codes emitted, 11 fixture-asserted, **15
   uncovered** — filed as backlog #2323 (this chunk does not fix that;
   its one new code ships WITH fixtures).
2. **Why #2245 was invisible to the lint.** YAML starts a comment at a
   space-hash in a plain scalar, so the parsed value has already lost
   the tail before any rule runs. Measured with the lint's own loader
   over a scratch workflow reintroducing the defect (scratch under
   `/var/tmp/tb-planner-2280/`, never in the tree): job
   `name: Build (probe + #1671 retry)` parses to `'Build (probe +'`;
   step `name: Install python3-numpy + python3-pil (probe + #1671
   retry)` parses to `'Install python3-numpy + python3-pil (probe +'`;
   the lint emits **zero violations** on that file. A rule over parsed
   values cannot see this class — the PR #2279 diff shows the two
   affected steps rendered exactly so.
3. **Where the evidence survives: `yaml.compose` nodes plus the raw
   line.** Measured on the same scratch: the name value's
   `yaml.ScalarNode` has `.value` truncated (useless) but
   `.style is None` (plain scalar) and a `.start_mark` whose `.line`
   (0-based) and `.column` address the raw line; the raw line sliced
   from `start_mark.column` still contains the full intended name
   including ` #1671 retry` (e.g. line 4:
   `'    name: Build (probe + #1671 retry)'` → slice
   `'Build (probe + #1671 retry)'`). So: **compose for scoping (which
   `name:` keys are step/job names, at which lines), raw text for the
   evidence**.
4. **False-positive edges — all measured, all pass** (scratch probes,
   compose + the §5 scan): a ` #` inside a quoted scalar
   (`name: "Install (probe + #1671)"`, style `'"'`); ` #` at quoted
   start (`name: "#foo"`); a hash glued to text (`name: a#b`, no ` #`
   sequence); block scalars (`name: |` style `'|'`, `name: >-` style
   `'>'` — content is literal); a trailing comment after a complete
   quoted value (`name: "Build" # comment`); an empty value with an
   inline comment (`name: #hashtag` — PyYAML's empty-scalar start mark
   sits on the whitespace before `#`, so the empty-value guard is
   required to keep this legal); `name:` with a next-line comment;
   aliased names (`name: *nm` is an `AliasNode`, skipped). Two shapes
   are **true positives**: a plain `${{ }}` expression containing
   ` #` (`name: ${{ format('v{0} #1', x) }}` parses truncated — the
   fix is quoting the whole value; stage 2 must NOT "fix" this into a
   pass); and a ` #` on a continuation line of a multi-line plain
   scalar. An anchored plain name (`name: &n Foo # c`) is a plain
   ScalarNode and flags. A ` #` inside a *flow* mapping
   (`- {name: Foo # c}`) breaks the YAML parse itself — already caught
   by `yaml-error`; unreachable by the walk.
5. **No current workflow trips** (STOP-clause check) — **corrected at
   stage 2 (2026-12-23, #2280)**: the §5 scan (8 workflows + 3
   composite actions, 126 step-level names, 0 job-level names, 0
   multi-line plain names) walked workflow step names only and missed
   composite-action step names, so "zero trips" was wrong. The rule's
   first live catch: `.github/actions/install-apt-packages/action.yml:36`
   (line 34 at the plan's branch point; #2297/#2227 moved it) — step
   name `Install apt packages (with #1671 retry discipline)`, a plain
   scalar whose ` #` truncates the parsed name to
   `Install apt packages (with` (#2245's class; the line predates the
   plan: introduced by #1677, carried through #2207). Ruling (a)
   grows the chunk's allowed diff by the one-line fix: the value
   quoted single-style like the file's top-level `name:`. Loader note
   on premise 4's aliased-name negative: PyYAML 6.0.3 `compose`
   resolves an alias to the anchored node itself rather than building
   an `AliasNode` — the negative holds by outcome.
6. **Where the lint's tests live and run.** The self-test is
   `_self_test` in the same file (lines 573-842): 9 `run_case` fixture
   suites writing synthetic trees under `/var/tmp` (line 574, 582) and
   comparing exact `(path, code)` counters. CI runs it in job `check`
   (`ci.yml:21`), step **"Workflow & Composite-Action Lint"**
   (`ci.yml:181-187`): `python3 scripts/check-workflows.py --self-test`
   then `python3 scripts/check-workflows.py` — the PR's own CI lint job
   is the live proof of this rule. PyYAML is provisioned by
   ubuntu-latest with a python3-yaml probe-install fallback
   (`ci.yml:168-175`); **no new dependency** (compose uses the already
   imported `yaml`).
7. **Documentation homes.** The rules are documented only in the module
   docstring (`check-workflows.py:10-29`, the "Checks enforced" list)
   and the CI step comment (`ci.yml:182-184`). No `docs/*.org` mentions
   the lint (grep 2026-12-23: zero hits) — so doc updates live in those
   two places only.
8. **Ruling**: operator comment 7988935001 on #2280 (2026-12-23)
   accepted the rule; `needs-design` removed. Only R1 (above) is open.

## 3. The rule's contract (§2 premises are binding; do not re-derive)

New public behavior, one violation code: **`name-space-hash`**.

- **Scope** (per R1's recorded answer): step `name:` in every workflow
  under `.github/workflows/*.yml|yaml` and every composite action under
  `.github/actions/*/action.yml|yaml`; plus job `name:` under option 1.
  Nothing else: not `with:`/`env:`/`container` name-like keys, not
  workflow top-level `name:`/`run-name:`, not action
  `name:`/`description:` (deliberately — backlog #2324 owns that
  widening).
- **Detection** (the measured scan, verbatim semantics):
  - walk the `yaml.compose(text, Loader=yaml.SafeLoader)` node tree to
    the name candidates (isinstance-guarded at every level; reference
    walk measured in `/var/tmp/tb-planner-2280/treescan.py`);
  - skip non-`ScalarNode` (aliases); skip block styles (`'|'`, `'>'`);
    skip quoted styles (`"'"`, `'"'`); skip empty parsed values
    (`name: #hashtag` stays legal — nothing is being truncated);
  - scan the raw lines `start_mark.line .. end_mark.line`: first line
    from `start_mark.column`, continuation lines from column 0; flag
    the **first** ` #` sequence, plus a leading `#` on a continuation
    line (a full-line comment inside a plain scalar);
  - one violation per name (the first hit). Compose failures are
    already reported as `yaml-error` by the parsed pass — the new
    check returns silently when compose raises `yaml.YAMLError`.
- **Message (structural, not a test-asserted string)**: file (the
  `Violation.path`), line, location, and the offending name. `Violation`
  gains `line: int | None = None`; `format()` prints
  `path:line [code]: detail` when line is set (existing emissions keep
  the old shape — no fixture asserts text). The detail carries the
  house location (`jobs.<id>` / `jobs.<id>.steps[<i>]` /
  `runs.steps[<i>]`, matching `_check_steps`'s `loc` at line 382 and
  lint_action's `runs` owner at line 546), the truncated parsed name
  (`node.value!r`) and the raw slice.
- **Call sites**: `lint_workflow` and `lint_action`, each immediately
  after its `_load_yaml_mapping` doc-None guard (lines 451-452 /
  521-523). Function name `_check_name_space_hash` (house `_check_*`
  prefix).

## 4. The whole allowed diff

1. `scripts/check-workflows.py`:
   - one bullet in the module docstring's "Checks enforced" list;
   - `Violation.line` field + `format()` change (§3);
   - `_check_name_space_hash` + its private walk/scan helpers (§3, §5);
   - the two call sites;
   - self-test suite `10-name-space-hash` (§6) and the count string at
     line 841 → `ALL PASS (10 fixture suites)`.
2. `.github/workflows/ci.yml`: comment-only — the "Workflow &
   Composite-Action Lint" step comment (lines 182-184) gains the new
   class, e.g. "a ` #` truncating a step/job name (#2280)". The step's
   `run:` block is unchanged.
3. This plan file (already landed by stage 1; corrected by stage 2 —
   see the corrected premise 5).
4. `.github/actions/install-apt-packages/action.yml`: one line — the
   step name value quoted single-style (dispatcher ruling (a),
   2026-12-23: the live catch under the corrected premise 5).

**Non-goals**: no production-code or Rust changes; no CI job wiring
changes (the step already runs both commands); no other lint rule
touched; no fixtures for the 15 pre-existing uncovered codes (#2323);
no workflow top-level / action top-level name scanning (#2324); no
shell changes (ShellCheck gate n/a).

## 5. Named tests (self-test suite `10-name-space-hash`)

One new `run_case` in `_self_test`, four files (house granularity —
suite 6 already groups three files):

- `.github/workflows/space-hash-wf.yml` — step 1 carries the #2245
  shape `name: Install python3-numpy + python3-pil (probe + #1671
  retry)`; step 2 carries the plain-expression shape
  `name: ${{ format('v{0} #1', matrix.os) }}` (both steps have a
  `run:`). Expected: `(path, "name-space-hash")` **×2**.
- `.github/workflows/space-hash-job.yml` — job
  `name: Build (probe + #1671 retry)`, steps clean. Expected:
  `(path, "name-space-hash")` **×1** — **R1-dependent**: include only
  under option 1; under option 2 the file moves into the negatives
  file's expectations (0) and the job-level walk is dropped.
- `.github/actions/space-hash-bad/action.yml` — composite action whose
  step name carries ` #`. Expected: `(path, "name-space-hash")` **×1**.
- `.github/workflows/space-hash-negatives.yml` — steps with: a quoted
  ` #` inside (`name: "Install (probe + #1671 retry)"`); ` #` at quoted
  start (`name: "#foo"`); a quoted expression containing ` #`
  (`name: "Deploy ${{ format('v{0} #1', github.ref) }}"`); glued
  `name: a#b`; a `name: |` block scalar containing ` #`; a trailing
  comment after a complete quoted value; an empty `name:` with an
  inline comment. Expected: **no violations** from this file.

## 6. Proof protocol (RED-first) and bite inventory

1. **RED** — land ONLY the suite-10 fixture first (rule absent); run
   `python3 -B scripts/check-workflows.py --self-test`; it must FAIL
   with e.g. `check-workflows self-test FAIL: 10-name-space-hash:
   expected [(…, 'name-space-hash'), …], got []`. Quote the run in the
   commit body.
2. **GREEN** — add the rule per §3; `--self-test` prints
   `ALL PASS (10 fixture suites)`; `python3 -B
   scripts/check-workflows.py` is clean over the real tree (measured
   0 trips, premise 5). Quote both runs in the commit body.
3. **Bites** (which single revert re-reddens which test):
   - B1 (primary): delete the two `_check_name_space_hash` call sites →
     suite 10 re-reddens exactly (expected 4 counted tuples, got 0);
     no other suite asserts `name-space-hash`.
   - B2: drop the quoted-style skip → the negatives file re-reddens
     (its quoted-` #` steps become false violations).
   - B3: drop the empty-value guard → the negatives file re-reddens
     (`name: #hashtag` becomes a false violation).
   - B4: drop the expression-as-positive (special-casing `${{ }}`) →
     `space-hash-wf.yml` re-reddens at 1 expected vs 2 got... rather:
     expected stays 2, got falls to 1 — the suite fails on the missing
     second violation. (The `${{ }}` case IS the truncation class.)

## 7. Gates (stage 2 re-runs; stage 3 re-runs after the rebase)

- `python3 -B scripts/check-workflows.py --self-test` →
  `ALL PASS (10 fixture suites)`;
- `python3 -B scripts/check-workflows.py` →
  `workflow lint: clean (8 workflow(s), 3 composite action(s))`;
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing; the commit carries no Rust-relevant path, so the
  pre-commit hook's clippy skips per #2211 — never `--no-verify`);
- ShellCheck: **n/a** (no `.sh`/`.githooks` byte in the allowed diff);
- `cargo deny check`: **n/a** (no `Cargo.toml`/`Cargo.lock` byte; the
  rule needs only the stdlib and the already-imported PyYAML — no new
  dependency, the lint job provisions python3-yaml as fallback);
- the workspace suite is **not** run locally (no Rust byte) — CI's Test
  Execution job is the oracle (#2245 compressed-chunk precedent); no
  coverage trio (AGENTS §10), no `cargo mutants` (operator ruling
  2026-12-16);
- the PR's own `check` job re-runs the new rule against the real tree —
  that green step is the live proof.

## 8. Merge class & completion bookkeeping

On green (CI configuration + Python lint only): stage 3 opens the PR;
the dispatcher watches checks, verifies `mergeStateStatus CLEAN`,
tears the worktree down, and closes #2280 at merge (`Closes #2280` in
the PR body — this chunk's own issue only). #2323 and #2324 stay open
(this chunk owns neither). No backlog annotations move.

## 9. Stage prompts

### Prompt 2 (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for the single chunk of the
workflow-lint space-hash dispatch (issue #2280), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-step-name-space-hash-2026-12-23
(branch ci/workflow-lint-step-name-space-hash-2026-12-23). Your shell's
cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in /home/viktoria/src/taskboard
(stale checkout, stale scripts). Read first: /var/tmp/tbdisp-verify/AGENT-RULES.md
(binding), .artifacts/templates/stage-digests/implementer.md, AGENTS.md,
docs/agent_dispatch.org, then the plan
.artifacts/plans/2026-12-23-workflow-lint-step-name-space-hash-plan.md —
its premises (§2), rule contract (§3), allowed diff (§4), named tests (§5),
proof protocol (§6) and gates (§7) are normative. The dispatcher resolved
plan ruling R1 to: <QUOTE THE DISPATCHER'S RECORD>. Implement exactly that.

Long-command discipline (verbatim, binding): a subagent is killed after
~600s without observable activity. The coverage trio NEVER runs inside a
subagent (CI's Code Coverage job is the oracle). Any command expected over
~5 minutes runs backgrounded with short interleaved polls, and all landed
work is committed BEFORE any wait. When scripts/run-quality-gates.sh's
flock is contended and no other useful work remains, never block: commit,
report "gate deferred: lock held by <holder>", end the stage. Every cargo
invocation routes through scripts/memory-gate.sh (this chunk's plan needs
none beyond the §7 preflight spelling). Never --no-verify. Never cargo
mutants. No tokio sleeps anywhere (no Rust changes at all here).

Work TDD, in this order:
1. git rev-parse --abbrev-ref HEAD && git status --short (expect the
   branch and a clean tree carrying the stage-1 plan commit).
2. RED: add ONLY the self-test suite 10-name-space-hash per plan §5
   (respect the R1 answer: option 2 moves the job-name file's expectation
   to zero) and update the suite-count string. Run
   python3 -B scripts/check-workflows.py --self-test
   and capture the FAIL — that is the RED evidence.
3. GREEN: implement the rule exactly per plan §3 (scan semantics,
   skip-lists, empty-value guard, Violation.line + format change, the two
   call sites after the doc-None guards, module-docstring bullet). Do not
   touch any other rule; do not special-case ${{ }} (a plain expression
   containing ' #' IS truncated — it must flag; plan §6 B4). Re-run
   --self-test (expect "ALL PASS (10 fixture suites)") and
   python3 -B scripts/check-workflows.py (expect clean, 8 workflows +
   3 actions) — that is the GREEN evidence.
4. The ci.yml comment line per plan §4 item 2 (comment-only; run block
   byte-unchanged).
5. Gates per plan §7 (self-test, repo lint, memory-gate --preflight
   cargo fmt --all -- --check). This commit has no Rust-relevant path:
   the pre-commit hook's clippy skips (#2211) — never bypass it.
6. Commit as ONE standalone commit (rebase-merge hygiene):
   feat(ci): the workflow lint rejects a space-hash inside a step name (#2280)
   with a body quoting the RED run and the GREEN runs plus the bite
   inventory (plan §6). Amending beats follow-ups.
7. No push, no PR — shipping is stage 3's job. Backlog duty: any
   out-of-scope finding becomes a backlog: issue or comment (search
   first), report the numbers; nothing is expected here beyond #2323/#2324
   which are already filed.

Report: the R1 answer you implemented, RED output, GREEN output, gate
results, the exact diff shape vs plan §4, any deviation with its reason.
Your last message before stopping IS the evidence handoff for stage 3
(gate commands + outcomes, test names added, decisions with file:line).
```

### Prompt 3 (review + ship) — paste-ready

```text
You are the stage-3 REVIEW agent for the single chunk of the
workflow-lint space-hash dispatch (issue #2280), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-step-name-space-hash-2026-12-23
(branch ci/workflow-lint-step-name-space-hash-2026-12-23). Your shell's
cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in /home/viktoria/src/taskboard.
Read first: /var/tmp/tbdisp-verify/AGENT-RULES.md (binding),
.artifacts/templates/stage-digests/reviewer.md, AGENTS.md,
docs/agent_dispatch.org, the plan
.artifacts/plans/2026-12-23-workflow-lint-step-name-space-hash-plan.md
(§2 premises, §3 contract, §4 allowed diff, §6 bites, §7 gates), and
stage 2's evidence handoff (quoted in the dispatcher's message to you) —
do not re-run what it proves unless you doubt a specific result; then
name the doubt and re-run that one thing.

Long-command discipline (verbatim, binding): the coverage trio never runs
inside a subagent; any command expected over ~5 minutes runs backgrounded
with landed work committed first; never block on a contended flock —
report "gate deferred" and end the stage; every cargo invocation routes
through scripts/memory-gate.sh (only the §7 preflight spelling applies
here); never --no-verify; never cargo mutants. Your scope ENDS at
PR-open: you do NOT watch CI, do NOT tear the worktree down, do NOT
touch main — the dispatcher owns checks-watch, mergeStateStatus CLEAN,
teardown, and the #2280 closure.

Work in this order:
1. git fetch origin --prune, then rebase the branch onto origin/main
   (AGENTS §8 rebase dance; drop already-merged duplicates, resolve only
   real conflicts; sequencer replays skip the pre-commit hook — re-run
   the hook-equivalent pair at the rewritten tip:
   scripts/memory-gate.sh --preflight cargo fmt --all -- --check and the
   plan §7 Python gates). If history rewrote, push --force-with-lease.
2. Review the full branch diff (git diff origin/main...HEAD after the
   rebase) against the plan: the diff is EXACTLY plan §4 (check-workflows.py,
   one ci.yml comment line, the plan file); no other rule weakened; the
   scan semantics match §3 skip-for-skip (quoted, block, empty-value,
   alias); the plain ${{ }} expression case still flags (§6 B4); the
   negatives file still passes; the suite-count string says 10; no text
   assertions crept into the self-test (it asserts (path, code) counters
   only); the ci.yml change is comment-only (run block byte-identical).
3. Chunk-specific traps: a re-derivation that "simplifies" the rule into
   a line-grep over the whole file (it must stay compose-scoped — a bare
   line scan would hit with:/env: name keys, plan §3 scope); a dropped
   empty-value guard (false-positives name: #hashtag, premise 4); a
   flagging change for quoted scalars; handling compose failure as a
   crash instead of a silent skip when yaml-error already reported it.
4. Re-run the §7 gates; any failure is a finding — fix on the branch
   (amend the single commit; no duplicate-subject fixups), re-quote
   evidence.
5. Ship: push the branch, open the PR to main with gh. PR body:
   summary, the RED/GREEN evidence block (stage 2's, verified), bites,
   "Closes #2280" (this chunk's own issue ONLY — name #2323/#2324 as
   related, untouched by this PR), and a pointer to the plan path.
6. Report: verdict, findings (functional + code-quality mandate below),
   what you fixed, PR URL, pushed sha. Do not wait for checks; do not
   remove the worktree.

Code-quality mandate (applies to you): beyond functional review, evaluate
(a) code quality: naming, comment discipline (comments state constraints,
not narration), idiomatic use of the stack (PyYAML compose API), no dead
code or speculative generality, test quality per AGENTS §5; (b) the
Single Responsibility Principle: the lint script's rules stay small,
typed, independently fixture-backed — a rule that reaches beyond
step/job name keys is an SRP violation of plan §3's scope; (c) a single
level of abstraction per function body: the walk yields candidates, the
scan classifies one scalar, the check emits violations — never mixed.
Findings are fixed on the branch like any other finding.
```

## 10. Deliberately not dispatched here

- The 15 pre-existing uncovered violation codes — backlog #2323.
- Widening the rule to workflow top-level `name:`/`run-name:` and action
  `name:`/`description:` — backlog #2324.
- Any restructuring of the lint's other rules (none needed; the new rule
  is additive).
