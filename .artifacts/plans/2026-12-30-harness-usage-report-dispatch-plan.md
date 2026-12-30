# [Plan] Pipeline Harness — Usage Report (Trial Run) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-30
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 1 docs chunk of the pipeline
  harness's first usage report: the measurement of the harness-driven
  runs from `harness usage report`. No code in this commit.
- **Origin**: `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
  §13 "What opens next" item 2 (normative: the report's purpose) and
  §10 item 4 (`harness usage report`'s contract); the design plan
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` §5
  (the usage report verb's CLI-surface row), §12 (the usage data the
  ledger records), §13 (the ledger's stage rows), §14 (the read-only
  agent surface) and §18; the operator's 2026-12-29 acceptance of that
  round (design §17),
  whose cutover (chunk 11, #2395) names this chunk as its
  `--compressed` trial run (implementation dispatch plan §12 item 7).
- **Status**: READY — dispatchable once chunk 9 (#2391, the usage
  report verb) and chunk 11 (#2395, enforcement) have landed. It is
  dispatched by the pipeline harness itself —
  `harness dispatch run --plan <this file> --chunk 1 --compressed --milestone pipeline-harness`
  from the cutover branch's `harness/` — never by hand; the dispatcher
  observes and records (implementation dispatch plan §12, last
  acceptance item).

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | implementation dispatch plan §13 item 2 and §10 item 4; design §12 | `docs/harness-usage-report` | one report under `.artifacts/reports/` measuring the harness-driven runs from `harness usage report`; no code, no tests, no law text | no UX plan in origin | S |

**Dependency graph**: one chunk, gated on the merges of #2391 and
#2395; it depends on no other chunk of any plan.

**Dispatch mechanics**: the pipeline harness executes this plan
(`harness dispatch run`, design §13). It creates the chunk's worktree
with `harness wt create` off the fetched `origin/main`, assembles every
stage prompt from the committed discipline template (design §12)
plus this plan's prompt and markers, spawns the roster agents, parses
each stage's hand-off block, re-runs the package gates at HEAD, pushes
the branch and opens the PR with the `Closes #2438` body, merges on
green through `pr merge`'s guards, and performs the at-merge closures
and the guarded teardown. The agents therefore never call `gh`, never
`git push`, never a bare `cargo` — the cutover's enforcement denies
all three (design §14, ruling Q5) — and every read goes through a
`harness` verb. The long-command discipline, the stage-exit
verification and the resource law of `docs/agent_dispatch.org` §2 bind
the agents through the discipline template the orchestrator prepends.
Under `--compressed` — this chunk's named dispatch mode — the walk is
stage-2-only: the orchestrator spawns the stage-2 agent first and,
once stage 2 verifies, goes straight to `pr_open` (design §13's
compressed mode; chunk 9 pins the transition rows), so the
orchestrator's stage-2 verification is also the review stage and
`Prompts 1.1` and `1.3` are carried for a hand-dispatched round only.

**Shared execution model** (binding for the chunk; the orchestrator
is the dispatcher here):

0. **Every stage, every agent**: out-of-scope findings travel in the
   stage report's `out_of_scope`; the harness files them as
   `backlog:` issues or comments (AGENTS.md §7 standing authorization
   for the harness; design §14, ruling Q5). An agent under enforcement
   opens no issue itself.
1. **Stage 1 — planning agent** (hand-dispatched rounds only — the
   compressed walk starts at stage 2): writes the plan at
   `.artifacts/plans/<today>-harness-usage-report-plan.md` in the
   house `[Plan]` style, resolving every open question with a
   recorded decision, and commits it (`docs(plan): …`). No
   implementation, no push.
2. **Stage 2 — implementation agent** (the compressed walk's only
   agent stage): executes the chunk brief below — §2's Covers and
   Acceptance; measures first, then decides the report's section list
   from the measurements; every commit standalone (rebase-merge
   hygiene); does not push or open a PR. Reports deviations.
3. **Stage 3 — review agent** (a hand-dispatched round only; see
   above): reviews the entire branch diff versus `origin/main`
   against the chunk's acceptance list plus the mandate below, fixes
   every finding on the branch, and reports a verdict. Never pushes,
   never merges, never touches `main`.

**Evidence & artefact mandate** (stage 3, this chunk): every factual
claim carries evidence (the command run + observed outcome, or a
verifiable source + what it states) and the measurements are
reproducible from the report's method section; recommendations are
decision-grade (options, trade-offs, exactly **one** recommendation,
consequences for later work); repo hygiene (scratch code and captured
payloads never land — evidence is excerpts inside the report; the PR
diff is exactly the chunk's artefacts); scope discipline (out-of-scope
ideas go to the stage report's `out_of_scope`, not into the report).

## 2. Chunk 1 — the harness usage report (`docs/harness-usage-report`, #2438)

- **Covers** (normative: the implementation dispatch plan §13 item 2
  and §10 item 4; design §5, §12 and §14):
  1. `.artifacts/reports/<YYYY-MM-DD>-harness-usage-report.md` — the
     tokens and retries per chunk, stage and model of every run the
     dispatch ledger records, read from `harness usage report`; a
     stage whose usage the ledger does not know is reported as
     unknown, never as zero; gate deferrals per stage where the
     ledger records them; one decision-grade recommendation for the
     improvement loop the logging store exists for.
  2. **Explicit non-goals**: no code, no test, no golden, no law text,
     no change to any verb; no issue closed other than this chunk's.
- **docs-only**: the chunk's entire diff is the report file under
  `.artifacts/`; it touches no source, test, script or law file, so
  the cutover's trial runs it `--compressed` and stage 3 is the
  orchestrator's verification of the stage-2 facts.
- **Deliverable**: `.artifacts/reports/<YYYY-MM-DD>-harness-usage-report.md`
  (stage 2) — the whole allowed diff under `--compressed`, the chunk's
  named dispatch mode; a hand-dispatched round that runs stage 1 adds
  `.artifacts/plans/<YYYY-MM-DD>-harness-usage-report-plan.md` to the
  diff.
- **Acceptance**:
  - [ ] `git diff --stat origin/main...HEAD` lists exactly
        `.artifacts/reports/<YYYY-MM-DD>-harness-usage-report.md` (a
        hand-dispatched round lists the stage-1 plan file beside it).
  - [ ] Every number in the report is followed by the `harness` verb
        invocation that produced it and a verbatim excerpt of that
        invocation's output (the evidence & artefact mandate).
  - [ ] Unknown usage appears as unknown; no cell shows `0` for a
        stage the ledger cannot account for.
  - [ ] The report names each run by its ledger run id, its chunk and
        its PR, and covers every run row `harness dispatch status`
        returns at writing time.
  - [ ] Exactly one recommendation, with its consequences for later
        work.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the pipeline-harness usage-report dispatch plan ("the harness usage report", branch docs/harness-usage-report, issue #2438) in the taskboard repo. This prompt is carried for a hand-dispatched round only: under `--compressed`, the chunk's named dispatch mode, the walk starts at stage 2 and you are not dispatched. Your cwd is the worktree prepared for this branch — never recreate it, never leave it.

Precondition: `git rev-parse --abbrev-ref HEAD` prints docs/harness-usage-report, and the usage verb exists — from harness/, `uv run harness --json usage report` exits 0 with a document carrying `schema` and `v`. If not, STOP and report instead of planning.

1. Read, in order: AGENTS.md §7 (artefact management — the reports directory) and §8; the implementation dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §10 item 4 and §13 item 2; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §5 (the usage report's CLI-surface row), §12 (the usage data the ledger records), §13 (the ledger's stage rows) and §14 (the read-only agent surface); the usage verb's own contract — its VERBS entry in harness/src/harness/cli.py, the module it routes to, and harness/README.md's section on it.
2. Measure before planning: from harness/, run `uv run harness --json dispatch status` and `uv run harness --json usage report` (and once more with `--since` set to the earliest run's start, if the flag's contract in its VERBS entry and routed module allows it). Record every run row and every field the usage document carries, including exactly how it spells an unknown usage.
3. Write the plan at .artifacts/plans/<today>-harness-usage-report-plan.md in the house [Plan] style: the report's section list; the run ids it covers and why; the exact verb invocations whose outputs are excerpted; the unknown-usage policy restated from implementation dispatch plan §10 item 4; the improvement observations it draws (tokens, retries, gate deferrals per stage) and exactly one candidate recommendation with its evidence; this chunk's acceptance list copied verbatim from its dispatch-plan section. Settle every open question with a recorded decision.
4. Commit it as `docs(plan): the harness usage report plan (#2438)` with a body. Do not implement; do not push.
5. You never call `gh`, never `git push`, never a bare `cargo` — the harness's enforcement denies all three and a denial is a finding about nothing but the call. Out-of-scope findings are listed in your report's `out_of_scope`; the harness files them.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 1, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: plan path, the runs found, decisions, risks.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the pipeline-harness usage-report dispatch plan ("the harness usage report", branch docs/harness-usage-report, issue #2438). The pipeline harness dispatched you: your cwd is the worktree it created for this branch — never recreate it.

1. Read, in order: AGENTS.md §7 and §8; the implementation dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §10 item 4 and §13 item 2; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §5 (the usage report's CLI-surface row), §12 (the usage data the ledger records), §13 (the ledger's stage rows) and §14 (the read-only agent surface); then this dispatch plan's chunk section above — it is your binding brief (the acceptance list and the unknown-usage policy); there is no stage-1 plan to read: under `--compressed` you are the walk's only agent stage.
2. Measure before writing: from harness/, run `uv run harness --json dispatch status` and `uv run harness --json usage report` (and once more with `--since` set to the earliest run's start, if the flag's contract in its VERBS entry and routed module allows it) and record every run row and every field the usage document carries, including exactly how it spells an unknown usage. Then write .artifacts/reports/<today>-harness-usage-report.md; the report's section list is your decision, made from the measurements. Under the evidence & artefact mandate: every factual claim carries the command run and its observed outcome or a verbatim excerpt; unknown usage is reported as unknown, never as zero; the report names each run by its ledger run id, chunk and PR and covers every run `harness dispatch status` returns; exactly one recommendation, decision-grade; scratch files and captured payloads never land (excerpts live inside the report); the diff is exactly the report.
3. Confirm the shape after your commit: `git diff --stat origin/main...HEAD` lists exactly the report path; from harness/ quote `uv run pytest . -q` once (it stays green because nothing outside `.artifacts/` changed).
4. Commit as `docs(harness): the pipeline-harness usage report (#2438)` with a body naming the run ids covered. Do not push, do not open a PR — the orchestrator ships, merges and closes the issue.
5. You never call `gh`, never `git push`, never a bare `cargo` — the harness's enforcement denies all three and a denial is a finding about nothing but the call. Out-of-scope findings are listed in your report's `out_of_scope`; the harness files them.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 1, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: every command verbatim with exit code, the runs covered, each deviation from the brief with its reason.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the pipeline-harness usage-report dispatch plan ("the harness usage report", branch docs/harness-usage-report, issue #2438). This prompt is carried for a hand-dispatched round only: under `--compressed` the orchestrator's stage-2 verification is the review stage and you are not dispatched. Your cwd is the worktree prepared for this branch — never recreate it.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §7, the implementation dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §13 item 2 and §10 item 4, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §12 (the usage data the ledger records) and §14 (the read-only agent surface), and — when the round ran stage 1 — the stage-1 plan.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the harness between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>

2. Review the full branch diff against `origin/main` (`git diff origin/main...HEAD`) under the evidence & artefact mandate and this chunk's acceptance list: every number traceable to a quoted verb invocation and output excerpt; unknown usage never shown as zero; every ledger run covered; exactly one recommendation, decision-grade; the diff exactly the report path (plus the stage-1 plan file when the round ran stage 1); nothing scratch landed.
3. Fix every finding on the branch (amend/reword — no duplicate-subject fixups). Do not push, do not open a PR, do not watch CI, do not close issues — the orchestrator does all of that through its own verbs.
4. You never call `gh`, never `git push`, never a bare `cargo` — the harness's enforcement denies all three and a denial is a finding about nothing but the call. Out-of-scope findings are listed in your report's `out_of_scope`; the harness files them.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 1, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed.
```

## 3. Completion bookkeeping

- The chunk closes #2438 through its PR's `Closes #2438` (the
  orchestrator's `pr open` renders the line from this plan's chunk
  heading; the at-merge closure verifies the close and posts the
  evidence comment). The cutover's at-merge closure comment on #2395
  records the trial's run id, the hook denials observed and the issues
  filed from the hand-off block (implementation dispatch plan §12).
- **Deliberately not dispatched here**: the status GUI (#2393), the
  gate-port wave (#2394), an MCP server (a later issue only if the
  read skill proves insufficient).
- **What opens next**: the steady state of the implementation
  dispatch plan §13 item 3 — `harness plan propose` → the operator's
  ruling → a planning agent's dispatch plan → `harness dispatch run`.
