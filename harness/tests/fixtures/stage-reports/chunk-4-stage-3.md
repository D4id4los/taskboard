PR opened: https://github.com/D4id4los/taskboard/pull/2420 — scope ends here (no CI watch, no teardown, no merges).

---

## Verdict

**Approve — shipped.** The chunk does what the spec says, no more, no less. All ten functional traps verified clean, the acceptance list is fully witnessed by tests, and the four findings I found are fixed on the branch (commit `6a94701c0`), gates re-run green, PR open at **https://github.com/D4id4los/taskboard/pull/2420**.

## Findings

**Functional traps (prompt 4.3 item 3), each verified:**
- (a) Removal safety: the only removal in the package is the sanctioned argv `git -C <main> worktree remove --force <absolute path>` plus the `worktree list --porcelain` confirmation (`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-worktree-cache/harness/src/harness/worktrees/lifecycle.py:315-325`); the greps find only the two named unlinks (doctor.py:57 scratch copy, gh/client.py:356 chunk 2's). No bulk loop anywhere.
- (b) Teardown guards evaluate twice over freshly collected facts (`collect_teardown_facts` re-runs between evaluations); the double-evaluation test scripts clean-at-entry / dirty-at-pre-removal and asserts exactly two status calls and zero removal argvs; each guard's refusal is a typed `GuardRefusal` with zero removal argv proven.
- (c) The doctor seam fetches `origin/main:scripts/worktree-doctor.sh` into the injected scratch dir (production default under `/var/tmp`), runs `env WORKTREE_DOCTOR_ROOT=<main> bash <copy>`, unlinks in a `finally`, refuses on nonzero — show failure is `Tooling` (fail closed).
- (d) No second copy of any rule: the `WORKTREE_DOCTOR_` grep hits only the env spelling passed to the child; no `8192`/`200`/`flock` in worktrees/ or cache/; `grace_hours` and the prewarm budget are config constants with cross-references, per D12.
- (e) Reads use `--slug`/`--print-only` only; `--auto` appears in no read path (structurally pinned by a test over the recorded argvs).
- (f) Prewarm's recorded argv equals docs/agent_dispatch.org §6's spelling exactly (test 41).
- (g) Precedence pinned by the order-matrix test plus the named `leased`-over-`dirty` test; all nine classes each have a fixture-repo test; orphans classify `foreign` and no verb touches them (an orphan teardown attempt refuses on the branch-None guard).
- (h) Path duality: the config seam's symlink test covers resolution; every collect/guard path `.resolve()`s before composition.
- (i) No test touches a real worktree or `/var/tmp/taskboard-target` — the strings appear only in docstrings; every path is injected.
- (j) The proc scan is total on unreadable entries and `(deleted)` suffixes; sizes come from one `du -sk -- <dir>` per directory, structurally pinned.

**Dispatcher points:** (1) both unjustified `type: ignore[arg-type]` comments eliminated by restructuring the two builders (literal construction + `dataclasses.replace`, `Any`-typed override keywords); mypy strict is clean with zero ignores. (2) Error-detail mechanism reconciled to chunk 3's base `HarnessError.detail` attribute — adopted byte-identically (including the D3.17 docstring) so whichever PR lands second auto-resolves; `Refused`'s keyword feeds the same attribute; the output.py merge stays chunk 3's deliverable; test 66's kind stays `Refused`. (3) Deviation 1 (branch-before-path) confirmed: order only selects which typed reason fires — any refusal zeroes the removal argv, and both orderings' observable refusals are pinned (tests 46/47); deviation 6 (main-checkout row dropped) confirmed against worktree-doctor.sh:204-206 and the anchor-skip KEEP: including the anchor would misreport it as `foreign` (not flat-named) or `active`, neither truthful about the doctor; orphans still collected. (4) All 9 commits pass `uv run pytest .` standalone. (5) The two goldens are byte-compared with fixed fixture paths and are the only text pins.

**Code-quality mandate:** the module law holds (cli.py has no subprocess import — AST-pinned; runner.py git-agnostic; domain modules go through the runner; status.py pure); comments state constraints with citations, not narration; naming is idiomatic; the one dead-logic item (the redundant `now > mtime` conjunct) removed. No test weakened — my fixes strictly strengthened (deterministic anchor, typed construction).

## What I fixed (commit `6a94701c0`)

1. **Real defect**: `test_class_stale_in_fixture_repo` stamped the gitdir with `touch -d "10 hours ago"` (real-wall-clock relative) while the oracle is a `FrozenClock` pinned to 2026-12-30 12:00 UTC — the pair only agreed while the box clock was before 2026-12-30 20:00 UTC, so the test would have failed the next day. The stamp is now an epoch computed from the frozen oracle; the real-filesystem age input stays.
2. The stage-2 nit: classify's stale row dropped the redundant conjunct.
3. errors.py reconciliation to the ONE mechanism (chunk 3's base attribute), plus the two consumer adjustments (`lifecycle.py` reads `refused.detail` without `or {}`; `test_doctor.py` keeps the structural `stdout` check).
4. The two `type: ignore` eliminations.
5. README: restored the blank line between the chunk-6 and chunk-4 sections that my conflict resolution had swallowed.

## Gates (all run by me at the rewritten tip, after fixes)

`uv run ruff check .` exit 0; `uv run ruff format --check .` exit 0 (69 files); `uv run mypy .` exit 0 (69 files, zero ignores); `uv run pytest .` exit 0 (279 passed, 5 skipped); `HARNESS_SMOKE=1 uv run pytest tests/smoke/test_live_worktrees.py` exit 0 (3 passed); `cargo fmt --all -- --check` exit 0; `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` exit 0; `uv run pytest .` exit 0 at each of the 9 commits.

## Backlog

#2418 verified present (stage 2's filing, full label set); I filed **#2419** (`backlog: wt status --watch could honor --json with per-frame JSON lines`, dx/p3/effort:low/scope:existing).

```yaml
harness_stage_report:
  v: 1
  chunk: 4
  stage: 3
  status: done
  commits:
    - 0508b384c
    - 206814e87
    - 757c1670f
    - ee265ea63
    - 4bfb35e37
    - a74cb76b2
    - b70c0770c
    - a61a22fc7
    - 6a94701c0
  gates:
    - cmd: uv run ruff check .
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run ruff format --check .
      exit: 0
      passed: 69
      failed: 0
    - cmd: uv run mypy .
      exit: 0
      passed: 69
      failed: 0
    - cmd: uv run pytest .
      exit: 0
      passed: 279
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
    - cmd: uv run pytest . per commit (9 commits, the #1796 standalone check)
      exit: 0
      passed: 9
      failed: 0
  tests_added: 0
  goldens_touched: []
  deviations:
    - "Rebase onto origin/main rewrote the branch (new SHAs above): cli.py imports and the VERBS table unioned with chunk 6's commit verbs; tests/test_cli.py's exact-set pin auto-merged to the correct union; harness/tests/fixtures/git_repo.py was an add/add conflict (chunk 6's commit-lint fixtures vs this chunk's worktree fixtures) — unioned, neither side weakened."
    - "errors.py reconciled to chunk 3's ONE mechanism (PR #2414's HarnessError.detail base attribute, adopted byte-identically incl. the D3.17 docstring) so the second-lander's rebase auto-resolves; Refused's keyword populates the same attribute; the output.py merge stays chunk 3's deliverable; the error-document kind stays Refused (test 66 green)."
    - "Fixed the stage-2 review nit (deviation 13): classify's stale row lost the redundant now > mtime conjunct."
    - "Fixed a real clock-discipline bug the evidence missed: the stale fixture's touch -d '10 hours ago' stamp was wall-clock-relative against a frozen-clock oracle (agreement window ended 2026-12-30 20:00 UTC); the stamp is now anchored to the frozen oracle as an epoch."
    - "Removed both unjustified type: ignore[arg-type] comments (dispatcher point 1) via literal construction + dataclasses.replace with Any-typed override keywords; mypy strict clean, zero ignores."
    - "Confirmed stage-2 deviations 1 (guard order branch-before-path: order selects the typed reason only, any refusal zeroes removal argv) and 6 (collect drops the main-checkout row per the doctor's anchor skip, worktree-doctor.sh:204-206); orphans still collected and classify foreign, never touched."
  out_of_scope:
    - title: "wt status --watch could honor --json with per-frame JSON lines"
      body: "The watch loop renders plain human frames regardless of the global --json flag (documented in-code; D18 leaves the frames' mode unspecified). Filed as #2419 (backlog/dx/p3/effort:low/scope:existing); verified stage 2's #2418 (--pr guard) already carries its full label set."
  blocker: null
```