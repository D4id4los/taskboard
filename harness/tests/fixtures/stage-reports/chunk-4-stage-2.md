All gates green at the rewritten tip, tree clean. The stage is complete — final report.

## Stage-2 report — chunk 4 "worktrees and build cache" (#2386)

**Where:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-worktree-cache`, branch `dx/harness-worktree-cache`, tree clean, 7 commits on the branch (stage-1's plan + 6 stage-2 commits).

**Gate commands, verbatim, all from `harness/`:**

| Command | Exit | Result |
|---|---|---|
| `uv run ruff check .` | 0 | All checks passed |
| `uv run ruff format --check .` | 0 | 62 files already formatted |
| `uv run mypy .` | 0 | no issues in 62 source files |
| `uv run pytest .` | 0 | 225 passed, 5 skipped |
| `HARNESS_SMOKE=1 uv run pytest tests/smoke/test_live_worktrees.py` | 0 | 3 passed (live reads against the real repository, run twice; second run at the final tip) |

Post-rebase verification pair after the autosquash (#1796's law): `cargo fmt --all -- --check` (exit 0) and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` (exit 0). No coverage trio, no mutants, no bare cargo, no Rust-relevant path staged at any commit (checked per commit).

**Tests added (79 + the flipped exact-set pin):** `test_collect.py` 15 (tests 1-13 + wire-drift + orphan-facts), `test_status_classify.py` 5 (14-18), `test_collect_status_fixtures.py` 9 (19-27), `test_leases.py` 5 (28-31 + mint), `test_doctor.py` 4 (33-36), `test_lifecycle_create.py` 4 (37-40), `test_lifecycle_prewarm.py` 5 (41-45), `test_lifecycle_teardown.py` 11 (46-54 + unit guard verdicts + stale-lease 32), `test_cache_status.py` 5 (55-57 + landed/ghost classes), `test_gates_status.py` 6 (58-60 + unreadable-mem/drift/spawn), `test_cli_wt.py` 4 (62, 63, 66, 68), `test_cli_cache_gates.py` 3 (64, 65, 67), `tests/smoke/test_live_worktrees.py` 3 (69). Fixtures: `git_repo.py` (repo pairs, fake doctor bytes, real helper copy), `capturing.py` (+ `RecordingRealRunner`, `MutableClock`, `ClockAdvancingRunner`), `gh_json.py` (+ `pr_list_json`/`pr_list_row`). Goldens: two NEW tables (`wt_status_table.txt`, `cache_status_table.txt`, fixed shas/paths in the fixtures); no existing golden re-baselined.

**Self-review against the stage-3 traps:** the package's only unlinks are chunk 2's request files and the doctor's scratch copy (both plan-named); no `rm -rf`/`rmtree`/`os.remove`/`shutil` anywhere in `src/`; no `8192`/`200`/`flock` in `worktrees/` or `cache/` (`WORKTREE_DOCTOR_ROOT` appears only as the env value the seam composes); `--auto` appears in no read path; no test touches a real worktree or `/var/tmp/taskboard-target` (the two grep hits are docstring text); the double-evaluation test scripts clean-then-dirty between evaluations and pins zero removal argvs.

**Deviations from the stage-1 plan, each with its reason:**

