All proof points land. The deliberately unscripted `gh` call now fails with exit 1 and the loud `AssertionError` naming the law.

---

# Stage 3 follow-up report — CI fix on PR #2441 (chunk 9, `dx/harness-scheduling-status`)

## Verdict: fixed — the branch is hermetic again and the defect class is extinct

**What the failure was.** My landed-check fix (F1) made the scheduler's entry classification read one `gh pr list` per chunk without a DONE row — including on the refused `--all-ready` path. The two refused-path CLI tests ride `InterceptRunner`, whose unscripted calls fall through to the real binary; the real `gh` on my box is authenticated, so both tests passed locally while quietly reaching GitHub, and CI's unauthenticated runner got a `Transport` (exit 5 instead of 3). The `_all_ready_seams` docstring ("no gh read") had been stale since F1. The dispatcher's diagnosis reproduced exactly; I did not re-run its RED (evidence held, no doubt).

## What I fixed (TDD: RED first, then GREEN)

1. **Guard test RED first** — new `harness/tests/test_intercept_runner.py`: `test_unscripted_gh_is_refused_loudly` + `test_git_still_delegates_to_the_real_child`. RED quoted: under `GH_CONFIG_DIR=/var/tmp/gh-empty-config`, `uv run pytest tests/test_intercept_runner.py -q -p no:cacheprovider` → **exit 1**, `Failed: DID NOT RAISE <class 'AssertionError'>` (the fall-through happened; 1 failed, 1 passed).
2. **Fixture hardening (in scope, not deferred)** — `harness/tests/fixtures/intercept.py` now refuses an unscripted `gh` child with a raw `AssertionError` naming the law and the remedy — deliberately not a `HarnessError`, which the CLI would map to an exit code and hide the leak from the test. Real-git fall-through for the fixture repositories keeps working and is pinned by the second test. The fixture's module docstring records the incident (run 52817412183). No backlog issue filed — the dispatcher deferred to avoid a duplicate and I fixed it here.
3. **The two CLI tests** — `harness/tests/test_dispatch_cli.py`: `_all_ready_seams` scripts the entry classification's one gh list read (`b"[]"` — the live run's chunk holds no merged PR, its honest fact) and the stale docstring is corrected ("the entry classification's one gh list read is scripted"); `_seams` gained an optional runner parameter. Both tests remain at the CLI layer asserting the typed outcome (exit 3 / Usage kind).

## Proof, quoted with exit codes

- **RED (pre-fix)**: `GH_CONFIG_DIR=/var/tmp/gh-empty-config uv run pytest tests/test_intercept_runner.py -q -p no:cacheprovider` → exit 1, `DID NOT RAISE` (1 failed, 1 passed).
- **Full suite, CI condition**: `cd harness && GH_CONFIG_DIR=/var/tmp/gh-empty-config uv run pytest . -q -p no:cacheprovider` → **exit 0, 739 passed, 8 skipped**.
- **Full suite, normal environment** → **exit 0, 739 passed, 8 skipped** — with the hardening in place this also proves no test anywhere delegates an unscripted `gh` (the harmlessly-ignoring class would now raise).
- **Deliberately unscripted `gh` call now fails**: `uv run python -c …InterceptRunner().run(['gh','pr','list',…])` → **exit 1**, `AssertionError: unscripted gh child in tests: […] — gh is always the fake (design §15); script it with script()/script_always(), never fall through to the real binary`.
- Remaining gates: `uv run ruff check .` exit 0; `uv run ruff format --check .` exit 0 (166 files); `uv run mypy .` exit 0; `uv run harness commit lint --range origin/main..HEAD` exit 0 (the same three advisory `SubjectTooLong` warnings); `scripts/stage-digest-check.sh --self-test` exit 0 and `scripts/stage-digest-check.sh` exit 0; and the #1796 pair at the rewritten tip — `cargo fmt --all -- --check` exit 0, `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` exit 0.

## Commits and ship state

