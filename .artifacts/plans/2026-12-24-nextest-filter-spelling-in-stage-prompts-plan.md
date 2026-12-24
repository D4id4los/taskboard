# [Plan] Nextest filter spelling in stage prompts (#2369) — compressed docs chunk

- **Date**: 2026-12-24
- **Kind**: tiny docs-only chunk, run **compressed** per
  `docs/agent_dispatch.org` §7 — the dispatcher acts as planner and
  implementer directly: this plan is committed first, then the edits,
  then the PR. Three subagent sessions for three wording edits is
  ceremony, not discipline. No code, no script logic, no user-visible
  change (no UX journey plan applies).
- **Origin**: GitHub issue #2369 (labels `testing`, `dx`, `p3`,
  `effort:low`, `scope:existing`), filed by the stage-2 agent of the
  #2287 chunk after its targeted filter selected zero tests.

## 1. The fact

Measured live on nextest 0.9.148 during the #2287 chunk's stage 2: a
quoted positional filter is ONE bare substring, matched against whole
test names —

    cargo nextest run -p taskboard-ui-slint --test journey_suites 'us2_s6_cascade or us2_s7_delete_undo or us2_s8_delete_redo'

selects ZERO tests (`no tests to run`, exit 4) on a warm 1301-test
binary. The or-expression rides the filterset expression instead:

    cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us2_s6_cascade) or test(us2_s7_delete_undo) or test(us2_s8_delete_redo)'

The unquoted spelling is worse: the bare word `or` becomes its own
substring pattern and matches nearly every test.

## 2. Where the trap sits today (measured 2026-12-24)

Scanned every `.md`/`.org` file under `.artifacts/plans/`,
`.artifacts/reports/`, `.artifacts/templates/` and `docs/` on `main`
for a quoted `name or name` test filter on a `nextest run` line (and
across the three lines after one), minus every open lane's plan files
that differ from `main`:

- **Exactly one line carries the trap**: the stage-3 prompt of the
  #2256 chunk's plan,
  `.artifacts/plans/2026-12-23-fake-engine-settle-roster-rederive-plan.md`
  — `'us1_s8 or us1_s9 or us2_s6 or us2_s7'`. That chunk landed
  (#2256 closed 2026-12-23), so the line is historical; its
  parenthetical also claims "the bare positionals OR in nextest's
  filter DSL", which is false.
- The #2287 plan's two prompts were corrected on that chunk's branch
  and land with its PR.
- **Zero among the open lanes' unlanded plan files.**
- **No document states the rule** — neither `docs/`, `AGENTS.md`, the
  dispatch-plan template nor the stage digests mention how a positional
  filter behaves. That absence is why two planners wrote the same trap
  one day apart.

## 3. The edits (three files besides this plan)

1. `docs/testing_strategy.org` §9 (Test Suite Discipline — Hard
   Rules): one rule bullet — a positional filter is one bare substring;
   an or-expression rides `-E 'test(a) or test(b)'`; a stage prompt
   quotes the command it expects a stage to run, so it must spell that
   command in nextest's real syntax.
2. `.artifacts/templates/stage-digests/planner.md`: one rule line
   citing `docs/testing_strategy.org §9` — the planner's digest is the
   stage agent's first read (`docs/agent_dispatch.org` §5); a rule that
   lives only in a document nobody re-reads was observed to be missed.
   The digest's size cap (3.5 kB, `scripts/stage-digest-check.sh`) is
   the gate: the planner digest has 282 bytes free.
3. The #2256 plan's line: the command corrected to the `-E` spelling,
   the false parenthetical replaced by a dated correction note that
   keeps the original spelling on record.

Nothing else: no dispatch-template change (the template's prompts
inherit the rule through the planner digest and §9), no change to the
implementer or reviewer digests (they run the command the plan quotes;
the reviewer digest already binds them to report a gate they could not
run).

## 4. Gates

- The pre-commit hooks on each commit (the pinned shellcheck lint; the
  digest drift check, which is the gate for edit 2).
- Not run locally, and named here as skipped: the workspace suite,
  clippy and the coverage trio — no Rust path changes, and no script
  logic changes.
- The duplication stand-in is not applicable (no `.rs` file).

## 5. Bookkeeping

The PR closes #2369. Related, untouched: #2287 (where the trap was
measured), #2256 (the plan whose historical line is corrected),
#2290 (whose plan needed the same correction on its own branch).
