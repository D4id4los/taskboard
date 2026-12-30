Stage 2 is complete. Here is the stage-2 report for chunk 2.

## Stage 2 report — chunk 2, GitHub layer (`dx/harness-github`, #2384)

**Status: done.** 13 commits on `dx/harness-github` (12 from the plan's sequence + 1 strengthening), 4,457 insertions across 26 files, tree clean, no Rust-relevant path ever staged (verified over every commit's file list), worktree untouched beyond `harness/`.

### Gates (verbatim, final run at the tip `1ca3cbc58`)

| Command (from `harness/`) | Exit | Result |
|---|---|---|
| `uv run ruff check .` | 0 | All checks passed |
| `uv run ruff format --check .` | 0 | 35 files already formatted |
| `uv run mypy .` | 0 | Success: no issues found in 35 source files (strict, no `type: ignore` added anywhere) |
| `uv run pytest .` | 0 | 145 passed, 2 skipped (the smoke tier, `HARNESS_SMOKE` unset) |
| `HARNESS_SMOKE=1 uv run pytest tests/smoke` | 0 | 2 passed — live reads against the real repository, once, by hand (never CI) |

The pre-commit hooks (cargo fmt, slint token lint, mockup tokens, stage-digest-check, shellcheck, harness ruff/format, clippy preflight through the memory gate) passed on all 13 commits. No cargo command other than the hook's own gated preflight ran; no coverage trio, no mutants.

### Tests added (103 new test items; suite grew 44 → 147)

