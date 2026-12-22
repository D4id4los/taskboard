# tokio::time::sleep pollers rewrite — Dispatch Plan & Agent Prompts

<!-- Stub committed first per the dispatch protocol; filled in by
     further docs(plan) commits. -->

- **Date**: 2026-12-22
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the chunks of the workspace-wide
  rewrite of the remaining `tokio::time::sleep` pollers in the test
  suites, per the operator's decision 14 (2 + 2, 2026-12-22). No code
  in this commit.
- **Origin**: issue #2225 (backlog, labels `testing` `refactoring`
  `p3` `effort:medium` `scope:existing`) and its recorded ruling
  (decision 14, comment 7962126850: both classes REWRITTEN, not
  exempted — "these changes make the intent clearer than simple sleep
  polling"); the precedent plan
  `.artifacts/plans/2026-12-22-eventually-deadline-wait-plan.md`
  (#2231, landed as `c94a24af1`); `docs/testing_strategy.org`
  (sleep ban, determinism law, clock discipline §6.1–6.2).
- **Status**: PARTIALLY READY — stub; the measured inventory, chunk
  boundaries, guards, proof protocol, and stage prompts land in the
  next docs(plan) commits.

## 1. Chunks & ordering

(TBD — measured inventory first.)

## 2+. Per-chunk sections

(TBD.)

## Needs a ruling

(TBD.)

## Completion bookkeeping

(TBD.)
