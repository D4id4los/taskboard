# Plan — check-workflows self-test: computed fixture-suite count (#2340) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-24
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for ONE chunk: replacing the hand-maintained
  fixture-suite count literal at the end of `_self_test` in
  `scripts/check-workflows.py` with a count computed from `run_case`
  invocations. No code in this commit.
- **Origin**: issue #2340 (backlog, `ci`/`dx`/`p3`/`effort:low`/
  `scope:existing`) — "check-workflows.py's self-test prints a
  hand-maintained suite count — compute it instead", filed from the
  #2323 planning stage. The two sibling chunks that just landed on
  `main` (`cbdd2f566`): `.artifacts/plans/2026-12-24-workflow-lint-self-test-uncovered-codes-plan.md`
  (#2323, fixture suites 11–15) and
  `.artifacts/plans/2026-12-24-workflow-lint-space-hash-name-like-keys-plan.md`
  (#2324, fixture suite 16 — its §1 records the count-literal bumps
  10 → 15 → 16 this chunk ends).
- **Status**: **READY** — dispatchable once the dispatcher resolves R1
  and R2 (below) under the 2026-12-23 standing authorization
  (internal-only chunk: CI lint tooling only, nothing a user of the app
  can see). Nothing else gates; no other chunk is dispatched here.

## Needs a ruling

**R1 — what the FAIL path prints.** The FAIL path
(`scripts/check-workflows.py:1251-1254`) prints one
`check-workflows self-test FAIL: {failure}` line per failing case to
stderr and returns 1; it prints no count today. After this chunk the
count exists as a variable — should the FAIL path carry it?

1. **FAIL path byte-unchanged (RECOMMENDED)** — per-failure stderr
   lines + exit 1, no count. Grounds: the issue's suggested shape
   counts invocations and prints the live number on the ALL PASS line;
   on failure the per-case lines already name the failing suite exactly
   (the failure string carries `name: expected …, got … (details: …)`,
   `:721-724`), so a count adds no triage granularity; the minimal diff
   (4 lines) keeps the change reviewable; and any FAIL-path format
   change churns a format the repo has never pinned but CI humans read.
2. **FAIL summary line** — after the per-failure lines, print e.g.
   `check-workflows self-test: N of M fixture suites passed` to stderr
   before returning 1. Cost: a new format whose semantics must be kept
   honest (N = suites − failures), and the count variable now feeds two
   formats; rejected here as scope beyond #2340.

**R2 — should the computed count also be asserted against an expected
value?** No assertion anywhere in the repo pins the printed line today
(premise 6), and the issue's complaint is that a stale literal prints a
false count with exit 0.

1. **No assertion — the closure increment is the count's truth
   (RECOMMENDED)**. Grounds: an expected-count assertion needs an
   expected literal — re-introducing the hand-maintained number #2340
   removes, merely relocated, with a new failure mode (the print is
   honest but the assertion lies); computing removes the bump burden
   entirely instead of punishing a forgotten one. The count's tracking
   of reality is proven by the bite inventory (§6), and the pass/fail
   contract stays the exit code (module docstring
   `scripts/check-workflows.py:41`).
2. **Assert `suites == 16`** — rejected: hard-codes today's suite count
   in code; every future suite addition breaks the self-test until the
   assertion is bumped — the exact maintenance this chunk deletes, now
   as a hard failure.
3. **Compute AND assert against a literal** — rejected: both premises
   at once; the literal re-enters with no added protection the
   computation does not already provide.

**Does a user see anything?** No — CI tooling only (a script run in
one CI step; no app surface changes; the printed format is unchanged).

*The dispatcher takes R1-1 and R2-1 (recommended) and records them on
#2340 before dispatching stage 2, or answers otherwise; stage 2
implements exactly the recorded answers and quotes them in its report.*

## 1. Chunk & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #2340 + §3–§6 here | `ci/workflow-lint-self-test-computed-suite-count-2026-12-24` (exists, cut from fetched `origin/main` = `cbdd2f566`) | `scripts/check-workflows.py`: a `suites` counter in `_self_test` incremented by `run_case`, and the ALL PASS print computed from it (4 lines, §4). Explicit non-goals: no new suite, no suite edited, no FAIL-path change (per R1), no docstring/ci.yml change, no other function touched, no Rust byte. | no UX plan in origin — CI-only, no user-visible surface | S |

**Dependency graph & ordering — none; dispatch immediately.** #2323
and #2324 have both landed: this worktree's HEAD is `cbdd2f566` =
#2324's landing commit, `_self_test` carries suites 1–16, and the
planner ran the self-test on this tree →
`check-workflows self-test: ALL PASS (16 fixture suites)`, exit 0.
No chunk is in flight against this file; nothing stacks behind or
ahead.

**Ordering note for the follow-on chunk (#2342)**: composite-action
input/output `description:` coverage is a FOLLOW-ON chunk that will
add another fixture suite (a 17th). With the computed count it needs
**no hand-bump** — it adds only its `run_case` and the count tracks
it. That is exactly the maintenance this chunk deletes: the
#2324 plan's §1 shared-lines list (the count literal bumped
9 → 10 → 15 → 16 across #2280/#2323/#2324) ends here; after this
chunk no future suite ever touches the count line again.

**Dispatch mechanics**: one agent session per prompt, stage 2 → stage
3 (stage 1 is this plan, already landed). Stage prompts restate the
long-command discipline verbatim. The dispatcher verifies each stage's
landed state in the worktree before dispatching the next
(`docs/agent_dispatch.org` §3), owns the CI watch, the
`mergeStateStatus CLEAN` verification, the teardown, and the at-merge
closure of #2340. Worktree/doctor rules per AGENTS §8 and
`docs/agent_dispatch.org` §6 apply unchanged (branch names never
reused after landing; resume rounds take `<branch>-v2`; the dispatcher
runs a current copy of `scripts/worktree-doctor.sh` before recreating
a worktree).

## 2. Premises (measured 2026-12-24, `origin/main` @ `cbdd2f566` = this worktree's HEAD; NO cargo run — every fact by reading, `git grep`/`git log`, or the pure-Python lint probes the dispatch binding allows)

Planner ran `python3 -B scripts/check-workflows.py --self-test` →
`check-workflows self-test: ALL PASS (16 fixture suites)`, exit 0, and
`python3 -B scripts/check-workflows.py` →
`workflow lint: clean (8 workflow(s), 3 composite action(s))`, exit 0.

1. **`_self_test`'s structure** (`scripts/check-workflows.py:700-1256`):
   `_self_test()` (:700) picks `base_tmp` (:701), opens
   `failures: list[str] = []` (:702), and defines `run_case` as a
   nested function (:704-708, signature
   `(name: str, files: dict[str, str], expected_codes: list[tuple[str, str]]) -> None`)
   closing over `failures` and `base_tmp`. Each invocation writes the
   fixture files into a temp dir (:709-716), runs `lint_repo(root)`
   (:717), compares `Counter((v.path, v.code))` against the expected
   counter with exact equality (:718-720), and on mismatch appends one
   formatted failure string to `failures` (:721-724) — `run_case`
   returns `None` either way; failures accumulate, nothing raises.
   Sixteen `run_case(...)` call sites — suites 1–16: :755, :765, :784,
   :802, :832, :854, :893, :918, :943, :967, :1035, :1062, :1093,
   :1130, :1167, :1199 (suites 11–15 added by #2323, suite 16 by
   #2324; the suite-16 comment block cites #2324 at :1193-1198).
   Because `run_case` is a genuine nested `def` in `_self_test`'s
   scope, a counter defined beside `failures` and incremented with
   `nonlocal` is the issue's suggested shape and needs no other
   machinery.
2. **The hand-maintained literal and both print paths.** The ALL PASS
   line prints unconditionally at :1255:
   `print("check-workflows self-test: ALL PASS (16 fixture suites)")`,
   then `return 0` (:1256). The FAIL path (:1251-1254) returns 1 after
   printing per-failure lines — so a stale literal (a suite added
   without bumping) prints a false count and still exits 0: the
   silent-false-confidence class #2340 records. The literal's bump
   history is real: #2280 (9 → 10), #2323 (10 → 15),
   `.artifacts/plans/2026-12-24-workflow-lint-self-test-uncovered-codes-plan.md:153`
   ("this chunk must bump it"), and #2324 (15 → 16,
   `.artifacts/plans/2026-12-24-workflow-lint-space-hash-name-like-keys-plan.md:315`).
   `main()` dispatches `--self-test` at :1260-1261 and otherwise prints
   the repo lint result (:1263-1274: violations → stderr + exit 1;
   clean → `workflow lint: clean (N workflow(s), M composite
   action(s))` + exit 0).
3. **The count's contract is the exit code, not the text.** The module
   docstring (:39-41) documents usage and
   `Exit codes: 0 = clean / all self-tests pass, 1 = violations or
   failure.` — nothing documents a suite count; the docstring never
   mentions one (docstring read in full, :1-49). The printed count is
   informational; no consumer parses it.
4. **Chunk class**: code (a Python behaviour change in a lint script)
   → the full three-stage protocol (`docs/agent_dispatch.org` §7:
   "Feature chunks (any code) always get the full protocol" (:336);
   compression is reserved for tiny docs-only chunks (:328-335)). Size
   S: 3 added lines + 1 changed line in ONE function (§4). Stage 3
   carries real verification value (the bite inventory, §6 — the
   literal had no mechanism to be wrong in review; the computed count
   must be shown to track reality).
5. **The bite is cheap and read-only in effect**: `run_case` invocations
   are the count's source, so adding/removing one call changes the
   printed number with no other edit — demonstrated by stage 2's bite
   cycles (§6), each a temporary edit restored from the commit.
6. **Nothing pins the printed line's text.** `git grep "fixture
   suites"` over the whole tree hits only `scripts/check-workflows.py:1255`
   itself and dated plan records under `.artifacts/plans/` (historical
   state descriptions, never assertions). `git grep "ALL PASS"` beyond
   those finds only the unrelated self-test lines of the other lint
   scripts (`scripts/lane-watch.sh:332`,
   `scripts/toolchain-freshness.sh:136` — their own harnesses, no
   cross-reference to check-workflows). CI asserts no output:
   `.github/workflows/ci.yml:191-192` merely runs
   `python3 scripts/check-workflows.py --self-test` then
   `python3 scripts/check-workflows.py` inside the
   "Workflow & Composite-Action Lint" step (the step's `run:` block
   carries the two lines verbatim; its comment lists what the lint
   guards, not a count). No docs, CHANGELOG, or test pins the text.
   Keeping the printed format byte-identical (only the number's source
   changes) is therefore safe and preserves grep habits in CI logs.
7. **No Rust byte.** The chunk stages only `scripts/check-workflows.py`
   (a `.py` path fails the Rust-relevance grep
   `scripts/commit-clippy-mode.sh:72-75`), so the pre-commit hook's
   clippy step cannot change its verdict; this lane's scheme-D target
   dir has never built (no branch-slug dir under
   `/var/tmp/taskboard-target/`, planner-checked), so the #2211 skip
   verdict applies (`scripts/commit-clippy-mode.sh:29-39`,
   :119-125). The workspace suite is CI's oracle (§7).
8. **Already filed, do not re-file**: #2323 and #2324 (landed — the
   sibling chunks), #2342 (input/output `description:` coverage — the
   follow-on that benefits from the computed count, §1). This plan
   opens NO new backlog issue: every out-of-scope idea met on the way
   (a FAIL-path summary line) is a rejected R1 alternative, not a
   discovered defect, and per the #2324 plan's §10 precedent rejected
   alternatives are not filed.

