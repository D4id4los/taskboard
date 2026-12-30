Stage 1 complete. The plan is committed and the worktree is clean with exactly one commit over origin/main.

**Report**

- **Plan path**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-worktree-cache/.artifacts/plans/2026-12-29-harness-worktree-cache-plan.md` (818 lines; the file name carries the session start date 2026-12-29 — the box clock rolled to 2026-12-30 mid-session; sibling chunk plans use the same date).
- **Commit**: `6a8a84305` `docs(plan): chunk 4 worktree-cache implementation plan (#2386)`, pre-commit hooks green (fmt, slint lint, mockup tokens, digest check, shellcheck, memory-gate preflight clippy — warm lane, exit 0). Tree clean. No push, no PR (stage 3 ships).
- **Decisions recorded (D1–D21)**, settling everything the dispatch asked: per-fact git command table with batched porcelain/rev-parse-origin-main/cwd-scan calls and per-worktree status/count/cherry/upstream; `/proc/*/cwd` scan total on unreadable entries, `(deleted)` entries skipped; sizes from one `du -sk` per dir (never a Python walk); lease JSON format (`harness/wt/lease`, pid+boot_id+startticks liveness, stale never blocks); pure `classify(facts, *, now, grace_hours)` with the design's precedence chain pinned row-by-row plus two recorded additions (`foreign` as row 0, `active` for at-tip lanes); doctor seam writes `worktree-doctor-<uuid>.sh` (0700) under `/var/tmp/taskboard-harness` (injected in tests), unlinks after run, `Refused(DoctorFloor)` on nonzero; five teardown guards as named functions returning typed `GuardRefusal` variants, evaluated twice over freshly collected facts; prewarm argv exactly the §6 spelling with `CARGO_TARGET_DIR` via an `env(1)` prefix (RealRunner untouched), outcomes `Warmed/AlreadyWarm/GateTimeout/BuildFailed`; fakes: real git in tmp_path repo pairs, fake doctor bytes committed to the fixture's upstream, prewarm only recorded; `gates status` composes both typed `GateStatus` parses of the documented contract lines, exit 0 always.
- **Deviations from design §9** (each recorded with reason in the plan's ledger): git facts run from the main checkout against porcelain HEADs; `foreign`/`active` classification placement; `DoctorRun` gains `stdout` and `output_path` names a removed file; `pull_get` ref widened to `int | str` with the PR fact read via `gh pr list --head` (so "no PR" is typed, not a retried Transport); warm mark goes to the logstore until chunk 8's ledger exists.
- **Risks**: fixture-repo git plumbing dominates stage 2 (cherry-contained and deterministic staleness stamping are the fiddly bits — doctor-test idioms are the template); gates-status parser coupling is now pinned on the consumer side and the missing producer-side pin is filed (#2411).
- **Estimated diff**: ≈ 3.1k lines (≈ 1.7k src across `worktrees/`, `cache/`, `gates/`, cli/config/pulls touches; ≈ 1.4k tests + fixtures; 2 new goldens).
- **Backlog**: #2411 filed (`backlog`, `testing`, `p3`, `effort:low`, `scope:existing`) — run-quality-gates-test.sh lacks the `--status` contract-line pin its memory-gate twin has.

```yaml
harness_stage_report:
  v: 1
  chunk: 4
  stage: 1
  status: done
  commits:
    - 6a8a84305
  gates:
    - cmd: pre-commit hooks (fmt + slint lint + mockup tokens + digest check + shellcheck)
      exit: 0
      passed: 1
      failed: 0
    - cmd: scripts/memory-gate.sh preflight cargo clippy --workspace --all-targets -- -D warnings (via hook, warm lane)
      exit: 0
      passed: 1
      failed: 0
  tests_added: 0
  goldens_touched: []
  deviations:
    - "git facts collected from the main checkout against porcelain HEADs (identical counts; facts survive deleted worktree dirs)"
    - "classification: foreign pinned as row 0 (registration), active appended for at-tip lanes (design chain's rows 1-8 otherwise verbatim)"
    - "DoctorRun carries stdout; output_path names the removed temp copy (stale-copy hazard #2286)"
    - "pull_get ref widened to int|str; PR fact via gh pr list --head so no-PR is typed, not a retried Transport"
    - "prewarm warm mark recorded as a gate.run logstore event until chunk 8's ledger lands"
  out_of_scope:
    - title: "run-quality-gates-test.sh does not pin the --status machine-readable contract line memory-gate-test.sh pins (cases 11-13)"
      body: "Found planning chunk 4 (#2386) stage 1; scripts/run-quality-gates.sh:352-354 declares the lock-is-FREE/HELD line the contract, memory-gate's twin is pinned by fixture cases 11-13, the parity twin is not; chunk 4's harness parser pins the consumer side but the scripts' own suite should pin the producer side. Filed as issue #2411; fixing it would touch an existing script/test, excluded by chunk 4's non-goals."
  blocker: null
```
