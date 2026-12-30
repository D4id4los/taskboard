The PR is open. My scope ends here — no CI watch, no teardown, no merge. Compiling the final report.

**Verdict: approved.** The branch is faithful to the stage-1 plan and the design's PR-management law; all nine functional traps hold; one load-bearing defect (introduced by the rebase's auto-merge, not by stage 2) was found and fixed, plus three review additions.

## Findings

**Functional traps (a)–(i) — all confirmed by reading the code and grepping:**
- (a) Exactly one merge argv builder: `merge_argv` in `harness/src/harness/pr/merge.py:163` — seven elements, repository-pinned, `--rebase`. The `'"pr", "merge"'` in `cli.py` is the verb-table key routing to `_run_pr_merge`, which delegates to `pr_merge` — not a second builder (dispatcher point 1). No `--admin`/`--auto` outside docstrings that forbid them; every guard pinned to zero merge argv.
- (b) The only `--force` hit in `src/` is a docstring naming the script's own `--force-with-lease` push.
- (c) Exit mapping pinned one test per code 0–5, matching `scripts/pr-watch.sh:46`.
- (d) No second check-state derivation in `src/harness/pr` — the gh reads are PR-property/repo-config reads (draft, `state,mergeCommit`, rulesets, diffstat, log text), the recorded D7/D10/D11 boundary; `test_pr_status_is_the_only_check_state_source` pins it structurally.
- (e) `open` pushes `-u` before create (index-comparison pin), returns the existing PR with no push/create, create argv repo-pinned with `--base main`, body from a file.
- (f) Bundle truncates to the last 400 lines in the `.md`, full log beside it, monotonic numbering, redactor on every written text (token asserted absent from both files).
- (g) `wait` outcomes from the fake child's exit codes under the fake clock; no sleep or wall clock anywhere in tests.
- (h) `scripts/pr-watch.sh` and `tests/scripts/pr-watch-test.sh` byte-unchanged (empty diff stat).
- (i) `watch-merge` stops at MERGED/CLOSED; all recorded calls are `gh pr` reads, all events `gh.read`.

**The load-bearing fix (dispatcher point 3):** the rebase's auto-merge of `errors.py` was silently broken — it kept *both* chunk 3's `self.detail = {}` instance attribute (D3.17) and this branch's `detail()` method (D15). The instance attribute shadows the method, so `guard.detail()` in `pr/merge.py:248` would have raised TypeError at the first merge refusal. Reconciled to ONE mechanism — the `detail()` method, which projects the payload from the variants' typed fields (single source of truth) instead of duplicating them into a second dict at construction: chunk 3's `Queued` converted, its `outbox_id` stays typed data in the document (`test_cli_issues.py`'s document assertions pass unchanged), chunk 3's accessor-spelling updated in one test (assertions unchanged), and `output.error_document` keeps chunk 3's `kind`-authority skip. The reconciliation rides the D15 commit `153e420d8`, keeping it standalone.

**Dispatcher point 2 (#2415):** passthrough kept — the recorded D4 decision, wrap-never-port, and the merge path is the safety-critical consumer and is immune. But the requested confirmation found a real gap: **no test pinned the exact zero-check snapshot**. Added `test_refusal_zero_check_snapshot_is_pending_missing_all` (empty check table + required contexts → `ChecksPending(pending=(), missing_required=<all>)`, zero merge argv) and named the passthrough debt at `test_wait_green_on_child_exit_0_open` (whose document is exactly that snapshot) with a comment.

**Point 4:** confirmed structurally — `_run_pr_merge` validates the PR number and `--verified-sha` (missing or empty → `Usage`, exit 4) before any child runs, including the script-path probe; the fix and its tests ride the same commit. The RED witness itself is stage 2's recorded TDD claim; I verified the landed structure.

**Point 5:** `uv run pytest .` exit 0 at every one of the 13 commits, verified in a clean checkout loop.

**Mandate fixes (review commits):**
- `99c3bc61c` — `pr open`'s git push logged via the intent/outcome pair instead of riding `run_script_child` (a git push is not a script child; the writing-child pattern is now identical to merge.py's); recorded events byte-identical.
- `29a59e039` — the zero-check snapshot test above.
- `017553621` — the pr-verbs README section (chunks 1, 2, 6 documented their surfaces; chunk 5 had none), including the #2415 debt note.

**Gates run (exit codes):** `cargo fmt --all -- --check` 0; `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` 0; `uv run ruff check .` 0; `uv run ruff format --check .` 1 on my new test, formatted, then 0 (77 files); `uv run mypy .` 0 (77 source files); `uv run pytest . -q` 0 (358 passed, 4 skipped); per-commit pytest 13×0. Pre-commit hooks ran on all three review commits.

**Backlog:** commented on #2415 with the review's new information (issuecomment-8205089724). No new issue needed — the only wart (FakeRunner `_scripted` re-assignment) is already #2413, commented by stage 2.

**PR:** https://github.com/D4id4los/taskboard/pull/2422

```yaml
harness_stage_report:
  v: 1
  chunk: 5
  stage: 3
  status: done
  commits:
    - cdfdbb9da
    - 963596367
    - ef8f1732b
    - dbfe07dad
    - e42d2465a
    - 75daa86da
    - 5e98e4955
    - b6e3574bb
    - 153e420d8
    - 3e7e303da
    - 99c3bc61c
    - 29a59e039
    - 017553621
  gates:
    - cmd: cargo fmt --all -- --check
      exit: 0
      passed: 0
      failed: 0
    - cmd: scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run ruff check .
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run ruff format --check .
      exit: 0
      passed: 77
      failed: 0
    - cmd: uv run mypy .
      exit: 0
      passed: 77
      failed: 0
    - cmd: uv run pytest . -q
      exit: 0
      passed: 358
      failed: 0
    - cmd: uv run pytest . -q (per commit, 13 commits origin/main..HEAD)
      exit: 0
      passed: 13
      failed: 0
  tests_added: 1
  goldens_touched: []
  deviations:
    - Rebase reconciliation (dispatcher point 3): ONE error-detail mechanism kept —
      this branch's HarnessError.detail() method (D15); chunk 3's D3.17 attribute
      converted (issues/store.py Queued.detail()), its outbox test's accessor spelling
      updated (assertions unchanged), output.py keeps chunk 3's kind-authority skip.
      Rides commit 153e420d8 so it stands alone. The rebase's auto-merge had kept both
      mechanisms on the class (attribute shadows method — merge refusals would have
      raised TypeError); that broken state never reached a push.
    - Dispatcher point 2: passthrough of #2415's false green kept (recorded D4 row);
      the exact zero-check merge snapshot was untested — added
      test_refusal_zero_check_snapshot_is_pending_missing_all (commit 29a59e039) and
      named the passthrough debt at test_wait_green_on_child_exit_0_open.
    - Code-quality fixes: pr open's push child logs via the intent/outcome pair
      instead of riding run_script_child (99c3bc61c); the pr-verbs README section
      added (017553621) matching the chunks 1/2/6 convention.
  out_of_scope: []
  blocker: ""
```