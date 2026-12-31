# [Plan] Chunk 13 — transport tolerance: a network failure parks a run, never kills it

- **Date**: 2026-12-31
- **Issue**: #2465 (a transient GitHub/network failure ends an unattended
  run irrecoverably); operator instruction of 2026-12-31 ("the hole you
  found in our harness's handling of network errors deserves to be fixed
  before we try for another run").
- **Branch**: `fix/harness-transport-tolerance` (worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-harness-transport-tolerance`,
  base `origin/main` = `130dca72b`).
- **Kind**: implementation chunk (bash script + Python harness code + law
  edits; no Rust-relevant path; no UX surface delta — developer tooling,
  `NO_UX_DELTA_LINE` applies).
- **Normative origins**: the design plan
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` §6 (the
  event kinds), §7 (D2.3 classification, D2.4 retry), §10 (`pr merge`
  and the guarded merge, `watch-merge`), §13 (the walk, reconciliation,
  resume), §14/§17 (the agent-facing surface, Q5/A1); issue #2465 (the
  measured facts and the five acceptance holds); `docs/agent_dispatch.org`
  §3 (stage-exit verification) and §4 (resume over redo); #2460's crash
  guard as landed in #2464; #2417 (the script's exit-code contract
  neighbour); the chunk-12 plan
  `.artifacts/plans/2026-12-31-harness-orchestrator-ships-plan.md` (the
  walk's ship/crash-guard/resume semantics this chunk extends) and the
  cutover plan
  `dx/harness-cutover:.artifacts/plans/2026-12-31-harness-cutover-plan.md`
  (D7's filing step sits in the same run path — §7); AGENTS.md §7, §8,
  §10.
- **Status**: READY — planning stage's deliverable; stage 2 implements
  exactly §4–§6; stage 3 reviews against §3's decisions and §7's
  invariants.

## 1. Measured facts (read on this tree, `origin/main` = `130dca72b`; do not re-derive)

1. **The script's exit contract** (`scripts/pr-watch.sh:46`):
   `EX_OK=0 EX_FAIL=1 EX_PENDING=2 EX_BEHIND=3 EX_USAGE=4 EX_CONFLICT=5`;
   the header (:18-24) calls 4 "usage or lookup error" — one code for two
   different facts. `fetch_state` (:99-107) is ONE `gh pr view`; any
   failure `die`s → exit 4 (:101-103); a failed `gh pr checks` degrades
   to `[]` (:104-106). `cmd_wait` (:238-284) calls `fetch_state` at
   :253 under `set -euo pipefail` (:40): one failed poll ends the wait
   with exit 4 — there is no deadline-independent absorption; the
   deadline exit is `EX_PENDING` (:277-281). `cmd_rebase` (:286-352):
   `git fetch origin` at :329 and `git push --force-with-lease` at :349
   run bare under `set -e` — a network failure propagates git's exit
   (128). Its precondition refusals (:312-320) exit 4 (#2417's subject).
   The script already sleeps (`sleep "$interval"`, :282) and reads the
   wall clock (`date +%s`, :251) — the bash child keeps its own idiom;
   the harness package's injected-clock/sleeper law binds the package,
   not the child.
2. **The harness wrappers** (`harness/src/harness/pr/watch.py`):
   `pr_status` (:288-306) maps the script's 4 → `Usage` (:302-303) and
   any other non-status code → `Tooling` (:304-305) — a lookup failure
   is typed as a programming error. `pr_wait` (:344-387) maps the
   wait child's 4 → `Usage` (:368-369), then performs ONE follow-up
   `status --json` read (:372-374) whose return code is never checked —
   an empty stdout fails JSON parsing → `Transport` (:375;
   `parse_status_document` :233-236): the right class, by accident.
   `pr_rebase` (:409-436) maps 4 → `Usage` (:434-435), 5 →
   `RebaseConflict` (:432-433), anything else → `Tooling` (:436) — a
   lookup failure (exit 4) and git's 128 land in the same two buckets.
   None of the three takes a `Sleeper`; none retries.
3. **The guarded merge** (`harness/src/harness/pr/merge.py`):
   `pr_merge` (:226-262) opens with the same un-retried, unchecked
   status child (:239-242 — an empty stdout parses → `Transport`), then
   the draft and ruleset reads (client-carried, retried), then the merge
   child through `client.call_raw(…, classifier=CLASSIFY_MERGE)` (:253).
   `_classify_merge` (:173-181) types ANY nonzero exit as
   `MergeRefused` — "a refusal is deterministic, so it is never
   retried" — so a network timeout on the merge call is typed as a
   verdict. The confirmation is `pr_watch_merge`
   (`harness/src/harness/pr/merge_watch.py:72-95`; constants :23-24:
   60 s interval, 600 s window), whose reads ride `client.call_json`
   (retried per attempt by `GhPolicy`).
4. **The client's precedent is right** (`harness/src/harness/gh/client.py`):
   `GhPolicy` (:65-73; 5 attempts, 2 s base, exponential), `_retry`
   (:286-312) sleeps `base * 2**(attempt-1)` through the injected
   `Sleeper` (:309-310) and raises the typed `Transport("retries
   exhausted …")` at exhaustion (:312); `Transport`/5xx retryable, rate
   limit and other 4xx typed and never retried (:188-191). The stderr
   is never parsed by anything in the package (module docstring :1-9,
   design §7 D2.3).
5. **The un-retried script children elsewhere**: `pr_bundle`'s status
   child never checks the return code either
   (`harness/src/harness/pr/bundle.py:167-170` — same Transport-by-
   accident); `push_branch` (`harness/src/harness/pr/open.py:152-174`)
   and `pr_open`'s ship push (:210-217) raise `Tooling("git push
   failed")` on any nonzero push (:173-174, :216-217); `pr_open`'s
   read-back raises `Transport` when the created PR does not appear
   (:221-223). `push_mode_of` (:133-149) reads the remote-tracking ref
   and its ancestry from the local repository.
6. **`verify_pr_facts` absorbs Transport as a verdict**
   (`harness/src/harness/dispatch/verify.py:224-250`): a `Transport`
   from `pull_get` becomes the `PR_MISSING` finding (:240-244), which
   fails the ship as `verify:PR_MISSING` — a transport failure typed as
   a verification verdict. (`pull_get` cannot distinguish a missing PR
   from a broken read: both exit nonzero — the package's own note at
   `harness/src/harness/gh/pulls.py:124-126`.)
7. **The walk's failure paths** (`harness/src/harness/dispatch/orchestrator.py`):
   `_ship` (:579-616) catches `HarnessError` from the open steps →
   `_fail("ship:<Type>")` (:589-592); `verify_pr_facts` findings →
   `_fail("verify:…")` (:594-600). `_watch_event` (:738-754) raises
   whatever `pr_wait` raises. `_fixup_task` (:757-766) reads
   `pr_status`. `_fixup_round` (:769-837) increments the attempt
   (:803) before its push, whose failure is `_fail("fixup:<Type>")`
   (:817-828). `_merge` (:857-926): `except HarnessError →
   _fail(f"merge_refused:{_last_guard_name(seams)}")` (:914-915) — a
   Transport from the snapshot read or from the confirmation lands
   there; a rebase failure → `rebase_failed` (:906-907);
   `WatchTimedOut` → re-enter watching (:911-912). `_finish_flow`
   (:941-984) sits behind `_finish_guarded` (:1229-1237): a blip after
   the merge is `crash:Transport` → FAILED. `_record_pr_facts`
   (:1181-1196) and `_pull_url` (:937-938) raise `Transport` unchecked.
   `_drive` (:1043-1178) has NO transport arm; the crash guard
   `_record_crash` (:1206-1214) records `failed` with
   `crash:<Type>` for any escaping `HarnessError` (#2460). The ADMITTED
   arm's `except HarnessError: return _outcome_of(…)` (:1057-1061) is
   the walk's one existing de-facto park (a milestone-read Transport
   today leaves the row at ADMITTED with verdict PENDING — no NOTE,
   no typed trail).
8. **The ledger** (`harness/src/harness/dispatch/ledger.py`): states
   and `TERMINAL_STATES = {DONE, FAILED, ABORTED}` (:152-180); the
   table holds 31 rows (:244-464) — no edge carries a transport
   concept; `force_state` (:986-1016) is the sanctioned reconciliation
   writer. `resume_run` (`orchestrator.py:1378-1438`) resumes a FAILED
   row only for `watch_timeout` and `admission_timeout` (:1388-1408);
   every other reason is `RunNotResumable`; a MERGING row reconciles
   through `pr_watch_merge`, never a re-issued merge argv
   (:1409-1428).
9. **The CLI mapping** (`harness/src/harness/cli.py`): the pr verbs are
   thin wrappers (:1655-1723, :1802-1821); `_dispatch_outcome_output`
   (:2026-2056) maps `Verdict.PENDING`/`PARKED` → exit 2, `FAILED` → 1
   (:2029-2035); `_outcome_of` (`orchestrator.py:258-276`) returns
   `PENDING` for every non-terminal, non-parked state. A typed
   `Transport` resolves to exit 5 through `errors.py:13-21` /
   `:90-96`.
10. **The fixture world** (`harness/tests/fixtures/`): `InterceptRunner`
    scripts children by argv[0] prefix and REFUSES an unscripted `gh`
    child with a raw AssertionError (`intercept.py:91-118`); the
    orchestrator world scripts `gh`/`bash`/`uv` children and runs real
    git (`dispatch_world.py:282-374` — `script_gh`, `script_bash`,
    `script_status`'s lazy documents, `script_watch_green/failing`,
    `script_merge_children`); `RecordingSleeper` records requested
    sleeps (`conftest.py:33-37`); the client retry is pinned at
    `tests/test_gh_client.py:148-203` (the backoff schedule asserted
    against the recorder). `pr-watch.sh`'s own fixture test
    (`tests/scripts/pr-watch-test.sh`) fakes gh with canned JSON
    (:31-54) and runs real git (:186-207); CI runs it at
    `.github/workflows/ci.yml:282`.
11. **The event vocabulary** (`harness/src/harness/logstore.py`, design
    §6): NOTE is the verb-receipt kind; the walk's receipts use
    `{"verb": "dispatch.<name>", …}` payloads (`orchestrator.py:601-608`
    dispatch.ship, :683-690 dispatch.prewarm, :829-836 dispatch.fixup).
12. **The trial tail** (dispatcher-facts 3, verified against the ledger
    during planning): run `9788e1224a8e4be6b8ef3f40bfd3b53f` sits at
    `stage2_verified`, `compressed=1`, `error_reason NULL`, branch
    `docs/harness-usage-report` never pushed; it resumes through the
    chunk-12 ship arm (`orchestrator.py:1063-1074`) — the same arm this
    chunk makes park-able. Nothing in this chunk renames a state or
    adds a transition row.

## 2. What the chunk delivers (one paragraph)

Every GitHub/git touch point of the dispatch walk and of the by-hand
`pr` verbs gains a bounded, typed tolerance: `pr-watch.sh` retries its
own lookups and absorbs a failed poll inside `wait` (the deadline stays
the only exit), renumbers its lookup/transport failure to a distinct
exit 6, and retries `git fetch`/`git push` in `rebase`; the harness
wrappers retry a transport-classified script child through the injected
`Sleeper` and type the exhaustion as `Transport`; a nonzero `gh pr
merge` child is reconciled by reading the PR's lifecycle state (MERGED
→ confirmed, never re-issued; still OPEN → the guards re-evaluate fresh
so a deterministic refusal surfaces as its typed guard; the outcome
unknowable → `Transport`); an unknown-outcome push retries under git's
own idempotency and only ever parks on exhaustion. When every bound is
exhausted the walk does NOT fail the run: the arm parks — the row keeps
its state, one NOTE event records `dispatch.park`, the verdict is
`PENDING` (exit 2), and `dispatch resume` continues from fresh facts
with no ledger surgery and no new transition rows (the table stays 31
rows). The crash guard becomes transport-aware as the safety net for
touch points this chunk missed. The trial run
`9788e1224a8e4be6b8ef3f40bfd3b53f` stays resumable unchanged, and this
chunk lands before that resume and before cutover #2457.

## 3. Decisions (each with its recorded reason)

### D1 — `Transport` stays the class; the script's lookup failure gets its own exit code

The typed distinction "the transport failed: could-not-check, or the
outcome is unknown" remains exactly the existing `Transport`
(`errors.py:80-83` is the broader tooling bucket — `Transport` is the
subclass of could-not-check the client and the design already use; the
class is not widened). What changes is every producer's mapping:

- **`pr-watch.sh` gains `EX_LOOKUP=6`** ("could not read the PR's
  state — transport/lookup"), used ONLY by `fetch_state`'s failure
  path (the `die` at :101-103 becomes a `return 1`; the callers decide:
  `cmd_status` and `cmd_rebase`'s prelude exit 6, `cmd_wait` absorbs —
  D3). The header's contract (:18-24) gains the line `6 could not read
  the PR's state (lookup/transport)`. 4 becomes honestly "usage or
  precondition refusal" again.
  - *Why a distinct code and not wrapper-side classification*: the
    stderr is never parsed (design §7 D2.3), and exit 4 genuinely
    carries two facts today; splitting the FACT at the source is the
    only honest split. The wrappers construct their own argv, so a
    wrapper-bug exit 4 (usage) must stay distinguishable from the
    world's exit 6 (transport) — conflating them would mask wrapper
    bugs as weather.
  - *Boundary against #2417*: that issue proposes moving the rebase
    PRECONDITION refusals (:312-320) from 4 to 3 (the house contract's
    refused slot). This chunk does NOT renumber those — it only adds 6
    and narrows 4's meaning. The two changes compose (a later #2417 fix
    renumbers 4→3 rows without touching 6); cited on the issue, not
    fixed here.
  - *Rejected*: exit 5 — taken (rebase conflict). Exit 7+ — 6 is the
    next free code and reads as "beyond the status codes".
- **`pr_status` maps 6 → `Transport`, keeps 4 → `Usage`** (the tests at
  `test_pr_watch.py:194-199` pin 4 → Usage and stay green).
- **`pr_wait`'s follow-up read and `pr_merge`'s snapshot and
  `pr_bundle`'s read check the child's return code** (today unchecked:
  `watch.py:372-375`, `merge.py:239-242`, `bundle.py:167-170`): 6 →
  Transport path, 4 → `Usage` (a snapshot argv bug is a programming
  error, exactly as `pr_status` types it), other non-status codes →
  `Tooling` as today. This RETIRES the "Transport by accident" path —
  the class stops being an artefact of JSON-parse failure order.
- **`pr_rebase` maps 6 → `Transport`** (a failed fetch_state before the
  rebase is weather, not misuse); 5 → `RebaseConflict` and 4 → `Usage`
  unchanged.
- **`gh pr checks` failing inside `fetch_state`** (:104-106) STOPS
  degrading to `[]` on a persistent failure: after the internal retries
  (D3) a failed checks read is a failed lookup → exit 6. *Why*: the
  empty table is the false-green hazard — `cmd_wait`'s tally loop
  (:254-272) counts `pending == 0` from `[]` and would stop the wait
  GREEN off a failed read, the exact #2415 class through a second
  cause. A wait never confirms green off a failed read. (The
  zero-check-after-push window — #2415's original cause — stays that
  issue's; this chunk closes only the transport cause.)
- **`fail_excerpt`'s `gh run view`** (:138-141) stays lenient (a note
  instead of the excerpt): the excerpt is diagnostic garnish; the check
  state is authoritative and independently validated. Recorded, not a
  regression.

### D2 — A nonzero merge child is reconciled by reading, never blind-retried, never blind-failed

The dispatcher's recommendation is ADOPTED. `_classify_merge` keeps
classifying (the classifier type is the client's seam), but the merge
verb stops treating the classifier's verdict as terminal: after any
nonzero merge-child exit, `pr_merge` polls the PR's lifecycle state
through the client for a short confirmation window:

```
MERGE_CONFIRM_WINDOW_SECONDS    = 30   # the read-back window
MERGE_CONFIRM_INTERVAL_SECONDS  = 5
MERGE_REEVALUATION_LIMIT        = 1    # fresh guarded re-attempts
```

1. Read the lifecycle state (`gh pr view --json state,mergeCommit` —
   the `merge_state_argv` read `merge_watch.py:49-60` already carries
   it; each read rides `client.call_json`, i.e. `GhPolicy`'s internal
   5-attempt bound). A read that comes back `MERGED` → the merge
   LANDED: return `MergeOutcome(merged=True, …)` — never re-issued; one
   NOTE `dispatch.merge` outcome `confirmed_after_failure` records it
   (the read-back's `mergeCommit` may be null while GitHub lags — the
   finish flow's own confirmation re-read supplies the sha for the
   closure evidence, `orchestrator.py:947-954`, `:969-975`; recorded).
   `CLOSED` → the typed `PrNotOpen("CLOSED")` (deterministic: the merge
   did not land and the PR is gone).
2. Still `OPEN` → re-evaluate the guards through a fresh bounded
   attempt: a NEW snapshot + draft + contexts read and the unchanged
   guard list (`merge.py:198-223` — byte-identical guard order and
   argv). A guard refusal → the typed guard propagates (a deterministic
   refusal is never a park). Guards clean → re-issue the merge argv
   ONCE (at most `MERGE_REEVALUATION_LIMIT` re-issues, each preceded by
   a fresh green snapshot — never a blind retry), then the normal
   `pr_watch_merge` confirmation.
3. The second attempt fails too with the PR still OPEN and unchanged →
   `MergeRefused(<returncode>)`: the guards passed twice and GitHub
   still refused with the PR untouched — that is a real refusal, and
   "never retried" holds (bounded re-evaluation ≠ blind retry: every
   re-issue read first).
4. A read-back read whose `GhPolicy` bound is exhausted while the
   window is still open → sleep the interval through the `Sleeper`,
   poll again; the window exhausted with the outcome still unknown →
   `Transport("merge outcome unknown after N reads")` — the parkable
   class. The merge argv's fate is genuinely undecided; only the read
   (never the write) reconciles it.

*Why read-back and not stderr parsing*: D2.3's law (the stderr is never
parsed) and the fact that a timeout AFTER GitHub accepted the call is
indistinguishable from a refusal by any local artifact — only the PR's
state is the truth. *Rejected alternatives*: (i) type every nonzero
exit `Transport` — would blind-retry real refusals (violates §10's
"never retried" and the acceptance's "a real refusal stays a
refusal"); (ii) one global retry of the merge child through `_retry` —
same blindness, plus `call_raw`'s classifier seam exists precisely so
the merge is NOT auto-retried; (iii) park on every nonzero merge exit —
turns every deterministic refusal into a parked run and starves the
guard trail (`merge_refused:<guard>` error reasons, the refusal events)
that the walk's fixup logic consumes.

### D3 — Where the bounded retry lives (the touch-point table)

Four layers, smallest first; every bound recorded here:

1. **Inside the script**: `fetch_state` retries its `gh pr view` and
   `gh pr checks` reads — 3 attempts, 2 s then 4 s (plain `sleep`, the
   script's existing idiom), then exits 6. *Why in the script*: one
   place serves all four callers (`status`, `wait`, `rebase`, and the
   by-hand agents the script exists for) and absorbs sub-5-second
   blips where a harness-side retry would re-run a whole child.
   `cmd_wait` ABSORBS a lookup failure: print a progress line, honour
   the deadline (deadline crossed under persistent failure → the
   existing `EX_PENDING` timeout exit, :277-281 — the deadline stays
   the only exit for a persistently failing read), sleep the interval,
   poll again; a failed poll never ends the wait. `cmd_rebase` retries
   `git fetch` and `git push --force-with-lease` (3 attempts, same
   sleeps) and exits 6 on exhaustion — fetch is could-not-check; push
   is outcome-unknown (D5) and its caller reconciles by reading.
   `git rebase` itself stays un-retried (a conflicted rebase is
   deterministic → 5).
2. **The wrapper layer** (`harness/pr/watch.py`): a shared
   `script_child_retrying(runner, argv, *, subcommand, store, clock,
   sleeper, policy=None)` helper wraps `run_script_child`: the exit-6
   class retries `policy.max_attempts` times (default `GhPolicy()` —
   5 attempts, 2 s base, exponential) through the injected `Sleeper`,
   one `gate.run` event per attempt (the client's own
   `_log_attempt` law), exhaustion → `Transport`. `pr_status`,
   `pr_rebase`, `pr_wait`'s follow-up read, `pr_merge`'s snapshot and
   `pr_bundle`'s read route through it. The wait child ITSELF is not
   wrapper-retried — it is already a bounded retry loop whose only
   failure exit is the deadline (D3.1). *One shared policy type*
   (`GhPolicy` reused for its two retry fields), one default value;
   per-layer tuning stays an injected override. *Rejected*: a new
   `RetryPolicy` dataclass duplicating two fields; per-layer differing
   defaults (tuning sprawl, no need). The client reads
   (`call_json`/`call_ok`/`call_raw`) are ALREADY bounded by `GhPolicy`
   (:286-312) — unchanged. Worst-case arithmetic, recorded: one logical
   status read ≈ 5 wrapper attempts × (3 script attempts of two gh
   calls + ≤6 s) + wrapper backoff (2+4+8+16 s) ≈ 45–60 s bounded.
3. **The walk arms** park on exhaustion (D4) — the park is the walk's
   macro-retry surface, together with `dispatch resume`.
4. **The write layer** is governed by D5 (no blind retries; reads
   reconcile).

**Every GitHub/git touch point of the walk** (today's failure path →
this chunk's path → the state held when the bound is exhausted):

| # | Touch point (file:line) | Today | This chunk | Held at exhaustion |
|---|---|---|---|---|
| 1 | ship push `open.py:210-217`, `push_branch :152-174` | any nonzero → `Tooling` → `ship:`/`fixup:` FAILED | bounded retry (D5.2); 128 → `Transport`, else `Tooling` | parked at the verified state / `FIXUP_RUNNING` |
| 2 | ship create `call_ok` `open.py:219` | client-retried; exhaustion `Transport` → `ship:Transport` FAILED | unchanged retry; arm parks (D4) | parked at the verified state |
| 3 | ship detection + read-back `open.py:206,221` | client-retried; `Transport` → FAILED | arm parks | parked at the verified state |
| 4 | `verify_pr_facts` `verify.py:240-244` | `Transport` → `PR_MISSING` finding → FAILED | `Transport` propagates (D5.4); arm parks | parked at the verified state |
| 5 | `_record_pr_facts` `orchestrator.py:1189` | `Transport` → `crash:Transport` FAILED | park | parked at `PR_OPEN` |
| 6 | watch child `watch.py:344-371` | exit 4 → `Usage` → `crash:Usage` | script absorbs internally (D3.1); deadline → `PendingTimeout` (unchanged, resumable) | `watch_timeout` FAILED (resumable) — unchanged |
| 7 | watch follow-up read `watch.py:372-375` | unchecked rc → `Transport` by accident → `crash:Transport` | retried (D3.2); 4 → `Usage`, 6-retries → `Transport` | parked at `WATCHING` |
| 8 | conflict rebase `orchestrator.py:1110-1118` | git 128/lookup → `Tooling`/`Usage` → `rebase_failed` FAILED | script fetch/push retry + exit 6 (D3.1); wrapper retry (D3.2) | parked at `WATCHING` (`RebaseConflict` → fixup, unchanged) |
| 9 | merge-arm rebase `orchestrator.py:879-887` | same as 8 → `rebase_failed` | same as 8 | parked at `MERGING` |
| 10 | `_fixup_task` `orchestrator.py:761` | exit 4 → `Usage` → crash | retried; 6 → `Transport` | parked at `FIXUP_RUNNING` |
| 11 | `pr_bundle` children `bundle.py:167-170`, `:203` | unchecked rc / client-retried → crash | retried (D3.2) | parked at `FIXUP_RUNNING` |
| 12 | `_merge` snapshot `merge.py:239-242` | unchecked rc → `Transport` → `merge_refused:guard` FAILED (mis-typed) | retried; exhaustion → `Transport` | parked at `MERGING` (resume reconciles via `pr_watch_merge`, never re-issues — `orchestrator.py:1409-1428`) |
| 13 | merge child `merge.py:253` | any nonzero → `MergeRefused` → FAILED | read-back confirmation (D2) | `MergeRefused` (real refusal, FAILED) or parked at `MERGING` (outcome unknown) |
| 14 | merge confirmation `merge.py:255` | `Transport` → `merge_refused:guard` FAILED (mis-typed) | client-retried reads; exhaustion → `Transport` | parked at `MERGING` |
| 15 | finish `pr_watch_merge` `orchestrator.py:947-954` | `Transport` → `crash:Transport` FAILED | park | parked at `MERGED` (or `READY_FOR_MERGE`) |
| 16 | finish pulls + closures `orchestrator.py:968-975`, `closures.py:75-79` | `Transport` → crash (closures marker-idempotent on replay) | park | parked at `MERGED`; resume re-runs closures — zero writes replayed |
| 17 | milestone reads/writes `orchestrator.py:702-732` | `Transport` → ADMITTED arm's silent PENDING (:1057-1061) | park + NOTE (the precedent arm gains the typed trail) | parked at `ADMITTED` |
| 18 | outcome-rendering URL reads `_pull_url` at park/fail sites `orchestrator.py:1055,1136,958` | `Transport` would crash the outcome read | lenient: `Transport` → `pr_url=None` (a new `_pull_url_lenient`, used ONLY where the read feeds an outcome, never where it feeds the walk) | never affects the walk |
| 19 | resume MERGING reconciliation `orchestrator.py:1411-1418` | `Transport` → crash | park | stays `MERGING` |
| 20 | `--from` entry `pull_get` `orchestrator.py:1312` | client-retried; exhaustion escapes `run_dispatch` pre-guard | recorded non-goal (D9): the entry is a dispatcher hand ceremony, not an unattended run; the row is unchanged, exit 5 | unchanged (interactive) |

Not touch points (local, no transport): admission doctor/meminfo/gate
reads (`admission.py:104-162`), `create`/`prewarm`/`teardown` (local
git + runner), stage verification (`verify.py` — local git since chunk
12), agent spawn/exit, `run_package_gates` (local uv), lease handling.
`_ensure_milestone`'s writes are idempotent by title / absolute-set
(design §7), so a park-then-resume replays them safely.

### D4 — Parking on exhaustion: a transport failure never transitions the row

Adopted (the dispatcher's recommendation; no better mechanism found):

- A `Transport` raised inside a `_drive` arm is caught AT the arm, which
  returns the typed pending outcome: the row's state is UNCHANGED (no
  transition, no `force_state`, no ledger surgery), verdict `PENDING`
  (`_outcome_of`, `orchestrator.py:267-268` — exit 2 through
  `cli.py:2030-2035`, "neither green nor red"), and exactly one NOTE
  event is logged: `{"verb": "dispatch.park", "reason": "transport",
  "touch": <arm token>, "attempts": <n>}`. A module-level
  `_park_transport(seams, run_id, *, touch, attempts) -> DispatchOutcome`
  is the shared helper; each arm's `except Transport` is a one-line
  call naming its touch token (the digest's shared-helper rule — the
  token is the per-arm distinguisher; no byte-parallel exception blocks
  for SonarCloud to flag).
- **`dispatch resume` needs no new arm and the table stays 31 rows**:
  every non-terminal state is already re-entrant with no parked-state
  recognition at all — the parked row is just a run mid-walk:
  `STAGE3_VERIFIED`/compressed `STAGE2_VERIFIED` → `_ship` (idempotent
  through `ExistingPr` and `push_mode_of`), `PR_OPEN` →
  `_record_pr_facts`, `WATCHING` → the watch, `FIXUP_RUNNING` → the
  round, `READY_FOR_MERGE` → the merge, `MERGING` → the resume's
  `pr_watch_merge` reconciliation (never a re-issued merge argv),
  `MERGED` → `_finish_flow` (marker-idempotent closures), `FINISHING` →
  the teardown, `ADMITTED` → prepare. The resume report shows what any
  walk end shows: verdict `pending`, the row's state, exit 2.
  `dispatch status` shows the parked run as it shows any in-flight run
  (state, `error_reason` NULL) — **no schema or render change; the park
  trail is the NOTE event** (`harness log show --run`).
- **The crash guard becomes transport-aware** (the safety net for a
  touch point this chunk missed): `_drive_guarded`/`_finish_guarded`
  catch `Transport` BEFORE the generic `HarnessError` arm and PARK
  (NOTE with touch `"unguarded"`, return `_outcome_of(current row)`)
  instead of `_record_crash`. *Why this respects #2460's law* ("the
  ledger never disagrees with reality"): for a program fault the truth
  is "the run is broken here" → `failed`; for a transport failure the
  truth is "still at `<state>`, could not proceed" → the row's state
  IS the truth, and failing it would be the disagreement. The generic
  crash recording is byte-unchanged.
- **The `crash:Transport` boundary**: a FAILED row carrying
  `error_reason = "crash:Transport"` should not exist after this chunk
  (the guard parks first). A PRE-CHUNK row of that shape (or any other
  unlisted reason) is NOT auto-resumable — `resume_run` keeps raising
  `RunNotResumable` (`orchestrator.py:1407-1408`); the operator re-enters
  explicitly with `dispatch run --from <state>` for the late states.
  Recorded: no mass migration of old crash rows; they are inert.
- *Rejected alternatives*: (i) a new `PARKED_TRANSPORT` state + table
  rows — pure bookkeeping the row's own state already carries, plus a
  resume arm to consume it and two new table rows for zero information
  gain (and the 31-row table and every table test would churn);
  (ii) `error_reason = "transport"` on a FAILED row — a transport
  failure is not a failure of the run; failing it would contradict the
  acceptance ("the run parks resumably") and make the box's network
  weather land as red CI-like outcomes; (iii) retry-forever in the arm
  — unbounded, and the deadline-free analogue of the wait's law does
  not exist at walk level.

### D5 — Unknown-outcome writes: read before anything is retried

- **`gh pr merge`**: D2's read-back confirmation. No blind retry; no
  blind failure.
- **`git push` (ship and fixup)**: a re-issued push is NOT blind — git
  re-derives the remote state per attempt (a landed push re-runs as a
  no-op success "Everything up-to-date"; `--force-with-lease` re-reads
  the leased ref), so a bounded retry (the D3.2 helper's shape, 5
  attempts through the `Sleeper`) is guarded by git's own semantics.
  After exhaustion the exit code decides the class WITHOUT parsing
  stderr: **128 → `Transport`** (network/transport: the outcome is
  unknown — but a park reconciles: the resume recomputes
  `push_mode_of`, and a landed-but-unacknowledged push reads as a
  no-op), **any other nonzero → `Tooling`** (deterministic refusal —
  non-fast-forward and remote-rejected push exit 1; recorded reason:
  biasing the ambiguous code toward the parkable class is the
  conservative direction, and a park is always safe). *Verify-and-pin*:
  `push_mode_of` on a remote-tracking ref equal to HEAD returns
  `"push"` (existing test), and the plan adds the pin that a re-ship
  after a landed push runs the push child once more and succeeds (the
  no-op push) — C8/D5 pin.
- **`gh pr create`**: `pr_open`'s `ExistingPr` detection IS the
  reconciliation (`open.py:206-208`): a create that landed while its
  read-back transported parks the ship; the resume's re-ship finds the
  PR in the head listing and pushes/creates nothing. *Verify-and-pin*:
  the orchestrator test scripts create-ok + read-back-transport → park,
  then resume with the PR present → `ExistingPr`, zero second create
  (D-phase test).
- **`verify_pr_facts` stops absorbing `Transport`** (`verify.py:240-244`
  removed): the transport propagates (→ park at the verified state); a
  successful read that shows no PR for the branch cannot happen through
  `pull_get` (a missing PR exits nonzero — `pulls.py:124-126`), so the
  `PR_MISSING` finding survives ONLY for the `branch is None` path
  (:237-239). Chunk-12's `test_pr_facts_findings` row "a Transport read
  → `PR_MISSING`" is UPDATED to "a Transport read propagates
  `Transport`" — the assertion's strength MOVES to the orchestrator
  park test (the run is no longer failed): no test is weakened; the
  move is recorded here and must be recorded in the commit body (the
  AGENTS §5 law's move-not-weaken discipline, as chunk-12's B1 did).
  The missing-vs-transport conflation is recorded as accepted for this
  caller (the PR was just read back at the ship; missing ≈
  transport-lagged, and a park + re-verify reconciles) — filed as
  backlog (§8).

### D6 — The verbs by hand get the same bound; exhaustion keeps exit 5

`harness pr status`, `harness pr wait` and `harness pr merge` call the
same wrappers with `seams.sleeper`, so a blip is absorbed identically.
On exhaustion a verb has no row to park: the typed `Transport`
propagates to the CLI and resolves to exit 5 (`errors.py:90-96`) —
unchanged mapping, unchanged `--json` error document shape. The
dispatcher's own incident spells (`pr-watch.sh` invoked directly)
inherit the script-internal bound (D3.1) — a by-hand `scripts/pr-watch.sh
status` survives the same blip.

### D7 — The fixup attempt a park consumes (recorded, accepted)

`_fixup_round` increments `fixup_attempts` (:803) before the gates and
the push; a transport park from the push therefore consumes one of the
three attempts. ACCEPTED, recorded: the round DID spawn a fixer and
re-run the gates — counting it is honest, and decrementing on park
would be ledger surgery that makes the bound lie. A transport-blipping
box loses at most its three rounds and stays resumable at
`FIXUP_RUNNING` until `fixup_exhausted` (the pre-existing typed bound).
The reads before the increment (:777-802) park WITHOUT consuming an
attempt (the park happens before :803 runs). Pinned by the D-phase
test asserting `fixup_attempts == 1` on the parked row.

### D8 — Law edits (exact placement; phrased for both worlds)

1. **Design plan §7 (D2.4's paragraph)** gains, after the retry-policy
   sentence: "Chunk 13 (#2465, 2026-12-31): the bound extends past the
   client's own reads — `pr-watch.sh` retries its lookups internally
   (3 attempts) and its wrappers re-try a transport-classified child
   through the injected `Sleeper` under the same `GhPolicy` defaults;
   the script's lookup/transport failure is exit 6, a class the
   wrappers map to `Transport` (usage stays 4; #2417 records the
   precondition-refusal renumbering)."
2. **Design plan §13 (the loop/fixup/resume text)** gains one sentence
   after the fixup-loop paragraph: "A transport failure at any touch
   point never transitions the row: the arm parks with a
   `dispatch.park` NOTE (verdict pending, exit 2) and `dispatch resume`
   continues from fresh facts — a write's unknown outcome is always
   reconciled by reading first (#2465)."
3. **`docs/agent_dispatch.org` §4 (resume over redo)** gains: "A
   transport park (#2465, 2026-12-31): when the harness's GitHub/git
   touch points exhaust their bounded retries mid-walk, the run's row
   stays in its state and the verb ends pending (exit 2) with a
   `dispatch.park` NOTE — resuming it re-reads the world's facts and
   continues; no stage of the run is re-run, no ledger surgery is
   needed."
4. **No dispatch-plan template edit, no stage-digest edit** (recorded):
   no stage's contract changes — stages never call the walk's verbs or
   the script in the harness-dispatched world, and the interactive
   world's stage contract ("diagnose, fix, push, repeat") is
   unchanged by the harness's internal retry. The digests also sit at
   their size caps (planner 3,484/3,584 B) — avoiding edits there is
   its own mercy.
5. **No harness-read skill edit** (recorded): `harness pr status`'s
   document and exit codes are unchanged (retries are internal);
   `dispatch status` is not a skill verb.

### D9 — Non-goals, explicit

- The merge guards' argv and guard list stay byte-unchanged (five
  required checks via the ruleset read, `mergeStateStatus CLEAN`, the
  verified head, never `--admin`/`--auto`/another method —
  `merge.py:159-163`, `:198-223`): D2 re-evaluates them FRESH and
  unmodified.
- No retry of a real refusal (D2.3); no retry of a 4xx or rate limit
  (design §7 — the client's `_is_retryable` is untouched).
- The cutover's deny list (`enforce.py`): untouched — the harness's own
  children are the dispatcher's sanctioned channel, unchanged by this
  chunk.
- #2428 (the CLI's refusal detail rendering), #2415 (the zero-check
  false green's original cause), #2416 (the script-document field
  gaps), #2417 (the precondition-refusal renumbering), #2444,
  #2462 (the plan_path archive): cited, not fixed. None blocks a
  decision above; the only piece NEARLY needed — #2417's 4→3 — is
  explicitly replaced by D1's exit 6 for the lookup class.
- No port of `pr-watch.sh` behind the CLI (#2394's wave).
- No new transition-table rows (D4); no ledger schema change; no
  change to `_enter_from` semantics (the `--from` entry's own transport
  exposure is recorded as D3's row 20, a non-goal — it is a dispatcher
  hand ceremony, not an unattended walk).
- The wall-clock deadline inside the bash script (`date +%s`, :251)
  stays: the script is a child process with its own idiom (fact 1);
  the package's injected-clock law binds the package, and the walk's
  deadlines (the watch child's, the confirm window's) run through the
  injected `Clock` (`merge_watch.py:83`, `watch.py`'s child contract).

### D10 — The fake world's integrity is a suite property, not a check

The suite must keep passing with an unauthenticated gh and with no
network. Decision: a session-scoped autouse fixture in
`harness/tests/conftest.py` installs a Python audit hook that RECORDS
every `socket.*`/`connect` event and asserts ZERO at session teardown
(a recording hook, not a raising one — a raising hook can be swallowed
by a broad `except` in code under test; the teardown assert cannot).
Every `gh` child in the suite is already scripted (`intercept.py:109-117`
refuses the fall-through), the bash children are scripted, and the
script's own fixture test uses a fake `gh` — the property is already
true; this fixture makes it PERMANENTLY proven. The dispatcher's
verification (GH_CONFIG_DIR → an empty directory) stays the review's
external evidence; a test that reaches the real gh or the network is a
finding at review.

### As built (stage 2, recorded at review)

Three landed refinements this plan's letters above do not yet carry
(each pinned by its commit and its tests; read these WITH D1/D2, not
instead of them):

- **D1's checks-read rule, refined by F1 (commit 88b39dd57)**: gh
  2.102.0's `gh pr checks <n> --json` exits 1 with EMPTY stdout for a
  PR with NO check run yet (`populateStatusChecks` returns before the
  JSON exporter). So a failed checks read is NOT simply "a failed
  lookup → exit 6": `fetch_state` disambiguates with ONE structured
  read (`gh pr view --json statusCheckRollup`, never stderr text) — an
  EMPTY rollup IS the zero-check table (return 0, the empty document);
  a non-empty rollup or a failed disambiguation read is the exit-6
  lookup. A zero-checks poll in `cmd_wait` is "not yet registered" and
  polls on to the deadline (the deliberate WAIT half of #2415; the
  STATUS half stays that issue's). A latent here-string phantom-row
  bug on the empty table was fixed en route.
- **D2's reconciliation settles first (T2, commit 9e3985eef)**:
  `_reconcile_failed_merge` sleeps ONE `MERGE_CONFIRM_INTERVAL_SECONDS`
  through the injected sleeper before its FIRST read-back — a merge
  that landed server-side while the client timed out may still read
  OPEN at t=0. Bounded: one interval, once; the window governs
  everything after (C5's recorded schedule and C8's sleeper assertion
  carry the settle).
- **E4's mechanism (commit 91e084da7)**: the generic merge arm binds
  the caught error and uses its own type name
  (`merge_refused:ChecksFailing`); `_last_guard_name` was REMOVED —
  the client's refusal events never mirror into the ledger's event
  table, so the ledger scan could only ever yield the generic
  fallback. The orphaned `last_refusal_kind` is filed as #2469
  (ledger.py stays zero-diff by D4's law).

## 4. TDD plan — behaviours, named tests, RED→GREEN

Rules in force (design §15; AGENTS §5 applied to Python): typed
assertions only (variants, exit codes, structure, argv, recorded
sleeps — never message text); no network (D10's fixture makes it a
suite property); no sleeps (the `RecordingSleeper` asserts the
schedule); one behaviour, one test, lowest layer; every `gh` child a
test causes is scripted; the script's rows run in
`tests/scripts/pr-watch-test.sh` whose fake `gh` gains a
failure-scripting file (`$FAKE_GH_DIR/fail_next` consumed per call:
exit 1 + empty stdout when present). Order of work = the phases below;
each phase's tests are written first and fail for the named reason,
then the module change lands in the SAME commit (a behaviour change and
the test that pins it share a commit — AGENTS §8 hygiene). No
intermediate commit is red: each phase's green suite includes all
prior phases.

### Phase A — the script (commit 1: `scripts/pr-watch.sh` + `tests/scripts/pr-watch-test.sh`)

Fake-gh extension: the `fail_next` marker (one shot per marker file
consumed; multiple markers queue). New rows, numbered after the
existing 19:

- **A1 (RED)** row 20 `status absorbs one lookup blip`: the view fails
  once then serves green → exit 0, PASS screen. Fails today (exit 4).
- **A2 (RED)** row 21 `status exits 6 on persistent lookup failure`:
  the view fails 3× (the whole internal bound) → exit 6 — and a
  usage-broken invocation still exits 4 (existing row 19 stays green:
  the boundary pin). Fails today (exit 4).
- **A3 (RED)** row 22 `wait absorbs failed polls`: the view fails on
  two polls then serves PENDING then GREEN (`--interval 1 --timeout
  5`) → exit 0, a progress line per failed poll, no exit 4. Fails
  today (the first failed poll exits 4).
- **A4 (RED)** row 23 `wait's deadline is the only exit under a
  persistent outage`: the view always fails, `--timeout 0` → exit 2
  (EX_PENDING), never 4/6. Fails today (exit 4 immediately).
- **A5 (RED)** row 24 `a failed checks read is never a green wait`: the
  view succeeds; `gh pr checks` fails persistently → the wait does NOT
  stop green; with `--timeout 0` it exits 2. Fails today (degrades to
  `[]` → pending 0 → stops → exit 0 false green).
- **A6 (RED)** row 25 `rebase retries a fetch blip`: a fake GIT wrapper
  (counting file) fails `fetch` twice then succeeds → the rebase happy
  path completes (exit 0, remote updated). Fails today (set -e aborts,
  exit 128).
- **A7 (RED)** row 26 `rebase exits 6 on persistent fetch failure and
  on persistent push failure`: GIT always fails fetch → exit 6; GIT
  fails only push → exit 6, and the rebase HAD completed locally
  (recorded in the body). Fails today (exit 128).

GREEN: D1's `EX_LOOKUP=6` + `fetch_state`'s internal retry + the
`cmd_wait` absorb + the `cmd_rebase` fetch/push retry. Commit body
cites #2465 acceptance 1 and #2417's boundary.

### Phase B — the wrappers (commit 2: `pr/watch.py`, `pr/bundle.py`, `pr/merge.py`'s snapshot, `cli.py` call sites, `tests/test_pr_watch.py`, `tests/test_pr_bundle.py` if present, mechanical sleeper passing)

- **B1 (RED)** `test_pr_watch.py::test_status_exit_6_maps_transport` —
  child exit 6 → `pytest.raises(Transport)`. Fails today (→ `Tooling`).
- **B2 (RED)** `test_pr_watch.py::test_status_retries_transport_then_succeeds`
  — four exit-6 children then exit 0 → `StatusResult`;
  `sleeper.requested == [2.0, 4.0, 8.0, 16.0]`; `len(runner.calls)`
  counts 5 children. Fails today (no `sleeper` parameter — TypeError).
- **B3 (RED)** `test_pr_watch.py::test_status_transport_bound_exhausts`
  — five exit-6 children → `Transport`, 5 calls, the 4-sleep schedule.
- **B4 (UPDATE, stays green)** `test_status_exit_4_maps_usage` and the
  0/1/2/3 mappings (the boundary rows) — they gain `sleeper=` only.
- **B5 (RED)** `test_pr_watch.py::test_wait_followup_read_is_checked_and_retried`
  — the wait child exits 0; the follow-up status child exits 6 five
  times → `Transport` and 5 read attempts. Fails today (1 attempt,
  parse-Transport).
- **B6 (RED)** `test_pr_watch.py::test_wait_followup_exit_4_is_usage`
  — follow-up child exit 4 → `Usage`. Fails today (empty stdout →
  Transport).
- **B7 (RED)** `test_pr_watch.py::test_rebase_exit_6_maps_transport` and
  `::test_rebase_retries_transport_then_rebased` — exit 6 → Transport;
  6-then-0 → `Rebased`. Fails today.
- **B8 (RED)** `test_pr_bundle.py::test_bundle_status_child_is_retried`
  (or the bundle test file's spelling) — 6-then-ok snapshot → the
  bundle builds; five 6s → `Transport`. Fails today.
- **B9 (RED)** `test_pr_merge.py::test_merge_snapshot_retries_transport`
  — status children 6×1 then green → the merge proceeds to the
  guards' scripted end; five 6s → `Transport` BEFORE any merge argv
  (`_no_merge_argv`). Fails today.
- **B10 (UPDATE)** every existing call site in `test_pr_watch.py` /
  `test_pr_merge.py` / `test_cli_pr.py` gains `sleeper=…` mechanically
  (green-path behaviour unchanged).

GREEN: D3.2's `script_child_retrying` + the return-code checks + the
signature additions. The merge child itself is UNTOUCHED here
(`_classify_merge` still the classifier) — Phase C changes only its
RECOVERY.

### Phase C — the merge read-back (commit 3: `pr/merge.py` + `tests/test_pr_merge.py`)

Scripting idiom per test: `_merge_script(…, merge_returncode=…,
confirm_rows=(…), reeval=(…))` grows the read-back/confirmation rows.

- **C1 (RED)** `test_merge_child_failure_with_merged_readback_confirms`
  — merge child exit 1, first read-back MERGED → `MergeOutcome(merged
  =True)`; exactly ONE merge argv; one `dispatch.merge` NOTE with
  outcome `confirmed_after_failure`. Fails today (`MergeRefused`).
- **C2 (RED)** `test_merge_child_failure_still_open_reevaluates_guards_and_succeeds`
  — merge child exit 1, read-back OPEN, fresh snapshot green, merge
  child exit 0, confirmation MERGED → merged; merge argv count == 2.
  Fails today (`MergeRefused` on the first).
- **C3 (RED)** `test_merge_child_failure_still_open_and_guard_refuses_is_typed`
  — merge child exit 1, read-back OPEN, fresh snapshot checks-failing →
  `ChecksFailing` (the typed guard, never a park, never `MergeRefused`
  from the first child), merge argv count == 1 (the re-evaluation
  refused before any argv). Fails today.
- **C4 (RED)** `test_merge_second_failure_with_pr_open_is_merge_refused`
  — both merge children exit 1, both read-backs OPEN, both snapshots
  green → `MergeRefused` with the SECOND returncode; merge argv count
  == 2 (the bound, then the typed refusal — never a park for a real
  refusal). Fails today (refused on the first — argv count 1).
- **C5 (RED)** `test_merge_outcome_unknown_after_window_is_transport`
  — merge child exit 1; every read-back read exhausts its client bound
  (`transport_failure` rows) through the confirm window → `Transport`;
  merge argv count == 1 (no re-issue on an unknown outcome). Fails
  today.
- **C6 (RED)** `test_merge_readback_closed_is_pr_not_open` — merge
  child exit 1, read-back CLOSED → `PrNotOpen` with state CLOSED.
- **C7 (RED)** `test_merge_confirm_constants_are_pinned` — the three
  module constants equal D2's values (structural pin, no behaviour).
- **C8 (UPDATE, stays green)** `test_gh_refusal_after_guards_is_merge_refused_single_attempt`
  (`test_pr_merge.py:457-479`): merge child nonzero + the read-back row
  ABSENT — the test's scripting gains the read-back OPEN row and
  becomes the C4 shape; its assertions (returncode carried, single
  attempt-at-the-time, no confirmation read) are preserved where they
  describe the refusal class. The no-weakening note rides the commit
  body.

GREEN: D2's confirmation loop in `pr_merge` (the guard list and
`merge_argv` byte-unchanged — pinned by the existing argv-exact tests).

### Phase D — writes and verification (commit 4: `pr/open.py`, `dispatch/verify.py` + `tests/test_pr_open.py`, `tests/test_dispatch_verify.py`)

- **D1t (RED)** `test_pr_open.py::test_push_retries_transport_then_succeeds`
  — push exit 128 then exit 0 → `OpenedPr`, two push argvs. Fails
  today (`Tooling` on the first).
- **D2t (RED)** `test_pr_open.py::test_push_transport_bound_exhausts_to_transport`
  — five 128s → `Transport` (parkable at the arm), 5 attempts.
- **D3t (RED)** `test_pr_open.py::test_push_deterministic_refusal_is_tooling_without_retry`
  — push exit 1 → `Tooling` immediately, exactly 1 attempt (the
  boundary: a refusal is never retried).
- **D4t (RED)** `test_pr_open.py::test_push_branch_follows_the_same_split`
  — the fixup helper's exit-128/exit-1 split (argv pins unchanged).
- **D5t (UPDATE→RED)** `test_dispatch_verify.py::test_pr_facts_findings`
  — the Transport row flips: a Transport read now PROPAGATES
  `Transport` (the `PR_MISSING` expectation survives only on the
  branch-None path). The move is recorded in the commit body (D5.4's
  no-weakening note).
- **D6t (RED)** `test_pr_open.py::test_repush_after_landed_push_is_a_noop_success`
  — real git fixture: push, then update the remote-tracking ref to
  HEAD (the landed-but-unacknowledged shape), re-run `pr_open` →
  `ExistingPr`-free path with `push_mode_of` → `"push"` and the push
  child exit 0 (D5.2's verify-and-pin).

### Phase E — the walk parks (commit 5: `dispatch/orchestrator.py`, `tests/test_dispatch_orchestrator.py`, `conftest.py`'s audit fixture)

World scripting idioms: `world.script_bash(FakeResult(returncode=6,
stdout=b""))` inserts a script-child transport failure; a lazy
`gh` transport row (`FakeResult(returncode=1, stdout=b"")` against the
client's classifier) exhausts a read. The park assertions share one
helper: `_park_notes(world) -> list[event]` (NOTE events with verb
`dispatch.park`), plus row/verdict/exit assertions on the outcome.

- **E1 (RED)** `test_transport_blip_is_invisible` — the full
  happy-path merge run with ONE transport failure injected at each of
  three layers in sequence (a watch follow-up read exit 6 once, a
  `pull_get` read failing once, a merge snapshot exit 6 once) → still
  `DONE`, zero `dispatch.park` notes. RED only in composition (the
  layers are green after Phases B–D): written first to pin the
  invisible-blip acceptance as one test.
- **E2 (RED)** `test_watch_transport_exhaustion_parks_and_resume_completes`
  — the watch follow-up read exits 6 five times → outcome verdict
  PENDING, exit-mapping 2, row state WATCHING unchanged,
  `error_reason` NULL, one `dispatch.park` note (touch `watch`,
  attempts 5); then `resume_run` with green rows → `DONE`. Fails today
  (Transport escapes → `crash:Transport` FAILED, verdict FAILED exit 1).
- **E3 (RED)** `test_merge_child_failure_with_merged_readback_never_reissues`
  — at the MERGING arm: merge child exit 1, read-back MERGED → the
  walk proceeds through MERGED → DONE; merge argv count == 1. (The
  arm-level twin of C1.) Fails today (`merge_refused:guard` FAILED).
- **E4 (RED)** `test_merge_guard_refusal_after_reevaluation_is_typed_failure`
  — merge child exit 1, read-back OPEN, fresh snapshot failing →
  FAILED with `error_reason == "merge_refused:ChecksFailing"`, never a
  park. Fails today (`merge_refused:guard` — the generic name; the
  assertion is on the typed guard's name reaching the row).
- **E5 (RED)** `test_finish_tail_transport_parks_at_merged_and_resume_closes`
  — the walk reaches MERGED; the finish flow's first read transports
  persistently → parked at MERGED (verdict PENDING, note touch
  `finish`); resume → closures + teardown → DONE, zero duplicate
  closure writes (marker-idempotent replay). Fails today
  (`crash:Transport` FAILED).
- **E6 (RED)** `test_ship_transport_parks_and_resume_ships_idempotently`
  — the ship's push exits 128 five times → parked at STAGE3_VERIFIED
  (row unchanged); resume: the PR-list detection finds the PR
  (scripted present) → `ExistingPr`, zero second create, zero second
  push → the walk completes to its park/merge end. Fails today
  (`ship:Tooling` FAILED).
- **E7 (RED)** `test_record_pr_facts_transport_parks_at_pr_open` —
  `pull_get` exhausts at the PR_OPEN arm → parked at PR_OPEN; resume
  pins `pr`/`verified_sha` and continues. Fails today.
- **E8 (RED)** `test_conflict_rebase_transport_parks_at_watching` — the
  conflict arm's rebase exits 6 persistently → parked at WATCHING with
  `error_reason` NULL (NOT `rebase_failed`); resume with green rebase
  rows continues. Fails today.
- **E9 (RED)** `test_fixup_push_transport_parks_and_consumes_the_attempt`
  — the fixup round's push exits 128 persistently → parked at
  FIXUP_RUNNING, `fixup_attempts == 1` (D7's pin), note touch `fixup`;
  resume re-enters the round. Fails today (`fixup:Tooling` FAILED).
- **E10 (RED)** `test_unguarded_transport_parks_via_crash_guard` —
  fault injection: `monkeypatch` raises `Transport` from
  `harness.dispatch.orchestrator._record_pr_facts` mid-drive (a stand-in
  for a touch point this chunk missed; recorded reason: fault
  injection at a seam, not a stateful mock) → the outcome is verdict
  PENDING, the row NOT failed, one note with touch `unguarded`. Fails
  today (`crash:Transport` FAILED).
- **E11 (UPDATE, stays green)** `test_crash_records_failed_before_reraising`
  (:583) — its scripted `Transport` row flips to a NON-transport
  HarnessError (e.g. a scripted `Tooling` escape) so it keeps pinning
  the program-fault guard; a same-shaped assertion for `TransitionDenied`
  can ride it. The no-weakening note: the transport half of the old
  assertion MOVES to E10 (stronger: park, not fail).
- **E12 (RED)** `test_parked_outcome_url_read_is_lenient` — a park whose
  `_pull_url` would transport → the park still returns, `pr_url is
  None`. Fails today only in the sense the helper doesn't exist; green
  with Phase E's wiring.
- **E13 (GREEN, new fixture)** `conftest.py`'s session audit fixture
  (D10) — no RED possible; it rides this commit and its own smoke
  assertion (a deliberate socket event recorded in a test-scoped probe
  is out of scope: the fixture asserts zero in the real session; the
  CI run is the evidence).
- **E14 (UPDATE, stays green)** `test_resume_stage2_verified_compressed_ships_without_rerunning`
  and `test_resume_does_not_rerun_verified_stages` — the trial-row
  shape tests; green unchanged (no state renamed, no row added). The
  dispatcher's §7 trial tail rests on them.

### Phase F — resume/status semantics and the law edits (commits 6–7)

- **F1 (RED→GREEN)** `test_dispatch_orchestrator.py::test_transport_park_keeps_status_and_resume_report_shape`
  — after an E2-shaped park: `dispatch_status`'s row (state, error_reason
  NULL) and the parked outcome's payload (`verdict == "pending"`,
  `error_reason is None`) — the §3 D4 rendering pin. Mostly green by
  construction; written to pin it.
- **F2 (GREEN)** `test_dispatch_table.py` unchanged — 31 rows, the
  walks-end-terminal-or-park property untouched (the row-count pin is
  the proof no new row landed).
- **F3 (law edits, commit 7)** D8's three texts, one commit; no gates
  beyond the pre-commit hooks (no digest edits — the drift gate is not
  run; recorded).

## 5. What stages 2 and 3 read

- **Stage 2 reads**: this plan in full; issue #2465; design plan §7,
  §10, §13, §15; the seams it extends — `scripts/pr-watch.sh`,
  `tests/scripts/pr-watch-test.sh`, `harness/src/harness/pr/watch.py`,
  `pr/merge.py`, `pr/merge_watch.py`, `pr/open.py`, `pr/bundle.py`,
  `gh/client.py` (`GhPolicy`, `_retry`, `Transport`),
  `dispatch/orchestrator.py` (`_drive`'s arms, `_ship`, `_merge`,
  `_finish_flow`, `_record_crash`, the guards),
  `dispatch/verify.py` (`verify_pr_facts`), `errors.py`, `sleep.py`,
  `clock.py`, `cli.py`'s pr-verb runners; the tests it must not break —
  `test_pr_watch.py`, `test_pr_merge.py`, `test_pr_open.py`,
  `test_pr_bundle.py`, `test_gh_client.py`, `test_dispatch_orchestrator.py`,
  `test_dispatch_table.py`, `test_dispatch_ledger.py`,
  `test_dispatch_verify.py`, `test_dispatch_admission.py`,
  `test_dispatch_cli.py`, `test_cli_pr.py`,
  `test_prompts_dispatch_plan.py`, `fixtures/intercept.py`,
  `fixtures/dispatch_world.py`, `tests/scripts/pr-watch-test.sh`; the
  cutover plan's D7 (the filing step's call sites — the exact lines
  its rebase must weave with, §7 here).
- **Stage 3 reads**: this plan; the stage-2 evidence block; AGENTS §5
  (the no-weakening law — the recorded test MOVES are its first
  checkpoints: D5.4's `PR_MISSING` row and E11's crash-guard row);
  §7's invariants (the guard argv byte-unchanged, no new table rows,
  the trial row untouched, one NOTE per park); D10's audit fixture as
  a diff-shape item.
- **Gate spelling for both stages** (harness-only chunk, no
  Rust-relevant path): from `harness/`, `uv run ruff check .`, `uv run
  ruff format --check .`, `uv run mypy .`, `uv run pytest .`; from the
  worktree root, `bash tests/scripts/pr-watch-test.sh`; the dispatcher's
  integrity evidence: `GH_CONFIG_DIR="$(mktemp -d)" uv run pytest .`
  from `harness/` (D10). Every agent-launched cargo command — none
  should exist — would route through `scripts/memory-gate.sh`. Long
  commands backgrounded; `cargo mutants` forbidden in every stage.

## 6. File-by-file change list (stage 2's diff shape)

| File | Change |
|---|---|
| `scripts/pr-watch.sh` | `EX_LOOKUP=6`; `fetch_state` returns nonzero + internal retry (view AND checks); `cmd_status`/`cmd_rebase` exit 6 on lookup; `cmd_wait` absorbs failed polls (deadline exit stays 2); `cmd_rebase` fetch/push retry → 6; header contract line |
| `tests/scripts/pr-watch-test.sh` | the fake gh's `fail_next` marker + a fake GIT counter wrapper; rows 20–26 |
| `harness/src/harness/pr/watch.py` | `EXIT_LOOKUP = 6` constant; `script_child_retrying` (the shared retry helper); `sleeper`/`policy` params on `pr_status`/`pr_wait`/`pr_rebase`; the 6 → `Transport` mappings; the follow-up read's checked return code |
| `harness/src/harness/pr/merge.py` | snapshot through the retrying helper; D2's confirmation loop + constants; the `dispatch.merge` NOTE |
| `harness/src/harness/pr/merge_watch.py` | unchanged (its reads are already client-bounded) — cited, not edited |
| `harness/src/harness/pr/bundle.py` | the status child through the retrying helper |
| `harness/src/harness/pr/open.py` | `push_branch`/`pr_open` push: bounded retry, 128 → `Transport` / else `Tooling` |
| `harness/src/harness/dispatch/verify.py` | `verify_pr_facts` stops catching `Transport` |
| `harness/src/harness/dispatch/orchestrator.py` | `_park_transport` + the arm `except Transport` one-liners (ship, PR_OPEN, WATCHING watch + rebase, FIXUP, MERGING, MERGED/finish, ADMITTED's NOTE); `_drive_guarded`/`_finish_guarded` gain the Transport arm; `_pull_url_lenient` at the outcome sites |
| `harness/src/harness/cli.py` | `sleeper=seams.sleeper` at the `pr_status`/`pr_wait`/`pr_rebase` call sites (mapping tables unchanged) |
| `harness/tests/conftest.py` | the session-scoped no-network audit fixture (D10) |
| `harness/tests/test_pr_watch.py`, `test_pr_merge.py`, `test_pr_open.py`, `test_pr_bundle.py`, `test_dispatch_verify.py`, `test_cli_pr.py` | the catalogue in §4 (new tests + the mechanical `sleeper=` updates + the two recorded test MOVES) |
| `harness/tests/test_dispatch_orchestrator.py` | E1–E14 + the park-note helper |
| `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` | §7 and §13 amendments (D8.1–8.2) |
| `docs/agent_dispatch.org` | §4's transport-park sentence (D8.3) |

Non-goals honored: no ledger/transition change; no template/digest/skill
edit; no UX plan (no user-visible surface — `NO_UX_DELTA_LINE`).

## 7. Ordering and collision zones

**Ordering law (the operator's instruction)**: this chunk lands BEFORE
the trial run `9788e1224a8e4be6b8ef3f40bfd3b53f` resumes and BEFORE
cutover #2457 merges. The dispatcher's procedure after this PR lands:
resume the trial (its row shape is untouched — fact 12), let it merge
on green, then the cutover rebases over `main`.

**The cutover's overlap** (verified from this tree:
`git diff --stat origin/main...dx/harness-cutover` — the cutover does
NOT touch `dispatch_world.py`, `scripts/pr-watch.sh`, or any `pr/`
module; its run-path edit is `orchestrator.py` +30 lines and its test
edit is `test_dispatch_orchestrator.py` +130 lines):

1. `harness/src/harness/dispatch/orchestrator.py` — the cutover adds
   the filing call sites inside `_run_stage`/`_run_compressed_stage`
   (its D7: after the `STAGE_VERIFIED` transitions, `orchestrator.py`
   lines ~490/~535 on its branch) and an import. This chunk edits the
   OTHER functions: `_ship`, `_merge`, `_finish_flow`, `_drive`'s arms,
   the guards, `_pull_url`. **Textual adjacency: none in the same
   functions; both diffs touch the same import block** — the rebase may
   need a one-line import-order resolve, no semantic conflict. The
   filing step's OWN transport posture is unchanged by this chunk (it
   is best-effort with a failure NOTE, cutover D7.6) and composes: a
   filing transport failure was never a walk failure.
2. `harness/tests/test_dispatch_orchestrator.py` — the cutover appends
   three filing tests + fixture loads at the file's end; this chunk
   appends E1–E14 + helpers also at the end, and EDITS
   `test_crash_records_failed_before_reraising` (E11) which the cutover
   does not touch. The shared helpers (`_ship_children`,
   `script_status` call counts) are NOT reshaped by either side — the
   cutover's filing tests script their own gh rows. Distinct regions;
   append-append at the tail is git's easiest merge shape.
3. `docs/agent_dispatch.org` — the cutover appends one sentence to §10
   (its D8.2); this chunk appends one sentence to §4 (D8.3). Different
   sections, both appends; no overlap.
4. `harness/src/harness/cli.py` — the cutover adds the
   `("enforce", "check")` VerbSpec (+66 lines, new table + runner);
   this chunk edits the pr-verb runners' `sleeper=` arguments (three
   call sites) and NO verb tables. Distinct regions.
5. No collision: `scripts/pr-watch.sh`, `pr/*.py`, `verify.py`,
   `conftest.py`, `pr-watch-test.sh`, the design plan — the cutover
   does not touch them (verified from the diff stat). AGENTS.md is
   touched by the cutover (§7) and NOT by this chunk.

**The trial tail (recorded, unchanged by this chunk)**: the row sits at
`stage2_verified`, compressed, `error_reason NULL`; its branch was
never pushed; its `plan_path` lives in the cutover lane (#2462). The
resume path (`resume_run` → `_drive`'s ship arm) is byte-identical in
this chunk except that a ship transport failure PARKS instead of
failing — strictly better for an unattended resume. Its E14 pins stay
green.

## 8. Backlog findings during planning

1. **`verify_pr_facts` cannot distinguish a missing PR from a broken
   read** (D5.4's recorded conflation — `pull_get` exits nonzero for
   both, `pulls.py:124-126` documents the gap for `pr list`): filed as
   `backlog:` (category `dx`+`reliability`, `p3`, `effort:low`,
   `scope:existing`) with this plan as origin.
2. **The `--from` entry's transport exposure** (D3 table row 20): a
   `pull_get` exhaustion at `dispatch run --from <late-state>` escapes
   untyped-parked (exit 5, row unchanged). Accepted for this chunk
   (interactive ceremony); filed as `backlog:` (`dx`, `p3`,
   `effort:low`, `scope:existing`) so the walk-level uniformity
   eventually covers the entry too.
3. No other out-of-scope findings: the script's `date`-based deadline
   and `sleep` idiom are the child's own (D9); `fail_excerpt`'s
   leniency is recorded design, not debt.

## Gates, risks, size

- **Gates** (no cargo in this chunk): pre-commit hooks on every commit;
  from `harness/`: `uv run ruff check .`, `uv run ruff format --check
  .`, `uv run mypy .`, `uv run pytest .`; from the root:
  `bash tests/scripts/pr-watch-test.sh`; the D10 integrity evidence
  (`GH_CONFIG_DIR` + the audit fixture in CI). No coverage trio (CI's
  job); no mutants (dedicated-chunk law).
- **Risks**:
  1. The exit-6 addition is a WIRE change to a script with two
     consumers (the package and by-hand agents) — the header contract
     and rows 20–26 pin it, and the wrappers' mappings are tested both
     directions (6 → Transport, 4 stays Usage).
  2. The merge read-back adds a confirmation loop to the merge's hot
     path — the constants are pinned (C7) and the window is 30 s;
     a slow-but-alive API stretches one merge verb by ≤30 s, bounded.
  3. Double-retry arithmetic (script 3 × wrapper 5) is bounded
     (~45–60 s per logical read, recorded in D3.2) — a persistent
     outage parks the walk instead of hanging it.
  4. The `sleeper` parameter additions touch every wrapper call site —
     mypy catches a miss; the catalogue names the files.
  5. The audit fixture could trip on a plugin's socket use — if it
     does, the finding is real and the hook names the event (recorded
     first; the suite is otherwise offline by construction).
- **Estimated diff**: ~+900/−200 across ~18 files (script ~90, src
  ~330, tests ~450/−160, law texts ~30). Size M.
- **Open questions for the operator**: none — every decision above is
  within the operator's 2026-12-31 instruction and the design's
  recorded rulings; the dispatcher's recommendation (read-back
  confirmation) is adopted as D2.