## 3. The change's contract (§2 premises are binding; do not re-derive)

One counter, one computed print, zero format change.

- **Counter**: `suites = 0` beside `failures` (:702), with a
  constraint-stating comment (comments state constraints, not
  narration) naming the rule: every fixture suite enters through
  `run_case`; the ALL PASS count is computed from its invocations
  (#2340).
- **Increment**: at the TOP of `run_case` — `nonlocal suites` then
  `suites += 1` (:704-708 region, before the temp-dir work). Semantics:
  the count is the number of fixture suites defined and run, independent
  of any case's outcome. `nonlocal` is required (a bare
  `suites += 1` would raise `UnboundLocalError` on the first call and
  crash the self-test with a traceback instead of printing).
- **Print**: :1255 becomes
  `print(f"check-workflows self-test: ALL PASS ({suites} fixture suites)")`.
  The rendered text on today's tree is byte-identical to the literal:
  `check-workflows self-test: ALL PASS (16 fixture suites)`.
- **FAIL path**: byte-unchanged (per R1's recorded answer) —
  per-failure stderr lines, exit 1, no count.
- **Everything else byte-unchanged**: all sixteen suites and their
  expectations, the temp-dir machinery, `lint_repo`/`main`, the module
  docstring, `ci.yml`.

## 4. The whole allowed diff

1. `scripts/check-workflows.py`:
   - one `suites = 0` line (+ its one comment line) beside `failures`
     (:702);
   - two lines at the top of `run_case`'s body (`nonlocal suites`,
     `suites += 1`) before the temp-dir `with` (:709);
   - :1255's literal print → the f-string with `{suites}`.
   Total: +3 lines, 1 changed line, one function.
