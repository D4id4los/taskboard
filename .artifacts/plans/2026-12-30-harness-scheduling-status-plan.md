# [Plan] Harness chunk 9 — scheduling, status view, usage report, read skill

- **Date**: 2026-12-30
- **Kind**: stage-1 chunk plan (TDD-first) for chunk 9 of the
  pipeline-harness implementation dispatch plan
  (`.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
  §10), branch `dx/harness-scheduling-status`, issue #2391. Design
  origin: `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`
  §5, §14, §18, §20 (normative), §3, §4, §15 (binding law).
- **Status**: READY — every open question has a recorded decision
  below; the stage prompts this chunk dispatches are dispatch-plan §10
  prompts 9.1/9.2/9.3 verbatim (they are not restated here).
- **Stage-prompt rule**: this plan does NOT write stage prompts. The
  binding prompts are `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
  §10 "**Prompt 9.1 (planning)**", "**Prompt 9.2 (implementation)**",
  "**Prompt 9.3 (review)**", carried verbatim there, including the
  long-command discipline restatement, the evidence-block slot and the
  report contract. Stage 2 reads this file as its schema/design source;
  a deviation from it needs a recorded reason in stage 2's report.

## 0. Scope summary

Seven deliverables, in the order stage 2 implements them (dispatch-plan
§10 prompt 9.2 step 5 fixes this order; each law/doc edit is its own
commit whose body names its origin):

1. **The scheduler** — `dispatch run --all-ready --max-parallel N`
   (default 2) with `--needs <n>=<a,b,c>` dependency rows: ready
   chunks launch as child `dispatch run` processes, the launch loop
   holding the cap (N ≤ 3, the box's unchanged resource law) and the
   180 s stagger between consecutive starts.
2. **The usage report** — `harness usage report [--since <t>]`,
   tokens and retries per (chunk, stage, model) from the ledger;
   unknown usage is reported as unknown, never as zero.
3. **The status view** — `harness status`, one JSON document with one
   schema string composed from the existing read functions only, plus
   the one-screen human table (one golden, byte-for-byte).
4. **`harness milestone progress`** — open/closed counts per milestone
   from the issue cache (operator amendment 2026-12-29), also embedded
   in the status document.
5. **`--compressed`** — stage-2-only runs for a chunk the dispatch plan
   marks docs-only explicitly; a typed refusal otherwise.
6. **Unattended merging** — already the landed default path (D7): the
   acceptance evidence is chunk 8's two end-to-end tests; the §17
   point-B staging ends with this chunk's record.
7. **Bookkeeping** — `.agents/skills/harness-read/SKILL.md` (exact text
   in §7.1); the dispatch-plan template's one-line amendment (§7.2);
   the pointer sections in `AGENTS.md` §7 and `docs/agent_dispatch.org`
   §10 (§7.3, §7.4); the law-retirement rows (§3 — **zero law-text
   edits**, evidence recorded; the §9 versioning remnant filed as
   #2437).

**Explicit non-goals** (dispatch-plan §10; every one enforced in tests
or by stage 3): no new git or `gh` call inside `status.py` (composition
only — pinned by an AST test, T10); no GUI (#2393); no MCP server; no
law edit beyond the ruled rows (§3); no change to the stage digests'
rule text; no new runtime dependency; no Rust-relevant path staged.

## 1. Read seams — the facts this plan rests on

Everything below was read in this worktree at the current HEAD
(`8fb7b9c51`, chunk 8's review findings). Line numbers are of this tree.

- **Orchestrator** (`harness/src/harness/dispatch/orchestrator.py`,
  1428 lines): the `--no-merge` park at `orchestrator.py:894-901`
  (`READY_FOR_MERGE and (run.no_merge or spec.no_merge)` → typed
  PARKED); the unattended merge path `orchestrator.py:985-993`
  (`READY_FOR_MERGE` → `MERGE_START`) feeding `_merge`
  (`orchestrator.py:697-766`), which only ever calls chunk 5's guarded
  `pr_merge`. The module docstring's staging sentence sits at
  `orchestrator.py:8-10`. `RunSpec` at `orchestrator.py:150-157`
  (`plan_path, chunk, no_merge, milestone, from_state`). `dispatch run`
  wiring: `cli.py:2031-2051`; the verb table `cli.py:2127-2172`; the
  parser builder `cli.py:2664+`; **`cli.py` has no `__main__` guard**
  (file ends at `main()`, `cli.py:2757-2779`).
- **Ledger** (`harness/src/harness/dispatch/ledger.py`, 927 lines):
  `RunState`/`TERMINAL_STATES` at `:144-171`; `TRANSITIONS` at
  `:231-408` — **27 rows**, each a `Transition(state, event, next,
  cite, path, outcome)` (`:216-229`); the matcher `_matches` at
  `:440-447` matches on kind, outcome and state only — **it ignores
  the `stage` field the events already carry** (`DispatchEvent.stage`,
  `:196-209`; `_run_stage` emits it at `orchestrator.py:444-450`,
  `:468-474`). `run` DDL at `:49-67` (`no_merge` column precedent);
  `_MIGRATIONS` v1 at `:43-104`; `migrate()` at `:116-138` (applies
  pending in order — a v2 `ALTER TABLE` is the extension point).
  `Run` row dataclass `:462-488`; `update_run` `:575-611`;
  `stage_run` DDL `:69-88` (`usage_json`, `model`, `attempt`,
  `started_at` — the usage report's inputs); `record_spawn`/`record_exit`
  `:681-743`; `usage_document` writes explicit nulls
  (`harness/src/harness/llm/client.py:133-141`). The dispatch-table
  property tests: `harness/tests/test_dispatch_table.py` — pinned row
  count `== 27` at `:69`, the matcher mirror `_applicable` at
  `:41-53`, the walk generators `_RUN_EVENTS` (stage-blind) at
  `:31-38`, deny-is-total at `:134-160`.
- **Admission** (`harness/src/harness/dispatch/admission.py`):
  `check_admission` `:130-162` (doctor, memory floor, cap over
  `live_stage_runs` + the suite slot, stagger); `wait_for_admission`
  `:177-213`; exact-mark stagger sleep `:165-174`. Bounds live in
  `harness/src/harness/config.py`: `MAX_LIVE_SESSIONS = 3` (`:74`),
  `STAGGER_SECONDS = 180` (`:78`), `MILESTONE_ORDER` (`:29`), `ROSTER`
  (`:117`).
- **Read functions the status view composes** (all existing; status.py
  adds none):
  `issues/due.py:94-111` `due_rows(conn, now=...)` typed `DueEntry`;
  `issues/rank.py:120-127` `rank(rows, now=..., milestone_order=...)`
  typed `RankEntry` (its input rows are built by `cli.py:663-678`
  `_rank_rows`); `worktrees/status.py:82-95` `STATUS_HEADERS`,
  `:111-134` `status_table_rows`, `:148-198` `status_row_document`
  (class + `target.warm` per lane); `cache/status.py:84-116`
  `collect_cache_status`; `gates/status.py:91-97` `gates_status`;
  `pr/watch.py:122-134` typed `PrStatus`, `:288-306` `pr_status` (the
  script child); `gh/pulls.py:60-69` `Pull.state` (the scheduler's
  merged-PR read); the milestone verbs `gh/milestones.py:114-151` are
  **client-side** — milestone progress does NOT use them (cache-only,
  D6). The CLI's existing display idioms to reuse: `_wt_status_output`
  `cli.py:2213-2223`, `_run_gates_status` `cli.py:2448`,
  `_run_dispatch_status` `cli.py:2054-2088`; `output.py:32-41`
  `envelope`, `:101-133` `render_table`; the goldens idiom
  `harness/tests/test_cli_wt.py:83-87` over `harness/tests/goldens/*.txt`.
- **Issue cache** (`harness/src/harness/issues/store.py`):
  `OPEN_STATE = "OPEN"` `:52`; the `issue` table carries `state`,
  `milestone`, `fetched_at` (`:66-81`, `_ISSUE_COLUMNS` `:135`);
  `StoredIssue` `:171-186`. There is no all-rows read yet — D6 adds
  `all_issues(conn)`.
- **Prompt machinery**: `ParsedChunk` at
  `harness/src/harness/prompts/dispatch_plan.py:100-110` — no docs-only
  field yet (D8 adds it); `build_prompt` at
  `harness/src/harness/prompts/assemble.py:65-101` with the part kinds
  `:24-28` and the `_wrapped` marker idiom `:61-62`.
- **Test fixtures**: the orchestrator's fixture world
  `harness/tests/fixtures/dispatch_world.py` (`PLAN_TEXT` with the
  chunk-9 heading, `default_playbooks`, `script_status`,
  `stage_report_text`, `commit_plan/commit_change/push_branch`); the
  scripted agent runner `harness/tests/fixtures/agent_runner.py`;
  `MutableClock` at `harness/tests/fixtures/capturing.py:23`;
  `TickingSleeper` (records, fires `on_sleep`, does NOT advance the
  clock) at `harness/tests/test_dispatch_admission.py:43`;
  `AdvancingClock` at `harness/tests/fixtures/clocks.py:13`. The CLI
  AST law test `harness/tests/test_cli.py:171-190`
  (`test_cli_module_imports_no_subprocess`). The dispatch CLI test
  idiom `harness/tests/test_dispatch_cli.py:20-76`. The hand-off block
  grammar `harness/src/harness/dispatch/report_block.py:112-127`
  (`StageReport`; `gates: (GateReport, ...)`, `tests_added: int |
  tuple[str, ...]`).
- **The drift gate the law edits must keep green**:
  `scripts/stage-digest-check.sh:1-60` — checks digest size caps and
  that every `[src: <file> §<n>]` citation resolves to an existing
  top-level section (`## n.` in AGENTS.md, `* n.` in .org files).
  Adding `docs/agent_dispatch.org` §10 and one bullet to AGENTS.md §7
  breaks nothing; the gate still runs.
- **Law texts** (verified this session, for §3): AGENTS.md §8 merge-on-green
  at `AGENTS.md:316-322`; the §9 remnant at `AGENTS.md:476`;
  `docs/coding_guidelines.org:274-276` (§7 merge-on-green) and the §9
  remnant at `:317`; `docs/agent_dispatch.org:37` and `:45` (§2
  merge-on-green); `.artifacts/templates/dispatch-plan.md:225`
  (the dispatcher-merges voice). `.gitignore:35` ignores `.zcode/` but
  nothing ignores `.agents/` (checked). `harness/pyproject.toml`:
  runtime deps are exactly `pyyaml==6.0.5` (usable in tests for the
  skill frontmatter), dev pins include `pytest==9.0.2` and
  `hypothesis==6.148.2`.

## 2. Decisions

### D1 — The scheduler: child-process-per-chunk over threads

`dispatch run --all-ready` runs each eligible chunk as a **child
process** `[sys.executable, "-m", "harness.cli", "dispatch", "run",
"--plan", <p>, "--chunk", <n>, ...]` rather than driving runs in
threads. Recorded reasons: (a) the chunk-8 orchestrator is a blocking
walk (agent waits, `pr watch` children — P3 sanctions blocking), so
two runs in one process need threads sharing one ledger connection and
one EventStore; child processes get the OS boundary for free and each
re-opens its own stores; (b) the box's coordination law (cap, stagger)
is already ledger-based (`live_stage_runs`, `admission.py`) and is
cross-process by construction — a child's `wait_for_admission` sees
its siblings' recorded spawns; (c) every scheduler test fakes the child
through one seam (`ChunkRunSpawner`) instead of faking agents inside a
threaded world; the child's real behaviour is already tested by chunk
8's suite. `cli.py` gains the two-line `__main__` guard
(`if __name__ == "__main__": raise SystemExit(main())`) so
`python -m harness.cli` works; under `uv run harness …`
`sys.executable` is the project venv's python, where the package is
installed (recorded: no fallback spelling; if the guard is missing the
child fails loudly and the scheduler reports it).

New module `harness/src/harness/dispatch/scheduler.py`:

- `SchedulerSeams` (frozen dataclass): `client: GhClient`,
  `ledger: sqlite3.Connection`, `clock: Clock`, `sleeper: Sleeper`,
  `spawner: ChunkRunSpawner`, `python: str`.
- `ChunkRunSpawner` (Protocol): `spawn(argv: list[str]) -> ChunkRunHandle`;
  `ChunkRunHandle`: `pid: int`, `poll() -> int | None`, `wait() -> int`.
  Production `PopenRunSpawner` wraps `subprocess.Popen`; the module
  imports subprocess **only here** (the AST test T10 pins `status.py`,
  and `test_cli.py:171` keeps pinning `cli.py`).
- `child_argv(python, plan_path, chunk, *, no_merge, milestone) ->
  list[str]` (pure): the child spelling above; `--no-merge` and
  `--milestone` ride through when set (the operator's round decisions);
  `--needs` never does (children are single-chunk runs).
- `SchedulerOutcome` (frozen): `started: tuple[ChunkExit, ...]`
  (chunk + exit code), `landed: tuple[int, ...]`,
  `active: tuple[int, ...]`, `blocked: tuple[BlockedChunk, ...]`
  (chunk + the unsatisfied dep numbers), `failed: tuple[int, ...]`.
- `run_ready_chunks(seams, *, plan_path, needs, max_parallel,
  no_merge, milestone) -> SchedulerOutcome` — the loop below.

**The loop** (P3: the harness waits; the injected sleeper carries every
wait):

1. Parse the plan once; parse and validate `needs` (D2).
2. Compute the eligible set (D2).
3. While children are in flight or a launch is possible:
   - If `len(children) < max_parallel` and an eligible chunk exists and
     the stagger holds (`now - last_launch >= STAGGER_SECONDS`, or no
     launch yet): launch exactly ONE chunk (the lowest-numbered
     eligible), record `last_launch = now`.
   - Else if the stagger is the only unmet condition: sleep exactly the
     remaining seconds to the mark (admission's exact-mark rule,
     `admission.py:165-174` — same spelling, same reason).
   - Else: sleep `SCHEDULER_POLL_SECONDS = 30` (new config constant)
     and re-poll children (reap exits; a completion may make a
     dependent eligible).
4. Terminate when no children are in flight and no launch is possible.
   One launch per chunk per invocation — a failed child is reported,
   never relaunched (relaunch is `dispatch resume`'s business, §13's
   resume-over-redo).
5. Exit mapping at the CLI: all launched children exited 0 → 0; any
   child nonzero → 1; nothing launchable at entry and nothing in
   flight and nothing landed → 3 (refused: the precondition "a chunk
   is ready" did not hold; nothing was changed).

**Flag validation** (all `Usage`, exit 4, raised in
`_run_dispatch_run` before any seam opens): `--max-parallel` > 3 or
< 1; `--all-ready` together with `--chunk`; `--compressed` together
with `--all-ready`; `--compressed` together with `--from`; `--needs`
without `--all-ready`. `--max-parallel` absent defaults to 2 (ruling
Q4's default).

### D2 — Readiness rule and where the dependency data lives

The dispatch plan's dependency graph (its §1 "**Dependency graph.**"
paragraph) is prose, and the design §18 table lives in another
document; parsing either would make the scheduler's correctness rest on
prose grammar, and editing the accepted dispatch plan is out of this
chunk's scope (its template edit is exactly one line, §7.2). Decision:
**the dependency map enters as explicit, repeatable CLI rows**:

    --needs <n>=<a,b,c>     # e.g. --needs 9=8 --needs 10=2,5 --needs 11=8,9,10

- `parse_needs(rows: Sequence[str]) -> dict[int, frozenset[int]]`
  (pure, in `scheduler.py`): each row `LHS=RHS`, integers, comma-
  separated; a malformed row or an LHS naming no chunk of the parsed
  plan or a dep naming no chunk or naming its own chunk → `Usage`.
  A chunk with no row has the empty dependency set (vacuously
  satisfied).
- A dependency `d` is **satisfied** ⇔ (a) the ledger holds a run row
  with `chunk_id = d` and `state = done` (any `plan_sha256` — the plan
  file may have drifted since the dep ran; sha-pinning would miss and
  the PR fallback below is the designed cover), or (b) the dep chunk's
  branch (from the parsed heading, `ParsedChunk.branch`) has a PR whose
  `state == "MERGED"` — one `pull_get(seams.client, branch)` read per
  unsatisfied dep, memoised per invocation. This is dispatch-plan §10
  covers item 1's rule verbatim: "done runs in the ledger or merged
  PRs". The ledger read is a new helper
  `ledger.done_chunk_ids(conn) -> frozenset[int]` (pure SQL read).
- A chunk is **eligible to launch** ⇔ every dep satisfied ∧ the chunk
  itself not landed (no DONE row for it and its PR not merged —
  launching a landed chunk would redo it) ∧ no live (non-terminal)
  run row exists for it (a crashed mid-flight run is `dispatch
  resume`'s business; the scheduler reports it `active`, never
  adopts it — the chunk-8 `SessionLive` leniency applied one level up).
  Landed/active/eligible are computed in one pure pass
  `classify_chunks(parsed, needs, done_ids, live_ids, merged_branches)
  -> ChunkPlan` so the tests drive it without any seam.

### D3 — Cap and stagger: enforced at both layers, owned by the scheduler

The scheduler owns the launch discipline: at most `--max-parallel`
children in flight (≤ `MAX_LIVE_SESSIONS`, validated — D1) and
`STAGGER_SECONDS` between consecutive child starts, both through the
injected clock/sleeper (properties P-cap/P-stag, §6). Each child then
re-enforces the box's law itself through `wait_for_admission`
(`admission.py:177`) — defense in depth, not double-counting: the
child sees *all* live sessions ledger-wide (including other
dispatchers' and the suite slot), which the scheduler cannot see from
its own children alone. Recorded: the scheduler never reads
`/proc` and never counts sessions itself; its in-flight count is its
children count, which upper-bounds its sessions at 1 per child (a
run holds at most one agent child at a time — chunk 8's walk is
strictly sequential).

### D4 — The status document's schema and the one-screen table

New module `harness/src/harness/status.py` — **the aggregate view;
composition and pure folds only** (no subprocess import, no `git`/`gh`
call — pinned by T10's AST test; the CLI wiring gathers, status.py
composes):

- `milestone_progress(issues: Sequence[StoredIssue]) ->
  tuple[MilestoneProgressRow, ...]` — D6's fold lives here (it is an
  aggregate-view function; the verb and the status section share it).
  `MilestoneProgressRow(milestone: str, open: int, closed: int)`.
- `compose_status_document(*, due, queue_top, milestones, worktrees,
  runs, prs, generated_at) -> dict[str, object]` — the payload keys:
  `due` (DueEntry documents, `cli.py:722-741`'s shape),
  `queue_top` (RankEntry documents, `cli.py:680-692`'s shape),
  `milestones` (`{milestone, open, closed}` rows),
  `worktrees` (`status_row_document` rows — class + `target.warm`
  included), `runs` (`{run_id, chunk, state, pr, error_reason}` rows
  of **non-terminal** runs, newest first — `dispatch_status`
  `orchestrator.py:1423-1428` filtered on `TERMINAL_STATES`),
  `prs` (`{pr, state, merge_state_status, checks: {total, success,
  pending, failed, skipped}} | {pr, state: None, ...}` rows), and
  `generated_at` (the injected clock's instant; the parts carry their
  own `fetched_at` per P6).
- `pr_disposition(checks) -> str` (pure): `"green"` when failed == 0
  and pending == 0 and total > 0; `"failing"` when failed > 0;
  `"pending"` when pending > 0; `"unknown"` otherwise (total == 0).
  The PR section covers the ledger's in-flight runs' PRs (the harness's
  own watch targets); lane PRs without runs stay in the worktree
  section (recorded: the worktree table already shows per-lane PR
  state; a second pass over all lanes' PRs would duplicate it).
- `status_summary_rows(parts) -> tuple[tuple[str, str], ...]` — the
  one-screen table: headers `("section", "summary")`, six rows in
  fixed order `due, queue, milestones, worktrees, runs, prs`, each
  summary cell a typed composition of counts only
  (`"3 due"`, `"12 cached; top: #2182 actionable"`,
  `"2 milestones; 5 open / 4 closed"`,
  `"3 lanes; 1 active, 1 dirty"`, `"1 in flight"`,
  `"1 watched; 1 green"`; `"0 due"`, `"-"` when a section is empty).
  Recorded reason for count-only cells: the golden stays a function of
  typed fixture facts, never of free prose; titles live in the JSON.

CLI wiring (`VERBS_STATUS`, a new noun `status` with verb `""` — the
`version` idiom, `cli.py:2669-2679`): schema `harness/status`; exit 0
always (a report verb); the wiring gathers with the existing read
functions only — `_wt_lanes(seams)` (`cli.py:2199`), the cache lanes
(`cli.py:2417` idiom), `_rank_rows` + `rank` + `due_rows` over the
issues store, `dispatch_status` over the ledger, and one
`pr_status(...)` child per in-flight run's PR whose `HarnessError`
becomes a `{pr, state: None}` unknown row (a report never refuses on a
check it could not make — the `gates_status` parity law,
`gates/status.py:8-10`). `STATUS_QUEUE_TOP = 5` (new config constant).

### D5 — Usage report: aggregation and the unknown-usage policy

New module `harness/src/harness/dispatch/usage.py`:

- `UsageRow(chunk_id: int, stage: int, attempt: int, model: str | None,
  usage_json: str | None)` and the conn-reading
  `usage_rows(conn, *, since_started_at: str | None) ->
  tuple[UsageRow, ...]` — JOIN `stage_run` → `run` for `chunk_id`,
  ordered by `run.created_at, stage_run.id`; `since` filters
  `stage_run.started_at >= since` (ISO compare; the CLI parses
  `--since` with `due.parse_until` (`issues/due.py:67-80`) over the
  injected clock's now — the same `--until` grammar as `issue snooze`).
  Module shape mirrors `issues/due.py` (conn-taking reads + pure fold
  in one module — the house precedent, `issues/due.py:1-8`).
- `aggregate_usage(rows) -> tuple[UsageGroup, ...]` (pure), grouped by
  `(chunk_id, stage, model)` in ascending order;
  `UsageGroup(chunk, stage, model, attempts, retries, prompt_tokens,
  completion_tokens, total_tokens, unknown_stages)` where
  `attempts = len(rows)`, `retries = Σ(attempt − 1)` (a fixup round's
  rows carry `stage = 0`, attempt 1..n — `orchestrator.py:114-116` —
  and group as stage 0; their retries count like any re-attempt),
  and the token fields follow the **unknown policy**:

  **Unknown policy (the acceptance's pin)**: a contributing row is
  *unknown* when `usage_json is None` (no exit was ever recorded — the
  crashed-child shape) or its parsed document carries `None` for all
  three fields (the backend-returned-nothing shape — the explicit-null
  documents `usage_document` writes, `llm/client.py:133-141`). Per
  token field: sum the known values; **if any contributing row is
  unknown for that field, the group's field is `None`** — poison, not
  zero, and not a partial sum. `unknown_stages` counts the unknown
  contributing rows so the known rows stay visible. Recorded reasons:
  a partial sum reads as fact and understates spend; a zero coerces
  absence into data; `None` + a count is the only honest rendering,
  and it matches design §12's explicit-null law at the event layer.
  Fixture shapes pinned by T18 below.

CLI wiring: verb `("usage", "report")`, schema `harness/usage/report`,
flag `--since`; exit 0 always; human headers `(chunk, stage, model,
attempts, retries, prompt, completion, total, unknown)` with `-` for
every `None`.

### D6 — `harness milestone progress`: cache-only counts

Verb `("milestone", "progress")`, schema `harness/milestone/progress`,
no flags. Input: `store.all_issues(conn) -> tuple[StoredIssue, ...]`
(new read in `issues/store.py` — a full scan; `StoredIssue` already
carries `state`, `milestone`, `fetched_at`). Fold: `status.
milestone_progress` — rows only for milestones present in the cache (a
milestone with zero cached issues does not appear — cache-only means
no `milestone_list` call; `gh/milestones.py` stays unused here);
issues with `milestone is None` are counted into no row (they belong to
no milestone); counts by `state == OPEN_STATE` (`"OPEN"`,
`store.py:52`) vs everything else (the cache's only other state is
`"CLOSED"`). Order: `MILESTONE_ORDER` first, unknown milestones
alphabetically after (the ranking's `_milestone_key` order,
`issues/rank.py:196-201` — same rule, re-implemented pure here because
`status.py` must not import `rank.py`'s internals… actually it may
import the pure `rank` module freely — decision: implement the sort
with `MILESTONE_ORDER` directly in `status.py`, no import from
`issues/rank.py`, so the aggregate view stays one level of
abstraction). Payload: `{"count": n, "fetched_at": <max fetched_at
over counted rows>, "milestones": [{milestone, open, closed}, ...]}`
—the P6 display law (a cached read shows its `fetched_at`). Exit 0.
Human headers `(milestone, open, closed)`.

### D7 — Unattended merging: already the default; the staging ends here

The mechanism landed in chunk 8: `_drive`'s `READY_FOR_MERGE` branch
merges unless `no_merge` (`orchestrator.py:985-993` → `MERGE_START` →
`_merge` → chunk 5's guarded `pr_merge`), and `--no-merge` stays the
opt-out park (`orchestrator.py:894-901`). Both acceptance behaviours
already have their end-to-end fixture tests, at the lowest layer that
observes them (the orchestrator world):
`harness/tests/test_dispatch_orchestrator.py:130`
`test_happy_path_parks_at_ready_for_merge_with_no_merge` and `:157`
`test_happy_path_merges_tears_down_closes`. Recorded decision: **no
new test** (one behaviour, one test, lowest layer — duplicating the
walk through the CLI would violate it); chunk 9's work is the record:
the orchestrator module docstring's staging sentence
(`orchestrator.py:8-10`, "…the dispatcher performs the first merge by
hand (design §17 point B)") is amended to the §7.5 text, which records
that point B's staging ended with this chunk. Design §17 point B ends
here.

### D8 — `--compressed`: the explicit marker, the refusal, the flow

**The marker** (never inferred): the chunk's own section in the
dispatch plan — the `**Covers**` block — carries a line starting
exactly `- **docs-only**` (the rest of the line is the dispatcher's
one-line justification, free text). `ParsedChunk` gains
`docs_only: bool = False`; the parser
(`prompts/dispatch_plan.py`) sets it by scanning the chunk's covers
lines for that prefix. Recorded reason for the chunk-section home over
the §1 table row: the parser reads chunk sections (`_CHUNK_HEADING` +
raw bullet lines), not the §1 table; the section is per-chunk data in
the same document; the template's single amendment line cannot document
a second grammar, so this plan and the parser docstring are the
marker's documentation.

**The refusal**: `dispatch run --compressed` against a chunk whose
`docs_only` is False raises `NotDocsOnly(Refused)` (new typed variant
in `orchestrator.py`, exit 3) from `run_dispatch` immediately after
parsing, **before any run row exists** (nothing was changed — the
exit-3 contract).

**The run-row fact**: `run` gains a `compressed` column (ledger
migration 2: `ALTER TABLE run ADD COLUMN compressed INTEGER NOT NULL
DEFAULT 0` — `_MIGRATIONS` gains `(2, (...)`) so a resume/reconcile
knows the walk shape; `Run`, `_RUN_COLUMNS`, `_run_of`, `update_run`
gain the field; `RunSpec` gains `compressed: bool = False`;
`run_dispatch` persists it with `update_run` beside `no_merge`
(`orchestrator.py:1054`). `--compressed` + `--from` is Usage (D1's
validation list; a `--from` entry never starts a compressed stage).

**The state machine**: `Transition` gains `stage: int | None = None`
and `_matches` gains the clause `row.stage is not None and
row.stage != event.stage → no match`. The six stage-bearing rows are
pinned to their stages (`PREPARED+agent_spawn/s1`,
`stage1_verified+agent_spawn/s2`, `stage2_verified+agent_spawn/s3`,
and the three `stage_verified` rows). Two new rows (cited):

    PREPARED        + agent_spawn    (stage=2) → stage2_running   — compressed mode
    STAGE2_VERIFIED + stage_verified (stage=3) → pr_open          — compressed mode

The events already carry `stage` (`orchestrator.py:449`, `:473`), so
no emitter changes on the normal path; the table simply starts using
the data. `len(TRANSITIONS)` 27 → 29. Determinism: at `PREPARED` only
`agent_spawn(1)` (normal) or `agent_spawn(2)` (compressed) is ever
emitted; at `STAGE2_VERIFIED` only `agent_spawn(3)` (normal) or
`stage_verified(3)` (compressed) — first-match stays unambiguous, and
T29 updates the table property tests' mirrors to carry the same
stage clause (not a weakening: the mirror must mirror the real
matcher).

**The flow** (in `_run_stage` with `compressed=True`, called from
`_drive`'s `PREPARED` branch when `run.compressed`): build the stage-2
prompt with the compressed note (below); spawn the implementer; verify
`verify_stage(stage=2)`; on failure the typed fail as today; on
success apply `stage_verified(2)` → `STAGE2_VERIFIED`, persist the
stage-2 evidence (unchanged), then — because the compressed stage-2
agent ships (`docs/agent_dispatch.org` §7: plan committed first, the
edits, the full gates, then the PR) — run the stage-3 **facts**
verification without a spawn:
`verify_stage(stage=3, facts, client=seams.client)` (`BranchNotPushed`,
`PrMissing`, `PrBodyEmpty` — `verify.py`'s typed findings, re-run, not
re-derived); on failure the same typed fail; on success apply
`stage_verified(3)` → `PR_OPEN`. `_drive` then walks the normal tail
(`WATCH_START` → watch → fixup → merge unless `--no-merge` → finish).
`_spec_of_run` carries `compressed` from the row so a resumed
compressed run re-enters the same branches.

**The prompt**: `build_prompt` gains `compressed_note: str | None =
None`, emitting one more part `PromptPart(kind=KIND_COMPRESSED, ...)`
(`KIND_COMPRESSED = "COMPRESSED"` in `assemble.py`) wrapped in the
marker idiom, placed between DISCIPLINE and CHUNK_PROMPT. The note's
constant text lives in `assemble.py` (§7.6). Recorded alternative
rejected: overriding the whole DISCIPLINE text would touch the shared
discipline template — a wider blast radius than one optional part.

### D9 — The read skill: exact text and its contract tests

The file is `.agents/skills/harness-read/SKILL.md` (the cross-tool
location — design §1 fact 15; `.agents/` is not gitignored). The exact
text is §7.1. Contract: frontmatter with `name` and `description`
(plain `key: value` lines — parsed with PyYAML, already a runtime
dep); the body lists **read verbs only**, all thirteen of them:
`harness version`, `harness status`, `harness milestone progress`,
`harness issue search`, `harness issue show`, `harness issue rank`,
`harness issue due`, `harness wt status`, `harness cache status`,
`harness gates status`, `harness pr status`, `harness log show`,
`harness log tail` — every one actor "agent" in design §5's table. No
write verb (`issue create/close/comment/…`, `wt create/teardown`,
`pr open/merge`, `dispatch *`, `commit make`, …) appears anywhere in
the file. T24–T26 pin the contract structurally.

### D10 — The dispatch-plan template's one-line amendment

One line added to the shared execution model of
`.artifacts/templates/dispatch-plan.md` (after item 0, the backlog
mandate), naming the agent-facing read-only verbs — §7.2 is the exact
line. The template's guidance comment stays accurate: it describes the
fill-in placeholders and the quality bar, none of which the line
touches.

### D11 — Pointer sections: AGENTS.md §7 and docs/agent_dispatch.org §10

`AGENTS.md` §7 gains one bullet after the sub-agent-dispatch bullet
(the one ending "…`scripts/stage-digest-check.sh` is the digests'
drift gate."); `docs/agent_dispatch.org` gains a top-level `* 10. The
pipeline harness (2026-12-30, #2391)` section after §9. Exact texts:
§7.3 and §7.4. Both are pointers only — no rule of either file is
restated or changed (the digests' `[src: docs/agent_dispatch.org §n]`
citations all still resolve; `stage-digest-check.sh` verifies).

### D12 — Law retirement: the ruled row is already retired; zero law-text edits

The operator's ruled design §20 row names four law texts: "the user
performs the merge on GitHub" in AGENTS §8, coding guidelines §7,
`docs/agent_dispatch.org` §2, and the dispatch-plan template. Verified
this session, **all four already carry the merge-on-green voice** —
the retirement text no longer exists at any enumerated location:

| Location | Evidence (read this session) | Voice |
|---|---|---|
| `AGENTS.md` §8 | `:316-322` "Merge on green (operator ruling 2026-12-29): … the dispatcher — and, once the pipeline harness exists, its merge verb — merges the PR itself" | new |
| `docs/coding_guidelines.org` §7 | `:274-276` "the dispatcher merges on green (operator ruling 2026-12-29; `gh pr merge --rebase` …)" | new |
| `docs/agent_dispatch.org` §2 | `:37` "the dispatcher merges on green required checks (Code Coverage included)"; `:45` "merges on green (operator ruling 2026-12-29 …)" | new |
| dispatch-plan template | `:225` "the dispatcher merges on GitHub once the required checks pass; AGENTS §8" | new |

Decision: **no law text is edited in this chunk.** The PR body lists
the ruled row with this evidence table and states its texts were
retired before this chunk landed (the acceptance's "every law edit
traces to a ruled row" holds vacuously; stage 3's diff check
(a) sees only the pointer sections and the one template line).

The dispatcher's reading also flagged the *versioning* sections'
remnant voice — `AGENTS.md:476` (§9: "after the human merges the PR
they tag the merged `main` commit…") and
`docs/coding_guidelines.org:317` (§9 counterpart). Both sit **outside
the ruled row's enumerated locations**, so per the dispatcher's
explicit instruction they are **not edited** and are recorded
out-of-scope: filed as `backlog:` issue **#2437** (documentation, p3,
effort:low, scope:existing) with the proposed fix sentence. The
tagging law itself stays intact everywhere.

## 3. Deliverables and diff estimate

| File | Change | ~Lines |
|---|---|---|
| `harness/src/harness/dispatch/scheduler.py` | new (D1, D2, D3) | 230 |
| `harness/src/harness/dispatch/usage.py` | new (D5) | 150 |
| `harness/src/harness/status.py` | new (D4, D6 fold) | 200 |
| `harness/src/harness/dispatch/orchestrator.py` | `RunSpec.compressed`, `NotDocsOnly`, compressed branches in `_run_stage`/`_drive`/`_spec_of_run`, docstring amendment (D7, D8) | 70 |
| `harness/src/harness/dispatch/ledger.py` | migration 2, `compressed` column, `Transition.stage` + pinned rows + 2 new rows, `done_chunk_ids` (D8, D2) | 90 |
| `harness/src/harness/dispatch/verify.py` | no change (the compressed stage-3 facts reuse it) — verified, not assumed | 0 |
| `harness/src/harness/cli.py` | `__main__` guard, `VERBS_STATUS`/usage/milestone-progress verbs, scheduler + status + usage + progress wiring, flag validations (D1, D4, D5, D6) | 210 |
| `harness/src/harness/issues/store.py` | `all_issues` (D6) | 15 |
| `harness/src/harness/prompts/dispatch_plan.py` | `docs_only` (D8) | 15 |
| `harness/src/harness/prompts/assemble.py` | `KIND_COMPRESSED`, `compressed_note`, the note constant (D8) | 20 |
| `harness/src/harness/config.py` | `SCHEDULER_POLL_SECONDS`, `STATUS_QUEUE_TOP` (D1, D4) | 8 |
| `harness/tests/goldens/status_summary_table.txt` | new golden | 12 |
| `harness/tests/fixtures/dispatch_world.py` | `PLAN_TEXT_DOCS_ONLY`, `make_world(plan_text=…)` | 25 |
| `harness/tests/fixtures/capturing.py` | `ClockAdvancingSleeper` (§6) | 20 |
| new `harness/tests/test_dispatch_scheduler.py` | T1–T13 + properties | 520 |
| new `harness/tests/test_dispatch_usage.py` | T17–T21 | 220 |
| new `harness/tests/test_status_view.py` | T10, T14–T16, T27 | 330 |
| `harness/tests/test_dispatch_orchestrator.py` | T24 compressed flow + refusal | 120 |
| `harness/tests/test_dispatch_ledger.py` | migration-2 + column round-trip | 40 |
| `harness/tests/test_dispatch_table.py` | T22–T23 mirror updates + pinned count | 40 |
| `harness/tests/test_prompts_dispatch_plan.py` | T19 marker parse | 30 |
| `harness/tests/test_prompts_assemble.py` | T20 compressed part | 25 |
| `harness/tests/test_dispatch_cli.py` | T2, T3, T13b | 60 |
| new `harness/tests/test_harness_read_skill.py` | T24b–T26 | 90 |
| `.agents/skills/harness-read/SKILL.md` | new (§7.1) | 45 |
| `.artifacts/templates/dispatch-plan.md` | one line (§7.2) | 1 |
| `AGENTS.md` | one bullet (§7.3) | 12 |
| `docs/agent_dispatch.org` | §10 (§7.4) | 16 |

**Estimated total: ≈ 2.3k lines**, roughly 1.5k of them tests. No
golden of the Rust UI tiers is touched (`goldens_touched: []`); the
one new golden is this package's own table fixture.

## 4. Behaviours and tests — the TDD catalogue

Ordering law: TDD, each behaviour test-written first, seen RED for the
expected reason, then GREEN; every commit standalone
(`<type>(harness): <subject> (#2391)` + body). The stage-2 order is
prompt 9.2 step 5; within it, behaviours land in the T-number order
below per area. Typed assertions only; no network (gh is always the
fake — `fixtures/gh_json.py`, the intercept runner); no sleeps (the
injected sleeper); the clock always injected (`MutableClock`,
`fixtures/capturing.py:23`).

### The scheduler

- **T1** `test_dispatch_scheduler.py::test_parse_needs_rows` — pure:
  `parse_needs(("9=8", "10=2,5"))` → `{9: {8}, 10: {2, 5}}`; malformed
  (`"9"`, `"9="`, `"=8"`, `"9=x"`, `"9=9"`) → `pytest.raises(Usage)`.
  RED: the module does not exist. GREEN: `scheduler.py` skeleton.
- **T2** `test_dispatch_cli.py::test_dispatch_run_all_ready_flag_accepted`
  — CLI: `main(["dispatch", "run", "--all-ready", "--plan", p], seams)`
  must NOT exit 4. With an empty world (nothing eligible, nothing in
  flight, nothing landed) the verb's own contract exits 3 — assert
  returncode 3. RED today: `--all-ready` is unknown → argparse → 4.
  GREEN with D1's wiring.
- **T3** `test_dispatch_cli.py::test_dispatch_run_scheduler_flag_conflicts_are_usage`
  — `--all-ready --chunk 9`, `--max-parallel 5`, `--max-parallel 0`,
  `--compressed --all-ready`, `--needs 9=8` without `--all-ready`,
  `--compressed --from watching` all exit 4 with
  `document["error"]["kind"] == "Usage"`. RED: semantic checks missing
  (the flags unknown exit 4 *for the wrong reason* — this test only
  goes GREEN once `--max-parallel 3` is *accepted*, which T2's world
  also covers; the plan states the expected-reason rule: T3 is written
  after T2 goes GREEN, so its REDs are semantic).
- **T4** `test_dispatch_scheduler.py::test_classify_chunks_deps_done_in_ledger`
  — pure: fixture `ParsedDispatchPlan` (three chunks 8/9/11),
  `done_ids={8}`, needs `{9:{8}, 11:{9}}` → 9 eligible, 11 blocked
  (blocked dep 9), 8 landed. RED: `classify_chunks` missing.
- **T5** `::test_classify_chunks_merged_pr_satisfies` — pure over
  `merged_branches={"dx/harness-git-utils"}` (the fixture heading's
  branch) → chunk 10 eligible. (The gh *read* that fills
  `merged_branches` is wired in T7; the rule is pure here.)
- **T6** `::test_classify_chunks_active_run_not_eligible` — a live run
  row id for chunk 9 → `active` list carries 9, eligible empty. RED.
- **T7** `::test_ready_chunks_reads_ledger_and_gh` — seams-level: a
  fixture ledger with a DONE row for chunk 8 and a fake gh client
  returning `state: "MERGED"` for one branch and `"OPEN"` for another;
  assert the satisfied set is exactly the rule's (typed set equality).
  RED: `ready_chunks` missing.
- **T8** `::test_child_argv_spelling` — pure:
  `child_argv(py, plan, 9, no_merge=True, milestone="m")` equals
  `[py, "-m", "harness.cli", "dispatch", "run", "--plan", str(plan),
  "--chunk", "9", "--no-merge", "--milestone", "m"]` (structural
  argv equality — the seam's contract). RED.
- **T9** `::test_scheduler_launches_ready_chunks_and_reports` —
  `ScriptedRunSpawner` (§6 fixture): two eligible chunks,
  `max_parallel=2`; both children scripted exit 0; outcome
  `started` carries both with exit 0; exit code of the verb function
  (CLI-level assertion rides T13b). RED.
- **T10** `::test_scheduler_child_failure_is_exit_one` — one child
  exit 1 → outcome `failed` carries it; the CLI maps 1 (asserted at
  CLI level in T13b). RED.
- **T11** `::test_scheduler_staggers_consecutive_launches` — two
  eligible chunks, `max_parallel=2`, `ClockAdvancingSleeper` +
  `MutableClock`: the spawner's recorded launch instants differ by
  ≥ `STAGGER_SECONDS`, and exactly one sleep of the remaining-mark
  size sits between them (`sleeper.requested == [STAGGER_SECONDS]` —
  the exact-mark rule). RED.
- **T12** `::test_scheduler_reap_then_launch_dependent` — needs
  `{11:{9}}`, only 9 eligible at entry; child 9 exits 0 and the
  harness writes its DONE row (the spawner's on-exit hook); the loop
  then launches 11. Outcome `started == (9, 11)`. RED.
- **T13** `::test_scheduler_nothing_ready_refuses` — all chunks
  blocked, none landed, none in flight → exit 3, `blocked` rows carry
  the unsatisfied dep numbers. RED.
- **T13b** `test_dispatch_cli.py::test_dispatch_run_all_ready_end_to_end`
  — CLI: the full wiring over fixture seams (fake spawner bean
  injected through… the CLI constructs `PopenRunSpawner` internally —
  decision: `_dispatch_seams` gains no spawner; `run_ready_chunks`
  takes the spawner from a new `Seams`-level field? No — keep the CLI
  seam-free: the CLI-level test asserts only the flag validations and
  the refused path (T2/T3); the loop's behavioural tests (T9–T13) call
  `run_ready_chunks` directly with injected seams, which is the lowest
  layer that observes them. T13b is therefore **dropped** — recorded:
  no CLI-level loop test, the wiring is three lines over a tested
  function.)
- **P-cap / P-stag** — the two properties, §6.

### The status view and milestone progress

- **T14** `test_status_view.py::test_milestone_progress_counts_and_orders`
  — pure: `StoredIssue` fixtures (pipeline-harness 2 open + 1 closed;
  `v0.2` 1 open; an unknown milestone 1 closed; a `None`-milestone
  issue) → rows exactly `[("pipeline-harness", 2, 1), ("v0.2", 1, 0),
  ("unknown-x", 0, 1)]` (typed tuple equality; the None-milestone
  issue in no row). RED.
- **T15** `::test_compose_status_document_parts` — pure: typed fakes
  in, payload keys `due/queue_top/milestones/worktrees/runs/prs/
  generated_at` present with the right row counts and field names
  (structural). RED.
- **T16** `::test_status_summary_rows_fixed_sections` — pure: six rows
  in the fixed order with the header pair `("section", "summary")`;
  empty world renders the zero-shape cells (typed). RED.
- **T17** `::test_status_module_is_pure` — AST scan of
  `status.py` (the `test_cli.py:171` idiom): no `subprocess` import,
  no `ImportFrom` of `harness.gh*`, no `git`/`gh` attribute calls.
  RED (module missing), GREEN with the module.
- **T18** `::test_status_json_composes_the_world` — CLI level, full
  seams: tmp issues store (`tmp_store` idiom) with rows; fixture
  ledger with one non-terminal run (+pr) and one DONE run; the
  worktree/cache/gates children scripted like `test_cli_wt.py:30-80`;
  fake gh for the lane PR facts and `pr_status`'s scripted document
  (`fixtures/pr_watch_json.py` idiom). Asserts: exit 0;
  `document["schema"] == "harness/status"`; every part present;
  `runs` carries only the non-terminal row; `prs` carries the
  scripted counts. RED: the verb does not exist (exit 4).
- **T19** `::test_status_human_matches_golden` — the same world as
  T18, human mode; `capsys` output equals
  `harness/tests/goldens/status_summary_table.txt` byte-for-byte (the
  `test_cli_wt.py:83` idiom). RED (golden missing). The golden is
  committed in the same commit as the renderer (rebase-merge
  hygiene).
- **T20** `::test_status_exit_zero_on_empty_world` — empty stores, no
  runs, no worktrees scripted → exit 0, all six sections present and
  empty. RED.
- **T21** `::test_milestone_progress_cli` — CLI: `tmp_store` rows →
  `main(["--json", "milestone", "progress"])` exit 0, schema
  `harness/milestone/progress`, rows equal the T14 expectation,
  `fetched_at` = the rows' max. RED.
- **T21b** `::test_status_prs_unknown_row_on_read_failure` — the
  scripted `pr_status` child exits nonzero-tooling → the `prs` row
  has `state: None` and the verb still exits 0. RED.

### The usage report

- **T22** `test_dispatch_usage.py::test_usage_aggregates_groups` —
  pure: hand-built `UsageRow`s across two chunks/three stages/two
  models → groups sorted by (chunk, stage, model); `attempts`,
  `retries` math (incl. a stage-0 fixup row: attempts 2 → retries 1).
  RED: module missing.
- **T23** `::test_usage_unknown_is_never_zero` — **the acceptance's
  pin.** Fixtures: (a) a lone row with `usage_json=None` → the group's
  three token fields are `None` (identity `is None`, not 0),
  `unknown_stages == 1`; (b) one known row (100/40/140) + one unknown
  → fields still `None`, `unknown_stages == 1` (poison, not partial
  sum); (c) a row whose document is
  `{"prompt_tokens": null, "completion_tokens": null, "total_tokens":
  null}` (the explicit-null shape `usage_document` writes when a
  backend returns nothing) → unknown; (d) two known rows → sums
  240/80/320. RED.
- **T24** `::test_usage_rows_reads_and_filters` — conn-level: fixture
  ledger, `record_spawn`/`record_exit` pairs (one pair with no
  `record_exit` → `usage_json NULL`), `since_started_at` filtering
  (two stamps either side). Typed row equality. RED.
- **T25** `::test_usage_report_cli` — CLI: the same fixture ledger →
  `main(["--json", "usage", "report"])` exit 0, schema
  `harness/usage/report`, rows carry the T23 expectations; and with
  `--since +1d` over `FrozenClock` only the after-row counts. RED.

### Compressed mode

- **T26** `test_prompts_dispatch_plan.py::test_docs_only_marker_parsed`
  — a fixture plan whose chunk-9 Covers block carries
  `- **docs-only**: fixture justification` parses to
  `docs_only is True`; the unmarked fixture plan stays False. RED.
- **T27** `test_prompts_assemble.py::test_compressed_note_part` —
  `build_prompt(..., compressed_note=COMPRESSED_NOTE)` yields a
  `COMPRESSED` part positioned after DISCIPLINE and before
  CHUNK_PROMPT (part-kind sequence assertion); without the note the
  part list is unchanged. RED.
- **T28** `test_dispatch_ledger.py::test_migration_2_adds_compressed_column`
  — migrate a v1 file (create with v1 statements, then run
  `migrate`), insert a row, read it back `compressed is False`;
  `update_run(compressed=True)` round-trips. RED.
- **T29** `test_dispatch_table.py` updates (see D8): the pinned count
  `== 27` → `== 29` with a cause comment; `_applicable` and the
  deny-is-total `covered` mirror gain the stage clause; `_RUN_EVENTS`
  built with `stage=row.stage`. RED: the new rows/matcher missing →
  the mirrors disagree. GREEN with D8's ledger change. **Not a
  weakening**: the mirrors must mirror the real matcher clause-for-
  clause; the walk alphabet grows (compressed walks explored), the
  end-state property is re-asserted over the larger alphabet.
- **T30** `test_dispatch_orchestrator.py::test_compressed_refuses_unmarked_chunk`
  — the world's unmarked `PLAN_TEXT` + `RunSpec(compressed=True)` →
  `pytest.raises(NotDocsOnly)`; the ledger has zero run rows (nothing
  created). RED.
- **T31** `::test_compressed_runs_stage2_only_and_merges` — the world
  built with `PLAN_TEXT_DOCS_ONLY` (the Covers block carrying the
  marker): `run_dispatch(seams, RunSpec(plan, chunk=9,
  compressed=True))` → DONE; `spawn_count("planner") == 0`,
  `spawn_count("implementer") == 1`, `spawn_count("reviewer") == 0`;
  the implementer call's prompt contains the `<<<COMPRESSED` marker
  part (the structural marker idiom, the fixup test's precedent at
  `test_dispatch_orchestrator.py:201`); exactly one merge argv; the
  stage-3 facts verification's scripted reads consumed (the world's
  `_stage3_reads` helpers serve the no-spawn verification). RED.
- **T32** `test_dispatch_cli.py::test_dispatch_run_compressed_and_from_is_usage`
  — exit 4. RED (semantic check missing after T2/T3's spellings
  exist).

### Unattended merging, the skill, the docs

- **T33** — **no new test** (D7). The acceptance evidence is
  `test_dispatch_orchestrator.py:130` (parks with `--no-merge`, zero
  merge argv) and `:157` (merges at `ready_for_merge` without it, one
  guarded merge argv, teardown, closures) — both green on this branch
  today; stage 3 re-runs them.
- **T34** `test_harness_read_skill.py::test_skill_frontmatter` — read
  `.agents/skills/harness-read/SKILL.md` (repo root resolved from
  `Path(__file__).resolve().parents[2]`); split the `---` frontmatter;
  `yaml.safe_load` → `name == "harness-read"`, `isinstance(description,
  str) and description != ""`. RED: the file does not exist.
- **T35** `::test_skill_lists_read_verbs_only` — extract every
  `` `harness …` `` backticked span from the body, normalise to
  `(noun, verb)` pairs, assert the set equals exactly the thirteen
  read verbs of D9 (set equality, not subset — a drifted verb fails
  in both directions; this is the write-verb exclusion, stated
  positively). RED.
- **T36** `::test_skill_is_not_gitignored` —
  `git -C <repo root> check-ignore -- .agents/skills/harness-read/SKILL.md`
  exits 1 (the acceptance's exact command, anchored with `-C` for
  cwd-independence; real read-only git against the actual checkout —
  the one sanctioned real-git use outside throwaway repos, because the
  acceptance names the real checkout's ignore rules). Passes vacuously
  while the file is absent (check-ignore exits 1 either way); its
  meaningful GREEN is T34's file landing — recorded, so stage 2 does
  not count it as RED evidence.
- **T37** — the law/doc edits (template line, pointer sections,
  orchestrator docstring) carry no pytest: their gate is
  `scripts/stage-digest-check.sh --self-test && scripts/stage-digest-check.sh`
  (exit 0, quoted in stage 2's report) and stage 3's diff-scope check
  (a). The commit bodies name their origins (D10–D12).

### Commit plan for stage 2 (each standalone)

1. `feat(harness): the chunk scheduler — all-ready, max-parallel, needs` (T1–T13, P-cap/P-stag)
2. `feat(harness): the usage report — unknown usage is never zero` (T22–T25)
3. `feat(harness): the status view and milestone progress` (T14–T21b, golden in the same commit)
4. `feat(harness): compressed mode — docs-only marker, refusal, stage-2-only walk` (T26–T32 incl. ledger migration + table mirrors)
5. `feat(harness): the agent-facing read skill` (T34–T36, §7.1)
6. `docs(harness): the template's read-verbs line (#2391)` (D10, §7.2)
7. `docs(plan): the pipeline-harness pointer sections (#2391)` (D11, §7.3–7.4; gate evidence in the body)
8. `docs(harness): the unattended-merge staging record (§17 point B ends)` (D7, §7.5)

No commit stages a Rust-relevant path; `git diff --cached --name-only`
is checked before every commit (prompt 9.2 step 6).

## 5. The scheduler's two properties — strategies and fixtures

Both properties live in `harness/tests/test_dispatch_scheduler.py` and
drive the **real loop** (`run_ready_chunks`) over a fully virtual
world — no model of the scheduler is tested (the property's value is
that the loop itself cannot exceed the bounds under any completion
order).

**Shared fixture (test-local):**

- `MutableClock(t0)` (`fixtures/capturing.py:23`) — the virtual now,
  stepped only by the sleeper.
- `ClockAdvancingSleeper(clock)` — new fixture in
  `fixtures/capturing.py` (design §15's "a `Sleeper` that advances a
  virtual clock"; the production analogue of
  `tokio::time::advance`): `sleep(s)` records `s` in `.requested` and
  then `clock` advances `timedelta(seconds=s)`. (The precedent,
  `TickingSleeper` at `test_dispatch_admission.py:43`, records
  without advancing — promotion of the pattern, not a reuse, so the
  loop terminates in virtual time.)
- `ScriptedRunSpawner` — the `ChunkRunSpawner` fake:
  `spawn(argv)` parses `--chunk` from argv, records
  `(chunk, clock.now())` in `.launches`, appends the current live
  count to `.live_history`, and returns a handle whose `poll()`
  returns `None` until `clock.now() >= start + duration` (the chunk's
  scripted duration), then its scripted exit code; an `on_exit`
  hook (the `dispatch_world.py` playbook idiom) writes the chunk's
  DONE row into the fixture ledger so dependents become ready — the
  "random completion orders" of the acceptance.
- Plan fixture: a five-chunk plan (chunks 1–5 of the fixture world's
  heading shape), needs forming the chain `2→1, 3→2, 4→3, 5→4` so
  readiness unblocks in order as children complete.

**P-cap — `test_scheduler_cap_property`:**

    @given(
        durations=st.lists(st.tuples(st.integers(min_value=1, max_value=4),
                                     st.integers(min_value=1, max_value=1800)),
                           min_size=3, max_size=8),
        max_parallel=st.integers(min_value=1, max_value=MAX_LIVE_SESSIONS),
    )

The drawn list assigns (chunk, duration) in chunk order. Drive
`run_ready_chunks` to termination (bounded naturally: every child
completes once the virtual clock passes its duration; each loop step
advances the clock by ≥ 1 s — the poll or the stagger mark). Then
assert: `max(spawner.live_history) <= max_parallel` (and
`<= MAX_LIVE_SESSIONS` — implied by the strategy's bound, asserted
anyway), and every recorded launch's chunk had all deps DONE in the
ledger at its launch instant (the spawner snapshots
`frozenset(done_chunk_ids(ledger))` per launch; the assertion replays
the chain rule). The non-vacuity guard the reviewer reads (prompt 9.3
(d)): the strategy's `min_size=3` and the chain guarantee at least
three launches in every generated run, and the test asserts
`len(spawner.launches) == len(durations)` — a scheduler that never
launches fails the property.

**P-stag — `test_scheduler_stagger_property`:**

    @given(durations=st.lists(..., min_size=2, max_size=6),
           max_parallel=st.integers(min_value=2, max_value=MAX_LIVE_SESSIONS))

Same fixture; after the run,
`all((t2 - t1).total_seconds() >= STAGGER_SECONDS for t1, t2 in
zip(spawner.launch_instants, spawner.launch_instants[1:]))` —
consecutive starts ≥ 180 s apart on the virtual clock — plus
`all(s >= STAGGER_SECONDS or s == pytest.approx(<remaining-mark>) for s
in sleeper.requested)` (every sleep is either a full stagger or the
exact remaining mark, never a fractional under-wait).

## 6. Exact texts

### 7.1 `.agents/skills/harness-read/SKILL.md` (new, complete text)

    ---
    name: harness-read
    description: Read-only facts about the taskboard repository through the pipeline harness CLI - project status, the issue cache, ranked work, worktrees, build-cache dirs, gate locks, PR check state, and the dispatch log. Use instead of calling gh or git for these facts.
    ---

    # harness-read — the taskboard pipeline harness's read-only surface

    These verbs are read-only: they write nothing to GitHub, git, or the
    worktrees, and are safe to call from any stage agent. Every verb
    speaks `--json` (as the first argument: `harness --json <verb>`):
    one JSON object with `"schema": "harness/<noun>/<verb>"` and
    `"v": 1`; consumers match on the schema string. Without `--json`
    each verb renders a human table. Cached reads carry their
    `fetched_at`.

    Exit codes: 0 ok/checked-condition holds, 1 checked-condition unmet,
    2 pending, 3 refused, 4 usage, 5 could-not-check.

    ## Verbs

    - `harness version` - the package version and resolved config seam
      (repository slug, main checkout, harness home); the smoke verb.
    - `harness status` - the one-screen project state: issues due, the
      top of the ranked queue, milestone progress, worktrees with class
      and cache warmth, runs in flight, PRs with their check state.
    - `harness milestone progress` - open and closed issue counts per
      milestone, from the issue cache.
    - `harness issue search <q>` - cached issues matching a substring.
    - `harness issue show <n>` - one cached issue with its labels,
      milestone, and enrichment.
    - `harness issue rank [--top N]` - the deterministic actionable
      ranking (tier cascade, then milestone/priority/effort/age).
    - `harness issue due [--now <iso>]` - open issues whose next look
      is due, each with its typed reason.
    - `harness wt status` - the worktree table: class, branch, dirt,
      unique commits, push state, PR, lease, target-dir size and warmth.
    - `harness cache status` - the per-branch build-cache table
      (size, warmth, used-by, the doctor's display class).
    - `harness gates status` - both gate scripts' lock state and
      MemAvailable reading on one screen.
    - `harness pr status <n>` - one PR's check state as the typed
      document (counts, per-check rows, failed excerpts).
    - `harness log show --run <id>` / `harness log tail` - the JSONL
      event log of a run / the latest events.

    There is no `--help` discovery surface; this file is the verbs'
    documentation.

(The em-dashes are written as ` - ` above to keep the file ASCII —
recorded: the file's own text uses plain hyphens; the frontmatter
description avoids characters outside YAML's plain scalar comfort
zone. Stage 2 copies the block verbatim.)

### 7.2 `.artifacts/templates/dispatch-plan.md` — the one line

Inserted into the **Shared execution model**, immediately after item 0
(the backlog-mandate paragraph), as its own paragraph:

    **Agent-facing read verbs (#2391)**: stage prompts hand agents the
    read-only fact surface once — `harness version`, `harness status`,
    `harness milestone progress`, `harness issue search/show/rank/due`,
    `harness wt status`, `harness cache status`, `harness gates
    status`, `harness pr status`, `harness log show/tail` — documented
    in `.agents/skills/harness-read/SKILL.md`; a prompt references the
    skill instead of restating the verbs' documentation.

### 7.3 `AGENTS.md` §7 — the pointer bullet

Inserted after the sub-agent-dispatch-discipline bullet (the one
ending "`scripts/stage-digest-check.sh` is the digests' drift gate."):

- **The pipeline harness (2026-12-30, #2391)**: the dispatch
  protocol's mechanical duties run as a script — the `harness/`
  package at the repository root. `harness dispatch
  run/status/resume/finish/abort` drives a chunk through the three
  stages, admission (cap + stagger), the CI watch, the merge on green,
  the at-merge closures and the teardown; `harness status`,
  `harness usage report` and `harness milestone progress` report.
  What stays human: the acceptance gates before dispatch (design, UX
  rulings, the chunking decision), the dispatch decision itself, and
  every operator ruling this file records. The agent-facing read-only
  surface is the workspace skill
  `.agents/skills/harness-read/SKILL.md`. Design:
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`;
  dispatch:
  `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`.

### 7.4 `docs/agent_dispatch.org` — new §10 (after §9)

    * 10. The pipeline harness (2026-12-30, #2391)

    The mechanical duties this file assigns to the dispatcher — the
    admission caps and staggers (§2), the CI watch and the merge on
    green, the teardown and the at-merge closures (§2), stage-exit
    verification and resume-over-redo (§3, §4) — run as =harness
    dispatch= commands from the =harness/= package (pipeline-harness
    chunks 8-9). What stays human: the acceptance gates before
    dispatch (design, UX rulings, the chunking decision), the choice
    of what to dispatch and when, and every operator ruling this file
    records. The agent-facing read-only surface is the workspace skill
    =.agents/skills/harness-read/SKILL.md=; =harness status=, =harness
    usage report= and =harness milestone progress= are the reporting
    verbs. Design:
    =.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md=;
    dispatch:
    =.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md=.

### 7.5 `orchestrator.py` module docstring — the staging record

The bullet at `orchestrator.py:7-10` is reworded to:

    - The harness merges ONLY through chunk 5's guarded ``pr merge`` —
      never around it, never with a pending or failing check;
      ``--no-merge`` parks at ``ready_for_merge``. The §17 point-B
      staging (first merge by hand) ended with chunk 9 (#2391): the
      default is the unattended merge through the same guards.

### 7.6 The compressed prompt note (the `KIND_COMPRESSED` part's text)

    Compressed mode (docs/agent_dispatch.org §7): this chunk is marked
    docs-only in the dispatch plan, so one stage does all three —
    write the chunk plan first and commit it, then the edits, then the
    full gates, then the PR. State the compression choice in the plan.

## 7. Acceptance checklist → evidence map (stage 3's list, dispatch-plan §10)

| Acceptance item | Evidence |
|---|---|
| Scheduler property tests (cap under random completion orders; stagger between consecutive starts) | P-cap / P-stag (§5) |
| `harness status --json` one document, one schema string, parts' data | T18 (+T15 structural) |
| one golden one-screen table | T19, `goldens/status_summary_table.txt` |
| no function in `status.py` calls git or gh | T17 AST + stage 3's grep |
| usage report's null policy pinned | T23 (+T25 at the CLI) |
| `milestone progress` typed rows from the cache | T14, T21 |
| end-to-end: merges at `ready_for_merge` without `--no-merge` / parks with it (one test each) | existing `test_dispatch_orchestrator.py:130` and `:157` (D7) |
| `--compressed` refuses an unmarked chunk | T30 |
| skill frontmatter `name`+`description`; read verbs only; `git check-ignore … ` exits 1 | T34, T35, T36 |
| `stage-digest-check.sh --self-test` and the run green after the law edits | stage 2 gate evidence (§4 commit 7); zero law edits — §3 |
| template amendment one line; guidance comment stays accurate | D10 (§7.2); stage 3 item (h) |

## 8. Risks

1. **The transition-table mirror updates (T29)** touch the house's
   strongest property tests. Mitigation: the mirrors change clause-
   for-clause with `_matches` (stage), the walk alphabet *grows*, and
   the pinned-count change carries a cause comment; stage 3 reviews
   T29's diff specifically (prompt 9.3 (a)/(e) spirit).
2. **T18's fixture world is the widest assembly yet** (issues store +
   ledger + worktree/cache/gates children + two gh shapes). Mitigation:
   every piece is an existing fixture idiom (`test_cli_wt.py`,
   `fixtures/pr_watch_json.py`, `tmp_store`); the status wiring
   reuses `_wt_lanes` unchanged.
3. **Property-test runtime**: bounded by construction (durations ≤
   1800 virtual seconds, ≤ 8 children, poll 30 s) — worst case a few
   hundred loop steps per example; hypothesis's default 100 examples
   keeps the suite well under its current budget. If the suite slows,
   `@settings(max_examples=50)` on the two properties is the recorded
   fallback (never blanket deadline extensions).
4. **Migration 2 on real ledgers**: `ALTER TABLE … ADD COLUMN …
   DEFAULT 0` is safe under SQLite and `migrate()`'s ordered
   application (`ledger.py:116-138`); T28 pins the v1→v2 path.
5. **`python -m harness.cli` in the child**: works only where the
   package is installed (the `uv run` venv — the only sanctioned
   invocation context); a broken child surfaces as a nonzero child
   exit reported by the scheduler, never as a silent skip.
6. **The status verb shells one `pr_status` child per in-flight run's
   PR** — bounded by in-flight runs (≤ 3 by the resource law), each a
   fast `--json` read; the unknown-row fallback keeps a stuck child
   from failing the report.
