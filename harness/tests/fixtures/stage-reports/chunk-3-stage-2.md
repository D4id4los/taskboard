All verification complete. Writing the final report.

---

## Stage-2 report — chunk 3, issue store (`dx/harness-issue-store`, #2385)

**Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-issue-store`, branch `dx/harness-issue-store`, tree clean, 8 stage-2 commits (stage 1's plan commit `c846d15c3` preceded them). No Rust-relevant path was ever staged (checked via `git diff --cached --name-only` before every commit; the pre-commit hook confirmed "no staged Rust paths" on all 8). No cargo command was run by this stage at all; no push, no PR.

### Gates (verbatim, from `harness/`)

```
uv run ruff check .          → exit 0   (All checks passed!)
uv run ruff format --check . → exit 0   (52 files already formatted)
uv run mypy .                → exit 0   (Success: no issues found in 52 source files)
uv run pytest . -q           → exit 0   (223 passed, 3 skipped)
```

Acceptance extras:

- **Live smoke** `HARNESS_SMOKE=1 uv run pytest tests/smoke -q` → exit 0, **3 passed in 16.6s** against the real repository; then a manual `issue rank --top 5 --json` over the live store returned sensible data (pipeline-harness wave first, p2 before p3, effort within priority, no-milestone last; `fetched_at` on every row).
- **Wall-clock grep** over `src/harness` for `datetime.now` / `time.time` / `date.today` / `time.sleep`: only `clock.py:25` and the sanctioned `sleep.py` sink — nothing in any `issues/` module.
- **Purity greps**: `rank.py` imports only `collections.abc`, `dataclasses`, `datetime`, and the pure predicate from `due` (no `gh/`, no `sqlite3`, no IO module — D3.8); `sqlite3` appears only in `store.py`; `markers.py` imports `gh.issues.LINK_LINE_FORMATS` exactly as D3.12 directs (drift-proofing).

### Tests added (74 in 8 new files, plus 2 config tests and the extended exact-set verb pin)

| File | Tests |
|---|---|
| `tests/test_issues_store.py` | 8 (pragmas, v0+foreign-table migration, twice-is-noop, idempotent upsert, fetched_at preservation, sorted labels JSON, missing-row, escaped-LIKE search) |
| `tests/test_issues_markers.py` | 7 incl. the hypothesis totality property over arbitrary text |
| `tests/test_issues_sync.py` | 10 (modes, argv pins, inclusive boundary, idempotent re-sync, typed cap, all-or-nothing, `--since` override, refresh links/set-semantics/call-order) |
| `tests/test_issues_rank.py` | 11 incl. the four hypothesis properties (total order + idempotence, permutation invariance, tier precedence over combined-feature rows, within-tier key vs a test-local spec function) and the label-table drift gate |
| `tests/test_issues_due.py` | 10 (`<=` boundary, exclusions, unsnoozed blocked-upstream, absolute/relative/malformed `--until`, note merge, cadence + override, NotCached, due-row reasons) |
| `tests/test_issues_outbox.py` | 9 (exactly-one-row, same-row reuse, typed Queued detail, replay posts once, zero-write-after-landing, attempts accumulation, id-order outcomes, list rows, state.transition log) |
| `tests/test_issues_acting.py` | 3 (close call-order pin, label-set zero-call guard, create exempt) |
| `tests/test_cli_issues.py` | 14 (sync envelope/mode, full→incremental qualifier, show store/refresh/uncached, search store-backed + empty-is-0, rank tiers + `--top`, due + bad `--now`, snooze/look routing, bad `--until`, outbox list, retry exit codes 0/5, acting close queues at exit 3 with `outbox_id` in the error document) |
| `tests/test_config.py` | +2 (issues_db_path, cadence 30) |

Chunk-2 test impact (§7 of the plan, no assertion weakened): `_WRITE_CASES` scripts extended with the wrapper's refresh calls; show/search tests rewritten store-backed; the exact-set verb-table pin extended in place; smoke search gained a preceding sync. A TDD catch worth noting: the CLI rank test exposed a **production bug** — `sort_key` omitted the tier as its primary component, listing a blocked row ahead of actionable ones; fixed in the same commit (`bc9868bb8`) that carries the tests.

### Deviations from the stage-1 plan (each with its reason)

1. **`parse_link_markers(text, *, number=0)`** — D3.12 spelled a one-arg signature while `ParsedLink(number, other, kind)` needs the scanned issue's number; the default keeps the planned call shape and the store binds at refresh (§4.5's "where the fixture fixes it").
2. **`sort_key(entry, *, milestone_order)`** — the plan's §4.1 sketch called it one-arg; the configured order is `rank`'s parameter by D3.8 and a module-level read would import the config→runner seam, breaking purity.
3. **`RankRow` carries `state`** (absent from the plan's field list) — B5's closed-row-exclusion test is a pure-layer test per the plan's own file table, so the predicate must live in `rank`.
4. **`REQUIRED_KINDS`/`FLAKY_EXCEPTION_SET` are local mirrors in `rank.py`** with a drift test pinning equality against `gh.labels` — D3.8 forbids the `gh/` import.
5. **Tier-precedence property asserts `TIER_ORDER[min(i, j) + 1]`** — the plan's §4.3 formula over 0-based builder indices is off by one against the documented cascade (coherent for every pair class); the bare-base-is-actionable pin is added separately.
6. **Within-tier key property uses a shared `needs_triage` tier** — the plan's "complete label sets" cannot co-exist with its own None priority/effort draws (a complete set requires exactly one of each kind); the shared tier is what makes the key decisive.
7. **`issue outbox-list` / `issue outbox-retry` hyphenated** (§5/D3.18 spell "outbox list"/"retry") — the two-level noun/verb parser cannot nest a third word; follows chunk 2's landed `labels-check` precedent.

Pre-recorded plan deviations implemented as planned (not new): `Queued` exits 3, `Relates:` tolerance, lazy link enrichment, optional `snooze --reason`.

### Issues

- **Commented on #2404** (existing): chunk-3 replay-side evidence for the close-replay-doesn't-heal-the-PATCH gap — https://github.com/D4id4los/taskboard/issues/2404#issuecomment-8203033585
- **Filed #2413**: `backlog:` FakeRunner re-script helper (`_scripted` assignment leaves `_cursor` consumed; hit twice this chunk), labels `backlog, testing, p3, effort:low, scope:existing` — https://github.com/D4id4los/taskboard/issues/2413

```yaml
harness_stage_report:
  v: 1
  chunk: 3
  stage: 2
  status: done
  commits:
    - 5c6c31606
    - 84d339d02
    - c99f44a49
    - 8fb7948b4
    - 2b1c7bae6
    - 1fb055188
    - 49f483db4
    - bc9868bb8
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
      passed: 223
      failed: 0
    - cmd: HARNESS_SMOKE=1 uv run pytest tests/smoke -q
      exit: 0
      passed: 3
      failed: 0
  tests_added: 74
  goldens_touched: []
  deviations:
    - parse_link_markers gained the optional number kwarg binding ParsedLink to the scanned issue (D3.12's ParsedLink invariant needs it; the default keeps the planned one-arg call shape)
    - sort_key takes milestone_order as a keyword (a module-level config read would import the runner seam and break rank purity; D3.8)
    - RankRow carries state (the closed-row-exclusion test is pure-layer per the plan's own file table, so the predicate lives in rank)
    - rank mirrors gh.labels' REQUIRED_KINDS/FLAKY_EXCEPTION_SET locally, equality pinned by a drift test (D3.8 forbids the gh/ import in rank.py)
    - the tier-precedence property resolves combined-feature rows to TIER_ORDER[min(i, j) + 1] (the plan's formula over 0-based builder indices is off by one against the documented cascade)
    - the within-tier key property uses a shared needs_triage tier (the plan's complete-set wording cannot co-exist with its own None priority/effort draws)
    - issue outbox-list / outbox-retry hyphenated (the two-level parser cannot nest a third word; the landed labels-check precedent)
  out_of_scope:
    - title: issue_close replay does not heal a crash between the evidence comment and the close
      body: commented on the existing #2404 with the chunk-3 replay-side evidence; the healing belongs to the gh-layer verb, out of this chunk's scope (gh verbs unmodified per D3.14)
    - title: FakeRunner re-script helper (assigning _scripted leaves the consumed _cursor)
      body: filed as #2413 (backlog, testing, p3, effort:low, scope:existing); chunk-3 tests carry a local _script workaround resetting both attributes
  blocker: null
```
