# Mutation lane: rename the `app-pdf` family to `app-commands` (chunk plan)

Operator ruling 2026-12-19, Decision 44 = option 1 (label-only) of
`.artifacts/reports/2026-12-19-mutation-sweep-followup-report.md` §6.
**Compression** (docs/agent_dispatch.org §7): docs/CI-only change —
three files (the workflow, `docs/testing_strategy.org` §13, this
plan); no Rust touched, no cargo build expected; validation is a YAML
parse plus a live-reference grep, not the code gates.

## Change

- `.github/workflows/mutation-testing.yml`: SPECS row family key
  `app-pdf` → `app-commands` (selector, slices, apt set, gate
  unchanged); the sizing-comment line and the app-core complement
  block follow the new name; one Decision 44 note added to app-core's
  sizing comment (carries the `src/pdf` tree: 271 mutants ≈ 8 % of its
  wall, measured 2026-12-18, follow-up report §6). All consumers of
  the family name are templated on `matrix.spec` (job/step names,
  swept markers, artifact names) and follow automatically; finalize
  counts markers by count, not by name.
- `docs/testing_strategy.org` §13: the family list and the #1338
  complement sentence follow the new name; one sentence records the
  rename and the src/pdf fact.

## Non-goals

No selector, shard-count, `enforce`/`measure`, or timeout change;
`scripts/mutation-accepted.txt` untouched; historical plans and
reports keep their `app-pdf` mentions (they record what was true
then).

## Rename pre-condition: persisted-state check

GitHub ruleset `protect-main` (id 24679930, active) requires: Code
Quality & Linting, Security & License Audit, Test Execution, Code
Coverage, MSRV Check — none embed a mutation job/family name. The
family name persists nowhere: `refs/mutation-baseline/main` is a
commit pointer, `scripts/mutation-accepted.txt` keys on file-path
mutant names (zero family mentions), swept markers and artifacts are
per-run. Renaming is safe.

## Validation

`python3 -c "import yaml; yaml.safe_load(...)"` on the workflow;
`grep -rn 'app-pdf'` over `.github scripts docs .artifacts/plans
.artifacts/reports` must show zero live references (dated plans and
reports keep theirs).