The test fix rode the scheduler commit via fixup + autosquash (hooks ran on the fixup commit; the pre-commit pair re-run at the rewritten tip); the fixture hardening is the standalone `test(harness): the intercept fixture refuses an unscripted gh (#2391)` commit with a body telling the incident. No Rust-relevant path staged (grep exit 1 before both commits); every commit stands alone. Final commit list (oldest first): `a56d4ecd5`, `4465778e5`, `2fe9b09ba`, `8229a6e4d`, `b97010a82`, `3034f50e8`, `77e64e25d`, `ded03c67f`, `a015c9092`, `218100f6e`.

Pushed with `git push --force-with-lease origin dx/harness-scheduling-status` → `a059ebaf4...218100f6e` (forced update). **`git rev-parse HEAD` = `218100f6e1c6cb0dfe35a025edb7780e726768a8` = the PR's `headRefOid`** = `origin/dx/harness-scheduling-status`, tree clean. The PR body was refreshed (test count 739, a "CI incident fix" paragraph) and still carries exactly one close keyword, `Closes #2391`. CI is the dispatcher's from here — not watched, nothing merged, `main` untouched, worktree left in place.

```yaml
harness_stage_report:
  v: 1
  chunk: 9
  stage: 3
  status: done
  commits:
    - a56d4ecd5
    - 4465778e5
    - 2fe9b09ba
    - 8229a6e4d
    - b97010a82
    - 3034f50e8
    - 77e64e25d
    - ded03c67f
    - a015c9092
    - 218100f6e
  gates:
    - {cmd: "GH_CONFIG_DIR=/var/tmp/gh-empty-config uv run pytest . -q -p no:cacheprovider", exit: 0, passed: 739, failed: 0}
    - {cmd: "uv run pytest . -q -p no:cacheprovider", exit: 0, passed: 739, failed: 0}
    - {cmd: "uv run ruff check .", exit: 0, passed: 0, failed: 0}
    - {cmd: "uv run ruff format --check .", exit: 0, passed: 166, failed: 0}
    - {cmd: "uv run mypy .", exit: 0, passed: 166, failed: 0}
    - {cmd: "uv run harness commit lint --range origin/main..HEAD", exit: 0, passed: 7, failed: 0}
    - {cmd: "cargo fmt --all -- --check", exit: 0, passed: 0, failed: 0}
    - {cmd: "scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings", exit: 0, passed: 0, failed: 0}
    - {cmd: "scripts/stage-digest-check.sh --self-test", exit: 0, passed: 3, failed: 0}
    - {cmd: "scripts/stage-digest-check.sh", exit: 0, passed: 0, failed: 0}
    - {cmd: "uv run pytest tests/test_intercept_runner.py -q -p no:cacheprovider (RED before the fix, under the empty config dir)", exit: 1, passed: 1, failed: 1}
    - {cmd: "uv run python -c (deliberately unscripted gh call)", exit: 1, passed: 0, failed: 0}
  tests_added: 2
  goldens_touched: []
  deviations:
    - "The two refused --all-ready CLI tests now script the entry classification's gh list read (b\"[]\" — the live run's chunk holds no merged PR); the stale 'no gh read' docstring in _all_ready_seams is corrected; _seams gained an optional runner parameter."
    - "InterceptRunner (harness/tests/fixtures/intercept.py) now refuses an unscripted gh child with a raw AssertionError naming the law — chosen in scope over a backlog issue, per the dispatcher's option 2; real-git fall-through keeps working and is pinned by test_git_still_delegates_to_the_real_child."
    - "The test fix rode the scheduler commit (fixup + autosquash); the fixture hardening is the standalone commit 218100f6e (test(harness), with a body telling the CI incident); the pre-commit pair was re-run at the rewritten tip."
  out_of_scope:
    - title: spell the --all-ready exit code when chunks are active in another dispatcher's flight
      body: "D1's refused case says 'nothing in flight', the implementation counts its own children only — an active-only world exits 3. Discovered during the first review round and filed with the full label set: issue #2442 (backlog, dx, p3, effort:low, scope:existing)."
  blocker: null
```