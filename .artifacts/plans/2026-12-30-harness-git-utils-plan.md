# [Plan] Pipeline Harness — Chunk 10 "Git Utilities" Implementation Plan

Origin: design plan `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`
(§10 normative for both deliverables, §3 principles, §4 layout, §7 the
client/validator/templates reused, §15 testing, §18 the chunk row) and
dispatch plan `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
§1 (shared execution model) and §11 (this chunk's Covers, non-goals,
Acceptance list, and the verbatim stage prompts 10.1–10.3). Issue #2392,
branch `dx/harness-git-utils`. Planned 2026-12-30 by stage 1.

**This plan does not write stage prompts.** Dispatch plan §11 carries
prompts 10.1 (planning), 10.2 (implementation), 10.3 (review) verbatim,
including the long-command discipline restatement; stage agents are
dispatched from that text. Stage 2's order of work and this plan's
binding sections are already restated in prompt 10.2 items 1–8; nothing
here widens or narrows them.

## 0. Summary

Chunk 10 adds two developer-tooling verbs (no UX plan in origin):

1. `harness git rebase-stack --landed <tip> --branch <b> [--worktree <w>]`
   — AGENTS §8's stacked-PR rebase dance as one typed verb: fetch,
   guard, `git rebase --onto origin/main <tip> <branch>`, the #1796
   post-rebase verification pair, `git push --force-with-lease`. New
   package `harness/git/` with `stack.py` (design §4's layout line).
2. `harness issue flaky-record --test <id> [--binary <b>] [--context <c>]
   --observation-file <f>` — the flaky-test bookkeeping of AGENTS §7 and
   design §7: search-first over the `flaky-test` issues, then one
   idempotent observation comment on the existing issue or exactly one
   new issue carrying exactly `{flaky-test, watchlist, testing}`.

Estimated diff ≈ 1.3k lines (≈ 0.6k src incl. two templates, ≈ 0.7k
tests + fixtures). Explicit non-goals (dispatch §11): no fix of any
flaky test and no change to any product test file; no plain `--force`;
no automatic resolution of a conflict. Every behaviour is TDD:
test first, RED for the expected reason, then GREEN.

## 1. Deliverables (dispatch §11 Covers, mapped to files)

| # | Covers | Files |
|---|---|---|
| 1 | the stacked-PR rebase dance | `harness/src/harness/git/__init__.py`, `git/stack.py`; CLI wiring in `cli.py` (`VERBS_GIT`) |
| 2 | the runner cwd seam (D8) | `harness/src/harness/runner.py` + the fixture/test implementers enumerated in D8 |
| 3 | flaky-test bookkeeping | `harness/src/harness/gh/issues.py` (search/match/title/create/append), `gh/templates.py` + `templates/gh/flaky-observation.md` + `templates/gh/flaky-issue-body.md`, CLI wiring in `cli.py` |
| 4 | fixtures | `harness/tests/fixtures/stack_repo.py` (fixture repos + the pair-scripted runner), `fixtures/capturing.py`, `fixtures/recording.py` (cwd plumbing) |
| 5 | tests | `tests/test_git_stack.py`, `tests/test_gh_flaky.py`, `tests/test_cli_git.py`, extensions of `test_runner.py`, `test_cli_gh.py`, `test_templates_gh.py`, `tests/smoke/test_live_gh.py` |

## 2. Decisions (each recorded, with its reason)

### D0 — The stage-1 precondition's stale path (recorded before everything else)

Prompt 10.1's precondition lists
`harness/src/harness/gates/memory_gate.py`; that file never existed in
any commit (`git log --all --follow` on the path is empty). Chunk 4
landed both gate parsers inside one module:
`gates/status.py` carries the typed `GateStatus` parse of
`memory-gate.sh`'s `--status` contract (`test_parses_memory_gate_status_contract`
in `tests/test_gates_status.py:27`), and the landed commit 5fc88af46
documents the composition. The substantive precondition — chunks 1, 2
and 5 landed — is verified true (`pyproject.toml`, `gh/issues.py`,
`gh/labels.py`, `pr/watch.py` all present; `RebaseConflict` lives at
`pr/watch.py:398`). Planning proceeds against the landed seam
(`gates/status.py`, which this chunk does not modify — the rebase pair
runs the shell gate, it does not parse it). Recorded in the deviation
ledger and the stage report; no code consequence.

### D1 — The verb surface and module homes

- `("git", "rebase-stack")` — flags `--landed`, `--branch`,
  `--worktree` (all plain `str`; no positionals — the design §10
  spelling is flag-form). Schema `harness/git/rebase-stack`. Library:
  `git/stack.py` (the one module owning the command sequence; the
  reviewer's SRP line). The `git` package gets an `__init__.py`.
- `("issue", "flaky-record")` — flags `--test`, `--binary`,
  `--context`, `--observation-file`. Schema
  `harness/issue/flaky-record`. Library: `gh/issues.py` (the issue-verb
  family it extends); renderers in `gh/templates.py`.
- `cli.py` grows one `VERBS_GIT` table merged into `VERBS` and two
  handler functions; it parses and renders only (the module law; the
  AST scan in `tests/test_cli.py` keeps pinning that `cli.py` never
  imports a subprocess).

### D2 — The exact `rebase-stack` command sequence

The verb is a pure function over injected seams:
`rebase_stack(runner, store, clock, *, landed, branch, worktree: Path | None) -> RebaseOutcome`.
Children run via the runner; argv lists only. Ordered child table (the
recording runner pins this order):

| # | guard/child | argv | failure |
|---|---|---|---|
| 0 | argument guard | — (`branch == "main"`) | `Refused("BranchIsMain")`, zero children |
| 1 | worktree resolution | `--worktree` path, else `config.main_checkout(runner)` (`cli.py`'s `_main_checkout` resolution, test-injectable) | unresolvable → `Tooling` |
| 2 | on-branch guard | `git -C <w> rev-parse --abbrev-ref HEAD` | child rc≠0 → `Tooling`; ≠ `<branch>` → `Refused("WorktreeNotOnBranch")` |
| 3 | clean-tree guard | `git -C <w> status --porcelain` | non-empty stdout → `Refused("DirtyWorktree")` (the same refusal `scripts/pr-watch.sh rebase` makes; refused before the fetch) |
| 4 | fetch | `git -C <w> fetch origin --prune` | rc≠0 → `Tooling` |
| 5 | landed-tip guard | `git -C <w> merge-base --is-ancestor <tip> origin/main` | rc≠0 → `Refused("LandedTipNotAncestor")` (D3; a non-resolving tip also exits nonzero → the same refusal) |
| 6 | pre-head | `git -C <w> rev-parse HEAD` → `pre_sha` | rc≠0 → `Tooling` |
| 7 | rebase (intent logged, D13) | `git -C <w> rebase --onto origin/main <tip> <branch>` | rc≠0 → D5's abort path |
| 8 | post-state | `git -C <w> rev-parse HEAD` → `new_sha`, then `git -C <w> rev-list --count origin/main..<pre_sha>` and `…origin/main..<new_sha>` | rc≠0 → `Tooling` |
| 9 | verification pair (only when rewritten, D6/D11) | D7's exact pair, `cwd=<w>` | D9 |
| 10 | push (only when verified) | `git -C <w> push --force-with-lease origin <branch>` (intent logged) | rc≠0 → `Tooling` |

Reasons: the guards run before the fetch so a refusal performs zero
network children; `merge-base` runs after the fetch so `origin/main` is
the fetched tip; git children keep the landed `git -C` spelling
(`pr/open.py` precedent) — only the pair needs the new cwd seam (D8).
Spawn failures of any child are `Tooling` (each `runner.run` call is
wrapped in `try/OSError`, the `gates/status.py` idiom).

### D3 — The landed-tip guard: design-literal, with the caller protocol recorded

The design (§10) and the dispatch prompt (§11 item 4) both pin: a `<tip>`
that is not an ancestor of `origin/main` is a typed refusal. The guard
is implemented as written (`Refused("LandedTipNotAncestor")`, exit 3,
zero writes).

Planner verification (experiments under `/var/tmp/planner-chunk10-experiment`,
fixture = upstream + clone, `feat-a` rebase-merged into upstream `main`
by cherry-pick — the patch-equivalent rewrite a `gh pr merge --rebase`
performs, which is this repository's only merge method):

- The landed branch's **original** tip is **not** an ancestor of
  `origin/main` after a rebase-merge (`merge-base --is-ancestor` exits 1).
- The AGENTS §8 shell dance with that original tip and the same dance
  with the **rewritten** tip (a commit of `origin/main`) produce the
  **identical** new head sha and the identical drop count (ahead 4 → 2
  both ways): with the rewritten tip the duplicates are dropped by
  patch-id during the replay, with the original tip by range exclusion.
- Therefore the ancestor guard does not change the outcome; it pins the
  argument to a commit of `origin/main`. **Caller protocol (documented
  in the verb's docstring and the JSON payload's `landed_tip`):** pass a
  landed commit of `origin/main` — for a rebase-merged PR its rewritten
  tip (the PR's mergeCommit, or `origin/main` itself, which is its own
  ancestor). This deviates from AGENTS §8's shell spelling
  ("tip-of-the-branch-that-just-landed"); reason: the normative ancestor
  guard is pinned twice (design §10, dispatch §11) and the reviewer's
  functional focus (c) tests it; the empirical equivalence above is the
  recorded justification that no behaviour is lost.

### D4 — Guard table (typed, each logged)

`BranchIsMain` (argument check, zero children), `WorktreeNotOnBranch`,
`DirtyWorktree`, `LandedTipNotAncestor` — all
`harness.errors.Refused` (exit 3), each writing one `refusal` event
(`verb: "git_rebase_stack"`, `reason_kind`, and the branch/tip/worktree
detail), mirroring `GhClient.log_refusal`'s data shape. The worktree
guard's child failure is `Tooling` (could not check), never a refusal.

### D5 — Conflict handling: abort, verify, typed outcome, no push

Any nonzero rebase exit (rc=1 measured for a real conflict) triggers:

1. `git -C <w> rebase --abort` (outcome logged).
2. `git -C <w> rev-parse HEAD` must equal `pre_sha` (measured: abort
   restores the pre-rebase HEAD exactly and clears the rebase state).
3. `raise RebaseConflict()` — the **landed** variant from
   `pr/watch.py:398` is imported and reused, not redefined (exit 5; the
   house-contract alignment question stays #2417, one variant, not two).

If the abort itself fails (rc≠0) or the post-abort HEAD differs from
`pre_sha`, the verb raises `Tooling` (exit 5) — a human takes over,
nothing is pushed either way. No automatic conflict resolution (the
dispatch's explicit non-goal). The branch is exactly as it was: the
only children after the failed rebase are `rebase --abort` and
`rev-parse`; no push argv exists on any conflict path (asserted in the
test catalogue).

### D6 — How the dropped duplicates are counted and reported

- `rewritten` = `new_sha != pre_sha` (HEAD moved).
- `dropped` = `rev-list --count origin/main..<pre_sha>` −
  `rev-list --count origin/main..<new_sha>`, both computed **after**
  the rebase — `origin/main` does not move during the rebase (only the
  branch ref does), so `pre_sha` needs no pre-rebase read.
- Both numbers ride `RebaseOutcome`; the acceptance's "count is pinned"
  is the fixture's ahead 4 → 2 with `dropped == 2` (measured).
- Measured reality recorded for stage 2: a repeated dance on an
  already-rebased branch **re-commits** the own commits (new committer
  date → new shas), so `rewritten` is True and the pair runs again —
  honest per #1796 (commits were replayed). The skip path (D11) is the
  empty-range case only.

### D7 — The verification pair's exact argv (recorded, never executed in tests)

At the rewritten tip, when `rewritten` and before the push:

1. `["cargo", "fmt", "--all", "--", "--check"]` — **bare** (not gated),
   exactly as design §10's sentence and all three dispatch stage prompts
   spell the pair; reason: fmt performs no compilation (no memory peak —
   AGENTS §10's gate law targets build commands) and the normative texts
   spell it outside the gate. Recorded here so the reviewer's grep (e)
   checks the pair against this decision, not against AGENTS §10's
   blanket sentence.
2. `[str(<w> / "scripts" / "memory-gate.sh"), "cargo", "clippy",
   "--workspace", "--all-targets", "--", "-D", "warnings"]` — the gate
   script resolved from the **worktree's own tree** (the copy
   version-locked to the commit under verification, `config.py` D1's
   version-lock fact), executed directly (the `gates/status.py:83`
   precedent — gate scripts are executable and run without a `bash`
   wrapper, unlike `pr-watch.sh` children). The gate exports
   `CARGO_TARGET_DIR` per its own law; the verb touches no environment
   (P2: wrap, never port).

Both children run with `cwd=<w>` (D8) — the pair verifies the rewritten
tip's tree. Tests script their results (`FakeResult`) and assert the
argv; nothing compiles.

### D8 — The runner gains a cwd seam (recorded extension)

`SubprocessRunner.run` gains a keyword-only parameter
`cwd: Path | None = None` (None = inherit, today's behaviour).
Implementers updated mechanically:

- `runner.py`: the Protocol, `RealRunner` (passes `cwd` to
  `subprocess.run`), `FakeRunner` (records into a new parallel
  `cwds: list[Path | None]`; the existing `calls: list[list[str]]`
  shape is unchanged so no landed test breaks).
- `fixtures/capturing.py`: `CapturingRunner.run` and
  `RecordingRealRunner.run` accept and forward the kwarg (the latter
  also records `cwds`).
- `fixtures/recording.py`: `RecordingRunner.run` likewise.
- The three ad-hoc inline implementers: `test_commitlint_range.py:171`,
  `test_gates_status.py:97`, `test_cli_wt.py:131` (add the defaulted
  kwarg).

Reason: the pair must execute at the rewritten tip and the seam cannot
express "run in directory X"; the `--manifest-path` alternative would
deviate from the law-pinned pair argv (D7); a cwd kwarg is the smallest
honest extension and `runner.py` still never knows what git is (the
module law holds). Everything else keeps `git -C`.

### D9 — Pair failure: typed, no push, exit 1

fmt or clippy nonzero → `RebaseOutcome(failed_stage="fmt"|"clippy",
verified=False, pushed=False)`; the CLI maps it to exit 1 (RED — the
checked condition "the rewritten chain passes the pair" is unmet; the
contract's red slot, never conflated with refused). Zero push argv.
The branch stays rebased locally (the rewrite already happened); the
JSON payload's `pushed: false` is the honest report; a human (or a
re-run after fixing) continues.

### D10 — The push

`git -C <w> push --force-with-lease origin <branch>` and nothing else
(never plain `--force`; never `-u` — the branch already has an
upstream from PR-open). Intent logged before, outcome after (the
`pr/open.py:152` D14 pattern via `pr/watch.py`'s
`log_script_intent`/`log_script_outcome` helpers — reused, not
duplicated). Failure → `Tooling("git push failed")` (exit 5), the
`pr_open` precedent.

### D11 — The up-to-date skip

When the range is empty (the branch is already contained past the
landed tip), `git rebase` exits 0 with HEAD unchanged →
`rewritten=False`, `dropped=0`, and the pair **and** the push are
skipped (exit 0). Reason: an unmoved branch means nothing was replayed,
so #1796's re-verification rationale does not apply, and a push would
be a no-op. The fixture reaches this state by running the verb twice in
the fully-landed fixture (first call moves the branch onto
`origin/main`, second call is the empty range).

### D12 — `RebaseOutcome` and the CLI rendering

One frozen dataclass (not a union — one shape, discriminated by
booleans): `RebaseOutcome(branch: str, worktree: Path, landed_tip: str,
pre_head: str, head: str, rewritten: bool, dropped: int, verified: bool,
pushed: bool, failed_stage: Literal["fmt", "clippy"] | None)`. CLI:
JSON payload = the dataclass fields + `outcome` name; human table =
`("field", "value")` rows (branch, dropped, rewritten, verified,
pushed, failed-stage, head); exit 0 unless `failed_stage` is set
(then 1); errors ride `_emit_error` (3/4/5 per variant). One golden
table file pins the human renderer (`tests/goldens/git_rebase_stack_table.txt`),
the `test_cli_cache_gates.py:101` idiom.

### D13 — The verb's logging table (P5, log before act)

| child | events |
|---|---|
| rebase, gated clippy, push | `gate.run` intent (returncode omitted) **and** outcome (D14's writing-children law: a kill mid-write leaves the intent) |
| fetch, fmt | one `gate.run` outcome event (the fetch is the only network child; fmt is the pair's other half) |
| guard reads (`rev-parse`, `status`, `merge-base`, `rev-list`) | none (pure reads) |
| every guard refusal | one `refusal` event with `reason_kind` + detail (D4) |

`flaky-record` needs no new events: its reads/writes ride the gh
client's `gh.read`/`gh.write` events and `issue_create`'s refusal
logging.

### D14 — The flaky title grammar (the recorded convention)

`flaky-test: <binary> <test name> (<context>)` — the design §7 grammar,
which is `.artifacts/templates/reviews/watchlist-flaky-pass.md` step 7's
house convention and matches all ten landed `flaky-test` issue titles
(checked: #2381, #1888, #1945, #1956, #883, #1871 all name the
binary/crate first). Pure function
`flaky_title(binary: str, test: str, context: str) -> str` in
`gh/issues.py`. The dispatch §11 acceptance line spells
`flaky-test: <test name> (<context>)` — recorded as its shorthand; the
verb's create path requires `--binary` and `--context` (both `Usage`,
exit 4) so the title is always the full house form. The parenthetical
context is the "Why filed" slot.

### D15 — The search-first query and the matcher

- Query builder `flaky_search_argv(test, *, limit)`:
  `["gh", "search", "issues", "--repo", REPOSITORY_SLUG, "<test>",
  "--label", "flaky-test", "--state", "open", "--limit", str(limit),
  "--json", "number,title,state,updatedAt"]` — one new builder beside
  `issue_search_argv` (D2.1's carrier-table idiom). Explicit
  `--state open`: closed flaky issues are archived (AGENTS §7: closing
  as completed is the archive; the recorder never reopens), and
  `issue_create`'s own search-before-create corpus is open-only, so
  both paths agree.
- `limit` = module constant `FLAKY_SEARCH_LIMIT = 30`. Hitting the cap
  → `Tooling` (a truncated scan could file a duplicate issue — the
  `issues_labels_scan` partial-floor law, `gh/issues.py:306`).
- Pure matcher `match_flaky_issue(test: str, issues: Iterable[Issue])
  -> Issue | None`: rows sorted by number ascending, the first whose
  title **contains** `test` (case-sensitive — test ids are code
  identifiers); `None` otherwise. Deterministic total order independent
  of gh's relevance order; ties across differently-scoped issues are
  the watchlist pass's consolidation business, not the recorder's.

### D16 — The append path (existing issue)

`issue_flaky_record` → search → hit → one `issue_comment(client,
number, render_flaky_observation(test=…, observation=…))`. The new
template `templates/gh/flaky-observation.md`:

```
**Test:** `{test}`

