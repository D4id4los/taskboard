Stage 2 is complete. Here is the report.

## Chunk 6 stage-2 report — commit lint (`dx/harness-commit-lint`, #2388)

All work is in `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint`, branch `dx/harness-commit-lint`, implemented per the stage-1 plan (`.artifacts/plans/2026-12-29-harness-commit-lint-plan.md`) in TDD order (RED observed for the expected reason before each GREEN), committed after each behaviour went green.

### Final gate commands, verbatim, with exit codes and counts

From `harness/` at the rewritten tip:

- `uv run ruff check .` — exit 0 — "All checks passed!"
- `uv run ruff format --check .` — exit 0 — "44 files already formatted"
- `uv run mypy .` — exit 0 — "Success: no issues found in 44 source files" (strict, no `type: ignore` anywhere in the new code)
- `uv run pytest .` — exit 0 — **202 passed, 2 skipped** (the 2 skips are the pre-existing `HARNESS_SMOKE` tier; baseline was 149 passed, so +53 new tests)
- `bash tests/scripts/harness-commit-msg-shim-test.sh` — exit 0 — **6/6 ok** rows
- `uv run harness commit lint --range origin/main..HEAD` — exit 0 — one warning row (`SubjectTooLong`, 75 chars, on the range-enumerator commit's subject — warnings never change the exit code; the measurement shows real subjects exceed 72, which is why length is warning-only)
- `git diff origin/main...HEAD --stat -- .githooks/` — empty (ruling Q9 honoured: `.githooks/` byte-unchanged)
- branch diff scanned for Rust-relevant paths (`.rs`, `Cargo.toml`, `Cargo.lock`, `.cargo/*.toml`) — none; `git diff --cached --name-only` was checked before every commit
- `grep -rn "no-verify" harness/src/` — no match; `grep -rn '"-A"' harness/src/` — no match (the machine oracle is `test_no_no_verify_anywhere_in_recorded_argv` over the `RecordingRunner`)

### Tests added (53 pytest + the bash fixture)

- `harness/tests/test_commitlint_lint.py` — 28 (B1–B5: every violation variant and warning, the acceptance fixture subject passes, the two SPDX acceptance cases verbatim, line-1-exact, tier mapping both ways, root carve-out, independence, length boundary)
- `harness/tests/test_commitlint_range.py` — 8 (B6/B7: mandated argv pins incl. the `--root` addition, lazy content fetch, non-`.rs` never fetched, per-commit lint, merge skipping, duplicate grouping with both shas in enumeration order, unresolvable range and absent binary → `Tooling`)
- `harness/tests/test_cli_commit.py` — 17 (B7-CLI/B8–B10: typed JSON documents with `commit` fields, zero-subprocess message mode, warnings-only exit 0, usage combos, human-table golden, range exit codes 0/1/5, `commit make` `-F`/add-order/space-path/`--all`/leading-`--` pins, lint/add/hook refusals at exit 3 with `stage` and child returncode, no-hook-skipping-flag machine oracle)
- `harness/tests/test_cli.py` — the exact-set verb pin extended in place with `("commit", "lint")` and `("commit", "make")` (never weakened)
- `tests/scripts/harness-commit-msg-shim-test.sh` — 6 rows in the `pre-commit-shellcheck-test.sh` idiom (existence outside `.githooks/`; clean passthrough; finding blocks; could-not-run skips with stderr non-empty; uv absent skips with zero invocations; root resolution)

### History repair (found in pre-report verification)

Commit 3 originally staged `range.py` (which imports `commit_subject`) without the matching `lint.py` change, so commits 3–7 were broken standalone. Repaired by reset to commit 3, amending the missing `lint.py` hunk in, and re-picking commits 4–7. `git diff <old-tip> <new-tip>` is exactly that one hunk; the pre-commit hook ran on the amend; every gate and the branch self-lint were re-run at the rewritten tip. Commits below carry the post-repair SHAs.

### Deviations from the plan (each with its reason)

1. B7's CLI exit-code/document assertions land in commit 4 with the verb; commit 3 carries pure-layer equivalents (`pytest.raises(Tooling)`). Reason: the verb does not exist until commit 4, and the plan's own "every commit stands alone" + gates-after-every-change requires the split; each behaviour is still observed once at its owning layer.
2. `test_wip_subject_reported_as_prefix` pins one `WipSubject` instance rather than a single-element tuple: `"WIP:"` contains `": "`, so its bare header also fails the grammar and D3.3's independence law forbids suppressing `MissingSeparator`.
3. Header classification is exclusive — the type check has priority over `EmptyScope`/`MissingScope`, mirroring D3's explicit bare-type wording; recorded in `_header_violations`' docstring.
4. `commit_subject` added to `lint.py` (not in D5's API sketch): the one definition of the subject, shared by the message lint and the range's duplicate grouping.
5. `tests/fixtures/git_repo.py` created (§9 named only `recording.py`): the throwaway-repo idiom is shared by three test files; one copy, not three.
6. The human tables' shape (`channel/kind/detail`, plus `commit` in range mode) was open in the plan; pinned by the new golden.
7. `_run_commit_make`'s docstring states the hook law without the literal flag token, so stage 3's mechanical `grep src/` is clean; the machine oracle remains the recording-runner test (the plan itself rejected source scans as false-positive-prone).

### Issues

No new out-of-scope work discovered this stage, so no new issues. `#2407` (filed by stage 1: `harness/hooks/commit-msg` escapes CI's pinned-shellcheck globs until cutover) was verified open and accurate — no new information to add. `#2388` is the chunk issue. No goldens were regenerated; one new golden was created per the plan.

```yaml
harness_stage_report:
  v: 1
  chunk: 6
  stage: 2
  status: done
  commits:
    - 8aad6caec # feat(harness): the commit-message lint's measured subject rules (#2388)
    - c7a97b81f # feat(harness): the SPDX diff lint and the unsafe-root warning (#2388)
    - 81baa129e # feat(harness): the commit-range enumerator over the injected runner (#2388) (amended: includes lint.py commit_subject)
    - 6a750c649 # feat(harness): the commit lint verb (#2388)
    - 1cdab8f25 # feat(harness): the commit make verb (#2388)
    - 029af6c5f # feat(harness): the disabled commit-msg hook shim (#2388)
    - ffd6e79db # docs(harness): the commit verbs README section (#2388)
  gates:
    - cmd: uv run ruff check .
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run ruff format --check .
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run mypy .
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run pytest .
      exit: 0
      passed: 202
      failed: 0
    - cmd: bash tests/scripts/harness-commit-msg-shim-test.sh
      exit: 0
      passed: 6
      failed: 0
    - cmd: uv run harness commit lint --range origin/main..HEAD
      exit: 0
      passed: 1
      failed: 0
  tests_added:
    - "harness/tests/test_commitlint_lint.py: 28 tests (B1-B5)"
    - "harness/tests/test_commitlint_range.py: 8 tests (B6-B7 pure layer)"
    - "harness/tests/test_cli_commit.py: 17 tests (B7 CLI, B8-B10)"
    - "harness/tests/test_cli.py: exact-set verb pin extended in place (+commit lint, +commit make)"
    - "tests/scripts/harness-commit-msg-shim-test.sh: 6 fixture rows (B11)"
  goldens_touched:
    - created harness/tests/goldens/commit_lint_table.txt (new, planned in stage-1 plan §9/B8: pins the human lint table byte-for-byte; no existing golden regenerated)
  deviations:
    - "B7's CLI exit-code/document tests land in commit 4 with the verb; commit 3 carries pure-layer equivalents (raises Tooling) - the plan's every-commit-stands-alone + gates-after-every-change requires the split; each behaviour still observed once at its owning layer"
    - "test_wip_subject_reported_as_prefix pins one WipSubject instance, not a single-element tuple: 'WIP:' carries ': ' so its bare header also fails the grammar and D3.3 independence forbids suppressing MissingSeparator"
    - "header classification is exclusive: the type check has priority over EmptyScope/MissingScope, mirroring D3's explicit bare-type wording (recorded in _header_violations docstring)"
    - "commit_subject helper added to lint.py (not in D5's API sketch): one definition of the subject shared by message lint and range duplicate grouping"
    - "tests/fixtures/git_repo.py created (plan named only recording.py): throwaway-repo idiom shared by three test files, one copy"
    - "human table shape (channel/kind/detail + commit column in range mode) was open in the plan; pinned by the new golden"
    - "_run_commit_make docstring states the hook law without the literal --no-verify token so stage 3's mechanical grep src/ is clean; machine oracle is test_no_no_verify_anywhere_in_recorded_argv"
    - "history repair: commit 3 amended (81baa129e) to include lint.py's commit_subject (originally left unstaged, making commits 3-7 broken standalone); commits 4-7 re-picked on top (new SHAs); verified git diff old-tip new-tip is exactly that hunk and all gates + self-lint re-run at the rewritten tip"
  out_of_scope: []
  blocker: null
```
