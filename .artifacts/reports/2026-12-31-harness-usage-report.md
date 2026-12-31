# The pipeline-harness usage report — the first harness-driven trial (#2438)

- **Date**: 2026-12-31 (all measurements taken this day, UTC)
- **Author**: the stage-2 implementation agent of ledger run
  `9788e1224a8e4be6b8ef3f40bfd3b53f` (chunk 1 of the
  pipeline-harness usage-report dispatch plan, branch
  `docs/harness-usage-report`), writing during its own stage 2 —
  the measurement session is itself one of the runs it measures.
- **Origin**: implementation dispatch plan §13 item 2 ("a short report
  under `.artifacts/reports/` measures the harness-driven chunks from
  `harness usage report` (tokens, retries, gate deferrals per stage) —
  the improvement loop the logging store exists for") and §10 item 4
  ("unknown usage is reported as unknown, never as zero"); dispatch
  plan `.artifacts/plans/2026-12-30-harness-usage-report-dispatch-plan.md`
  §2 (the chunk brief and acceptance list); design plan §5, §12, §13, §14.
- **Method**: every fact below carries the command that produced it and
  a verbatim excerpt of that command's stdout. All verbs ran from this
  worktree's `harness/` directory through `uv run harness …`, the
  documented read-only agent surface (design §14). Each `uv run`
  printed one stderr warning — `VIRTUAL_ENV=…WT-dx-harness-cutover/harness/.venv
  does not match the project environment path … will be ignored` —
  which `uv` ignores; the stdout excerpts are unaffected. Ledger
  durations are reported as ledger facts; the recorded events carry no
  box-load context, so they are not offered as clean performance
  numbers (docs/agent_dispatch.org §6, measurement hygiene).
- **Coverage statement**: the report covers every run row
  `harness dispatch status` returned at writing time — two runs,
  enumerated in §2.

## 1. The harness measured

```
$ uv run harness --json version        # from harness/, exit 0
{"schema": "harness/version", "v": 1, "version": "0.1.0", "repository": "D4id4los/taskboard", "main_checkout": "/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-harness-usage-report", "harness_home": "/home/viktoria/.local/state/taskboard-harness"}
```

Harness 0.1.0; the ledger this report reads lives at
`/home/viktoria/.local/state/taskboard-harness` (the `harness_home`
field above; design §6's logging-store home).

## 2. The ledger's runs at writing time

```
$ uv run harness --json dispatch status        # from harness/, exit 0
{"schema": "harness/dispatch/status", "v": 1, "count": 2, "runs": [{"run_id": "9788e1224a8e4be6b8ef3f40bfd3b53f", "state": "stage2_running", "chunk": 1, "fixup_attempts": 0, "pr": null, "error_reason": null}, {"run_id": "f9d0c21f62334dfb8937d2f33089e8ea", "state": "done", "chunk": 8, "fixup_attempts": 0, "pr": 2432, "error_reason": null}]}
```

Two runs, both named here by ledger run id, chunk and PR:

| Ledger run id | Chunk | PR | State at writing time | `fixup_attempts` |
|---|---|---|---|---|
| `f9d0c21f62334dfb8937d2f33089e8ea` | 8 (`dx/harness-dispatch`) | #2432 | `done` | 0 |
| `9788e1224a8e4be6b8ef3f40bfd3b53f` | 1 (this chunk, `docs/harness-usage-report`) | none yet (`pr: null`) | `stage2_running` — the run writing this report | 0 |

Run `9788e122…`'s PR is not open at writing time by design: the
orchestrator opens the PR after stage-2 verification (dispatch plan
§1, "the orchestrator spawns the stage-2 agent first and, once stage 2
verifies, goes straight to `pr_open`"). `fixup_attempts` is the PR
fixup-loop counter, a different notion from a stage's attempt count in
§3.

## 3. Usage per chunk, stage, and model

```
$ uv run harness --json usage report        # from harness/, exit 0
{"schema": "harness/usage/report", "v": 1, "count": 1, "groups": [{"chunk": 1, "stage": 2, "model": "zai-coding-plan/glm-5.3-flash", "attempts": 1, "retries": 0, "prompt_tokens": null, "completion_tokens": null, "total_tokens": null, "unknown_stages": 1}]}
```

```
$ uv run harness usage report        # from harness/, exit 0 (human table)
┌───────┬───────┬───────────────────────────────┬──────────┬─────────┬────────┬────────────┬───────┬─────────┐
│ chunk │ stage │ model                         │ attempts │ retries │ prompt │ completion │ total │ unknown │
├───────┼───────┼───────────────────────────────┼──────────┼─────────┼────────┼────────────┼───────┼─────────┤
│ 1     │ 2     │ zai-coding-plan/glm-5.3-flash │ 1        │ 0       │ -      │ -          │ -     │ 1       │
└───────┴───────┴───────────────────────────────┴──────────┴─────────┴────────┴────────────┴───────┴─────────┘
```

The `--since` variant, set to the earliest run's start (the earliest
recorded ledger event across both runs is run `f9d0c21f…`'s entry
instant `2026-12-30T05:14:00.520028+00:00`, §5; truncated to seconds —
the flag's grammar reads a naive datetime as UTC,
`harness/src/harness/issues/due.py:67-80`):

```
$ uv run harness --json usage report --since 2026-12-30T05:14:00        # from harness/, exit 0
{"schema": "harness/usage/report", "v": 1, "count": 1, "groups": [{"chunk": 1, "stage": 2, "model": "zai-coding-plan/glm-5.3-flash", "attempts": 1, "retries": 0, "prompt_tokens": null, "completion_tokens": null, "total_tokens": null, "unknown_stages": 1}]}
```

Identical to the unfiltered report: the filter (on
`stage_run.started_at`, `harness/src/harness/dispatch/usage.py:63-75`)
includes every stage row in the ledger, so nothing is lost at this
window.

### 3.1 Per-run accounting

**Run `f9d0c21f62334dfb8937d2f33089e8ea` (chunk 8, PR #2432): usage
unknown — no stage rows exist.** The usage document carries no group
for this run at all: the ledger's `stage_run` table holds no row for
it, so there is no attempts count, no retries count and no token
figure to report — unknown, not zero. Evidence: the run's complete
recorded event log (§5.1) contains no `agent.spawn`, `agent.exit` or
`llm.call` events, and its history begins at the `from_entry`
transition `admitted → pr_open` — the run entered this ledger with its
stage phase already past, and no stage rows were ever written for it
in this ledger home. Why the stage phase left no rows is not recorded
anywhere the read-only surface exposes; the report states the
observable fact without inventing a cause.

**Run `9788e1224a8e4be6b8ef3f40bfd3b53f` (chunk 1, this run): stage 2
present, usage unknown at writing time — the stage is in flight.** The
usage group quoted above is this stage: chunk 1, stage 2, model
`zai-coding-plan/glm-5.3-flash`, attempts 1, retries 0 (both recorded
facts, not absence), and all three token fields `null` with
`unknown_stages` 1. The row's usage is written only when the stage
exits (`UPDATE stage_run SET ended_at = ?, exit_code = ?, usage_json = ?…`,
`harness/src/harness/dispatch/ledger.py:775`; the orchestrator passes
the exit's usage, `harness/src/harness/dispatch/orchestrator.py:416`).
A report written mid-run therefore cannot contain its own stage's
usage; this report spells that honestly as unknown.

**No honest total exists.** Summing what is visible would print a
number for a ledger that cannot account for one run entirely and one
stage in flight; the unknown-usage policy (implementation dispatch
plan §10 item 4) forbids exactly that. The document's own spelling is
the model: `null` per unknown token field, `-` in the human table,
and the `unknown` column (1 above) counting wholly unknown stage rows.

## 4. Gate deferrals per stage

A gate deferral is the flock-deferral shape of docs/agent_dispatch.org
§2: an agent that finds the gate lock held commits, reports "gate
deferred: lock held by …", and ends its stage. In the ledger, a
deferral would surface through the stage's hand-off report (status
`deferred`) and/or `gate.run` / `note` events. Evidence, both runs:

- Run `f9d0c21f…`: the complete recorded log (§5.1) holds 9 events —
  no `gate.run` event and no deferral note. Deferrals recorded: none.
- Run `9788e122…`: the complete recorded log (§5.2) holds 5 events.
  Its only `gate.run` event is the orchestrator's own prewarm (quoted
  in §5.2, exit 0) — not a deferral. This stage's own hand-off report
  enters the ledger at stage exit and is not yet written at writing
  time; no deferral is recorded for it. Deferrals recorded: none.

The stage hand-off blocks of already-finished stages are the other
place deferrals live (design §12); this ledger home's runs expose none
through the read verbs at writing time. So, per stage, across both
runs: **no gate deferral is recorded anywhere in the ledger.**

## 5. What else the ledger records (improvement-loop observations)

### 5.1 Run `f9d0c21f62334dfb8937d2f33089e8ea` (chunk 8) — complete log

```
$ uv run harness --json log show --run f9d0c21f62334dfb8937d2f33089e8ea        # from harness/, exit 0
{"schema": "harness/log/show", "v": 1, "run": "f9d0c21f62334dfb8937d2f33089e8ea", "count": 9, "events": [{"ts": "2026-12-30T05:14:00.520028+00:00", "v": 1, "event_id": "ff61c1719ccd4c3792dddaf503231d48", "kind": "state.transition", "actor": "harness", "data": {"from": "admitted", "to": "pr_open", "event": "from_entry"}, "run_id": "f9d0c21f62334dfb8937d2f33089e8ea"}, {"ts": "2026-12-30T05:14:01.264676+00:00", "v": 1, "event_id": "a6e57dcccc2d477e909d4ae86c35c9ac", "kind": "state.transition", "actor": "harness", "data": {"from": "pr_open", "to": "watching", "event": "watch_start"}, "run_id": "f9d0c21f62334dfb8937d2f33089e8ea"}, {"ts": "2026-12-30T05:36:52.904116+00:00", "v": 1, "event_id": "2874d8af5af24b31a2a92bee05bff77d", "kind": "state.transition", "actor": "harness", "data": {"from": "watching", "to": "ready_for_merge", "event": "watch_outcome"}, "run_id": "f9d0c21f62334dfb8937d2f33089e8ea"}, {"ts": "2026-12-30T06:57:17.669439+00:00", "v": 1, "event_id": "954b06ae663c44af88a3ac79cb75f901", "kind": "state.transition", "actor": "harness", "data": {"from": "ready_for_merge", "to": "merged", "event": "merge_confirmed"}, "run_id": "f9d0c21f62334dfb8937d2f33089e8ea"}, {"ts": "2026-12-30T06:57:20.876680+00:00", "v": 1, "event_id": "9890ce132a0f43c18822f0fd7de84442", "kind": "state.transition", "actor": "harness", "data": {"from": "merged", "to": "finishing", "event": "finish_start"}, "run_id": "f9d0c21f62334dfb8937d2f33089e8ea"}, {"ts": "2026-12-30T06:57:20.890941+00:00", "v": 1, "event_id": "b44603f87d164691b92174af20733bf5", "kind": "note", "actor": "harness", "data": {"verb": "dispatch.finish", "note": "lease released", "slug": "dx-harness-dispatch"}, "run_id": "f9d0c21f62334dfb8937d2f33089e8ea"}, {"ts": "2026-12-30T06:57:20.946315+00:00", "v": 1, "event_id": "cbbb9fdc3c844636ab042589817f6a54", "kind": "note", "actor": "harness", "data": {"verb": "wt.teardown", "guards": {"not_main_branch": null, "path_under_parent": null, "no_live_lease": null, "clean_tree": null, "nothing_unpushed": null}, "evaluation": "entry", "pr": 2432}, "run_id": "f9d0c21f62334dfb8937d2f33089e8ea"}, {"ts": "2026-12-30T06:57:20.996159+00:00", "v": 1, "event_id": "32d7f2057585427cb4e9d3d5db737f61", "kind": "note", "actor": "harness", "data": {"verb": "wt.teardown", "guards": {"not_main_branch": null, "path_under_parent": null, "no_live_lease": null, "clean_tree": null, "nothing_unpushed": null}, "evaluation": "pre-removal", "pr": 2432}, "run_id": "f9d0c21f62334dfb8937d2f33089e8ea"}, {"ts": "2026-12-30T06:57:21.205782+00:00", "v": 1, "event_id": "8df7028e2e014c50b223766c3bcccb7a", "kind": "state.transition", "actor": "harness", "data": {"from": "finishing", "to": "done", "event": "teardown_done"}, "run_id": "f9d0c21f62334dfb8937d2f33089e8ea"}]}
```

Observations (deltas computed from the quoted stamps, not separately
measured):

- **Adoption shape**: the run's ledger history begins at `from_entry`
  (`admitted → pr_open`) — the run was adopted mid-flight, and
  everything before `pr_open` (both agent stages) is outside this
  ledger. This is why §3 has no group for it. Every future adopted run
  widens this blind spot.
- **CI-watch phase**: `watch_start` `2026-12-30T05:14:01.264676+00:00`
  → `watch_outcome` (to `ready_for_merge`)
  `2026-12-30T05:36:52.904116+00:00` = 22 min 51.6 s of CI watch.
- **Ready-to-merged**: `ready_for_merge` `05:36:52.904116` →
  `merge_confirmed` `2026-12-30T06:57:17.669439+00:00` = 1 h 20 min
  24.8 s. The merge-on-green loop held the run in `ready_for_merge`
  for over an hour before `merge_confirmed` — the ledger's phase
  stamps make such waits visible and quantifiable, which is exactly
  the loop's raw material.
- **Teardown**: `merged → finishing → done` inside 0.33 s of event
  time (`06:57:20.876680` → `06:57:21.205782`), with the teardown
  guards evaluated twice (`entry`, `pre-removal`, all guards `null` =
  passed) and the lease released first.

### 5.2 Run `9788e1224a8e4be6b8ef3f40bfd3b53f` (chunk 1, this run) — complete log so far

```
$ uv run harness --json log show --run 9788e1224a8e4be6b8ef3f40bfd3b53f        # from harness/, exit 0
{"schema": "harness/log/show", "v": 1, "run": "9788e1224a8e4be6b8ef3f40bfd3b53f", "count": 5, "events": [{"ts": "2026-12-31T01:50:27.596303+00:00", "v": 1, "event_id": "d1a7b0127f0a4273b95a767973cbf067", "kind": "gate.run", "actor": "harness", "data": {"argv": ["env", "CARGO_TARGET_DIR=/var/tmp/taskboard-target/docs-harness-usage-report", "/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-cutover/scripts/memory-gate.sh", "cargo", "nextest", "run", "--workspace", "--no-run"], "exit": 0, "seconds": 515.985529, "warm_before": false}, "run_id": "9788e1224a8e4be6b8ef3f40bfd3b53f"}, {"ts": "2026-12-31T01:50:27.625010+00:00", "v": 1, "event_id": "98870e039e034ae4aa41f15a239638fe", "kind": "note", "actor": "harness", "data": {"verb": "dispatch.prewarm", "outcome": "Warmed"}, "run_id": "9788e1224a8e4be6b8ef3f40bfd3b53f"}, {"ts": "2026-12-31T01:50:30.779718+00:00", "v": 1, "event_id": "0d8c5e4852fb4f0eb8ec2a5e04a268ef", "kind": "state.transition", "actor": "harness", "data": {"from": "admitted", "to": "prepared", "event": "prepare_done"}, "run_id": "9788e1224a8e4be6b8ef3f40bfd3b53f"}, {"ts": "2026-12-31T01:50:30.802007+00:00", "v": 1, "event_id": "5e0e1c5173604a71a7eea9ececefbe64", "kind": "state.transition", "actor": "harness", "data": {"from": "prepared", "to": "stage2_running", "event": "agent_spawn"}, "run_id": "9788e1224a8e4be6b8ef3f40bfd3b53f", "stage": 2}, {"ts": "2026-12-31T01:50:30.815000+00:00", "v": 1, "event_id": "da13d1a45a8a48e7b851ce3acbfcda6b", "kind": "agent.spawn", "actor": "harness", "data": {"runner": "opencode", "argv": ["opencode", "run", "--format", "json", "--dir", "/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-harness-usage-report", "--agent", "harness-implementer", "--model", "zai-coding-plan/glm-5.3-flash", "--variant", "high", "--title", "harness-implementer-9788e1224a8e4be6b8ef3f40bfd3b53f"], "prompt_bytes": 7608, "stage": 2, "attempt": 1}, "run_id": "9788e1224a8e4be6b8ef3f40bfd3b53f", "stage": 2}]}
```

Observations:

- **The prewarm's cost is on the record**: the `gate.run` event
  reports `seconds: 515.985529` (≈ 8 min 36 s), `exit: 0`,
  `warm_before: false` — the branch target dir
  `/var/tmp/taskboard-target/docs-harness-usage-report` was cold and a
  full `cargo nextest run --workspace --no-run` (through
  `memory-gate.sh`) built it. For a docs-only chunk the prewarm bought
  nothing the stage used; for a code chunk it is the warm-start
  investment. The ledger can now answer "what did warmth cost / save"
  per run — the `warm_before` flag plus the seconds field.
- **The stage's identity is on the record**: `agent.spawn` carries
  runner `opencode`, agent `harness-implementer`, model
  `zai-coding-plan/glm-5.3-flash`, variant `high`, prompt
  `7608` bytes, attempt 1 — the exact triple (chunk, stage, model) the
  usage document aggregates by, plus the attempt number its `retries`
  column is derived from (`attempt − 1` per member,
  `harness/src/harness/dispatch/usage.py:151`).
- **Roster facts**: the compressed walk ran no stage-1 agent — the log
  goes `prepared → stage2_running` directly, matching the dispatch
  plan §1's compressed transition.

### 5.3 Structural observations

- **The usage document has no run identity**: its groups key on
  (chunk, stage, model) only (`harness/src/harness/cli.py:2322-2339`),
  so two runs of the same chunk+stage+model would merge into one row,
  and a reader cannot tell from the document alone which run a group
  belongs to — this report needed `log show` for attribution.
- **A stage-less run is invisible in the document**: groups exist only
  where stage rows exist, so run `f9d0c21f…` (a run the ledger
  records, §2) is absent rather than present-as-unknown. The
  unknown-never-zero law is applied per stage row
  (`harness/src/harness/dispatch/usage.py:105-111`), but there is no
  per-run unknown. §6 recommends closing this.
- **What the loop can already answer** from the observed data: per-run
  phase timelines (§5.1's watch and merge waits), prewarm cost and
  cache warmth (§5.2), stage roster and attempt counts (§5.2), and —
  once stages exit — per-stage token usage and retries (§3).

## 6. Recommendation (one)

**Make `harness usage report`'s coverage explicit per run: a run the
ledger records but that contributes no stage rows must appear in the
document as an explicit unknown, and the document should carry each
group's run identity.**

- **Evidence**: run `f9d0c21f62334dfb8937d2f33089e8ea` is recorded by
  the ledger (`dispatch status` lists it, §2) yet produces no usage
  group (§3, §5.1 — no stage rows); groups carry no run id
  (`cli.py:2322-2339`). A reader of `usage report` alone sees one
  group and one total-ish picture with no sign that half of the
  ledger's runs are unaccounted — the gap is invisible exactly where
  the numbers are computed.
- **Options considered**:
  1. *(recommended)* Report-side: `usage report` folds coverage into
     the document — one explicit coverage row per stage-less run
     (run id, chunk, all token fields unknown) beside the existing
     per-(chunk, stage, model) groups, and run id carried on groups.
     The ledger keeps its shape; the change sits in the read/fold
     layer (`dispatch/usage.py`, the verb wiring in `cli.py`). The
     unknown-never-zero law extends naturally from stage rows to runs.
  2. Backfill synthetic stage rows at adoption — rejected: it would
     fabricate attempts/retries/token data for phases that never ran
     under this ledger, exactly the coercion the unknown policy
     exists to prevent.
  3. Accept the blind spot — rejected: the improvement loop's
     dataset then permanently undercounts, and every future adopted
     run widens the gap; this trial exists to catch exactly such
     holes.
- **Consequences for later work**: the `harness/usage/report` document
  schema gains fields (a schema/version bump with a new pin in the
  chunk-9 test suite, whose unknown-usage test the change must
  extend, not weaken); future usage reports can state per-run coverage
  and totals that mean what they say; this report's §3 accounting
  becomes reproducible from the verb alone, without `log show`; no
  ledger migration and no change to any other verb.

## 7. Reproduction

All commands, verbatim, from the worktree's `harness/` directory
(each exited 0; stdout excerpts are quoted in the sections above):

1. `uv run harness --json version` — §1
2. `uv run harness --json dispatch status` — §2
3. `uv run harness --json usage report` — §3
4. `uv run harness usage report` — §3 (human table)
5. `uv run harness --json log show --run f9d0c21f62334dfb8937d2f33089e8ea` — §5.1
6. `uv run harness --json log show --run 9788e1224a8e4be6b8ef3f40bfd3b53f` — §5.2
7. `uv run harness --json usage report --since 2026-12-30T05:14:00` — §3

Re-running after this stage exits will change outputs 2 (this run
advances), 3 (this stage's usage lands or stays unknown per its exit
record), and 6 (the log grows) — the report is a snapshot at writing
time, as its coverage statement requires.
