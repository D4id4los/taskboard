---
name: harness-read
description: Read-only facts about the taskboard repository through the pipeline harness CLI - project status, the issue cache, ranked work, worktrees, build-cache dirs, gate locks, PR check state, and the dispatch log. Use instead of calling gh or git for these facts.
---

# harness-read - the taskboard pipeline harness's read-only surface

These verbs are read-only: they write nothing to GitHub, git, or the
worktrees, and are safe to call from any stage agent. Every verb
speaks `--json` (as the first argument: `harness --json <verb>`):
one JSON object with `"schema": "harness/<noun>/<verb>"` and
`"v": 1`; consumers match on the schema string. Without `--json`
each verb renders a human table. Cached reads carry their
`fetched_at`.

Exit codes: 0 ok/checked-condition holds, 1 checked-condition unmet,
2 pending, 3 refused, 4 usage, 5 could-not-check.

## Verbs

- `harness version` - the package version and resolved config seam
  (repository slug, main checkout, harness home); the smoke verb.
- `harness status` - the one-screen project state: issues due, the
  top of the ranked queue, milestone progress, worktrees with class
  and cache warmth, runs in flight, PRs with their check state.
- `harness milestone progress` - open and closed issue counts per
  milestone, from the issue cache.
- `harness issue search <q>` - cached issues matching a substring.
- `harness issue show <n>` - one cached issue with its labels,
  milestone, and enrichment.
- `harness issue rank [--top N]` - the deterministic actionable
  ranking (tier cascade, then milestone/priority/effort/age).
- `harness issue due [--now <iso>]` - open issues whose next look
  is due, each with its typed reason.
- `harness wt status` - the worktree table: class, branch, dirt,
  unique commits, push state, PR, lease, target-dir size and warmth.
- `harness cache status` - the per-branch build-cache table
  (size, warmth, used-by, the doctor's display class).
- `harness gates status` - both gate scripts' lock state and
  MemAvailable reading on one screen.
- `harness pr status <n>` - one PR's check state as the typed
  document (counts, per-check rows, failed excerpts).
- `harness log show --run <id>` / `harness log tail` - the JSONL
  event log of a run / the latest events.

There is no `--help` discovery surface; this file is the verbs'
documentation.
