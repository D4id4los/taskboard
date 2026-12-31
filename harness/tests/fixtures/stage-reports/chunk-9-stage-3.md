All verification is complete. The branch is pushed, the PR is open with the single close keyword, and the diff carries no Rust-relevant path (31 files — my fix added the gh-layer read and its test to the diff; 0 Rust matches, grep exit 1).

---

# Stage 3 report — chunk 9 (scheduling, status view, usage report, read skill), branch `dx/harness-scheduling-status`

## Verdict: DONE — approved with two review fixes applied on the branch

PR: **https://github.com/D4id4los/taskboard/pull/2441** (head `dx/harness-scheduling-status`, base `main`, body carries `Closes #2391` and no other close keyword). Nothing merged, `main` untouched, CI not watched, worktree left in place for the dispatcher.

## Rebase and ship state

`git fetch origin --prune` + `git rebase origin/main` were a no-op (branch already at `origin/main` = `53481f310`, as the dispatcher measured). The review fixes were folded into the scheduler commit with `git commit --fixup` + `git rebase --autosquash origin/main` (non-interactive; pre-commit hooks ran on the fixup commit; the rewritten tip's tree is **identical** to the pre-rewrite tree, verified by tree-hash comparison). Because the sequencer replay skips hooks (#1796), the verification pair was re-run at the rewritten tip: `cargo fmt --all -- --check` exit 0 and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` exit 0. Final push was the branch's first push, explicit refspec `git push -u origin dx/harness-scheduling-status`. Final commits (oldest first): `a56d4ecd5` (stage-1 plan), `9eae35e5b` (scheduler, now carrying the fix), `e3e3cfa73`, `039f20490`, `7946a4257`, `de0f23595`, `89f547785`, `17c8ea095`, `a059ebaf4`.

## Functional findings (the dispatch prompt's traps)

- **(a) Law-file diff — clean.** `git diff origin/main...HEAD -- AGENTS.md docs/agent_dispatch.org .artifacts/templates/dispatch-plan.md .artifacts/templates/stage-digests/` shows exactly the stage-1 plan's three texts: the template's read-verbs paragraph (D10, wording identical to §7.2), the AGENTS.md §7 pointer bullet (D11, §7.3), and `docs/agent_dispatch.org` §10 (D11, §7.4). Nothing under `stage-digests/` changed; zero law-text edits (D12 holds vacuously — the ruled §20 row's four texts already carry merge-on-green). `scripts/stage-digest-check.sh --self-test` exit 0 (3/3 PASS) and `scripts/stage-digest-check.sh` exit 0 ("stage-digest-check: OK").
- **(b) status.py purity — clean.** Grep finds no subprocess import and no git/gh call (only docstring prose matches); the AST test T17 additionally pins no `harness.gh` import and no runner call. **Note for the dispatcher (point 6): `harness/src/harness/status.py` was not moved or renamed by this review** — the chunk-11 precondition path stands.
- **(c) Unknown-usage policy — correct.** `test_usage_unknown_is_never_zero` pins identity (`is None`) for all three token fields in the crashed-child, poison-not-partial-sum, and explicit-null shapes; `aggregate_usage`/`_field_values` poison per field and never coerce to 0; `unknown_stages` keeps known rows visible.
- **(d) Cap property non-vacuity — correct.** The chain world (needs `k=k-1`, per-chunk scripted durations on the virtual clock) with the guard `len(spawner.launches) == len(durations)` (min_size 3) fails any scheduler that never launches; the per-launch `done_at_launch` snapshots replay the dependency rule; `live_history` is recorded at spawn including the new child.
- **(e) Compressed refusal — correct.** `NotDocsOnly(Refused)` raised in `run_dispatch` before any run row exists; T30 asserts zero run rows after the refusal; T31 pins the stage-2-only walk (planner/reviewer spawns 0, implementer 1, `<<<COMPRESSED` part, one guarded merge argv, `row.compressed is True`).
- **(f) Skill — correct.** Frontmatter `name`/`description` parsed with PyYAML; the body's backticked verb spans equal exactly the thirteen read verbs (set equality — the write-verb exclusion stated positively); `git check-ignore -- .agents/skills/harness-read/SKILL.md` **exit 1**.
- **(g) Golden — correct.** T19 re-validated byte-for-byte in the full suite run; the golden rode the renderer's own commit (7676a24b0 pre-rebase, now 039f20490).
- **(h) Template guidance comment — accurate.** The added paragraph sits after item 0 in the shared execution model; the guidance comment (placeholders, quality bar, exemplars) is untouched by it.

**Finding F1 (functional, fixed):** the stage-1 plan D2's eligibility rule says a chunk is eligible only if "the chunk itself not landed (no DONE row for it **and its PR not merged**)". The implementation read PRs only for chunks appearing as someone's dependency, so a chunk landed via a merged PR with no DONE row and no `--needs` row naming it was classified **eligible and relaunched** — under the designed needs map (`--needs 9=8 --needs 10=2,5 --needs 11=8,9,10`) that is chunks 1, 3, 4, 6, 7 of this very plan on any ledger lacking their DONE rows: five full re-dispatches on the first real invocation. T7 pinned the too-narrow read scope. Fix: new three-valued read `branch_has_merged_pull` in the gh layer (`gh pr list --head <b> --state merged` succeeds empty when no PR exists — the existence fact `pr view` cannot give, since missing-PR and broken-read both exit nonzero there; a Transport propagates, so a gh outage can never make the scheduler relaunch landed work, matching the lane-watch law); `_merged_branches` now reads one list per chunk without a DONE row, ascending, once per invocation; module docstring updated. New tests RED→GREEN: the two `test_gh_pulls.py` reads and `test_scheduler_never_relaunches_own_merged_pr` (chunk 9's PR merged, no DONE row, launched = `[11]` only). T7's read-count pin moved 2→3 with the cause in its comment, and T12/`_chain_world` fixtures gained the reads their worlds now perform.

**Finding F2 (mandate — dead code, fixed):** `ChunkRunHandle.wait()` had no caller anywhere (the loop polls; the Protocol's own docstring says the seam is poll-based) — removed from the Protocol, `_PopenHandle`, and the scripted test fake.

## Code-quality and test review (the mandate)

SRP/module law holds: `cli.py` wires and renders only (the scheduler path is seam-construction plus the exit mapping); `status.py` composes and computes nothing of its own; the gh spelling lives in the gh layer (the new argv builder follows the `pull_get_argv` pattern); `scheduler.py` is the one subprocess site, behind the spawner Protocol. Naming and comment discipline are good (comments state constraints — exact-mark rule citations, non-vacuity guards, "never adopted" laws). Single level of abstraction per function body holds throughout. Tests: all typed/structural assertions (no message-text assertions; the golden is the sanctioned renderer pin); no sleeps (the `ClockAdvancingSleeper` advances virtual time); lowest-layer placement is right (pure `classify_chunks` tests, seam-level loop tests, CLI level only for wiring/refusals); no network (gh is always the fake); the T29 mirror updates mirror the matcher clause-for-clause (not a weakening — the alphabet grew); the schema pin flip (`== 2`, dispatcher point 5) is a lawful drift gate — it fails when a migration is added without the pin moving. T32's drop is correct per "one behavior, one test" (T3 already pins `--compressed --from` → Usage). The three `SubjectTooLong` warnings are the advisory class (exit 0); AGENTS §8 sets no numeric limit and chunk 8's landed subjects carry the same class — left unreworded, matching stage 2's recorded reason. Deviations 1–7 in stage 2's block all check out against the plan.

**Contract question for the dispatcher (point 3):** `goldens_touched: []` in stage 2's block follows the plan's own §3 wording ("goldens_touched: []; the one new golden is this package's own table fixture"), but the field name reads naturally as including *new* goldens — `harness/tests/goldens/status_summary_table.txt` is new on the branch and I judge the field should arguably have listed it. Recorded as a wording question, not a finding.

## Backlog

- **#2442** (new, full label set `backlog`/`dx`/`p3`/`effort:low`/`scope:existing`): the `--all-ready` exit code when chunks are active in another dispatcher's flight — D1's "nothing in flight" vs the implementation's own-children reading. No existing issue matched the search.

```yaml
harness_stage_report:
  v: 1
  chunk: 9
  stage: 3
  status: done
  commits:
    - a56d4ecd5
    - 9eae35e5b
    - e3e3cfa73
    - 039f20490
    - 7946a4257
    - de0f23595
    - 89f547785
    - 17c8ea095
    - a059ebaf4
  gates:
    - {cmd: "cargo fmt --all -- --check", exit: 0, passed: 0, failed: 0}
    - {cmd: "scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings", exit: 0, passed: 0, failed: 0}
    - {cmd: "uv run ruff check .", exit: 0, passed: 0, failed: 0}
    - {cmd: "uv run ruff format --check .", exit: 0, passed: 166, failed: 0}
    - {cmd: "uv run mypy .", exit: 0, passed: 166, failed: 0}
    - {cmd: "uv run pytest .", exit: 0, passed: 737, failed: 0}
    - {cmd: "uv run harness commit lint --range origin/main..HEAD", exit: 0, passed: 6, failed: 0}
    - {cmd: "scripts/stage-digest-check.sh --self-test", exit: 0, passed: 3, failed: 0}
    - {cmd: "scripts/stage-digest-check.sh", exit: 0, passed: 0, failed: 0}
    - {cmd: "git check-ignore -- .agents/skills/harness-read/SKILL.md", exit: 1, passed: 0, failed: 0}
  tests_added: 3
  goldens_touched: []
  deviations:
    - "F1 fix: the scheduler's landed check now reads every non-done chunk's PR via the new gh-layer list read branch_has_merged_pull (gh pr list --head <b> --state merged — three-valued by construction), delivering D2's own-PR-merged landed rule that the dep-only read scope missed; T7's read-count pin moved 2->3 with the cause in its comment, T12/_chain_world fixtures gained the reads, and test_scheduler_never_relaunches_own_merged_pr pins the rule. RED (ImportError) then GREEN, folded into the scheduler commit via fixup+autosquash; pre-commit pair re-run at the rewritten tip (tree identical)."
    - "F2 fix: removed the dead ChunkRunHandle.wait from the Protocol, _PopenHandle, and the scripted fake (no caller anywhere; the seam's own contract comment says poll-based)."
    - "Stage 2's deviations 1-7 stand as recorded; each was re-reviewed against the plan and judged sound (T32 drop per one-behavior-one-test; the schema pin flip is a drift gate, not a today-behavior pin)."
  out_of_scope:
    - "title: spell the --all-ready exit code when chunks are active in another dispatcher's flight; body: D1's refused case says 'nothing in flight', the implementation counts its own children only — an active-only world exits 3; filed as issue #2442 (backlog, dx, p3, effort:low, scope:existing)"
  blocker: null
```