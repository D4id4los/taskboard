# [Plan] Harness Stage Retry — Bounded re-spawn of a stage agent that died a classified death

- **Date**: 2027-01-02
- **Kind**: stage-1 chunk plan (written by the dispatcher's
  interactive session — the planner route is off for this lane, as for
  the merge-queue chunks; TDD-first; no implementation here).
- **Origin**: issue #2514 (the retry half), folded #2517; the #2518
  death analysis (`.artifacts/reports/2027-01-02-ci-cycle-time-phases-dispatch-handoff-report.md`,
  the stage-agent death section); dispatch plan
  `.artifacts/plans/2027-01-02-harness-stage-retry-dispatch-plan.md`
  §2 (Covers, non-goals, Acceptance).
- **Issue / branch**: #2514 (closes with the PR; #2517 closes by the
  dispatcher at merge), `feat/harness-stage-retry`, lane
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-harness-stage-retry`.
- **Depends on**: landed — #2542 (`a1f78e83c`: the execution protocols,
  `docs/agent_dispatch.org` §11) and #2543 (`744f872e7`: the
  `[opencode]` settings). This chunk touches neither.
- **Rust**: none; the gate is the harness's own.

## 0. Execution protocol (binding for stages 2 and 3; #2518)

As `docs/agent_dispatch.org` §11 (landed by #2542): read once, then
write at once; one tool call per turn; files in pieces of at most ~150
lines; the smallest commit of §11 first; commit after every green
step. A turn that ends without a tool call or the report is the
failure this protocol avoids.

**Stage 3 (the reviewer) works the same way**: review file by file —
read one file, note the findings in a scratch list under `/var/tmp`,
move on; never hold the whole diff in one deliberation. When the
per-file pass is done, fix the findings one at a time (amend/reword,
each commit still standalone), re-run the gates, and write the report
at once.

## 1. Scope

**Lands**: the death classification of an opencode stage agent from its
own JSON stream (output cap, provider stream error); the bounded
re-spawn of a stage that died a classified death before writing its
hand-off report — at most `STAGE_RETRY_MAX` re-spawns per stage per
walk, a fresh session on the same lane, the lane left as the dead
attempt left it, a `STAGE_RETRY` prompt part, one NOTE per decision;
the typed failure `agent_death:<kind>` on exhaustion, without running
the stage gates on a dead lane; the fold of #2517 (`force_state` clears
`error_reason`); the law edits (`docs/agent_dispatch.org` §3, §4, §11;
`harness/README.md`).

**Does not land**: a stage wall-clock budget (its own issue, split from
#2514); stage-1 resume-over-redo through `prepare` over an existing
lane (its own issue, split from #2514); any change to
`_reconcile_stage`'s single re-spawn (the cross-invocation resume keeps
its shape — D9); any classification for the ZCode runner; the fixer
agent's death (the fixup round's own bound governs it); a `[dispatch]`
setting for the bound (committed constants, like `FIXUP_MAX_ATTEMPTS`);
a new `DispatchEventKind` or transition row; a change to
`dispatch resume`'s FAILED handling; any change to the stage digests,
`scripts/stage-digest-check.sh`, `dispatch status`, the CI workflows;
any new dependency.

## 2. Facts (read on `main` at `a1f78e83c`; re-anchor by name)

1. The stage flow: `_run_stage` (`dispatch/orchestrator.py:550-605`)
   builds the prompt, applies `AGENT_SPAWN`, takes the attempt from
   `_next_attempt` (`:522-524` — the ledger's latest `stage_run` row
   for the stage, plus one), calls `_run_agent` (`:456-519` —
   `record_spawn` before the wait, `record_exit` after), then
   `verify_stage`, then `_fail("verify:" + kinds)` or
   `STAGE_VERIFIED` → `file_out_of_scope` → for stage 2
   `_persist_stage2_evidence`. `_run_compressed_stage` (`:608-662`)
   is the same shape for stage 2 with `COMPRESSED_NOTE`.
2. `_reconcile_stage` (`:1921-2004`) — the resume path into a run whose
   row sits at `STAGE*_RUNNING` with a dead session — re-spawns
   WITHOUT a state transition (the table has no `STAGE*_RUNNING →
   STAGE*_RUNNING` row): a recorded exit goes straight to
   verification; otherwise `_stage_landed` (`:2007-2031`: stage 1 —
   a committed plan file; stages 2/3 — at least one commit and a clean
   tree) decides the `landed=<digest>` prompt (`_landed_text`,
   `:439-450`: the landed subjects and the tree fact) and the session
   resume; one attempt, then verify.
3. `AgentExit` (`dispatch/agents.py:186-196`) is
   `(exit_code, final_text, session_id, usage, transcript_path)`;
   `parse_opencode_events(stdout)` (`:318-350`) reads the JSON lines
   for the last `sessionID`, the last `text` part and the last
   `step-finish` tokens; the two `_wait` closures (spawn `:511-537`,
   resume `:784-806`) write the transcript, parse, log `agent.exit`
   and build `AgentExit`. The ZCode runner builds its `AgentExit` from
   `parse_zcode_document` (`:801`).
4. The two real death signatures (the #2518 analysis; transcripts under
   `~/.local/state/taskboard-harness/runs/<run>/transcripts/`):
   - output cap — run `5c26a758…`, `2-1.txt`, the LAST line:
     `{"type":"step_finish", …, "part":{"type":"step-finish","reason":"length", …,
     "tokens":{"total":212892,"input":1052,"output":0,"reasoning":32000,…}}, …}`;
     opencode exits 0; no report; the walk failed
     `verify:ReportMissing`.
   - provider stream error — run `813c367b…`, `1-1.txt`, the LAST line
     after a `step-start`:
     `{"type":"error", …, "error":{"name":"APIError","data":{"message":"SSE read
     timed out","isRetryable":true,"metadata":{"code":"ProviderResponseStreamError"}}}}`;
     opencode exits 1; the walk failed
     `verify:DirtyTree+PlanFileMissing+ReportMissing`.
5. Verification (`dispatch/verify.py`): `_parsed_report`
   (`:115-129`) is the report predicate (`final_text is None` or the
   block missing → `REPORT_MISSING`; a bad block → `REPORT_MALFORMED`);
   `_verify_stage2` (`:152-199`) runs the package gates
   (`run_package_gates`) and, for a Rust-relevant diff, the Rust gate —
   today even on a dead lane whose report is missing.
6. `build_prompt` (`prompts/assemble.py`): parts DISCIPLINE,
   [COMPRESSED], CHUNK_PROMPT, then the dynamic `EVIDENCE`,
   `LANDED_STATE`, `FAILURE_BUNDLE` — each only when given; the kinds
   are the `KIND_*` constants (`:24-29`), the wrapper `_wrapped`
   (`:74-75`) is `<<<KIND … KIND>>>`.
7. The ledger: `apply_transition` (`dispatch/ledger.py:1004-1037`)
   carries `error_reason` forward unless the event supplies one;
   `force_state` (`:1040-1068`) rewrites `state` and `updated_at`
   only — the #2517 bug. Its callers: `_reenter_watching`
   (`orchestrator.py:1175`), `_enter_from` (`:1742`, `:1776`), the two
   resume re-entries (`:1841`, `:1850`). Every reader of
   `error_reason` outside the ledger is a status/verdict printer or
   the resume decision (`:1840-1859`), which reads it BEFORE the
   re-entry writes.
8. `resume_run` (`:1829-1895`): a FAILED row re-enters through
   `dispatch resume` only for `watch_timeout` and
   `admission_timeout`; every other reason is `RunNotResumable` and
   the re-entry is `dispatch run --from <state>` (§4), which calls
   `force_state(…, event_note="from_entry")`.
9. The NOTE idiom: `log_run_event(seams.ledger, seams.store,
   seams.clock, kind=EventKind.NOTE, data={"verb": …, …},
   run_id=…)` (`orchestrator.py:369`, `:973`, `:1162`).
   `Seams.sleeper: Sleeper` (`:163`) is injected; the fixture world
   records it (`RecordingSleeper`, `tests/fixtures/dispatch_world.py`).
10. Committed bounds live in `config.py`: `FIXUP_MAX_ATTEMPTS = 3`
    (`:104`), `STAGGER_SECONDS` (`:94`), `ADMISSION_WAIT_SECONDS`
    (`:98`).
11. Fixtures: `tests/fixtures/agent_runner.py` — `AgentPlaybook`
    (`:21-30`: `exit_code`, `final_text`, `session_id`, `usage`,
    `on_exit`), `_handle` (`:58-71`) builds the `AgentExit`; playbooks
    key on `(kind, attempt)`; `AgentCall` records verb/kind/prompt/
    stage/attempt. `tests/test_dispatch_orchestrator.py` idioms:
    `make_world`, `run_dispatch(world.seams, _spec(world))`,
    `world.agent.playbooks[("implementer", 1)]`, `world.commit_change()`
    through `on_exit`, `_ship_children`, `script_reconcile_uptodate`,
    `script_watch_green` (e.g. `test_verified_stage_report_files_out_of_scope_entries`,
    `:2534`).
12. The law today: `docs/agent_dispatch.org` §3 (`:216-239`: the
    verification; a stalled stage is completed from the worktree state,
    never re-dispatched blind), §4 (`:241-255`: resume over redo; the
    transport park), §11's *What the harness owes* bullet (`:469-473`:
    "the bounded stage retry … is a harness chunk of its own; until it
    lands, the dispatcher re-enters with `dispatch run --from`").

## 3. Decisions

**D1 — The death is classified at the parse seam, from the stream
alone.** `dispatch/agents.py` gains:

```python
class AgentDeathKind(enum.StrEnum):
    OUTPUT_CAP = "output_cap"     # the turn ended at the output cap: finish "length"
    PROVIDER = "provider"         # the session ended on a provider-side error

@dataclass(frozen=True)
class AgentDeath:
    kind: AgentDeathKind
    detail: str                   # the typed kind's evidence, for NOTEs — never asserted

def classify_opencode_death(stdout: bytes) -> AgentDeath | None: …
```

The rule, over the same tolerant line walk as `parse_opencode_events`
(an unparseable line is skipped): remember the LAST `step-finish`
part (`part.reason`, `part.tokens`) and the LAST parseable event.
`PROVIDER` when the last event is `type == "error"` AND its
`error.data.isRetryable` is `True` OR `str(error.data.metadata.code)`
starts with `"Provider"` (detail: the code and the message, the
message cut at 200 characters); otherwise `OUTPUT_CAP` when the last
`step-finish` has `reason == "length"` (detail: the finish reason with
the `output` and `reasoning` token counts); otherwise `None`. A
`length` finish that a later step survived (a later `step-finish` with
another reason) is `None` — only the stream's end classifies.
`AgentExit` gains `death: AgentDeath | None = None`; both opencode
`_wait` closures set it from `classify_opencode_death(result.stdout)`;
the ZCode runner leaves the default. `_log_exit` is unchanged. The
fixture's `AgentPlaybook` gains `death: AgentDeath | None = None` and
`_handle` passes it through. Reason: the stream is the only witness the
harness holds of WHY the turn ended; the exit code does not separate
the cases (0 for the cap, 1 for the provider), and a report block
being absent is the stage's fact, not the death's.

**D2 — The retry trigger is evaluated BEFORE verification, on two
facts.** After `_run_agent` returns `exit_`: the stage *died* iff
`exit_.death is not None` AND the hand-off block is missing from
`exit_.final_text` (`verify.py` lifts its predicate to the public
`report_is_missing(final_text) -> bool` — `REPORT_MISSING` from
`_parsed_report`; `_parsed_report` keeps its other callers). A died
stage never reaches `verify_stage`: it is re-spawned (D3–D6) or fails
typed (D7). Every other exit takes exactly today's path — an
unclassified death without a report verifies and fails `verify:…` as
now; a classified death whose report IS present is judged by
verification (the agent delivered a verdict). Reason: stage 2's
verification runs the package gates and, for a Rust-relevant diff, the
Rust gate — on a dead lane that is minutes spent for a foregone
`ReportMissing`; and a death is not a verdict.

**D3 — The bound is per stage, per walk invocation.** `config.py`
gains `STAGE_RETRY_MAX = 2` and `STAGE_RETRY_DELAY_SECONDS = 60`. A
stage re-spawns while its deaths this walk are fewer than
`STAGE_RETRY_MAX`; the count is loop-local in the walk (not a ledger
fact) — a `--from` re-entry or a resume after an orchestrator crash
starts afresh, exactly as the by-hand re-entry does today. Attempts
stay the ledger's monotonic numbers (`_next_attempt`; one `stage_run`
row per attempt, its own transcript). Reason: the walk can bound only
what it owns; a budget across invocations is the outer supervisor's
(#2468) and the wall-clock budget's (the split issue). The delay rides
`seams.sleeper` before each re-spawn — a provider that stopped
answering gets a minute; the injected sleeper keeps tests inert.

**D4 — The re-spawn is a fresh session on the untouched lane.** Never
`resume` (a session that died at the output cap carries the context
that produced the burst; one that died of provider timeouts carries
the ~185k context that stopped answering — #2515, #2516). The walk
mutates nothing between attempts: no stash, no reset, no checkout —
the lane is exactly as the dead attempt left it, and the retry note
tells the agent so (D5). When the stage LANDED something
(`_stage_landed`: a committed plan file for stage 1; commits and a
clean tree for stages 2/3) the retry prompt also carries the
`landed=<digest>` part (`_landed_text`) — the §4 resume-over-redo
rule, applied by the walk instead of by hand. Stage 3's retry carries
stage 2's evidence as every stage-3 prompt does.

**D5 — The retry prompt part.** `prompts/assemble.py` gains
`KIND_RETRY = "STAGE_RETRY"`, `build_prompt(…, retry: str | None =
None)` — placed after `LANDED_STATE` and before `FAILURE_BUNDLE` —
and the pure `render_retry_note(*, stage: int, attempt: int, death:
AgentDeath, next_attempt: int, max_retries: int) -> str` (§5). The
orchestrator's retry builds the prompt through `build_prompt` exactly
as the first attempt does (same `evidence`, same `compressed_note`).

**D6 — One NOTE per decision, no new event kind, no transition.**
Each re-spawn logs `NOTE {"verb": "dispatch.stage_retry", "outcome":
"respawn", "stage", "attempt", "next_attempt", "death": <kind>,
"detail", "max_retries"}`; the exhaustion logs the same verb with
`"outcome": "exhausted"` and `"retries": <count>` before D7's fail.
The re-spawn happens in the state the first spawn entered
(`STAGE*_RUNNING`), as `_reconcile_stage`'s does; the ledger's
`stage_run` rows and `agent.spawn` events are the per-attempt record.
Reason: the retry is the walk's own reaction inside one state, not a
state change; a `Transition` row would be a self-loop with no reader.

**D7 — Exhaustion fails typed, before any gate.**
`_fail(seams, run_id, f"agent_death:{death.kind.value}")` —
`agent_death:output_cap` or `agent_death:provider`; the verdict is
FAILED, the row FAILED; `dispatch resume` refuses it as every
non-timeout failure (`RunNotResumable`), and the re-entry is
`dispatch run --from <state>` (§4) — documented, not changed.

**D8 — `force_state` clears `error_reason` (#2517).** The UPDATE
sets `error_reason = NULL` (a re-entered run has no error yet); a later
failure writes its reason through `apply_transition` as today. The
docstring says so. One ledger test; every existing reader is safe
(fact 7).

**D9 — One private helper serves both walks.** `_run_stage` and
`_run_compressed_stage` call one private helper (the loop: spawn →
the D2 trigger → retry or typed fail → verification → the existing
post-verify steps stay where they are). `_reconcile_stage` is
byte-unchanged: its one re-spawn is the cross-invocation resume, with
its own resume-the-session rule (fact 2) — a death there fails as
today and the dispatcher re-enters with `--from`. Reason: the two
forward walks share a shape; the reconciliation's differs (a recorded
exit verifies without a spawn; a landed stage may resume its session).

**D10 — The documents.** `docs/agent_dispatch.org`: §3 gains a
paragraph "A classified death is retried, not judged" (D2–D4, D7 in
prose, the two signatures named); §4's first paragraph notes that an
`agent_death:*` failure re-enters through `--from` as every verify
failure does; §11's *What the harness owes* bullet is rewritten to the
landed state (the walk re-spawns at most `STAGE_RETRY_MAX` times after
a classified death; what it cannot classify, and every exhaustion,
still end in a `--from` re-entry). `harness/README.md`'s dispatch
section gains one paragraph (the retry, the NOTE verb, the typed
failure). AGENTS.md, the stage digests and
`scripts/stage-digest-check.sh` are untouched (no rule for an agent
changes).

## 4. The constant and the note (verbatim)

`harness/src/harness/config.py`, after `FIXUP_MAX_ATTEMPTS`:

```python
#: A stage agent that died a classified death (the output cap, a
#: provider stream error — #2514, #2518) before writing its report is
#: re-spawned on the same lane at most this many times per stage and
#: walk; the count is the walk's own (a `--from` re-entry starts
#: afresh).
STAGE_RETRY_MAX = 2

#: The pause before a re-spawn, through the injected sleeper.
STAGE_RETRY_DELAY_SECONDS = 60
```

`render_retry_note` (the `STAGE_RETRY` part's text; `{…}` are the
arguments — `kind` is the kind's value, `detail` the death's):

```text
Attempt {attempt} of this stage ended in a {kind} death before a hand-off report was written ({detail}). The walk re-spawns the stage: this is attempt {next_attempt}, and at most {max_retries} re-spawns are made per stage. The lane is exactly as the dead attempt left it — run `git status` and `git diff` before editing, keep what is right, discard deliberately what is not, and finish the stage. The stage's report contract is unchanged: write the report at once when the work is done.
```

## 5. Test catalogue (typed assertions; no network; no sleep; no wall clock)

`tests/test_dispatch_agents.py` (or the file that already hosts the
opencode parser tests — the lowest layer):
- `test_classify_output_cap_death` — the three-line stream modelled on
  fact 4's cap tail (`step-start`, `step_finish` with `reason`
  `"length"`, `tokens` output 0 / reasoning 32000) →
  `AgentDeathKind.OUTPUT_CAP`.
- `test_classify_provider_death` — `step-start`, then the error event
  with `isRetryable` true and code `ProviderResponseStreamError` →
  `PROVIDER`.
- `test_classify_provider_death_by_code_prefix` — `isRetryable`
  absent, code `ProviderHeaderTimeoutError` → `PROVIDER`.
- `test_classify_none_for_a_finished_turn` — a `text` part then a
  `step_finish` with reason `"stop"` → `None`.
- `test_classify_none_for_a_non_provider_error` — an error event with
  `isRetryable` false and a code outside `Provider*` → `None`.
- `test_classify_uses_the_streams_end` — a `length` finish followed by
  a later `stop` finish → `None`.
- `test_classify_empty_stream` — `b""` and a stream of unparseable
  lines → `None`.
- `test_opencode_runner_exit_carries_the_death` — through the
  existing fake-spawner idiom: a stdout with the cap tail → the
  returned `AgentExit.death.kind is OUTPUT_CAP`; a finished stream →
  `None`.

`tests/test_prompts_assemble.py` (the file that hosts `build_prompt`
tests):
- `test_build_prompt_places_the_retry_part_after_landed_state` — with
  `evidence`, `landed`, `retry`, `bundle` all given the part kinds are
  in the order DISCIPLINE, CHUNK_PROMPT, EVIDENCE, LANDED_STATE,
  STAGE_RETRY, FAILURE_BUNDLE; without `retry` no part of that kind.
- `test_render_retry_note_names_the_attempts` — the rendered text
  contains `str(next_attempt)` and `str(max_retries)` (the numbers are
  the note's data; this is the one place a rendered value is asserted).

`tests/test_dispatch_ledger.py`:
- `test_force_state_clears_error_reason` — a run failed with
  `verify:NoCommits` (through `apply_transition`), then `force_state`
  → `error_reason is None`; a second `apply_transition(STAGE_VERIFIED)`
  keeps it `None`.

`tests/test_dispatch_orchestrator.py` (the world; playbooks on
`(kind, attempt)`):
- `test_classified_death_is_retried_then_verifies`, parametrized over
  the two kinds and the three stages — attempt 1 dies with no report,
  attempt 2 reports (stage 2 with a committed change) → the run
  reaches `READY_FOR_MERGE`; exactly two agent calls, both verb
  `"spawn"`, attempts `[1, 2]`, kinds equal; one `dispatch.stage_retry`
  NOTE with `outcome == "respawn"`, `death == <kind>`,
  `attempt == 1`, `next_attempt == 2`; the second call's prompt
  carries the `<<<STAGE_RETRY` marker.
- `test_retry_exhaustion_fails_typed` — three cap deaths →
  `Verdict.FAILED`, `row.error_reason == "agent_death:output_cap"`,
  three spawns, the NOTE with `outcome == "exhausted"` and
  `retries == STAGE_RETRY_MAX`.
- `test_a_died_stage_runs_no_gate` — the exhaustion run made no gate
  child (zero runner calls whose argv begins with the package gates'
  `uv run` prefix; the implementer finds the gates' argv shape in
  `run_package_gates`).
- `test_unclassified_death_is_not_retried` — `death=None`, no report,
  stage 3 → `row.error_reason == "verify:ReportMissing"` as today, one
  spawn, no retry NOTE.
- `test_a_death_with_a_report_is_judged` — a cap death whose
  `final_text` is the malformed block (`_STAGE_REPORTS /
  "chunk-9-stage-3.md"`) → `verify:ReportMalformed`, one spawn.
- `test_retry_sleeps_through_the_seam` — the first test's world shows
  one recorded sleep of `STAGE_RETRY_DELAY_SECONDS` per re-spawn.
- `test_retry_prompt_carries_the_landed_digest` — stage 2: attempt 1
  commits (`on_exit=world.commit_change`) and dies; the retry call is
  a spawn whose prompt carries both `<<<LANDED_STATE` and
  `<<<STAGE_RETRY`.
- `test_compressed_walk_retries_a_dead_stage` — `_spec(world,
  compressed=True)` with the docs-only world: death then report →
  ships; two spawns.
- `test_a_re_entered_walk_counts_its_retries_afresh` — three deaths
  fail the first walk; a second walk with `from_state=
  RunState.PREPARED` and playbooks on attempts 4 and 5 (death, report)
  → two spawns in the second walk, the run proceeds. (If `--from
  prepared` is refused by `_enter_from` for a prior row, the test
  re-enters at the state the second walk really accepts and says so
  in its comment — a recorded deviation in the report, never a
  dropped test.)

## 6. RED→GREEN order

1. `force_state` clears `error_reason` (ledger) — one commit.
2. `AgentDeathKind`, `AgentDeath`, `classify_opencode_death` and its
   tests — one commit.
3. `AgentExit.death`, both `_wait` closures, the fixture's `death` —
   one commit (tests green by construction; the runner test is here).
4. `KIND_RETRY`, `build_prompt(retry=)`, `render_retry_note` — one
   commit.
5. The helper with the loop, the NOTE and the typed fail in
   `_run_stage`; `_run_compressed_stage` on the helper — one commit
   (the orchestrator tests above, minus the compressed one).
6. The compressed test — folded into 5 if it is green there.
7. `report_is_missing` lands with step 5 (it is what the trigger
   calls).
8. The documents (§ D10) — one commit.
9. `harness/README.md` — folded into 8.

## 7. Risks

1. A classification that is too eager retries a deterministic failure
   twice (a provider that rejects every request). Bounded: two
   re-spawns, each under a NOTE; the typed `error_reason` names the
   kind, so the dispatcher sees it at once.
2. A fresh session on a dirty lane re-derives what the dead attempt
   meant. Mitigated by the landed digest (when the stage landed) and
   the retry note's explicit `git status`/`git diff` instruction; the
   alternative (a stash) hides the work and adds a git mutation the
   walk is not sanctioned for.
3. `AgentExit` gains a field: every constructor outside the two
   runners and the fixture is checked by mypy (the field is defaulted,
   so only keyword reads change).
4. The NOTE's `detail` carries provider message text — data for the
   operator, truncated at 200 characters; no test asserts it.

## 8. Acceptance mapping (dispatch plan §2 → here)

| Acceptance | Decision | Tests |
|---|---|---|
| 1 (classified death, no report → ≤ `STAGE_RETRY_MAX` re-spawns, fresh session, same lane, monotonic attempts, one NOTE each) | D1–D6 | `test_classified_death_is_retried_then_verifies`, `test_retry_prompt_carries_the_landed_digest`, `test_retry_sleeps_through_the_seam` |
| 2 (exhaustion → `agent_death:<kind>`, no gate) | D2, D7 | `test_retry_exhaustion_fails_typed`, `test_a_died_stage_runs_no_gate` |
| 3 (every other exit byte-identical) | D2, D9 | `test_unclassified_death_is_not_retried`, `test_a_death_with_a_report_is_judged`, the unchanged suite |
| 4 (the STAGE_RETRY part; LANDED_STATE when landed; never a resume) | D4, D5 | the two prompt tests, `test_classified_death_is_retried_then_verifies`'s verbs |
| 5 (`force_state` clears `error_reason`) | D8 | `test_force_state_clears_error_reason` |
| 6 (docs + README; digests untouched; gates green; no new dependency/event/row) | D10 | the digests' drift gate, `git diff --stat` |

## 9. Out of scope (filed by the dispatcher; the stage agents report theirs)

- The stage wall-clock budget (split from #2514).
- Stage-1 resume-over-redo through `prepare` over an existing lane
  (split from #2514).
- `_reconcile_stage`'s single re-spawn and the fixer's death (D9).
- A ZCode-runner classification.
- A `[dispatch]` setting for the bound.
