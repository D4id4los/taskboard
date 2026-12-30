Review complete. Final report below.

## Verdict

**Approved and shipped.** The landed implementation of chunk 6 conforms to the stage-1 plan (`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint/.artifacts/plans/2026-12-29-harness-commit-lint-plan.md`), design §11, and all nine functional traps in the dispatch prompt. One test-coverage gap against the plan's own catalogue was found and fixed on the branch (commit f39e2498c). PR: **https://github.com/D4id4los/taskboard/pull/2409** (dx/harness-commit-lint → main, OPEN).

## Rebase state

`git fetch origin --prune` showed origin/main unmoved at bbd338637 — the branch's exact base — so no rebase and no history rewrite occurred (and the branch had never been pushed; plain push). The sanctioned verification pair ran at the tip anyway: `cargo fmt --all -- --check` exit 0; `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` exit 0 (incremental, pre-warmed lane target dir).

## Findings

**Functional traps — all confirmed:**
- (a) Every rule traces to the conformance table or to law. See the adjudication below.
- (b) Warnings never change an exit code: `harness/src/harness/cli.py` computes exit from `findings.violations` only; `test_warnings_only_exits_zero` pins a warnings-only result as exit 0 with a non-empty warnings list.
- (c) The two SPDX strings byte-match AGENTS.md §6 exactly (mechanically compared); `AGPL_CRATES` covers both `taskboard-app` and `taskboard-ui-slint`; wrong-tier and line-1-exact cases are pinned by tests.
- (d) `--diff-filter=A` is in the mandated diff-tree argv (`harness/src/harness/commitlint/range.py`), the parse admits only first-field `A` lines, and a test proves an `M` line never fetches content.
- (e) `--no-merges` excludes merges at rev-list (fixture merge test pins the merge sha absent) and a duplicated subject yields one `DuplicateSubject` with both shas in enumeration order.
- (f) `grep -rn "no-verify" harness/src/ harness/hooks/` → no match; `grep -rn '"-A"' harness/src/` → no match; `commit make` builds `["git", "add", "--all"]` or `["git", "add", "--", *paths]` then `["git", "commit", "-F", <file>]`; `test_no_no_verify_anywhere_in_recorded_argv` is the machine oracle.
- (g) `git diff origin/main...HEAD --stat -- .githooks/` is empty; the shim is at `harness/hooks/commit-msg`, mode 100755, text matching plan D12 verbatim. Ruling Q9 honored ("not yet"; cutover #2395).
- (h) Fixture row 4 proves uv-absent → exit 0, zero stub invocations, stderr non-empty.
- (i) Self-lint run by me after the fixes: `uv run harness commit lint --range origin/main..HEAD` — exit 0, one `SubjectTooLong` warning row (81baa129e, 75 chars). Warnings-only, as designed.

**Dispatcher point (1) — the ≥99 % reading.** The reading that holds: design §11 scopes the measured gate to **subject rules** ("Subject rules are data-driven … a rule enters only at ≥ 99 %"), and lists the body rule separately from AGENTS §8 — the stage-1 plan §1/D2 records exactly this, with the 92.52 % row present as evidence, not as a gate. The same reasoning covers the two diff rules (`MissingSpdx`, `UnsafeRootMissing`): law-derived from AGENTS §6, with D6's verified on-main convention (every `.rs` carries the header as line 1) as their evidence. So the strict trap-(a) wording ("every rule … at ≥ 99 %") does not hold literally, but no rule is unaccounted: each traces either to a ≥ 99 % subject row or to an explicit law-derived admission in the plan. The range lint cannot reject landed history: its documented spellings are branch-local (`origin/main..HEAD`, `--message-file`); duplicates are range-scoped by construction; the full-history flood is recorded as risk R1 in the plan and the README warns against it.

**Dispatcher point (2) — standalone history.** Verified by me: each of the 9 commits archived to scratch and `uv run pytest .` run there — bea9212e3: 149 passed, 8aad6caec: 164, c7a97b81f: 177, 81baa129e: 185, 6a750c649: 193, 1cdab8f25: 202, 029af6c5f: 202, ffd6e79db: 202, f39e2498c: 203 (2 pre-existing skips throughout). The amended 81baa129e stands alone; the history repair is sound.

**Dispatcher point (3) — the golden.** `harness/tests/test_cli_commit.py::test_commit_lint_human_table_matches_golden` compares `out == golden.read_text()` — byte-for-byte. It is the chunk's only human-table pin; audited every new test in all three new test files, the shim fixture script, and the test_cli.py pin: all other assertions are typed (dataclass variants/fields, exit codes, argv lists, JSON document structure, git structural facts) or structural (stderr non-emptiness, stub-log argv shapes — the machine interface the plan's B11 sanctions). No notice/message/table text assertions anywhere else. No golden was regenerated; the one new golden has its recorded cause.

