Done. The plan is committed and the worktree is clean on branch `dx/harness-issue-store`.

**Deliverable**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-issue-store/.artifacts/plans/2026-12-29-harness-issue-store-plan.md` — commit `c846d15c3` (`docs(plan): chunk-3 issue-store implementation plan (#2385)`), 964 lines, all pre-commit hooks green.

**The search-timestamp answer (measured, read-only, gh 2.102.0)**: `gh issue list --repo D4id4los/taskboard --state all --search "updated:>=<ISO-8601 Z>"` accepts the ISO-8601 timestamp and returns the boundary issue — the qualifier is inclusive (boundary #2405 at `2026-12-29T21:48:32Z` appeared in the result set; 2 rows, min == the boundary). Closed issues are included under `--state all` (218 closed of 310 rows in a 9-day window). The fallback (recorded in the plan regardless): any future qualifier break fails typed (exit 5) and the operator recovers through the already-implemented full-dump path via `--since` or a cursor reset — idempotent upserts make any full re-fetch correct.

**Key decisions recorded** (20 total, §2): store at `<harness_home>/issues.db` (WAL, busy_timeout 5000, no FKs, explicit transactions); schema v1 DDL for the six §8 tables plus a `schema_version` table with an ordered, idempotent migration list (v0 = empty state + a foreign-table fixture pinned untouched); one 5,000-row sync cap for both modes with typed `Tooling` at the cap; cursor = max **parsed** instant, original string stored; six tiers with the first-match cascade exactly as the design orders them (flaky-test issues land in `needs_triage`); milestone order from `config.MILESTONE_ORDER`; look cadence `DEFAULT_LOOK_CADENCE_DAYS = 30`; marker grammar line-anchored with `Relates:` tolerated beside chunk 2's `Related:`, parser built from `LINK_LINE_FORMATS` and total on malformed input; outbox `pending→sent`, replay in two short transactions around the gh call with exactly-once via the verb's own marker scan, `Queued` exits 3 with the outbox id as typed detail (§8's specific sentence over §5's generic table); one read-before-write helper `store.refresh_target` (issue_get first, guards before refresh, create + milestone verbs exempt); the recording fake serves sync with one child call per batch (gh aggregates pagination; measured `--json body` works in bulk, comments do not — hence lazy per-issue link enrichment).

**Risks**: chunk-2 CLI test churn (named precisely in §7 — scripted sequences extended, three tests rewritten store-backed, nothing weakened); search-qualifier drift (typed failure + fallback); double comment paging on acting verbs (accepted, bounded); mypy-strict over sqlite3 `Any` rows (typed column helpers mandated).

**Estimated diff**: ≈ +2,900 / −60 lines across ~20 files (~1,280 src, ~1,650 tests incl. ~73 tests + 5 hypothesis properties).

**Backlog**: filed #2408 (milestone order from the chunk-9 cache instead of the config constant; full label set applied).

```yaml
harness_stage_report:
  v: 1
  chunk: 3
  stage: 1
  status: done
  commits:
    - c846d15c318bd410f8b321c03e18ca0794285a00
  gates:
    - cmd: .githooks/pre-commit (full hook run on commit c846d15c3: cargo fmt check, slint token lint, mockup-tokens --check, stage-digest-check, shellcheck, clippy preflight via memory-gate)
      exit: 0
      passed: 0
      failed: 0
  tests_added: 0
  goldens_touched: []
  deviations:
    - issues/markers.py added beside the design §8 five-module list (pure parser shared by store refresh and chunks 8/10)
    - "Relates:" tolerated beside chunk 2's "Related:" in the marker grammar (both map to related; table built from LINK_LINE_FORMATS)
    - link enrichment is lazy per refreshed issue, not bulk (gh list mode returns no comment data — measured)
    - snooze --reason is optional (§5's usage line read as optional; stored NULL when absent)
    - Queued exits 3 per design §8's explicit sentence, not §5's generic transport slot 5; outbox id delivered as typed error detail
  out_of_scope:
    - title: "backlog: harness issue rank — read milestone order from the store's milestone cache once chunk 9 lands it (#2408)"
      body: "rank's within-tier milestone order uses config.MILESTONE_ORDER; once #2391 lands the milestone cache, rank can fall back to cached metadata (due date, then title) when the config list is exhausted. Schema migration v2 slot already reserved. Origin: .artifacts/plans/2026-12-29-harness-issue-store-plan.md, decisions D3.8/D3.20, section 10."
  blocker: null
```
