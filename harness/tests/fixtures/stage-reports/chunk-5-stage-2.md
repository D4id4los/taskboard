All done. Final report follows.

## Chunk 5 stage 2 — implementation report (branch `dx/harness-pr`, issue #2387)

**Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-pr`, branch `dx/harness-pr`, working tree clean at handoff. Status: **done**.

### Gate commands (verbatim, final run on the rewritten tip)

| Command | Exit | Counts |
|---|---|---|
| `uv run ruff check .` | 0 | All checks passed |
| `uv run ruff format --check .` | 0 | 53 files already formatted |
| `uv run mypy .` | 0 | no issues in 53 source files (strict) |
| `uv run pytest . -q` | 0 | 227 passed, 3 skipped (230 collected; baseline before chunk: 149 passed, 2 skipped) |

Every commit ran the pre-commit hooks (cargo fmt, slint lint, mockup-token freshness, stage-digest check, pinned shellcheck, harness ruff on staged files, memory-gate preflight clippy) — all green. No cargo command was run bare; no coverage trio; no mutants; no test touched the network.

### Tests added (79; all TDD RED→GREEN, each RED verified for the expected reason)

- `harness/tests/test_pr_watch.py` (23): the parser (typed document, digit-string `pr`, loud wire drift), the exit mapping one-test-per-code 0/1/2/3/4/5, the wait outcome table (defaults/override argv, Green, PrClosed, Failing, BehindOrDirty, PendingTimeout, exit-2+MERGED race, Usage) and the D14 gate.run pins (status after-event; rebase before+after).
- `harness/tests/test_pr_open.py` (10): main-branch refusal, branch-read Tooling, existing-PR without push/create, the push-before-create ordering pin (index comparison over recorded calls), exact create argv (pinned slug/base/head/body-file, `--draft` only when flagged, body never in argv), read-back OpenedPr, push before/after log events, `render_pr_body` substitution + no-UX default, Transport when the created PR never appears.
- `harness/tests/test_pr_bundle.py` (7): typed dossier (all fields), last-400-lines truncation in the `.md` with the 500-line full log beside it, file layout + returned references, redaction of a `ghp_` token in both files, monotonic numbering (`bundle-1.md`, `bundle-2.md`), non-Actions link skips the fetch, exact log-fetch argv.
- `harness/tests/test_pr_merge_watch.py` (5): MERGED with oid (zero sleeps), CLOSED, poll loop (3 reads, sleeps `[60, 60]`), AdvancingClock deadline crossing at the tenth read (9 sleeps), never-merges structural pin.
- `harness/tests/test_gh_rulesets.py` (5): the five measured contexts in wire order, union dedupe, skip of non-active/non-branch rows (single list read), empty union, wire drift → Transport.
- `harness/tests/test_pr_merge.py` (18): exact merge argv equality, watch-merge confirmation ordering, all eight guard refusals (incl. the two ChecksPending folds), the zero-merge-argv parametrized pin over all eight guards, first-match-wins order, MergeRefused single-attempt/zero-sleep, refusal event, error-document detail, gate.run around the merge child, and a structural single-check-state-source pin.
- `harness/tests/test_cli_pr.py` (10): envelopes and exit-code ride-through for the seven verbs, refusal JSON document with detail, missing/empty `--verified-sha` → exit 4 Usage, the seven-verb exact set + schemas.
- `harness/tests/smoke/test_live_pr.py` (1, env-gated, never CI): live `pr status` read asserting envelope structure and exit in {0,1,2,3} only.

Not broken: every pre-existing test passes unchanged except `harness/tests/test_cli.py`'s exact-set VERBS pin, which grew in place per its own extension contract (see deviations). `scripts/pr-watch.sh` and `tests/scripts/pr-watch-test.sh` are byte-unchanged (`git diff origin/main...HEAD --stat` on both is empty).

### One production bug caught by a RED test

`_run_pr_merge` originally resolved the script path (a runner call) before validating `--verified-sha`, so a missing flag surfaced as exit 5 instead of Usage. Fixed by validating flags before any child runs; the test was not weakened.

### Deviations from the stage-1 plan (each with a reason)

1. `pr_bundle` gained `store`/`clock` keyword params beyond D9's signature — D14 requires the bundle's script child to log a gate.run after-event; the store/clock drive it.
2. `pr_watch_merge` dropped D10's `store` param — the verb logs only through the client (test pins every logged event is `gh.read` from the client's own store); the param would be dead.
3. `StatusCounts` fields are `passed/failed/pending/skipped`, not the plan's `pass/fail/…` — `pass` is a Python keyword and cannot be a dataclass field; wire keys stay the script's.
4. Plan test 63 (`verified_sha` required) lives in `test_cli_pr.py`, not §6.6's library file — it exercises `main()`'s flag handling; library-level merge tests stay CLI-free.
5. `test_cli.py`'s exact-set pin extended in place — mechanically required when VERBS grows; the test's own comment prescribes this mechanism (§6.9's "unchanged" cannot hold literally for it).
6. `log_script_outcome` added to `pr/watch.py` — the merge child rides `call_raw`, not `run_script_child`, so its D14 after-event needs the standalone logger (pinned by test).

Also: the 9 commits were reworded before handoff (unpushed) to carry the required `(#2387)` ticket suffix; bodies and trees verified intact after the rewrite (`git diff <old-tip> HEAD` empty).

### Issues

- **#2413** (existing, FakeRunner re-script helper): commented with implementation evidence — the cursor quirk bit twice during TDD; both fixed with a fresh runner per scenario. https://github.com/D4id4los/taskboard/issues/2413#issuecomment-8204722904
- #2416, #2417, #2415 were filed/commented by stage 1 (plan §9); no new out-of-scope work surfaced during implementation beyond the #2413 evidence.

### Key files

`harness/src/harness/pr/watch.py`, `open.py`, `bundle.py`, `merge_watch.py`, `merge.py` (all under `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-pr/harness/src/harness/pr/`), `harness/src/harness/gh/rulesets.py`, `harness/src/harness/templates/pr/body.md`, `harness/src/harness/cli.py`, `harness/src/harness/gh/client.py` (call_raw), `harness/src/harness/errors.py`/`output.py` (D15 detail), and the test files under `harness/tests/`.

```yaml
harness_stage_report:
  v: 1
  chunk: 5
  stage: 2
  status: done
  commits:
    - 3ebedca08
    - b9410ce07
    - 4b42e6598
    - bc12876ba
    - 6dc240f5f
    - 96ce0fba6
    - c75359bb6
    - 3a2ee7567
    - 14b1d8822
  gates:
    - cmd: uv run ruff check .
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run ruff format --check .
      exit: 0
      passed: 53
      failed: 0
    - cmd: uv run mypy .
      exit: 0
      passed: 53
      failed: 0
    - cmd: uv run pytest . -q
      exit: 0
      passed: 227
      failed: 0
  tests_added: 79
  goldens_touched: []
  deviations:
    - pr_bundle gained store/clock keyword params beyond D9's signature (D14 requires the
      bundle's script child to log a gate.run after-event; the store/clock drive it).
    - pr_watch_merge dropped D10's store param (the verb logs only through the client; the
      param would be dead code; clock/sleeper kept).
    - StatusCounts fields spelled passed/failed/pending/skipped (plan's "pass" is a Python
      keyword and cannot be a field name; the wire keys stay the script's).
    - Plan test 63 (verified_sha required) lives in test_cli_pr.py instead of test_pr_merge.py
      §6.6 (it exercises main()'s flag handling, not the library).
    - test_cli.py's exact-set VERBS pin extended in place with the seven pr verbs (the test's
      own comment prescribes this extension when the surface grows).
    - log_script_outcome added to pr/watch.py as a public seam (the merge child rides call_raw,
      not run_script_child, so its D14 after-event needs the standalone logger).
  out_of_scope:
    - title: FakeRunner re-script helper (issue #2413, existing)
      body: Commented with implementation evidence; the replay cursor survives _scripted
        reassignment and bit twice during chunk 5's TDD (test_pr_bundle numbering,
        test_cli_pr status loop), both resolved with a fresh runner per scenario.
        https://github.com/D4id4los/taskboard/issues/2413#issuecomment-8204722904
  blocker: ""
```
