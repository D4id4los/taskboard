# [Plan] Sleep-pollers chunk 1 — the Q2 state suite advances the clock, and the workspace sleep-source guard (issue #2225)

- **Date**: 2026-12-22
- **Issue**: #2225 (related, not closed by this chunk's PR — the issue
  closes with chunk 6). Operator ruling: decision 14, **2 + 2**
  (comment 7962126850): both the Q1 real-process waits and the Q2
  paused-clock sleeps are REWRITTEN — "these changes make the intent
  clearer than simple sleep polling". This chunk is the Q2 state-suite
  half plus the workspace sleep-source guard every later chunk edits.
- **Dispatch plan**:
  `.artifacts/plans/2026-12-22-tokio-sleep-pollers-dispatch-plan.md`
  §0–§4 (branch `test/tokio-sleep-pollers-dispatch-plan-2026-12-22`,
  PR #2250, blob `b8237bd14`); chunk 1's planning prompt (dispatch
  lines 493–533) is the authoritative task list.
- **Branch**: `test/sleep-pollers-q2-state-suite-2026-12-22`
  (worktree `../taskboard-WT-test-sleep-pollers-q2-state-suite-2026-12-22`),
  on `origin/main` = `cc3e7f675` (fetched and confirmed in the lane;
  the dispatch inventory was measured at `5c944fcea`, so every line
  number below is re-measured at `cc3e7f675` and supersedes §0 where
  they differ).
- **Kind**: chunk plan (three-stage protocol; stage 1 = this document).
  No code in this commit beyond the plan itself.

## 1. Scope

## 2. Verified premises

## 3. Decisions (binding)

## 4. Tasks — the whole allowed diff, and the proof protocol

## 5. Named tests (exact)

## 6. Goldens and snapshots

## 7. Gates

## 8. Sibling overlap and cut order

## 9. Mutation hand-off note

## 10. Explicit non-goals and filed findings

## 11. Needs a ruling

## 12. Stage prompts (paste-ready)
