# [Plan] Pipeline Harness — Usage Report (Trial Run) — Compressed Chunk Plan

- **Date**: 2026-12-31
- **Kind**: compressed-mode chunk plan. The dispatch message marks this
  chunk `--compressed` (docs/agent_dispatch.org §7): the chunk is
  docs-only in its dispatch plan, so one stage does all three — this
  plan is committed first, then the report edits, then the full
  harness gate suite (`ruff check`, `ruff format --check`, `mypy`,
  `pytest`, from `harness/`). **The compression choice is this
  sentence.** The PR is not opened by this stage: the chunk brief
  reserves push and PR-open for the orchestrator, which goes straight
  to `pr_open` after stage-2 verification (dispatch plan §1).
- **Origin**: `.artifacts/plans/2026-12-30-harness-usage-report-dispatch-plan.md`
  §2 (the binding brief: chunk Covers, Acceptance, unknown-usage
  policy); `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
  §10 item 4 (`usage report`'s contract) and §13 item 2 (the report's
  purpose); `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`
  §5 (the CLI-surface row), §12 (usage data, hand-off block), §13
  (ledger stage rows), §14 (the read-only agent surface).
- **Issue / branch**: #2438, `docs/harness-usage-report`, worktree
  `taskboard-WT-docs-harness-usage-report`.

## 1. Measurements taken (all from `harness/`, all exit 0)

1. `uv run harness --json version` — harness 0.1.0, repository
   `D4id4los/taskboard`, `harness_home` `/home/viktoria/.local/state/taskboard-harness`.
2. `uv run harness --json dispatch status` — 2 runs: `9788e1224a8e4be6b8ef3f40bfd3b53f`
   (chunk 1, `stage2_running`, pr null — this run) and
   `f9d0c21f62334dfb8937d2f33089e8ea` (chunk 8, `done`, pr 2432).
3. `uv run harness --json usage report` — 1 group: chunk 1, stage 2,
   model `zai-coding-plan/glm-5.3-flash`, attempts 1, retries 0, all
   three token fields `null`, `unknown_stages` 1.
4. `uv run harness usage report` (human table) — unknown tokens render
   as `-`.
5. `uv run harness --json log show --run f9d0c21f62334dfb8937d2f33089e8ea` —
   9 events, first at `2026-12-30T05:14:00.520028+00:00`
   (`admitted → pr_open`, event `from_entry`); no `agent.spawn`,
   `agent.exit`, `llm.call` or deferral `gate.run` events.
6. `uv run harness --json log show --run 9788e1224a8e4be6b8ef3f40bfd3b53f` —
   5 events: prewarm `gate.run` (exit 0, 515.985529 s, `warm_before`
   false), `prepared`, `stage2_running`, `agent.spawn` (opencode,
   `harness-implementer`, glm-5.3-flash, variant high, 7608 prompt
   bytes, attempt 1).
7. `uv run harness --json usage report --since 2026-12-30T05:14:00` —
   identical to (3). Allowed by contract: the VERBS entry carries
   `--since` (`harness/src/harness/cli.py:2374`), the routed module
   filters `stage_run.started_at >= since`
   (`harness/src/harness/dispatch/usage.py:63-75`), and the flag
   parses an absolute ISO datetime through `parse_until`
   (`harness/src/harness/issues/due.py:67-80`). The value is the
   earliest recorded ledger event across both runs (run `f9d0c21f…`'s
   entry instant, truncated to seconds; naive reads as UTC).

## 2. Decisions (recorded)

- **D1 — deliverable**: `.artifacts/reports/2026-12-31-harness-usage-report.md`
  (today per the environment), the chunk's whole allowed artefact.
- **D2 — run coverage**: both runs `dispatch status` returns at
  writing time, named by run id, chunk and PR: `f9d0c21f…` (chunk 8,
  PR 2432) and `9788e122…` (chunk 1, this run, PR not yet open — the
  orchestrator opens it after stage 2, dispatch plan §1).
- **D3 — report section list** (decided from the measurements):
  purpose & method; the ledger's runs at writing time; usage per
  (chunk, stage, model) including the `--since` variant; gate
  deferrals per stage; what the ledger records beyond usage; the
  unknown-usage policy as observed; the recommendation; the exact
  reproduction commands.
- **D4 — unknown-usage policy** (restated from implementation
  dispatch plan §10 item 4): unknown usage is reported as unknown,
  never as zero. Observed spellings: JSON `null` per token field plus
  the `unknown_stages` count (`usage.py:24-51`); `-` in the human
  table (`cli.py:2305-2306`). A run with **no stage rows** contributes
  no group at all (run `f9d0c21f…`): its usage, attempts and retries
  are reported as unknown in prose, never as `0`.
- **D5 — gate deferrals**: the ledger records none for either run at
  writing time (evidence: both logs enumerated, no deferral event; the
  live stage's hand-off report enters the ledger only at stage exit).
- **D6 — the one candidate recommendation**: make `usage report`'s
  coverage explicit per run — a stage-less run must surface as an
  explicit unknown (and the document should carry run identity), so a
  report's totals cannot silently exclude adopted runs. Alternatives
  rejected: backfilling synthetic stage rows (fabricates
  attempts/retries), accepting the blind spot (defeats the
  improvement loop the store exists for). Consequences for later work
  are named in the report.
- **D7 — numbers**: every number in the report is followed by its verb
  invocation and a verbatim excerpt of the output; durations derived
  from quoted timestamps are labelled as computed deltas. Ledger
  durations carry no box-load context (the events record none), so
  they are reported as ledger facts, not performance measurements.

## 3. Acceptance (copied verbatim from the dispatch plan §2, date resolved)

- [ ] `git diff --stat origin/main...HEAD` lists exactly
      `.artifacts/reports/2026-12-31-harness-usage-report.md` (a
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

**Recorded deviation from item 1**: the dispatcher's `--compressed`
marker makes this one stage commit the chunk plan first
(docs/agent_dispatch.org §7), so the branch diff lists this plan file
beside the report — the shape item 1 reserves for a hand-dispatched
round. The report commit's own diff is exactly the report.

## 4. Risks

- The live stage's usage lands in the ledger only at stage exit; a
  report written mid-run cannot include it. The report states this and
  reports the run's own usage as unknown.
- Chunk 8's stage rows are absent from this ledger home for reasons
  the ledger does not record (its history begins at the `from_entry`
  adoption at `pr_open`); the report states the observable fact
  without inventing a cause.