2. This plan file (already landed by stage 1).

**Non-goals**: no new fixture suite; no suite or expectation edited;
no FAIL-path change (R1's recorded answer decides even if it is not
R1-1); no docstring or ci.yml change; no assertion of the count
(R2's recorded answer); no Rust byte anywhere.

## 5. Named tests — none new, with the rule cited

No new test is added and none is warranted. Grounds: the counter is
bookkeeping inside `_self_test`, which is itself the test harness — an
automated check of the printed count would (a) test a test-helper
(AGENTS §5, "One behavior, one test, lowest layer: … Don't test
test-helpers, derived trait impls, or inline reimplementations of
production code") and (b) assert printed text (AGENTS §5, "No text
assertions: never assert error message, status, log, or UI label text
(including substrings and disjunctions)"). The existing sixteen suites
are untouched and keep biting through the unchanged
`Counter((path, code))` comparison (premise 1). The proof that the
computed count tracks reality is stage 2's bite inventory (§6), quoted
in the commit body, plus CI's green self-test step on the PR.

## 6. Proof protocol and bite inventory

There is **no RED phase**: nothing in the repo asserts the printed
line (premise 6), so no new assertion exists to redden first — the
RED-first pattern applies to new assertions, and §5 rules one out.
The proof is GREEN + bites.

1. **GREEN** — implement §3; run
   `python3 -B scripts/check-workflows.py --self-test` →
   `check-workflows self-test: ALL PASS (16 fixture suites)` (computed,
   same bytes as the literal's output) and
   `python3 -B scripts/check-workflows.py` →
   `workflow lint: clean (8 workflow(s), 3 composite action(s))`.
   Quote both runs in the commit body.
2. **Bites** (after COMMITTING the change — each cycle makes ONE
   temporary edit, runs the self-test, captures the printed line,
   restores with `git checkout -- scripts/check-workflows.py`,
   confirming the next cycle starts from the committed state; nothing
   left behind: final `git status` clean, final
   `git diff origin/main..HEAD` == §4, final self-test ALL PASS 16):
   - **B1 (subtractive — the count tracks a removed suite)**: delete
     exactly one `run_case` call block (suite 16, :1199-1249) →
     `--self-test` prints
     `check-workflows self-test: ALL PASS (15 fixture suites)` — one
     less, no other edit → restore → prints 16 again.
   - **B2 (additive — the count tracks an added suite)**: append one
     trivial passing 17th suite before the `if failures:` block —
     `run_case("17-probe-count-tracking", {".github/workflows/probe.yml": valid_wf}, [])`
     (reusing the in-scope `valid_wf` fixture from :737-753, the
     suite-1 shape that lints clean) → prints
     `check-workflows self-test: ALL PASS (17 fixture suites)` →
     restore → prints 16 again. (A no-op fixture set is NOT used: an
     empty tree trips `no-workflows` (:689-692), which would flip the
     run to the FAIL path where no ALL PASS line prints.)
   - **B3 (FAIL-path non-regression)**: corrupt one expectation (add a
     bogus tuple to suite 1's `expected_codes`) → the FAIL path prints
     its per-failure stderr lines and exits 1 with no ALL PASS line →
     restore → ALL PASS 16, exit 0. Proves the untouched FAIL path
     still bites after the change.
3. **Capture discipline**: quote each bite's printed line and its exit
   code (`cmd; echo exit=$?` without pipes —
   `docs/agent_dispatch.org` §5's shell-exit-code trap) in the commit
   body and stage 2's report.

## 7. Gates (stage 2 re-runs; stage 3 re-runs after the rebase) and expected output after the chunk

- `python3 -B scripts/check-workflows.py --self-test` →
  `check-workflows self-test: ALL PASS (16 fixture suites)`, exit 0
  (byte-identical to today's line; the number now computed);
- `python3 -B scripts/check-workflows.py` →
  `workflow lint: clean (8 workflow(s), 3 composite action(s))`,
  exit 0 (unchanged);
- **CI's "Workflow & Composite-Action Lint" step**
  (`.github/workflows/ci.yml:185-192`, the `run:` block at :191-192)
  shows exactly those two lines and goes green — that green step is
  the live proof on the PR;
- pre-commit hooks on every commit, never `--no-verify`. The hook's
  clippy step **skips by design**: the staged diff carries no
  Rust-relevant path (`.py`/`.md` fail the
  `\.rs$|Cargo\.(toml|lock)$|\.cargo/` grep,
  `scripts/commit-clippy-mode.sh:72-75`) and this lane's scheme-D
  target dir has never built, so the #2211 skip verdict applies
  (`scripts/commit-clippy-mode.sh:29-39` mode doc, :119-125 the skip
  emission) — the hook's other steps still run. (Stage 1's plan-only
  commit rides the same skip.)
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing; uniform gate spelling, mirrors the #2280/#2323/
  #2324 plans' gate sections);
- ShellCheck: **n/a** (no `.sh`/`.githooks` byte); `cargo deny check`:
  **n/a** (no `Cargo.toml`/`Cargo.lock` byte);
- **the workspace suite is NOT run locally and no coverage trio runs**
  — this chunk has no Rust byte, so CI's Test Execution and Code
  Coverage jobs are the oracle. Rule relied on:
  `docs/agent_dispatch.org` §2 (the coverage trio never runs inside a
  subagent, :27-35; CI's Code Coverage check is the authoritative
  oracle, :36-40) plus the house precedent wording —
  `.artifacts/plans/2026-12-23-plan-regen-helper-citation-plan.md`
  §"Gates (a compressed chunk)" (:69-74): "The workspace suite is not
  run locally (no Rust byte); CI's Test Execution job is the oracle";
- **no `cargo mutants`** — mutations only in dedicated mutation work
  (operator ruling 2026-12-16, AGENTS §10).

## 8. Merge class & completion bookkeeping

On green (Python lint tooling only): stage 3 opens the PR; the
dispatcher watches checks, verifies `mergeStateStatus CLEAN`, tears
the worktree down, and closes #2340 at merge (`Closes #2340` in the
PR body — this chunk's own issue only; name #2323/#2324/#2342 as
related, untouched). No backlog annotations move; no ADR, no
docs/architecture.org or README amendment (the count is documented
nowhere outside the script's own print — premise 3 — so the diff
carries its whole documentation). The dispatcher records R1's and
R2's answers on #2340 before dispatching stage 2.

## 9. Stage prompts

### Prompt 2 (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for the single chunk of the
workflow-lint computed-suite-count dispatch (issue #2340), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-self-test-computed-suite-count-2026-12-24
(branch ci/workflow-lint-self-test-computed-suite-count-2026-12-24).
Your shell's cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in
/home/viktoria/src/taskboard (stale checkout, stale scripts). Read
first: .artifacts/templates/stage-digests/implementer.md, AGENTS.md,
docs/agent_dispatch.org (§2 long-command discipline, §6 worktree
hygiene, §7 chunk sizing), then the plan
.artifacts/plans/2026-12-24-workflow-lint-computed-suite-count-plan.md
— its premises (§2), contract (§3), allowed diff (§4), named-tests
ruling (§5), proof protocol + bites (§6) and gates (§7) are normative.
The dispatcher resolved plan rulings R1 and R2 to: <QUOTE THE
DISPATCHER'S RECORD>. Implement exactly that.

ORDERING GATE (do this FIRST): the base is fetched origin/main =
cbdd2f566 with #2323's and #2324's landed suites 1-16. Verify
behaviorally: run python3 -B scripts/check-workflows.py --self-test
— it must print exactly "check-workflows self-test: ALL PASS (16
fixture suites)". If it prints anything else (<16 = a sibling suite
missing; >16 = this chunk already landed), STOP and report to the
dispatcher — do not rebase, do not improvise.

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

Work in this order:
1. git rev-parse --abbrev-ref HEAD && git status --short (expect the
   branch and a clean tree carrying the stage-1 plan commit), then the
   ORDERING GATE above.
2. Implement plan §3 exactly: suites = 0 (+ its constraint comment)
   beside failures at scripts/check-workflows.py:702; nonlocal suites
   and suites += 1 at the TOP of run_case's body (before the temp-dir
   with at :709 — nonlocal is REQUIRED: a bare suites += 1 raises
   UnboundLocalError); :1255's literal print becomes
   print(f"check-workflows self-test: ALL PASS ({suites} fixture
   suites)"). Touch NOTHING else: no suite, no expectation, no FAIL
   path (:1251-1254), no docstring, no ci.yml, no other function.
   Do NOT add any assertion of the count (R2's recorded answer).
3. GREEN evidence: python3 -B scripts/check-workflows.py --self-test
   prints "check-workflows self-test: ALL PASS (16 fixture suites)"
   (computed, byte-identical text) with exit 0, and python3 -B
   scripts/check-workflows.py prints "workflow lint: clean (8
   workflow(s), 3 composite action(s))" with exit 0. Capture both with
   `cmd; echo exit=$?` (no pipes).
4. Gates per plan §7: the two Python commands above plus
   scripts/memory-gate.sh --preflight cargo fmt --all -- --check. The
   commit stages no Rust-relevant path, so the pre-commit hook's
   clippy step skips per #2211 (scripts/commit-clippy-mode.sh:72-75,
   :119-125) — never bypass it, never --no-verify.
5. Commit as ONE standalone commit (rebase-merge hygiene):
   ci(lint): the workflow lint's self-test computes the fixture-suite count (#2340)
   with a body quoting the GREEN runs and the bite inventory (step 6).
   Amending beats follow-ups.
6. BITE INVENTORY (after the commit, per plan §6 item 2): three cycles,
   each = make ONE temporary edit, run python3 -B
   scripts/check-workflows.py --self-test, capture the printed line
   and exit code, restore with git checkout --
   scripts/check-workflows.py (safe: everything precious is committed):
   B1 delete suite 16's run_case block (:1199-1249) → expect
      "ALL PASS (15 fixture suites)";
   B2 append run_case("17-probe-count-tracking",
      {".github/workflows/probe.yml": valid_wf}, []) before the
      `if failures:` block (valid_wf is in scope at :737-753) → expect
      "ALL PASS (17 fixture suites)" (never a no-op empty fixture set:
      it trips no-workflows at :689-692 and flips to the FAIL path);
   B3 add a bogus tuple to suite 1's expected_codes → expect the FAIL
      path: per-failure stderr lines, exit 1, NO ALL PASS line.
   Verify after the last cycle: git status clean, git diff
   origin/main..HEAD == plan §4, self-test ALL PASS 16, exit 0 again.
7. No push, no PR — shipping is stage 3's job. Backlog duty: any
   out-of-scope finding becomes a backlog: issue or a comment on an
   existing one (search first with gh issue list --search), report the
   numbers. Known and already filed — do not re-file: #2323, #2324,
   #2342.

Report: the R1/R2 answers you implemented, the ordering-gate output,
GREEN output, the three bite printed lines with exit codes, gate
results, the exact diff shape vs plan §4, any deviation with its
reason. Your last message before stopping IS the evidence handoff for
stage 3.
```

### Prompt 3 (review + ship) — paste-ready

```text
You are the stage-3 REVIEW agent for the single chunk of the
workflow-lint computed-suite-count dispatch (issue #2340), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-self-test-computed-suite-count-2026-12-24
(branch ci/workflow-lint-self-test-computed-suite-count-2026-12-24).
Your shell's cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in
/home/viktoria/src/taskboard. Read first:
.artifacts/templates/stage-digests/reviewer.md, AGENTS.md,
docs/agent_dispatch.org, the plan
.artifacts/plans/2026-12-24-workflow-lint-computed-suite-count-plan.md
(§2 premises, §3 contract, §4 allowed diff, §5 named-tests ruling, §6
proof protocol + bites, §7 gates), and stage 2's evidence handoff
(quoted in the dispatcher's message to you) — do not re-run what it
proves unless you doubt a specific result; then name the doubt and
re-run that one thing.

Long-command discipline (verbatim, binding): the coverage trio never
runs inside a subagent; any command expected over ~5 minutes runs
backgrounded with landed work committed first; never block on a
contended flock — report "gate deferred" and end the stage; every
cargo invocation routes through scripts/memory-gate.sh (only the §7
preflight spelling applies here); never --no-verify; never cargo
mutants. Your scope ENDS at PR-open: you do NOT watch CI, do NOT tear
the worktree down, do NOT touch main — the dispatcher owns
checks-watch, mergeStateStatus CLEAN, teardown, and the #2340 closure.

Work in this order:
1. git fetch origin --prune, then rebase the branch onto origin/main
   (AGENTS §8 rebase dance; resolve only real conflicts — no stacked
   sibling is expected; the sequencer replays skip the pre-commit hook
   — re-run the hook-equivalent gates at the rewritten tip:
   scripts/memory-gate.sh --preflight cargo fmt --all -- --check and
   the plan §7 Python gates). If history rewrote, push
   --force-with-lease.
2. Review the full branch diff (git diff origin/main...HEAD after the
   rebase) against the plan: the diff is EXACTLY plan §4 —
   check-workflows.py carries exactly three added lines (suites = 0 +
   its comment beside failures :702; nonlocal suites / suites += 1 at
   the top of run_case's body) and one changed line (:1255 → the
   f-string) in ONE function; NO other hunk anywhere (any hunk touching
   a run_case call, an expected_codes list, the FAIL path :1251-1254,
   the docstring, or another function is a finding); the plan file is
   the only other change; no Rust byte anywhere.
3. Chunk-specific traps (from plan §2/§3): the increment placed at the
   BOTTOM of run_case or outside it (it must be at the TOP, before the
   temp-dir work, so the count is suites-defined independent of
   outcome); a missing `nonlocal suites` (bare `suites += 1` raises
   UnboundLocalError on the first call — the self-test must print, not
   traceback); the printed format altered (the rendered text on this
   tree must be byte-identical to the old literal's:
   "check-workflows self-test: ALL PASS (16 fixture suites)"); a count
   assertion snuck in (R2 forbids it); a FAIL-path change (R1's
   recorded answer governs; the default R1-1 forbids any); suites or
   expectations edited under cover of the rebase.
4. Verify the bite evidence: stage 2's three printed lines match plan
   §6 (B1 → 15, B2 → 17, B3 → FAIL path with exit 1 and no ALL PASS
   line); the committed tree contains no probe suite, no bogus
   expectation, no commented-out call (git grep -n
   "17-probe-count-tracking\|probe.yml" and read the final diff);
   spot-verify one bite yourself if any doubt.
5. Re-run the §7 gates; any failure is a finding — fix on the branch
   (amend the single commit; no duplicate-subject fixups), re-quote
   evidence.
6. Ship: push the branch, open the PR to main with gh. PR body:
   summary, the GREEN evidence block (stage 2's, verified), the three
   bites, "Closes #2340" (this chunk's own issue ONLY — name
   #2323/#2324/#2342 as related, untouched by this PR), and a pointer
   to the plan path.
7. Report: verdict, findings (functional + code-quality mandate
   below), what you fixed, PR URL, pushed sha. Do not wait for checks;
   do not remove the worktree.

Code-quality mandate (applies to you): beyond functional review,
evaluate (a) code quality: naming, comment discipline (comments state
constraints, not narration — the counter's comment states the
every-suite-enters-through-run_case constraint, it does not narrate
the diff), no dead code or speculative generality, test quality per
AGENTS §5 (no new test of a test-helper, no text assertion — plan §5);
(b) the Single Responsibility Principle: the change stays inside
_self_test's bookkeeping — a counter that escapes into module state,
main(), or a new helper is an SRP violation; (c) a single level of
abstraction per function body: run_case counts and runs one case, the
tail prints one summary line — never mixed. Findings are fixed on the
branch like any other finding.
```

## 10. Deliberately not dispatched here

- Composite-action input/output `description:` coverage — backlog
  #2342 (the follow-on chunk; with the computed count it needs no
  hand-bump, §1).
- The five fixture suites 11–15 and suite 16 — landed with #2323 and
  #2324.
- A FAIL-path summary line — a rejected R1 alternative (§ R1), not a
  discovered defect; not filed (the #2324 plan's §10 precedent for
  rejected alternatives).
- Any restructuring of `_self_test`'s other machinery (temp-dir
  selection, failure accumulation) — no issue filed (no observed
  defect; the machinery works and the self-test covers it).
