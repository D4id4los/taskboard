Stage 1 (planning) for chunk 2 is complete.

**Plan**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-github/.artifacts/plans/2026-12-29-harness-github-layer-plan.md` (committed as `168f075d2`, `docs(plan): the chunk-2 GitHub-layer implementation plan (#2384)`, 934 lines, pre-commit block green).

**Key decisions (all recorded in the plan §3)**:

- **Per-verb carrier table (D2.1)** — from measured facts (gh 2.102.0, read-only probes only): `gh` exit codes are flat at 1 for every failure class, so exit codes classify nothing. All writes ride `gh api --include --method POST/PATCH/PUT repos/D4id4los/taskboard/… --input <file>` — the HTTP status line and `X-Ratelimit-*` headers land on stdout (F4/F5), making classification structural; bodies ride files, never argv. Enumeration reads ride the typed gh CLI verbs with confirmed field sets (`gh issue list/search`, `gh label list`, `gh pr view/checks` per pr-watch.sh's field lists); 404-able reads (`issue_get`) ride `gh api --include` so 4xx is typed and not retried.
- **Milestones (D2.2)**: REST via `gh api` (measured: no `gh milestone` subcommand exists; `pipeline-harness` = milestone 8); `milestone_create` idempotent by exact-after-strip title; assignment via resolved `gh issue edit <n> --repo <slug> --milestone <name>` (measured: `-m` takes a name); unknown title → typed `MilestoneNotFound` with zero write calls.
- **Classification (D2.3)**: status-line regex + case-insensitive header scan on the `--include` stdout block; empty stdout = retryable Transport; gh's own usage-class failures (bad flags) land in the bounded-retry class rather than matching any stderr text; gh stderr is never parsed.
- **Retry (D2.4)**: `GhPolicy(max_attempts=5, base_seconds=2.0, corpus_limit=1000, similarity_threshold=0.5, per_page=100)` injected; sleeps [2,4,8,16] on transport/5xx only; production `Sleeper` lands in `harness/sleep.py`.
- **Search-before-create (D2.5)**: Jaccard over normalized title tokens, threshold 0.5, corpus = open issues (`gh issue list --limit 1000`; measured 189 open); candidates sorted `(-similarity, number)`.
- **Marker (D2.6)**: `<!-- harness:<uuid5 key> -->` as first line; replay scans the REST comments endpoint (GraphQL `comments` field is unpaged — F8); label writes need no marker (absolute set semantics via PUT).
- **Label schema + drift gate (D2.7)**: anchors verified in the real AGENTS.md (table header unique at line 278; prose sets span line breaks, so the parser is span-based with verified end anchors); `ForbiddenCombination` defined as `needs-design` + `under-watch`.
- **Fake gh (D2.8)**: chunk-1's `FakeRunner` + typed canned-JSON builders reproducing the measured wire shapes; no new stateful fake this chunk.
- Also recorded: `issue flaky-record` is chunk 10's (design §18; dispatch §3's enumerations agree), `pull_get`/`pull_checks` and `label_list` land library-only as dispatch-normative seams, one `gh.read`/`gh.write` event per attempt, the chunk-1 verb-table pin is extended (not weakened), no goldens added.

**Risks**: gh wire-format drift breaks classification loudly (pinned by canned wire tests + smoke tier); auth failures expected to surface as bounded-retry exit 5 (unmeasurable without touching credentials); gh-side `--milestone` name matching after our exact-match resolution; corpus cap refuses rather than searching partially (floor law).

**Estimated diff**: ~1,300 src lines, ~1,700 test lines, 3 template files, ~60 docs lines, ~12 commits.

**Backlog**: #2403 filed (native `--add-blocked-by`/`--add-blocking` relationships measured in gh 2.102 beside the design's comment-line contract; searches found no existing issue).

```yaml
harness_stage_report:
  v: 1
  chunk: 2
  stage: 1
  status: done
  commits:
    - 168f075d2
  gates:
    - cmd: pre-commit hook block at commit 168f075d2 (cargo fmt --check, slint token lint, mockup-tokens --check, stage-digest-check, shellcheck, memory-gate clippy preflight)
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run pytest . (from harness/)
      exit: 0
      passed: 44
      failed: 0
    - cmd: uv run ruff check . (from harness/)
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run ruff format --check . (from harness/)
      exit: 0
      passed: 0
      failed: 0
    - cmd: uv run mypy . (from harness/)
      exit: 0
      passed: 0
      failed: 0
  tests_added: 0
  goldens_touched: []
  deviations:
    - "gh/templates.py added to design §4's gh/ module list (one home for file-loading + str.format rendering; keeps bodies-as-files and the marker law in one module)"
    - "typed gh-layer error variants live in their raising modules (gh/client.py, gh/issues.py, gh/milestones.py, gh/labels.py), not errors.py — errors.py stays the chunk-1 base contract; exit-code contract test extended"
    - "issue_reopen posts the new-information comment before the state PATCH (design names only the guard; the text must live on GitHub to be readable back)"
    - "ForbiddenCombination semantics defined as needs-design + under-watch (the one open semantic, pinned by test)"
    - "logging is one gh.read/gh.write event per attempt after the call (design §7's per-attempt law wins over P5's before/after letter for gh calls; the marker replay heals the crash window)"
    - "pull_checks reports Transport on failure instead of pr-watch.sh's empty-list conflation (lane-watch law: never conflate red with could-not-check)"
    - "issue flaky-record excluded from chunk 2 (design §18 row 10; dispatch §3's enumerations agree) — recorded to prevent a stage-3 false finding"
  out_of_scope:
    - title: "backlog: harness issue_link — also set native blocked-by/blocking relationships beside the comment-line contract"
      body: "Filed as #2403 (labels: backlog, dx, p3, effort:low, scope:existing). gh 2.102 ships native relationship flags (--add-blocked-by/--add-blocking) and blockedBy/blocking JSON fields; the design's comment-line contract stays normative for chunks 2/3, the issue records the structured alternative for a later round. No pre-existing issue found (three searches returned empty)."
  blocker: null
```