1. **Guard evaluation order is branch → path → lease → tree → unpushed** (D7's table lists path first): the anchor checkout's name is not `taskboard-WT-*`, so path-first would refuse `--path <main checkout>` with `NOT_UNDER_PARENT` before the `MAIN_BRANCH` guard test 47 pins could observe it; a lane outside the parent carries a non-main branch, so its `NOT_UNDER_PARENT` case (test 46) is still observed.
2. **`Refused` gains an optional keyword-only `detail` mapping** (`errors.py` — outside the plan's touched-files list): D6 requires the doctor floor's refusal to carry the captured stdout for the logstore event (P5), and the error-document kind must stay `"Refused"` (test 66), which rules out a distinct exception class.
3. **`Seams` gains two chunk-4 injections** (`main_checkout`, `doctor_scratch_dir`; production leaves both unset): fixtures must anchor every path without touching a real worktree, and the doctor scratch must never leave `tmp_path` in a test; the resolution functions stay in `config.py`.
4. **`VerbOutput` gains optional `extra_tables`**: the prune verbs must render D20's before/after tables in human mode and one `VerbOutput` carries one table; JSON carries `before`/`after` in the payload.
5. **Cache display class `kept`** added to D13's three-value set: mirrors the doctor's own "primary branch" KEEP (worktree-doctor.sh:472-473) so a planted `main` dir can never display as evictable-landed; display only, no eviction code.
6. **collect excludes the main checkout row**: the classifier has no `main` class and the anchor must not read as a foreign sweep candidate (the doctor skips the primary checkout first, doctor:204-206).
7. **`WorktreeFacts` carries `path_under_parent`/`flat_named`** (computed at collect time): D5 row 0's parenthetical (registered-but-outside-parent or not flat-named) requires them for a pure `classify`.
8. **`TargetDirFacts` lives in `cache/target_dir.py`** (not `collect.py`): collect imports the helper reads, so defining the dataclass in collect would make a cycle.
9. **Helper-backed facts (target dir, lease) read only for non-main, non-detached branches**: the helper refuses main by design (target-dir-for-branch.sh:121), so calling it for a main-branch row would crash `wt status` for a lane the doctor itself keeps.
10. **collect orders the origin/main tip rev-parse before the porcelain** (D1's table lists porcelain first; the row order there is not normative — the one-batch property is what the tests pin).
11. **The cache golden's `dir` cell is the directory name** (the root lives in the JSON payload): keeps the table byte-for-byte without any fixture-varying path entering a golden.
12. **`collect_teardown_facts` skips remaining git reads when `branch` is None** (non-git path): the branch guard refuses regardless and an unreadable tree must read not-clean (fail-safe).
13. **Minor nit left for the reviewer:** `classify`'s stale row carries a redundant `now > registered_mtime` conjunct (implied by the age comparison); behaviour identical, left in place to avoid a mid-branch rewrite for a boolean.

**Issues filed:** #2418 (`backlog: wt teardown --pr could refuse when the named PR is not MERGED`; labels backlog/dx/p3/effort:low/scope:existing) — the design's `--pr` flag is accepted and logged with no guard on it today. The stage-1 plan's #2411 note (run-quality-gates' missing `--status` producer pin) was already filed; no other out-of-scope work surfaced.

```yaml
harness_stage_report:
  v: 1
  chunk: 4
  stage: 2
  status: done
  commits:
    - 7084d5ed3
    - 48e117e92
    - d73dcdcfc
    - 69e0bef09
    - 7367b64f0
    - 5d96ca4d8
    - 88a7a6d5f
  gates:
    - cmd: uv run ruff check .
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run ruff format --check .
      exit: 0
      passed: 62
      failed: 0
    - cmd: uv run mypy .
      exit: 0
      passed: 62
      failed: 0
    - cmd: uv run pytest .
      exit: 0
      passed: 225
      failed: 0
    - cmd: HARNESS_SMOKE=1 uv run pytest tests/smoke/test_live_worktrees.py
      exit: 0
      passed: 3
      failed: 0
    - cmd: cargo fmt --all -- --check
      exit: 0
      passed: 0
      failed: 0
    - cmd: scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
      exit: 0
      passed: 0
      failed: 0
  tests_added: 79
  goldens_touched: []
  deviations:
    - "Guard evaluation order branch-before-path: the anchor checkout reaches MAIN_BRANCH (test 47) unmasked by the path shape; a lane outside the parent still observes NOT_UNDER_PARENT (test 46)."
    - "Refused gained an optional keyword-only detail mapping (errors.py touched, outside the plan's file list): D6's refusal must carry the doctor stdout for the logstore event and the error-document kind must stay Refused (test 66)."
    - "Seams gained main_checkout and doctor_scratch_dir injections: fixtures anchor every path without touching a real worktree; the doctor scratch never leaves tmp_path in a test."
    - "VerbOutput gained optional extra_tables so the prune verbs render D20's before/after tables in human mode."
    - "Cache display class kept added to D13's set: mirrors the doctor's primary-branch KEEP so a planted main dir never displays as evictable-landed; display only."
    - "collect excludes the main checkout row: no main class exists and the anchor must not read as a foreign sweep candidate (doctor:204-206)."
    - "WorktreeFacts carries path_under_parent/flat_named so classify stays pure (D5 row 0's parenthetical)."
    - "TargetDirFacts lives in cache/target_dir.py to avoid the collect-cache import cycle."
    - "Helper-backed facts (target, lease) read only for non-main non-detached branches: the helper refuses main by design (target-dir-for-branch.sh:121)."
    - "collect orders the origin/main tip rev-parse before the porcelain (D1's row order is not normative; the one-batch property is pinned)."
    - "The cache golden's dir cell is the directory name so no fixture-varying path enters a golden."
    - "collect_teardown_facts skips remaining git reads when branch is None; an unreadable tree reads not-clean (fail-safe)."
    - "Nit left for review: classify's stale row carries a redundant now > mtime conjunct (implied by the age comparison)."
  out_of_scope:
    - title: "wt teardown --pr could refuse when the named PR is not MERGED"
      body: "The design's --pr flag is accepted and logged in the guard-evaluation events but no guard rides on it; a sixth named guard over the chunk-2 PR fact would type-refuse (zero removal argv) when the PR is not MERGED. Filed as #2418 (backlog/dx/p3/effort:low/scope:existing)."
  blocker: null
```
