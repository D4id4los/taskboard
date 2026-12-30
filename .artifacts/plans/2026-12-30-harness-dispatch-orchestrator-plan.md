# [Plan] Harness chunk 8 — Dispatch orchestrator (`dx/harness-dispatch`, #2390)

Stage-1 plan for dispatch chunk 8 of the pipeline-harness implementation
plan (`.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
§9 — the stage prompts live there verbatim and are cited, not rewritten;
§1 carries the shared execution model and the hand-off-block law).
Normative origin: design plan
`.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` §13 (this
chunk, normative), §1 facts 5, 6, 8, 9, 17, §3 (P1–P9), §4 (layout,
module law), §9, §10, §12 (the seams this chunk calls), §15 (testing
strategy), §16 (safety posture), §17 Q4 and Q5, §20 (law retirement).
Worktree:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-dispatch`,
branched off fetched `origin/main` (chunks 1–7's modules present; the
precondition check passed before this file was written).

## 0. Scope and deliverable

Chunk 8 delivers, per dispatch §9 "Covers":

1. `harness/src/harness/dispatch/ledger.py` — the SQLite ledger (runs,
   stage runs, events) and the state machine with its transition table
   (§4, §5 of this plan).
2. `harness/src/harness/dispatch/admission.py` — the doctor, the memory
   floor, the live-session cap, the 180-second stagger; typed refusals
   (§7).
3. `harness/src/harness/dispatch/agents.py` — the `AgentRunner`
   protocol, `OpencodeRunner` (the verified flag set; the S2 findings,
   §3), and `ZcodeRunner` (S1 passed with a recorded caveat, §2).
4. `harness/src/harness/dispatch/verify.py` — the typed findings per
   stage; the package gates re-run by the harness itself; the
   Rust-relevant path through `scripts/run-quality-gates.sh` (§9, §10).
5. `harness/src/harness/gates/quality.py` — the four package-gate
   commands and the Rust-relevant suite gate as typed, recording-covered
   calls (§9).
6. `harness/src/harness/dispatch/orchestrator.py` — the loop, the fixup
   loop, the `merging` state (`--no-merge` parks at `ready_for_merge`;
   design §13, §17 point B), `--milestone <title>` (ensure-and-assign,
   §12), `finish` (at-merge closures through the GitHub layer, then
   teardown, §11), `resume` (reconciliation, §6), `abort` (§8).
7. `harness/src/harness/dispatch/closures.py` — the `Closes #N` grammar
   and the at-merge closure loop (§11).
8. The roster files — `.opencode/agents/harness-{planner,implementer,
   reviewer,fixer}.md` with the frontmatter of design fact 23 and the
   Q4 models (committed; `.opencode/` is not gitignored) and the roster
   table in `config.py` (§10).
9. CLI wiring for `harness dispatch run · status · resume · finish ·
   abort` (§13 of this plan's test list; the verb-table pin extended in
   place).

**Explicit non-goals** (dispatch §9): no unattended *scheduling* (chunk
9's `--max-parallel`; the merge-on-green path itself IS this chunk, with
the chunk-8 supervised run staged behind `--no-merge` — design §17
point B); no compressed mode (chunk 9); no credential scrubbing of the
agent environment (Q5: the switch-off is chunk 11); no re-implementation
of anything the wrapped scripts do (P2); no stacked-PR rebase verb
(chunk 10's `git rebase-stack` — this chunk's conflict path uses chunk
5's `pr rebase` only).

## 1. Recorded facts (anchored, read on this worktree)

- **Seams already exist**: `SubprocessRunner` (`harness/src/harness/
  runner.py:36`, `RealRunner`/`FakeRunner`, `RunResult` argv-carrying),
  `Clock` (`clock.py:13`, `FrozenClock`), `Sleeper` (`sleep.py:15`,
  `SystemSleeper`; `RecordingSleeper` at `tests/conftest.py:33`), the
  event store (`logstore.py` — `EventKind.STATE_TRANSITION` already in
  the nine-kind enum at `logstore.py:40`, the >4 KiB spill at
  `logstore.py:28`), typed errors (`errors.py:13` ExitCode, `:57`
  Refused, `:44` `detail()`), the retry idiom (`gh/client.py:282`
  `_retry`), the gate-status parser (`gates/status.py:38`
  `parse_gate_status`, the `lock is HELD:` contract), the doctor seam
  (`worktrees/doctor.py:37` `check`, current-copy discipline), the
  guarded lifecycle (`worktrees/lifecycle.py:343` `create`, `:424`
  `prewarm`, `:274` `teardown` — the only removal code), the lease
  identity triple (`worktrees/leases.py:52` `identity_for`, `:150`
  `is_live`), `/proc` scanning (`worktrees/proc_scan.py:22`
  `scan_cwds`), the PR wrappers (`pr/watch.py:344` `pr_wait` typed
  outcomes, `:409` `pr_rebase`, `RebaseConflict` at `:398`), the bundle
  (`pr/bundle.py:150` `pr_bundle`), the merge guard (`pr/merge.py:226`
  `pr_merge` — snapshot-first, `merge_argv` at `:159` the only merge
  argv in the package), merge watch (`pr/merge_watch.py:72`
  `pr_watch_merge`), the gh issue verbs (`gh/issues.py:538` `issue_close`
  — evidence comment first, marker-idempotent), the milestone verbs
  (`gh/milestones.py:132` `milestone_create` idempotent by title,
  `:190` `issue_milestone_set`), the ruleset read (`gh/rulesets.py:55`
  `required_contexts`), the prompt assembler (`prompts/assemble.py:65`
  `build_prompt` — the marker idiom, the fixed part order), the fixup
  template (`templates/prompts/fixup.md` — chunk 7 built it, `{bundle}`
  and `{pr_url}` fields), the dispatch-plan parser
  (`prompts/dispatch_plan.py:211` `parse_dispatch_plan`, `ParsedChunk`
  carries the heading's issue number), the hand-off-block parser
  (`dispatch/report_block.py:419` `parse_stage_report`,
  `ReportMissing`/`ReportMalformed` by name), the SQLite idiom
  (`issues/store.py:199` `connect`, `:220` `migrate`, WAL +
  `busy_timeout`, versioned `schema_version`), the declarative CLI
  table (`cli.py` `VerbSpec`, `VERBS` merged dict, `_Parser.error` →
  usage 4).
- **Tests that must not break**: every file under `harness/tests/`.
  Two pins extend in place, never weaken: the exact-set verb-table pin
  in `tests/test_cli.py` and the module-law AST scan
  (`test_cli_module_imports_no_subprocess` — the new dispatch verbs
  wire library functions only). The chunk-4 worktree tests
  (`test_lifecycle_create.py` et al.) pin the create/prewarm/teardown
  argv and guard order — the orchestrator calls those functions, never
  their argv.
- **Fixture idioms**: `tests/fixtures/git_repo.py:93`
  `make_repo_pair(tmp_path, doctor_exit=0)` — upstream + clone wired by
  local path, `origin/main` moved via `update-ref`, a fake
  `worktree-doctor.sh` whose exit the test picks; `git`/`git_out`
  helpers; `fixtures/recording.py:16` `RecordingRealRunner` (delegates
  for real, records every argv); `fixtures/pr_watch_json.py`
  `status_document`/`check_row`/`excerpt_row` (the script's wire
  shapes as data); `fixtures/capturing.py`.
- **The opencode provider table already names the measured keys**:
  `llm/providers.py:22` `usage_key = "part.tokens"`, `:75-82` — the
  text at `part.text` on the text-type event line, the tokens at
  `part.tokens` on the step-finish line; the alias mapper
  (`llm/runner_backend.py:139` `_token_usage_of_aliases`: OpenAI names
  first, then opencode's `input`/`output`/`total`).
- **Chunk 7's capability probe report** (`.artifacts/reports/
  2026-12-30-harness-llm-probe-report.md`): `opencode run --format
  json --model zai-coding-plan/glm-5.3-flash <prompt>` verified live
  today, exit 0, usage extractable, 14.6 s; the same for
  `lmstudio/glm-4.7-flash` (280 s — the local server is slow but
  usable). The `zai-coding-plan` provider is configured in opencode on
  this box (the operator completed `opencode auth login` — design fact
  24's operator action has happened).
- **The shared execution model** (dispatch §1): the resource law's cap
  of 3, the ≥3-minute stagger, the §2 suite slot, the stage-3 scope
  ending at PR-open, the dispatcher's CI watch — this chunk turns each
  of those sentences into a mechanism; §20's chunk-8 rows name the law
  text they retire.

## 2. Spike S1 — zcode on this box (record before any runner design)

**Command and outcome trail** (scratch root `/var/tmp/zcode-s1`, never
`/tmp`):

1. `ls /home/viktoria/bin/ZCode-4.2.1-linux-x64.appimage` — present,
   265,472,173 bytes, 2026-12-17.
2. `<AppImage> --appimage-extract` into `/var/tmp/zcode-s1/` →
   `squashfs-root/` with `zcode` (228,605,256-byte ELF, Electron),
   `zcode-cli -> zcode` (the payload ships the symlink), and
   `resources/glm/` carrying `.node-bundle-meta.json`
   (`"runtime": "electron-node"`, `"entry": "zcode.cjs"`, `"source":
   "apps/zcode-cli/packages/cli/dist/zcode.cjs"`) plus
   `resources/glm/zcode.cjs` (16,198,741 bytes) and
   `resources/glm/node-runtime/`.
3. Bare `./zcode --version` under the extracted tree — aborted by the
   `chrome-sandbox` SUID check exactly as design fact 6 records
   (`FATAL:sandbox/linux/suid/client/setuid_sandbox_host.cc:166`).
4. `./zcode --no-sandbox --version` and `./zcode-cli --no-sandbox
   --version` (the symlink already in the payload) — both reach the
   Electron **main** process (crash-capture, deep-link registration
   logs) and exit 0 without a version line: argv[0] alone does not
   route to CLI mode from an extracted tree outside the desktop app.
5. **The scriptable entry point** (verified):
   `ELECTRON_RUN_AS_NODE=1 ./zcode resources/glm/zcode.cjs --version`
   → `0.18.4`, exit 0. Running the Electron binary as Node with the
   bundled CLI bundle is the headless entry point outside the desktop
   app.
6. `--help` (same entry point) confirms the documented flags on
   0.18.4: `-p/--prompt <text>`, `--cwd <path>`, `--mode <mode>`
   ("default: yolo for --prompt"), `--disallowed-tools <tools...>`,
   `--resume <sessionId>` ("sess_..."), `--no-color`, `--json`
   ("machine-readable JSON where supported"), `login [zai|bigmodel]`.
   `--output-format` does not appear in the help text but is accepted
   (probe below) — the CLI source (`packages/cli/src/prompt-command.ts`
   in `~/src/ZCode`, v3.18.2, which the bundle is built from) says at
   its head: "An explicit --output-format wins over the older --json
   flag".
7. **Credential location** (never read, never printed): with the
   isolated data dir (`HOME=USERPROFILE=ZCODE_DATA_BASE_DIR=/var/tmp/
   zcode-s1/home`) a minimal headless prompt fails typed and cleanly —
   exit 1, **empty stdout**, stderr exactly
   `Error: Select a model before sending a message (traceId: <uuid>)`.
   The desktop app's own credential store sits under `~/.zcode/v2/`
   (file names observed only: `credentials.json`,
   `credentials.json.keyring.lock`, `provider_config.json`). The
   headless CLI therefore reads its model credentials from its own
   data base dir, which an operator prepares once (`zcode login zai`
   inside it, or a personal provider config per the CLI's
   `03-config.md`) — the harness never touches any of it (P10).
   Recorded as backlog issue **#2430**.
8. **JSON output shape** — pinned from the shipped bundle's own source
   (the live success call is not executable on this box: no model
   credentials exist in any data dir the harness may use; see 7):
   `--output-format json` emits ONE object
   `{sessionId, traceId, turnId?, response, turnResponses? (only
   multi-turn), usage? (<ModelUsage>: inputTokens, outputTokens,
   totalTokens, cacheReadTokens, cacheWriteTokens, reasoningTokens —
   each optional), eventCount, workspaceHookTrust?, projection: {status,
   turnCount, totalTokenCount, contextUsed, contextWindow}}`
   (`packages/cli/src/prompt-command.ts:410-437`); `stream-json` emits
   event lines plus a final `type: "result"` line with the **same**
   fields (`:388-406`). Exit 0 on success; errors go to stderr as
   `Error: <msg> (traceId: <uuid>)` with exit 1 (measured at 7).

**Verdict: S1 PASSES with a recorded caveat.** The entry point is
reachable from a script (the dispatch message's fallback branch — "the
entry point cannot be reached" — does not apply), the flags are
verified on the shipped build, the failure mode is typed, and the
success shape is pinned from the bundle's own source. The caveat: the
live model round-trip is pending the operator's one-time
`zcode login` inside the configured data dir (#2430). **The chunk ships
`ZcodeRunner`** with tolerant parsing (a usage field the document does
not carry is stored as `null`), and the roster defaults to opencode
(S2's live-verified runner) until the first real zcode run proves the
pinned shape.

## 3. Spike S2 — opencode event shapes (record before any runner design)

1. `opencode --version` → 1.18.32 (fact 5's version).
2. `opencode run --help` — the flag contract exactly as fact 5:
   positional `message..` (array), `-m/--model provider/model`,
   `--agent`, `--variant`, `--format json` (choices default/json),
   `-s/--session <id>`, `-c/--continue`, `--fork`, `--title`,
   `-f/--file`, `--dir`, `--auto`, plus `--port`, `-i/--interactive`,
   `-u/-p` basic-auth for `--attach`. **No stdin flag exists** — the
   prompt is a positional argument, which is how chunk 7's probe passed
   its prompt (report appendix: the prompt is the trailing positional
   element of the argv).
3. **Multi-KB prompt passing**: one positional argument. Linux
   `MAX_ARG_STRLEN` caps a single argv element at 128 KiB; the largest
   prompt this chunk assembles (discipline template 5.6 KB + chunk-8.3
   prompt 8.9 KB + evidence block) stays under ~20 KiB. The runner
   guards the ceiling: a prompt over `PROMPT_MAX_BYTES` (120 KiB,
   config) is a typed `Usage` refusal **before any spawn** (D13).
4. **Live event measurement** (throwaway dir `/var/tmp/oc-s2`, LMStudio
   reachable at `127.0.0.1:1234`, HTTP 200 on `/v1/models`): one
   minimal `opencode run --format json --dir /var/tmp/oc-s2 …` failed
   (exit 1, one JSON line) with the shape
   `{type: "error", timestamp, sessionID, error: {name: "UnknownError",
   data: {message, ref}}}` — **`sessionID` (prefix `ses_`) is carried
   even on the failure event**; exit 1 with the same shape for an
   explicit `--model lmstudio/qwen/qwen3.5-9b`. A plain
   `curl /v1/chat/completions` against the same server returns a
   zero-character reply with valid usage keys — the LMStudio server is
   currently failing *generation* server-side, independent of
   opencode. Not a contract finding.
5. **The success shapes are already measured and committed**: chunk 7's
   capability probe ran `opencode run --format json --model
   zai-coding-plan/glm-5.3-flash` live today, exit 0, and extracted
   usage (`prompt_tokens`/`completion_tokens`/`total_tokens` per the
   report's row) — through `part.text` (final text) and `part.tokens`
   (step-finish tokens, `input`/`output`/`total` aliases) exactly as
   `llm/providers.py:22,75-82` records. The session id field name is
   `sessionID` (measured at 4).

**Verdict: S2 PASSES.** Prompt = trailing positional; session id =
`sessionID`; final text = `part.text` on the last text-type event;
usage = `part.tokens` on the step-finish event (aliases
`input`/`output`/`total`, OpenAI names accepted); a field the events do
not carry is stored as `null` and the parser is tolerant by
configuration (the chunk-7 `RunnerBackend` machinery, reused — D6).
`OpencodeRunner` is the default runner.

## 4. Ledger DDL and typed rows (decision D1)

`dispatch/ledger.py` mirrors the `issues/store.py` idiom: `connect(path)`
(SQLite, `journal_mode=WAL`, `busy_timeout=5000`), `migrate(conn)`
(versioned `schema_version` table, `SCHEMA_VERSION = 1`), typed frozen
rows. Home: `<harness_home>/ledger.db` (design §6's layout; mutable
state outside the checkout).

```sql
CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);

CREATE TABLE IF NOT EXISTS run (
    run_id         TEXT PRIMARY KEY,      -- uuid4().hex (D2)
    plan_path      TEXT NOT NULL,
    plan_sha256    TEXT NOT NULL,
    chunk_id       INTEGER NOT NULL,
    branch         TEXT,
    worktree       TEXT,
    target_dir     TEXT,
    pr             INTEGER,
    state          TEXT NOT NULL,         -- the §5 table's states
    verified_sha   TEXT,                  -- the HEAD stage 3 verified (HeadDrifted's expected)
    no_merge       INTEGER NOT NULL DEFAULT 0,
    milestone      TEXT,
    fixup_attempts INTEGER NOT NULL DEFAULT 0,
    error_reason   TEXT,
    created_at     TEXT NOT NULL,
    updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS stage_run (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id          TEXT NOT NULL REFERENCES run(run_id),
    stage           INTEGER NOT NULL,     -- 1 | 2 | 3
    attempt         INTEGER NOT NULL,     -- 1-based per stage
    agent_kind      TEXT NOT NULL,        -- planner | implementer | reviewer | fixer
    model           TEXT,
    session_id      TEXT,                 -- opencode sessionID / zcode sessionId; null until parsed
    pid             INTEGER,              -- recorded BEFORE wait() (D8)
    boot_id         TEXT,                 -- the lease identity triple (leases.py:52)
    startticks      INTEGER,
    started_at      TEXT NOT NULL,
    ended_at        TEXT,
    exit_code       INTEGER,
    usage_json      TEXT,                 -- TokenUsage document or NULL
    transcript_path TEXT,                 -- <home>/runs/<run_id>/transcripts/<stage>-<attempt>.txt
    report_path     TEXT                  -- the parsed hand-off block's file, when spilled
);
CREATE INDEX IF NOT EXISTS idx_stage_run_run ON stage_run(run_id, stage, attempt);

CREATE TABLE IF NOT EXISTS event (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    ts        TEXT NOT NULL,
    event_id  TEXT NOT NULL,
    kind      TEXT NOT NULL,
    actor     TEXT NOT NULL,
    data_json TEXT NOT NULL,
    run_id    TEXT,
    chunk_id  TEXT,
    stage     INTEGER
);
```

`event` is the run-scoped mirror of the JSONL log (design §13 "event
(mirrored into the JSONL log)"): every ledger append makes the JSONL
line first (P5 — the log of record, written via `logstore.append` with
the same `make_event` document), then inserts the row. Readers use
`harness log show` (JSONL); the ledger table serves the status verb's
joins. **D3**: the sink order is JSONL first, ledger row second.

Typed rows `Run` and `StageRun` are frozen dataclasses with
`from_row`/`to_row` helpers; `usage_json` carries the
`llm/client.py:133 usage_document` spelling. A `Run` row for
(plan_sha256, chunk_id) is unique — `get_or_create_run` refuses a
second row for the same (plan_sha256, chunk_id) pair unless the
existing one is terminal (then a fresh `run_id` is minted; the old row
stays as history — closing an issue is the archive, not deletion, the
AGENTS §7 posture applied to runs).

## 5. The transition table (decision D4) — state × event → state

`RunState` is a `StrEnum`; events are the typed variants of
`DispatchEvent` (`prepare_done`, `agent_spawn(stage)`,
`stage_verified(stage)`, `fail(reason)`, `abort`, `pr_opened`,
`watch_start`, `watch_outcome(green|failing|conflict|timeout)`,
`fixup_spawned`, `fixup_pushed`, `fixup_exhausted`, `merge_start`,
`merge_confirmed`, `finish_start`, `teardown_done`). Every row carries
a `cite` naming the law section it implements. The table is module
data — a tuple of `Transition(state, event, next, cite)` rows;
`apply_transition(conn, store, clock, run_id, event)` validates the
pair, refuses anything unlisted with the typed `TransitionDenied`
(a `Refused` subclass), writes the new state + `updated_at`
**committed first**, and appends the `state.transition` event
(from, to, event kind) to both sinks (D3). Write-before-apply is
structural: the caller performs the effect the new state enables only
after `apply_transition` returned.

| State (from) | Event | State (to) | Law the row cites |
|---|---|---|---|
| ADMITTED | prepare_done | PREPARED | docs/agent_dispatch.org §6 (pre-warm before stage 2 is the dispatcher's duty; #1185 start-point law lives in chunk 4's `create`) |
| ADMITTED | fail(reason) | FAILED | design §13: "a doctor refusal fails the run before anything is created"; agent_dispatch §2 |
| PREPARED | agent_spawn(1) | STAGE1_RUNNING | agent_dispatch §2 (spawn), §5 (assembled prompt: discipline + chunk prompt) |
| STAGE1_RUNNING | stage_verified(1) | STAGE1_VERIFIED | agent_dispatch §3 (stage-exit verification) |
| STAGE1_RUNNING | fail(reason) | FAILED | agent_dispatch §3 (a finding is typed evidence, never a crash) |
| STAGE1_VERIFIED | agent_spawn(2) | STAGE2_RUNNING | agent_dispatch §3 (evidence handoff, operator ruling 2026-12-07) |
| STAGE2_RUNNING | stage_verified(2) | STAGE2_VERIFIED | agent_dispatch §3 |
| STAGE2_RUNNING | fail(reason) | FAILED | agent_dispatch §3 |
| STAGE2_VERIFIED | agent_spawn(3) | STAGE3_RUNNING | agent_dispatch §2 (stage-3 scope: rebase, review, push, PR-open) |
| STAGE3_RUNNING | stage_verified(3) | PR_OPEN | agent_dispatch §2: "a stage-3 agent's scope ENDS at PR-open" |
| STAGE3_RUNNING | fail(reason) | FAILED | agent_dispatch §3 |
| PR_OPEN | watch_start | WATCHING | agent_dispatch §2 (the dispatcher owns the CI watch) |
| WATCHING | watch_outcome(green) | READY_FOR_MERGE | operator ruling 2026-12-29 (design §13: a **check state**, not a gate — every required check green ∧ mergeStateStatus CLEAN ∧ head == verified SHA) |
| WATCHING | watch_outcome(failing) | FIXUP_RUNNING | design §13 (the fixup loop: Failing(bundle) → fixup agent); agent_dispatch §2 |
| WATCHING | watch_outcome(conflict) | FIXUP_RUNNING | design §13 (BehindOrDirty → pr rebase → RebaseConflict → fixup with the rebase task) |
| WATCHING | watch_outcome(timeout) | FAILED | design §13 (PendingTimeout → failed(watch_timeout) with the PR URL; resume re-enters at watching) |
| FIXUP_RUNNING | fixup_pushed | WATCHING | design §13 (pr watch again) |
| FIXUP_RUNNING | fixup_exhausted | FAILED | design §13 (at most three attempts) |
| FIXUP_RUNNING | fail(reason) | FAILED | design §16 (typed refusals; a fixup agent's crash is evidence) |
| READY_FOR_MERGE | merge_start | MERGING | design §13, §10, §16: the ONLY run-path edge out of ready_for_merge, through pr merge's guards (operator ruling 2026-12-29) |
| MERGING | merge_confirmed | MERGED | design §10 (watch-merge confirms MERGED, records the merge commit) |
| MERGING | fail(reason) | FAILED | design §10 (MergeRefused et al. are typed; never retried) |
| READY_FOR_MERGE | merge_confirmed | MERGED | design §13 (`dispatch finish` "verifies a merge that already happened: pr watch-merge → …"); **finish-path only** — see D5 |
| MERGED | finish_start | FINISHING | agent_dispatch §2 (the dispatcher owns teardown and the at-merge closures) |
| FINISHING | teardown_done | DONE | agent_dispatch §2; AGENTS §8 (guarded teardown, anchored removal) |
| FINISHING | fail(reason) | FAILED | design §16 (a teardown guard refusal is a typed refusal; resumable) |
| any state | abort | ABORTED | design §13 ("stops only the children the harness itself started (by pid) and removes nothing") |

**The property** (design §13/dispatch §9 acceptance): every walk from
ADMITTED following table rows ends in `{DONE, FAILED, ABORTED,
READY_FOR_MERGE}`; no walk reaches MERGING except through
READY_FOR_MERGE's `merge_start`; MERGED is reachable only from MERGING
or from READY_FOR_MERGE's finish-path `merge_confirmed`. The deny set
(totality): every `(state, event)` pair not in the table refuses.

**D5 — reconciling the "exactly two outgoing edges" trap** (dispatch
§9 stage-3 prompt 8.3, item (a)): on the **run path**,
READY_FOR_MERGE's outgoing edges are exactly `merge_start` (through the
guards) and the `--no-merge` park (staying put — not an edge). The
finish-path `merge_confirmed` edge is a separate verb's reconciliation
of an externally made merge (design §13's `dispatch finish`
sentence); the property test walks `run`-path events only and asserts
the two-edge invariant there, and walks finish-path events separately.

## 6. Write-before-apply and `resume` reconciliation (decision D6)

- Every state change is `apply_transition` (§5): validate → write →
  log. The effect follows the write. A crash between write and effect
  leaves the ledger pointing at a state whose effect may or may not
  have happened — `resume` reconciles against the worktree and PR
  facts before continuing (docs/agent_dispatch.org §3, §4).
- `reconcile(run, facts)` (pure over typed facts) decides the entry
  action per state:
  - `ADMITTED`/`PREPARED`: re-run admission; `wt create` with
    `resume=True` (the chunk-4 refusal becomes the idempotency
    mechanism), `prewarm` (AlreadyWarm is a typed outcome).
  - `STAGE<n>_RUNNING`: read the latest stage_run row:
    (a) `ended_at` set → go straight to `verify_stage` (the exit was
    recorded, the verification is the missing step);
    (b) identity dead + the stage's landed facts present (stage 1: an
    added plan file; stages 2/3: ≥1 commit in `origin/main..HEAD` ∧
    clean tree) → `runner.resume(session_id, landed_state_message)`
    when the runner supports resume, else a fresh spawn whose prompt
    carries the LANDED_STATE section (docs/agent_dispatch.org §4:
    resume over redo; a fresh agent is *seeded with the landed-state
    summary*, never re-dispatched blind);
    (c) identity dead + nothing landed → fresh spawn with the
    LANDED_STATE summary (possibly empty);
    (d) identity live → the harness re-attaches: it waits on the
    recorded pid via the spawner seam (a live child of THIS
    orchestrator process can be waited; a live child of a dead
    orchestrator is *adopted-wait*: poll identity liveness with a
    deadline — D14) — v1 decision: (d) refuses with the typed
    `SessionLive` and instructs `abort` first; adopting another
    process's child is out of scope (recorded leniency).
  - `PR_OPEN`/`WATCHING`: read the PR facts fresh (P6), enter at
    `watching` (`pr watch`).
  - `READY_FOR_MERGE` (parked): `finish` semantics — watch-merge sees
    MERGED → `merge_confirmed` → closures; still open → the run waits
    at `ready_for_merge` (the operator merges or re-runs `run`
    without `--no-merge`).
  - `MERGING`: watch-merge to confirm (the merge call may have
    landed before the crash; a second `gh pr merge` is impossible —
    re-entering `merging` never re-issues the merge argv, it goes
    straight to `pr_watch_merge`).
  - `FINISHING`: closures are marker-idempotent (chunk 2's
    `issue_close` replays return the existing comment, zero writes);
    teardown of an already-removed worktree reconciles to
    `teardown_done` when the path is absent from
    `git worktree list`.
- The LANDED_STATE message text is assembled by
  `prompts/assemble.build_prompt(..., landed=<text>)` — the section
  chunk 7 built for exactly this; its content is the facts digest:
  landed commit subjects (`git log --format=%s origin/main..HEAD`),
  the clean-tree fact, the stage's hand-off block when the final text
  was persisted.

## 7. Admission (decision D7) — data sources, waits vs refusals

`dispatch/admission.py`: `check(...) -> AdmissionReport(refusals)` over
injected sources. Class-by-class:

| Refusal (typed) | Source | Class | Design cite |
|---|---|---|---|
| `DoctorFloor` | `doctor.check()` (`worktrees/doctor.py:37`, the current-copy discipline) — nonzero exit | **fails the run** | design §13: "a doctor refusal fails the run before anything is created" |
| `MemInfoUnreadable` | injectable `meminfo_path` (default `/proc/meminfo`), `MemAvailable` line parse | **fails** (could-not-check) | §16 fail-safe posture |
| `MemoryFloor(available, floor)` | same parse; floor = `MEMORY_GATE_MIN_AVAIL_MIB` default 8192 (config constant, cross-referenced with `scripts/memory-gate.sh`, not re-derived) | **waits** | design §13: "a floor … refusal makes the orchestrator **wait** (P3)"; agent_dispatch §2 |
| `CapExceeded(live, cap)` | ledger `stage_run` rows with `ended_at IS NULL` ∧ live identity (`leases.py identity_for` triple against an injectable `proc_root`), **plus 1 when `gates/status.py gate_status("run-quality-gates.sh").lock == "held"`** (agent_dispatch §2: "the dispatcher's full §10 suite counts as ONE slot"); cap = config (3) | **waits** | agent_dispatch §2 resource law |
| `StaggerUnmet(wait_seconds)` | `max(started_at)` over the same live-session set; the wait runs to exactly `last_start + STAGGER_SECONDS` (180, config — agent_dispatch §2 "staggered ≥3 minutes apart") | **waits** | agent_dispatch §2 |
| `AdmissionTimeout` | the wait loop's own deadline (`ADMISSION_WAIT_SECONDS`, 3600, config) | **fails** (resumable: `resume` re-runs admission) | design §13's bounded posture; §15's deadline idiom |

The orchestrator's wait loop: `check()` → only wait-class refusals ⇒
`sleeper.sleep(...)` (the stagger wait sleeps **exactly** the remaining
seconds to the 180 s mark when it is the only unmet condition — the
acceptance pins this; otherwise `min(remaining_stagger, poll_interval)`)
→ re-check → until clean or deadline. Fail-class refusals raise
immediately, before any spawn and before any worktree exists. The
orchestrator's own Rust-relevant suite gate (§9) never overlaps an
agent spawn (the loop is single-threaded), and its flock makes the
suite-slot read consistent for any *other* concurrent admission (D15).

## 8. Process model, child-pid discipline, timeouts (decisions D8, D9)

- **D8 — the process seam**: `agents.py` defines `ProcessSpawner`
  (protocol): `spawn(argv, *, env_overrides, cwd) -> ProcessHandle`
  where `ProcessHandle` carries `pid: int`, `identity:
  ProcessIdentity | None` (the lease triple, read at spawn time), and
  `wait() -> ProcessResult(returncode, stdout_bytes, stderr_bytes)`.
  `PopenSpawner` is the production implementation (argv lists, never a
  shell — the runner law); `FakeSpawner` scripts results and records
  calls. The orchestrator writes `stage_run.pid/boot_id/startticks`
  **before** calling `wait()` (dispatch §9 acceptance: "every child
  pid is recorded before it is waited on"). All timer waits (stagger,
  floor repolls, adopt-deadline, abort grace) go through the injected
  `Sleeper`; no `time.sleep` anywhere in `src/`.
- Every wait-bearing call is bounded: `AGENT_TIMEOUT_SECONDS` (14400 —
  agent_dispatch §7: L-sized chunks run 90–210 minutes; the bound is
  the harness's dead-child backstop, checked by identity liveness
  polling after the Popen wait returns or via the adopt path),
  `ADMISSION_WAIT_SECONDS` (3600), `STAGGER_SECONDS` (180),
  `MAX_LIVE_SESSIONS` (3), `FIXUP_MAX_ATTEMPTS` (3), `PROMPT_MAX_BYTES`
  (122880), `ABORT_GRACE_SECONDS` (10) — all module constants in
  `config.py` (D1's seam: the project's facts sit in exactly one
  module, design §4).
- **`abort`** (design §13): select the run's `stage_run` rows with
  `ended_at IS NULL`; for each, re-read the identity first (a recycled
  pid is never signalled — the leases triple must still match), then
  `os.kill(pid, SIGTERM)`, `sleeper.sleep(ABORT_GRACE_SECONDS)`, and
  SIGKILL only when the identity still matches and the process is
  still alive. Only pids the harness itself recorded are ever
  signalled — never a command pattern (dispatch §9 acceptance;
  `pkill`/`pgrep`/`killall` appear nowhere in the package). Abort
  removes nothing (no removal argv exists on the abort path), and the
  transition `(state, abort) → ABORTED` is written first.
- **D9 — where children run**: agent children get
  `cwd=<run.worktree>` (the worktree is their lane), the opencode
  runner also passes `--dir <worktree>` (the verified flag; both
  spellings make the lane unambiguous), and the zcode runner passes
  `--cwd <worktree>` plus the tool's own isolation env overlay
  (D12). Gate children run with `cwd=<worktree>/harness` (the four
  package gates) or `cwd=<worktree>` (the Rust suite gate).

## 9. Stage verification and the package gates (decisions D10, D11)

`gates/quality.py` (dispatch §9 Covers item 5's `gates/quality.py`):

- `package_gate_argv(harness_dir) -> tuple[list[str], ...]` — exactly
  the four commands of the shared execution model (dispatch §1 item 7):
  `["uv", "run", "ruff", "check", "."]`,
  `["uv", "run", "ruff", "format", "--check", "."]`,
  `["uv", "run", "mypy", "."]`, `["uv", "run", "pytest", "."]`, each
  run with `cwd=harness_dir` (the worktree's `harness/`).
- `rust_relevant(changed_files) -> bool` — a path matches
  `\.rs$` or equals `Cargo.toml`/`Cargo.lock` or starts with `.cargo/`
  and ends `.toml` (dispatch §1 item 7's exact class).
- `rust_gate_argv(worktree)` —
  `[<worktree>/scripts/run-quality-gates.sh, "cargo", "nextest", "run",
  "--workspace"]` with `cwd=<worktree>`: the wrapper's own flock and
  preflight floor apply (P2 — nothing re-implemented); the run counts
  as a slot toward the cap (agent_dispatch §2) — the orchestrator runs
  it between stages where no agent spawn overlaps (D15).
- Each gate child logs one `gate.run` event with argv, cwd, exit
  (D14's logging law, `pr/watch.py:58` idiom).

`dispatch/verify.py`: `verify_stage(run, stage, facts) ->
Verification(findings)` — findings are the typed variants of design
§13's list: `NoCommits`, `DirtyTree(files)`, `PlanFileMissing`,
`ReportMissing`, `ReportMalformed`, `GatesFailed(cmd, exit)`,
`BranchNotPushed`, `PrMissing`, `PrBodyEmpty`. Per stage:

- **Stage 1** — "the chunk plan exists and is committed" (design §13):
  `git diff --name-only --diff-filter=A origin/main..HEAD` contains a
  path under `.artifacts/plans/` (else `PlanFileMissing`); the tree is
  clean (else `DirtyTree`); the final text parses as a hand-off block
  (else `ReportMissing`/`ReportMalformed` — chunk 7's parser, by
  name).
- **Stage 2** — commits in `origin/main..HEAD` (else `NoCommits`);
  clean tree (else `DirtyTree`, checked twice: at verification entry
  and after the gates — the teardown guards' own discipline); the
  hand-off block parses; **the harness re-runs the package gates at
  HEAD itself** (design §13: "seconds, so it always re-runs instead of
  trusting the report") — a nonzero gate exit is `GatesFailed(cmd,
  exit)`; when `rust_relevant(git diff --name-only origin/main...HEAD)`
  the Rust suite gate runs additionally. The verification result
  carries the parsed block's `gates`, `tests_added`, `goldens_touched`,
  `deviations` **verbatim** — the evidence block forwarded to stage 3
  (design §13; docs/agent_dispatch.org §3).
- **Stage 3** — branch pushed (`upstream == HEAD`, the collect.py
  fact; else `BranchNotPushed`); the PR exists for the head branch
  (`gh/pulls.py:114 pull_get` on the branch ref; else `PrMissing`);
  the PR body is non-empty (else `PrBodyEmpty`); the hand-off block
  parses. `verified_sha` = the worktree HEAD, written to the run row
  at `PR_OPEN` — `pr merge`'s `HeadDrifted` guard consumes it.

The stage-2/3 gates are re-run by the orchestrator process itself; the
stage agent's own gate runs (in its hand-off block) are evidence, never
the oracle.

## 10. The agents layer and the roster (decisions D12–D13)

`dispatch/agents.py`:

- **`AgentRunner` protocol** (design §13): `spawn(prompt, worktree, *,
  kind, model, variant, attempt, run_id) -> AgentHandle`;
  `AgentHandle.wait() -> AgentExit(exit_code, final_text, session_id,
  usage: TokenUsage | None, transcript_path)`; `resume(session_id,
  message, *, kind, model, variant, run_id) -> AgentHandle`.
- **`OpencodeRunner`** (the default; S2): argv exactly
  `["opencode", "run", "--format", "json", "--dir", <worktree>,
  "--agent", <agent_id>, "--model", <model>, "--variant", <variant>,
  "--title", <title>, <prompt>]` — the verified flag set only (S2;
  dispatch §9 acceptance). The prompt is the trailing positional.
  Resume: `["opencode", "run", "--format", "json", "--dir", …,
  "--agent", …, "--session", <session_id>, …, <message>]` (no
  `--continue` — the shared-latest-session hazard the automation doc
  warns about is zcode's law, and opencode's `--session` is the
  explicit equivalent). Parsing reuses the chunk-7 machinery: JSON
  lines; `sessionID` from the first (or last) line carrying it;
  `part.text` from the last text-type event; `part.tokens` from the
  last step-finish event through
  `llm/runner_backend._token_usage_of_aliases`; **a field the events do
  not carry is stored as `null`** (S2's tolerance; dispatch §9
  acceptance). The transcript (whole stdout) is written to
  `<home>/runs/<run_id>/transcripts/<stage>-<attempt>.txt` before
  parsing. Every spawn logs `agent.spawn` (prompt length, argv shape
  without the prompt body — the prompt rides the transcript file) and
  every exit logs `agent.exit` (exit code, session id, usage) — P5.
- **`ZcodeRunner`** (S1 passed with caveat, §2): argv exactly
  `[<electron_path>, <bundle_path>, "--prompt", <prompt>, "--cwd",
  <worktree>, "--mode", "yolo", "--disallowed-tools", "AskUserQuestion
  EnterPlanMode ExitPlanMode", "--output-format", "json", "--no-color"]`
  run with `ELECTRON_RUN_AS_NODE=1` plus the isolation overlay
  `HOME=USERPROFILE=ZCODE_DATA_BASE_DIR=<data_dir>`. Resume:
  `--resume <sessionId>` with the same data dir. Parsing: ONE JSON
  object (§2.8's pinned shape); `sessionId` → session_id, `response` →
  final_text, `usage.inputTokens/outputTokens/totalTokens` →
  TokenUsage; a missing `usage` object stores `null` (S1 caveat).
  Config: `[zcode] electron_path, bundle_path, data_dir` in
  `<home>/config.toml` (the `llm/providers.py` idiom — never
  committed); unconfigured paths are the typed `RunnerUnconfigured`
  refusal before any spawn. **D12 — the env overlay vs §16's
  inherit-unchanged law**: the three data-dir variables ARE the tool's
  own isolation contract (design fact 6; the CLI reads its credentials
  from that dir), not credential scrubbing; the environment is
  otherwise inherited unchanged (Q5; the whitelist scrub remains
  chunk 11's cutover). The overlay is additive: `os.environ | {…}`.
- **D13 — the prompt ceiling**: `len(prompt.encode()) >
  PROMPT_MAX_BYTES` → typed `Usage` before any spawn (S2's
  `MAX_ARG_STRLEN` bound with margin). Recorded: the ceiling is a
  refusal, never a truncation — a silently clipped stage prompt would
  break the discipline-preamble law (agent_dispatch §5).

**The roster** (ruling Q4; design fact 23; dispatch §9 Covers item 6):

- Four committed files `.opencode/agents/harness-{planner,implementer,
  reviewer,fixer}.md` with frontmatter `name`, `description`, `mode:
  primary`, `model`, `permissions` (the fact-23 key set; the body is a
  pointer to the stage digest under `.artifacts/templates/stage-digests/`
  plus one role sentence — the `.zcode/agents/tb-*.md` pattern, which
  also pins the body style). Q4 models: planner and reviewer
  `zai-coding-plan/glm-5.4`, implementer and fixer
  `zai-coding-plan/glm-5.3-flash` (the fixer is implementation-class
  work — recorded decision D16; Q4 names three roles, dispatch §9
  names the fourth file). Reasoning effort (`--variant`) rides the
  config table, not the frontmatter (fact 23's key set has no variant
  key).
- `config.py` carries the roster table (D1's seam):
  `ROSTER: dict[str, RosterEntry]` with
  `RosterEntry(agent_id, model, variant)` — planner →
  (`harness-planner`, `zai-coding-plan/glm-5.4`, `high`), implementer →
  (`harness-implementer`, `zai-coding-plan/glm-5.3-flash`, `high`),
  reviewer → (`harness-reviewer`, `zai-coding-plan/glm-5.4`, `high`),
  fixer → (`harness-fixer`, `zai-coding-plan/glm-5.3-flash`, `high`).
  The roster is configuration: a stage's kind selects the entry; the
  runner consumes it. The fixup agent's kind is `fixer`.
- The stage prompts themselves are NOT written by this chunk —
  dispatch §9 carries them verbatim (prompts 8.1–8.3); the
  orchestrator assembles each stage's prompt from the parsed dispatch
  plan through `prompts/assemble.build_prompt` (chunk 7), the
  discipline preamble included.

## 11. The loop, fixup loop, closures, `--milestone`, `--from` (decisions D14–D18)

`dispatch/orchestrator.py` — `run_dispatch(...)`, a pure function over
injected seams (runner, spawner, agent runner, gh client, event store,
ledger connection, clock, sleeper, paths, config). The happy path:

1. Resolve/create the run row (§4). `--from <state>`: reconcile
   (§6) and enter; without it, admit (§7) → `prepare_done` (`wt
   create` with the chunk's branch from the parsed plan heading,
   `prewarm`; `resume=True` on reconciliation).
2. Stage loop (1, 2, 3): assemble the prompt (stage 2's evidence block
   forwarded verbatim into stage 3's prompt — §9), `apply_transition
   agent_spawn(stage)`, spawn via the roster entry, record the pid
   triple, `wait()`, write the transcript, parse the hand-off block,
   `verify_stage` → findings non-empty ⇒ `fail("verify:<finding>")` →
   FAILED (the findings ride the error document); clean ⇒
   `stage_verified(stage)`.
3. `pr_opened` facts are read (stage 3 verified them); `watch_start`
   → `pr_watch` child (chunk 5's typed outcomes; the 90-minute
   blocking child is P3-sanctioned — the supervised run starts
   backgrounded per prompt 8.3).
4. Outcome dispatch: `green` → `ready_for_merge` (check state: every
   required check green ∧ CLEAN ∧ head == verified_sha is exactly what
   `pr_wait`'s Green + the merge snapshot will re-prove — the
   orchestrator does not re-derive a check state, P2); `failing` →
   bundle (chunk 5's `pr_bundle`) → `fixup_spawned`; `conflict` →
   `pr_rebase` → `RebaseConflict` ⇒ fixup with the rebase task,
   rebase success ⇒ `watching`; `timeout` ⇒ `fail("watch_timeout")`.
5. **The fixup loop** (design §13): the fixup prompt is the
   DISCIPLINE part + the fixup template part — exactly
   `templates/prompts/fixup.md` rendered with `{bundle}` = the
   bundle's dossier text (the `FailureBundle`'s rendered markdown from
   `pr/bundle.py`) and `{pr_url}` = the PR's URL; assembled with the
   chunk-7 marker idiom (`<<<DISCIPLINE … DISCIPLINE>>>` then
   `<<<FAILURE_BUNDLE … FAILURE_BUNDLE>>>`). The scope line is the
   template's own: "Fix only what the bundle names; re-run the gates;
   `git push --force-with-lease`; no PR-description edits, no issue
   writes, no merge." The fixup agent runs as kind `fixer` in the same
   worktree; its exit → `verify`-style gates re-run only (no plan
   checks) → `fixup_pushed` → `watching`; `fixup_attempts` increments
   per attempt; the bound `FIXUP_MAX_ATTEMPTS` reached ⇒
   `fixup_exhausted` → FAILED. (The exact text is chunk 7's committed
   template — data, cited, not restated by tests: no text assertions.)
6. **`merging`** (design §13, §17 point B): unless `--no-merge`,
   `merge_start` → `pr_merge(client, runner, script, pr, *,
   verified_sha, …)` — chunk 5's guarded verb is the ONLY merge call
   under `dispatch/` (grep-law for review item (a)); its typed guard
   refusals: `MergeStateNotClean` ⇒ `pr_rebase` → re-enter `watching`
   (design §10: "a strict-policy refusal means main moved, and the
   caller rebases and re-enters at watching"); any other guard ⇒
   `fail("merge_refused:<guard>")`. Confirmation via
   `pr_watch_merge` → `merge_confirmed` → MERGED. With `--no-merge`
   the run parks at `ready_for_merge` and the verb's output carries
   the PR URL for the by-hand `harness pr merge` (§17 point B).
7. **`finish`** (`dispatch finish <run_id>`): from MERGED or a parked
   READY_FOR_MERGE — `pr_watch_merge` first: MERGED ⇒ closures →
   `finish_start` → `teardown_done` → DONE; still open ⇒ the run
   waits at `ready_for_merge` (typed PENDING outcome, exit 2).
- **D14 — liveness polling**: the one place the orchestrator polls a
  predicate with a deadline is the adopt path of `resume` (§6d) —
  `identity_for` re-read per poll through the injected sleeper; the
  deadline is `AGENT_TIMEOUT_SECONDS`. No fixed sleeps anywhere
  (AGENTS §5's determinism law, Python edition).

`dispatch/closures.py`:

- **D17 — the `Closes #N` grammar** (GitHub's documented close-keyword
  list, house-pinned): a body **line** matches when it contains, case-
  insensitively and on word boundaries,
  `(close[sd]?|fix(es|ed)?|resolve[sd]?) #<number>`; per line all
  matches are collected in order, deduplicated across the body,
  first-occurrence order preserved. A bare `#<n>` without a keyword,
  or a keyword without a number, never matches.
- The closure loop (design §13 `dispatch finish`; agent_dispatch §2
  "at-merge issue closures"): read the PR body (`gh/pulls.py` gains
  `pull_body(client, number) -> str` — a read verb in the gh layer, D18);
  for each matched number in order: `issue_close(client, number,
  evidence)` — chunk 2's guarded verb posts the evidence comment
  **before** the state change and is marker-idempotent on replay. The
  evidence text carries the PR number, its URL, the merge commit sha
  and the run id. `chunk_link` rows (`issues/store.py:100`, written by
  the orchestrator at PR-open — design §8's table note "written by the
  orchestrator") record the run ↔ chunk ↔ issue association.

**D15 — `--milestone <title>`** (operator amendment 2026-12-29; design
§13): at run start (after admission, before the first stage):
1. `milestone_create(client, title)` — idempotent by title
   (`gh/milestones.py:132`: an exact match returns it with **zero
   write calls**); a first-time create is one POST, logged
   (`gh.write`).
2. The chunk's issue = the parsed dispatch plan heading's
   `ParsedChunk.issue_number` (the `#2390` of the heading). Absent ⇒
   a `note` event, no calls.
3. `issue_get(client, number)`; when `issue.milestone is None` ⇒
   `issue_milestone_set(number, title)` (one edit call); when it
   already has any milestone ⇒ leave alone, one `note` event. The
   recording fake counts the calls (dispatch §9 acceptance).

**`--from <state>`** entry points (dispatch §9's supervised run uses
`--from pr_open`): allowed values are the non-terminal states. For
`{pr_open, watching, ready_for_merge}` a prior ledger row is not
required — the run row is created, the worktree is resolved from
`git worktree list` for the plan heading's branch (a missing worktree
is the typed `WorktreeMissing` refusal — never recreated, the dispatch
law), the PR facts are read fresh, and the loop enters at the named
state after reconciliation. For the earlier states a prior ledger row
is required (`Usage` otherwise) — their state carries created facts
(worktree path, target dir) that cannot be re-derived safely.

## 12. Fakes and fixtures (decision D19)

- **`ScriptedAgentRunner`** (`tests/fixtures/agent_runner.py`, new):
  plays per stage a script of `AgentPlaybook(exit_code, final_text,
  session_id, usage)` entries — attempt 1 then attempt 2 — records
  every `spawn`/`resume` call with its (kind, prompt, worktree,
  model), and can be told the session is dead/living. Its final texts
  carry real hand-off blocks built from the chunk-1-6 corpus shapes
  (the parser's own fixtures). The fixup path reuses it with
  `kind="fixer"`.
- **`FakeSpawner`** (`tests/fixtures/`): pairs with the scripted
  runner where the orchestrator needs a pid: returns chosen pids and
  scripted `ProcessResult`s; records calls; exposes `stopped` for the
  abort tests.
- **Fixture repositories for verify** (`make_repo_pair` + helpers): a
  worktree branch with (a) an added plan file, (b) extra commits, (c)
  a dirty tree, (d) a `.rs` file for the Rust-relevant class, (e) the
  four package-gate children faked by stub scripts at the fixture
  repo's `scripts/run-quality-gates.sh` (exit picked by the test) and
  the `uv` children faked by a recording fake runner (the package
  gates go through the `SubprocessRunner`, so `FakeRunner` scripts
  them — no stub scripts needed for those four).
- **Fake gh** (`fixtures/gh_json.py` + `capturing.py`): canned JSON
  for `pr list/view` (body, state, mergeCommit), milestones list/create,
  issue get/comments/POST/PATCH — the recording client counts the
  calls (the milestone and closure acceptances). The pr-watch children
  are scripted through `FakeRunner` with `fixtures/pr_watch_json.py`
  documents.
- **Fake `/proc`**: the leases tests' fake proc-tree idiom (a tmp_path
  tree with `sys/kernel/random/boot_id` and per-pid `stat` files) for
  admission liveness and abort identity re-checks; a fake
  `/proc/meminfo` file whose content the test rewrites between polls.
- **No test touches the network**; `gh` and the agents are always
  fakes; git is real only in the fixture repos under `tmp_path`
  (design §15).

## 13. Test plan — named tests, RED→GREEN order

Every test is written first and fails for the expected reason
(missing module/table/variant, then the specific typed behaviour);
typed assertions only; the injected clock, sleeper and spawner; no
sleeps; no network; no text assertions (structure and variants only).
The order is the implementation order; each phase's tests go RED as a
group, then GREEN behaviour by behaviour, one commit per behaviour
that stands alone.

**Phase A — the ledger** (`tests/test_dispatch_ledger.py`):
1. `test_migrate_creates_schema_v1` — `schema_version` row reads 1;
   the three tables exist.
2. `test_create_run_stamps_identity` — `get_or_create_run` returns a
   `Run` in state ADMITTED, `created_at` from the FrozenClock; a
   second call for the same (plan_sha256, chunk) raises the typed
   duplicate refusal; after terminal, a fresh run_id.
3. `test_apply_transition_rejects_unknown_pair` —
   `TransitionDenied` on `(ADMITTED, stage_verified(1))`; the stored
   state unchanged.
4. `test_apply_transition_writes_state_and_updates_timestamp` — the
   new state readable from a fresh connection; `updated_at` advanced
   by the injected clock.
5. `test_transition_appends_state_transition_event` — the JSONL store
   gains exactly one `state.transition` event (from, to, run_id) and
   the ledger `event` table mirrors it (D3's order observable by
   event_id).
6. `test_stage_run_records_pid_before_exit` — `record_spawn` writes
   pid/boot_id/startticks/session_id; a read before `record_exit`
   shows `ended_at IS NULL`; `record_exit` fills exit/usage/transcript.
7. `test_live_sessions_counts_only_live_identities` — two rows, one
   dead pid (fake proc tree) → count 1.

**Phase B — the transition table** (`tests/test_dispatch_table.py`):
1. `test_table_rows_carry_citations` — every row's `cite` is a
   non-empty string (the law-cite field is data; §5's table is the
   review's map).
2. `test_walks_end_terminal_or_ready_for_merge` (hypothesis property)
   — walks over the run-path event set from ADMITTED; every maximal
   walk ends in {DONE, FAILED, ABORTED, READY_FOR_MERGE}; no walk
   contains MERGING unless READY_FOR_MERGE preceded it.
3. `test_ready_for_merge_run_edges_are_merge_start_and_park` — the
   run-path outgoing set of READY_FOR_MERGE is exactly
   {merge_start} (+ abort, which is the any-state edge); the
   finish-path merge_confirmed edge exists and only from
   READY_FOR_MERGE (D5).
4. `test_deny_is_total` — every (state, event) product pair not in
   the table raises TransitionDenied (the table is the whole truth).
5. `test_failed_carries_reason` — `fail("verify:NoCommits")` lands in
   `error_reason` verbatim.

**Phase C — admission** (`tests/test_dispatch_admission.py`):
1. `test_doctor_refusal_fails_before_any_spawn` — fake doctor exit 1 →
   `Refused`("DoctorFloor"); the recording spawner shows zero spawns;
   the run row reads FAILED with `error_reason="doctor"`.
2. `test_memory_floor_waits_then_admits` — fake meminfo below floor →
   the RecordingSleeper records the poll waits; meminfo rewritten
   above floor → admission passes with zero fail-class refusals.
3. `test_stagger_waits_exactly_the_180s_mark` — a live ledger row
   started at T0, clock at T0+100 → the sleeper records exactly
   80.0 (acceptance: "advances the fake sleeper to exactly the 180 s
   mark").
4. `test_cap_exceeded_waits_then_admits` — three live sessions →
   wait; one identity killed → admits.
5. `test_suite_lock_held_counts_as_slot` — fake quality-gate script
   stdout `lock is HELD: …` + two live sessions → wait; lock free →
   admits.
6. `test_meminfo_unreadable_fails` — a missing meminfo path →
   `MemInfoUnreadable`, zero spawns.
7. `test_admission_timeout_fails_resumably` — floor never met within
   the (shrunk) deadline → `AdmissionTimeout` → FAILED;
   `resume` re-enters admission.

**Phase D — the agents** (`tests/test_dispatch_agents.py`):
1. `test_opencode_argv_uses_verified_flags_only` — the argv builder's
   exact element list (S2's flags; the prompt last; no other flag).
2. `test_opencode_parses_events_session_text_usage` — a canned event
   stream (`sessionID`, `part.text`, `part.tokens` with
   `input`/`output`/`total`) → `AgentExit` fields; `usage` present.
3. `test_opencode_missing_usage_stores_null` — events without
   `part.tokens` → `AgentExit.usage is None` (S2's tolerance, "stored
   as null and said so").
4. `test_opencode_error_event_is_a_failure` — the S2-measured error
   event + exit 1 → `AgentExit(exit_code=1)`; the failure is typed.
5. `test_prompt_ceiling_refuses_before_spawn` — a prompt over
   `PROMPT_MAX_BYTES` → `Usage`; the spawner records zero calls.
6. `test_zcode_argv_and_env_isolation` — the exact argv (§2's pinned
   flags) and the env overlay keys (`ELECTRON_RUN_AS_NODE`,
   `HOME`, `USERPROFILE`, `ZCODE_DATA_BASE_DIR` = data_dir).
7. `test_zcode_parses_single_json_document` — the §2.8 shape →
   AgentExit(session, response, usage from inputTokens/…); missing
   usage → None (S1 caveat).
8. `test_zcode_unconfigured_refuses` — no `[zcode]` config →
   `RunnerUnconfigured`, zero spawns.
9. `test_resume_carries_session_and_landed_state` — both runners'
   resume argv/flags carry the session id; the message is the
   LANDED_STATE-bearing prompt.

**Phase E — verification and gates** (`tests/test_dispatch_verify.py`,
`tests/test_gates_quality.py`):
1. `test_package_gate_argv_is_the_four_commands` — the exact four
   argv lists with `cwd=harness_dir`.
2. `test_rust_relevant_classification` — `.rs`, `Cargo.toml`,
   `Cargo.lock`, `.cargo/config.toml` match; `docs/x.rs.txt`, `main.py`
   do not (pure function table).
3. `test_rust_gate_argv_wraps_the_script` — the run-quality-gates.sh
   spelling with cwd=worktree.
4. `test_stage1_requires_added_plan_file` — fixture repo: with/without
   an added `.artifacts/plans/…` commit → no finding /
   `PlanFileMissing`.
5. `test_stage2_no_commits_and_dirty_tree_findings` —
   `NoCommits`, `DirtyTree(files)` on the shaped fixture.
6. `test_stage2_report_missing_and_malformed` — final text without a
   block / with a bad `v` → the chunk-7 finding names.
7. `test_stage2_reruns_package_gates_at_head` — the recording runner
   shows the four `uv run …` commands (acceptance: "the recording
   runner shows the four package-gate commands re-run at HEAD"); a
   scripted nonzero pytest exit → `GatesFailed(cmd, exit)`.
8. `test_stage2_rust_relevant_path_adds_suite_gate` — a `.rs` commit →
   the suite-gate child appears after the four.
9. `test_stage3_findings` — `BranchNotPushed` (upstream ≠ HEAD),
   `PrMissing` (fake gh empty list), `PrBodyEmpty` (fake gh empty
   body), and the clean path recording `verified_sha`.
10. `test_evidence_block_forwarded_verbatim` — the verification
    result's gates/tests_added/goldens_touched/deviations equal the
    parsed block's fields (typed equality; the §13 law).

**Phase F — the orchestrator** (`tests/test_dispatch_orchestrator.py`):
Fixtures per test: `make_repo_pair` (fake doctor exit 0), a worktree
created by chunk 4's `create` in the fixture pair, the scripted agent
runner, `FakeRunner` for gh/pr-watch children, tmp harness home, the
fake proc tree, FrozenClock + RecordingSleeper.
1. `test_happy_path_parks_at_ready_for_merge_with_no_merge` — the
   three stages spawn once each, all verified, watch green → state
   READY_FOR_MERGE; zero merge argv on the recording runner (the
   `--no-merge` park; dispatch §9 acceptance).
2. `test_happy_path_merges_tears_down_closes` — without `--no-merge`:
   `pr merge`'s guarded argv appears exactly once; watch-merge MERGED;
   the closure POST+PATCH sequence for the body's number; the guarded
   teardown removal argv once; state DONE.
3. `test_fixup_path_fail_bundle_fixup_green` — watch exit 1 → bundle
   child → a fixer spawn (parts DISCIPLINE + FAILURE_BUNDLE) → watch
   green → READY_FOR_MERGE; `fixup_attempts` == 1.
4. `test_fixup_exhaustion_caps_at_three` — three fixer spawns then
   FAILED with `error_reason="fixup_exhausted"`; the fourth spawn
   never happens (the bound is asserted on the exhaustion path).
5. `test_conflict_path_rebase_then_watch` — watch exit 3 → pr rebase
   child → watch green → READY_FOR_MERGE.
6. `test_rebase_conflict_becomes_fixup` — rebase exit 5 →
   RebaseConflict → fixer spawn → watch green.
7. `test_watch_timeout_fails_with_pr_recorded` — watch exit 2 →
   FAILED `watch_timeout`; the run row keeps the PR number (the URL
   derives from it at render).
8. `test_abort_stops_only_recorded_pids_and_removes_nothing` — two
   live stage rows (this run + a foreign run's) → abort stops this
   run's pids only; the foreign handle untouched; zero removal argv;
   state ABORTED.
9. `test_finish_after_byhand_merge_closes_and_tears_down` — a parked
   READY_FOR_MERGE run; fake gh reports MERGED + body `Closes #2390`
   → the evidence comment POST precedes the close PATCH for 2390 →
   teardown → DONE.
10. `test_finish_replay_makes_zero_writes` — finish twice; the second
    pass issues no POST/PATCH (marker replay) and no removal.
11. `test_milestone_ensured_and_assigned_once` — empty milestone list
    → one create POST; the issue without a milestone → one edit call;
    a second run → zero writes (the fake list returns it; the fake
    issue now carries the milestone).
12. `test_milestone_skips_issue_with_milestone` — `issue_get` returns
    a milestone → zero edit calls, one note event.
13. `test_resume_does_not_rerun_verified_stages` — interrupted after
    STAGE2_VERIFIED → resume → stage 1 and 2 spawn counts stay 1;
    stage 3 runs once; DONE.
14. `test_resume_dead_session_with_landed_commits_sends_resume_message`
    — ledger says STAGE2_RUNNING, dead pid, landed commits, clean
    tree → the scripted runner's `resume` called (not a fresh spawn)
    with the LANDED_STATE part (agent_dispatch §4's law; review item
    (c)); the stage then verifies and the loop continues.
15. `test_resume_from_watch_timeout_reenters_watching` —
    FAILED(watch_timeout) → resume → WATCHING → green →
    READY_FOR_MERGE.
16. `test_from_pr_open_supervised_entry` — `--from pr_open` with no
    prior row: the worktree resolved from the fixture pair's worktree
    list, PR facts read fresh, row created, enters watching, parks at
    READY_FOR_MERGE with `--no-merge`.
17. `test_from_terminal_state_refuses` — `--from done` → Usage.
18. `test_merge_guard_refusal_other_than_unclean_fails` — a scripted
    `MergeRefused`/`HeadDrifted` → FAILED `merge_refused:…`; zero
    second merge argv (never past a guard; §16).

**Phase G — closures grammar** (`tests/test_dispatch_closures.py`):
1. `test_grammar_matches_close_fix_resolve_forms` — the pure matcher's
   table: `Closes #1`, `Fixes #2`, `fixes #3`, `Resolved #4`,
   `close #5`, two on one line → all matched; `#7` bare, `closes #x`,
   `closure #8`, `fixed #` → none.
2. `test_duplicate_numbers_close_once` — the same number twice in the
   body → one closure call.
3. `test_closures_comment_precedes_close` — per number, the POST
   comment call precedes the PATCH close call on the recording client
   (chunk 2's evidence-first order, observed through the fake).

**Phase H — CLI** (`tests/test_dispatch_cli.py`):
1. `test_dispatch_verbs_registered` — the five verbs in the table with
   the schema names `harness/dispatch/<verb>`; the verb-table pin in
   `test_cli.py` extended in place.
2. `test_dispatch_run_requires_plan` — no `--plan` → Usage (exit 4).
3. `test_dispatch_status_renders_run_rows` — a ledger fixture renders
   the run's state, stage attempts and PR.

**Phase I — roster** (`tests/test_roster_agents.py`):
1. `test_roster_files_present_and_parse` — the four files exist,
   frontmatter parses (yaml), the keys `description`, `mode`, `model`,
   `permissions` present, `mode == "primary"`.
2. `test_roster_files_name_q4_models` — planner/reviewer
   `zai-coding-plan/glm-5.4`; implementer/fixer
   `zai-coding-plan/glm-5.3-flash` (typed equality on config values).
3. `test_roster_files_are_not_gitignored` — `git check-ignore` exits 1
   for each (dispatch §9 acceptance).
4. `test_roster_table_maps_kinds` — `config.ROSTER`'s four entries
   carry the agent ids, models and the `high` variant.

## 14. Resolved decisions (index)

- **D1** — the ledger is a third SQLite store beside the issue store;
  same idiom (WAL, busy_timeout, versioned migrations); home
  `<harness_home>/ledger.db`.
- **D2** — `run_id` = `uuid4().hex`; human display through `dispatch
  status`.
- **D3** — event sink order: JSONL first (P5), ledger `event` row
  second; readers use the JSONL verbs.
- **D4** — the transition table is module data with per-row law
  citations; `apply_transition` is the only writer; unlisted pairs
  refuse (`TransitionDenied`).
- **D5** — READY_FOR_MERGE's run-path outgoing edges: `merge_start`
  (+ the any-state `abort`); the finish-path `merge_confirmed` edge is
  the separate verb's reconciliation (design §13 finish); the
  property test walks the two event sets separately.
- **D6** — resume reconciliation per state (§6); the live-session
  adopt path is a typed refusal in v1 (`SessionLive`) — recorded
  leniency.
- **D7** — admission waits on floor/stagger/cap/suite-slot through the
  injected sleeper, fails on doctor/unreadable-meminfo/timeout; the
  stagger-only wait sleeps exactly to the 180 s mark.
- **D8** — the process seam is `ProcessSpawner` (Popen-based); the pid
  triple is recorded before `wait()`; abort re-verifies identity
  before each signal; every wait rides the Sleeper.
- **D9** — children run with explicit `cwd` (the runner protocol gains
  an optional `cwd` keyword — see §15's deviation list).
- **D10** — the package gates are always re-run by the harness at
  HEAD; the agent's own gate rows are evidence, never the oracle.
- **D11** — the Rust-relevant class is dispatch §1 item 7's regex
  family; the suite gate wraps `run-quality-gates.sh` (P2).
- **D12** — the zcode env overlay adds exactly
  `ELECTRON_RUN_AS_NODE`, `HOME`, `USERPROFILE`, `ZCODE_DATA_BASE_DIR`
  — the tool's own isolation contract, not credential scrubbing.
- **D13** — the prompt ceiling (120 KiB) refuses before spawn; never
  truncates.
- **D14** — the only predicate-with-deadline poll is the adopt path
  (v1 refuses instead — D6); everything else is scripted outcomes or
  single reads.
- **D15** — `--milestone` = ensure (idempotent create) + assign only
  to a chunk issue that has none; the chunk issue comes from the
  parsed plan heading.
- **D16** — the fixer roster entry rides the implementer's model
  (GLM-5.3-Flash, high); Q4 named three roles, dispatch §9 names the
  fourth file.
- **D17** — the close-keyword grammar is word-bounded,
  case-insensitive, per-line, deduplicated, first-occurrence order.
- **D18** — the PR body read joins `gh/pulls.py` as a read verb
  (`pull_body`), keeping gh field spellings out of `dispatch/`.
- **D19** — the fakes and fixtures of §12; the scripted agent runner
  plays transcripts per attempt; no mock library anywhere.

## 15. Deviations from the design (recorded reasons)

1. **`SubprocessRunner.run` gains an optional `cwd` keyword**
   (chunk 1's protocol frozen without it). Reason: the package gates
   and gate children must run in the run's worktree; argv alone cannot
   express a working directory without a shell string (the argv law).
   Backwards-compatible default `None`; `FakeRunner` records the cwd
   beside the argv. The module law is untouched (`runner.py` still
   never knows what git is).
2. **`gh/pulls.py` gains `pull_body`** (chunk 5's file). Reason: the
   closures need the PR body; the read belongs to the gh layer (D18),
   and the design's §13 list has no other home for it.
3. **ZcodeRunner ships on a passing-with-caveat S1** (§2). Reason: the
   dispatch message's fallback branch (entry point unreachable) does
   not apply — the entry point, flags and failure mode are verified on
   this box; the success shape is pinned from the shipped bundle's own
   source; the live round-trip is pending #2430's operator action.
   Tolerant parsing is the mitigation.
4. **The zcode env overlay (D12) vs design §16's
   inherit-unchanged law.** Reason: the three data-dir variables are
   the tool's own contract (design fact 6); without them the runner
   cannot see its credentials at all. The whitelist scrub stays
   chunk 11's.
5. **The ledger `event` table mirrors the JSONL** (design §13's one
   word, "mirrored", made concrete as D3's two-sink write).
6. **`run` gains the columns `verified_sha`, `no_merge`, `milestone`,
   `fixup_attempts`, `error_reason`** beyond design §13's column list.
   Reason: the HeadDrifted guard's expected SHA, the §17 point B park,
   the milestone amendment and the fixup bound are all run-scoped
   facts the design's prose assigns to the run; storing them anywhere
   else would make `resume` re-derive decisions (agent_dispatch §4's
   anti-pattern).

## 16. Risks

- **opencode frontmatter `permissions` semantics** are unverified
  against opencode 1.18.32's schema (fact 23 documents the key, not
  this repo's values). The files are data; a wrong permissions shape
  degrades to opencode's own defaults, and the enforcement story is
  chunk 11's. Mitigation: the roster test pins presence and parse,
  never semantics.
- **The zcode live shape** is source-pinned, not live-pinned (#2430).
  The runner's tolerant parser stores `null` for anything absent; the
  first real zcode run is an operator-supervised event.
- **`pr_watch`'s 90-minute blocking child** occupies the orchestrator
  process (P3-sanctioned). The supervised run is started backgrounded
  (prompt 8.3 step 4); `dispatch status` reads the ledger from another
  process safely (WAL readers never block).
- **The fixture-repo orchestrator tests build real worktrees** under
  `tmp_path` — the doctor child is faked by the existing
  `make_repo_pair(doctor_exit=…)` idiom, so no fixture test runs the
  real doctor.
- **The hypothesis walk** is bounded (depth ≤ 12, event set ≤ the
  run-path events) to keep the suite fast.
- **`uv` availability in the orchestrator's environment**: the package
  gates assume `uv` on PATH (dispatch §1's toolchain). A missing `uv`
  surfaces as a typed `GatesFailed`/Tooling finding, never a silent
  green.

## 17. Estimated diff size

New source ≈ 1,900 lines: `ledger.py` ~260, `admission.py` ~200,
`agents.py` ~380, `verify.py` ~260, `orchestrator.py` ~480,
`closures.py` ~130, `gates/quality.py` ~120, `config.py` +80,
`cli.py` +230, `runner.py` +12, `gh/pulls.py` +28. New tests ≈ 2,900
lines across nine files plus fixtures (~150). Roster files 4 × ~14.
Total ≈ 4,900–5,100 lines — L-sized, consistent with design §18's
5–7-day estimate.

## 18. Law retirement (design §20, chunk 8 rows)

This chunk's mechanisms retire — in the chunk-9/11 bookkeeping pass,
not silently here — `docs/agent_dispatch.org` §3 (stage-exit
verification) and §4 (resume over redo) as prose (the mechanisms:
`verify.py`, the ledger's resume branch), and §2's "the dispatcher owns
the CI watch and teardown" (the mechanisms: `watching` → `merging` →
`finishing`). The inactivity-cutoff rules keep binding agents' own
long commands; they stop binding the waiter, which is now this script
(design §20's last row).