**Mandate findings (code quality / SRP / tests):**
- Module law holds: `lint.py` is pure (no runner import), `range.py` is the only git spawner in the package, `cli.py` never imports subprocess (the AST law test still pins it at `harness/tests/test_cli.py:103`), `runner.py` and `config.py` untouched. No `[project] dependencies` or lock change. Function bodies hold one abstraction level; comments state constraints (the `--root`-after-mandated-flags rationale is the best example).
- **The one real finding (fixed):** the stage-1 plan's B7 duplicate-subject bullet specifies the verb layer ("one `DuplicateSubject` document, `commits == (sha1, sha2)` in enumeration order; exit 1"), but only the pure-layer grouping test landed — no test observed the duplicate document shape or the exit code at the CLI layer, so a regression dropping duplicates from the violations list (exit 0) or mis-mapping their document would have passed the suite. Stage 2's deviation note ("each behaviour still observed once at its owning layer") did not hold for this bullet's CLI half. Fixed with `test_duplicate_subject_document_exits_1` (exact-document structural assertion on a real fixture repo); it passed against the landed implementation — coverage restoration, no defect. Committed as f39e2498c with hooks on.
- Stage-2's recorded deviations were each verified and accepted: the B7/B8 layer split (the CLI cases that did land: BadType document + `commit` field, clean range, unresolvable exit 5), the `WIP:` prefix pin (one `WipSubject` instance — `": "` present so the bare header also fails the grammar, and D3.3 forbids suppressing it — correct behaviour), exclusive header classification (matches D3's wording), the shared `commit_subject` helper, the `git_repo.py` fixture, the golden-pinned table shape, and the docstring phrasing without the literal `--no-verify` token (the recording-runner test is the oracle).

## What I fixed

- f39e2498c — `test(harness): the range duplicate document joins the CLI pins (#2388)`: the missing B7 verb-layer duplicate-subject pin in `harness/tests/test_cli_commit.py`.

## Gate evidence (all run by me at the post-review tip)

- `cargo fmt --all -- --check` — exit 0
- `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` — exit 0
- `uv run ruff check .` — exit 0
- `uv run ruff format --check .` — exit 0
- `uv run mypy .` — exit 0 (44 source files)
- `uv run pytest .` — exit 0 (203 passed, 2 skipped)
- `bash tests/scripts/harness-commit-msg-shim-test.sh` — exit 0 (6/6 ok)
- `uv run harness commit lint --range origin/main..HEAD` — exit 0 (one SubjectTooLong warning row)
- Per-commit standalone `uv run pytest .` over all 9 commits — every one green (counts above)

## Backlog

No new out-of-scope work discovered; nothing filed. The one known gap (the shim escaping CI's pinned-shellcheck globs until cutover) is already #2407, filed by stage 1.

Scope ends here: PR open, CI watch/teardown/at-merge closures belong to the dispatcher. Worktree left in place; no merge; main untouched.

```yaml
harness_stage_report:
  v: 1
  chunk: 6
  stage: 3
  status: done
  commits:
    - bea9212e3 # docs(plan): the chunk-6 commit-lint measured rules and TDD plan (#2388) (stage 1)
    - 8aad6caec # feat(harness): the commit-message lint's measured subject rules (#2388)
    - c7a97b81f # feat(harness): the SPDX diff lint and the unsafe-root warning (#2388)
    - 81baa129e # feat(harness): the commit-range enumerator over the injected runner (#2388)
    - 6a750c649 # feat(harness): the commit lint verb (#2388)
    - 1cdab8f25 # feat(harness): the commit make verb (#2388)
    - 029af6c5f # feat(harness): the disabled commit-msg hook shim (#2388)
    - ffd6e79db # docs(harness): the commit verbs README section (#2388)
    - f39e2498c # test(harness): the range duplicate document joins the CLI pins (#2388) (stage 3)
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
      passed: 0
      failed: 0
    - cmd: uv run mypy .
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run pytest .
      exit: 0
      passed: 203
      failed: 0
    - cmd: bash tests/scripts/harness-commit-msg-shim-test.sh
      exit: 0
      passed: 6
      failed: 0
    - cmd: uv run harness commit lint --range origin/main..HEAD
      exit: 0
      passed: 1
      failed: 0
    - cmd: per-commit standalone uv run pytest . over all 9 commits (scratch archives)
      exit: 0
      passed: 9
      failed: 0
  tests_added:
    - "harness/tests/test_cli_commit.py::test_duplicate_subject_document_exits_1 (stage 3: the plan B7 verb-layer duplicate document + exit 1 pin; coverage restoration, passes against the landed code)"
    - "stage 2's suite unchanged and verified: 28 lint + 8 range + 17 CLI tests, the in-place exact-set verb pin, 6 shim fixture rows"
  goldens_touched: []
  deviations:
    - "no rebase was needed: origin/main unmoved at bbd338637 (the branch's base), no history rewritten, first push was plain"
    - "finding fixed on the branch (f39e2498c): the stage-1 plan's B7 duplicate-subject bullet specifies the CLI document shape and exit 1, but only the pure-layer grouping test had landed; stage 2's 'each behaviour observed once at its owning layer' claim did not hold for that bullet's CLI half"
    - "trap (a) adjudicated: the >= 99 % gate binds the subject rules (design §11's own scoping); MissingBody (92.52 % row present), MissingSpdx and UnsafeRootMissing are law-derived from AGENTS §6/§8 with evidence recorded in the plan; documented spellings are branch-local, so the range lint cannot reject landed history"
    - "stage 2's recorded deviations each verified and accepted (B7/B8 layer split, WIP-prefix single-instance pin, exclusive header classification, commit_subject helper, git_repo fixture, golden-pinned table shape, docstring hook-law phrasing)"
  out_of_scope: []
  blocker: null
```
