The commit landed cleanly: `bea9212e` on `dx/harness-commit-lint`, tree clean, pre-commit hook chain green (exit 0, including the gated clippy preflight). Stage 1 is complete.

## Stage-1 report — chunk 6, commit lint (#2388)

**Plan path:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint/.artifacts/plans/2026-12-29-harness-commit-lint-plan.md` (committed as `bea9212e377ef4fa211f35f53d6bbc6065c7407c`, `docs(plan): the chunk-6 commit-lint measured rules and TDD plan (#2388)`, conformance table in the body).

**Conformance table** (measured before any rule, `origin/main` @ `bbd338637`, 4,302 commits; parse = split at first `": "`, header `<type>(<scope>)`):

| Candidate rule | Conforming | Rate | ≥ 99 % | Admission |
|---|---|---|---|---|
| Type token in the seven (`BadType`) | 4288/4302 | 99.67 % | yes | violation |
| Non-empty scope (`MissingScope`) | 4274/4302 | 99.35 % | yes | violation |
| Empty scope (`EmptyScope`) | 4302/4302 | 100.00 % | yes | violation |
| `": "` separator + well-formed header (`MissingSeparator`) | 4299/4302 | 99.93 % | yes | violation |
| No WIP marker, `\bwip\b` case-insensitive (`WipSubject`) | 4302/4302 | 100.00 % | yes | violation |
| Subject ≤ 72 chars | 2732/4302 | 63.51 % | no | **warning only** |
| Body present (`MissingBody`) | 3980/4302 | 92.52 % | — | **law-derived violation** (design §11 scopes the gate to subject rules; AGENTS §8 "plus a body"; lint ranges are branch-local so no real history is rejected — risk R1) |
| Distinct subjects (`DuplicateSubject`, range-scope) | 4294/4302 | 99.81 % | yes | violation |

Outliers are listed in plan §1 as the evidence per rule: 14 bad types (dependabot `build(deps)`, `style`, `revert`, `review`, `perf`, one `doc` typo), 28 scope-less `docs:`/`test:`/`ci:`/`refactor:` commits, 3 compound headers (`docs(plan)+refactor(ui): …` → classified `MissingSeparator`), 1,570 over-length subjects, 322 body-less (historical subject-only `docs(plan)` plan commits), 4 duplicated subjects.

**Key decisions (plan §2, D1–D16):** admitted rule set frozen at the table's violations + two warnings (`SubjectTooLong`, `UnsafeRootMissing`); findings dataclasses (`MessageFindings`/`DiffFindings`) instead of the design's sketched bare-list return, so warnings get a typed channel (recorded deviation); exact SPDX first-line bytes per tier with the AGPL carve-out for `taskboard-app`/`taskboard-ui-slint`; the mandated `git show -s --format=%B` / `git diff-tree --no-commit-id --name-status --diff-filter=A -r` argv shapes plus `--root` for root commits; `rev-list --reverse --no-merges`; `commit make` lint→add→`commit -F` with hooks on, explicit paths or `--all`, refusals exit 3 with typed payloads, no `--no-verify` anywhere (pinned via a new `RecordingRunner` test fixture); the shim verbatim at `harness/hooks/commit-msg` (disabled per Q9; uv-absent and tooling-failure skips never block, exit 1 rejects); no log-store writes (P5's list excludes local commits); CLI `PositionalSpec.remainder` additive extension and the exact-set verb pin extended in place.

**Test catalogue:** ~30 named tests across `harness/tests/test_commitlint_lint.py`, `test_commitlint_range.py`, `test_cli_commit.py` (plus the in-place extension of `test_cli.py`'s exact-set pin) and the bash fixture `tests/scripts/harness-commit-msg-shim-test.sh` with a new CI step — each with its RED→GREEN order in plan §4.

**Risks:** R1 full-history `MissingBody` flood (README + #2395 guidance), R2 argparse REMAINDER `--` handling across 3.12/3.14 (normalising strip), R3 cold-venv shim latency (exit-5 skip), R4 cwd-inherited git (no `--repo` on the design surface), R5 compound-header classification. **Estimated diff:** ~1,300 lines, ~60 % tests.

**Backlog:** #2407 filed (searched first; no existing issue covered it) — `harness/hooks/commit-msg` escapes CI's pinned-shellcheck globs until the cutover chunk extends them; chunk 6 may not touch `.githooks/`.

```yaml
harness_stage_report:
  v: 1
  chunk: 6
  stage: 1
  status: done
  commits:
    - bea9212e377ef4fa211f35f53d6bbc6065c7407c
  gates:
    - cmd: pre-commit hook chain on the plan commit (cargo fmt --check; slint token lint; mockup-tokens --check; stage-digest-check; pinned shellcheck scripts/+tests/+.githooks; memory-gate --preflight clippy --workspace --all-targets -- -D warnings)
      exit: 0
      passed: 6
      failed: 0
  tests_added: 0
  goldens_touched: []
  deviations:
    - lint_commit_message/lint_commit_diff return MessageFindings/DiffFindings dataclasses instead of design §11's sketched list[CommitViolation] — warnings need a typed channel that never changes the exit code; recorded in plan §2 D5
    - lint_commit_diff takes the fetched AddedFile listing (design's "tree" clarified); subprocess IO stays in range.py per the module law
    - diff-tree gains --root beyond the dispatch-mandated spelling so fixture root commits cannot silently pass the SPDX lint (D8)
    - shim location is harness/hooks/commit-msg per dispatch §7 and ruling Q9, not design §11's .githooks/commit-msg spelling (cutover state)
  out_of_scope:
    - title: "harness/hooks/commit-msg escapes CI's pinned shellcheck lint globs — the cutover chunk extends the globs when it wires the hook"
      body: "Filed as D4id4los/taskboard#2407 with labels backlog, ci, dx, p3, effort:low, scope:existing. Chunk 6 may not change .githooks/ (acceptance pins it byte-unchanged), so the shim stays unlinted by CI until #2395 adds harness/hooks/* to run_pinned_lint."
  blocker: null
```
