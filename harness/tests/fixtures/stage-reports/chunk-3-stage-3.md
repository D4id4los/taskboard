Worktree clean, PR #2414 open with exactly one close keyword. Review complete — final report below.

---

## Verdict

**Approve — shipped.** The landed implementation does what the chunk spec says, no more, no less. All ten functional-focus traps and all four acceptance property families check out; the seven recorded stage-2 deviations are each sound corrections with recorded reasons, none weakens a test. I found and fixed two defects on the branch (both RED-first), re-ran all four harness gates green, amended into the tip commit, pushed with `--force-with-lease`, and opened PR **https://github.com/D4id4los/taskboard/pull/2414** (`Closes #2385`, single close keyword).

## Rebase and cargo pair

`git fetch origin --prune`: origin/main unchanged at `bbd338637` (chunk 2's tip) = my branch's merge-base, so the rebase was a no-op — no history rewrite, nothing to drop, no push needed at that point. Since no sequencer replay occurred the #1796 concern was void, but I still ran the sanctioned pair at the tip: `cargo fmt --all -- --check` exit 0; `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` exit 0 (incremental 0.34 s on the pre-warmed `/var/tmp/taskboard-target/dx-harness-issue-store`; gate held the lock 1 s, no contention).

## Functional findings — all confirmed

- **(a) rank purity + properties**: `rank.py` imports only `collections.abc`, `dataclasses`, `datetime`, `harness.issues.due`. I read all four properties, not just their names: total order (sorted keys + distinctness + idempotent re-sort), permutation invariance (value-equality on frozen dataclasses), tier precedence (combined-feature rows resolve to the higher-precedence cascade tier), within-tier key (test-local `_expected_key` IS the spec; implementation must agree). Deviations 5/6 are corrections of plan-arithmetic errors (the plan's `TIER_ORDER[min(i,j)]` over 0-based builder indices is off by one; its "complete-set shared tier" contradicts its own None priority/effort draws) — the properties still pin exactly what the acceptance names, not the implementation.
- **(b) wall clock**: grep over `harness/src/harness` for `datetime.now`/`time.time`/`date.today`/`utcnow` hits only `clock.py:25` (the sanctioned seam); `sleep.py`'s `time.sleep` is the sanctioned Sleeper sink. `--now` is plumbed from the CLI into rank and due; every library function takes `now` or `clock` as a parameter.
- **(c) store location/pragmas**: `config.issues_db_path` = `<harness_home>/issues.db` (outside the checkout, Q6) pinned by `test_issues_db_path_is_under_harness_home`; every store test uses the `tmp_store` fixture or a direct `tmp_path` file; `connect` sets WAL then `busy_timeout=5000` (pragma values asserted structurally).
- **(d) migrations**: v0 fixture = empty state + foreign `legacy_note` table; v1 tables created, foreign row survives, version row = 1; second `migrate` returns 1 with `total_changes` delta 0.
- **(e) sync cursor**: max over *parsed* instants, original string stored (`_cursor_of`); inclusive `updated:>=` qualifier pinned by argv; re-sync idempotent by row count, gh-owned fields, and restamped `fetched_at`; cap = typed `Tooling` with store untouched; mid-batch wire drift rolls back all-or-nothing.
- **(f) read-before-write**: `refresh_target` calls `issue_get` first; `test_close_refreshes_target_before_anything` pins argv[0] = the REST get, argv[1] = the refresh comments page, then the verb's own scan/POST/PATCH; `test_label_set_guard_runs_before_refresh` proves zero gh calls on a violating target set; create stays exempt with the corpus read first.
- **(g) outbox exactly-once**: one row per `marker_key` (INSERT OR IGNORE + SELECT in one transaction); replay posts exactly once (the fake's recorded write argv count is the assertion); replay-after-landing is zero-write with the row flipping to `sent`; failure keeps `pending` with `attempts+1`; outcomes in id order.
- **(h) unsnoozed blocked-upstream**: in `due` (typed reason `unsnoozed_blocked_upstream`) and in rank's `due` column via the same `due_reason` predicate.
- **(i) marker totality**: hypothesis `st.text()` property + explicit malformed corpus; kind table derived from `gh.issues.LINK_LINE_FORMATS` so it cannot drift from what chunk 2 writes.
- **(j) GitHub-owned columns**: written only by the sync/refresh upsert; snooze/look touch `enrichment` only; the acting wrappers never UPDATE `issue`.

## Dispatcher evaluation points

1. **Exit code of a transport-failed write**: exit 3 — `Queued` (`ExitCode.REFUSED`) per design §8's specific sentence, over §5's generic slot 5 and dispatch §3's typed-Transport-exit-5; the outbox id and verb are typed data in the error document via `HarnessError.detail` (D3.17; `test_acting_close_queues_on_transport_exit_three` asserts `outbox_id` is an int in the document). `outbox retry` keeps its own contract: exit 0 all-resolved / 5 any-failed (`test_issue_outbox_retry_exit_codes` pins both). The boundaries hold: a refresh failure (pre-write) stays `Transport`/exit 5 with nothing queued, and the non-queueing verbs (labels, milestone) still surface exit 5 per D3.16.
2. **Read-before-write order**: confirmed — close's call-order test shows `issue_get` first; label-set's guard fires with zero gh calls before the refresh.
3. **`snooze --reason` optional**: confirmed in code (`_optional_str`) and tests; recorded as plan deviation §9.4 with the design §5-vs-§8 conflict named. Accepted.
4. **The bc9868bb8 production bug**: the fix (`TIER_ORDER.index(entry.tier)` as sort_key's primary component) rides in the commit carrying its tests — but I could not confirm the RED as claimed: **no landed test discriminated the tier-first key from the within-tier-only key** (I proved it: removing the component, all 25 rank+CLI tests still pass — the CLI listing's row set ties under both keys). Fixed, see below.
5. **Deviations 5/6**: confirmed corrections, not weakenings (detail under (a) above).
6. **RUSTSEC advisories via PR #2412**: noted, nothing for this branch; a red Security check on the PR's first run is main's state, not a branch defect.

## What I fixed (both RED-first, amended into the tip `06a743d12`)

1. **Cross-tier precedence pin** (`harness/tests/test_issues_rank.py`): extended `test_rank_tier_precedence` — the earlier-tier row must sort first even when the later-tier row holds the strictly better within-tier key (priority p1/effort:low/smaller number vs p3/effort:high), for every hypothesis-drawn feature pair plus actionable-vs-feature. RED witnessed against the regressed key as `(1, 2) != (2, 1)`; with the fix, green. This is now the one pin that fails if the tier ever leaves `sort_key`.
2. **`due.parse_instant` naive-stamp leniency** (`harness/src/harness/issues/due.py`): the documented leniency contract ("unparsable store stamp reads as absent/oldest") had a hole — a parsable-but-*naive* string raised `TypeError` on the naive/aware comparison in `due_reason` and mid-sort in `rank`. RED witnessed as that exact `TypeError` (`rank.py:164`); fix returns `None` for offset-less stamps (gh delivers Zulu; every in-package writer stamps aware, so offset-less = local corruption), pinned at the due layer (`parse_instant` is None, never due) and the rank layer (corrupt look never snoozes; corrupt `created_at` reads as oldest). Unreachable through shipped writers; reachable via a hand-corrupted store file, which the docstrings claim to read leniently.

After the amends: `uv run ruff check .` exit 0, `uv run ruff format --check .` exit 0, `uv run mypy .` exit 0 (52 files), `uv run pytest . -q` exit 0 (225 passed, 3 skipped); pre-commit hook chain ran on both amends (cargo fmt, harness ruff, gated clippy preflight, digest check). No Rust-relevant path was ever staged. Smoke evidence stands: stage 2's `HARNESS_SMOKE=1` run (exit 0, 3 passed) is at `bc9868bb8`; the review fixes are provably behavior-identical on Zulu stamps (the only kind gh emits), so I did not re-run the live smoke.

## Mandate notes (reviewed, accepted, no action)

- Module law holds: `cli.py` has no subprocess (AST pin unchanged, verb-table pin extended in place), `runner.py` is untouched, domain modules spawn nothing, the project seam gained only `config.py` constants. The gh layer is untouched (`issues/` imports `gh/`, never the reverse).
- `rank`'s import closure transitively reaches gh via `due → store`; the plan itself prescribed this wiring (D3.11 places the predicate in `due.py`, B5 has rank import it) and the label-table drift test pins the mirror equality — accepted as planned.
- Chunk-2 test changes are all extensions (scripted sequences gain the refresh calls) or sanctioned re-targets (store-backed show/search) per plan §7; the rewritten `test_missing_priority_and_effort_sort_last` is re-targeted to its purpose (single shared tier) with an added shared-tier assertion — stronger, not weaker.
- Comments state constraints and cite decision IDs; no dead code found (every helper has a caller); one level of abstraction per function body throughout.

## Backlog duty

Stage 2's filings verified: #2413 (FakeRunner re-script helper — complete label set `backlog`, `testing`, `p3`, `effort:low`, `scope:existing`) and the replay-side evidence comment on #2404 (issue_close crash healing). I found no new out-of-scope work needing a filing — both of my findings were in-scope contract completions of this chunk's own code and were fixed on the branch.

**PR**: https://github.com/D4id4los/taskboard/pull/2414 — pushed at tip `06a743d12` via `--force-with-lease` (history rewritten by my amends). Scope ends here: no CI watch, no teardown, no merge, no issue closures.

```yaml
harness_stage_report:
  v: 1
  chunk: 3
  stage: 3
  status: done
  commits:
    - c846d15c3
    - 5c6c31606
    - 84d339d02
    - c99f44a49
    - 8fb7948b4
    - 2b1c7bae6
    - 1fb055188
    - 49f483db4
    - 06a743d12
  gates:
    - cmd: uv run ruff check .
      exit: 0
      passed: 52
      failed: 0
    - cmd: uv run ruff format --check .
      exit: 0
      passed: 52
      failed: 0
    - cmd: uv run mypy .
      exit: 0
      passed: 52
      failed: 0
    - cmd: uv run pytest . -q
      exit: 0
      passed: 225
      failed: 0
    - cmd: HARNESS_SMOKE=1 uv run pytest tests/smoke -q
      exit: 0
      passed: 3
      failed: 0
    - cmd: cargo fmt --all -- --check
      exit: 0
      passed: 0
      failed: 0
    - cmd: scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
      exit: 0
      passed: 0
      failed: 0
  tests_added: 76
  goldens_touched: []
  deviations:
    - parse_link_markers gained the optional number kwarg binding ParsedLink to the scanned issue (reviewed: sound; the default keeps the planned one-arg call shape)
    - sort_key takes milestone_order as a keyword (reviewed: sound; a config read would break rank purity, D3.8)
    - RankRow carries state (reviewed: sound; the closed-row exclusion is pure-layer per the plan's own file table)
    - rank mirrors gh.labels' REQUIRED_KINDS/FLAKY_EXCEPTION_SET locally, equality pinned by a drift test (reviewed: sound; D3.8 forbids the gh/ import in rank.py)
    - the tier-precedence property resolves combined-feature rows to TIER_ORDER[min(i, j) + 1] (reviewed: a correction of the plan's off-by-one builder-index arithmetic, not a weakening)
    - the within-tier key property uses a shared needs_triage tier (reviewed: the plan's complete-set wording cannot co-exist with its own None draws; the property still pins the full documented key)
    - issue outbox-list / outbox-retry hyphenated (reviewed: sound; the two-level parser cannot nest a third word, the landed labels-check precedent)
    - stage-3 fix 1 (review finding, amended into 06a743d12): the tier-precedence property now also pins cross-tier sort precedence with inverted within-tier keys — no landed test had discriminated the tier-first sort_key (verified by removing the component: all 25 rank/CLI tests passed; the claimed CLI-rank RED does not discriminate as landed)
    - stage-3 fix 2 (review finding, amended into 06a743d12): due.parse_instant reads an offset-less stamp as unparsable, completing the documented leniency contract (a parsable-but-naive stamp raised TypeError on the naive/aware comparison; RED witnessed as that TypeError; unreachable through shipped writers, reachable via a hand-corrupted store)
  out_of_scope:
    - title: issue_close replay does not heal a crash between the evidence comment and the close
      body: stage 2 commented on the existing #2404 with the chunk-3 replay-side evidence (verified present); the healing belongs to the gh-layer verb, gh verbs unmodified per D3.14
    - title: FakeRunner re-script helper (assigning _scripted leaves the consumed _cursor)
      body: stage 2 filed #2413 (backlog, testing, p3, effort:low, scope:existing — verified); stage 3 found no further out-of-scope work to file
  blocker: null
```
