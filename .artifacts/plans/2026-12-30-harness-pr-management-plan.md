# [Plan] Harness PR management — dispatch chunk 5 (`dx/harness-pr`, #2387)

- **Date**: 2026-12-30
- **Stage**: 1 (planning) of chunk 5 of
  `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
  ("PR management"). Stage prompts are **not** reproduced here — the
  dispatch plan §6 carries prompts 5.1/5.2/5.3 verbatim (lines 812–891);
  this plan is the stage-2 binding detail those prompts cite.
- **Design authority**:
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` — §1
  fact 7 (pr-watch.sh inventory), fact 11 (hook/clippy inertness), fact
  21 (merge ruleset), §3 (principles P1–P10), §4 (package layout, module
  law, exit-code table), §10 (PR management — normative), §15 (testing
  strategy), §16 (safety posture), §12 (hand-off block, §13 of the
  dispatch plan's shared model), §20 (what chunk 5 retires). Deviations
  from it are recorded in §7 with reasons; none is silent.
- **UX**: no UX journey plan — developer tooling, nothing a user of the
  app can see (dispatch §1's coverage column).

## 0. Summary

Chunk 5 adds the `pr/` package to the chunk-1/2 harness: the
`scripts/pr-watch.sh` wrappers (`status`, `wait`, `rebase` — the script
is called, its `--json` document is the contract, its exit contract is
the exit contract), `pr open` (push with `-u`, then the repo-pinned
`gh pr create` through chunk 2's client, existing-PR detection first),
the failure bundle (failed checks with excerpts plus full
`gh run view --log-failed` logs, truncated to the last 400 lines in the
dossier, complete logs beside it), `watch-merge` (polls to
`MERGED`/`CLOSED`, never merges), and the guarded `pr merge` — the only
code in the package that merges (operator ruling 2026-12-29): the seven
typed refusals of design §10 plus one recorded precondition guard, the
required contexts read live from the repository ruleset, the argv
exactly `gh pr merge <n> --repo D4id4los/taskboard --rebase`, and the
merge confirmed through `watch-merge`.

Everything is a pure function over the injected
`SubprocessRunner`/`Clock`/`Sleeper` seams. The "fake `pr-watch.sh`" of
the tests is the chunk-1 recording runner scripted with canned exit
codes and canned `--json` documents (the script itself never executes in
the suite); `gh` is always the recording fake with canned wire shapes;
no test touches the network; the injected clock and sleeper mean no test
sleeps.

Estimated diff: ~1,050 lines of source (five new modules under `pr/`,
one new `gh/rulesets.py`, ~25 lines of extension to `client.py`/
`config.py`/`cli.py`), ~1,500 lines of tests, two fixture modules, one
template file, one smoke test; ~10 commits.

## 1. Verified facts (measured 2026-12-30 in the worktree; read-only calls)

Every parser rule and fixture below rests on these measured facts.
F-numbers continue chunk 2's plan series.

- **F-P1 — the script's exit contract** (`scripts/pr-watch.sh:46`):
  `EX_OK=0 EX_FAIL=1 EX_PENDING=2 EX_BEHIND=3 EX_USAGE=4 EX_CONFLICT=5`.
  `status` resolves it at `:211-216` (fail > pending > behind/dirty > ok).
  `wait` exits `EX_PENDING` on timeout (`:277-281`) and otherwise returns
  `print_status`'s code (`:273-275`) — so exit 0 covers state
  `MERGED`/`CLOSED` with no failing or pending check, as well as an
  all-green open PR. `rebase` exits 4 for a dirty worktree (`:312-315`)
  and a non-PR-head lineage (`:316-320`), 5 for a conflict
  (`:338-340`), 0 for success and for a no-op (`:329-347`).
- **F-P2 — the script's `--json` document** (built at
  `scripts/pr-watch.sh:188-197`, flag parsed at `:219-231`): object with
  `pr` (**a JSON string** — `--arg pr "$pr"`), `state`,
  `mergeStateStatus`, `behind` (bool), `headRefName`, `baseRefName`,
  `headRefOid`, `counts {pass, fail, pending, skip}` (ints), `checks`
  (array of `{class: PASS|FAIL|PENDING|SKIP, name, durationSeconds:
  int|null, url: string|null}`, built `:179-182`), `failedExcerpts`
  (array of `{name, excerpt}` for FAIL rows only, built `:183-187`).
- **F-P3 — the script's `wait` defaults** (`:239`): `timeout_min=90`,
  `interval=30`; the child prints one progress line per poll and the
  final human screen (`:266-283`) — that stdout is human text and is
  **never parsed** by the harness (the chunk-2 stderr law's analogue:
  pr-watch.sh's human output is not data).
- **F-P4 — `gh pr view --json` / `gh pr list --json` field sets**
  (measured via the `--json bogus` probe, gh 2.102.0): both offer
  `isDraft`, `mergeCommit`, `commits`, `changedFiles`, `additions`,
  `deletions`, `baseRefOid`, `headRefOid`, `state`, `number`, `url`, …
- **F-P5 — `mergeCommit` wire shape** (measured on merged PR 2412):
  `{"oid": "<40-hex>"}` for a merged PR, `null` otherwise; `isDraft` is
  a bool.
- **F-P6 — `gh pr merge` flags** (measured via `--help`): `-r/--rebase`,
  `--auto`, `--disable-auto`, `--admin`, `--delete-branch`, … The argv
  builder pins exactly `--repo` + `--rebase`; `--auto`/`--admin` exist
  and are never spelled.
- **F-P7 — the ruleset list** (`gh api repos/D4id4los/taskboard/rulesets`,
  measured): array rows carrying `id`, `name`, `enforcement`
  (`"active"`), `target` (`"branch"`), `source`, `source_type`, … and
  **no rules**; the `state` key is null in practice — the active flag is
  `enforcement`, not `state`.
- **F-P8 — the ruleset detail** (`gh api repos/D4id4los/taskboard/rulesets/24679930`,
  measured; fact 21's ruleset): `enforcement: "active"`, `target:
  "branch"`, `conditions: {ref_name: {include: ["~DEFAULT_BRANCH"],
  exclude: []}}`, `rules: [{type: "required_status_checks",
  parameters: {do_not_enforce_on_create, strict_required_status_checks_policy:
  true, required_status_checks: [{context, integration_id}, …]}}]`. The
  measured contexts: `Code Quality & Linting`, `Security & License
  Audit`, `Test Execution`, `Code Coverage`, `MSRV Check`. Rule types
  present: `deletion`, `non_fast_forward`, `pull_request`,
  `required_status_checks`.
- **F-P9 — the flaky case** (`tests/scripts/pr-watch-test.sh` case 1,
  #1966) is a known CI-only observation. The file is **byte-unchanged**
  by this chunk (dispatch §6 acceptance; stage-3 trap (h)).

Chunk-1/2 seams this chunk builds on (all read in the worktree):
`runner.py` (`RunResult`/`FakeResult`/`FakeRunner` positional replay +
call recording), `errors.py` (`ExitCode` 0–5, `HarnessError`,
`Usage`/`Refused`/`Tooling`, `exit_code_for`), `clock.py`/`sleep.py`
(`Clock`, `Sleeper`), `logstore.py` (`EventKind` incl. `GATE_RUN` and
`REFUSAL`, `make_event(clock=…)`, `append`), `output.py` (`envelope`,
`render_json`, `error_document`, `redact`), `config.py`
(`REPOSITORY_SLUG`, `harness_home(env)`, `main_checkout(runner)`),
`gh/client.py` (`GhClient.call/call_json/call_ok`, `GhPolicy`,
`_retry` with the classifier protocol, `log_refusal`), `gh/pulls.py`
(`pull_get`, `pull_checks` — unused by chunk 5 but the field-set
reference), `cli.py` (`Seams`, `VerbSpec`/`FlagSpec`/`PositionalSpec`,
`_Parser.error` → exit 4, `main`), `gh/__init__.py`
(`WRITE_ARGV_BUILDERS` registry). Tests: `conftest.py`
(`fake_runner`, `fake_clock`, `sleeper_recorder`), `fixtures/gh_json.py`
(canned wire builders), `fixtures/capturing.py`, the smoke gating idiom
(`tests/smoke/test_live_gh.py`).

## 2. Scope and non-goals

Covers (dispatch §6 items 1–6): `pr/watch.py` (status parser, status/
wait/rebase wrappers, the per-exit outcome types), `pr/open.py`, 
`pr/bundle.py`, `pr/merge_watch.py`, `pr/merge.py`, the seven verbs'
CLI wiring, `templates/pr/body.md`, `gh/rulesets.py` (the ruleset read
`merge` needs), the `HARNESS_SMOKE=1` live `pr status` read.

Non-goals (dispatch §6, verbatim constraints): no re-derivation of a
check state — the script's `--json` document is the only check-state
source, and a fact it does not offer is `backlog:` #2416, never a local
re-derivation; no merge other than through `pr merge`'s guards (never
`--admin`, never `--auto`, never past a failing or pending check); no
issue writes (at-merge closures are chunk 8's); no fix of #1966; **no
edit to `scripts/pr-watch.sh`**. Also out: the stacked-PR rebase dance
(`git rebase-stack`, chunk 10), the fixup loop and the `watching` state
(chunk 8), the `--no-merge` staging (chunk 8), any change to
`gh/pulls.py` (its `Pull` row stays byte-stable; see D7), the coverage
trio and `cargo mutants` (never, per AGENTS §10).

## 3. Architecture — module layout and extensions

```
harness/src/harness/
├── pr/
│   ├── __init__.py        (empty package marker)
│   ├── watch.py           script-path constants, PrStatus parser, status/wait/rebase
│   ├── open.py            push-then-create with existing-PR detection; render_pr_body
│   ├── bundle.py          FailureBundle; run/job link extraction; truncation; redaction
│   ├── merge_watch.py     MergePoll read + the poll loop (Sleeper/Clock)
│   └── merge.py           the guard list, merge_argv, the merge verb
├── gh/rulesets.py         required_contexts(client) over the two gh api reads
├── templates/pr/body.md   the PR body house layout
├── config.py              + script_path(runner, name) (3 lines)
├── gh/client.py           + call_raw(argv, *, write, classifier=None) (public un-parsed carrier)
└── cli.py                 + VERBS_PR (seven VerbSpec rows)
harness/tests/
├── fixtures/pr_watch_json.py   canned --json document builders (the script's wire)
├── fixtures/clocks.py          AdvancingClock (deterministic per-call step)
├── test_pr_watch.py  test_pr_open.py  test_pr_bundle.py  test_pr_merge_watch.py
├── test_gh_rulesets.py  test_pr_merge.py  test_cli_pr.py
└── smoke/test_live_pr.py
```

Module law (design §4) holds: `cli.py` never imports a subprocess (the
existing AST scan pins it); the `pr/` modules never run a process
directly — everything rides the injected `SubprocessRunner` (the script
child) or `GhClient` (gh children); `runner.py` never learns what
pr-watch is; the project seam stays `config.py`.

## 4. Decisions (each settles one open question; none silent)

**D1 — the script is called, never ported; its invocation shape.**
Every pr-watch.sh child runs through the injected runner as
`["bash", str(script_path), <subcommand>, …]` — `bash` explicitly, so
the committed exec bit is irrelevant and the fixture-test idiom
(`bash "$script"`) is mirrored. The script path resolves through
`config.script_path(runner, "pr-watch.sh")` =
`main_checkout(runner) / "scripts" / name` — the copy of **the checkout
the runner sits in** (a worktree's copy is the same commit, D1's
version-lock rationale; the script cds into the worktree itself for
`rebase`, `scripts/pr-watch.sh:311`).

**D2 — the status parser is pure over the document, typed, loud on
identity drift.** `parse_status_document(raw: bytes) -> PrStatus` in
`pr/watch.py` (json.loads; malformed → `Transport`). `PrStatus` frozen
dataclass: `pr: int` (parsed from the document's **string** field,
F-P2; non-digits → `Transport`), `state: str`, `merge_state_status: str`,
`behind: bool`, `head_ref_name: str`, `base_ref_name: str`,
`head_ref_oid: str`, `counts: StatusCounts(pass, fail, pending, skip)`
(required ints, bool excluded), `checks: tuple[CheckRow, …]`
(`CheckRow(name, check_class, duration_seconds: int | None,
url: str | None)` — class/name required, duration/url lenient),
`failed_excerpts: tuple[FailedExcerpt, …]` (`name` + `excerpt`
required). Identity fields (`state`, `mergeStateStatus`, `behind`,
`headRefName`, `baseRefName`, `headRefOid`, `counts`, `checks`,
`failedExcerpts`) raise `Transport` on absence/type drift — the D2.15
loud-wire-drift law applied to the script's wire.

**D3 — `pr status` exit mapping: the script's contract, one test per
code.** `pr_status(runner, script_path, pr, *, store, clock) ->
StatusResult(status: PrStatus, exit_code: int)`:
child returncode 0/1/2/3 → parse the document, exit code passes through
as-is; 4 → `Usage` raised (no parse — a usage child's stdout is empty);
anything else → `Tooling` (exit 5). This is design §10's "0/1/2/3 as
is; 4 → 4; 5 → 5". The CLI's `VerbOutput.exit_code` carries the mapped
code (0/1/2/3); 4/5 surface as typed errors through `_emit_error`.

**D4 — `pr wait` = the child waits (P3), plus one typed read after; the
outcome table.** `pr_wait(runner, script_path, pr, *, timeout_minutes,
interval_seconds, store, clock) -> WaitOutcome`. The harness never
re-implements the poll loop: the child
`["bash", path, "wait", str(pr), "--timeout", str(minutes), "--interval",
str(seconds)]` blocks (design §10: "as a child the harness simply waits
for"). After the child completes, ONE
`pr-watch.sh status <pr> --json` child runs and its document feeds the
outcome — the wait child's stdout is human progress text (F-P3) and is
never parsed, while the typed payload needs rows; this is the same
document contract, not a re-derivation. Defaults
`WAIT_TIMEOUT_MINUTES = 90`, `WAIT_INTERVAL_SECONDS = 30` (the script's
own, F-P3) passed through explicitly in the argv. The outcome union
(design §10's five names):

| child exit | document state | typed outcome | verb exit |
|---|---|---|---|
| 0 | `OPEN` | `Green()` | 0 |
| 0 | `MERGED` | `Green()` | 0 |
| 0 | `CLOSED` | `PrClosed()` | 0 |
| 1 | — | `Failing(checks=tuple[FailedExcerpt, …])` | 1 |
| 2 | `MERGED` | `Green()` (the read is fresher than the child's timeout) | 0 |
| 2 | `CLOSED` | `PrClosed()` | 0 |
| 2 | else | `PendingTimeout()` | 2 |
| 3 | — | `BehindOrDirty(merge_state=str)` | 3 |
| 4 | — | `Usage` raised | 4 |
| other | — | `Tooling` raised | 5 |

All outcome dataclasses are frozen and carry exactly the fields shown;
`Failing`'s rows come from the document's `failedExcerpts`.

**D5 — `pr rebase` outcomes.** `pr_rebase(runner, script_path, pr,
worktree, *, branch, store, clock) -> Rebased | error`; child argv
`["bash", path, "rebase", str(pr), str(worktree)]` + `["--branch",
branch]` when given. exit 0 → `Rebased()`; exit 5 → `RebaseConflict`
(typed `HarnessError`, `exit_code = TOOLING` — passthrough of the
script's 5; the variant name carries the semantics, the code the
script's contract); exit 4 → `Usage` (the script's dirty-tree/lineage
refusals exit 4, F-P1 — the harness does not re-derive which one;
alignment with the house contract filed as `backlog:` #2417); other →
`Tooling`. Logged before/after (D14).

**D6 — `pr open`: detect first, push with `-u` second, create third,
read back fourth.** `pr_open(client, runner, worktree, *, title,
body_path, draft) -> OpenOutcome`:

1. Branch read: `git -C <worktree> rev-parse --abbrev-ref HEAD`
   (nonzero → `Tooling`; the branch `main` → `Refused` — never push or
   open a PR against `main`, AGENTS §8's never-work-on-main as a guard).
2. Existing-PR detection: `gh pr list --repo D4id4los/taskboard --head
   <branch> --state open --json number,url` through
   `client.call_json` (the prompt's named seam). A non-empty row →
   `ExistingPr(number, url)` returned; **no push, no create** (the
   read is the idempotency mechanism; no marker line on PR bodies).
3. Push: `git -C <worktree> push -u origin <branch>` through the runner
   — **before** any create (the acceptance's ordering pin), logged
   before+after (D14).
4. Create through `client.call_ok`:
   `gh pr create --repo D4id4los/taskboard --base main --head <branch>
   --title <title> --body-file <path>` (`+ --draft`); the body rides a
   file, never argv.
5. Read back: the same `pr list --head` read returns
   `OpenedPr(number, url)` — no stdout text parsing of `gh pr create`'s
   human URL line (the stderr-never-parsed law's stdout analogue).

`OpenOutcome = ExistingPr | OpenedPr`, both frozen
`PrRef(number, url)`-shaped dataclasses. `pr_create_argv(branch, title,
body_path, draft)` and `pr_list_head_argv(branch)` are module-level
pure builders; `pr_create_argv` is pinned by unit test for the slug,
base, head and body-file elements (it does **not** join
`WRITE_ARGV_BUILDERS` — see D13).

**D7 — chunk 2 stays byte-stable.** The draft flag the merge guard
needs is not in the script's document (F-P2) and not in `Pull`'s field
set (`gh/pulls.py:25-28`); instead of extending `Pull` (which would
edit chunk-2 fixtures and expectations), `pr/merge.py` reads it with
its own builder `pr_draft_argv(number) = ["gh", "pr", "view",
str(number), "--repo", REPOSITORY_SLUG, "--json", "isDraft"]` via
`client.call_json`; `{"isDraft": …}` absent or non-bool → `Transport`
(gh always emits `isDraft` for a PR, F-P4/F-P5 — loud on drift). The
`isDraft`/`mergeCommit` gap in the script's document is filed as
`backlog:` #2416; when the script grows the fields, the extra reads
collapse without a harness-side change of contract.

**D8 — the body template's exact text.** `templates/pr/body.md`
(rendered by `render_pr_body(*, summary, closes_lines, evidence,
ux_line)` in `pr/open.py`, loader style of `gh/templates.py` — the
template dir gains `pr/` beside `gh/`, one loader habit, no duplicate):

```markdown
## Summary
{summary}

{closes_lines}

## Stage evidence
{evidence}

## UX surface
{ux_line}
```

`closes_lines` is the `Closes #N` line(s) the caller derives from the
chunk's issue (stage 3 passes `Closes #2387` and no other close
keyword — dispatch §1's stage-3 rules); `ux_line` defaults to the
module constant `NO_UX_DELTA_LINE = "No UX surface delta: developer
tooling, nothing a user of the app can see."` when not supplied
(every chunk of this dispatch is `no UX plan in origin`). `open`
itself takes `--body-file` verbatim and never re-renders —
`render_pr_body` is the library helper the orchestrator/stage-3 use to
*build* that file. No idempotency marker (D6's detection is the
mechanism).

**D9 — `pr bundle`: dataclass, reads, truncation, layout.**
`pr_bundle(client, runner, script_path, pr, *, run_id, home) ->
FailureBundle`, `FailureBundle(pr, state, merge_state_status, behind,
base_sha, head_sha, diffstat: Diffstat(files_changed, additions,
deletions), commits: tuple[BundleCommit(oid, headline), …],
failed: tuple[FailedCheck, …], bundle_path: Path)` where
`FailedCheck(name, excerpt, run_id: str | None, job_id: str | None,
full_log_path: Path | None)`.

Reads: (1) the script `status <pr> --json` child (the document — the
bundle uses it whatever the child's exit; `failedExcerpts` drive the
log fetches); (2) `gh pr view <n> --repo <slug> --json
commits,changedFiles,additions,deletions,baseRefOid` (all fields exist,
F-P4) — `base_sha = baseRefOid`, `head_sha = headRefOid` (from the
document), the diffstat triple and commit rows come from here; the
design's `bundle <pr>` signature has no worktree argument, so git is
not consulted (gh is sanctioned — "wraps `scripts/pr-watch.sh` or
gh"). (3) per FAIL row whose `url` matches
`/actions/runs/(\d+)/job/(\d+)` (the same run/job pair the script's
excerpt path extracts, `scripts/pr-watch.sh:129-151`): `gh run view
<run> --repo D4id4los/taskboard --job <job> --log-failed` through
`client.call_raw` (D12) → decoded text. A link without that shape
(e.g. SonarCloud) yields `run_id = job_id = full_log_path = None` —
excerpt only.

Truncation: `LOG_TAIL_LINES = 400`; the dossier carries
`text.splitlines()[-400:]` joined with newlines (exactly 400 when the
log is longer); the complete redacted log is written beside it.
Redaction: `output.redact()` runs on **every** written text (dossier
and full logs — dispatch §6: "the text is redacted").

Layout under the run directory (design §6's `runs/<run_id>/bundles/`):
`<home>/runs/<run_id>/bundles/bundle-<n>.md` with the full logs beside
it as `bundle-<n>-log-<idx>-<slug>.log` (`slug` = lowercase,
non-alphanumeric runs collapsed to `-`, clipped to 40 chars; `idx` =
the FAIL row's 1-based index). `run_id` defaults to `pr-<n>` when the
CLI `--run` flag is absent. Numbering is monotonic per run directory:
`n = 1 + len(glob("bundle-*.md"))`. The returned `FailureBundle`
references the dossier path and every full-log path.

**D10 — `watch-merge`: source, defaults, typed timeout.**
`pr_watch_merge(client, pr, *, interval_seconds, timeout_seconds,
sleeper, clock, store) -> MergeOutcome(merged: bool,
merge_commit_sha: str | None)`. The poll read is `gh pr view <n>
--repo <slug> --json state,mergeCommit` (`merge_state_argv(number)`,
`client.call_json`): the script's document has no `mergeCommit`
(F-P2/backlog #2416) and a PR's lifecycle state is not a check state —
the script contract remains the sole *check-state* source. Defaults:
`interval_seconds = 60` (design §10), `timeout_seconds = 600` (the
design leaves the default open; a rebase merge confirms within
seconds, 600 s covers API lag with margin). Loop: read → state
`MERGED` → `MergeOutcome(True, oid)`; `CLOSED` → `MergeOutcome(False,
None)`; otherwise if `clock.now() >= deadline` (computed once at
entry) → `WatchTimedOut(state)` (typed `HarnessError`,
`exit_code = PENDING`); otherwise `sleeper.sleep(interval_seconds)`.
No write call exists in the loop — pinned by test.

**D11 — the merge verb: snapshot, guard order, argv, refusal typing.**
`pr_merge(client, runner, script_path, pr, *, verified_sha, sleeper,
clock, store) -> MergeOutcome`. Snapshot (all reads before any guard):
the script `status <pr> --json` child (the document — merge evaluates
its own guards from the document's counts/fields, never from the
child's exit code), the draft read (D7), the ruleset contexts (below).
Guard list, **first match wins**, each evaluated against the one
snapshot immediately before the call (design §10):

| # | Guard (typed `HarnessError`, exit 3 unless noted) | Fires when |
|---|---|---|
| 0 | `PrNotOpen(state)` | document `state != "OPEN"` |
| 1 | `Draft()` | the draft read is true |
| 2 | `BaseNotMain(base)` | document `baseRefName != "main"` |
| 3 | `RequiredChecksUnknown()` | the ruleset read yields no contexts |
| 4 | `HeadDrifted(expected, actual)` | `verified_sha != document.headRefOid` |
| 5 | `ChecksFailing(checks)` | any FAIL row (names tuple payload) |
| 6 | `ChecksPending(pending, missing_required)` | any PENDING row, **or** a required context with no check row |
| 7 | `MergeStateNotClean(state)` | `mergeStateStatus != "CLEAN"` (BEHIND/DIRTY/BLOCKED/UNKNOWN/…) |

`PrNotOpen` is the recorded deviation (§7); `missing_required` inside
`ChecksPending` is the recorded fold (§7). `HeadDrifted`'s comparison
is exact string equality against the document's `headRefOid` — the
verified SHA is a plain `--verified-sha` string, no format validation
(a wrong-but-well-formed SHA and a malformed one both fail equality
into the safe `HeadDrifted`; the flag is required, missing → `Usage`).

The required contexts come from `gh/rulesets.py` (F-P7/F-P8):
`required_contexts(client) -> tuple[str, …]` — `gh api --include repos/
D4id4los/taskboard/rulesets` (list; select rows with `enforcement ==
"active"` and `target == "branch"` — `enforcement`, not the null
`state`, per F-P7), then `gh api --include repos/D4id4los/taskboard/
rulesets/<id>` per candidate; contexts are the **union** of
`rules[] | type == "required_status_checks" |
parameters.required_status_checks[].context` across qualifying rulesets.
Rationale: the repository has exactly one branch ruleset (F-P8, fact
21); the union across active branch rulesets is conservative — a check
required by *any* active branch ruleset must be green to merge, so the
verb can never merge past a requirement it did not check. No
`ref_name` conditions matching in v1 (recorded; the conditions shape
is measured and cited in the fixture for a future chunk to consume).
A ruleset read transport failure is the client's bounded-retry
`Transport` (exit 5), never a refusal; an empty union is
`RequiredChecksUnknown`.

The merge call: `merge_argv(number) = ["gh", "pr", "merge",
str(number), "--repo", REPOSITORY_SLUG, "--rebase"]` — exactly seven
elements (F-P6; design §10; operator ruling 2026-12-29). It is the
**only** argv builder in the package producing a merge, it joins
`WRITE_ARGV_BUILDERS` as `"pr_merge"` (the property test's pool already
supplies `number`), and it rides the new `client.call_raw` with the
merge classifier: returncode 0 → success; nonzero →
`MergeRefused(returncode)` (typed, exit 3, **never retried** — a
refusal is deterministic; the child's argv and returncode are already
in the attempt log, P5). On success the verb calls `pr_watch_merge`
(D10) to confirm `MERGED` and record the merge commit; a
`WatchTimedOut` from the confirmation propagates (exit 2 — the merge
was accepted, the confirmation timed out; the orchestrator re-enters
at `watching`, design §13). Every refusal logs one `refusal` event
through `client.log_refusal` (chunk-2's seam) with
`verb="pr_merge"`, `reason_kind = type(guard).__name__` and the typed
detail, **and produces zero merge argv** (the acceptance's per-refusal
pin).

**D12 — one new public client carrier.** `GhClient.call_raw(argv, *,
write, classifier: AttemptClassifier | None = None) -> RunResult`:
delegates to the existing `_retry` with the caller's classifier,
defaulting to the module's plain CLI classifier (`gh/client.py:163-168`
promoted to a module-level constant). Serves (a) `pr merge`'s
non-retryable refusal classifier (b) `pr bundle`'s text reads
(`--log-failed` output is text, not JSON — `call_json` would fail).
`call_ok`/`call_json`/`call` keep their signatures; chunk-2 tests are
untouched.

**D13 — the argv-builder registry grows by exactly one entry.**
`"pr_merge": merge_argv` joins `WRITE_ARGV_BUILDERS`
(`gh/__init__.py:27-42`) — its parameters fit the property pool's
`number` strategy, so the pinned-repository and no-repo-parameter
property tests gain the merge builder for free. `pr_create_argv` and
`pr_list_head_argv` do **not** join: their `branch`/`title`/`body_path`
parameters are outside the pool and extending the pool is churn out of
scope; their invariants (slug present, no repo parameter, body on a
file) are pinned by the `test_pr_open.py` unit tests named in §6.

**D14 — script children and git pushes are logged (P5).** Every
pr-watch.sh child logs one `gate.run` event **after** completion
(payload: the full argv, the subcommand, the returncode — the chunk-2
client's per-attempt precedent). The two *writing* invocations of this
chunk — `pr rebase`'s child (the script pushes with
`--force-with-lease`, `scripts/pr-watch.sh:349`) and `pr open`'s
`git push -u` — additionally log one `gate.run` event **before** the
child runs (payload: the full argv), so the intent survives a kill
mid-write (P5's before-and-after law). Read-only verbs (status/wait
document reads, the draft/ruleset/diffstat gh reads) are logged by the
client or by the after-event; nothing else is written.

**D15 — error documents gain a detail payload.** The refusals carry
structured payloads (`ChecksFailing(checks)`, `HeadDrifted(expected,
actual)`, …) that JSON consumers need;
`output.error_document` (`output.py:44-48`) emits only `{"kind": …}`
today. Extension: `HarnessError.detail(self) -> dict[str, object]`
returns `{}` by default (`errors.py`); `error_document` merges
`error.detail()` into the error object (`kind` plus the fields).
Chunk-1/2 tests are unaffected (the default detail is empty and the
JSON error shape gains a key only for errors that declare one). The
refusal variants override `detail()` with their typed fields.

**D16 — CLI surface spellings.** Schemas
`harness/pr/<verb>` (`status`, `wait`, `rebase`, `open`, `bundle`,
`watch-merge`, `merge`). Flags: `wait --timeout-minutes` (int, 90) /
`--interval-seconds` (int, 30) — explicit units beat the script's bare
`--timeout/--interval`; `watch-merge --interval-seconds` (60) /
`--timeout-seconds` (600); `merge --verified-sha` (required string);
`open --worktree --title --body-file [--draft]` (exactly the design's
signature); `bundle [--run]`; `rebase [--branch]`. Positionals: the PR
number everywhere (`int`); `rebase` takes `<pr> <worktree>`. Human
tables: `status` renders one row per check
(`class, check, seconds, url`); `wait`/`watch-merge` render the
outcome; `merge` renders the merge commit; `bundle` renders the failed
rows and the written paths.

**D17 — the live smoke tier.** `tests/smoke/test_live_pr.py`, gated by
`HARNESS_SMOKE` (the `test_live_gh.py` idiom) and by an open PR number
in `HARNESS_SMOKE_PR` (skip when unset): runs
`harness pr status <n> --json` against the real repository, asserts
envelope structure and exit ∈ {0,1,2,3} only — a read, never a verdict
(no green assertion; R6's law).

## 5. Typed surface summary

New typed errors (all `HarnessError` subclasses; exit codes from
`errors.py`): `pr.watch.Transport` reuse from `gh.client` for parser
drift; `pr.watch` raises `Usage`/`Tooling` per D3/D4/D5;
`pr.merge_watch.WatchTimedOut` (exit 2); `pr.merge.PrNotOpen`,
`Draft`, `BaseNotMain`, `RequiredChecksUnknown`, `HeadDrifted`,
`ChecksFailing`, `ChecksPending`, `MergeStateNotClean`,
`MergeRefused` (all exit 3; payloads per D11); `pr.watch.RebaseConflict`
(exit 5, D5). `pr.open` raises `Refused` (main branch) and
`Usage`/`Tooling`.

Exit-code map for the seven verbs: `status` 0/1/2/3 passthrough
(D3); `wait` 0/1/2/3 per D4's table; `rebase` 0, or 4/5 per D5;
`open` 0 (or 3 on the main-branch refusal); `bundle` 0 (a bundle of a
green PR is legal — the dossier of a green PR simply has an empty
`failed` tuple); `watch-merge` 0 on MERGED/CLOSED, 2 on timeout;
`merge` 0 on confirmed merge, 3 on any refusal, 2 on confirmation
timeout, 5 on transport.

## 6. Test plan (TDD)

Conventions (design §15, AGENTS §5): every test is a pure function
over the seams; typed assertions only (dataclass fields, variant
names, argv structure, exit codes, file structure — never message or
label text); no network, no sleeps, no wall-clock reads; the fake
`pr-watch.sh` is the recording runner scripted with canned documents
and exit codes (the real script never executes in the suite); the
recording `gh` fake is `FakeRunner`/`CapturingRunner` with
`fixtures/gh_json.py` builders. RED→GREEN: for each behaviour the
named test is written first and must fail for the expected reason
(an `ImportError`/`AttributeError` for a not-yet-existing symbol, or
the assertion the new behaviour flips), then the implementation lands;
a green-on-first-run test is investigated, never trusted. Tests under
`harness/tests/` only; `tests/scripts/*-test.sh` byte-unchanged.

**New fixtures.**
- `fixtures/pr_watch_json.py` — `status_document(*, pr="5", state=…,
  merge_state_status=…, behind=…, head_ref_name=…, base_ref_name=…,
  head_ref_oid=…, checks=(…), failed_excerpts=(…))` emitting the exact
  F-P2 shape (pr as a JSON string; counts derived from the check rows;
  `check_row`, `excerpt_row` helpers). One place breaks loudly if the
  script's document changes.
- `fixtures/clocks.py` — `AdvancingClock(instant, step)`: a `Clock`
  whose every `now()` returns the current instant then advances by
  `step` (deterministic, no wall clock; `FrozenClock` cannot express a
  deadline crossing).
- `gh_json.py` gains `pr_view_object(**fields)` (a single-object CLI
  read), `ruleset_list_json(*rows)`, `ruleset_detail_json(id, contexts)`
  reproducing F-P7/F-P8 exactly.

**The scripted-child helper** (the exit-mapping fixture, described as
the acceptance requires): in `test_pr_watch.py`,
`_script_child(runner, *, returncode, document=b"", stderr=b"")`
appends two `FakeResult`s — the `git rev-parse --show-toplevel` probe
(`stdout=b"/wt\n"`) and the `bash <script>` child with the given
canned stdout/returncode — so `pr_status` resolves the script path
through the same fake and every call in `runner.calls` is inspectable.

### 6.1 `test_pr_watch.py` — parser, exit mapping, wait, rebase

RED→GREEN order within the file: parser → six exit-mapping tests →
wait → rebase.

1. `test_status_parses_the_script_document` — canned document (2 FAIL
   + 1 PENDING + 2 PASS + 1 SKIP rows, one excerpt); asserts every
   `PrStatus` field, the counts, the `CheckRow`/`FailedExcerpt` tuples,
   and `pr == 5` from the string field. (D2)
2. `test_status_pr_string_field_parses_digits_only` — `pr: "x5"` →
   `Transport`. (D2)
3. `test_status_wire_drift_fails_loud` — document without
   `headRefOid` → `Transport`. (D2)
4. `test_status_exit_0_maps_ok` — child 0, all-green document →
   `StatusResult(exit_code=0)`. (D3)
5. `test_status_exit_1_maps_red` — child 1, failing document →
   `exit_code=1`, `counts.fail == 1`. (D3)
6. `test_status_exit_2_maps_pending` — child 2, pending document →
   `exit_code=2`. (D3)
7. `test_status_exit_3_maps_behind` — child 3, `behind=true` →
   `exit_code=3`. (D3)
8. `test_status_exit_4_maps_usage` — child 4, empty stdout → `Usage`
   raised, no parse attempted. (D3)
9. `test_status_exit_5_maps_tooling` — child 5 (a code the script
   never emits for status) → `Tooling` raised. (D3)
10. `test_wait_child_argv_carries_defaults_and_overrides` — defaults
    90/30 appear in the child argv; explicit values ride through. (D4)
11. `test_wait_green_on_child_exit_0_open` — child 0 + read-back OPEN
    all-green → `Green`. (D4)
12. `test_wait_pr_closed_on_child_exit_0_closed` — child 0 + read-back
    CLOSED → `PrClosed`. (D4)
13. `test_wait_failing_on_child_exit_1` — child 1 → `Failing` with the
    document's excerpt rows. (D4)
14. `test_wait_behind_or_dirty_on_child_exit_3` — child 3 →
    `BehindOrDirty("BEHIND")`. (D4)
15. `test_wait_pending_timeout_on_child_exit_2` — child 2 + read-back
    OPEN → `PendingTimeout`. (D4)
16. `test_wait_exit_2_with_merged_readback_is_green` — child 2 +
    read-back MERGED → `Green` (the race resolution row). (D4)
17. `test_wait_usage_on_child_exit_4` — child 4 → `Usage`. (D4)
18. `test_rebase_rebased_on_child_exit_0` → `Rebased`. (D5)
19. `test_rebase_conflict_on_child_exit_5` → `RebaseConflict`, exit 5.
    (D5)
20. `test_rebase_usage_on_child_exit_4` → `Usage`. (D5)
21. `test_rebase_argv_script_worktree_and_branch` — child argv
    structure incl. `--branch` passthrough. (D5)
22. `test_status_child_logs_one_gate_run_event` — one `gate.run` event
    after the child with the argv and returncode. (D14)
23. `test_rebase_logs_before_and_after_events` — two `gate.run` events,
    the before-event carrying the argv. (D14)

### 6.2 `test_pr_open.py`

RED→GREEN order: branch guard → detection → push/create ordering →
argv pins → template.

24. `test_open_refuses_main_branch` — branch read returns `main` →
    `Refused`, zero further calls. (D6)
25. `test_open_branch_read_failure_is_tooling` — branch child nonzero →
    `Tooling`. (D6)
26. `test_open_returns_existing_pr_without_push_or_create` — detection
    row present → `ExistingPr(number, url)`; the call list contains no
    `push` and no `pr create` element. (D6)
27. `test_open_pushes_before_create` (the ordering fixture, described
    as the acceptance requires) — scripted: branch child
    (`stdout=b"feat/branch\n"`), detection read `[]`, push child 0,
    create child 0, final detection row; asserts the call indexes
    `branch < detection < push < create < read-back`, the push argv is
    `["git", "-C", <worktree>, "push", "-u", "origin", "feat/branch"]`,
    and the create element sits at a strictly later index than the
    push. (D6)
28. `test_open_create_argv_pinned_repository_base_head_body_draft` —
    slug, `--base main`, `--head <branch>`, `--title`, `--body-file`,
    and `--draft` only when flagged; the body token never appears in
    argv. (D6)
29. `test_open_returns_created_pr_from_final_read` → `OpenedPr`. (D6)
30. `test_render_pr_body_substitutes_every_field` — sentinel values
    for all four fields; every sentinel present in the output, no
    `{name}` placeholder left (mechanical substitution, not prose). (D8)

### 6.3 `test_pr_bundle.py`

RED→GREEN order: dossier → truncation → files/redaction → numbering →
link fallback → argv pin.

31. `test_bundle_builds_typed_dossier` — canned document (2 FAIL rows,
    one with an Actions link, one SonarCloud-style), diffstat read,
    one log fetch; asserts every `FailureBundle` field including
    `base_sha`/`head_sha`/diffstat/commits. (D9)
32. `test_bundle_truncates_to_last_400_lines` — a 500-line fake log;
    the dossier's log section carries exactly the last 400 lines and
    the full-log file carries 500. (D9)
33. `test_bundle_full_log_written_beside_the_md` — both files exist
    under the run dir and are referenced by the returned object. (D9)
34. `test_bundle_redacts_written_text` — a canned `ghp_…` token in the
    fake log appears in **neither** file (absence assertion). (D9)
35. `test_bundle_numbering_monotonic_per_run` — two bundles in one run
    dir → `bundle-1.md`, `bundle-2.md`. (D9)
36. `test_bundle_non_actions_link_skips_log_fetch` — the SonarCloud
    row yields `full_log_path is None`, and no `run view` argv was
    issued. (D9)
37. `test_bundle_log_fetch_argv_pinned` — `gh run view <run> --repo
    <slug> --job <job> --log-failed`. (D9)

### 6.4 `test_pr_merge_watch.py`

RED→GREEN order: terminal rows → the poll loop → timeout → no-write.

38. `test_watch_merge_returns_merged_with_sha` — first row
    `{state: MERGED, mergeCommit: {oid}}` → `MergeOutcome(True, oid)`,
    zero sleeps. (D10)
39. `test_watch_merge_returns_closed_without_sha` →
    `MergeOutcome(False, None)`. (D10)
40. `test_watch_merge_polls_until_terminal` — OPEN, OPEN, MERGED rows →
    three reads, `sleeper.requested == [60.0, 60.0]`. (D10)
41. `test_watch_merge_times_out` — `AdvancingClock(step=60s)`, timeout
    600 → after the tenth non-terminal read `WatchTimedOut` with the
    last observed state; sleeps recorded. (D10 + fixture)
42. `test_watch_merge_never_merges` — every recorded argv is a
    `pr view` read; no element equals `merge`; every logged event is
    `gh.read`. (D10)

### 6.5 `test_gh_rulesets.py`

RED→GREEN order: the happy union → filtering → empty → drift.

43. `test_required_contexts_from_active_branch_ruleset` — F-P8 canned
    detail → the five measured contexts, in wire order. (D11)
44. `test_ruleset_list_skips_non_active_or_non_branch` — rows with
    `enforcement: "disabled"` / `target: "push"` produce no detail
    read. (D11)
45. `test_no_qualifying_ruleset_yields_empty` — empty list → `()`.
    (D11)
46. `test_ruleset_wire_drift_is_transport` — a detail whose
    `parameters` is not an object → `Transport`. (D11)

### 6.6 `test_pr_merge.py`

RED→GREEN order: ruleset + draft reads → guards one by one → argv +
confirmation → refusal-by-gh → logging/detail.

47. `test_merge_happy_path_argv_exact` — all guards pass; asserts the
    merge child's argv **equals** `["gh", "pr", "merge", "5", "--repo",
    "D4id4los/taskboard", "--rebase"]` (the equality pins "never
    `--admin`, never `--auto`, never another method" — F-P6); then the
    watch-merge read → `MergeOutcome(True, oid)`. (D11)
48. `test_merge_confirms_through_watch_merge` — the confirmation read's
    fields are `state,mergeCommit`. (D11)
49. `test_refusal_pr_not_open` — document `state: MERGED` →
    `PrNotOpen`. (D11)
50. `test_refusal_draft` — draft read true → `Draft`. (D11)
51. `test_refusal_base_not_main` — `baseRefName: "develop"` →
    `BaseNotMain`. (D11)
52. `test_refusal_required_checks_unknown` — empty ruleset union →
    `RequiredChecksUnknown`. (D11)
53. `test_refusal_head_drifted` — `verified_sha` ≠ `headRefOid` →
    `HeadDrifted(expected=verified_sha, actual=headRefOid)`. (D11)
54. `test_refusal_checks_failing` — FAIL row → `ChecksFailing` carrying
    the failed names. (D11)
55. `test_refusal_checks_pending` — PENDING row, nothing missing →
    `ChecksPending(pending=(name,), missing_required=())`. (D11)
56. `test_refusal_missing_required_context_is_pending` — a ruleset
    context absent from the check rows → `ChecksPending` with
    `missing_required=(context,)`. (D11)
57. `test_refusal_merge_state_not_clean` — all rows green, `mss:
    BEHIND` → `MergeStateNotClean("BEHIND")`. (D11)
58. `test_each_refusal_produces_zero_merge_argv` — parametrized over
    the eight guard fixtures above: every one raises and
    `"pr merge" in element` is false for every recorded call (the
    acceptance's zero-merge-argv pin; also implies the guard list is
    evaluated before any call). (D11)
59. `test_guard_order_first_match_wins` — a snapshot failing several
    guards (draft + failing + behind) reports the lowest-ordered one
    (`Draft`). (D11)
60. `test_gh_refusal_after_guards_is_merge_refused_single_attempt` —
    merge child nonzero → `MergeRefused(returncode)`, exactly one
    attempt, zero sleeps (the never-retry pin). (D11 + D12)
61. `test_refusal_logs_one_refusal_event` — a guard refusal writes one
    `refusal` event with `verb="pr_merge"` and the variant kind. (D11)
62. `test_refusal_detail_rides_the_error_document` — `error_document`
    for `ChecksFailing` carries the checks list beside `kind`. (D15)
63. `test_verified_sha_flag_required` — empty/missing `--verified-sha`
    → `Usage`. (D11)
64. `test_merge_logs_gate_run_events_around_the_child` — before+after
    `gate.run` events for the merge child. (D14)

### 6.7 `test_cli_pr.py` (the routing layer — assertions on envelopes
and exit codes only; the behaviours live above)

RED→GREEN after all library behaviours are green (the wiring is
mechanical; each test rides the scripted runner).

65. `test_pr_status_envelope_and_exit_ride_through` — parametrized
    over child exits 0/1/2/3: `schema == "harness/pr/status"`, `v == 1`,
    the verb exit equals the child's code. (D16)
66. `test_pr_wait_envelope_outcome` — `schema == "harness/pr/wait"`,
    `outcome` key present. (D16)
67. `test_pr_merge_refusal_exit_3_document` — a scripted guard refusal
    through `main` → exit 3, `error.kind == "ChecksFailing"`, detail
    present. (D16 + D15)
68. `test_pr_open_envelope` — `OpenedPr` fields under
    `harness/pr/open`. (D16)
69. `test_pr_bundle_envelope_paths` — `bundle_path`/`full_log_path`
    under `harness/pr/bundle`. (D16)
70. `test_pr_watch_merge_envelope` — merged outcome under
    `harness/pr/watch-merge`. (D16)
71. `test_pr_rebase_conflict_exit_5` — child 5 → exit 5, error kind
    `RebaseConflict`. (D16 + D5)
72. `test_pr_merge_missing_verified_sha_is_usage` — exit 4. (D16)

### 6.8 Smoke (never CI)

73. `test_live_pr_status` — `tests/smoke/test_live_pr.py`; skips
    without `HARNESS_SMOKE` or `HARNESS_SMOKE_PR`; asserts envelope
    structure and exit ∈ {0,1,2,3}. (D17)

### 6.9 What must stay green (the not-broken list)

Every existing test under `harness/tests/` passes unchanged **except**
none — chunk 2's files are not edited (D7/D13/D15 keep the extensions
additive; the detail-merge in `error_document` adds a key only for
errors that declare `detail()`, and no chunk-1/2 error does). Every
`tests/scripts/*-test.sh` is byte-unchanged (F-P9). The pre-commit
ruff/mypy gates and the CI harness steps run as before.

## 7. Deviations from the design (recorded, none silent)

1. **`PrNotOpen` — an eighth guard before the seven** (D11). The
   design's seven refusals guard check-states and PR properties but
   not the PR's lifecycle state; a `MERGED`/`CLOSED` PR can otherwise
   satisfy all seven (checks green, `mergeStateStatus` CLEAN for a
   merged PR) and reach a doomed `gh pr merge` that fails as an
   untyped GitHub refusal. The dispatch acceptance ("each of the seven
   refusals has a test that pins zero merge argv") is unaffected — all
   seven keep their tests.
2. **`ChecksPending(pending, missing_required)`** (D11). A required
   context with no check row must refuse (GitHub blocks such a merge);
   folding it into the design's existing `ChecksPending` variant keeps
   the seven-name list intact while carrying both facts as typed
   fields.
3. **`wait` runs one typed status read after the child** (D4). The
   design says "as a child the harness simply waits for"; the outcome
   payloads (`Failing(checks)`, `PrClosed` vs `Green`) are not
   derivable from the child's human stdout (never parsed, F-P3) or
   exit code alone (exit 0 covers both green and closed). The read is
   the same document contract, not a re-derivation.
4. **`RebaseConflict.exit_code = 5`** (D5). The design names the
   variant without an exit code; passthrough of the script's
   `EX_CONFLICT` keeps the script's contract unmapped (renumbering to
   3 would rewrite the script's exit semantics; the alignment question
   is #2417).

Everything else in §4 is a decision inside the design's stated bounds
(gh reads for non-check-state facts are sanctioned by §10's "wraps
`scripts/pr-watch.sh` or gh"; the D12/D15 extensions are additive and
sanctioned by dispatch §6's "extends chunks 1 and 2").

## 8. Risks and mitigations

- **#2415's false green reaches `pr wait`** — the script's `wait` can
  exit 0 before any check has registered after a push; the wrapper
  inherits it (exit 0 + zero checks + OPEN → `Green`). Passthrough is
  the law (wrap, never port); `pr merge` is immune (the
  missing-required-context refusal, D11); the fix belongs to the
  script (#2415, commented with the harness-side implications).
- **The ruleset wire is pinned by fixtures, not by the suite** — the
  fixture builders reproduce F-P7/F-P8 measured 2026-12-30; a GitHub
  wire change surfaces as `Transport` (loud) at merge time, not as a
  wrong merge. The five contexts are never hard-coded (design §10).
- **Guard TOCTOU** — the snapshot (script + draft + ruleset reads) and
  the merge call are separate children; a drift between them is caught
  by GitHub's own strict up-to-date policy surfacing as
  `MergeRefused`, and by `HeadDrifted` on the orchestrator's re-entry.
  The design accepts this ("each evaluated immediately before the
  call").
- **`bundle` writes under `harness_home`** — the redactor runs before
  every write (D9); the spill/logstore 4 KiB rule does not apply
  (bundles are deliverables, not log payloads).
- **The merge confirmation can time out after an accepted merge** —
  typed `WatchTimedOut` (exit 2), the fact recorded in the log; chunk
  8's `dispatch resume` re-enters at `watching` (design §13).

## 9. Out-of-scope work → backlog (filed during planning)

- **#2416** — `pr-watch.sh` `--json` document lacks `isDraft` and
  `mergeCommit` (plus the string-typed `pr` quirk): the harness merge/
  watch verbs spend one extra gh read each (D7, D10). `backlog`, dx,
  p3, effort:low, scope:existing.
- **#2417** — `pr-watch.sh` rebase refusals exit 4 where the house
  contract puts precondition refusals at 3 (D5). `backlog`, dx, p3,
  effort:low, scope:existing.
- **#2415 (existing, commented)** — the script's false green in the
  seconds after a push; `pr wait` inherits it, `pr merge` is immune.

## 10. Hand-off notes

**Stage 2** (dispatch §6 prompt 5.2 is binding verbatim): implement in
the §6 RED→GREEN order — status parser/exit mapping → `wait` →
`rebase` → `open` (+ template) → `bundle` → `merge_watch` →
`gh/rulesets.py` → `merge` → CLI wiring → smoke. Commit after each
behaviour goes green (`<type>(harness): <short-desc> (#2387)` + body,
every commit standalone; rebase-merge hygiene). Never stage a
Rust-relevant path; never stage `tests/scripts/pr-watch-test.sh`
(prompt 5.2 step 6). The harness gates from `harness/`: `uv run ruff
check .`, `uv run ruff format --check .`, `uv run mypy .`,
`uv run pytest .` — foreground is fine; quote every command with its
exit code. No push, no PR, no merge.

**Stage 3** (dispatch §6 prompt 5.3 is binding verbatim): its
functional-focus list (a)–(i) is this plan's acceptance surface; the
specific traps to re-verify by reading are: exactly one merge argv
builder (D11; grep `src/harness` for `merge`, `--merge`, `--auto`,
`--admin`), every force flag in the package is
`--force-with-lease` (chunk 5 introduces **no** force flag of its own —
the script's lease push is the only force on the path,
`scripts/pr-watch.sh:349`), the exit mapping one-test-per-code,
no second check-state derivation in `src/harness/pr` (the draft/
mergeCommit/ruleset reads are PR-property and repo-config reads, not
check states — D7/D10/D11 are the recorded boundary), the
byte-unchanged script pair (F-P9), and `git diff origin/main...HEAD
--stat -- scripts/pr-watch.sh tests/scripts/pr-watch-test.sh` empty.

**Design §20 retirement note (chunk 5's row):** this chunk's `pr wait`
and `bundle` retire "`gh pr checks --watch` as a manual dispatcher
duty" — the mechanism replaces the prose; the dispatcher's merge
ownership itself retires with chunk 8's orchestrator states.