- `tests/test_sleep.py` (1) — the sleeper seam routes through the injected sink.
- `tests/test_errors.py` (+6) — the gh-layer variants' exit codes (Transport/HttpError/RateLimited → 5; LabelSchemaViolation/PossibleDuplicate/MilestoneNotFound → 3).
- `tests/test_gh_client.py` (15) — T-1.1–1.11 (wire split, typed 404/422/rate-limit, bounded retry with sleeps [2,4,8,16] under the injected sleeper, one log event per attempt, argv redaction, deterministic uuid5 marker keys), T-1.12 (hypothesis property: every write argv carries the pinned slug; no element equals an alternate repository), T-1.13 (no repo/repository parameter on builders **and**, in the strengthening commit, on all 13 guarded write verbs), T-1.14 (body tokens never in argv).
- `tests/test_gh_labels.py` (12) — T-2.1–2.8 including the AGENTS.md §7 drift gate, **demonstrated red on a one-word table edit** (`observability` → `observabilityx`: 1 failed in 0.11s) and green after the revert (1 passed in 0.10s; `git status AGENTS.md` clean — the suite reads the file, never edits it).
- `tests/test_gh_issues.py` (26) — T-3.1–3.6 reads (typed Issue/Label rows, carrier argv pins, 404 not retried), T-3.7–3.23 writes (search-before-create with computed similarities, corpus cap → Tooling, close's evidence-before-close order pinned, reopen refuses empty information before any call, marker replays are no-ops with zero writes, label absolute-set computation, zero-call validator refusals, link lines, the similarity/candidate-order property).
- `tests/test_gh_milestones.py` (9) — T-4.1–4.9 (count-paged list, create idempotent by title — one POST for two calls, exact-after-strip matching, repo-pinned REST argv, exact `gh issue edit … --milestone` argv pin, `none` clears, unknown title refuses with zero write calls and one refusal event).
- `tests/test_gh_pulls.py` (3) — T-5.1–5.3 (typed Pull/Check rows; failure is Transport, never the empty-list conflation).
- `tests/test_templates_gh.py` (3) — T-6.1–6.3 (marker as line 1 of every rendered body).
- `tests/test_cli_gh.py` (20) — T-7.1–7.8 (verb-table exact pin in `test_cli.py`, search/show envelopes, the labels-check exit trio 0/1/5, ten write verbs routed through `main`, guards surfacing as exit 3/4 with zero gh calls, milestone verbs, `none` token).
- `tests/smoke/test_live_gh.py` (2) — the `HARNESS_SMOKE=1` live tier.

Every test runs against the recording fake with canned F1–F8 wire shapes (`tests/fixtures/gh_json.py`); no test touches the network, sleeps, or reads the wall clock.

### Deviations from the stage-1 plan (each with its reason)

1. **T-3.7's expected similarity for candidate 102 is 5/9, not the plan's 0.625.** Arithmetic slip in the plan: the token union is 9, not 8 (`backlog, log, retention, for, the, harness, home` vs the proposed title's tokens). Candidate 101's 0.75 is confirmed. Both stay above the 0.5 threshold in the same order, so the guard's outcome is unchanged.
2. **T-3.19's placeholder labels `{a,b,c}/{x}` were pre-validator.** With the real schema, adding a second category (or removing the only one) is a genuine `MultipleOfKind`/`MissingKind` violation — the guard works. The test now exercises schema-valid transitions through the optional-label lane; the set-computation behaviour is identical.
3. **`issue-body.md` and `evidence-comment.md` landed with the write verbs (commit 7), not with the templates commit (10).** T-3.10 renders issue bodies through the real template file; commit 10 completed the set with `closure-comment.md` and the T-6 tests.
4. **`issue labels check` is wired as the verb name `labels-check`.** The two-level argparse surface has no third token; the schema `harness/issue/labels-check` and the house hyphen convention (cf. `flaky-record`) decided the spelling.
5. **D2.16's "15 new verbs" counts the table's rows; the exact-set pin carries 17 new verbs (20 total).** The label row lists three verbs.
6. **Request files are named by their own uuid4 hex, not the log event id (D2.19's letter).** Chunk-1's `make_event` mints ids internally; the linkage the plan wanted ("a log line names its payload exactly") is carried by the logged argv's `--input <path>` element, which is exact. The tests observe the wire payload mid-flight through a capturing runner because D2.19 unlinks after the call.
7. **The marker scan lives in `gh/issues.py` as a module function, not the client sketch's `_scan_marker` method.** The sketch is explicitly non-normative ("signatures stage 2 implements"); the module law (the client never knows what issues are) decided.
8. **The client gained a third carrier, `call_ok`.** `gh issue edit --milestone` prints nothing (D2.1: "no JSON output; success = exit 0"), which neither `call` (`--include` wire) nor `call_json` (JSON stdout) covers; a nonzero exit stays the bounded-retry Transport.
9. **`issue_create`'s label pre-check validates the given labels only** (unknown → refuse, zero calls); the full five-kind validation applies to the absolute target set (`label_set`, and add/remove's computed targets). Reading of D2.7's "runs before every create" that keeps T-3.8's create-without-a-complete-set flow working — a brand-new issue cannot carry a complete five-kind set at POST time.
10. **The corpus-cap typed-Tooling test was added beyond the named catalogue** (D2.5's letter, risk R4): `len(rows) >= corpus_limit` refuses with exit 5 rather than searching partially.
11. **`labels-check --all` scans open issues up to the client policy's corpus limit** (the actionable set; closed issues are archived).
12. **Strengthening commit 13** pins `inspect.signature` over the 13 guarded write verbs — the other half of D2.1's "both sides" (T-1.13's registry covered only the argv builders).

### Out-of-scope findings (backlog duty)

- **Filed #2404** — `backlog: harness issue_close — the replay no-op does not heal a crash between the evidence comment and the close` (labels: backlog, dx, p3, effort:low, scope:existing). Search first found nothing existing. The stage-3 reviewer should read it before reviewing T-3.12: the pin is implemented exactly per plan; the issue records the semantic gap the pin leaves. (#2403 was stage 1's finding; no comment needed — nothing new learned about it.)

```yaml
harness_stage_report:
  v: 1
  chunk: 2
  stage: 2
  status: done
  commits:
    - 178f309c1c58c61dcc3959b47696ffdb923c4555
    - c221f7daf7003221e48643a198c71eab6ff7933c
    - 7d72322b1b592f77e4ef919e2e149142641c1994
    - 6ec093e72984e626f128b2c63eea534c8bd7a126
    - 19bb9d40fc354bfa13cf0cda382fb73a3ef7b1bf
    - e46c08bd2032d73951d4d700bb05f03c7a1b993c
    - 399ca23eb7607ed78c239317dcd35342e5b9e49c
    - a3de78a7797eb73bacf7009db0f18eb840e6d99e
    - 6362a499f63f40276cf0b6754bbe72f6108d5e79
    - 630a12479d98f9360841e92fe351fde4812a4466
    - 5ed22d4812950e98272c05ea79e0c66726184ae6
    - 78768b8ead181f4083b43f64f2a2e0ecd6de16f8
    - 1ca3cbc588956a1f3043d5bc195fca4604abee0f
  gates:
    - cmd: "uv run ruff check ."
      exit: 0
      passed: null
      failed: null
    - cmd: "uv run ruff format --check ."
      exit: 0
      passed: null
      failed: null
    - cmd: "uv run mypy ."
      exit: 0
      passed: null
      failed: null
    - cmd: "uv run pytest ."
      exit: 0
      passed: 145
      failed: 0
    - cmd: "HARNESS_SMOKE=1 uv run pytest tests/smoke"
      exit: 0
      passed: 2
      failed: 0
  tests_added: 103
  goldens_touched: []
  deviations:
    - "T-3.7 candidate-102 expected similarity is 5/9, not the plan's 0.625 (plan arithmetic slip; union is 9 tokens; guard outcome unchanged)"
    - "T-3.19's placeholder labels were pre-validator; the test uses schema-valid transitions through the optional-label lane"
    - "issue-body.md and evidence-comment.md landed with the write-verbs commit (T-3.10 renders through the real file); the templates commit completed the set with closure-comment.md"
    - "'issue labels check' wired as verb name 'labels-check' (two-level argparse; schema per plan; house hyphen convention)"
    - "D2.16's '15 new verbs' counted table rows; the exact-set pin carries 17 new verbs (20 total)"
    - "request files named by their own uuid4 hex, not the log event id; the logged argv's --input path carries the exact payload linkage (D2.19)"
    - "the marker scan is a module function in gh/issues.py, not a client method (the plan sketch was non-normative; the module law decided)"
    - "the client gained the call_ok no-output carrier (gh issue edit prints nothing)"
    - "issue_create validates the given labels (unknown -> refuse, zero calls); the full five-kind validation applies to the absolute target set"
    - "added the corpus-cap typed-Tooling test beyond the named catalogue (D2.5/R4)"
    - "labels-check --all scans open issues up to the client policy's corpus limit"
    - "strengthening commit: inspect.signature pin over the 13 guarded write verbs (T-1.13's 'both sides')"
  out_of_scope:
    - title: "backlog: harness issue_close — the replay no-op does not heal a crash between the evidence comment and the close"
      body: "T-3.12 pins issue_close's replay as a full no-op (zero writes), so a crash between the evidence comment and the PATCH leaves the issue open and a replay never closes it; D2.12's crash-window healing claim holds for comment-family writes but not the state change. Proposed remedy (a): let the replay still issue the idempotent close PATCH. Filed as #2404 with labels backlog/dx/p3/effort:low/scope:existing after searching."
  blocker: null
```