{observation}
```

No marker line in the file — `issue_comment` computes and prepends its
idempotency marker (`gh/issues.py:528`), so a replayed record returns
the existing comment with zero writes.

### D17 — The create path (no existing issue)

No hit → `issue_create(client, title=flaky_title(…),
body=render_flaky_issue_body(test=…, observation=…, context=…),
labels=sorted(FLAKY_EXCEPTION_SET))`. The new template
`templates/gh/flaky-issue-body.md` renders the inner sections
(`**Test:**`, `## First observation`, `## Why filed`);
`issue_create` wraps it in the house `issue-body.md` layout with its
marker. The labels are exactly `{"flaky-test", "watchlist", "testing"}`
— the validator's exception set exercised end to end
(`validate_labels` returns `[]` for exactly this set, `gh/labels.py:114`).
The duplicate guard is **not** bypassed: a `PossibleDuplicate` refusal
propagates (exit 3) — flaky issues are issues; AGENTS §7's search-first
law stays in force. `issue_create` runs the full label validator first,
so a wrong set would produce zero gh calls; the verb itself can only
pass the exception set.

### D18 — flaky-record's argument guards

- `--test` and `--observation-file` are **required** (missing →
  `Usage`, exit 4, zero gh calls — the CLI reads the file with the
  existing `_required_file_text` and passes the text down; "bodies ride
  files" is the request-file law, satisfied by `issue_comment` /
  `issue_create`'s `request_file` payloads). Reason for requiring the
  observation: AGENTS §7 records observations — a record without
  content is the watchlist comment rule's "no new information" case;
  the dispatch signature's bracket reads as "in addition to `--test`",
  recorded here as a tightening.
- `--binary` / `--context` are required **only on the create path**,
  checked after the search and before any write (`Usage`, exit 4, zero
  writes). The append path ignores them (the observation is the
  content).
- Return type: `FlakyOutcome = Appended(comment: CommentRef) |
  Recorded(issue: IssueRef)` — the `pr/open.py` union idiom. CLI JSON:
  `{"outcome": name, "issue": n, "comment_id": id|None, "url": …,
  "title": …}`; exit 0 both paths.

### D19 — Schema strings, smoke, drift

Schemas `harness/git/rebase-stack` and `harness/issue/flaky-record` (the
§4 `harness/<noun>/<verb>` law, D21's table gains two rows). Live smoke
(design §15; `HARNESS_SMOKE=1`, never CI): one new test in
`tests/smoke/test_live_gh.py` runs `issue sync` then the acceptance's
`harness issue search "flaky:" --json` — a read, structure-only asserts
(the cache-backed search needs the sync first). Both new templates are
pinned by `test_templates_gh.py` renderers (the drift-test file).

## 3. Test catalogue (every test, lowest layer, typed) and RED→GREEN order

Convention (the landed suite's style): pytest,
`fake_runner`/`fake_clock`/`sleeper_recorder` fixtures, typed
assertions only, no network, no sleeps, no text assertions — fixture
data and typed fields are asserted, never message text. Build order
follows prompt 10.2 item 5 (rebase-stack happy path → tip refusal →
conflict → flaky existing → flaky none). Each behaviour is RED (the
test fails for the expected reason — missing module/variant) then GREEN.

### 3.0 `runner.py` cwd seam (fixtures first)

- `tests/test_runner.py::test_real_runner_cwd_runs_in_directory` —
  `RealRunner().run(["git", "rev-parse", "--show-toplevel"], cwd=repo)`
  stdout == the repo path bytes. RED: TypeError (unexpected kwarg).
- `tests/test_runner.py::test_fake_runner_records_cwd` —
  `FakeRunner(...).run([...], cwd=p)` → `runner.cwds == [p]` and the
  argv list unchanged in `calls`. RED: AttributeError.
- GREEN: D8's implementer updates (mechanical; the three ad-hoc
  implementers keep passing — the kwarg is defaulted).

### 3.1 `tests/fixtures/stack_repo.py` (fixtures first; exercised, not unit-tested)

- `make_stack_fixture(tmp_path) -> StackFixture`: `git_repo.make_repo_pair`
  (upstream + clone, local-path remote), then in the clone: branch
  `feat-a` (commits A1 on `a.txt`, A2 on `a2.txt`), branch `stack-b` off
  `feat-a` (B1 on `b.txt`, B2 on `b2.txt`), push `feat-a`, simulate the
  rebase-merge (`upstream` cherry-pick of A1, A2 — patch-equivalent
  rewritten commits), `clone` fetches. Returns the paths, the shas
  (`a1, a2, b1, b2, rewritten_tip`), and the ahead count (4).
- `stack_conflict_fixture(...)`: an independent upstream commit editing
  `a.txt` (what another landed PR is) + a stacked commit on `stack-b`
  editing `a.txt` — the measured conflict shape (a shared-region edit
  on both sides; a stacked commit touching only its own files replays
  clean, which is why the fixture needs the independent edit).
- `PairScriptedRunner(RecordingRunner)`: real children for `git`
  argv, scripted `FakeResult`s (an injected `FakeRunner`) for argv
  whose first element is `cargo` or ends with `memory-gate.sh` — the
  pair is recorded and never executed (the acceptance's letter);
  `.calls` observes the full order.
- `landed(clone, sha)`: runs the fetch the verb would, for fixtures
  that must pre-move `origin/main` before a second phase.

### 3.2 `tests/test_git_stack.py` — the dance (RED→GREEN per behaviour)

1. `test_rebase_stack_happy_path_drops_duplicates_and_pushes` —
   `PairScriptedRunner` + fixture; `--landed <rewritten_tip> --branch
   stack-b --worktree <clone>`. Asserts (typed/structural):
   `dropped == 2`, `rewritten is True`, `verified is True`,
   `pushed is True`, `failed_stage is None`; ahead after == 2;
   `origin/main..<head>` count == 2; the runner's call sequence pins
   D2's table row-for-row (fetch argv exact, rebase argv exact
   `--onto origin/main <tip> <branch>`, fmt argv exact, gate-clippy
   argv exact, push argv exactly `--force-with-lease`); the recorded
   pair children carry `cwd == clone` (`runner.cwds`). GREEN drives
   `git/stack.py` into existence.
2. `test_rebase_stack_refuses_branch_main` — `Refused` reason
   `BranchIsMain`; `runner.calls == []` (zero children); one `refusal`
   event in the store.
3. `test_rebase_stack_refuses_worktree_not_on_branch` — clone on
   `main`, `--branch stack-b` → `Refused("WorktreeNotOnBranch")`;
   calls == exactly the one `rev-parse --abbrev-ref`; no fetch/rebase;
   one refusal event.
4. `test_rebase_stack_refuses_dirty_worktree` — modify a file in the
   worktree → `Refused("DirtyWorktree")`; calls end at
   `status --porcelain`; no fetch, no rebase; one refusal event.
5. `test_rebase_stack_refuses_tip_not_ancestor` — `--landed <original
   a2>` (measured not-ancestor) → `Refused("LandedTipNotAncestor")`;
   calls end at `merge-base --is-ancestor`; no rebase; one refusal
   event. (The reviewer's functional focus (c).)
6. `test_rebase_stack_conflict_aborts_and_restores` — conflict
   fixture; `pytest.raises(RebaseConflict)`; the calls contain the
   rebase argv and `rebase --abort` and **no** push/gate/fmt argv;
   `git -C <clone> rev-parse stack-b` == the pre-call sha the test
   captured; no rebase state dir remains (fixture assert). (Focus (b).)
7. `test_rebase_stack_conflict_abort_failure_is_tooling` — pure fake:
   `FakeRunner` scripted through the guards with rebase rc=1 and abort
   rc=128 → `Tooling`; no push argv.
8. `test_rebase_stack_default_worktree_is_the_current_checkout` —
   `FakeRunner` scripting `rev-parse --show-toplevel` → clone path;
   `--worktree` omitted → the first child's argv carries
   `-C <clone>`; the WorktreeNotOnBranch refusal when the scripted
   toplevel sits on `main`.
9. `test_rebase_stack_up_to_date_skips_pair_and_push` — fully-landed
   fixture (cherry-pick B1, B2 upstream too, fetch), call twice; the
   second call: `rewritten is False`, `dropped == 0`, `verified is
   False`, `pushed is False`, exit-equivalent OK; the second call's
   children contain no fmt/gate/push argv.
10. `test_rebase_stack_fmt_failure_stops_push` — `PairScriptedRunner`
    scripting fmt rc=1: `failed_stage == "fmt"`, `verified is False`,
    `pushed is False`; no gate/push argv. (Focus (d)'s failure leg.)
11. `test_rebase_stack_clippy_failure_stops_push` — fmt rc=0, gate
    rc=1: `failed_stage == "clippy"`; no push argv.
12. `test_rebase_stack_push_failure_is_tooling` — pair green scripted,
    push rc=1 → `Tooling`; intent event precedes the outcome event
    (store).
13. `test_rebase_stack_logs_intent_and_outcome_for_writers` — after 1's
    happy path: `show_events` carries, in order, `gate.run` intent+outcome
    pairs for rebase, gate-clippy, push (intent rows lack `returncode`),
    single outcome rows for fetch and fmt, and no events for the guard
    reads. (D13's table, asserted once here instead of per test.)

### 3.3 `tests/test_gh_flaky.py` — the bookkeeping (unit, fake gh)

1. `test_flaky_title_grammar` — `flaky_title("taskboard-app",
   "cli_lock::k3_x", "wedges the gate")` equals
   `flaky-test: taskboard-app cli_lock::k3_x (wedges the gate)`. (A
   pure-function value assertion; the grammar is the contract.)
2. `test_match_flaky_issue_finds_title_hit` /
   `test_match_flaky_issue_ignores_other_tests` /
   `test_match_flaky_issue_prefers_lowest_number_on_ties` — pure
   matcher over `Issue` rows built by `fixtures/gh_json.issue_cli_json`.
3. `test_flaky_search_argv_carries_label_state_and_cap` — the builder's
   argv pinned structurally (repo pinned, `--label flaky-test`,
   `--state open`, the limit, the JSON field set).
4. `test_flaky_record_appends_to_existing_issue` — scripted search hit
   → `Appended`; exactly one write (the comment POST; `CapturingRunner`
   records the request payload's body carrying the observation and the
   marker line first); zero create calls.
5. `test_flaky_record_creates_issue_with_exception_labels` — scripted
   empty search + unrelated corpus → `Recorded`; the create payload's
   `labels` equals `["flaky-test", "testing", "watchlist"]` exactly and
   its `title` equals `flaky_title(...)`; one create write; zero
   comment writes; the validator's exception set exercised end to end.
6. `test_flaky_record_create_is_refused_on_similar_open_title` — corpus
   seeded with a title above the similarity threshold →
   `PossibleDuplicate` propagates; the refusal event exists; zero
   writes (D17's not-bypassed decision).
7. `test_flaky_record_search_cap_is_tooling` — 30 scripted search rows
   → `Tooling` before any write.
8. `test_flaky_record_requires_test_and_observation` — missing either →
   `Usage`; `runner.calls == []` (zero gh calls).
9. `test_flaky_record_create_requires_binary_and_context` — empty
   search scripted, flags absent → `Usage` after the search reads, with
   zero write calls.

### 3.4 `tests/test_cli_git.py`, `tests/test_cli_gh.py`, `tests/test_templates_gh.py`, smoke

1. `test_cli_git.py::test_git_rebase_stack_envelope_and_exit_codes` —
   FakeRunner-scripted sequences through `main()`: schema/v envelope,
   exit 0 (happy scripted), 3 (refusal variant), 5 (`RebaseConflict`/
   `Tooling` variant), 4 (missing `--landed`), 1 (pair-failure variant).
2. `test_cli_git.py::test_git_rebase_stack_human_table_matches_golden` —
   the golden file `tests/goldens/git_rebase_stack_table.txt` (one
   fixed scripted outcome; `test_cli_cache_gates.py:101` idiom).
3. `test_cli_gh.py::test_issue_flaky_record_envelope` — scripted append;
   schema `harness/issue/flaky-record`, v 1, exit 0, payload keys;
   missing `--test` → exit 4.
4. `test_templates_gh.py::test_flaky_observation_template_renders_fields`,
   `::test_flaky_issue_body_template_renders_sections` — the two
   renderers' fields (the file-level marker law does not apply: the
   observation body's marker is `issue_comment`'s; the issue body's
   marker is `issue_create`'s — asserted by the end-to-end tests).
5. `tests/smoke/test_live_gh.py::test_live_issue_sync_then_flaky_search`
   — `HARNESS_SMOKE=1` only; sync, then the acceptance's
   `issue search "flaky:" --json`; structure-only asserts (envelope
   keys, exit in {0, 1}).

### 3.5 Tests that must keep passing (the not-break list)

Every test under `harness/tests/` must stay green. The only touched
landed files are `runner.py` (additive kwarg; `calls` shape unchanged)
and the four implementer fakes (mechanical kwarg additions) —
`test_commitlint_range.py`, `test_gates_status.py`, `test_cli_wt.py`,
`test_cli_gh.py`, `test_cli.py` (its AST scan is untouched: `cli.py`
still imports no subprocess), `test_templates_gh.py` (additive). No
landed test is weakened or deleted.

## 4. Fixtures and fakes (recap)

- Real git only in throwaway fixture repositories under `tmp_path`
  (`fixtures/stack_repo.py` over `fixtures/git_repo.py`'s helpers); the
  local-path remote makes fetch/push real without network.
- The verification pair is **always scripted** (`PairScriptedRunner`);
  no test compiles or formats anything.
- `gh` is always the recording fake (`FakeRunner`/`CapturingRunner`
  with `fixtures/gh_json` shapes); the search and the create/comment
  payloads are asserted from the recorded `--input` files.
- Clocks are frozen; the sleeper is the recorder; the store is a
  `tmp_path` `EventStore`.

## 5. Deviation ledger (design §10 / dispatch §11 → this plan)

| Normative text | This plan | Reason |
|---|---|---|
| prompt 10.1 precondition path `gates/memory_gate.py` | the landed seam is `gates/status.py` (chunk 4's 5fc88af46 folded both parsers in) | the file never existed; the substantive precondition (chunks 1, 2, 5 landed) is verified (D0) |
| dispatch §11 acceptance title `flaky-test: <test name> (<context>)` | the full design §7 grammar `flaky-test: <binary> <test name> (<context>)`, `--binary` required on create | design §7 + watchlist template step 7 + all ten landed flaky titles name the binary (D14) |
| dispatch §11 `--test "<test id>" [--observation-file <f>]` | `--observation-file` required; `--binary`/`--context` added | a record without observation content is the no-new-information case (AGENTS §7 comment rule); the grammar's slots need typed carriers (D14, D18) |
| AGENTS §8's shell dance "tip-of-the-branch-that-just-landed" | the verb pins `--landed` to an ancestor of `origin/main` (a rewritten tip / `origin/main`) | the design §10 + dispatch §11 ancestor refusal, pinned twice; empirical equivalence recorded in D3 |
| design §4's layout line `gates/ memory_gate.py quality.py status.py` | not touched by this chunk; `gates/status.py` is the landed form | chunk 10 adds `git/stack.py`, not gates files; the layout's `git/ stack.py` line is the one this chunk implements |
| AGENTS §10's blanket "every cargo through the gate" | fmt runs bare in the pair | design §10's literal pair spelling + no compilation, no memory peak (D7) |

## 6. Risks and hand-off notes

- **The ancestor guard's caller protocol** (D3) is the chunk's one
  conceptual trap: a caller passing the landed branch's *original* tip
  gets `Refused("LandedTipNotAncestor")`. The docstring, the JSON
  payload, and the plan's D3 experiments define the protocol; stage 3's
  functional focus (c) tests exactly this refusal. If the operator ever
  wants the shell-dance spelling accepted, that is a typed-design
  change (cherry-equivalence guard) to record as a new decision — not a
  silent relaxation.
- **`rewritten` on repeated calls** (D6): a second call on a
  merely-rebased branch re-verifies and pushes a no-op force-with-lease.
  Honest per #1796; recorded so stage 3 does not read it as a bug.
- **`git search issues` relevance order** is not contractual — the
  matcher's own number-ascending order (D15) is what the tests pin.
- **Pair execution in production** holds the memory gate's lock for the
  clippy leg only; the verb never runs cargo outside the gate-spelled
  pair (D7). The two-mode law is untouched (the pair is short/heavy,
  gated-hold).
- **Mutation note (hand-off, not a stage deliverable):** the pure cores
  (`flaky_title`, `match_flaky_issue`, the guard ordering) are the
  mutation-interesting sites for a future dedicated mutation chunk;
  `scripts/mutation-accepted.txt` is not touched by this chunk.
- The chunk stages no Rust-relevant path; the pre-commit hook stays in
  skip/preflight mode. The harness gates (`uv run ruff check .`, `ruff
  format --check .`, `mypy .`, `pytest .`) are the stage gates.

## 7. Planner verification experiments (recorded evidence)

Scratch root `/var/tmp/planner-chunk10-experiment` (under /var/tmp per
discipline; disposable). Fixture: upstream + clone; `feat-a` (A1, A2),
`stack-b` (B1, B2) stacked on it; the rebase-merge simulated by
cherry-picking A1, A2 onto upstream `main` (patch-equivalent rewrites —
exactly what `gh pr merge --rebase` produces); clone fetches.

| Question | Command | Result |
|---|---|---|
| is the original landed tip an ancestor of origin/main? | `git merge-base --is-ancestor $A2 origin/main` | exit 1 (no) |
| dance with the original tip (range exclusion) | `git rebase --onto origin/main $A2 stack-b` | ahead 4 → 2, new head 28b1b54 |
| dance with the rewritten tip (patch-id drop) | `git rebase --onto origin/main $OM stack-b` | ahead 4 → 2, new head 28b1b54 (identical) |
| is `origin/main` its own ancestor? | `git merge-base --is-ancestor origin/main origin/main` | exit 0 (yes) |
| conflict exit code and restore | independent upstream edit + stacked edit of `a.txt`, rebase → rc=1; `git rebase --abort` | HEAD byte-identical to pre (`restored=yes`), no rebase state left |
| up-to-date / repeat behaviour | repeat the dance on the rebased branch | rc=0, commits re-created (new shas) — `rewritten` True again; the skip path is the empty range only |
